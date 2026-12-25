//! Request and response types matching the `lubarchy-core` HTTP IPC contract.

use serde::{Deserialize, Serialize};

/// Response from `GET /health`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HealthResponse {
    /// Service health indicator (typically `"ok"`).
    pub status: String,
    /// Running daemon version.
    pub version: String,
    /// Service identifier (typically `"lubarchy-core"`).
    pub service: String,
}

/// Response from `GET /v1/system/info`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SystemInfo {
    /// Host machine name.
    pub hostname: String,
    /// Kernel release string.
    pub kernel: String,
    /// Operating system display name.
    pub os_name: String,
    /// CPU architecture identifier.
    pub arch: String,
    /// Summary of detected graphics hardware.
    pub gpu_summary: String,
}

/// Request body for `POST /v1/system/snapshot`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SnapshotRequest {
    /// Human-readable description for the snapshot.
    pub description: String,
    /// When `true`, returns the planned command without creating a snapshot.
    pub dry_run: bool,
}

/// Response from `POST /v1/system/snapshot`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SnapshotResponse {
    /// Identifier of the created snapshot, or `None` on dry run.
    pub snapshot_id: Option<String>,
    /// Snapshot backend name.
    pub backend: String,
    /// Whether the request ran in dry-run mode.
    pub dry_run: bool,
    /// Command executed or planned by the daemon.
    pub command: String,
}

/// Request body for `POST /v1/system/update`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateRequest {
    /// When `true`, returns planned update steps without executing them.
    pub dry_run: bool,
    /// When `true`, skips creating a pre-update snapshot.
    pub no_snapshot: bool,
}

/// One planned or executed step within an [`UpdateResponse`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateStep {
    /// Executable or tool name.
    pub tool: String,
    /// Arguments passed to the tool.
    pub args: Vec<String>,
    /// Whether the step was actually executed.
    pub executed: bool,
    /// Process exit code, when executed.
    pub exit_code: Option<i32>,
}

/// Response from `POST /v1/system/update`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateResponse {
    /// Ordered update steps planned or executed.
    pub steps: Vec<UpdateStep>,
    /// Overall exit code of the update run.
    pub exit_code: i32,
}

/// Response from `GET /v1/wm/status`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WmStatus {
    /// Active compositor name.
    pub compositor: String,
    /// Active desktop shell name.
    pub shell: String,
    /// Whether Hyprland IPC is currently reachable.
    pub hyprland_running: bool,
    /// Whether Quickshell is currently running.
    pub quickshell_running: bool,
    /// Currently active theme name.
    pub active_theme: String,
}

/// Response from `GET /v1/wm/themes`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThemesResponse {
    /// Currently active theme name.
    pub active: String,
    /// List of available theme names.
    pub available: Vec<String>,
}

/// Request body for `POST /v1/wm/themes/apply`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApplyThemeRequest {
    /// Theme name to activate.
    pub name: String,
    /// When `true`, writes theme assets without reloading the compositor.
    pub no_reload: bool,
}

/// Response from `POST /v1/wm/themes/apply`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApplyThemeResponse {
    /// Name of the newly active theme.
    pub active: String,
    /// Whether the compositor was reloaded after applying the theme.
    pub reloaded: bool,
}

/// Source directory classification for a shell widget.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum WidgetSource {
    /// Read-only system widget.
    System,
    /// Writable user-installed widget.
    User,
}

/// Metadata entry for an installed widget.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WidgetEntry {
    /// Unique widget identifier.
    pub id: String,
    /// Display name.
    pub name: String,
    /// Semantic version string.
    pub version: String,
    /// Widget kind classification.
    pub kind: String,
    /// Whether the widget is currently enabled.
    pub enabled: bool,
    /// Whether the widget belongs to system or user scope.
    pub source: WidgetSource,
    /// Path to the widget manifest file.
    pub path: String,
}

/// Response from `GET /v1/wm/widgets`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WidgetsResponse {
    /// Discovered widgets sorted by identifier.
    pub widgets: Vec<WidgetEntry>,
}

/// Response from `POST /v1/wm/widgets/{id}/enable` and `disable`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WidgetToggleResponse {
    /// Widget identifier that was updated.
    pub id: String,
    /// Resulting enabled state.
    pub enabled: bool,
    /// Whether the compositor reloaded after toggling the widget.
    pub reloaded: bool,
}

/// Response from `POST /v1/wm/widgets/{id}/rollback`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WidgetRollbackResponse {
    /// Widget identifier that was rolled back.
    pub id: String,
    /// Whether a backup was restored.
    pub restored: bool,
    /// Backup file path used for restoration.
    pub backup_used: String,
}

/// Response from `POST /v1/wm/reload`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReloadResponse {
    /// Whether Hyprland reload succeeded.
    pub hyprland: bool,
    /// Whether Quickshell is running after reload.
    pub quickshell: bool,
}

/// Conversation message role for chat completions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    /// System instruction message.
    System,
    /// User prompt message.
    User,
    /// Assistant response message.
    Assistant,
}

/// Single message in a [`ChatRequest`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChatMessage {
    /// Speaker role.
    pub role: Role,
    /// Message text content.
    pub content: String,
}

impl ChatMessage {
    /// Creates a system message.
    pub fn system(content: impl Into<String>) -> Self {
        Self {
            role: Role::System,
            content: content.into(),
        }
    }

    /// Creates a user message.
    pub fn user(content: impl Into<String>) -> Self {
        Self {
            role: Role::User,
            content: content.into(),
        }
    }

    /// Creates an assistant message.
    pub fn assistant(content: impl Into<String>) -> Self {
        Self {
            role: Role::Assistant,
            content: content.into(),
        }
    }
}

/// Request body for `POST /v1/chat/completions`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChatRequest {
    /// Optional provider identifier override.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provider: Option<String>,
    /// Optional model identifier override.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    /// Ordered conversation messages.
    pub messages: Vec<ChatMessage>,
    /// Optional sampling temperature.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub temperature: Option<f32>,
    /// Optional output token limit.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_tokens: Option<u32>,
}

impl ChatRequest {
    /// Creates a chat completion request using daemon defaults for optional parameters.
    pub fn new(messages: Vec<ChatMessage>) -> Self {
        Self {
            provider: None,
            model: None,
            messages,
            temperature: None,
            max_tokens: None,
        }
    }
}

/// Response from `POST /v1/chat/completions`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChatResponse {
    /// Provider that fulfilled the request.
    pub provider_used: String,
    /// Model name used to generate the response.
    pub model: String,
    /// Generated response text.
    pub content: String,
    /// Whether the router fell back to a secondary provider.
    pub fallback_used: bool,
}
