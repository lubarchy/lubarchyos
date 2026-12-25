#!/usr/bin/env bash
set -euo pipefail

if [[ "${1:-}" == "--mcp" ]]; then
    exec python3 /usr/local/bin/hexstrike-mcp.py
fi

if [[ "${1:-}" == "--version" ]]; then
    echo "lubarchy/hexstrike"
    tools=(
        ffuf
        subfinder
        httpx
        dnsx
        nuclei
        anew
        waybackurls
        nmap
        dig
        whois
        curl
        jq
        openssl
        nc
        ping
        traceroute
        python3
    )
    for tool in "${tools[@]}"; do
        if path="$(command -v "$tool" 2>/dev/null)"; then
            echo "  [ok] $tool ($path)"
        else
            echo "  [missing] $tool"
        fi
    done
    exit 0
fi

exec "$@"
