# Lubarchy OS

An independent, zero-telemetry Arch Linux workstation distribution featuring Hyprland (native Lua configuration), Quickshell, unified live theming, dual kernels, Btrfs + Snapper snapshot rollback, a Rust core daemon/CLI with HTTP IPC and MCP support, and container-isolated security tooling.

## Key Features

- **Base OS:** Official Arch Linux repositories (`core`, `extra`, `multilib`) over HTTPS with dual kernels (`linux` and `linux-lts` + headers).
- **Zero-Telemetry Networking:** Background NetworkManager connectivity pings disabled (`/etc/NetworkManager/conf.d/20-connectivity-none.conf`); verified via QEMU/KVM packet capture (`0` TCP/HTTP/TLS outbound connections on boot and idle soak).
- **Boot & Rollback:** UEFI `systemd-boot` dual-kernel live medium; installed-target Limine bootloader with Btrfs + Snapper automatic pre/post update snapshots via `lubarchy-limine-sync`.
- **Desktop:** Hyprland `0.57` with native Lua configs (`/usr/share/lubarchy/default/hypr/`) and Quickshell (`manifest.json` plugin model) with live theme switching (`midnight`, `tokyo-night`, `nord`).
- **Upstream Applications:** Ghostty, Nautilus, GNOME Calculator, MPV, IMV, Grim, Slurp, Satty, Fuzzel, Mako, PipeWire, WirePlumber, NetworkManager, btop, Neovim, tmux, mise, Podman.
- **Hardware Detection:** `lubarchy-gpu-detect.sh` handles NVIDIA (`nvidia-open-dkms` + Early KMS + Wayland env vars), AMD, Intel/Arc, and VM fallback.
- **Unified Updates:** `lubarchy-update` wraps `pacman -Syu`, optional `yay -Sua`, and optional `mise upgrade` with pre/post Btrfs snapshots.
- **Core CLI, IPC & MCP:** Rust Cargo workspace under `core/` (`lubarchy-ai`, `lubarchy-wm`, `lubarchy-sys`, `lubarchy-cli`) providing `lubarchy`, local HTTP IPC on `http://127.0.0.1:7777`, and stdio JSON-RPC 2.0 MCP (`lubarchy mcp --serve`).
- **SDKs & Templates:** Rust (`lubarchy-sdk`), TypeScript (`@lubarchy/sdk`), and .NET (`Lubarchy.Sdk`) SDKs plus `lubarchy-new` scaffolding (`rust`, `nestjs`, `next`, `dotnet`, `theme`).
- **Isolated Security Tools:** Rootless Podman wrappers for `hexstrike` (manual `[y/N]` gate) and `rea` (`--network=none`, read-only workspace).

## Repository Layout

```text
lubarchyos/
├── archiso/       # Archiso profile, packages, boot menus, and airootfs overlay
├── core/          # Rust workspace for lubarchy daemon, CLI, HTTP IPC, and MCP server
├── sdks/          # Client SDKs (Rust, TypeScript, .NET)
├── templates/     # Project and theme scaffolding script (lubarchy-new.sh)
├── tools/         # Podman Containerfiles and hardened wrappers (hexstrike, rea)
├── system-docs/   # SYSTEM_MAP.md, JSON schemas, validator, and operational guides
├── docs/          # Workstation migration checklist
└── agents/        # Local MCP server configuration
```

## Quick Start

```bash
# Build the bootable ISO (writes to out/)
./archiso/build.sh

# Verify release ISO checksum
(cd out && sha256sum -c SHA256SUMS)

# Core CLI & MCP
lubarchy --version
lubarchy serve
lubarchy mcp --serve

# Scaffold a project or theme
lubarchy new rust my-app
lubarchy new theme my-theme

# Switch active theme & preview updates
lubarchy-theme-set tokyo-night
lubarchy-update --dry-run

# Containerized security & binary analysis tools
hexstrike --version
rea --help
```

## Documentation

- [RELEASE.md](RELEASE.md) — v0.1.0 release notes, ISO SHA-256, flashing guide, and QA summary
- [docs/MIGRATION_CHECKLIST.md](docs/MIGRATION_CHECKLIST.md) — workstation cutover checklist
- [system-docs/SYSTEM_MAP.md](system-docs/SYSTEM_MAP.md) — system layout and configuration hierarchy

## License

MIT
