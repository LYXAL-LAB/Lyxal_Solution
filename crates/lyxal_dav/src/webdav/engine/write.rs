// SPDX-License-Identifier: AGPL-3.0-only

//! Écritures : `PUT`, `DELETE`, `MKCOL`, `MKCALENDAR`, `COPY`, `MOVE`, `PROPPATCH`.

use super::{
    conditions::{has_conditions, Check},
    properties::is_protected,
    store::{
        DavFailure, ExpectedState, NewCollection, PropertyRefusal, Relocation, RelocationMode,
        Stored, WriteRefusal,
    },
    DavEngine, DavReply,
};
use crate::{
    webdav::{
        grammar::dav, property_statuses, CardCondition, DavCondition, DavHeaders, DavStatus, Depth,
        Multistatus, PropertyChange, PropertyQuery, PropertyStatuses, ResourcePath,
        ReturnPreference,
    },
    xml::{XmlName, XmlNamespace, XmlNode, XmlValue},
};
use std::fmt;

/// Relectures quand la ressource change pendant l'écriture.
const ATTEMPTS: usize = 3;
/// Réponse à un `MKCOL` étendu refusé.
const MKCOL_RESPONSE: &str = "mkcol-response";

/// Écriture à faire.
enum Write<'w> {
    Put(&'w [u8], Option<&'w str>),
    /// Faux : sans prévenir l'organisateur.
    Delete(bool),
    Relocate(Relocation),
    /// Et l'élément qui dit un refus.
    Create(NewCollection, XmlName),
    Update(&'w [PropertyChange]),
}

impl DavEngine {
    pub(super) async fn put(
        &self,
        path: &ResourcePath,
        headers: &DavHeaders,
        content: &[u8],
    ) -> Result<DavReply, DavFailure> {
        // Un morceau ne doit jamais être pris pour le tout (RFC 9110 §14.5).
        if headers.partial {
            return Ok(DavReply::status(400));
        }
        let write = Write::Put(content, headers.content_type.as_deref());
        self.write(path, headers, write).await
    }

    pub(super) async fn delete(
        &self,
        path: &ResourcePath,
        headers: &DavHeaders,
    ) -> Result<DavReply, DavFailure> {
        let write = Write::Delete(headers.schedule_reply);
        self.write(path, headers, write).await
    }

    pub(super) async fn relocate(
        &self,
        path: &ResourcePath,
        headers: &DavHeaders,
        copy: bool,
    ) -> Result<DavReply, DavFailure> {
        let mode = match (copy, headers.depth.unwrap_or(Depth::Infinity)) {
            (true, Depth::Infinity) => RelocationMode::Copy,
            (true, Depth::Zero) => RelocationMode::CopyAlone,
            (false, Depth::Infinity) => RelocationMode::Move,
            _ => return Ok(DavReply::status(400)),
        };
        let Some(to) = &headers.destination else {
            return Ok(DavReply::status(400));
        };
        // Sur elle-même, dans elle-même, ou à la place de ce qui la contient (RFC 4918 §9.8.5).
        if to.is_within(path) || path.is_within(to) {
            return Ok(DavReply::status(403));
        }
        let relocation = Relocation {
            from: path.clone(),
            to: to.clone(),
            mode,
            overwrite: headers.overwrite,
        };
        self.write(path, headers, Write::Relocate(relocation)).await
    }

