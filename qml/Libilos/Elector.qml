import QtQuick
import "."
// Una opción entre varias: opciones [[valor, nombre]].
Column {
    id: s
    property string titulo: ""; property var opciones: []; property var valor
    signal elegido(var v)
    width: parent ? parent.width : 0; spacing: 8
    Texto { visible: s.titulo; text: s.titulo; font.weight: Font.DemiBold }
    Pieza { id: caja; r: 22; color: Tema.campo; width: parent.width; height: rejilla.height + 8
        readonly property bool apilado: Tema.escala > 1.3 && s.opciones.length > 2
        Grid { id: rejilla; x: 4; y: 4; width: parent.width - 8; columns: caja.apilado ? 1 : s.opciones.length
            Repeater { model: s.opciones; Pieza { required property var modelData; readonly property bool si: s.valor === modelData[0]; border.width: 0; r: 18; width: rejilla.width / rejilla.columns; height: 48; color: si ? Tema.encendido : "transparent"; Accessible.role: Accessible.RadioButton; Accessible.name: modelData[1]
                Texto { anchors.centerIn: parent; text: modelData[1]; t: 16; font.weight: Font.DemiBold; color: parent.si ? Tema.sobreEncendido : Tema.texto; wrapMode: Text.NoWrap }
                Toque { onToque: s.elegido(modelData[0]) } } } } }
}
