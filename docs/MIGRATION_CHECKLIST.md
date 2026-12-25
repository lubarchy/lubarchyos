# Lubarchy OS — Workstation Migration Checklist

A step-by-step checklist for moving personal dotfiles, keys, development runtimes, containers, and projects onto a clean Lubarchy OS installation.

## 1. Pre-Cutover Backup

- [ ] Back up `~/.ssh/` (verify private key permissions stay `0600` on restore).
- [ ] Back up `~/.gnupg/` and export any GPG revocation certificates.
- [ ] Back up `~/Projects/` and verify every git repository has clean status or committed/stashed work.
- [ ] Export browser bookmarks, extensions list, and password manager vault (never commit secrets to git).
- [ ] Archive `.env` files and local API credentials in an encrypted backup volume.
- [ ] Save current package lists for reference:
  ```bash
  pacman -Qqe > packages-explicit.txt
  pacman -Qqm > packages-foreign.txt
  ```
- [ ] Copy personal dotfiles (`~/.gitconfig`, shell rc files, `nvim`, `tmux`, `starship`, `ghostty`, fontconfig overrides) to backup media.
- [ ] Verify the Lubarchy OS ISO checksum before booting:
  ```bash
  sha256sum -c SHA256SUMS
  ```

## 2. Clean Installation & Boot Setup

- [ ] Boot `lubarchy-2026.12.25-x86_64.iso` (test both `linux` and `linux-lts` UEFI entries if hardware is new).
- [ ] Partition target disk with EFI System Partition (FAT32) and Btrfs root with subvolumes (`@`, `@home`, `@log`, `@pkg`, `@.snapshots`).
- [ ] Install base Arch + Lubarchy packages from official HTTPS mirrors (`core`, `extra`, `multilib`).
- [ ] Install and configure **Limine** bootloader with entries for both `linux` and `linux-lts` kernels.
- [ ] Configure **Snapper** for `/` (`snapper -c root create-config /`), enable `snapper-timeline.timer` and `snapper-cleanup.timer`, and confirm `/etc/pacman.d/hooks/95-lubarchy-limine-sync.hook` runs `lubarchy-limine-sync` cleanly.
- [ ] Run `sudo /usr/local/bin/lubarchy-gpu-detect.sh --dry-run`, inspect detected driver plan (NVIDIA `nvidia-open-dkms`, AMD, or Intel/Arc), then apply and rebuild initramfs (`sudo mkinitcpio -P`).
- [ ] Set timezone, locale, hostname, and user account (member of `wheel`, `seat`, `video`, `audio`).

## 3. Restore User Configs & Dotfiles

- [ ] Restore `~/.ssh/` (`chmod 700 ~/.ssh && chmod 600 ~/.ssh/id_*`) and `~/.gnupg/` (`chmod 700 ~/.gnupg`).
- [ ] Restore `~/Projects/` and git configuration (`~/.gitconfig`).
- [ ] Keep `/usr/share/lubarchy/` strictly read-only; place personal desktop overrides inside `~/.config/lubarchy/`:
  - Hyprland Lua overrides → `~/.config/lubarchy/overrides/hypr/`
  - Custom themes → `~/.config/lubarchy/themes/<name>/` (validate with `python3 /usr/share/lubarchy/schemas/validate.py theme <path>`)
  - Quickshell widgets → `~/.config/lubarchy/widgets/<id>/` (validate with `validate.py widget <path>`)
  - Theme hooks → `~/.config/lubarchy/hooks/theme-set.d/`
- [ ] Apply preferred theme:
  ```bash
  lubarchy-theme-set midnight   # or tokyo-night / nord
  ```
- [ ] Restore terminal, editor, and shell configs (`ghostty`, `nvim`, `tmux`, `starship`, `fontconfig`).

## 4. Development Runtimes, Tools & Containers

- [ ] Install or restore development toolchains via `mise` (`node`, `bun`, `pnpm`, `python`, `rust`, etc.).
- [ ] Optional: install `yay` from AUR source if you need user-managed AUR packages outside the container images.
- [ ] Build rootless Podman security tool images from the repository (keeps recon/analysis tools off the base host):
  ```bash
  podman build -t localhost/lubarchy/hexstrike:latest tools/hexstrike/
  podman build -t localhost/lubarchy/rea:latest tools/rea/
  ```
- [ ] Verify containerized wrappers:
  ```bash
  LUBARCHY_AUTO_APPROVE=1 hexstrike --version
  rea --help
  ```
- [ ] Verify core CLI, IPC, and MCP wiring:
  ```bash
  lubarchy --version
  lubarchy mcp --serve <<< '{"jsonrpc":"2.0","id":1,"method":"tools/list","params":{}}'
  ```
- [ ] Optional: install the `.NET SDK` if building/packing `sdks/dotnet/Lubarchy.Sdk` locally.

## 5. Post-Migration Smoke Check

- [ ] Confirm audio playback and mic input (`wpctl status`).
- [ ] Confirm network connectivity and disabled background connectivity ping (`nmcli general status`, `/etc/NetworkManager/conf.d/20-connectivity-none.conf`).
- [ ] Run `lubarchy-update --dry-run` and then a full `lubarchy-update` to confirm pre/post Snapper snapshots and `lubarchy-limine-sync` menu updates.
- [ ] Reboot once into `linux` and once into `linux-lts` fallback to verify both boot entries cleanly.
- [ ] Verify at least one snapshot entry appears in `/boot/limine.conf` under `# BEGIN LUBARCHY SNAPSHOTS`.
