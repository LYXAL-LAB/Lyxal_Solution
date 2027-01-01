// SPDX-License-Identifier: AGPL-3.0-only

//! Message (`Email`, RFC 8621 §4) : propriétés demandées, et arguments d'`Email/get`,
//! `Email/set` (modification), `Email/copy`, `Email/import` et `Email/parse`. La création est dans
//! [`super::draft`], la recherche dans [`super::search`].

use std::collections::{BTreeMap, BTreeSet, HashSet};

use mail_parser::HeaderForm as ParserForm;
use serde::Serialize;
use serde_json::{Map, Value};

use super::address::addresses;
use super::header::{clean_text, HeaderProperty};
use crate::imap::{Flag, Keyword};
use crate::mime::{self, AddressEntry};
use lyxal_jmap::error::{MethodError, MethodErrorKind, SetError};
use lyxal_jmap::fields::{Fields, TrueSet};
use lyxal_jmap::method::MAX_PROPERTIES;
use lyxal_jmap::patch::PatchObject;
use lyxal_jmap::request::{CoreLimits, CreatedIds};
use lyxal_jmap::types::{Date, Id, IdRef, UtcDate};

/// Mots-clés d'un message au plus.
pub const MAX_KEYWORDS: usize = 1_000;
/// Refus propres aux messages : trop de mots-clés.
pub const TOO_MANY_KEYWORDS: &str = "tooManyKeywords";
/// Plus d'un dossier : un message est dans un seul dossier (`maxMailboxesPerEmail` : 1).
pub const TOO_MANY_MAILBOXES: &str = "tooManyMailboxes";
/// Contenus introuvables, avec `notFound`.
pub const BLOB_NOT_FOUND: &str = "blobNotFound";

