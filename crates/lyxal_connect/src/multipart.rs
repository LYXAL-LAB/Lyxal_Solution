//! Lecture d'une réponse en plusieurs parties (`output.format: "multipart"`, lot P11) : un document
//! JSON et des fichiers dans une seule réponse (étiquette de transport et ses documents douaniers).
//!
//! Le corps remis est un objet dont chaque clé est le nom d'une partie : `name` de
//! `Content-Disposition`, sinon `Content-ID` sans ses chevrons, sinon `part_<rang>`. Une partie JSON
//! est sa valeur ; toute autre est un fichier `{ size, content_type, content_base64 }`, texte
//! compris : la forme rendue ne dépend pas du contenu reçu.
//!
//! La réponse vient d'un tiers. Tout ce qui sort des bornes de la RFC 2046 ou des limites
//! ci-dessous refuse la réponse entière, sans dire quel nom ni quel type l'a fait refuser. Le corps
//! est parcouru une fois : une séparation commence par un retour chariot et n'en contient aucun
//! autre, donc deux essais de comparaison ne relisent jamais les mêmes octets.

use base64::Engine;
use serde_json::{Map, Value};

use crate::encoder::{content_type_valid, form_name_valid};
use crate::response::binary;

/// Parties au plus.
const MAX_PARTS: usize = 8;
/// En-têtes au plus d'une partie.
const MAX_PART_HEADERS: usize = 16;
/// Octets au plus des en-têtes d'une partie.
const MAX_PART_HEADER_BYTES: usize = 8 * 1024;
/// Octets au plus des fichiers d'une réponse, décodés puis comptés de nouveau sous la forme Base64
/// remise à la fonction de réponse.
const MAX_FILES_BYTES: usize = 4 * 1024 * 1024;
/// Type d'une partie qui n'en annonce aucun.
const DEFAULT_TYPE: &str = "application/octet-stream";

/// Raison d'un refus : jamais un contenu reçu.
type Refusal = &'static str;

/// Vrai si le type de contenu annonce plusieurs parties.
pub(crate) fn announced(content_type: &str) -> bool {
    content_type
        .get(..10)
        .is_some_and(|start| start.eq_ignore_ascii_case("multipart/"))
}

/// Parties d'un corps `multipart/*`, par nom.
pub(crate) fn read(body: &[u8], content_type: &str) -> Result<Value, Refusal> {
    let delimiter = delimiter(content_type)?;
    let mut parts = Map::new();
    let mut files = Budget::default();
    // Premier séparateur : au tout début, ou après un préambule ignoré
    let mut rest = match strip_delimiter(body, &delimiter[2..]) {
        Some(after) => after,
        None => next_part(body, &delimiter)?.1,
    };
    while let After::Part(content) = rest {
        if parts.len() == MAX_PARTS {
            return Err("trop de parties");
        }
        let (part, after) = next_part(content, &delimiter)?;
        let (headers, content) = split_headers(part)?;
        let headers = PartHeaders::read(headers)?;
        let name = headers.name(parts.len() + 1)?;
        let value = headers.value(content, &mut files)?;
        if parts.insert(name, value).is_some() {
            return Err("deux parties du même nom");
        }
        rest = after;
    }
    if parts.is_empty() {
        return Err("aucune partie");
    }
    Ok(Value::Object(parts))
}

/// Séparateur complet, `CRLF--<séparation>`.
fn delimiter(content_type: &str) -> Result<Vec<u8>, Refusal> {
    let (main, parameters) = parameters(content_type)?;
    if !announced(main) {
        return Err("plusieurs parties attendues");
    }
    let mut found = parameters
        .into_iter()
        .filter(|(name, _)| name == "boundary");
    let (Some((_, boundary)), None) = (found.next(), found.next()) else {
        return Err("séparation absente ou répétée");
    };
    // Caractères de la RFC 2046, §5.1.1 : jamais de retour à la ligne, jamais d'espace en fin
    let allowed = |b: u8| b.is_ascii_alphanumeric() || b"'()+_,-./:=? ".contains(&b);
    if boundary.is_empty()
        || boundary.len() > 70
        || boundary.ends_with(' ')
        || !boundary.bytes().all(allowed)
    {
        return Err("séparation hors de la RFC 2046");
    }
    Ok(format!("\r\n--{boundary}").into_bytes())
}

