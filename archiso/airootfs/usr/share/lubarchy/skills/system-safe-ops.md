# System Safe Operations

Operational guide for update-safe changes, rollback, GPU setup, and containerized security tooling on Lubarchy OS.

## 1. Read-Only Defaults vs. User Overrides

Never edit files under `/usr/share/lubarchy/`. OS updates replace system defaults; persistent changes belong in `~/.config/lubarchy/`.

| Path | Mode | Purpose |
| --- | --- | --- |
| `/usr/share/lubarchy/` | `root:root` (read-only) | System defaults: `SYSTEM_MAP.md`, `schemas/`, `skills/`, `default/hypr/`, `shell/`, `themes/`, `templates/`, `mcp_config.json`. |
| `~/.config/lubarchy/` | user (writable) | Persistent overrides: `overrides/hypr/`, `widgets/`, `themes/`, `hooks/theme-set.d/`, `shell.json`. |
| `~/.config/lubarchy/themes/active/` | user (generated) | Rendered active theme files written by `lubarchy-theme-set`. |
| `~/.local/state/lubarchy/widget-backups/` | user (state) | Timestamped `manifest.json` backups created before widget state changes. |

Rules:
- Put Hyprland customizations in `~/.config/lubarchy/overrides/hypr/*.lua` and validate with `luac -p` before `hyprctl reload`.
- Put custom Quickshell widgets in `~/.config/lubarchy/widgets/<name>/manifest.json` matching `/usr/share/lubarchy/schemas/widget.schema.json`.
- Put custom themes in `~/.config/lubarchy/themes/`, validate against `/usr/share/lubarchy/schemas/theme.schema.json`, and apply with `lubarchy-theme-set <name>` or `lubarchy wm theme-set <name>`.

## 2. Pre-Change Snapshots & Boot Rollback

Take a Btrfs/Snapper snapshot before risky system changes:

```bash
# Preview exact command without modifying the system
lubarchy sys snapshot "pre-kernel-change" --dry-run

# Create a root snapshot and trigger best-effort Limine sync
lubarchy sys snapshot "pre-kernel-change"
```

Constraints and behavior:
- `lubarchy sys snapshot` requires a non-empty description (max 160 chars, no control characters), runs `snapper -c root create --print-number --description <desc>`, and invokes `/usr/local/bin/lubarchy-limine-sync` (best-effort).
- `lubarchy-limine-sync` updates `/boot/limine.conf` between `# BEGIN LUBARCHY SNAPSHOTS` and `# END LUBARCHY SNAPSHOTS`, adding the latest 6 non-zero snapshots under `/Snapshots`. It exits `0` cleanly if `/boot/limine.conf` or `snapper` is absent.
- Snapshot entries in `/boot/limine.conf` boot `boot():/vmlinuz-linux` and `boot():/initramfs-linux.img` with `rootflags=subvol=@/.snapshots/<num>/snapshot rw quiet splash`.
- Dual-kernel fallback: the base OS ships official Arch packages `linux` and `linux-lts` (with headers) from `[core]`, `[extra]`, and `[multilib]`. Keep `linux-lts` bootable in Limine when testing kernel or driver updates.

## 3. Safe Package & Runtime Updates

Use `lubarchy-update` (or `lubarchy sys update`) instead of ad-hoc partial upgrades:

```bash
# Preview all update steps and snapshot command
lubarchy-update --dry-run

# Run full update with automatic pre/post Snapper snapshots and Limine sync
lubarchy-update

# Skip Snapper pre/post snapshots (only when explicitly intended)
lubarchy-update --no-snapshot
```

Execution order:
1. **Pre-snapshot:** If `/` is `btrfs`, `/etc/snapper/configs/root` exists, `snapper` is installed, and `--no-snapshot` is not passed, runs `sudo snapper -c root create --type pre --print-number --description 'lubarchy-update'`.
2. **Official packages:** `sudo pacman -Syu` (never run partial upgrades like `pacman -Sy <pkg>`).
3. **AUR packages (optional):** `yay -Sua` if `yay` is installed.
4. **Dev runtimes (optional):** `mise upgrade` if `mise` is installed.
5. **Post-snapshot & boot sync (`EXIT` trap):** When a pre-snapshot was created and `--dry-run` is off, runs `sudo snapper -c root create --type post --pre-number "$PRE_NUM" --description "lubarchy-update complete (rc=$rc)"` and `sudo lubarchy-limine-sync`.

## 4. Quickshell Widget Backup & Rollback

Widget enable/disable operations apply only to user plugins under `~/.config/lubarchy/widgets/`. System plugins under `/usr/share/lubarchy/shell/plugins/` are read-only and rejected with an error.

```bash
lubarchy wm widgets
lubarchy wm widget-enable <id>
lubarchy wm widget-disable <id>
lubarchy wm widget-rollback <id>
```

Safety guarantees:
- Widget IDs must be non-empty, contain only ASCII alphanumerics, `.`, `-`, or `_`, and must not contain `..`.
- Before modifying `enabled`, `lubarchy wm widget-enable`/`widget-disable` writes a backup to `~/.local/state/lubarchy/widget-backups/<id>/manifest-<unix-nanos>.json`.
- Both backups and live `manifest.json` updates use atomic write-to-`.tmp` followed by rename.
- `lubarchy wm widget-rollback <id>` selects the latest `.json` backup, validates it parses as a widget manifest, and atomically restores it to the user widget's `manifest.json`.

