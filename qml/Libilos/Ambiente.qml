import QtQuick
import "."
// Fondo teñido con los colores de una imagen; se desvanece hacia el color de la página.
Item { id: a; property string ruta: ""
    Loader { id: l; anchors.fill: parent; active: !!a.ruta && !Tema.alto; source: "Mancha.qml"; opacity: Tema.oscuro ? 0.5 : 0.42; onLoaded: item.ruta = Qt.binding(() => a.ruta) }
    Rectangle { visible: l.active; anchors.fill: parent; gradient: Gradient { GradientStop { position: 0; color: Qt.alpha(Tema.hojaSolida, 0.15) } GradientStop { position: 1; color: Tema.hojaSolida } } } }
