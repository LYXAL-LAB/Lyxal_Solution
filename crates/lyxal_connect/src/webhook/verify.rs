//! Vérification d'un message reçu par le schéma nommé de son déclencheur (liste fermée
//! [`crate::schemes::VERIFICATION`], décision L43), par `lyxal_crypto` seulement :
//!
//! * `hmac` : HMAC paramétré par la déclaration (`signature`) — algorithme (`sha256`, ou `sha1`
//!   en vérification seulement), encodage (`hex`, `base64`), contenu signé (liste fermée
//!   [`Content`] : `body`, `timestamp.body`, `timestamp+body`, `v0:timestamp:body` (Slack, Zoom),
//!   `body+timestamp` (BambooHR, Box), `timestamp:body` (Webflow),
//!   `url+body`, `body+url` (Trello), `method+url+body+timestamp` (HubSpot v3),
//!   `url+sorted_params` (Twilio), `id.timestamp.body` (Svix : identifiant du message lu dans
//!   `id_header`)), en-tête et préfixe (`sha256=`, `v0=`) ou liste `t=…,v1=…` (Stripe) ou
//!   `v1,<signature> v1,<signature>` (forme `versioned`, Svix) dont une des signatures suffit,
//!   horodatage (en-tête ou liste, secondes, millisecondes ou date RFC 3339, tolérance déclarée, 5 minutes par
//!   défaut), secret saisi encodé (`secret_encoding: "base64"` : la clé du HMAC est le secret
//!   décodé, son préfixe `secret_prefix` retiré d'abord ; Svix : `whsec_`) ;
//! * `ed25519` (Discord) : signature de l'en-tête vérifiée par `Ed25519PublicKey::verify`, clé
//!   publique saisie (hexadécimal ou Base64 de 32 octets) ;
//! * `rsa_sha256` (Wise) : signature RS256 vérifiée par `RsaPublicKey::verify_rs256`, clé
//!   publique saisie (PEM `PUBLIC KEY` ou `RSA PUBLIC KEY`, ou DER en Base64) ;
//! * `shared_token` : jeton partagé dans l'en-tête déclaré (préfixe retiré : `Bearer `), ou dans
//!   chaque élément du lot au pointeur déclaré (`clientState` de Microsoft), comparé en temps
//!   constant.
//!
//! Les comparaisons passent par `verify_external_hmac_sha256` / `_sha1` (temps constant).
//! Pendant une rotation, l'appelant essaie chaque secret accepté ([`verify`] par secret).

use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};
use base64::Engine;
use lyxal_crypto::{
    sign_external_hmac_sha256, verify_external_hmac_sha1, verify_external_hmac_sha256,
    Ed25519PublicKey, ExternalHmacKey, RsaPublicKey, SecretBytes, SecretString,
};
use serde_json::Value;

/// Écart permis par défaut entre un horodatage signé et l'heure du nœud, en secondes.
pub const TOLERANCE_SECONDS: i64 = 300;
/// Signatures lues au plus dans une liste (`t=…,v1=…` ou `v1,… v1,…`).
const MAX_LISTED_SIGNATURES: usize = 8;
/// Taille maximale d'une signature lue (après le préfixe).
const MAX_SIGNATURE_TEXT: usize = 1024;

/// Refus d'une vérification.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    /// Signature ou jeton absent, mal formé ou faux.
    Signature,
    /// Horodatage signé absent, illisible ou hors de la tolérance.
    Timestamp,
}

impl Refusal {
    /// Code `CONNECT_*` du refus (journal de l'hôte, sonde ; jamais rendu à l'expéditeur).
    pub fn code(self) -> &'static str {
        match self {
            Self::Signature => "CONNECT_WEBHOOK_SIGNATURE_INVALID",
            Self::Timestamp => "CONNECT_WEBHOOK_TIMESTAMP_INVALID",
        }
    }
}

/// En-tête `name` (nom en minuscules) d'une liste d'en-têtes reçus, le premier s'il revient.
pub fn header<'a>(headers: &'a [(String, String)], name: &str) -> Option<&'a str> {
    headers
        .iter()
        .find(|(key, _)| key.eq_ignore_ascii_case(name))
        .map(|(_, value)| value.as_str())
}

/// Algorithme d'un HMAC.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Algorithm {
    /// HMAC-SHA256.
    Sha256,
    /// HMAC-SHA1, vérification seulement (Twilio, Trello).
    Sha1,
}

