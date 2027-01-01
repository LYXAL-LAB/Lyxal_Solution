// SPDX-License-Identifier: AGPL-3.0-only

//! Exécution d'une requête JMAP (RFC 8620) : registre des services par capacité, objet session,
//! appels dans l'ordre, références, contenus à télécharger, délai et mémoire.
//!
//! Le compte personnel est commun aux services : ils y ajoutent chacun leurs capacités, sous
//! l'identifiant du premier service inscrit qui en ouvre un. Un service ne connaît que le sien ; le
//! registre traduit `accountId` et `fromAccountId`, dans les appels et dans les réponses.

use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet};
use std::future::Future;
use std::io;
use std::sync::Arc;
use std::time::Duration;

use crate::error::{MethodError, MethodErrorKind, RequestError};
use crate::fields::Fields;
use crate::method::{account_id, CoreMethod};
use crate::pointer::resolve_references;
use crate::request::{CoreLimits, CreatedIds, Invocation, Request, Response};
use crate::session::{Account, CoreCapability, Session, WebSocketCapability, CORE, WEBSOCKET};
use crate::subscription::{self, PushSubscriptions};
use crate::types::Id;
use crate::websocket::{ClientMessage, MessageError, ResponseMessage};
use async_trait::async_trait;
use bytes::Bytes;
use futures::future::try_join_all;
use futures::stream::BoxStream;
use futures::StreamExt;
use lyxal_surreal::{LyxalCallError, LyxalSurrealError, RecordId, SurrealPool};
use serde::Serialize;
use serde_json::{Map, Value};

use crate::memory::MemoryReservation;

/// Durée d'une méthode au plus.
pub const METHOD_TIMEOUT: Duration = Duration::from_secs(30);
/// Durée après laquelle une méthode qui écrit ne commence plus d'objet : la réponse part avant la fin
/// de [`METHOD_TIMEOUT`].
pub const TIME_TO_START: Duration = Duration::from_secs(20);
/// Mémoire comptée pour une valeur JSON, texte non compris : sa place et celle de son nom.
const VALUE_BYTES: u64 = 80;
/// Mémoire comptée pour un objet JSON : son premier nœud a la place de onze membres.
const OBJECT_BYTES: u64 = 640;
/// Pas d'écriture d'une réponse.
const WRITE_STEP: usize = 64 * 1024;

/// Personne connectée.
#[derive(Clone)]
pub struct Login {
    /// Session de base à son nom.
    pub client: SurrealPool,
    /// Mot de passe d'application de la connexion : un abonnement aux notifications n'est vu que de
    /// celui qui l'a créé (RFC 8620 §7.2).
    pub credential: RecordId,
}

/// Service qui sert une ou plusieurs capacités.
#[async_trait]
pub trait JmapService: Send + Sync {
    /// Permission sans laquelle une personne n'a aucun compte ici. L'hôte laisse entrer qui a celle
    /// d'un service au moins ; [`Self::open`] contrôle la sienne.
    fn permission(&self) -> &'static str;

    /// Capacités servies et leur valeur dans l'objet session.
    fn capabilities(&self) -> BTreeMap<&'static str, Value>;

    /// Capacité que la requête doit citer pour cette méthode ; `None` si elle n'est pas servie. Une
    /// méthode du cœur (`Blob/copy`) va au premier service qui la sert.
    fn method_capability(&self, method: &str) -> Option<&'static str>;

    /// Comptes que la personne voit dans ce service, droits contrôlés une fois pour toute la
    /// requête : le sien, un au plus, et ceux qui lui sont partagés. Vide si elle n'en a pas.
    ///
    /// # Errors
    ///
    /// `serverUnavailable` ou `serverFail` : le service n'a pas pu répondre.
    async fn open(&self, login: Login) -> Result<Vec<Box<dyn JmapScope>>, MethodError>;
}

/// Compte ouvert pour la durée d'une requête.
#[async_trait]
pub trait JmapScope: Send + Sync {
    /// Identifiant du compte dans ce service.
    fn account_id(&self) -> &Id;

    /// Compte tel que l'objet session le montre.
    fn account(&self) -> Account;

    /// Exécute une méthode dont `accountId` est déjà lu et contrôlé.
    ///
    /// # Errors
    ///
    /// Erreur de la méthode, rendue au client.
    async fn call(
        &self,
        method: &str,
        arguments: Fields,
        call: &mut Call<'_>,
    ) -> Result<Value, MethodError>;

    /// Contenu `blob` du compte ; `None` s'il n'existe pas ou si ce service ne le connaît pas.
    /// `meter` est gardé jusqu'à la fin du flux.
    ///
    /// # Errors
    ///
    /// Borne de mémoire, service indisponible ou échec.
    async fn download(
        &self,
        _blob: &Id,
        _meter: &mut Meter,
    ) -> Result<Option<Download>, MethodError> {
        Ok(None)
    }

    /// Abonnements aux notifications de la connexion ; `None` si ce service n'en range pas.
    fn subscriptions(&self) -> Option<&dyn PushSubscriptions> {
        None
    }
}

/// Contenu prêt à envoyer.
pub struct Download {
    /// Taille exacte, en octets.
    pub size: u64,
    /// Octets ; une erreur, déjà au journal, met fin au flux, jamais une fin normale.
    pub content: BoxStream<'static, Result<Bytes, MethodError>>,
}

/// Ce qu'une méthode partage avec sa requête.
pub struct Call<'r> {
    /// Mémoire de la requête.
    pub meter: &'r mut Meter,
    /// Objets créés par la requête, par identifiant de création (`#id`).
    pub created: &'r mut CreatedIds,
    /// Une écriture a pu avoir lieu : tout échec de la méthode est un `serverPartialFail`.
    pub wrote: bool,
    /// Appel implicite qui suit celui-ci, et sa réponse (`onSuccessDestroyOriginal`, RFC 8620
    /// §5.4).
    pub also: Option<(&'static str, Result<Value, MethodError>)>,
    session: &'r JmapSession,
    /// Compte de l'appel, tel que le client le nomme.
    account: Option<Id>,
}

