use std::net::SocketAddr;
use std::path::PathBuf;
use std::process::Command;

use anyhow::{Context, bail};
use clap::{Parser, Subcommand};
use lubarchy_ai::{ChatRequest, Message};
use lubarchy_cli::mcp;
use lubarchy_cli::server::{AppState, build_router};
use lubarchy_sys::{SystemInfo, create_snapshot, detect_gpu, update_all};
use tokio::net::TcpListener;
use tracing::info;

#[derive(Debug, Parser)]
#[command(name = "lubarchy", version, about = "Unified CLI, HTTP IPC daemon, and MCP server for Lubarchy OS")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Debug, Subcommand)]
enum Commands {
    /// Start the local HTTP IPC API server (default: 127.0.0.1:7777)
    Serve {
        #[arg(long, default_value = "127.0.0.1:7777")]
        bind: String,
    },
    /// Run the stdio JSON-RPC 2.0 MCP server
    Mcp {
        #[arg(long)]
        serve: bool,
    },
    /// Scaffold a project or theme using templates/lubarchy-new.sh
    New {
        kind: String,
        name: String,
        #[arg(long)]
        output_dir: Option<PathBuf>,
    },
    /// Manage Hyprland Lua and Quickshell themes/plugins
    Wm {
        #[command(subcommand)]
        action: WmAction,
    },
    /// System inspection, GPU setup, snapshots, and updates
    Sys {
        #[command(subcommand)]
        action: SysAction,
    },
    /// Send a prompt through the provider-agnostic router
    Chat {
        prompt: String,
    },
}

#[derive(Debug, Subcommand)]
enum WmAction {
    Status,
    Themes,
    ThemeSet {
        name: String,
        #[arg(long)]
        no_reload: bool,
    },
    Widgets,
    WidgetEnable {
        id: String,
    },
    WidgetDisable {
        id: String,
    },
    WidgetRollback {
        id: String,
    },
    Reload,
}

#[derive(Debug, Subcommand)]
enum SysAction {
    Info,
    Snapshot {
        description: String,
        #[arg(long)]
        dry_run: bool,
    },
    Update {
        #[arg(long)]
        dry_run: bool,
        #[arg(long)]
        no_snapshot: bool,
    },
    Gpu {
        #[arg(long)]
        env_only: bool,
        #[arg(long)]
        dry_run: bool,
    },
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("warn")),
        )
        .with_writer(std::io::stderr)
        .init();

    let cli = Cli::parse();
    match cli.command {
        Commands::Serve { bind } => {
            let state = AppState::from_env().context("failed to initialize app state")?;
            let addr: SocketAddr = bind
                .parse()
                .with_context(|| format!("invalid bind address '{bind}'"))?;
            let listener = TcpListener::bind(addr)
                .await
                .with_context(|| format!("failed to bind {addr}"))?;
            info!(%addr, "lubarchy-core HTTP IPC server listening");
            axum::serve(listener, build_router(state)).await?;
        }
        Commands::Mcp { serve } => {
            if !serve {
                bail!("use `lubarchy mcp --serve` to start the stdio MCP server");
            }
            let state = AppState::from_env().context("failed to initialize app state")?;
            mcp::serve_stdio(state).await?;
        }
        Commands::New {
            kind,
            name,
            output_dir,
        } => {
            let script = locate_new_script()?;
            let mut cmd = Command::new(&script);
            cmd.arg(&kind).arg(&name);
            if let Some(dir) = output_dir {
                cmd.arg("--output-dir").arg(dir);
            }
            let status = cmd
                .status()
                .with_context(|| format!("failed to invoke {}", script.display()))?;
            if !status.success() {
                bail!("lubarchy-new exited with status {status}");
            }
        }
        Commands::Wm { action } => {
            let state = AppState::from_env().context("failed to initialize app state")?;
            match action {
                WmAction::Status => println!("{}", serde_json::to_string_pretty(&state.wm.status().await)?),
                WmAction::Themes => println!(
                    "{}",
                    serde_json::to_string_pretty(&serde_json::json!({
                        "active": state.wm.themes.active_name(),
                        "available": state.wm.themes.list()?,
                    }))?
                ),
                WmAction::ThemeSet { name, no_reload } => {
                    let spec = state.wm.themes.apply(&name)?;
                    let reloaded = if no_reload {
                        false
                    } else {
                        state.wm.ipc.reload().await.is_ok()
                    };
                    println!(
                        "{}",
                        serde_json::to_string_pretty(&serde_json::json!({
                            "active": spec.name,
                            "reloaded": reloaded,
                        }))?
                    );
                }
                WmAction::Widgets => println!("{}", serde_json::to_string_pretty(&state.wm.widgets.list()?)?),
                WmAction::WidgetEnable { id } => {
                    println!("{}", serde_json::to_string_pretty(&state.wm.widgets.set_enabled(&id, true)?)?);
                }
                WmAction::WidgetDisable { id } => {
                    println!("{}", serde_json::to_string_pretty(&state.wm.widgets.set_enabled(&id, false)?)?);
                }
                WmAction::WidgetRollback { id } => {
                    println!("{}", serde_json::to_string_pretty(&state.wm.widgets.rollback(&id)?)?);
                }
                WmAction::Reload => println!("{}", serde_json::to_string_pretty(&state.wm.reload().await)?),
            }
        }
        Commands::Sys { action } => match action {
            SysAction::Info => println!("{}", serde_json::to_string_pretty(&SystemInfo::collect().await)?),
            SysAction::Snapshot {
                description,
                dry_run,
            } => println!("{}", serde_json::to_string_pretty(&create_snapshot(&description, dry_run).await?)?),
            SysAction::Update {
                dry_run,
                no_snapshot,
            } => println!("{}", serde_json::to_string_pretty(&update_all(dry_run, no_snapshot).await?)?),
            SysAction::Gpu { env_only, dry_run } => {
                println!("{}", serde_json::to_string_pretty(&detect_gpu(env_only, dry_run).await?)?);
            }
        },
        Commands::Chat { prompt } => {
            let state = AppState::from_env().context("failed to initialize app state")?;
            let resp = state
                .ai
                .chat(&ChatRequest {
                    provider: None,
                    model: None,
                    messages: vec![Message::user(prompt)],
                    temperature: None,
                    max_tokens: None,
                })
                .await?;
            println!("{}", resp.content);
        }
    }

    Ok(())
}

fn locate_new_script() -> anyhow::Result<PathBuf> {
    for candidate in [
        PathBuf::from("/usr/local/bin/lubarchy-new"),
        PathBuf::from("/usr/share/lubarchy/templates/lubarchy-new.sh"),
        PathBuf::from("templates/lubarchy-new.sh"),
    ] {
        if candidate.is_file() {
            return Ok(candidate);
        }
    }
    bail!("could not locate lubarchy-new.sh")
}
