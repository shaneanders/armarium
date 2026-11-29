import QtQuick
import QtQuick.Controls.Material
import QtQuick.Dialogs
import QtQuick.Layouts
import Armarium

ApplicationWindow {
    id: window

    property bool detailsHidden: false

    // Opens Edit Metadata for the selection: one Book or several.
    function editSelected() {
        const info = books.editForm();
        if (info === "")
            return;
        const edit = JSON.parse(info);
        if (edit.mode === "single")
            metadataDialog.edit(edit.id, edit.form, edit.cover);
        else
            bulkDialog.edit(edit.ids, edit.form);
    }

    // Opens the selected Book's Format `ext` ("" for its EPUB, else its
    // PDF) in the default Reader.
    function openFormat(ext) {
        const target = books.formatUrl(ext);
        if (target === "")
            return;
        const found = JSON.parse(target);
        if (found.error !== undefined)
            toast.show(found.error);
        else if (!Qt.openUrlExternally(found.url))
            toast.show(qsTr("Could not open the book"));
    }

    function showInFiles() {
        const folder = books.showInFiles();
        if (folder !== "" && !Qt.openUrlExternally(folder))
            toast.show(qsTr("Could not show the book"));
    }

    function confirmDelete() {
        const prompt = books.deletePrompt();
        if (prompt === "")
            return;
        confirm.ask(JSON.parse(prompt), () => {
            const error = books.deleteSelected();
            if (error !== "")
                toast.show(error);
        });
    }

    function confirmDeleteFormat(ext) {
        const prompt = books.deleteFormatPrompt(ext);
        if (prompt === "")
            return;
        confirm.ask(JSON.parse(prompt), () => {
            const error = books.deleteFormat(ext);
            if (error !== "")
                toast.show(error);
        });
    }

    // Sends the selection to the Kindle, first asking EPUB or PDF if any of
    // it has both. The choice is not remembered.
    function sendSelected() {
        const prompt = books.sendPrompt();
        if (prompt === "")
            books.send("epub");
        else
            sendChoice.ask(JSON.parse(prompt));
    }

    function mergeSelected() {
        const form = books.mergeForm();
        if (form !== "")
            mergeDialog.ask(JSON.parse(form));
    }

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
        onImported: (summary, details) => {
            importDetails.title = qsTr("Import Details");
            importDetails.rows = JSON.parse(details);
            toast.show(summary, importDetails.rows.length > 0 ? qsTr("Details") : "");
        }
        onNotice: text => toast.show(text)
        onSent: (summary, details) => {
            importDetails.title = qsTr("Send Details");
            importDetails.rows = JSON.parse(details);
            toast.show(summary, qsTr("Details"));
        }
    }

    FileDialog {
        id: importFiles

        title: qsTr("Import Books")
        fileMode: FileDialog.OpenFiles
        nameFilters: [qsTr("EPUB and PDF (*.epub *.pdf)")]
        acceptLabel: qsTr("Import")
        onAccepted: books.importUrls(selectedFiles)
    }

    FolderDialog {
        id: importFolder

        title: qsTr("Import Folder")
        acceptLabel: qsTr("Import")
        onAccepted: books.importUrls([selectedFolder])
    }

    ImportDetails {
        id: importDetails
    }

    ConfirmDialog {
        id: confirm
    }

    // EPUB or PDF, for Books that have both.
    Dialog {
        id: sendChoice

        property string body

        function ask(prompt) {
            title = prompt.heading;
            body = prompt.body;
            open();
        }

        modal: true
        anchors.centerIn: parent
        width: Math.min(window.width - 48, 460)

        Label {
            width: parent.width
            text: sendChoice.body
            color: Style.muted
            wrapMode: Text.Wrap
        }

        footer: DialogButtonBox {
            Button {
                text: qsTr("Cancel")
                flat: true
                DialogButtonBox.buttonRole: DialogButtonBox.RejectRole
            }

            Button {
                text: qsTr("PDF")
                flat: true
                onClicked: {
                    sendChoice.close();
                    books.send("pdf");
                }
            }

            Button {
                text: qsTr("EPUB")
                flat: true
                Material.foreground: Style.accent
                onClicked: {
                    sendChoice.close();
                    books.send("epub");
                }
            }
        }
    }

    // A Kindle is noticed within a couple of seconds of being mounted.
    Timer {
        interval: 2000
        repeat: true
        running: true
        triggeredOnStart: true
        onTriggered: books.checkDevice()
    }

    PreferencesDialog {
        id: preferences

        books: books
    }

    AboutDialog {
        id: about
    }

    Shortcut {
        sequences: [StandardKey.Preferences, "Ctrl+,"]
        onActivated: preferences.open()
    }

    MergeDialog {
        id: mergeDialog

        books: books
        onMerged: message => toast.show(message)
    }

    // The menu for the selection, on a right-click.
    Menu {
        id: bookMenu

        readonly property var book: books.details ? JSON.parse(books.details) : null
        readonly property int selected: books.selectedCount

        function showAt(view, point) {
            popup(view, point.x, point.y);
        }

        Instantiator {
            model: bookMenu.selected === 1 && bookMenu.book ? bookMenu.book.formats : []
            onObjectAdded: (index, object) => bookMenu.insertItem(index, object)
            onObjectRemoved: (index, object) => bookMenu.removeItem(object)

            delegate: MenuItem {
                required property var modelData

                text: qsTr("Open %1").arg(modelData.label)
                onTriggered: window.openFormat(modelData.extension)
            }
        }

        MenuSeparator {
            visible: bookMenu.selected === 1
            height: visible ? implicitHeight : 0
        }

        MenuItem {
            text: bookMenu.selected === 1 ? qsTr("Edit Metadata…") : qsTr("Edit Metadata of %n Books…", "", bookMenu.selected)
            onTriggered: window.editSelected()
        }

        MenuItem {
            visible: bookMenu.selected === 1
            height: visible ? implicitHeight : 0
            text: qsTr("Show in Files")
            onTriggered: window.showInFiles()
        }

        MenuItem {
            visible: bookMenu.selected > 1
            height: visible ? implicitHeight : 0
            text: qsTr("Merge %n Books…", "", bookMenu.selected)
            onTriggered: window.mergeSelected()
        }

        MenuSeparator {
            visible: books.deviceName !== ""
            height: visible ? implicitHeight : 0
        }

        MenuItem {
            visible: books.deviceName !== ""
            height: visible ? implicitHeight : 0
            enabled: !books.sending
            text: bookMenu.selected === 1 ? qsTr("Send to Kindle") : qsTr("Send %n Books to Kindle", "", bookMenu.selected)
            onTriggered: window.sendSelected()
        }

        MenuSeparator {}

        MenuItem {
            text: bookMenu.selected === 1 ? qsTr("Move to Trash…") : qsTr("Move %n Books to Trash…", "", bookMenu.selected)
            onTriggered: window.confirmDelete()
        }
    }

    Shortcut {
        sequences: [StandardKey.Delete]
        enabled: !search.activeFocus && books.selectedCount > 0
        onActivated: window.confirmDelete()
    }

    MetadataDialog {
        id: metadataDialog

        books: books
    }

    BulkMetadataDialog {
        id: bulkDialog

        books: books
    }

    Toast {
        id: toast

        onAction: importDetails.open()
    }

    Shortcut {
        sequences: [StandardKey.Open]
        enabled: !books.importing
        onActivated: importFiles.open()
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
                        id: importButton

                        text: qsTr("Import")
                        enabled: !books.importing
                        onClicked: importMenu.open()

                        Menu {
                            id: importMenu

                            y: importButton.height

                            MenuItem {
                                text: qsTr("Import Files…")
                                onTriggered: importFiles.open()
                            }

                            MenuItem {
                                text: qsTr("Import Folder…")
                                onTriggered: importFolder.open()
                            }
                        }
                    }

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

                    // The connected Kindle: its name, free space and Eject.
                    RowLayout {
                        Layout.leftMargin: 8
                        visible: books.deviceName !== ""
                        spacing: 6

                        Label {
                            text: books.deviceName
                            color: Style.foreground
                        }

                        Label {
                            text: books.deviceFree
                            color: Style.muted
                        }

                        ToolButton {
                            text: "⏏"
                            enabled: !books.sending
                            onClicked: books.eject()
                            ToolTip.visible: hovered
                            ToolTip.text: qsTr("Eject %1").arg(books.deviceName)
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

                    ToolButton {
                        id: menuButton

                        text: "☰"
                        onClicked: mainMenu.open()
                        ToolTip.visible: hovered
                        ToolTip.text: qsTr("Main Menu")

                        Menu {
                            id: mainMenu

                            y: menuButton.height

                            MenuItem {
                                text: qsTr("Preferences")
                                onTriggered: preferences.open()
                            }

                            MenuItem {
                                text: qsTr("About Armarium")
                                onTriggered: about.open()
                            }
                        }
                    }
                }
            }

            ProgressBar {
                Layout.fillWidth: true
                visible: books.importing || books.sending
                value: books.progress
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
                        detail: qsTr("Import EPUB or PDF files, or drop them here")

                        Button {
                            id: importBooks

                            text: qsTr("Import Books…")
                            leftPadding: 20
                            rightPadding: 20

                            background: Rectangle {
                                implicitHeight: 40
                                radius: Math.max(Style.smallRadius, 6)
                                color: importBooks.down ? Qt.darker(Style.accent, 1.15) : Style.accent
                            }

                            contentItem: Label {
                                text: importBooks.text
                                color: Style.background
                                font.weight: Font.DemiBold
                                horizontalAlignment: Text.AlignHCenter
                                verticalAlignment: Text.AlignVCenter
                            }
                            enabled: !books.importing
                            onClicked: importFiles.open()
                        }
                    }

                    Message {
                        title: qsTr("No Results")
                        detail: qsTr("Try a different search")
                    }

                    BookGrid {
                        id: grid

                        onActivated: window.openFormat("")
                        onMenuRequested: (index, point) => bookMenu.showAt(grid, point)

                        books: books
                        coverWidth: session.coverWidth
                    }

                    BookList {
                        id: list

                        onActivated: window.openFormat("")
                        onMenuRequested: (index, point) => bookMenu.showAt(list, point)

                        books: books
                    }
                }

                DetailsPane {
                    Layout.preferredWidth: 340
                    Layout.fillHeight: true
                    visible: books.total > 0 && !window.detailsHidden
                    books: books
                    onEditRequested: window.editSelected()
                    onMergeRequested: window.mergeSelected()
                    onSendRequested: window.sendSelected()
                    onOpenFormat: ext => window.openFormat(ext)
                    onDeleteFormat: ext => window.confirmDeleteFormat(ext)
                }
            }
        }

        // Files and folders dropped anywhere in the window are imported.
        DropArea {
            anchors.fill: parent
            enabled: !books.importing
            onDropped: drop => {
                if (!drop.hasUrls)
                    return;
                drop.accept(Qt.CopyAction);
                books.importUrls(drop.urls);
            }
        }
    }

    // A message filling the content area, such as "No Books Yet", with
    // optional items (a button, say) under its text.
    component Message: Item {
        id: message

        property string title
        property string detail
        default property alias extra: slot.data

        ColumnLayout {
            anchors.centerIn: parent
            width: Math.min(message.width - 48, 520)
            spacing: 8

            Label {
                Layout.fillWidth: true
                text: message.title
                color: Style.foreground
                font.pixelSize: 24
                font.weight: Font.DemiBold
                horizontalAlignment: Text.AlignHCenter
            }

            Label {
                Layout.fillWidth: true
                text: message.detail
                color: Style.muted
                wrapMode: Text.Wrap
                horizontalAlignment: Text.AlignHCenter
            }

            Row {
                id: slot

                Layout.alignment: Qt.AlignHCenter
                Layout.topMargin: 12
            }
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
