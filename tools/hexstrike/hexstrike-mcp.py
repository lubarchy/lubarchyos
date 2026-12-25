#!/usr/bin/env python3
"""Zero-dependency stdio JSON-RPC 2.0 MCP server for lubarchy/hexstrike."""

from __future__ import annotations

import ipaddress
import json
import os
import re
import shutil
import subprocess
import sys
from typing import Any
from urllib.parse import urlsplit

PROTOCOL_VERSION = "2024-11-05"
SERVER_NAME = "lubarchy-hexstrike"
SERVER_VERSION = "1.0.0"

WORKSPACE_ROOT = os.path.realpath("/workspace")
MAX_OUTPUT_CHARS = 32768
MAX_FILE_ENTRIES = 500
DEFAULT_FILE_ENTRIES = 200
MAX_DEPTH_LIMIT = 5
DEFAULT_DEPTH = 3

TRACKED_TOOLS: list[tuple[str, list[str]]] = [
    ("ffuf", ["-V"]),
    ("subfinder", ["-version", "-disable-update-check"]),
    ("httpx", ["-version", "-disable-update-check"]),
    ("dnsx", ["-version", "-disable-update-check"]),
    ("nuclei", ["-version", "-disable-update-check"]),
    ("anew", []),
    ("waybackurls", []),
    ("nmap", ["--version"]),
    ("dig", ["-v"]),
    ("whois", ["--version"]),
    ("curl", ["--version"]),
    ("jq", ["--version"]),
    ("openssl", ["version"]),
    ("nc", ["-h"]),
    ("ping", ["-V"]),
    ("traceroute", ["--version"]),
    ("python3", ["--version"]),
]

ALLOWED_DNS_TYPES = frozenset(
    {"A", "AAAA", "CNAME", "MX", "TXT", "NS", "SOA", "PTR", "SRV", "CAA"}
)

HOST_LABEL_RE = re.compile(r"^[A-Za-z0-9](?:[A-Za-z0-9-]{0,61}[A-Za-z0-9])?$")
FORBIDDEN_CHARS_RE = re.compile(r"[\x00-\x20\x7f;|&`$(){}\[\]<>'\"\\!*?~#]")
URL_ALLOWED_RE = re.compile(r"^[A-Za-z0-9:/._~%+=-]+(?:\?[A-Za-z0-9._~%&=+-]*)?$")
ANSI_ESCAPE_RE = re.compile(r"\x1b\[[0-9;]*[A-Za-z]")

