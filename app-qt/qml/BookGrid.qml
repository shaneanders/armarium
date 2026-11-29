import QtQuick
import Armarium
import QtQuick.Controls.Material

// The cover grid: as many columns as fit at the chosen Cover width, each
// tile a Cover with its title and authors underneath.
GridView {
    id: grid

    required property BookModel books

    // A Book was double-clicked, or Enter pressed on it: open it.
    signal activated(int index)
    // A Book was right-clicked at `point` (in this view's coordinates).
    signal menuRequested(int index, point point)
    required property int coverWidth

    readonly property int spacing: 24
    readonly property int columns: Math.max(1, Math.floor((width - leftMargin - rightMargin) / (coverWidth + spacing)))

    leftMargin: 12
    rightMargin: 12
    topMargin: 12
    bottomMargin: 12
    cellWidth: Math.floor((width - leftMargin - rightMargin) / columns)
    cellHeight: Math.round(coverWidth * 1.5) + 64
    model: books
    clip: true
    focus: true
    keyNavigationEnabled: false
    currentIndex: -1
    reuseItems: true
    cacheBuffer: cellHeight * 2
    boundsBehavior: Flickable.StopAtBounds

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
        else if (event.key === Qt.Key_Right)
            moveCurrentIndexRight();
        else if (event.key === Qt.Key_Left)
            moveCurrentIndexLeft();
        else if (event.key === Qt.Key_Down)
            moveCurrentIndexDown();
        else if (event.key === Qt.Key_Up)
            moveCurrentIndexUp();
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

    delegate: Item {
        id: tile

        required property int index
        required property string title
        required property string authors
        required property string thumbnail
        required property bool selected
        required property bool onDevice

        width: grid.cellWidth
        height: grid.cellHeight

        Rectangle {
            anchors.fill: parent
            anchors.margins: 4
            radius: Style.radius
            color: tile.selected ? Style.selection : "transparent"
            border.width: tile.selected && grid.activeFocus && grid.currentIndex === tile.index ? 1 : 0
            border.color: Style.accent
        }

        Column {
            anchors.horizontalCenter: parent.horizontalCenter
            y: 10
            width: grid.coverWidth
            spacing: 6

            CoverImage {
                width: grid.coverWidth
                height: Math.round(grid.coverWidth * 1.5)
                source: tile.thumbnail
                onDevice: tile.onDevice
                title: tile.title
                authors: tile.authors
            }

            Label {
                width: parent.width
                text: tile.title
                color: Style.foreground
                font.weight: Font.DemiBold
                elide: Text.ElideRight
            }

            Label {
                width: parent.width
                text: tile.authors
                color: Style.muted
                font.pixelSize: 12
                elide: Text.ElideRight
            }
        }

        MouseArea {
            anchors.fill: parent
            acceptedButtons: Qt.LeftButton | Qt.RightButton
            onClicked: mouse => {
                grid.forceActiveFocus();
                grid.currentIndex = tile.index;
                if (mouse.button === Qt.RightButton) {
                    // Right-clicking a Book outside the selection selects it.
                    if (!tile.selected)
                        grid.books.click(tile.index, false, false);
                    grid.menuRequested(tile.index, mapToItem(grid, mouse.x, mouse.y));
                    return;
                }
                grid.books.click(tile.index, (mouse.modifiers & Qt.ControlModifier) !== 0, (mouse.modifiers & Qt.ShiftModifier) !== 0);
            }
            onDoubleClicked: mouse => {
                if (mouse.button === Qt.LeftButton)
                    grid.activated(tile.index);
            }
        }
    }
}