/// Suite d'un séparateur : une partie, ou la fin du corps.
enum After<'a> {
    Part(&'a [u8]),
    End,
}

/// Lit un séparateur au début de `bytes` : suivi de `--` (fin) ou d'une fin de ligne, espaces de
/// bourrage admis. Un texte plus long qui commence comme lui n'en est pas un.
fn strip_delimiter<'a>(bytes: &'a [u8], delimiter: &[u8]) -> Option<After<'a>> {
    let after = bytes.strip_prefix(delimiter)?;
    let (end, padded) = match after.strip_prefix(b"--") {
        Some(padded) => (true, padded),
        None => (false, after),
    };
    let blank = padded
        .iter()
        .take_while(|b| matches!(b, b' ' | b'\t'))
        .count();
    let line = &padded[blank..];
    match line.strip_prefix(b"\r\n") {
        Some(_) if end => Some(After::End),
        Some(content) => Some(After::Part(content)),
        None if end && line.is_empty() => Some(After::End),
        None => None,
    }
}

/// Octets jusqu'au prochain séparateur, et ce qui le suit. Aucun séparateur : réponse tronquée.
fn next_part<'a>(bytes: &'a [u8], delimiter: &[u8]) -> Result<(&'a [u8], After<'a>), Refusal> {
    let mut from = 0;
    while let Some(at) = bytes[from..].iter().position(|b| *b == b'\r') {
        let at = from + at;
        if let Some(after) = strip_delimiter(&bytes[at..], delimiter) {
            return Ok((&bytes[..at], after));
        }
        from = at + 1;
    }
    Err("réponse tronquée : séparateur final absent")
}

/// En-têtes et contenu d'une partie, séparés par une ligne vide.
fn split_headers(part: &[u8]) -> Result<(&[u8], &[u8]), Refusal> {
    if let Some(content) = part.strip_prefix(b"\r\n") {
        return Ok((&[], content));
    }
    let start = &part[..part.len().min(MAX_PART_HEADER_BYTES + 4)];
    match start.windows(4).position(|four| four == b"\r\n\r\n") {
        Some(at) => Ok((&part[..at], &part[at + 4..])),
        None => Err("en-têtes d'une partie illisibles ou trop longs"),
    }
}

/// En-têtes utiles d'une partie.
#[derive(Default)]
struct PartHeaders {
    content_type: Option<String>,
    disposition: Option<String>,
    id: Option<String>,
    encoding: Option<String>,
}

impl PartHeaders {
    fn read(bytes: &[u8]) -> Result<Self, Refusal> {
        let mut headers = Self::default();
        if bytes.is_empty() {
            return Ok(headers);
        }
        let text = std::str::from_utf8(bytes).map_err(|_| "en-tête d'une partie illisible")?;
        // Ligne repliée (RFC 5322) : suite de la précédente
        let mut lines: Vec<String> = Vec::new();
        for line in text.split("\r\n") {
            let full = lines.len() == MAX_PART_HEADERS;
            match lines.last_mut() {
                Some(last) if line.starts_with([' ', '\t']) => last.push_str(line),
                _ if full => return Err("trop d'en-têtes"),
                _ => lines.push(line.to_string()),
            }
        }
        for line in lines {
            let (name, value) = line
                .split_once(':')
                .ok_or("en-tête d'une partie illisible")?;
            let slot = match name.trim().to_ascii_lowercase().as_str() {
                "content-type" => &mut headers.content_type,
                "content-disposition" => &mut headers.disposition,
                "content-id" => &mut headers.id,
                "content-transfer-encoding" => &mut headers.encoding,
                _ => continue,
            };
            if slot.replace(value.trim().to_string()).is_some() {
                return Err("en-tête répété dans une partie");
            }
        }
        Ok(headers)
    }

