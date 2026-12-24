import QtQuick
import QtQuick.Layouts
import Quickshell
import Quickshell.Hyprland
import Quickshell.Io

PanelWindow {
    id: bar
    required property var theme

    anchors {
        top: true
        left: true
        right: true
    }
    implicitHeight: 34
    color: theme.background

    property string clockText: Qt.formatDateTime(new Date(), "ddd HH:mm")
    property int widgetCount: 0

    Timer {
        interval: 1000
        running: true
        repeat: true
        onTriggered: bar.clockText = Qt.formatDateTime(new Date(), "ddd HH:mm")
    }

    Process {
        id: launcherProc
        command: ["fuzzel"]
    }

    Process {
        id: themeNextProc
        command: ["lubarchy-theme-set", "--next"]
    }

    Process {
        id: widgetScanProc
        running: true
        command: ["bash", "-c", "ls -1 /usr/share/lubarchy/shell/plugins/*/manifest.json \"$HOME/.config/lubarchy/widgets\"/*/manifest.json 2>/dev/null | wc -l"]
        stdout: StdioCollector {
            onStreamFinished: {
                var n = parseInt(text.trim(), 10)
                if (!isNaN(n)) bar.widgetCount = n
            }
        }
    }

    Rectangle {
        anchors.bottom: parent.bottom
        anchors.left: parent.left
        anchors.right: parent.right
        height: 1
        color: theme.muted
        opacity: 0.45
    }

    RowLayout {
        anchors.fill: parent
        anchors.leftMargin: 12
        anchors.rightMargin: 12
        spacing: 10

        Rectangle {
            Layout.preferredHeight: 24
            Layout.preferredWidth: label.implicitWidth + 18
            radius: 6
            color: theme.surface

            Text {
                id: label
                anchors.centerIn: parent
                text: "Lubarchy"
                color: theme.accent
                font.family: "JetBrainsMono Nerd Font"
                font.pixelSize: 12
                font.bold: true
            }

            MouseArea {
                anchors.fill: parent
                cursorShape: Qt.PointingHandCursor
                onClicked: launcherProc.running = true
            }
        }

        Row {
            spacing: 4
            Repeater {
                model: Hyprland.workspaces
                Rectangle {
                    required property var modelData
                    width: 24
                    height: 22
                    radius: 5
                    color: modelData.active ? theme.accent : theme.surface

                    Text {
                        anchors.centerIn: parent
                        text: modelData.name
                        color: modelData.active ? theme.background : theme.foreground
                        font.family: "JetBrainsMono Nerd Font"
                        font.pixelSize: 11
                        font.bold: modelData.active
                    }

                    MouseArea {
                        anchors.fill: parent
                        cursorShape: Qt.PointingHandCursor
                        onClicked: modelData.activate()
                    }
                }
            }
        }

        Item {
            Layout.fillWidth: true
        }

        Text {
            text: bar.clockText
            color: theme.foreground
            font.family: "JetBrainsMono Nerd Font"
            font.pixelSize: 12
            font.bold: true
        }

        Item {
            Layout.fillWidth: true
        }

        Rectangle {
            Layout.preferredHeight: 24
            Layout.preferredWidth: themeLabel.implicitWidth + 16
            radius: 6
            color: theme.surface

            Text {
                id: themeLabel
                anchors.centerIn: parent
                text: theme.themeName
                color: theme.accentAlt
                font.family: "JetBrainsMono Nerd Font"
                font.pixelSize: 11
            }

            MouseArea {
                anchors.fill: parent
                cursorShape: Qt.PointingHandCursor
                onClicked: themeNextProc.running = true
            }
        }

        Text {
            text: "plugins:" + bar.widgetCount
            color: theme.muted
            font.family: "JetBrainsMono Nerd Font"
            font.pixelSize: 11
        }
    }
}
