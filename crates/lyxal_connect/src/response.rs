//! Réponse remise à la fonction de réponse d'une opération : `{ status, headers, body }`.
//!
//! Forme du corps d'un succès (lot F5). Un service en maintenance, un pare-feu ou un mandataire
//! répondent parfois une page HTML en `200` : elle ne doit jamais passer pour un résultat. Le corps
//! d'une réponse `2xx` est donc du **JSON**, quel que soit le type de contenu annoncé, sauf format
//! déclaré par l'opération (`output.format`, [`ResponseFormat`]) ; sinon l'appel échoue en
//! `CONNECT_RESPONSE_INVALID`. Une réponse vide (`204`, ou `200` sans corps) n'a pas de `body`.
//!
//! Hors `2xx`, le statut dit déjà l'échec : le corps est remis tel qu'il se lit.

use base64::Engine;
use lyxal_outbound::OutboundResponse;
use serde_json::{json, Map, Value};

use crate::error::{ConnectError, ConnectResult, DEFINITION_INVALID, RESPONSE_INVALID};
use crate::redact::Redaction;

/// Formats déclarables par `output.format` (absent : JSON).
pub const FORMATS: &[&str] = &["text", "binary", "any", "raw", "multipart"];

/// Forme attendue du corps d'une réponse `2xx`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ResponseFormat {
    /// JSON, seul admis.
    #[default]
    Json,
    /// Texte (CSV, XML…), rendu en texte ; octets hors UTF-8 rendus comme un contenu binaire ;
    /// page HTML entière refusée.
    Text,
    /// Fichier, rendu `{ size, content_type, content_base64 }` : son type dit ce qu'il est.
    Binary,
    /// Contenu que le service ne décrit pas, ou qui dépend de l'appel : JSON, texte ou fichier
    /// selon le type annoncé, jamais une page HTML.
    Any,
    /// Tel que reçu, page HTML comprise : connecteur à adresse choisie seulement.
    Raw,
    /// Plusieurs parties (`multipart/*`), rendues par nom : JSON lu, fichiers comme [`Self::Binary`]
    /// ([`crate::multipart`]).
    Multipart,
}

impl ResponseFormat {
    /// Format de la déclaration d'une opération installée (`output.format`) ; un format inconnu
    /// est refusé, jamais ignoré.
    pub fn of_declaration(declaration: Option<&Value>) -> ConnectResult<Self> {
        match declaration.and_then(|d| d.pointer("/output/format")) {
            None | Some(Value::Null) => Ok(Self::Json),
            Some(value) => match value.as_str() {
                Some("text") => Ok(Self::Text),
                Some("binary") => Ok(Self::Binary),
                Some("any") => Ok(Self::Any),
                Some("raw") => Ok(Self::Raw),
                Some("multipart") => Ok(Self::Multipart),
                _ => Err(ConnectError::refused(
                    DEFINITION_INVALID,
                    "output.format illisible",
                )),
            },
        }
    }
}

/// Secrets que la déclaration d'une opération retire de sa réponse. Une déclaration illisible
/// arrête l'appel : le secret ne passe pas faute d'avoir été compris.
pub(crate) fn redaction_of(declaration: Option<&Value>) -> ConnectResult<Redaction> {
    Redaction::of_declaration(declaration)
        .map_err(|_| ConnectError::refused(DEFINITION_INVALID, "output.redact illisible"))
}

/// Contenu binaire d'une réponse : taille, type et octets en Base64.
pub(crate) fn binary(bytes: &[u8], content_type: &str) -> Value {
    json!({
        "size": bytes.len(),
        "content_type": content_type,
        "content_base64": base64::engine::general_purpose::STANDARD.encode(bytes),
    })
}

fn text_or_binary(bytes: &[u8], content_type: &str) -> Value {
    std::str::from_utf8(bytes).map_or_else(|_| binary(bytes, content_type), |text| json!(text))
}

/// Contenu lu selon le type annoncé : JSON, texte, ou fichier.
fn by_type(bytes: &[u8], content_type: &str) -> Value {
    let json_type = content_type.contains("json");
    if json_type {
        if let Ok(parsed) = serde_json::from_slice(bytes) {
            return parsed;
        }
    }
    let textual = json_type
        || content_type.is_empty()
        || content_type.starts_with("text/")
        || content_type.contains("xml");
    if textual {
        text_or_binary(bytes, content_type)
    } else {
        binary(bytes, content_type)
    }
}

