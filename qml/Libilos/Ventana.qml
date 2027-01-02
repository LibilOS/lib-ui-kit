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
    onAvisoTextoChanged: if (avisoTexto) avp.ultimo = avisoTexto
    property var avisoAccion: null
    readonly property alias pagina: pila.actual
    readonly property int profundidad: pila.lista.length
    // Ancho cómodo de lectura cuando la ventana es de escritorio.
    readonly property bool ancha: width > 700
    function abrir(c, props) { return pila.poner(c, props || {}) }
    function cambiar(c, props) { while (pila.lista.length) pila.quitar(false); return pila.poner(c, props || {}) }
    function atras() {
        if (dialogo.abierto) { dialogo.cerrar(); return }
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
    // El teclado sigue al foco: Qt no siempre avisa cuando un campo lo pierde o lo recupera.
    property bool escribia: false
    function teclado() {
        if (!v.active || typeof sistema === "undefined" || !sistema.ocultarTeclado) return
        const f = v.activeFocusItem, si = !!f && f.cursorPosition !== undefined && !f.readOnly
        if (si) sistema.mostrarTeclado(); else if (escribia) sistema.ocultarTeclado()
        escribia = si
    }
    onActiveFocusItemChanged: Qt.callLater(teclado)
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
            regreso.stop(); acaba()
            const de = actual; lista = lista.concat([o]); actual = o
            if (de) { lado = 1; debajo = de; o.x = width; mueveA(o, 0, de, -lado * 0.24 * width, 300) } else { entra.target = o; entra.restart() }
            return o
        }
        // ── volver con el dedo ──
        property bool lleva: false
        property int lado: 1
        property var debajo: null
        property var sale: null
        // Con un diálogo abierto la página no se mueve; en la primera página cede a medias, porque volver cierra la app.
        readonly property bool fija: dialogo.abierto || !actual
        function empieza(l) {
            regreso.stop(); acaba(); lleva = true; lado = l
            if (fija) return
            debajo = lista.length > 1 ? lista[lista.length - 2] : null
            if (debajo) debajo.visible = true
        }
        function mueve(d) {
            if (!lleva || fija) return
            actual.x = lado * d * (debajo ? 1 : 0.4)
            if (debajo) debajo.x = -lado * 0.24 * Math.max(0, width - d)
        }
        function suelta(d, vel) {
            lleva = false
            const si = vel > -200 && (d > width / 3 || (d > 24 && vel > 500)), o = actual, de = debajo
            if (fija) { if (si) v.atras(); return }
            if (si && de) {
                // La página puede pedir confirmación o aprovechar el gesto: entonces se queda y regresa a su sitio.
                sale = o; v.atras()
                if (sale && actual === de) { mueveA(o, lado * width, de, 0); return }
                sale = null
            } else if (si) { v.atras(); if (!v.visible) return }
            mueveA(o, 0, de, -lado * 0.24 * width)
        }
        function mueveA(o, x, de, xd, ms) {
            rx.duration = rd.duration = Tema.quieto ? 1 : ms || 220
            rx.target = o; rx.to = x; rd.target = de; rd.to = xd; regreso.start()
        }
        // Deja todo en su lugar, también si otro gesto llega antes de terminar.
        function acaba() {
            if (sale) { sale.destroy(); sale = null }
            if (debajo) { debajo.x = 0; if (debajo !== actual) debajo.visible = false }
            if (actual) actual.x = 0
            debajo = null
        }
        ParallelAnimation { id: regreso; onFinished: pila.acaba()
            NumberAnimation { id: rx; property: "x"; duration: 220; easing.type: Easing.OutCubic }
            NumberAnimation { id: rd; property: "x"; duration: 220; easing.type: Easing.OutCubic } }
        // Lo que se descubre queda algo apagado, con la sombra de la página que se mueve.
        readonly property var movil: sale || actual
        readonly property real corrida: movil ? Math.abs(movil.x) : 0
        Rectangle { z: 10; visible: pila.corrida > 0; color: "#000000"; opacity: pila.debajo ? 0.14 * (1 - pila.corrida / pila.width) : 0.08
            x: pila.lado > 0 ? 0 : pila.width - width; width: pila.corrida; height: pila.height }
        Rectangle { z: 11; visible: pila.corrida > 0; width: 16; height: pila.height; rotation: pila.lado > 0 ? 0 : 180
            x: pila.lado > 0 ? pila.corrida - 16 : pila.width - pila.corrida
            gradient: Gradient { orientation: Gradient.Horizontal; GradientStop { position: 0; color: "#00000000" } GradientStop { position: 1; color: "#30000000" } } }
        function quitar(muestra) {
            if (!sale) { regreso.stop(); acaba() }
            const o = actual; lista = lista.slice(0, -1); actual = lista[lista.length - 1] || null
            // Sale por donde entró; quien la mueve con el dedo ya se encarga.
            if (o && o !== sale) { if (muestra && actual && v.visible) { o.enabled = false; sale = o; debajo = actual; lado = 1; actual.x = -0.24 * width; mueveA(o, width, actual, 0, 260) } else o.destroy() }
            // Con el foco en la página que aparece, el teclado se cierra.
            if (muestra && actual) { actual.visible = true; actual.forceActiveFocus(); if (actual.alVolver) actual.alVolver() }
        }
        NumberAnimation { id: entra; property: "opacity"; from: 0; to: 1; duration: Tema.corto }
    }
    // Volver desde un borde: la página sigue al dedo y se decide al soltar. Regresar el dedo lo cancela.
    // Son manejadores y no áreas: los toques y el desplazamiento vertical junto al borde siguen su camino.
    Repeater { model: 2; Item { id: bo; required property int index; readonly property int lado: index ? -1 : 1
        x: index ? v.width - width : 0; y: 60; width: 18; height: v.height - 120
        DragHandler { id: dh; target: null; yAxis.enabled: false; dragThreshold: 12; property real d: 0; property real vel: 0; property real t: 0; property bool roto: false
            // La cancelación se avisa después de terminar: se decide cuando ya se sabe cuál de las dos fue.
            function fin() { if (pila.lleva) pila.suelta(roto ? 0 : d, roto ? 0 : vel) }
            onActiveChanged: if (active) { roto = false; d = vel = 0; t = Date.now(); pila.empieza(bo.lado) } else Qt.callLater(fin)
            onCanceled: roto = true
            onActiveTranslationChanged: if (active) {
                const n = Math.max(0, activeTranslation.x * bo.lado), a = Date.now()
                vel = vel * 0.5 + (n - d) / Math.max(1, a - t) * 500; d = n; t = a; pila.mueve(n) } } } }
    Dialogo { id: dialogo; anchors.fill: parent }
    Pieza { id: avp; property real k: v.avisoTexto ? 1 : 0; property string ultimo: ""; Behavior on k { NumberAnimation { duration: Tema.medio; easing.type: Easing.OutCubic } }
        visible: k > 0; opacity: k; z: 50; r: Math.min(26, height / 2); color: Tema.alto ? Tema.encendido : Tema.oscuro ? "#3A3E49" : "#262A34"; readonly property color tinta: Tema.alto ? Tema.sobreEncendido : "#FFFFFF"
        anchors.horizontalCenter: parent.horizontalCenter; width: Math.min(parent.width - 32, av.implicitWidth + 44 + (ab.visible ? ab.width + 20 : 0)); height: Math.max(50, av.height + 26); y: parent.height - height - 20 - (v.pagina ? v.pagina.altoPie + v.pagina.reserva : 0) + (1 - k) * 24
        Texto { id: av; x: 22; width: avp.width - 44 - (ab.visible ? ab.width + 20 : 0); anchors.verticalCenter: parent.verticalCenter; text: avp.ultimo; t: 16; font.weight: Font.Medium; color: avp.tinta; maximumLineCount: 4; elide: Text.ElideRight }
        Texto { id: ab; visible: !!v.avisoAccion; anchors { right: parent.right; rightMargin: 22; verticalCenter: parent.verticalCenter } text: v.avisoAccion ? v.avisoAccion.nombre : ""; t: 16; font.weight: Font.Bold; color: Tema.alto ? avp.tinta : "#9DBBFF"
            MouseArea { anchors.fill: parent; anchors.margins: -16; onClicked: { const f = v.avisoAccion.hacer; v.avisoTexto = ""; f() } } } }
    Timer { id: fin; onTriggered: v.avisoTexto = "" }
    Connections { target: nucleo; function onEvento(m) { if (m.t === "aviso") v.avisar(m.texto); else if (m.t === "sin_nucleo") v.avisar("La app dejó de funcionar. Ciérrala y vuelve a abrirla.") } }
    Shortcut { sequences: ["Escape", "Back"]; onActivated: v.atras() }
    Component.onCompleted: if (inicial) abrir(inicial)
}
