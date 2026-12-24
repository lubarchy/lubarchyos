import QtQuick
import Quickshell
import Quickshell.Io

Item {
    id: theme

    property string themeName: "midnight"
    property color background: "#0f172a"
    property color surface: "#1e293b"
    property color foreground: "#e2e8f0"
    property color muted: "#475569"
    property color accent: "#38bdf8"
    property color accentAlt: "#818cf8"
    property color urgent: "#f87171"

    readonly property string activePath: Quickshell.env("HOME") + "/.config/lubarchy/themes/active/theme.json"

    function applyJson(raw) {
        try {
            var data = JSON.parse(raw)
            if (data.name) themeName = data.name
            var c = data.colors || {}
            if (c.background) background = c.background
            if (c.surface) surface = c.surface
            if (c.foreground) foreground = c.foreground
            if (c.muted) muted = c.muted
            if (c.accent) accent = c.accent
            if (c.accent_alt) accentAlt = c.accent_alt
            if (c.red) urgent = c.red
        } catch (e) {
            // Keep built-in defaults if theme file is invalid
        }
    }

    FileView {
        id: themeFile
        path: theme.activePath
        watchChanges: true
        onFileChanged: reload()
        onLoaded: theme.applyJson(text())
    }
}
