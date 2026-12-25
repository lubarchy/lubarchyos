export const DEFAULT_LUBARCHY_CORE_URL = "http://127.0.0.1:7777";

export interface LubarchyClientOptions {
  /** Base URL for lubarchy-core HTTP IPC. Defaults to LUBARCHY_CORE_URL or http://127.0.0.1:7777. */
  baseUrl?: string;
  /** Optional custom fetch implementation. Defaults to globalThis.fetch. */
  fetch?: typeof globalThis.fetch;
  /** Optional default headers merged into every request. */
  headers?: Record<string, string>;
  /** Optional per-request timeout in milliseconds (applies to non-streaming requests). */
  timeoutMs?: number;
}

export interface ApiErrorPayload {
  error: string;
}

export interface HealthResponse {
  status: string;
  version: string;
  service: string;
}

export interface SystemInfo {
  hostname: string;
  kernel: string;
  os_name: string;
  arch: string;
  gpu_summary: string;
}

export interface SnapshotRequest {
  description: string;
  dry_run?: boolean;
}

export interface SnapshotResponse {
  snapshot_id: string | null;
  backend: string;
  dry_run: boolean;
  command: string;
}

export interface UpdateRequest {
  dry_run?: boolean;
  no_snapshot?: boolean;
}

export interface UpdateStep {
  tool: string;
  args: string[];
  executed: boolean;
  exit_code: number | null;
}

export interface UpdateResponse {
  steps: UpdateStep[];
  exit_code: number;
}

export interface WmStatus {
  compositor: string;
  shell: string;
  hyprland_running: boolean;
  quickshell_running: boolean;
  active_theme: string;
}

export interface ThemesResponse {
  active: string;
  available: string[];
}

export interface ApplyThemeRequest {
  name: string;
  no_reload?: boolean;
}

export interface ApplyThemeResponse {
  active: string;
  reloaded: boolean;
}

export type WidgetSource = "system" | "user";

export interface WidgetEntry {
  id: string;
  name: string;
  version: string;
  kind: string;
  enabled: boolean;
  source: WidgetSource;
  path: string;
}

export interface WidgetsResponse {
  widgets: WidgetEntry[];
}

export interface WidgetToggleResponse {
  id: string;
  enabled: boolean;
  reloaded: boolean;
}

export interface WidgetRollbackResponse {
  id: string;
  restored: boolean;
  backup_used: string;
}

export interface ReloadResponse {
  hyprland: boolean;
  quickshell: boolean;
}

export type ProviderKind =
  | "google_genai"
  | "anthropic_compat"
  | "openai_compat"
  | "ollama"
  | "lm_studio";

export type ChatRole = "system" | "user" | "assistant";

export interface ChatMessage {
  role: ChatRole;
  content: string;
}

export interface ChatRequest {
  provider?: ProviderKind;
  model?: string;
  messages: ChatMessage[];
  temperature?: number;
  max_tokens?: number;
}

export interface ChatResponse {
  provider_used: ProviderKind;
  model: string;
  content: string;
  fallback_used: boolean;
}

export interface ChatStreamChunk {
  delta: string;
  done: boolean;
  provider_used?: ProviderKind;
}
