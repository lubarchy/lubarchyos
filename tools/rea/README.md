# REA (Reverse Engineering & Analysis)

Containerized, read-only binary inspection image and zero-dependency Python 3 stdio MCP server.

## Files

- `Containerfile`: Debian Bookworm slim image running as non-root user `rea` (`1000:1000`) with `binutils`, `elfutils`, `file`, `xxd`, `gdb`, `python3`, `coreutils`, and `jq`.
- `entrypoint.sh`: Container entrypoint supporting `--mcp`, `--version`, or passing through a command.
- `rea-mcp.py`: Stdio JSON-RPC 2.0 MCP server (`protocolVersion: "2024-11-05"`).
- `rea.sh`: Convenience wrapper script for launching the container.

## Security Model

- Runs as non-root user `rea` (UID/GID `1000`) with `WORKDIR /workspace`.
- Designed to run with `--network=none`, `--read-only`, `--tmpfs /tmp:rw,noexec,nosuid,size=128m`, and `-v "$PWD:/workspace:ro"`.
- `rea-mcp.py` enforces strict `/workspace` containment via `os.path.realpath` and `os.path.commonpath`, rejecting absolute paths outside `/workspace`, `..` traversal, and symlinks escaping `/workspace`.
- All subprocesses run with `shell=False`, explicit timeouts, minimal environment, and a 64 KiB output cap.

## Build

```bash
podman build -t lubarchy/rea:latest -f tools/rea/Containerfile tools/rea
```

## Verify

```bash
podman run --rm --network=none --read-only \
    --tmpfs /tmp:rw,noexec,nosuid,size=128m \
    localhost/lubarchy/rea:latest --version
```

## Run MCP Server

```bash
podman run --rm -i --network=none --read-only \
    --tmpfs /tmp:rw,noexec,nosuid,size=128m \
    -v "$PWD:/workspace:ro" \
    localhost/lubarchy/rea:latest --mcp
```

## MCP Tools

| Tool | Parameters | Description |
| --- | --- | --- |
| `list_tools` | none | List installed analysis tools and versions. |
| `workspace_list` | `subdir?`, `max_depth?` | List entries inside `/workspace` (max depth 1-10, capped at 500 entries). |
| `file_identify` | `target` | Run `file -b` on a file in `/workspace`. |
| `elf_headers` | `target` | Run `readelf -h -S` on a file in `/workspace`. |
| `symbols_list` | `target` | Run `nm -C --defined-only`, falling back to `nm -D -C` for stripped binaries. |
| `extract_strings` | `target`, `min_len?`, `limit?` | Run `strings -n <min_len>` (clamped 2-256, limit 1-5000 lines). |
| `hexdump` | `target`, `offset?`, `length?` | Run `xxd -l <length> -s <offset>` (length clamped 1-4096 bytes). |
| `disassemble` | `target`, `symbol?` | Run `objdump -d -M intel` (optional `--disassemble=<symbol>`), truncated at 64 KiB. |
