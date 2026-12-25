//! Async HTTP client for the local `lubarchy-core` IPC daemon.

use reqwest::{Client, RequestBuilder, Url};
use serde::Deserialize;
use serde::de::DeserializeOwned;

use crate::error::{Result, SdkError};
use crate::types::{
    ApplyThemeRequest, ApplyThemeResponse, ChatRequest, ChatResponse, HealthResponse,
    ReloadResponse, SnapshotRequest, SnapshotResponse, SystemInfo, ThemesResponse, UpdateRequest,
    UpdateResponse, WidgetRollbackResponse, WidgetToggleResponse, WidgetsResponse, WmStatus,
};

/// Default base URL for the local `lubarchy-core` HTTP IPC daemon.
pub const DEFAULT_BASE_URL: &str = "http://127.0.0.1:7777";

#[derive(Debug, Deserialize)]
struct ErrorEnvelope {
    error: String,
}

/// Thin async client targeting the `lubarchy-core` HTTP IPC API.
#[derive(Debug, Clone)]
pub struct LubarchyClient {
    base_url: String,
    http: Client,
}

impl LubarchyClient {
    /// Creates a client targeting `base_url` with a default HTTP client.
    pub fn new(base_url: impl Into<String>) -> Result<Self> {
        let http = Client::builder().build()?;
        Self::with_http_client(base_url, http)
    }

    /// Creates a client targeting [`DEFAULT_BASE_URL`].
    pub fn default_local() -> Result<Self> {
        Self::new(DEFAULT_BASE_URL)
    }

    /// Creates a client with a caller-supplied [`reqwest::Client`].
    pub fn with_http_client(base_url: impl Into<String>, http: Client) -> Result<Self> {
        let raw = base_url.into();
        let trimmed = raw.trim().trim_end_matches('/');
        let parsed = Url::parse(trimmed).map_err(|_| SdkError::InvalidBaseUrl(raw.clone()))?;
        if !matches!(parsed.scheme(), "http" | "https") || parsed.host_str().is_none() {
            return Err(SdkError::InvalidBaseUrl(raw));
        }
        Ok(Self {
            base_url: trimmed.to_owned(),
            http,
        })
    }

    /// Returns the normalized base URL without a trailing slash.
    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    /// Calls `GET /health`.
    pub async fn health(&self) -> Result<HealthResponse> {
        self.send_json(self.http.get(self.url("/health"))).await
    }

    /// Calls `GET /v1/system/info`.
    pub async fn system_info(&self) -> Result<SystemInfo> {
        self.send_json(self.http.get(self.url("/v1/system/info")))
            .await
    }

    /// Calls `POST /v1/system/snapshot`.
    pub async fn system_snapshot(&self, req: &SnapshotRequest) -> Result<SnapshotResponse> {
        self.send_json(self.http.post(self.url("/v1/system/snapshot")).json(req))
            .await
    }

    /// Calls `POST /v1/system/update`.
    pub async fn system_update(&self, req: &UpdateRequest) -> Result<UpdateResponse> {
        self.send_json(self.http.post(self.url("/v1/system/update")).json(req))
            .await
    }

    /// Calls `GET /v1/wm/status`.
    pub async fn wm_status(&self) -> Result<WmStatus> {
        self.send_json(self.http.get(self.url("/v1/wm/status")))
            .await
    }

    /// Calls `GET /v1/wm/themes`.
    pub async fn wm_themes(&self) -> Result<ThemesResponse> {
        self.send_json(self.http.get(self.url("/v1/wm/themes")))
            .await
    }

    /// Calls `POST /v1/wm/themes/apply`.
    pub async fn wm_apply_theme(&self, req: &ApplyThemeRequest) -> Result<ApplyThemeResponse> {
        self.send_json(self.http.post(self.url("/v1/wm/themes/apply")).json(req))
            .await
    }

    /// Calls `GET /v1/wm/widgets`.
    pub async fn wm_widgets(&self) -> Result<WidgetsResponse> {
        self.send_json(self.http.get(self.url("/v1/wm/widgets")))
            .await
    }

    /// Calls `POST /v1/wm/widgets/{id}/enable`.
    pub async fn wm_enable_widget(&self, id: &str) -> Result<WidgetToggleResponse> {
        validate_widget_id(id)?;
        let path = format!("/v1/wm/widgets/{id}/enable");
        self.send_json(self.http.post(self.url(&path))).await
    }

    /// Calls `POST /v1/wm/widgets/{id}/disable`.
    pub async fn wm_disable_widget(&self, id: &str) -> Result<WidgetToggleResponse> {
        validate_widget_id(id)?;
        let path = format!("/v1/wm/widgets/{id}/disable");
        self.send_json(self.http.post(self.url(&path))).await
    }

    /// Calls `POST /v1/wm/widgets/{id}/rollback`.
    pub async fn wm_rollback_widget(&self, id: &str) -> Result<WidgetRollbackResponse> {
        validate_widget_id(id)?;
        let path = format!("/v1/wm/widgets/{id}/rollback");
        self.send_json(self.http.post(self.url(&path))).await
    }

    /// Calls `POST /v1/wm/reload`.
    pub async fn wm_reload(&self) -> Result<ReloadResponse> {
        self.send_json(self.http.post(self.url("/v1/wm/reload")))
            .await
    }

    /// Calls `POST /v1/chat/completions`.
    pub async fn chat_completions(&self, req: &ChatRequest) -> Result<ChatResponse> {
        self.send_json(self.http.post(self.url("/v1/chat/completions")).json(req))
            .await
    }

    fn url(&self, path: &str) -> String {
        format!("{}{path}", self.base_url)
    }

    async fn send_json<T: DeserializeOwned>(&self, req: RequestBuilder) -> Result<T> {
        let resp = req.send().await?;
        let status = resp.status();
        let body = resp.text().await?;
        if !status.is_success() {
            let message = serde_json::from_str::<ErrorEnvelope>(&body)
                .map(|env| env.error)
                .unwrap_or_else(|_| {
                    let trimmed = body.trim();
                    if trimmed.is_empty() {
                        status
                            .canonical_reason()
                            .unwrap_or("request failed")
                            .to_owned()
                    } else {
                        trimmed.to_owned()
                    }
                });
            return Err(SdkError::Api {
                status: status.as_u16(),
                message,
            });
        }
        serde_json::from_str(&body).map_err(|source| SdkError::Deserialize { source, body })
    }
}

fn validate_widget_id(id: &str) -> Result<()> {
    let valid = !id.is_empty()
        && !id.contains("..")
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'));
    if valid {
        Ok(())
    } else {
        Err(SdkError::InvalidWidgetId(id.to_owned()))
    }
}
