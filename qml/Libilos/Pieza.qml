import QtQuick
import "."
// Forma de LibilOS: tres esquinas redondas y la inferior izquierda casi recta.
Rectangle {
    property real r: 26
    readonly property real rr: Math.max(0, r)
    topLeftRadius: rr; topRightRadius: rr; bottomRightRadius: rr; bottomLeftRadius: Math.round(rr * 0.33)
    color: Tema.tarjeta
    border.width: Tema.linea; border.color: Tema.borde
}