macro_rules! properties {
    ($(#[$doc:meta])* $type:ident { $($variant:ident = $name:literal,)* }) => {
        $(#[$doc])*
        #[derive(Clone, Debug, PartialEq, Eq)]
        pub enum $type {
            $(#[doc = concat!("`", $name, "`.")] $variant,)*
            /// Champ d'en-tête (`header:…`).
            Header(HeaderProperty),
        }

        impl $type {
            /// Propriété de ce nom ; `None` si elle n'existe pas ou demande une forme interdite.
            pub fn parse(name: &str) -> Option<Self> {
                match name {
                    $($name => Some(Self::$variant),)*
                    _ => HeaderProperty::parse(name).map(Self::Header),
                }
            }

            /// Nom à rendre, tel que demandé.
            pub fn name(&self) -> &str {
                match self {
                    $(Self::$variant => $name,)*
                    Self::Header(header) => header.requested(),
                }
            }

            /// Lit une liste de propriétés, sans doublon.
            fn parse_all(names: &[String], argument: &str) -> Result<Vec<Self>, MethodError> {
                if names.len() > MAX_PROPERTIES {
                    return Err(MethodErrorKind::RequestTooLarge.into());
                }
                let mut seen = HashSet::with_capacity(names.len());
                names
                    .iter()
                    .filter(|name| seen.insert(name.as_str()))
                    .map(|name| Self::parse(name))
                    .collect::<Option<_>>()
                    .ok_or_else(|| MethodError::invalid_arguments([argument]))
            }
        }
    };
}

properties! {
    /// Propriété d'un message.
    EmailProperty {
        Id = "id",
        BlobId = "blobId",
        ThreadId = "threadId",
        MailboxIds = "mailboxIds",
        Keywords = "keywords",
        Size = "size",
        ReceivedAt = "receivedAt",
        MessageId = "messageId",
        InReplyTo = "inReplyTo",
        References = "references",
        Sender = "sender",
        From = "from",
        To = "to",
        Cc = "cc",
        Bcc = "bcc",
        ReplyTo = "replyTo",
        Subject = "subject",
        SentAt = "sentAt",
        HasAttachment = "hasAttachment",
        Preview = "preview",
        BodyValues = "bodyValues",
        TextBody = "textBody",
        HtmlBody = "htmlBody",
        Attachments = "attachments",
        BodyStructure = "bodyStructure",
        Headers = "headers",
    }
}

properties! {
    /// Propriété d'une partie (`EmailBodyPart`, §4.1.4).
    BodyProperty {
        PartId = "partId",
        BlobId = "blobId",
        Size = "size",
        Name = "name",
        Type = "type",
        Charset = "charset",
        Disposition = "disposition",
        Cid = "cid",
        Language = "language",
        Location = "location",
        Headers = "headers",
        SubParts = "subParts",
    }
}

/// Propriétés par défaut d'`Email/parse` (§4.9), et d'`Email/get` après les métadonnées.
const CONTENT_PROPERTIES: [EmailProperty; 17] = [
    EmailProperty::MessageId,
    EmailProperty::InReplyTo,
    EmailProperty::References,
    EmailProperty::Sender,
    EmailProperty::From,
    EmailProperty::To,
    EmailProperty::Cc,
    EmailProperty::Bcc,
    EmailProperty::ReplyTo,
    EmailProperty::Subject,
    EmailProperty::SentAt,
    EmailProperty::HasAttachment,
    EmailProperty::Preview,
    EmailProperty::BodyValues,
    EmailProperty::TextBody,
    EmailProperty::HtmlBody,
    EmailProperty::Attachments,
];

/// Métadonnées rendues par défaut par `Email/get` (§4.2).
const METADATA_PROPERTIES: [EmailProperty; 7] = [
    EmailProperty::Id,
    EmailProperty::BlobId,
    EmailProperty::ThreadId,
    EmailProperty::MailboxIds,
    EmailProperty::Keywords,
    EmailProperty::Size,
    EmailProperty::ReceivedAt,
];

impl EmailProperty {
    /// Propriétés à rendre par `Email/get`, `id` toujours, `requested` lu par
    /// [`lyxal_jmap::method::GetArguments`].
    ///
    /// # Errors
    ///
    /// `invalidArguments` pour une propriété inconnue ou une forme interdite.
    pub fn select(requested: Option<&[String]>) -> Result<Vec<Self>, MethodError> {
        let Some(requested) = requested else {
            return Ok(METADATA_PROPERTIES
                .into_iter()
                .chain(CONTENT_PROPERTIES)
                .collect());
        };
        let mut properties = Self::parse_all(requested, "properties")?;
        if !properties.contains(&Self::Id) {
            properties.insert(0, Self::Id);
        }
        Ok(properties)
    }

    /// Valeur d'une propriété tirée de l'enveloppe rangée (`messageId` à `sentAt`) ; `None` pour
    /// toute autre. Un champ sans valeur lisible vaut `null`.
    pub fn from_envelope(&self, envelope: &mime::Envelope) -> Option<Value> {
        let ids = |ids: &[String]| (!ids.is_empty()).then(|| ids.to_vec()).into();
        let people =
            |entries: &[AddressEntry]| (!entries.is_empty()).then(|| addresses(entries)).into();
        Some(match self {
            Self::MessageId => envelope.message_id.clone().map(|id| vec![id]).into(),
            Self::InReplyTo => ids(&envelope.in_reply_to),
            Self::References => ids(&envelope.references),
            Self::Sender => people(&envelope.sender),
            Self::From => people(&envelope.from),
            Self::To => people(&envelope.to),
            Self::Cc => people(&envelope.cc),
            Self::Bcc => people(&envelope.bcc),
            Self::ReplyTo => people(&envelope.reply_to),
            Self::Subject => envelope.subject.as_deref().map(clean_text).into(),
            Self::SentAt => envelope
                .date
                .as_deref()
                .and_then(|date| {
                    let parsed = ParserForm::Date.parse(date.as_bytes());
                    let date = mime::to_offset_date_time(&parsed.value().as_datetime()?)?;
                    Date::new(date)
                })
                .map(|date| date.to_string())
                .into(),
            _ => return None,
        })
    }
}

/// Arguments communs d'`Email/get` et d'`Email/parse` sur les parties et leur texte (§4.2).
#[derive(Clone, Debug, PartialEq, Eq)]
#[allow(clippy::struct_excessive_bools)]
pub struct BodyArguments {
    /// Propriétés de chaque partie.
    pub properties: Vec<BodyProperty>,
    /// `subParts` est rendu aux `multipart` de `bodyStructure` : demandé, ou `bodyProperties`
    /// absent. La liste par défaut de la norme ne le nomme pas, mais l'arbre n'aurait que sa racine.
    pub with_sub_parts: bool,
    /// Texte des parties de `textBody`.
    pub fetch_text: bool,
    /// Texte des parties de `htmlBody`.
    pub fetch_html: bool,
    /// Texte de toutes les parties `text/*`.
    pub fetch_all: bool,
    /// Texte coupé à cette taille, en octets.
    pub max_value_bytes: Option<u64>,
}

impl BodyArguments {
    /// Lit les arguments.
    ///
    /// # Errors
    ///
    /// `invalidArguments` pour une propriété inconnue ou une forme interdite.
    pub fn read(fields: &mut Fields) -> Result<Self, MethodError> {
        let asked = fields.nullable::<Vec<String>>("bodyProperties");
        let by_default = asked.is_none();
        let properties = match asked {
            Some(names) => BodyProperty::parse_all(&names, "bodyProperties")?,
            None => vec![
                BodyProperty::PartId,
                BodyProperty::BlobId,
                BodyProperty::Size,
                BodyProperty::Name,
                BodyProperty::Type,
                BodyProperty::Charset,
                BodyProperty::Disposition,
                BodyProperty::Cid,
                BodyProperty::Language,
                BodyProperty::Location,
            ],
        };
        let mut flag = |name| fields.value(name).unwrap_or(false);
        Ok(Self {
            with_sub_parts: by_default || properties.contains(&BodyProperty::SubParts),
            properties,
            fetch_text: flag("fetchTextBodyValues"),
            fetch_html: flag("fetchHTMLBodyValues"),
            fetch_all: flag("fetchAllBodyValues"),
            max_value_bytes: fields.value("maxBodyValueBytes").filter(|max| *max > 0),
        })
    }
}

/// Arguments d'`Email/parse` (§4.9).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParseArguments {
    /// Contenus à lire, sans doublon.
    pub blob_ids: Vec<Id>,
    /// Propriétés à rendre.
    pub properties: Vec<EmailProperty>,
    /// Parties et texte.
    pub body: BodyArguments,
}

impl ParseArguments {
    /// Lit les arguments.
    ///
    /// # Errors
    ///
    /// * `invalidArguments` sans `blobIds`, pour une propriété inconnue ou une forme interdite ;
    /// * `requestTooLarge` au-delà de `maxObjectsInGet`.
    pub fn read(fields: &mut Fields, limits: &CoreLimits) -> Result<Self, MethodError> {
        let mut blob_ids: Vec<Id> = fields
            .required("blobIds")
            .ok_or_else(|| MethodError::invalid_arguments(["blobIds"]))?;
        if blob_ids.len() > limits.max_objects_in_get {
            return Err(MethodErrorKind::RequestTooLarge.into());
        }
        let mut seen = HashSet::with_capacity(blob_ids.len());
        blob_ids.retain(|id| seen.insert(id.clone()));
        let properties = match fields.nullable::<Vec<String>>("properties") {
            Some(names) => EmailProperty::parse_all(&names, "properties")?,
            None => CONTENT_PROPERTIES.to_vec(),
        };
        Ok(Self {
            blob_ids,
            properties,
            body: BodyArguments::read(fields)?,
        })
    }
}

/// Réponse d'`Email/parse`.
#[derive(Clone, PartialEq)]
pub struct ParseResponse {
    /// Compte.
    pub account_id: Id,
    /// Messages lus, par contenu ; `None` s'il n'y en a pas.
    pub parsed: Option<BTreeMap<Id, Value>>,
    /// Contenus qui ne sont pas des messages.
    pub not_parsable: Option<Vec<Id>>,
    /// Contenus inconnus.
    pub not_found: Option<Vec<Id>>,
}

impl ParseResponse {
    /// Réponse en JSON ; les messages y passent sans copie.
    pub fn into_value(self) -> Value {
        let ids = |ids: Option<Vec<Id>>| {
            let ids = ids.map(|ids| ids.into_iter().map(Id::into_string).collect::<Value>());
            ids.unwrap_or_default()
        };
        let parsed = self.parsed.map(|parsed| {
            let parsed = parsed.into_iter().map(|(id, one)| (id.into_string(), one));
            parsed.collect::<Map<_, _>>()
        });
        let members = [
            ("accountId", self.account_id.into_string().into()),
            ("parsed", parsed.map_or(Value::Null, Value::Object)),
            ("notParsable", ids(self.not_parsable)),
            ("notFound", ids(self.not_found)),
        ];
        let members = members.map(|(name, value)| (name.to_owned(), value));
        Value::Object(members.into_iter().collect())
    }
}

/// Propriétés d'un message créé, importé ou copié, rendues dans `created`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EmailCreated {
    /// Message.
    pub id: Id,
    /// Message brut.
    pub blob_id: Id,
    /// Fil.
    pub thread_id: Id,
    /// Taille, en octets.
    pub size: u64,
}

/// Mot-clé JMAP d'un drapeau : `$seen`, `$answered`, `$flagged`, `$draft`, ou le mot-clé en
/// minuscules. `None` pour `\Deleted` et `\Recent`, absents de JMAP, et pour un mot-clé d'IMAP
/// qui porte le nom d'un des quatre.
pub fn keyword_of(flag: &Flag) -> Option<String> {
    Some(match flag {
        Flag::Seen => "$seen".to_owned(),
        Flag::Answered => "$answered".to_owned(),
        Flag::Flagged => "$flagged".to_owned(),
        Flag::Draft => "$draft".to_owned(),
        Flag::Deleted | Flag::Recent => return None,
        Flag::Keyword(keyword) => {
            let name = keyword.as_str().to_ascii_lowercase();
            return system_flag(&name).is_none().then_some(name);
        }
    })
}

/// Drapeau d'un mot-clé JMAP ; `None` s'il est mal formé.
pub fn flag_of(keyword: &str) -> Option<Flag> {
    let keyword = Keyword::new(&keyword.to_ascii_lowercase())?;
    Some(system_flag(keyword.as_str()).unwrap_or(Flag::Keyword(keyword)))
}

/// Drapeau qu'un logiciel JMAP peut poser ou retirer ; `None` s'il est mal formé, et pour
/// `$deleted` : c'est le nom que la base donne à `\Deleted`, absent de JMAP.
fn written_flag(keyword: &str) -> Option<Flag> {
    flag_of(keyword)
        .filter(|flag| !matches!(flag, Flag::Keyword(keyword) if keyword.as_str() == "$deleted"))
}

fn system_flag(keyword: &str) -> Option<Flag> {
    Some(match keyword {
        "$seen" => Flag::Seen,
        "$answered" => Flag::Answered,
        "$flagged" => Flag::Flagged,
        "$draft" => Flag::Draft,
        _ => return None,
    })
}

/// Lit `mailboxIds` d'un message à créer : un dossier, et un seul.
pub(super) fn read_mailbox(fields: &mut Fields) -> Result<Option<IdRef>, SetError> {
    let Some(TrueSet(ids)) = fields.required("mailboxIds") else {
        return Ok(None);
    };
    if ids.len() > 1 {
        return Err(SetError::new(TOO_MANY_MAILBOXES));
    }
    let mailbox = ids.first().and_then(|id| IdRef::new(id));
    if mailbox.is_none() {
        fields.reject("mailboxIds");
    }
    Ok(mailbox)
}

/// Lit `keywords` d'un message à créer ; `None` si la propriété manque.
pub(super) fn read_keywords(fields: &mut Fields) -> Result<Option<Vec<Flag>>, SetError> {
    let Some(TrueSet(names)) = fields.nullable("keywords") else {
        return Ok(None);
    };
    let flags: Option<HashSet<Flag>> = names.iter().map(|name| written_flag(name)).collect();
    let Some(flags) = flags else {
        fields.reject("keywords");
        return Ok(None);
    };
    if flags.len() > MAX_KEYWORDS {
        return Err(SetError::new(TOO_MANY_KEYWORDS));
    }
    Ok(Some(flags.into_iter().collect()))
}

/// Copie d'un message (`Email/copy`, §4.7).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EmailCopy {
    /// Message d'origine.
    pub id: Id,
    /// Dossier d'arrivée.
    pub mailbox: IdRef,
    /// Mots-clés ; `None` : ceux de l'original.
    pub keywords: Option<Vec<Flag>>,
    /// Date de réception ; `None` : celle de l'original.
    pub received_at: Option<UtcDate>,
}

