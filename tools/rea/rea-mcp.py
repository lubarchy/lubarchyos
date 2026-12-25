#!/usr/bin/env python3
"""Zero-dependency stdio JSON-RPC 2.0 MCP server for read-only binary inspection."""

import json
import os
import re
import selectors
import shutil
import stat
import subprocess
import sys
import time
from pathlib import Path
from typing import Any, Callable, Dict, List, Optional, Tuple

PROTOCOL_VERSION = "2024-11-05"
SERVER_NAME = "lubarchy-rea"
SERVER_VERSION = "1.0.0"

WORKSPACE_ROOT = os.path.realpath("/workspace")
DEFAULT_TIMEOUT_SECS = 30
MAX_OUTPUT_BYTES = 64 * 1024
MAX_WORKSPACE_ENTRIES = 500
MAX_HEXDUMP_LENGTH = 4096
MAX_STRINGS_LIMIT = 5000
MAX_SYMBOL_LENGTH = 256

SYMBOL_RE = re.compile(r"^[A-Za-z0-9_.@$:<>~+\-*&\[\]() ,]+$")

SAFE_ENV = {
    "PATH": "/usr/local/bin:/usr/bin:/bin",
    "LC_ALL": "C",
}

TOOL_VERSION_SPECS: List[Tuple[str, str, List[str]]] = [
    ("readelf", "readelf", ["--version"]),
    ("objdump", "objdump", ["--version"]),
    ("nm", "nm", ["--version"]),
    ("strings", "strings", ["--version"]),
    ("eu-readelf", "eu-readelf", ["--version"]),
    ("file", "file", ["--version"]),
    ("xxd", "xxd", ["-v"]),
    ("gdb", "gdb", ["--version"]),
    ("python3", "python3", ["--version"]),
    ("jq", "jq", ["--version"]),
    ("coreutils", "ls", ["--version"]),
]


class ToolError(Exception):
    """Expected user-facing tool or validation error."""


def _is_within_workspace(real_path: str) -> bool:
    try:
        return os.path.commonpath([WORKSPACE_ROOT, real_path]) == WORKSPACE_ROOT
    except ValueError:
        return False


def resolve_workspace_path(
    raw_path: Any,
    *,
    expect_file: bool = False,
    expect_dir: bool = False,
) -> str:
    """Resolve and strictly confine a path to /workspace."""
    if not isinstance(raw_path, str):
        raise ToolError("Path must be a string.")
    if not raw_path or "\x00" in raw_path:
        raise ToolError("Path must be non-empty and must not contain NUL bytes.")

    # Reject explicit parent-directory traversal segments.
    if ".." in Path(raw_path).parts:
        raise ToolError("Path traversal ('..') is not permitted.")

    if os.path.isabs(raw_path):
        candidate = raw_path
    else:
        candidate = os.path.join(WORKSPACE_ROOT, raw_path)

    resolved = os.path.realpath(candidate)
    if not _is_within_workspace(resolved):
        raise ToolError("Path escapes /workspace.")

    if not os.path.exists(resolved):
        raise ToolError(f"Path not found in /workspace: {raw_path}")

    st = os.stat(resolved)
    if expect_file and not stat.S_ISREG(st.st_mode):
        raise ToolError(f"Target is not a regular file: {raw_path}")
    if expect_dir and not stat.S_ISDIR(st.st_mode):
        raise ToolError(f"Target is not a directory: {raw_path}")

    return resolved


def _clamp_int(value: Any, name: str, default: int, min_val: int, max_val: int) -> int:
    if value is None:
        return default
    if isinstance(value, bool) or not isinstance(value, int):
        raise ToolError(f"'{name}' must be an integer.")
    if value < min_val:
        return min_val
    if value > max_val:
        return max_val
    return value


def _truncate_utf8(data: bytes, max_bytes: int) -> Tuple[str, bool]:
    if len(data) <= max_bytes:
        return data.decode("utf-8", errors="replace"), False
    text = data[:max_bytes].decode("utf-8", errors="replace")
    return text, True


