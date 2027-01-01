// SPDX-License-Identifier: AGPL-3.0-only

//! Envoi (`EmailSubmission`, RFC 8621 §7), enveloppe SMTP et départ différé (RFC 4865).

use std::collections::{BTreeMap, HashSet};
use std::fmt;

use serde::Serialize;
use serde_json::{Map, Value};

use super::address::addresses;
use crate::mime;
use crate::smtp::xtext::{encode_utf8_addr_xtext, encode_xtext};
use crate::smtp::{parse_command, Body, MailFrom, Mailbox, RcptTo, Request};
use lyxal_jmap::error::{MethodError, SetError};
use lyxal_jmap::fields::{Fields, FromJson};
use lyxal_jmap::patch::PatchObject;
use lyxal_jmap::types::{Id, IdRef, UtcDate};

/// Refus propres à `EmailSubmission/set` : message qui ne peut partir tel quel, avec
/// `properties`.
pub const INVALID_EMAIL: &str = "invalidEmail";
/// Trop de destinataires, avec `maxRecipients`.
pub const TOO_MANY_RECIPIENTS: &str = "tooManyRecipients";
/// Aucun destinataire.
pub const NO_RECIPIENTS: &str = "noRecipients";
/// Adresses de destinataires fausses, avec `invalidRecipients`.
pub const INVALID_RECIPIENTS: &str = "invalidRecipients";
/// Adresse de retour non permise.
pub const FORBIDDEN_MAIL_FROM: &str = "forbiddenMailFrom";
/// La personne ne peut rien envoyer.
pub const FORBIDDEN_TO_SEND: &str = "forbiddenToSend";
/// Envoi parti : plus annulable.
pub const CANNOT_UNSEND: &str = "cannotUnsend";

/// Paramètres SMTP d'une adresse au plus.
pub const MAX_PARAMETERS: usize = 16;
/// Longueur d'une valeur de paramètre SMTP au plus, en octets.
pub const MAX_PARAMETER_BYTES: usize = 1_024;
/// Destinataires lus au plus ; la limite de l'organisation, plus basse, s'applique ensuite.
pub const MAX_RECIPIENTS: usize = 5_000;

/// Adresse de l'enveloppe et ses paramètres SMTP.
#[derive(Clone, PartialEq, Eq, Serialize)]
pub struct EnvelopeAddress {
    /// Adresse ; vide permis pour l'adresse de retour seulement.
    pub email: String,
    /// Paramètres, noms en majuscules ; `None` pour une valeur absente.
    pub parameters: Option<BTreeMap<String, Option<String>>>,
}

/// Enveloppe SMTP.
#[derive(Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Envelope {
    /// Adresse de retour.
    pub mail_from: EnvelopeAddress,
    /// Destinataires.
    pub rcpt_to: Vec<EnvelopeAddress>,
}

impl fmt::Debug for EnvelopeAddress {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("EnvelopeAddress").finish_non_exhaustive()
    }
}

impl fmt::Debug for Envelope {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Envelope")
            .field("rcpt_to", &self.rcpt_to.len())
            .finish_non_exhaustive()
    }
}

impl FromJson for EnvelopeAddress {
    fn from_json(value: Value) -> Option<Self> {
        let mut fields = Fields::from_json(value)?;
        let email: Option<String> = fields.required("email");
        let parameters = match fields.nullable::<Map<String, Value>>("parameters") {
            None => None,
            Some(members) => Some(parameters(members)?),
        };
        fields
            .object(email.map(|email| Self { email, parameters }))
            .ok()
            .filter(|address| !address.email.contains(char::is_control))
    }
}

impl EnvelopeAddress {
    /// Adresse de retour et paramètres, lus par les règles de `MAIL FROM`. `None` si l'adresse est
    /// fausse ou si un paramètre est faux ou non servi. Le départ différé se lit par
    /// [`Envelope::release`].
    pub fn mail_from(&self) -> Option<MailFrom> {
        let path = match self.email.as_str() {
            "" => String::new(),
            email => Mailbox::parse(email)?.to_string(),
        };
        let mut line = format!("MAIL FROM:<{path}>");
        let asked = |name: &str| {
            let parameters = self.parameters.as_ref();
            parameters.is_some_and(|parameters| parameters.contains_key(name))
        };
        if !path.is_ascii() && !asked("SMTPUTF8") {
            line.push_str(" SMTPUTF8");
        }
        self.write_parameters(&mut line)?;
        match parse_command(line.as_bytes()) {
            Ok(Request::Mail(mail))
                if !mail.uses_auth()
                    && mail.body != Some(Body::BinaryMime)
                    && (mail.dsn_envid.is_none() || mail.decoded_envid().is_some()) =>
            {
                Some(mail)
            }
            _ => None,
        }
    }

