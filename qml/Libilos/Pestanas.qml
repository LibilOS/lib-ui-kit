import QtQuick
import "."
// Cápsula flotante de secciones: opciones [{ n, i }]. Con «de», deja ver difuminado lo que pasa detrás.
Item {
    id: p
    property var opciones: []
    property int actual: 0
    property Item de: null
    readonly property real alto: Math.max(64, 42 + Tema.f(14) * 1.25)
    signal elegida(int i)
    width: parent ? parent.width : 0; height: alto + 24
    Item { id: c; anchors.horizontalCenter: parent.horizontalCenter; y: 6; width: Math.min(p.width - 32, 104 * p.opciones.length + 12); height: p.alto
        Vidrio { anchors.fill: parent; de: p.de }
        MouseArea { anchors.fill: parent }
        Rectangle { readonly property real w: (c.width - 12) / Math.max(1, p.opciones.length); x: 6 + p.actual * w; y: 6; width: w; height: c.height - 12; radius: height / 2; color: Tema.alto ? Tema.encendido : Tema.acentoSuave; Behavior on x { NumberAnimation { duration: Tema.medio + 60; easing.type: Easing.OutBack; easing.overshoot: 0.8 } } }
        Row { x: 6; anchors { top: parent.top; bottom: parent.bottom }
            Repeater { model: p.opciones; Item { id: o; required property var modelData; required property int index; readonly property bool si: index === p.actual; readonly property color tinta: si ? (Tema.alto ? Tema.sobreEncendido : Tema.acentoTexto) : Tema.suave; width: (c.width - 12) / p.opciones.length; height: c.height; Accessible.role: Accessible.PageTab; Accessible.name: modelData.n
                Trazo { anchors.horizontalCenter: parent.horizontalCenter; y: 11; d: o.modelData.i; color: o.tinta; grueso: o.si ? 2.1 : 1.8 }
                Texto { y: 37; x: 3; width: parent.width - 6; horizontalAlignment: Text.AlignHCenter; text: o.modelData.n; t: 14; color: o.tinta; font.weight: o.si ? Font.DemiBold : Font.Medium; fontSizeMode: Text.HorizontalFit; minimumPixelSize: 13; wrapMode: Text.NoWrap }
                MouseArea { anchors.fill: parent; onClicked: { p.actual = o.index; p.elegida(o.index) } } } } } }
}