/// Échec d'une écriture.
#[derive(Debug)]
pub enum WriteError {
    /// Annulée par un conflit : rien n'est écrit.
    Conflict,
    /// Refusée par une fonction de la base : rien n'est écrit.
    Refused(Box<LyxalSurrealError>),
    /// Issue inconnue : elle a pu avoir lieu. La méthode s'arrête, en échec partiel.
    Unknown(Box<LyxalSurrealError>),
}

impl<'r> Call<'r> {
    pub(crate) fn new(
        meter: &'r mut Meter,
        created: &'r mut CreatedIds,
        session: &'r JmapSession,
    ) -> Self {
        Self {
            meter,
            created,
            wrote: false,
            also: None,
            session,
            account: None,
        }
    }

    /// Attend une écriture, rejouée ou non par `writing`.
    ///
    /// # Errors
    ///
    /// [`WriteError`].
    pub async fn write<T>(
        &mut self,
        writing: impl Future<Output = Result<T, LyxalSurrealError>>,
    ) -> Result<T, WriteError> {
        // Abandonnée par le délai de la méthode, elle a pu avoir lieu
        let wrote = std::mem::replace(&mut self.wrote, true);
        let error = match writing.await {
            Ok(done) => return Ok(done),
            Err(error) if error.is_transient_conflict() => WriteError::Conflict,
            Err(error @ LyxalSurrealError::Call(LyxalCallError::Business(_))) => {
                WriteError::Refused(Box::new(error))
            }
            Err(error) => return Err(WriteError::Unknown(Box::new(error))),
        };
        self.wrote = wrote;
        Err(error)
    }

    /// Contenu du compte de l'appel, que n'importe lequel de ses services peut connaître ; `None` s'il
    /// n'existe pas.
    ///
    /// # Errors
    ///
    /// Comme [`JmapScope::download`].
    pub async fn blob(&mut self, blob: &Id) -> Result<Option<Download>, MethodError> {
        match &self.account {
            Some(account) => {
                let account = account.as_str();
                self.session.content(account, blob, self.meter).await
            }
            None => Ok(None),
        }
    }

    /// Échec tel que le client doit le voir après d'éventuelles écritures.
    pub fn failure(&self, error: MethodError) -> MethodError {
        if self.wrote {
            MethodErrorKind::ServerPartialFail.into()
        } else {
            error
        }
    }
}

/// Mémoire d'une requête : octets lus, objets des réponses, texte final. Réservée sur le budget
/// du nœud avant d'être prise.
pub struct Meter {
    reservation: MemoryReservation,
    used: u64,
}

impl Meter {
    /// Compteur dans la borne et le budget de `reservation`, dont ce qui est déjà pris.
    pub fn new(reservation: MemoryReservation) -> Self {
        Self {
            used: reservation.reserved(),
            reservation,
        }
    }

    /// Octets permis.
    pub fn limit(&self) -> u64 {
        self.reservation.limit()
    }

    /// Octets comptés.
    pub fn used(&self) -> u64 {
        self.used
    }

    /// Prend `bytes` octets de plus.
    ///
    /// # Errors
    ///
    /// `requestTooLarge` au-delà de la borne d'une requête, `serverUnavailable` si le budget du
    /// nœud est épuisé.
    pub fn take(&mut self, bytes: u64) -> Result<(), MethodError> {
        let used = self.used.saturating_add(bytes);
        if used > self.reservation.limit() {
            return Err(MethodErrorKind::RequestTooLarge.into());
        }
        if !self.reservation.reserve_to(used) {
            return Err(MethodErrorKind::ServerUnavailable.into());
        }
        self.used = used;
        Ok(())
    }

    /// Prend la place de `value`.
    ///
    /// # Errors
    ///
    /// Comme [`Self::take`].
    pub fn hold(&mut self, value: &Value) -> Result<(), MethodError> {
        self.take(weight(value))
    }

    /// Rend tout ce qui a été pris au-delà de `used`.
    pub fn release_to(&mut self, used: u64) {
        self.used = self.used.min(used);
        self.reservation.shrink_to(self.used);
    }

    /// Rend `bytes` octets déjà pris, quel que soit ce qui a été pris depuis.
    pub fn give_back(&mut self, bytes: u64) {
        self.release_to(self.used.saturating_sub(bytes));
    }

    /// Détache ce qui a été pris au-delà de `used`, et le droit de prendre le reste, pour un travail
    /// qui peut survivre à l'appelant.
    pub fn split_off(&mut self, used: u64) -> Self {
        let used = self.used.min(used);
        let reservation = self.reservation.split_off(used);
        Self {
            used: std::mem::replace(&mut self.used, used) - used,
            reservation,
        }
    }

    /// Reprend ce que [`Self::split_off`] a détaché.
    pub fn join(&mut self, part: Self) {
        self.used += part.used;
        self.reservation.join(part.reservation);
    }

    /// Exécute `work` hors de la boucle asynchrone. Il emporte ce qui a été pris au-delà de `used` :
    /// abandonné par l'appelant (délai dépassé), il garde sa mémoire comptée jusqu'à sa fin.
    ///
    /// # Errors
    ///
    /// `serverFail` si le travail s'est interrompu.
    pub async fn blocking<T: Send + 'static>(
        &mut self,
        used: u64,
        work: impl FnOnce() -> T + Send + 'static,
    ) -> Result<T, MethodError> {
        let held = self.split_off(used);
        // Un résultat que personne ne lit est libéré avant sa réservation
        let task = tokio::task::spawn_blocking(move || (work(), held));
        let (result, _) = task.await.map_err(|_| {
            tracing::error!("JMAP : calcul interrompu");
            MethodError::from(MethodErrorKind::ServerFail)
        })?;
        Ok(result)
    }

    /// Réservation restante, pour ce qui survit à la requête (corps de la réponse).
    pub fn into_reservation(self) -> MemoryReservation {
        self.reservation
    }
}

