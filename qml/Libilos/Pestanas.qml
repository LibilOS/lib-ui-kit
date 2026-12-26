import QtQuick
import "."
// Barra inferior de secciones: opciones [{ n, i }].
Pieza {
    id: p
    property var opciones: []
    property int actual: 0
    signal elegida(int i)
    r: 0; color: Tema.tarjeta; width: parent ? parent.width : 0; height: Math.max(72, 50 + Tema.f(14))
    Row { anchors.fill: parent
        Repeater { model: p.opciones; Item { required property var modelData; required property int index; readonly property bool si: index === p.actual; width: p.width / p.opciones.length; height: p.height; Accessible.role: Accessible.PageTab; Accessible.name: modelData.n
            Pieza { anchors.horizontalCenter: parent.horizontalCenter; y: 8; r: 15; border.width: 0; width: 58; height: 32; color: parent.si ? Tema.encendido : "transparent"; Trazo { anchors.centerIn: parent; d: modelData.i; color: parent.parent.si ? Tema.sobreEncendido : Tema.texto } }
            Texto { y: 44; width: parent.width; horizontalAlignment: Text.AlignHCenter; text: modelData.n; t: 14; font.weight: parent.si ? Font.Bold : Font.Medium; fontSizeMode: Text.HorizontalFit; minimumPixelSize: 13; wrapMode: Text.NoWrap }
            Toque { onToque: { p.actual = index; p.elegida(index) } } } } }
}
