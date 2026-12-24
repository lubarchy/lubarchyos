# Lubarchy OS — System Architecture Map

- **Base:** Arch Linux official repositories (`[core]`, `[extra]`, `[multilib]`) with dual kernels (`linux` + `linux-lts` and headers). Zero third-party vendor package repositories or telemetry.
- **Boot & Rollback:** `Limine` bootloader with Btrfs + `snapper` snapshots and automatic sync hook (`/usr/local/bin/lubarchy-limine-sync`).
- **Window Manager:** Hyprland with native Lua configuration (`~/.config/hypr/hyprland.lua`, sourcing `/usr/share/lubarchy/default/hypr/lubarchy.lua` and `~/.config/lubarchy/overrides/hypr/*.lua`).
- **Desktop Shell & Bar:** Quickshell (`/usr/share/lubarchy/shell/`, configured by `~/.config/lubarchy/shell.json`). Custom widgets and plugins live in `~/.config/lubarchy/widgets/<name>/` with a `manifest.json`.
- **Theme Engine:** Single-source-of-truth themes in `/usr/share/lubarchy/themes/<name>/` and `~/.config/lubarchy/themes/<name>/`; active theme lives at `~/.config/lubarchy/themes/active/`. Applied live via `/usr/local/bin/lubarchy-theme-set <name>`.
- **Core Daemon / CLI:** `lubarchy` Rust workspace in `core/` (installed at `/usr/local/bin/lubarchy`, local IPC at `http://127.0.0.1:7777`).
- **Package Management:** `pacman` (OS/drivers), `yay` (AUR, post-install opt-in), `mise` (Node, Python, Rust, .NET, Go runtimes). Updated via `/usr/local/bin/lubarchy-update` with pre-update Btrfs snapshot.
- **Security Isolation:** `hexstrike` and `rea` run strictly through Podman container wrappers in `/usr/local/bin/`.

## Separation Rules
- Never overwrite base system defaults in `/usr/share/lubarchy/` directly.
- Place user customizations in `~/.config/lubarchy/overrides/`, widgets in `~/.config/lubarchy/widgets/<name>/`, and themes in `~/.config/lubarchy/themes/<name>/`.
- Every custom widget must include a `manifest.json` so `lubarchy` can enable, disable, or roll it back cleanly.
- After modifying Hyprland Lua configs, run `hyprctl reload`.
- After switching themes, run `lubarchy-theme-set <name>` to reload Hyprland, Quickshell, Ghostty, Fuzzel, Mako, and GTK live.