impl EmailCopy {
    /// Lit un objet de `create`.
    ///
    /// # Errors
    ///
    /// `invalidProperties`, `tooManyMailboxes` ou `tooManyKeywords`.
    pub fn read(mut fields: Fields) -> Result<Self, SetError> {
        let id = fields.required("id");
        let mailbox = read_mailbox(&mut fields)?;
        let keywords = read_keywords(&mut fields)?;
        let received_at = fields.nullable("receivedAt");
        fields.object(id.zip(mailbox).map(|(id, mailbox)| Self {
            id,
            mailbox,
            keywords,
            received_at,
        }))
    }
}

/// Message à importer (`EmailImport`, §4.8).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EmailImport {
    /// Message brut.
    pub blob_id: Id,
    /// Dossier.
    pub mailbox: IdRef,
    /// Mots-clés.
    pub keywords: Vec<Flag>,
    /// Date de réception ; `None` : celle du dernier champ `Received`, sinon maintenant.
    pub received_at: Option<UtcDate>,
}

/// Arguments d'`Email/import` (§4.8). La réponse est
/// [`lyxal_jmap::method::CopyResponse`].
#[derive(Debug)]
pub struct ImportArguments {
    /// État exigé.
    pub if_in_state: Option<String>,
    /// Messages, par identifiant de création.
    pub emails: Vec<(Id, Result<EmailImport, SetError>)>,
}

