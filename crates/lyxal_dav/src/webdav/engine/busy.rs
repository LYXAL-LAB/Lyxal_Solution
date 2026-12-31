// SPDX-License-Identifier: AGPL-3.0-only

//! `free-busy-query` : chaque objet de la période est lu, une page à la fois ; seul le temps occupé
//! est gardé.

use super::{
    hold,
    listing::{PAGE_ITEMS, PAGE_MEMORY, READING},
    store::{Content, ContentRead, DavFailure, DavKind, DavResource, MemberPage},
    DavEngine, DavMemory, DavReply, PAGE_BYTES,
};
use crate::{
    tz::Zone,
    webdav::{
        calendar::{BusyError, BusyTimes, CalendarScope, TimeRange},
        DavCondition, PropertyQuery, ResourcePath,
    },
};
use jiff::Timestamp;
use std::{collections::VecDeque, sync::mpsc};

impl DavEngine {
    pub(super) async fn free_busy(
        &self,
        calendar: DavResource,
        period: (Timestamp, Timestamp),
        memory: &mut dyn DavMemory,
    ) -> Result<DavReply, DavFailure> {
        let scope = CalendarScope {
            component: Some("VEVENT".into()),
            period: Some(TimeRange {
                start: Some(period.0),
                end: Some(period.1),
            }),
        };
        let query = PropertyQuery::Named(Vec::new());
        let owner = self.store.calendar_owner(&calendar.path).await?;
        let mut busy = BusyTimes::new(period, calendar.zone().unwrap_or(Zone::Utc)).of(owner);
        let mut after: Option<String> = None;
        loop {
            hold(memory, PAGE_MEMORY)?;
            let last = after.as_deref();
            let page = self
                .store
                .candidates(&calendar.path, &scope, last, &query, PAGE_BYTES);
            let MemberPage { members, more } = page.await?;
            let last = members.last().and_then(|one| one.path.segments().last());
            after = last.map(str::to_string);
            if more && after.is_none() {
                return Err(DavFailure::Store);
            }
            let mut waiting: VecDeque<_> = members.into_iter().filter_map(weighed).collect();
            while !waiting.is_empty() {
                let texts = self.texts(&mut waiting, memory).await?;
                match self.occupy(busy, texts).await? {
                    Ok(next) => busy = next,
                    Err(BusyError::TooMuch) => {
                        return DavReply::forbidden(&DavCondition::MatchesWithinLimits)
                    }
                    Err(BusyError::Unreadable) => return Err(DavFailure::Store),
                }
            }
            if !more {
                break;
            }
        }
        let text = busy.finish(Timestamp::now(), None);
        let text = text.map_err(|_| DavFailure::Store)?;
        let reply = DavReply {
            body: super::DavBody::Content(text.into_bytes()),
            ..DavReply::status(200)
        };
        Ok(reply.with("content-type", "text/calendar; charset=utf-8"))
    }

    /// Textes des objets suivants : une page, ou un seul s'il la dépasse. Un objet supprimé depuis
    /// n'occupe plus rien.
    async fn texts(
        &self,
        waiting: &mut VecDeque<(ResourcePath, usize)>,
        memory: &mut dyn DavMemory,
    ) -> Result<Vec<String>, DavFailure> {
        let longest = waiting.front().map_or(0, |(_, length)| *length);
        let max = longest.clamp(PAGE_BYTES, DavResource::MAX_WEIGHT);
        let page = waiting.iter().take(PAGE_ITEMS);
        let paths: Vec<_> = page.map(|(path, _)| path.clone()).collect();
        // Textes chiffrés et clairs, et la lecture de l'un d'eux
        hold(memory, PAGE_MEMORY + (2 + READING) * max)?;
        let found = self.store.contents(&paths, max).await?;
        if found.is_empty() || found.len() > paths.len() {
            return Err(DavFailure::Store);
        }
        let mut texts = Vec::with_capacity(found.len());
        for one in found {
            let (path, _) = waiting.pop_front().ok_or(DavFailure::Store)?;
            match one {
                ContentRead::Found(found) => {
                    let Content { bytes, .. } = *found;
                    texts.push(String::from_utf8(bytes).map_err(|_| DavFailure::Store)?);
                }
                ContentRead::Absent => {}
                ContentRead::TooLong(length) => {
                    let alone = texts.is_empty() && length <= max;
                    if alone || length > DavResource::MAX_WEIGHT {
                        return Err(DavFailure::Store);
                    }
                    waiting.push_front((path, length));
                    break;
                }
            }
        }
        Ok(texts)
    }

    /// Ajoute ces objets au temps occupé, hors de la boucle asynchrone.
    async fn occupy(
        &self,
        mut busy: BusyTimes,
        texts: Vec<String>,
    ) -> Result<Result<BusyTimes, BusyError>, DavFailure> {
        let (sender, receiver) = mpsc::sync_channel(1);
        let work = move || {
            let read = texts.iter().try_for_each(|text| busy.add(text));
            // Personne n'attend plus : la requête est abandonnée
            let _ = sender.send(read.map(|()| busy));
        };
        self.store.compute(Box::new(work)).await?;
        receiver.try_recv().map_err(|_| DavFailure::Store)
    }
}

fn weighed(member: DavResource) -> Option<(ResourcePath, usize)> {
    match member.kind {
        DavKind::Object(object) => {
            let length = usize::try_from(object.length).unwrap_or(usize::MAX);
            Some((member.path, length))
        }
        _ => None,
    }
}
