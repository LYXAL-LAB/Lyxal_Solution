// SPDX-License-Identifier: AGPL-3.0-only

//! Messages écrits, importés ou copiés (RFC 8621 §4.6 à §4.8) : octets réunis en mémoire comptée,
//! lus, rangés chiffrés, puis inscrits.
//!
//! La mémoire vient d'une réserve à part, de la classe des dépôts : un message peut être plus grand
//! que la réponse d'une requête. Elle est prise avant chaque lecture et chaque calcul.

use std::collections::{BTreeMap, HashMap, HashSet};

use bytes::Bytes;
use lyxal_mail_proto::imap::Flag;
use lyxal_mail_proto::jmap::core::error::{MethodError, MethodErrorKind, SetError};
use lyxal_mail_proto::jmap::core::fields::Fields;
use lyxal_mail_proto::jmap::core::method::{CopyArguments, CopyResponse, SetResponse};
use lyxal_mail_proto::jmap::core::types::{Id, IdRef};
use lyxal_mail_proto::jmap::mail::blob::{BlobRef, BlobSource, PartPath};
use lyxal_mail_proto::jmap::mail::build::BuildOptions;
use lyxal_mail_proto::jmap::mail::draft::EmailCreate;
use lyxal_mail_proto::jmap::mail::email::{EmailCopy, EmailCreated, EmailImport, ImportArguments};
use lyxal_mail_proto::jmap::mail::header;
use lyxal_mail_proto::mime::{parse_deposit, MimeError, MimeLimits, ParsedMessage};
use lyxal_surreal::ToSql;
use rand_core::{OsRng, RngCore};
use serde_json::Value;
use time::OffsetDateTime;

use super::blob::Stored;
use super::objects::count;
use super::query::mailbox_record;
use super::service::{Call, Meter};
use super::set::{self, try_later, Failure, Writer, Written};
use super::{id, json_of, method_error, unreadable, MailScope};
use crate::mime::{datetime, message_params, DeliveryFlags};
use crate::models::{EmailCreateParams, EmailPart, EmailRow, MailDatetime};
use crate::net::MemoryClass;

/// Message qui ne se lit pas (RFC 8621 §4.8).
const INVALID_EMAIL: &str = "invalidEmail";
/// Mémoire d'un message en préparation, en tailles de message au plus : ses pièces, puis le
/// message écrit, dont le tampon double en grandissant.
const COMPOSE_FACTOR: u64 = 4;

/// Message prêt à ranger.
struct Message {
    raw: Bytes,
    parsed: ParsedMessage,
}

/// Où et comment inscrire un message.
struct Filing {
    mailbox: Id,
    flags: DeliveryFlags,
    received_at: MailDatetime,
}

/// Date de réception ; maintenant si le client n'en donne pas.
fn received(date: Option<OffsetDateTime>) -> MailDatetime {
    date.and_then(|date| datetime(date.unix_timestamp(), date.nanosecond()))
        .unwrap_or_else(MailDatetime::now)
}

fn flags(flags: &[Flag]) -> DeliveryFlags {
    let mut set = DeliveryFlags::default();
    for flag in flags {
        match flag {
            Flag::Seen => set.seen = true,
            Flag::Answered => set.answered = true,
            Flag::Flagged => set.flagged = true,
            Flag::Draft => set.draft = true,
            Flag::Keyword(keyword) => set.keywords.push(keyword.as_str().to_owned()),
            // Absents de JMAP
            Flag::Deleted | Flag::Recent => {}
        }
    }
    set
}

/// Drapeaux d'un message rangé.
fn row_flags(row: &EmailRow) -> DeliveryFlags {
    DeliveryFlags {
        seen: row.seen,
        answered: row.answered,
        flagged: row.flagged,
        deleted: false,
        draft: row.draft,
        keywords: row.keywords.clone(),
    }
}

/// Dossier d'arrivée, connu dans ce compte : rien n'est rangé pour un dossier qui n'existe pas.
fn target(mailboxes: &HashSet<Id>, reference: &IdRef, call: &Call<'_>) -> Result<Id, SetError> {
    call.created
        .resolve(reference)
        .filter(|id| mailboxes.contains(id))
        .ok_or_else(|| SetError::invalid_properties(["mailboxIds"]))
}

/// Début des séparateurs d'un message : 128 bits du système.
fn boundary() -> Result<String, MethodError> {
    let mut bytes = [0_u8; 16];
    OsRng.try_fill_bytes(&mut bytes).map_err(|_| {
        tracing::error!("JMAP : générateur aléatoire du système indisponible");
        MethodErrorKind::ServerUnavailable
    })?;
    Ok(format!("{:032x}", u128::from_be_bytes(bytes)))
}

