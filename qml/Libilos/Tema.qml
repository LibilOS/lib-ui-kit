pragma Singleton
import QtQuick
import "datos.js" as Datos

// Único lugar con colores, medidas y duraciones. Los ajustes del usuario se aplican aquí.
QtObject {
    id: t
    readonly property var fabrica: ({ modo: "claro", tono: "cobalto", lista: "cuadricula", forma: "mosaico", nombres: "si", transp: 0, fondo: "piezas", texto: "normal", contraste: "no" })
    property var a: fabrica
    readonly property var _fuente: Connections { target: sistema; function onTemaChanged() { t.cargar(sistema.tema) } }
    Component.onCompleted: cargar(sistema.tema)
    function cargar(v) { a = Object.assign({}, fabrica, v) }
    readonly property bool cambiado: ["modo", "tono", "lista", "forma", "nombres", "transp", "fondo"].some(k => a[k] !== fabrica[k])
    property int reloj: new Date().getHours()
    readonly property bool oscuro: a.modo === "oscuro" || (a.modo === "auto" && (reloj >= 19 || reloj < 7))
    readonly property bool alto: a.contraste === "si"
    // Los mismos colores de la Shell y de Ajustes: fondo neutro, tarjetas claras y un solo acento.
    readonly property var p: {
        const [cla, claT, osc, oscT] = ({ verde: ["#0E8F67", "#0A6E4F", "#2BBF8C", "#5CD9AE"], grana: ["#D13A5C", "#AE2546", "#EE5D7D", "#FF9DB2"], carbon: ["#3A4252", "#2F3644", "#8D99B0", "#C3CCDC"] })[a.tono] || ["#2F6BFF", "#1F54D6", "#4C82FF", "#93B4FF"]
        const b = oscuro
            ? { w0: "#08090C", w1: "#12141A", w2: "#0D0F13", ink: "#F3F5F9", muted: "#A2A9B8", card: "#191B21", sheet: "#08090C", field: "#262932", off: "#262932", on: osc, acento: oscT, onFg: "#FFFFFF", dock: "#14161C", keyBg: "#262932", kbBg: "#08090C", kp: "#3A3E49", ka: "#191B21", edge: "#3C414E", hueco: "#3C414E", raised: "#3F4450" }
            : { w0: "#F1F3F7", w1: "#FFFFFF", w2: "#E8EBF1", ink: "#12151C", muted: "#5A6272", card: "#FFFFFF", sheet: "#F1F3F7", field: "#E3E7EE", off: "#FFFFFF", on: cla, acento: claT, onFg: "#FFFFFF", dock: "#FFFFFF", keyBg: "#E3E7EE", kbBg: "#E3E7EE", kp: "#FFFFFF", ka: "#CDD3DE", edge: "#CDD3DE", hueco: "#CDD3DE", raised: "#FFFFFF" }
        if (alto) Object.assign(b, oscuro
            ? { w0: "#000000", ink: "#FFFFFF", muted: "#FFFFFF", card: "#000000", sheet: "#000000", field: "#000000", off: "#000000", on: "#FFFFFF", onFg: "#000000", acento: "#FFFFFF", dock: "#000000", keyBg: "#2A2A2A", kbBg: "#000000", kp: "#2A2A2A", ka: "#000000", edge: "#FFFFFF", hueco: "#6E6E6E", raised: "#000000" }
            : { w0: "#FFFFFF", ink: "#000000", muted: "#000000", card: "#FFFFFF", sheet: "#FFFFFF", field: "#FFFFFF", off: "#FFFFFF", on: claT, acento: claT, dock: "#000000", keyBg: "#000000", kbBg: "#C9C9C9", kp: "#FFFFFF", ka: "#EDEDED", edge: "#000000", hueco: "#8C8C8C", raised: "#FFFFFF" })
        return b
    }
    readonly property color fondo: p.w0
    readonly property color pieza1: p.w1
    readonly property color pieza2: p.w2
    readonly property color texto: p.ink
    readonly property color suave: p.muted
    readonly property color tarjeta: p.card
    readonly property color hoja: p.sheet
    readonly property color hojaSolida: p.sheet
    readonly property color campo: p.field
    readonly property color apagado: p.off
    readonly property color encendido: p.on
    // Texto e iconos de acción, su fondo suave, el hueco de barras e interruptores y lo que se levanta sobre un campo.
    readonly property color acentoTexto: p.acento
    readonly property color acentoSuave: alto ? p.sheet : Qt.alpha(p.on, oscuro ? 0.24 : 0.12)
    readonly property color hueco: p.hueco
    readonly property color realce: p.raised
    readonly property color hojaVidrio: p.dock === "#000000" ? p.card : oscuro ? "#1E2129" : "#FFFFFF"
    readonly property color sobreEncendido: p.onFg
    readonly property color muelle: p.dock
    readonly property color teclaPin: p.keyBg
    readonly property color teclado: p.kbBg
    readonly property color tecla: p.kp
    readonly property color teclaAlt: p.ka
    readonly property color borde: p.edge
    readonly property color sobreFondo: p.ink
    readonly property color sol: "#F5B82E"
    readonly property color solClaro: "#FFD978"
    readonly property color tinta: "#12256B"
    readonly property color seguir: alto ? "#0E4F3A" : "#149A5F"
    readonly property color parar: alto ? "#8A1C35" : "#DC3545"
    readonly property color malo: oscuro ? (alto ? "#FFC2CB" : "#FF8A93") : (alto ? "#8A1C35" : "#C62836")
    readonly property bool h12: a.h12 === "si"
    readonly property int linea: alto ? 2 : 0
    readonly property real escala: ({ normal: 1, grande: 1.2, enorme: 1.5 })[a.texto] || 1
    function f(x) { const k = escala - 1; return Math.round(x + k * (x <= 18 ? x : x < 48 ? 18 * (1 - (x - 18) / 30) : 0)) }
    readonly property int columnas: escala > 1.3 ? 3 : 4
    readonly property bool quieto: a.quieto === "si" || a.ahorro === true
    readonly property int corto: quieto ? 1 : 160
    readonly property int medio: quieto ? 1 : 240
    readonly property var iconos: ({ azul: ["#4C74DE", "#6D90EC", "#FFFFFF"], sol: ["#F5B82E", "#FFD978", "#12256B"], verde: ["#1F7A5C", "#145A43", "#FFFFFF"], cielo: ["#A9C6F5", "#D3E2FB", "#12256B"], loza: ["#FFFFFF", "#D3E2FB", "#12256B"], grana: ["#B8324F", "#D45872", "#FFFFFF"] })
    function icono(c) {
        // Un icono del color del tema se perdería contra el fondo.
        if (c === "verde" && a.tono === "verde") c = "cielo"
        if (c === "grana" && a.tono === "grana") c = "azul"
        return iconos[c] || iconos.loza
    }
    function trazo(n) { return Datos.ICONOS[n] || Datos.ICONOS["Todas las apps"] }
    function colorDe(n) { return Datos.COLOR_APP[n] || "loza" }
    readonly property var piezasAvatar: ["#F5B82E", "#A9C6F5", "#FFFFFF", "#D45872", "#6D90EC"]
}
