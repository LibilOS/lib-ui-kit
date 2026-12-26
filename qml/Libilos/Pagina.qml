import QtQuick
import "."
// Página con título, Atrás, acciones y contenido. Con «libre», el contenido ocupa todo y se desplaza solo.
Rectangle {
    id: h
    property string titulo: ""
    property bool conAtras: raiz ? raiz.profundidad > 1 : false
    property var raiz: Window.window
    // Acciones de la derecha: [{ i: trazo, n: nombre, f: función }]
    property var acciones: []
    property bool libre: false
    property bool cabecera: true
    property real hueco: 14
    property real margen: Math.max(16, (width - 680) / 2)
    default property alias contenido: col.data
    property alias cuerpo: cuerpo.data
    property alias pie: pieL.data
    readonly property real altoPie: pieL.height
    property alias flick: fl
    property var alSalir: null
    property var alVolver: null
    color: Tema.hojaSolida
    MouseArea { anchors.fill: parent; onClicked: h.forceActiveFocus() }
    Item { id: cab; visible: h.cabecera; width: parent.width; height: visible ? Math.max(68, tt.height + 24) : 0
        Item { id: at; property string nombre: "Atrás"; visible: h.conAtras; x: 8; width: 48; height: 48; anchors.verticalCenter: parent.verticalCenter; Accessible.role: Accessible.Button; Accessible.name: "Atrás"
            Trazo { anchors.centerIn: parent; width: 28; height: 28; d: "M14.5 5.5L8 12l6.5 6.5"; grueso: 2.2 } Toque { onToque: h.raiz.atras() } }
        Texto { id: tt; x: h.conAtras ? 60 : 24; width: parent.width - x - acc.width - 12; anchors.verticalCenter: parent.verticalCenter; text: h.titulo; t: 26; font.weight: Font.Bold; maximumLineCount: 2; elide: Text.ElideRight }
        Row { id: acc; anchors { right: parent.right; rightMargin: 8; verticalCenter: parent.verticalCenter }
            Repeater { model: h.acciones; Item { required property var modelData; property string nombre: modelData.n; width: 48; height: 48; Accessible.role: Accessible.Button; Accessible.name: nombre
                Trazo { anchors.centerIn: parent; width: 26; height: 26; d: modelData.i; grueso: modelData.i === Iconos.menu ? 3.4 : 2; relleno: !!modelData.lleno } Toque { onToque: modelData.f() } } } } }
    Flickable { id: fl; visible: !h.libre; anchors { top: cab.bottom; bottom: pieL.top; left: parent.left; right: parent.right } clip: true; contentHeight: col.height + 24; boundsBehavior: Flickable.StopAtBounds
        Column { id: col; x: h.margen; y: 4; width: parent.width - 2 * h.margen; spacing: h.hueco } }
    Item { id: cuerpo; visible: h.libre; anchors { top: cab.bottom; bottom: pieL.top; left: parent.left; right: parent.right } clip: true }
    Item { id: pieL; anchors { left: parent.left; right: parent.right; bottom: parent.bottom } height: childrenRect.height }
}