impl MailScope {
    /// Réserve d'un message en préparation.
    pub(super) fn compose_meter(&self) -> Meter {
        let limit = COMPOSE_FACTOR * self.grant.max_message_bytes();
        let budget = &self.mail.memory;
        Meter::new(budget.reservation(MemoryClass::Inbound, limit))
    }

    fn too_large(&self) -> SetError {
        SetError::new(SetError::TOO_LARGE).with("maxSize", self.grant.max_message_bytes())
    }

    /// Échec avant toute écriture : seul ce message est refusé, sauf faute du serveur.
    pub(super) fn not_ready(&self, error: MethodError) -> Failure {
        match error.kind {
            MethodErrorKind::RequestTooLarge => self.too_large().into(),
            MethodErrorKind::ServerUnavailable => try_later().into(),
            _ => error.into(),
        }
    }

    /// Dossiers du compte.
    pub(super) async fn mailbox_ids(&self) -> Result<HashSet<Id>, MethodError> {
        let read = self.mail.store.jmap_mailboxes(self.grant.scope()).await;
        let read = read.map_err(method_error)?.mailboxes;
        let ids = read.iter().map(|row| super::key(&row.id));
        ids.collect::<Option<_>>()
            .ok_or_else(|| unreadable("clé d'un dossier"))
    }

    /// Écrit et range un message d'`Email/set`.
    pub(super) async fn email_create(
        &self,
        fields: Fields,
        mailboxes: &HashSet<Id>,
        writer: &mut Writer<'_>,
        call: &mut Call<'_>,
    ) -> Result<EmailCreated, Failure> {
        let EmailCreate {
            mailbox,
            keywords,
            received_at,
            draft,
        } = EmailCreate::read(fields)?;
        let filing = Filing {
            mailbox: target(mailboxes, &mailbox, call)?,
            flags: flags(&keywords),
            received_at: received(received_at.map(|date| date.get())),
        };
        let mut meter = self.compose_meter();
        let asked: Vec<(Id, BlobRef)> = draft
            .blob_ids()
            .into_iter()
            .filter_map(|id| Some((id.clone(), BlobRef::parse(id)?)))
            .collect();
        let stored = self
            .stored(asked.iter().map(|(_, blob)| blob))
            .await
            .map_err(|error| self.not_ready(error))?;
        let mut blobs: HashMap<Id, Vec<u8>> = HashMap::with_capacity(asked.len());
        for (id, blob) in asked {
            let Some(file) = stored.get(&blob.source) else {
                continue;
            };
            let read = self.mail.blob_bytes(file, &blob.part, &mut meter).await;
            if let Some(bytes) = read.map_err(|error| self.not_ready(error))? {
                blobs.insert(id, bytes);
            }
        }
        let size = |id: &Id| blobs.get(id).map_or(0, |bytes| bytes.len() as u64);
        meter
            .take(draft.build_memory(size))
            .map_err(|error| self.not_ready(error))?;
        let boundary = boundary().map_err(|error| self.not_ready(error))?;
        let domain = self.grant.name().and_then(|name| name.rsplit('@').next());
        let message_id = format!("{}@{}", uuid::Uuid::now_v7(), domain.unwrap_or("localhost"));
        let max_bytes = usize::try_from(self.grant.max_message_bytes()).unwrap_or(usize::MAX);
        let work = move || {
            let options = BuildOptions {
                message_id: &message_id,
                date: OffsetDateTime::now_utc(),
                boundary: &boundary,
                max_bytes,
            };
            let raw = draft.build(&options, |id| blobs.get(id).map(Vec::as_slice))?;
            let parsed = parse_deposit(&raw, &MimeLimits::default()).map_err(|_| {
                SetError::invalid_properties(["bodyStructure"])
                    .describe("The message has too many parts or header fields.")
            })?;
            Ok::<_, SetError>((raw, parsed))
        };
        let (raw, parsed) = meter.blocking(0, work).await??;
        let message = self.held(raw, parsed, &mut meter)?;
        self.inscribe(message, filing, writer, call).await
    }

    /// Message écrit, dont la place reste comptée.
    fn held(
        &self,
        raw: Vec<u8>,
        parsed: ParsedMessage,
        meter: &mut Meter,
    ) -> Result<Message, Failure> {
        // Sa structure ne pèse jamais plus que lui
        let bytes = 2 * raw.capacity() as u64;
        meter.take(bytes).map_err(|error| self.not_ready(error))?;
        Ok(Message {
            raw: raw.into(),
            parsed,
        })
    }