def run_command(
    cmd: List[str],
    *,
    timeout: int = DEFAULT_TIMEOUT_SECS,
    max_bytes: int = MAX_OUTPUT_BYTES,
    line_limit: Optional[int] = None,
) -> Tuple[int, str, str, bool]:
    """Execute a command without a shell, enforcing timeout and byte/line caps."""
    if not cmd or shutil.which(cmd[0]) is None:
        raise ToolError(f"Tool not available: {cmd[0] if cmd else ''}")

    proc = subprocess.Popen(
        cmd,
        shell=False,
        stdin=subprocess.DEVNULL,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        env=SAFE_ENV,
    )

    sel = selectors.DefaultSelector()
    assert proc.stdout is not None and proc.stderr is not None
    sel.register(proc.stdout, selectors.EVENT_READ, data="stdout")
    sel.register(proc.stderr, selectors.EVENT_READ, data="stderr")

    stdout_buf = bytearray()
    stderr_buf = bytearray()
    stdout_lines = 0
    truncated = False
    timed_out = False
    deadline = time.monotonic() + timeout
    stderr_cap = min(max_bytes, 16 * 1024)

    try:
        while sel.get_map():
            remaining = deadline - time.monotonic()
            if remaining <= 0:
                timed_out = True
                try:
                    proc.kill()
                except OSError:
                    pass
                break

            events = sel.select(timeout=min(remaining, 0.25))
            if not events:
                continue

            for key, _ in events:
                stream = key.fileobj
                chunk = os.read(stream.fileno(), 4096)
                if not chunk:
                    sel.unregister(stream)
                    continue

                if key.data == "stdout":
                    if line_limit is not None:
                        parts = chunk.splitlines(keepends=True)
                        for part in parts:
                            if stdout_lines >= line_limit:
                                truncated = True
                                break
                            remaining_bytes = (max_bytes + 1) - len(stdout_buf)
                            if remaining_bytes <= 0:
                                truncated = True
                                break
                            stdout_buf.extend(part[:remaining_bytes])
                            if len(stdout_buf) > max_bytes:
                                del stdout_buf[max_bytes:]
                                truncated = True
                                break
                            if part.endswith(b"\n"):
                                stdout_lines += 1
                    else:
                        remaining_bytes = (max_bytes + 1) - len(stdout_buf)
                        if remaining_bytes > 0:
                            stdout_buf.extend(chunk[:remaining_bytes])
                        if len(stdout_buf) > max_bytes:
                            del stdout_buf[max_bytes:]
                            truncated = True

                    if truncated:
                        try:
                            proc.kill()
                        except OSError:
                            pass
                        break
                else:
                    if len(stderr_buf) < stderr_cap:
                        stderr_buf.extend(chunk[: stderr_cap - len(stderr_buf)])

            if truncated:
                break
    finally:
        sel.close()
        try:
            proc.stdout.close()
        except OSError:
            pass
        try:
            proc.stderr.close()
        except OSError:
            pass
        try:
            rc = proc.wait(timeout=2)
        except subprocess.TimeoutExpired:
            try:
                proc.kill()
            except OSError:
                pass
            rc = proc.wait(timeout=2)

    if timed_out:
        raise ToolError(f"Command timed out after {timeout}s: {cmd[0]}")

    stdout_text, out_cut = _truncate_utf8(bytes(stdout_buf), max_bytes)
    stderr_text, _ = _truncate_utf8(bytes(stderr_buf), stderr_cap)
    return rc, stdout_text, stderr_text, (truncated or out_cut)


def _format_output(stdout_text: str, stderr_text: str, truncated: bool, note: str = "") -> str:
    parts: List[str] = []
    if note:
        parts.append(note)
    if stdout_text:
        parts.append(stdout_text.rstrip("\n"))
    if stderr_text.strip():
        parts.append(f"[stderr]\n{stderr_text.rstrip()}")
    if truncated:
        parts.append(f"[truncated: output capped at {MAX_OUTPUT_BYTES} bytes]")
    return "\n".join(parts) if parts else "(no output)"


def _require_args_dict(arguments: Any) -> Dict[str, Any]:
    if arguments is None:
        return {}
    if not isinstance(arguments, dict):
        raise ToolError("Tool arguments must be a JSON object.")
    return arguments


def tool_list_tools(arguments: Any) -> Tuple[str, bool]:
    _require_args_dict(arguments)
    lines = ["Installed analysis tools:"]
    for label, binary, ver_args in TOOL_VERSION_SPECS:
        path = shutil.which(binary)
        if not path:
            lines.append(f"- {label}: missing")
            continue
        try:
            rc, out, err, _ = run_command([binary, *ver_args], timeout=5, max_bytes=4096)
            combined = (out or err).splitlines()
            first = combined[0].strip() if combined else f"available (exit {rc})"
            lines.append(f"- {label}: {first}")
        except ToolError as exc:
            lines.append(f"- {label}: available ({exc})")
    return "\n".join(lines), False


