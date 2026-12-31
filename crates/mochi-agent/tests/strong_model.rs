//! With a free Gemini key, Helium plans complex tasks and the selected model does the rest.
use mochi_agent::{AgentHarness, ToolExecutor};
use mochi_core::{AppConfig, ProviderKind, SteeringHub, TraceStore};
use mochi_cursor::AppCatalog;
use mochi_providers::ProviderEngine;
use mochi_uia::UiaEngine;
use serde_json::{Value, json};
use std::{path::PathBuf, sync::Arc, time::{Duration, SystemTime, UNIX_EPOCH}};
use tokio::{
    io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader},
    net::TcpListener,
    sync::Mutex,
};

fn run_isolated(child_name: &str) {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let root = std::env::temp_dir().join(format!(
        "mochi-strong-model-{}-{child_name}-{nonce}",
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

const COMPLEX: &str = "Compare the two offers";

/// Starting several UI Automation engines at once fails, so the tests share one.
fn shared_uia() -> UiaEngine {
    static UIA: std::sync::OnceLock<UiaEngine> = std::sync::OnceLock::new();
    UIA.get_or_init(|| UiaEngine::start().unwrap()).clone()
}

/// Answers as Gemini would and records (model, prompt). `reply` returns an HTTP status and the text.
async fn gemini(reply: fn(&str) -> (&'static str, String)) -> (AppConfig, Arc<Mutex<Vec<(String, String)>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let mut cfg = AppConfig::default();
    cfg.provider = ProviderKind::GeminiByok;
    cfg.model = "gemini-3.5-flash-lite".into();
    cfg.byok.gemini_base_url = format!("http://{}", listener.local_addr().unwrap());
    cfg.byok.gemini_api_key = "test".into();
    cfg.byok.gemini_free_key = true;
    cfg.animate_cursor = false;
    cfg.network_health_monitoring = false;
    let seen = Arc::new(Mutex::new(Vec::new()));
    let log = seen.clone();
    tokio::spawn(async move {
        loop {
            let mut stream = BufReader::new(listener.accept().await.unwrap().0);
            let mut head = String::new();
            while !head.ends_with("\r\n\r\n") {
                assert!(stream.read_line(&mut head).await.unwrap() > 0);
            }
            let length = head
                .to_lowercase()
                .lines()
                .find_map(|l| l.strip_prefix("content-length: ").map(|v| v.trim().parse().unwrap()))
                .unwrap();
            let mut body = vec![0; length];
            stream.read_exact(&mut body).await.unwrap();
            let body: Value = serde_json::from_slice(&body).unwrap();
            let model = head.split("/models/").nth(1).unwrap().split(':').next().unwrap().to_string();
            let (status, text) = reply(&model);
            log.lock().await.push((model, body["contents"].to_string()));
            let json = json!({"candidates":[{"content":{"parts":[{"text":text}]}}]}).to_string();
            let response = format!(
                "HTTP/1.1 {status}\r\nContent-Length: {}\r\nContent-Type: application/json\r\nConnection: close\r\n\r\n{json}",
                json.len()
            );
            stream.get_mut().write_all(response.as_bytes()).await.unwrap();
        }
    });
    (cfg, seen)
}

/// An invalid window keeps a test from reading the real desktop. Tools don't run there.
const NO_WINDOW: Option<isize> = Some(-1);

/// Runs the goals one after another and returns which models were asked.
async fn asked(
    cfg: &AppConfig, seen: &Mutex<Vec<(String, String)>>, window: Option<isize>, goals: &[&str],
) -> Vec<String> {
    let harness = AgentHarness::new(
        ProviderEngine::new(),
        ToolExecutor::new(shared_uia(), None, AppCatalog::new_indexed()),
        TraceStore::new(),
        SteeringHub::new(),
    );
    for goal in goals {
        let run = harness.run_task(*goal, cfg.clone(), window);
        let out = tokio::time::timeout(Duration::from_secs(20), run).await.unwrap().unwrap();
        assert!(out.success, "{goal}: {}", out.summary);
    }
    seen.lock().await.iter().map(|(model, _)| model.clone()).collect()
}

#[test]
fn helium_plans_and_the_selected_model_finishes() {
    run_isolated("helium_plans_and_the_selected_model_finishes_inner");
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "Invoked in an isolated MOCHI_DATA_DIR subprocess by wrapper test"]
async fn helium_plans_and_the_selected_model_finishes_inner() {
    let data_dir = assert_isolated_data_dir();
    let (cfg, seen) = gemini(|model| {
        let text = if model == "gemini-helium" {
            json!({"thought":"Next, read the second offer.","steps":[{"tool":"list_apps","args":{"query":"calculator"}}]})
        } else {
            json!({"done":"The first offer is cheaper."})
        };
        ("200 OK", text.to_string())
    })
    .await;
    assert_eq!(asked(&cfg, &seen, None, &[COMPLEX]).await, ["gemini-helium", "gemini-3.5-flash-lite"]);
    let seen = seen.lock().await;
    assert!(seen[0].1.contains("[PLAN AHEAD]"), "{}", seen[0].1);
    assert!(seen[1].1.contains("[PLAN FROM A STRONGER MODEL]: Next, read the second offer."), "{}", seen[1].1);
    assert!(data_dir.join("logs").join("latest-trace.md").is_file());
}

#[test]
fn everyday_tasks_and_paid_keys_use_the_selected_model() {
    run_isolated("everyday_tasks_and_paid_keys_use_the_selected_model_inner");
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "Invoked in an isolated MOCHI_DATA_DIR subprocess by wrapper test"]
async fn everyday_tasks_and_paid_keys_use_the_selected_model_inner() {
    let data_dir = assert_isolated_data_dir();
    let done = |_: &str| ("200 OK", json!({"done":"Ready."}).to_string());
    let (mut cfg, seen) = gemini(done).await;
    assert_eq!(asked(&cfg, &seen, NO_WINDOW, &["What is a keyboard?"]).await, ["gemini-3.5-flash-lite"]);
    cfg.byok.gemini_free_key = false;
    assert_eq!(asked(&cfg, &seen, NO_WINDOW, &[COMPLEX]).await, ["gemini-3.5-flash-lite"; 2]);
    assert!(data_dir.join("logs").join("latest-trace.md").is_file());
}

#[test]
fn another_model_takes_over_when_helium_is_over_its_limit() {
    run_isolated("another_model_takes_over_when_helium_is_over_its_limit_inner");
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "Invoked in an isolated MOCHI_DATA_DIR subprocess by wrapper test"]
async fn another_model_takes_over_when_helium_is_over_its_limit_inner() {
    let data_dir = assert_isolated_data_dir();
    let (cfg, seen) = gemini(|model| {
        let status = if model == "gemini-helium" { "429 Too Many Requests" } else { "200 OK" };
        (status, json!({"done":"Compared."}).to_string())
    })
    .await;
    // The second task leaves Helium alone for a while.
    assert_eq!(
        asked(&cfg, &seen, NO_WINDOW, &[COMPLEX, COMPLEX]).await,
        ["gemini-helium", "gemini-3.8-flash", "gemini-3.8-flash"]
    );
    assert!(data_dir.join("logs").join("latest-trace.md").is_file());
}

#[test]
fn helium_draws() {
    run_isolated("helium_draws_inner");
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "Invoked in an isolated MOCHI_DATA_DIR subprocess by wrapper test"]
async fn helium_draws_inner() {
    let data_dir = assert_isolated_data_dir();
    let (cfg, seen) = gemini(|_| ("200 OK", json!({"done":"Ready."}).to_string())).await;
    let goals = ["What can you draw?"];
    let models = asked(&cfg, &seen, NO_WINDOW, &goals).await;
    assert!(models.iter().all(|m| m == "gemini-helium"), "{models:?}");
    assert!(data_dir.join("logs").join("latest-trace.md").is_file());
}