    /// Lit un contenu rangé comme un message. `None` s'il n'existe pas.
    async fn read_message(
        &self,
        stored: &Stored,
        path: &PartPath,
        meter: &mut Meter,
    ) -> Result<Option<Message>, Failure> {
        let mail = &self.mail;
        let read = mail.blob_bytes(stored, path, meter).await;
        let Some(raw) = read.map_err(|error| self.not_ready(error))? else {
            return Ok(None);
        };
        if raw.len() as u64 > self.grant.max_message_bytes() {
            return Err(self.too_large().into());
        }
        meter
            .take(raw.len() as u64)
            .map_err(|error| self.not_ready(error))?;
        let work = move || parse_deposit(&raw, &MimeLimits::default()).map(|parsed| (raw, parsed));
        let (raw, parsed) = meter
            .blocking(0, work)
            .await?
            .map_err(|error| match error {
                MimeError::TooLarge { .. } => self.too_large(),
                _ => SetError::new(INVALID_EMAIL),
            })?;
        self.held(raw, parsed, meter).map(Some)
    }

    /// Range un message, puis l'inscrit : la seule écriture que le client peut voir.
    async fn inscribe(
        &self,
        message: Message,
        filing: Filing,
        writer: &mut Writer<'_>,
        call: &mut Call<'_>,
    ) -> Result<EmailCreated, Failure> {
        let store = &self.mail.store;
        let account = self.grant.account().to_sql();
        let content = self
            .mail
            .ingest
            .store_content(store, &account, message.raw.clone())
            .await
            .map_err(set::refusal)?;
        let params = EmailCreateParams {
            account,
            if_state: writer.if_state(),
            message: message_params(
                &message.parsed,
                content.content.to_sql(),
                mailbox_record(filing.mailbox.as_str()),
                filing.received_at,
                filing.flags,
            ),
        };
        let row = set::write(call, || store.email_create(params.clone())).await?;
        writer.note(row.old_state, row.new_state);
        let index = self
            .mail
            .ingest
            .index(&content, self.grant.account(), message.raw);
        index.await;
        let id = id(row.email_id)?;
        let blob = BlobRef::whole(BlobSource::Email(id.clone()));
        Ok(EmailCreated {
            id,
            blob_id: blob.id().ok_or_else(|| unreadable("identifiant"))?,
            thread_id: super::id(row.thread)?,
            size: count(row.size),
        })
    }

    pub(super) async fn email_import(
        &self,
        mut fields: Fields,
        call: &mut Call<'_>,
    ) -> Result<Value, MethodError> {
        let import = ImportArguments::read(&mut fields, &self.mail.limits)?;
        let import = fields.arguments(Some(import))?;
        let expected = import.if_in_state.as_deref();
        let mut writer = Writer::open(self, Written::Email, expected).await?;
        let mailboxes = self.mailbox_ids().await?;
        let mut done = Creations::default();
        for (creation, email) in import.emails {
            let made = match email {
                _ if writer.is_late() => Err(try_later().into()),
                Err(error) => Err(error.into()),
                Ok(email) => {
                    let one = self.import_one(email, &mailboxes, &mut writer, call);
                    one.await
                }
            };
            done.add(creation, made, call)?;
        }
        done.response(None, self, &writer).await
    }

    async fn import_one(
        &self,
        email: EmailImport,
        mailboxes: &HashSet<Id>,
        writer: &mut Writer<'_>,
        call: &mut Call<'_>,
    ) -> Result<EmailCreated, Failure> {
        let mailbox = target(mailboxes, &email.mailbox, call)?;
        let unknown = || SetError::invalid_properties(["blobId"]);
        let blob = BlobRef::parse(&email.blob_id).ok_or_else(unknown)?;
        let stored = self.stored(std::iter::once(&blob)).await;
        let stored = stored.map_err(|error| self.not_ready(error))?;
        let file = stored.get(&blob.source).ok_or_else(unknown)?;
        let mut meter = self.compose_meter();
        let message = self.read_message(file, &blob.part, &mut meter).await?;
        let message = message.ok_or_else(unknown)?;
        let date = email.received_at.map(|date| date.get());
        let filing = Filing {
            mailbox,
            flags: flags(&email.keywords),
            received_at: received(date.or_else(|| header::received_at(&message.raw))),
        };
        self.inscribe(message, filing, writer, call).await
    }

