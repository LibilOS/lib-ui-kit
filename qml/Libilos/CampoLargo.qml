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
    function enfocar() { if (e.activeFocus) { if (typeof sistema !== "undefined") sistema.mostrarTeclado() } else e.forceActiveFocus() }
    r: 22; color: Tema.tarjeta; implicitHeight: Math.max(minimo, e.implicitHeight + 32); height: implicitHeight
    border.width: e.activeFocus ? 1.5 : Tema.linea; border.color: e.activeFocus ? Tema.encendido : Tema.borde
    TextEdit { id: e; x: 20; y: 16; width: parent.width - 40; font.pixelSize: Tema.f(17); color: Tema.texto; wrapMode: TextEdit.Wrap; textFormat: TextEdit.PlainText; selectByMouse: true; selectionColor: Tema.encendido; selectedTextColor: Tema.sobreEncendido; Accessible.name: c.pista
        onTextChanged: if (activeFocus) c.editado()
        Texto { visible: !e.text && !e.preeditText; text: c.pista; t: 17; color: Tema.suave }
        TapHandler { property bool ya: false; onPressedChanged: if (pressed) ya = e.activeFocus; onTapped: if (ya && typeof sistema !== "undefined") sistema.mostrarTeclado() } }
    MouseArea { anchors.fill: parent; z: -1; onClicked: c.enfocar() }
}