def tool_workspace_list(arguments: Any) -> Tuple[str, bool]:
    args = _require_args_dict(arguments)
    subdir = args.get("subdir", ".")
    max_depth = _clamp_int(args.get("max_depth"), "max_depth", default=3, min_val=1, max_val=10)
    root_dir = resolve_workspace_path(subdir, expect_dir=True)

    entries: List[str] = []
    truncated = False

    def walk(current_dir: str, depth: int) -> None:
        nonlocal truncated
        if depth > max_depth or truncated:
            return
        try:
            with os.scandir(current_dir) as it:
                children = sorted(it, key=lambda e: e.name)
        except OSError as exc:
            rel_err = os.path.relpath(current_dir, WORKSPACE_ROOT)
            entries.append(f"[unreadable] {rel_err}: {exc.strerror}")
            return

        for entry in children:
            if len(entries) >= MAX_WORKSPACE_ENTRIES:
                truncated = True
                return
            rel = os.path.relpath(entry.path, WORKSPACE_ROOT)
            try:
                if entry.is_symlink():
                    real_target = os.path.realpath(entry.path)
                    if not _is_within_workspace(real_target):
                        entries.append(f"{rel} [symlink -> outside /workspace, blocked]")
                    else:
                        target_rel = os.path.relpath(real_target, WORKSPACE_ROOT)
                        entries.append(f"{rel} [symlink -> {target_rel}]")
                    continue
                if entry.is_dir(follow_symlinks=False):
                    entries.append(f"{rel}/")
                    walk(entry.path, depth + 1)
                else:
                    size = entry.stat(follow_symlinks=False).st_size
                    entries.append(f"{rel} ({size} bytes)")
            except OSError as exc:
                entries.append(f"{rel} [error: {exc.strerror}]")

    walk(root_dir, 1)
    if not entries:
        return "(empty directory)", False
    if truncated:
        entries.append(f"[truncated: capped at {MAX_WORKSPACE_ENTRIES} entries]")
    return "\n".join(entries), False


def tool_file_identify(arguments: Any) -> Tuple[str, bool]:
    args = _require_args_dict(arguments)
    target = resolve_workspace_path(args.get("target"), expect_file=True)
    rc, out, err, trunc = run_command(["file", "-b", "--", target])
    return _format_output(out, err, trunc), rc != 0


def tool_elf_headers(arguments: Any) -> Tuple[str, bool]:
    args = _require_args_dict(arguments)
    target = resolve_workspace_path(args.get("target"), expect_file=True)
    rc, out, err, trunc = run_command(["readelf", "-h", "-S", "--", target])
    return _format_output(out, err, trunc), rc != 0


def tool_symbols_list(arguments: Any) -> Tuple[str, bool]:
    args = _require_args_dict(arguments)
    target = resolve_workspace_path(args.get("target"), expect_file=True)
    rc, out, err, trunc = run_command(["nm", "-C", "--defined-only", "--", target])
    no_syms = (not out.strip()) or ("no symbols" in err.lower()) or ("no symbols" in out.lower())
    if no_syms:
        rc2, out2, err2, trunc2 = run_command(["nm", "-D", "-C", "--", target])
        if out2.strip() and "no symbols" not in out2.lower():
            return (
                _format_output(
                    out2,
                    err2,
                    trunc2,
                    note="[note: no static symbols found; showing dynamic symbols (nm -D -C)]",
                ),
                rc2 != 0,
            )
    return _format_output(out, err, trunc), rc != 0


def tool_extract_strings(arguments: Any) -> Tuple[str, bool]:
    args = _require_args_dict(arguments)
    target = resolve_workspace_path(args.get("target"), expect_file=True)
    min_len = _clamp_int(args.get("min_len"), "min_len", default=4, min_val=2, max_val=256)
    limit = _clamp_int(args.get("limit"), "limit", default=200, min_val=1, max_val=MAX_STRINGS_LIMIT)
    rc, out, err, trunc = run_command(
        ["strings", "-n", str(min_len), "--", target],
        line_limit=limit,
    )
    note = f"[truncated: output limited to {limit} lines / {MAX_OUTPUT_BYTES} bytes]" if trunc else ""
    return _format_output(out, err, False, note=note), (rc != 0 and not trunc)


