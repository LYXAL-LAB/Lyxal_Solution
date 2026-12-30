// SPDX-License-Identifier: AGPL-3.0-only
//
// Comportements comparés à Stalwart 1.1.1 (commit 3adead9), crates/groupware/src/scheduling, et à
// sabre/vobject 4 (commit 07b55f4), lib/ITip/Broker.php ; code écrit pour Lyxal.

//! Invitations (iTIP, RFC 5546 ; règles d'un serveur CalDAV, RFC 6638), sans réseau ni base.
//!
//! * [`Scheduling::changes`] compare deux versions d'un objet et rend les messages à envoyer, avec
//!   le texte à ranger ;
//! * [`Scheduling::receive`] applique un message reçu à l'objet rangé ;
//! * [`Scheduling::keep_answers`] garde les réponses arrivées pendant qu'un logiciel écrivait.
//!
//! Ce module croit l'expéditeur que l'appelant lui donne : à lui de l'avoir vérifié. Rejouer un
//! message ne change rien.

mod answers;
mod attendee;
mod counter;
mod organizer;
mod receive;
mod render;
mod view;

use crate::{
    ical::{Calendar, Entry, Property},
    text::{Edit, Param},
    tz::Zone,
    Address, DavFormatError, Limits,
};
use jiff::Timestamp;
use std::collections::BTreeSet;

/// Invités d'un événement au plus.
pub const MAX_ATTENDEES: usize = 200;

/// Sorte de message.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Method {
    /// Invitation, ou nouvelle version.
    Request,
    /// Réponse d'un invité.
    Reply,
    /// Annulation.
    Cancel,
    /// Contre-proposition d'un invité.
    Counter,
    /// Refus d'une contre-proposition.
    DeclineCounter,
}

impl Method {
    /// Sortes que Lyxal traite.
    pub const ALL: [Self; 5] = [
        Self::Request,
        Self::Reply,
        Self::Cancel,
        Self::Counter,
        Self::DeclineCounter,
    ];

    /// Lit une valeur de `METHOD`, sans casse ; `None` : sorte non traitée.
    pub fn parse(name: &str) -> Option<Self> {
        let mut all = Self::ALL.into_iter();
        all.find(|one| one.as_str().eq_ignore_ascii_case(name.trim()))
    }

    /// Nom écrit dans `METHOD`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Request => "REQUEST",
            Self::Reply => "REPLY",
            Self::Cancel => "CANCEL",
            Self::Counter => "COUNTER",
            Self::DeclineCounter => "DECLINECOUNTER",
        }
    }
}

/// Message à envoyer.
#[derive(Clone, PartialEq, Eq)]
pub struct Message {
    /// Sorte.
    pub method: Method,
    /// Adresse de la personne au nom de qui il part.
    pub sender: Address,
    /// Destinataires d'un même texte, triés.
    pub recipients: Vec<Address>,
    /// Première invitation de ces destinataires.
    pub first: bool,
    /// Faux si ni les dates ni la liste des occurrences ne changent pour ces destinataires.
    pub significant: bool,
    /// Texte iCalendar, `METHOD` compris ; sans rappel ni paramètre propre au serveur.
    pub text: String,
}

/// N'écrit ni adresse ni texte.
impl std::fmt::Debug for Message {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Message")
            .field("method", &self.method)
            .field("recipients", &self.recipients.len())
            .field("first", &self.first)
            .field("significant", &self.significant)
            .field("bytes", &self.text.len())
            .finish()
    }
}

/// Contre-proposition, ou son refus, à envoyer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Proposal {
    /// Message, à un seul destinataire.
    pub message: Message,
    /// Date d'origine de l'occurrence, en secondes ; `None` : la réunion entière.
    pub instance: Option<i64>,
}

/// Dates qu'un changement de l'organisateur déplace, ajoute ou retire pour des invités.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rescheduled {
    /// Invités, triés.
    pub guests: Vec<Address>,
    /// Occurrences touchées, par leur date d'origine en secondes ; `None` : toute la réunion.
    pub instances: Option<BTreeSet<i64>>,
}

