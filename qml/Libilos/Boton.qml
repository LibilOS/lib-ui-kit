import QtQuick
import "."
Pieza {
    id: b
    property string texto: ""
    property string icono: ""
    property color tinta: Tema.sobreEncendido
    signal toque()
    r: Math.min(28, height / 2); color: Tema.encendido
    implicitHeight: Math.max(52, e.implicitHeight + 20); implicitWidth: e.implicitWidth + 48 + (icono ? 32 : 0)
    opacity: enabled ? 1 : 0.45
    Accessible.role: Accessible.Button; Accessible.name: texto
    Row {
        anchors.centerIn: parent; spacing: 8
        Trazo { visible: b.icono; d: b.icono; color: b.tinta; width: 22; height: 22; grueso: 2; anchors.verticalCenter: parent.verticalCenter }
        Texto { id: e; visible: b.texto; text: b.texto; t: 17; font.weight: Font.DemiBold; color: b.tinta; wrapMode: Text.NoWrap }
    }
    Toque { onToque: b.toque() }
}
