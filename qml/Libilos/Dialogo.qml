import QtQuick
import "."
// preguntar({ titulo, texto, campo: { pista, valor, clase }, opciones: [{ n, f }], aceptar, peligro, cancelar, hacer(valor) })
Item {
    id: d
    property var o: ({})
    // «abierto» decide; «k» es lo que se ve mientras sube o baja.
    property bool abierto: false
    property real k: abierto ? 1 : 0
    Behavior on k { NumberAnimation { duration: Tema.quieto ? 1 : d.abierto ? 320 : 200; easing.type: d.abierto ? Easing.OutQuint : Easing.InQuad } }
    visible: k > 0; enabled: abierto; z: 40
    function abrir(x) { o = x; campo.valor = x.campo ? x.campo.valor || "" : ""; abierto = true; if (x.campo) campo.enfocar() }
    function cerrar() { if (!abierto) return; abierto = false; if (o.cancela) o.cancela() }
    function hacer(f, v) { if (!abierto) return; abierto = false; if (f) f(v) }
    Rectangle { anchors.fill: parent; color: "#000000"; opacity: (Tema.oscuro ? 0.55 : 0.36) * d.k }
    MouseArea { anchors.fill: parent; onClicked: d.cerrar() }
    Pieza { id: hoja; r: 32; color: Tema.hojaSolida; opacity: Math.min(1, d.k * 2); transform: Translate { y: (1 - d.k) * Math.min(hoja.height, 260) } width: Math.min(parent.width - 24, 520); height: Math.min(parent.height - 40, cc.height + 40); anchors.horizontalCenter: parent.horizontalCenter; y: d.o.campo ? 40 : parent.height - height - 16
        MouseArea { anchors.fill: parent }
        Flickable { anchors { fill: parent; margins: 20 } contentHeight: cc.height; clip: true; boundsBehavior: Flickable.StopAtBounds
            Column { id: cc; width: parent.width; spacing: 14
                Texto { visible: text; width: parent.width; horizontalAlignment: Text.AlignHCenter; text: d.o.titulo || ""; t: 20; font.weight: Font.DemiBold }
                Texto { visible: text; width: parent.width; horizontalAlignment: Text.AlignHCenter; text: d.o.texto || ""; t: 16; color: Tema.suave }
                Campo { id: campo; visible: !!d.o.campo; width: parent.width; pista: d.o.campo ? d.o.campo.pista || "" : ""; clase: d.o.campo && d.o.campo.clase || 0; secreto: !!(d.o.campo && d.o.campo.secreto); onAceptar: d.hacer(d.o.hacer, valor) }
                Grupo { visible: !!d.o.opciones; Repeater { model: d.o.opciones || []; Fila { required property var modelData; titulo: modelData.n; detalle: modelData.d || ""; icono: modelData.i || ""; elegida: !!modelData.si; onToque: d.hacer(modelData.f) } } }
                Row { width: parent.width; spacing: 10; visible: !!d.o.aceptar
                    Boton { width: (parent.width - 10) / 2; texto: d.o.cancelar || "Cancelar"; color: Tema.campo; tinta: Tema.texto; onToque: d.cerrar() }
                    Boton { width: (parent.width - 10) / 2; texto: d.o.aceptar || ""; color: d.o.peligro ? Tema.parar : Tema.encendido; tinta: d.o.peligro ? "#FFFFFF" : Tema.sobreEncendido; onToque: d.hacer(d.o.hacer, campo.valor) } } } } }
}
