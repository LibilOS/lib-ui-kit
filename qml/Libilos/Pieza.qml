import QtQuick
import "."
// Superficie de LibilOS, con las cuatro esquinas iguales.
Rectangle {
    property real r: 24
    readonly property real rr: Math.max(0, r)
    radius: rr
    color: Tema.tarjeta
    border.width: Tema.linea; border.color: Tema.borde
}
