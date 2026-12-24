import QtQuick
import Quickshell

ShellRoot {
    id: root

    Theme {
        id: activeTheme
    }

    Variants {
        model: Quickshell.screens
        TopBar {
            required property var modelData
            screen: modelData
            theme: activeTheme
        }
    }
}
