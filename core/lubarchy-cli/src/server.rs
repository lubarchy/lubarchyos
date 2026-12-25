use std::convert::Infallible;
use std::sync::Arc;

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use futures_util::StreamExt;
use lubarchy_ai::{AiRouter, ChatRequest};
use lubarchy_sys::{SystemInfo, create_snapshot, update_all};
use lubarchy_wm::WmManager;
use serde::{Deserialize, Serialize};
use serde_json::json;
use tower_http::cors::{Any, CorsLayer};

/// Shared application state wired into the local HTTP IPC router.
#[derive(Clone)]
pub struct AppState {
    pub ai: Arc<AiRouter>,
    pub wm: Arc<WmManager>,
}

impl AppState {
    pub fn from_env() -> Result<Self, lubarchy_ai::AiError> {
        Ok(Self {
            ai: Arc::new(AiRouter::from_env()?),
            wm: Arc::new(WmManager::from_env()),
        })
    }
}

/// Builds the Axum router matching the Lubarchy OS HTTP IPC contract (`127.0.0.1:7777`).
pub fn build_router(state: AppState) -> Router {
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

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
        .route("/v1/chat/stream", post(chat_stream))
        .layer(cors)
        .with_state(state)
}

fn json_error(status: StatusCode, message: impl Into<String>) -> Response {
    (status, Json(json!({ "error": message.into() }))).into_response()
}

async fn health() -> impl IntoResponse {
    Json(json!({
        "status": "ok",
        "version": env!("CARGO_PKG_VERSION"),
        "service": "lubarchy-core",
    }))
}

async fn system_info() -> impl IntoResponse {
    Json(SystemInfo::collect().await)
}

#[derive(Debug, Deserialize)]
struct SnapshotBody {
    description: String,
    #[serde(default)]
    dry_run: bool,
}

async fn system_snapshot(Json(body): Json<SnapshotBody>) -> Response {
    match create_snapshot(&body.description, body.dry_run).await {
        Ok(res) => (StatusCode::OK, Json(res)).into_response(),
        Err(err) => json_error(StatusCode::BAD_REQUEST, err.to_string()),
    }
}

#[derive(Debug, Deserialize)]
struct UpdateBody {
    #[serde(default)]
    dry_run: bool,
    #[serde(default)]
    no_snapshot: bool,
}

async fn system_update(Json(body): Json<UpdateBody>) -> Response {
    match update_all(body.dry_run, body.no_snapshot).await {
        Ok(res) => (StatusCode::OK, Json(res)).into_response(),
        Err(err) => json_error(StatusCode::INTERNAL_SERVER_ERROR, err.to_string()),
    }
}

async fn wm_status(State(state): State<AppState>) -> impl IntoResponse {
    Json(state.wm.status().await)
}

#[derive(Debug, Serialize)]
struct ThemesListResponse {
    active: String,
    available: Vec<String>,
}

async fn wm_themes(State(state): State<AppState>) -> Response {
    match state.wm.themes.list() {
        Ok(available) => (
            StatusCode::OK,
            Json(ThemesListResponse {
                active: state.wm.themes.active_name(),
                available,
            }),
        )
            .into_response(),
        Err(err) => json_error(StatusCode::INTERNAL_SERVER_ERROR, err.to_string()),
    }
}

#[derive(Debug, Deserialize)]
struct ApplyThemeBody {
    name: String,
    #[serde(default)]
    no_reload: bool,
}

async fn wm_themes_apply(
    State(state): State<AppState>,
    Json(body): Json<ApplyThemeBody>,
) -> Response {
    match state.wm.themes.apply(&body.name) {
        Ok(spec) => {
            let reloaded = if body.no_reload {
                false
            } else {
                state.wm.ipc.reload().await.is_ok()
            };
            (
                StatusCode::OK,
                Json(json!({
                    "active": spec.name,
                    "reloaded": reloaded,
                })),
            )
                .into_response()
        }
        Err(err) => json_error(StatusCode::BAD_REQUEST, err.to_string()),
    }
}

async fn wm_widgets(State(state): State<AppState>) -> Response {
    match state.wm.widgets.list() {
        Ok(widgets) => (StatusCode::OK, Json(json!({ "widgets": widgets }))).into_response(),
        Err(err) => json_error(StatusCode::INTERNAL_SERVER_ERROR, err.to_string()),
    }
}

async fn wm_widget_enable(State(state): State<AppState>, Path(id): Path<String>) -> Response {
    toggle_widget(state, &id, true).await
}

async fn wm_widget_disable(State(state): State<AppState>, Path(id): Path<String>) -> Response {
    toggle_widget(state, &id, false).await
}

async fn toggle_widget(state: AppState, id: &str, enabled: bool) -> Response {
    match state.wm.widgets.set_enabled(id, enabled) {
        Ok(entry) => {
            let reloaded = state.wm.reload().await.hyprland;
            (
                StatusCode::OK,
                Json(json!({
                    "id": entry.id,
                    "enabled": entry.enabled,
                    "reloaded": reloaded,
                })),
            )
                .into_response()
        }
        Err(err) => json_error(StatusCode::BAD_REQUEST, err.to_string()),
    }
}

async fn wm_widget_rollback(State(state): State<AppState>, Path(id): Path<String>) -> Response {
    match state.wm.widgets.rollback(&id) {
        Ok(res) => (StatusCode::OK, Json(res)).into_response(),
        Err(err) => json_error(StatusCode::BAD_REQUEST, err.to_string()),
    }
}

async fn wm_reload(State(state): State<AppState>) -> impl IntoResponse {
    Json(state.wm.reload().await)
}

async fn chat_completions(
    State(state): State<AppState>,
    Json(req): Json<ChatRequest>,
) -> Response {
    match state.ai.chat(&req).await {
        Ok(resp) => (StatusCode::OK, Json(resp)).into_response(),
        Err(err) => json_error(StatusCode::BAD_GATEWAY, err.to_string()),
    }
}

async fn chat_stream(State(state): State<AppState>, Json(req): Json<ChatRequest>) -> Response {
    match state.ai.stream_chat(&req).await {
        Ok((_used, stream)) => {
            let sse_stream = stream.map(|item| {
                let data = match item {
                    Ok(chunk) => serde_json::to_string(&chunk)
                        .unwrap_or_else(|_| r#"{"delta":"","done":true}"#.to_owned()),
                    Err(err) => json!({ "error": err.to_string(), "done": true }).to_string(),
                };
                Ok::<Event, Infallible>(Event::default().data(data))
            });
            Sse::new(sse_stream)
                .keep_alive(KeepAlive::default())
                .into_response()
        }
        Err(err) => json_error(StatusCode::BAD_GATEWAY, err.to_string()),
    }
}
