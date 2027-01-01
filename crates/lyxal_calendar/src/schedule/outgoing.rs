// SPDX-License-Identifier: AGPL-3.0-only

//! Messages que demande l'écriture d'un objet.

use super::{
    addresses, guest_mark,
    mail::{heading, Kind},
    parsed,
};
use crate::{models::*, object::datetime, writer::Told, CalendarError, CalendarStore};
use jiff::Timestamp;
use lyxal_dav::{
    ical::{Calendar, Property},
    itip::{with_statuses, Changes, ItipError, Message, Method, Scheduling},
    tz::Zone,
    webdav::DavCondition,
    Address, Limits,
};
use lyxal_secrets::SealedTexts;
use lyxal_surreal::ToSql;
use std::collections::{BTreeMap, BTreeSet};
use uuid::Uuid;

/// Adresses cherchées par appel, et messages rangés avec une écriture.
const MAX_MESSAGES: usize = 200;
/// Occurrences changées par une écriture ; au-delà, elle vaut pour toute la réunion.
const MAX_SETTLED_DATES: usize = 100;
/// Remis à l'agenda du destinataire (RFC 5546 §3.6).
const DELIVERED: &str = "1.2";
/// Confié au courrier, remise inconnue (RFC 6638 §3.2.9 : le cas d'iMIP).
const MAILED: &str = "1.1";

/// Compose et chiffre les messages, par la session de l'hôte.
pub(crate) struct Invitations {
    pub(crate) host: CalendarStore,
    pub(crate) texts: SealedTexts,
    pub(crate) organization: CalendarRecordId,
    pub(crate) person: PersonRef,
}