TOOLS_SCHEMA: list[dict[str, Any]] = [
    {
        "name": "list_tools",
        "description": "List installed network and reconnaissance tools with their paths and versions.",
        "inputSchema": {
            "type": "object",
            "properties": {},
            "additionalProperties": False,
        },
    },
    {
        "name": "workspace_files",
        "description": "List files inside /workspace with bounded depth and entry count.",
        "inputSchema": {
            "type": "object",
            "properties": {
                "subpath": {
                    "type": "string",
                    "description": "Optional relative subdirectory inside /workspace.",
                },
                "max_depth": {
                    "type": "integer",
                    "minimum": 1,
                    "maximum": MAX_DEPTH_LIMIT,
                    "description": f"Maximum traversal depth (default {DEFAULT_DEPTH}, max {MAX_DEPTH_LIMIT}).",
                },
                "max_entries": {
                    "type": "integer",
                    "minimum": 1,
                    "maximum": MAX_FILE_ENTRIES,
                    "description": f"Maximum entries to return (default {DEFAULT_FILE_ENTRIES}, max {MAX_FILE_ENTRIES}).",
                },
            },
            "additionalProperties": False,
        },
    },
    {
        "name": "http_headers",
        "description": "Fetch HTTP response headers via curl -sSI --max-time 10. Requires confirm=true.",
        "inputSchema": {
            "type": "object",
            "properties": {
                "url": {
                    "type": "string",
                    "description": "Target HTTP or HTTPS URL.",
                },
                "confirm": {
                    "type": "boolean",
                    "description": "Must be strictly true to authorize this active network request.",
                },
            },
            "required": ["url", "confirm"],
            "additionalProperties": False,
        },
    },
    {
        "name": "dns_lookup",
        "description": "Query DNS records via dig +short. Requires confirm=true.",
        "inputSchema": {
            "type": "object",
            "properties": {
                "domain": {
                    "type": "string",
                    "description": "Target hostname or domain name.",
                },
                "record_type": {
                    "type": "string",
                    "enum": sorted(ALLOWED_DNS_TYPES),
                    "description": "DNS record type (default A).",
                },
                "confirm": {
                    "type": "boolean",
                    "description": "Must be strictly true to authorize this active network request.",
                },
            },
            "required": ["domain", "confirm"],
            "additionalProperties": False,
        },
    },
    {
        "name": "http_probe",
        "description": "Probe an HTTP/HTTPS URL via httpx -silent. Requires confirm=true.",
        "inputSchema": {
            "type": "object",
            "properties": {
                "url": {
                    "type": "string",
                    "description": "Target HTTP or HTTPS URL.",
                },
                "confirm": {
                    "type": "boolean",
                    "description": "Must be strictly true to authorize this active network request.",
                },
            },
            "required": ["url", "confirm"],
            "additionalProperties": False,
        },
    },
    {
        "name": "subdomain_enum",
        "description": "Enumerate subdomains via subfinder -silent -d <domain>. Requires confirm=true.",
        "inputSchema": {
            "type": "object",
            "properties": {
                "domain": {
                    "type": "string",
                    "description": "Target domain name.",
                },
                "confirm": {
                    "type": "boolean",
                    "description": "Must be strictly true to authorize this active network request.",
                },
            },
            "required": ["domain", "confirm"],
            "additionalProperties": False,
        },
    },
    {
        "name": "port_scan",
        "description": "Run a TCP connect scan of the top 100 ports via nmap -sT -Pn --top-ports 100. Requires confirm=true.",
        "inputSchema": {
            "type": "object",
            "properties": {
                "target": {
                    "type": "string",
                    "description": "Single target hostname, IPv4 address, or IPv6 address.",
                },
                "confirm": {
                    "type": "boolean",
                    "description": "Must be strictly true to authorize this active network scan.",
                },
            },
            "required": ["target", "confirm"],
            "additionalProperties": False,
        },
    },
]


def _text_result(text: str, *, is_error: bool = False) -> dict[str, Any]:
    return {
        "content": [{"type": "text", "text": text}],
        "isError": is_error,
    }


def _truncate(text: str, limit: int = MAX_OUTPUT_CHARS) -> str:
    if len(text) <= limit:
        return text
    return text[:limit] + f"\n... [truncated {len(text) - limit} chars]"


def _require_confirm(args: dict[str, Any], tool_name: str) -> dict[str, Any] | None:
    if args.get("confirm") is not True:
        return _text_result(
            f"Safety gate blocked '{tool_name}': explicit confirmation is required "
            "(pass confirm: true only for targets you are authorized to test).",
            is_error=True,
        )
    return None


def _reject_unexpected_keys(args: dict[str, Any], allowed: set[str]) -> str | None:
    extra = sorted(set(args.keys()) - allowed)
    if extra:
        return f"Unexpected argument(s): {', '.join(extra)}"
    return None


def _basic_target_check(value: Any, label: str) -> str:
    if not isinstance(value, str) or not value:
        raise ValueError(f"{label} must be a non-empty string")
    if value.startswith("-"):
        raise ValueError(f"{label} must not start with '-'")
    if FORBIDDEN_CHARS_RE.search(value):
        raise ValueError(f"{label} contains forbidden characters or whitespace")
    return value


