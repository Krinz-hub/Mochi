//! End-to-end loopback regression tests for:
//! - Rejecting unsupported heading claims when source/DOM had 0 `<h1` matches
//! - Withholding stubborn title-as-heading substitutions as `Uncertain`
//! - Accepting honest uncertainty reports as `success=false` / `VerificationState::Uncertain`
//! - Prompt guidance for evidence vs. inference, clipboard safety, and deterministic same-window batching
use mochi_agent::{AgentHarness, ToolExecutor};
use mochi_core::{
    AppConfig, ProviderKind, SteerEvent, SteeringHub, TraceStore, VerificationState,
};
use mochi_cursor::AppCatalog;
use mochi_providers::ProviderEngine;
use mochi_uia::UiaEngine;
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tokio::{
    io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader},
    net::TcpListener,
    sync::Mutex,
    time::timeout,
};

fn run_isolated(child_name: &str) {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let safe = child_name.replace(':', "_");
    let root = std::env::temp_dir().join(format!(
        "mochi-ev-test-{}-{safe}-{nonce}",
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
            assert!(!dir.starts_with(base.join(sub)), "refusing to run test against real app data dir: {}", dir.display());
        }
    }
    dir
}

fn shared_uia() -> UiaEngine {
    static UIA: OnceLock<UiaEngine> = OnceLock::new();
    UIA.get_or_init(|| UiaEngine::start().unwrap()).clone()
}

async fn mock_openai_server(
    replies: Vec<String>,
) -> (AppConfig, Arc<Mutex<Vec<(String, String)>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let mut cfg = AppConfig::default();
    cfg.provider = ProviderKind::OpenAiByok;
    cfg.model = "mock-model".into();
    cfg.byok.openai_base_url = format!("http://{}", listener.local_addr().unwrap());
    cfg.byok.openai_api_key = "test".into();
    cfg.animate_cursor = false;
    cfg.network_health_monitoring = false;
    cfg.streaming_execution = false;

    let seen = Arc::new(Mutex::new(Vec::new()));
    let seen_bg = Arc::clone(&seen);
    tokio::spawn(async move {
        for content in replies {
            let Ok((sock, _)) = listener.accept().await else {
                break;
            };
            let mut stream = BufReader::new(sock);
            let mut length = 0usize;
            loop {
                let mut line = String::new();
                if stream.read_line(&mut line).await.unwrap_or(0) == 0 || line.trim().is_empty() {
                    break;
                }
                if let Some(v) = line.to_ascii_lowercase().strip_prefix("content-length:") {
                    length = v.trim().parse().unwrap_or(0);
                }
            }
            let mut body = vec![0u8; length];
            if length > 0 {
                stream.read_exact(&mut body).await.unwrap();
            }
            let body: Value = serde_json::from_slice(&body).unwrap();
            let msgs = body["messages"].as_array().unwrap();
            let sys = msgs
                .first()
                .and_then(|m| m["content"].as_str())
                .unwrap_or("")
                .to_string();
            let user = msgs
                .last()
                .map(|m| m["content"].to_string())
                .unwrap_or_default();
            seen_bg.lock().await.push((sys, user));

            let payload = json!({"choices":[{"message":{"content":content}}]}).to_string();
            let response = format!(
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nContent-Type: application/json\r\nConnection: close\r\n\r\n{}",
                payload.len(),
                payload
            );
            let _ = stream.get_mut().write_all(response.as_bytes()).await;
        }
    });
    (cfg, seen)
}

#[test]
fn rejects_unsupported_heading_claim_and_accepts_honest_uncertainty() {
    run_isolated("rejects_unsupported_heading_claim_and_accepts_honest_uncertainty_inner");
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "Invoked in an isolated MOCHI_DATA_DIR subprocess by wrapper test"]
async fn rejects_unsupported_heading_claim_and_accepts_honest_uncertainty_inner() {
    let data_dir = assert_isolated_data_dir();
    let hub = SteeringHub::new();
    let mut rx = hub.subscribe();
    let harness = AgentHarness::new(
        ProviderEngine::new(),
        ToolExecutor::new(shared_uia(), None, AppCatalog::new_indexed()),
        TraceStore::new(),
        hub,
    );
    let (cfg, seen) = mock_openai_server(vec![
        json!({
            "thought": "No visible heading found; searched source for <h1 with 0 matches.",
            "done": "Appended the heading \"Example Domain\" to TextEdit."
        })
        .to_string(),
        json!({
            "done": "Could not confirm the heading of example.com (0 matches for <h1 in source). Only saw the page title \"Example Domain\", not verified as a heading."
        })
        .to_string(),
    ])
    .await;

    let goal = "Append the heading of example.com to TextEdit";
    let result = timeout(
        Duration::from_secs(10),
        harness.run_with_events(
            SteerEvent::text_final(goal, goal.split_whitespace().count()),
            cfg,
            Some(-1),
            None,
            &mut rx,
        ),
    )
    .await
    .unwrap()
    .unwrap();

    assert!(!result.success, "honest missing-heading report must not mark run as success: {}", result.summary);
    assert!(result.summary.contains("Could not confirm"), "{}", result.summary);
    let trace = harness.traces.latest_run().unwrap();
    assert_eq!(trace.metrics.verification_state, VerificationState::Uncertain);
    assert!(trace
        .events
        .iter()
        .any(|e| e.title == "Rejected unsupported heading claim"));

    let prompts = seen.lock().await;
    assert_eq!(prompts.len(), 2);
    assert!(prompts[0].0.contains("EVIDENCE & UNCERTAINTY"));
    assert!(prompts[0].0.contains("Batch deterministic same-window steps"));
    assert!(
        prompts[1].1.contains("[UNVERIFIED HEADING]"),
        "unexpected turn-2 prompt:\n{}",
        prompts[1].1
    );
    assert!(data_dir.join("logs").join("latest-trace.md").is_file());
    assert!(data_dir.join("memory").is_dir());
}