impl ImportArguments {
    /// Lit les arguments.
    ///
    /// # Errors
    ///
    /// * `invalidArguments` sans `emails`, ou pour un identifiant ou un objet mal formé ;
    /// * `requestTooLarge` au-delà de `maxObjectsInSet`.
    pub fn read(fields: &mut Fields, limits: &CoreLimits) -> Result<Self, MethodError> {
        let invalid = || MethodError::invalid_arguments(["emails"]);
        let emails: Map<String, Value> = fields.required("emails").ok_or_else(invalid)?;
        if emails.len() > limits.max_objects_in_set {
            return Err(MethodErrorKind::RequestTooLarge.into());
        }
        let emails = emails
            .into_iter()
            .map(|(creation, email)| match (Id::new(creation), email) {
                (Some(creation), Value::Object(email)) => {
                    Some((creation, EmailImport::read(Fields::new(email))))
                }
                _ => None,
            })
            .collect::<Option<_>>()
            .ok_or_else(invalid)?;
        Ok(Self {
            if_in_state: fields.nullable("ifInState"),
            emails,
        })
    }
}

impl EmailImport {
    fn read(mut fields: Fields) -> Result<Self, SetError> {
        let blob_id = fields.required("blobId");
        let mailbox = read_mailbox(&mut fields)?;
        let keywords = read_keywords(&mut fields)?.unwrap_or_default();
        let received_at = fields.nullable("receivedAt");
        fields.object(blob_id.zip(mailbox).map(|(blob_id, mailbox)| Self {
            blob_id,
            mailbox,
            keywords,
            received_at,
        }))
    }
}

