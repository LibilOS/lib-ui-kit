import QtQuick
import "."
// Texto de varias líneas que crece con lo escrito.
Pieza {
    id: c
    property alias valor: e.text
    property string pista: ""
    property real minimo: 120
    property alias entrada: e
    signal editado()
    r: 22; color: Tema.campo; implicitHeight: Math.max(minimo, e.implicitHeight + 32); height: implicitHeight
    border.width: e.activeFocus ? 2 : Tema.linea; border.color: e.activeFocus ? Tema.encendido : Tema.borde
    TextEdit { id: e; x: 18; y: 16; width: parent.width - 36; font.pixelSize: Tema.f(18); color: Tema.texto; wrapMode: TextEdit.Wrap; textFormat: TextEdit.PlainText; selectByMouse: true; selectionColor: Tema.encendido; selectedTextColor: Tema.sobreEncendido; Accessible.name: c.pista
        onTextChanged: if (activeFocus) c.editado()
        Texto { visible: !e.text && !e.preeditText; text: c.pista; t: 18; color: Tema.suave } }
    MouseArea { anchors.fill: parent; z: -1; onClicked: e.forceActiveFocus() }
}