def tool_hexdump(arguments: Any) -> Tuple[str, bool]:
    args = _require_args_dict(arguments)
    target = resolve_workspace_path(args.get("target"), expect_file=True)
    offset = _clamp_int(args.get("offset"), "offset", default=0, min_val=0, max_val=1 << 50)
    length = _clamp_int(args.get("length"), "length", default=256, min_val=1, max_val=MAX_HEXDUMP_LENGTH)
    rc, out, err, trunc = run_command(["xxd", "-l", str(length), "-s", str(offset), target])
    return _format_output(out, err, trunc), rc != 0


def tool_disassemble(arguments: Any) -> Tuple[str, bool]:
    args = _require_args_dict(arguments)
    target = resolve_workspace_path(args.get("target"), expect_file=True)
    symbol = args.get("symbol")
    cmd = ["objdump", "-d", "-M", "intel"]
    if symbol is not None:
        if not isinstance(symbol, str) or not symbol or len(symbol) > MAX_SYMBOL_LENGTH:
            raise ToolError(f"'symbol' must be a non-empty string up to {MAX_SYMBOL_LENGTH} characters.")
        if "\x00" in symbol or symbol.startswith("-") or not SYMBOL_RE.match(symbol):
            raise ToolError("Invalid symbol name.")
        cmd.append(f"--disassemble={symbol}")
    cmd.extend(["--", target])
    rc, out, err, trunc = run_command(cmd)
    if trunc:
        # Cleanly report truncation without misreporting killed exit code as a failure.
        return _format_output(out, err, True), False
    return _format_output(out, err, False), rc != 0


TOOL_DEFINITIONS: List[Dict[str, Any]] = [
    {
        "name": "list_tools",
        "description": "List installed static analysis tools and their versions.",
        "inputSchema": {
            "type": "object",
            "properties": {},
            "additionalProperties": False,
        },
    },
    {
        "name": "workspace_list",
        "description": "List files and directories inside /workspace without escaping it.",
        "inputSchema": {
            "type": "object",
            "properties": {
                "subdir": {
                    "type": "string",
                    "description": "Relative subdirectory inside /workspace (default: '.').",
                },
                "max_depth": {
                    "type": "integer",
                    "description": "Maximum directory depth to traverse (default: 3, range: 1-10).",
                    "minimum": 1,
                    "maximum": 10,
                },
            },
            "additionalProperties": False,
        },
    },
    {
        "name": "file_identify",
        "description": "Identify a file's type using 'file -b'.",
        "inputSchema": {
            "type": "object",
            "properties": {
                "target": {
                    "type": "string",
                    "description": "File path inside /workspace.",
                },
            },
            "required": ["target"],
            "additionalProperties": False,
        },
    },
    {
        "name": "elf_headers",
        "description": "Display ELF file header and section headers using 'readelf -h -S'.",
        "inputSchema": {
            "type": "object",
            "properties": {
                "target": {
                    "type": "string",
                    "description": "File path inside /workspace.",
                },
            },
            "required": ["target"],
            "additionalProperties": False,
        },
    },
    {
        "name": "symbols_list",
        "description": "List defined demangled symbols using 'nm -C --defined-only', falling back to 'nm -D -C' for stripped binaries.",
        "inputSchema": {
            "type": "object",
            "properties": {
                "target": {
                    "type": "string",
                    "description": "File path inside /workspace.",
                },
            },
            "required": ["target"],
            "additionalProperties": False,
        },
    },
    {
        "name": "extract_strings",
        "description": "Extract printable strings from a file using 'strings'.",
        "inputSchema": {
            "type": "object",
            "properties": {
                "target": {
                    "type": "string",
                    "description": "File path inside /workspace.",
                },
                "min_len": {
                    "type": "integer",
                    "description": "Minimum string length (default: 4, range: 2-256).",
                    "minimum": 2,
                    "maximum": 256,
                },
                "limit": {
                    "type": "integer",
                    "description": "Maximum number of lines to return (default: 200, range: 1-5000).",
                    "minimum": 1,
                    "maximum": 5000,
                },
            },
            "required": ["target"],
            "additionalProperties": False,
        },
    },
    {
        "name": "hexdump",
        "description": "Inspect bytes of a file using 'xxd'.",
        "inputSchema": {
            "type": "object",
            "properties": {
                "target": {
                    "type": "string",
                    "description": "File path inside /workspace.",
                },
                "offset": {
                    "type": "integer",
                    "description": "Byte offset to start reading from (default: 0).",
                    "minimum": 0,
                },
                "length": {
                    "type": "integer",
                    "description": "Number of bytes to read (default: 256, range: 1-4096).",
                    "minimum": 1,
                    "maximum": 4096,
                },
            },
            "required": ["target"],
            "additionalProperties": False,
        },
    },
    {
        "name": "disassemble",
        "description": "Disassemble executable sections (or a single symbol) in Intel syntax using 'objdump -d -M intel'.",
        "inputSchema": {
            "type": "object",
            "properties": {
                "target": {
                    "type": "string",
                    "description": "File path inside /workspace.",
                },
                "symbol": {
                    "type": "string",
                    "description": "Optional symbol name to disassemble.",
                },
            },
            "required": ["target"],
            "additionalProperties": False,
        },
    },
]