#[test]
fn withholds_repeated_title_as_heading_substitution() {
    run_isolated("withholds_repeated_title_as_heading_substitution_inner");
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "Invoked in an isolated MOCHI_DATA_DIR subprocess by wrapper test"]
async fn withholds_repeated_title_as_heading_substitution_inner() {
    let data_dir = assert_isolated_data_dir();
    let hub = SteeringHub::new();
    let mut rx = hub.subscribe();
    let harness = AgentHarness::new(
        ProviderEngine::new(),
        ToolExecutor::new(shared_uia(), None, AppCatalog::new_indexed()),
        TraceStore::new(),
        hub,
    );
    let (cfg, _seen) = mock_openai_server(vec![
        json!({
            "thought": "No visible heading; searched <h1 with 0 matches.",
            "done": "No visible heading was found; wrote the page title \"Example Domain\" as the heading."
        })
        .to_string(),
        json!({
            "done": "The heading of example.com is Example Domain."
        })
        .to_string(),
    ])
    .await;

    let goal = "Append the heading of example.com to TextEdit";
    let result = timeout(
        Duration::from_secs(10),
        harness.run_with_events(
            SteerEvent::text_final(goal, goal.split_whitespace().count()),
            cfg,
            Some(-1),
            None,
            &mut rx,
        ),
    )
    .await
    .unwrap()
    .unwrap();

    assert!(!result.success);
    assert!(result.summary.starts_with("Unverified:"), "{}", result.summary);
    let trace = harness.traces.latest_run().unwrap();
    assert_eq!(trace.metrics.verification_state, VerificationState::Uncertain);
    assert!(trace
        .events
        .iter()
        .any(|e| e.title == "Withheld unverified heading claim"));
    assert!(data_dir.join("logs").join("latest-trace.md").is_file());
}

#[test]
fn reports_prompt_and_local_loopback_dispatch_timing() {
    run_isolated("reports_prompt_and_local_loopback_dispatch_timing_inner");
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "Invoked in an isolated MOCHI_DATA_DIR subprocess by wrapper test"]
async fn reports_prompt_and_local_loopback_dispatch_timing_inner() {
    let data_dir = assert_isolated_data_dir();
    let sys = mochi_agent::prompt::core_system_prompt();
    let hub = SteeringHub::new();
    let mut rx = hub.subscribe();
    let catalog = AppCatalog::new_indexed();
    let harness = AgentHarness::new(
        ProviderEngine::new(),
        ToolExecutor::new(shared_uia(), None, catalog),
        TraceStore::new(),
        hub,
    );
    let (cfg, _seen) = mock_openai_server(vec![
        json!({"done": "336 > 300, result 286."}).to_string(),
    ])
    .await;

    let t0 = Instant::now();
    let result = timeout(
        Duration::from_secs(10),
        harness.run_with_events(
            SteerEvent::text_final("Calculate 48*7; if >300 subtract 50 (no desktop actions needed)", 9),
            cfg,
            Some(-1),
            None,
            &mut rx,
        ),
    )
    .await
    .unwrap()
    .unwrap();
    let elapsed_ms = t0.elapsed().as_millis();
    assert!(result.success);
    let trace = harness.traces.latest_run().unwrap();
    let att = trace.metrics.attempts.first();
    println!(
        "METRICS | core_system_prompt={}B | loopback_run={}ms | model_calls={} | exec_ms={:?} | obs_wait_ms={} | full_uia={} | attempt_planner_req={:?}ms | attempt_first_tok={:?}ms | attempt_done={:?}ms",
        sys.len(),
        elapsed_ms,
        trace.metrics.model_calls,
        trace.metrics.execution_ms,
        trace.metrics.observation_wait_ms,
        trace.metrics.full_uia_count,
        att.and_then(|a| a.planner_request_ms),
        att.and_then(|a| a.first_token_ms),
        att.and_then(|a| a.completed_ms),
    );
    for ev in &trace.events {
        println!("  EV step={} ts={} kind={:?} title={} dur={:?}ms", ev.step, ev.timestamp.format("%H:%M:%S%.3f"), ev.kind, ev.title, ev.duration_ms);
    }
    assert!(data_dir.join("logs").join("latest-trace.md").is_file());
}
