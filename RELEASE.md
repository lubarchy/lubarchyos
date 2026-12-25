# Lubarchy OS v0.1.0 — Release Notes

**Release Date:** 2026-12-25  
**Target Architecture:** `x86_64` (BIOS syslinux & UEFI `systemd-boot` live medium; Limine + Btrfs/Snapper on installed target)

## Release Artifacts

Because GitHub Releases caps individual assets at `2 GiB`, the `3.16 GiB` ISO is published as two split parts alongside `SHA256SUMS`:

| Asset | Size | SHA-256 |
|---|---|---|
| `lubarchy-2026.12.25-x86_64.iso.part00` | `1,887,436,800` bytes (`1.76 GiB`) | `f57bfe6c66d617f3c33c2071588689074839be02caf5df48ecb487609a329420` |
| `lubarchy-2026.12.25-x86_64.iso.part01` | `1,510,113,280` bytes (`1.41 GiB`) | `be0869f21eb6f5a90c2dbbf64a782f570e3baf6f5cb023ba648017240477d884` |
| `SHA256SUMS` | — | Checksums for both parts and the reassembled ISO |

| Reassembled ISO | Value |
|---|---|
| ISO File | `lubarchy-2026.12.25-x86_64.iso` |
| Size | `3.2 GiB` (`1,661,744` sectors) |
| SquashFS | `zstd` level 15, v4.0 (`2311.78 MiB`, `178,192` inodes) |
| SHA-256 (local installer rebuild) | `7895825d572cbd7b91fc0c65f0dea88561e8182eef02cbcee0e476153d9b2ac6` |
| SHA-256 (prior parity rebuild) | `b38804a4e0e34785c62e0205104e2b8a5dca5412813d8f3798380687513e55e6` |
| SHA-256 (initial `v0.1.0` split release) | `fe3e554fdb53b87b72af35e201c5b35a4c280de65b0e8e1f01ff62848ab2ac15` |

Reassemble and verify all checksums before flashing:

```bash
cat lubarchy-2026.12.25-x86_64.iso.part* > lubarchy-2026.12.25-x86_64.iso
sha256sum -c SHA256SUMS
```

## Flashing to USB

Replace `/dev/sdX` with your target USB block device (verify with `lsblk`):

```bash
sudo dd bs=4M if=out/lubarchy-2026.12.25-x86_64.iso of=/dev/sdX status=progress oflag=sync
```

Alternatively, copy `lubarchy-2026.12.25-x86_64.iso` directly onto a Ventoy drive.

## Building from Source

```bash
./archiso/build.sh
```

The build script isolates pacman mirrors to official Arch Linux HTTPS repositories (`archiso/pacman.mirrorlist`), compiles `core/target/release/lubarchy` if not already built, injects the release binary into staging, and writes the final ISO to `out/`. Build artifacts stay under `build-work/` (keep off small tmpfs `/tmp`).

## What Is Included in v0.1.0

