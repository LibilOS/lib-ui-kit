//! Alarmas del sistema (CIM-06). Las apps dejan aquí lo que debe sonar y `libilos-alarmas` lo cumple,
//! aunque la app esté cerrada. Cada app escribe solo su archivo.
use crate::{jiff, datos, escribir, leer_json, Value, R};
use serde_json::json;
use std::path::PathBuf;

pub fn carpeta() -> PathBuf {
    datos().join("alarmas")
}
/// Reemplaza las alarmas de una app. Cada una: `{id, cuando, titulo, texto, clase, sonido, repetir_min}`.
/// `cuando` son segundos desde 1970; `clase` es `alarma` (suena hasta que se atiende) o `aviso`.
pub fn poner(app: &str, v: &[Value]) -> R {
    escribir(&carpeta().join(format!("{app}.json")), &json!({"app": app, "v": v}).to_string())
}
pub fn todas() -> Vec<Value> {
    let mut v = vec![];
    for a in std::fs::read_dir(carpeta()).into_iter().flatten().flatten().filter(|a| a.path().extension().is_some_and(|x| x == "json")) {
        let j = leer_json(&a.path());
        for x in j["v"].as_array().into_iter().flatten() {
            let mut x = x.clone();
            x["app"] = j["app"].clone();
            v.push(x);
        }
    }
    v.sort_by_key(|x| x["cuando"].as_i64().unwrap_or(i64::MAX));
    v
}

/// Siguiente vez que toca `hora:minuto`. `dias` va de 1 (lunes) a 7 (domingo); vacío es la próxima vez, sin repetir.
pub fn proxima(hora: i8, minuto: i8, dias: &[i64], desde: &jiff::Zoned) -> Option<i64> {
    use jiff::ToSpan;
    (0..8).find_map(|n| {
        let d = desde.date().checked_add(n.days()).ok()?;
        if !dias.is_empty() && !dias.contains(&i64::from(d.weekday().to_monday_one_offset())) {
            return None;
        }
        // Si el cambio de horario se salta esa hora, suena en cuanto exista.
        let z = d.at(hora, minuto, 0, 0).to_zoned(desde.time_zone().clone()).ok()?;
        (z.timestamp() > desde.timestamp()).then(|| z.timestamp().as_second())
    })
}
pub fn dias(v: &Value) -> Vec<i64> {
    v.as_array().into_iter().flatten().filter_map(Value::as_i64).collect()
}

#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn calcula_la_proxima() {
        let z: jiff::Zoned = "2026-12-26T07:00:00[America/Mexico_City]".parse().unwrap(); // sábado
        let t = |s: &str| s.parse::<jiff::Zoned>().unwrap().timestamp().as_second();
        assert_eq!(proxima(7, 30, &[], &z), Some(t("2026-12-26T07:30:00[America/Mexico_City]")));
        assert_eq!(proxima(7, 0, &[], &z), Some(t("2026-12-27T07:00:00[America/Mexico_City]")));
        assert_eq!(proxima(6, 0, &[1, 2, 3, 4, 5], &z), Some(t("2026-12-28T06:00:00[America/Mexico_City]")));
        assert_eq!(proxima(7, 0, &[6], &z), Some(t("2027-01-02T07:00:00[America/Mexico_City]")));
        // En Nueva York las 2:30 del 8 de marzo no existen.
        let z: jiff::Zoned = "2026-03-07T12:00:00[America/New_York]".parse().unwrap();
        assert_eq!(proxima(2, 30, &[], &z), Some(t("2026-03-08T03:30:00[America/New_York]")));
    }
}
