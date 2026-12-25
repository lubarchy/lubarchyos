#!/usr/bin/env bash
set -euo pipefail

print_tool_version() {
    local label="$1"
    local bin="$2"
    shift 2
    if command -v "$bin" >/dev/null 2>&1; then
        local ver
        ver="$("$bin" "$@" 2>&1 | head -n 1 | tr -d '\r' || true)"
        if [[ -n "$ver" ]]; then
            printf '  %-12s %s\n' "${label}:" "$ver"
        else
            printf '  %-12s available\n' "${label}:"
        fi
    else
        printf '  %-12s missing\n' "${label}:"
    fi
}

if [[ "${1:-}" == "--mcp" ]]; then
    exec python3 /usr/local/bin/rea-mcp.py
elif [[ "${1:-}" == "--version" ]]; then
    printf 'lubarchy/rea\n'
    print_tool_version "readelf" "readelf" "--version"
    print_tool_version "objdump" "objdump" "--version"
    print_tool_version "nm" "nm" "--version"
    print_tool_version "strings" "strings" "--version"
    print_tool_version "eu-readelf" "eu-readelf" "--version"
    print_tool_version "file" "file" "--version"
    print_tool_version "xxd" "xxd" "-v"
    print_tool_version "gdb" "gdb" "--version"
    print_tool_version "python3" "python3" "--version"
    print_tool_version "jq" "jq" "--version"
    print_tool_version "coreutils" "ls" "--version"
    exit 0
fi

exec "$@"