    /// Destinataire et paramètres, lus par les règles de `RCPT TO`. `None` si l'adresse est fausse
    /// ou si un paramètre est faux ou non servi.
    pub fn rcpt_to(&self) -> Option<RcptTo> {
        let mut line = format!("RCPT TO:<{}>", Mailbox::parse(&self.email)?);
        self.write_parameters(&mut line)?;
        match parse_command(line.as_bytes()) {
            Ok(Request::Rcpt(rcpt)) => Some(rcpt),
            _ => None,
        }
    }

    /// Paramètres sous leur forme SMTP. Le client les donne décodés (RFC 8621 §7) ; `None` pour une
    /// valeur qui en cacherait un autre.
    fn write_parameters(&self, line: &mut String) -> Option<()> {
        for (name, value) in self.parameters.iter().flatten() {
            if matches!(name.as_str(), "HOLDFOR" | "HOLDUNTIL") {
                continue;
            }
            let value = match (name.as_str(), value) {
                (_, None) => None,
                ("ENVID", Some(value)) => Some(encode_xtext(value.as_bytes())),
                ("ORCPT", Some(value)) => {
                    let (address_type, address) = value.split_once(';')?;
                    let address = if address_type.eq_ignore_ascii_case("utf-8") {
                        encode_utf8_addr_xtext(address)
                    } else {
                        encode_xtext(address.as_bytes())
                    };
                    Some(format!("{address_type};{address}"))
                }
                (_, Some(value)) => Some(value.clone()),
            };
            line.push(' ');
            line.push_str(name);
            if let Some(value) = value {
                if value.contains(char::is_whitespace) {
                    return None;
                }
                line.push('=');
                line.push_str(&value);
            }
        }
        Some(())
    }
}

/// Paramètres SMTP : nom `esmtp-keyword` (RFC 5321 §4.1.2), valeur sans caractère de commande.
fn parameters(members: Map<String, Value>) -> Option<BTreeMap<String, Option<String>>> {
    if members.len() > MAX_PARAMETERS {
        return None;
    }
    let mut parameters = BTreeMap::new();
    for (name, value) in members {
        let name = name.to_ascii_uppercase();
        let named = name.starts_with(|c: char| c.is_ascii_alphanumeric())
            && name.len() <= 64
            && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-');
        let value = match value {
            Value::Null => None,
            Value::String(value)
                if value.len() <= MAX_PARAMETER_BYTES && !value.contains(char::is_control) =>
            {
                Some(value)
            }
            _ => return None,
        };
        if !named || parameters.insert(name, value).is_some() {
            return None;
        }
    }
    Some(parameters)
}

impl FromJson for Envelope {
    fn from_json(value: Value) -> Option<Self> {
        let mut fields = Fields::from_json(value)?;
        let mail_from = fields.required("mailFrom");
        let rcpt_to: Option<Vec<EnvelopeAddress>> = fields.required("rcptTo");
        fields
            .object(
                mail_from
                    .zip(rcpt_to)
                    .map(|(mail_from, rcpt_to)| Self { mail_from, rcpt_to }),
            )
            .ok()
            .filter(|envelope| {
                envelope.rcpt_to.len() <= MAX_RECIPIENTS
                    && envelope.rcpt_to.iter().all(|to| !to.email.is_empty())
            })
    }
}

/// Départ différé demandé (RFC 4865 §3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Release {
    /// `HOLDFOR` : après ce nombre de secondes.
    After(u32),
    /// `HOLDUNTIL` : à cet instant.
    At(UtcDate),
}

