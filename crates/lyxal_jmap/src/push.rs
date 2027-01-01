// SPDX-License-Identifier: AGPL-3.0-only

//! Notifications (RFC 8620 §7) : `StateChange`, `PushVerification`, `PushSubscription` et flux
//! EventSource. Aucune notification ne porte de contenu : des états seulement.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use serde::ser::SerializeMap;
use serde::{Serialize, Serializer};

use super::error::{MethodError, MethodErrorKind, SetError};
use super::fields::{Fields, FromJson};
use super::types::{Id, UtcDate};

/// Types de données au plus dans une liste de types.
pub const MAX_TYPES: usize = 64;
/// Longueur du nom d'un type au plus : la liste est gardée aussi longtemps que la connexion.
pub const MAX_TYPE_NAME_BYTES: usize = 64;
/// Longueur d'un texte d'abonnement (adresse, identifiant de l'appareil, code) au plus.
pub const MAX_PUSH_TEXT_BYTES: usize = 2_048;

/// Types de données dont un client veut les changements.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PushTypes {
    /// Tous.
    All,
    /// Ceux-là seulement. Un nom inconnu est gardé : il ne change jamais.
    Only(BTreeSet<String>),
}

impl PushTypes {
    /// Vrai si les changements de ce type sont voulus.
    pub fn contains(&self, name: &str) -> bool {
        match self {
            Self::All => true,
            Self::Only(names) => names.contains(name),
        }
    }

    /// Noms, pour une liste rangée ou rendue ; `None` pour tous.
    pub fn names(&self) -> Option<Vec<String>> {
        match self {
            Self::All => None,
            Self::Only(names) => Some(names.iter().cloned().collect()),
        }
    }

    pub(super) fn from_names(names: Option<Vec<String>>) -> Option<Self> {
        match names {
            None => Some(Self::All),
            Some(names) => {
                let bounded = names.len() <= MAX_TYPES
                    && names.iter().all(|name| name.len() <= MAX_TYPE_NAME_BYTES);
                bounded.then(|| Self::Only(names.into_iter().collect()))
            }
        }
    }
}

/// États changés (`StateChange`, §7.1).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StateChange {
    /// Nouvel état de chaque type changé, par compte.
    pub changed: BTreeMap<Id, BTreeMap<&'static str, String>>,
    /// État de l'ensemble, à redonner à la reconnexion (WebSocket seulement, RFC 8887 §4.3.5.1).
    pub push_state: Option<String>,
}

impl StateChange {
    /// Changements voulus ; `None` s'il n'en reste aucun, donc rien à envoyer.
    pub fn only(mut self, types: &PushTypes) -> Option<Self> {
        self.changed.retain(|_, states| {
            states.retain(|name, _| types.contains(name));
            !states.is_empty()
        });
        (!self.changed.is_empty()).then_some(self)
    }
}

impl Serialize for StateChange {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("@type", "StateChange")?;
        map.serialize_entry("changed", &self.changed)?;
        if let Some(push_state) = &self.push_state {
            map.serialize_entry("pushState", push_state)?;
        }
        map.end()
    }
}

/// Code envoyé à une adresse de notification pour prouver qu'elle est à la personne (§7.2.2).
#[derive(Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase", tag = "@type")]
pub struct PushVerification {
    /// Abonnement.
    pub push_subscription_id: Id,
    /// Code à renvoyer par `PushSubscription/set`.
    pub verification_code: String,
}

impl fmt::Debug for PushVerification {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PushVerification")
            .field("push_subscription_id", &self.push_subscription_id)
            .finish_non_exhaustive()
    }
}

/// Clés de chiffrement d'un abonnement (RFC 8291), décodées.
#[derive(Clone, PartialEq, Eq)]
pub struct PushKeys {
    /// Clé publique P-256 non compressée.
    pub p256dh: [u8; 65],
    /// Secret d'authentification.
    pub auth: [u8; 16],
}

impl fmt::Debug for PushKeys {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PushKeys").finish_non_exhaustive()
    }
}

