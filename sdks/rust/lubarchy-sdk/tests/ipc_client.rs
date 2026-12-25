use std::net::SocketAddr;

use axum::extract::Path;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use lubarchy_sdk::{
    ApplyThemeRequest, ChatMessage, ChatRequest, LubarchyClient, Role, SdkError, SnapshotRequest,
    UpdateRequest, WidgetSource,
};
use serde_json::{Value, json};
use tokio::net::TcpListener;
use tokio::task::JoinHandle;

type TestResult = Result<(), Box<dyn std::error::Error>>;

async fn spawn_mock_server(router: Router) -> Result<(SocketAddr, JoinHandle<()>), std::io::Error> {
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let addr = listener.local_addr()?;
    let handle = tokio::spawn(async move {
        let _ = axum::serve(listener, router).await;
    });
    Ok((addr, handle))
}

fn mock_router() -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/v1/system/info", get(system_info))
        .route("/v1/system/snapshot", post(system_snapshot))
        .route("/v1/system/update", post(system_update))
        .route("/v1/wm/status", get(wm_status))
        .route("/v1/wm/themes", get(wm_themes))
        .route("/v1/wm/themes/apply", post(wm_themes_apply))
        .route("/v1/wm/widgets", get(wm_widgets))
        .route("/v1/wm/widgets/{id}/enable", post(wm_widget_enable))
        .route("/v1/wm/widgets/{id}/disable", post(wm_widget_disable))
        .route("/v1/wm/widgets/{id}/rollback", post(wm_widget_rollback))
        .route("/v1/wm/reload", post(wm_reload))
        .route("/v1/chat/completions", post(chat_completions))
}

async fn health() -> impl IntoResponse {
    Json(json!({
        "status": "ok",
        "version": "0.1.0",
        "service": "lubarchy-core"
    }))
}

async fn system_info() -> impl IntoResponse {
    Json(json!({
        "hostname": "lubarchy-box",
        "kernel": "6.14.0-arch1-1",
        "os_name": "Lubarchy OS",
        "arch": "x86_64",
        "gpu_summary": "VGA compatible controller: Sample GPU"
    }))
}

async fn system_snapshot(Json(body): Json<Value>) -> Response {
    let description = body
        .get("description")
        .and_then(Value::as_str)
        .unwrap_or_default();
    if description.is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "description cannot be empty" })),
        )
            .into_response();
    }
    let dry_run = body
        .get("dry_run")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let snapshot_id = if dry_run {
        Value::Null
    } else {
        Value::String("42".to_owned())
    };
    (
        StatusCode::OK,
        Json(json!({
            "snapshot_id": snapshot_id,
            "backend": "snapper",
            "dry_run": dry_run,
            "command": format!("snapper -c root create --print-number --description {description}")
        })),
    )
        .into_response()
}

async fn system_update(Json(body): Json<Value>) -> impl IntoResponse {
    let dry_run = body
        .get("dry_run")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let no_snapshot = body
        .get("no_snapshot")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let mut args = Vec::new();
    if dry_run {
        args.push("--dry-run");
    }
    if no_snapshot {
        args.push("--no-snapshot");
    }
    Json(json!({
        "steps": [
            {
                "tool": "lubarchy-update",
                "args": args,
                "executed": !dry_run,
                "exit_code": if dry_run { Value::Null } else { json!(0) }
            }
        ],
        "exit_code": 0
    }))
}

async fn wm_status() -> impl IntoResponse {
    Json(json!({
        "compositor": "hyprland",
        "shell": "quickshell",
        "hyprland_running": true,
        "quickshell_running": true,
        "active_theme": "midnight"
    }))
}

async fn wm_themes() -> impl IntoResponse {
    Json(json!({
        "active": "midnight",
        "available": ["midnight", "slate"]
    }))
}

async fn wm_themes_apply(Json(body): Json<Value>) -> impl IntoResponse {
    let name = body.get("name").and_then(Value::as_str).unwrap_or("midnight");
    let no_reload = body
        .get("no_reload")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    Json(json!({
        "active": name,
        "reloaded": !no_reload
    }))
}

async fn wm_widgets() -> impl IntoResponse {
    Json(json!({
        "widgets": [
            {
                "id": "lubarchy.clock",
                "name": "Clock",
                "version": "0.1.0",
                "kind": "bar-widget",
                "enabled": true,
                "source": "system",
                "path": "/usr/share/lubarchy/shell/plugins/clock/manifest.json"
            },
            {
                "id": "user.notes",
                "name": "Notes",
                "version": "0.2.0",
                "kind": "panel",
                "enabled": false,
                "source": "user",
                "path": "/home/user/.config/lubarchy/widgets/notes/manifest.json"
            }
        ]
    }))
}

async fn wm_widget_enable(Path(id): Path<String>) -> impl IntoResponse {
    Json(json!({
        "id": id,
        "enabled": true,
        "reloaded": true
    }))
}

async fn wm_widget_disable(Path(id): Path<String>) -> impl IntoResponse {
    Json(json!({
        "id": id,
        "enabled": false,
        "reloaded": true
    }))
}

async fn wm_widget_rollback(Path(id): Path<String>) -> impl IntoResponse {
    Json(json!({
        "id": id,
        "restored": true,
        "backup_used": format!("/home/user/.local/state/lubarchy/widget-backups/{id}/manifest-1.json")
    }))
}

async fn wm_reload() -> impl IntoResponse {
    Json(json!({
        "hyprland": true,
        "quickshell": true
    }))
}

