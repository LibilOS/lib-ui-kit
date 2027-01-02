//! Bluetooth: buscar, vincular, conectar y olvidar.
use crate::{aviso, bus::{self, *}, e, emitir, json, Value, R};
use zbus::{blocking::Connection, zvariant::{ObjectPath, OwnedObjectPath, Value as V}};
use std::{sync::{atomic::{AtomicU32, Ordering}, mpsc::{channel, Sender}, Mutex}, thread::sleep, time::Duration};

const BZ: &str = "org.bluez";
const AP: &str = "org.bluez.Device1";
static ESPERA: Mutex<Option<Sender<bool>>> = Mutex::new(None);

fn adaptador(c: &Connection) -> Option<(String, Props)> {
    let mut o = objetos(c, BZ, "/").ok()?;
    let k = o.iter().find(|(_, i)| i.contains_key("org.bluez.Adapter1")).map(|x| x.0.clone())?;
    Some((k.to_string(), o.remove(&k)?.remove("org.bluez.Adapter1")?))
}
/// Lo que anuncia el aparato decide su icono: primero la clase, después el nombre genérico.
pub fn tipo(clase: u32, icono: &str) -> &'static str {
    match ((clase >> 8) & 0x1f, (clase >> 2) & 0x3f) {
        (4, 1 | 2 | 6) => "audifonos",
        (4, 8) => "auto",
        (4, 5 | 7 | 10) => "bocina",
        (4, 9 | 15) => "tele",
        (4, _) => "audifonos",
        (7, _) => "reloj",
        (1, _) => "computadora",
        (2, _) => "telefono",
        (5, m) if m & 0x10 != 0 => "teclado",
        (5, m) if m & 0x20 != 0 => "raton",
        (5, 1 | 2) => "control",
        _ => match icono {
            "audio-headset" | "audio-headphones" => "audifonos",
            "audio-card" => "bocina",
            "input-keyboard" => "teclado",
            "input-mouse" | "input-tablet" => "raton",
            "input-gaming" => "control",
            "phone" => "telefono",
            "computer" => "computadora",
            "video-display" => "tele",
            _ => "otro",
        },
    }
}
pub fn estado(c: &Connection) -> Value {
    let Some((_, a)) = adaptador(c) else { return json!({"hay": false}) };
    let mut l: Vec<Value> = objetos(c, BZ, "/").unwrap_or_default().iter().filter_map(|(r, i)| {
        let d = i.get(AP)?;
        let bat = i.get("org.bluez.Battery1").and_then(|b| b.get("Percentage")).and_then(|v| v.downcast_ref::<u8>().ok());
        let (n, v) = (texto(d, "Name"), si(d, "Paired"));
        // Sin nombre solo es un número: no ayuda a elegir.
        (v || !n.is_empty()).then(|| json!({"ruta": r.as_str(), "nombre": texto(d, "Alias"), "tipo": tipo(u32_(d, "Class"), &texto(d, "Icon")), "vinculado": v, "conectado": si(d, "Connected"), "bateria": bat, "cerca": d.contains_key("RSSI")}))
    }).collect();
    l.sort_by_key(|x| (x["conectado"] != true, x["vinculado"] != true, x["nombre"].as_str().unwrap_or_default().to_lowercase()));
    json!({"hay": true, "v": si(&a, "Powered"), "nombre": texto(&a, "Alias"), "buscando": si(&a, "Discovering"), "visible": si(&a, "Discoverable"), "lista": l})
}
pub fn encender(v: bool) -> R {
    let c = bus::sistema()?;
    let (p, _) = adaptador(&c).ok_or("No se encontró Bluetooth en el equipo.")?;
    bus::poner(&c, BZ, &p, "org.bluez.Adapter1", "Powered", V::from(v))
}
/// Busca durante un minuto o hasta que se pida parar. Con `visible`, los demás también ven este teléfono.
pub fn buscar(v: bool, visible: bool) -> R {
    static TURNO: AtomicU32 = AtomicU32::new(0);
    let yo = TURNO.fetch_add(1, Ordering::SeqCst) + 1;
    let c = bus::sistema()?;
    let (p, _) = adaptador(&c).ok_or("No se encontró Bluetooth en el equipo.")?;
    let a = proxy(&c, BZ, &p, "org.bluez.Adapter1")?;
    if visible {
        let _ = bus::poner(&c, BZ, &p, "org.bluez.Adapter1", "Discoverable", V::from(v));
    }
    if v {
        a.call::<_, _, ()>("StartDiscovery", &()).or_else(|x| if x.to_string().contains("InProgress") { Ok(()) } else { Err(e(x)) })?;
        for _ in 0..60 {
            sleep(Duration::from_secs(1));
            if TURNO.load(Ordering::SeqCst) != yo {
                return Ok(());
            }
        }
        if visible {
            let _ = bus::poner(&c, BZ, &p, "org.bluez.Adapter1", "Discoverable", V::from(false));
        }
    }
    let _ = a.call::<_, _, ()>("StopDiscovery", &());
    Ok(())
}
struct Agente;
impl Agente {
    fn preguntar(r: &ObjectPath<'_>, codigo: Option<u32>) -> zbus::fdo::Result<()> {
        let (t, f) = channel();
        *ESPERA.lock().unwrap_or_else(|e| e.into_inner()) = Some(t);
        let n = bus::sistema().and_then(|c| props(&c, BZ, r, AP)).map(|p| texto(&p, "Alias")).unwrap_or_default();
        emitir(json!({"t": "bt_pregunta", "nombre": n, "codigo": codigo.map(|x| format!("{x:06}"))}));
        if f.recv_timeout(Duration::from_secs(45)) == Ok(true) { Ok(()) } else { Err(zbus::fdo::Error::AuthFailed("no".into())) }
    }
}
#[zbus::interface(name = "org.bluez.Agent1")]
impl Agente {
    fn release(&self) {}
    fn cancel(&self) {
        responder(false);
        emitir(json!({"t": "bt_cancela"}));
    }
    fn request_confirmation(&self, d: ObjectPath<'_>, codigo: u32) -> zbus::fdo::Result<()> {
        Self::preguntar(&d, Some(codigo))
    }
    fn request_authorization(&self, d: ObjectPath<'_>) -> zbus::fdo::Result<()> {
        Self::preguntar(&d, None)
    }
    fn authorize_service(&self, d: ObjectPath<'_>, _uuid: &str) -> zbus::fdo::Result<()> {
        // Solo los aparatos que ya se vincularon a mano.
        if bus::sistema().and_then(|c| props(&c, BZ, &d, AP)).is_ok_and(|p| si(&p, "Trusted")) { Ok(()) } else { Self::preguntar(&d, None) }
    }
    fn display_passkey(&self, d: ObjectPath<'_>, codigo: u32, _escritos: u16) {
        let n = bus::sistema().and_then(|c| props(&c, BZ, &d, AP)).map(|p| texto(&p, "Alias")).unwrap_or_default();
        emitir(json!({"t": "bt_teclea", "nombre": n, "codigo": format!("{codigo:06}")}));
    }
    fn display_pin_code(&self, d: ObjectPath<'_>, codigo: &str) {
        let n = bus::sistema().and_then(|c| props(&c, BZ, &d, AP)).map(|p| texto(&p, "Alias")).unwrap_or_default();
        emitir(json!({"t": "bt_teclea", "nombre": n, "codigo": codigo}));
    }
}
pub fn responder(v: bool) {
    if let Some(t) = ESPERA.lock().unwrap_or_else(|e| e.into_inner()).take() {
        let _ = t.send(v);
    }
}
fn agente(c: &Connection) -> R {
    let r = "/org/libilos/ajustes/bluetooth";
    if c.object_server().at(r, Agente).map_err(e)? {
        let m = proxy(c, BZ, "/org/bluez", "org.bluez.AgentManager1")?;
        let p = ObjectPath::try_from(r).map_err(e)?;
        m.call::<_, _, ()>("RegisterAgent", &(&p, "KeyboardDisplay")).map_err(e)?;
        let _ = m.call::<_, _, ()>("RequestDefaultAgent", &(&p,));
    }
    Ok(())
}
pub fn vincular(r: &str) -> R {
    let c = bus::sistema()?;
    agente(&c)?;
    emitir(json!({"t": "bt_paso", "ruta": r, "v": "vinculando"}));
    let d = proxy(&c, BZ, r, AP)?;
    let hecho = d.call::<_, _, ()>("Pair", &()).or_else(|x| if x.to_string().contains("AlreadyExists") { Ok(()) } else { Err(x) });
    if let Err(x) = hecho {
        eprintln!("vincular: {x}");
        emitir(json!({"t": "bt_paso", "ruta": r, "v": ""}));
        return Err("No se pudo vincular. Comprueba que el aparato esté cerca y en modo de vinculación.".into());
    }
    bus::poner(&c, BZ, r, AP, "Trusted", V::from(true))?;
    let _ = d.call::<_, _, ()>("Connect", &());
    emitir(json!({"t": "bt_paso", "ruta": r, "v": ""}));
    aviso("Vinculado.");
    Ok(())
}
pub fn conectar(r: &str, v: bool) -> R {
    emitir(json!({"t": "bt_paso", "ruta": r, "v": if v { "conectando" } else { "" }}));
    let x = proxy(&bus::sistema()?, BZ, r, AP)?.call::<_, _, ()>(if v { "Connect" } else { "Disconnect" }, &());
    emitir(json!({"t": "bt_paso", "ruta": r, "v": ""}));
    x.map_err(|x| { eprintln!("{x}"); "No se pudo conectar. Comprueba que esté encendido y cerca.".into() })
}
pub fn olvidar(r: &str) -> R {
    let c = bus::sistema()?;
    let (p, _) = adaptador(&c).ok_or("No se encontró Bluetooth en el equipo.")?;
    proxy(&c, BZ, &p, "org.bluez.Adapter1")?.call::<_, _, ()>("RemoveDevice", &(OwnedObjectPath::try_from(r.to_string()).map_err(e)?,)).map_err(e)
}
/// Con ruta vacía cambia el nombre del propio teléfono.
pub fn renombrar(r: &str, n: &str) -> R {
    let c = bus::sistema()?;
    if r.is_empty() {
        let (p, _) = adaptador(&c).ok_or("No se encontró Bluetooth en el equipo.")?;
        return bus::poner(&c, BZ, &p, "org.bluez.Adapter1", "Alias", V::from(n));
    }
    bus::poner(&c, BZ, r, AP, "Alias", V::from(n))
}
#[cfg(test)]
mod pruebas {
    #[test]
    fn reconoce_aparatos() {
        for (c, i, t) in [(0x240404, "", "audifonos"), (0x240418, "", "audifonos"), (0x240414, "", "bocina"), (0x260420, "", "auto"), (0x000704, "", "reloj"), (0x002540, "", "teclado"), (0x002580, "", "raton"), (0x5a020c, "", "telefono"), (0, "input-gaming", "control"), (0, "", "otro")] {
            assert_eq!(super::tipo(c, i), t, "{c:#x} {i}");
        }
    }
}
