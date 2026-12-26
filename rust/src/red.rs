//! Pedir algo por Internet. Lo hace `curl`, que Debian mantiene al día; la dirección va por la entrada
//! estándar para que no aparezca en la lista de procesos.
use crate::{e, Value, R};
use std::{io::Write, path::Path, process::{Command, Stdio}};

pub const AGENTE: &str = "linux-mobile-app/0.1";
fn pedir(url: &str, a: &[&str], cuerpo: Option<&str>) -> R<Vec<u8>> {
    if url.contains(['"', '\n', '\\']) {
        return Err("La dirección no es válida.".into());
    }
    let mut c = Command::new("curl").args(["--silent", "--fail", "--location", "--compressed", "--proto", "=https,http", "--proto-redir", "=https,http", "--connect-timeout", "12", "--user-agent", AGENTE, "--config", "-"]).args(a).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().map_err(e)?;
    if let Some(mut i) = c.stdin.take() {
        let mut t = format!("url = \"{url}\"\n");
        if let Some(b) = cuerpo {
            t += &format!("data-raw = \"{}\"\n", b.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n"));
        }
        i.write_all(t.as_bytes()).map_err(e)?;
    }
    let o = c.wait_with_output().map_err(e)?;
    match o.status.code() {
        Some(0) => Ok(o.stdout),
        Some(6 | 7) => Err("Sin conexión. Revisa el Wi-Fi o los datos móviles.".into()),
        Some(28) => Err("El servidor tardó demasiado en responder.".into()),
        Some(22) => Err("El servidor no pudo atender la petición. Prueba más tarde.".into()),
        Some(63) => Err("La respuesta es demasiado grande.".into()),
        _ => Err("No se pudo completar la conexión.".into()),
    }
}
pub fn traer(url: &str) -> R<Vec<u8>> {
    pedir(url, &["--max-time", "40", "--max-filesize", "80M"], None)
}
pub fn json(url: &str) -> R<Value> {
    serde_json::from_slice(&traer(url)?).map_err(|_| "El servidor respondió algo que no se entiende.".into())
}
/// Envía un formulario ya codificado y lee JSON.
pub fn json_con(url: &str, cuerpo: &str, tipo: &str) -> R<Value> {
    let h = format!("Content-Type: {tipo}");
    serde_json::from_slice(&pedir(url, &["--max-time", "60", "--header", &h], Some(cuerpo))?).map_err(|_| "El servidor respondió algo que no se entiende.".into())
}
/// Baja a un archivo; si se corta, no deja nada a medias.
pub fn bajar(url: &str, a: &Path) -> R {
    if let Some(d) = a.parent() {
        std::fs::create_dir_all(d).map_err(e)?;
    }
    let t = a.with_extension("parte");
    let r = pedir(url, &["--max-time", "900", "--output", &t.to_string_lossy()], None).and_then(|_| std::fs::rename(&t, a).map_err(e));
    if r.is_err() {
        let _ = std::fs::remove_file(&t);
    }
    r
}
/// Texto listo para ir en una dirección.
pub fn codificar(t: &str) -> String {
    t.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}
#[cfg(test)]
mod pruebas {
    #[test]
    fn codifica_y_rechaza() {
        assert_eq!(super::codificar("León, Gto."), "Le%C3%B3n%2C%20Gto.");
        assert!(super::traer("http://a\"\noutput = \"/tmp/x").is_err());
    }
}
