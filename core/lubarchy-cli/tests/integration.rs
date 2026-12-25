#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::fs;
use std::process::Stdio;
use std::sync::Arc;

use lubarchy_ai::AiRouter;
use lubarchy_cli::server::{AppState, build_router};
use lubarchy_wm::{HyprlandIpc, ThemeManager, WidgetManager, WmManager};
use serde_json::{Value, json};
use tempfile::TempDir;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpListener;
use tokio::process::Command;

fn test_state(tmp: &TempDir) -> AppState {
    let sys_themes = tmp.path().join("sys-themes");
    let user_themes = tmp.path().join("user-themes");
    let sys_widgets = tmp.path().join("sys-widgets");
    let user_widgets = tmp.path().join("user-widgets");
    let backups = tmp.path().join("backups");

    fs::create_dir_all(sys_themes.join("midnight")).unwrap();
    fs::write(
        sys_themes.join("midnight/theme.json"),
        r##"{"name":"midnight","mode":"dark","colors":{"background":"#0f172a","surface":"#1e293b","foreground":"#e2e8f0","muted":"#475569","accent":"#38bdf8"}}"##,
    )
    .unwrap();

    fs::create_dir_all(user_widgets.join("demo")).unwrap();
    fs::write(
        user_widgets.join("demo/manifest.json"),
        r#"{"id":"user.demo","name":"Demo","version":"0.1.0","kind":"bar-widget","enabled":true}"#,
    )
    .unwrap();

    let wm = WmManager {
        ipc: HyprlandIpc::with_socket(tmp.path().join("nonexistent.sock")),
        themes: ThemeManager::new(sys_themes, user_themes),
        widgets: WidgetManager::new(sys_widgets, user_widgets, backups),
    };
    AppState {
        ai: Arc::new(AiRouter::from_env().unwrap()),
        wm: Arc::new(wm),
    }
}

#[tokio::test]
async fn http_ipc_endpoints_satisfy_shared_contract() {
    let tmp = TempDir::new().unwrap();
    let app = build_router(test_state(&tmp));
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        axum::serve(listener, app).await.unwrap();
    });

    let base = format!("http://{addr}");
    let client = reqwest::Client::new();

    let health: Value = client
        .get(format!("{base}/health"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(health["status"], "ok");
    assert_eq!(health["service"], "lubarchy-core");

    let info: Value = client
        .get(format!("{base}/v1/system/info"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(info["arch"].is_string());

    let themes: Value = client
        .get(format!("{base}/v1/wm/themes"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(themes["available"], json!(["midnight"]));

    let apply: Value = client
        .post(format!("{base}/v1/wm/themes/apply"))
        .json(&json!({ "name": "midnight", "no_reload": true }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(apply["active"], "midnight");

    let widgets: Value = client
        .get(format!("{base}/v1/wm/widgets"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(widgets["widgets"][0]["id"], "user.demo");

    let disabled: Value = client
        .post(format!("{base}/v1/wm/widgets/user.demo/disable"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(disabled["enabled"], false);

    let rollback: Value = client
        .post(format!("{base}/v1/wm/widgets/user.demo/rollback"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(rollback["restored"], true);
}

#[tokio::test]
async fn mcp_stdio_server_handles_initialize_list_and_call() {
    let bin = env!("CARGO_BIN_EXE_lubarchy");
    let mut child = Command::new(bin)
        .args(["mcp", "--serve"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();

    let mut stdin = child.stdin.take().unwrap();
    let mut stdout = BufReader::new(child.stdout.take().unwrap()).lines();

    let requests = [
        json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {} }),
        json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/list", "params": {} }),
        json!({ "jsonrpc": "2.0", "id": 3, "method": "tools/call", "params": { "name": "system_info", "arguments": {} } }),
    ];

    for req in requests {
        stdin
            .write_all(format!("{req}\n").as_bytes())
            .await
            .unwrap();
    }
    stdin.flush().await.unwrap();
    drop(stdin);

    let r1: Value = serde_json::from_str(&stdout.next_line().await.unwrap().unwrap()).unwrap();
    assert_eq!(r1["result"]["serverInfo"]["name"], "lubarchy-core");

    let r2: Value = serde_json::from_str(&stdout.next_line().await.unwrap().unwrap()).unwrap();
    assert_eq!(r2["result"]["tools"].as_array().unwrap().len(), 9);

    let r3: Value = serde_json::from_str(&stdout.next_line().await.unwrap().unwrap()).unwrap();
    assert_eq!(r3["result"]["isError"], false);

    let status = child.wait().await.unwrap();
    assert!(status.success());
}
