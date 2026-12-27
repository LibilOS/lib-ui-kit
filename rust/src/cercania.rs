//! Posición aproximada por las redes Wi-Fi y las antenas cercanas. Las envía a BeaconDB, un servicio de Internet, así que
//! viene apagado: solo se usa si la persona lo activa en Ajustes, Privacidad. No se envían nombres de redes.
use crate::{bus, json, red, ubicacion::Lugar, Value, R};
use zbus::blocking::Connection;

const NM: &str = "org.freedesktop.NetworkManager";
const MM: &str = "org.freedesktop.ModemManager1";

pub fn activada() -> bool {
    let a = crate::leer_json(&crate::config().join("shell.json"));
    a["ubicacion"] == true && a["ubicacion_red"] == true
}
/// Una red sirve si está fija en un sitio: fuera los teléfonos que comparten Internet, las ocultas y las que piden no salir en mapas.
fn sirve(mac: &str, nombre: &[u8]) -> bool {
    let primero = mac.get(..2).and_then(|x| u8::from_str_radix(x, 16).ok());
    mac.len() == 17 && primero.is_some_and(|x| x & 3 == 0) && !nombre.is_empty() && !nombre.ends_with(b"_nomap")
}
fn redes(c: &Connection) -> Vec<Value> {
    let Ok(o) = bus::objetos(c, NM, "/org/freedesktop") else { return vec![] };
    let mut l: Vec<(u8, String)> = o.values().filter_map(|i| i.get("org.freedesktop.NetworkManager.AccessPoint")).filter_map(|p| {
        let (mac, fuerza) = (bus::texto(p, "HwAddress"), p.get("Strength")?.downcast_ref::<u8>().ok()?);
        let nombre: Vec<u8> = p.get("Ssid")?.try_clone().ok()?.try_into().ok()?;
        sirve(&mac, &nombre).then_some((fuerza, mac))
    }).collect();
    l.sort_by(|a, b| b.cmp(a));
    l.into_iter().take(20).map(|(f, m)| json!({"macAddress": m.to_lowercase(), "signalStrength": i32::from(f) / 2 - 100})).collect()
}
/// ModemManager la entrega como «país,red,área,antena,área 4G», las tres últimas en hexadecimal.
fn antena(t: &str, lte: bool) -> Option<Value> {
    let p: Vec<&str> = t.split(',').map(str::trim).collect();
    let h = |i: usize| p.get(i).and_then(|x| u32::from_str_radix(x, 16).ok()).filter(|x| *x > 0);
    let area = h(if lte { 4 } else { 2 }).filter(|x| *x < 0xFFFE)?;
    Some(json!({"radioType": if lte { "lte" } else { "wcdma" }, "mobileCountryCode": p[0].parse::<u32>().ok()?, "mobileNetworkCode": p[1].parse::<u32>().ok()?, "locationAreaCode": area, "cellId": h(3)?}))
}
fn antenas(c: &Connection) -> Option<Value> {
    let o = bus::objetos(c, MM, "/org/freedesktop/ModemManager1").ok()?;
    let (r, m) = o.iter().find_map(|(r, i)| Some((r, i.get("org.freedesktop.ModemManager1.Modem")?)))?;
    let t = bus::u32_(m, "AccessTechnologies");
    let l: std::collections::HashMap<u32, zbus::zvariant::OwnedValue> = bus::proxy(c, MM, r.as_str(), "org.freedesktop.ModemManager1.Modem.Location").ok()?.call("GetLocation", &()).ok()?;
    let x = l.get(&1)?.downcast_ref::<&str>().ok()?.to_string();
    // 4G, o 3G. En 2G el servicio pediría otros datos.
    if t & (1 << 14) != 0 { antena(&x, true) } else if t & 0x3FE0 != 0 { antena(&x, false) } else { None }
}
fn leer(v: &Value) -> R<Lugar> {
    let f = |x: &Value| x.as_f64().filter(|x| x.is_finite());
    match (f(&v["location"]["lat"]), f(&v["location"]["lng"]), f(&v["accuracy"])) {
        (Some(lat), Some(lon), Some(error)) if lat.abs() <= 90.0 && lon.abs() <= 180.0 && error > 0.0 => Ok(Lugar { lat, lon, error }),
        _ => Err("El servicio no conoce estas redes.".into()),
    }
}
pub fn buscar() -> R<Lugar> {
    let c = bus::sistema()?;
    // Con la lista de redes al día. Si no se puede, sirve la última.
    if let Ok(o) = bus::objetos(&c, NM, "/org/freedesktop") {
        for (r, _) in o.iter().filter(|x| x.1.contains_key("org.freedesktop.NetworkManager.Device.Wireless")) {
            let n = std::collections::HashMap::<&str, zbus::zvariant::Value>::new();
            let _ = bus::proxy(&c, NM, r.as_str(), "org.freedesktop.NetworkManager.Device.Wireless").and_then(|p| p.call::<_, _, ()>("RequestScan", &(n,)).map_err(|e| e.to_string()));
        }
        std::thread::sleep(std::time::Duration::from_secs(3));
    }
    let (mut w, a) = (redes(&c), antenas(&c));
    // Una sola red no basta para situarse, y no se envía.
    if w.len() < 2 {
        w.clear();
    }
    if w.is_empty() && a.is_none() || !activada() {
        return Err("No hay redes cercanas con las que ubicarse.".into());
    }
    let q = json!({"considerIp": false, "wifiAccessPoints": w, "cellTowers": a.into_iter().collect::<Vec<_>>()});
    let u = std::env::var("LIBILOS_CERCANIA").unwrap_or_else(|_| "https://api.beacondb.net/v1/geolocate".into());
    leer(&red::json_con(&u, &q.to_string(), "application/json")?)
}
#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn que_redes_sirven() {
        assert!(sirve("A4:00:00:00:00:01", b"Casa"));
        assert!(!sirve("A6:00:00:00:00:01", b"Telefono") && !sirve("A4:00:00:00:00:01", b"") && !sirve("A4:00:00:00:00:01", b"Casa_nomap") && !sirve("", b"x"));
    }
    #[test]
    fn lee_la_antena_y_la_respuesta() {
        let a = antena("001,01,FFFE,00ABC123,001234", true).unwrap();
        assert_eq!((a["cellId"].as_u64(), a["locationAreaCode"].as_u64(), a["mobileCountryCode"].as_u64()), (Some(0xABC123), Some(0x1234), Some(1)));
        assert!(antena("001,01,FFFE,00ABC123,001234", false).is_none() && antena("", true).is_none());
        assert_eq!(leer(&json!({"location": {"lat": 19.0, "lng": -98.0}, "accuracy": 80.0})).unwrap().error, 80.0);
        assert!(leer(&json!({"error": {"code": 404}})).is_err());
    }
}
