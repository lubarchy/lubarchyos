#!/usr/bin/env bash
set -euo pipefail

ENV_ONLY=0
DRY_RUN=0

for arg in "$@"; do
    case "$arg" in
        --env-only) ENV_ONLY=1 ;;
        --dry-run) DRY_RUN=1 ;;
        -h|--help)
            echo "Usage: lubarchy-gpu-detect.sh [--env-only] [--dry-run]"
            exit 0
            ;;
        *)
            echo "Unknown option: $arg" >&2
            exit 1
            ;;
    esac
done

ENV_DIR="/etc/environment.d"
ENV_FILE="$ENV_DIR/lubarchy-gpu.conf"
MODPROBE_NVIDIA="/etc/modprobe.d/nvidia.conf"
LIMINE_NVIDIA="/etc/limine-entry-tool.d/lubarchy-nvidia.conf"
GPU_INFO="$(lspci -nn 2>/dev/null | grep -E 'VGA|3D|Display' || true)"
VIRT_TYPE="$(systemd-detect-virt 2>/dev/null || true)"
VIRT_TYPE="${VIRT_TYPE:-none}"

run_cmd() {
    if [[ "$DRY_RUN" -eq 1 ]]; then
        echo "[dry-run] $*"
    else
        "$@"
    fi
}

write_file() {
    local target="$1"
    if [[ "$DRY_RUN" -eq 1 ]]; then
        echo "[dry-run] write $target:"
        sed 's/^/  /'
    else
        mkdir -p "$(dirname "$target")"
        cat > "$target"
    fi
}

echo "[Lubarchy] Detecting GPU hardware (virt=$VIRT_TYPE, env_only=$ENV_ONLY, dry_run=$DRY_RUN)..."
if [[ -n "$GPU_INFO" ]]; then
    echo "$GPU_INFO"
else
    echo "[Lubarchy] No PCI VGA/3D/Display device detected."
fi

if [[ "$VIRT_TYPE" != "none" ]] || echo "$GPU_INFO" | grep -qiE 'Virtio|QXL|VMware|Bochs|Red Hat|VirtualBox|Cirrus'; then
    echo "[Lubarchy] Virtual machine display adapter detected."
    if [[ "$ENV_ONLY" -eq 0 ]]; then
        run_cmd pacman -S --noconfirm --needed mesa vulkan-swrast
    fi
    write_file "$ENV_FILE" <<'EOF'
WLR_NO_HARDWARE_CURSORS=1
WLR_RENDERER_ALLOW_SOFTWARE=1
LIBGL_ALWAYS_SOFTWARE=1
AQ_NO_ATOMIC=1
QT_QUICK_BACKEND=software
EOF
    echo "[Lubarchy] VM fallback environment configured."

elif echo "$GPU_INFO" | grep -qi "NVIDIA"; then
    echo "[Lubarchy] NVIDIA GPU detected."
    if [[ "$ENV_ONLY" -eq 0 ]]; then
        run_cmd pacman -S --noconfirm --needed nvidia-open-dkms nvidia-utils egl-wayland libva-nvidia-driver
    fi
    write_file "$ENV_FILE" <<'EOF'
LIBVA_DRIVER_NAME=nvidia
__GLX_VENDOR_LIBRARY_NAME=nvidia
GBM_BACKEND=nvidia-drm
WLR_NO_HARDWARE_CURSORS=1
EOF
    if [[ "$ENV_ONLY" -eq 0 ]]; then
        write_file "$MODPROBE_NVIDIA" <<'EOF'
options nvidia_drm modeset=1 fbdev=1
EOF
        write_file "$LIMINE_NVIDIA" <<'EOF'
KERNEL_CMDLINE[default]+=" nvidia_drm.modeset=1 nvidia_drm.fbdev=1"
EOF
        if [[ -f /etc/mkinitcpio.conf ]] && ! grep -q "nvidia_drm" /etc/mkinitcpio.conf; then
            if [[ "$DRY_RUN" -eq 1 ]]; then
                echo "[dry-run] add Early KMS modules (nvidia nvidia_modeset nvidia_uvm nvidia_drm) to /etc/mkinitcpio.conf"
            else
                sed -i 's/^MODULES=(/MODULES=(nvidia nvidia_modeset nvidia_uvm nvidia_drm /' /etc/mkinitcpio.conf
            fi
        fi
        run_cmd mkinitcpio -P
        echo "[Lubarchy] NVIDIA Early KMS configured. Verify after reboot with: nvidia-smi"
    fi

elif echo "$GPU_INFO" | grep -qiE "AMD|ATI|Radeon"; then
    echo "[Lubarchy] AMD GPU detected."
    if [[ "$ENV_ONLY" -eq 0 ]]; then
        run_cmd pacman -S --noconfirm --needed mesa vulkan-radeon libva-mesa-driver mesa-vdpau
    fi
    write_file "$ENV_FILE" <<'EOF'
LIBVA_DRIVER_NAME=radeonsi
EOF
    echo "[Lubarchy] AMD GPU configured."

elif echo "$GPU_INFO" | grep -qi "Intel"; then
    echo "[Lubarchy] Intel GPU detected."
    if [[ "$ENV_ONLY" -eq 0 ]]; then
        run_cmd pacman -S --noconfirm --needed mesa vulkan-intel intel-media-driver
    fi
    write_file "$ENV_FILE" <<'EOF'
LIBVA_DRIVER_NAME=iHD
EOF
    echo "[Lubarchy] Intel GPU configured."

else
    echo "[Lubarchy] Generic display adapter detected. Configuring Mesa fallback."
    if [[ "$ENV_ONLY" -eq 0 ]]; then
        run_cmd pacman -S --noconfirm --needed mesa
    fi
    write_file "$ENV_FILE" <<'EOF'
WLR_NO_HARDWARE_CURSORS=1
WLR_RENDERER_ALLOW_SOFTWARE=1
EOF
fi
