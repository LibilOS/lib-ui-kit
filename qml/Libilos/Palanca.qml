import QtQuick
import "."
// El dibujo del interruptor; quien lo usa decide qué se toca.
Rectangle { id: p; property bool valor: false
    width: 50; height: 30; radius: 15; color: valor ? Tema.encendido : Tema.hueco; border.width: Tema.linea; border.color: Tema.borde
    Behavior on color { ColorAnimation { duration: Tema.corto } }
    Rectangle { width: 24; height: 24; radius: 12; y: 3; x: p.valor ? 23 : 3; color: Tema.alto ? (p.valor ? Tema.sobreEncendido : Tema.texto) : "#FFFFFF"; Behavior on x { NumberAnimation { duration: Tema.medio; easing.type: Easing.OutBack; easing.overshoot: 1.1 } } } }
