import QtQuick
import QtQuick.Layouts
import Quickshell
import Quickshell.Hyprland
import Quickshell.Io
import Quickshell.Services.SystemTray

PanelWindow {
    id: bar
    required property var theme

    readonly property string home: Quickshell.env("HOME")
    property bool barHidden: false
    property bool showAltClock: false
    property string clockText: ""
    property string kbLayout: "US"
    property int volumePct: 0
    property bool audioMuted: false
    property string netState: "off"
    property bool menuOpen: false
    property bool powerOpen: false

    function refreshClock() {
        const fmt = bar.showAltClock ? "d MMMM 'W'ww yyyy" : "dddd HH:mm"
        bar.clockText = Qt.formatDateTime(new Date(), fmt)
    }

    anchors {
        top: true
        left: true
        right: true
    }
    implicitHeight: bar.barHidden ? 0 : bar.theme.barHeight
    visible: !bar.barHidden
    color: bar.theme.background

    Component.onCompleted: bar.refreshClock()

    FileView {
        path: bar.home + "/.local/state/lubarchy/toggles/bar-off"
        watchChanges: true
        printErrors: false
        onLoaded: bar.barHidden = true
        onLoadFailed: bar.barHidden = false
        onFileChanged: reload()
    }

    Timer {
        interval: 1000
        running: true
        repeat: true
        onTriggered: bar.refreshClock()
    }

    Timer {
        interval: 2500
        running: true
        repeat: true
        triggeredOnStart: true
        onTriggered: {
            kbProc.running = true
            audioProc.running = true
            netProc.running = true
        }
    }

    Process {
        id: kbProc
        command: ["bash", "-c", "hyprctl -j devices 2>/dev/null | jq -r '[.keyboards[] | select(.main == true)][0].active_keymap // \"US\"' | head -c 2 | tr '[:lower:]' '[:upper:]'"]
        stdout: StdioCollector {
            onStreamFinished: {
                const t = text.trim()
                if (t.length > 0) bar.kbLayout = t
            }
        }
    }

    Process {
        id: audioProc
        command: ["bash", "-c", "if command -v pamixer >/dev/null 2>&1; then printf '%s %s\\n' \"$(pamixer --get-volume 2>/dev/null || echo 0)\" \"$(pamixer --get-mute 2>/dev/null || echo false)\"; else echo '0 false'; fi"]
        stdout: StdioCollector {
            onStreamFinished: {
                const parts = text.trim().split(/\s+/)
                const v = parseInt(parts[0] || "0", 10)
                if (!isNaN(v)) bar.volumePct = v
                bar.audioMuted = (parts[1] === "true")
            }
        }
    }

    Process {
        id: netProc
        command: ["bash", "-c", "nmcli -t -f STATE general 2>/dev/null | head -n1"]
        stdout: StdioCollector {
            onStreamFinished: {
                const s = text.trim().toLowerCase()
                bar.netState = s.indexOf("connected") === 0 ? "on" : "off"
            }
        }
    }

    Process { id: launcherProc; command: ["fuzzel"] }
    Process { id: themeNextProc; command: ["lubarchy-theme-set", "--next"] }
    Process { id: terminalProc; command: ["ghostty"] }
    Process { id: filesProc; command: ["nautilus"] }
    Process { id: muteToggleProc; command: ["pamixer", "-t"]; onExited: audioProc.running = true }
    Process { id: volUpProc; command: ["pamixer", "-i", "5"]; onExited: audioProc.running = true }
    Process { id: volDownProc; command: ["pamixer", "-d", "5"]; onExited: audioProc.running = true }
    Process { id: lockProc; command: ["hyprlock"] }
    Process { id: rebootProc; command: ["systemctl", "reboot"] }
    Process { id: poweroffProc; command: ["systemctl", "poweroff"] }

    RowLayout {
        anchors.fill: parent
        anchors.leftMargin: 8
        anchors.rightMargin: 8
        spacing: 6

        // Left: menu trigger + workspaces
        RowLayout {
            spacing: 6
            Layout.alignment: Qt.AlignVCenter

            Rectangle {
                implicitHeight: 20
                implicitWidth: menuLabel.implicitWidth + 12
                radius: bar.theme.cornerRadius
                color: menuArea.containsMouse || bar.menuOpen ? Qt.rgba(bar.theme.foreground.r, bar.theme.foreground.g, bar.theme.foreground.b, 0.08) : "transparent"

                Text {
                    id: menuLabel
                    anchors.centerIn: parent
                    text: "󰣇"
                    color: bar.theme.accent
                    font.family: bar.theme.fontFamily
                    font.pixelSize: bar.theme.baseFontSize + 1
                }

                MouseArea {
                    id: menuArea
                    anchors.fill: parent
                    hoverEnabled: true
                    cursorShape: Qt.PointingHandCursor
                    onClicked: {
                        bar.powerOpen = false
                        bar.menuOpen = !bar.menuOpen
                    }
                }
            }

            Row {
                spacing: 2
                Repeater {
                    model: Hyprland.workspaces
                    Rectangle {
                        id: wsItem
                        required property var modelData
                        width: 20
                        height: 20
                        radius: bar.theme.cornerRadius
                        color: wsItem.modelData.active
                            ? Qt.rgba(bar.theme.foreground.r, bar.theme.foreground.g, bar.theme.foreground.b, 0.14)
                            : (wsArea.containsMouse ? Qt.rgba(bar.theme.foreground.r, bar.theme.foreground.g, bar.theme.foreground.b, 0.06) : "transparent")

                        Text {
                            anchors.centerIn: parent
                            text: wsItem.modelData.name
                            color: wsItem.modelData.active ? bar.theme.accent : bar.theme.foreground
                            font.family: bar.theme.fontFamily
                            font.pixelSize: bar.theme.baseFontSize - 1
                            font.bold: wsItem.modelData.active
                        }

                        MouseArea {
                            id: wsArea
                            anchors.fill: parent
                            hoverEnabled: true
                            cursorShape: Qt.PointingHandCursor
                            onClicked: wsItem.modelData.activate()
                        }
                    }
                }
            }
        }

        Item { Layout.fillWidth: true }

        // Center: clock (click toggles alt format matching live shell.json)
        Rectangle {
            Layout.alignment: Qt.AlignVCenter
            implicitHeight: 20
            implicitWidth: clockLabel.implicitWidth + 10
            radius: bar.theme.cornerRadius
            color: clockArea.containsMouse ? Qt.rgba(bar.theme.foreground.r, bar.theme.foreground.g, bar.theme.foreground.b, 0.08) : "transparent"

            Text {
                id: clockLabel
                anchors.centerIn: parent
                text: bar.clockText
                color: bar.theme.foreground
                font.family: bar.theme.fontFamily
                font.pixelSize: bar.theme.baseFontSize
            }

            MouseArea {
                id: clockArea
                anchors.fill: parent
                hoverEnabled: true
                cursorShape: Qt.PointingHandCursor
                onClicked: {
                    bar.showAltClock = !bar.showAltClock
                    bar.refreshClock()
                }
            }
        }

        Item { Layout.fillWidth: true }

        // Right: tray, keyboard layout, audio, network, power
        RowLayout {
            spacing: 8
            Layout.alignment: Qt.AlignVCenter

            Row {
                spacing: 4
                Repeater {
                    model: SystemTray.items
                    Image {
                        id: trayIcon
                        required property var modelData
                        width: 14
                        height: 14
                        source: trayIcon.modelData.icon
                        fillMode: Image.PreserveAspectFit
                        MouseArea {
                            anchors.fill: parent
                            cursorShape: Qt.PointingHandCursor
                            onClicked: trayIcon.modelData.activate()
                        }
                    }
                }
            }

            Text {
                text: bar.kbLayout
                color: bar.theme.foreground
                font.family: bar.theme.fontFamily
                font.pixelSize: bar.theme.baseFontSize - 1
            }

            Rectangle {
                implicitHeight: 20
                implicitWidth: audioLabel.implicitWidth + 8
                radius: bar.theme.cornerRadius
                color: audioArea.containsMouse ? Qt.rgba(bar.theme.foreground.r, bar.theme.foreground.g, bar.theme.foreground.b, 0.08) : "transparent"

                Text {
                    id: audioLabel
                    anchors.centerIn: parent
                    text: bar.audioMuted ? "󰝟" : ("󰕾 " + bar.volumePct + "%")
                    color: bar.audioMuted ? bar.theme.urgent : bar.theme.foreground
                    font.family: bar.theme.fontFamily
                    font.pixelSize: bar.theme.baseFontSize - 1
                }

                MouseArea {
                    id: audioArea
                    anchors.fill: parent
                    hoverEnabled: true
                    cursorShape: Qt.PointingHandCursor
                    onClicked: muteToggleProc.running = true
                    onWheel: (wheel) => {
                        if (wheel.angleDelta.y > 0) volUpProc.running = true
                        else if (wheel.angleDelta.y < 0) volDownProc.running = true
                    }
                }
            }

            Text {
                text: bar.netState === "on" ? "󰤨" : "󰤭"
                color: bar.netState === "on" ? bar.theme.accent : bar.theme.muted
                font.family: bar.theme.fontFamily
                font.pixelSize: bar.theme.baseFontSize
            }

            Rectangle {
                implicitHeight: 20
                implicitWidth: powerLabel.implicitWidth + 8
                radius: bar.theme.cornerRadius
                color: powerArea.containsMouse || bar.powerOpen ? Qt.rgba(bar.theme.foreground.r, bar.theme.foreground.g, bar.theme.foreground.b, 0.08) : "transparent"

                Text {
                    id: powerLabel
                    anchors.centerIn: parent
                    text: "⏻"
                    color: bar.theme.foreground
                    font.family: bar.theme.fontFamily
                    font.pixelSize: bar.theme.baseFontSize
                }

                MouseArea {
                    id: powerArea
                    anchors.fill: parent
                    hoverEnabled: true
                    cursorShape: Qt.PointingHandCursor
                    onClicked: {
                        bar.menuOpen = false
                        bar.powerOpen = !bar.powerOpen
                    }
                }
            }
        }
    }

    // Menu popup
    PopupWindow {
        visible: bar.menuOpen
        anchor.window: bar
        anchor.rect.x: 8
        anchor.rect.y: bar.theme.barHeight + 4
        implicitWidth: 190
        implicitHeight: menuCol.implicitHeight + 12
        color: bar.theme.background

        Rectangle {
            anchors.fill: parent
            color: bar.theme.background
            border.color: Qt.rgba(bar.theme.foreground.r, bar.theme.foreground.g, bar.theme.foreground.b, 0.35)
            border.width: 1
            radius: bar.theme.cornerRadius

            ColumnLayout {
                id: menuCol
                anchors.fill: parent
                anchors.margins: 6
                spacing: 2

                Repeater {
                    model: [
                        { label: "Apps", action: "launcher" },
                        { label: "Terminal", action: "terminal" },
                        { label: "Files", action: "files" },
                        { label: "Theme: " + bar.theme.themeName, action: "theme" }
                    ]
                    Rectangle {
                        id: mRow
                        required property var modelData
                        Layout.fillWidth: true
                        implicitHeight: 26
                        radius: bar.theme.cornerRadius
                        color: mArea.containsMouse ? Qt.rgba(bar.theme.foreground.r, bar.theme.foreground.g, bar.theme.foreground.b, 0.08) : "transparent"

                        Text {
                            anchors.verticalCenter: parent.verticalCenter
                            anchors.left: parent.left
                            anchors.leftMargin: 8
                            text: mRow.modelData.label
                            color: mArea.containsMouse ? bar.theme.accent : bar.theme.foreground
                            font.family: bar.theme.fontFamily
                            font.pixelSize: bar.theme.baseFontSize - 1
                        }

                        MouseArea {
                            id: mArea
                            anchors.fill: parent
                            hoverEnabled: true
                            cursorShape: Qt.PointingHandCursor
                            onClicked: {
                                bar.menuOpen = false
                                if (mRow.modelData.action === "launcher") launcherProc.running = true
                                else if (mRow.modelData.action === "terminal") terminalProc.running = true
                                else if (mRow.modelData.action === "files") filesProc.running = true
                                else if (mRow.modelData.action === "theme") themeNextProc.running = true
                            }
                        }
                    }
                }
            }
        }
    }

    // Power popup
    PopupWindow {
        visible: bar.powerOpen
        anchor.window: bar
        anchor.rect.x: bar.width - 158
        anchor.rect.y: bar.theme.barHeight + 4
        implicitWidth: 150
        implicitHeight: powerCol.implicitHeight + 12
        color: bar.theme.background

        Rectangle {
            anchors.fill: parent
            color: bar.theme.background
            border.color: Qt.rgba(bar.theme.foreground.r, bar.theme.foreground.g, bar.theme.foreground.b, 0.35)
            border.width: 1
            radius: bar.theme.cornerRadius

            ColumnLayout {
                id: powerCol
                anchors.fill: parent
                anchors.margins: 6
                spacing: 2

                Repeater {
                    model: [
                        { label: "Lock", action: "lock" },
                        { label: "Reboot", action: "reboot" },
                        { label: "Power Off", action: "poweroff" }
                    ]
                    Rectangle {
                        id: pRow
                        required property var modelData
                        Layout.fillWidth: true
                        implicitHeight: 26
                        radius: bar.theme.cornerRadius
                        color: pArea.containsMouse ? Qt.rgba(bar.theme.foreground.r, bar.theme.foreground.g, bar.theme.foreground.b, 0.08) : "transparent"

                        Text {
                            anchors.verticalCenter: parent.verticalCenter
                            anchors.left: parent.left
                            anchors.leftMargin: 8
                            text: pRow.modelData.label
                            color: pArea.containsMouse ? bar.theme.accent : bar.theme.foreground
                            font.family: bar.theme.fontFamily
                            font.pixelSize: bar.theme.baseFontSize - 1
                        }

                        MouseArea {
                            id: pArea
                            anchors.fill: parent
                            hoverEnabled: true
                            cursorShape: Qt.PointingHandCursor
                            onClicked: {
                                bar.powerOpen = false
                                if (pRow.modelData.action === "lock") lockProc.running = true
                                else if (pRow.modelData.action === "reboot") rebootProc.running = true
                                else if (pRow.modelData.action === "poweroff") poweroffProc.running = true
                            }
                        }
                    }
                }
            }
        }
    }
}
