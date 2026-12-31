// SPDX-License-Identifier: AGPL-3.0-only

//! Écriture d'un objet, la même par CalDAV et par JMAP : invitations comparées à ce que les invités
//! ont reçu, texte chiffré, puis une seule transaction.

use crate::{
    models::*,
    object::CalendarText,
    schedule::{new_object, Given, Invitations, Planned, ScheduleSignal},
    CalendarError, CalendarStore,
};
use lyxal_dav::{itip::Method, webdav::DavCondition};
use lyxal_secrets::SealedTexts;
use lyxal_surreal::ToSql;

/// Écritures refaites au plus quand une autre passe entre la comparaison et l'écriture.
pub(crate) const ROUNDS: usize = 3;

/// Écrit au nom d'une personne.
pub(crate) struct ObjectWriter {
    /// Session de la personne, pour ce qui n'envoie rien ; absente : tout passe par l'hôte.
    pub(crate) user: Option<CalendarStore>,
    pub(crate) host: CalendarStore,
    pub(crate) texts: SealedTexts,
    pub(crate) organization: CalendarRecordId,
    pub(crate) person: PersonRef,
    pub(crate) signal: ScheduleSignal,
}

/// Version que les invités ont.
#[derive(Clone)]
pub(crate) enum Told {
    /// Celle qui est rangée.
    Same,
    /// Aucune.
    Nothing,
    /// Une plus ancienne : la suite a été rangée sans prévenir.
    Version(Vec<u8>),
}

/// Objet que l'écriture remplace.
pub(crate) struct There {
    pub(crate) object: CalendarObject,
    pub(crate) text: Vec<u8>,
    pub(crate) told: Told,
}

/// Ce que demande une écriture.
#[derive(Default)]
pub(crate) struct PutOptions {
    pub(crate) expected: Vec<ExpectedEntry>,
    /// La base refusera : rien à comparer.
    pub(crate) refused: bool,
    /// Les réponses d'invités rangées sont gardées.
    pub(crate) keep: bool,
    /// Prévenir les participants ; sinon, la version qu'ils ont est gardée.
    pub(crate) notify: bool,
    /// Refuser si un participant à prévenir n'a pas d'adresse électronique.
    pub(crate) strict: bool,
    /// Brouillon, ou plus.
    pub(crate) draft: Option<bool>,
    /// Agenda d'arrivée.
    pub(crate) to_calendar: Option<CalendarPlace>,
    /// Refuser un `UID` qu'a déjà un autre objet du propriétaire.
    pub(crate) unique_uid: bool,
    /// Ce que la personne pose pour elle seule.
    pub(crate) values: Option<PersonalValues>,
    /// Identifiant d'un objet neuf.
    pub(crate) object: Option<CalendarRecordId>,
}

/// Écriture refusée.
pub(crate) enum WriteError {
    /// L'objet ne peut pas être écrit ainsi.
    Condition(DavCondition),
    /// Un participant à prévenir n'a pas d'adresse électronique.
    Unreachable,
    /// Refus de la base, ou panne. `judged` : comparé à la version lue.
    Failed { error: CalendarError, judged: bool },
}

impl<E: Into<CalendarError>> From<E> for WriteError {
    fn from(error: E) -> Self {
        Self::Failed {
            error: error.into(),
            judged: false,
        }
    }
}

impl WriteError {
    /// Comparé à un texte changé depuis.
    pub(crate) fn is_stale(&self) -> bool {
        matches!(self, Self::Failed { error, judged: true } if error.refusal() == Some("CALENDAR_CHANGED"))
    }
}

/// Objet écrit.
pub(crate) struct Put {
    pub(crate) object: CalendarRecordId,
    pub(crate) written: ObjectWritten,
    /// Texte rangé à la place de celui de l'appelant.
    pub(crate) edited: Option<CalendarText>,
}

impl ObjectWriter {
    /// Texte ouvert d'un objet.
    pub(crate) async fn opened(
        &self,
        object: &CalendarRecordId,
        text: &SealedBytes,
    ) -> Result<Vec<u8>, CalendarError> {
        let opened = self
            .texts
            .open(&self.organization, object, &text.content, &text.sealed_key);
        Ok(opened.await?)
    }

    /// Objet lu par quelqu'un qui écrit dans son agenda.
    pub(crate) async fn there(
        &self,
        object: CalendarObject,
        text: Vec<u8>,
        announced: Option<&SealedBytes>,
    ) -> Result<There, CalendarError> {
        let told = match (object.announced, announced) {
            (None, _) => Told::Same,
            (Some(0), _) => Told::Nothing,
            (Some(_), Some(version)) => Told::Version(self.opened(&object.object, version).await?),
            (Some(_), None) => return Err(CalendarError::Unreadable),
        };
        Ok(There { object, text, told })
    }

    pub(crate) fn invitations(&self) -> Invitations {
        Invitations {
            host: self.host.clone(),
            texts: self.texts.clone(),
            organization: self.organization.clone(),
            person: self.person.clone(),
        }
    }

    /// Invitations que demande cette écriture, pour le propriétaire de l'agenda.
    async fn plan(
        &self,
        calendar: &CalendarPlace,
        object: &CalendarRecordId,
        given: Given,
    ) -> Result<Planned, WriteError> {
        let planned = self.invitations().plan(calendar, object, given).await;
        match planned {
            // Agenda disparu entre-temps : l'écriture le dira
            Err(error) if error.refusal() == Some("CALENDAR_NOT_FOUND") => Ok(Planned::default()),
            other => other?.map_err(WriteError::Condition),
        }
    }

