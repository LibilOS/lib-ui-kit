//! Piezas comunes de los núcleos de las apps de LibilOS.
//! Un núcleo recibe órdenes por la entrada estándar y contesta por la salida, una línea de JSON por mensaje.
pub mod alarmas;
pub mod bt;
pub mod bus;
pub mod proxy;
pub mod contactos;
pub mod medios;
pub mod texto;
pub mod tipos;
pub mod red;
mod cercania;
pub mod ubicacion;
pub mod vibra;
pub mod widget;

pub use jiff;
pub use rusqlite;
pub use serde_json::{json, Value};
pub use zbus;

use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};
use std::{env, fs};

pub type R<T = ()> = Result<T, String>;

/// Convierte cualquier error en texto.
pub fn e<E: std::fmt::Display>(x: E) -> String {
    x.to_string()
}

static SALIDA: std::sync::OnceLock<fn(Value)> = std::sync::OnceLock::new();
/// Para quien no habla por la salida estándar, como la Shell.
pub fn salida(f: fn(Value)) {
    let _ = SALIDA.set(f);
}
pub fn emitir(v: Value) {
    if let Some(f) = SALIDA.get() {
        return f(v);
    }
    let mut s = std::io::stdout().lock();
    let _ = writeln!(s, "{v}").and_then(|()| s.flush());
}
pub fn aviso(t: &str) {
    emitir(json!({"t": "aviso", "texto": t}));
}
pub fn hilo(f: impl FnOnce() + Send + 'static) {
    std::thread::spawn(f);
}

/// Atiende las órdenes una por una hasta que la app se cierra. Un fallo se muestra y no detiene el núcleo.
pub fn servir(mut f: impl FnMut(&str, &Value) -> R) {
    for l in std::io::stdin().lock().lines() {
        let Ok(l) = l else { break };
        let Ok(v) = serde_json::from_str::<Value>(&l) else { continue };
        let o = v["o"].as_str().unwrap_or_default();
        if let Err(x) = f(o, &v) {
            eprintln!("{o}: {x}");
            aviso(&explicar(&x));
        }
    }
}

/// Los errores escritos para la persona se muestran tal cual; los técnicos, no.
pub fn explicar(x: &str) -> String {
    let m = x.to_lowercase();
    if m.contains("no space left") {
        "No queda espacio en el teléfono.".into()
    } else if m.contains("permission denied") || m.contains("accessdenied") || m.contains("notauthorized") {
        "El sistema no permite este cambio.".into()
    } else if m.contains("serviceunknown") {
        "Esta función no está disponible en el equipo.".into()
    } else if x.ends_with('.') && x.starts_with(|c: char| c.is_uppercase()) && !m.contains("error") {
        x.into()
    } else {
        "No se pudo completar. Inténtalo de nuevo.".into()
    }
}

fn base(var: &str, resto: &str) -> PathBuf {
    env::var_os(var).filter(|x| !x.is_empty()).map(PathBuf::from).unwrap_or_else(|| casa().join(resto))
}
pub fn casa() -> PathBuf {
    PathBuf::from(env::var_os("HOME").unwrap_or_else(|| "/".into()))
}
/// Datos de las apps: `~/.local/share/libilos`.
pub fn datos() -> PathBuf {
    base("XDG_DATA_HOME", ".local/share").join("libilos")
}
pub fn config() -> PathBuf {
    base("XDG_CONFIG_HOME", ".config").join("libilos")
}
pub fn cache() -> PathBuf {
    base("XDG_CACHE_HOME", ".cache").join("libilos")
}
/// Carpetas del usuario: `Música`, `Imágenes`… según el idioma del equipo.
pub fn carpeta(clase: &str, defecto: &str) -> PathBuf {
    let t = fs::read_to_string(base("XDG_CONFIG_HOME", ".config").join("user-dirs.dirs")).unwrap_or_default();
    let k = format!("XDG_{clase}_DIR=");
    t.lines()
        .find_map(|l| l.trim().strip_prefix(&k))
        .map(|v| PathBuf::from(v.trim_matches('"').replace("$HOME", &casa().to_string_lossy())))
        .filter(|p| *p != casa())
        .unwrap_or_else(|| casa().join(defecto))
}

/// Escribe en un archivo aparte y lo cambia de una vez, para no dejar datos a medias.
pub fn escribir(ruta: &Path, texto: &str) -> R {
    use std::os::unix::fs::OpenOptionsExt;
    let f = || -> std::io::Result<()> {
        if let Some(d) = ruta.parent() {
            fs::create_dir_all(d)?;
        }
        let tmp = ruta.with_extension("tmp");
        let mut a = fs::OpenOptions::new().write(true).create(true).truncate(true).mode(0o600).open(&tmp)?;
        a.write_all(texto.as_bytes())?;
        a.sync_all()?;
        fs::rename(tmp, ruta)
    };
    f().map_err(e)
}
pub fn leer_json(ruta: &Path) -> Value {
    fs::read_to_string(ruta).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or(Value::Null)
}

/// Abre la base de datos de una app y aplica los cambios de estructura que falten.
/// Cada elemento de `pasos` se ejecuta una sola vez y no debe cambiarse después de publicado.
pub fn abrir_base(nombre: &str, pasos: &[&str]) -> R<rusqlite::Connection> {
    use std::os::unix::fs::PermissionsExt;
    let d = datos();
    fs::create_dir_all(&d).map_err(e)?;
    let _ = fs::set_permissions(&d, fs::Permissions::from_mode(0o700));
    let c = rusqlite::Connection::open(d.join(format!("{nombre}.db"))).map_err(e)?;
    preparar(c, pasos)
}
pub fn preparar(mut c: rusqlite::Connection, pasos: &[&str]) -> R<rusqlite::Connection> {
    c.busy_timeout(std::time::Duration::from_secs(4)).map_err(e)?;
    c.execute_batch("PRAGMA journal_mode=WAL; PRAGMA foreign_keys=ON;").map_err(e)?;
    let hechos: i64 = c.query_row("PRAGMA user_version", [], |f| f.get(0)).map_err(e)?;
    if hechos as usize > pasos.len() {
        return Err("Estos datos son de una versión más nueva de la app.".into());
    }
    for (i, p) in pasos.iter().enumerate().skip(hechos as usize) {
        let t = c.transaction().map_err(e)?;
        t.execute_batch(p).map_err(e)?;
        t.pragma_update(None, "user_version", i as i64 + 1).map_err(e)?;
        t.commit().map_err(e)?;
    }
    Ok(c)
}

/// Segundos desde 1970.
pub fn ahora() -> i64 {
    jiff::Timestamp::now().as_second()
}

#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn la_base_aplica_cada_paso_una_vez() {
        let c = preparar(rusqlite::Connection::open_in_memory().unwrap(), &["CREATE TABLE a(x)"]).unwrap();
        let c = preparar(c, &["CREATE TABLE a(x)", "CREATE TABLE b(x)"]).unwrap();
        assert_eq!(c.query_row("PRAGMA user_version", [], |f| f.get::<_, i64>(0)).unwrap(), 2);
        assert!(preparar(c, &["CREATE TABLE a(x)"]).is_err());
    }
    #[test]
    fn los_errores_tecnicos_no_se_muestran() {
        assert_eq!(explicar("Escribe un nombre."), "Escribe un nombre.");
        assert!(explicar("near \"x\": syntax error").starts_with("No se pudo"));
    }
}