impl Envelope {
    /// Enveloppe tirée du message quand le client n'en donne pas (§7) : `Sender`, sinon `From`,
    /// et les adresses distinctes de `To`, `Cc` et `Bcc`. L'adresse de retour reste à remplacer
    /// par celle de l'identité si l'identité ne la permet pas.
    ///
    /// # Errors
    ///
    /// * [`INVALID_EMAIL`] sans adresse d'expéditeur, ou avec plusieurs ;
    /// * [`NO_RECIPIENTS`] sans destinataire.
    pub fn from_email(envelope: &mime::Envelope) -> Result<Self, SetError> {
        let (property, senders) = if envelope.sender.is_empty() {
            ("from", &envelope.from)
        } else {
            ("sender", &envelope.sender)
        };
        let invalid =
            || SetError::new(INVALID_EMAIL).with("properties", vec![Value::from(property)]);
        let mut senders = addresses(senders).into_iter();
        let mail_from = senders
            .next()
            .filter(|sender| !sender.email.is_empty())
            .ok_or_else(invalid)?;
        if senders.next().is_some() {
            return Err(invalid());
        }
        let plain = |email| EnvelopeAddress {
            email,
            parameters: None,
        };
        let mut seen = HashSet::new();
        let rcpt_to: Vec<_> = [&envelope.to, &envelope.cc, &envelope.bcc]
            .into_iter()
            .flat_map(|entries| addresses(entries))
            .filter(|to| !to.email.is_empty() && seen.insert(to.email.clone()))
            .map(|to| plain(to.email))
            .collect();
        if rcpt_to.is_empty() {
            return Err(SetError::new(NO_RECIPIENTS));
        }
        Ok(Self {
            mail_from: plain(mail_from.email),
            rcpt_to,
        })
    }

    /// Départ différé demandé par les paramètres de l'adresse de retour ; `None` pour partir tout
    /// de suite.
    ///
    /// # Errors
    ///
    /// `invalidProperties` (`envelope`) si la valeur est fausse ou si les deux paramètres sont là.
    pub fn release(&self) -> Result<Option<Release>, SetError> {
        let invalid = || SetError::invalid_properties(["envelope"]);
        let Some(parameters) = &self.mail_from.parameters else {
            return Ok(None);
        };
        match (parameters.get("HOLDFOR"), parameters.get("HOLDUNTIL")) {
            (None, None) => Ok(None),
            (Some(Some(seconds)), None)
                if (1..=9).contains(&seconds.len())
                    && seconds.bytes().all(|byte| byte.is_ascii_digit()) =>
            {
                let seconds = seconds.parse().map_err(|_| invalid())?;
                Ok(Some(Release::After(seconds)))
            }
            (None, Some(Some(date))) => {
                // RFC 4865 renvoie à la RFC 3339 : tout décalage horaire est permis
                let date = lyxal_jmap::types::Date::parse(date).ok_or_else(invalid)?;
                let date = UtcDate::new(date.get()).ok_or_else(invalid)?;
                Ok(Some(Release::At(date)))
            }
            _ => Err(invalid()),
        }
    }
}

/// Possibilité d'annuler un envoi.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum UndoStatus {
    /// Encore annulable.
    Pending,
    /// Parti vers un destinataire au moins.
    Final,
    /// Annulé.
    Canceled,
}

/// Remise à un destinataire.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Delivered {
    /// En file.
    Queued,
    /// Remis.
    Yes,
    /// Refusé pour de bon.
    No,
    /// Relayé, suite inconnue.
    Unknown,
}

/// Lecture par un destinataire.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Displayed {
    /// Inconnue.
    Unknown,
    /// Message affiché.
    Yes,
}

/// État d'un destinataire.
#[derive(Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeliveryStatus {
    /// Dernière réponse SMTP, sur une ligne.
    pub smtp_reply: String,
    /// Remise.
    pub delivered: Delivered,
    /// Lecture.
    pub displayed: Displayed,
}

/// Envoi.
#[derive(Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EmailSubmission {
    /// Identifiant.
    pub id: Id,
    /// Identité utilisée.
    pub identity_id: Id,
    /// Message envoyé.
    pub email_id: Id,
    /// Fil du message.
    pub thread_id: Id,
    /// Enveloppe.
    pub envelope: Option<Envelope>,
    /// Date de départ.
    pub send_at: UtcDate,
    /// Possibilité d'annuler.
    pub undo_status: UndoStatus,
    /// État de chaque destinataire, par adresse.
    pub delivery_status: Option<BTreeMap<String, DeliveryStatus>>,
    /// Avis de remise reçus, du plus ancien au plus récent.
    pub dsn_blob_ids: Vec<Id>,
    /// Avis de lecture reçus.
    pub mdn_blob_ids: Vec<Id>,
}

