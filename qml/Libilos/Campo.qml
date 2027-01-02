import QtQuick
import "."
// Campo de una línea. El teclado del sistema aparece al tocarlo.
Pieza {
    id: c
    property alias valor: e.text
    property string pista: ""
    property bool secreto: false
    property bool ver: false
    property string icono: ""
    property int clase: Qt.ImhNone
    property alias foco: e.activeFocus
    property alias entrada: e
    signal aceptar()
    signal editado()
    function enfocar() { if (e.activeFocus) { if (typeof sistema !== "undefined") sistema.mostrarTeclado() } else e.forceActiveFocus() }
    r: Math.min(26, height / 2); color: Tema.tarjeta; implicitHeight: Math.max(52, e.implicitHeight + 24); height: implicitHeight
    border.width: foco ? 1.5 : Tema.linea; border.color: foco ? Tema.encendido : Tema.borde
    Trazo { id: ic; visible: c.icono; d: c.icono; x: 16; anchors.verticalCenter: parent.verticalCenter; color: Tema.suave }
    TextInput { id: e; clip: true; anchors { left: parent.left; leftMargin: c.icono ? 50 : 20; right: der.left; rightMargin: 8; verticalCenter: parent.verticalCenter }
        font.pixelSize: Tema.f(17); color: Tema.texto; selectionColor: Tema.encendido; selectedTextColor: Tema.sobreEncendido; selectByMouse: true
        echoMode: c.secreto && !c.ver ? TextInput.Password : TextInput.Normal; inputMethodHints: c.clase | (c.secreto ? Qt.ImhSensitiveData | Qt.ImhNoPredictiveText : 0)
        onAccepted: c.aceptar(); onTextEdited: c.editado(); Accessible.name: c.pista
        Texto { visible: !e.text && !e.preeditText; text: c.pista; t: 17; color: Tema.suave; wrapMode: Text.NoWrap; elide: Text.ElideRight; width: parent.width }
        TapHandler { property bool ya: false; onPressedChanged: if (pressed) ya = e.activeFocus; onTapped: if (ya && typeof sistema !== "undefined") sistema.mostrarTeclado() } }
    Item { id: der; anchors { right: parent.right; rightMargin: 14; verticalCenter: parent.verticalCenter } height: parent.height; width: c.secreto ? ojo.width : borra.visible ? 24 : 0
        Texto { id: ojo; visible: c.secreto; anchors.verticalCenter: parent.verticalCenter; text: c.ver ? "Ocultar" : "Ver"; t: 16; font.weight: Font.DemiBold; color: Tema.acentoTexto; MouseArea { anchors.fill: parent; anchors.margins: -14; onClicked: c.ver = !c.ver } }
        Trazo { id: borra; visible: !c.secreto && e.text; anchors.verticalCenter: parent.verticalCenter; width: 20; height: 20; d: "M6 6l12 12M18 6L6 18"; color: Tema.suave; MouseArea { anchors.fill: parent; anchors.margins: -14; onClicked: { e.clear(); c.editado(); c.enfocar() } } } }
    MouseArea { anchors.fill: parent; z: -1; onClicked: c.enfocar() }
}