/// Suites d'un changement fait par le titulaire de l'agenda.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Changes {
    /// Messages, dans l'ordre d'envoi : une annulation précède une invitation.
    pub messages: Vec<Message>,
    /// Dates changées par l'organisateur, pour ceux qu'il avait déjà invités.
    pub rescheduled: Vec<Rescheduled>,
    /// Texte à ranger à la place de celui reçu (`SEQUENCE`, réponses remises à zéro) ; `None` s'il
    /// ne change pas.
    pub text: Option<String>,
    /// Participants que le serveur aurait dû prévenir et qui n'ont pas d'adresse électronique.
    pub unreachable: usize,
}

/// Ce qu'un message reçu change à l'objet rangé.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Received {
    /// Première invitation : l'objet est nouveau.
    Invitation,
    /// Nouvelle version d'une invitation.
    Update,
    /// La même invitation, avec d'autres réponses d'invités.
    Answers,
    /// Événement, ou certaines occurrences, annulés.
    Cancellation,
    /// Réponse d'un invité.
    Reply,
}

impl Received {
    /// Des réponses seulement : le `Schedule-Tag` de l'objet ne change pas (RFC 6638 §3.2.10).
    pub fn keeps_schedule_tag(self) -> bool {
        matches!(self, Self::Answers | Self::Reply)
    }
}

/// Effet d'un message reçu.
#[derive(Clone, PartialEq, Eq)]
pub enum Applied {
    /// Texte à ranger.
    Store {
        /// Ce qui change.
        change: Received,
        /// Texte entier, sans `METHOD`.
        text: String,
    },
    /// Contre-proposition d'un invité, que l'organisateur accepte ou refuse : rien à ranger.
    Proposed {
        /// Date d'origine de l'occurrence, en secondes ; `None` : la réunion entière.
        instance: Option<i64>,
    },
    /// Déjà appliqué, ou message qui ne change rien.
    Unchanged,
    /// Plus ancien que ce qui est rangé.
    Outdated,
}

/// N'écrit pas le texte.
impl std::fmt::Debug for Applied {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Store { change, text } => write!(f, "Store({change:?}, {} octets)", text.len()),
            Self::Proposed { .. } => f.write_str("Proposed"),
            Self::Unchanged => f.write_str("Unchanged"),
            Self::Outdated => f.write_str("Outdated"),
        }
    }
}

/// Refus.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum ItipError {
    /// Plus de [`MAX_ATTENDEES`] invités.
    #[error("trop d'invités")]
    TooManyAttendees,
    /// Les messages à écrire dépassent ensemble la borne.
    #[error("messages trop volumineux")]
    MessagesTooLarge,
    /// Plusieurs organisateurs, un organisateur remplacé, ou un expéditeur qui n'est pas lui.
    #[error("l'organisateur ne correspond pas")]
    OrganizerMismatch,
    /// Objets d'`UID` différents.
    #[error("l'identifiant ne correspond pas")]
    UidMismatch,
    /// La personne n'est pas invitée.
    #[error("personne non invitée")]
    NotInvited,
    /// Réponse ou annulation sans objet rangé, ou occurrence qui n'existe pas.
    #[error("événement ou occurrence inconnu")]
    Unknown,
    /// L'organisateur n'accepte pas de contre-proposition.
    #[error("contre-proposition refusée d'avance")]
    Forbidden,
    /// Message sans `METHOD`, d'une sorte que Lyxal ne traite pas, ou sans événement ni tâche.
    #[error("message non pris en charge")]
    Unsupported,
    /// Texte impossible à lire ou à écrire.
    #[error(transparent)]
    Format(#[from] DavFormatError),
}

