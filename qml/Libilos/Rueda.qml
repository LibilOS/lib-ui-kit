import QtQuick
import "."
// Rueda para elegir un valor deslizando: horas, minutos, días.
Item {
    id: r
    property int cuantos: 60
    property int valor: 0
    property var texto: i => String(i).padStart(2, "0")
    property string nombre: ""
    property real celda: Math.max(56, Tema.f(34) + 18)
    signal elegido(int v)
    implicitWidth: Math.max(84, Tema.f(34) * 2 + 16); implicitHeight: celda * 3
    Accessible.role: Accessible.SpinBox; Accessible.name: nombre + " " + texto(valor)
    Pieza { anchors.centerIn: parent; width: parent.width; height: r.celda; r: 20; color: Tema.campo }
    PathView {
        id: p; anchors.fill: parent; model: r.cuantos; pathItemCount: 5; preferredHighlightBegin: 0.5; preferredHighlightEnd: 0.5; highlightRangeMode: PathView.StrictlyEnforceRange; snapMode: PathView.SnapToItem; flickDeceleration: 700; clip: true
        path: Path { startX: p.width / 2; startY: -r.celda; PathLine { x: p.width / 2; y: r.celda * 4 } }
        delegate: Item { required property int index; readonly property bool si: PathView.isCurrentItem; width: r.width; height: r.celda; Texto { anchors.centerIn: parent; text: r.texto(index); t: 34; font.weight: parent.si ? Font.Bold : Font.Normal; color: parent.si ? Tema.texto : Tema.suave; wrapMode: Text.NoWrap } MouseArea { anchors.fill: parent; onClicked: p.currentIndex = index } }
        onCurrentIndexChanged: if (lista && r.valor !== currentIndex) { r.valor = currentIndex; r.elegido(currentIndex) }
        property bool lista: false
        Component.onCompleted: { currentIndex = r.valor; positionViewAtIndex(r.valor, PathView.SnapPosition); lista = true }
    }
    onValorChanged: if (p.lista && p.currentIndex !== valor) p.currentIndex = valor
}