/// Page HTML entière, d'après son début (un fragment HTML rendu exprès n'en est pas une).
fn is_page(bytes: &[u8]) -> bool {
    let start = &bytes[..bytes.len().min(64)];
    let start = String::from_utf8_lossy(start.trim_ascii_start()).to_ascii_lowercase();
    start.starts_with("<!doctype html") || start.starts_with("<html")
}

/// Contenu HTML : page entière, ou balises annoncées en HTML (un simple « OK » annoncé en
/// `text/html`, type par défaut de bien des serveurs, reste un texte).
fn is_html(bytes: &[u8], content_type: &str) -> bool {
    let announced =
        content_type.starts_with("text/html") || content_type.starts_with("application/xhtml");
    is_page(bytes) || (announced && bytes.trim_ascii_start().starts_with(b"<"))
}

/// Réponse remise à la fonction de réponse : `{ status, headers, body }`, en-têtes en minuscules
/// sans `set-cookie`, `retry-after` toujours en secondes (date et en-tête d'attente propre au
/// service déjà lus par le transport).
///
/// Les secrets déclarés par l'opération (`output.redact`, lot F4) sont retirés ici, avant toute
/// fonction SurrealQL. Un corps qui n'est pas du JSON lisible ne peut pas être nettoyé : il n'est
/// alors jamais remis (succès : `CONNECT_RESPONSE_INVALID` ; refus du fournisseur : le statut
/// suffit).
pub(crate) fn response_value(
    response: &OutboundResponse,
    redaction: &Redaction,
    format: ResponseFormat,
) -> ConnectResult<Value> {
    let mut headers = Map::new();
    for name in response.headers.keys() {
        let values: Vec<&str> = response
            .headers
            .get_all(name)
            .iter()
            .filter_map(|value| value.to_str().ok())
            .collect();
        headers.insert(name.as_str().to_string(), json!(values.join(", ")));
    }
    if let Some(wait) = response.retry_after {
        // Arrondi à la seconde supérieure : jamais une reprise en avance
        let seconds = wait.as_secs() + u64::from(wait.subsec_nanos() > 0);
        headers.insert("retry-after".into(), json!(seconds.to_string()));
    }
    let announced_type = response
        .headers
        .get("content-type")
        .and_then(|value| value.to_str().ok())
        .unwrap_or("");
    let mut value = Map::new();
    value.insert("status".into(), json!(response.status));
    value.insert("headers".into(), Value::Object(headers));
    let bytes = response.body_bytes();
    // Plusieurs parties attendues : un succès sans corps est une réponse tronquée
    let parts_missing =
        format == ResponseFormat::Multipart && response.is_success() && response.status != 204;
    if !bytes.is_empty() || parts_missing {
        if let Some(body) = body_value(
            bytes,
            announced_type,
            response.is_success(),
            redaction,
            format,
        )? {
            value.insert("body".into(), body);
        }
    }
    Ok(Value::Object(value))
}

fn html_refused() -> ConnectError {
    ConnectError::refused(
        RESPONSE_INVALID,
        "page HTML à la place de la réponse attendue",
    )
}

