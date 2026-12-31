//! A model may plan nothing while the user is still speaking. The model endpoint runs on loopback.
use mochi_agent::{AgentHarness, ToolExecutor};
use mochi_core::{AppConfig, ProviderKind, SteerEvent, SteeringHub, TraceStore};
use mochi_cursor::AppCatalog;
use mochi_providers::ProviderEngine;
use mochi_uia::UiaEngine;
use serde_json::{Value, json};
use std::path::PathBuf;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tokio::{
    io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader},
    net::TcpListener,
    time::timeout,
};

fn run_isolated(child_name: &str) {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let root = std::env::temp_dir().join(format!(
        "mochi-empty-plan-{}-{child_name}-{nonce}",
        std::process::id()
    ));
    let data_dir = root.join("data");
    let tmp_dir = root.join("tmp");
    std::fs::create_dir_all(&data_dir).unwrap();
    std::fs::create_dir_all(&tmp_dir).unwrap();
    let status = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", child_name, "--ignored", "--nocapture"])
        .env("MOCHI_DATA_DIR", &data_dir)
        .env("TMPDIR", &tmp_dir)
        .status()
        .unwrap();
    let _ = std::fs::remove_dir_all(&root);
    assert!(status.success(), "isolated child test {child_name} failed: {status}");
}

fn assert_isolated_data_dir() -> PathBuf {
    let raw = std::env::var_os("MOCHI_DATA_DIR")
        .expect("MOCHI_DATA_DIR must be set to a scratch directory before running this test");
    let dir = PathBuf::from(raw);
    assert!(dir.is_absolute(), "MOCHI_DATA_DIR must be absolute: {}", dir.display());
    for (var, sub) in [
        ("HOME", "Library/Application Support/Mochi"),
        ("HOME", "Library/Application Support/Opentalk"),
        ("HOME", ".config/Mochi"),
        ("HOME", ".config/Opentalk"),
        ("HOME", ".local/share/Mochi"),
        ("HOME", ".local/share/Opentalk"),
        ("XDG_CONFIG_HOME", "Mochi"),
        ("XDG_CONFIG_HOME", "Opentalk"),
        ("XDG_DATA_HOME", "Mochi"),
        ("XDG_DATA_HOME", "Opentalk"),
        ("APPDATA", "Mochi"),
        ("APPDATA", "Opentalk"),
        ("LOCALAPPDATA", "Mochi"),
        ("LOCALAPPDATA", "Opentalk"),
    ] {
        if let Some(base) = std::env::var_os(var).map(PathBuf::from) {
            assert!(!dir.starts_with(base.join(sub)), "refusing to use real app data dir: {}", dir.display());
        }
    }
    dir
}

async fn read_body(stream: &mut BufReader<tokio::net::TcpStream>) -> Value {
    let mut length = 0;
    loop {
        let mut line = String::new();
        assert!(stream.read_line(&mut line).await.unwrap() > 0);
        if line.trim().is_empty() {
            break;
        }
        if let Some(v) = line.to_lowercase().strip_prefix("content-length: ") {
            length = v.trim().parse().unwrap();
        }
    }
    let mut body = vec![0; length];
    stream.read_exact(&mut body).await.unwrap();
    let body: Value = serde_json::from_slice(&body).unwrap();
    body
}

async fn respond(stream: &mut BufReader<tokio::net::TcpStream>, json: &str) {
    let response = format!(
        "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nContent-Type: application/json\r\nConnection: close\r\n\r\n{}",
        json.len(),
        json
    );
    stream.get_mut().write_all(response.as_bytes()).await.unwrap();
}

/// Starting several UI Automation engines at once fails, so the tests share one.
fn shared_uia() -> UiaEngine {
    static UIA: std::sync::OnceLock<UiaEngine> = std::sync::OnceLock::new();
    UIA.get_or_init(|| UiaEngine::start().unwrap()).clone()
}

