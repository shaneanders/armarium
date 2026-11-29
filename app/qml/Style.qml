pragma Singleton

import QtQuick
import Armarium

// The colours and corners every part of the window uses: the Omarchy theme
// where there is one, followed live; otherwise a palette of our own that
// follows the system's light/dark setting (macOS).
QtObject {
    id: style

    readonly property Theme theme: Theme {
        Component.onCompleted: refresh()
    }

    // A theme switch replaces files and symlinks; reading colors.toml again
    // once a second is cheaper than keeping a watcher armed through that.
    readonly property Timer ticker: Timer {
        interval: 1000
        repeat: true
        running: true
        onTriggered: style.theme.refresh()
    }

    readonly property bool omarchy: theme.omarchy
    readonly property bool dark: omarchy ? theme.dark : Application.styleHints.colorScheme !== Qt.ColorScheme.Light

    function pick(themed, darkColor, lightColor) {
        return omarchy && themed ? themed : (dark ? darkColor : lightColor);
    }

    readonly property color accent: pick(theme.accent, "#0a84ff", "#007aff")
    readonly property color background: pick(theme.background, "#1e1e1e", "#f5f5f7")
    // Panels and Cover placeholders, a step off the background.
    readonly property color surface: pick(theme.lighterBackground, "#2c2c2e", "#e8e8ed")
    readonly property color sunken: pick(theme.darkBackground, "#161616", "#ffffff")
    readonly property color foreground: pick(theme.foreground, "#e8e8e8", "#1d1d1f")
    readonly property color muted: pick(theme.darkForeground, "#8e8e93", "#6e6e73")
    readonly property color selection: pick(theme.selection, "#3a3a3c", "#d1d1d6")
    readonly property color separator: Qt.rgba(foreground.r, foreground.g, foreground.b, 0.12)
    readonly property color success: pick(theme.green, "#30d158", "#248a3d")
    readonly property color danger: pick(theme.red, "#ff453a", "#d70015")

    // Hyprland's window rounding, so panels match the windows; 0 by default.
    readonly property int radius: theme.radius
    readonly property int smallRadius: Math.min(4, radius)
}
