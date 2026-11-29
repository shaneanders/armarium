import QtQuick
import Armarium
import QtQuick.Controls.Material
import QtQuick.Layouts

// What became of each file in the last Import.
Dialog {
    id: dialog

    property var rows: []

    title: qsTr("Import Details")
    modal: true
    standardButtons: Dialog.Close
    anchors.centerIn: parent
    width: Math.min(parent.width - 48, 640)
    height: Math.min(parent.height - 48, 520)

    ListView {
        anchors.fill: parent
        clip: true
        model: dialog.rows

        ScrollBar.vertical: ScrollBar {}

        delegate: ColumnLayout {
            id: row

            required property var modelData

            width: ListView.view.width
            spacing: 2

            Label {
                Layout.fillWidth: true
                Layout.topMargin: 8
                text: row.modelData.file
                color: Style.foreground
                elide: Text.ElideMiddle

                ToolTip.visible: hover.hovered
                ToolTip.text: row.modelData.path
                ToolTip.delay: 600

                HoverHandler {
                    id: hover
                }
            }

            Label {
                Layout.fillWidth: true
                Layout.bottomMargin: 8
                text: row.modelData.status
                color: row.modelData.status.startsWith("Skipped") ? Style.muted : Style.success
                font.pixelSize: 12
                wrapMode: Text.Wrap
            }
        }
    }
}
