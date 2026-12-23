//! Signature HTTP de chaque requête (lot M3 du plan des connecteurs, décision L50) : schéma
//! `rsa-sha256` du brouillon « Signing HTTP Messages » (draft-cavage-http-signatures), tel que
//! l'exigent des API bancaires (Fintecture). La signature (RSASSA-PKCS1-v1_5 SHA-256) est
//! calculée par `lyxal_crypto::RsaSigningKey::sign_rs256` et l'empreinte du corps par
//! `lyxal_crypto::sha256` : **aucune primitive propre ici**.
//!
//! La signature s'ajoute à l'authentification de la requête ([`crate::Auth`] : le jeton) ; elle
//! est calculée par le client à **chaque essai**, jamais gardée :
//!
//! * `Date` : date HTTP de l'essai ;
//! * `Digest` : `SHA-256=` puis l'empreinte en Base64 des octets envoyés, **quand la requête a
//!   un corps** ;
//! * identifiant de requête (en-tête choisi par l'appelant, `x-request-id`) : UUID version 4
//!   tiré par le générateur du système à la construction, le même à chaque essai ;
//! * `Signature` : `keyId`, `algorithm="rsa-sha256"`, `headers` (composants signés, dans
//!   l'ordre) et `signature` (Base64).
//!
//! Chaîne signée, une ligne par composant, sans retour à la ligne final :
//!
//! ```text
//! (request-target): post /v1/notes?lang=fr
//! date: Sun, 05 Jan 2014 21:31:40 GMT
//! digest: SHA-256=X48E9qOokqqrvdts8nOJRJN3OWDUoyWxBf7kbu9DBPE=
//! x-request-id: 1f8b6d2e-5c0a-4a53-9f3e-0d2c4b6a8e10
//! ```
//!
//! `(request-target)` est lu sur l'adresse réellement envoyée (méthode en minuscules, chemin
//! et paramètres).

use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use lyxal_crypto::{sha256, RsaSigningKey};
use rand_core::{OsRng, RngCore};
use reqwest::header::{HeaderName, HeaderValue, DATE};
use reqwest::{Method, Url};
use std::fmt;

use super::clock::http_date;
use crate::error::OutboundError;

/// Algorithme annoncé (`algorithm` de l'en-tête `Signature`).
pub const ALGORITHM: &str = "rsa-sha256";
/// En-têtes que la signature pose toujours ou selon le corps, en plus de l'en-tête de
/// l'identifiant de requête : un appelant les refuse aux requêtes qu'il ne compose pas lui-même.
pub const SIGNATURE_HEADERS: &[&str] = &["signature", "digest", "date"];
/// Octets au plus de l'identifiant de la clé (`keyId`).
pub const MAX_KEY_ID_BYTES: usize = 512;

/// Signature HTTP `rsa-sha256` d'une requête : clé privée de l'application, identifiant de la
/// clé chez le service et identifiant de requête de l'appel.
pub struct HttpSignature<'a> {
    key: &'a RsaSigningKey,
    key_id: &'a str,
    request_id: Option<(HeaderName, HeaderValue)>,
}

impl fmt::Debug for HttpSignature<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("HttpSignature([REDACTED])")
    }
}

/// UUID version 4 (RFC 9562) tiré par le générateur du système.
fn uuid_v4() -> Result<String, OutboundError> {
    let mut bytes = [0u8; 16];
    OsRng
        .try_fill_bytes(&mut bytes)
        .map_err(|_| OutboundError::invalid("générateur aléatoire indisponible"))?;
    bytes[6] = (bytes[6] & 0x0f) | 0x40;
    bytes[8] = (bytes[8] & 0x3f) | 0x80;
    let hex: String = bytes.iter().map(|byte| format!("{byte:02x}")).collect();
    Ok(format!(
        "{}-{}-{}-{}-{}",
        &hex[..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..]
    ))
}

/// Chaîne signée : une ligne `nom: valeur` par composant, dans l'ordre, sans retour final.
fn signing_string(components: &[(&str, &str)]) -> String {
    components
        .iter()
        .map(|(name, value)| format!("{name}: {value}"))
        .collect::<Vec<_>>()
        .join("\n")
}

