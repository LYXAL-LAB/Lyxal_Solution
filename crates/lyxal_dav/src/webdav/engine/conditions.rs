// SPDX-License-Identifier: AGPL-3.0-only

//! Conditions d'une requête : `If` (RFC 4918 §10.4), puis celles de la RFC 9110 §13.
//!
//! Elles sont jugées ici, une fois, sur un état lu. Pour une écriture, cet état est rendu au
//! magasin, qui le recontrôle dans sa transaction : deux téléphones ne peuvent pas s'écraser l'un
//! l'autre entre la lecture et l'écriture.

use super::{
    store::{DavFailure, DavResource, ExpectedState, ResourceState},
    DavEngine, PAGE_BYTES,
};
use crate::webdav::{DavHeaders, ETagOutcome, IfState, PropertyQuery, ResourcePath};
use jiff::Timestamp;

/// Ce que décident les conditions.
pub(super) enum Check {
    /// Exécuter ; les états dont dépend cette décision, vides sans condition.
    Proceed(Vec<ExpectedState>),
    /// `304`.
    NotModified,
    /// `412`.
    Failed,
}

/// La requête porte une condition.
pub(super) fn has_conditions(headers: &DavHeaders) -> bool {
    headers.if_schedule_tag_match.is_some() || names_version(headers)
}

/// Une condition porte sur la version de la ressource, et pas seulement sur son `Schedule-Tag`.
fn names_version(headers: &DavHeaders) -> bool {
    headers.condition.is_some()
        || headers.if_match.is_some()
        || headers.if_none_match.is_some()
        || headers.if_modified_since.is_some()
        || headers.if_unmodified_since.is_some()
}

impl DavEngine {
    /// Juge les conditions. `target` : la ressource de la requête ; `read` : la méthode est `GET`
    /// ou `HEAD`.
    pub(super) async fn check(
        &self,
        path: &ResourcePath,
        target: Option<&DavResource>,
        headers: &DavHeaders,
        read: bool,
    ) -> Result<Check, DavFailure> {
        if !has_conditions(headers) {
            return Ok(Check::Proceed(Vec::new()));
        }
        // Une ressource que nomme `If` et que la personne ne voit pas est absente : elle n'est dans
        // aucun état.
        let mut paths: Vec<ResourcePath> = Vec::new();
        for (named, _) in headers.condition.iter().flat_map(|header| header.states()) {
            if let Some(named) = named {
                if !named.is_same(path) && !paths.iter().any(|other| other.is_same(named)) {
                    paths.push(named.clone());
                }
            }
        }
        let others = self.states(&paths).await?;
        let state = |named: Option<&ResourcePath>| match named.filter(|named| !named.is_same(path))
        {
            None => target,
            Some(named) => {
                let index = paths.iter().position(|other| other.is_same(named));
                index.and_then(|index| others.get(index)?.as_ref())
            }
        };
        if let Some(header) = &headers.condition {
            let holds = header.holds(|named, wanted| {
                state(named).is_some_and(|resource| match wanted {
                    IfState::ETag(tag) => resource.etag.as_ref().is_some_and(|e| e.strong_eq(tag)),
                    IfState::Token(token) => token
                        .strip_prefix(&self.context.sync_prefix)
                        .is_some_and(|token| resource.sync_token() == Some(token)),
                })
            });
            if !holds {
                return Ok(Check::Failed);
            }
        }
        if let Some(wanted) = &headers.if_schedule_tag_match {
            let tag = target.and_then(DavResource::schedule_tag);
            if !tag.is_some_and(|tag| tag.strong_eq(wanted)) {
                return Ok(Check::Failed);
            }
        }
        // Une date HTTP n'a que des secondes.
        let modified = target.and_then(|resource| resource.modified);
        let later = |limit: Option<Timestamp>| {
            limit.is_some_and(|limit| modified.is_some_and(|m| m.as_second() > limit.as_second()))
        };
        if headers.if_match.is_none() && later(headers.if_unmodified_since) {
            return Ok(Check::Failed);
        }
        let etag = target.and_then(|resource| resource.etag.as_ref());
        match headers.check_etags(target.is_some(), etag, read) {
            ETagOutcome::Failed => return Ok(Check::Failed),
            ETagOutcome::NotModified => return Ok(Check::NotModified),
            ETagOutcome::Proceed => {}
        }
        if read
            && headers.if_none_match.is_none()
            && headers.if_modified_since.is_some()
            && modified.is_some()
            && !later(headers.if_modified_since)
        {
            return Ok(Check::NotModified);
        }
        // Un jeton change sans cesse : il n'est recontrôlé que si une condition en parle.
        let names_token = |resource: &ResourcePath| {
            let mut states = headers.condition.iter().flat_map(|header| header.states());
            states.any(|(named, state)| {
                named.unwrap_or(path).is_same(resource) && matches!(state, IfState::Token(_))
            })
        };
        let dated = headers.if_match.is_none() && headers.if_unmodified_since.is_some();
        // Le `Schedule-Tag` seul laisse passer les réponses arrivées depuis, qui changent l'`ETag`
        let tagged = headers.if_schedule_tag_match.is_some();
        let versioned = names_version(headers);
        let expected = |named: &ResourcePath, resource: Option<&DavResource>| ExpectedState {
            path: named.clone(),
            state: resource.map(|resource| ResourceState {
                etag: resource.etag.clone().filter(|_| versioned),
                schedule_tag: resource
                    .schedule_tag()
                    .filter(|_| tagged && named.is_same(path))
                    .cloned(),
                modified: resource.modified.filter(|_| dated && named.is_same(path)),
                sync_token: resource
                    .sync_token()
                    .filter(|_| names_token(named))
                    .map(str::to_string),
            }),
        };
        let mut states = vec![expected(path, target)];
        let named = paths.iter().zip(&others);
        states.extend(named.map(|(path, other)| expected(path, other.as_ref())));
        Ok(Check::Proceed(states))
    }

    async fn states(&self, paths: &[ResourcePath]) -> Result<Vec<Option<DavResource>>, DavFailure> {
        let nothing = PropertyQuery::Named(Vec::new());
        let mut found = Vec::new();
        while let Some(rest) = paths.get(found.len()..).filter(|rest| !rest.is_empty()) {
            let page = self.store.read(rest, &nothing, PAGE_BYTES).await?;
            if page.is_empty() || page.len() > rest.len() {
                return Err(DavFailure::Store);
            }
            found.extend(page);
        }
        Ok(found)
    }
}
