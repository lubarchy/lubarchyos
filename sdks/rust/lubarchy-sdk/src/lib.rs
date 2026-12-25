//! Standalone Rust client SDK for the local `lubarchy-core` HTTP IPC daemon.

pub mod client;
pub mod error;
pub mod types;

pub use client::{DEFAULT_BASE_URL, LubarchyClient};
pub use error::{Result, SdkError};
pub use types::{
    ApplyThemeRequest, ApplyThemeResponse, ChatMessage, ChatRequest, ChatResponse, HealthResponse,
    ReloadResponse, Role, SnapshotRequest, SnapshotResponse, SystemInfo, ThemesResponse,
    UpdateRequest, UpdateResponse, UpdateStep, WidgetEntry, WidgetRollbackResponse, WidgetSource,
    WidgetToggleResponse, WidgetsResponse, WmStatus,
};