/// Encodage d'une signature reçue.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Encoding {
    /// Hexadécimal (casse indifférente).
    Hex,
    /// Base64 standard (ou base64url).
    Base64,
}

/// Contenu signé (liste fermée de la déclaration).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Content {
    /// Corps seul.
    Body,
    /// `<horodatage>.<corps>` (Stripe, webhook générique).
    TimestampDotBody,
    /// `<horodatage><corps>` (Discord).
    TimestampBody,
    /// `v0:<horodatage>:<corps>` (Slack, Zoom).
    V0,
    /// `<corps><horodatage>` (BambooHR, Box).
    BodyTimestamp,
    /// `<horodatage>:<corps>` (Webflow).
    TimestampColonBody,
    /// `<adresse><corps>`.
    UrlBody,
    /// `<corps><adresse>` (Trello).
    BodyUrl,
    /// `<méthode><adresse><corps><horodatage>` (HubSpot v3).
    MethodUrlBodyTimestamp,
    /// `<adresse>` puis chaque paramètre du formulaire trié par nom, nom et valeur (Twilio).
    UrlSortedParams,
    /// `<identifiant>.<horodatage>.<corps>` (Svix, « Standard Webhooks »).
    IdTimestampBody,
}

impl Content {
    fn of(text: Option<&str>) -> Option<Self> {
        Some(match text.unwrap_or("body") {
            "body" => Self::Body,
            "timestamp.body" => Self::TimestampDotBody,
            "timestamp+body" => Self::TimestampBody,
            "v0:timestamp:body" => Self::V0,
            "body+timestamp" => Self::BodyTimestamp,
            "timestamp:body" => Self::TimestampColonBody,
            "url+body" => Self::UrlBody,
            "body+url" => Self::BodyUrl,
            "method+url+body+timestamp" => Self::MethodUrlBodyTimestamp,
            "url+sorted_params" => Self::UrlSortedParams,
            "id.timestamp.body" => Self::IdTimestampBody,
            _ => return None,
        })
    }

    /// Vrai si l'horodatage fait partie du contenu signé.
    fn timed(self) -> bool {
        matches!(
            self,
            Self::TimestampDotBody
                | Self::TimestampBody
                | Self::V0
                | Self::BodyTimestamp
                | Self::TimestampColonBody
                | Self::MethodUrlBodyTimestamp
                | Self::IdTimestampBody
        )
    }
}

/// Unité d'un horodatage signé.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StampUnit {
    /// Secondes Unix.
    Seconds,
    /// Millisecondes Unix (HubSpot v3).
    Milliseconds,
    /// Date RFC 3339 avec son fuseau (Zendesk, Box).
    Iso8601,
}

/// Vérification attendue par un déclencheur.
#[derive(Debug, Clone, Copy)]
pub struct Verification<'a> {
    /// Schéma (`hmac`, `ed25519`, `rsa_sha256`, `shared_token`).
    pub scheme: &'a str,
    /// En-tête de la signature ou du jeton.
    pub header: Option<&'a str>,
    /// Préfixe de la signature (`sha256=`) ou du jeton (`Bearer `).
    pub prefix: Option<&'a str>,
    /// En-tête de l'horodatage signé.
    pub timestamp_header: Option<&'a str>,
    /// Pointeur JSON du jeton dans chaque élément reçu.
    pub pointer: Option<&'a str>,
    /// Algorithme du HMAC.
    pub algorithm: Option<Algorithm>,
    /// Encodage de la signature.
    pub encoding: Option<Encoding>,
    /// Contenu signé (`None` : valeur inconnue du binaire, jamais acceptée).
    pub content: Option<Content>,
    /// En-tête en liste `k=v,…` : clé de l'horodatage, clé des signatures.
    pub list: Option<(Option<&'a str>, &'a str)>,
    /// Liste de forme `versioned` : `<version>,<signature>` séparés par des espaces (Svix), la
    /// clé des signatures de `list` étant la version ; l'horodatage vient de son en-tête.
    pub versioned: bool,
    /// En-tête de l'identifiant du message, signé avec lui (`id.timestamp.body`).
    pub id_header: Option<&'a str>,
    /// Secret saisi encodé en Base64 : la clé du HMAC est le secret décodé.
    pub secret_base64: bool,
    /// Préfixe du secret saisi, retiré avant le décodage (`whsec_`).
    pub secret_prefix: Option<&'a str>,
    /// Unité de l'horodatage (`None` : valeur inconnue du binaire, jamais acceptée).
    pub stamp_unit: Option<StampUnit>,
    /// Tolérance de l'horodatage, en secondes.
    pub tolerance: i64,
}

