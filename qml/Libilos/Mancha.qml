import QtQuick
import QtQuick.Effects
// Una imagen convertida en color difuso. Aparte, porque el módulo de efectos puede faltar.
Item { id: m; property string ruta: ""
    Image { id: i; visible: false; width: 96; height: 96; asynchronous: true; fillMode: Image.PreserveAspectCrop; sourceSize: Qt.size(96, 96); source: m.ruta ? "file://" + encodeURI(m.ruta).replace(/#/g, "%23").replace(/\?/g, "%3F") : "" }
    MultiEffect { visible: i.status === Image.Ready; width: 96; height: 96; transform: Scale { xScale: m.width / 96; yScale: m.height / 96 } source: i; autoPaddingEnabled: false; blurEnabled: true; blur: 1; blurMax: 48; saturation: 0.3 } }
