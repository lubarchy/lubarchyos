# Lubarchy OS

An independent, zero-telemetry Arch Linux workstation distribution featuring Hyprland (Lua configuration), Quickshell, unified live theming, dual kernels, Btrfs snapshot rollback, and container-isolated security tooling.

## Architecture

- **Base OS:** Official Arch Linux repositories (`core`, `extra`, `multilib`) with dual kernels (`linux` and `linux-lts` + headers).
- **Boot & Rollback:** Limine bootloader configuration with Btrfs + Snapper automatic pre/post update snapshots.
- **Desktop:** Hyprland with native Lua configuration (`hyprland.lua`) and Quickshell (`manifest.json` plugin architecture).
- **Upstream Applications:** Ghostty, Nautilus, GNOME Calculator, MPV, IMV, Grim, Slurp, Satty, Fuzzel, Mako, PipeWire, NetworkManager.
- **Hardware Detection:** `lubarchy-gpu-detect.sh` handles NVIDIA (`nvidia-open-dkms` + Early KMS + Wayland env vars), AMD, Intel/Arc, and VM software fallback.
- **Unified Updates:** `lubarchy-update` wraps `pacman -Syu`, optional `yay -Sua`, and `mise upgrade` with Btrfs pre/post snapshots.
- **Core Workspace:** Rust Cargo workspace under `core/` (`lubarchy-ai`, `lubarchy-wm`, `lubarchy-sys`, `lubarchy-cli`).
- **Isolated Security Tools:** Podman wrappers under `tools/` for `hexstrike` (manual confirmation gate) and `rea` (`--network=none`, read-only mount).

## Repository Layout

```text
lubarchyos/
├── archiso/       # Archiso profile, packages, boot menus, and airootfs overlay
├── core/          # Rust workspace for system daemon and CLI
├── sdks/          # Client SDKs (Rust, TypeScript, .NET)
├── templates/     # Project and theme scaffolding script (lubarchy-new.sh)
├── tools/         # Container definitions and wrappers (hexstrike, rea)
├── system-docs/   # SYSTEM_MAP.md, JSON schemas, and operational guides
└── agents/        # Local MCP server configuration
```

## Building the ISO

```bash
./archiso/build.sh
```

The build writes working files to `build-work/` and the resulting bootable image to `out/`. Official Arch Linux HTTPS mirrors are configured in `archiso/pacman.mirrorlist`.

## License

MIT