/// Place d'une valeur JSON en mémoire, par excès. Sans récursion : la profondeur vient du client.
pub fn weight(value: &Value) -> u64 {
    let mut bytes = 0;
    let mut pending = vec![value];
    while let Some(value) = pending.pop() {
        bytes += VALUE_BYTES;
        match value {
            Value::String(text) => bytes += text.len() as u64,
            Value::Array(items) => pending.extend(items),
            Value::Object(members) => {
                bytes += OBJECT_BYTES;
                bytes += members.keys().map(|name| name.len() as u64).sum::<u64>();
                pending.extend(members.values());
            }
            Value::Null | Value::Bool(_) | Value::Number(_) => {}
        }
    }
    bytes
}

/// Place, par excès, de la requête lue dans `body` : texte recopié et valeurs, comptées par leurs
/// séparateurs.
pub fn request_weight(body: &[u8]) -> u64 {
    body.iter()
        .fold(body.len() as u64 + VALUE_BYTES, |sum, byte| {
            sum + match byte {
                b',' | b'[' => VALUE_BYTES,
                b'{' => VALUE_BYTES + OBJECT_BYTES,
                _ => 0,
            }
        })
}

/// Adresses de l'objet session.
#[derive(Clone, Debug)]
pub struct JmapUrls {
    /// Requêtes.
    pub api: String,
    /// Téléchargement (gabarit).
    pub download: String,
    /// Téléversement (gabarit).
    pub upload: String,
    /// EventSource (gabarit).
    pub event_source: String,
    /// WebSocket (`wss://`).
    pub web_socket: String,
}

/// Serveur JMAP : services inscrits, bornes et adresses.
pub struct JmapServer {
    services: Vec<Arc<dyn JmapService>>,
    limits: CoreLimits,
    urls: JmapUrls,
}

/// Personne connectée : ses comptes ouverts et son objet session.
pub struct JmapSession {
    accounts: Vec<OpenAccount>,
    session: Session,
}

/// Compte d'un service.
struct OpenAccount {
    /// Rang du service dans le registre.
    service: usize,
    /// Identifiant que le client connaît.
    id: Id,
    scope: Box<dyn JmapScope>,
}

/// Arguments et membres d'une réponse qui nomment un compte.
const ACCOUNT_NAMES: [&str; 2] = ["accountId", "fromAccountId"];

impl JmapSession {
    /// Ajoute un compte de `service`, fondu avec celui de même identifiant.
    fn add(&mut self, service: usize, scope: Box<dyn JmapScope>, personal: &mut Option<Id>) {
        let account = scope.account();
        let own = scope.account_id().clone();
        let session = &mut self.session;
        let id = if account.is_personal {
            let id = personal.get_or_insert(own).clone();
            for capability in account.account_capabilities.keys() {
                let primary = session.primary_accounts.entry(capability);
                primary.or_insert_with(|| id.clone());
            }
            if session.username.is_empty() {
                session.username.clone_from(&account.name);
            }
            id
        } else {
            own
        };
        match session.accounts.entry(id.clone()) {
            Entry::Vacant(place) => {
                place.insert(account);
            }
            Entry::Occupied(mut known) => {
                let known = known.get_mut();
                known.is_read_only &= account.is_read_only;
                known
                    .account_capabilities
                    .extend(account.account_capabilities);
            }
        }
        self.accounts.push(OpenAccount { service, id, scope });
    }

    /// Écrit dans une réponse de `service` les identifiants que le client connaît.
    fn rename(&self, service: usize, answer: &mut Value) {
        for name in ACCOUNT_NAMES {
            let Some(Value::String(account)) = answer.get_mut(name) else {
                continue;
            };
            let mut accounts = self.accounts.iter().filter(|one| one.service == service);
            if let Some(known) = accounts.find(|one| one.scope.account_id().as_str() == account) {
                known.id.as_str().clone_into(account);
            }
        }
    }

    /// Contenu `blob` du compte `account`, demandé à chaque service jusqu'à celui qui le connaît.
    async fn content(
        &self,
        account: &str,
        blob: &Id,
        meter: &mut Meter,
    ) -> Result<Option<Download>, MethodError> {
        let start = meter.used();
        for opened in &self.accounts {
            if opened.id.as_str() != account {
                continue;
            }
            if let Some(found) = opened.scope.download(blob, meter).await? {
                return Ok(Some(found));
            }
            meter.release_to(start);
        }
        Ok(None)
    }

    /// Objet session.
    pub fn session(&self) -> &Session {
        &self.session
    }

    /// Vrai si aucun service n'a de compte pour la personne.
    pub fn is_empty(&self) -> bool {
        self.accounts.is_empty()
    }
}

impl JmapServer {
    /// Serveur de ces services.
    pub fn new(services: Vec<Arc<dyn JmapService>>, limits: CoreLimits, urls: JmapUrls) -> Self {
        Self {
            services,
            limits,
            urls,
        }
    }

    /// Bornes annoncées.
    pub fn limits(&self) -> &CoreLimits {
        &self.limits
    }

