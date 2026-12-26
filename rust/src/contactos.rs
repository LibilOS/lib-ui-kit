//! Agenda compartida por Contactos, Teléfono, Mensajes y Calendario.
use crate::{abrir_base, e, json, texto, Value, R};
use rusqlite::{params, Connection};

const PASOS: &[&str] = &["CREATE TABLE contacto(id INTEGER PRIMARY KEY, nombre TEXT NOT NULL, empresa TEXT NOT NULL DEFAULT '', nota TEXT NOT NULL DEFAULT '', cumple TEXT NOT NULL DEFAULT '', favorito INTEGER NOT NULL DEFAULT 0, orden TEXT NOT NULL, cambio INTEGER NOT NULL);
    CREATE TABLE dato(id INTEGER PRIMARY KEY, contacto INTEGER NOT NULL REFERENCES contacto(id) ON DELETE CASCADE, clase TEXT NOT NULL, tipo TEXT NOT NULL DEFAULT '', valor TEXT NOT NULL, clave TEXT NOT NULL DEFAULT '');
    CREATE INDEX dato_clave ON dato(clave); CREATE INDEX dato_contacto ON dato(contacto);"];

pub struct Agenda(pub Connection);
impl Agenda {
    pub fn abrir() -> R<Self> {
        abrir_base("contactos", PASOS).map(Self)
    }
    pub fn de_prueba() -> Self {
        Self(crate::preparar(Connection::open_in_memory().unwrap(), PASOS).unwrap())
    }
    pub fn lista(&self) -> R<Vec<Value>> {
        let mut q = self.0.prepare("SELECT id, nombre, empresa, nota, cumple, favorito FROM contacto ORDER BY orden").map_err(e)?;
        let mut d = self.0.prepare("SELECT clase, tipo, valor FROM dato WHERE contacto=? ORDER BY id").map_err(e)?;
        let filas = q
            .query_map([], |f| Ok(json!({"id": f.get::<_, i64>(0)?, "nombre": f.get::<_, String>(1)?, "empresa": f.get::<_, String>(2)?, "nota": f.get::<_, String>(3)?, "cumple": f.get::<_, String>(4)?, "favorito": f.get::<_, bool>(5)?})))
            .map_err(e)?;
        let mut v = vec![];
        for f in filas {
            let mut c = f.map_err(e)?;
            let x: Vec<Value> = d
                .query_map([c["id"].as_i64()], |f| Ok(json!({"clase": f.get::<_, String>(0)?, "tipo": f.get::<_, String>(1)?, "valor": f.get::<_, String>(2)?})))
                .map_err(e)?
                .collect::<Result<_, _>>()
                .map_err(e)?;
            c["datos"] = Value::Array(x);
            v.push(c);
        }
        Ok(v)
    }
    /// Crea o reemplaza un contacto y devuelve su número.
    pub fn guardar(&mut self, c: &Value) -> R<i64> {
        let s = |k: &str| c[k].as_str().unwrap_or_default().trim().to_string();
        let vacio = vec![];
        let d: Vec<&Value> = c["datos"].as_array().unwrap_or(&vacio).iter().filter(|x| !x["valor"].as_str().unwrap_or_default().trim().is_empty()).collect();
        let nombre = if s("nombre").is_empty() { if s("empresa").is_empty() { d.first().map(|x| x["valor"].as_str().unwrap_or_default().to_string()).unwrap_or_default() } else { s("empresa") } } else { s("nombre") };
        if nombre.is_empty() {
            return Err("Escribe un nombre o un número.".into());
        }
        let t = self.0.transaction().map_err(e)?;
        let id = c["id"].as_i64().filter(|x| *x > 0);
        t.execute("INSERT OR REPLACE INTO contacto(id,nombre,empresa,nota,cumple,favorito,orden,cambio) VALUES(?,?,?,?,?,?,?,?)", params![id, nombre, s("empresa"), s("nota"), s("cumple"), c["favorito"].as_bool().unwrap_or(false), texto::llano(&nombre), crate::ahora()]).map_err(e)?;
        let id = id.unwrap_or_else(|| t.last_insert_rowid());
        t.execute("DELETE FROM dato WHERE contacto=?", [id]).map_err(e)?;
        for x in d {
            let (clase, valor) = (x["clase"].as_str().unwrap_or("tel"), x["valor"].as_str().unwrap_or_default().trim());
            let clave = if clase == "tel" { texto::numero_clave(valor) } else { String::new() };
            t.execute("INSERT INTO dato(contacto,clase,tipo,valor,clave) VALUES(?,?,?,?,?)", params![id, clase, x["tipo"].as_str().unwrap_or_default(), valor, clave]).map_err(e)?;
        }
        t.commit().map_err(e)?;
        Ok(id)
    }
    pub fn borrar(&self, id: i64) -> R {
        self.0.execute("DELETE FROM contacto WHERE id=?", [id]).map_err(e).map(|_| ())
    }
    pub fn favorito(&self, id: i64, si: bool) -> R {
        self.0.execute("UPDATE contacto SET favorito=?, cambio=? WHERE id=?", params![si, crate::ahora(), id]).map_err(e).map(|_| ())
    }
    /// Nombre de quien tiene ese número, si está en la agenda.
    pub fn quien(&self, numero: &str) -> Option<(i64, String)> {
        let k = texto::numero_clave(numero);
        if k.is_empty() {
            return None;
        }
        self.0.query_row("SELECT c.id, c.nombre FROM dato d JOIN contacto c ON c.id=d.contacto WHERE d.clase='tel' AND d.clave=? ORDER BY c.id LIMIT 1", [k], |f| Ok((f.get(0)?, f.get(1)?))).ok()
    }
    pub fn a_vcard(&self, solo: Option<i64>) -> R<String> {
        let esc = |t: &str| t.replace('\\', "\\\\").replace('\n', "\\n").replace(',', "\\,").replace(';', "\\;");
        let mut s = String::new();
        for c in self.lista()? {
            if solo.is_some() && solo != c["id"].as_i64() {
                continue;
            }
            let g = |k: &str| esc(c[k].as_str().unwrap_or_default());
            s += &format!("BEGIN:VCARD\r\nVERSION:3.0\r\nFN:{0}\r\nN:;{0};;;\r\n", g("nombre"));
            for (k, p) in [("empresa", "ORG"), ("nota", "NOTE"), ("cumple", "BDAY")] {
                if !g(k).is_empty() {
                    s += &format!("{p}:{}\r\n", g(k));
                }
            }
            for d in c["datos"].as_array().into_iter().flatten() {
                let v = esc(d["valor"].as_str().unwrap_or_default());
                let tipo = match d["tipo"].as_str() {
                    Some("casa") => "HOME",
                    Some("trabajo") => "WORK",
                    _ => "CELL",
                };
                s += &match d["clase"].as_str() {
                    Some("correo") => format!("EMAIL;TYPE={}:{v}\r\n", if tipo == "CELL" { "INTERNET" } else { tipo }),
                    Some("lugar") => format!("ADR;TYPE={}:;;{v};;;;\r\n", if tipo == "CELL" { "HOME" } else { tipo }),
                    _ => format!("TEL;TYPE={tipo}:{v}\r\n"),
                };
            }
            s += "END:VCARD\r\n";
        }
        Ok(s)
    }
    /// Agrega los contactos de un archivo vCard. Los que ya están (mismo nombre y número) no se repiten.
    pub fn de_vcard(&mut self, t: &str) -> R<(usize, usize)> {
        let (mut nuevos, mut iguales) = (0, 0);
        let firma = |c: &Value| {
            let mut n: Vec<String> = c["datos"].as_array().into_iter().flatten().filter(|d| d["clase"] == "tel").map(|d| texto::numero_clave(d["valor"].as_str().unwrap_or_default())).collect();
            n.sort();
            (texto::llano(c["nombre"].as_str().unwrap_or_default().trim()), n)
        };
        let mut hay: std::collections::HashSet<_> = self.lista()?.iter().map(firma).collect();
        for c in leer_vcard(t) {
            if !hay.insert(firma(&c)) {
                iguales += 1;
            } else if self.guardar(&c).is_ok() {
                nuevos += 1;
            }
        }
        Ok((nuevos, iguales))
    }
}

fn citado(v: &str) -> String {
    let mut o = vec![];
    let b = v.as_bytes();
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'=' && i + 2 < b.len() {
            if let Ok(x) = u8::from_str_radix(&String::from_utf8_lossy(&b[i + 1..i + 3]), 16) {
                o.push(x);
                i += 3;
                continue;
            }
        }
        o.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&o).into_owned()
}

