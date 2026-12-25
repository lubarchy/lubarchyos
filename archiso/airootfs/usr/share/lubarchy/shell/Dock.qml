import QtQuick
import QtQuick.Layouts
import Quickshell
import Quickshell.Io

PanelWindow {
    id: dock
    required property var theme

    readonly property string configPath: Quickshell.env("HOME") + "/.config/lubarchy/shell.json"
    property var pinnedItems: [
        { id: "files", label: "Files", icon: "", exec: "nautilus" },
        { id: "terminal", label: "Terminal", icon: "", exec: "ghostty" },
        { id: "editor", label: "Editor", icon: "", exec: "ghostty -e nvim" },
        { id: "calculator", label: "Calc", icon: "", exec: "gnome-calculator" },
        { id: "media", label: "Media", icon: "", exec: "mpv" },
        { id: "images", label: "Images", icon: "", exec: "imv" },
        { id: "monitor", label: "Monitor", icon: "", exec: "ghostty -e btop" },
        { id: "launcher", label: "Apps", icon: "", exec: "fuzzel" }
    ]

    function loadShellConfig(raw) {
        try {
            const cfg = JSON.parse(raw)
            if (cfg.dock && Array.isArray(cfg.dock.pinned) && cfg.dock.pinned.length > 0) {
                dock.pinnedItems = cfg.dock.pinned
            }
        } catch (err) {
            console.warn("Dock config parse error:", err)
        }
    }

    anchors {
        bottom: true
    }
    implicitWidth: dockFrame.implicitWidth
    implicitHeight: 44
    color: "transparent"

    FileView {
        path: dock.configPath
        watchChanges: true
        onLoaded: dock.loadShellConfig(text())
        onFileChanged: reload()
    }

    Process {
        id: launchProc
        property string cmd: ""
        command: ["bash", "-c", launchProc.cmd]
    }

    Rectangle {
        id: dockFrame
        anchors.horizontalCenter: parent.horizontalCenter
        anchors.bottom: parent.bottom
        anchors.bottomMargin: 6
        implicitWidth: dockRow.implicitWidth + 12
        implicitHeight: 36
        color: Qt.rgba(dock.theme.background.r, dock.theme.background.g, dock.theme.background.b, 0.94)
        border.color: Qt.rgba(dock.theme.foreground.r, dock.theme.foreground.g, dock.theme.foreground.b, 0.25)
        border.width: 1
        radius: dock.theme.cornerRadius

        RowLayout {
            id: dockRow
            anchors.centerIn: parent
            spacing: 4

            Repeater {
                model: dock.pinnedItems
                Rectangle {
                    id: itemBox
                    required property var modelData
                    implicitWidth: itemContent.implicitWidth + 12
                    implicitHeight: 28
                    radius: dock.theme.cornerRadius
                    color: itemArea.containsMouse
                        ? Qt.rgba(dock.theme.foreground.r, dock.theme.foreground.g, dock.theme.foreground.b, 0.12)
                        : "transparent"
                    border.color: itemArea.containsMouse
                        ? Qt.rgba(dock.theme.accent.r, dock.theme.accent.g, dock.theme.accent.b, 0.6)
                        : "transparent"
                    border.width: 1

                    RowLayout {
                        id: itemContent
                        anchors.centerIn: parent
                        spacing: 5

                        Text {
                            text: itemBox.modelData.icon || "•"
                            color: itemArea.containsMouse ? dock.theme.accent : dock.theme.foreground
                            font.family: dock.theme.fontFamily
                            font.pixelSize: dock.theme.baseFontSize + 1
                        }
                    }

                    MouseArea {
                        id: itemArea
                        anchors.fill: parent
                        hoverEnabled: true
                        cursorShape: Qt.PointingHandCursor
                        onClicked: {
                            launchProc.cmd = String(itemBox.modelData.exec || "")
                            if (launchProc.cmd.length > 0) {
                                launchProc.running = false
                                launchProc.running = true
                            }
                        }
                    }
                }
            }
        }
    }
}
