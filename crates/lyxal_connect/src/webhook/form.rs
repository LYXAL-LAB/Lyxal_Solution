//! Corps de formulaire encodé (`application/x-www-form-urlencoded`) d'un webhook déclaré
//! `body_format: "form"` (Twilio) : paramètres lus dans l'ordre reçu (contenu signé
//! `url+sorted_params`), puis rangés en objet JSON de textes (un nom répété : liste de textes).
//! Lecture du protocole seulement : aucune valeur n'est nettoyée ni transformée au-delà du
//! décodage du format.

use serde_json::{Map, Value};

/// Paramètres au plus dans un corps de formulaire.
const MAX_PARAMS: usize = 256;

fn hex(c: u8) -> Option<u8> {
    match c {
        b'0'..=b'9' => Some(c - b'0'),
        b'a'..=b'f' => Some(c - b'a' + 10),
        b'A'..=b'F' => Some(c - b'A' + 10),
        _ => None,
    }
}

/// Texte décodé d'un nom ou d'une valeur (`+` : espace, `%XX` : octet), en UTF-8.
fn decode(part: &[u8]) -> Option<String> {
    let mut out = Vec::with_capacity(part.len());
    let mut index = 0;
    while index < part.len() {
        match part[index] {
            b'+' => out.push(b' '),
            b'%' => {
                let high = hex(*part.get(index + 1)?)?;
                let low = hex(*part.get(index + 2)?)?;
                out.push((high << 4) | low);
                index += 2;
            }
            byte => out.push(byte),
        }
        index += 1;
    }
    String::from_utf8(out).ok()
}

/// Paramètres d'un corps de formulaire, dans l'ordre reçu ; `None` : corps illisible (encodage
/// faux, texte hors UTF-8, plus de 256 paramètres). Corps vide : aucun paramètre.
pub fn parse(body: &[u8]) -> Option<Vec<(String, String)>> {
    let mut params = Vec::new();
    for pair in body.split(|byte| *byte == b'&') {
        if pair.is_empty() {
            continue;
        }
        if params.len() >= MAX_PARAMS {
            return None;
        }
        let (name, value) = match pair.iter().position(|byte| *byte == b'=') {
            Some(at) => (&pair[..at], &pair[at + 1..]),
            None => (pair, &b""[..]),
        };
        params.push((decode(name)?, decode(value)?));
    }
    Some(params)
}

/// Objet JSON des paramètres : un texte par nom, une liste de textes pour un nom répété.
pub fn object(params: &[(String, String)]) -> Value {
    let mut map = Map::new();
    for (name, value) in params {
        match map.get_mut(name) {
            None => {
                map.insert(name.clone(), Value::String(value.clone()));
            }
            Some(Value::Array(list)) => list.push(Value::String(value.clone())),
            Some(previous) => {
                let first = previous.take();
                *previous = Value::Array(vec![first, Value::String(value.clone())]);
            }
        }
    }
    Value::Object(map)
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn form_bodies_are_decoded_in_order() {
        let params =
            parse(b"To=%2B33600000000&Body=Bonjour+%C3%A0+tous&Flag&Body=2").expect("formulaire");
        assert_eq!(
            params,
            vec![
                ("To".to_string(), "+33600000000".to_string()),
                ("Body".to_string(), "Bonjour à tous".to_string()),
                ("Flag".to_string(), String::new()),
                ("Body".to_string(), "2".to_string()),
            ]
        );
        assert_eq!(
            object(&params),
            json!({ "To": "+33600000000", "Body": ["Bonjour à tous", "2"], "Flag": "" })
        );
        assert_eq!(parse(b""), Some(Vec::new()));
        assert_eq!(parse(b"a=%zz"), None);
        assert_eq!(parse(b"a=%C3"), None);
        let many = vec!["a=1"; MAX_PARAMS + 1].join("&");
        assert_eq!(parse(many.as_bytes()), None);
    }
}