impl<'a> Verification<'a> {
    /// Vérification d'un déclencheur (`verification` et `signature` de ses données).
    pub fn of(trigger: &'a Value) -> Self {
        let signature = trigger.get("signature");
        let field = |name: &str| signature.and_then(|s| s.get(name)).and_then(Value::as_str);
        let list = signature.and_then(|s| s.get("list")).and_then(|list| {
            let signature = list.get("signature").and_then(Value::as_str)?;
            Some((list.get("timestamp").and_then(Value::as_str), signature))
        });
        let algorithm = match field("algorithm") {
            None | Some("sha256") => Some(Algorithm::Sha256),
            Some("sha1") => Some(Algorithm::Sha1),
            Some(_) => None,
        };
        let form = signature
            .and_then(|s| s.get("list"))
            .and_then(|list| list.get("form"))
            .and_then(Value::as_str);
        // Valeur inconnue du binaire (refusée à l'enregistrement) : jamais acceptée
        let known = matches!(form, None | Some("pairs" | "versioned"))
            && matches!(field("secret_encoding"), None | Some("base64"));
        let (encoding, known_encoding) = match field("encoding") {
            None => (None, true),
            Some("hex") => (Some(Encoding::Hex), true),
            Some("base64") => (Some(Encoding::Base64), true),
            Some(_) => (None, false),
        };
        Self {
            scheme: trigger
                .get("verification")
                .and_then(Value::as_str)
                .unwrap_or(""),
            header: field("header"),
            prefix: field("prefix"),
            timestamp_header: field("timestamp_header"),
            pointer: field("pointer"),
            algorithm,
            encoding,
            // Valeur inconnue du binaire (refusée à l'enregistrement) : jamais acceptée
            content: Content::of(field("content")).filter(|_| known_encoding && known),
            list,
            versioned: form == Some("versioned"),
            id_header: field("id_header"),
            secret_base64: field("secret_encoding") == Some("base64"),
            secret_prefix: field("secret_prefix"),
            stamp_unit: match field("timestamp_unit") {
                None | Some("seconds") => Some(StampUnit::Seconds),
                Some("milliseconds") => Some(StampUnit::Milliseconds),
                Some("iso8601") => Some(StampUnit::Iso8601),
                Some(_) => None,
            },
            tolerance: signature
                .and_then(|s| s.get("tolerance_seconds"))
                .and_then(Value::as_i64)
                .filter(|seconds| (30..=3600).contains(seconds))
                .unwrap_or(TOLERANCE_SECONDS),
        }
    }

    /// Vrai si le jeton est lu dans chaque élément du corps (le corps est lu d'abord).
    pub fn reads_items(&self) -> bool {
        self.scheme == "shared_token" && self.pointer.is_some()
    }
}

/// Message reçu, tel que le voit la vérification.
#[derive(Debug, Clone, Copy)]
pub struct Message<'a> {
    /// En-têtes (noms en minuscules).
    pub headers: &'a [(String, String)],
    /// Corps tel que reçu.
    pub body: &'a [u8],
    /// Éléments du lot déjà lus (jeton lu dans le corps).
    pub items: &'a [Value],
    /// Méthode HTTP (`POST`).
    pub method: &'a str,
    /// Adresse publique complète telle que l'a appelée l'expéditeur (paramètres compris).
    pub url: Option<&'a str>,
    /// Paramètres d'un corps de formulaire, dans l'ordre reçu.
    pub form: &'a [(String, String)],
}

fn hmac_key(secret: &SecretString) -> Result<ExternalHmacKey, Refusal> {
    let bytes = SecretBytes::new(secret.expose_secret().as_bytes().to_vec())
        .map_err(|_| Refusal::Signature)?;
    ExternalHmacKey::import(bytes).map_err(|_| Refusal::Signature)
}

/// Clé du HMAC d'un déclencheur : le texte du secret, ou, pour un secret encodé
/// (`secret_encoding: "base64"`, Svix), ses octets décodés une fois le préfixe déclaré retiré
/// (`whsec_`, facultatif dans la saisie). Un secret qui ne se décode pas ne vérifie rien.
fn declared_hmac_key(
    verification: &Verification<'_>,
    secret: &SecretString,
) -> Result<ExternalHmacKey, Refusal> {
    if !verification.secret_base64 {
        return hmac_key(secret);
    }
    decoded_hmac_key(verification.secret_prefix, secret).ok_or(Refusal::Signature)
}

