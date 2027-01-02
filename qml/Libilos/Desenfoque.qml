import QtQuick
import QtQuick.Effects
// Lo que pasa detrás, difuminado y con forma. Aparte, porque el módulo de efectos puede faltar.
Item {
    id: d
    property Item de
    property real r: 28
    property var origen
    property color fondo
    // Sin este fondo, lo que no está pintado dejaría ver la página nítida.
    Rectangle { anchors { fill: parent; margins: 0.5 } radius: d.r; color: d.fondo }
    ShaderEffectSource { id: f; opacity: 0; width: d.width; height: d.height; sourceItem: d.de; sourceRect: d.origen; textureSize: Qt.size(Math.max(1, d.width), Math.max(1, d.height)) }
    Item { id: m; visible: false; width: d.width; height: d.height; layer.enabled: true; Rectangle { anchors.fill: parent; radius: d.r } }
    MultiEffect { anchors.fill: parent; source: f; autoPaddingEnabled: false; blurEnabled: true; blur: 1; blurMax: 40; saturation: 0.35; maskEnabled: true; maskSource: m; maskThresholdMin: 0.5; maskSpreadAtMin: 1 }
}
