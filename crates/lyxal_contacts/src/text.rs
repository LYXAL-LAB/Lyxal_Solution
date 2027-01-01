// SPDX-License-Identifier: AGPL-3.0-only

//! Fiche reçue d'un logiciel, contrôlée, et ce que la base en range.

use crate::models::ContactsDatetime;
use jiff::Timestamp;
use lyxal_crypto::blake3;
use lyxal_dav::{
    text::Edit,
    vcard::{
        parse_vcards, parse_vcards_import, CardKind, Entry, MemberRef, Property, Value, Vcard,
        VcardVersion,
    },
    webdav::{CardCondition, DavCondition},
    DavFormatError, Limits,
};
use uuid::Uuid;

/// Au-delà, la lecture quitte la boucle asynchrone (règle de `lyxal_dav`).
const INLINE_BYTES: usize = 64 * 1024;
/// Bornes de `fn::contacts_card_put` : le reste n'est que dans le texte.
pub(crate) const MAX_CHARS: usize = 255;
pub(crate) const MAX_EMAILS: usize = 50;
const MAX_EMAIL: usize = 320;
pub(crate) const MAX_MEMBERS: usize = 5_000;
pub(crate) const MAX_UID: usize = 1_024;

/// Fiche prête à ranger.
pub(crate) struct CardText {
    /// Texte à ranger.
    pub(crate) text: Vec<u8>,
    /// C'est le texte reçu, à l'octet près.
    pub(crate) unchanged: bool,
    pub(crate) uid: String,
    pub(crate) kind: &'static str,
    pub(crate) display_name: String,
    pub(crate) given: Option<String>,
    pub(crate) surname: Option<String>,
    pub(crate) created: Option<ContactsDatetime>,
    pub(crate) updated: Option<ContactsDatetime>,
    pub(crate) organization: Option<String>,
    pub(crate) emails: Vec<String>,
    pub(crate) members: Vec<String>,
}

impl CardText {
    /// Lit et contrôle `text`. `None` : lecture interrompue.
    pub(crate) async fn read(text: Vec<u8>) -> Option<Result<Self, DavCondition>> {
        if text.len() <= INLINE_BYTES {
            return Some(Self::parse(text).map_err(DavCondition::Card));
        }
        let read = tokio::task::spawn_blocking(move || Self::parse(text));
        Some(read.await.ok()?.map_err(DavCondition::Card))
    }

    pub(crate) fn parse(text: Vec<u8>) -> Result<Self, CardCondition> {
        let cards = parse_vcards(&text, &Limits::default()).map_err(refuse)?;
        Self::of(only(cards.value)?, text, Uuid::now_v7)
    }

    /// Lit une carte d'un fichier : jeu de caractères de chaque ligne compris. Sans `UID`, il est
    /// tiré de son texte, le même à chaque remise.
    pub(crate) fn import(text: &[u8]) -> Result<Self, CardCondition> {
        let cards = parse_vcards_import(text, &Limits::default()).map_err(refuse)?;
        let card = only(cards.value)?;
        let read = card.source().as_str().as_bytes().to_vec();
        Self::of(card, read, || content_uid(blake3(text)))
    }