/// Clé du HMAC décodée d'un secret saisi en Base64, son préfixe retiré.
fn decoded_hmac_key(prefix: Option<&str>, secret: &SecretString) -> Option<ExternalHmacKey> {
    let text = secret.expose_secret().trim();
    let text = prefix
        .and_then(|prefix| text.strip_prefix(prefix))
        .unwrap_or(text);
    let bytes = SecretBytes::new(STANDARD.decode(text).ok()?).ok()?;
    ExternalHmacKey::import(bytes).ok()
}

/// Vrai si un secret saisi se lit dans l'encodage que son déclencheur déclare
/// (`secret_encoding` : `base64`, préfixe `secret_prefix` facultatif) ; sans encodage déclaré,
/// tout secret est lisible. Contrôlé à la saisie, pour qu'un secret mal recopié soit refusé
/// avant la première réception.
pub fn encoded_secret_readable(
    encoding: Option<&str>,
    prefix: Option<&str>,
    secret: &SecretString,
) -> bool {
    match encoding {
        None => true,
        Some("base64") => decoded_hmac_key(prefix, secret).is_some(),
        Some(_) => false,
    }
}

/// HMAC-SHA256 de `data` sous le secret (réponses des poignées de main de Zoom et de X).
pub fn hmac_sha256(secret: &SecretString, data: &[u8]) -> Result<[u8; 32], Refusal> {
    sign_external_hmac_sha256(&hmac_key(secret)?, data).map_err(|_| Refusal::Signature)
}

/// Octets d'un texte hexadécimal (longueur paire, casse indifférente).
pub fn hex_decode(text: &str) -> Option<Vec<u8>> {
    let text = text.as_bytes();
    if text.is_empty() || !text.len().is_multiple_of(2) {
        return None;
    }
    let nibble = |c: u8| match c {
        b'0'..=b'9' => Some(c - b'0'),
        b'a'..=b'f' => Some(c - b'a' + 10),
        b'A'..=b'F' => Some(c - b'A' + 10),
        _ => None,
    };
    text.chunks(2)
        .map(|pair| Some((nibble(pair[0])? << 4) | nibble(pair[1])?))
        .collect()
}

/// Texte hexadécimal (minuscules) d'octets.
pub fn hex_encode(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn base64_decode(text: &str) -> Option<Vec<u8>> {
    STANDARD
        .decode(text)
        .ok()
        .or_else(|| URL_SAFE_NO_PAD.decode(text.trim_end_matches('=')).ok())
}

fn decode(text: &str, encoding: Encoding) -> Option<Vec<u8>> {
    if text.is_empty() || text.len() > MAX_SIGNATURE_TEXT {
        return None;
    }
    match encoding {
        Encoding::Hex => hex_decode(text),
        Encoding::Base64 => base64_decode(text),
    }
}

/// Horodatage signé lu et contrôlé (tolérance autour de `now`) ; rend le texte tel que reçu.
fn timestamp<'a>(
    text: Option<&'a str>,
    verification: &Verification<'_>,
    now: i64,
) -> Result<&'a str, Refusal> {
    let text = text.map(str::trim).ok_or(Refusal::Timestamp)?;
    let unix = || text.parse::<i64>().map_err(|_| Refusal::Timestamp);
    let seconds = match verification.stamp_unit.ok_or(Refusal::Timestamp)? {
        StampUnit::Seconds => unix()?,
        StampUnit::Milliseconds => unix()? / 1000,
        StampUnit::Iso8601 => chrono::DateTime::parse_from_rfc3339(text)
            .map_err(|_| Refusal::Timestamp)?
            .timestamp(),
    };
    // Écart saturé : un nombre absurde est hors de la tolérance, il ne déborde pas
    if now.abs_diff(seconds) > verification.tolerance.unsigned_abs() {
        return Err(Refusal::Timestamp);
    }
    Ok(text)
}

