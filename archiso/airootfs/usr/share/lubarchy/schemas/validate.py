#!/usr/bin/env python3
"""Zero-dependency validator for Lubarchy OS theme and Quickshell widget JSON files."""

import json
import re
import sys
from pathlib import Path

HEX_RE = re.compile(r"^#[0-9a-fA-F]{6}$")
THEME_NAME_RE = re.compile(r"^[a-z0-9][a-z0-9._-]{0,63}$")
WIDGET_ID_RE = re.compile(r"^[a-z0-9][a-z0-9._-]{1,63}$")
SEMVER_RE = re.compile(r"^[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z.-]+)?$")
QML_ENTRY_RE = re.compile(r"^[a-zA-Z0-9._-]+\.qml$")

THEME_REQUIRED_COLORS = {"background", "surface", "foreground", "muted", "accent"}
THEME_ALLOWED_COLORS = THEME_REQUIRED_COLORS | {
    "selection",
    "accent_alt",
    "red",
    "green",
    "yellow",
    "blue",
    "magenta",
    "cyan",
}
WIDGET_KINDS = {"bar-widget", "panel", "service", "launcher", "overlay"}
WIDGET_POSITIONS = {"left", "center", "right", "tray"}
WIDGET_ALLOWED_KEYS = {
    "id",
    "name",
    "version",
    "kind",
    "enabled",
    "entry",
    "description",
    "position",
    "permissions",
}


def validate_theme(data: object) -> list[str]:
    errs: list[str] = []
    if not isinstance(data, dict):
        return ["theme root must be a JSON object"]
    extra = set(data.keys()) - {"name", "mode", "colors"}
    if extra:
        errs.append(f"unexpected top-level keys: {sorted(extra)}")
    for req in ("name", "mode", "colors"):
        if req not in data:
            errs.append(f"missing required key: {req}")

    name = data.get("name")
    if name is not None:
        if not isinstance(name, str) or not THEME_NAME_RE.match(name) or name == "active":
            errs.append(f"invalid theme name: {name!r}")

    mode = data.get("mode")
    if mode is not None and mode not in ("dark", "light"):
        errs.append(f"invalid theme mode: {mode!r} (expected 'dark' or 'light')")

    colors = data.get("colors")
    if colors is not None:
        if not isinstance(colors, dict):
            errs.append("colors must be a JSON object")
        else:
            missing_c = THEME_REQUIRED_COLORS - set(colors.keys())
            if missing_c:
                errs.append(f"missing required colors: {sorted(missing_c)}")
            extra_c = set(colors.keys()) - THEME_ALLOWED_COLORS
            if extra_c:
                errs.append(f"unexpected color keys: {sorted(extra_c)}")
            for k, v in colors.items():
                if not isinstance(v, str) or not HEX_RE.match(v):
                    errs.append(f"invalid hex color for '{k}': {v!r}")
    return errs


def validate_widget(data: object) -> list[str]:
    errs: list[str] = []
    if not isinstance(data, dict):
        return ["widget manifest root must be a JSON object"]
    extra = set(data.keys()) - WIDGET_ALLOWED_KEYS
    if extra:
        errs.append(f"unexpected keys: {sorted(extra)}")
    for req in ("id", "name", "version", "kind", "enabled"):
        if req not in data:
            errs.append(f"missing required key: {req}")

    wid = data.get("id")
    if wid is not None and (not isinstance(wid, str) or not WIDGET_ID_RE.match(wid) or ".." in wid):
        errs.append(f"invalid widget id: {wid!r}")

    wname = data.get("name")
    if wname is not None and (not isinstance(wname, str) or not (1 <= len(wname) <= 64)):
        errs.append(f"invalid widget name: {wname!r}")

    ver = data.get("version")
    if ver is not None and (not isinstance(ver, str) or not SEMVER_RE.match(ver)):
        errs.append(f"invalid widget version: {ver!r}")

    kind = data.get("kind")
    if kind is not None and kind not in WIDGET_KINDS:
        errs.append(f"invalid widget kind: {kind!r}")

    enabled = data.get("enabled")
    if enabled is not None and not isinstance(enabled, bool):
        errs.append(f"enabled must be a boolean: {enabled!r}")

    if "entry" in data:
        entry = data["entry"]
        if not isinstance(entry, str) or not QML_ENTRY_RE.match(entry) or ".." in entry:
            errs.append(f"invalid entry QML filename: {entry!r}")

    if "description" in data:
        desc = data["description"]
        if not isinstance(desc, str) or len(desc) > 240:
            errs.append("description must be a string <= 240 chars")

    if "position" in data and data["position"] not in WIDGET_POSITIONS:
        errs.append(f"invalid position: {data['position']!r}")

    if "permissions" in data:
        perms = data["permissions"]
        if not isinstance(perms, list) or not all(isinstance(p, str) and p for p in perms):
            errs.append("permissions must be a list of non-empty strings")

    return errs


def self_test() -> int:
    valid_theme = {
        "name": "sample",
        "mode": "dark",
        "colors": {
            "background": "#0f172a",
            "surface": "#1e293b",
            "foreground": "#e2e8f0",
            "muted": "#475569",
            "accent": "#38bdf8",
        },
    }
    assert validate_theme(valid_theme) == []
    assert validate_theme({**valid_theme, "name": "active"})
    assert validate_theme({**valid_theme, "mode": "vivid"})
    assert validate_theme({**valid_theme, "colors": {**valid_theme["colors"], "accent": "blue"}})

    valid_widget = {
        "id": "user.badge",
        "name": "Badge",
        "version": "1.0.0",
        "kind": "bar-widget",
        "enabled": True,
        "entry": "Badge.qml",
    }
    assert validate_widget(valid_widget) == []
    assert validate_widget({**valid_widget, "id": "../escape"})
    assert validate_widget({**valid_widget, "version": "latest"})
    assert validate_widget({**valid_widget, "kind": "unknown"})
    assert validate_widget({**valid_widget, "extra": True})
    print("SELF_TEST_OK")
    return 0


def main() -> int:
    if len(sys.argv) == 2 and sys.argv[1] == "--self-test":
        return self_test()
    if len(sys.argv) != 3 or sys.argv[1] not in ("theme", "widget"):
        print("Usage: validate.py <theme|widget> <path.json> | --self-test", file=sys.stderr)
        return 2
    kind, target = sys.argv[1], Path(sys.argv[2])
    try:
        data = json.loads(target.read_text(encoding="utf-8"))
    except Exception as exc:
        print(f"FAIL {target}: invalid JSON: {exc}", file=sys.stderr)
        return 1
    errs = validate_theme(data) if kind == "theme" else validate_widget(data)
    if errs:
        print(f"FAIL {target}: " + "; ".join(errs), file=sys.stderr)
        return 1
    print(f"OK {kind}: {target}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
