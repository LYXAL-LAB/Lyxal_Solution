// SPDX-License-Identifier: AGPL-3.0-only

//! Fiche reçue d'un logiciel, contrôlée, et ce que la base en range.

use crate::models::ContactsDatetime;
use jiff::Timestamp;
use lyxal_dav::{
    text::Edit,
    vcard::{parse_vcards, CardKind, Entry, MemberRef, Property, Value, Vcard, VcardVersion},
    webdav::{CardCondition, DavCondition},
    DavFormatError, Limits,
};
use uuid::Uuid;

/// Au-delà, la lecture quitte la boucle asynchrone (règle de `lyxal_dav`).
const INLINE_BYTES: usize = 64 * 1024;
/// Bornes de `fn::contacts_card_put` : le reste n'est que dans le texte.
const MAX_CHARS: usize = 255;
const MAX_EMAILS: usize = 50;
const MAX_MEMBERS: usize = 5_000;
const MAX_UID: usize = 1_024;

/// Fiche prête à ranger.
pub(crate) struct CardText {
    /// Texte à ranger.
    pub(crate) text: Vec<u8>,
    /// C'est le texte reçu, à l'octet près.
    pub(crate) unchanged: bool,
    pub(crate) uid: String,
    pub(crate) kind: &'static str,
    pub(crate) display_name: String,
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

    fn parse(text: Vec<u8>) -> Result<Self, CardCondition> {
        let mut card = one(&text)?;
        let mut unchanged = true;
        // La 2.1 n'est pas une version de CardDAV
        if card.version().is_none() {
            let converted = card.render(VcardVersion::V3).into_owned();
            card = one(converted.as_bytes())?;
            unchanged = false;
        }
        // Des logiciels oublient l'`UID`, obligatoire : il est ajouté plutôt que de perdre la fiche
        if card
            .projection()
            .uid
            .is_none_or(|uid| uid.trim().is_empty())
        {
            card = identified(&card)?;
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
            kind: if group { "group" } else { "individual" },
            display_name: cut(&found.display_name),
            organization: found.organization.as_deref().map(cut),
            emails: {
                let emails = found.emails.iter().map(|one| one.as_str().to_string());
                emails.take(MAX_EMAILS).collect()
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

/// La seule carte de `text` : une fiche n'en contient qu'une (RFC 6352 §5.1).
fn one(text: &[u8]) -> Result<Vcard, CardCondition> {
    let cards = parse_vcards(text, &Limits::default()).map_err(refuse)?;
    let mut cards = cards.value.into_iter();
    match (cards.next(), cards.next()) {
        (Some(card), None) => Ok(card),
        _ => Err(CardCondition::ValidAddressData),
    }
}

fn identified(card: &Vcard) -> Result<Vcard, CardCondition> {
    let version = card.version().unwrap_or(VcardVersion::V3);
    let uid = Uuid::now_v7();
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
fn bare(uid: &str) -> String {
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