    pub(super) async fn create(
        &self,
        path: &ResourcePath,
        headers: &DavHeaders,
        properties: Option<Vec<XmlValue>>,
    ) -> Result<DavReply, DavFailure> {
        let mut collection = NewCollection {
            path: path.clone(),
            types: Vec::new(),
            properties: Vec::new(),
        };
        if let Some(properties) = properties {
            let mut kinds = None;
            for property in properties {
                if property.start.name == dav("resourcetype") {
                    kinds = Some(types(&property));
                } else {
                    collection.properties.push(property);
                }
            }
            // RFC 5689 §3 : type exigé, et `collection` parmi lui.
            let Some(mut kinds) = kinds else {
                return Ok(DavReply::status(400));
            };
            let count = kinds.len();
            kinds.retain(|name| *name != dav("collection"));
            let mut refused = protected_names(&collection);
            if kinds.len() == count {
                refused.push(wrong_type());
            }
            if !refused.is_empty() {
                return refused_creation(&dav(MKCOL_RESPONSE), &collection, refused);
            }
            collection.types = kinds;
        }
        self.write(
            path,
            headers,
            Write::Create(collection, dav(MKCOL_RESPONSE)),
        )
        .await
    }

    /// `MKCALENDAR` : le type va de soi, un autre est refusé (macOS crée ainsi un abonnement, qui
    /// deviendrait un agenda vide). Un refus se dit comme celui d'un `MKCOL` étendu.
    pub(super) async fn create_calendar(
        &self,
        path: &ResourcePath,
        headers: &DavHeaders,
        mut properties: Vec<XmlValue>,
    ) -> Result<DavReply, DavFailure> {
        let calendar = XmlName::new(XmlNamespace::CalDav, "calendar");
        let mut other = false;
        properties.retain(|property| {
            let kind = property.start.name == dav("resourcetype");
            let expected = |name: &XmlName| *name == calendar || *name == dav("collection");
            other |= kind && !types(property).iter().all(expected);
            !kind
        });
        let collection = NewCollection {
            path: path.clone(),
            types: vec![calendar],
            properties,
        };
        let mut refused = protected_names(&collection);
        if other {
            refused.push(wrong_type());
        }
        if !refused.is_empty() {
            return refused_creation(&calendar_response(), &collection, refused);
        }
        self.write(
            path,
            headers,
            Write::Create(collection, calendar_response()),
        )
        .await
    }

    pub(super) async fn update(
        &self,
        path: &ResourcePath,
        headers: &DavHeaders,
        changes: &[PropertyChange],
    ) -> Result<DavReply, DavFailure> {
        let refused: Vec<_> = changes
            .iter()
            .map(change_name)
            .filter(|name| is_protected(name))
            .map(protected)
            .collect();
        if refused.is_empty() {
            return self.write(path, headers, Write::Update(changes)).await;
        }
        let target = self.read(path, &PropertyQuery::Named(Vec::new())).await?;
        let Some(target) = target else {
            return Ok(DavReply::status(404));
        };
        Ok(
            match self.check(path, Some(&target), headers, false).await? {
                Check::Proceed(_) => updated(path, headers, changes, refused)?,
                Check::NotModified | Check::Failed => DavReply::status(412),
            },
        )
    }

    /// Juge les conditions, écrit, et recommence si la ressource a changé entre les deux.
    async fn write(
        &self,
        path: &ResourcePath,
        headers: &DavHeaders,
        write: Write<'_>,
    ) -> Result<DavReply, DavFailure> {
        for _ in 0..ATTEMPTS {
            let mut expected = Vec::new();
            if has_conditions(headers) {
                let target = self.read(path, &PropertyQuery::Named(Vec::new())).await?;
                // Une condition ne compte que si la requête réussirait sans elle (RFC 9110
                // §13.2.1).
                if target.is_none() && !matches!(write, Write::Put(..) | Write::Create(..)) {
                    return Ok(DavReply::status(404));
                }
                match self.check(path, target.as_ref(), headers, false).await? {
                    Check::Proceed(states) => expected = states,
                    Check::NotModified | Check::Failed => return Ok(DavReply::status(412)),
                }
            }
            match self.attempt(path, &write, &expected).await? {
                Err(WriteRefusal::Changed) => {}
                Ok(stored) => return done(&write, headers, path, stored),
                Err(refusal) => return self.refused(path, headers, &write, refusal).await,
            }
        }
        // Elle change sans arrêt : au client de relire.
        Ok(DavReply::status(412))
    }

