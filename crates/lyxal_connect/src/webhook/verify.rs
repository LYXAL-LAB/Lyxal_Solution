//! Vérification d'un message reçu par le schéma nommé de son déclencheur (liste fermée
//! [`crate::schemes::VERIFICATION`], plan §7.3, §9.1), par `lyxal_crypto` seulement :
//!
//! * `slack_v0` : `X-Slack-Signature: v0=<hex>`, HMAC-SHA256 de `v0:<horodatage>:<corps>` avec
//!   l'horodatage de `X-Slack-Request-Timestamp` ;
//! * `stripe_v1` : `Stripe-Signature: t=<horodatage>,v1=<hex>[,v1=…]`, HMAC-SHA256 de
//!   `<horodatage>.<corps>` (une des signatures `v1` suffit, pendant la rotation du secret) ;
//! * `hmac_sha256_hex` : en-tête et préfixe déclarés par le déclencheur (`signature.header`,
//!   `signature.prefix`), HMAC-SHA256 en hexadécimal du corps, ou de `<horodatage>.<corps>` si
//!   un en-tête d'horodatage est déclaré (`signature.timestamp_header`) ;
//! * `shared_token` : jeton partagé dans l'en-tête déclaré (`X-Goog-Channel-Token`), ou dans
//!   chaque élément du lot au pointeur déclaré (`clientState` de Microsoft), comparé en temps
//!   constant.
//!
//! Un horodatage signé doit être à moins de 5 minutes de l'heure du nœud. Les comparaisons de
//! signatures passent par `verify_external_hmac_sha256` (temps constant).

use lyxal_crypto::{
    sign_external_hmac_sha256, verify_external_hmac_sha256, ExternalHmacKey, SecretBytes,
    SecretString,
};
use serde_json::Value;

/// Écart permis entre un horodatage signé et l'heure du nœud, en secondes.
pub const TOLERANCE_SECONDS: i64 = 300;
/// Signatures `v1` lues au plus dans un en-tête `Stripe-Signature`.
const MAX_STRIPE_SIGNATURES: usize = 8;

/// Refus d'une vérification.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    /// Signature ou jeton absent, mal formé ou faux.
    Signature,
    /// Horodatage signé absent, illisible ou hors des 5 minutes.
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
        .find(|(key, _)| key == name)
        .map(|(_, value)| value.as_str())
}

/// Vérification attendue par un déclencheur.
#[derive(Debug, Clone, Copy)]
pub struct Verification<'a> {
    /// Schéma (`slack_v0`, `stripe_v1`, `hmac_sha256_hex`, `shared_token`).
    pub scheme: &'a str,
    /// En-tête de la signature ou du jeton.
    pub header: Option<&'a str>,
    /// Préfixe de la signature (`sha256=`).
    pub prefix: Option<&'a str>,
    /// En-tête de l'horodatage signé.
    pub timestamp_header: Option<&'a str>,
    /// Pointeur JSON du jeton dans chaque élément reçu.
    pub pointer: Option<&'a str>,
}

impl<'a> Verification<'a> {
    /// Vérification d'un déclencheur (`verification` et `signature` de ses données).
    pub fn of(trigger: &'a Value) -> Self {
        let signature = trigger.get("signature");
        let field = |name: &str| signature.and_then(|s| s.get(name)).and_then(Value::as_str);
        Self {
            scheme: trigger
                .get("verification")
                .and_then(Value::as_str)
                .unwrap_or(""),
            header: field("header"),
            prefix: field("prefix"),
            timestamp_header: field("timestamp_header"),
            pointer: field("pointer"),
        }
    }

    /// Vrai si le jeton est lu dans chaque élément du corps (le corps est lu d'abord).
    pub fn reads_items(&self) -> bool {
        self.scheme == "shared_token" && self.pointer.is_some()
    }
}

fn key(secret: &SecretString) -> Result<ExternalHmacKey, Refusal> {
    let bytes = SecretBytes::new(secret.expose_secret().as_bytes().to_vec())
        .map_err(|_| Refusal::Signature)?;
    ExternalHmacKey::import(bytes).map_err(|_| Refusal::Signature)
}

