//! Proxy de cada red Wi-Fi. Se guarda con la propia red, en NetworkManager, y se aplica al conectarse: las apps que usan
//! GLib (el Navegador entre ellas) lo leen de los ajustes del sistema; las demás, de las variables con que se abren.
use crate::{bus::{self, *}, e, escribir, json, leer_json, zbus::{blocking::Connection, zvariant::OwnedObjectPath}, Value, R};
use std::{collections::HashMap, path::PathBuf, process::{Command, Stdio}};

const NM: &str = "org.freedesktop.NetworkManager";
const RUTA: &str = "/org/freedesktop/NetworkManager";
/// Nombre con que NetworkManager guarda datos ajenos en una red.
pub const CAMPO: &str = "libilos.proxy";
type Red = HashMap<String, Props>;

pub fn datos(s: &Red) -> HashMap<String, String> {
    s.get("user").and_then(|u| u.get("data")).and_then(|v| v.try_clone().ok()).and_then(|v| v.try_into().ok()).unwrap_or_default()
}
/// {"modo": "no" | "manual" | "auto", "servidor", "puerto", "excepto": [], "pac"}
pub fn de(s: &Red) -> Value {
    datos(s).get(CAMPO).and_then(|t| t.parse().ok()).filter(Value::is_object).unwrap_or_else(|| json!({"modo": "no"}))
}
/// Revisa lo escrito. Devuelve lo que se guarda.
pub fn revisar(v: &Value) -> R<Value> {
    let t = |k: &str| v[k].as_str().unwrap_or_default().trim().to_string();
    let nombre = |x: &str| !x.is_empty() && x.len() <= 253 && x.chars().all(|c| c.is_ascii_alphanumeric() || ".-_:[]".contains(c));
    match v["modo"].as_str() {
        Some("manual") => {
            let s = t("servidor");
            let s = s.trim_start_matches("http://").trim_start_matches("https://").trim_end_matches('/').to_string();
            if !nombre(&s) {
                return Err("El servidor no es válido. Ejemplo: proxy.escuela.mx o 192.168.1.10.".into());
            }
            let p = t("puerto").parse::<u16>().ok().filter(|p| *p > 0).ok_or("El puerto va de 1 a 65535. El más común es 8080.")?;
            let x: Vec<String> = t("excepto").split([',', ' ', '\n', ';']).map(str::trim).filter(|x| !x.is_empty()).map(String::from).collect();
            if let Some(m) = x.iter().find(|x| !nombre(x.trim_start_matches('*').split('/').next().unwrap_or_default())) {
                return Err(format!("«{m}» no es una dirección válida."));
            }
            Ok(json!({"modo": "manual", "servidor": s, "puerto": p, "excepto": x}))
        }
        Some("auto") => {
            let p = t("pac");
            let d = p.strip_prefix("https://").or(p.strip_prefix("http://")).unwrap_or_default();
            if !nombre(d.split(['/', ':']).next().unwrap_or_default()) || p.contains(char::is_whitespace) || p.len() > 500 {
                return Err("La dirección del archivo PAC empieza por http:// o https://.".into());
            }
            Ok(json!({"modo": "auto", "pac": p}))
        }
        _ => Ok(json!({"modo": "no"})),
    }
}
fn archivo() -> PathBuf {
    PathBuf::from(std::env::var_os("XDG_RUNTIME_DIR").unwrap_or("/tmp".into())).join("libilos-proxy.json")
}
const SIEMPRE: [&str; 3] = ["localhost", "127.0.0.0/8", "::1"];
fn excepto(v: &Value) -> Vec<String> {
    SIEMPRE.iter().map(|x| x.to_string()).chain(v["excepto"].as_array().into_iter().flatten().filter_map(|x| x.as_str().map(String::from))).collect()
}
/// Las órdenes que lo ponen en los ajustes del sistema. El modo va al final: antes, los datos no están completos.
fn ordenes(v: &Value) -> Vec<[String; 3]> {
    let o = |a: &str, k: &str, x: String| [format!("org.gnome.system.proxy{a}"), k.to_string(), x];
    let l = |x: &[String]| format!("[{}]", x.iter().map(|x| format!("'{x}'")).collect::<Vec<_>>().join(", "));
    let mut r = vec![];
    let m = match v["modo"].as_str() {
        Some("manual") => {
            for c in [".http", ".https"] {
                r.push(o(c, "host", format!("'{}'", v["servidor"].as_str().unwrap_or_default())));
                r.push(o(c, "port", v["puerto"].to_string()));
            }
            r.push(o("", "ignore-hosts", l(&excepto(v))));
            "manual"
        }
        Some("auto") => {
            r.push(o("", "autoconfig-url", format!("'{}'", v["pac"].as_str().unwrap_or_default())));
            "auto"
        }
        _ => "none",
    };
    r.push(o("", "mode", format!("'{m}'")));
    r
}
pub fn aplicar(v: &Value) -> R {
    if leer_json(&archivo()) == *v {
        return Ok(());
    }
    for [s, k, x] in ordenes(v) {
        let ok = Command::new("gsettings").args(["set", &s, &k, &x]).stdout(Stdio::null()).status().is_ok_and(|r| r.success());
        if !ok {
            return Err("El sistema no aceptó el proxy.".into());
        }
    }
    escribir(&archivo(), &v.to_string())
}
/// Lleva al sistema el proxy de la red Wi-Fi en uso; sin Wi-Fi, ninguno.
pub fn al_dia() -> R {
    let c = bus::sistema()?;
    aplicar(&en_uso(&c).unwrap_or_else(|| json!({"modo": "no"})))
}
fn en_uso(c: &Connection) -> Option<Value> {
    let d: Vec<OwnedObjectPath> = proxy(c, NM, RUTA, NM).ok()?.call("GetDevices", &()).ok()?;
    let p = d.iter().filter_map(|x| props(c, NM, x, "org.freedesktop.NetworkManager.Device").ok()).find(|p| u32_(p, "DeviceType") == 2)?;
    let a = Some(ruta(&p, "ActiveConnection")).filter(|a| a.len() > 1)?;
    let r = ruta(&props(c, NM, &a, "org.freedesktop.NetworkManager.Connection.Active").ok()?, "Connection");
    let s: Red = proxy(c, NM, &r, "org.freedesktop.NetworkManager.Settings.Connection").ok()?.call("GetSettings", &()).map_err(e).ok()?;
    Some(de(&s))
}
/// Variables para las apps que no miran los ajustes del sistema.
pub fn entorno() -> Vec<(&'static str, String)> {
    variables(&leer_json(&archivo()))
}
fn variables(v: &Value) -> Vec<(&'static str, String)> {
    if v["modo"] != "manual" {
        return vec![];
    }
    let (p, n) = (format!("http://{}:{}", v["servidor"].as_str().unwrap_or_default(), v["puerto"]), excepto(v).join(","));
    vec![("http_proxy", p.clone()), ("https_proxy", p.clone()), ("HTTP_PROXY", p.clone()), ("HTTPS_PROXY", p), ("no_proxy", n.clone()), ("NO_PROXY", n)]
}
#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn acepta_y_rechaza() {
        let m = |s: &str, p: &str, x: &str| revisar(&json!({"modo": "manual", "servidor": s, "puerto": p, "excepto": x}));
        assert_eq!(m(" http://proxy.escuela.mx/ ", "8080", "*.local, 10.0.0.0/8").unwrap(), json!({"modo": "manual", "servidor": "proxy.escuela.mx", "puerto": 8080, "excepto": ["*.local", "10.0.0.0/8"]}));
        for (s, p, x) in [("", "80", ""), ("a b", "80", ""), ("a", "0", ""), ("a", "70000", ""), ("a'; rm", "80", ""), ("a", "80", "x'y")] {
            assert!(m(s, p, x).is_err(), "{s} {p} {x}");
        }
        assert!(revisar(&json!({"modo": "auto", "pac": "http://red.mx/p.pac"})).is_ok());
        assert!(revisar(&json!({"modo": "auto", "pac": "ftp://x"})).is_err() && revisar(&json!({"modo": "auto", "pac": "https://"})).is_err());
        assert_eq!(revisar(&json!({"modo": "x"})).unwrap(), json!({"modo": "no"}));
    }
    #[test]
    fn llega_completo() {
        let v = json!({"modo": "manual", "servidor": "p", "puerto": 3128, "excepto": ["a.mx"]});
        let o = ordenes(&v);
        assert_eq!(o.last().unwrap()[2], "'manual'");
        assert!(o.iter().any(|x| x[0].ends_with(".https") && x[1] == "port" && x[2] == "3128") && o.iter().any(|x| x[2].contains("'localhost'") && x[2].contains("'a.mx'")));
        assert_eq!(ordenes(&json!({"modo": "no"})).len(), 1);
        assert_eq!(variables(&v)[0].1, "http://p:3128");
        assert!(variables(&json!({"modo": "auto"})).is_empty());
    }
}
