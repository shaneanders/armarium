import QtQuick
import Armarium
import QtQuick.Controls.Material
import QtQuick.Layouts

// Edit Metadata for several Books at once: their Authors, Series, Publisher
// and Language. A field they all share shows its value; one they differ in
// says "Mixed". Typing sets a field for every Book; only its clear button
// clears it, so emptying the text by hand leaves the Books alone.
Dialog {
    id: dialog

    required property BookModel books
    property var ids: []
    property var initial: ({})
    property string problem
    property bool saving: false

    function edit(ids, form) {
        dialog.ids = ids;
        initial = form;
        problem = "";
        saving = false;
        authors.load(form.authors);
        series.load(form.series);
        publisher.load(form.publisher);
        language.load(form.language);
        open();
    }

    function form() {
        return {
            authors: authors.authors(),
            series: series.state(),
            publisher: publisher.state(),
            language: language.state()
        };
    }

    title: qsTr("Edit %n Books", "", ids.length)
    modal: true
    closePolicy: saving ? Popup.NoAutoClose : Popup.CloseOnEscape
    anchors.centerIn: parent
    width: Math.min(parent.width - 48, 620)
    height: Math.min(parent.height - 48, 620)
    padding: 0

    Connections {
        target: dialog.books

        function onBulkSaved(error) {
            if (!dialog.opened)
                return;
            dialog.saving = false;
            if (error === "")
                dialog.close();
            else
                dialog.problem = error;
        }
    }

    footer: DialogButtonBox {
        enabled: !dialog.saving

        Button {
            text: qsTr("Cancel")
            flat: true
            DialogButtonBox.buttonRole: DialogButtonBox.RejectRole
        }

        Button {
            text: dialog.saving ? qsTr("Saving…") : qsTr("Save")
            highlighted: true
            onClicked: {
                const error = dialog.books.saveBooks(JSON.stringify({
                    ids: dialog.ids,
                    initial: dialog.initial,
                    form: dialog.form()
                }));
                if (error === "") {
                    dialog.problem = "";
                    dialog.saving = true;
                } else {
                    dialog.problem = error;
                }
            }
        }
    }

    // One optional text field shared by the Books.
    component SharedField: RowLayout {
        id: shared

        property alias placeholderText: input.placeholderText
        property alias suggest: input.suggest
        property bool mixed: false
        property string original
        property bool cleared: false

        function load(field) {
            mixed = field.mixed;
            original = field.value;
            input.text = field.value;
            cleared = false;
        }

        function state() {
            return {
                value: input.text,
                cleared: cleared
            };
        }

        Layout.fillWidth: true
        spacing: 8
        enabled: !dialog.saving

        SuggestField {
            id: input

            Layout.fillWidth: true
            onTextEdited: {
                if (text.trim() !== "")
                    shared.cleared = false;
            }
        }

        Label {
            visible: input.text.trim() === "" && text !== ""
            color: Style.muted
            text: shared.cleared ? qsTr("Cleared") : shared.mixed ? qsTr("Mixed") : shared.original !== "" ? qsTr("Unchanged") : ""
        }

        ToolButton {
            text: "✕"
            enabled: !(input.text.trim() === "" && (shared.cleared || (!shared.mixed && shared.original === "")))
            onClicked: {
                input.text = "";
                shared.cleared = true;
            }
            ToolTip.visible: hovered
            ToolTip.text: qsTr("Clear %1").arg(input.placeholderText)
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

            Heading {
                text: qsTr("Authors")
            }

            AuthorsEditor {
                id: authors

                Layout.fillWidth: true
                books: dialog.books
                enabled: !dialog.saving
                placeholder: dialog.initial.authorsMixed ? qsTr("Mixed") : qsTr("No Authors")
            }

            Heading {
                text: qsTr("Series")
            }

            SharedField {
                id: series

                placeholderText: qsTr("Series")
                suggest: typed => dialog.books.seriesSuggestions(typed)
            }

            Heading {
                text: qsTr("Publication")
            }

            SharedField {
                id: publisher

                placeholderText: qsTr("Publisher")
            }

            SharedField {
                id: language

                placeholderText: qsTr("Language")
            }

            Item {
                Layout.preferredHeight: 12
            }
        }
    }
}