/// Note dans `calendar` ce que sont devenus les messages de sorte `method` (`SCHEDULE-STATUS`, RFC
/// 6638 §3.2.9) : sur la ligne de chaque invité, ou celle de l'organisateur pour une réponse.
/// `status` rend le code d'un destinataire ; `None` : ligne laissée.
pub fn with_statuses(
    calendar: &Calendar,
    method: Method,
    status: impl Fn(&Address) -> Option<&'static str>,
    limits: &Limits,
) -> Result<String, DavFormatError> {
    let property = match method {
        Method::Request | Method::Cancel | Method::DeclineCounter => Property::Attendee,
        Method::Reply | Method::Counter => Property::Organizer,
    };
    let entries = calendar
        .top_level()
        .flat_map(|(_, component)| component.entries_named(&property));
    let edits = entries.filter_map(|entry| {
        let status = status(&entry.address()?)?;
        Some(Edit::set_param(
            entry.line()?,
            Param::new("SCHEDULE-STATUS", status),
        ))
    });
    let edited = calendar.apply(edits.collect(), limits)?.value;
    Ok(edited.source().as_str().to_string())
}

/// Titulaire d'un agenda, et ce qu'il faut pour comparer des dates.
#[derive(Debug, Clone, Copy)]
pub struct Scheduling<'a> {
    /// Adresses du titulaire.
    pub owner: &'a [Address],
    /// Fuseau de l'agenda, pour les heures sans fuseau.
    pub zone: &'a Zone,
    /// Heure du changement (`DTSTAMP` des messages).
    pub now: Timestamp,
    /// Bornes de lecture et d'écriture.
    pub limits: &'a Limits,
}

impl Scheduling<'_> {
    /// Vrai si le titulaire est l'organisateur ou un invité de `calendar`, dont l'organisateur a une
    /// adresse électronique : l'objet ne sert alors qu'une fois dans ses agendas (RFC 6638 §3.2.4.1).
    pub fn concerns(&self, calendar: &Calendar) -> bool {
        let owns = |entry: &Entry| {
            let address = entry.address();
            address.is_some_and(|address| self.owner.contains(&address))
        };
        calendar.top_level().any(|(_, component)| {
            let organizer = component.entry(&Property::Organizer);
            organizer.is_some_and(|organizer| {
                let mut guests = component.entries_named(&Property::Attendee);
                owns(organizer) || (organizer.address().is_some() && guests.any(owns))
            })
        })
    }

    /// Messages que demande le passage de `old` à `new` ; `None` : objet créé ou supprimé. Rien
    /// n'est à envoyer pour un objet sans organisateur, ou dont le titulaire n'est ni
    /// l'organisateur ni un invité.
    pub fn changes(
        &self,
        old: Option<&Calendar>,
        new: Option<&Calendar>,
    ) -> Result<Changes, ItipError> {
        let old = old.map(|old| self.view(old)).transpose()?.flatten();
        let new = new.map(|new| self.view(new)).transpose()?.flatten();
        if let (Some(old), Some(new)) = (&old, &new) {
            if old.uid != new.uid {
                return Err(ItipError::UidMismatch);
            }
            // Cesser d'inviter est permis, changer d'organisateur ne l'est pas
            let replaced = old.organizer.is_some() && new.organizer.is_some();
            if replaced && old.organizer_address() != new.organizer_address() {
                return Err(ItipError::OrganizerMismatch);
            }
        }
        let organizes = |view: &view::View<'_>| {
            let address = view.organizer_address();
            address.is_some_and(|address| self.owner.contains(&address))
        };
        if old.as_ref().is_some_and(organizes) || new.as_ref().is_some_and(organizes) {
            self.organizer_changes(old, new)
        } else {
            self.attendee_changes(old, new)
        }
    }

    /// `new` avec les réponses de `stored`, celles du titulaire à part : le logiciel qui l'a écrit ne
    /// les avait peut-être pas lues (RFC 6638 §3.2.10.1). `None` : rien à reprendre.
    pub fn keep_answers(
        &self,
        stored: &Calendar,
        new: &Calendar,
    ) -> Result<Option<String>, ItipError> {
        let (Some(stored), Some(new)) = (self.view(stored)?, self.view(new)?) else {
            return Ok(None);
        };
        if stored.uid != new.uid {
            return Err(ItipError::UidMismatch);
        }
        self.merged(&stored, &new)
    }

    /// Applique le message `message`, envoyé par `sender`, à l'objet rangé `stored`.
    pub fn receive(
        &self,
        stored: Option<&Calendar>,
        message: &Calendar,
        sender: &Address,
    ) -> Result<Applied, ItipError> {
        self.apply(stored, message, sender)
    }
}
