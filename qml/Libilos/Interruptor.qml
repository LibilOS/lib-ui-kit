import QtQuick
import "."
Item { id: i; property bool valor: false; property string nombre: ""; signal toque()
    width: 60; height: 48; Accessible.role: Accessible.CheckBox; Accessible.name: nombre; Accessible.checked: valor
    Pieza { anchors.centerIn: parent; width: 54; height: 32; r: 14; color: i.valor ? Tema.encendido : Tema.campo; border.width: 2; border.color: i.valor ? Tema.encendido : Tema.suave
        Pieza { r: 9; border.width: 0; width: 20; height: 20; y: 6; x: i.valor ? 28 : 6; color: i.valor ? Tema.sobreEncendido : Tema.suave; Behavior on x { NumberAnimation { duration: Tema.corto } } } }
    Toque { onToque: i.toque() } }
