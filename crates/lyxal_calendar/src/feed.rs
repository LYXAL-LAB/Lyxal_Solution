// SPDX-License-Identifier: AGPL-3.0-only

//! Adresses `.ics` secrètes d'un agenda : jeton, ouverture, texte rendu.
//!
//! Le jeton n'est gardé nulle part : la base n'en a que l'empreinte, et rien ici ne l'écrit dans une
//! erreur ni au journal. Tous les droits sont relus par la base à l'ouverture, puis à chaque page.

use crate::{models::*, privacy, CalendarError, CalendarStore};
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use lyxal_crypto::{blake3_hex, SecretString};
use lyxal_dav::{
    ical::{
        parse_calendar, write_calendar, CalendarMerge, Component, ComponentDraft, ComponentKind,
        Duration, Entry, Property, Value,
    },
    webdav::{occupies, DavMemory},
    Address, DavFormatError, Limits,
};
use lyxal_secrets::SealedTexts;
use lyxal_surreal::ToSql;
use rand_core::{OsRng, RngCore};

/// Octets d'un jeton.
const TOKEN: usize = 32;
/// Caractères d'un jeton écrit.
const TOKEN_TEXT: usize = 43;
/// Change quand le même agenda s'écrit autrement : les textes déjà lus ne valent plus.
const RENDERING: u32 = 1;
const MAX_OBJECTS: i64 = 5_000;
/// Octets d'un texte rendu.
const MAX_TEXT: usize = 10 * 1024 * 1024;
/// Objets et octets d'une page de textes.
const PAGE_OBJECTS: usize = 200;
const PAGE_BYTES: usize = 2 * 1024 * 1024;
/// Page reçue, déchiffrée, puis écrite : au plus trois fois ses textes, et ce que l'échange avec la
/// base recopie.
const PAGE_MEMORY: usize = 4 * PAGE_BYTES;
/// Arbres d'un objet en cours, en fois son texte : celui lu, puis sa version réduite et sa relecture.
const TREES: usize = 20;
/// Un identifiant d'objet gardé.
const OBJECT: usize = 128;
/// Ce qui reste d'un événement, en plus de ses dates, au niveau `details`.
const DETAILS: [&str; 4] = ["SUMMARY", "LOCATION", "DESCRIPTION", "STATUS"];

/// Adresses `.ics`, sur la session système de l'hôte.
#[derive(Clone)]
pub struct CalendarFeeds {
    store: CalendarStore,
    bodies: SealedTexts,
}

/// Adresse demandée par une personne, dont l'hôte a contrôlé la session.
pub struct FeedRequest {
    /// Agenda.
    pub calendar: String,
    /// À quoi elle sert.
    pub label: String,
    /// `busy` ou `details`.
    pub level: String,
    /// Fin choisie.
    pub expires_at: Option<CalendarDatetime>,
    /// Personne.
    pub person: PersonRef,
}

/// Adresse qui vaut encore.
pub struct OpenFeed {
    opened: FeedOpened,
    digest: String,
    etag: String,
}

impl OpenFeed {
    /// Valeur de l'`ETag`, sans guillemets : la même tant que rien n'a changé.
    pub fn etag(&self) -> &str {
        &self.etag
    }
}

/// Fichier rendu.
pub struct FeedText {
    /// Texte iCalendar.
    pub text: String,
    /// Il manque les événements qui commencent le plus tard.
    pub cut: bool,
    /// Objets illisibles, laissés de côté.
    pub unreadable: u64,
}

impl CalendarFeeds {
    /// `store` : session système ; `bodies` : textes chiffrés des agendas.
    pub fn new(store: CalendarStore, bodies: SealedTexts) -> Self {
        Self { store, bodies }
    }

    /// Crée une adresse et rend son jeton, que personne ne pourra relire.
    pub async fn create(
        &self,
        request: FeedRequest,
    ) -> Result<(FeedCreated, SecretString), CalendarError> {
        let mut bytes = [0; TOKEN];
        OsRng
            .try_fill_bytes(&mut bytes)
            .map_err(|_| lyxal_crypto::CryptoError::RandomUnavailable)?;
        let token = SecretString::new(URL_SAFE_NO_PAD.encode(bytes))?;
        let created = self.store.feed_create(FeedCreateParams {
            calendar: request.calendar,
            label: request.label,
            level: request.level,
            digest: blake3_hex(token.expose_secret().as_bytes()),
            expires_at: request.expires_at,
            person: request.person,
        });
        Ok((created.await?, token))
    }

    /// Empreinte d'un jeton ; `None` si le texte n'en est pas un.
    pub fn digest(token: &str) -> Option<String> {
        let written = token.len() == TOKEN_TEXT && URL_SAFE_NO_PAD.decode(token).is_ok();
        written.then(|| blake3_hex(token.as_bytes()))
    }