    async fn attempt(
        &self,
        path: &ResourcePath,
        write: &Write<'_>,
        expected: &[ExpectedState],
    ) -> Result<Result<Stored, WriteRefusal>, DavFailure> {
        let store = &self.store;
        let created = |done: Result<(), WriteRefusal>, created| {
            done.map(|()| Stored {
                created,
                etag: None,
                schedule_tag: None,
            })
        };
        Ok(match write {
            Write::Put(content, kind) => store.put(path, content, *kind, expected).await?,
            Write::Relocate(relocation) => store.relocate(relocation, expected).await?,
            Write::Delete(reply) => {
                created(store.delete(path, expected, *reply).await?, false)
            }
            Write::Create(collection, _) => {
                created(store.create_collection(collection, expected).await?, true)
            }
            Write::Update(changes) => {
                let done = store.update_properties(path, changes, expected).await?;
                created(done, false)
            }
        })
    }

    async fn refused(
        &self,
        path: &ResourcePath,
        headers: &DavHeaders,
        write: &Write<'_>,
        refusal: WriteRefusal,
    ) -> Result<DavReply, DavFailure> {
        Ok(match (refusal, write) {
            (WriteRefusal::Changed, _) => DavReply::status(412),
            (WriteRefusal::NotFound, _) => DavReply::status(404),
            (WriteRefusal::NoParent, _) => DavReply::status(409),
            (WriteRefusal::Full, _) => DavReply::status(507),
            (WriteRefusal::Exists, Write::Relocate(_)) => DavReply::status(412),
            (WriteRefusal::Exists, Write::Create(_, response))
                if *response == calendar_response() =>
            {
                DavReply::forbidden(&DavCondition::ResourceMustBeNull)?
            }
            (WriteRefusal::Exists | WriteRefusal::NotAllowed, _) => {
                let nothing = PropertyQuery::Named(Vec::new());
                match self.read(path, &nothing).await? {
                    Some(resource) => DavReply::not_allowed(&resource),
                    None => DavReply::status(404),
                }
            }
            (WriteRefusal::Denied(missing), _) => {
                let missing = missing.into_iter();
                let missing = missing.map(|(path, privilege)| (path, privilege.name()));
                DavReply::forbidden(&DavCondition::NeedPrivileges(missing.collect()))?
            }
            // L'objet existe sous une autre adresse : le logiciel peut y écrire (RFC 4791 §1.3), et
            // Thunderbird lit `409` comme un `UID` déjà pris.
            (
                WriteRefusal::Condition(
                    condition @ (DavCondition::NoUidConflict(_)
                    | DavCondition::Card(CardCondition::NoUidConflict(_))),
                ),
                _,
            ) => DavReply::refused(409, &condition)?,
            (WriteRefusal::Condition(condition), _) => DavReply::forbidden(&condition)?,
            (WriteRefusal::Properties(refused), Write::Create(collection, response)) => {
                refused_creation(response, collection, refused)?
            }
            (WriteRefusal::Properties(refused), Write::Update(changes)) => {
                updated(path, headers, changes, refused)?
            }
            // Un magasin ne refuse pas de propriété qu'on ne lui a pas donnée.
            (WriteRefusal::Properties(_), _) => return Err(DavFailure::Store),
        })
    }
}

/// Réponse à une écriture faite.
fn done(
    write: &Write<'_>,
    headers: &DavHeaders,
    path: &ResourcePath,
    stored: Stored,
) -> Result<DavReply, DavFailure> {
    if let Write::Update(changes) = write {
        return updated(path, headers, changes, Vec::new());
    }
    // `204` et non `200` : Evolution refuse le second.
    let mut reply = DavReply::status(if stored.created { 201 } else { 204 });
    for (name, tag) in [("etag", stored.etag), ("schedule-tag", stored.schedule_tag)] {
        if let Some(tag) = tag {
            reply = reply.with(name, tag);
        }
    }
    Ok(reply)
}