impl FromJson for PushKeys {
    fn from_json(value: serde_json::Value) -> Option<Self> {
        let mut fields = Fields::from_json(value)?;
        let p256dh = decode_key::<65>(&fields.required::<String>("p256dh")?)
            .filter(|key| key.starts_with(&[4]))?;
        let auth = decode_key::<16>(&fields.required::<String>("auth")?)?;
        fields.object(Some(Self { p256dh, auth })).ok()
    }
}

/// Clé en base64url, avec ou sans remplissage.
fn decode_key<const N: usize>(text: &str) -> Option<[u8; N]> {
    URL_SAFE_NO_PAD
        .decode(text.trim_end_matches('='))
        .ok()?
        .try_into()
        .ok()
}

/// Abonnement à créer (§7.2).
#[derive(Clone, PartialEq, Eq)]
pub struct PushSubscriptionCreate {
    /// Identifiant de l'appareil et du logiciel, donné par le client.
    pub device_client_id: String,
    /// Adresse `https://` où envoyer.
    pub url: String,
    /// Clés de chiffrement.
    pub keys: Option<PushKeys>,
    /// Expiration demandée.
    pub expires: Option<UtcDate>,
    /// Types voulus.
    pub types: PushTypes,
}

impl fmt::Debug for PushSubscriptionCreate {
    /// L'adresse suffit pour écrire à l'appareil : jamais écrite.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PushSubscriptionCreate")
            .field("types", &self.types)
            .finish_non_exhaustive()
    }
}

fn bounded_text(fields: &mut Fields, name: &str, text: Option<String>) -> Option<String> {
    let text = text?;
    let valid = (1..=MAX_PUSH_TEXT_BYTES).contains(&text.len()) && !text.contains(char::is_control);
    if !valid {
        fields.reject(name);
    }
    valid.then_some(text)
}

impl PushSubscriptionCreate {
    /// Lit un objet de `create`.
    ///
    /// # Errors
    ///
    /// `invalidProperties` et les propriétés en cause.
    pub fn read(mut fields: Fields) -> Result<Self, SetError> {
        let device = fields.required("deviceClientId");
        let device_client_id = bounded_text(&mut fields, "deviceClientId", device);
        let url = fields.required("url");
        let url = bounded_text(&mut fields, "url", url);
        if url.as_ref().is_some_and(|url| !url.starts_with("https://")) {
            fields.reject("url");
        }
        let keys = fields.nullable("keys");
        let expires = fields.nullable("expires");
        // Le code est posé par le serveur : absent ou nul à la création
        if fields.nullable::<String>("verificationCode").is_some() {
            fields.reject("verificationCode");
        }
        let types = read_types(&mut fields).unwrap_or(PushTypes::All);
        let read = device_client_id
            .zip(url)
            .map(|(device_client_id, url)| Self {
                device_client_id,
                url,
                keys,
                expires,
                types,
            });
        fields.object(read)
    }
}

fn read_types(fields: &mut Fields) -> Option<PushTypes> {
    let types = PushTypes::from_names(fields.change("types")?);
    if types.is_none() {
        fields.reject("types");
    }
    types
}

/// Modification d'un abonnement : `None` pour ce qui ne change pas.
#[derive(Clone, PartialEq, Eq)]
pub struct PushSubscriptionUpdate {
    /// Code reçu à l'adresse de notification.
    pub verification_code: Option<String>,
    /// Nouvelle expiration ; `Some(None)` pour celle par défaut.
    pub expires: Option<Option<UtcDate>>,
    /// Nouveaux types voulus.
    pub types: Option<PushTypes>,
}

impl fmt::Debug for PushSubscriptionUpdate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PushSubscriptionUpdate")
            .field("expires", &self.expires)
            .field("types", &self.types)
            .finish_non_exhaustive()
    }
}

impl PushSubscriptionUpdate {
    /// Lit les propriétés changées, rendues par [`super::patch::PatchObject::changes`].
    ///
    /// # Errors
    ///
    /// `invalidProperties` : `deviceClientId`, `url` et `keys` sont immuables.
    pub fn read(mut fields: Fields) -> Result<Self, SetError> {
        let code = fields.value("verificationCode");
        let verification_code = bounded_text(&mut fields, "verificationCode", code);
        let expires = fields.change("expires");
        let types = read_types(&mut fields);
        fields.object(Some(Self {
            verification_code,
            expires,
            types,
        }))
    }
}

