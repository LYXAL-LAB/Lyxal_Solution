//! Signature AWS Signature Version 4 (`AWS4-HMAC-SHA256`), famille AWS des connecteurs (plan
//! des connecteurs, PR A7) : requête canonique, chaîne à signer, clé dérivée par HMAC-SHA256
//! chaîné et empreintes SHA-256, **toutes calculées par `lyxal_crypto`**
//! (`sign_external_hmac_sha256`, `sha256_hex`) ; aucune primitive propre ici.
//!
//! La signature est calculée par le client à **chaque essai** (heure, adresse épinglée, corps),
//! jamais gardée. En-têtes signés : `host`, `x-amz-date`, `x-amz-content-sha256` (service `s3`
//! seulement, qui l'exige) et `x-amz-security-token` (identifiants temporaires). Les paramètres
//! de l'adresse sont réécrits sous leur forme canonique (triés, encodés selon la RFC 3986), de
//! sorte que l'adresse envoyée soit exactement celle qui est signée. Chemin : encodé deux fois
//! (chemin envoyé, puis encodé à nouveau) sauf pour `s3`, où il est encodé une fois.

use lyxal_crypto::{
    sha256_hex, sign_external_hmac_sha256, ExternalHmacKey, SecretBytes, SecretString,
};
use reqwest::header::{HeaderName, HeaderValue, AUTHORIZATION};
use reqwest::{Method, Url};
use std::fmt;
use zeroize::Zeroizing;

use super::clock::compact_utc;
use super::sensitive_header;
use crate::error::OutboundError;

/// Algorithme annoncé.
pub const ALGORITHM: &str = "AWS4-HMAC-SHA256";

/// Identifiants et portée d'une signature (clé d'accès, région, service).
#[derive(Clone, Copy)]
pub struct SigV4Credentials<'a> {
    /// Identifiant de la clé d'accès (`AKIA…`, `ASIA…`), non secret mais jamais journalisé.
    pub access_key_id: &'a str,
    /// Clé secrète.
    pub secret_access_key: &'a SecretString,
    /// Jeton de session d'identifiants temporaires (`x-amz-security-token`).
    pub session_token: Option<&'a SecretString>,
    /// Région (`eu-west-3`).
    pub region: &'a str,
    /// Service (`s3`, `ses`, `execute-api`…).
    pub service: &'a str,
}

impl fmt::Debug for SigV4Credentials<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SigV4Credentials")
            .field("region", &self.region)
            .field("service", &self.service)
            .finish_non_exhaustive()
    }
}

/// Caractère non réservé (RFC 3986), jamais encodé par SigV4.
fn unreserved(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~')
}

