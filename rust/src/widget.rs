//! Widgets que una app ofrece al inicio y al bloqueo. La app solo entrega datos; los dibuja la Shell.
use crate::{datos, escribir, leer_json, Value, R};
use serde_json::json;

/// `app` es el nombre corto del archivo; `id`, el de la app; `v`, un objeto con un widget por clave.
pub fn poner(app: &str, id: &str, v: Value) -> R {
    let (f, n) = (datos().join("widgets").join(format!("{app}.json")), json!({"id": format!("{id}.desktop"), "v": v}));
    if leer_json(&f) == n { Ok(()) } else { escribir(&f, &n.to_string()) }
}