/// Signatures candidates et horodatage lus dans les en-têtes.
fn read_signatures<'a>(
    verification: &Verification<'_>,
    headers: &'a [(String, String)],
) -> Result<(Vec<&'a str>, Option<&'a str>), Refusal> {
    let name = verification.header.ok_or(Refusal::Signature)?;
    let value = header(headers, name).ok_or(Refusal::Signature)?;
    match verification.list {
        // Liste « version,signature » séparée par des espaces (Svix) : horodatage dans son en-tête
        Some((_, version)) if verification.versioned => {
            let signatures = value
                .split_ascii_whitespace()
                .filter_map(|entry| entry.split_once(','))
                .filter(|(found, _)| *found == version)
                .map(|(_, text)| text)
                .take(MAX_LISTED_SIGNATURES)
                .collect();
            let stamp = match verification.timestamp_header {
                Some(stamp) => Some(header(headers, stamp).ok_or(Refusal::Timestamp)?),
                None => None,
            };
            Ok((signatures, stamp))
        }
        Some((stamp_key, signature_key)) => {
            let mut stamp = None;
            let mut signatures = Vec::new();
            for part in value.split(',') {
                if let Some((key, text)) = part.trim().split_once('=') {
                    if Some(key) == stamp_key {
                        stamp = Some(text);
                    } else if key == signature_key && signatures.len() < MAX_LISTED_SIGNATURES {
                        signatures.push(text);
                    }
                }
            }
            if stamp_key.is_some() && stamp.is_none() {
                return Err(Refusal::Timestamp);
            }
            Ok((signatures, stamp))
        }
        None => {
            let signature = match verification.prefix {
                Some(prefix) => value.strip_prefix(prefix).ok_or(Refusal::Signature)?,
                None => value,
            };
            let stamp = match verification.timestamp_header {
                Some(stamp) => Some(header(headers, stamp).ok_or(Refusal::Timestamp)?),
                None => None,
            };
            Ok((vec![signature.trim()], stamp))
        }
    }
}

/// Contenu signé, selon la déclaration.
fn signed_content(
    content: Content,
    verification: &Verification<'_>,
    message: &Message<'_>,
    stamp: Option<&str>,
) -> Result<Vec<u8>, Refusal> {
    let stamp = || stamp.ok_or(Refusal::Timestamp);
    let url = || message.url.ok_or(Refusal::Signature);
    let join = |parts: &[&[u8]]| parts.concat();
    Ok(match content {
        Content::Body => message.body.to_vec(),
        Content::TimestampDotBody => join(&[stamp()?.as_bytes(), b".", message.body]),
        Content::TimestampBody => join(&[stamp()?.as_bytes(), message.body]),
        Content::V0 => join(&[b"v0:", stamp()?.as_bytes(), b":", message.body]),
        Content::BodyTimestamp => join(&[message.body, stamp()?.as_bytes()]),
        Content::TimestampColonBody => join(&[stamp()?.as_bytes(), b":", message.body]),
        Content::UrlBody => join(&[url()?.as_bytes(), message.body]),
        Content::BodyUrl => join(&[message.body, url()?.as_bytes()]),
        Content::MethodUrlBodyTimestamp => join(&[
            message.method.as_bytes(),
            url()?.as_bytes(),
            message.body,
            stamp()?.as_bytes(),
        ]),
        Content::UrlSortedParams => {
            let mut params: Vec<&(String, String)> = message.form.iter().collect();
            params.sort();
            let mut data = url()?.as_bytes().to_vec();
            for (name, value) in params {
                data.extend_from_slice(name.as_bytes());
                data.extend_from_slice(value.as_bytes());
            }
            data
        }
        Content::IdTimestampBody => {
            let id = verification
                .id_header
                .and_then(|name| header(message.headers, name))
                .map(str::trim)
                .filter(|id| !id.is_empty() && id.len() <= MAX_SIGNATURE_TEXT)
                .ok_or(Refusal::Signature)?;
            join(&[id.as_bytes(), b".", stamp()?.as_bytes(), b".", message.body])
        }
    })
}

/// Clé publique Ed25519 saisie : 32 octets en hexadécimal ou en Base64.
fn ed25519_key(secret: &SecretString) -> Option<Ed25519PublicKey> {
    let text = secret.expose_secret().trim();
    let bytes = hex_decode(text).or_else(|| base64_decode(text))?;
    Ed25519PublicKey::from_bytes(&bytes).ok()
}

/// Clé publique RSA saisie : PEM (`PUBLIC KEY` : SPKI ; `RSA PUBLIC KEY` : PKCS#1), ou DER
/// SPKI en Base64.
fn rsa_key(secret: &SecretString) -> Option<RsaPublicKey> {
    let text = secret.expose_secret().trim();
    let pkcs1 = text.contains("BEGIN RSA PUBLIC KEY");
    let body: String = text
        .lines()
        .map(str::trim)
        .filter(|line| !line.starts_with("-----"))
        .collect();
    let der = STANDARD.decode(body).ok()?;
    if pkcs1 {
        RsaPublicKey::from_pkcs1_der(&der).ok()
    } else {
        RsaPublicKey::from_spki_der(&der).ok()
    }
}

