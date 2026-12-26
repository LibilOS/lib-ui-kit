import QtQuick
import "."
// Pantalla sin contenido: dice qué hacer.
Column {
    id: v
    property string icono: ""; property string texto: ""; property string detalle: ""; property string boton: ""
    signal toque()
    width: Math.min(parent ? parent.width - 64 : 300, 360); spacing: 14
    Pieza { r: 26; width: 80; height: 80; color: Tema.campo; anchors.horizontalCenter: parent.horizontalCenter; visible: v.icono; Trazo { anchors.centerIn: parent; width: 40; height: 40; d: v.icono; color: Tema.suave } }
    Texto { width: parent.width; horizontalAlignment: Text.AlignHCenter; text: v.texto; t: 20; font.weight: Font.DemiBold }
    Texto { visible: text; width: parent.width; horizontalAlignment: Text.AlignHCenter; text: v.detalle; t: 16; color: Tema.suave }
    Boton { visible: v.boton; texto: v.boton; anchors.horizontalCenter: parent.horizontalCenter; onToque: v.toque() }
}
