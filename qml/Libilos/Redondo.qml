import QtQuick
import "."
// Botón flotante o de control, con icono.
Pieza {
    id: b
    property string icono; property string nombre; property color tinta: plano ? Tema.texto : Tema.sobreEncendido; property real lado: 64; property bool lleno: false; property bool plano: false
    signal toque()
    width: lado; height: lado; r: lado * 0.38; color: plano ? "transparent" : Tema.encendido; border.width: plano ? 0 : Tema.linea; opacity: enabled ? 1 : 0.4
    Accessible.role: Accessible.Button; Accessible.name: nombre
    Trazo { anchors.centerIn: parent; width: b.lado * 0.44; height: width; d: b.icono; color: b.tinta; grueso: 2; relleno: b.lleno }
    Toque { onToque: b.toque() }
}