## 5. GPU Detection & Early KMS Safety

Always preview hardware/boot changes with `--dry-run` before applying `lubarchy-gpu-detect.sh` (or `lubarchy sys gpu`):

```bash
# Inspect detected GPU, planned packages, env file, and Early KMS edits
lubarchy-gpu-detect.sh --dry-run

# Rewrite only /etc/environment.d/lubarchy-gpu.conf (no pacman, modprobe, or mkinitcpio)
lubarchy-gpu-detect.sh --env-only

# Apply full driver, environment, and Early KMS configuration
sudo lubarchy-gpu-detect.sh
```

Detection paths (via `systemd-detect-virt` and `lspci -nn`):
- **VM (`Virtio`, `QXL`, `VMware`, `Bochs`, `Red Hat`, `VirtualBox`, `Cirrus`, or non-`none` virt):** installs `mesa vulkan-swrast`; writes software rendering env vars (`WLR_NO_HARDWARE_CURSORS=1`, `WLR_RENDERER_ALLOW_SOFTWARE=1`, `LIBGL_ALWAYS_SOFTWARE=1`, `AQ_NO_ATOMIC=1`, `QT_QUICK_BACKEND=software`).
- **NVIDIA:** installs `nvidia-open-dkms nvidia-utils egl-wayland libva-nvidia-driver`; sets `LIBVA_DRIVER_NAME=nvidia`, `__GLX_VENDOR_LIBRARY_NAME=nvidia`, `GBM_BACKEND=nvidia-drm`, `WLR_NO_HARDWARE_CURSORS=1`. Without `--env-only`, also writes `/etc/modprobe.d/nvidia.conf` (`options nvidia_drm modeset=1 fbdev=1`), `/etc/limine-entry-tool.d/lubarchy-nvidia.conf` (`KERNEL_CMDLINE[default]+=" nvidia_drm.modeset=1 nvidia_drm.fbdev=1"`), injects `nvidia nvidia_modeset nvidia_uvm nvidia_drm` into `/etc/mkinitcpio.conf` if `nvidia_drm` is absent, and runs `mkinitcpio -P`. Verify after reboot with `nvidia-smi`.
- **AMD (`AMD`, `ATI`, `Radeon`):** installs `mesa vulkan-radeon libva-mesa-driver mesa-vdpau`; sets `LIBVA_DRIVER_NAME=radeonsi`.
- **Intel:** installs `mesa vulkan-intel intel-media-driver`; sets `LIBVA_DRIVER_NAME=iHD`.
- **Generic fallback:** installs `mesa`; sets `WLR_NO_HARDWARE_CURSORS=1` and `WLR_RENDERER_ALLOW_SOFTWARE=1`.

Snapshot before running without `--env-only` on bare-metal NVIDIA so you can roll back `/etc/mkinitcpio.conf` and initramfs cleanly if boot fails.

## 6. Containerized Security Tooling Rules

Never install reconnaissance or reverse-engineering tools directly onto the host Arch OS. Run them exclusively through the hardened Podman wrappers in `/usr/local/bin/` (sourced from `tools/hexstrike/hexstrike.sh` and `tools/rea/rea.sh`).

### `hexstrike` (Authorized Recon)

- Image: `LUBARCHY_HEXSTRIKE_IMAGE` (default: `localhost/lubarchy/hexstrike:latest`).
- **Manual approval gate:** Interactive/CLI runs prompt `[y/N]` before launching the container. Non-interactive stdin aborts unless `LUBARCHY_AUTO_APPROVE=1` is set explicitly.
- **MCP approval gate (`--mcp`):** Active network tools (`http_headers`, `dns_lookup`, `http_probe`, `subdomain_enum`, `port_scan`) fail with `isError: true` unless passed strict boolean `confirm: true`. Only pass `confirm: true` for authorized targets.
- **Rootless Podman hardening:**
  - `--rm`
  - `--cap-drop=ALL`
  - `--security-opt=no-new-privileges`
  - `--pids-limit=256`
  - `--memory=2g`
  - `-v "$PWD:/workspace:rw"` and `-w /workspace`

### `rea` (Offline Binary Analysis)

- Image: `LUBARCHY_REA_IMAGE` (default: `localhost/lubarchy/rea:latest`).
- **Air-gapped rootless Podman hardening:**
  - `--rm`
  - `--network=none`
  - `--read-only`
  - `--tmpfs /tmp:rw,noexec,nosuid,size=128m`
  - `--cap-drop=ALL`
  - `--security-opt=no-new-privileges`
  - `--pids-limit=128`
  - `--memory=1g`
  - `-v "$PWD:/workspace:ro"` and `-w /workspace`
- **Strict path containment:** `rea-mcp.py` resolves paths with `os.path.realpath` and checks `os.path.commonpath` against `/workspace`, rejecting absolute paths outside `/workspace`, `..` traversal, and escaping symlinks. Subprocesses run with `shell=False`, explicit timeouts, minimal environment, and a 64 KiB output cap.
