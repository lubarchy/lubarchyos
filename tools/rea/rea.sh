#!/usr/bin/env bash
set -euo pipefail

IMAGE="lubarchy/rea:latest"

exec podman run --rm -it \
    --network=none \
    -v "$PWD:/workspace:ro" \
    -w /workspace \
    "$IMAGE" "$@"