    /// Une tentative. Un objet arrivé depuis la lecture est refusé par la base
    /// (`CALENDAR_CHANGED`) : la clé du texte est liée à celui qui était là, ou à un nouveau.
    pub(crate) async fn put(
        &self,
        (calendar, name): (&CalendarPlace, &str),
        text: &CalendarText,
        there: Option<&There>,
        options: PutOptions,
    ) -> Result<Put, WriteError> {
        let object = there.map(|there| there.object.object.clone());
        let object = object.or(options.object).unwrap_or_else(new_object);
        let planned = if options.refused {
            Planned::default()
        } else {
            let given = Given {
                stored: there.map(|there| there.text.clone()),
                told: there.map_or(Told::Same, |there| there.told.clone()),
                new: Some(text.calendar.clone()),
                keep: options.keep,
                notify: options.notify,
            };
            // Déplacé, l'objet parle pour le propriétaire de l'agenda d'arrivée
            let place = options.to_calendar.as_ref().unwrap_or(calendar);
            self.plan(place, &object, given).await?
        };
        if planned.unreachable && options.strict {
            return Err(WriteError::Unreachable);
        }
        let edited = match planned.text {
            None => None,
            Some(edited) => {
                let read = CalendarText::read(edited.into_bytes()).await;
                let read = read.ok_or(CalendarError::Interrupted)?;
                Some(read.map_err(WriteError::Condition)?)
            }
        };
        let kept = edited.as_ref().unwrap_or(text);
        let sealed = self.texts.seal(&self.organization, &object, &kept.text);
        let sealed = sealed.await.map_err(CalendarError::from)?;
        let mut expected = options.expected;
        let (sends, judged) = (!planned.messages.is_empty(), planned.judged);
        if judged {
            expected.push(compared(calendar, name, there));
        }
        // Un brouillon sans participant n'est pas annoncé non plus
        let held = (options.draft == Some(true)).then_some("held");
        let invitations = planned.invitations.or(held);
        let params = ObjectPutParams {
            calendar: calendar.clone(),
            name: name.to_string(),
            object: object.to_sql(),
            uid: kept.uid.clone(),
            component: kept.component.to_string(),
            size: i64::try_from(kept.text.len()).unwrap_or(i64::MAX),
            starts_at: kept.starts_at,
            ends_at: kept.ends_at,
            recurring: kept.recurring,
            alarm: kept.alarm,
            facts: kept.facts.clone(),
            content: sealed.content.into(),
            sealed_key: sealed.sealed_key,
            expected,
            scheduling: planned.scheduling,
            messages: planned.messages,
            settles: planned.settles,
            invitations: invitations.map(str::to_string),
            draft: options.draft,
            to_calendar: options.to_calendar,
            unique_uid: options.unique_uid,
            values: options.values,
            person: self.named(sends),
        };
        let written = self.session(sends).object_put(params).await;
        let written = written.map_err(|error| WriteError::Failed {
            error: error.into(),
            judged,
        })?;
        if sends {
            self.signal.ring();
        }
        Ok(Put {
            object,
            written,
            edited,
        })
    }

    /// Une tentative. `reply` : prévenir l'organisateur que son invité n'a plus la réunion ;
    /// `notify` : prévenir qui que ce soit.
    pub(crate) async fn delete(
        &self,
        (calendar, name): (&CalendarPlace, &str),
        there: Option<&There>,
        mut expected: Vec<ExpectedEntry>,
        (notify, reply): (bool, bool),
    ) -> Result<(), WriteError> {
        let planned = match there {
            Some(there) => {
                let given = Given {
                    stored: Some(there.text.clone()),
                    told: there.told.clone(),
                    new: None,
                    keep: false,
                    notify,
                };
                self.plan(calendar, &there.object.object, given).await
            }
            None => Ok(Planned::default()),
        };
        let mut planned = match planned {
            // Une suppression n'est jamais refusée pour ce qu'elle devait annoncer
            Err(WriteError::Condition(_)) => {
                tracing::warn!("réunion illisible supprimée sans message");
                Planned::default()
            }
            other => other?,
        };
        if !reply {
            let answer = Method::Reply.as_str();
            planned.messages.retain(|one| one.method != answer);
        }
        let (sends, judged) = (!planned.messages.is_empty(), planned.judged);
        if judged {
            expected.push(compared(calendar, name, there));
        }
        let params = ObjectDeleteParams {
            calendar: calendar.clone(),
            name: name.to_string(),
            expected,
            messages: planned.messages,
            person: self.named(sends),
        };
        let deleted = self.session(sends).object_delete(params).await;
        deleted.map_err(|error| WriteError::Failed {
            error: error.into(),
            judged,
        })?;
        if sends {
            self.signal.ring();
        }
        Ok(())
    }

    /// Les messages ne s'écrivent que par l'hôte.
    fn session(&self, sends: bool) -> &CalendarStore {
        let user = self.user.as_ref().filter(|_| !sends);
        user.unwrap_or(&self.host)
    }

    fn named(&self, sends: bool) -> Option<PersonRef> {
        (sends || self.user.is_none()).then(|| self.person.clone())
    }
}

/// L'objet tel qu'il a été comparé : les messages ne valent que pour lui.
pub(crate) fn compared(
    calendar: &CalendarPlace,
    name: &str,
    there: Option<&There>,
) -> ExpectedEntry {
    ExpectedEntry {
        calendar: calendar.clone(),
        name: Some(name.to_string()),
        absent: there.is_none().then_some(true),
        seq: there.map(|there| there.object.seq),
        ..ExpectedEntry::default()
    }
}
