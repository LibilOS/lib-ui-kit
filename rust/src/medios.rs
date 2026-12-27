//! Música, videos e imágenes: recorrer carpetas, recordar lo ya leído y hablar con los mandos del sistema.
use crate::{bus, cache, casa, e, emitir, json, preparar, Value, R};
use std::{collections::HashMap, fs, path::{Path, PathBuf}, process::Command, sync::{Mutex, OnceLock}, time::{Instant, UNIX_EPOCH}};
use zbus::zvariant;

pub const AUDIO: &[&str] = &["mp3", "ogg", "opus", "oga", "flac", "m4a", "aac", "wav", "wma", "aiff"];
pub const VIDEO: &[&str] = &["mp4", "mkv", "webm", "mov", "avi", "m4v", "3gp", "ts", "mpg", "mpeg", "ogv"];
pub const IMAGEN: &[&str] = &["jpg", "jpeg", "png", "webp", "gif", "bmp", "svg", "avif", "heic"];

pub fn es(p: &Path, tipos: &[&str]) -> bool {
    p.extension().is_some_and(|x| tipos.contains(&x.to_string_lossy().to_lowercase().as_str()))
}
/// Archivos de esos tipos: ruta, momento del último cambio en milisegundos y tamaño.
pub fn recorrer(raices: &[PathBuf], tipos: &[&str]) -> Vec<(PathBuf, i64, u64)> {
    let (mut l, mut faltan, mut vistas) = (vec![], raices.to_vec(), std::collections::HashSet::new());
    while let Some(d) = faltan.pop() {
        if !vistas.insert(d.clone()) || d.join(".nomedia").exists() {
            continue;
        }
        for x in fs::read_dir(d).into_iter().flatten().flatten() {
            let r = x.path();
            // Los enlaces no se siguen: podrían dar vueltas sin fin.
            let Ok(t) = x.file_type() else { continue };
            if x.file_name().to_string_lossy().starts_with('.') {
                continue;
            }
            if t.is_dir() {
                faltan.push(r);
            } else if t.is_file() && es(&r, tipos) {
                if let Ok(m) = x.metadata() {
                    l.push((r, m.modified().ok().and_then(|x| x.duration_since(UNIX_EPOCH).ok()).map_or(0, |x| x.as_millis() as i64), m.len()));
                }
            }
        }
    }
    l
}
/// Lee cada archivo una sola vez y recuerda el resultado hasta que cambie. `avance` recibe lo que ya hay.
pub fn indice(nombre: &str, archivos: Vec<(PathBuf, i64, u64)>, leer: impl Fn(&Path) -> Value + Sync, mut avance: impl FnMut(&[Value])) -> R<Vec<Value>> {
    let d = cache();
    fs::create_dir_all(&d).map_err(e)?;
    let c = preparar(rusqlite::Connection::open(d.join(format!("{nombre}.db"))).map_err(e)?, &["CREATE TABLE m(r TEXT PRIMARY KEY, h INTEGER, b INTEGER, v TEXT)"])?;
    let mut antes: HashMap<String, (i64, u64, String)> = c.prepare("SELECT r,h,b,v FROM m").and_then(|mut q| q.query_map([], |f| Ok((f.get(0)?, (f.get(1)?, f.get::<_, i64>(2)? as u64, f.get(3)?))))?.collect()).map_err(e)?;
    let (mut l, mut nuevos) = (vec![], vec![]);
    let junta = |r: &str, h: i64, b: u64, mut v: Value| {
        v["r"] = json!(r);
        v["h"] = json!(h / 1000);
        v["b"] = json!(b);
        v
    };
    for (p, h, b) in archivos {
        let r = p.to_string_lossy().into_owned();
        match antes.remove(&r) {
            Some((h0, b0, v)) if h0 == h && b0 == b => l.push(junta(&r, h, b, serde_json::from_str(&v).unwrap_or(json!({})))),
            _ => nuevos.push((p, r, h, b)),
        }
    }
    for r in antes.keys() {
        c.execute("DELETE FROM m WHERE r=?1", [r]).map_err(e)?;
    }
    if !nuevos.is_empty() && !l.is_empty() {
        avance(&l);
    }
    for g in nuevos.chunks(24) {
        // Cuatro a la vez: deja núcleos libres para la interfaz.
        let v: Vec<Value> = std::thread::scope(|s| {
            let leer = &leer;
            let h: Vec<_> = g.chunks(g.len().div_ceil(4)).map(|t| s.spawn(move || t.iter().map(|x| leer(&x.0)).collect::<Vec<_>>())).collect();
            h.into_iter().flat_map(|h| h.join().unwrap_or_default()).collect()
        });
        if v.len() != g.len() {
            return Err("no se pudieron leer los archivos".into());
        }
        c.execute_batch("BEGIN").map_err(e)?;
        for ((_, r, h, b), v) in g.iter().zip(v) {
            c.execute("INSERT OR REPLACE INTO m VALUES(?1,?2,?3,?4)", rusqlite::params![r, h, *b as i64, v.to_string()]).map_err(e)?;
            l.push(junta(r, *h, *b, v));
        }
        c.execute_batch("COMMIT").map_err(e)?;
        avance(&l);
    }
    Ok(l)
}
/// Nombre estable para guardar una miniatura.
pub fn huella(t: &str) -> String {
    // FNV-1a de 64 bits: basta para nombres de archivo y no cambia entre versiones.
    format!("{:016x}", t.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3)))
}
/// Datos de un video y su miniatura, con FFmpeg.
pub fn video(p: &Path) -> Value {
    let o = Command::new("ffprobe").args(["-v", "error", "-show_entries", "format=duration:stream=codec_type,codec_name,width,height:stream_side_data=rotation", "-of", "json"]).arg(p).output();
    let j: Value = o.ok().and_then(|o| serde_json::from_slice(&o.stdout).ok()).unwrap_or(Value::Null);
    let dur: f64 = j["format"]["duration"].as_str().and_then(|x| x.parse().ok()).unwrap_or(0.0);
    let s = j["streams"].as_array().into_iter().flatten().find(|x| x["codec_type"] == "video").cloned().unwrap_or(Value::Null);
    let giro = s["side_data_list"].as_array().into_iter().flatten().find_map(|x| x["rotation"].as_i64()).unwrap_or(0);
    let (mut w, mut h) = (s["width"].as_i64().unwrap_or(0), s["height"].as_i64().unwrap_or(0));
    if giro % 180 != 0 {
        std::mem::swap(&mut w, &mut h);
    }
    let m = cache().join("miniaturas").join(format!("{}.jpg", huella(&format!("{}{:?}", p.display(), fs::metadata(p).and_then(|m| m.modified()).ok()))));
    if !m.exists() && s.is_object() {
        let _ = fs::create_dir_all(m.with_file_name(""));
        let _ = Command::new("ffmpeg").args(["-v", "error", "-y", "-ss", &format!("{:.1}", (dur * 0.1).min(10.0)), "-i"]).arg(p).args(["-frames:v", "1", "-vf", "scale='min(480,iw)':-2:out_range=full,format=yuvj420p", "-q:v", "4"]).arg(&m).status();
    }
    json!({"dur": dur, "w": w, "a": h, "cod": s["codec_name"], "mini": if m.exists() { json!(m) } else { json!("") }})
}
/// Manda un archivo a la papelera: se puede recuperar en Archivos.
pub fn papelera(ruta: &str) -> R {
    let o = Command::new("gio").args(["trash", "--", ruta]).output().map_err(e)?;
    if o.status.success() { Ok(()) } else { Err(format!("No se pudo mover a la papelera: {}", String::from_utf8_lossy(&o.stderr).trim())) }
}
/// Cambia una preferencia del sistema, como el tono o el fondo.
pub fn preferir(k: &str, v: Value) -> R {
    let f = crate::config().join("shell.json");
    let mut j = crate::leer_json(&f);
    if !j.is_object() {
        j = json!({});
    }
    j[k] = v;
    crate::escribir(&f, &j.to_string())
}
pub fn corta(p: &Path) -> String {
    p.strip_prefix(casa()).map_or_else(|_| p.display().to_string(), |x| x.display().to_string())
}

