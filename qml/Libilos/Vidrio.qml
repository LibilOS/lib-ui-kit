import QtQuick
import "."
// Cristal flotante: deja ver, difuminado, lo que se desplaza detrás. Con contraste alto o ahorro es sólido.
Item {
    id: v
    property Item de
    property real r: height / 2
    property bool sombra: true
    property color fondo: Tema.hojaSolida
    readonly property bool real: l.status === Loader.Ready && !!l.item
    Sombra { visible: v.sombra && !Tema.alto; fuerza: Tema.oscuro ? 0.5 : 0.16 }
    Loader { id: l; anchors.fill: parent; active: !!v.de && !Tema.alto && Tema.a.ahorro !== true; source: "Desenfoque.qml"
        onLoaded: { item.de = Qt.binding(() => v.de); item.fondo = Qt.binding(() => v.fondo); item.r = Qt.binding(() => v.r); item.origen = Qt.binding(() => { if (!v.de) return Qt.rect(0, 0, 1, 1); v.x; v.y; v.width; v.height; v.de.width; v.de.height; const p = v.mapToItem(v.de, 0, 0); return Qt.rect(p.x, p.y, v.width, v.height) }) } }
    Rectangle { anchors.fill: parent; radius: v.r; color: Tema.hojaVidrio; opacity: Tema.alto ? 1 : v.real ? 0.72 : 0.96 }
    Rectangle { anchors.fill: parent; radius: v.r; color: "transparent"; border.width: Tema.alto ? 2 : 1; border.color: Tema.alto ? Tema.borde : Tema.oscuro ? "#24FFFFFF" : "#B3FFFFFF" }
}
