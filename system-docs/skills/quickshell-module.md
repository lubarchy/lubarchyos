# Quickshell Module Guide

Operational reference for authoring, validating, and managing Quickshell plugins and user widgets on Lubarchy OS.

## 1. Shell Architecture

The desktop shell runs on Quickshell from two roots plus one user config file:

| Path | Mode | Role |
|------|------|------|
| `/usr/share/lubarchy/shell/` | read-only (system) | Core QML shell (`shell.qml`, `Theme.qml`, `TopBar.qml`). Never edit in place. |
| `/usr/share/lubarchy/shell/plugins/<name>/` | read-only (system) | Built-in plugins (`clock`, `system-status`, `workspaces`), each with a `manifest.json`. |
| `~/.config/lubarchy/widgets/<name>/` | writable (user) | Custom widgets and overrides. If a user widget shares an `id` with a system plugin, the user entry takes precedence. |
| `~/.config/lubarchy/shell.json` | writable (user) | Bar layout and shell settings (`version`, `shell`, `bar.position`, `bar.height`, `bar.layout.{left,center,right}`, `theme.active`, `plugins`). |

Runtime flow:
- `shell.qml` creates one `Theme` instance and spawns one `TopBar` (`PanelWindow`) per screen via `Variants { model: Quickshell.screens }`.
- `Theme.qml` watches `~/.config/lubarchy/themes/active/theme.json` with `FileView` (`watchChanges: true`) and exposes `themeName`, `background`, `surface`, `foreground`, `muted`, `accent`, `accentAlt`, and `urgent` (mapped from `colors.red`).
- `TopBar.qml` binds colors to `theme`, queries `Hyprland.workspaces`, displays the clock, triggers `fuzzel` and `lubarchy-theme-set --next`, and counts manifests across both plugin roots (`plugins:<n>`).

Minimal `~/.config/lubarchy/shell.json` baseline:

```json
{
  "version": 1,
  "shell": "quickshell",
  "bar": {
    "position": "top",
    "height": 34,
    "layout": {
      "left": [{ "id": "lubarchy.workspaces" }],
      "center": [{ "id": "lubarchy.clock", "format": "ddd HH:mm" }],
      "right": [{ "id": "lubarchy.system-status" }]
    }
  },
  "theme": {
    "active": "midnight"
  },
  "plugins": []
}
```

## 2. Manifest Contract (`manifest.json`)

Every plugin or user widget directory must contain a `manifest.json` conforming to `system-docs/schemas/widget.schema.json` (installed at `/usr/share/lubarchy/schemas/widget.schema.json`). Unknown keys are rejected (`additionalProperties: false`).

### Required fields

| Field | Type | Constraint | Example |
|-------|------|------------|---------|
| `id` | string | `^[a-z0-9][a-z0-9._-]{1,63}$` | `"user.status-pill"` |
| `name` | string | length `1..64` | `"Status Pill"` |
| `version` | string | SemVer `^[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z.-]+)?$` | `"0.1.0"` |
| `kind` | string | `"bar-widget"` \| `"panel"` \| `"service"` \| `"launcher"` \| `"overlay"` | `"bar-widget"` |
| `enabled` | boolean | `true` or `false` | `true` |

### Optional fields

| Field | Type | Constraint | Example |
|-------|------|------------|---------|
| `entry` | string | `^[a-zA-Z0-9._-]+\.qml$` (filename inside widget dir) | `"Widget.qml"` |
| `description` | string | max length `240` | `"Compact status pill"` |
| `position` | string | `"left"` \| `"center"` \| `"right"` \| `"tray"` | `"right"` |
| `permissions` | string[] | non-empty strings | `["fs:read"]` |

Example `~/.config/lubarchy/widgets/status-pill/manifest.json`:

```json
{
  "id": "user.status-pill",
  "name": "Status Pill",
  "version": "0.1.0",
  "kind": "bar-widget",
  "enabled": true,
  "entry": "Widget.qml",
  "description": "Minimal themed bar pill reading active theme colors.",
  "position": "right"
}
```