    /// Permissions dont une au moins ouvre un compte.
    pub fn permissions(&self) -> Vec<&'static str> {
        self.services.iter().map(|s| s.permission()).collect()
    }

    /// Lit le corps d'une requête.
    ///
    /// # Errors
    ///
    /// Refus de la requête entière.
    pub fn parse(&self, body: &[u8]) -> Result<Request, RequestError> {
        Request::parse(body, &self.limits, &self.served())
    }

    /// Lit un message WebSocket (RFC 8887 §4.3).
    ///
    /// # Errors
    ///
    /// Refus du message, à écrire en réponse.
    pub fn parse_message(&self, text: &[u8]) -> Result<ClientMessage, MessageError> {
        ClientMessage::parse(text, &self.limits, &self.served())
    }

    /// Noms de toutes les capacités.
    fn served(&self) -> Vec<&'static str> {
        let services = self.services.iter();
        let served = services.flat_map(|service| service.capabilities().into_keys());
        [CORE, WEBSOCKET].into_iter().chain(served).collect()
    }

    /// Capacités du serveur lui-même.
    fn capabilities(&self) -> BTreeMap<&'static str, Value> {
        let core = serde_json::to_value(CoreCapability::new(self.limits)).unwrap_or_default();
        let web_socket = WebSocketCapability {
            url: self.urls.web_socket.clone(),
            supports_push: true,
        };
        let web_socket = serde_json::to_value(web_socket).unwrap_or_default();
        BTreeMap::from([(CORE, core), (WEBSOCKET, web_socket)])
    }

    /// Ouvre les comptes de la personne. Un service où elle n'en a aucun ne se montre pas.
    ///
    /// # Errors
    ///
    /// `serverUnavailable` ou `serverFail` si un service n'a pas pu répondre.
    pub async fn open(&self, login: Login) -> Result<JmapSession, MethodError> {
        let opened = try_join_all(self.services.iter().map(|s| s.open(login.clone()))).await?;
        let session = Session {
            capabilities: self.capabilities(),
            accounts: BTreeMap::new(),
            primary_accounts: BTreeMap::new(),
            username: String::new(),
            api_url: self.urls.api.clone(),
            download_url: self.urls.download.clone(),
            upload_url: self.urls.upload.clone(),
            event_source_url: self.urls.event_source.clone(),
            state: String::new(),
        };
        let mut opening = JmapSession {
            accounts: Vec::new(),
            session,
        };
        let mut personal = None;
        for (index, scopes) in opened.into_iter().enumerate() {
            if !scopes.is_empty() {
                let shown = self.services[index].capabilities();
                opening.session.capabilities.extend(shown);
            }
            for scope in scopes {
                opening.add(index, scope, &mut personal);
            }
        }
        // Change avec tout ce que l'objet montre : comptes, limites, adresses
        let content = serde_json::to_vec(&opening.session).unwrap_or_default();
        opening.session.state = lyxal_crypto::blake3_hex(&content)
            .chars()
            .take(32)
            .collect();
        Ok(opening)
    }

    /// Contenu `blob` du compte `account`, demandé au service qui le connaît. `None` si la personne
    /// ne voit pas ce compte ou si le contenu n'existe pas, sans distinction.
    ///
    /// # Errors
    ///
    /// Borne de mémoire, service indisponible ou échec.
    pub async fn download(
        &self,
        session: &JmapSession,
        account: &str,
        blob: &str,
        mut meter: Meter,
    ) -> Result<Option<Download>, MethodError> {
        let Some(blob) = Id::new(blob) else {
            return Ok(None);
        };
        let found = session.content(account, &blob, &mut meter).await?;
        Ok(found.map(|found| {
            let held = meter.into_reservation();
            let content = found.content.map(move |chunk| {
                let _held = &held;
                chunk
            });
            Download {
                size: found.size,
                content: content.boxed(),
            }
        }))
    }

    /// Exécute les appels d'une requête, dans l'ordre et un à la fois (RFC 8620 §3.10), et écrit
    /// la réponse. Un appel en échec ne fait pas échouer les autres.
    ///
    /// # Errors
    ///
    /// `requestTooLarge` ou `serverUnavailable` si le texte de la réponse ne tient pas en
    /// mémoire.
    pub async fn run(
        &self,
        session: &JmapSession,
        request: Request,
        meter: &mut Meter,
    ) -> Result<Vec<u8>, MethodError> {
        let response = self.execute(session, request, meter).await;
        let text = write_json(&response, meter)?;
        drop(response);
        // Il ne reste que le texte
        meter.release_to(text.capacity() as u64);
        Ok(text)
    }

    /// Comme [`Self::run`], la réponse étant un message WebSocket pour la requête `request_id`.
    ///
    /// # Errors
    ///
    /// Comme [`Self::run`].
    pub async fn run_message(
        &self,
        session: &JmapSession,
        request: Request,
        request_id: Option<&str>,
        meter: &mut Meter,
    ) -> Result<Vec<u8>, MethodError> {
        let response = self.execute(session, request, meter).await;
        let message = ResponseMessage {
            request_id,
            response: &response,
        };
        let text = write_json(&message, meter)?;
        drop(response);
        meter.release_to(text.capacity() as u64);
        Ok(text)
    }

    async fn execute(
        &self,
        session: &JmapSession,
        request: Request,
        meter: &mut Meter,
    ) -> Response {
        let using: BTreeSet<String> = request.using.into_iter().collect();
        let mut responses: Vec<Invocation> = Vec::with_capacity(request.method_calls.len());
        let returns_created = request.created_ids.is_some();
        let mut created = request.created_ids.unwrap_or_default();
        for Invocation {
            name,
            mut arguments,
            call_id,
        } in request.method_calls
        {
            let start = meter.used();
            let mut call = Call::new(&mut *meter, &mut created, session);
            let result = match resolve_references(&mut arguments, &responses) {
                Ok(()) => {
                    let work = self.call(session, &using, &name, arguments, &mut call);
                    tokio::time::timeout(METHOD_TIMEOUT, work)
                        .await
                        .unwrap_or_else(|_| Err(MethodErrorKind::ServerUnavailable.into()))
                }
                Err(error) => Err(error),
            };
            let result = result.map_err(|error| call.failure(error));
            let also = call.also.take().filter(|_| result.is_ok());
            // Il ne reste d'un appel que sa réponse
            call.meter.release_to(start);
            responses.push(answer(&mut call, name, result, call_id.clone()));
            if let Some((name, result)) = also {
                responses.push(answer(&mut call, name.to_owned(), result, call_id));
            }
        }
        Response {
            method_responses: responses,
            created_ids: returns_created.then_some(created),
            session_state: session.session.state.clone(),
        }
    }

    async fn call(
        &self,
        session: &JmapSession,
        using: &BTreeSet<String>,
        name: &str,
        mut arguments: Map<String, Value>,
        call: &mut Call<'_>,
    ) -> Result<Value, MethodError> {
        match CoreMethod::parse(name).filter(|_| using.contains(CORE)) {
            Some(CoreMethod::Echo) => return Ok(Value::Object(arguments)),
            Some(method @ (CoreMethod::PushSubscriptionGet | CoreMethod::PushSubscriptionSet)) => {
                // Sans compte : au premier service qui les range
                let mut scopes = session.accounts.iter().map(|opened| &opened.scope);
                let kept = scopes.find_map(|scope| scope.subscriptions());
                let kept = kept.ok_or(MethodErrorKind::UnknownMethod)?;
                let fields = Fields::new(arguments);
                return if method == CoreMethod::PushSubscriptionGet {
                    subscription::get(kept, fields, &self.limits).await
                } else {
                    subscription::set(kept, fields, &self.limits, call).await
                };
            }
            Some(CoreMethod::BlobCopy) | None => {}
        }
        // Une méthode dont la capacité n'est pas citée n'existe pas pour cette requête (§3.3)
        let service = self
            .services
            .iter()
            .position(|service| {
                service
                    .method_capability(name)
                    .is_some_and(|capability| using.contains(capability))
            })
            .ok_or(MethodErrorKind::UnknownMethod)?;
        let find = |account: &str| {
            let mut accounts = session.accounts.iter();
            accounts.find(|opened| opened.service == service && opened.id.as_str() == account)
        };
        if name.ends_with("/copy") {
            // Inconnu ou mal formé, il est jugé par la méthode
            if let Some(Value::String(from)) = arguments.get_mut("fromAccountId") {
                let own = |opened: &OpenAccount| {
                    opened.service == service && opened.scope.account_id().as_str() == *from
                };
                if let Some(known) = find(from) {
                    known.scope.account_id().as_str().clone_into(from);
                } else if session.accounts.iter().any(own) {
                    // Identifiant propre au service, que le client ne connaît pas
                    return Err(MethodErrorKind::FromAccountNotFound.into());
                }
            }
        }
        let mut fields = Fields::new(arguments);
        let account = account_id(&mut fields)?;
        // Compte d'autrui ou inexistant : même réponse, sans interroger la base
        let opened = find(account.as_str()).ok_or_else(|| {
            // Montré par un autre service : ce compte existe pour cette personne
            if session.accounts.iter().any(|opened| opened.id == account) {
                MethodErrorKind::AccountNotSupportedByMethod
            } else {
                MethodErrorKind::AccountNotFound
            }
        })?;
        call.account = Some(account);
        let mut answer = opened.scope.call(name, fields, call).await?;
        session.rename(service, &mut answer);
        if let Some((_, Ok(also))) = &mut call.also {
            session.rename(service, also);
        }
        Ok(answer)
    }
}

