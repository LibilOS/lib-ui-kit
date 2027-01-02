import QtQuick
import "."
// Una opción entre varias: opciones [[valor, nombre]]. La marca se desliza hasta la elegida.
Column {
    id: s
    property string titulo: ""; property var opciones: []; property var valor
    readonly property int cual: opciones.findIndex(o => o[0] === valor)
    signal elegido(var v)
    width: parent ? parent.width : 0; spacing: 8
    Texto { visible: s.titulo; text: s.titulo; t: 16; font.weight: Font.DemiBold; color: Tema.suave; x: 4 }
    Pieza { id: caja; r: Math.min(24, height / 2); color: Tema.campo; width: parent.width; height: rejilla.height + 8
        readonly property bool apilado: Tema.escala > 1.3 && s.opciones.length > 2
        Rectangle { visible: s.cual >= 0; readonly property int c: caja.apilado ? 0 : s.cual; width: rejilla.width / rejilla.columns; height: 42; radius: 20; color: Tema.alto ? Tema.encendido : Tema.realce
            x: 4 + c * width; y: 4 + (caja.apilado ? s.cual * 42 : 0); Behavior on x { NumberAnimation { duration: Tema.medio; easing.type: Easing.OutCubic } } Behavior on y { NumberAnimation { duration: Tema.medio; easing.type: Easing.OutCubic } } }
        Grid { id: rejilla; x: 4; y: 4; width: parent.width - 8; columns: caja.apilado ? 1 : Math.max(1, s.opciones.length)
            Repeater { model: s.opciones; Item { id: op; required property var modelData; readonly property bool si: s.valor === modelData[0]; width: rejilla.width / rejilla.columns; height: 42; Accessible.role: Accessible.RadioButton; Accessible.name: modelData[1]
                Texto { anchors.centerIn: parent; width: Math.min(implicitWidth, parent.width - 8); text: op.modelData[1]; t: 16; font.weight: op.si ? Font.DemiBold : Font.Medium; color: op.si ? (Tema.alto ? Tema.sobreEncendido : Tema.texto) : Tema.suave; wrapMode: Text.NoWrap; fontSizeMode: Text.HorizontalFit; minimumPixelSize: 14 }
                MouseArea { anchors { fill: parent; topMargin: -4; bottomMargin: -4 } onClicked: s.elegido(op.modelData[0]) } } } } }
}