impl fmt::Debug for DeliveryStatus {
    /// La réponse SMTP cite souvent l'adresse : jamais écrite.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DeliveryStatus")
            .field("delivered", &self.delivered)
            .field("displayed", &self.displayed)
            .finish_non_exhaustive()
    }
}

impl fmt::Debug for EmailSubmission {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("EmailSubmission")
            .field("id", &self.id)
            .field("undo_status", &self.undo_status)
            .finish_non_exhaustive()
    }
}

impl EmailSubmission {
    /// Propriétés rendues.
    pub const PROPERTIES: [&'static str; 10] = [
        "id",
        "identityId",
        "emailId",
        "threadId",
        "envelope",
        "sendAt",
        "undoStatus",
        "deliveryStatus",
        "dsnBlobIds",
        "mdnBlobIds",
    ];
    /// Propriétés fixes, pour [`PatchObject::changes`] : toutes sauf `undoStatus`.
    pub const FIXED: [&'static str; 9] = [
        "id",
        "identityId",
        "emailId",
        "threadId",
        "envelope",
        "sendAt",
        "deliveryStatus",
        "dsnBlobIds",
        "mdnBlobIds",
    ];
}

/// Envoi à créer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SubmissionCreate {
    /// Identité.
    pub identity_id: IdRef,
    /// Message.
    pub email_id: IdRef,
    /// Enveloppe ; `None` : [`Envelope::from_email`].
    pub envelope: Option<Envelope>,
}

impl SubmissionCreate {
    /// Lit un objet de `create`.
    ///
    /// # Errors
    ///
    /// `invalidProperties` et les propriétés en cause.
    pub fn read(mut fields: Fields) -> Result<Self, SetError> {
        let identity_id = fields.required("identityId");
        let email_id = fields.required("emailId");
        let envelope = fields.nullable("envelope");
        // Posé par le serveur, qui rend la vraie valeur. Le logiciel `meli` écrit toujours « final »
        // et ne lit pas les refus : il annoncerait un envoi qui n'a pas eu lieu
        let status: Option<String> = fields.nullable("undoStatus");
        if status.is_some_and(|status| !matches!(status.as_str(), "pending" | "final")) {
            fields.reject("undoStatus");
        }
        fields.object(
            identity_id
                .zip(email_id)
                .map(|(identity_id, email_id)| Self {
                    identity_id,
                    email_id,
                    envelope,
                }),
        )
    }
}

/// Lit une modification d'envoi, rendue par [`PatchObject::changes`] : vrai s'il faut l'annuler,
/// faux si rien ne change.
///
/// # Errors
///
/// `invalidProperties` pour tout autre changement.
pub fn read_cancel(mut changes: Fields) -> Result<bool, SetError> {
    let status: Option<String> = changes.value("undoStatus");
    if status.as_deref().is_some_and(|status| status != "canceled") {
        changes.reject("undoStatus");
    }
    changes.object(Some(status.is_some()))
}

/// Arguments propres à `EmailSubmission/set` (§7.5) : changements à faire aux messages des envois
/// réussis, en un seul `Email/set` implicite.
#[derive(Debug)]
pub struct OnSuccess {
    /// Modifications du message de chaque envoi.
    pub update_email: Vec<(IdRef, Result<PatchObject, SetError>)>,
    /// Envois dont le message est à détruire.
    pub destroy_email: Vec<IdRef>,
}

impl OnSuccess {
    /// Lit `onSuccessUpdateEmail` et `onSuccessDestroyEmail`.
    ///
    /// # Errors
    ///
    /// `invalidArguments` pour un identifiant ou un objet mal formé.
    pub fn read(fields: &mut Fields) -> Result<Self, MethodError> {
        let update_email = fields
            .nullable::<Map<String, Value>>("onSuccessUpdateEmail")
            .unwrap_or_default()
            .into_iter()
            .map(|(id, patch)| {
                let patch = Map::from_json(patch)?;
                Some((IdRef::new(&id)?, PatchObject::parse(patch)))
            })
            .collect::<Option<_>>()
            .ok_or_else(|| MethodError::invalid_arguments(["onSuccessUpdateEmail"]))?;
        Ok(Self {
            update_email,
            destroy_email: fields.nullable("onSuccessDestroyEmail").unwrap_or_default(),
        })
    }

