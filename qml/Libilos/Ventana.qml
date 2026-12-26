import QtQuick
import QtQuick.Window
import "."
// Ventana de una app: guarda las páginas abiertas y muestra avisos y diálogos.
Window {
    id: v
    width: 405; height: 810; visible: true; color: Tema.hojaSolida
    default property alias contenido: dentro.data
    property Component inicial
    property string avisoTexto: ""
    property var avisoAccion: null
    readonly property alias pagina: pila.actual
    readonly property int profundidad: pila.lista.length
    // Ancho cómodo de lectura cuando la ventana es de escritorio.
    readonly property bool ancha: width > 700
    function abrir(c, props) { return pila.poner(c, props || {}) }
    function cambiar(c, props) { while (pila.lista.length) pila.quitar(false); return pila.poner(c, props || {}) }
    function atras() {
        if (dialogo.visible) { dialogo.cerrar(); return }
        const p = pila.actual
        if (p && p.alSalir && p.alSalir() === false) return
        if (pila.lista.length > 1) pila.quitar(true); else v.close()
    }
    function avisar(t, accion) { avisoTexto = t; avisoAccion = accion || null; fin.interval = accion ? 6000 : 3200; fin.restart() }
    function preguntar(o) { dialogo.abrir(o) }
    // Pregunta la primera vez y recuerda la respuesta. Se cambia en Ajustes, Privacidad.
    function conPermiso(cual, para, hacer) {
        const n = ({ camara: "la cámara", microfono: "el micrófono", ubicacion: "tu ubicación", contactos: "tus contactos" })[cual] || cual, e = sistema.permiso(cual)
        if (e === "si") hacer()
        else if (e === "no") preguntar({ titulo: "Sin permiso para usar " + n, texto: "Puedes cambiarlo en Ajustes.", opciones: [{ n: "Abrir Ajustes", f: () => sistema.lanzar("org.libilos.Ajustes", ["privacidad"]) }, { n: "Ahora no" }] })
        else preguntar({ titulo: "¿Permitir que " + sistema.app.nombre + " use " + n + "?", texto: para, opciones: [{ n: "Permitir", f: () => { sistema.darPermiso(cual, true); hacer() } }, { n: "No permitir", f: () => sistema.darPermiso(cual, false) }] })
    }
    // compartir({ texto }) o compartir({ archivos: [rutas], tipo }). La hoja muestra las apps que lo aceptan.
    function compartir(o) {
        const uris = o.archivos ? o.archivos.map(r => r.includes("://") ? r : "file://" + encodeURI(r).replace(/#/g, "%23").replace(/\?/g, "%3F")) : ["libilos-texto:" + encodeURIComponent(o.texto)]
        const op = sistema.quienes(o.tipo || "text/plain", true).map(a => ({ n: a.nombre, i: Iconos.compartir, f: () => sistema.lanzar(a.id, uris) }))
        if (o.texto) op.unshift({ n: "Copiar", i: Iconos.copiar, f: () => { sistema.copiar(o.texto); avisar("Copiado") } })
        if (!op.length) { avisar("No hay apps que reciban este contenido."); return }
        preguntar({ titulo: "Compartir", opciones: op })
    }
    function abrirCon(ruta, tipo) {
        const op = sistema.quienes(tipo, false)
        if (!op.length) { avisar("No hay una app para abrir este archivo."); return }
        preguntar({ titulo: "Abrir con", opciones: op.map(a => ({ n: a.nombre, f: () => sistema.lanzar(a.id, ["file://" + encodeURI(ruta).replace(/#/g, "%23").replace(/\?/g, "%3F")]) })) })
    }
    // Texto recibido de otra app, si lo hay.
    function textoRecibido(args) { const t = (args || []).find(a => a.startsWith("libilos-texto:")); return t ? decodeURIComponent(t.slice(14)) : "" }
    // Archivos recibidos: rutas locales.
    function rutasRecibidas(args) { return (args || []).filter(a => a.startsWith("file://") || a.startsWith("/")).map(a => a.startsWith("file://") ? decodeURIComponent(a.slice(7)) : a) }
    Item { id: dentro; width: 0; height: 0 }
    Item {
        id: pila; anchors.fill: parent
        property var lista: []
        property var actual: null
        function poner(c, props) {
            // El campo de la página anterior suelta el teclado; la nueva lo pide si lo necesita.
            const f = v.activeFocusItem; if (f && f.cursorPosition !== undefined) f.focus = false
            const o = c.createObject(pila, Object.assign({ width: Qt.binding(() => pila.width), height: Qt.binding(() => pila.height) }, props))
            if (!o) { console.warn(c.errorString()); return null }
            if (actual) actual.visible = false
            lista = lista.concat([o]); actual = o
            entra.target = o; entra.restart()
            return o
        }
        function quitar(muestra) {
            const o = actual; lista = lista.slice(0, -1); actual = lista[lista.length - 1] || null
            if (o) o.destroy()
            if (muestra && actual) { actual.visible = true; if (actual.alVolver) actual.alVolver() }
        }
        NumberAnimation { id: entra; property: "opacity"; from: 0; to: 1; duration: Tema.corto }
    }
    // Deslizar desde un borde: atrás.
    Repeater { model: 2; MouseArea { required property int index; property real x0; x: index ? v.width - 14 : 0; y: 70; width: 14; height: v.height - 140; visible: v.profundidad > 1; preventStealing: true
        onPressed: e => x0 = e.x; onReleased: e => { if ((index ? x0 - e.x : e.x - x0) > 50) v.atras() } } }
    Dialogo { id: dialogo; anchors.fill: parent }
    Pieza { visible: v.avisoTexto; z: 50; r: 24; color: Tema.encendido; x: 20; width: parent.width - 40; height: Math.max(56, av.height + 28); y: parent.height - height - 24 - (v.pagina ? v.pagina.altoPie : 0)
        Texto { id: av; x: 20; width: parent.width - 40 - (ab.visible ? ab.width + 16 : 0); anchors.verticalCenter: parent.verticalCenter; text: v.avisoTexto; font.weight: Font.DemiBold; color: Tema.sobreEncendido; maximumLineCount: 4; elide: Text.ElideRight }
        Texto { id: ab; visible: !!v.avisoAccion; anchors { right: parent.right; rightMargin: 20; verticalCenter: parent.verticalCenter } text: v.avisoAccion ? v.avisoAccion.nombre : ""; font.weight: Font.Bold; font.underline: true; color: Tema.sobreEncendido
            MouseArea { anchors.fill: parent; anchors.margins: -16; onClicked: { const f = v.avisoAccion.hacer; v.avisoTexto = ""; f() } } } }
    Timer { id: fin; onTriggered: v.avisoTexto = "" }
    Connections { target: nucleo; function onEvento(m) { if (m.t === "aviso") v.avisar(m.texto); else if (m.t === "sin_nucleo") v.avisar("La app dejó de funcionar. Ciérrala y vuelve a abrirla.") } }
    Shortcut { sequences: ["Escape", "Back"]; onActivated: v.atras() }
    Component.onCompleted: if (inicial) abrir(inicial)
}