- **Base OS & Dual Kernels:** Official Arch Linux `[core]`, `[extra]`, `[multilib]` with `linux` (`7.3.10-arch1-1`) and `linux-lts` (`6.18.71-1-lts`) plus headers, firmware, and AMD/Intel microcode.
- **Guided Installer & Live Welcome:** `lubarchy-welcome` presents Live Session vs Guided Install on boot (also launchable via `Install Lubarchy OS` in the app launcher). `lubarchy-install` supports explicit `YES <disk>` confirmation, optional/default LUKS2 encryption, Btrfs subvolumes (`@`, `@home`, `@snapshots`, `@log`, `@cache`), Snapper baseline snapshot, `limine` or `systemd-boot` installation, and `lubarchy-gpu-detect.sh` handoff. Verified end-to-end via full UEFI OVMF VM installs and cold boots of both installed configurations.
- **Zero-Telemetry Network Defaults:** NetworkManager background connectivity checks disabled (`/etc/NetworkManager/conf.d/20-connectivity-none.conf`). Verified via QEMU/KVM packet capture (`50` packets over boot + desktop + 30s idle soak: `0` TCP SYNs, `0` HTTP/TLS connections, only `1.arch.pool.ntp.org` NTP sync and LAN discovery).
- **Boot & Rollback:** UEFI `systemd-boot` dual-kernel live menu (normal + serial diagnostics for both `linux` and `linux-lts`), plus installed-target `Limine`, `Snapper`, `snap-pac`, and `lubarchy-limine-sync` (CSV-parsed, idempotent snapshot menu generator triggered by pacman hook `95-lubarchy-limine-sync.hook`).
- **Desktop:** Hyprland `0.57.2` (native Lua configuration under `/usr/share/lubarchy/default/hypr/`), Quickshell shell (`/usr/share/lubarchy/shell/` with `manifest.json` plugins), `greetd`, Plymouth, and single-source-of-truth themes (`midnight`, `tokyo-night`, `nord`) via `lubarchy-theme-set`.
- **Upstream Desktop Applications:** `ghostty`, `nautilus`, `gnome-calculator`, `mpv`, `imv`, `grim`, `slurp`, `satty`, `fuzzel`, `mako`, `pipewire`, `wireplumber`, `NetworkManager`, `btop`, `neovim`, `tmux`, `mise`, `podman`.
- **Hardware Detection & Updates:** `lubarchy-gpu-detect.sh` (NVIDIA `nvidia-open-dkms` + Early KMS, AMD, Intel/Arc, VM fallback) and `lubarchy-update` (`pacman -Syu`, optional `yay -Sua`, optional `mise upgrade` wrapped in pre/post Btrfs snapshots).
- **Core CLI, HTTP IPC & MCP Server:**
  - `lubarchy --version` → `lubarchy 0.1.0`
  - `lubarchy serve` → local Axum HTTP IPC API on `http://127.0.0.1:7777` (14 endpoints)
  - `lubarchy mcp --serve` → stdio JSON-RPC 2.0 MCP server (9 tools)
  - `lubarchy new <template> <name>` / `lubarchy-new` → scaffolds `rust`, `nestjs`, `next`, `dotnet`, or `theme` projects
- **SDKs:** `sdks/rust/lubarchy-sdk/`, `sdks/ts/` (`@lubarchy/sdk`), and `sdks/dotnet/` (`Lubarchy.Sdk`).
- **Schemas & Operational Docs:** Draft 2020-12 `theme.schema.json` & `widget.schema.json` with zero-dependency `validate.py`, `system-docs/SYSTEM_MAP.md`, and 6 reference guides under `/usr/share/lubarchy/skills/`.
- **Containerized Security Tooling:** Rootless Podman wrappers `/usr/local/bin/hexstrike` (manual `[y/N]` gate, 17 recon tools, 7 MCP tools) and `/usr/local/bin/rea` (`--network=none`, `:ro` workspace, 11 analysis tools, 8 MCP tools).

## Verification Summary

| Suite | Result |
|---|---|
| `linux` (`7.3.10-arch1-1`) live QA | `LUBARCHY_SELFTEST_PASS` |
| `linux-lts` (`6.18.71-1-lts`) live QA | `LUBARCHY_SELFTEST_PASS` |
| UEFI OVMF cold boot menu | All 4 `systemd-boot` entries + Firmware entry verified |
| Outbound network capture (boot + 30s soak) | `0` TCP SYNs, `0` HTTP/TLS, `0` telemetry |
| Btrfs + Snapper + `lubarchy-limine-sync` loopback | `OK` (pre/post snapshots + idempotent sync) |
| Audio (`pipewire`, `wireplumber`) & NetworkManager | `OK` (`active` on both kernels) |
| App Launcher `.desktop` entries | `OK` (`count=23`) |
| `lubarchy` CLI / MCP / JSON schema self-test | `OK` (`9` tools) |
| `lubarchy-update --dry-run` & repo hygiene | `OK` (`core,extra,multilib` HTTPS only) |

## Known Notes

- `sdks/dotnet/Lubarchy.Sdk` targets `net8.0` and includes xUnit tests; compiling/packing the `.nupkg` requires installing the `.NET SDK` on the build host.
- `hexstrike` and `rea` wrappers expect the rootless Podman images (`localhost/lubarchy/hexstrike:latest` and `localhost/lubarchy/rea:latest`) built from `tools/hexstrike/` and `tools/rea/`.
- Live boot pre-seeds `/etc/localtime` to UTC and an empty `/etc/machine-id` to skip interactive first-boot prompts. Configure timezone and locale during installation.

## Next Steps

See [docs/MIGRATION_CHECKLIST.md](docs/MIGRATION_CHECKLIST.md) for workstation cutover steps and [system-docs/SYSTEM_MAP.md](system-docs/SYSTEM_MAP.md) for system architecture details.