    /// Vrai si aucun changement n'est demandé : pas d'`Email/set` implicite.
    pub fn is_empty(&self) -> bool {
        self.update_email.is_empty() && self.destroy_email.is_empty()
    }
}

/// Condition d'`EmailSubmission/query` : tous les membres présents doivent convenir.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SubmissionCondition {
    /// Identité parmi celles-ci.
    pub identity_ids: Option<Vec<Id>>,
    /// Message parmi ceux-ci.
    pub email_ids: Option<Vec<Id>>,
    /// Fil parmi ceux-ci.
    pub thread_ids: Option<Vec<Id>>,
    /// Possibilité d'annuler.
    pub undo_status: Option<UndoStatus>,
    /// Départ avant cette date.
    pub before: Option<UtcDate>,
    /// Départ à cette date ou après.
    pub after: Option<UtcDate>,
}

impl SubmissionCondition {
    /// Lit une condition.
    ///
    /// # Errors
    ///
    /// `invalidArguments` pour un membre inconnu ou une valeur fausse.
    pub fn read(mut fields: Fields) -> Result<Self, MethodError> {
        let undo_status: Option<String> = fields.value("undoStatus");
        let undo_status = match undo_status.as_deref() {
            None => None,
            Some("pending") => Some(UndoStatus::Pending),
            Some("final") => Some(UndoStatus::Final),
            Some("canceled") => Some(UndoStatus::Canceled),
            Some(_) => {
                fields.reject("undoStatus");
                None
            }
        };
        let condition = Self {
            identity_ids: fields.value("identityIds"),
            email_ids: fields.value("emailIds"),
            thread_ids: fields.value("threadIds"),
            undo_status,
            before: fields.value("before"),
            after: fields.value("after"),
        };
        fields.arguments(Some(condition))
    }
}

/// Clé de tri d'`EmailSubmission/query`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SubmissionSort {
    /// Message.
    EmailId,
    /// Fil.
    ThreadId,
    /// Date de départ.
    SendAt,
}

