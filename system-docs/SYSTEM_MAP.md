# Lubarchy OS — System Architecture Map

## Directory Separation (Update-Safe)

| Path | Ownership / Mode | Purpose |
|---|---|---|
| `/usr/share/lubarchy/` | `root:root` (read-only) | System defaults updated only by OS releases: `SYSTEM_MAP.md`, `schemas/`, `skills/`, `default/hypr/`, `shell/`, `themes/`, `templates/`, `mcp_config.json`. |
| `~/.config/lubarchy/` | user (writable) | Persistent user extensions never overwritten by OS updates: `overrides/hypr/`, `widgets/`, `themes/`, `hooks/theme-set.d/`, `shell.json`. |
| `~/.config/lubarchy/themes/active/` | user (generated) | Active rendered theme targets: `theme.json`, `colors.toml`, `theme.name`, `hyprland.lua`, `ghostty.conf`, `fuzzel.ini`, `mako.conf`, `gtk.css`. |
| `~/.local/state/lubarchy/widget-backups/` | user (state) | Timestamped `manifest.json` backups created automatically before every widget enable/disable change. |

## Binaries (`/usr/local/bin/`)

- `lubarchy` — Rust core CLI, local HTTP IPC daemon (`http://127.0.0.1:7777`), and stdio JSON-RPC 2.0 MCP server (`lubarchy mcp --serve`).
- `lubarchy-new` — Wrapper delegating to `/usr/share/lubarchy/templates/lubarchy-new.sh` (`rust`, `nestjs`, `next`, `dotnet`, `theme`).
- `lubarchy-theme-set` — Single-source-of-truth theme switcher (`<name>|--next|--list|--current`).
- `lubarchy-update` — Unified updater (`pacman -Syu`, optional `yay -Sua`, `mise upgrade`) with Snapper pre/post Btrfs snapshots.
- `lubarchy-gpu-detect.sh` — Automatic GPU setup (NVIDIA `nvidia-open-dkms` + Early KMS, AMD, Intel/Arc, VM software fallback).
- `hexstrike` — Hardened Podman wrapper for `localhost/lubarchy/hexstrike:latest` (manual `[y/N]` gate unless `LUBARCHY_AUTO_APPROVE=1`).
- `rea` — Hardened Podman wrapper for `localhost/lubarchy/rea:latest` (`--network=none`, `--read-only`, `/workspace:ro`).

## Core Components

- **Base OS:** Official Arch Linux repositories (`[core]`, `[extra]`, `[multilib]`) with dual kernels (`linux` + `linux-lts` and headers). Zero third-party vendor package repositories or telemetry.
- **Boot & Rollback:** `Limine` bootloader config + Btrfs + `snapper` snapshots + `/usr/local/bin/lubarchy-limine-sync`.
- **Window Manager:** Hyprland 0.57 with native Lua config (`~/.config/hypr/hyprland.lua` sourcing `/usr/share/lubarchy/default/hypr/lubarchy.lua` and `~/.config/lubarchy/overrides/hypr/*.lua`).
- **Desktop Shell & Bar:** Quickshell (`/usr/share/lubarchy/shell/`, configured by `~/.config/lubarchy/shell.json`). Custom plugins live under `~/.config/lubarchy/widgets/<name>/` with a `manifest.json`.
- **Rust Workspace:** `core/` (`lubarchy-ai`, `lubarchy-wm`, `lubarchy-sys`, `lubarchy-cli`) with `unsafe_code = "forbid"` and zero `.unwrap()`/`.expect()` in production paths.

## Operational Rules
- Never edit files inside `/usr/share/lubarchy/` directly.
- Place Hyprland customizations in `~/.config/lubarchy/overrides/hypr/*.lua` and validate with `luac -p` before `hyprctl reload`.
- Place custom Quickshell widgets in `~/.config/lubarchy/widgets/<name>/` with a `manifest.json` matching `/usr/share/lubarchy/schemas/widget.schema.json`.
- Validate custom themes against `/usr/share/lubarchy/schemas/theme.schema.json` and apply via `lubarchy-theme-set <name>` or `lubarchy wm theme-set <name>`.
- Always run security recon and binary analysis exclusively through `/usr/local/bin/hexstrike` and `/usr/local/bin/rea`.