/// Changement d'un ensemble (`keywords`, `mailboxIds`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SetChange<T> {
    /// L'ensemble entier est remplacé.
    Replace(Vec<T>),
    /// Des membres sont ajoutés ou retirés ; aucun n'est dans les deux listes.
    Patch {
        /// Membres ajoutés.
        add: Vec<T>,
        /// Membres retirés.
        remove: Vec<T>,
    },
}

/// Modification d'un message (§4.6). Elle se lit sans l'état du message : des modifications
/// identiques peuvent être appliquées ensemble.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EmailUpdate {
    /// Dossiers.
    pub mailboxes: Option<SetChange<IdRef>>,
    /// Mots-clés.
    pub keywords: Option<SetChange<Flag>>,
    /// Métadonnées fixes renvoyées par le client : elles doivent être celles du message, sinon
    /// `invalidProperties`.
    pub unchanged: Vec<(EmailProperty, Value)>,
}

impl EmailUpdate {
    /// Lit une modification.
    ///
    /// # Errors
    ///
    /// * `invalidProperties` : propriété immuable ou inconnue, membre d'ensemble mal formé ou dont
    ///   la valeur n'est ni `true` ni `null` ;
    /// * `invalidPatch` : chemin plus profond qu'un membre d'ensemble.
    pub fn read(patch: &PatchObject) -> Result<Self, SetError> {
        let mut update = Self {
            mailboxes: None,
            keywords: None,
            unchanged: Vec::new(),
        };
        let mut invalid = BTreeSet::new();
        for (path, value) in patch.iter() {
            let Some((name, inner)) = path.split_first() else {
                return Err(SetError::new(SetError::INVALID_PATCH));
            };
            let property = EmailProperty::parse(name);
            let valid = match (&property, inner) {
                (Some(EmailProperty::MailboxIds | EmailProperty::Keywords), [_, _, ..]) => {
                    return Err(SetError::new(SetError::INVALID_PATCH));
                }
                (Some(EmailProperty::MailboxIds), _) => {
                    change(&mut update.mailboxes, inner, value, IdRef::new)
                }
                (Some(EmailProperty::Keywords), _) => {
                    change(&mut update.keywords, inner, value, written_flag)
                }
                (
                    Some(
                        EmailProperty::Id
                        | EmailProperty::BlobId
                        | EmailProperty::ThreadId
                        | EmailProperty::Size
                        | EmailProperty::ReceivedAt,
                    ),
                    [],
                ) => {
                    update
                        .unchanged
                        .extend(property.map(|p| (p, value.clone())));
                    true
                }
                _ => false,
            };
            if !valid {
                invalid.insert(name.as_str());
            }
        }
        // Deux casses d'un même mot-clé peuvent se contredire
        if contradicts(update.keywords.as_ref()) {
            invalid.insert(EmailProperty::Keywords.name());
        }
        if invalid.is_empty() {
            Ok(update)
        } else {
            Err(SetError::invalid_properties(invalid))
        }
    }