## 3. Minimal Themed QML Widget

Save as `~/.config/lubarchy/widgets/status-pill/Widget.qml`. It watches `~/.config/lubarchy/themes/active/theme.json` directly via `FileView` and keeps built-in fallback colors if the file is missing or malformed.

```qml
import QtQuick
import Quickshell
import Quickshell.Io

Rectangle {
    id: root

    property string labelText: "OK"
    property color bgColor: "#1e293b"
    property color fgColor: "#e2e8f0"
    property color accentColor: "#38bdf8"

    implicitWidth: label.implicitWidth + 16
    implicitHeight: 24
    radius: 6
    color: root.bgColor

    readonly property string activeThemePath:
        Quickshell.env("HOME") + "/.config/lubarchy/themes/active/theme.json"

    function applyTheme(raw) {
        try {
            var data = JSON.parse(raw)
            var c = data.colors || {}
            if (c.surface) root.bgColor = c.surface
            if (c.foreground) root.fgColor = c.foreground
            if (c.accent) root.accentColor = c.accent
        } catch (e) {
            // Keep fallback colors if theme.json is invalid
        }
    }

    FileView {
        path: root.activeThemePath
        watchChanges: true
        onFileChanged: reload()
        onLoaded: root.applyTheme(text())
    }

    Row {
        anchors.centerIn: parent
        spacing: 6

        Rectangle {
            width: 6
            height: 6
            radius: 3
            anchors.verticalCenter: parent.verticalCenter
            color: root.accentColor
        }

        Text {
            id: label
            text: root.labelText
            color: root.fgColor
            font.family: "JetBrainsMono Nerd Font"
            font.pixelSize: 11
            font.bold: true
        }
    }
}
```

## 4. Validation and Verification

Run both checks before enabling a widget:

```bash
# 1. Validate manifest.json against the widget schema
python3 /usr/share/lubarchy/schemas/validate.py widget \
  ~/.config/lubarchy/widgets/status-pill/manifest.json

# 2. Lint the QML entrypoint
/usr/lib/qt6/bin/qmllint \
  ~/.config/lubarchy/widgets/status-pill/Widget.qml
```

To verify the validator itself, run:

```bash
python3 /usr/share/lubarchy/schemas/validate.py --self-test
```

## 5. Safe Lifecycle Management

Widgets are managed through the CLI, HTTP IPC server (`lubarchy serve`), or MCP server (`lubarchy mcp --serve`). Every toggle targets user widgets only; attempting to modify a read-only system plugin returns an error directing you to copy it under `~/.config/lubarchy/widgets/`.

| Operation | CLI | HTTP IPC | MCP Tool |
|-----------|-----|----------|----------|
| List all widgets | `lubarchy wm widgets` | `GET /v1/wm/widgets` | `widget_list` |
| Enable user widget | `lubarchy wm widget-enable <id>` | `POST /v1/wm/widgets/{id}/enable` | `widget_toggle` (`id`, `enabled: true`) |
| Disable user widget | `lubarchy wm widget-disable <id>` | `POST /v1/wm/widgets/{id}/disable` | `widget_toggle` (`id`, `enabled: false`) |
| Roll back manifest | `lubarchy wm widget-rollback <id>` | `POST /v1/wm/widgets/{id}/rollback` | `widget_rollback` (`id`) |

### Backups and rollback

- Before each `widget-enable` or `widget-disable`, `lubarchy-wm` writes an atomic snapshot to `~/.local/state/lubarchy/widget-backups/<id>/manifest-<unix-nanos>.json`, then atomically replaces the widget's `manifest.json` via a `.tmp` file rename.
- `widget-rollback <id>` validates the latest backup JSON for `<id>` and atomically restores it.
- Note: toggling re-serializes only the five required manifest fields (`id`, `name`, `version`, `kind`, `enabled`); optional fields remain intact in the backup snapshot.
- Validate any manifest edit with `validate.py` before relying on it, and never delete snapshots under `~/.local/state/lubarchy/widget-backups/` during routine edits.