#[test]
fn empty_plan_waits_for_the_rest_of_the_sentence() {
    run_isolated("empty_plan_waits_for_the_rest_of_the_sentence_inner");
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "Invoked in an isolated MOCHI_DATA_DIR subprocess by wrapper test"]
async fn empty_plan_waits_for_the_rest_of_the_sentence_inner() {
    let data_dir = assert_isolated_data_dir();
    let hub = SteeringHub::new();
    let mut rx = hub.subscribe();
    let harness = AgentHarness::new(
        ProviderEngine::new(),
        ToolExecutor::new(shared_uia(), None, AppCatalog::new_indexed()),
        TraceStore::new(),
        hub.clone(),
    );
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let mut cfg = AppConfig::default();
    cfg.provider = ProviderKind::OpenAiByok;
    cfg.byok.openai_base_url = format!("http://{}", listener.local_addr().unwrap());
    cfg.byok.openai_api_key = "test".into();
    cfg.animate_cursor = false;

    let server = async {
        // Two empty plans in a row used to end the run as "unreadable".
        for n in 0..3 {
            let mut stream = BufReader::new(listener.accept().await.unwrap().0);
            let body = read_body(&mut stream).await;
            let prompt = body["messages"].as_array().unwrap().last().unwrap()["content"].to_string();
            let content = if n < 2 {
                json!({"thought":"Waiting for the rest.","steps":[]}).to_string()
            } else {
                assert!(prompt.contains("Check the second item"), "{prompt}");
                json!({"done":"Second item checked"}).to_string()
            };
            let json = json!({"choices":[{"message":{"content":content}}]}).to_string();
            respond(&mut stream, &json).await;
            if n == 0 {
                tokio::time::sleep(Duration::from_millis(200)).await;
                hub.send(SteerEvent::voice_final("Check the second item", 4).in_session(1).in_utterance(1));
            }
        }
    };
    // An invalid window keeps the test from reading the real desktop.
    let run = harness.run_with_events(
        SteerEvent::voice_partial("Check the", "Check the", 2).in_session(1).in_utterance(1),
        cfg, Some(-1), None, &mut rx,
    );
    let result = timeout(Duration::from_secs(15), async {
        tokio::select! {
            result = run => result,
            _ = async { server.await; std::future::pending::<()>().await } => unreachable!(),
        }
    }).await.unwrap().unwrap();
    assert!(result.success, "{}", result.summary);
    assert_eq!(result.summary, "Second item checked");
    let trace = harness.traces.latest_run().unwrap();
    assert!(!trace.events.iter().any(|e| e.title == "Parse Recovery"));
    assert!(data_dir.join("logs").join("latest-trace.md").is_file());
}

/// Free Gemini keys allow few requests a day, so half a sentence must not use one.
#[test]
fn a_gemini_key_gets_one_request_for_the_whole_sentence() {
    run_isolated("a_gemini_key_gets_one_request_for_the_whole_sentence_inner");
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "Invoked in an isolated MOCHI_DATA_DIR subprocess by wrapper test"]
async fn a_gemini_key_gets_one_request_for_the_whole_sentence_inner() {
    let data_dir = assert_isolated_data_dir();
    let hub = SteeringHub::new();
    let mut rx = hub.subscribe();
    let harness = AgentHarness::new(
        ProviderEngine::new(),
        ToolExecutor::new(shared_uia(), None, AppCatalog::new_indexed()),
        TraceStore::new(),
        hub.clone(),
    );
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let mut cfg = AppConfig::default();
    cfg.provider = ProviderKind::GeminiByok;
    cfg.model = "gemini-3.5-flash-lite".into();
    cfg.byok.gemini_base_url = format!("http://{}", listener.local_addr().unwrap());
    cfg.byok.gemini_api_key = "test".into();
    cfg.byok.gemini_free_key = true;
    cfg.animate_cursor = false;

    let speech = async {
        for text in ["Check the second", "Check the second item and"] {
            tokio::time::sleep(Duration::from_millis(300)).await;
            hub.send(SteerEvent::voice_partial(text, text, 3).in_session(1).in_utterance(1));
        }
        tokio::time::sleep(Duration::from_millis(300)).await;
        hub.send(SteerEvent::voice_final("Check the second item and tell me", 7).in_session(1).in_utterance(1));
    };
    let server = async {
        let mut requests = 0;
        loop {
            let mut stream = BufReader::new(listener.accept().await.unwrap().0);
            requests += 1;
            assert_eq!(requests, 1, "one sentence must use one request");
            let body = read_body(&mut stream).await;
            let prompt = body["contents"].to_string();
            assert!(prompt.contains("Check the second item and tell me"), "{prompt}");
            assert!(!prompt.contains("LIVE PARTIAL SPEECH"), "{prompt}");
            assert!(prompt.matches("[LIVE USER STEER]").count() <= 1, "{prompt}");
            let text = json!({"done":"Second item checked"}).to_string();
            let json = json!({"candidates":[{"content":{"parts":[{"text":text}]}}]}).to_string();
            respond(&mut stream, &json).await;
        }
    };
    // An invalid window keeps the test from reading the real desktop.
    let run = harness.run_with_events(
        SteerEvent::voice_partial("Check the", "Check the", 2).in_session(1).in_utterance(1),
        cfg, Some(-1), None, &mut rx,
    );
    let result = timeout(Duration::from_secs(15), async {
        tokio::select! {
            result = run => result,
            _ = async { tokio::join!(speech, server) } => unreachable!(),
        }
    }).await.unwrap().unwrap();
    assert!(result.success, "{}", result.summary);
    assert_eq!(result.summary, "Second item checked");
    assert!(data_dir.join("logs").join("latest-trace.md").is_file());
}

