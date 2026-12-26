import QtQuick
import QtQuick.Window
import "."
// Imagen de un archivo, recortada para llenar su sitio. Con marca se vuelve a leer cuando el archivo cambia.
Item {
    id: f
    property string ruta: ""; property real r: 16; property string trazo: Iconos.imagen; property string marca: ""; property color fondo: Tema.campo
    readonly property bool lista: i.status === Image.Ready
    readonly property real k: Math.min(2, Math.max(1, Screen.devicePixelRatio))
    Pieza { anchors.fill: parent; r: f.r; color: f.fondo; border.width: 0; visible: !f.lista; Trazo { anchors.centerIn: parent; width: Math.min(96, parent.width * 0.45); height: width; d: f.trazo; color: Tema.suave } }
    Image { id: i; anchors.fill: parent; asynchronous: true; source: f.ruta && f.width >= 1 && f.height >= 1 ? "image://foto/" + encodeURIComponent([f.ruta, Math.round(f.width * f.k), Math.round(f.height * f.k), Math.round(f.r * f.k), f.marca].join("|")) : "" }
}