/// Separa por `;`, sin contar los que llevan `\\` delante.
fn partes(v: &str) -> Vec<String> {
    let (mut o, mut s, mut esc) = (vec![], String::new(), false);
    for c in v.chars() {
        if c == ';' && !esc {
            o.push(std::mem::take(&mut s));
        } else {
            s.push(c);
        }
        esc = c == '\\' && !esc;
    }
    o.push(s);
    o
}

pub fn leer_vcard(t: &str) -> Vec<Value> {
    // Las líneas largas continúan con un espacio al inicio; las antiguas, con «=» al final.
    let mut l: Vec<String> = vec![];
    for x in t.lines() {
        let x = x.trim_end_matches('\r');
        if (x.starts_with(' ') || x.starts_with('\t')) && !l.is_empty() {
            l.last_mut().unwrap().push_str(&x[1..]);
        } else if l.last().is_some_and(|u| u.ends_with('=') && u.to_uppercase().contains("QUOTED-PRINTABLE")) {
            let u = l.last_mut().unwrap();
            u.pop();
            u.push_str(x);
        } else {
            l.push(x.into());
        }
    }
    let limpio = |v: &str| v.replace("\\n", "\n").replace("\\N", "\n").replace("\\,", ",").replace("\\;", ";").replace("\\\\", "\\");
    let (mut v, mut c, mut d) = (vec![], json!({}), vec![]);
    for x in l {
        let Some((k, val)) = x.split_once(':') else { continue };
        let k = k.to_uppercase();
        let val = if k.contains("QUOTED-PRINTABLE") { citado(val) } else { val.to_string() };
        let nombre = k.split(';').next().unwrap_or_default().rsplit('.').next().unwrap_or_default().to_string();
        let tipo = if k.contains("WORK") { "trabajo" } else if k.contains("HOME") { "casa" } else { "celular" };
        match nombre.as_str() {
            "BEGIN" => {
                c = json!({});
                d = vec![];
            }
            "FN" => c["nombre"] = limpio(&val).into(),
            "N" if c["nombre"].as_str().unwrap_or_default().is_empty() => {
                let p: Vec<String> = partes(&val).iter().map(|x| limpio(x).trim().to_string()).collect();
                let g = |i: usize| p.get(i).cloned().unwrap_or_default();
                c["nombre"] = [g(3), g(1), g(2), g(0)].iter().filter(|x| !x.is_empty()).cloned().collect::<Vec<_>>().join(" ").into();
            }
            "ORG" => c["empresa"] = partes(&val).iter().map(|x| limpio(x)).collect::<Vec<_>>().join(" ").trim().into(),
            "NOTE" => c["nota"] = limpio(&val).into(),
            "BDAY" => {
                let n: String = val.chars().take_while(|x| *x != 'T').filter(char::is_ascii_digit).collect();
                if n.len() == 8 {
                    c["cumple"] = format!("{}-{}-{}", &n[..4], &n[4..6], &n[6..]).into();
                }
            }
            "TEL" => d.push(json!({"clase": "tel", "tipo": tipo, "valor": val.trim_start_matches("tel:")})),
            "EMAIL" => d.push(json!({"clase": "correo", "tipo": tipo, "valor": limpio(&val)})),
            "ADR" => d.push(json!({"clase": "lugar", "tipo": tipo, "valor": partes(&val).iter().map(|x| limpio(x)).filter(|x| !x.trim().is_empty()).collect::<Vec<_>>().join(", ")})),
            "END" => {
                c["datos"] = Value::Array(std::mem::take(&mut d));
                v.push(std::mem::take(&mut c));
            }
            _ => {}
        }
    }
    v
}

