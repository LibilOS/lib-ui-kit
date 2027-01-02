import QtQuick
import "."
// Página con título, Atrás, acciones y contenido. Con «libre», el contenido ocupa todo y se desplaza solo.
// El título grande se encoge al bajar y el contenido pasa por detrás de la cabecera y del pie.
Rectangle {
    id: h
    property string titulo: ""
    property bool conAtras: raiz ? raiz.profundidad > 1 : false
    property var raiz: Window.window
    // Acciones de la derecha: [{ i: trazo, n: nombre, f: función }]
    property var acciones: []
    property bool libre: false
    // En una página libre, deja pasar el contenido por detrás del pie; la lista suma «altoPie» a su margen.
    property bool bajoPie: false
    property bool cabecera: true
    property real hueco: 14
    property real margen: Math.max(16, (width - 680) / 2)
    default property alias contenido: col.data
    property alias cuerpo: cuerpo.data
    property alias pie: pieL.data
    // Lo que va detrás de todo, como un fondo teñido.
    property alias ambiente: detrasL.data
    readonly property real altoPie: pieL.height
    // Alto de algo propio que flota abajo, para que los avisos no lo tapen.
    property real reserva: 0
    readonly property Item detras: libre ? cuerpo : fl
    property alias flick: fl
    property var alSalir: null
    property var alVolver: null
    readonly property bool grande: !conAtras
    readonly property real altoCab: cabecera ? Math.max(grande ? 78 : 62, tt.height + 22) : 0
    // De 0, arriba del todo, a 1, con el título pequeño.
    readonly property real encoge: libre || !cabecera ? 0 : Math.max(0, Math.min(1, fl.contentY / 56))
    color: Tema.hojaSolida
    Item { id: detrasL; anchors.fill: parent }
    MouseArea { anchors.fill: parent; onClicked: h.forceActiveFocus() }
    Flickable { id: fl; visible: !h.libre; anchors.fill: parent; clip: true; contentHeight: col.y + col.height + 24 + pieL.height; boundsBehavior: Flickable.DragAndOvershootBounds
        Column { id: col; x: h.margen; y: h.altoCab + 4; width: parent.width - 2 * h.margen; spacing: h.hueco } }
    Item { id: cuerpo; visible: h.libre; anchors { top: parent.top; topMargin: h.altoCab; bottom: h.bajoPie ? parent.bottom : pieL.top; left: parent.left; right: parent.right } clip: true }
    Item { id: cab; visible: h.cabecera; width: parent.width; height: h.grande && !h.libre ? h.altoCab - h.encoge * Math.min(24, h.altoCab - 60) : h.altoCab
        Rectangle { width: parent.width; height: parent.height + 18; opacity: h.libre ? 0 : Math.min(1, Math.max(0, fl.contentY) / 24)
            gradient: Gradient { GradientStop { position: 0; color: h.color } GradientStop { position: 0.72; color: Qt.alpha(h.color, 0.94) } GradientStop { position: 1; color: Qt.alpha(h.color, 0) } } }
        Item { id: at; property string nombre: "Atrás"; visible: h.conAtras; x: 10; width: 48; height: 48; anchors.verticalCenter: parent.verticalCenter; Accessible.role: Accessible.Button; Accessible.name: "Atrás"
            Pieza { id: atp; anchors.centerIn: parent; width: 42; height: 42; r: 21; Trazo { anchors.centerIn: parent; anchors.horizontalCenterOffset: -1; width: 24; height: 24; d: "M14.5 5.5L8 12l6.5 6.5"; grueso: 2.2 } } Toque { efecto: atp; onToque: h.raiz.atras() } }
        Texto { id: tt; x: h.conAtras ? 66 : h.margen + 4; width: parent.width - x - acc.width - 20; anchors.verticalCenter: parent.verticalCenter; text: h.titulo; t: h.grande ? 32 : 21; font.weight: h.grande ? Font.Bold : Font.DemiBold; maximumLineCount: 2; elide: Text.ElideRight; scale: 1 - 0.34 * h.encoge; transformOrigin: Item.Left }
        Row { id: acc; spacing: 2; anchors { right: parent.right; rightMargin: 10; verticalCenter: parent.verticalCenter }
            Repeater { model: h.acciones; Item { required property var modelData; property string nombre: modelData.n; width: 48; height: 48; Accessible.role: Accessible.Button; Accessible.name: nombre
                Pieza { id: pa; anchors.centerIn: parent; width: 42; height: 42; r: 21; Rectangle { visible: !!modelData.lleno; anchors.fill: parent; radius: 21; color: Tema.acentoSuave } Trazo { anchors.centerIn: parent; width: 23; height: 23; d: modelData.i; grueso: modelData.i === Iconos.menu ? 3.2 : 1.9; relleno: !!modelData.lleno && modelData.i === Iconos.estrella; color: modelData.lleno ? Tema.acentoTexto : Tema.texto } } Toque { efecto: pa; onToque: modelData.f() } } } } }
    Rectangle { visible: pieL.height > 0 && (!h.libre || h.bajoPie); anchors { left: parent.left; right: parent.right; bottom: parent.bottom } height: pieL.height + 16
        // Lo que baja se desvanece antes de llegar al pie.
        gradient: Gradient { GradientStop { position: 0; color: Qt.alpha(h.color, 0) } GradientStop { position: 0.6; color: Qt.alpha(h.color, 0.8) } GradientStop { position: 1; color: h.color } } }
    Item { id: pieL; anchors { left: parent.left; right: parent.right; bottom: parent.bottom } height: childrenRect.height }
}
