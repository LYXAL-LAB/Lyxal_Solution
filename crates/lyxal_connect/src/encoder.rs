//! Encodeurs de corps nommés (décision L9) : une fonction de requête de connecteur
//! rend `body: { encoder, value }` quand le corps attendu par le service ne peut pas être
//! fabriqué en SurrealQL pur. Liste fermée ([`crate::schemes::ENCODER`]) ; ajouter un encodeur
//! demande une PR relue.
//!
//! * `mime_base64url` : message électronique (RFC 5322) fabriqué par `lettre` (en-têtes encodés,
//!   texte et HTML en `multipart/alternative`), rendu en Base64url dans un document JSON
//!   `{ raw, threadId }` (envoi par l'API Gmail, `users.messages.send`). Valeur attendue :
//!   `{ from, to, cc, bcc, reply_to, subject, text, html, thread_id }` (`to`, `cc`, `bcc` : une
//!   adresse ou une liste ; `text` ou `html` au moins). Jamais `lyxal_mail_proto` (AGPL).
//! * `multipart_related` : corps `multipart/related` (RFC 2387) d'un téléversement en une
//!   requête (Google Drive `uploadType=multipart`) : une partie JSON (métadonnées, sérialisées
//!   par Rust : SurrealQL n'a pas de sérialisation JSON), puis le contenu décodé du Base64.
//!   Valeur attendue : `{ metadata, content_base64, content_type }`. Séparation tirée par
//!   `OsRng` à chaque appel (jamais présente dans les parties).
//! * `multipart_form_data` : corps `multipart/form-data` (RFC 7578) d'un envoi de fichier par
//!   formulaire (médias de WhatsApp, fichiers de Slack…) : parties texte (`fields`, 64 au plus),
//!   puis un fichier facultatif décodé du Base64. Valeur attendue : `{ fields: { <nom>: texte },
//!   file: { field, filename, content_type, content_base64 } }`. Noms de champ et de fichier sans
//!   guillemet, barre oblique inverse ni caractère de contrôle ; séparation tirée par `OsRng`.
//! * `form_brackets` : formulaire `application/x-www-form-urlencoded` à clés imbriquées (API de
//!   Stripe, PR V1-1) : un objet JSON dont chaque membre devient un champ ; objet imbriqué en
//!   `clé[membre]`, liste en `clé[rang]` (`items[0][price]`), texte tel quel, booléen
//!   `true` / `false`, nombre en texte ; `null`, objet ou liste vides omis. 8 niveaux et
//!   4 096 champs au plus ; noms de membre sans crochet ni caractère de contrôle.

use base64::engine::general_purpose::{STANDARD_NO_PAD, URL_SAFE_NO_PAD};
use base64::Engine;
use lettre::message::header::ContentType;
use lettre::message::{Mailbox, MultiPart};
use lettre::Message;
use rand_core::{OsRng, RngCore};
use serde_json::{json, Value};

use crate::error::{ConnectError, ConnectResult, REQUEST_INVALID};

/// Destinataires au plus par champ (`to`, `cc`, `bcc`).
const MAX_RECIPIENTS: usize = 100;

/// Corps fabriqué par un encodeur.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Encoded {
    /// Type de contenu (`Content-Type`).
    pub content_type: String,
    /// Octets du corps.
    pub bytes: Vec<u8>,
}

fn invalid(detail: &str) -> ConnectError {
    ConnectError::refused(REQUEST_INVALID, format!("body.value : {detail}"))
}

/// Corps produit par l'encodeur `encoder` pour la valeur `value`.
pub fn encode(encoder: &str, value: &Value) -> ConnectResult<Encoded> {
    match encoder {
        "mime_base64url" => Ok(Encoded {
            content_type: "application/json".to_string(),
            bytes: serde_json::to_vec(&mime_base64url(value)?)
                .map_err(|_| invalid("JSON impossible"))?,
        }),
        "multipart_related" => multipart_related(value),
        "multipart_form_data" => multipart_form_data(value),
        "form_brackets" => form_brackets(value),
        _ => Err(invalid("encodeur inconnu du binaire")),
    }
}

fn mailbox(text: &str) -> ConnectResult<Mailbox> {
    text.parse::<Mailbox>()
        .map_err(|_| invalid("adresse illisible"))
}

