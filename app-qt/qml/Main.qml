import QtQuick
import QtQuick.Controls.Material
import QtQuick.Layouts
import Armarium

ApplicationWindow {
    id: window

    property bool detailsHidden: false

    function zoom(steps) {
        session.coverWidth = steps === 0 ? 160 : session.coverWidth + steps * 32;
    }

    width: 1100
    height: 760
    visible: true
    title: session.title
    color: Style.background
    Material.theme: Style.dark ? Material.Dark : Material.Light
    Material.accent: Style.accent
    Material.background: Style.background
    Material.foreground: Style.foreground
    Material.roundedScale: Style.radius

    Session {
        id: session

        Component.onCompleted: listen()
        onActivated: {
            window.show();
            window.raise();
            window.requestActivate();
        }
    }

    BookModel {
        id: books

        Component.onCompleted: load(session.library)
    }

    Shortcut {
        sequences: [StandardKey.Quit]
        context: Qt.ApplicationShortcut
        onActivated: Qt.quit()
    }

    Shortcut {
        sequences: [StandardKey.Find]
        onActivated: {
            search.forceActiveFocus();
            search.selectAll();
        }
    }

    Shortcut {
        sequences: [StandardKey.SelectAll]
        enabled: !search.activeFocus
        onActivated: books.selectAll()
    }

    Shortcut {
        sequence: "I"
        enabled: !search.activeFocus
        onActivated: window.detailsHidden = !window.detailsHidden
    }

    Shortcut {
        sequences: [StandardKey.ZoomIn, "Ctrl+="]
        onActivated: window.zoom(1)
    }

    Shortcut {
        sequences: [StandardKey.ZoomOut]
        onActivated: window.zoom(-1)
    }

    Shortcut {
        sequence: "Ctrl+0"
        onActivated: window.zoom(0)
    }

    // Everything the window shows, in one item so a screenshot can grab it.
    Rectangle {
        id: page

        anchors.fill: parent
        color: Style.background

        ColumnLayout {
            anchors.fill: parent
            spacing: 0

            ToolBar {
                Layout.fillWidth: true
                Material.background: Style.sunken
                Material.elevation: 0

                RowLayout {
                    anchors.fill: parent
                    anchors.leftMargin: 8
                    anchors.rightMargin: 8
                    spacing: 4

                    ToolButton {
                        id: sortButton

                        text: qsTr("Sort")
                        onClicked: sortMenu.open()

                        Menu {
                            id: sortMenu

                            y: sortButton.height

                            Repeater {
                                model: [
                                    {
                                        key: "title",
                                        label: qsTr("Title")
                                    },
                                    {
                                        key: "authors",
                                        label: qsTr("Authors")
                                    },
                                    {
                                        key: "series",
                                        label: qsTr("Series")
                                    },
                                    {
                                        key: "formats",
                                        label: qsTr("Formats")
                                    },
                                    {
                                        key: "date-added",
                                        label: qsTr("Date Added")
                                    }
                                ]

                                delegate: MenuItem {
                                    required property var modelData

                                    text: modelData.label
                                    checkable: true
                                    checked: books.sortKey === modelData.key
                                    onTriggered: books.sortBy(modelData.key, books.descending)
                                }
                            }

                            MenuSeparator {}

                            MenuItem {
                                text: qsTr("Ascending")
                                checkable: true
                                checked: !books.descending
                                onTriggered: books.sortBy(books.sortKey, false)
                            }

                            MenuItem {
                                text: qsTr("Descending")
                                checkable: true
                                checked: books.descending
                                onTriggered: books.sortBy(books.sortKey, true)
                            }
                        }
                    }

                    Item {
                        Layout.fillWidth: true
                    }

                    TextField {
                        id: search

                        Layout.preferredWidth: 360
                        placeholderText: qsTr("Search title, author or series")
                        onTextChanged: books.query = text
                        Keys.onEscapePressed: {
                            if (text === "")
                                content.forceActiveFocus();
                            else
                                clear();
                        }
                    }

                    Item {
                        Layout.fillWidth: true
                    }

                    ButtonGroup {
                        id: viewGroup
                    }

                    ToolButton {
                        text: qsTr("Grid")
                        checkable: true
                        checked: session.view === "grid"
                        ButtonGroup.group: viewGroup
                        onClicked: session.view = "grid"
                    }

                    ToolButton {
                        text: qsTr("List")
                        checkable: true
                        checked: session.view === "list"
                        ButtonGroup.group: viewGroup
                        onClicked: session.view = "list"
                    }
                }
            }

            RowLayout {
                Layout.fillWidth: true
                Layout.fillHeight: true
                spacing: 0

                StackLayout {
                    id: content

                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    currentIndex: {
                        if (books.error !== "")
                            return 0;
                        if (books.total === 0)
                            return 1;
                        if (books.count === 0)
                            return 2;
                        return session.view === "list" ? 4 : 3;
                    }
                    onCurrentIndexChanged: {
                        if (currentIndex === 3)
                            grid.forceActiveFocus();
                        else if (currentIndex === 4)
                            list.forceActiveFocus();
                    }

                    Message {
                        title: qsTr("Cannot Open the Library")
                        detail: books.error
                    }

                    Message {
                        title: qsTr("No Books Yet")
                        detail: qsTr("Import EPUB or PDF files to fill your Library")
                    }

                    Message {
                        title: qsTr("No Results")
                        detail: qsTr("Try a different search")
                    }

                    BookGrid {
                        id: grid

                        books: books
                        coverWidth: session.coverWidth
                    }

                    BookList {
                        id: list

                        books: books
                    }
                }

                DetailsPane {
                    Layout.preferredWidth: 340
                    Layout.fillHeight: true
                    visible: books.total > 0 && !window.detailsHidden
                    books: books
                }
            }
        }
    }

    component Message: ColumnLayout {
        property string title
        property string detail

        spacing: 8

        Item {
            Layout.fillHeight: true
        }

        Label {
            Layout.alignment: Qt.AlignHCenter
            text: parent.title
            color: Style.foreground
            font.pixelSize: 24
            font.weight: Font.DemiBold
        }

        Label {
            Layout.alignment: Qt.AlignHCenter
            Layout.maximumWidth: 520
            text: parent.detail
            color: Style.muted
            wrapMode: Text.Wrap
            horizontalAlignment: Text.AlignHCenter
        }

        Item {
            Layout.fillHeight: true
        }
    }

    // ARMARIUM_SCREENSHOT: save the window once it has settled, then quit.
    Timer {
        interval: 2500
        running: session.screenshot !== ""
        onTriggered: {
            const grabbing = page.grabToImage(result => {
                if (!result.saveToFile(session.screenshot))
                    console.warn("screenshot failed:", session.screenshot);
                Qt.quit();
            });
            if (!grabbing) {
                console.warn("screenshot failed: nothing to grab");
                Qt.quit();
            }
        }
    }
}
