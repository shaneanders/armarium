import QtQuick
import Armarium
import QtQuick.Controls.Material
import QtQuick.Layouts

// A Book's authors, each a name and how it sorts. The sort name follows the
// name as it is typed until the user changes the sort name itself.
ColumnLayout {
    id: editor

    required property BookModel books
    // Shown when there are no authors, e.g. "Mixed" for Books that differ.
    property string placeholder: qsTr("No Authors")

    signal edited

    function load(authors) {
        rows.clear();
        for (const author of authors) {
            const derived = books.authorSortName(author.name);
            rows.append({
                name: author.name,
                sortName: author.sortName,
                customised: author.sortName !== derived
            });
        }
    }

    function authors() {
        const list = [];
        for (let i = 0; i < rows.count; i++) {
            const row = rows.get(i);
            list.push({
                name: row.name,
                sortName: row.sortName
            });
        }
        return list;
    }

    spacing: 8

    ListModel {
        id: rows
    }

    Label {
        visible: rows.count === 0
        text: editor.placeholder
        color: Style.muted
    }

    Repeater {
        model: rows

        delegate: RowLayout {
            id: row

            required property int index
            required property string name
            required property string sortName
            required property bool customised

            Layout.fillWidth: true
            spacing: 8

            TextField {
                Layout.fillWidth: true
                placeholderText: qsTr("Name")
                text: row.name
                onTextEdited: {
                    rows.setProperty(row.index, "name", text);
                    if (!row.customised)
                        rows.setProperty(row.index, "sortName", editor.books.authorSortName(text));
                    editor.edited();
                }
            }

            TextField {
                Layout.fillWidth: true
                placeholderText: qsTr("Sort As")
                text: row.sortName
                onTextEdited: {
                    rows.setProperty(row.index, "sortName", text);
                    rows.setProperty(row.index, "customised", true);
                    editor.edited();
                }
            }

            ToolButton {
                text: "✕"
                onClicked: {
                    rows.remove(row.index);
                    editor.edited();
                }
                ToolTip.visible: hovered
                ToolTip.text: qsTr("Remove Author")
            }
        }
    }

    Button {
        text: qsTr("Add Author")
        flat: true
        onClicked: {
            rows.append({
                name: "",
                sortName: "",
                customised: false
            });
            editor.edited();
        }
    }
}
