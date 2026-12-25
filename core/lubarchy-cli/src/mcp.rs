use lubarchy_ai::{ChatRequest, Message};
use lubarchy_sys::{SystemInfo, create_snapshot};
use serde_json::{Value, json};
use tokio::io::{self, AsyncBufReadExt, AsyncWriteExt, BufReader};

use crate::server::AppState;

const PROTOCOL_VERSION: &str = "2024-11-05";

/// Runs a newline-delimited JSON-RPC 2.0 MCP server over stdio.
pub async fn serve_stdio(state: AppState) -> anyhow::Result<()> {
    let stdin = BufReader::new(io::stdin());
    let mut lines = stdin.lines();
    let mut stdout = io::stdout();

    while let Some(line) = lines.next_line().await? {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let req: Value = match serde_json::from_str(trimmed) {
            Ok(v) => v,
            Err(err) => {
                write_json(
                    &mut stdout,
                    &json!({
                        "jsonrpc": "2.0",
                        "id": Value::Null,
                        "error": { "code": -32700, "message": format!("Parse error: {err}") }
                    }),
                )
                .await?;
                continue;
            }
        };

        let id = req.get("id").cloned();
        let method = req
            .get("method")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let params = req.get("params").cloned().unwrap_or_else(|| json!({}));

        // Notifications carry no `id` and expect no response.
        let Some(id_val) = id else {
            continue;
        };

        let response = match method {
            "initialize" => json!({
                "jsonrpc": "2.0",
                "id": id_val,
                "result": {
                    "protocolVersion": PROTOCOL_VERSION,
                    "capabilities": { "tools": {} },
                    "serverInfo": {
                        "name": "lubarchy-core",
                        "version": env!("CARGO_PKG_VERSION"),
                    }
                }
            }),
            "ping" => json!({
                "jsonrpc": "2.0",
                "id": id_val,
                "result": {}
            }),
            "tools/list" => json!({
                "jsonrpc": "2.0",
                "id": id_val,
                "result": { "tools": tool_definitions() }
            }),
            "tools/call" => handle_tool_call(&state, id_val, &params).await,
            other => json!({
                "jsonrpc": "2.0",
                "id": id_val,
                "error": { "code": -32601, "message": format!("Method not found: {other}") }
            }),
        };

        write_json(&mut stdout, &response).await?;
    }

    Ok(())
}

async fn write_json(stdout: &mut io::Stdout, value: &Value) -> anyhow::Result<()> {
    let encoded = serde_json::to_string(value)?;
    stdout.write_all(encoded.as_bytes()).await?;
    stdout.write_all(b"\n").await?;
    stdout.flush().await?;
    Ok(())
}

fn tool_definitions() -> Value {
    json!([
        {
            "name": "system_info",
            "description": "Collect host OS, kernel, architecture, and GPU summary.",
            "inputSchema": { "type": "object", "properties": {} }
        },
        {
            "name": "wm_status",
            "description": "Return Hyprland and Quickshell runtime status and active theme.",
            "inputSchema": { "type": "object", "properties": {} }
        },
        {
            "name": "theme_list",
            "description": "List available Lubarchy themes and the currently active theme.",
            "inputSchema": { "type": "object", "properties": {} }
        },
        {
            "name": "theme_set",
            "description": "Apply a Lubarchy theme across Hyprland Lua, Quickshell, terminal, and GTK.",
            "inputSchema": {
                "type": "object",
                "required": ["name"],
                "properties": {
                    "name": { "type": "string" },
                    "no_reload": { "type": "boolean" }
                }
            }
        },
        {
            "name": "widget_list",
            "description": "List Quickshell plugins across system and user directories.",
            "inputSchema": { "type": "object", "properties": {} }
        },
        {
            "name": "widget_toggle",
            "description": "Enable or disable a user Quickshell plugin manifest with backup.",
            "inputSchema": {
                "type": "object",
                "required": ["id", "enabled"],
                "properties": {
                    "id": { "type": "string" },
                    "enabled": { "type": "boolean" }
                }
            }
        },
        {
            "name": "widget_rollback",
            "description": "Restore the latest backup manifest for a user Quickshell plugin.",
            "inputSchema": {
                "type": "object",
                "required": ["id"],
                "properties": {
                    "id": { "type": "string" }
                }
            }
        },
        {
            "name": "snapshot_create",
            "description": "Create or dry-run a Btrfs/Snapper root snapshot.",
            "inputSchema": {
                "type": "object",
                "required": ["description"],
                "properties": {
                    "description": { "type": "string" },
                    "dry_run": { "type": "boolean" }
                }
            }
        },
        {
            "name": "chat_complete",
            "description": "Send a prompt through the provider-agnostic lubarchy-ai router.",
            "inputSchema": {
                "type": "object",
                "required": ["prompt"],
                "properties": {
                    "prompt": { "type": "string" }
                }
            }
        }
    ])
}

