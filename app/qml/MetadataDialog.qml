import QtQuick
import Armarium
import QtQuick.Controls.Material
import QtQuick.Layouts

// Edit Metadata for one Book. Nothing changes until Save; a problem saving
// is shown in the dialog, which stays open.
Dialog {
    id: dialog

    required property BookModel books
    property int bookId: -1
    property string problem
    // The Cover shown: the Book's own, or one chosen and staged until Save.
    property string coverUrl
    property string stagedCover

    function edit(id, form, cover) {
        bookId = id;
        problem = "";
        coverUrl = cover;
        stagedCover = "";
        title.text = form.title;
        authors.load(form.authors);
        series.text = form.series;
        seriesIndex.text = form.seriesIndex;
        publisher.text = form.publisher;
        published.text = form.published;
        language.text = form.language;
        isbn.text = form.isbn;
        description.text = form.description;
        open();
        title.forceActiveFocus();
    }

    function form() {
        return {
            title: title.text,
            authors: authors.authors(),
            series: series.text,
            seriesIndex: seriesIndex.text,
            publisher: publisher.text,
            published: published.text,
            language: language.text,
            isbn: isbn.text,
            description: description.text,
            cover: stagedCover
        };
    }

    readonly property bool indexValid: books.seriesIndexValid(seriesIndex.text)

    title: qsTr("Edit Metadata")
    modal: true
    anchors.centerIn: parent
    width: Math.min(parent.width - 48, 620)
    height: Math.min(parent.height - 48, 760)
    padding: 0

    footer: DialogButtonBox {
        Button {
            text: qsTr("Cancel")
            flat: true
            DialogButtonBox.buttonRole: DialogButtonBox.RejectRole
        }

        Button {
            text: qsTr("Save")
            highlighted: true
            enabled: title.text.trim() !== "" && dialog.indexValid
            onClicked: {
                const error = dialog.books.saveBook(dialog.bookId, JSON.stringify(dialog.form()));
                if (error === "")
                    dialog.close();
                else
                    dialog.problem = error;
            }
        }
    }

    CoverPicker {
        id: picker

        books: dialog.books
        onChosen: (path, url) => {
            dialog.stagedCover = path;
            dialog.coverUrl = url;
        }
    }

    component Heading: Label {
        Layout.topMargin: 12
        color: Style.muted
        font.pixelSize: 12
        font.weight: Font.DemiBold
    }

    ScrollView {
        id: scroll

        anchors.fill: parent
        contentWidth: availableWidth

        ColumnLayout {
            x: 24
            width: scroll.availableWidth - 48
            spacing: 8

            Item {
                Layout.preferredHeight: 4
            }

            Label {
                Layout.fillWidth: true
                visible: dialog.problem !== ""
                text: dialog.problem
                color: Style.danger
                wrapMode: Text.Wrap
            }

            RowLayout {
                Layout.fillWidth: true
                spacing: 16

                CoverImage {
                    width: 96
                    height: 144
                    source: dialog.coverUrl
                    title: title.text
                    authors: ""
                }

                Button {
                    text: qsTr("Replace Cover…")
                    onClicked: {
                        const first = authors.authors()[0];
                        picker.pick(title.text, first ? (first.sortName || first.name) : "");
                    }
                }
            }

            TextField {
                id: title

                Layout.fillWidth: true
                placeholderText: qsTr("Title")
            }

            Heading {
                text: qsTr("Authors")
            }

            AuthorsEditor {
                id: authors

                Layout.fillWidth: true
                books: dialog.books
            }

            Heading {
                text: qsTr("Series")
            }

            RowLayout {
                Layout.fillWidth: true
                spacing: 8

                SuggestField {
                    id: series

                    Layout.fillWidth: true
                    placeholderText: qsTr("Series")
                    suggest: typed => dialog.books.seriesSuggestions(typed)
                }

                TextField {
                    id: seriesIndex

                    Layout.preferredWidth: 160
                    placeholderText: qsTr("Number in Series")
                    color: dialog.indexValid ? Style.foreground : Style.danger
                }
            }

            Heading {
                text: qsTr("Publication")
            }

            TextField {
                id: publisher

                Layout.fillWidth: true
                placeholderText: qsTr("Publisher")
            }

            RowLayout {
                Layout.fillWidth: true
                spacing: 8

                TextField {
                    id: published

                    Layout.fillWidth: true
                    placeholderText: qsTr("Published")
                }

                TextField {
                    id: language

                    Layout.fillWidth: true
                    placeholderText: qsTr("Language")
                }
            }

            TextField {
                id: isbn

                Layout.fillWidth: true
                placeholderText: qsTr("ISBN")
            }

            Heading {
                text: qsTr("Description")
            }

            TextArea {
                id: description

                Layout.fillWidth: true
                Layout.minimumHeight: 120
                wrapMode: TextEdit.Wrap
            }

            Item {
                Layout.preferredHeight: 12
            }
        }
    }
}
