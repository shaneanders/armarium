import QtQuick
import Armarium
import QtQuick.Controls.Material

// A text field that offers values the Library already uses as you type,
// so new entries stay consistent with existing ones. `suggest(text)` returns
// the matches as a JSON array.
TextField {
    id: field

    property var suggest: null
    property var matches: []

    function refresh() {
        matches = suggest && activeFocus ? JSON.parse(suggest(text)) : [];
        if (matches.length > 0)
            popup.open();
        else
            popup.close();
    }

    onTextEdited: refresh()
    onActiveFocusChanged: {
        if (!activeFocus)
            popup.close();
    }
    Keys.onDownPressed: {
        if (popup.opened)
            list.forceActiveFocus();
    }

    Popup {
        id: popup

        y: field.height
        width: field.width
        padding: 4
        height: Math.min(list.contentHeight + 8, 240)

        background: Rectangle {
            color: Style.surface
            radius: Style.smallRadius
            border.color: Style.separator
        }

        ListView {
            id: list

            anchors.fill: parent
            clip: true
            model: field.matches
            keyNavigationEnabled: true
            Keys.onReturnPressed: pick(currentIndex)
            Keys.onEscapePressed: field.forceActiveFocus()

            function pick(index) {
                field.text = field.matches[index];
                popup.close();
                field.forceActiveFocus();
            }

            delegate: ItemDelegate {
                required property int index
                required property string modelData

                width: ListView.view.width
                text: modelData
                highlighted: ListView.isCurrentItem
                onClicked: list.pick(index)
            }
        }
    }
}