// Mandos del sistema (MPRIS): panel, bloqueo y audífonos.
#[derive(Default)]
struct Suena {
    v: Value,
    desde: Option<Instant>,
}
static SUENA: Mutex<Option<Suena>> = Mutex::new(None);
static BUS: OnceLock<(zbus::blocking::Connection, String)> = OnceLock::new();
fn con<T>(f: impl FnOnce(&Suena) -> T) -> T {
    let mut g = SUENA.lock().unwrap_or_else(|x| x.into_inner());
    f(g.get_or_insert_with(Suena::default))
}
fn pide(o: &str, v: Value) {
    emitir(json!({"t": "mando", "o": o, "v": v}));
}
struct Raiz(String, String);
#[zbus::interface(name = "org.mpris.MediaPlayer2")]
impl Raiz {
    fn raise(&self) {}
    fn quit(&self) {
        pide("parar", Value::Null);
    }
    #[zbus(property)]
    fn can_quit(&self) -> bool { true }
    #[zbus(property)]
    fn can_raise(&self) -> bool { false }
    #[zbus(property)]
    fn has_track_list(&self) -> bool { false }
    #[zbus(property)]
    fn identity(&self) -> &str { &self.1 }
    #[zbus(property)]
    fn desktop_entry(&self) -> &str { &self.0 }
    #[zbus(property)]
    fn supported_uri_schemes(&self) -> Vec<String> { vec![] }
    #[zbus(property)]
    fn supported_mime_types(&self) -> Vec<String> { vec![] }
}
struct Mando;
#[zbus::interface(name = "org.mpris.MediaPlayer2.Player")]
impl Mando {
    fn next(&self) { pide("siguiente", Value::Null) }
    fn previous(&self) { pide("anterior", Value::Null) }
    fn pause(&self) { pide("pausar", Value::Null) }
    fn play(&self) { pide("reproducir", Value::Null) }
    fn play_pause(&self) { pide("alternar", Value::Null) }
    fn stop(&self) { pide("parar", Value::Null) }
    fn seek(&self, us: i64) { pide("mover", json!(us / 1000)) }
    fn set_position(&self, _pista: zvariant::ObjectPath<'_>, us: i64) { pide("ir", json!(us / 1000)) }
    fn open_uri(&self, _uri: &str) {}
    #[zbus(property)]
    fn playback_status(&self) -> String {
        con(|s| if s.v["titulo"].is_null() { "Stopped" } else if s.v["suena"] == true { "Playing" } else { "Paused" }.to_string())
    }
    #[zbus(property)]
    fn metadata(&self) -> HashMap<String, zvariant::OwnedValue> {
        con(|s| {
            let mut m = HashMap::new();
            let mut pon = |k: &str, v: zvariant::Value<'_>| {
                if let Ok(v) = v.try_to_owned() {
                    m.insert(k.to_string(), v);
                }
            };
            if s.v["titulo"].is_null() {
                return HashMap::new();
            }
            let t = |k: &str| s.v[k].as_str().unwrap_or_default().to_string();
            if let Ok(p) = zvariant::ObjectPath::try_from(format!("/org/libilos/pista/n{}", huella(&t("ruta")))) {
                pon("mpris:trackid", p.into());
            }
            pon("xesam:title", t("titulo").into());
            pon("xesam:artist", vec![t("artista")].into());
            pon("xesam:album", t("album").into());
            pon("mpris:length", (s.v["dura"].as_f64().unwrap_or(0.0) as i64 * 1000).into());
            if !t("caratula").is_empty() {
                pon("mpris:artUrl", t("caratula").into());
            }
            m
        })
    }
    #[zbus(property(emits_changed_signal = "false"))]
    fn position(&self) -> i64 {
        con(|s| (s.v["va"].as_f64().unwrap_or(0.0) as i64 + if s.v["suena"] == true { s.desde.map_or(0, |d| d.elapsed().as_millis() as i64) } else { 0 }) * 1000)
    }
    #[zbus(property)]
    fn can_go_next(&self) -> bool { con(|s| s.v["sigue"] == true) }
    #[zbus(property)]
    fn can_go_previous(&self) -> bool { con(|s| s.v["vuelve"] == true) }
    #[zbus(property)]
    fn can_play(&self) -> bool { true }
    #[zbus(property)]
    fn can_pause(&self) -> bool { true }
    #[zbus(property)]
    fn can_seek(&self) -> bool { true }
    #[zbus(property)]
    fn can_control(&self) -> bool { true }
    #[zbus(property)]
    fn rate(&self) -> f64 { 1.0 }
    #[zbus(property)]
    fn minimum_rate(&self) -> f64 { 1.0 }
    #[zbus(property)]
    fn maximum_rate(&self) -> f64 { 1.0 }
    #[zbus(property)]
    fn volume(&self) -> f64 { 1.0 }
}
/// Lo que suena: titulo, artista, album, caratula (file://), dura y va en milisegundos, suena, sigue, vuelve.
/// Los mandos llegan a la interfaz como `{"t":"mando","o":"siguiente"}`.
pub fn suena(id: &str, nombre: &str, v: &Value) -> R {
    {
        let mut g = SUENA.lock().unwrap_or_else(|x| x.into_inner());
        *g = Some(Suena { v: v.clone(), desde: Some(Instant::now()) });
    }
    if BUS.get().is_none() {
        let n = format!("org.mpris.MediaPlayer2.{}", id.rsplit('.').next().unwrap_or(id).to_lowercase());
        let c = zbus::blocking::connection::Builder::session().and_then(|b| b.serve_at("/org/mpris/MediaPlayer2", Raiz(id.into(), nombre.into()))).and_then(|b| b.serve_at("/org/mpris/MediaPlayer2", Mando)).and_then(|b| b.name(n.clone())).and_then(|b| b.build()).map_err(e)?;
        let _ = BUS.set((c, n));
        return Ok(());
    }
    let Some((c, _)) = BUS.get() else { return Ok(()) };
    let r = c.object_server().interface::<_, Mando>("/org/mpris/MediaPlayer2").map_err(e)?;
    zbus::block_on(async {
        let (m, s) = (r.get(), r.signal_emitter());
        m.playback_status_changed(s).await?;
        m.metadata_changed(s).await?;
        m.can_go_next_changed(s).await?;
        m.can_go_previous_changed(s).await
    }).map_err(e)
}
/// Mientras sea verdadero, la pantalla no se apaga sola. Se suelta también si la app se cierra.
pub fn despierta(v: bool) -> R {
    static FRENO: Mutex<Option<zvariant::OwnedFd>> = Mutex::new(None);
    let mut g = FRENO.lock().unwrap_or_else(|x| x.into_inner());
    if v && g.is_none() {
        let d = "org.freedesktop.login1";
        *g = Some(bus::proxy(&bus::sistema()?, d, "/org/freedesktop/login1", "org.freedesktop.login1.Manager")?.call("Inhibit", &("idle", "LibilOS", "Hay un video en pantalla", "block")).map_err(e)?);
    } else if !v {
        *g = None;
    }
    Ok(())
}
/// Pausa todo lo que suene en otras apps; lo usa quien necesita el altavoz.
pub fn callar_otros() -> R {
    let c = bus::sesion()?;
    let l: Vec<String> = bus::proxy(&c, "org.freedesktop.DBus", "/org/freedesktop/DBus", "org.freedesktop.DBus")?.call("ListNames", &()).map_err(e)?;
    for n in l.iter().filter(|n| n.starts_with("org.mpris.MediaPlayer2") && BUS.get().is_none_or(|b| b.1 != **n)) {
        let _ = bus::proxy(&c, n, "/org/mpris/MediaPlayer2", "org.mpris.MediaPlayer2.Player")?.call::<_, _, ()>("Pause", &());
    }
    Ok(())
}
#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn indice_recuerda_y_olvida() {
        let d = std::env::temp_dir().join(format!("indice-{}", std::process::id()));
        fs::create_dir_all(d.join("a/.oculta")).unwrap();
        for n in ["a/1.mp3", "a/2.MP3", "a/3.txt", "a/.oculta/4.mp3"] {
            fs::write(d.join(n), "x").unwrap();
        }
        std::env::set_var("XDG_CACHE_HOME", d.join("cache"));
        let n = std::sync::atomic::AtomicU32::new(0);
        let va = || indice("prueba", recorrer(&[d.join("a")], AUDIO), |_| { n.fetch_add(1, std::sync::atomic::Ordering::SeqCst); json!({"t": 1}) }, |_| {}).unwrap().len();
        assert_eq!((va(), va(), n.load(std::sync::atomic::Ordering::SeqCst)), (2, 2, 2));
        fs::remove_file(d.join("a/1.mp3")).unwrap();
        assert_eq!(va(), 1);
        fs::remove_dir_all(d).unwrap();
    }
}