fn mailboxes(value: Option<&Value>) -> ConnectResult<Vec<Mailbox>> {
    let list: Vec<&str> = match value {
        None | Some(Value::Null) => Vec::new(),
        Some(Value::String(one)) => vec![one.as_str()],
        Some(Value::Array(items)) => items
            .iter()
            .map(|item| {
                item.as_str()
                    .ok_or_else(|| invalid("adresse : texte attendu"))
            })
            .collect::<ConnectResult<_>>()?,
        Some(_) => return Err(invalid("adresses : texte ou liste attendus")),
    };
    if list.len() > MAX_RECIPIENTS {
        return Err(invalid("trop de destinataires"));
    }
    list.into_iter().map(mailbox).collect()
}

fn text<'a>(value: &'a Value, name: &str) -> ConnectResult<Option<&'a str>> {
    match value.get(name) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(text)) => Ok(Some(text.as_str())),
        Some(_) => Err(invalid("champ texte attendu")),
    }
}

/// Message RFC 5322 en Base64url (`{ raw, threadId }`).
pub fn mime_base64url(value: &Value) -> ConnectResult<Value> {
    if !value.is_object() {
        return Err(invalid("objet attendu"));
    }
    let from = text(value, "from")?.ok_or_else(|| invalid("from absent"))?;
    let mut builder = Message::builder()
        .from(mailbox(from)?)
        .subject(text(value, "subject")?.unwrap_or_default());
    let to = mailboxes(value.get("to"))?;
    let cc = mailboxes(value.get("cc"))?;
    let bcc = mailboxes(value.get("bcc"))?;
    if to.is_empty() && cc.is_empty() && bcc.is_empty() {
        return Err(invalid("aucun destinataire"));
    }
    for mailbox in to {
        builder = builder.to(mailbox);
    }
    for mailbox in cc {
        builder = builder.cc(mailbox);
    }
    if !bcc.is_empty() {
        // Gmail lit Bcc dans le message pour l'acheminer, puis le retire
        builder = builder.keep_bcc();
        for mailbox in bcc {
            builder = builder.bcc(mailbox);
        }
    }
    if let Some(reply_to) = text(value, "reply_to")? {
        builder = builder.reply_to(mailbox(reply_to)?);
    }
    let message = match (text(value, "text")?, text(value, "html")?) {
        (Some(plain), Some(html)) => builder.multipart(MultiPart::alternative_plain_html(
            plain.to_string(),
            html.to_string(),
        )),
        (Some(plain), None) => builder
            .header(ContentType::TEXT_PLAIN)
            .body(plain.to_string()),
        (None, Some(html)) => builder
            .header(ContentType::TEXT_HTML)
            .body(html.to_string()),
        (None, None) => return Err(invalid("text ou html attendu")),
    }
    .map_err(|_| invalid("message impossible à fabriquer"))?;
    let raw = URL_SAFE_NO_PAD.encode(message.formatted());
    let mut body = json!({ "raw": raw });
    if let Some(thread) = text(value, "thread_id")? {
        body["threadId"] = json!(thread);
    }
    Ok(body)
}

/// Type de contenu d'une partie : `type/sous-type`, caractères d'en-tête seulement.
pub(crate) fn content_type_valid(text: &str) -> bool {
    !text.is_empty()
        && text.len() <= 255
        && text.contains('/')
        && text.bytes().all(|b| (0x21..0x7f).contains(&b) || b == b' ')
}

/// Séparation d'un corps en plusieurs parties, tirée par `OsRng` (128 bits : jamais présente
/// dans les parties).
fn boundary() -> String {
    let mut drawn = [0u8; 16];
    OsRng.fill_bytes(&mut drawn);
    format!(
        "lyxal_{}",
        drawn.iter().map(|b| format!("{b:02x}")).collect::<String>()
    )
}

/// Contenu décodé du Base64 (remplissage facultatif).
fn base64_content(value: &Value) -> ConnectResult<Vec<u8>> {
    STANDARD_NO_PAD
        .decode(
            text(value, "content_base64")?
                .ok_or_else(|| invalid("content_base64 attendu"))?
                .trim_end_matches('='),
        )
        .map_err(|_| invalid("content_base64 : Base64 invalide"))
}

/// Nom d'un champ ou d'un fichier d'un formulaire : texte de 1 à 255 octets sans guillemet,
/// barre oblique inverse ni caractère de contrôle (il est écrit entre guillemets).
pub(crate) fn form_name_valid(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 255
        && !name
            .chars()
            .any(|c| c == '"' || c == '\\' || c.is_control())
}

/// Parties texte au plus d'un formulaire `multipart/form-data`.
const MAX_FORM_FIELDS: usize = 64;

