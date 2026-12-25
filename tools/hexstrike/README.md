# Hexstrike Container & MCP Server

Rootless Podman image (`lubarchy/hexstrike:latest`) bundling standard network diagnostics and security assessment utilities alongside a zero-dependency Python 3 stdio JSON-RPC 2.0 MCP server.

Use only against systems and networks you own or have explicit authorization to test.

## Architecture

- **Builder stage**: `docker.io/library/golang:1.27-bookworm` compiles static Go binaries (`CGO_ENABLED=0`, `-trimpath`, `-ldflags="-s -w"`) into `/out/bin/`.
- **Runtime stage**: `docker.io/library/debian:bookworm-slim` with standard CLI tools, running as non-root user `hexstrike` (UID/GID `1000`) with working directory `/workspace`.
- **Entrypoint**: `/usr/local/bin/entrypoint.sh` dispatches `--mcp`, `--version`, or executes the provided command.

## Included Tools

### Compiled Go Binaries
- `ffuf`
- `subfinder`
- `httpx`
- `dnsx`
- `nuclei`
- `anew`
- `waybackurls`

### System Packages
- `nmap`
- `dnsutils` (`dig`)
- `whois`
- `curl`
- `ca-certificates`
- `python3`
- `jq`
- `openssl`
- `netcat-openbsd` (`nc`)
- `iputils-ping` (`ping`)
- `traceroute`

## Build

```bash
podman build \
  -t lubarchy/hexstrike:latest \
  -f tools/hexstrike/Containerfile \
  tools/hexstrike
```

## Usage

Check image and installed tools:

```bash
podman run --rm localhost/lubarchy/hexstrike:latest --version
```

Run the stdio MCP server:

```bash
podman run --rm -i \
  -v "$PWD:/workspace" \
  -w /workspace \
  localhost/lubarchy/hexstrike:latest --mcp
```

Run any included binary directly:

```bash
podman run --rm \
  -v "$PWD:/workspace" \
  -w /workspace \
  localhost/lubarchy/hexstrike:latest dig --help
```

## MCP Server (`hexstrike-mcp.py`)

Protocol version: `2024-11-05` (JSON-RPC 2.0 over stdio).
Supported methods: `initialize`, `notifications/initialized`, `ping`, `tools/list`, `tools/call`.

| Tool | Confirmation Required | Behavior |
|------|-----------------------|----------|
| `list_tools` | No | Reports installed tool availability, paths, and versions |
| `workspace_files` | No | Lists `/workspace` entries with bounded depth/count and traversal protection |
| `http_headers` | `confirm: true` | Runs `curl -sSI --max-time 10 --max-redirs 3 -- <url>` |
| `dns_lookup` | `confirm: true` | Runs `dig +short +time=5 +tries=1 <domain> <record_type>` |
| `http_probe` | `confirm: true` | Runs `httpx -silent -no-color -disable-update-check -u <url>` |
| `subdomain_enum` | `confirm: true` | Runs `subfinder -silent -disable-update-check -d <domain>` |
| `port_scan` | `confirm: true` | Runs `nmap -sT -Pn --top-ports 100 [--] <target>` |

### Safety Controls
- Active network tools fail with `isError: true` unless `confirm` is strictly boolean `true`.
- All subprocess calls use allowlisted argument lists with `shell=False`, explicit timeouts, and output truncation.
- Targets reject leading `-`, whitespace, control characters, and shell metacharacters.
- URLs are restricted to `http` and `https` without embedded credentials.
- `workspace_files` blocks path traversal and symlinks resolving outside `/workspace`.