fn body_value(
    bytes: &[u8],
    announced_type: &str,
    success: bool,
    redaction: &Redaction,
    format: ResponseFormat,
) -> ConnectResult<Option<Value>> {
    // Plusieurs parties : lues de la même façon quel que soit le statut, pour que le code d'un refus
    // rendu dans une partie JSON soit lu ; un refus illisible garde son statut. Document JSON seul
    // dans un succès : le fournisseur peut y rendre un refus, lu plus bas et jugé par l'opération
    // (sans ses parties, jamais un succès pour une opération déclarée)
    let is_json = announced_type.to_ascii_lowercase().contains("json");
    if format == ResponseFormat::Multipart
        && (crate::multipart::announced(announced_type) || (success && !is_json))
    {
        return match crate::multipart::read(bytes, announced_type) {
            Ok(mut parts) => {
                redaction.apply(&mut parts);
                Ok(Some(parts))
            }
            Err(reason) if success => Err(ConnectError::refused(
                RESPONSE_INVALID,
                format!("réponse en plusieurs parties refusée : {reason}"),
            )),
            Err(_) => Ok(None),
        };
    }
    // La séparation d'un corps en plusieurs parties distingue les majuscules : le type n'est mis en
    // minuscules qu'ici
    let content_type = announced_type.to_ascii_lowercase();
    let content_type = content_type.as_str();
    // Marque d'ordre des octets (UTF-8) : certains services la placent devant leur JSON
    let document = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);
    if !redaction.is_empty() {
        return match serde_json::from_slice::<Value>(document) {
            Ok(mut parsed) => {
                redaction.apply(&mut parsed);
                Ok(Some(parsed))
            }
            Err(_) if success => Err(ConnectError::refused(
                RESPONSE_INVALID,
                "réponse illisible en JSON alors que l'opération en retire des secrets",
            )),
            Err(_) => Ok(None),
        };
    }
    if !success {
        return Ok(Some(by_type(document, content_type)));
    }
    match format {
        ResponseFormat::Json if document.trim_ascii().is_empty() => Ok(None),
        ResponseFormat::Json | ResponseFormat::Multipart => {
            serde_json::from_slice(document).map(Some).map_err(|_| {
                ConnectError::refused(
                    RESPONSE_INVALID,
                    "réponse qui n'est pas du JSON (page de maintenance, texte)",
                )
            })
        }
        ResponseFormat::Text if is_page(document) => Err(html_refused()),
        ResponseFormat::Text => Ok(Some(text_or_binary(bytes, content_type))),
        ResponseFormat::Binary => Ok(Some(binary(bytes, content_type))),
        ResponseFormat::Any if is_html(document, content_type) => Err(html_refused()),
        ResponseFormat::Any | ResponseFormat::Raw => Ok(Some(by_type(document, content_type))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lyxal_outbound::header::{HeaderMap, HeaderValue};
    use std::time::Duration;

    fn response(status: u16, kind: &'static str, body: &[u8]) -> OutboundResponse {
        let mut headers = HeaderMap::new();
        if !kind.is_empty() {
            headers.insert("content-type", HeaderValue::from_static(kind));
        }
        OutboundResponse {
            status,
            headers,
            body: Some(body.to_vec()),
            retry_after: None,
            class: None,
            outcome_unknown: false,
            attempts: 1,
        }
    }

    fn read(format: ResponseFormat, status: u16, kind: &'static str, body: &[u8]) -> Option<Value> {
        response_value(&response(status, kind, body), &Redaction::default(), format)
            .ok()
            .map(|value| value.get("body").cloned().unwrap_or(Value::Null))
    }

    const PAGE: &[u8] = b"\n<!DOCTYPE html><html><body>maintenance technique</body></html>";

    #[test]
    fn a_success_is_json_unless_the_operation_says_otherwise() {
        use ResponseFormat::{Any, Binary, Json, Raw, Text};
        // JSON, même annoncé en texte, avec une marque d'ordre des octets
        for kind in ["application/json", "text/plain", "text/html", ""] {
            assert_eq!(
                read(Json, 200, kind, b"\xEF\xBB\xBF{\"a\":1}"),
                Some(json!({ "a": 1 }))
            );
        }
        // Réponse vide ou blanche : pas de corps
        assert_eq!(read(Json, 204, "", b""), Some(Value::Null));
        assert_eq!(read(Json, 200, "text/plain", b" \n"), Some(Value::Null));
        // Page HTML, texte, XML, fichier, JSON coupé : refusés
        for (kind, body) in [
            ("text/html; charset=utf-8", PAGE),
            ("application/json", PAGE),
            ("text/plain", b"OK".as_slice()),
            ("application/xml", b"<a/>"),
            ("application/pdf", b"%PDF"),
            ("application/json", b"{\"a\":"),
        ] {
            assert_eq!(read(Json, 200, kind, body), None, "{kind}");
        }
        // Contenu non décrit : tout sauf une page HTML, reconnue à son type ou à son début
        assert_eq!(read(Any, 200, "text/plain", b"OK"), Some(json!("OK")));
        assert_eq!(read(Any, 200, "application/json", b"[1]"), Some(json!([1])));
        assert_eq!(read(Any, 200, "text/html", b"ok"), Some(json!("ok")));
        assert_eq!(read(Any, 200, "text/html", b" <h1>Maintenance</h1>"), None);
        assert_eq!(read(Any, 200, "text/plain", PAGE), None);
        assert_eq!(read(Any, 200, "", b"<HTML>"), None);
        // Formats déclarés
        assert_eq!(read(Text, 200, "text/csv", b"a,b"), Some(json!("a,b")));
        assert_eq!(read(Text, 200, "application/json", b"1"), Some(json!("1")));
        assert_eq!(
            read(Text, 200, "text/html", b"<p>a</p>"),
            Some(json!("<p>a</p>"))
        );
        assert_eq!(read(Text, 200, "text/csv", PAGE), None);
        assert_eq!(
            read(Text, 200, "text/csv", b"\xE9"),
            Some(json!({ "size": 1, "content_type": "text/csv", "content_base64": "6Q==" }))
        );
        assert_eq!(
            read(Binary, 200, "application/json", b"{}"),
            Some(
                json!({ "size": 2, "content_type": "application/json", "content_base64": "e30=" })
            )
        );
        assert!(read(Raw, 200, "text/html", PAGE).is_some());
        // Hors 2xx : le statut parle, le corps est remis tel qu'il se lit
        assert!(read(Json, 503, "text/html", PAGE).is_some());
    }

    /// Étiquette et document JSON : secret retiré de la partie JSON ; refus lu dans la même forme ;
    /// une autre forme de succès, ou un succès sans corps, refusée.
    #[test]
    fn several_parts_are_read_whatever_the_status() {
        const KIND: &str = "multipart/mixed; boundary=Bx";
        const PARTS: &[u8] = b"--Bx\r\nContent-Type: application/json\r\nContent-ID: <infos>\r\n\r\n{\"id\":\"30000\",\"cle\":\"x\"}\r\n--Bx\r\nContent-ID: <label>\r\n\r\n%PDF\r\n--Bx--\r\n";
        let redaction =
            redaction_of(Some(&json!({ "output": { "redact": ["cle"] } }))).expect("retraits");
        let read = |status: u16, kind: &'static str, body: &[u8]| {
            response_value(
                &response(status, kind, body),
                &redaction,
                ResponseFormat::Multipart,
            )
            .map(|value| value.get("body").cloned())
        };
        for status in [200, 400, 500] {
            let body = read(status, KIND, PARTS).ok().flatten().expect("parties");
            assert_eq!(body["infos"], json!({ "id": "30000" }), "{status}");
            assert_eq!(body["label"]["content_base64"], "JVBERg==");
        }
        // JSON simple lu à tout statut (un refus peut être rendu dans un 200) ; refus illisible : le
        // statut suffit
        for status in [200, 400] {
            assert_eq!(
                read(status, "application/json", b"{\"id\":1,\"cle\":2}").ok(),
                Some(Some(json!({ "id": 1 })))
            );
        }
        assert_eq!(read(500, KIND, &PARTS[..40]).ok(), Some(None));
        assert_eq!(read(503, "text/html", PAGE).ok(), Some(None));
        for (kind, body) in [
            (KIND, &PARTS[..PARTS.len() - 6]),
            ("application/json", b"{".as_slice()),
            ("application/json", b""),
            ("text/plain", b"{}"),
            ("text/html", PAGE),
            (KIND, b""),
        ] {
            assert!(read(200, kind, body).is_err(), "{kind}");
        }
    }

    #[test]
    fn the_wait_is_given_in_whole_seconds() {
        let mut limited = response(429, "", b"");
        limited.headers.insert(
            "retry-after",
            HeaderValue::from_static("Sun, 06 Nov 1994 08:49:37 GMT"),
        );
        limited.retry_after = Some(Duration::from_millis(1200));
        let value = response_value(&limited, &Redaction::default(), ResponseFormat::Json);
        assert_eq!(
            value
                .ok()
                .and_then(|v| v.pointer("/headers/retry-after").cloned()),
            Some(json!("2"))
        );
    }

    #[test]
    fn a_format_is_read_from_the_declaration() {
        let of = |value: Value| ResponseFormat::of_declaration(Some(&value)).ok();
        assert_eq!(of(json!({})), Some(ResponseFormat::Json));
        assert_eq!(
            of(json!({ "output": { "format": "any" } })),
            Some(ResponseFormat::Any)
        );
        assert_eq!(of(json!({ "output": { "format": "html" } })), None);
        for name in FORMATS {
            assert!(of(json!({ "output": { "format": name } })).is_some());
        }
    }
}
