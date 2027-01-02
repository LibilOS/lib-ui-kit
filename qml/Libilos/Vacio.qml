import QtQuick
import "."
// Pantalla sin contenido: dice qué hacer.
Column {
    id: v
    property string icono: ""; property string texto: ""; property string detalle: ""; property string boton: ""
    signal toque()
    width: Math.min(parent ? parent.width - 64 : 300, 340); spacing: 10
    Pieza { r: 48; width: 96; height: 96; color: Tema.acentoSuave; border.width: 0; anchors.horizontalCenter: parent.horizontalCenter; visible: v.icono; Trazo { anchors.centerIn: parent; width: 44; height: 44; d: v.icono; color: Tema.acentoTexto; grueso: 1.6 } }
    Item { width: 1; height: 4; visible: v.icono }
    Texto { width: parent.width; horizontalAlignment: Text.AlignHCenter; text: v.texto; t: 20; font.weight: Font.DemiBold }
    Texto { visible: text; width: parent.width; horizontalAlignment: Text.AlignHCenter; text: v.detalle; t: 16; color: Tema.suave }
    Item { width: 1; height: 6; visible: v.boton }
    Boton { visible: v.boton; texto: v.boton; anchors.horizontalCenter: parent.horizontalCenter; onToque: v.toque() }
    // Espera un momento antes de aparecer: al abrir, los datos llegan enseguida y no debe asomar «vacío».
    opacity: 0; onVisibleChanged: if (visible) sale.restart(); else { sale.stop(); opacity = 0 }
    Component.onCompleted: if (visible) sale.restart()
    SequentialAnimation { id: sale; PauseAnimation { duration: 350 } NumberAnimation { target: v; property: "opacity"; to: 1; duration: Tema.medio } }
}