/// Réponse d'un appel, comptée ; une réponse trop grande devient une erreur.
fn answer(
    call: &mut Call<'_>,
    name: String,
    result: Result<Value, MethodError>,
    call_id: String,
) -> Invocation {
    let result = result.and_then(|value| {
        let held = call.meter.hold(&value);
        held.map_err(|error| call.failure(error))?;
        match value {
            Value::Object(arguments) => Ok(arguments),
            _ => Err(call.failure(MethodErrorKind::ServerFail.into())),
        }
    });
    match result {
        Ok(arguments) => Invocation {
            name,
            arguments,
            call_id,
        },
        Err(error) => Invocation::error(error, call_id),
    }
}

/// Écrit la réponse, chaque agrandissement du texte étant réservé d'abord.
fn write_json(response: &impl Serialize, meter: &mut Meter) -> Result<Vec<u8>, MethodError> {
    struct Text<'m> {
        bytes: Vec<u8>,
        meter: &'m mut Meter,
        refused: Option<MethodError>,
    }
    impl io::Write for Text<'_> {
        fn write(&mut self, chunk: &[u8]) -> io::Result<usize> {
            if self.bytes.capacity() - self.bytes.len() < chunk.len() {
                let more = chunk.len().max(self.bytes.capacity()).max(WRITE_STEP);
                if let Err(error) = self.meter.take(more as u64) {
                    self.refused = Some(error);
                    return Err(io::ErrorKind::OutOfMemory.into());
                }
                self.bytes.reserve_exact(more);
            }
            self.bytes.extend_from_slice(chunk);
            Ok(chunk.len())
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }
    let mut text = Text {
        bytes: Vec::new(),
        meter,
        refused: None,
    };
    match serde_json::to_writer(&mut text, response) {
        Ok(()) => Ok(text.bytes),
        Err(_) => Err(text
            .refused
            .unwrap_or_else(|| MethodErrorKind::ServerFail.into())),
    }
}

#[cfg(test)]
pub(crate) mod tests {
    #![allow(clippy::unwrap_used, clippy::panic)]

    use super::*;
    use crate::memory::{MemoryBudget, MemoryClass};
    use serde_json::json;

    const NOTES: &str = "urn:example:notes";

    struct Notes;
    struct NotesScope(Id);

