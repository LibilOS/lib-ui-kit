import QtQuick
import "."
// Hora y minuto con ruedas, en el formato elegido por el usuario.
Row {
    id: e
    property int hora: 0; property int minuto: 0
    signal cambio()
    spacing: 8; anchors.horizontalCenter: parent ? parent.horizontalCenter : undefined
    Rueda { nombre: "Hora"; cuantos: Tema.h12 ? 12 : 24; valor: Tema.h12 ? e.hora % 12 : e.hora; texto: i => Tema.h12 ? String(i || 12) : String(i).padStart(2, "0"); onElegido: v => { e.hora = Tema.h12 ? v + (e.hora >= 12 ? 12 : 0) : v; e.cambio() } }
    Texto { text: ":"; t: 34; font.weight: Font.Bold; anchors.verticalCenter: parent.verticalCenter }
    Rueda { nombre: "Minuto"; cuantos: 60; valor: e.minuto; onElegido: v => { e.minuto = v; e.cambio() } }
    Column { visible: Tema.h12; spacing: 8; anchors.verticalCenter: parent.verticalCenter
        Repeater { model: ["a. m.", "p. m."]; Pieza { required property string modelData; required property int index; readonly property bool si: (e.hora >= 12) === (index === 1); r: 18; width: 76; height: 52; color: si ? Tema.encendido : Tema.campo; Texto { anchors.centerIn: parent; text: modelData; t: 17; font.weight: Font.DemiBold; color: parent.si ? Tema.sobreEncendido : Tema.texto } Toque { onToque: { e.hora = e.hora % 12 + index * 12; e.cambio() } } } } }
}