    /// Ouvre l'adresse d'empreinte `digest`. `CALENDAR_FEED_NOT_FOUND` si elle est inconnue ou ne vaut
    /// plus.
    pub async fn open(&self, digest: &str) -> Result<OpenFeed, CalendarError> {
        let digest = digest.to_string();
        let params = FeedOpenParams {
            digest: digest.clone(),
        };
        let opened = self.store.feed_open(params).await?;
        let state = [
            &*digest,
            &opened.epoch,
            &opened.seq.to_string(),
            &format!("{:?}", opened.level),
            &opened.day.to_sql(),
            &RENDERING.to_string(),
            opened.name.as_deref().unwrap_or_default(),
        ];
        let etag = short_digest(&state);
        Ok(OpenFeed {
            opened,
            digest,
            etag,
        })
    }

    /// Écrit le fichier d'une adresse, entier ou pas du tout.
    pub async fn render(
        &self,
        feed: &OpenFeed,
        memory: &mut dyn DavMemory,
    ) -> Result<FeedText, CalendarError> {
        let OpenFeed { opened, digest, .. } = feed;
        let id = opened.feed.to_sql();
        let listed = MAX_OBJECTS as usize * OBJECT;
        hold(memory, listed)?;
        let window = self.store.feed_window(FeedWindowParams {
            feed: id.clone(),
            limit: MAX_OBJECTS,
        });
        let window = window.await?;
        let addresses = window.addresses.iter();
        let mut writer = Writer::new(
            opened.name.as_deref(),
            opened.level == FeedLevel::Busy,
            addresses.filter_map(|one| Address::new(one)).collect(),
            digest,
        )
        .map_err(unwritable)?;
        let mut text = String::new();
        let mut rest = window.objects.as_slice();
        let mut cut = window.more;
        while !rest.is_empty() {
            let kept = |text: &String, writer: &Writer| listed + text.capacity() + writer.kept();
            hold(memory, kept(&text, &writer) + PAGE_MEMORY)?;
            let page = &rest[..rest.len().min(PAGE_OBJECTS)];
            let found = self.store.feed_texts(FeedTextsParams {
                feed: id.clone(),
                objects: page.iter().map(ToSql::to_sql).collect(),
                max_bytes: PAGE_BYTES as i64,
            });
            let found = found.await?;
            let taken = usize::try_from(found.taken).unwrap_or(0);
            rest = match rest.get(taken..) {
                Some(rest) if taken > 0 => rest,
                _ => return Err(CalendarError::Unreadable),
            };
            let mut texts = Vec::with_capacity(found.items.len());
            for one in found.items {
                let BusyText {
                    object,
                    content,
                    sealed_key,
                } = one;
                let opened = self
                    .bodies
                    .open(&opened.tenant, &object, &content, &sealed_key);
                texts.push(opened.await?);
            }
            let largest = texts.iter().map(Vec::len).max().unwrap_or(0);
            let working = kept(&text, &writer) + PAGE_MEMORY + TREES * largest;
            hold(memory, working)?;
            let room = MAX_TEXT - text.len();
            let written = tokio::task::spawn_blocking(move || {
                let page = writer.page(texts, room);
                (writer, page)
            });
            let (back, page) = written.await.map_err(|_| CalendarError::Interrupted)?;
            writer = back;
            let page = page.map_err(|_| CalendarError::Unreadable)?;
            let length = text.len() + page.text.len();
            if length > text.capacity() {
                // `String` peut doubler sa place : elle est choisie, donc comptée, ici
                let capacity = length.next_power_of_two();
                hold(memory, kept(&text, &writer) + PAGE_MEMORY + capacity)?;
                text.reserve_exact(capacity - text.len());
            }
            text.push_str(&page.text);
            if page.full {
                cut = true;
                break;
            }
        }
        let unreadable = writer.unreadable;
        if unreadable > 0 {
            tracing::warn!(
                unreadable,
                "adresse .ics : événements illisibles laissés de côté"
            );
        }
        if cut {
            tracing::warn!("adresse .ics : agenda trop gros, ses derniers événements manquent");
        }
        text.push_str(&writer.finish());
        hold(memory, text.capacity())?;
        Ok(FeedText {
            text,
            cut,
            unreadable,
        })
    }
}

fn hold(memory: &mut dyn DavMemory, bytes: usize) -> Result<(), CalendarError> {
    memory
        .hold(bytes)
        .then_some(())
        .ok_or(CalendarError::Memory)
}

fn unwritable(error: DavFormatError) -> CalendarError {
    tracing::error!(%error, "adresse .ics : en-tête du fichier non écrit");
    CalendarError::Unreadable
}

/// 128 bits d'une empreinte, séparateurs compris.
fn short_digest(parts: &[&str]) -> String {
    let mut digest = blake3_hex(parts.join("\0").as_bytes());
    digest.truncate(32);
    digest
}

/// Page écrite.
struct Page {
    text: String,
    /// L'événement suivant n'entrait plus.
    full: bool,
}

