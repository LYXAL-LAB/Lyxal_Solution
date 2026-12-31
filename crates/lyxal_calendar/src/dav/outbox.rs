// SPDX-License-Identifier: AGPL-3.0-only

//! Temps occupé des collègues, demandé à la boîte de départ. Les textes sont lus par la session de
//! l'hôte et ne sortent d'ici que pour le calcul des périodes.

use super::{failure, CalendarDav, ROUNDS};
use crate::{models::*, object::datetime, schedule::addresses};
use jiff::Timestamp;
use lyxal_dav::{
    tz::Zone,
    webdav::{BusyCalendar, BusyPage, BusyPerson, DavFailure, Proposed},
    Address,
};
use lyxal_surreal::ToSql;
use std::collections::HashMap;

impl CalendarDav {
    pub(super) async fn colleagues(
        &self,
        organizer: &Address,
        guests: &[Address],
    ) -> Result<Option<Vec<Option<BusyPerson>>>, DavFailure> {
        let params = ScheduleContextParams {
            person: self.reader(),
            calendar: None,
        };
        let own = self.host.schedule_context(params).await.map_err(failure)?;
        if !addresses(&own.addresses).contains(organizer) {
            return Ok(None);
        }
        if guests.is_empty() {
            return Ok(Some(Vec::new()));
        }
        let params = BusyPeopleParams {
            person: self.reader(),
            addresses: guests.iter().map(|one| one.as_str().to_string()).collect(),
        };
        let found = self.host.busy_people(params).await.map_err(failure)?;
        let people = found.people.into_iter().map(|one| {
            let calendars = one.calendars.into_iter().map(|one| BusyCalendar {
                key: one.calendar.to_sql(),
                zone: one.timezone.as_deref().and_then(Zone::iana),
                attending: one.attending,
            });
            let person = BusyPerson {
                addresses: addresses(&one.addresses),
                calendars: calendars.collect(),
                availability: one.availability.map(|hours| hours.to_sql()),
            };
            (one.identity.to_sql(), person)
        });
        let people: HashMap<_, _> = people.collect();
        let known = found.addresses.iter();
        let known = known.filter_map(|one| Some((Address::new(&one.address)?, &one.identity)));
        let known: HashMap<_, _> = known.collect();
        let place = |guest| people.get(&known.get(guest)?.to_sql()).cloned();
        Ok(Some(guests.iter().map(place).collect()))
    }

    /// Contre-proposition ou refus déposé dans la boîte de départ.
    pub(super) async fn proposal(&self, asked: &str) -> Result<Proposed, DavFailure> {
        let mut round = 0;
        loop {
            round += 1;
            let error = match self.writer().invitations().propose(asked).await {
                Ok(done) => {
                    if matches!(done, Proposed::Sent { .. }) {
                        self.signal.ring();
                    }
                    return Ok(done);
                }
                Err(error) => error,
            };
            match error.refusal() {
                Some("CALENDAR_CHANGED") if round < ROUNDS => {}
                Some("CALENDAR_MESSAGE_LIMIT") => return Ok(Proposed::Full),
                _ => return Err(failure(error)),
            }
        }
    }

    pub(super) async fn working_hours(
        &self,
        availability: &str,
    ) -> Result<Option<String>, DavFailure> {
        let params = BusyAvailabilityParams {
            availability: availability.to_string(),
        };
        let found = self.host.busy_availability(params).await;
        let found = found.map_err(failure)?;
        match (&found.inbox, &found.content, &found.sealed_key) {
            (Some(inbox), Some(content), Some(key)) => {
                self.hours(inbox, content, key).await.map(Some)
            }
            _ => Ok(None),
        }
    }

    pub(super) async fn occupied(
        &self,
        calendar: &str,
        (from, until): (Timestamp, Timestamp),
        after: Option<&str>,
        max_bytes: usize,
    ) -> Result<BusyPage, DavFailure> {
        let params = BusyTextsParams {
            calendar: calendar.to_string(),
            from: datetime(from).ok_or(DavFailure::Store)?,
            until: datetime(until).ok_or(DavFailure::Store)?,
            after: after.map(str::to_string),
            max_bytes: i64::try_from(max_bytes).map_err(|_| DavFailure::Store)?,
        };
        let found = self.host.busy_texts(params).await.map_err(failure)?;
        let organization = &self.person.organization;
        let mut texts = Vec::with_capacity(found.items.len());
        for one in found.items {
            let text = self
                .bodies
                .open(organization, &one.object, &one.content, &one.sealed_key);
            let text = text.await.map_err(failure)?;
            texts.push(String::from_utf8(text).map_err(|_| DavFailure::Store)?);
        }
        Ok(BusyPage {
            texts,
            next: found.next,
        })
    }
}
