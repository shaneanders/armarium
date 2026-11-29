import QtQuick
import Armarium
import QtQuick.Controls.Material

// A Book's Cover at 2:3. Until the thumbnail loads, or for a Book with no
// Cover, a placeholder shows the title and authors. A Cover close to 2:3
// fills the frame; any other is shown whole on the placeholder's backdrop
// rather than cropped.
Rectangle {
    id: cover

    property string source
    property string title
    property string authors
    property bool showText: true
    // Shows a tick: the Book has a copy on the connected Kindle.
    property bool onDevice: false

    readonly property bool loaded: image.status === Image.Ready

    implicitWidth: 160
    implicitHeight: Math.round(width * 1.5)
    color: Style.surface
    radius: Style.smallRadius
    clip: true

    Column {
        anchors.fill: parent
        anchors.margins: 8
        spacing: 6
        visible: cover.showText && !cover.loaded

        Item {
            width: 1
            height: parent.height * 0.25
        }

        Label {
            width: parent.width
            text: cover.title
            color: Style.foreground
            font.weight: Font.DemiBold
            font.pixelSize: Math.max(11, Math.round(cover.width / 11))
            horizontalAlignment: Text.AlignHCenter
            wrapMode: Text.WrapAtWordBoundaryOrAnywhere
            maximumLineCount: 5
            elide: Text.ElideRight
        }

        Label {
            width: parent.width
            text: cover.authors
            color: Style.muted
            font.pixelSize: Math.max(10, Math.round(cover.width / 14))
            horizontalAlignment: Text.AlignHCenter
            wrapMode: Text.WordWrap
            maximumLineCount: 2
            elide: Text.ElideRight
        }
    }

    Image {
        id: image

        readonly property bool fills: {
            if (sourceSize.width <= 0 || sourceSize.height <= 0)
                return true;
            const ratio = (sourceSize.width / sourceSize.height) / (2 / 3);
            return Math.abs(ratio - 1) <= 0.03;
        }

        anchors.fill: parent
        source: cover.source
        asynchronous: true
        smooth: true
        mipmap: true
        fillMode: fills ? Image.PreserveAspectCrop : Image.PreserveAspectFit
    }

    Rectangle {
        anchors.right: parent.right
        anchors.bottom: parent.bottom
        anchors.margins: Math.max(2, Math.round(cover.width / 40))
        visible: cover.onDevice
        width: Math.max(14, Math.round(cover.width / 7))
        height: width
        radius: width / 2
        color: Style.success

        Label {
            anchors.centerIn: parent
            text: "✓"
            color: Style.background
            font.pixelSize: Math.round(parent.width * 0.7)
            font.weight: Font.Bold
        }

        ToolTip.visible: tickHover.hovered
        ToolTip.text: qsTr("On Kindle")
        ToolTip.delay: 600

        HoverHandler {
            id: tickHover
        }
    }
}