/// Corps `multipart/form-data` : parties texte puis un fichier facultatif décodé du Base64.
pub fn multipart_form_data(value: &Value) -> ConnectResult<Encoded> {
    let object = value.as_object().ok_or_else(|| invalid("objet attendu"))?;
    if object.keys().any(|k| k != "fields" && k != "file") {
        return Err(invalid("clé inconnue"));
    }
    let empty = serde_json::Map::new();
    let fields = match object.get("fields") {
        None | Some(Value::Null) => &empty,
        Some(Value::Object(fields)) => fields,
        Some(_) => return Err(invalid("fields : objet attendu")),
    };
    if fields.len() > MAX_FORM_FIELDS {
        return Err(invalid("fields : trop de parties"));
    }
    let file = match object.get("file") {
        None | Some(Value::Null) => None,
        Some(file) if file.is_object() => Some(file),
        Some(_) => return Err(invalid("file : objet attendu")),
    };
    if fields.is_empty() && file.is_none() {
        return Err(invalid("aucune partie"));
    }
    let boundary = boundary();
    let mut bytes = Vec::new();
    for (name, item) in fields {
        let text = item
            .as_str()
            .ok_or_else(|| invalid("fields : textes attendus"))?;
        if !form_name_valid(name) {
            return Err(invalid("fields : nom refusé"));
        }
        bytes.extend_from_slice(
            format!("--{boundary}\r\nContent-Disposition: form-data; name=\"{name}\"\r\n\r\n")
                .as_bytes(),
        );
        bytes.extend_from_slice(text.as_bytes());
        bytes.extend_from_slice(b"\r\n");
    }
    if let Some(file) = file {
        let field = text(file, "field")?
            .filter(|n| form_name_valid(n))
            .ok_or_else(|| invalid("file.field attendu"))?;
        let filename = text(file, "filename")?
            .filter(|n| form_name_valid(n))
            .ok_or_else(|| invalid("file.filename attendu"))?;
        let content_type = text(file, "content_type")?
            .filter(|t| content_type_valid(t))
            .ok_or_else(|| invalid("file.content_type attendu"))?;
        let content = base64_content(file)?;
        bytes.extend_from_slice(
            format!(
                "--{boundary}\r\nContent-Disposition: form-data; name=\"{field}\"; filename=\"{filename}\"\r\nContent-Type: {content_type}\r\n\r\n"
            )
            .as_bytes(),
        );
        bytes.extend_from_slice(&content);
        bytes.extend_from_slice(b"\r\n");
    }
    bytes.extend_from_slice(format!("--{boundary}--\r\n").as_bytes());
    Ok(Encoded {
        content_type: format!("multipart/form-data; boundary={boundary}"),
        bytes,
    })
}

/// Niveaux d'imbrication au plus d'un formulaire `form_brackets`.
const MAX_BRACKET_DEPTH: usize = 8;
/// Champs au plus d'un formulaire `form_brackets`.
const MAX_BRACKET_FIELDS: usize = 4096;

/// Ajoute les champs de `value` sous la clé `key` (clés à crochets).
fn bracket_fields(
    key: &str,
    value: &Value,
    depth: usize,
    out: &mut Vec<(String, String)>,
) -> ConnectResult<()> {
    if depth > MAX_BRACKET_DEPTH {
        return Err(invalid("formulaire : imbrication trop profonde"));
    }
    match value {
        Value::Null => {}
        Value::Bool(flag) => out.push((key.to_string(), flag.to_string())),
        Value::Number(number) => out.push((key.to_string(), number.to_string())),
        Value::String(text) => out.push((key.to_string(), text.clone())),
        Value::Array(items) => {
            for (index, item) in items.iter().enumerate() {
                bracket_fields(&format!("{key}[{index}]"), item, depth + 1, out)?;
            }
        }
        Value::Object(members) => {
            for (name, item) in members {
                if !bracket_name_valid(name) {
                    return Err(invalid("formulaire : nom de membre refusé"));
                }
                bracket_fields(&format!("{key}[{name}]"), item, depth + 1, out)?;
            }
        }
    }
    if out.len() > MAX_BRACKET_FIELDS {
        return Err(invalid("formulaire : trop de champs"));
    }
    Ok(())
}

/// Nom d'un membre d'un formulaire à crochets : 1 à 255 octets, sans crochet ni caractère de
/// contrôle.
fn bracket_name_valid(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 255
        && !name.chars().any(|c| c == '[' || c == ']' || c.is_control())
}