/// Réponse à un `PROPPATCH` : tout, ou rien (RFC 4918 §9.2.1).
fn updated(
    path: &ResourcePath,
    headers: &DavHeaders,
    changes: &[PropertyChange],
    refused: Vec<PropertyRefusal>,
) -> Result<DavReply, DavFailure> {
    let minimal = headers.prefer.returns == Some(ReturnPreference::Minimal);
    let reply = if minimal && refused.is_empty() {
        DavReply::status(204)
    } else {
        let mut out = Multistatus::new(&[XmlNamespace::Dav], false)?;
        let mut response = out.response(&path.to_string())?;
        outcomes(
            response.properties(),
            changes.iter().map(change_name),
            refused,
        )?;
        response.finish()?;
        DavReply::document(207, out.finish(None)?)
    }
    .with("vary", "Brief, Prefer");
    Ok(if minimal {
        reply.with("preference-applied", "return=minimal")
    } else {
        reply
    })
}

/// `mkcalendar-response` (RFC 4791 §9.3).
fn calendar_response() -> XmlName {
    XmlName::new(XmlNamespace::CalDav, "mkcalendar-response")
}

fn protected_names(collection: &NewCollection) -> Vec<PropertyRefusal> {
    let names = collection.properties.iter().map(|one| &one.start.name);
    names
        .filter(|name| is_protected(name))
        .map(protected)
        .collect()
}

/// `403` et `response`, qui dit pourquoi (RFC 5689 §3.5).
fn refused_creation(
    response: &XmlName,
    collection: &NewCollection,
    refused: Vec<PropertyRefusal>,
) -> Result<DavReply, DavFailure> {
    let kind = dav("resourcetype");
    let names = collection.properties.iter().map(|one| &one.start.name);
    let document = property_statuses(response, |statuses| {
        outcomes(statuses, names.chain([&kind]), refused)
    })?;
    Ok(DavReply::document(403, document))
}

/// Écrit le sort de chaque propriété : toutes faites, ou les refusées et `424` pour les autres.
fn outcomes<'n>(
    statuses: &mut PropertyStatuses<'_>,
    names: impl Iterator<Item = &'n XmlName>,
    refused: Vec<PropertyRefusal>,
) -> fmt::Result {
    let mut seen: Vec<&XmlName> = Vec::new();
    for name in names {
        if seen.contains(&name) {
            continue;
        }
        seen.push(name);
        match refused.iter().find(|refusal| refusal.name == *name) {
            Some(refusal) => {
                statuses.refused(name.clone(), refusal.status, refusal.condition.clone());
            }
            None if refused.is_empty() => statuses.found(name, |_| Ok(()))?,
            None => statuses.refused(name.clone(), DavStatus::FailedDependency, None),
        }
    }
    Ok(())
}

fn protected(name: &XmlName) -> PropertyRefusal {
    PropertyRefusal {
        name: name.clone(),
        status: DavStatus::Forbidden,
        condition: Some(DavCondition::ProtectedProperty),
    }
}

fn change_name(change: &PropertyChange) -> &XmlName {
    match change {
        PropertyChange::Set(value) => &value.start.name,
        PropertyChange::Remove(name) => name,
    }
}

/// Types nommés par un `resourcetype`.
fn wrong_type() -> PropertyRefusal {
    PropertyRefusal {
        name: dav("resourcetype"),
        status: DavStatus::Forbidden,
        condition: Some(DavCondition::ValidResourceType),
    }
}

fn types(value: &XmlValue) -> Vec<XmlName> {
    let children = value.children.iter().filter_map(|child| match child {
        XmlNode::Element(child) => Some(child.start.name.clone()),
        XmlNode::Text(_) => None,
    });
    children.collect()
}
