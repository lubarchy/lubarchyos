#!/usr/bin/env bash
set -euo pipefail

IMAGE="lubarchy/hexstrike:latest"

if [[ "${LUBARCHY_AUTO_APPROVE:-0}" != "1" ]]; then
    read -r -p "[Lubarchy Security] Confirm running Hexstrike with args '$*'? [y/N]: " ans
    [[ "$ans" =~ ^[Yy]$ ]] || { echo "Aborted."; exit 1; }
fi

exec podman run --rm -it \
    -v "$PWD:/workspace" \
    -w /workspace \
    "$IMAGE" "$@"