def _is_valid_hostname(host: str) -> bool:
    if len(host) > 253 or host.endswith("."):
        return False
    labels = host.split(".")
    return all(HOST_LABEL_RE.match(label) is not None for label in labels)


def _validate_domain(value: Any) -> str:
    domain = _basic_target_check(value, "domain")
    if not _is_valid_hostname(domain):
        raise ValueError("domain must be a valid RFC-1123 hostname without trailing dot")
    return domain


def _validate_target_host_or_ip(value: Any) -> tuple[str, bool]:
    """Return (validated_target, is_ipv6)."""
    target = _basic_target_check(value, "target")
    try:
        ip = ipaddress.ip_address(target)
        return str(ip), ip.version == 6
    except ValueError:
        pass
    if not _is_valid_hostname(target):
        raise ValueError("target must be a valid hostname, IPv4 address, or IPv6 address")
    return target, False


def _validate_url(value: Any) -> str:
    raw = _basic_target_check(value, "url")
    if len(raw) > 2048:
        raise ValueError("url exceeds maximum length of 2048 characters")
    if not URL_ALLOWED_RE.match(raw):
        raise ValueError("url contains disallowed characters")
    parsed = urlsplit(raw)
    if parsed.scheme not in ("http", "https"):
        raise ValueError("url scheme must be http or https")
    if parsed.username is not None or parsed.password is not None:
        raise ValueError("url must not contain embedded credentials")
    if not parsed.hostname:
        raise ValueError("url must include a valid host")
    try:
        ipaddress.ip_address(parsed.hostname)
    except ValueError:
        if not _is_valid_hostname(parsed.hostname):
            raise ValueError("url host must be a valid hostname or IP address")
    try:
        port = parsed.port
    except ValueError as exc:
        raise ValueError("url port is invalid") from exc
    if port is not None and not (1 <= port <= 65535):
        raise ValueError("url port must be between 1 and 65535")
    return raw


def _run_cmd(cmd: list[str], timeout: int) -> tuple[int, str, str]:
    env = {
        "PATH": os.environ.get("PATH", "/usr/local/bin:/usr/bin:/bin"),
        "HOME": os.environ.get("HOME", "/home/hexstrike"),
        "LANG": "C.UTF-8",
        "TERM": "dumb",
    }
    proc = subprocess.run(
        cmd,
        shell=False,
        capture_output=True,
        text=True,
        errors="replace",
        timeout=timeout,
        env=env,
        cwd=WORKSPACE_ROOT,
    )
    return proc.returncode, proc.stdout, proc.stderr


def _format_cmd_result(rc: int, stdout: str, stderr: str) -> dict[str, Any]:
    parts: list[str] = []
    if stdout.strip():
        parts.append(stdout.rstrip())
    if stderr.strip():
        parts.append(f"[stderr]\n{stderr.rstrip()}")
    body = _truncate("\n\n".join(parts) if parts else "(no output)")
    if rc != 0:
        return _text_result(f"Exit code {rc}\n{body}", is_error=True)
    return _text_result(body, is_error=False)


def _extract_version_line(output: str) -> str:
    lines = [ANSI_ESCAPE_RE.sub("", line).strip() for line in output.splitlines()]
    lines = [line for line in lines if line]
    for line in lines:
        if "version:" in line.lower() or "engine version" in line.lower():
            return line[:160]
    for line in lines:
        if "version" in line.lower() and not line.startswith("WARNING:"):
            return line[:160]
    return lines[0][:160] if lines else ""


def _tool_list_tools(args: dict[str, Any]) -> dict[str, Any]:
    err = _reject_unexpected_keys(args, set())
    if err:
        return _text_result(err, is_error=True)

    rows: list[dict[str, Any]] = []
    for name, version_args in TRACKED_TOOLS:
        path = shutil.which(name)
        entry: dict[str, Any] = {
            "name": name,
            "available": path is not None,
            "path": path,
            "version": None,
        }
        if path and version_args:
            try:
                _, stdout, stderr = _run_cmd([path, *version_args], timeout=5)
                entry["version"] = _extract_version_line(f"{stdout}\n{stderr}") or None
            except (subprocess.TimeoutExpired, OSError):
                entry["version"] = None
        rows.append(entry)

    return _text_result(json.dumps({"tools": rows}, indent=2))