/// Fichier en cours.
struct Writer {
    merge: CalendarMerge,
    limits: Limits,
    busy: bool,
    owner: Vec<Address>,
    /// Empreinte de l'adresse : les `UID` rendus en dépendent.
    digest: String,
    unreadable: u64,
}

impl Writer {
    fn new(
        name: Option<&str>,
        busy: bool,
        owner: Vec<Address>,
        digest: &str,
    ) -> Result<Self, DavFormatError> {
        let limits = Limits::default();
        let mut merge = CalendarMerge::new(Some(name.unwrap_or(privacy::BUSY)), limits.clone())?;
        // Une heure (RFC 7986 §5.7), et le nom que lit Outlook, en texte
        let hour = Duration {
            hours: 1,
            ..Duration::default()
        };
        for (name, value) in [
            ("REFRESH-INTERVAL", Value::Duration(hour)),
            ("X-PUBLISHED-TTL", Value::Text("PT1H".into())),
        ] {
            merge.describe(&Entry::new(Property::Other(name.into()), value))?;
        }
        Ok(Self {
            merge,
            limits,
            busy,
            owner,
            digest: digest.to_string(),
            unreadable: 0,
        })
    }

    fn kept(&self) -> usize {
        self.merge.kept()
    }

    /// Un texte à la fois : lu, réduit, écrit, oublié. S'arrête avant l'événement qui dépasserait `room`.
    /// Un événement illisible est laissé de côté ; un fuseau à moitié réuni fausserait la suite : erreur.
    fn page(&mut self, texts: Vec<Vec<u8>>, room: usize) -> Result<Page, DavFormatError> {
        // L'en-tête du fichier compte dans la première page
        let mut text = self.merge.take();
        for one in texts {
            match self.reduce(&one) {
                Ok(Some(reduced)) => self.merge.add(&reduced)?,
                Ok(None) => {}
                Err(_) => self.unreadable += 1,
            }
            let one = self.merge.take();
            if text.len() + one.len() > room {
                return Ok(Page { text, full: true });
            }
            text.push_str(&one);
        }
        Ok(Page { text, full: false })
    }

    /// Ce que l'adresse montre d'un événement ; `None` : rien.
    fn reduce(&self, text: &[u8]) -> Result<Option<String>, DavFormatError> {
        let calendar = parse_calendar(text, &self.limits)?.value;
        let event = |component: &Component| *component.kind() == ComponentKind::VEvent;
        let events = || {
            let all = calendar.top_level().map(|(_, component)| component);
            all.filter(|component| event(component))
        };
        // Une seule date privée masque toute la série, comme pour un collègue
        let hidden = self.busy || events().any(privacy::private);
        let master = |component: &Component| component.entry(&Property::RecurrenceId).is_none();
        let occupies = |component: &Component| occupies(component, &self.owner);
        // Les exceptions libres d'une série qui occupe restent : sans elles, leur date
        // réapparaîtrait occupée
        let whole = events().any(|one| master(one) && occupies(one));
        let shown: Vec<_> = events()
            .filter(|one| !hidden || whole || occupies(one))
            .map(|one| self.event(one, hidden))
            .collect();
        if shown.is_empty() {
            return Ok(None);
        }
        let mut reduced = ComponentDraft::calendar(privacy::PRODID);
        let zones = calendar.top_level();
        let zones = zones.filter(|(_, one)| *one.kind() == ComponentKind::VTimeZone);
        reduced.children = zones
            .map(|(id, one)| privacy::zone(&calendar, id, one))
            .chain(shown)
            .collect();
        write_calendar(&reduced, &self.limits).map(Some)
    }

    fn event(&self, component: &Component, hidden: bool) -> ComponentDraft {
        let mut draft = if hidden {
            privacy::busy(component)
        } else {
            let mut draft = ComponentDraft::new(ComponentKind::VEvent);
            draft.entries = privacy::kept(component, &privacy::DATES);
            draft.entries.extend(privacy::kept(component, &DETAILS));
            draft
        };
        // L'`UID` réel servirait à répondre à une invitation ; `CLASS` dirait lequel est privé
        draft
            .entries
            .retain(|entry| !matches!(entry.name(), Property::Uid | Property::Class));
        // Refusé par la personne : sa réponse n'est pas montrée, le temps libre si
        if !occupies(component, &self.owner) {
            draft
                .entries
                .retain(|entry| *entry.name() != Property::Transp);
            draft.entries.push(Entry::new(
                Property::Transp,
                Value::Text("TRANSPARENT".into()),
            ));
        }
        let uid = component.text(&Property::Uid).unwrap_or_default();
        let uid = short_digest(&[&self.digest, uid]);
        draft
            .entries
            .insert(0, Entry::new(Property::Uid, Value::Text(uid)));
        draft
    }

    fn finish(self) -> String {
        self.merge.finish()
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests;