    pub(super) async fn email_copy(
        &self,
        mut fields: Fields,
        call: &mut Call<'_>,
    ) -> Result<Value, MethodError> {
        let copy = CopyArguments::read(&mut fields, &self.id, &self.mail.limits)?;
        let copy = fields.arguments(Some(copy))?;
        let from = self.other_account(&copy.from_account_id).await?;
        Writer::open(&from, Written::Email, copy.if_from_in_state.as_deref()).await?;
        let expected = copy.if_in_state.as_deref();
        let mut writer = Writer::open(self, Written::Email, expected).await?;
        let mailboxes = self.mailbox_ids().await?;
        let mut done = Creations::default();
        let mut originals = Vec::new();
        for (creation, fields) in copy.create {
            let made = match EmailCopy::read(fields) {
                _ if writer.is_late() => Err(try_later().into()),
                Err(error) => Err(error.into()),
                Ok(email) => {
                    let original = email.id.clone();
                    let one = self.copy_one(&from, email, &mailboxes, &mut writer, call);
                    let made = one.await;
                    if made.is_ok() && !originals.contains(&original) {
                        originals.push(original);
                    }
                    made
                }
            };
            done.add(creation, made, call)?;
        }
        let response = done
            .response(Some(copy.from_account_id), self, &writer)
            .await?;
        if copy.on_success_destroy_original && !originals.is_empty() {
            let expected = copy.destroy_from_if_in_state.as_deref();
            let destroyed = from.destroy_originals(originals, expected, call).await;
            call.also = Some(("Email/set", destroyed));
        }
        Ok(response)
    }

    /// `Email/set` implicite sur le compte d'origine : son échec est le sien, pas celui de la
    /// copie.
    async fn destroy_originals(
        &self,
        originals: Vec<Id>,
        if_in_state: Option<&str>,
        call: &mut Call<'_>,
    ) -> Result<Value, MethodError> {
        let copied = std::mem::replace(&mut call.wrote, false);
        let work = async {
            let mut writer = Writer::open(self, Written::Email, if_in_state).await?;
            let mut response = SetResponse::default();
            let originals = originals.into_iter().map(IdRef::Id).collect();
            self.destroy_emails(originals, &mut response, &mut writer, call)
                .await?;
            writer.finish(&mut response).await?;
            json_of(&response)
        };
        let result = work.await;
        let result = result.map_err(|error| call.failure(error));
        call.wrote |= copied;
        result
    }

    async fn copy_one(
        &self,
        from: &MailScope,
        email: EmailCopy,
        mailboxes: &HashSet<Id>,
        writer: &mut Writer<'_>,
        call: &mut Call<'_>,
    ) -> Result<EmailCreated, Failure> {
        let mailbox = target(mailboxes, &email.mailbox, call)?;
        let parts = [EmailPart::Structure, EmailPart::Content];
        let read = from.email_rows(Some(vec![email.id.into_string()]), &parts);
        let read = read.await.map_err(|error| self.not_ready(error))?;
        let unknown = || SetError::new(SetError::NOT_FOUND);
        let row = read.emails.into_iter().next().ok_or_else(unknown)?;
        let filing = Filing {
            mailbox,
            flags: match &email.keywords {
                Some(keywords) => flags(keywords),
                None => row_flags(&row),
            },
            received_at: match email.received_at {
                Some(date) => received(Some(date.get())),
                None => row.received_at,
            },
        };
        let file = Stored::email(row)?;
        let mut meter = self.compose_meter();
        let whole = PartPath::default();
        let message = self.read_message(&file, &whole, &mut meter).await?;
        self.inscribe(message.ok_or_else(unknown)?, filing, writer, call)
            .await
    }
}

/// Créations d'un import ou d'une copie.
#[derive(Default)]
struct Creations {
    created: BTreeMap<Id, Value>,
    not_created: BTreeMap<Id, SetError>,
}

impl Creations {
    fn add(
        &mut self,
        creation: Id,
        made: Result<EmailCreated, Failure>,
        call: &mut Call<'_>,
    ) -> Result<(), MethodError> {
        match made {
            Ok(email) => {
                call.created.insert(creation.clone(), email.id.clone());
                self.created.insert(creation, json_of(&email)?);
            }
            Err(failure) => {
                self.not_created.insert(creation, failure.object()?);
            }
        }
        Ok(())
    }

    async fn response(
        self,
        from_account_id: Option<Id>,
        scope: &MailScope,
        writer: &Writer<'_>,
    ) -> Result<Value, MethodError> {
        let (old_state, new_state) = writer.states().await?;
        json_of(&CopyResponse {
            from_account_id,
            account_id: scope.id.clone(),
            old_state,
            new_state,
            created: self.created,
            not_created: self.not_created,
        })
    }
}