/// Encodage SigV4 (`UriEncode` d'AWS) : tout octet hors des caractères non réservés en `%XX`
/// majuscule ; `/` gardé si `keep_slash`.
fn uri_encode(bytes: &[u8], keep_slash: bool) -> String {
    let mut out = String::with_capacity(bytes.len() * 3);
    for &byte in bytes {
        if unreserved(byte) || (keep_slash && byte == b'/') {
            out.push(char::from(byte));
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

/// Octets d'un texte encodé en `%XX` (un `%` sans deux chiffres est gardé tel quel).
fn percent_decode(text: &str) -> Vec<u8> {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        let hex = |b: u8| char::from(b).to_digit(16);
        if bytes[index] == b'%' && index + 2 < bytes.len() {
            if let (Some(high), Some(low)) = (hex(bytes[index + 1]), hex(bytes[index + 2])) {
                // Deux chiffres hexadécimaux : un octet (< 256 par construction)
                out.push(u8::try_from(high * 16 + low).unwrap_or(0));
                index += 3;
                continue;
            }
        }
        out.push(bytes[index]);
        index += 1;
    }
    out
}

/// Chemin canonique : `s3` encode une fois le chemin décodé ; les autres services encodent à
/// nouveau le chemin tel qu'il est envoyé.
fn canonical_path(url: &Url, service: &str) -> String {
    let path = url.path();
    let path = if path.is_empty() { "/" } else { path };
    if service == "s3" {
        path.split('/')
            .map(|segment| uri_encode(&percent_decode(segment), false))
            .collect::<Vec<_>>()
            .join("/")
    } else {
        uri_encode(path.as_bytes(), true)
    }
}

/// Paramètres canoniques (noms puis valeurs triés, encodés) ; l'adresse est réécrite avec eux.
fn canonical_query(url: &mut Url) -> String {
    let Some(query) = url.query() else {
        return String::new();
    };
    let mut pairs: Vec<(String, String)> = query
        .split('&')
        .filter(|pair| !pair.is_empty())
        .map(|pair| {
            let (name, value) = pair.split_once('=').unwrap_or((pair, ""));
            // `+` d'un formulaire : une espace (forme des paramètres posés par `Url`)
            let decode = |text: &str| percent_decode(&text.replace('+', " "));
            (
                uri_encode(&decode(name), false),
                uri_encode(&decode(value), false),
            )
        })
        .collect();
    pairs.sort();
    let canonical = pairs
        .iter()
        .map(|(name, value)| format!("{name}={value}"))
        .collect::<Vec<_>>()
        .join("&");
    url.set_query((!canonical.is_empty()).then_some(canonical.as_str()));
    canonical
}

fn hmac(key: &[u8], data: &[u8]) -> Result<Zeroizing<[u8; 32]>, OutboundError> {
    let unusable = || OutboundError::credentials("clé secrète AWS inutilisable");
    let secret = SecretBytes::new(key.to_vec()).map_err(|_| unusable())?;
    let key = ExternalHmacKey::import(secret).map_err(|_| unusable())?;
    sign_external_hmac_sha256(&key, data)
        .map(Zeroizing::new)
        .map_err(|_| unusable())
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// Valeur de portée (`région`, `service`, identifiant de clé) sans caractère qui casserait
/// l'en-tête ou la portée.
fn scope_part(text: &str, detail: &'static str) -> Result<(), OutboundError> {
    let valid = !text.is_empty()
        && text.len() <= 128
        && text
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'));
    if valid {
        Ok(())
    } else {
        Err(OutboundError::credentials(detail))
    }
}

/// Signe la requête `method` vers `url` de corps `payload` à l'heure `unix` (secondes) : rend
/// les en-têtes à ajouter (`x-amz-date`, `x-amz-content-sha256` pour `s3`,
/// `x-amz-security-token`, `authorization` ; secrets marqués sensibles) et réécrit les
/// paramètres de `url` sous leur forme canonique. Identifiants hors forme :
/// `Failure::Credentials`.
pub fn sign(
    credentials: &SigV4Credentials<'_>,
    method: &Method,
    url: &mut Url,
    payload: &[u8],
    unix: i64,
) -> Result<Vec<(HeaderName, HeaderValue)>, OutboundError> {
    scope_part(
        credentials.access_key_id,
        "identifiant de clé AWS hors forme",
    )?;
    scope_part(credentials.region, "région AWS hors forme")?;
    scope_part(credentials.service, "service AWS hors forme")?;
    let host = match (url.host_str(), url.port()) {
        (Some(host), Some(port)) => format!("{host}:{port}"),
        (Some(host), None) => host.to_string(),
        (None, _) => return Err(OutboundError::invalid("adresse sans hôte")),
    };
    let stamp = compact_utc(unix);
    let date = &stamp[..8];
    let payload_hash = sha256_hex(payload);
    let mut signed: Vec<(&str, String)> = vec![("host", host), ("x-amz-date", stamp.clone())];
    if credentials.service == "s3" {
        signed.push(("x-amz-content-sha256", payload_hash.clone()));
    }
    if let Some(token) = credentials.session_token {
        signed.push(("x-amz-security-token", token.expose_secret().to_string()));
    }
    signed.sort_by(|a, b| a.0.cmp(b.0));
    let path = canonical_path(url, credentials.service);
    let query = canonical_query(url);
    let headers_block: String = signed
        .iter()
        .map(|(name, value)| format!("{name}:{}\n", value.trim()))
        .collect();
    let signed_names = signed
        .iter()
        .map(|(name, _)| *name)
        .collect::<Vec<_>>()
        .join(";");
    let canonical = Zeroizing::new(format!(
        "{}\n{path}\n{query}\n{headers_block}\n{signed_names}\n{payload_hash}",
        method.as_str()
    ));
    let scope = format!(
        "{date}/{}/{}/aws4_request",
        credentials.region, credentials.service
    );
    let to_sign = format!(
        "{ALGORITHM}\n{stamp}\n{scope}\n{}",
        sha256_hex(canonical.as_bytes())
    );
    let secret = Zeroizing::new(
        format!("AWS4{}", credentials.secret_access_key.expose_secret()).into_bytes(),
    );
    let k_date = hmac(&secret, date.as_bytes())?;
    let k_region = hmac(k_date.as_slice(), credentials.region.as_bytes())?;
    let k_service = hmac(k_region.as_slice(), credentials.service.as_bytes())?;
    let k_signing = hmac(k_service.as_slice(), b"aws4_request")?;
    let signature = hmac(k_signing.as_slice(), to_sign.as_bytes())?;
    let authorization = Zeroizing::new(format!(
        "{ALGORITHM} Credential={}/{scope}, SignedHeaders={signed_names}, Signature={}",
        credentials.access_key_id,
        hex(signature.as_slice())
    ));
    let value =
        |text: &str| HeaderValue::from_str(text).map_err(|_| OutboundError::invalid("en-tête AWS"));
    let mut headers = vec![(HeaderName::from_static("x-amz-date"), value(&stamp)?)];
    if credentials.service == "s3" {
        headers.push((
            HeaderName::from_static("x-amz-content-sha256"),
            value(&payload_hash)?,
        ));
    }
    if let Some(token) = credentials.session_token {
        headers.push((
            HeaderName::from_static("x-amz-security-token"),
            sensitive_header(token.expose_secret())?,
        ));
    }
    headers.push((AUTHORIZATION, sensitive_header(&authorization)?));
    Ok(headers)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn secret(text: &str) -> SecretString {
        SecretString::new(text.to_string()).expect("secret")
    }

    /// Suite d'essais publique d'AWS (`aws-sig-v4-test-suite`), identifiants d'exemple.
    const KEY: &str = "AKIDEXAMPLE";
    const SECRET: &str = "wJalrXUtnFEMI/K7MDENG+bPxRfiCYEXAMPLEKEY";
    /// 2015-08-30T12:36:00Z.
    const AT: i64 = 1_440_938_160;

    fn authorization(headers: &[(HeaderName, HeaderValue)]) -> String {
        headers
            .iter()
            .find(|(name, _)| name == AUTHORIZATION)
            .map(|(_, value)| value.to_str().expect("texte").to_string())
            .expect("authorization")
    }

    #[test]
    fn aws_test_suite_vanilla_requests() {
        let key = secret(SECRET);
        let credentials = SigV4Credentials {
            access_key_id: KEY,
            secret_access_key: &key,
            session_token: None,
            region: "us-east-1",
            service: "service",
        };
        // get-vanilla
        let mut url = Url::parse("https://example.amazonaws.com/").expect("adresse");
        let headers = sign(&credentials, &Method::GET, &mut url, b"", AT).expect("signée");
        assert_eq!(
            authorization(&headers),
            "AWS4-HMAC-SHA256 Credential=AKIDEXAMPLE/20150830/us-east-1/service/aws4_request, \
             SignedHeaders=host;x-amz-date, \
             Signature=5fa00fa31553b73ebf1942676e86291e8372ff2a2260956d9b8aae1d763fbf31"
        );
        assert_eq!(headers[0].1.to_str().expect("date"), "20150830T123600Z");
        assert!(headers
            .iter()
            .find(|(name, _)| name == AUTHORIZATION)
            .is_some_and(|(_, value)| value.is_sensitive()));
        // get-vanilla-query-order-key-case : paramètres triés et réécrits
        let mut url = Url::parse("https://example.amazonaws.com/?Param2=value2&Param1=value1")
            .expect("adresse");
        let headers = sign(&credentials, &Method::GET, &mut url, b"", AT).expect("signée");
        assert_eq!(url.query(), Some("Param1=value1&Param2=value2"));
        assert!(authorization(&headers).ends_with(
            "Signature=b97d918cfa904a5beff61c982a1b6f458b799221646efd99d3219ec94cdf2500"
        ));
    }

    #[test]
    fn s3_signs_the_payload_and_session_token() {
        let key = secret(SECRET);
        let token = secret("jeton-de-session");
        let credentials = SigV4Credentials {
            access_key_id: KEY,
            secret_access_key: &key,
            session_token: Some(&token),
            region: "eu-west-3",
            service: "s3",
        };
        let mut url = Url::parse(
            "https://bucket.s3.eu-west-3.amazonaws.com/a%20b/c+d?list-type=2&prefix=x%20y",
        )
        .expect("adresse");
        let headers = sign(&credentials, &Method::PUT, &mut url, b"corps", AT).expect("signée");
        let names: Vec<&str> = headers.iter().map(|(name, _)| name.as_str()).collect();
        assert_eq!(
            names,
            [
                "x-amz-date",
                "x-amz-content-sha256",
                "x-amz-security-token",
                "authorization"
            ]
        );
        assert_eq!(
            headers[1].1.to_str().expect("empreinte"),
            sha256_hex(b"corps")
        );
        assert!(headers[2].1.is_sensitive());
        assert!(authorization(&headers)
            .contains("SignedHeaders=host;x-amz-content-sha256;x-amz-date;x-amz-security-token"));
        assert_eq!(url.query(), Some("list-type=2&prefix=x%20y"));
        assert_eq!(canonical_path(&url, "s3"), "/a%20b/c%2Bd");
        assert_eq!(canonical_path(&url, "execute-api"), "/a%2520b/c%2Bd");
        assert!(!format!("{credentials:?}").contains("EXAMPLEKEY"));
    }

    #[test]
    fn malformed_scope_is_refused() {
        let key = secret(SECRET);
        for (id, region) in [("AKID\nX", "us-east-1"), (KEY, "us east"), (KEY, "")] {
            let credentials = SigV4Credentials {
                access_key_id: id,
                secret_access_key: &key,
                session_token: None,
                region,
                service: "s3",
            };
            let mut url = Url::parse("https://example.amazonaws.com/").expect("adresse");
            let error = sign(&credentials, &Method::GET, &mut url, b"", AT).expect_err("refusée");
            assert_eq!(error.class(), crate::ErrorClass::Auth);
        }
    }
}
