import QtQuick
import "."
// preguntar({ titulo, texto, campo: { pista, valor, clase }, opciones: [{ n, f }], aceptar, peligro, cancelar, hacer(valor) })
Item {
    id: d
    property var o: ({})
    visible: false; z: 40
    function abrir(x) { o = x; campo.valor = x.campo ? x.campo.valor || "" : ""; visible = true; if (x.campo) campo.enfocar() }
    function cerrar() { visible = false; if (o.cancela) o.cancela() }
    function hacer(f, v) { visible = false; if (f) f(v) }
    Rectangle { anchors.fill: parent; color: "#000000"; opacity: 0.45 }
    MouseArea { anchors.fill: parent; onClicked: d.cerrar() }
    Pieza { r: 32; color: Tema.hojaSolida; width: Math.min(parent.width - 32, 520); height: Math.min(parent.height - 40, cc.height + 40); anchors.horizontalCenter: parent.horizontalCenter; y: d.o.campo ? 40 : parent.height - height - 24
        MouseArea { anchors.fill: parent }
        Flickable { anchors { fill: parent; margins: 20 } contentHeight: cc.height; clip: true; boundsBehavior: Flickable.StopAtBounds
            Column { id: cc; width: parent.width; spacing: 14
                Texto { visible: text; width: parent.width; text: d.o.titulo || ""; t: 22; font.weight: Font.Bold }
                Texto { visible: text; width: parent.width; text: d.o.texto || ""; t: 17; color: Tema.suave }
                Campo { id: campo; visible: !!d.o.campo; width: parent.width; pista: d.o.campo ? d.o.campo.pista || "" : ""; clase: d.o.campo && d.o.campo.clase || 0; secreto: !!(d.o.campo && d.o.campo.secreto); onAceptar: d.hacer(d.o.hacer, valor) }
                Grupo { visible: !!d.o.opciones; Repeater { model: d.o.opciones || []; Fila { required property var modelData; titulo: modelData.n; detalle: modelData.d || ""; icono: modelData.i || ""; fin: modelData.si ? "✓" : ""; onToque: d.hacer(modelData.f) } } }
                Row { width: parent.width; spacing: 10; visible: !!d.o.aceptar
                    Boton { width: (parent.width - 10) / 2; texto: d.o.cancelar || "Cancelar"; color: Tema.campo; tinta: Tema.texto; onToque: d.cerrar() }
                    Boton { width: (parent.width - 10) / 2; texto: d.o.aceptar || ""; color: d.o.peligro ? Tema.parar : Tema.encendido; tinta: d.o.peligro ? "#FFFFFF" : Tema.sobreEncendido; onToque: d.hacer(d.o.hacer, campo.valor) } } } } }
}
