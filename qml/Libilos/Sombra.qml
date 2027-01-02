import QtQuick
// Sombra suave bajo una cápsula o un disco del tamaño de su dueño.
Item {
    id: s
    property real fuerza: 0.22
    readonly property real k: height / 80
    anchors.fill: parent; z: -1; opacity: fuerza
    BorderImage { source: "sombra.png"; width: s.width / s.k + 48; height: 128; border { left: 63; right: 63; top: 63; bottom: 63 } transform: [Translate { x: -24; y: -18 }, Scale { xScale: s.k; yScale: s.k }] }
}
