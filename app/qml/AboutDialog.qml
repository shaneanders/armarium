import QtQuick
import Armarium
import QtQuick.Controls.Material
import QtQuick.Layouts

Dialog {
    id: dialog

    modal: true
    anchors.centerIn: parent
    width: Math.min(parent.width - 48, 420)
    standardButtons: Dialog.Close

    ColumnLayout {
        width: parent.width
        spacing: 6

        Label {
            Layout.alignment: Qt.AlignHCenter
            text: "Armarium"
            color: Style.foreground
            font.pixelSize: 24
            font.weight: Font.DemiBold
        }

        Label {
            Layout.alignment: Qt.AlignHCenter
            text: Qt.application.version
            color: Style.muted
        }

        Label {
            Layout.fillWidth: true
            Layout.topMargin: 8
            text: qsTr("A personal library for DRM-free ebooks")
            color: Style.foreground
            horizontalAlignment: Text.AlignHCenter
            wrapMode: Text.Wrap
        }

        Label {
            Layout.alignment: Qt.AlignHCenter
            Layout.topMargin: 8
            text: "<a href=\"https://github.com/shaneanders/armarium\">github.com/shaneanders/armarium</a>"
            textFormat: Text.StyledText
            linkColor: Style.accent
            onLinkActivated: link => Qt.openUrlExternally(link)
        }

        Label {
            Layout.alignment: Qt.AlignHCenter
            text: qsTr("© Shane Anderson · GNU GPL v3")
            color: Style.muted
            font.pixelSize: 12
        }
    }
}
