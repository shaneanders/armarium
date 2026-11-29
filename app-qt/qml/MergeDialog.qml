import QtQuick
import Armarium
import QtQuick.Controls.Material
import QtQuick.Layouts

// The Books being Merged, each with its Cover, authors and Formats, to pick
// the one to keep. It says which Formats will go to the Trash before the
// user confirms, as a Merge can't be undone.
Dialog {
    id: dialog

    required property BookModel books
    property var rows: []
    property int keep: -1
    readonly property var ids: rows.map(row => row.id)
    readonly property var plan: keep >= 0 ? JSON.parse(books.mergeBody(JSON.stringify(ids), keep)) : ({
            body: "",
            destructive: false
        })

    signal merged(string message)

    function ask(form) {
        rows = form.books;
        keep = rows[form.keep].id;
        open();
    }

    title: qsTr("Merge %n Books?", "", rows.length)
    modal: true
    anchors.centerIn: parent
    width: Math.min(parent.width - 48, 560)
    height: Math.min(parent.height - 48, implicitHeight)

    ColumnLayout {
        anchors.fill: parent
        spacing: 12

        Label {
            Layout.fillWidth: true
            text: dialog.plan.body
            color: Style.muted
            wrapMode: Text.Wrap
        }

        ListView {
            Layout.fillWidth: true
            Layout.fillHeight: true
            Layout.preferredHeight: Math.min(contentHeight, 420)
            clip: true
            model: dialog.rows

            ScrollBar.vertical: ScrollBar {}

            delegate: ItemDelegate {
                id: row

                required property var modelData

                width: ListView.view.width
                onClicked: dialog.keep = modelData.id

                contentItem: RowLayout {
                    spacing: 12

                    RadioButton {
                        checked: dialog.keep === row.modelData.id
                        onClicked: dialog.keep = row.modelData.id
                    }

                    CoverImage {
                        width: 32
                        height: 48
                        source: row.modelData.cover
                        showText: false
                    }

                    ColumnLayout {
                        Layout.fillWidth: true
                        spacing: 2

                        Label {
                            Layout.fillWidth: true
                            text: row.modelData.title
                            color: Style.foreground
                            elide: Text.ElideRight
                        }

                        Label {
                            Layout.fillWidth: true
                            text: row.modelData.subtitle
                            color: Style.muted
                            font.pixelSize: 12
                            elide: Text.ElideRight
                        }
                    }
                }
            }
        }
    }

    footer: DialogButtonBox {
        Button {
            text: qsTr("Cancel")
            flat: true
            DialogButtonBox.buttonRole: DialogButtonBox.RejectRole
        }

        Button {
            text: qsTr("Merge")
            flat: true
            Material.foreground: dialog.plan.destructive ? Style.danger : Style.accent
            onClicked: {
                const result = JSON.parse(dialog.books.merge(JSON.stringify(dialog.ids), dialog.keep));
                dialog.close();
                dialog.merged(result.message !== undefined ? result.message : result.error);
            }
        }
    }
}