    /// `text` : celui de `card`.
    fn of(
        mut card: Vcard,
        text: Vec<u8>,
        uid: impl FnOnce() -> Uuid,
    ) -> Result<Self, CardCondition> {
        let mut unchanged = true;
        // La 2.1 n'est pas une version de CardDAV
        if card.version().is_none() {
            let converted = card.render(VcardVersion::V3).into_owned();
            let cards = parse_vcards(converted.as_bytes(), &Limits::default()).map_err(refuse)?;
            card = only(cards.value)?;
            unchanged = false;
        }
        // Des logiciels oublient l'`UID`, obligatoire : il est ajouté plutôt que de perdre la fiche
        if card
            .projection()
            .uid
            .is_none_or(|uid| uid.trim().is_empty())
        {
            card = identified(&card, uid())?;
            unchanged = false;
        }
        let found = card.projection();
        let uid = bare(found.uid.as_deref().unwrap_or_default());
        if !(1..=MAX_UID).contains(&uid.chars().count()) {
            return Err(CardCondition::ValidAddressData);
        }
        let members = found.members.iter().filter_map(|member| match member {
            MemberRef::Uid(uid) => Some(bare(uid)),
            MemberRef::Email(_) | MemberRef::Uri(_) => None,
        });
        let members = members.filter(|uid| (1..=MAX_UID).contains(&uid.chars().count()));
        let group = found.kind == CardKind::Group;
        Ok(Self {
            uid,
            kind: found.kind.as_str(),
            display_name: cut(&found.display_name),
            given: found.given.as_deref().map(cut),
            surname: found.surname.as_deref().map(cut),
            created: found.created.and_then(datetime),
            updated: found.updated.and_then(datetime),
            organization: found.organization.as_deref().map(cut),
            emails: {
                let emails = found.emails.iter().map(|one| one.as_str());
                let emails = emails.filter(|one| one.chars().count() <= MAX_EMAIL);
                emails.take(MAX_EMAILS).map(str::to_string).collect()
            },
            members: members.take(if group { MAX_MEMBERS } else { 0 }).collect(),
            text: if unchanged {
                text
            } else {
                card.source().as_str().as_bytes().to_vec()
            },
            unchanged,
        })
    }
}

fn refuse(error: DavFormatError) -> CardCondition {
    match error {
        DavFormatError::TooLarge { .. } => CardCondition::MaxResourceSize,
        _ => CardCondition::ValidAddressData,
    }
}

/// La seule carte d'un texte : une fiche n'en contient qu'une (RFC 6352 §5.1).
fn only(cards: Vec<Vcard>) -> Result<Vcard, CardCondition> {
    let mut cards = cards.into_iter();
    match (cards.next(), cards.next()) {
        (Some(card), None) => Ok(card),
        _ => Err(CardCondition::ValidAddressData),
    }
}

/// UUID (version 8) d'une empreinte.
fn content_uid(hash: [u8; 32]) -> Uuid {
    let mut bytes = [0; 16];
    for (to, from) in bytes.iter_mut().zip(hash) {
        *to = from;
    }
    uuid::Builder::from_custom_bytes(bytes).into_uuid()
}

fn identified(card: &Vcard, uid: Uuid) -> Result<Vcard, CardCondition> {
    let version = card.version().unwrap_or(VcardVersion::V3);
    let uid = match version {
        VcardVersion::V3 => Value::Text(uid.to_string()),
        VcardVersion::V4 => Value::Uri(format!("urn:uuid:{uid}")),
    };
    let line = Entry::new(Property::Uid, uid).to_line(version);
    let line = line.map_err(refuse)?;
    let mut edits: Vec<Edit> = card
        .entries_named(&Property::Uid)
        .filter_map(Entry::line)
        .map(Edit::remove)
        .collect();
    let after = card.entry(&Property::Version).and_then(Entry::line);
    edits.push(Edit::insert_after(after.unwrap_or(card.begin()), line));
    Ok(card.apply(edits, &Limits::default()).map_err(refuse)?.value)
}

/// `UID` sans `urn:uuid:` : une même fiche l'écrit ou non selon sa version.
pub(crate) fn bare(uid: &str) -> String {
    let uid = uid.trim();
    let scheme = uid.split_at_checked(9);
    let found = scheme.filter(|(scheme, _)| scheme.eq_ignore_ascii_case("urn:uuid:"));
    found.map_or(uid, |(_, uid)| uid).to_string()
}

fn cut(text: &str) -> String {
    text.chars().take(MAX_CHARS).collect()
}

/// Date de la base.
pub(crate) fn datetime(at: Timestamp) -> Option<ContactsDatetime> {
    let nanoseconds = at.as_nanosecond();
    let second = i64::try_from(nanoseconds.div_euclid(1_000_000_000)).ok()?;
    let rest = u32::try_from(nanoseconds.rem_euclid(1_000_000_000)).ok()?;
    ContactsDatetime::from_timestamp(second, rest)
}

/// Date du moteur DAV.
pub(crate) fn timestamp(at: &ContactsDatetime) -> Option<Timestamp> {
    let rest = i32::try_from(at.timestamp_subsec_nanos()).ok()?;
    Timestamp::new(at.timestamp(), rest).ok()
}
