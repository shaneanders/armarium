import QtQuick
import Armarium
import QtQuick.Controls.Material

// A short message at the bottom of the window that goes away by itself,
// with an optional button (such as Details).
Popup {
    id: toast

    property string text
    property string actionText
    signal action

    function show(message, buttonText) {
        text = message;
        actionText = buttonText || "";
        open();
        timer.restart();
    }

    x: Math.round((parent.width - width) / 2)
    y: parent.height - height - 24
    padding: 12
    leftPadding: 18
    closePolicy: Popup.NoAutoClose
    Material.background: Style.surface

    background: Rectangle {
        color: Style.surface
        radius: Style.radius
        border.color: Style.separator
    }

    contentItem: Row {
        spacing: 16

        Label {
            anchors.verticalCenter: parent.verticalCenter
            text: toast.text
            color: Style.foreground
        }

        Button {
            anchors.verticalCenter: parent.verticalCenter
            visible: toast.actionText !== ""
            text: toast.actionText
            flat: true
            onClicked: {
                toast.close();
                toast.action();
            }
        }

        ToolButton {
            anchors.verticalCenter: parent.verticalCenter
            text: "✕"
            onClicked: toast.close()
        }
    }

    Timer {
        id: timer

        interval: 8000
        onTriggered: toast.close()
    }
}