    #[async_trait]
    impl JmapService for Notes {
        fn permission(&self) -> &'static str {
            "notes.access"
        }
        fn capabilities(&self) -> BTreeMap<&'static str, Value> {
            BTreeMap::from([(NOTES, json!({}))])
        }
        fn method_capability(&self, method: &str) -> Option<&'static str> {
            method.starts_with("Note/").then_some(NOTES)
        }
        async fn open(&self, _: Login) -> Result<Vec<Box<dyn JmapScope>>, MethodError> {
            Ok(vec![Box::new(NotesScope(Id::new("a1").unwrap()))])
        }
    }

    #[async_trait]
    impl JmapScope for NotesScope {
        fn account_id(&self) -> &Id {
            &self.0
        }
        fn account(&self) -> Account {
            Account {
                name: "compte".into(),
                is_personal: true,
                is_read_only: false,
                account_capabilities: BTreeMap::from([(NOTES, json!({}))]),
            }
        }
        async fn call(
            &self,
            method: &str,
            mut arguments: Fields,
            call: &mut Call<'_>,
        ) -> Result<Value, MethodError> {
            match method {
                "Note/list" => Ok(json!({ "ids": ["n1", "n2"] })),
                "Note/get" => {
                    let ids: Option<Vec<String>> = arguments.required("ids");
                    let ids = arguments.arguments(ids)?;
                    Ok(json!({ "list": ids }))
                }
                "Note/slow" => {
                    tokio::time::sleep(METHOD_TIMEOUT * 2).await;
                    Ok(Value::Null)
                }
                "Note/big" => {
                    call.meter.take(1 << 20)?;
                    Ok(json!({ "text": "x".repeat(600_000) }))
                }
                "Note/set" => {
                    let creation = arguments.required("create");
                    let creation: Id = arguments.arguments(creation)?;
                    call.wrote = true;
                    match creation.as_str() {
                        "slow" => tokio::time::sleep(METHOD_TIMEOUT * 2).await,
                        "lost" => return Err(MethodErrorKind::ServerUnavailable.into()),
                        "big" => return Ok(json!("x".repeat(2 << 20))),
                        _ => {}
                    }
                    call.created.insert(creation, self.0.clone());
                    call.also = Some(("Note/destroy", Ok(json!({ "destroyed": ["o"] }))));
                    Ok(json!({ "created": 1 }))
                }
                _ => Err(MethodErrorKind::ServerFail.into()),
            }
        }
    }

    async fn run(calls: Value, limit: u64) -> Result<Value, MethodError> {
        let request = json!({ "using": [CORE, NOTES], "methodCalls": calls });
        Ok(run_request(request, limit).await?["methodResponses"].clone())
    }

    async fn run_request(request: Value, limit: u64) -> Result<Value, MethodError> {
        let server = server(vec![Arc::new(Notes)]);
        let session = server.open(login()).await?;
        assert_eq!(session.session().username, "compte");
        assert_eq!(session.session().state.len(), 32);
        let request = server.parse(request.to_string().as_bytes()).unwrap();
        let budget = MemoryBudget::new(64 << 20);
        let mut meter = Meter::new(budget.reservation(MemoryClass::Read, limit));
        let text = server.run(&session, request, &mut meter).await?;
        drop(meter);
        assert_eq!(budget.used(), 0);
        let response: Value = serde_json::from_slice(&text).unwrap();
        assert_eq!(response["sessionState"], session.session().state);
        Ok(response)
    }

    #[tokio::test(start_paused = true)]
    async fn a_failure_after_a_write_is_never_a_plain_failure() {
        let set =
            |creation: &str| json!(["Note/set", { "accountId": "a1", "create": creation }, "s"]);
        let request = json!({
            "using": [CORE, NOTES], "createdIds": { "k0": "x" },
            "methodCalls": [set("k1"), set("slow"), set("lost"), set("big"), ["Note/list", { "accountId": "a1" }, "l"]]
        });
        let response = run_request(request.clone(), 8 << 20).await.unwrap();
        let responses = &response["methodResponses"];
        // La réponse implicite suit celle de son appel, sous le même identifiant
        assert_eq!(responses[0], json!(["Note/set", { "created": 1 }, "s"]));
        assert_eq!(
            responses[1],
            json!(["Note/destroy", { "destroyed": ["o"] }, "s"])
        );
        for index in 2..5 {
            assert_eq!(
                responses[index],
                json!(["error", { "type": "serverPartialFail" }, "s"])
            );
        }
        assert_eq!(responses[5][0], "Note/list");
        assert_eq!(response["createdIds"], json!({ "k0": "x", "k1": "a1" }));
        // Rendus seulement à qui les donne
        let response = run_request(
            json!({ "using": [NOTES], "methodCalls": [set("k1")] }),
            1 << 20,
        );
        assert_eq!(response.await.unwrap().get("createdIds"), None);
    }

    #[tokio::test]
    async fn abandoned_work_keeps_its_memory() {
        let budget = MemoryBudget::new(64 << 20);
        let mut meter = Meter::new(budget.reservation(MemoryClass::Read, 32 << 20));
        meter.take(1 << 20).unwrap();
        let start = meter.used();
        meter.take(8 << 20).unwrap();
        let (go, wait) = std::sync::mpsc::channel::<()>();
        let work = meter.blocking(start, move || wait.recv());
        let abandoned = tokio::time::timeout(Duration::from_millis(50), work).await;
        assert!(abandoned.is_err());
        assert_eq!(meter.used(), start);
        assert_eq!(budget.used(), 9 << 20);
        go.send(()).unwrap();
        while budget.used() > 1 << 20 {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
        drop(meter);
        assert_eq!(budget.used(), 0);
    }

    #[test]
    fn a_part_of_a_meter_shares_its_limit() {
        let budget = MemoryBudget::new(64 << 20);
        let mut meter = Meter::new(budget.reservation(MemoryClass::Read, 4 << 20));
        meter.take(100).unwrap();
        meter.take(1 << 20).unwrap();
        let used = budget.used();
        let mut part = meter.split_off(100);
        assert_eq!((meter.used(), part.used()), (100, 1 << 20));
        assert_eq!((part.limit(), budget.used()), ((4 << 20) - 100, used));
        part.take(1 << 20).unwrap();
        assert!(part.take(2 << 20).is_err());
        meter.join(part);
        assert_eq!(meter.used(), (2 << 20) + 100);
        meter.take((2 << 20) - 100).unwrap();
        assert!(meter.take(1).is_err());
        meter.release_to(0);
        assert_eq!(budget.used(), 0);
    }

    #[tokio::test(start_paused = true)]
    async fn runs_calls_in_order_and_isolates_failures() {
        let account = json!({ "accountId": "a1" });
        let responses = run(
            json!([
                ["Core/echo", { "b": [1, null] }, "0"],
                ["Note/list", account, "1"],
                ["Note/get", { "accountId": "a1", "#ids": { "resultOf": "1", "name": "Note/list", "path": "/ids" } }, "2"],
                ["Note/get", { "accountId": "a1", "ids": ["n1"], "x": 1 }, "3"],
                ["Note/list", { "accountId": "a2" }, "4"],
                ["Autre/get", account, "5"],
                ["Note/slow", account, "6"],
                ["Note/list", {}, "7"],
                ["PushSubscription/get", {}, "8"],
                ["Note/get", { "accountId": "a1", "#ids": { "resultOf": "1", "name": "Note/get", "path": "/ids" } }, "9"]
            ]),
            1 << 20,
        )
        .await
        .unwrap();
        let kinds: Vec<&str> = (3..10)
            .map(|index| responses[index][1]["type"].as_str().unwrap())
            .collect();
        assert_eq!(responses[0], json!(["Core/echo", { "b": [1, null] }, "0"]));
        assert_eq!(
            responses[2],
            json!(["Note/get", { "list": ["n1", "n2"] }, "2"])
        );
        assert_eq!(
            kinds,
            [
                "invalidArguments",
                "accountNotFound",
                "unknownMethod",
                "serverUnavailable",
                "invalidArguments",
                // Aucun service n'en range
                "unknownMethod",
                // L'appel « 1 » est d'une autre méthode
                "invalidResultReference"
            ]
        );
    }

    #[test]
    fn a_request_never_weighs_more_than_announced() {
        for text in [
            r#"[{},{"a":[0,0,{"b":"c"}]},["x"],1]"#,
            r#"{"a":{"b":{"c":{"d":0}}}}"#,
            "[0,0,0,0,0,0]",
            "0",
        ] {
            let value: Value = serde_json::from_str(text).unwrap();
            assert!(weight(&value) <= request_weight(text.as_bytes()), "{text}");
        }
    }

    #[tokio::test]
    async fn memory_is_bounded() {
        let call = json!(["Note/big", { "accountId": "a1" }, "0"]);
        // Une méthode trop gourmande échoue seule
        let one = run(json!([call]), 900_000).await.unwrap();
        assert_eq!(one[0][1]["type"], "requestTooLarge");
        // Ce qu'elle a pris est rendu ; sa réponse reste comptée jusqu'au texte final
        assert!(run(json!([call]), 4 << 20).await.is_ok());
        let error = run(json!([call, call]), 1_700_000).await.unwrap_err();
        assert_eq!(error.kind, MethodErrorKind::RequestTooLarge);
    }

    /// Un refus et un conflit n'ont rien écrit ; une panne, on ne sait pas.
    #[tokio::test]
    async fn only_an_unknown_outcome_counts_as_a_write() {
        let server = server(Vec::new());
        let session = opened(&server).await;
        let budget = MemoryBudget::new(64 << 20);
        let mut meter = Meter::new(budget.reservation(MemoryClass::Read, 1 << 20));
        let mut created = CreatedIds::default();
        let mut call = Call::new(&mut meter, &mut created, &session);
        let refusal = serde_json::from_value(json!({
            "code": "BOOK_FULL", "message": "", "label": "", "category": "business",
            "severity": "low", "details": {}, "retryable": false
        }));
        let refusal = LyxalSurrealError::Call(LyxalCallError::Business(refusal.unwrap()));
        let refused = call.write(async { Err::<(), _>(refusal) }).await;
        assert!(matches!(refused, Err(WriteError::Refused(_))));
        assert!(!call.wrote);
        let lost = LyxalSurrealError::Call(LyxalCallError::InvalidContract {
            function: "coupure".into(),
        });
        let unknown = call.write(async { Err::<(), _>(lost) }).await;
        assert!(matches!(unknown, Err(WriteError::Unknown(_))));
        assert!(call.wrote);
    }

    const BOOKS: &str = "urn:example:books";

    /// Service qui ne connaît que ses propres identifiants : le compte de la personne et un compte
    /// partagé, ou aucun.
    struct Books {
        open: bool,
    }
    struct BooksScope {
        id: Id,
        personal: bool,
    }

    #[async_trait]
    impl JmapService for Books {
        fn permission(&self) -> &'static str {
            "books.access"
        }
        fn capabilities(&self) -> BTreeMap<&'static str, Value> {
            BTreeMap::from([(BOOKS, json!({}))])
        }
        fn method_capability(&self, method: &str) -> Option<&'static str> {
            match method {
                "Blob/copy" => Some(CORE),
                _ => method.starts_with("Book/").then_some(BOOKS),
            }
        }
        async fn open(&self, _: Login) -> Result<Vec<Box<dyn JmapScope>>, MethodError> {
            let scope = |id: &str, personal| -> Box<dyn JmapScope> {
                let id = Id::new(id).unwrap();
                Box::new(BooksScope { id, personal })
            };
            Ok(if self.open {
                vec![scope("p1", true), scope("s1", false)]
            } else {
                Vec::new()
            })
        }
    }

    #[async_trait]
    impl JmapScope for BooksScope {
        fn account_id(&self) -> &Id {
            &self.id
        }
        fn account(&self) -> Account {
            Account {
                name: "livres".into(),
                is_personal: self.personal,
                is_read_only: true,
                account_capabilities: BTreeMap::from([(BOOKS, json!({ "max": 1 }))]),
            }
        }
        async fn call(
            &self,
            method: &str,
            mut fields: Fields,
            call: &mut Call<'_>,
        ) -> Result<Value, MethodError> {
            let mut answer = json!({ "accountId": self.id, "own": self.id });
            if method == "Book/copy" {
                let from: Option<Id> = fields.required("fromAccountId");
                let from = fields.arguments(from)?;
                // La suite répond pour le compte d'origine
                let also = json!({ "accountId": from, "own": self.id });
                call.also = Some(("Book/set", Ok(also)));
                answer["fromAccountId"] = json!(from);
            }
            if method == "Book/blob" {
                let (known, unknown) = (Id::new("L1").unwrap(), Id::new("X1").unwrap());
                let found = call.blob(&known).await?.unwrap();
                answer["size"] = json!(found.size);
                assert!(call.blob(&unknown).await?.is_none());
            }
            Ok(answer)
        }
        async fn download(
            &self,
            blob: &Id,
            meter: &mut Meter,
        ) -> Result<Option<Download>, MethodError> {
            meter.take(1 << 20)?;
            let content = blob.as_str().strip_prefix("L");
            Ok(content.map(|_| {
                let text = Bytes::from(self.id.as_str().to_owned());
                Download {
                    size: text.len() as u64,
                    content: futures::stream::iter([Ok(text)]).boxed(),
                }
            }))
        }
    }

    pub(crate) fn server(services: Vec<Arc<dyn JmapService>>) -> JmapServer {
        let urls = JmapUrls {
            api: "https://h/jmap/api".into(),
            download: String::new(),
            upload: String::new(),
            event_source: String::new(),
            web_socket: String::new(),
        };
        JmapServer::new(services, CoreLimits::default(), urls)
    }

    fn login() -> Login {
        Login {
            client: surrealdb::Surreal::<surrealdb::engine::any::Any>::init().into(),
            credential: RecordId::new("auth_app_password", "p"),
        }
    }

    pub(crate) async fn opened(server: &JmapServer) -> JmapSession {
        server.open(login()).await.unwrap()
    }

    #[tokio::test]
    async fn the_personal_account_is_shared_by_the_services() {
        let server = server(vec![Arc::new(Notes), Arc::new(Books { open: true })]);
        assert_eq!(server.permissions(), ["notes.access", "books.access"]);
        let session = opened(&server).await;
        let shown = serde_json::to_value(session.session()).unwrap();
        assert_eq!(
            shown["accounts"],
            json!({
                "a1": {
                    "name": "compte", "isPersonal": true, "isReadOnly": false,
                    "accountCapabilities": { NOTES: {}, BOOKS: { "max": 1 } }
                },
                "s1": {
                    "name": "livres", "isPersonal": false, "isReadOnly": true,
                    "accountCapabilities": { BOOKS: { "max": 1 } }
                }
            })
        );
        // Jamais le compte d'un autre
        assert_eq!(
            shown["primaryAccounts"],
            json!({ NOTES: "a1", BOOKS: "a1" })
        );
        assert_eq!(shown["username"], "compte");

        let request = json!({
            "using": [CORE, NOTES, BOOKS],
            "methodCalls": [
                ["Book/copy", { "accountId": "a1", "fromAccountId": "s1" }, "0"],
                ["Book/get", { "accountId": "s1" }, "1"],
                ["Note/list", { "accountId": "a1" }, "2"],
                // Partagé pour les livres seulement ; identifiant propre au service
                ["Note/list", { "accountId": "s1" }, "3"],
                ["Book/get", { "accountId": "p1" }, "4"],
                ["Blob/copy", { "accountId": "a1" }, "5"],
                ["Book/copy", { "accountId": "s1", "fromAccountId": "a1" }, "6"],
                ["Book/copy", { "accountId": "a1", "fromAccountId": "p1" }, "7"],
                ["Book/copy", { "accountId": "a1", "fromAccountId": "" }, "8"],
                ["Book/copy", { "accountId": "a1" }, "9"],
                ["Book/blob", { "accountId": "a1" }, "10"]
            ]
        });
        let request = server.parse(request.to_string().as_bytes()).unwrap();
        let budget = MemoryBudget::new(64 << 20);
        let mut meter = Meter::new(budget.reservation(MemoryClass::Read, 4 << 20));
        let text = server.run(&session, request, &mut meter).await.unwrap();
        let answer: Value = serde_json::from_slice(&text).unwrap();
        let common = json!({ "accountId": "a1", "own": "p1" });
        let invalid = json!({
            "type": "invalidArguments", "description": "Invalid arguments: fromAccountId"
        });
        assert_eq!(
            answer["methodResponses"],
            json!([
                ["Book/copy", { "accountId": "a1", "fromAccountId": "s1", "own": "p1" }, "0"],
                ["Book/set", { "accountId": "s1", "own": "p1" }, "0"],
                ["Book/get", { "accountId": "s1", "own": "s1" }, "1"],
                ["Note/list", { "ids": ["n1", "n2"] }, "2"],
                ["error", { "type": "accountNotSupportedByMethod" }, "3"],
                ["error", { "type": "accountNotFound" }, "4"],
                ["Blob/copy", common, "5"],
                ["Book/copy", { "accountId": "s1", "fromAccountId": "a1", "own": "s1" }, "6"],
                ["Book/set", { "accountId": "a1", "own": "s1" }, "6"],
                // Identifiant propre au service, que le client ne connaît pas
                ["error", { "type": "fromAccountNotFound" }, "7"],
                ["error", invalid, "8"],
                ["error", invalid, "9"],
                ["Book/blob", { "accountId": "a1", "own": "p1", "size": 2 }, "10"]
            ])
        );
    }

    #[tokio::test]
    async fn a_service_without_an_account_is_not_shown() {
        let closed = server(vec![Arc::new(Notes), Arc::new(Books { open: false })]);
        let session = opened(&closed).await;
        let capabilities = &session.session().capabilities;
        assert!(capabilities.contains_key(NOTES) && !capabilities.contains_key(BOOKS));
        let alone = server(vec![Arc::new(Books { open: false })]);
        assert!(opened(&alone).await.is_empty());
        // Sans autre service, le compte garde l'identifiant de celui-ci
        let alone = server(vec![Arc::new(Books { open: true })]);
        let session = opened(&alone).await;
        assert_eq!(session.session().primary_accounts[BOOKS].as_str(), "p1");
    }

    #[tokio::test]
    async fn a_content_is_asked_of_the_service_that_knows_it() {
        let server = server(vec![Arc::new(Notes), Arc::new(Books { open: true })]);
        let session = opened(&server).await;
        let budget = MemoryBudget::new(64 << 20);
        let find = |account: &'static str, blob: &'static str| {
            let meter = Meter::new(budget.reservation(MemoryClass::Read, 2 << 20));
            server.download(&session, account, blob, meter)
        };
        for (account, own) in [("a1", "p1"), ("s1", "s1")] {
            let mut found = find(account, "L1").await.unwrap().unwrap();
            assert_eq!(found.content.next().await.unwrap().unwrap(), own);
            // La mémoire est tenue jusqu'à la fin du flux
            assert_eq!(budget.used(), 1 << 20);
            drop(found);
            assert_eq!(budget.used(), 0);
        }
        for (account, blob) in [("a1", "X1"), ("p1", "L1"), ("z", "L1"), ("a1", "é")] {
            assert!(find(account, blob).await.unwrap().is_none());
            assert_eq!(budget.used(), 0);
        }
    }
}