    /// Nom de la partie, mêmes règles que les noms d'un formulaire envoyé.
    fn name(&self, rank: usize) -> Result<String, Refusal> {
        let disposition = match &self.disposition {
            Some(value) => {
                let mut names = parameters(value)?
                    .1
                    .into_iter()
                    .filter(|(name, _)| name == "name");
                let found = names.next();
                if names.next().is_some() {
                    return Err("nom d'une partie répété");
                }
                found.map(|(_, value)| value)
            }
            None => None,
        };
        let id = || {
            let id = self.id.as_deref()?;
            let bare = id.strip_prefix('<').and_then(|id| id.strip_suffix('>'));
            Some(bare.unwrap_or(id).to_string())
        };
        let name = disposition
            .or_else(id)
            .unwrap_or_else(|| format!("part_{rank}"));
        if form_name_valid(&name) {
            Ok(name)
        } else {
            Err("nom d'une partie refusé")
        }
    }

    fn value(&self, content: &[u8], files: &mut Budget) -> Result<Value, Refusal> {
        let content_type = self.content_type.as_deref().unwrap_or(DEFAULT_TYPE);
        if !content_type_valid(content_type) {
            return Err("type d'une partie refusé");
        }
        let decoded;
        let content = match self.encoding.as_deref() {
            None => content,
            // Contenu tel quel : ces trois noms disent seulement quels octets y paraissent (RFC 2045 §6.2)
            Some(name)
                if ["binary", "7bit", "8bit"]
                    .iter()
                    .any(|plain| name.eq_ignore_ascii_case(plain)) =>
            {
                content
            }
            Some(name) if name.eq_ignore_ascii_case("base64") => {
                decoded = decode_base64(content)?;
                decoded.as_slice()
            }
            Some(_) => return Err("encodage d'une partie refusé"),
        };
        let kind = content_type
            .split(';')
            .next()
            .unwrap_or_default()
            .trim()
            .to_ascii_lowercase();
        if kind == "application/json" || kind.ends_with("+json") {
            return serde_json::from_slice(content).map_err(|_| "partie JSON illisible");
        }
        files.take(content.len())?;
        Ok(binary(content, &content_type.to_ascii_lowercase()))
    }
}

/// Octets de fichiers déjà lus dans la réponse.
#[derive(Default)]
struct Budget {
    decoded: usize,
    rendered: usize,
}

impl Budget {
    fn take(&mut self, bytes: usize) -> Result<(), Refusal> {
        self.decoded = self.decoded.saturating_add(bytes);
        self.rendered = self
            .rendered
            .saturating_add(bytes.div_ceil(3).saturating_mul(4));
        if self.decoded > MAX_FILES_BYTES || self.rendered > MAX_FILES_BYTES {
            return Err("fichiers trop volumineux");
        }
        Ok(())
    }
}

/// Base64 coupé en lignes (RFC 2045), remplissage facultatif.
fn decode_base64(content: &[u8]) -> Result<Vec<u8>, Refusal> {
    let mut text: Vec<u8> = content
        .iter()
        .copied()
        .filter(|b| !matches!(b, b'\r' | b'\n' | b' ' | b'\t'))
        .collect();
    let filled = text
        .iter()
        .rposition(|b| *b != b'=')
        .map_or(0, |last| last + 1);
    if text.len() - filled > 2 {
        return Err("partie en Base64 illisible");
    }
    text.truncate(filled);
    base64::engine::general_purpose::STANDARD_NO_PAD
        .decode(text)
        .map_err(|_| "partie en Base64 illisible")
}

/// Paramètres d'un en-tête : nom en minuscules et valeur.
type Parameters = Vec<(String, String)>;

