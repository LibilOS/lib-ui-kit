//! Dónde está el teléfono, preguntando a GeoClue. Solo se consulta cuando la persona lo pide.
//! Si activó «Usar Wi-Fi y redes móviles» y el GPS tarda, se pregunta también a un servicio de Internet (`cercania`).
use crate::{bus, cercania, R};
use std::{sync::mpsc, time::{Duration, Instant}};
use zbus::zvariant::{ObjectPath, OwnedObjectPath, Value};

const D: &str = "org.freedesktop.GeoClue2";
#[derive(Clone, Copy, Debug)]
pub struct Lugar {
    pub lat: f64,
    pub lon: f64,
    /// Metros de error.
    pub error: f64,
}
/// `nivel`: siempre 8, exacta: LibilOS solo usa el GPS y GeoClue no lo enciende para menos. `avisa` recibe cada mejora; si devuelve falso, termina.
pub fn seguir(app: &str, nivel: u32, espera: Duration, avisa: impl FnMut(Lugar) -> bool) -> R {
    seguir_mientras(app, nivel, espera, || true, avisa)
}
/// Igual, y se detiene en cuanto `activo` devuelve falso, aunque todavía no haya ninguna posición.
pub fn seguir_mientras(app: &str, nivel: u32, espera: Duration, activo: impl Fn() -> bool, mut avisa: impl FnMut(Lugar) -> bool) -> R {
    // La respuesta de la persona se revisa también aquí, no solo en la ventana.
    if crate::leer_json(&crate::datos().join("permisos.json"))[format!("{app}.desktop")]["ubicacion"] != true {
        return Err("Falta el permiso de ubicación. Puedes darlo en Ajustes, Privacidad.".into());
    }
    let mal = |x: String| if x.contains("AccessDenied") { "La ubicación está desactivada en Ajustes.".to_string() } else if x.contains("ServiceUnknown") || x.contains("NameHasNoOwner") { "Falta el servicio de ubicación.".into() } else { bus::explicar(&x) };
    let c = bus::sistema()?;
    let m = bus::proxy(&c, D, "/org/freedesktop/GeoClue2/Manager", &format!("{D}.Manager"))?;
    let p: OwnedObjectPath = m.call("CreateClient", &()).map_err(|x| mal(x.to_string()))?;
    let i = format!("{D}.Client");
    bus::poner(&c, D, p.as_str(), &i, "DesktopId", Value::from(app))?;
    bus::poner(&c, D, p.as_str(), &i, "RequestedAccuracyLevel", Value::from(nivel))?;
    let k = bus::proxy(&c, D, p.as_str(), &i)?;
    k.call::<_, _, ()>("Start", &()).map_err(|x| mal(x.to_string()))?;
    let (t, mut antes) = (Instant::now(), String::new());
    let mut hubo = false;
    // Las redes cercanas solo se envían si la persona lo activó y mientras el GPS no contesta.
    let (dice, oye) = mpsc::channel();
    let (mut gps, mut proxima) = (false, Duration::from_secs(4));
    let r = loop {
        if !activo() {
            break Ok(());
        }
        if !gps && t.elapsed() >= proxima && cercania::activada() {
            proxima = t.elapsed() + Duration::from_secs(60);
            let d = dice.clone();
            std::thread::spawn(move || {
                let _ = cercania::buscar().map(|l| d.send(l));
            });
        }
        if let Ok(l) = oye.try_recv() {
            if !gps {
                hubo = true;
                if !avisa(l) {
                    break Ok(());
                }
            }
        }
        let l = bus::ruta(&bus::props(&c, D, p.as_str(), &i)?, "Location");
        if l.len() > 1 && l != antes {
            let v = bus::props(&c, D, &l, &format!("{D}.Location"))?;
            let f = |k: &str| v.get(k).and_then(|x| f64::try_from(x.clone()).ok());
            if let (Some(lat), Some(lon)) = (f("Latitude"), f("Longitude")) {
                (hubo, gps) = (true, true);
                if !avisa(Lugar { lat, lon, error: f("Accuracy").unwrap_or(0.0) }) {
                    break Ok(());
                }
            }
            antes = l;
        }
        if t.elapsed() > espera {
            break if hubo { Ok(()) } else { Err("No se pudo encontrar tu ubicación. Prueba cerca de una ventana.".into()) };
        }
        std::thread::sleep(Duration::from_millis(400));
    };
    let _ = k.call::<_, _, ()>("Stop", &());
    if let Ok(o) = ObjectPath::try_from(p.as_str()) {
        let _ = m.call::<_, _, ()>("DeleteClient", &(o,));
    }
    r
}
pub fn ahora(app: &str, nivel: u32) -> R<Lugar> {
    primera(app, nivel, Duration::from_secs(120))
}
/// La primera posición, con su propia espera. Recién encendido el teléfono, el GPS puede necesitar varios minutos.
pub fn primera(app: &str, nivel: u32, espera: Duration) -> R<Lugar> {
    let mut l = None;
    seguir(app, nivel, espera, |x| {
        l = Some(x);
        false
    })?;
    l.ok_or_else(|| "No se pudo encontrar tu ubicación.".into())
}