TOOL_HANDLERS: Dict[str, Callable[[Any], Tuple[str, bool]]] = {
    "list_tools": tool_list_tools,
    "workspace_list": tool_workspace_list,
    "file_identify": tool_file_identify,
    "elf_headers": tool_elf_headers,
    "symbols_list": tool_symbols_list,
    "extract_strings": tool_extract_strings,
    "hexdump": tool_hexdump,
    "disassemble": tool_disassemble,
}


def _write_message(msg: Dict[str, Any]) -> None:
    sys.stdout.write(json.dumps(msg, separators=(",", ":")) + "\n")
    sys.stdout.flush()


def _send_result(msg_id: Any, result: Dict[str, Any]) -> None:
    _write_message({"jsonrpc": "2.0", "id": msg_id, "result": result})


def _send_error(msg_id: Any, code: int, message: str) -> None:
    _write_message({"jsonrpc": "2.0", "id": msg_id, "error": {"code": code, "message": message}})


def handle_message(msg: Any) -> None:
    if not isinstance(msg, dict) or msg.get("jsonrpc") != "2.0":
        msg_id = msg.get("id") if isinstance(msg, dict) else None
        _send_error(msg_id, -32600, "Invalid Request")
        return

    method = msg.get("method")
    if not isinstance(method, str):
        _send_error(msg.get("id"), -32600, "Invalid Request: missing method")
        return

    is_notification = "id" not in msg
    msg_id = msg.get("id")
    params = msg.get("params")

    if method == "notifications/initialized" or method.startswith("notifications/"):
        return

    if is_notification:
        return

    if method == "initialize":
        _send_result(
            msg_id,
            {
                "protocolVersion": PROTOCOL_VERSION,
                "capabilities": {"tools": {}},
                "serverInfo": {
                    "name": SERVER_NAME,
                    "version": SERVER_VERSION,
                },
            },
        )
        return

    if method == "ping":
        _send_result(msg_id, {})
        return

    if method == "tools/list":
        _send_result(msg_id, {"tools": TOOL_DEFINITIONS})
        return

    if method == "tools/call":
        if not isinstance(params, dict):
            _send_error(msg_id, -32602, "Invalid params: expected object")
            return
        name = params.get("name")
        if not isinstance(name, str) or name not in TOOL_HANDLERS:
            _send_error(msg_id, -32602, f"Unknown tool: {name}")
            return
        try:
            text, is_error = TOOL_HANDLERS[name](params.get("arguments"))
        except ToolError as exc:
            text, is_error = f"Error: {exc}", True
        except Exception as exc:
            text, is_error = f"Internal error: {exc}", True

        _send_result(
            msg_id,
            {
                "content": [{"type": "text", "text": text}],
                "isError": is_error,
            },
        )
        return

    _send_error(msg_id, -32601, f"Method not found: {method}")


def main() -> int:
    for line in sys.stdin:
        stripped = line.strip()
        if not stripped:
            continue
        try:
            msg = json.loads(stripped)
        except json.JSONDecodeError as exc:
            _send_error(None, -32700, f"Parse error: {exc.msg}")
            continue
        handle_message(msg)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
