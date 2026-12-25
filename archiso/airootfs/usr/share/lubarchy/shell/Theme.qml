import QtQuick
import Quickshell
import Quickshell.Io

QtObject {
    id: theme

    property string themeName: "tokyo-night"
    property color background: "#1a1b26"
    property color surface: "#24283b"
    property color foreground: "#a9b1d6"
    property color muted: "#414868"
    property color accent: "#7aa2f7"
    property color urgent: "#f7768e"
    property color warning: "#e0af68"
    property string fontFamily: "JetBrainsMono Nerd Font"
    property int baseFontSize: 12
    property int barHeight: 26
    property int cornerRadius: 0

    readonly property string themeFilePath: Quickshell.env("HOME") + "/.config/lubarchy/themes/active/theme.json"
    readonly property string shellConfigPath: Quickshell.env("HOME") + "/.config/lubarchy/shell.json"

    function applyJson(raw) {
        try {
            const data = JSON.parse(raw)
            if (data.name) theme.themeName = data.name
            const c = data.colors || {}
            if (c.background) theme.background = c.background
            if (c.surface) theme.surface = c.surface
            if (c.foreground) theme.foreground = c.foreground
            if (c.muted) theme.muted = c.muted
            if (c.accent) theme.accent = c.accent
            if (c.red) theme.urgent = c.red
            if (c.yellow) theme.warning = c.yellow
        } catch (err) {
            console.warn("Theme parse error:", err)
        }
    }

    property FileView themeFile: FileView {
        path: theme.themeFilePath
        watchChanges: true
        onLoaded: theme.applyJson(text())
        onFileChanged: reload()
    }
}