/// Valeur principale d'un en-tête et ses paramètres (`a/b; nom=valeur; nom="valeur"`), noms en
/// minuscules.
fn parameters(value: &str) -> Result<(&str, Parameters), Refusal> {
    const REFUSED: Refusal = "paramètre d'en-tête illisible";
    let (main, mut rest) = value.split_once(';').unwrap_or((value, ""));
    let mut found = Vec::new();
    loop {
        rest = rest.trim_start_matches([' ', '\t', ';']);
        if rest.is_empty() {
            return Ok((main.trim(), found));
        }
        let (name, after) = rest.split_once('=').ok_or(REFUSED)?;
        let name = name.trim().to_ascii_lowercase();
        let after = after.trim_start();
        let (text, after) = match after.strip_prefix('"') {
            Some(quoted) => quoted_text(quoted).ok_or(REFUSED)?,
            None => {
                let end = after.find(';').unwrap_or(after.len());
                (after[..end].trim().to_string(), &after[end..])
            }
        };
        if name.is_empty()
            || !(after.trim_start().is_empty() || after.trim_start().starts_with(';'))
        {
            return Err(REFUSED);
        }
        found.push((name, text));
        rest = after;
    }
}

/// Texte jusqu'au guillemet fermant, caractères échappés rendus, et la suite.
fn quoted_text(text: &str) -> Option<(String, &str)> {
    let mut out = String::new();
    let mut characters = text.char_indices();
    while let Some((at, character)) = characters.next() {
        match character {
            '"' => return Some((out, &text[at + 1..])),
            '\\' => out.push(characters.next()?.1),
            _ => out.push(character),
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::encoder::{multipart_form_data, multipart_related};
    use proptest::prelude::*;
    use serde_json::json;
    use std::time::{Duration, Instant};

    const TYPE: &str = "multipart/mixed; boundary=\"uuid:1f-2e\"";

    fn body(parts: &[&str]) -> Vec<u8> {
        let mut out = String::new();
        for part in parts {
            out.push_str("--uuid:1f-2e\r\n");
            out.push_str(part);
            out.push_str("\r\n");
        }
        (out + "--uuid:1f-2e--\r\n").into_bytes()
    }

    /// Réponse d'une étiquette de transport : un document JSON puis des fichiers.
    #[test]
    fn a_document_and_its_files_are_read_by_name() {
        let label = "Content-Type: application/octet-stream\r\nContent-Transfer-Encoding: binary\r\nContent-ID: <label>\r\n\r\n%PDF\r\n--uuid:1f-2eX\r\n\r\nfin";
        let bytes = body(&[
            "Content-Type: application/json;charset=UTF-8\r\nContent-Transfer-Encoding: binary\r\nContent-ID: <jsonInfos>\r\n\r\n{\"messages\":[{\"id\":\"0\"}]}",
            label,
            "content-type: Text/Plain\r\ncontent-disposition: form-data;\r\n name=\"cn23\"; filename=\"a\\\"b.txt\"\r\ncontent-transfer-encoding: BASE64\r\n\r\nYWJj\r\nZA==",
            "\r\nsans en-tête",
        ]);
        assert_eq!(
            read(&bytes, TYPE),
            Ok(json!({
                "jsonInfos": { "messages": [{ "id": "0" }] },
                // Un texte plus long qui commence comme la séparation reste du contenu
                "label": binary(b"%PDF\r\n--uuid:1f-2eX\r\n\r\nfin", "application/octet-stream"),
                "cn23": binary(b"abcd", "text/plain"),
                "part_4": binary("sans en-tête".as_bytes(), "application/octet-stream")
            }))
        );
        // `7bit` et `8bit` : contenu tel quel, comme `binary`, octets hors ASCII compris
        for encoding in ["7bit", "8bit", "8BIT"] {
            let part = format!("Content-Transfer-Encoding: {encoding}\r\n\r\né=41\r\n");
            assert_eq!(
                read(&body(&[&part]), TYPE),
                Ok(json!({ "part_1": binary("é=41\r\n".as_bytes(), "application/octet-stream") })),
                "{encoding}"
            );
        }
        // Préambule, bourrage et épilogue ignorés ; séparation non citée
        let mut framed = b"preambule\r\n--b  \r\n\r\nx\r\n--b--".to_vec();
        assert!(read(&framed, "Multipart/Related; type=a/b; boundary=b").is_ok());
        framed.extend_from_slice(b" \r\nepilogue\r\n--b\r\n");
        assert_eq!(
            read(&framed, "multipart/related; boundary=b"),
            Ok(json!({ "part_1": binary(b"x", "application/octet-stream") }))
        );
    }

    /// Ce que les encodeurs de requête écrivent se relit.
    #[test]
    fn what_the_encoders_write_is_read_back() {
        let form = multipart_form_data(&json!({ "fields": { "a": "1" }, "file": { "field": "f", "filename": "x.pdf", "content_type": "application/pdf", "content_base64": "JVBERg==" } })).expect("corps");
        assert_eq!(
            read(&form.bytes, &form.content_type),
            Ok(
                json!({ "a": binary(b"1", "application/octet-stream"), "f": binary(b"%PDF", "application/pdf") })
            )
        );
        let related = multipart_related(&json!({ "metadata": { "n": 1 }, "content_type": "application/pdf", "content_base64": "JVBERg==" })).expect("corps");
        assert_eq!(
            read(&related.bytes, &related.content_type),
            Ok(json!({ "part_1": { "n": 1 }, "part_2": binary(b"%PDF", "application/pdf") }))
        );
    }

    #[test]
    fn anything_out_of_bounds_refuses_the_whole_answer() {
        let one = body(&["Content-ID: <a>\r\n\r\nx"]);
        assert!(read(&one, TYPE).is_ok());
        let long = "a".repeat(71);
        for kind in [
            "application/json",
            "multipart/mixed",
            "multipart/mixed; boundary=",
            "multipart/mixed; boundary=\"uuid:1f-2e",
            "multipart/mixed; boundary=\"uuid:1f-2e \"",
            "multipart/mixed; boundary=a; boundary=uuid:1f-2e",
            "multipart/mixed; boundary=\"a\r\nb\"",
            "multipart/mixed; boundary=é",
            &format!("multipart/mixed; boundary={long}"),
        ] {
            assert!(read(&one, kind).is_err(), "{kind}");
        }
        // Réponse tronquée : à tout octet du séparateur final et avant lui
        for end in 0..one.len() - 2 {
            assert!(read(&one[..end], TYPE).is_err(), "{end}");
        }
        let headers = |count: usize| "X: y\r\n".repeat(count) + "\r\nx";
        assert!(read(&body(&[&headers(16)]), TYPE).is_ok());
        let wide = |size: usize| format!("X: {}\r\n\r\nx", "a".repeat(size - 3));
        assert!(read(&body(&[&wide(MAX_PART_HEADER_BYTES)]), TYPE).is_ok());
        for part in [
            headers(17).as_str(),
            &wide(MAX_PART_HEADER_BYTES + 1),
            "sans deux-points\r\n\r\nx",
            "Content-ID: <a>\r\nContent-ID: <b>\r\n\r\nx",
            "Content-ID: <a>",
            "Content-ID: <a\"b>\r\n\r\nx",
            "Content-ID: <>\r\n\r\nx",
            "Content-Disposition: form-data; name=\"a\"; name=\"b\"\r\n\r\nx",
            "Content-Type: pdf\r\n\r\nx",
            "Content-Type: application/json\r\n\r\n{\"a\":",
            "Content-Transfer-Encoding: quoted-printable\r\n\r\nx",
            "Content-Transfer-Encoding: x-uuencode\r\n\r\nx",
            "Content-Transfer-Encoding: base64\r\n\r\n!!",
            "Content-Transfer-Encoding: base64\r\n\r\nYQ===",
        ] {
            assert!(read(&body(&[part]), TYPE).is_err(), "{part:.60}");
        }
        assert!(read(&body(&["\r\nx"; 8]), TYPE).is_ok());
        assert!(read(&body(&["\r\nx"; 9]), TYPE).is_err());
        assert!(read(&body(&["Content-ID: <a>\r\n\r\nx"; 2]), TYPE).is_err());
        assert!(read(b"", TYPE).is_err());
        assert!(read(&body(&[]), TYPE).is_err());
    }

    /// Limite des fichiers : sur les octets décodés et sur leur forme Base64, ensemble.
    #[test]
    fn files_are_bounded_once_rendered() {
        let file = "x".repeat(MAX_FILES_BYTES / 4 - 1);
        let part = format!("\r\n{file}");
        assert!(read(&body(&[&part, &part, &part]), TYPE).is_ok());
        assert!(read(&body(&[&part, &part, &part, "\r\nxxxx"]), TYPE).is_err());
    }

    /// Entrées écrites pour ralentir la lecture : chacune en un parcours.
    #[test]
    fn hostile_answers_are_read_in_one_pass() {
        let kind = format!("multipart/mixed; boundary={}", "a".repeat(70));
        let near = format!("\r\n--{}", "a".repeat(69));
        for pattern in ["\r", "\r\n", "\r\n--", near.as_str(), "a", "\r\n\r\n"] {
            let mut bytes = format!("--{}\r\n\r\n", "a".repeat(70)).into_bytes();
            bytes.extend(pattern.bytes().cycle().take(MAX_FILES_BYTES));
            let started = Instant::now();
            assert!(read(&bytes, &kind).is_err());
            assert!(started.elapsed() < Duration::from_secs(2), "{pattern:?}");
        }
    }

    proptest! {
        /// Octets quelconques : jamais un arrêt.
        #[test]
        fn any_bytes_are_accepted_or_refused(bytes in proptest::collection::vec(any::<u8>(), 0..600), kind in "[ -~]{0,80}") {
            let _ = read(&bytes, &kind);
            let _ = read(&bytes, TYPE);
        }

        /// Fragments de la grammaire dans le désordre : jamais un arrêt, jamais plus de huit parties.
        #[test]
        fn shuffled_grammar_is_accepted_or_refused(pieces in proptest::collection::vec(prop::sample::select(vec!["--b", "\r\n", "--", "\r", "\n", " ", "Content-ID: <a>", "Content-Type: application/json", "{}", "Content-Disposition: x; name=\"", "\"", "\\", ";", "x", "é"]), 0..60)) {
            let bytes = pieces.concat().into_bytes();
            if let Ok(Value::Object(parts)) = read(&bytes, "multipart/mixed; boundary=b") {
                prop_assert!(parts.len() <= MAX_PARTS);
            }
        }

        /// Fichiers quelconques, séparations comprises : relus à l'octet près.
        #[test]
        fn files_are_read_back(files in proptest::collection::vec(proptest::collection::vec(prop::sample::select(b"\r\n-bax\0\xff".to_vec()), 0..40), 1..8), encoded in any::<bool>()) {
            let boundary = "b0undary-0123456789";
            let mut bytes = Vec::new();
            let mut expected = Map::new();
            for (rank, file) in files.iter().enumerate() {
                bytes.extend_from_slice(format!("--{boundary}\r\nContent-ID: <f{rank}>\r\n").as_bytes());
                if encoded {
                    bytes.extend_from_slice(b"Content-Transfer-Encoding: base64\r\n\r\n");
                    bytes.extend_from_slice(base64::engine::general_purpose::STANDARD.encode(file).as_bytes());
                } else {
                    bytes.extend_from_slice(b"\r\n");
                    bytes.extend_from_slice(file);
                }
                bytes.extend_from_slice(b"\r\n");
                expected.insert(format!("f{rank}"), binary(file, DEFAULT_TYPE));
            }
            bytes.extend_from_slice(format!("--{boundary}--").as_bytes());
            prop_assert_eq!(read(&bytes, &format!("multipart/mixed; boundary={boundary}")), Ok(Value::Object(expected)));
        }
    }
}