impl SubmissionSort {
    /// Lit une clé, pour [`lyxal_jmap::method::read_sort`]. La RFC nomme `sentAt` le tri de
    /// la propriété `sendAt` (§7.3) : les deux noms sont admis.
    pub fn read(property: &str, _: &mut Fields) -> Option<Self> {
        match property {
            "emailId" => Some(Self::EmailId),
            "threadId" => Some(Self::ThreadId),
            "sentAt" | "sendAt" => Some(Self::SendAt),
            _ => None,
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::mime::{parse, MimeLimits};
    use serde_json::json;

    fn fields(value: Value) -> Fields {
        Fields::from_json(value).unwrap()
    }

    fn envelope(parameters: Value) -> Option<Envelope> {
        Envelope::from_json(json!({
            "mailFrom": {"email": "john@example.com", "parameters": parameters},
            "rcptTo": [{"email": "jane@example.com", "parameters": null}]
        }))
    }

    #[test]
    fn rejoue_l_envoi_de_la_rfc() {
        // RFC 8621 §7.5.1
        let mut set = fields(json!({
            "onSuccessUpdateEmail": {"#k1490": {
                "mailboxIds/7cb4e8ee-df87-4757-b9c4-2ea1ca41b38e": null,
                "mailboxIds/73dbcb4b-bffc-48bd-8c2a-a2e91ca672f6": true,
                "keywords/$draft": null
            }}
        }));
        let on_success = OnSuccess::read(&mut set).unwrap();
        set.arguments(Some(())).unwrap();
        assert!(!on_success.is_empty());
        let (id, patch) = &on_success.update_email[0];
        assert_eq!(*id, IdRef::new("#k1490").unwrap());
        assert_eq!(patch.as_ref().unwrap().iter().count(), 3);

        // Requête de `meli`
        let meli = |status: &str| {
            SubmissionCreate::read(fields(json!({
                "identityId": "i", "emailId": "e", "envelope": null, "undoStatus": status
            })))
        };
        assert!(meli("final").unwrap().envelope.is_none());
        assert!(meli("canceled").is_err());

        let created = SubmissionCreate::read(fields(json!({
            "identityId": "I64588216",
            "emailId": "M7f6ed5bcfd7e2604d1753f6c",
            "envelope": {
                "mailFrom": {"email": "john@example.com", "parameters": null},
                "rcptTo": [{"email": "jane@example.com", "parameters": null}]
            }
        })))
        .unwrap();
        assert!(!format!("{created:?}").contains("example.com"));
        let envelope = created.envelope.unwrap();
        assert_eq!(envelope.release(), Ok(None));
        assert_eq!(
            serde_json::to_value(&envelope).unwrap()["rcptTo"],
            json!([{"email": "jane@example.com", "parameters": null}])
        );
        assert!(OnSuccess::read(&mut fields(json!({"onSuccessUpdateEmail": {"a": 1}}))).is_err());
    }

    #[test]
    fn lit_les_parametres_comme_smtp() {
        let address = |email: &str, parameters: Value| EnvelopeAddress {
            email: email.to_owned(),
            parameters: parameters_of(parameters),
        };
        let mail = address(
            "john@example.com",
            json!({"HOLDFOR": "60", "ENVID": "a+b c", "RET": "hdrs", "REQUIRETLS": null, "SIZE": "12"}),
        );
        let mail = mail.mail_from().unwrap();
        // Valeurs données décodées
        assert_eq!(mail.decoded_envid().as_deref(), Some("a+b c"));
        assert!(mail.requiretls && !mail.smtputf8);
        assert_eq!(mail.size, Some(12));
        assert_eq!(
            address("", json!({})).mail_from().unwrap().reverse_path,
            crate::smtp::ReversePath::Null
        );
        assert!(
            address("jérôme@example.com", json!({}))
                .mail_from()
                .unwrap()
                .smtputf8
        );
        for (email, bad) in [
            ("john", json!({})),
            ("john@example.com> SIZE=1", json!({})),
            ("john@example.com", json!({"BY": "120;R"})),
            ("john@example.com", json!({"AUTH": "<>"})),
            ("john@example.com", json!({"BODY": "BINARYMIME"})),
            ("john@example.com", json!({"SIZE": "1 RET=FULL"})),
            ("john@example.com", json!({"ENVID": "é"})),
            ("john@example.com", json!({"REQUIRETLS": "1"})),
        ] {
            assert!(
                address(email, bad.clone()).mail_from().is_none(),
                "{email} {bad}"
            );
        }
        let rcpt = address(
            "jane@example.com",
            json!({"NOTIFY": "SUCCESS,DELAY", "ORCPT": "rfc822;jane+1@example.com"}),
        );
        let rcpt = rcpt.rcpt_to().unwrap();
        let notify = rcpt.dsn_notify.unwrap();
        assert!(notify.success && notify.delay && !notify.failure);
        let orcpt = rcpt.dsn_orcpt.unwrap();
        assert_eq!(orcpt.address, "jane+2B1@example.com");
        for bad in [
            json!({"NOTIFY": "NEVER,DELAY"}),
            json!({"ORCPT": "jane@example.com"}),
            json!({"RET": "FULL"}),
        ] {
            assert!(
                address("jane@example.com", bad.clone()).rcpt_to().is_none(),
                "{bad}"
            );
        }
    }

    fn parameters_of(value: Value) -> Option<BTreeMap<String, Option<String>>> {
        parameters(Map::from_json(value)?)
    }

    #[test]
    fn lit_le_depart_differe() {
        let release = |parameters| envelope(parameters).unwrap().release();
        assert_eq!(
            release(json!({"holdfor": "86400"})),
            Ok(Some(Release::After(86_400)))
        );
        let at = UtcDate::parse("2026-12-30T07:00:00Z").unwrap();
        assert_eq!(
            release(json!({"HOLDUNTIL": "2026-12-30T08:00:00+01:00"})),
            Ok(Some(Release::At(at)))
        );
        for bad in [
            json!({"HOLDFOR": null}),
            json!({"HOLDFOR": "-1"}),
            json!({"HOLDFOR": "1234567890"}),
            json!({"HOLDUNTIL": "demain"}),
            json!({"HOLDFOR": "1", "HOLDUNTIL": "2026-12-30T08:00:00Z"}),
        ] {
            assert!(release(bad.clone()).is_err(), "{bad}");
        }
    }

    #[test]
    fn refuse_les_parametres_qui_cassent_la_commande() {
        for bad in [
            json!({"A B": null}),
            json!({"": null}),
            json!({"ENVID": "a\r\nDATA"}),
            json!({"SIZE": 3}),
            json!({"Ret": "HDRS", "RET": "FULL"}),
        ] {
            assert_eq!(envelope(bad.clone()), None, "{bad}");
        }
        let empty = json!({"mailFrom": {"email": ""}, "rcptTo": [{"email": ""}]});
        assert_eq!(Envelope::from_json(empty), None);
        assert!(Envelope::from_json(json!({"mailFrom": {"email": ""}, "rcptTo": []})).is_some());
    }

    #[test]
    fn tire_l_enveloppe_du_message() {
        let from_email = |raw: &str| {
            let message = parse(raw.as_bytes(), &MimeLimits::default()).unwrap();
            Envelope::from_email(&message.envelope)
        };
        let made = from_email(
            "From: a@x, b@x\r\nSender: a@x\r\nTo: Amis: c@x, d@x;\r\nCc: c@x\r\nBcc: e@x\r\n\r\n",
        )
        .unwrap();
        assert_eq!(made.mail_from.email, "a@x");
        let to: Vec<&str> = made.rcpt_to.iter().map(|to| to.email.as_str()).collect();
        assert_eq!(to, ["c@x", "d@x", "e@x"]);
        let kind = |raw| from_email(raw).unwrap_err().kind();
        assert_eq!(kind("From: a@x, b@x\r\nTo: c@x\r\n\r\n"), INVALID_EMAIL);
        assert_eq!(kind("To: c@x\r\n\r\n"), INVALID_EMAIL);
        assert_eq!(kind("From: a@x\r\n\r\n"), NO_RECIPIENTS);
    }

    #[test]
    fn annule_seulement() {
        assert_eq!(
            read_cancel(fields(json!({"undoStatus": "canceled"}))),
            Ok(true)
        );
        assert_eq!(read_cancel(fields(json!({}))), Ok(false));
        assert!(read_cancel(fields(json!({"undoStatus": "final"}))).is_err());
        assert!(read_cancel(fields(json!({"sendAt": "2026-12-30T08:00:00Z"}))).is_err());
    }

    #[test]
    fn lit_la_condition() {
        let condition = SubmissionCondition::read(fields(json!({
            "identityIds": ["a"], "undoStatus": "pending", "before": "2026-12-30T08:00:00Z"
        })))
        .unwrap();
        assert_eq!(condition.undo_status, Some(UndoStatus::Pending));
        assert!(SubmissionCondition::read(fields(json!({"undoStatus": "x"}))).is_err());
        assert!(SubmissionCondition::read(fields(json!({"after": "hier"}))).is_err());
    }

    #[test]
    fn ecrit_un_envoi() {
        let submission = EmailSubmission {
            id: Id::new("ES-1").unwrap(),
            identity_id: Id::new("I1").unwrap(),
            email_id: Id::new("M1").unwrap(),
            thread_id: Id::new("T1").unwrap(),
            envelope: None,
            send_at: UtcDate::parse("2026-12-30T08:00:00Z").unwrap(),
            undo_status: UndoStatus::Final,
            delivery_status: Some(BTreeMap::from([(
                "jane@example.com".to_owned(),
                DeliveryStatus {
                    smtp_reply: "250 2.0.0 OK".into(),
                    delivered: Delivered::Unknown,
                    displayed: Displayed::Unknown,
                },
            )])),
            dsn_blob_ids: vec![],
            mdn_blob_ids: vec![],
        };
        let written = serde_json::to_value(&submission).unwrap();
        assert_eq!(
            written["deliveryStatus"]["jane@example.com"],
            json!({"smtpReply": "250 2.0.0 OK", "delivered": "unknown", "displayed": "unknown"})
        );
        let members: Vec<&String> = written.as_object().unwrap().keys().collect();
        let mut names = EmailSubmission::PROPERTIES.to_vec();
        names.sort_unstable();
        assert_eq!(members, names);
        assert!(!format!("{submission:?}").contains("jane"));
    }
}