/// Valeur de `(request-target)` : méthode en minuscules, chemin et paramètres de l'adresse
/// envoyée.
fn request_target(method: &Method, url: &Url) -> String {
    let method = method.as_str().to_ascii_lowercase();
    match url.query() {
        Some(query) => format!("{method} {}?{query}", url.path()),
        None => format!("{method} {}", url.path()),
    }
}

/// Valeur de l'en-tête `Digest` du corps `body` (RFC 3230, algorithme `SHA-256`).
fn digest(body: &[u8]) -> String {
    format!("SHA-256={}", STANDARD.encode(sha256(body)))
}

impl<'a> HttpSignature<'a> {
    /// Signature `rsa-sha256` par `key`, annoncée sous l'identifiant `key_id` (1 à 512
    /// caractères ASCII visibles, sans guillemet ni barre oblique inverse). `request_id_header` :
    /// en-tête d'un identifiant de requête (UUID version 4 tiré ici par `OsRng`, signé et envoyé
    /// à chaque essai) ; jamais l'un de [`SIGNATURE_HEADERS`]. Identifiant hors forme :
    /// `Failure::Credentials` ; en-tête refusé ou générateur indisponible : `Failure::Invalid`.
    pub fn rsa_sha256(
        key: &'a RsaSigningKey,
        key_id: &'a str,
        request_id_header: Option<HeaderName>,
    ) -> Result<Self, OutboundError> {
        let valid = !key_id.is_empty()
            && key_id.len() <= MAX_KEY_ID_BYTES
            && key_id
                .bytes()
                .all(|byte| (0x21..0x7f).contains(&byte) && byte != b'"' && byte != b'\\');
        if !valid {
            return Err(OutboundError::credentials(
                "identifiant de la clé de signature hors forme",
            ));
        }
        let request_id = match request_id_header {
            Some(name) if SIGNATURE_HEADERS.contains(&name.as_str()) => {
                return Err(OutboundError::invalid(
                    "en-tête de l'identifiant de requête réservé à la signature",
                ));
            }
            Some(name) => {
                let value = HeaderValue::from_str(&uuid_v4()?)
                    .map_err(|_| OutboundError::invalid("identifiant de requête"))?;
                Some((name, value))
            }
            None => None,
        };
        Ok(Self {
            key,
            key_id,
            request_id,
        })
    }