/// Champs d'un formulaire à clés imbriquées, dans l'ordre des membres.
pub fn bracket_pairs(value: &Value) -> ConnectResult<Vec<(String, String)>> {
    let members = value.as_object().ok_or_else(|| invalid("objet attendu"))?;
    let mut out = Vec::new();
    for (name, item) in members {
        if !bracket_name_valid(name) {
            return Err(invalid("formulaire : nom de membre refusé"));
        }
        bracket_fields(name, item, 1, &mut out)?;
    }
    Ok(out)
}

/// Corps `application/x-www-form-urlencoded` à clés imbriquées (Stripe).
pub fn form_brackets(value: &Value) -> ConnectResult<Encoded> {
    let mut serializer = form_urlencoded::Serializer::new(String::new());
    for (name, text) in bracket_pairs(value)? {
        serializer.append_pair(&name, &text);
    }
    Ok(Encoded {
        content_type: "application/x-www-form-urlencoded".to_string(),
        bytes: serializer.finish().into_bytes(),
    })
}

/// Corps `multipart/related` : métadonnées JSON puis contenu décodé du Base64.
pub fn multipart_related(value: &Value) -> ConnectResult<Encoded> {
    let metadata = value
        .get("metadata")
        .filter(|m| m.is_object())
        .ok_or_else(|| invalid("metadata : objet attendu"))?;
    let content_type = text(value, "content_type")?
        .filter(|t| content_type_valid(t))
        .ok_or_else(|| invalid("content_type attendu"))?;
    // Remplissage facultatif (règle base64 du Core sans remplissage exigé)
    let content = base64_content(value)?;
    let json = serde_json::to_vec(metadata).map_err(|_| invalid("metadata : JSON impossible"))?;
    let boundary = boundary();
    let mut bytes = Vec::with_capacity(json.len() + content.len() + 256);
    bytes.extend_from_slice(
        format!("--{boundary}\r\nContent-Type: application/json; charset=UTF-8\r\n\r\n").as_bytes(),
    );
    bytes.extend_from_slice(&json);
    bytes.extend_from_slice(
        format!("\r\n--{boundary}\r\nContent-Type: {content_type}\r\n\r\n").as_bytes(),
    );
    bytes.extend_from_slice(&content);
    bytes.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());
    Ok(Encoded {
        content_type: format!("multipart/related; boundary={boundary}"),
        bytes,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn decoded(body: &Value) -> String {
        let raw = body["raw"].as_str().expect("raw");
        String::from_utf8(URL_SAFE_NO_PAD.decode(raw).expect("base64url")).expect("texte")
    }

    #[test]
    fn a_message_is_built_and_encoded() {
        let body = mime_base64url(&json!({
            "from": "Marie <marie@dupont.test>",
            "to": ["paul@exemple.test"],
            "bcc": "archive@dupont.test",
            "subject": "Réunion de chantier",
            "text": "Bonjour",
            "html": "<p>Bonjour</p>",
            "thread_id": "t-1"
        }))
        .expect("message");
        assert_eq!(body["threadId"], "t-1");
        let message = decoded(&body);
        assert!(
            message.contains("From: Marie <marie@dupont.test>"),
            "{message}"
        );
        assert!(message.contains("To: paul@exemple.test"));
        assert!(message.contains("Bcc: archive@dupont.test"));
        assert!(message.contains("multipart/alternative"));
        assert!(
            message.contains("Subject: =?utf-8?"),
            "sujet encodé : {message}"
        );
        let encoded = encode(
            "mime_base64url",
            &json!({ "from": "a@b.test", "to": "c@d.test", "text": "x" }),
        )
        .expect("corps");
        assert_eq!(encoded.content_type, "application/json");
        assert!(serde_json::from_slice::<Value>(&encoded.bytes).expect("JSON")["raw"].is_string());
    }

    #[test]
    fn a_related_multipart_carries_json_metadata_and_the_decoded_content() {
        let encoded = encode(
            "multipart_related",
            &json!({ "metadata": { "name": "Devis \"final\".pdf", "parents": ["d1"] }, "content_base64": "JVBERi0=", "content_type": "application/pdf" }),
        )
        .expect("corps");
        let boundary = encoded
            .content_type
            .strip_prefix("multipart/related; boundary=")
            .expect("séparation");
        assert!(boundary.starts_with("lyxal_") && boundary.len() == 38);
        let text = String::from_utf8(encoded.bytes).expect("texte");
        assert!(text.starts_with(&format!(
            "--{boundary}\r\nContent-Type: application/json; charset=UTF-8\r\n\r\n"
        )));
        assert!(text.contains(r#""name":"Devis \"final\".pdf""#), "{text}");
        assert!(text.contains("Content-Type: application/pdf\r\n\r\n%PDF-\r\n"));
        assert!(text.ends_with(&format!("--{boundary}--\r\n")));
        for value in [
            json!({ "content_base64": "AA==", "content_type": "application/pdf" }),
            json!({ "metadata": {}, "content_base64": "!!", "content_type": "application/pdf" }),
            json!({ "metadata": {}, "content_base64": "AA==", "content_type": "pdf\r\nX: 1" }),
        ] {
            assert!(encode("multipart_related", &value).is_err(), "{value}");
        }
    }

    #[test]
    fn a_form_data_body_carries_text_parts_and_the_decoded_file() {
        let encoded = encode(
            "multipart_form_data",
            &json!({ "fields": { "messaging_product": "whatsapp" }, "file": { "field": "file", "filename": "plan.pdf", "content_type": "application/pdf", "content_base64": "JVBERi0=" } }),
        )
        .expect("corps");
        let boundary = encoded
            .content_type
            .strip_prefix("multipart/form-data; boundary=")
            .expect("séparation")
            .to_string();
        let text = String::from_utf8(encoded.bytes).expect("texte");
        assert!(text.starts_with(&format!(
            "--{boundary}\r\nContent-Disposition: form-data; name=\"messaging_product\"\r\n\r\nwhatsapp\r\n"
        )));
        assert!(text.contains(
            "Content-Disposition: form-data; name=\"file\"; filename=\"plan.pdf\"\r\nContent-Type: application/pdf\r\n\r\n%PDF-\r\n"
        ));
        assert!(text.ends_with(&format!("--{boundary}--\r\n")));
        for value in [
            json!({}),
            json!({ "fields": { "a\"b": "x" } }),
            json!({ "fields": { "a": 1 } }),
            json!({ "fields": { "a": "x" }, "file": { "field": "f", "filename": "x\r\n", "content_type": "a/b", "content_base64": "AA" } }),
            json!({ "fields": { "a": "x" }, "autre": 1 }),
        ] {
            assert!(encode("multipart_form_data", &value).is_err(), "{value}");
        }
    }

    #[test]
    fn a_bracket_form_flattens_objects_and_lists() {
        let pairs = bracket_pairs(&json!({
            "customer": "cus_1",
            "metadata": { "chantier": "C-12", "lot": 3 },
            "items": [{ "price": "price_1", "quantity": 2 }],
            "expand": ["customer"],
            "off_session": true,
            "description": "",
            "absent": null,
            "empty": {}
        }))
        .expect("champs");
        let found: Vec<(&str, &str)> = pairs
            .iter()
            .map(|(k, v)| (k.as_str(), v.as_str()))
            .collect();
        assert_eq!(
            found,
            vec![
                ("customer", "cus_1"),
                ("description", ""),
                ("expand[0]", "customer"),
                ("items[0][price]", "price_1"),
                ("items[0][quantity]", "2"),
                ("metadata[chantier]", "C-12"),
                ("metadata[lot]", "3"),
                ("off_session", "true"),
            ]
        );
        let encoded =
            encode("form_brackets", &json!({ "metadata": { "a b": "é&=" } })).expect("corps");
        assert_eq!(encoded.content_type, "application/x-www-form-urlencoded");
        assert_eq!(
            String::from_utf8(encoded.bytes).expect("texte"),
            "metadata%5Ba+b%5D=%C3%A9%26%3D"
        );
        let mut deep = json!("x");
        for _ in 0..9 {
            deep = json!({ "a": deep });
        }
        for value in [
            json!("texte"),
            json!({ "a[b]": "x" }),
            json!({ "a": { "b]": "x" } }),
            deep,
        ] {
            assert!(encode("form_brackets", &value).is_err(), "{value}");
        }
        let many: serde_json::Map<String, Value> =
            (0..5000).map(|i| (format!("k{i}"), json!("v"))).collect();
        assert!(encode("form_brackets", &Value::Object(many)).is_err());
    }

    #[test]
    fn invalid_values_are_refused() {
        for value in [
            json!("texte"),
            json!({ "to": "a@b.test", "text": "x" }),
            json!({ "from": "a@b.test", "text": "x" }),
            json!({ "from": "a@b.test", "to": "pas une adresse", "text": "x" }),
            json!({ "from": "a@b.test", "to": "c@d.test" }),
        ] {
            let error = mime_base64url(&value).expect_err("refus");
            assert!(error.is_code(REQUEST_INVALID), "{value}");
        }
        assert!(encode("inconnu", &json!({})).is_err());
    }
}
