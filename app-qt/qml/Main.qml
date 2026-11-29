import QtQuick
import QtQuick.Controls.Material
import QtQuick.Layouts
import Armarium

ApplicationWindow {
    id: window

    width: 1100
    height: 720
    visible: true
    title: session.title

    // The Omarchy theme where there is one; otherwise a palette of our own
    // that follows the system's light/dark setting (macOS).
    QtObject {
        id: colors

        readonly property bool dark: theme.omarchy ? theme.dark : Application.styleHints.colorScheme !== Qt.ColorScheme.Light
        readonly property color accent: theme.omarchy && theme.accent ? theme.accent : dark ? "#0a84ff" : "#007aff"
        readonly property color background: theme.omarchy && theme.background ? theme.background : dark ? "#1e1e1e" : "#f5f5f5"
        readonly property color foreground: theme.omarchy && theme.foreground ? theme.foreground : dark ? "#e8e8e8" : "#1d1d1f"
        readonly property color muted: theme.omarchy && theme.darkForeground ? theme.darkForeground : dark ? "#8e8e93" : "#6e6e73"
    }

    color: colors.background
    Material.theme: colors.dark ? Material.Dark : Material.Light
    Material.accent: colors.accent
    Material.background: colors.background
    Material.foreground: colors.foreground
    Material.roundedScale: theme.radius

    Theme {
        id: theme
        Component.onCompleted: refresh()
    }

    Timer {
        interval: 1000
        repeat: true
        running: true
        onTriggered: theme.refresh()
    }

    Session {
        id: session
        Component.onCompleted: listen()
        onActivated: {
            window.show();
            window.raise();
            window.requestActivate();
        }
    }

    Shortcut {
        sequences: [StandardKey.Quit]
        context: Qt.ApplicationShortcut
        onActivated: Qt.quit()
    }

    // Everything the window shows, in one item so a screenshot can grab it.
    Rectangle {
        id: page

        anchors.fill: parent
        color: colors.background

        ColumnLayout {
            anchors.centerIn: parent
            spacing: 8

            Label {
                Layout.alignment: Qt.AlignHCenter
                text: qsTr("Armarium")
                font.pixelSize: 28
                font.weight: Font.DemiBold
                color: colors.foreground
            }

            Label {
                Layout.alignment: Qt.AlignHCenter
                text: qsTr("Library: %1").arg(session.library)
                color: colors.muted
            }
        }
    }

    // ARMARIUM_SCREENSHOT: save the window once it has settled, then quit.
    Timer {
        interval: 1500
        running: session.screenshot !== ""
        onTriggered: {
            const grabbing = page.grabToImage(result => {
                if (!result.saveToFile(session.screenshot))
                    console.warn("screenshot failed:", session.screenshot);
                Qt.quit();
            });
            if (!grabbing) {
                console.warn("screenshot failed: nothing to grab");
                Qt.quit();
            }
        }
    }
}
