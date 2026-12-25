#!/usr/bin/env bash
set -euo pipefail

IMAGE="${LUBARCHY_HEXSTRIKE_IMAGE:-localhost/lubarchy/hexstrike:latest}"
IS_MCP=0
if [[ "${1:-}" == "--mcp" ]]; then
    IS_MCP=1
fi

if [[ "$IS_MCP" -eq 0 && "${LUBARCHY_AUTO_APPROVE:-0}" != "1" ]]; then
    if [[ ! -t 0 ]]; then
        if ! read -r ans; then
            echo "Aborted: non-interactive invocation requires LUBARCHY_AUTO_APPROVE=1." >&2
            exit 1
        fi
    else
        read -r -p "[Lubarchy Security] Confirm running Hexstrike with args '$*'? [y/N]: " ans
    fi
    if [[ ! "${ans:-}" =~ ^[Yy]$ ]]; then
        echo "Aborted." >&2
        exit 1
    fi
fi

TTY_FLAGS=(-i)
if [[ "$IS_MCP" -eq 0 && -t 0 && -t 1 ]]; then
    TTY_FLAGS+=(-t)
fi

exec podman run --rm "${TTY_FLAGS[@]}" \
    --cap-drop=ALL \
    --security-opt=no-new-privileges \
    --pids-limit=256 \
    --memory=2g \
    -v "$PWD:/workspace:rw" \
    -w /workspace \
    "$IMAGE" "$@"
