import QtQuick
import Armarium
import QtQuick.Controls.Material
import QtQuick.Layouts

// The list: a row per Book under sortable column headers.
ListView {
    id: list

    required property BookModel books

    // A Book was double-clicked, or Enter pressed on it: open it.
    signal activated(int index)
    // A Book was right-clicked at `point` (in this view's coordinates).
    signal menuRequested(int index, point point)

    // Fixed columns; Title and Authors share what is left, 3:2.
    readonly property int coverColumn: 56
    readonly property int seriesColumn: 170
    readonly property int formatsColumn: 110
    readonly property int dateColumn: 120
    readonly property int flexible: Math.max(200, width - coverColumn - seriesColumn - formatsColumn - dateColumn - 24)
    readonly property int titleColumn: Math.round(flexible * 0.6)
    readonly property int authorsColumn: flexible - titleColumn

    function formatDate(seconds) {
        return new Date(seconds * 1000).toLocaleDateString(Qt.locale(), Locale.ShortFormat);
    }

    model: books
    clip: true
    focus: true
    keyNavigationEnabled: false
    currentIndex: -1
    reuseItems: true
    boundsBehavior: Flickable.StopAtBounds
    headerPositioning: ListView.OverlayHeader

    ScrollBar.vertical: ScrollBar {}

    Keys.onPressed: event => {
        if ((event.key === Qt.Key_Return || event.key === Qt.Key_Enter) && currentIndex >= 0) {
            activated(currentIndex);
            event.accepted = true;
            return;
        }
        const extend = (event.modifiers & Qt.ShiftModifier) !== 0;
        const before = currentIndex;
        if (currentIndex < 0)
            currentIndex = Math.max(0, books.firstSelectedRow());
        else if (event.key === Qt.Key_Down)
            incrementCurrentIndex();
        else if (event.key === Qt.Key_Up)
            decrementCurrentIndex();
        else if (event.key === Qt.Key_Home)
            currentIndex = 0;
        else if (event.key === Qt.Key_End)
            currentIndex = count - 1;
        else
            return;
        event.accepted = true;
        if (currentIndex !== before || before < 0)
            books.click(currentIndex, false, extend);
    }

    component HeaderCell: ItemDelegate {
        id: headerCell

        property string key
        property string label

        height: 36
        padding: 0
        leftPadding: 8
        hoverEnabled: true
        onClicked: list.books.sortByColumn(key)

        contentItem: Label {
            text: headerCell.label + (list.books.sortKey === headerCell.key ? (list.books.descending ? "  ▾" : "  ▴") : "")
            color: list.books.sortKey === headerCell.key ? Style.foreground : Style.muted
            font.weight: Font.DemiBold
            font.pixelSize: 12
            verticalAlignment: Text.AlignVCenter
            elide: Text.ElideRight
        }
    }

    header: Rectangle {
        z: 2
        width: list.width
        height: 36
        color: Style.background

        Row {
            x: 12

            Item {
                width: list.coverColumn
                height: 1
            }

            HeaderCell {
                width: list.titleColumn
                key: "title"
                label: qsTr("Title")
            }

            HeaderCell {
                width: list.authorsColumn
                key: "authors"
                label: qsTr("Authors")
            }

            HeaderCell {
                width: list.seriesColumn
                key: "series"
                label: qsTr("Series")
            }

            HeaderCell {
                width: list.formatsColumn
                key: "formats"
                label: qsTr("Formats")
            }

            HeaderCell {
                width: list.dateColumn
                key: "date-added"
                label: qsTr("Date Added")
            }
        }

        Rectangle {
            anchors.bottom: parent.bottom
            width: parent.width
            height: 1
            color: Style.separator
        }
    }

    component Cell: Label {
        leftPadding: 8
        rightPadding: 8
        height: parent.height
        verticalAlignment: Text.AlignVCenter
        elide: Text.ElideRight
        color: Style.foreground
    }

    delegate: Rectangle {
        id: row

        required property int index
        required property string title
        required property string authors
        required property string series
        required property string formats
        required property real dateAdded
        required property string thumbnail
        required property bool selected
        required property bool onDevice

        width: list.width
        height: 60
        color: selected ? Style.selection : "transparent"

        Row {
            x: 12
            height: parent.height

            Item {
                width: list.coverColumn
                height: parent.height

                CoverImage {
                    anchors.centerIn: parent
                    width: 32
                    height: 48
                    source: row.thumbnail
                    onDevice: row.onDevice
                    showText: false
                }
            }

            Cell {
                width: list.titleColumn
                text: row.title
                font.weight: Font.DemiBold
            }

            Cell {
                width: list.authorsColumn
                text: row.authors
            }

            Cell {
                width: list.seriesColumn
                text: row.series
                color: Style.muted
            }

            Cell {
                width: list.formatsColumn
                text: row.formats
                color: Style.muted
            }

            Cell {
                width: list.dateColumn
                text: list.formatDate(row.dateAdded)
                color: Style.muted
            }
        }

        Rectangle {
            anchors.bottom: parent.bottom
            width: parent.width
            height: 1
            color: Style.separator
        }

        MouseArea {
            anchors.fill: parent
            acceptedButtons: Qt.LeftButton | Qt.RightButton
            onClicked: mouse => {
                list.forceActiveFocus();
                list.currentIndex = row.index;
                if (mouse.button === Qt.RightButton) {
                    // Right-clicking a Book outside the selection selects it.
                    if (!row.selected)
                        list.books.click(row.index, false, false);
                    list.menuRequested(row.index, mapToItem(list, mouse.x, mouse.y));
                    return;
                }
                list.books.click(row.index, (mouse.modifiers & Qt.ControlModifier) !== 0, (mouse.modifiers & Qt.ShiftModifier) !== 0);
            }
            onDoubleClicked: mouse => {
                if (mouse.button === Qt.LeftButton)
                    list.activated(row.index);
            }
        }
    }
}
