import QtQuick
import "."
// Disco de color con iniciales, siempre igual para el mismo nombre. Los números sin nombre llevan una silueta.
Item {
    id: a
    property string nombre: ""
    property real lado: 48
    width: lado; height: lado
    readonly property var tonos: [["#5B8CFF", "#2F6BFF"], ["#34C38F", "#0E8F67"], ["#FFA24D", "#E5701A"], ["#A07BFF", "#7445E8"], ["#FF7D97", "#D93A5E"], ["#3FC1D6", "#1287A0"]]
    readonly property var par: { let h = 7; for (const x of nombre) h = (h * 31 + x.codePointAt(0)) >>> 0; return tonos[h % tonos.length] }
    readonly property string iniciales: nombre.trim().split(/\s+/).map(x => String.fromCodePoint(x.codePointAt(0) || 32)).filter(x => x.toUpperCase() !== x.toLowerCase()).slice(0, 2).map(x => x.toUpperCase()).join("")
    Rectangle { anchors.fill: parent; radius: width / 2; border.width: Tema.linea; border.color: Tema.borde; gradient: Gradient { GradientStop { position: 0; color: a.par[0] } GradientStop { position: 1; color: a.par[1] } } }
    Text { visible: a.iniciales; anchors.centerIn: parent; text: a.iniciales; color: "#FFFFFF"; font.pixelSize: Math.max(14, Math.round(a.lado * 0.38)); font.weight: Font.DemiBold }
    Trazo { visible: !a.iniciales; anchors.centerIn: parent; width: a.lado * 0.56; height: width; d: Iconos.persona; color: "#FFFFFF" }
}
