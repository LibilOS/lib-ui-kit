import QtQuick
import "."
// Zona táctil con respuesta visible: las piezas ceden un poco y los renglones se encienden.
MouseArea {
    id: zona
    property Item efecto: parent
    readonly property bool pieza: !!efecto && efecto.rr !== undefined
    readonly property bool hunde: pressed && enabled
    signal toque()
    anchors.fill: parent
    onClicked: toque()
    Rectangle { visible: !zona.pieza && opacity > 0; anchors.fill: parent; radius: Math.min(width, height, 44) / 2; color: Tema.texto; opacity: zona.hunde ? 0.08 : 0; Behavior on opacity { NumberAnimation { duration: Tema.corto } } }
    states: State { name: "hunde"; when: zona.hunde && zona.pieza; PropertyChanges { target: zona.efecto; scale: 1 - Math.min(0.06, 7 / Math.max(1, zona.efecto.width)); opacity: 0.86 } }
    transitions: Transition { NumberAnimation { properties: "scale,opacity"; duration: Tema.corto; easing.type: Easing.OutCubic } }
}
