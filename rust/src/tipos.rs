//! Tipo de un archivo según su nombre, con la tabla del sistema.
use std::{collections::HashMap, path::Path, sync::OnceLock};
pub fn tipo(p: &Path) -> String {
    static T: OnceLock<HashMap<String, String>> = OnceLock::new();
    let t = T.get_or_init(|| {
        let mut m: HashMap<String, (i32, String)> = HashMap::new();
        for l in std::fs::read_to_string("/usr/share/mime/globs2").unwrap_or_default().lines() {
            let p: Vec<&str> = l.split(':').collect();
            let (Some(peso), Some(tipo), Some(ext)) = (p.first().and_then(|x| x.parse().ok()), p.get(1), p.get(2).and_then(|g| g.strip_prefix("*."))) else { continue };
            let v = m.entry(ext.to_lowercase()).or_insert((0, String::new()));
            if v.0 < peso {
                *v = (peso, tipo.to_string());
            }
        }
        m.into_iter().map(|(k, v)| (k, v.1)).collect()
    });
    let n = p.file_name().unwrap_or_default().to_string_lossy().to_lowercase();
    // La extensión más larga manda: «copia.tar.gz».
    let mut r = n.as_str();
    while let Some((_, x)) = r.split_once('.') {
        if let Some(t) = t.get(x) {
            return t.clone();
        }
        r = x;
    }
    "application/octet-stream".into()
}
