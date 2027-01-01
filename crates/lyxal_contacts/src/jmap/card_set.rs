// SPDX-License-Identifier: AGPL-3.0-only

//! `ContactCard/set` et `/copy` (RFC 9610 §3.5 et §3.6). Chaque fiche a sa transaction ; modifiée par
//! un autre entre la lecture et l'écriture, elle est relue et la modification refaite dessus.

use super::{
    cards::card_record,
    compose::{self, Composed, Composing, Source},
    key, method_error,
    set::{forbidden, not_found, CardWriter, Failure},
    AccountView,
};
use crate::{
    import::new_card,
    models::{
        AccountBook, AccountSeen, BookPlace, Card, CardDeleteParams, CardPutParams,
        ContactsRecordId, ExpectedEntry,
    },
    text::CardText,
};
use futures::StreamExt;
use lyxal_dav::{
    jscontact::{PhotoId, MAX_PHOTO_BYTES},
    text::reading_weight,
};
use lyxal_jmap::{
    error::{MethodError, MethodErrorKind, SetError},
    fields::Fields,
    method::{CopyArguments, CopyResponse, SetArguments, SetResponse},
    patch::PatchObject,
    service::{Call, Meter},
    types::{Id, IdRef},
};
use serde_json::{Map, Value};
use std::collections::{BTreeMap, BTreeSet};
use uuid::Uuid;

/// Place d'une fiche d'un Mio pendant sa lecture : scellée, puis ouverte.
const CARD_BYTES: u64 = 4 * 1024 * 1024;
/// Lectures d'une fiche avant d'abandonner, quand d'autres la modifient sans cesse.
const ATTEMPTS: usize = 3;

/// Propriété qui dit le carnet d'une fiche.
pub(super) const BOOK_IDS: &str = "addressBookIds";

/// Où ranger une fiche.
enum Target {
    /// Fiche neuve de ce carnet.
    New(ContactsRecordId),
    /// Fiche déjà là, telle que lue, et peut-être le carnet où la mettre.
    Kept {
        read: ExpectedEntry,
        name: String,
        to: Option<ContactsRecordId>,
    },
}

/// Fiche lue, et le carnet où elle est.
struct Found<'v> {
    book: &'v AccountBook,
    card: Card,
    text: Vec<u8>,
}

impl Found<'_> {
    /// Ce qui doit encore valoir quand elle est écrite.
    fn read(&self) -> ExpectedEntry {
        ExpectedEntry {
            book: self.book.id.clone().into(),
            name: Some(self.card.name.clone()),
            seq: Some(self.card.seq),
            epoch: Some(self.book.epoch.clone()),
            ..ExpectedEntry::default()
        }
    }
}

impl AccountView {
    /// Carnet de ce compte où la personne écrit.
    fn writable(&self, id: &Id) -> Result<&ContactsRecordId, SetError> {
        let unknown = || SetError::invalid_properties([BOOK_IDS]);
        let book = self.book(id).ok_or_else(unknown)?;
        book.level
            .writes()
            .then_some(&book.id)
            .ok_or_else(forbidden)
    }

    /// Le seul carnet que dit `addressBookIds`, création du même appel comprise.
    fn one_book(&self, ids: &Value, call: &Call<'_>) -> Result<&ContactsRecordId, SetError> {
        let invalid = || SetError::invalid_properties([BOOK_IDS]);
        let mut ids = ids.as_object().ok_or_else(invalid)?.iter();
        let (Some((id, Value::Bool(true))), None) = (ids.next(), ids.next()) else {
            return Err(invalid().describe("A contact belongs to exactly one address book here."));
        };
        let id = IdRef::new(id).and_then(|id| call.created.resolve(&id));
        self.writable(&id.ok_or_else(invalid)?)
    }

    /// Aucun carnet du compte ne s'écrit : aucune fiche non plus.
    fn check_writable(&self) -> Result<(), MethodError> {
        let refused = || MethodErrorKind::AccountReadOnly.into();
        self.is_writable.then_some(()).ok_or_else(refused)
    }