def _tool_workspace_files(args: dict[str, Any]) -> dict[str, Any]:
    err = _reject_unexpected_keys(args, {"subpath", "max_depth", "max_entries"})
    if err:
        return _text_result(err, is_error=True)

    subpath = args.get("subpath", ".")
    if not isinstance(subpath, str) or "\x00" in subpath:
        return _text_result("subpath must be a string without NUL bytes", is_error=True)
    if os.path.isabs(subpath) or subpath.startswith("-"):
        return _text_result("subpath must be a relative path inside /workspace", is_error=True)

    max_depth = args.get("max_depth", DEFAULT_DEPTH)
    max_entries = args.get("max_entries", DEFAULT_FILE_ENTRIES)
    if not isinstance(max_depth, int) or isinstance(max_depth, bool) or not (1 <= max_depth <= MAX_DEPTH_LIMIT):
        return _text_result(f"max_depth must be an integer between 1 and {MAX_DEPTH_LIMIT}", is_error=True)
    if not isinstance(max_entries, int) or isinstance(max_entries, bool) or not (1 <= max_entries <= MAX_FILE_ENTRIES):
        return _text_result(f"max_entries must be an integer between 1 and {MAX_FILE_ENTRIES}", is_error=True)

    base = os.path.realpath(os.path.join(WORKSPACE_ROOT, subpath))
    if os.path.commonpath([WORKSPACE_ROOT, base]) != WORKSPACE_ROOT:
        return _text_result("Path traversal outside /workspace is blocked", is_error=True)
    if not os.path.isdir(base):
        return _text_result(f"Directory not found in workspace: {subpath}", is_error=True)

    entries: list[dict[str, Any]] = []
    truncated = False

    for current_root, dirs, files in os.walk(base, followlinks=False):
        rel_root = os.path.relpath(current_root, base)
        depth = 0 if rel_root == "." else rel_root.count(os.sep) + 1
        dirs.sort()
        files.sort()

        if depth >= max_depth:
            dirs[:] = []

        for dname in list(dirs):
            full = os.path.join(current_root, dname)
            if os.path.islink(full):
                dirs.remove(dname)
                continue
            resolved = os.path.realpath(full)
            if os.path.commonpath([WORKSPACE_ROOT, resolved]) != WORKSPACE_ROOT:
                dirs.remove(dname)
                continue
            entries.append({"path": os.path.relpath(full, WORKSPACE_ROOT), "type": "dir"})
            if len(entries) >= max_entries:
                truncated = True
                break

        if truncated:
            break

        for fname in files:
            full = os.path.join(current_root, fname)
            if os.path.islink(full):
                resolved = os.path.realpath(full)
                if os.path.commonpath([WORKSPACE_ROOT, resolved]) != WORKSPACE_ROOT:
                    continue
                entries.append({"path": os.path.relpath(full, WORKSPACE_ROOT), "type": "symlink"})
            else:
                try:
                    size = os.path.getsize(full)
                except OSError:
                    size = None
                entries.append({"path": os.path.relpath(full, WORKSPACE_ROOT), "type": "file", "size": size})
            if len(entries) >= max_entries:
                truncated = True
                break

        if truncated:
            break

    return _text_result(
        json.dumps(
            {
                "root": WORKSPACE_ROOT,
                "count": len(entries),
                "truncated": truncated,
                "entries": entries,
            },
            indent=2,
        )
    )


