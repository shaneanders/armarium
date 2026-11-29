import QtQuick
import Armarium
import QtQuick.Controls.Material
import QtQuick.Dialogs
import QtQuick.Layouts

// Where the Library lives. Choosing another folder opens the Library there,
// or starts a new one; Books are never moved.
Dialog {
    id: dialog

    required property BookModel books
    property string problem

    title: qsTr("Preferences")
    modal: true
    anchors.centerIn: parent
    width: Math.min(parent.width - 48, 560)
    standardButtons: Dialog.Close
    onOpened: problem = ""

    FolderDialog {
        id: chooser

        title: qsTr("Choose Library Folder")
        acceptLabel: qsTr("Choose")
        currentFolder: "file://" + dialog.books.location
        onAccepted: dialog.problem = dialog.books.switchLibrary(selectedFolder)
    }

    ColumnLayout {
        width: parent.width
        spacing: 8

        Label {
            text: qsTr("Library")
            color: Style.foreground
            font.weight: Font.DemiBold
        }

        Label {
            Layout.fillWidth: true
            text: qsTr("Imported books are copied into this folder. Choosing another folder opens the library there, or starts a new one; books are never moved.")
            color: Style.muted
            wrapMode: Text.Wrap
        }

        RowLayout {
            Layout.fillWidth: true
            Layout.topMargin: 8
            spacing: 12

            ColumnLayout {
                Layout.fillWidth: true
                spacing: 0

                Label {
                    text: qsTr("Location")
                    color: Style.muted
                    font.pixelSize: 12
                }

                TextEdit {
                    Layout.fillWidth: true
                    text: dialog.books.location
                    readOnly: true
                    selectByMouse: true
                    wrapMode: TextEdit.WrapAnywhere
                    color: Style.foreground
                    selectionColor: Style.accent
                    font.pixelSize: 14
                }
            }

            Button {
                text: qsTr("Change…")
                onClicked: chooser.open()
            }
        }

        Label {
            Layout.fillWidth: true
            visible: dialog.problem !== ""
            text: dialog.problem
            color: Style.danger
            wrapMode: Text.Wrap
        }
    }
}