/// Vrai si un secret saisi est une clé publique lisible du schéma asymétrique (contrôlé à la
/// création et à la rotation d'un point d'arrivée) ; vrai pour les autres schémas.
pub fn public_key_readable(scheme: &str, secret: &SecretString) -> bool {
    match scheme {
        "ed25519" => ed25519_key(secret).is_some(),
        "rsa_sha256" => rsa_key(secret).is_some(),
        _ => true,
    }
}

/// Vrai si `received` est le jeton `expected`, en temps constant : les deux étiquettes
/// HMAC-SHA256 (clé : le jeton attendu) sont comparées, jamais les jetons eux-mêmes.
pub fn same_token(expected: &SecretString, received: &str) -> Result<bool, Refusal> {
    let key = hmac_key(expected)?;
    let tag = sign_external_hmac_sha256(&key, expected.expose_secret().as_bytes())
        .map_err(|_| Refusal::Signature)?;
    verify_external_hmac_sha256(&key, received.as_bytes(), &tag).map_err(|_| Refusal::Signature)
}

fn hmac_matches(key: &ExternalHmacKey, algorithm: Algorithm, data: &[u8], tag: &[u8]) -> bool {
    // Longueur fausse : signature fausse, pas une erreur
    match algorithm {
        Algorithm::Sha256 => verify_external_hmac_sha256(key, data, tag).unwrap_or(false),
        Algorithm::Sha1 => verify_external_hmac_sha1(key, data, tag).unwrap_or(false),
    }
}

/// Vérifie un message reçu avec un secret de signature du point d'arrivée (pendant une
/// rotation, l'appelant essaie chaque secret accepté).
pub fn verify(
    verification: &Verification<'_>,
    message: &Message<'_>,
    secret: &SecretString,
    now: i64,
) -> Result<(), Refusal> {
    let accepted = match verification.scheme {
        "hmac" | "ed25519" | "rsa_sha256" => {
            let content = verification.content.ok_or(Refusal::Signature)?;
            let (signatures, stamp) = read_signatures(verification, message.headers)?;
            // Horodatage déclaré : toujours contrôlé, même hors du contenu signé
            let stamp = match stamp {
                Some(text) => Some(timestamp(Some(text), verification, now)?),
                None if content.timed() => return Err(Refusal::Timestamp),
                None => None,
            };
            let data = signed_content(content, verification, message, stamp)?;
            let encoding = verification.encoding.unwrap_or(match verification.scheme {
                "rsa_sha256" => Encoding::Base64,
                _ => Encoding::Hex,
            });
            let mut matched = false;
            for text in signatures {
                let Some(tag) = decode(text.trim(), encoding) else {
                    continue;
                };
                matched |= match verification.scheme {
                    "hmac" => hmac_matches(
                        &declared_hmac_key(verification, secret)?,
                        verification.algorithm.ok_or(Refusal::Signature)?,
                        &data,
                        &tag,
                    ),
                    "ed25519" => ed25519_key(secret)
                        .ok_or(Refusal::Signature)?
                        .verify(&data, &tag)
                        .unwrap_or(false),
                    _ => rsa_key(secret)
                        .ok_or(Refusal::Signature)?
                        .verify_rs256(&data, &tag)
                        .unwrap_or(false),
                };
            }
            matched
        }
        "shared_token" => match (verification.header, verification.pointer) {
            (Some(name), _) => {
                let value = header(message.headers, name).ok_or(Refusal::Signature)?;
                // Préfixe retiré (`Bearer`), puis les espaces qui le séparent du jeton
                let token = match verification.prefix {
                    Some(prefix) => value.strip_prefix(prefix).ok_or(Refusal::Signature)?.trim(),
                    None => value,
                };
                same_token(secret, token)?
            }
            (None, Some(pointer)) => {
                if message.items.is_empty() {
                    return Err(Refusal::Signature);
                }
                let mut all = true;
                for item in message.items {
                    let token = item
                        .pointer(pointer)
                        .and_then(Value::as_str)
                        .ok_or(Refusal::Signature)?;
                    all &= same_token(secret, token)?;
                }
                all
            }
            (None, None) => false,
        },
        // Schéma inconnu du binaire (refusé à l'enregistrement) : jamais accepté
        _ => false,
    };
    if accepted {
        Ok(())
    } else {
        Err(Refusal::Signature)
    }
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod tests;