/// Abonnement rendu par `PushSubscription/get`, sans adresse ni clés.
#[derive(Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PushSubscription {
    /// Identifiant.
    pub id: Id,
    /// Identifiant de l'appareil et du logiciel.
    pub device_client_id: String,
    /// Code, une fois renvoyé par le client.
    pub verification_code: Option<String>,
    /// Expiration.
    pub expires: Option<UtcDate>,
    /// Types voulus ; `None` pour tous.
    pub types: Option<Vec<String>>,
}

impl PushSubscription {
    /// Propriétés rendues.
    pub const PROPERTIES: [&'static str; 5] = [
        "id",
        "deviceClientId",
        "verificationCode",
        "expires",
        "types",
    ];

    /// Propriétés à rendre.
    ///
    /// # Errors
    ///
    /// * `forbidden` si `url` ou `keys` est demandé (§7.2.1) ;
    /// * `invalidArguments` pour une propriété inconnue.
    pub fn select(requested: Option<&[String]>) -> Result<Vec<&'static str>, MethodError> {
        if requested.is_some_and(|names| names.iter().any(|name| name == "url" || name == "keys")) {
            return Err(MethodErrorKind::Forbidden.into());
        }
        super::method::select_properties(requested, &Self::PROPERTIES)
    }
}

/// Plus petit intervalle entre deux signes de vie d'EventSource, en secondes.
pub const MIN_PING_SECONDS: u64 = 30;
/// Plus grand intervalle.
pub const MAX_PING_SECONDS: u64 = 300;

/// Paramètres d'un flux EventSource (§7.3).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EventSourceParameters {
    /// Types voulus.
    pub types: PushTypes,
    /// Fermer le flux après le premier changement envoyé.
    pub close_after_state: bool,
    /// Secondes entre deux signes de vie, ramenées entre [`MIN_PING_SECONDS`] et
    /// [`MAX_PING_SECONDS`] ; `None` si le client n'en veut pas.
    pub ping: Option<u64>,
}

impl EventSourceParameters {
    /// Lit les trois paramètres, tous obligatoires ; `None` si l'un est mal formé (réponse
    /// HTTP 400).
    pub fn parse(types: &str, close_after: &str, ping: &str) -> Option<Self> {
        let types = match types {
            "*" => PushTypes::All,
            names => PushTypes::from_names(Some(
                names
                    .split(',')
                    .take(MAX_TYPES + 1)
                    .map(str::to_owned)
                    .collect(),
            ))?,
        };
        let close_after_state = match close_after {
            "state" => true,
            "no" => false,
            _ => return None,
        };
        if ping.is_empty() || !ping.bytes().all(|byte| byte.is_ascii_digit()) {
            return None;
        }
        let ping = match ping.parse::<u64>() {
            Ok(0) => None,
            Ok(seconds) => Some(seconds.clamp(MIN_PING_SECONDS, MAX_PING_SECONDS)),
            Err(_) => Some(MAX_PING_SECONDS),
        };
        Some(Self {
            types,
            close_after_state,
            ping,
        })
    }
}

/// Événement `state` d'un flux EventSource. `event_id` : ensemble des états, rendu par le client
/// dans `Last-Event-ID` à la reconnexion.
///
/// # Errors
///
/// [`fmt::Error`] si l'événement ne s'écrit pas ou si `event_id` sort de l'ASCII visible.
pub fn state_event(change: &StateChange, event_id: &str) -> Result<String, fmt::Error> {
    if !event_id.bytes().all(|byte| byte.is_ascii_graphic()) {
        return Err(fmt::Error);
    }
    let data = serde_json::to_string(change).map_err(|_| fmt::Error)?;
    Ok(format!("event: state\nid: {event_id}\ndata: {data}\n\n"))
}