async fn handle_tool_call(state: &AppState, id: Value, params: &Value) -> Value {
    let name = params
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let args = params.get("arguments").cloned().unwrap_or_else(|| json!({}));

    let result: Result<Value, String> = match name {
        "system_info" => serde_json::to_value(SystemInfo::collect().await).map_err(|e| e.to_string()),
        "wm_status" => serde_json::to_value(state.wm.status().await).map_err(|e| e.to_string()),
        "theme_list" => state
            .wm
            .themes
            .list()
            .map(|available| {
                json!({
                    "active": state.wm.themes.active_name(),
                    "available": available,
                })
            })
            .map_err(|e| e.to_string()),
        "theme_set" => {
            let theme = args.get("name").and_then(Value::as_str).unwrap_or_default();
            let no_reload = args
                .get("no_reload")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            match state.wm.themes.apply(theme) {
                Ok(spec) => {
                    let reloaded = if no_reload {
                        false
                    } else {
                        state.wm.ipc.reload().await.is_ok()
                    };
                    Ok(json!({ "active": spec.name, "reloaded": reloaded }))
                }
                Err(e) => Err(e.to_string()),
            }
        }
        "widget_list" => state
            .wm
            .widgets
            .list()
            .map(|widgets| json!({ "widgets": widgets }))
            .map_err(|e| e.to_string()),
        "widget_toggle" => {
            let wid = args.get("id").and_then(Value::as_str).unwrap_or_default();
            let enabled = args.get("enabled").and_then(Value::as_bool).unwrap_or(true);
            state
                .wm
                .widgets
                .set_enabled(wid, enabled)
                .and_then(|e| serde_json::to_value(e).map_err(Into::into))
                .map_err(|e| e.to_string())
        }
        "widget_rollback" => {
            let wid = args.get("id").and_then(Value::as_str).unwrap_or_default();
            state
                .wm
                .widgets
                .rollback(wid)
                .and_then(|r| serde_json::to_value(r).map_err(Into::into))
                .map_err(|e| e.to_string())
        }
        "snapshot_create" => {
            let desc = args
                .get("description")
                .and_then(Value::as_str)
                .unwrap_or_default();
            let dry_run = args.get("dry_run").and_then(Value::as_bool).unwrap_or(true);
            create_snapshot(desc, dry_run)
                .await
                .and_then(|r| serde_json::to_value(r).map_err(|e| lubarchy_sys::SysError::InvalidDescription(e.to_string())))
                .map_err(|e| e.to_string())
        }
        "chat_complete" => {
            let prompt = args
                .get("prompt")
                .and_then(Value::as_str)
                .unwrap_or_default();
            state
                .ai
                .chat(&ChatRequest {
                    provider: None,
                    model: None,
                    messages: vec![Message::user(prompt)],
                    temperature: None,
                    max_tokens: None,
                })
                .await
                .map(|r| serde_json::to_value(r).unwrap_or_else(|_| json!({})))
                .map_err(|e| e.to_string())
        }
        other => Err(format!("Unknown tool: {other}")),
    };

    match result {
        Ok(val) => json!({
            "jsonrpc": "2.0",
            "id": id,
            "result": {
                "content": [{ "type": "text", "text": serde_json::to_string_pretty(&val).unwrap_or_else(|_| val.to_string()) }],
                "isError": false
            }
        }),
        Err(msg) => json!({
            "jsonrpc": "2.0",
            "id": id,
            "result": {
                "content": [{ "type": "text", "text": msg }],
                "isError": true
            }
        }),
    }
}
