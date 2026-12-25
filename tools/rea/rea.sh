#!/usr/bin/env bash
set -euo pipefail

IMAGE="${LUBARCHY_REA_IMAGE:-localhost/lubarchy/rea:latest}"
IS_MCP=0
if [[ "${1:-}" == "--mcp" ]]; then
    IS_MCP=1
fi

TTY_FLAGS=(-i)
if [[ "$IS_MCP" -eq 0 && -t 0 && -t 1 ]]; then
    TTY_FLAGS+=(-t)
fi

exec podman run --rm "${TTY_FLAGS[@]}" \
    --network=none \
    --read-only \
    --tmpfs /tmp:rw,noexec,nosuid,size=128m \
    --cap-drop=ALL \
    --security-opt=no-new-privileges \
    --pids-limit=128 \
    --memory=1g \
    -v "$PWD:/workspace:ro" \
    -w /workspace \
    "$IMAGE" "$@"