async fn chat_completions(Json(body): Json<Value>) -> impl IntoResponse {
    let provider = body
        .get("provider")
        .and_then(Value::as_str)
        .unwrap_or("ollama");
    let model = body
        .get("model")
        .and_then(Value::as_str)
        .unwrap_or("default-model");
    let first_role = body
        .get("messages")
        .and_then(Value::as_array)
        .and_then(|arr| arr.first())
        .and_then(|m| m.get("role"))
        .and_then(Value::as_str)
        .unwrap_or("missing");
    let first_content = body
        .get("messages")
        .and_then(Value::as_array)
        .and_then(|arr| arr.first())
        .and_then(|m| m.get("content"))
        .and_then(Value::as_str)
        .unwrap_or("missing");
    Json(json!({
        "provider_used": provider,
        "model": model,
        "content": format!("{first_role}:{first_content}"),
        "fallback_used": false
    }))
}

#[tokio::test]
async fn client_calls_all_ipc_endpoints() -> TestResult {
    let (addr, server) = spawn_mock_server(mock_router()).await?;
    let client = LubarchyClient::new(format!("http://{addr}/"))?;
    assert_eq!(client.base_url(), format!("http://{addr}"));

    let health = client.health().await?;
    assert_eq!(health.status, "ok");
    assert_eq!(health.version, "0.1.0");
    assert_eq!(health.service, "lubarchy-core");

    let info = client.system_info().await?;
    assert_eq!(info.hostname, "lubarchy-box");
    assert_eq!(info.arch, "x86_64");

    let snap = client
        .system_snapshot(&SnapshotRequest {
            description: "pre-check".to_owned(),
            dry_run: true,
        })
        .await?;
    assert!(snap.dry_run);
    assert_eq!(snap.snapshot_id, None);
    assert_eq!(snap.backend, "snapper");
    assert!(snap.command.contains("pre-check"));

    let snap_live = client
        .system_snapshot(&SnapshotRequest {
            description: "live-snap".to_owned(),
            dry_run: false,
        })
        .await?;
    assert_eq!(snap_live.snapshot_id.as_deref(), Some("42"));

    let update = client
        .system_update(&UpdateRequest {
            dry_run: true,
            no_snapshot: true,
        })
        .await?;
    assert_eq!(update.exit_code, 0);
    assert_eq!(update.steps.len(), 1);
    assert_eq!(update.steps[0].args, vec!["--dry-run", "--no-snapshot"]);
    assert!(!update.steps[0].executed);

    let status = client.wm_status().await?;
    assert_eq!(status.compositor, "hyprland");
    assert_eq!(status.shell, "quickshell");
    assert!(status.hyprland_running);
    assert!(status.quickshell_running);
    assert_eq!(status.active_theme, "midnight");

    let themes = client.wm_themes().await?;
    assert_eq!(themes.active, "midnight");
    assert_eq!(themes.available, vec!["midnight", "slate"]);

    let applied = client
        .wm_apply_theme(&ApplyThemeRequest {
            name: "slate".to_owned(),
            no_reload: true,
        })
        .await?;
    assert_eq!(applied.active, "slate");
    assert!(!applied.reloaded);

    let widgets = client.wm_widgets().await?;
    assert_eq!(widgets.widgets.len(), 2);
    assert_eq!(widgets.widgets[0].source, WidgetSource::System);
    assert_eq!(widgets.widgets[1].source, WidgetSource::User);

    let enabled = client.wm_enable_widget("user.notes").await?;
    assert_eq!(enabled.id, "user.notes");
    assert!(enabled.enabled);
    assert!(enabled.reloaded);

    let disabled = client.wm_disable_widget("user.notes").await?;
    assert_eq!(disabled.id, "user.notes");
    assert!(!disabled.enabled);

    let rolled = client.wm_rollback_widget("user.notes").await?;
    assert_eq!(rolled.id, "user.notes");
    assert!(rolled.restored);
    assert!(rolled.backup_used.contains("user.notes"));

    let reloaded = client.wm_reload().await?;
    assert!(reloaded.hyprland);
    assert!(reloaded.quickshell);

    let mut chat_req = ChatRequest::new(vec![
        ChatMessage::user("hello"),
        ChatMessage::assistant("hi"),
    ]);
    chat_req.provider = Some("ollama".to_owned());
    chat_req.model = Some("local-small".to_owned());
    chat_req.temperature = Some(0.2);
    chat_req.max_tokens = Some(128);
    assert_eq!(chat_req.messages[0].role, Role::User);
    let chat = client.chat_completions(&chat_req).await?;
    assert_eq!(chat.provider_used, "ollama");
    assert_eq!(chat.model, "local-small");
    assert_eq!(chat.content, "user:hello");
    assert!(!chat.fallback_used);

    server.abort();
    Ok(())
}

#[tokio::test]
async fn client_maps_api_error_envelope_and_validates_inputs() -> TestResult {
    assert!(matches!(
        LubarchyClient::new("not-a-url"),
        Err(SdkError::InvalidBaseUrl(_))
    ));
    assert!(matches!(
        LubarchyClient::new("ftp://127.0.0.1:7777"),
        Err(SdkError::InvalidBaseUrl(_))
    ));

    let (addr, server) = spawn_mock_server(mock_router()).await?;
    let client = LubarchyClient::new(format!("http://{addr}"))?;

    let bad_snap = client
        .system_snapshot(&SnapshotRequest {
            description: String::new(),
            dry_run: true,
        })
        .await;
    match bad_snap {
        Err(SdkError::Api { status, message }) => {
            assert_eq!(status, 400);
            assert_eq!(message, "description cannot be empty");
        }
        other => return Err(format!("expected Api error, got {other:?}").into()),
    }

    assert!(matches!(
        client.wm_enable_widget("../escape").await,
        Err(SdkError::InvalidWidgetId(_))
    ));
    assert!(matches!(
        client.wm_disable_widget("").await,
        Err(SdkError::InvalidWidgetId(_))
    ));

    server.abort();
    Ok(())
}
