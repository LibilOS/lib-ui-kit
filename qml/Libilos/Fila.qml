import QtQuick
import "."
Item {
    id: f
    property string titulo; property string detalle: ""; property string icono: ""; property string fin: ""
    property bool interruptor: false; property bool valor: false; property bool flecha: false; property bool elegida: false
    signal toque()
    signal larga()
    width: parent ? parent.width : 0; height: Math.max(62, c.height + 22)
    Accessible.role: Accessible.Button; Accessible.name: titulo + (detalle ? ", " + detalle : "")
    Trazo { id: i; visible: f.icono; x: 18; anchors.verticalCenter: parent.verticalCenter; width: 26; height: 26; d: f.icono }
    Column { id: c; anchors { left: parent.left; leftMargin: f.icono ? 60 : 20; right: der.left; rightMargin: 8; verticalCenter: parent.verticalCenter }
        Texto { width: parent.width; text: f.titulo; t: 17; font.weight: f.elegida ? Font.DemiBold : Font.Medium; color: f.elegida ? Tema.acentoTexto : Tema.texto } Texto { visible: text; width: parent.width; text: f.detalle; t: 15; color: Tema.suave } }
    Item { id: der; anchors { right: parent.right; rightMargin: 16; verticalCenter: parent.verticalCenter } height: 32; width: f.interruptor ? 50 : f.elegida ? 24 : (f.fin ? ft.width : 0) + (f.flecha ? 24 : 0)
        Texto { id: ft; visible: f.fin; width: Math.min(implicitWidth, f.width * 0.55); maximumLineCount: 1; elide: Text.ElideRight; anchors.verticalCenter: parent.verticalCenter; text: f.fin; t: 16; color: Tema.suave; wrapMode: Text.NoWrap }
        Trazo { visible: f.flecha; anchors { right: parent.right; verticalCenter: parent.verticalCenter } width: 20; height: 20; d: "M9 5l7 7-7 7"; grueso: 2.2; color: Tema.suave }
        Trazo { visible: f.elegida; anchors.centerIn: parent; d: Iconos.listo; grueso: 2.4; color: Tema.acentoTexto }
        Palanca { visible: f.interruptor; anchors.centerIn: parent; valor: f.valor } }
    Toque { onToque: f.toque(); onPressAndHold: f.larga() }
}