/// 32 octets d'une signature hexadécimale de 64 caractères.
fn hex32(text: &str) -> Option<[u8; 32]> {
    let text = text.as_bytes();
    if text.len() != 64 {
        return None;
    }
    let nibble = |c: u8| match c {
        b'0'..=b'9' => Some(c - b'0'),
        b'a'..=b'f' => Some(c - b'a' + 10),
        b'A'..=b'F' => Some(c - b'A' + 10),
        _ => None,
    };
    let mut out = [0u8; 32];
    for (index, pair) in text.chunks(2).enumerate() {
        out[index] = (nibble(pair[0])? << 4) | nibble(pair[1])?;
    }
    Some(out)
}

/// Horodatage signé lu et contrôlé (5 minutes autour de `now`).
fn timestamp(text: Option<&str>, now: i64) -> Result<i64, Refusal> {
    let seconds = text
        .and_then(|text| text.trim().parse::<i64>().ok())
        .ok_or(Refusal::Timestamp)?;
    if (now - seconds).abs() > TOLERANCE_SECONDS {
        return Err(Refusal::Timestamp);
    }
    Ok(seconds)
}

fn hmac_matches(secret: &SecretString, data: &[u8], tag_hex: &str) -> Result<bool, Refusal> {
    let Some(tag) = hex32(tag_hex.trim()) else {
        return Ok(false);
    };
    verify_external_hmac_sha256(&key(secret)?, data, &tag).map_err(|_| Refusal::Signature)
}

/// Vrai si `received` est le jeton `expected`, en temps constant : les deux étiquettes
/// HMAC-SHA256 (clé : le jeton attendu) sont comparées, jamais les jetons eux-mêmes.
pub fn same_token(expected: &SecretString, received: &str) -> Result<bool, Refusal> {
    let key = key(expected)?;
    let tag = sign_external_hmac_sha256(&key, expected.expose_secret().as_bytes())
        .map_err(|_| Refusal::Signature)?;
    verify_external_hmac_sha256(&key, received.as_bytes(), &tag).map_err(|_| Refusal::Signature)
}

fn signed(prefix: &str, body: &[u8]) -> Vec<u8> {
    let mut data = Vec::with_capacity(prefix.len() + body.len());
    data.extend_from_slice(prefix.as_bytes());
    data.extend_from_slice(body);
    data
}