    /// Dossier du message une fois modifié. `created` : dossiers créés par la même requête.
    ///
    /// # Errors
    ///
    /// * `invalidProperties` : aucun dossier, ou référence inconnue ;
    /// * `tooManyMailboxes` : plus d'un dossier.
    pub fn mailbox(&self, current: &Id, created: &CreatedIds) -> Result<Id, SetError> {
        let invalid = || SetError::invalid_properties(["mailboxIds"]);
        let resolve = |ids: &[IdRef]| {
            ids.iter()
                .map(|id| created.resolve(id))
                .collect::<Option<BTreeSet<Id>>>()
                .ok_or_else(invalid)
        };
        let mut mailboxes = match &self.mailboxes {
            None => return Ok(current.clone()),
            Some(SetChange::Replace(ids)) => resolve(ids)?,
            Some(SetChange::Patch { add, remove }) => {
                let mut mailboxes = resolve(add)?;
                if !resolve(remove)?.contains(current) {
                    mailboxes.insert(current.clone());
                }
                mailboxes
            }
        };
        let mailbox = mailboxes.pop_first().ok_or_else(invalid)?;
        if mailboxes.is_empty() {
            Ok(mailbox)
        } else {
            Err(SetError::new(TOO_MANY_MAILBOXES))
        }
    }
}

/// Vrai si un membre est à la fois ajouté et retiré.
fn contradicts(change: Option<&SetChange<Flag>>) -> bool {
    let Some(SetChange::Patch { add, remove }) = change else {
        return false;
    };
    let add: HashSet<&Flag> = add.iter().collect();
    remove.iter().any(|flag| add.contains(flag))
}

