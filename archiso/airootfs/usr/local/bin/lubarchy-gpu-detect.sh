#!/usr/bin/env bash
set -euo pipefail

GPU_INFO=$(lspci -nn | grep -E "VGA|3D|Display" || true)
ENV_FILE="/etc/environment.d/lubarchy-gpu.conf"
mkdir -p /etc/environment.d

echo "[Lubarchy] Detecting GPU hardware..."

if echo "$GPU_INFO" | grep -qi "NVIDIA"; then
    echo "NVIDIA GPU detected."
    pacman -S --noconfirm --needed nvidia-open-dkms nvidia-utils egl-wayland libva-nvidia-driver

    cat <<EOF > "$ENV_FILE"
LIBVA_DRIVER_NAME=nvidia
__GLX_VENDOR_LIBRARY_NAME=nvidia
GBM_BACKEND=nvidia-drm
WLR_NO_HARDWARE_CURSORS=1
EOF

    if ! grep -q "nvidia_drm" /etc/mkinitcpio.conf; then
        sed -i 's/^MODULES=(/MODULES=(nvidia nvidia_modeset nvidia_uvm nvidia_drm /' /etc/mkinitcpio.conf
    fi
    mkinitcpio -P
    echo "[Lubarchy] NVIDIA configured. Verification: run 'nvidia-smi' after reboot."

elif echo "$GPU_INFO" | grep -qi "AMD"; then
    echo "AMD GPU detected."
    pacman -S --noconfirm --needed mesa vulkan-radeon libva-mesa-driver mesa-vdpau
    echo "[Lubarchy] AMD configured."

elif echo "$GPU_INFO" | grep -qi "Intel"; then
    echo "Intel GPU detected."
    pacman -S --noconfirm --needed mesa vulkan-intel intel-media-driver
    echo "[Lubarchy] Intel configured."
else
    echo "Generic/VM display adapter detected. Installing fallback drivers."
    pacman -S --noconfirm --needed mesa
fi