#[test]
fn chat_skips_screen_and_refuses_tool_response() {
    run_isolated("chat_skips_screen_and_refuses_tool_response_inner");
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "Invoked in an isolated MOCHI_DATA_DIR subprocess by wrapper test"]
async fn chat_skips_screen_and_refuses_tool_response_inner() {
    validate_routing("What is a DFA?", None, "A deterministic finite automaton.").await;
}

#[test]
fn multi_step_recovery_keeps_the_goal_and_honors_a_blocker() {
    run_isolated("multi_step_recovery_keeps_the_goal_and_honors_a_blocker_inner");
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "Invoked in an isolated MOCHI_DATA_DIR subprocess by wrapper test"]
async fn multi_step_recovery_keeps_the_goal_and_honors_a_blocker_inner() {
    validate_routing(
        "Open notes then save the file",
        Some(-1),
        "I need your permission to save the file. Should I continue?",
    ).await;
}

async fn validate_routing(goal: &str, window: Option<isize>, answer: &str) {
    let data_dir = assert_isolated_data_dir();
    let hub = SteeringHub::new();
    let mut rx = hub.subscribe();
    let harness = AgentHarness::new(
        ProviderEngine::new(),
        ToolExecutor::new(shared_uia(), None, AppCatalog::new_indexed()),
        TraceStore::new(),
        hub.clone(),
    );
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let mut cfg = AppConfig::default();
    cfg.provider = ProviderKind::GeminiByok;
    cfg.model = "gemini-3.5-flash-lite".into();
    cfg.byok.gemini_base_url = format!("http://{}", listener.local_addr().unwrap());
    cfg.byok.gemini_api_key = "test".into();
    cfg.byok.gemini_free_key = true;
    cfg.animate_cursor = false;

    let server = async {
        let mut requests = 0;
        loop {
            let mut stream = BufReader::new(listener.accept().await.unwrap().0);
            requests += 1;
            assert!(requests <= 2, "excess retries");
            let body = read_body(&mut stream).await;
            let prompt = body["contents"].to_string();
            assert!(prompt.contains(goal));
            let chat = window.is_none();
            if chat {
                assert!(!prompt.contains("CURRENT SCREEN UIA DOM"));
                assert!(body.to_string().contains("No tools or desktop actions"));
            }
            let text = match (chat, requests) {
                (true, 1) => json!({"steps":[{"tool":"wait","args":{"ms":50}},{"tool":"done","args":{"summary":"bad"}}]}),
                (false, 1) => json!({"done":"First step complete. Shall I continue?"}),
                _ => {
                    assert!(prompt.contains(if chat {
                        "Answer the question directly in the done field"
                    } else {
                        "Resume the first unfinished part"
                    }));
                    json!({"done":answer})
                }
            }.to_string();
            let json = json!({"candidates":[{"content":{"parts":[{"text":text}]}}]}).to_string();
            respond(&mut stream, &json).await;
        }
    };

    let run = harness.run_with_events(
        SteerEvent::text_final(goal, 4),
        cfg, window, None, &mut rx,
    );
    let result = timeout(Duration::from_secs(15), async {
        tokio::select! {
            result = run => result,
            _ = server => unreachable!(),
        }
    }).await.unwrap().unwrap();
    if window.is_none() {
        assert!(result.success, "{}", result.summary);
    }
    assert_eq!(result.summary, answer);
    assert!(data_dir.join("logs").join("latest-trace.md").is_file());
}