/// Range un changement d'ensemble ; faux s'il est mal formé.
fn change<T: PartialEq>(
    target: &mut Option<SetChange<T>>,
    member: &[String],
    value: &Value,
    parse: impl Fn(&str) -> Option<T>,
) -> bool {
    let Some(member) = member.first() else {
        let members = match value {
            Value::Null => Some(Vec::new()),
            Value::Object(members) => members
                .iter()
                .map(|(member, value)| parse(member).filter(|_| *value == Value::Bool(true)))
                .collect(),
            _ => None,
        };
        let valid = members.is_some();
        *target = members.map(SetChange::Replace);
        return valid;
    };
    let Some(member) = parse(member) else {
        return false;
    };
    // Un pointeur n'est jamais le début d'un autre : l'ensemble entier n'est pas donné aussi
    let change = target.get_or_insert_with(|| SetChange::Patch {
        add: Vec::new(),
        remove: Vec::new(),
    });
    match (change, value) {
        (SetChange::Patch { add, .. }, Value::Bool(true)) => add.push(member),
        (SetChange::Patch { remove, .. }, Value::Null) => remove.push(member),
        _ => return false,
    }
    true
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::mime::{parse, MimeLimits};
    use lyxal_jmap::fields::FromJson;
    use serde_json::json;

    fn fields(value: Value) -> Fields {
        Fields::from_json(value).unwrap()
    }

    fn id(text: &str) -> Id {
        Id::new(text).unwrap()
    }

    fn update(patch: Value) -> Result<EmailUpdate, SetError> {
        EmailUpdate::read(&PatchObject::parse(patch.as_object().unwrap().clone())?)
    }

    #[test]
    fn choisit_les_proprietes() {
        let default = EmailProperty::select(None).unwrap();
        let names: Vec<&str> = default.iter().map(EmailProperty::name).collect();
        assert_eq!(names.len(), 24);
        assert_eq!((names[0], names[23]), ("id", "attachments"));
        // RFC 8621 §4.2.1
        let asked = ["threadId", "header:List-POST:asURLs", "threadId"].map(str::to_owned);
        let chosen = EmailProperty::select(Some(&asked)).unwrap();
        let names: Vec<&str> = chosen.iter().map(EmailProperty::name).collect();
        assert_eq!(names, ["id", "threadId", "header:List-POST:asURLs"]);
        for bad in ["header:From:asDate", "autre", "subParts"] {
            assert!(
                EmailProperty::select(Some(&[bad.to_owned()])).is_err(),
                "{bad}"
            );
        }
    }

    #[test]
    fn lit_les_arguments_des_parties() {
        let mut asked = fields(json!({
            "bodyProperties": ["partId", "blobId", "size", "type"],
            "fetchHTMLBodyValues": true, "maxBodyValueBytes": 256
        }));
        let body = BodyArguments::read(&mut asked).unwrap();
        asked.arguments(Some(())).unwrap();
        assert_eq!((body.properties.len(), body.with_sub_parts), (4, false));
        assert!(body.fetch_html && !body.fetch_text && !body.fetch_all);
        assert_eq!(body.max_value_bytes, Some(256));
        let mut asked = fields(json!({"blobIds": ["Ma", "Ma"], "maxBodyValueBytes": 0}));
        let parse = ParseArguments::read(&mut asked, &CoreLimits::default()).unwrap();
        assert_eq!(parse.blob_ids, [id("Ma")]);
        assert_eq!(
            (
                parse.properties.len(),
                parse.body.properties.len(),
                parse.body.with_sub_parts
            ),
            (17, 10, true)
        );
        assert_eq!(parse.body.max_value_bytes, None);
    }

    #[test]
    fn refuse_de_poser_deleted() {
        for patch in [
            json!({"keywords/$deleted": true}),
            json!({"keywords": {"$Deleted": true}}),
        ] {
            assert_eq!(update(patch).unwrap_err().kind(), "invalidProperties");
        }
    }

    #[test]
    fn tire_les_proprietes_de_l_enveloppe() {
        let raw = "From: Joe Bloggs <joe@example.com>\r\nTo:\r\nSubject: Dinner\r\n\
            Message-ID: <a@b>\r\nReferences: <c@d> <e@f>\r\n\
            Date: Tue, 1 Jul 2003 10:52:37 +0200\r\n\r\n";
        let envelope = parse(raw.as_bytes(), &MimeLimits::default())
            .unwrap()
            .envelope;
        let value = |name| EmailProperty::parse(name).unwrap().from_envelope(&envelope);
        assert_eq!(
            value("from"),
            Some(json!([{"name": "Joe Bloggs", "email": "joe@example.com"}]))
        );
        assert_eq!(value("to"), Some(json!(null)));
        assert_eq!(value("cc"), Some(json!(null)));
        assert_eq!(value("subject"), Some(json!("Dinner")));
        assert_eq!(value("messageId"), Some(json!(["a@b"])));
        assert_eq!(value("references"), Some(json!(["c@d", "e@f"])));
        assert_eq!(value("inReplyTo"), Some(json!(null)));
        assert_eq!(value("sentAt"), Some(json!("2003-07-01T10:52:37+02:00")));
        assert_eq!(value("preview"), None);
    }

    #[test]
    fn traduit_les_mots_cles() {
        for (keyword, flag) in [("$Seen", Flag::Seen), ("$draft", Flag::Draft)] {
            assert_eq!(flag_of(keyword), Some(flag.clone()));
            assert_eq!(keyword_of(&flag), Some(keyword.to_lowercase()));
        }
        let forwarded = flag_of("$Forwarded").unwrap();
        assert_eq!(keyword_of(&forwarded).as_deref(), Some("$forwarded"));
        assert_eq!(keyword_of(&Flag::Deleted), None);
        let twin = Flag::Keyword(Keyword::new("$Seen").unwrap());
        assert_eq!(keyword_of(&twin), None);
        for bad in ["", "a b", "a]", "é", &"a".repeat(256)] {
            assert_eq!(flag_of(bad), None, "{bad}");
        }
    }

    #[test]
    fn modifie_dossiers_et_mots_cles() {
        // RFC 8621 §7.5.1 : le brouillon envoyé passe dans « Sent »
        let sent = update(json!({
            "mailboxIds/drafts": null, "mailboxIds/sent": true, "keywords/$draft": null
        }))
        .unwrap();
        let created = CreatedIds::default();
        assert_eq!(sent.mailbox(&id("drafts"), &created), Ok(id("sent")));
        assert_eq!(
            sent.mailbox(&id("autre"), &created).unwrap_err().kind(),
            TOO_MANY_MAILBOXES
        );
        assert_eq!(
            sent.keywords,
            Some(SetChange::Patch {
                add: vec![],
                remove: vec![Flag::Draft]
            })
        );
        let replaced = update(json!({"mailboxIds": {"#k1": true}, "keywords": null})).unwrap();
        assert_eq!(replaced.keywords, Some(SetChange::Replace(vec![])));
        assert!(replaced.mailbox(&id("a"), &created).is_err());
        let mut created = CreatedIds::default();
        created.insert(id("k1"), id("nouveau"));
        assert_eq!(replaced.mailbox(&id("a"), &created), Ok(id("nouveau")));
        let emptied = update(json!({"mailboxIds/a": null})).unwrap();
        assert!(emptied.mailbox(&id("a"), &created).is_err());
        let same = update(json!({"size": 3})).unwrap();
        assert_eq!(same.unchanged, [(EmailProperty::Size, json!(3))]);
    }

    #[test]
    fn refuse_une_modification_fausse() {
        for (patch, kind) in [
            (json!({"subject": "a"}), SetError::INVALID_PROPERTIES),
            (json!({"keywords/a": false}), SetError::INVALID_PROPERTIES),
            (
                json!({"keywords": {"a": false}}),
                SetError::INVALID_PROPERTIES,
            ),
            (json!({"keywords/a b": true}), SetError::INVALID_PROPERTIES),
            (
                json!({"keywords/$Seen": true, "keywords/$seen": null}),
                SetError::INVALID_PROPERTIES,
            ),
            (json!({"mailboxIds": 1}), SetError::INVALID_PROPERTIES),
            (json!({"size/a": 1}), SetError::INVALID_PROPERTIES),
            (json!({"keywords/a/b": true}), SetError::INVALID_PATCH),
            (
                json!({"keywords": {}, "keywords/a": true}),
                SetError::INVALID_PATCH,
            ),
        ] {
            assert_eq!(update(patch.clone()).unwrap_err().kind(), kind, "{patch}");
        }
    }

    #[test]
    fn importe_et_copie() {
        let mut asked = fields(json!({"emails": {
            "a": {"blobId": "U1", "mailboxIds": {"m": true}, "keywords": {"$seen": true}},
            "b": {"blobId": "U1", "mailboxIds": {}},
            "c": {"blobId": "U1", "mailboxIds": {"m": true, "n": true}},
            "d": {"blobId": "U1", "mailboxIds": {"m": true}, "subject": "x"}
        }}));
        let import = ImportArguments::read(&mut asked, &CoreLimits::default()).unwrap();
        let kinds: Vec<_> = import
            .emails
            .iter()
            .map(|(_, email)| email.as_ref().map_err(SetError::kind).map(|_| ()))
            .collect();
        assert_eq!(
            kinds,
            [
                Ok(()),
                Err(SetError::INVALID_PROPERTIES),
                Err(TOO_MANY_MAILBOXES),
                Err(SetError::INVALID_PROPERTIES)
            ]
        );
        let copy = EmailCopy::read(fields(json!({"id": "a", "mailboxIds": {"#m": true}}))).unwrap();
        assert_eq!(copy.keywords, None);
        assert_eq!(copy.mailbox, IdRef::new("#m").unwrap());
        let many: Map<String, Value> = (0..=MAX_KEYWORDS)
            .map(|n| (format!("k{n}"), json!(true)))
            .collect();
        let copy = EmailCopy::read(fields(
            json!({"id": "a", "mailboxIds": {"m": true}, "keywords": many}),
        ));
        assert_eq!(copy.unwrap_err().kind(), TOO_MANY_KEYWORDS);
    }
}