def _tool_http_headers(args: dict[str, Any]) -> dict[str, Any]:
    err = _reject_unexpected_keys(args, {"url", "confirm"})
    if err:
        return _text_result(err, is_error=True)
    gate = _require_confirm(args, "http_headers")
    if gate is not None:
        return gate
    try:
        url = _validate_url(args.get("url"))
    except ValueError as exc:
        return _text_result(str(exc), is_error=True)

    try:
        rc, stdout, stderr = _run_cmd(
            ["curl", "-sSI", "--max-time", "10", "--max-redirs", "3", "--", url],
            timeout=15,
        )
    except subprocess.TimeoutExpired:
        return _text_result("http_headers timed out after 15s", is_error=True)
    except OSError as exc:
        return _text_result(f"Failed to execute curl: {exc}", is_error=True)
    return _format_cmd_result(rc, stdout, stderr)


def _tool_dns_lookup(args: dict[str, Any]) -> dict[str, Any]:
    err = _reject_unexpected_keys(args, {"domain", "record_type", "confirm"})
    if err:
        return _text_result(err, is_error=True)
    gate = _require_confirm(args, "dns_lookup")
    if gate is not None:
        return gate
    try:
        domain = _validate_domain(args.get("domain"))
    except ValueError as exc:
        return _text_result(str(exc), is_error=True)

    record_type = args.get("record_type", "A")
    if not isinstance(record_type, str) or record_type.upper() not in ALLOWED_DNS_TYPES:
        return _text_result(
            f"record_type must be one of: {', '.join(sorted(ALLOWED_DNS_TYPES))}",
            is_error=True,
        )
    record_type = record_type.upper()

    try:
        rc, stdout, stderr = _run_cmd(
            ["dig", "+short", "+time=5", "+tries=1", domain, record_type],
            timeout=15,
        )
    except subprocess.TimeoutExpired:
        return _text_result("dns_lookup timed out after 15s", is_error=True)
    except OSError as exc:
        return _text_result(f"Failed to execute dig: {exc}", is_error=True)
    return _format_cmd_result(rc, stdout, stderr)


def _tool_http_probe(args: dict[str, Any]) -> dict[str, Any]:
    err = _reject_unexpected_keys(args, {"url", "confirm"})
    if err:
        return _text_result(err, is_error=True)
    gate = _require_confirm(args, "http_probe")
    if gate is not None:
        return gate
    try:
        url = _validate_url(args.get("url"))
    except ValueError as exc:
        return _text_result(str(exc), is_error=True)

    try:
        rc, stdout, stderr = _run_cmd(
            ["httpx", "-silent", "-no-color", "-disable-update-check", "-u", url],
            timeout=30,
        )
    except subprocess.TimeoutExpired:
        return _text_result("http_probe timed out after 30s", is_error=True)
    except OSError as exc:
        return _text_result(f"Failed to execute httpx: {exc}", is_error=True)
    return _format_cmd_result(rc, stdout, stderr)


def _tool_subdomain_enum(args: dict[str, Any]) -> dict[str, Any]:
    err = _reject_unexpected_keys(args, {"domain", "confirm"})
    if err:
        return _text_result(err, is_error=True)
    gate = _require_confirm(args, "subdomain_enum")
    if gate is not None:
        return gate
    try:
        domain = _validate_domain(args.get("domain"))
    except ValueError as exc:
        return _text_result(str(exc), is_error=True)

    try:
        rc, stdout, stderr = _run_cmd(
            ["subfinder", "-silent", "-disable-update-check", "-d", domain],
            timeout=60,
        )
    except subprocess.TimeoutExpired:
        return _text_result("subdomain_enum timed out after 60s", is_error=True)
    except OSError as exc:
        return _text_result(f"Failed to execute subfinder: {exc}", is_error=True)
    return _format_cmd_result(rc, stdout, stderr)


