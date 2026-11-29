import QtQuick
import Armarium
import QtQuick.Controls.Material
import QtQuick.Dialogs
import QtQuick.Layouts

// The Cover picker: an image file the user uploads first, then Cover
// Candidates found in Apple Books. Choosing one hands it back (staged, not
// saved); nothing is sent to Apple until the picker opens.
Dialog {
    id: picker

    required property BookModel books
    property string bookTitle
    property var candidates: []
    property string status
    property bool searching: false
    property bool downloading: false
    // Search responses by term for this run of the app: Apple allows about
    // 20 requests a minute. Failed searches are not kept.
    property var searches: ({})
    // Bumped by each search, so a slow earlier one doesn't show its results.
    property int generation: 0

    // An image was chosen: the staged file's path and a URL to preview it.
    signal chosen(string path, string url)

    function pick(title, authorSortName) {
        bookTitle = title;
        term.text = books.coverSearchTerm(title, authorSortName);
        open();
        search();
    }

    function search() {
        const query = term.text.trim();
        candidates = [];
        generation += 1;
        if (query === "") {
            status = qsTr("Search for the book’s title and author");
            return;
        }
        const key = query.toLowerCase();
        if (searches[key] !== undefined) {
            show(searches[key], key);
            return;
        }
        const mine = generation;
        searching = true;
        status = "";
        const request = new XMLHttpRequest();
        request.timeout = 10000;
        request.onreadystatechange = () => {
            if (request.readyState !== XMLHttpRequest.DONE || mine !== generation)
                return;
            searching = false;
            if (request.status === 200)
                show(request.responseText, key);
            else
                status = qsTr("Couldn’t reach Apple Books: %1").arg(request.status === 0 ? qsTr("no connection") : "HTTP " + request.status);
        };
        request.open("GET", books.coverSearchUrl(query));
        request.send();
    }

    function show(response, key) {
        const result = JSON.parse(books.coverCandidates(response, bookTitle));
        if (result.error !== undefined) {
            status = result.error;
            return;
        }
        searches[key] = response;
        candidates = result.candidates;
        status = candidates.length === 0 ? qsTr("No covers found") : "";
    }

    function download(candidate) {
        if (downloading)
            return;
        downloading = true;
        const mine = generation;
        const request = new XMLHttpRequest();
        request.timeout = 30000;
        request.onreadystatechange = () => {
            if (request.readyState !== XMLHttpRequest.DONE)
                return;
            downloading = false;
            if (!opened || mine !== generation)
                return;
            if (request.status !== 200) {
                status = qsTr("Couldn’t download the cover: %1").arg(request.status === 0 ? qsTr("no connection") : "HTTP " + request.status);
                return;
            }
            choose(JSON.parse(books.stageCoverBytes(request.response)));
        };
        request.open("GET", candidate.full);
        // Only allowed once the request is open.
        request.responseType = "arraybuffer";
        request.send();
    }

    function choose(staged) {
        if (staged.error !== undefined) {
            status = staged.error;
            return;
        }
        chosen(staged.path, staged.url);
        close();
    }

    title: qsTr("Choose Cover")
    modal: true
    anchors.centerIn: parent
    width: Math.min(parent.width - 48, 760)
    height: Math.min(parent.height - 48, 680)
    standardButtons: Dialog.Cancel
    onClosed: generation += 1

    FileDialog {
        id: upload

        title: qsTr("Upload Cover")
        nameFilters: [qsTr("Images (*.jpg *.jpeg *.png *.gif *.webp)")]
        acceptLabel: qsTr("Choose")
        onAccepted: picker.choose(JSON.parse(picker.books.stageCoverFile(selectedFile)))
    }

    ColumnLayout {
        anchors.fill: parent
        spacing: 8

        TextField {
            id: term

            Layout.fillWidth: true
            placeholderText: qsTr("Search Apple Books")
            onAccepted: picker.search()
        }

        Label {
            Layout.fillWidth: true
            visible: text !== ""
            text: picker.searching ? qsTr("Searching…") : picker.downloading ? qsTr("Downloading…") : picker.status
            color: Style.muted
            wrapMode: Text.Wrap
        }

        GridView {
            id: grid

            Layout.fillWidth: true
            Layout.fillHeight: true
            clip: true
            cellWidth: 140
            cellHeight: 214
            // The upload tile first, then the candidates.
            model: picker.candidates.length + 1

            ScrollBar.vertical: ScrollBar {}

            delegate: Item {
                id: tile

                required property int index
                readonly property var candidate: index > 0 ? picker.candidates[index - 1] : null

                width: grid.cellWidth
                height: grid.cellHeight

                Rectangle {
                    anchors.centerIn: parent
                    width: 124
                    height: 186
                    radius: Style.smallRadius
                    color: Style.surface
                    border.color: hover.hovered ? Style.accent : "transparent"
                    clip: true

                    Label {
                        anchors.centerIn: parent
                        width: parent.width - 16
                        visible: tile.candidate === null
                        text: qsTr("Upload Image…")
                        color: Style.foreground
                        horizontalAlignment: Text.AlignHCenter
                        wrapMode: Text.Wrap
                    }

                    Image {
                        anchors.fill: parent
                        visible: tile.candidate !== null
                        source: tile.candidate ? tile.candidate.thumbnail : ""
                        asynchronous: true
                        fillMode: Image.PreserveAspectFit
                    }

                    HoverHandler {
                        id: hover
                    }

                    ToolTip.visible: hover.hovered && tile.candidate !== null
                    ToolTip.text: tile.candidate ? tile.candidate.title + " — " + tile.candidate.author : ""
                    ToolTip.delay: 600

                    MouseArea {
                        anchors.fill: parent
                        enabled: !picker.downloading
                        onClicked: {
                            if (tile.candidate === null)
                                upload.open();
                            else
                                picker.download(tile.candidate);
                        }
                    }
                }
            }
        }
    }
}