    /// Signe la requête `method` vers `url`, de corps `body` (`None` : requête sans corps, sans
    /// `Digest`), à l'heure `unix` (secondes) : rend les en-têtes à poser (`date`, `digest` s'il
    /// y a un corps, identifiant de requête, `signature`). Signature impossible :
    /// `Failure::Credentials`.
    pub fn sign(
        &self,
        method: &Method,
        url: &Url,
        body: Option<&[u8]>,
        unix: i64,
    ) -> Result<Vec<(HeaderName, HeaderValue)>, OutboundError> {
        let target = request_target(method, url);
        let date = http_date(unix);
        let digest = body.map(digest);
        let request_id = match &self.request_id {
            Some((name, value)) => Some((
                name.as_str(),
                value
                    .to_str()
                    .map_err(|_| OutboundError::invalid("identifiant de requête"))?,
            )),
            None => None,
        };
        let mut components: Vec<(&str, &str)> =
            vec![("(request-target)", &target), ("date", &date)];
        if let Some(digest) = &digest {
            components.push(("digest", digest));
        }
        if let Some(request_id) = request_id {
            components.push(request_id);
        }
        let signature = self
            .key
            .sign_rs256(signing_string(&components).as_bytes())
            .map_err(|_| OutboundError::credentials("signature de la requête impossible"))?;
        let names = components
            .iter()
            .map(|(name, _)| *name)
            .collect::<Vec<_>>()
            .join(" ");
        let header = format!(
            "keyId=\"{}\",algorithm=\"{ALGORITHM}\",headers=\"{names}\",signature=\"{}\"",
            self.key_id,
            STANDARD.encode(signature)
        );
        let value = |text: &str| {
            HeaderValue::from_str(text).map_err(|_| OutboundError::invalid("en-tête de signature"))
        };
        let mut headers = vec![(DATE, value(&date)?)];
        if let Some(digest) = &digest {
            headers.push((HeaderName::from_static("digest"), value(digest)?));
        }
        if let Some((name, id)) = &self.request_id {
            headers.push((name.clone(), id.clone()));
        }
        headers.push((HeaderName::from_static("signature"), value(&header)?));
        Ok(headers)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lyxal_crypto::RsaModulusBits;

    /// 2014-01-05T21:31:40Z : date des exemples du brouillon.
    const AT: i64 = 1_388_957_500;

    fn header<'h>(headers: &'h [(HeaderName, HeaderValue)], name: &str) -> Option<&'h str> {
        headers
            .iter()
            .find(|(found, _)| found.as_str() == name)
            .map(|(_, value)| value.to_str().expect("texte"))
    }

    /// Champs `nom="valeur"` de l'en-tête `Signature`.
    fn fields(signature: &str) -> std::collections::HashMap<&str, &str> {
        signature
            .split(',')
            .map(|field| {
                let (name, value) = field.split_once('=').expect("champ");
                (name, value.trim_matches('"'))
            })
            .collect()
    }

    #[test]
    fn the_signing_string_follows_the_draft() {
        // Requête d'exemple du brouillon (annexe C) : cible, date et empreinte du corps
        let url = Url::parse("https://example.com/foo?param=value&pet=dog").expect("adresse");
        assert_eq!(
            request_target(&Method::POST, &url),
            "post /foo?param=value&pet=dog"
        );
        assert_eq!(
            digest(br#"{"hello": "world"}"#),
            "SHA-256=X48E9qOokqqrvdts8nOJRJN3OWDUoyWxBf7kbu9DBPE="
        );
        assert_eq!(
            signing_string(&[
                ("(request-target)", "post /foo?param=value&pet=dog"),
                ("date", "Sun, 05 Jan 2014 21:31:40 GMT"),
                (
                    "digest",
                    "SHA-256=X48E9qOokqqrvdts8nOJRJN3OWDUoyWxBf7kbu9DBPE="
                ),
            ]),
            "(request-target): post /foo?param=value&pet=dog\n\
             date: Sun, 05 Jan 2014 21:31:40 GMT\n\
             digest: SHA-256=X48E9qOokqqrvdts8nOJRJN3OWDUoyWxBf7kbu9DBPE="
        );
        let bare = Url::parse("https://example.com").expect("adresse");
        assert_eq!(request_target(&Method::GET, &bare), "get /");
    }

    #[test]
    fn a_request_with_a_body_is_signed_and_verified_by_the_public_key() {
        let key = RsaSigningKey::generate(RsaModulusBits::Rsa2048).expect("clé");
        let signature = HttpSignature::rsa_sha256(
            &key,
            "app-essai",
            Some(HeaderName::from_static("x-request-id")),
        )
        .expect("signature");
        let url = Url::parse("https://api.exemple.test/v1/notes?lang=fr").expect("adresse");
        let body = br#"{"text":"bonjour"}"#;
        let headers = signature
            .sign(&Method::POST, &url, Some(body), AT)
            .expect("signée");
        let names: Vec<&str> = headers.iter().map(|(name, _)| name.as_str()).collect();
        assert_eq!(names, ["date", "digest", "x-request-id", "signature"]);
        let date = header(&headers, "date").expect("date");
        assert_eq!(date, "Sun, 05 Jan 2014 21:31:40 GMT");
        let digest = header(&headers, "digest").expect("empreinte");
        assert_eq!(digest, format!("SHA-256={}", STANDARD.encode(sha256(body))));
        // UUID version 4
        let id = header(&headers, "x-request-id").expect("identifiant");
        assert_eq!(id.len(), 36);
        assert_eq!(id.as_bytes()[14], b'4');
        assert!(matches!(id.as_bytes()[19], b'8' | b'9' | b'a' | b'b'));
        assert!(id
            .bytes()
            .all(|b| b == b'-' || b.is_ascii_digit() || (b'a'..=b'f').contains(&b)));
        let found = fields(header(&headers, "signature").expect("signature"));
        assert_eq!(found["keyId"], "app-essai");
        assert_eq!(found["algorithm"], "rsa-sha256");
        assert_eq!(
            found["headers"],
            "(request-target) date digest x-request-id"
        );
        let signed = format!(
            "(request-target): post /v1/notes?lang=fr\ndate: {date}\ndigest: {digest}\nx-request-id: {id}"
        );
        let bytes = STANDARD.decode(found["signature"]).expect("Base64");
        assert!(key
            .public_key()
            .verify_rs256(signed.as_bytes(), &bytes)
            .expect("vérification"));
        // Un autre corps, une autre heure ou une autre adresse : la signature ne vaut plus
        for other in [
            signed.replace("bonjour", "x").replace("lang=fr", "lang=en"),
            signed.replace("21:31:40", "21:31:41"),
            signed.replace("post", "put"),
        ] {
            assert!(!key
                .public_key()
                .verify_rs256(other.as_bytes(), &bytes)
                .expect("vérification"));
        }
        // Le même identifiant de requête à chaque essai, une signature neuve par heure
        let again = signature
            .sign(&Method::POST, &url, Some(body), AT + 1)
            .expect("signée");
        assert_eq!(header(&again, "x-request-id"), Some(id));
        assert_ne!(header(&again, "signature"), header(&headers, "signature"));
        assert!(!format!("{signature:?}").contains("app-essai"));
    }

    #[test]
    fn a_request_without_a_body_or_request_id_signs_its_target_and_date() {
        let key = RsaSigningKey::generate(RsaModulusBits::Rsa2048).expect("clé");
        let signature = HttpSignature::rsa_sha256(&key, "app-essai", None).expect("signature");
        let url = Url::parse("https://api.exemple.test/v1/me").expect("adresse");
        let headers = signature
            .sign(&Method::GET, &url, None, AT)
            .expect("signée");
        let names: Vec<&str> = headers.iter().map(|(name, _)| name.as_str()).collect();
        assert_eq!(names, ["date", "signature"]);
        let found = fields(header(&headers, "signature").expect("signature"));
        assert_eq!(found["headers"], "(request-target) date");
        let signed = "(request-target): get /v1/me\ndate: Sun, 05 Jan 2014 21:31:40 GMT";
        assert!(key
            .public_key()
            .verify_rs256(
                signed.as_bytes(),
                &STANDARD.decode(found["signature"]).expect("Base64")
            )
            .expect("vérification"));
        // Corps vide mais présent : empreinte du corps vide, signée
        let headers = signature
            .sign(&Method::POST, &url, Some(b""), AT)
            .expect("signée");
        assert_eq!(
            header(&headers, "digest"),
            Some("SHA-256=47DEQpj8HBSa+/TImW+5JCeuQeRkm5NMpJWZG3hSuFU=")
        );
    }

    #[test]
    fn malformed_key_ids_and_reserved_headers_are_refused() {
        let key = RsaSigningKey::generate(RsaModulusBits::Rsa2048).expect("clé");
        let long = "a".repeat(MAX_KEY_ID_BYTES + 1);
        for refused in ["", "a b", "a\"b", "a\\b", "clé", "a\nb", long.as_str()] {
            let error = HttpSignature::rsa_sha256(&key, refused, None).expect_err("refusé");
            assert_eq!(error.class(), crate::ErrorClass::Auth, "{refused:?}");
        }
        for reserved in SIGNATURE_HEADERS {
            let error =
                HttpSignature::rsa_sha256(&key, "app", Some(HeaderName::from_static(reserved)))
                    .expect_err("réservé");
            assert_eq!(error.class(), crate::ErrorClass::Invalid);
        }
    }
}
