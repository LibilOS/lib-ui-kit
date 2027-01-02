import QtQuick
import "."
// Opción en una fila que se desplaza de lado: filtros, carpetas.
Pieza { id: f; property string texto: ""; property string icono: ""; property bool elegida: false; signal toque()
    readonly property color tinta: elegida ? (Tema.alto ? Tema.sobreEncendido : Tema.acentoTexto) : Tema.texto
    r: height / 2; height: Math.max(40, t.implicitHeight + 16); width: fi.width + 34; color: elegida ? (Tema.alto ? Tema.encendido : Tema.acentoSuave) : Tema.tarjeta
    Accessible.role: Accessible.RadioButton; Accessible.name: texto; Accessible.checked: elegida
    Row { id: fi; anchors.centerIn: parent; spacing: 6; Trazo { visible: f.icono; width: 20; height: 20; d: f.icono; color: f.tinta; anchors.verticalCenter: parent.verticalCenter } Texto { id: t; text: f.texto; t: 15; font.weight: f.elegida ? Font.DemiBold : Font.Medium; color: f.tinta; wrapMode: Text.NoWrap } }
    Toque { onToque: f.toque() } }