/// Événement `ping` : l'intervalle appliqué.
pub fn ping_event(seconds: u64) -> String {
    format!("event: ping\ndata: {{\"interval\":{seconds}}}\n\n")
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use serde_json::{json, Value};

    fn fields(value: Value) -> Fields {
        Fields::from_json(value).unwrap()
    }

    fn id(text: &str) -> Id {
        Id::new(text).unwrap()
    }

    fn change() -> StateChange {
        // RFC 8620 §7.1.1
        StateChange {
            changed: BTreeMap::from([
                (
                    id("a3123"),
                    BTreeMap::from([
                        ("Email", "d35ecb040aab".to_owned()),
                        ("EmailDelivery", "428d565f2440".to_owned()),
                        ("CalendarEvent", "87accfac587a".to_owned()),
                    ]),
                ),
                (
                    id("a43461d"),
                    BTreeMap::from([
                        ("Mailbox", "0af7a512ce70".to_owned()),
                        ("CalendarEvent", "7a4297cecd76".to_owned()),
                    ]),
                ),
            ]),
            push_state: None,
        }
    }

    #[test]
    fn ecrit_les_objets_de_la_rfc() {
        assert_eq!(
            serde_json::to_value(change()).unwrap(),
            json!({
                "@type": "StateChange",
                "changed": {
                    "a3123": {
                        "Email": "d35ecb040aab",
                        "EmailDelivery": "428d565f2440",
                        "CalendarEvent": "87accfac587a"
                    },
                    "a43461d": {"Mailbox": "0af7a512ce70", "CalendarEvent": "7a4297cecd76"}
                }
            })
        );
        // RFC 8620 §7.2.3
        let verification = PushVerification {
            push_subscription_id: id("P43dcfa4-1dd4-41ef-9156-2c89b3b19c60"),
            verification_code: "da1f097b11ca17f06424e30bf02bfa67".into(),
        };
        assert_eq!(
            serde_json::to_value(&verification).unwrap(),
            json!({
                "@type": "PushVerification",
                "pushSubscriptionId": "P43dcfa4-1dd4-41ef-9156-2c89b3b19c60",
                "verificationCode": "da1f097b11ca17f06424e30bf02bfa67"
            })
        );
        assert!(!format!("{verification:?}").contains("da1f"));
    }

    #[test]
    fn refuse_une_liste_de_types_trop_longue() {
        let read = |count: usize, length: usize| {
            let names = (0..count).map(|number| format!("{number:0length$}"));
            PushTypes::from_names(Some(names.collect()))
        };
        assert!(read(MAX_TYPES, MAX_TYPE_NAME_BYTES).is_some());
        assert_eq!(read(MAX_TYPES + 1, 8), None);
        assert_eq!(read(1, MAX_TYPE_NAME_BYTES + 1), None);
        let long = "T".repeat(MAX_TYPE_NAME_BYTES + 1);
        assert_eq!(EventSourceParameters::parse(&long, "no", "0"), None);
    }

    #[test]
    fn ne_garde_que_les_types_voulus() {
        let only = |names: &[&str]| {
            PushTypes::from_names(Some(names.iter().map(|name| (*name).to_owned()).collect()))
                .unwrap()
        };
        let kept = change().only(&only(&["Mailbox"])).unwrap();
        assert_eq!(kept.changed.len(), 1);
        assert_eq!(kept.changed[&id("a43461d")].len(), 1);
        assert_eq!(change().only(&only(&["Quota"])), None);
        assert_eq!(change().only(&PushTypes::All), Some(change()));
    }

    #[test]
    fn lit_un_abonnement_de_la_rfc() {
        // RFC 8620 §7.2.3
        let created = PushSubscriptionCreate::read(fields(json!({
            "deviceClientId": "a889-ffea-910",
            "url": "https://example.com/push/?device=X8980fc&client=12c6d086",
            "types": null
        })))
        .unwrap();
        assert_eq!(created.types, PushTypes::All);
        assert_eq!(created.keys, None);
        assert!(!format!("{created:?}").contains("X8980fc"));

        let updated = PushSubscriptionUpdate::read(fields(json!({
            "verificationCode": "da1f097b11ca17f06424e30bf02bfa67"
        })))
        .unwrap();
        assert!(updated.verification_code.is_some());
        assert_eq!(updated.expires, None);
        // Prolongation (même section), puis retour à la valeur par défaut
        let updated = |expires: Value| {
            PushSubscriptionUpdate::read(fields(json!({"expires": expires, "types": ["Email"]})))
                .unwrap()
        };
        assert_eq!(
            updated(json!("2018-08-13T00:00:00Z")).expires,
            Some(UtcDate::parse("2018-08-13T00:00:00Z"))
        );
        assert_eq!(updated(Value::Null).expires, Some(None));
    }

    #[test]
    fn lit_les_cles_de_la_rfc_8291() {
        // RFC 8291 §5
        let keys = json!({
            "p256dh": "BCVxsr7N_eNgVRqvHtD0zTZsEc6-VV-JvLexhqUzORcxaOzi6-AYWXvTBHm4bjyPjs7Vd8pZGH6SRpkNtoIAiw4",
            "auth": "BTBZMqHH6r4Tts7J_aSIgg"
        });
        assert!(PushKeys::from_json(keys.clone()).is_some());
        for (name, bad) in [("p256dh", "BCVx"), ("auth", "BTBZ"), ("auth", "é")] {
            let mut keys = keys.clone();
            keys[name] = json!(bad);
            assert!(PushKeys::from_json(keys).is_none());
        }
    }

    #[test]
    fn refuse_les_abonnements_faux() {
        let error = PushSubscriptionCreate::read(fields(json!({
            "url": "http://example.com/", "verificationCode": "x", "keys": {}
        })))
        .unwrap_err();
        assert_eq!(
            error.detail("properties"),
            Some(&json!([
                "deviceClientId",
                "url",
                "keys",
                "verificationCode"
            ]))
        );
        let error = PushSubscriptionUpdate::read(fields(json!({"url": "https://a"}))).unwrap_err();
        assert_eq!(error.detail("properties"), Some(&json!(["url"])));
        let many: Vec<String> = (0..65).map(|n| n.to_string()).collect();
        assert!(PushSubscriptionUpdate::read(fields(json!({"types": many}))).is_err());
    }

    #[test]
    fn ne_rend_ni_adresse_ni_cles() {
        let select = |names: &[&str]| {
            let names: Vec<String> = names.iter().map(|name| (*name).to_owned()).collect();
            PushSubscription::select(Some(&names)).map_err(|error| error.kind)
        };
        assert_eq!(select(&["url"]), Err(MethodErrorKind::Forbidden));
        assert_eq!(select(&["keys", "id"]), Err(MethodErrorKind::Forbidden));
        assert_eq!(select(&["autre"]), Err(MethodErrorKind::InvalidArguments));
        assert_eq!(select(&["expires"]), Ok(vec!["id", "expires"]));
        assert_eq!(PushSubscription::select(None).unwrap().len(), 5);
    }

    #[test]
    fn lit_les_parametres_d_event_source() {
        let read = EventSourceParameters::parse;
        assert_eq!(
            read("*", "no", "0"),
            Some(EventSourceParameters {
                types: PushTypes::All,
                close_after_state: false,
                ping: None
            })
        );
        let some = read("Email,CalendarEvent", "state", "5").unwrap();
        assert!(some.types.contains("Email") && !some.types.contains("Mailbox"));
        assert!(some.close_after_state);
        assert_eq!(some.ping, Some(30));
        assert_eq!(
            read("*", "no", "99999999999999999999").unwrap().ping,
            Some(300)
        );
        for (types, close_after, ping) in [
            ("*", "oui", "0"),
            ("*", "no", ""),
            ("*", "no", "-1"),
            ("*", "no", "+1"),
            (",".repeat(70).as_str(), "no", "0"),
        ] {
            assert_eq!(read(types, close_after, ping), None);
        }
    }

    #[test]
    fn ecrit_le_flux_d_event_source() {
        let event = state_event(&change(), "e1-m2").unwrap();
        assert!(event.starts_with("event: state\nid: e1-m2\ndata: {\"@type\":\"StateChange\""));
        assert!(event.ends_with("}\n\n"));
        assert_eq!(event.lines().count(), 4);
        assert!(state_event(&change(), "a\nb").is_err());
        assert_eq!(ping_event(300), "event: ping\ndata: {\"interval\":300}\n\n");
    }
}
