import QtQuick
import "."
// Barra con mando redondo; crece un poco bajo el dedo.
Pieza {
    id: d
    property string icono
    property string nombre
    property real valor: 0
    property real propio: -1
    readonly property real v: Math.max(0, Math.min(100, propio >= 0 ? propio : valor))
    property bool desnudo: false
    signal cambio(real v)
    height: desnudo ? 40 : 58; r: 24; color: desnudo ? "transparent" : Tema.tarjeta; border.width: desnudo ? 0 : Tema.linea
    Accessible.role: Accessible.Slider; Accessible.name: nombre
    onValorChanged: if (!zona.pressed) propio = -1
    Trazo { visible: d.icono; x: 18; anchors.verticalCenter: parent.verticalCenter; width: 24; height: 24; d: d.icono; color: Tema.suave }
    Item { id: v; anchors { left: parent.left; leftMargin: d.icono ? 58 : d.desnudo ? 0 : 22; right: parent.right; rightMargin: d.desnudo ? 0 : 22; verticalCenter: parent.verticalCenter } height: 40
        property real g: zona.pressed ? 12 : 8
        readonly property real x0: 9 + (width - 18) * d.v / 100
        Behavior on g { NumberAnimation { duration: Tema.corto } }
        Rectangle { anchors.verticalCenter: parent.verticalCenter; width: parent.width; height: v.g; radius: height / 2; color: Tema.hueco }
        Rectangle { anchors.verticalCenter: parent.verticalCenter; width: v.x0; height: v.g; radius: height / 2; color: Tema.encendido }
        Rectangle { id: bo; anchors.verticalCenter: parent.verticalCenter; x: v.x0 - 9; width: 18; height: 18; radius: 9; color: "#FFFFFF"; border { width: 4; color: Tema.encendido } scale: zona.pressed ? 1.35 : 1; Behavior on scale { NumberAnimation { duration: Tema.corto } } }
        MouseArea { id: zona; anchors { fill: parent; leftMargin: -12; rightMargin: -12 } preventStealing: true
            function mover(e) { d.propio = Math.max(0, Math.min(100, (e.x - 21) / (v.width - 18) * 100)); if (!freno.running) { d.cambio(d.propio); freno.start() } }
            onPressed: e => mover(e); onPositionChanged: e => mover(e); onReleased: { d.cambio(d.propio); suelta.restart() } }
        Timer { id: freno; interval: 60 }
        Timer { id: suelta; interval: 2500; onTriggered: d.propio = -1 }
    }
}