/// Vérifie un message reçu (`headers` en minuscules, `body` tel que reçu, `items` : éléments du
/// lot déjà lus, pour un jeton lu dans le corps) avec le secret de signature du point d'arrivée.
pub fn verify(
    verification: &Verification<'_>,
    headers: &[(String, String)],
    body: &[u8],
    items: &[Value],
    secret: &SecretString,
    now: i64,
) -> Result<(), Refusal> {
    let accepted = match verification.scheme {
        "slack_v0" => {
            let seconds = timestamp(header(headers, "x-slack-request-timestamp"), now)?;
            let signature = header(headers, "x-slack-signature")
                .and_then(|value| value.strip_prefix("v0="))
                .ok_or(Refusal::Signature)?;
            hmac_matches(secret, &signed(&format!("v0:{seconds}:"), body), signature)?
        }
        "stripe_v1" => {
            let value = header(headers, "stripe-signature").ok_or(Refusal::Signature)?;
            let mut stamp = None;
            let mut signatures = Vec::new();
            for part in value.split(',') {
                match part.trim().split_once('=') {
                    Some(("t", text)) => stamp = Some(text),
                    Some(("v1", text)) if signatures.len() < MAX_STRIPE_SIGNATURES => {
                        signatures.push(text)
                    }
                    _ => {}
                }
            }
            let seconds = timestamp(stamp, now)?;
            let data = signed(&format!("{seconds}."), body);
            let mut matched = false;
            for signature in signatures {
                matched |= hmac_matches(secret, &data, signature)?;
            }
            matched
        }
        "hmac_sha256_hex" => {
            let name = verification.header.ok_or(Refusal::Signature)?;
            let value = header(headers, name).ok_or(Refusal::Signature)?;
            let signature = match verification.prefix {
                Some(prefix) => value.strip_prefix(prefix).ok_or(Refusal::Signature)?,
                None => value,
            };
            let data = match verification.timestamp_header {
                Some(stamp) => {
                    let seconds = timestamp(header(headers, stamp), now)?;
                    signed(&format!("{seconds}."), body)
                }
                None => body.to_vec(),
            };
            hmac_matches(secret, &data, signature)?
        }
        "shared_token" => match (verification.header, verification.pointer) {
            (Some(name), _) => {
                same_token(secret, header(headers, name).ok_or(Refusal::Signature)?)?
            }
            (None, Some(pointer)) => {
                if items.is_empty() {
                    return Err(Refusal::Signature);
                }
                let mut all = true;
                for item in items {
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
mod tests {
    use super::*;
    use serde_json::json;

    const NOW: i64 = 1_796_119_200;

    fn secret(text: &str) -> SecretString {
        SecretString::new(text.to_string()).expect("secret")
    }

    fn sign(secret: &str, data: &[u8]) -> String {
        let key =
            ExternalHmacKey::import(SecretBytes::new(secret.as_bytes().to_vec()).expect("octets"))
                .expect("clé");
        sign_external_hmac_sha256(&key, data)
            .expect("signature")
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect()
    }

    fn headers(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
        pairs
            .iter()
            .map(|(k, v)| ((*k).to_string(), (*v).to_string()))
            .collect()
    }

    fn scheme(trigger: &Value) -> Verification<'_> {
        Verification::of(trigger)
    }

    #[test]
    fn slack_signature_is_checked_with_its_timestamp() {
        let body = br#"{"type":"event_callback"}"#;
        let trigger = json!({ "verification": "slack_v0" });
        let good = format!(
            "v0={}",
            sign("s3cr3t", &signed(&format!("v0:{NOW}:"), body))
        );
        let ok = headers(&[
            ("x-slack-request-timestamp", &NOW.to_string()),
            ("x-slack-signature", &good),
        ]);
        assert_eq!(
            verify(&scheme(&trigger), &ok, body, &[], &secret("s3cr3t"), NOW),
            Ok(())
        );
        assert_eq!(
            verify(&scheme(&trigger), &ok, body, &[], &secret("autre"), NOW),
            Err(Refusal::Signature)
        );
        assert_eq!(
            verify(&scheme(&trigger), &ok, b"{}", &[], &secret("s3cr3t"), NOW),
            Err(Refusal::Signature)
        );
        assert_eq!(
            verify(
                &scheme(&trigger),
                &ok,
                body,
                &[],
                &secret("s3cr3t"),
                NOW + 301
            ),
            Err(Refusal::Timestamp)
        );
        let missing = headers(&[("x-slack-signature", &good)]);
        assert_eq!(
            verify(
                &scheme(&trigger),
                &missing,
                body,
                &[],
                &secret("s3cr3t"),
                NOW
            ),
            Err(Refusal::Timestamp)
        );
    }

    #[test]
    fn stripe_accepts_any_listed_v1_signature() {
        let body = br#"{"id":"evt_1"}"#;
        let trigger = json!({ "verification": "stripe_v1" });
        let good = sign("whsec_essai", &signed(&format!("{NOW}."), body));
        let header_value = format!("t={NOW},v1={},v1={good},v0=ignore", "0".repeat(64));
        let ok = headers(&[("stripe-signature", &header_value)]);
        assert_eq!(
            verify(
                &scheme(&trigger),
                &ok,
                body,
                &[],
                &secret("whsec_essai"),
                NOW
            ),
            Ok(())
        );
        let old = headers(&[("stripe-signature", &format!("t={},v1={good}", NOW - 600))]);
        assert_eq!(
            verify(
                &scheme(&trigger),
                &old,
                body,
                &[],
                &secret("whsec_essai"),
                NOW
            ),
            Err(Refusal::Timestamp)
        );
        let short = headers(&[("stripe-signature", &format!("t={NOW},v1=abc"))]);
        assert_eq!(
            verify(
                &scheme(&trigger),
                &short,
                body,
                &[],
                &secret("whsec_essai"),
                NOW
            ),
            Err(Refusal::Signature)
        );
    }

    #[test]
    fn generic_hmac_uses_the_declared_header_prefix_and_timestamp() {
        let body = br#"{"a":1}"#;
        let trigger = json!({ "verification": "hmac_sha256_hex", "signature": { "header": "x-lyxal-signature", "prefix": "sha256=", "timestamp_header": "x-lyxal-timestamp" } });
        let good = format!("sha256={}", sign("k", &signed(&format!("{NOW}."), body)));
        let ok = headers(&[
            ("x-lyxal-signature", &good),
            ("x-lyxal-timestamp", &NOW.to_string()),
        ]);
        assert_eq!(
            verify(&scheme(&trigger), &ok, body, &[], &secret("k"), NOW),
            Ok(())
        );
        let unprefixed = headers(&[
            ("x-lyxal-signature", &good[7..]),
            ("x-lyxal-timestamp", &NOW.to_string()),
        ]);
        assert_eq!(
            verify(&scheme(&trigger), &unprefixed, body, &[], &secret("k"), NOW),
            Err(Refusal::Signature)
        );
        // Sans horodatage déclaré (style GitHub) : HMAC du corps seul
        let plain = json!({ "verification": "hmac_sha256_hex", "signature": { "header": "x-hub-signature-256", "prefix": "sha256=" } });
        let github = headers(&[(
            "x-hub-signature-256",
            &format!("sha256={}", sign("k", body)),
        )]);
        assert_eq!(
            verify(&scheme(&plain), &github, body, &[], &secret("k"), NOW),
            Ok(())
        );
    }

    #[test]
    fn shared_tokens_are_compared_in_headers_or_in_each_item() {
        let header_trigger = json!({ "verification": "shared_token", "signature": { "header": "x-goog-channel-token" } });
        let ok = headers(&[("x-goog-channel-token", "jeton-canal")]);
        assert_eq!(
            verify(
                &scheme(&header_trigger),
                &ok,
                b"",
                &[],
                &secret("jeton-canal"),
                NOW
            ),
            Ok(())
        );
        let bad = headers(&[("x-goog-channel-token", "jeton-canaL")]);
        assert_eq!(
            verify(
                &scheme(&header_trigger),
                &bad,
                b"",
                &[],
                &secret("jeton-canal"),
                NOW
            ),
            Err(Refusal::Signature)
        );
        assert_eq!(
            verify(
                &scheme(&header_trigger),
                &[],
                b"",
                &[],
                &secret("jeton-canal"),
                NOW
            ),
            Err(Refusal::Signature)
        );
        let item_trigger =
            json!({ "verification": "shared_token", "signature": { "pointer": "/clientState" } });
        assert!(scheme(&item_trigger).reads_items());
        let items = [
            json!({ "clientState": "etat" }),
            json!({ "clientState": "etat" }),
        ];
        assert_eq!(
            verify(
                &scheme(&item_trigger),
                &[],
                b"",
                &items,
                &secret("etat"),
                NOW
            ),
            Ok(())
        );
        let mixed = [
            json!({ "clientState": "etat" }),
            json!({ "clientState": "autre" }),
        ];
        assert_eq!(
            verify(
                &scheme(&item_trigger),
                &[],
                b"",
                &mixed,
                &secret("etat"),
                NOW
            ),
            Err(Refusal::Signature)
        );
        assert_eq!(
            verify(&scheme(&item_trigger), &[], b"", &[], &secret("etat"), NOW),
            Err(Refusal::Signature)
        );
    }

    #[test]
    fn unknown_schemes_are_never_accepted() {
        let trigger = json!({ "verification": "none" });
        assert_eq!(
            verify(&scheme(&trigger), &[], b"{}", &[], &secret("x"), NOW),
            Err(Refusal::Signature)
        );
        assert_eq!(
            Refusal::Timestamp.code(),
            "CONNECT_WEBHOOK_TIMESTAMP_INVALID"
        );
    }
}