/// À qui va un message.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Recipient<'a> {
    /// Son identité.
    Colleague(&'a String),
    /// Une adresse d'ailleurs : par courrier.
    Guest(&'a Address),
}

/// Écriture à annoncer.
pub(crate) struct Given {
    /// Texte rangé.
    pub(crate) stored: Option<Vec<u8>>,
    /// Version que les invités ont.
    pub(crate) told: Told,
    /// Texte à ranger ; absent : suppression.
    pub(crate) new: Option<Calendar>,
    /// Les réponses d'invités rangées passent dans `new`, dont l'auteur ne les a peut-être pas
    /// lues (RFC 6638 §3.2.10.1).
    pub(crate) keep: bool,
    /// Faux : aucun message, la version que les invités ont reste gardée.
    pub(crate) notify: bool,
}

/// Suites d'une écriture.
#[derive(Default)]
pub(crate) struct Planned {
    /// Une réunion a été comparée : la suite ne vaut que pour la version lue.
    pub(crate) judged: bool,
    /// L'objet est une réunion du propriétaire de l'agenda.
    pub(crate) scheduling: bool,
    /// Texte à ranger à la place de celui reçu.
    pub(crate) text: Option<String>,
    pub(crate) messages: Vec<OutgoingMessage>,
    /// Contre-propositions sur des dates qui ont changé : elles n'ont plus lieu d'être.
    pub(crate) settles: Vec<SettledProposals>,
    /// `held` : les invités n'ont pas cette version ; `sent` : ils l'auront ; absent : rien à dire.
    pub(crate) invitations: Option<&'static str>,
    /// Un participant à prévenir n'a pas d'adresse électronique.
    pub(crate) unreachable: bool,
}

/// Ce que donne la comparaison de deux versions.
struct Compared {
    /// Version à ranger, réponses reprises.
    new: Option<Calendar>,
    /// Des réponses ont été reprises dans `new`.
    merged: bool,
    /// Une réunion du propriétaire.
    meeting: bool,
    changes: Changes,
}

impl Invitations {
    /// Compare ce que les invités ont à ce qui sera rangé, pour le propriétaire de `calendar` ;
    /// `object` : celui des deux. Refus : l'objet ne peut pas être écrit ainsi.
    pub(crate) async fn plan(
        &self,
        calendar: &CalendarPlace,
        object: &CalendarRecordId,
        given: Given,
    ) -> Result<Result<Planned, DavCondition>, CalendarError> {
        let (new, notify) = (given.new, given.notify);
        let stored = given.stored.as_deref().and_then(parsed);
        let told = match &given.told {
            Told::Same => None,
            Told::Nothing => Some(None),
            Told::Version(text) => Some(parsed(text)),
        };
        let late = told.is_some() && notify;
        let invitations = late.then_some("sent");
        let old = told.iter().flatten();
        if !old.chain(&stored).chain(&new).any(organized) {
            return Ok(Ok(Planned {
                invitations,
                ..Planned::default()
            }));
        }
        let params = ScheduleContextParams {
            person: self.person.clone(),
            calendar: Some(calendar.clone()),
        };
        let context = self.host.schedule_context(params).await?;
        let zone = context.timezone.as_deref().and_then(Zone::iana);
        let owner = addresses(&context.addresses);
        // Une longue série se compare en quelques millisecondes
        let work = move || {
            let zone = zone.unwrap_or(Zone::Utc);
            compare(&owner, &zone, (stored, told), new, given.keep)
        };
        let Ok(compared) = tokio::task::spawn_blocking(work).await else {
            return Err(CalendarError::Interrupted);
        };
        let Compared {
            new,
            merged,
            meeting,
            changes,
        } = match compared {
            Ok(done) => done,
            Err(error) => return Ok(Err(refusal(error))),
        };
        if !notify {
            let text = new.filter(|_| merged);
            return Ok(Ok(Planned {
                judged: true,
                scheduling: meeting,
                text: text.map(|text| text.source().as_str().to_string()),
                invitations: (!changes.messages.is_empty()).then_some("held"),
                ..Planned::default()
            }));
        }
        let recipients = changes.messages.iter().flat_map(|one| &one.recipients);
        let colleagues = self.colleagues(recipients.collect()).await?;
        let mut messages = Vec::new();
        for message in &changes.messages {
            let reached = message.recipients.iter();
            // Un collègue a parfois deux adresses dans la même réunion : un seul message
            let reached: BTreeSet<_> = reached
                .map(|one| match colleagues.get(one) {
                    Some(colleague) => Recipient::Colleague(colleague),
                    None => Recipient::Guest(one),
                })
                .collect();
            for recipient in reached {
                if messages.len() == MAX_MESSAGES {
                    return Ok(Err(DavCondition::MaxAttendees));
                }
                messages.push(self.sealed(object, message, recipient).await?);
            }
        }
        let text = match new {
            Some(new) => match noted(&new, &changes, &colleagues) {
                Ok(None) if merged => Some(new.source().as_str().to_string()),
                Ok(text) => text,
                Err(error) => return Ok(Err(refusal(error))),
            },
            None => None,
        };
        Ok(Ok(Planned {
            judged: true,
            scheduling: meeting,
            text,
            messages,
            settles: settled(&changes),
            invitations,
            unreachable: changes.unreachable > 0,
        }))
    }

    /// Message chiffré pour l'un de ses destinataires, à propos de `object`.
    pub(super) async fn sealed(
        &self,
        object: &CalendarRecordId,
        message: &Message,
        recipient: Recipient<'_>,
    ) -> Result<OutgoingMessage, CalendarError> {
        // Une lettre d'abord : l'identifiant s'écrit sans guillemets
        let key = format!("m{}", Uuid::now_v7().simple());
        let id = CalendarRecordId::new("calendar_message", key);
        let (recipient, guest, text) = match recipient {
            Recipient::Colleague(colleague) => (Some(colleague.clone()), None, String::new()),
            Recipient::Guest(address) => {
                let heading = heading(Kind::of(message), address);
                (None, Some(guest_mark(object, address)), heading)
            }
        };
        let text = text + message.text.as_str();
        let sealed = self.texts.seal(&self.organization, &id, text.as_bytes());
        let sealed = sealed.await?;
        Ok(OutgoingMessage {
            message: id.to_sql(),
            recipient,
            guest,
            method: message.method.as_str().to_string(),
            sender: message.sender.as_str().to_string(),
            size: i64::try_from(message.text.len()).unwrap_or(i64::MAX),
            content: sealed.content.into(),
            sealed_key: sealed.sealed_key,
        })
    }

    /// Collègue à qui est chaque adresse ; les autres sont absentes.
    pub(super) async fn colleagues(
        &self,
        wanted: BTreeSet<&Address>,
    ) -> Result<BTreeMap<Address, String>, CalendarError> {
        let wanted: Vec<_> = wanted.into_iter().collect();
        let mut found = BTreeMap::new();
        for some in wanted.chunks(MAX_MESSAGES) {
            let params = SchedulePeopleParams {
                tenant: self.person.tenant.clone(),
                addresses: some.iter().map(|one| one.as_str().to_string()).collect(),
            };
            for one in self.host.schedule_people(params).await? {
                if let Some(address) = Address::new(&one.address) {
                    found.insert(address, one.identity.to_sql());
                }
            }
        }
        Ok(found)
    }
}

fn settled(changes: &Changes) -> Vec<SettledProposals> {
    let rescheduled = changes.rescheduled.iter().map(|one| {
        let dates = one.instances.as_ref();
        let dates = dates.filter(|dates| dates.len() <= MAX_SETTLED_DATES);
        let instances = dates.map(|dates| {
            let dates = dates.iter();
            let dates = dates.filter_map(|&at| datetime(Timestamp::from_second(at).ok()?));
            dates.collect()
        });
        let senders = one.guests.iter().map(|one| one.as_str().to_string());
        SettledProposals {
            senders: senders.collect(),
            instances,
        }
    });
    rescheduled.collect()
}

fn organized(calendar: &Calendar) -> bool {
    let mut components = calendar.top_level();
    components.any(|(_, component)| component.entry(&Property::Organizer).is_some())
}

fn compare(
    owner: &[Address],
    zone: &Zone,
    (stored, told): (Option<Calendar>, Option<Option<Calendar>>),
    mut new: Option<Calendar>,
    keep: bool,
) -> Result<Compared, ItipError> {
    // Les messages partent de ce que les invités ont, pas de ce qui est rangé
    let old = told.as_ref().unwrap_or(&stored).as_ref();
    let scheduling = Scheduling {
        owner,
        zone,
        now: Timestamp::now(),
        limits: &Limits::default(),
    };
    let concerns = |one: Option<&Calendar>| one.is_some_and(|one| scheduling.concerns(one));
    let meeting = concerns(new.as_ref());
    // La réunion d'un autre, gardée telle quelle : rien à en dire
    if !meeting && !concerns(old) {
        return Ok(Compared {
            new,
            merged: false,
            meeting,
            changes: Changes::default(),
        });
    }
    let kept = match (&stored, &new) {
        (Some(stored), Some(new)) if keep && meeting => {
            match scheduling.keep_answers(stored, new) {
                Err(ItipError::UidMismatch) => None,
                other => other?,
            }
        }
        _ => None,
    };
    let merged = kept.is_some();
    if let Some(text) = kept {
        new = Some(parsed(text.as_bytes()).ok_or(ItipError::Unsupported)?);
    }
    let changes = scheduling.changes(old, new.as_ref());
    let changes = match changes {
        // La base refuse de changer l'`UID` d'un objet, et sait dire pourquoi
        Err(ItipError::UidMismatch) if old.is_some() && new.is_some() => Ok(Changes::default()),
        other => other,
    };
    Ok(Compared {
        new,
        merged,
        meeting,
        changes: changes?,
    })
}

/// Texte à ranger : celui du moteur, et ce que sont devenus les messages.
fn noted(
    new: &Calendar,
    changes: &Changes,
    colleagues: &BTreeMap<Address, String>,
) -> Result<Option<String>, ItipError> {
    let Some(first) = changes.messages.first() else {
        return Ok(changes.text.clone());
    };
    let messages = changes.messages.iter();
    let recipients: BTreeSet<_> = messages.flat_map(|one| &one.recipients).collect();
    let status = |one: &Address| {
        let status = match colleagues.contains_key(one) {
            true => DELIVERED,
            false => MAILED,
        };
        recipients.contains(one).then_some(status)
    };
    let edited = changes.text.as_ref().map(|text| parsed(text.as_bytes()));
    let new = match &edited {
        Some(edited) => edited.as_ref().ok_or(ItipError::Unsupported)?,
        None => new,
    };
    let method = match first.method {
        Method::Reply => Method::Reply,
        _ => Method::Request,
    };
    Ok(Some(with_statuses(
        new,
        method,
        status,
        &Limits::default(),
    )?))
}

fn refusal(error: ItipError) -> DavCondition {
    match error {
        ItipError::TooManyAttendees => DavCondition::MaxAttendees,
        ItipError::MessagesTooLarge => DavCondition::MaxResourceSize,
        ItipError::OrganizerMismatch => DavCondition::SameOrganizer,
        _ => DavCondition::ValidCalendarObject,
    }
}