def _tool_port_scan(args: dict[str, Any]) -> dict[str, Any]:
    err = _reject_unexpected_keys(args, {"target", "confirm"})
    if err:
        return _text_result(err, is_error=True)
    gate = _require_confirm(args, "port_scan")
    if gate is not None:
        return gate
    try:
        target, is_ipv6 = _validate_target_host_or_ip(args.get("target"))
    except ValueError as exc:
        return _text_result(str(exc), is_error=True)

    cmd = ["nmap", "-sT", "-Pn", "--top-ports", "100"]
    if is_ipv6:
        cmd.append("-6")
    cmd.extend(["--", target])

    try:
        rc, stdout, stderr = _run_cmd(cmd, timeout=90)
    except subprocess.TimeoutExpired:
        return _text_result("port_scan timed out after 90s", is_error=True)
    except OSError as exc:
        return _text_result(f"Failed to execute nmap: {exc}", is_error=True)
    return _format_cmd_result(rc, stdout, stderr)


TOOL_HANDLERS = {
    "list_tools": _tool_list_tools,
    "workspace_files": _tool_workspace_files,
    "http_headers": _tool_http_headers,
    "dns_lookup": _tool_dns_lookup,
    "http_probe": _tool_http_probe,
    "subdomain_enum": _tool_subdomain_enum,
    "port_scan": _tool_port_scan,
}


def _send(payload: dict[str, Any]) -> None:
    sys.stdout.write(json.dumps(payload, separators=(",", ":")) + "\n")
    sys.stdout.flush()


def _error_response(req_id: Any, code: int, message: str) -> dict[str, Any]:
    return {
        "jsonrpc": "2.0",
        "id": req_id,
        "error": {"code": code, "message": message},
    }


def _handle_request(msg: Any) -> dict[str, Any] | None:
    if not isinstance(msg, dict) or msg.get("jsonrpc") != "2.0":
        req_id = msg.get("id") if isinstance(msg, dict) else None
        return _error_response(req_id, -32600, "Invalid Request")

    method = msg.get("method")
    if not isinstance(method, str):
        return _error_response(msg.get("id"), -32600, "Invalid Request: missing method")

    has_id = "id" in msg
    req_id = msg.get("id")
    params = msg.get("params")
    if params is None:
        params = {}
    elif not isinstance(params, dict):
        return _error_response(req_id, -32602, "Invalid params: expected object") if has_id else None

    if method == "notifications/initialized" or (not has_id and method.startswith("notifications/")):
        return None

    if method == "initialize":
        result = {
            "protocolVersion": PROTOCOL_VERSION,
            "capabilities": {"tools": {"listChanged": False}},
            "serverInfo": {"name": SERVER_NAME, "version": SERVER_VERSION},
        }
        return {"jsonrpc": "2.0", "id": req_id, "result": result} if has_id else None

    if method == "ping":
        return {"jsonrpc": "2.0", "id": req_id, "result": {}} if has_id else None

    if method == "tools/list":
        return {"jsonrpc": "2.0", "id": req_id, "result": {"tools": TOOLS_SCHEMA}} if has_id else None

    if method == "tools/call":
        name = params.get("name")
        arguments = params.get("arguments", {})
        if not isinstance(name, str) or not isinstance(arguments, dict):
            return _error_response(req_id, -32602, "Invalid params: expected name (str) and arguments (obj)") if has_id else None
        handler = TOOL_HANDLERS.get(name)
        if handler is None:
            return _error_response(req_id, -32602, f"Unknown tool: {name}") if has_id else None
        result = handler(arguments)
        return {"jsonrpc": "2.0", "id": req_id, "result": result} if has_id else None

    return _error_response(req_id, -32601, f"Method not found: {method}") if has_id else None


def main() -> int:
    for line in sys.stdin:
        stripped = line.strip()
        if not stripped:
            continue
        try:
            msg = json.loads(stripped)
        except json.JSONDecodeError as exc:
            _send(_error_response(None, -32700, f"Parse error: {exc.msg}"))
            continue
        response = _handle_request(msg)
        if response is not None:
            _send(response)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
