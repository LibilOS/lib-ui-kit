import QtQuick
import "."
Item { id: i; property bool valor: false; property string nombre: ""; signal toque()
    width: 60; height: 48; Accessible.role: Accessible.CheckBox; Accessible.name: nombre; Accessible.checked: valor
    Palanca { anchors.centerIn: parent; valor: i.valor }
    MouseArea { anchors.fill: parent; onClicked: i.toque() } }