    /// Fiche du compte ; sa place est prise dans `meter`, pour son texte et sa modification.
    async fn card(&self, id: &Id, text: bool, meter: &mut Meter) -> Result<Found<'_>, Failure> {
        let reading = if text { CARD_BYTES } else { 0 };
        meter.take(reading)?;
        let found = self.find(std::slice::from_ref(id), text).await?;
        let mut found = found.into_iter().next().ok_or_else(not_found)?;
        let book = found.book.as_ref().and_then(|book| self.held(book));
        let (book, card) = book.zip(found.card.take()).ok_or_else(not_found)?;
        let text = match text {
            true => self.text(id, found).await?,
            false => Vec::new(),
        };
        meter.give_back(reading);
        meter.take(text.len() as u64)?;
        Ok(Found { book, card, text })
    }

    pub(super) async fn card_set(
        &self,
        mut fields: Fields,
        call: &mut Call<'_>,
    ) -> Result<Value, MethodError> {
        let set = SetArguments::read(&mut fields, &self.contacts.limits)?;
        let set = fields.arguments(Some(set))?;
        self.check_writable()?;
        let mut writer = CardWriter::open(self, set.if_in_state.as_deref())?;
        let mut response = SetResponse::default();
        for (creation, fields) in set.create {
            match self.card_create(fields, &mut writer, call).await {
                Ok((id, answer)) => {
                    call.created.insert(creation.clone(), id);
                    response.created.insert(creation, answer);
                }
                Err(failure) => {
                    response.not_created.insert(creation, failure.object()?);
                }
            }
        }
        for reference in set.will_destroy {
            let refused = SetError::new(SetError::WILL_DESTROY);
            response.not_updated.insert(reference.to_string(), refused);
        }
        for (reference, patch) in set.update {
            let done = match (patch, call.created.resolve(&reference)) {
                (Err(error), _) => Err(error.into()),
                (_, None) => Err(not_found().into()),
                (Ok(patch), Some(id)) => {
                    let updated = self.card_update(&id, &patch, &mut writer, call).await;
                    updated.map(|answer| (id, answer))
                }
            };
            match done {
                Ok((id, answer)) => {
                    response.updated.insert(id, answer);
                }
                Err(failure) => {
                    let name = reference.to_string();
                    response.not_updated.insert(name, failure.object()?);
                }
            }
        }
        let destroy = set.destroy.into_iter();
        self.destroy_cards(destroy, &mut writer, &mut response, call)
            .await?;
        self.card_set_response(&writer, response)
    }

    fn card_set_response(
        &self,
        writer: &CardWriter,
        mut response: SetResponse,
    ) -> Result<Value, MethodError> {
        let (old_state, new_state) = writer.states();
        response.account_id = Some(self.id.clone());
        response.old_state = Some(old_state);
        response.new_state = Some(new_state);
        response.into_value()
    }

    async fn destroy_cards(
        &self,
        references: impl Iterator<Item = IdRef>,
        writer: &mut CardWriter,
        response: &mut SetResponse,
        call: &mut Call<'_>,
    ) -> Result<(), MethodError> {
        for reference in references {
            let done = match call.created.resolve(&reference) {
                Some(id) => self.card_destroy(&id, writer, call).await.map(|()| id),
                None => Err(not_found().into()),
            };
            match done {
                Ok(id) => response.destroyed.push(id),
                Err(failure) => {
                    let name = reference.to_string();
                    response.not_destroyed.insert(name, failure.object()?);
                }
            }
        }
        Ok(())
    }

    async fn card_create(
        &self,
        fields: Fields,
        writer: &mut CardWriter,
        call: &mut Call<'_>,
    ) -> Result<(Id, Value), Failure> {
        if writer.until.is_late() {
            return Err(SetError::try_later().into());
        }
        let start = call.meter.used();
        let made = self.card_create_now(fields, writer, call).await;
        if made.is_err() {
            call.meter.release_to(start);
        }
        made
    }

    async fn card_create_now(
        &self,
        mut fields: Fields,
        writer: &mut CardWriter,
        call: &mut Call<'_>,
    ) -> Result<(Id, Value), Failure> {
        let mut wanted = fields.take_rest();
        let ids = wanted.remove(BOOK_IDS).unwrap_or(Value::Null);
        let book = self.one_book(&ids, call)?.clone();
        // Posée par le serveur
        if wanted.contains_key("id") {
            return Err(SetError::invalid_properties(["id"]).into());
        }
        let record = new_card();
        let card = Composing {
            id: key(&record)?,
            source: None,
            changes: wanted,
            photos: Vec::new(),
            dated: true,
        };
        let Composed { text, answer } = self.compose(card, call).await?;
        self.put(&record, text, Target::New(book), writer, call)
            .await?;
        answer_with_id(&record, answer)
    }

    /// Rend les propriétés que le serveur a changées de lui-même, ou `null`.
    async fn card_update(
        &self,
        id: &Id,
        patch: &PatchObject,
        writer: &mut CardWriter,
        call: &mut Call<'_>,
    ) -> Result<Value, Failure> {
        for _ in 0..ATTEMPTS {
            if writer.until.is_late() {
                break;
            }
            let start = call.meter.used();
            let done = self.card_update_once(id, patch, writer, call).await;
            if done.is_err() {
                call.meter.release_to(start);
            }
            match done {
                Err(Failure::Changed) => {}
                done => return done,
            }
        }
        Err(SetError::try_later().into())
    }

    async fn card_update_once(
        &self,
        id: &Id,
        patch: &PatchObject,
        writer: &mut CardWriter,
        call: &mut Call<'_>,
    ) -> Result<Value, Failure> {
        let found = self.card(id, true, call.meter).await?;
        if !found.book.level.writes() {
            return Err(forbidden().into());
        }
        let (read, name) = (found.read(), found.card.name);
        let source = Source {
            id: id.clone(),
            text: found.text,
        };
        let (book, patch) = (key(&found.book.id)?, patch.clone());
        let held = source.text.len() as u64;
        let start = call.meter.used() - held;
        call.meter
            .take(reading_weight(&source.text))
            .map_err(too_heavy)?;
        let work = move || {
            let changes = compose::patch(&source, &patch, &book)?;
            Ok::<_, SetError>((source, changes))
        };
        let (source, mut changes) = call.meter.blocking(start, work).await??;
        call.meter.take(held)?;
        let to = match changes.remove(BOOK_IDS) {
            Some(ids) => Some(self.one_book(&ids, call)?.clone()),
            None => None,
        };
        if changes.is_empty() && to.is_none() {
            call.meter.release_to(start);
            return Ok(Value::Null);
        }
        let card = Composing {
            id: id.clone(),
            source: Some(source),
            dated: !changes.is_empty(),
            changes,
            photos: Vec::new(),
        };
        let Composed { text, answer } = self.compose(card, call).await?;
        call.meter.give_back(held);
        let target = Target::Kept { read, name, to };
        self.put(&card_record(id), text, target, writer, call)
            .await?;
        Ok(if answer.is_empty() {
            Value::Null
        } else {
            Value::Object(answer)
        })
    }

    async fn card_destroy(
        &self,
        id: &Id,
        writer: &mut CardWriter,
        call: &mut Call<'_>,
    ) -> Result<(), Failure> {
        for _ in 0..ATTEMPTS {
            if writer.until.is_late() {
                break;
            }
            let found = self.card(id, false, call.meter).await?;
            if !found.book.level.writes() {
                return Err(forbidden().into());
            }
            let params = CardDeleteParams {
                expected: vec![found.read()],
                book: found.book.id.clone().into(),
                name: found.card.name,
                account: Some(self.cards_seen(writer)),
            };
            let removed = self.write(call, self.opened.user.card_delete(params)).await;
            match removed {
                Ok(removed) => {
                    writer.note(&removed.books);
                    return Ok(());
                }
                Err(Failure::Changed) => {}
                Err(failure) => return Err(failure),
            }
        }
        Err(SetError::try_later().into())
    }

    fn cards_seen(&self, writer: &CardWriter) -> AccountSeen {
        AccountSeen {
            cards: writer.expected(),
            ..self.seen()
        }
    }

    /// Prépare le texte d'une fiche, images nommées comprises. La place du texte et de la réponse reste
    /// prise dans `meter`.
    async fn compose(&self, mut card: Composing, call: &mut Call<'_>) -> Result<Composed, Failure> {
        let start = call.meter.used();
        let own = card.source.as_ref().map(|source| source.id.as_str());
        let mut left = MAX_PHOTO_BYTES as u64;
        for blob in compose::blobs(&card.changes) {
            if PhotoId::parse(blob.as_str()).is_some_and(|photo| Some(photo.card()) == own) {
                continue;
            }
            // Inconnue, l'image est refusée avec sa propriété
            let Some(mut found) = call.blob(&blob).await? else {
                continue;
            };
            let too_large = || SetError::new(SetError::TOO_LARGE);
            left = left.checked_sub(found.size).ok_or_else(too_large)?;
            call.meter.take(found.size)?;
            let mut content = Vec::with_capacity(usize::try_from(found.size).unwrap_or_default());
            while let Some(chunk) = found.content.next().await {
                content.extend_from_slice(&chunk?);
            }
            card.photos.push((blob, content));
        }
        call.meter.take(card.weight()).map_err(too_heavy)?;
        let composed = call.meter.blocking(start, move || compose::compose(card));
        let composed = composed.await??;
        call.meter.take(text_bytes(&composed.text))?;
        for value in composed.answer.values() {
            call.meter.hold(value)?;
        }
        Ok(composed)
    }

    /// Chiffre et range une fiche préparée par [`Self::compose`].
    async fn put(
        &self,
        card: &ContactsRecordId,
        text: CardText,
        target: Target,
        writer: &mut CardWriter,
        call: &mut Call<'_>,
    ) -> Result<(), Failure> {
        let bytes = text_bytes(&text);
        let bodies = &self.contacts.bodies;
        let sealed = bodies.seal(&self.person.tenant, card, &text.text).await;
        let sealed = sealed.map_err(method_error)?;
        let account = Some(self.cards_seen(writer));
        let arrives = !matches!(target, Target::Kept { to: None, .. });
        let params = match target {
            Target::New(book) => {
                let name = format!("{}.vcf", Uuid::now_v7());
                CardPutParams::new(book, name, card, text, sealed)
            }
            Target::Kept { read, name, to } => CardPutParams {
                to_book: to.map(BookPlace::from),
                expected: vec![read.clone()],
                ..CardPutParams::new(read.book, name, card, text, sealed)
            },
        };
        let params = CardPutParams {
            unique_uid: Some(true),
            account,
            ..params
        };
        let written = self.write(call, self.opened.user.card_put(params)).await;
        let written = written.map_err(|failure| match failure {
            // Le carnet d'arrivée n'est plus là
            Failure::Object(error) if arrives && error.kind() == SetError::NOT_FOUND => {
                SetError::invalid_properties([BOOK_IDS]).into()
            }
            failure => failure,
        })?;
        call.meter.give_back(bytes);
        writer.note(&written.books);
        Ok(())
    }

    pub(super) async fn card_copy(
        &self,
        mut fields: Fields,
        call: &mut Call<'_>,
    ) -> Result<Value, MethodError> {
        let copy = CopyArguments::read(&mut fields, &self.id, &self.contacts.limits)?;
        let copy = fields.arguments(Some(copy))?;
        let from = self.opened.view(&copy.from_account_id).await?;
        let from = from.ok_or(MethodErrorKind::FromAccountNotFound)?;
        self.check_writable()?;
        CardWriter::open(&from, copy.if_from_in_state.as_deref())?;
        let mut writer = CardWriter::open(self, copy.if_in_state.as_deref())?;
        let from_exact = copy.if_from_in_state.is_some();
        let (mut created, mut not_created) = (BTreeMap::new(), BTreeMap::new());
        let mut originals = BTreeSet::new();
        for (creation, fields) in copy.create {
            let start = call.meter.used();
            let copied = self
                .copy_one((&from, from_exact), fields, &mut writer, call)
                .await;
            if copied.is_err() {
                call.meter.release_to(start);
            }
            match copied {
                Ok((id, answer, original)) => {
                    call.created.insert(creation.clone(), id);
                    created.insert(creation, answer);
                    originals.insert(original);
                }
                Err(failure) => {
                    not_created.insert(creation, failure.object()?);
                }
            }
        }
        let (old_state, new_state) = writer.states();
        let response = CopyResponse {
            from_account_id: Some(copy.from_account_id),
            account_id: self.id.clone(),
            old_state,
            new_state,
            created,
            not_created,
        };
        let response = response.into_value()?;
        if copy.on_success_destroy_original && !originals.is_empty() {
            let expected = copy.destroy_from_if_in_state.as_deref();
            let destroyed = from.destroy_originals(originals, expected, call).await;
            call.also = Some(("ContactCard/set", destroyed));
        }
        Ok(response)
    }

    async fn copy_one(
        &self,
        (from, from_exact): (&Self, bool),
        mut fields: Fields,
        writer: &mut CardWriter,
        call: &mut Call<'_>,
    ) -> Result<(Id, Value, Id), Failure> {
        if writer.until.is_late() {
            return Err(SetError::try_later().into());
        }
        let mut changes = fields.take_rest();
        let original = changes.remove("id");
        let original = original.as_ref().and_then(Value::as_str).and_then(Id::new);
        let original = original.ok_or_else(|| SetError::invalid_properties(["id"]))?;
        let ids = changes.remove(BOOK_IDS).unwrap_or(Value::Null);
        let book = self.one_book(&ids, call)?.clone();
        let found = from.card(&original, true, call.meter).await?;
        // Écrite depuis la lecture de l'état exigé
        if from_exact && found.card.seq > found.book.seq {
            return Err(Failure::Method(MethodErrorKind::StateMismatch.into()));
        }
        let text = found.text;
        let held = text.len() as u64;
        let record = new_card();
        let card = Composing {
            id: key(&record)?,
            source: Some(Source {
                id: original.clone(),
                text,
            }),
            changes,
            photos: Vec::new(),
            dated: false,
        };
        let Composed { text, answer } = self.compose(card, call).await?;
        call.meter.give_back(held);
        self.put(&record, text, Target::New(book), writer, call)
            .await?;
        let (id, answer) = answer_with_id(&record, answer)?;
        Ok((id, answer, original))
    }

    /// Détruit les originaux copiés : l'appel implicite qui suit la copie (RFC 8620 §5.4).
    async fn destroy_originals(
        &self,
        originals: BTreeSet<Id>,
        if_in_state: Option<&str>,
        call: &mut Call<'_>,
    ) -> Result<Value, MethodError> {
        let mut writer = CardWriter::open(self, if_in_state)?;
        let mut response = SetResponse::default();
        let originals = originals.into_iter().map(IdRef::Id);
        self.destroy_cards(originals, &mut writer, &mut response, call)
            .await?;
        self.card_set_response(&writer, response)
    }
}

/// Une fiche dont la conversion ne tient pas dans la mémoire d'une requête est trop grosse ; un nœud
/// chargé, lui, se libère.
fn too_heavy(error: MethodError) -> SetError {
    match error.kind {
        MethodErrorKind::RequestTooLarge => SetError::new(SetError::TOO_LARGE),
        _ => SetError::try_later(),
    }
}

/// Place d'une fiche prête : son texte, puis ses copies chiffrée et envoyée.
fn text_bytes(text: &CardText) -> u64 {
    4 * text.text.len() as u64
}

fn answer_with_id(
    record: &ContactsRecordId,
    mut answer: Map<String, Value>,
) -> Result<(Id, Value), Failure> {
    let id = key(record)?;
    answer.insert("id".into(), id.as_str().into());
    Ok((id, Value::Object(answer)))
}
