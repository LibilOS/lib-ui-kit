import QtQuick
import "."
// Botón circular, flotante o de control, con icono.
Pieza {
    id: b
    property string icono; property string nombre; property color tinta: plano ? Tema.texto : Tema.sobreEncendido; property real lado: 60; property bool lleno: false; property bool plano: false
    signal toque()
    width: lado; height: lado; r: lado / 2; color: plano ? "transparent" : Tema.encendido; border.width: plano ? 0 : Tema.linea; opacity: enabled ? 1 : 0.4
    Accessible.role: Accessible.Button; Accessible.name: nombre
    Sombra { visible: !b.plano && !Tema.alto && b.enabled && b.color.a > 0.9; fuerza: Tema.oscuro ? 0.5 : 0.24 }
    Rectangle { visible: !b.plano && !Tema.alto && b.color.a > 0.9; anchors.fill: parent; radius: b.r; gradient: Gradient { GradientStop { position: 0; color: b.color } GradientStop { position: 1; color: Qt.darker(b.color, b.color.hslLightness > 0.9 ? 1.06 : 1.2) } } }
    Trazo { anchors.centerIn: parent; width: b.lado * 0.44; height: width; d: b.icono; color: b.tinta; grueso: 2; relleno: b.lleno }
    Toque { onToque: b.toque() }
}
