import QtQuick
import Armarium
import QtQuick.Controls.Material
import QtQuick.Layouts

// The details sidebar for the selected Book: Cover, title and authors, its
// Formats and the rest of its Metadata. With no single Book selected it says
// how many are.
Rectangle {
    id: pane

    required property BookModel books

    readonly property var book: books.details ? JSON.parse(books.details) : null

    // The user asked to edit the selected Books' Metadata.
    signal editRequested
    signal mergeRequested
    signal sendRequested
    // Open, or move to the Trash, the selected Book's Format `ext`.
    signal openFormat(string ext)
    signal deleteFormat(string ext)

    color: Style.sunken

    Rectangle {
        anchors.left: parent.left
        width: 1
        height: parent.height
        color: Style.separator
    }

    Column {
        anchors.centerIn: parent
        visible: pane.book === null
        spacing: 16

        Label {
            anchors.horizontalCenter: parent.horizontalCenter
            text: pane.books.selectedCount === 0 ? qsTr("No Book Selected") : qsTr("%n Books Selected", "", pane.books.selectedCount)
            color: Style.muted
            font.pixelSize: 16
        }

        Button {
            anchors.horizontalCenter: parent.horizontalCenter
            visible: pane.books.selectedCount > 1
            text: qsTr("Edit %n Books…", "", pane.books.selectedCount)
            onClicked: pane.editRequested()
        }

        Button {
            anchors.horizontalCenter: parent.horizontalCenter
            visible: pane.books.selectedCount > 1
            text: qsTr("Merge %n Books…", "", pane.books.selectedCount)
            onClicked: pane.mergeRequested()
        }

        Button {
            anchors.horizontalCenter: parent.horizontalCenter
            visible: pane.books.selectedCount > 1 && pane.books.deviceName !== ""
            enabled: !pane.books.sending
            text: qsTr("Send to Kindle")
            onClicked: pane.sendRequested()
        }
    }

    component SectionTitle: Label {
        Layout.topMargin: 6
        color: Style.muted
        font.pixelSize: 12
        font.weight: Font.DemiBold
    }

    component Field: TextEdit {
        Layout.fillWidth: true
        readOnly: true
        selectByMouse: true
        wrapMode: TextEdit.Wrap
        color: Style.foreground
        selectionColor: Style.accent
        font.pixelSize: 14
    }

    ScrollView {
        id: scroll

        anchors.fill: parent
        visible: pane.book !== null
        contentWidth: availableWidth

        ColumnLayout {
            width: scroll.availableWidth
            spacing: 10

            Item {
                Layout.preferredHeight: 8
            }

            CoverImage {
                Layout.alignment: Qt.AlignHCenter
                width: 200
                height: 300
                source: pane.book ? pane.book.cover : ""
                title: pane.book ? pane.book.title : ""
                authors: pane.book ? pane.book.authors : ""
            }

            Field {
                Layout.leftMargin: 18
                Layout.rightMargin: 18
                Layout.topMargin: 8
                text: pane.book ? pane.book.title : ""
                horizontalAlignment: Text.AlignHCenter
                font.pixelSize: 20
                font.weight: Font.DemiBold
            }

            Field {
                Layout.leftMargin: 18
                Layout.rightMargin: 18
                text: pane.book ? pane.book.authors : ""
                horizontalAlignment: Text.AlignHCenter
                color: Style.muted
            }

            Label {
                Layout.alignment: Qt.AlignHCenter
                visible: pane.book !== null && pane.book.onDevice
                text: qsTr("✓ On Kindle")
                color: Style.success
            }

            RowLayout {
                Layout.alignment: Qt.AlignHCenter
                spacing: 8

                Button {
                    text: qsTr("Edit…")
                    onClicked: pane.editRequested()
                }

                Button {
                    visible: pane.books.deviceName !== ""
                    enabled: !pane.books.sending
                    text: qsTr("Send to Kindle")
                    onClicked: pane.sendRequested()
                }
            }

            ColumnLayout {
                Layout.margins: 18
                Layout.fillWidth: true
                spacing: 6

                SectionTitle {
                    text: qsTr("Formats")
                }

                Repeater {
                    model: pane.book ? pane.book.formats : []

                    delegate: Rectangle {
                        id: formatRow

                        required property var modelData

                        Layout.fillWidth: true
                        implicitHeight: 52
                        radius: Style.smallRadius
                        color: Style.surface

                        Column {
                            anchors.verticalCenter: parent.verticalCenter
                            x: 12
                            width: parent.width - 160

                            Label {
                                text: formatRow.modelData.label
                                color: Style.foreground
                                font.weight: Font.DemiBold
                            }

                            Label {
                                width: parent.width
                                text: formatRow.modelData.size
                                color: Style.muted
                                font.pixelSize: 12
                                elide: Text.ElideMiddle
                            }
                        }

                        Row {
                            anchors.right: parent.right
                            anchors.rightMargin: 4
                            anchors.verticalCenter: parent.verticalCenter
                            spacing: 0

                            Button {
                                text: qsTr("Open")
                                flat: true
                                onClicked: pane.openFormat(formatRow.modelData.extension)
                            }

                            ToolButton {
                                text: "🗑"
                                onClicked: pane.deleteFormat(formatRow.modelData.extension)
                                ToolTip.visible: hovered
                                ToolTip.text: qsTr("Move %1 to Trash…").arg(formatRow.modelData.label)
                            }
                        }

                        ToolTip.visible: formatHover.hovered
                        ToolTip.text: formatRow.modelData.fileName
                        ToolTip.delay: 600

                        HoverHandler {
                            id: formatHover
                        }
                    }
                }

                SectionTitle {
                    text: qsTr("Details")
                }

                Repeater {
                    model: {
                        if (!pane.book)
                            return [];
                        const added = new Date(pane.book.dateAdded * 1000).toLocaleDateString(Qt.locale(), Locale.ShortFormat);
                        return pane.book.rows.concat([
                            {
                                label: qsTr("Date Added"),
                                value: added
                            }
                        ]);
                    }

                    delegate: ColumnLayout {
                        id: detailRow

                        required property var modelData

                        Layout.fillWidth: true
                        spacing: 0

                        Label {
                            text: detailRow.modelData.label
                            color: Style.muted
                            font.pixelSize: 12
                        }

                        Field {
                            text: detailRow.modelData.value
                        }
                    }
                }

                SectionTitle {
                    visible: pane.book !== null && pane.book.description !== ""
                    text: qsTr("Description")
                }

                Field {
                    visible: pane.book !== null && pane.book.description !== ""
                    text: pane.book ? pane.book.description : ""
                    textFormat: TextEdit.PlainText
                }
            }
        }
    }
}