#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn ida_y_vuelta() {
        let mut a = Agenda::de_prueba();
        let c = json!({"nombre": "Ana Núñez", "empresa": "Taller; Sur", "cumple": "1990-04-02", "datos": [{"clase": "tel", "tipo": "celular", "valor": "+52 55 1234 5678"}, {"clase": "correo", "tipo": "trabajo", "valor": "ana@ejemplo.mx"}]});
        let id = a.guardar(&c).unwrap();
        assert_eq!(a.quien("5512345678"), Some((id, "Ana Núñez".into())));
        let t = a.a_vcard(None).unwrap();
        assert_eq!(a.de_vcard(&t).unwrap(), (0, 1));
        let mut b = Agenda::de_prueba();
        assert_eq!(b.de_vcard(&t).unwrap(), (1, 0));
        let x = &b.lista().unwrap()[0];
        assert_eq!((x["empresa"].as_str(), x["cumple"].as_str(), x["datos"].as_array().unwrap().len()), (Some("Taller; Sur"), Some("1990-04-02"), 2));
        a.borrar(id).unwrap();
        assert!(a.quien("5512345678").is_none());
        assert_eq!(a.0.query_row("SELECT count(*) FROM dato", [], |f| f.get::<_, i64>(0)).unwrap(), 0);
    }
    #[test]
    fn vcard_antiguo() {
        let v = leer_vcard("BEGIN:VCARD\nVERSION:2.1\nN;CHARSET=UTF-8;ENCODING=QUOTED-PRINTABLE:P=C3=A9rez;Jos=C3=A9\nTEL;CELL:5550001111\nEND:VCARD\n");
        assert_eq!(v[0]["nombre"], "José Pérez");
    }
    #[test]
    fn sin_nombre_usa_el_numero() {
        let mut a = Agenda::de_prueba();
        a.guardar(&json!({"datos": [{"valor": "5550001111"}]})).unwrap();
        assert_eq!(a.lista().unwrap()[0]["nombre"], "5550001111");
        assert!(a.guardar(&json!({"nombre": " "})).is_err());
    }
}
