//! Comparación de textos sin mayúsculas ni acentos, y teléfonos.
pub fn llano(t: &str) -> String {
    t.to_lowercase()
        .chars()
        .filter(|c| !('\u{300}'..='\u{36f}').contains(c))
        .map(|c| match c {
            'á' | 'à' | 'ä' | 'â' | 'ã' => 'a',
            'é' | 'è' | 'ë' | 'ê' => 'e',
            'í' | 'ì' | 'ï' | 'î' => 'i',
            'ó' | 'ò' | 'ö' | 'ô' | 'õ' => 'o',
            'ú' | 'ù' | 'ü' | 'û' => 'u',
            'ñ' => 'n',
            'ç' => 'c',
            c => c,
        })
        .collect()
}
/// Los últimos diez dígitos identifican un número, con o sin lada internacional.
pub fn numero_clave(n: &str) -> String {
    let d: String = n.chars().filter(char::is_ascii_digit).collect();
    d[d.len().saturating_sub(10)..].to_string()
}
/// `5512345678` se lee mejor como `55 1234 5678`.
pub fn numero_bonito(n: &str) -> String {
    let d: String = n.chars().filter(|c| c.is_ascii_digit() || *c == '+').collect();
    let (pre, resto) = match d.strip_prefix("+52") {
        Some(r) => ("+52 ", r),
        None => ("", d.as_str()),
    };
    if resto.len() != 10 || !resto.bytes().all(|b| b.is_ascii_digit()) {
        return n.trim().to_string();
    }
    // Ladas de dos dígitos: Ciudad de México, Guadalajara y Monterrey.
    if ["55", "56", "33", "81"].contains(&&resto[..2]) {
        format!("{pre}{} {} {}", &resto[..2], &resto[2..6], &resto[6..])
    } else {
        format!("{pre}{} {} {}", &resto[..3], &resto[3..6], &resto[6..])
    }
}
#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn numeros() {
        assert_eq!(numero_bonito("+525512345678"), "+52 55 1234 5678");
        assert_eq!(numero_bonito("2221234567"), "222 123 4567");
        assert_eq!(numero_bonito("*133#"), "*133#");
        assert_eq!(numero_clave("+52 1 55 1234 5678"), numero_clave("5512345678"));
        assert_eq!(numero_clave("86"), "86");
    }
    #[test]
    fn acentos() {
        assert_eq!(llano("Ángel Ñúñez"), "angel nunez");
    }
}
