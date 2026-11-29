import QtQuick
import Armarium
import QtQuick.Controls.Material
import QtQuick.Layouts

// Asks before something that can't be undone, such as moving files to the
// Trash. Cancel is the default.
Dialog {
    id: dialog

    property string body
    property string acceptText: qsTr("Move to Trash")
    property var onConfirm: null

    function ask(prompt, confirm) {
        title = prompt.heading;
        body = prompt.body;
        onConfirm = confirm;
        open();
        cancel.forceActiveFocus();
    }

    modal: true
    anchors.centerIn: parent
    width: Math.min(parent.width - 48, 460)

    Label {
        width: parent.width
        text: dialog.body
        color: Style.muted
        wrapMode: Text.Wrap
    }

    footer: DialogButtonBox {
        Button {
            id: cancel

            text: qsTr("Cancel")
            flat: true
            DialogButtonBox.buttonRole: DialogButtonBox.RejectRole
        }

        Button {
            text: dialog.acceptText
            flat: true
            Material.foreground: Style.danger
            onClicked: {
                dialog.close();
                if (dialog.onConfirm)
                    dialog.onConfirm();
            }
        }
    }
}
