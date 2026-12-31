//! Déclencheurs par interrogation (décision L21) : [`Triggers`] (abonnement, intervalle modifié,
//! désabonnement, liste, passe lancée tout de suite) et [`PollHandler`] (tâche `connect.poll`).
//!
//! Une passe d'un abonnement :
//!
//! 1. réservation sous bail à génération (`fn::connect_poll_claim`, session système), un
//!    abonnement à la fois, juste avant sa passe (aucune réservation n'échoit en attendant son
//!    tour) ;
//! 2. opération de liste du déclencheur appelée par [`ConnectClient::execute`] au nom de
//!    l'auteur de l'abonnement (droits contrôlés à chaque passe), **une page à la fois** :
//!    entrées = configuration du déclencheur et curseur du fournisseur (`cursor`, absent au
//!    premier passage), page suivante remise telle quelle ; budget d'essais, reprises, débit et
//!    renouvellement du jeton de `ConnectClient` ;
//! 3. chaque page remise à `fn::connect_poll_commit` (garde de génération) : déduplication
//!    déclarée, nouveautés rangées dans la boîte d'arrivée et signalées par
//!    `connect.trigger.items`, curseur gardé à la fin de la passe ; premier passage en deux
//!    lectures sans rien signaler (le curseur, puis ce que le service rend depuis ce curseur :
//!    l'existant d'un curseur inclusif n'est donc jamais pris pour une nouveauté) ; au-delà de [`PAGES_PER_PASS`] pages, la page suivante est gardée et la passe
//!    reprise à l'exécution suivante ;
//! 4. curseur refusé par le fournisseur (`CONNECT_POLL_CURSOR_INVALID`) : remis à zéro
//!    (`reset`, événement `connect.trigger.cursor_reset`) puis premier passage refait aussitôt ;
//!    tout autre échec est compté (`error`) et la passe suivante repoussée. Réservation perdue
//!    (`CONNECT_POLL_FENCED`) : la passe s'arrête sans rien écrire.
//!
//! Aucun `tokio::spawn` : le travail de fond passe par le planificateur.

use std::fmt;
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use lyxal_outbound::CancellationToken;
use lyxal_scheduler::models::{RunEnqueueParams, SchedulerValue};
use lyxal_scheduler::{RunContext, SchedulerClient, TaskFailure, TaskHandler, TaskOutput};
use lyxal_surreal::{SurrealValue, ToSql};
use serde_json::{Map, Value};
use surrealdb::types::Object;

use crate::client::{ConnectClient, ExecuteRequest};
use crate::error::{ConnectError, ConnectResult, CANCELLED};
use crate::models::{
    PollClaimItem, PollClaimParams, PollCommitParams, PollCommitted, PollItem, PollRefParams,
    PollView, TriggerListParams, TriggerListResult, TriggerSubscribeParams, TriggerUpdateParams,
};
use crate::store::ConnectStore;
use crate::usage::PollMetric;

/// Tâche de l'interrogation.
pub const POLL_TASK: &str = "connect.poll";
/// Planification de l'interrogation (chaque minute).
pub const POLL_SCHEDULE: &str = "connect-poll";
/// Curseur refusé par le fournisseur (code de la liste fermée des fonctions de réponse).
pub const POLL_CURSOR_INVALID: &str = "CONNECT_POLL_CURSOR_INVALID";
/// Réservation d'une passe perdue (génération dépassée ou échue).
pub const POLL_FENCED: &str = "CONNECT_POLL_FENCED";
/// Abonnement réservé par un autre nœud.
pub const POLL_IN_PROGRESS: &str = "CONNECT_POLL_IN_PROGRESS";
/// Abonnement supprimé.
pub const POLL_NOT_FOUND: &str = "CONNECT_POLL_NOT_FOUND";
/// Réponse de l'opération de liste hors contrat (`{ items, cursor }`).
const RESPONSE_INVALID: &str = "CONNECT_RESPONSE_INVALID";

/// Éléments au plus par enregistrement (`fn::connect_poll_commit`).
const COMMIT_ITEMS: usize = 500;
/// Déclencheur absent de la version en service.
const TRIGGER_NOT_FOUND: &str = "CONNECT_TRIGGER_NOT_FOUND";
/// Paramètres refusés par `fn::connect_poll_commit` (éléments hors contrat).
const INVALID_PARAMETERS: &str = "CONNECT_INVALID_PARAMETERS";

/// Pages lues au plus par passe ; au-delà, la page suivante est gardée et la passe reprise à
/// l'exécution suivante de la tâche.
pub const PAGES_PER_PASS: u32 = 10;
/// Abonnements réservés (un à la fois) par exécution de la tâche.
const POLLS_PER_RUN: u64 = 50;
/// Durée de la réservation d'une passe, prolongée à chaque page.
const LEASE: Duration = Duration::from_secs(5 * 60);

/// Abonnements d'interrogation côté hôte : la session de l'appelant décide des droits ; la
/// passe d'un abonnement neuf est lancée tout de suite par le planificateur (session système).
#[derive(Clone)]
pub struct Triggers {
    scheduler: Option<SchedulerClient>,
}

impl fmt::Debug for Triggers {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Triggers").finish_non_exhaustive()
    }
}

impl Triggers {
    /// Service sur le client du planificateur de la session système (`None` : la première
    /// passe attend la prochaine exécution planifiée de `connect.poll`, une minute au plus).
    pub fn new(scheduler: Option<SchedulerClient>) -> Self {
        Self { scheduler }
    }

    /// Abonne une connexion à un déclencheur polling au nom de l'appelant, puis lance la
    /// première passe tout de suite (`fn::scheduler_run_enqueue`, tâche `connect.poll` avec
    /// l'abonnement en argument) ; un refus du planificateur est journalisé, la passe planifiée
    /// la reprend.
    pub async fn subscribe(
        &self,
        caller: &ConnectStore,
        params: TriggerSubscribeParams,
    ) -> ConnectResult<PollView> {
        let view = caller.trigger_subscribe(params).await?;
        self.launch(&view.id.to_sql()).await;
        Ok(view)
    }

    /// Désabonne au nom de l'appelant.
    pub async fn unsubscribe(&self, caller: &ConnectStore, poll: &str) -> ConnectResult<PollView> {
        Ok(caller
            .trigger_unsubscribe(PollRefParams {
                poll: poll.to_string(),
                language: None,
            })
            .await?)
    }

    /// Modifie l'intervalle d'un abonnement au nom de l'appelant (`fn::connect_trigger_update` :
    /// prochaine passe recalculée depuis la dernière passe réussie).
    pub async fn update(
        &self,
        caller: &ConnectStore,
        poll: &str,
        interval_seconds: i64,
    ) -> ConnectResult<PollView> {
        Ok(caller
            .trigger_update(TriggerUpdateParams {
                poll: poll.to_string(),
                interval_seconds,
                language: None,
            })
            .await?)
    }

    /// Abonnements d'une organisation, au nom de l'appelant.
    pub async fn list(
        &self,
        caller: &ConnectStore,
        params: TriggerListParams,
    ) -> ConnectResult<TriggerListResult> {
        Ok(caller.trigger_list(params).await?)
    }

    async fn launch(&self, poll: &str) {
        let Some(scheduler) = &self.scheduler else {
            return;
        };
        let mut args = Object::new();
        args.insert("poll", poll.to_string().into_value());
        let mut params = RunEnqueueParams::new(POLL_TASK);
        params.args = Some(SchedulerValue::Object(args));
        params.unique_key = Some(poll.to_string());
        if let Err(error) = scheduler.enqueue(params).await {
            tracing::warn!(code = %error.code(), "première passe d'un abonnement d'interrogation non lancée");
        }
    }
}

/// Issue d'une passe.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Pass {
    /// Passe enregistrée (nouveautés signalées : nombre).
    Done(i64),
    /// Passe en échec, comptée sur l'abonnement.
    Failed,
    /// Réservation perdue ou abonnement supprimé : rien n'a été écrit de plus.
    Fenced,
    /// Arrêt demandé : la réservation échoit, la passe est reprise plus tard.
    Stopped,
}

/// Compteurs d'une exécution de `connect.poll`.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct PollCounts {
    /// Abonnements réservés.
    pub claimed: u64,
    /// Passes enregistrées.
    pub done: u64,
    /// Nouveautés signalées.
    pub emitted: u64,
    /// Passes en échec (comptées sur l'abonnement).
    pub failed: u64,
    /// Réservations perdues.
    pub fenced: u64,
    /// Curseurs refusés par le fournisseur, repris neufs.
    pub resets: u64,
}

/// Handler de `connect.poll` : abonnements dus (ou l'abonnement désigné par l'argument `poll`)
/// réservés puis passés un à un.
pub struct PollHandler {
    client: Arc<ConnectClient>,
    system: ConnectStore,
    node: String,
}

impl PollHandler {
    /// Handler sur l'exécution des opérations, la session système et l'identifiant du nœud.
    pub fn new(client: Arc<ConnectClient>, system: ConnectStore, node: impl Into<String>) -> Self {
        Self {
            client,
            system,
            node: node.into(),
        }
    }

    /// Réserve les abonnements dus (ou `poll`) et fait leurs passes ; rend les compteurs.
    ///
    /// Un abonnement est réservé à la fois, juste avant sa passe : une réservation ne court
    /// jamais pendant les passes des autres (elle échoirait avant son tour). Les réservations
    /// suivantes écartent les abonnements déjà réservés depuis le début de l'exécution
    /// (`since`) : une passe arrêtée au plafond de pages reprend à l'exécution suivante.
    pub async fn poll(
        &self,
        poll: Option<String>,
        cancellation: &CancellationToken,
    ) -> ConnectResult<PollCounts> {
        let designated = poll.is_some();
        let mut since = None;
        let mut counts = PollCounts::default();
        while counts.claimed < POLLS_PER_RUN && !cancellation.is_cancelled() {
            let claimed = match self
                .system
                .poll_claim(PollClaimParams {
                    poll: poll.clone(),
                    node: self.node.clone(),
                    limit: Some(1),
                    lease: Some(LEASE.into()),
                    since,
                    language: None,
                })
                .await
                .map_err(ConnectError::from)
            {
                Ok(claimed) => claimed,
                // Passe lancée tout de suite alors qu'une autre tourne : rien à faire
                Err(error)
                    if designated
                        && (error.is_code(POLL_IN_PROGRESS) || error.is_code(POLL_NOT_FOUND)) =>
                {
                    return Ok(counts)
                }
                Err(error) => return Err(error),
            };
            since.get_or_insert(claimed.at);
            let Some(item) = claimed.items.into_iter().next() else {
                break;
            };
            counts.claimed += 1;
            let resets = counts.resets;
            let pass = self.pass(&item, cancellation, &mut counts).await;
            let (metric, emitted) = match pass {
                Pass::Done(emitted) => (PollMetric::Done, u64::try_from(emitted).unwrap_or(0)),
                Pass::Failed => (PollMetric::Failed, 0),
                Pass::Fenced => (PollMetric::Fenced, 0),
                Pass::Stopped => (PollMetric::Stopped, 0),
            };
            self.client
                .metrics()
                .poll(metric, emitted, counts.resets - resets);
            match pass {
                Pass::Done(_) => {
                    counts.done += 1;
                    counts.emitted += emitted;
                }
                Pass::Failed => counts.failed += 1,
                Pass::Fenced => counts.fenced += 1,
                Pass::Stopped => break,
            }
            if designated {
                break;
            }
        }
        Ok(counts)
    }

    /// Passe d'un abonnement réservé.
    async fn pass(
        &self,
        item: &PollClaimItem,
        cancellation: &CancellationToken,
        counts: &mut PollCounts,
    ) -> Pass {
        let poll = item.poll.to_sql();
        let Some(operation) = item.operation.clone() else {
            return self.fail(&poll, item.generation, TRIGGER_NOT_FOUND).await;
        };
        let config = match item.config.clone().into_json_value() {
            Value::Object(config) => config,
            _ => Map::new(),
        };
        let mut cursor = item.cursor.clone();
        let mut page = item.page.clone().map(lyxal_surreal::Value::into_json_value);
        let mut reset = false;
        let mut pages = 0u32;
        let mut emitted = 0i64;
        loop {
            let mut input = config.clone();
            if let Some(cursor) = &cursor {
                input.insert("cursor".into(), Value::String(cursor.clone()));
            }
            let outcome = self
                .client
                .execute(
                    &self.system,
                    ExecuteRequest {
                        tenant: item.tenant.to_sql(),
                        connection: item.connection.to_sql(),
                        operation: operation.clone(),
                        input: Value::Object(input),
                        actor: Some(item.actor.clone()),
                        idempotency_key: None,
                        max_pages: Some(1),
                        page: page.clone(),
                        language: None,
                        cancellation: Some(cancellation.clone()),
                    },
                )
                .await;
            let output = match outcome {
                Ok(output) => output,
                Err(error) if error.code() == CANCELLED || cancellation.is_cancelled() => {
                    return Pass::Stopped;
                }
                // Curseur refusé : remis à zéro, puis premier passage refait aussitôt (une fois)
                Err(error)
                    if error.code() == POLL_CURSOR_INVALID
                        && !reset
                        && (cursor.is_some() || page.is_some()) =>
                {
                    match self
                        .commit(PollCommitParams {
                            poll: poll.clone(),
                            generation: item.generation,
                            reset: Some(true),
                            lease: Some(LEASE.into()),
                            ..PollCommitParams::default()
                        })
                        .await
                    {
                        Ok(_) => {}
                        Err(pass) => return pass,
                    }
                    tracing::warn!(connector = %item.connector, trigger = %item.trigger, "curseur d'interrogation refusé par le fournisseur, repris neuf");
                    counts.resets += 1;
                    reset = true;
                    cursor = None;
                    page = None;
                    continue;
                }
                Err(error) => {
                    tracing::warn!(code = %error.code(), connector = %item.connector, trigger = %item.trigger, "passe d'interrogation en échec");
                    return self.fail(&poll, item.generation, &error.code()).await;
                }
            };
            let Some((mut items, next_cursor)) = page_items(&output.output) else {
                tracing::warn!(connector = %item.connector, trigger = %item.trigger, "réponse d'interrogation hors contrat");
                return self.fail(&poll, item.generation, RESPONSE_INVALID).await;
            };
            pages += 1;
            let more = output.next.clone();
            let done = more.is_none() || pages >= PAGES_PER_PASS;
            // Page plus longue que ce qu'accepte un enregistrement : premiers lots enregistrés
            // sans finir la passe, page courante gardée (reprise : page relue, clés dédoublonnées)
            while items.len() > COMMIT_ITEMS {
                let rest = items.split_off(COMMIT_ITEMS);
                let chunk = std::mem::replace(&mut items, rest);
                let committed = self
                    .commit(PollCommitParams {
                        poll: poll.clone(),
                        generation: item.generation,
                        items: Some(chunk),
                        page: page.clone().map(SurrealValue::into_value),
                        done: Some(false),
                        lease: Some(LEASE.into()),
                        ..PollCommitParams::default()
                    })
                    .await;
                match committed {
                    Ok(committed) => emitted += committed.emitted,
                    Err(Pass::Failed) => {
                        return self.fail(&poll, item.generation, RESPONSE_INVALID).await;
                    }
                    Err(pass) => return pass,
                }
            }
            let committed = self
                .commit(PollCommitParams {
                    poll: poll.clone(),
                    generation: item.generation,
                    items: Some(items),
                    // Curseur gardé à la fin de la passe seulement
                    cursor: if more.is_none() {
                        next_cursor.clone()
                    } else {
                        None
                    },
                    page: more.clone().map(SurrealValue::into_value),
                    done: Some(done),
                    lease: Some(LEASE.into()),
                    ..PollCommitParams::default()
                })
                .await;
            match committed {
                // Premier passage : curseur pris, seconde lecture depuis lui, muette elle aussi
                Ok(committed) if more.is_none() && !committed.primed => {
                    cursor = next_cursor;
                    page = None;
                    continue;
                }
                Ok(committed) => emitted += committed.emitted,
                Err(Pass::Failed) => {
                    // Éléments refusés par le contrôle de la base : réponse hors contrat
                    return self.fail(&poll, item.generation, RESPONSE_INVALID).await;
                }
                Err(pass) => return pass,
            }
            if done {
                return Pass::Done(emitted);
            }
            page = more;
        }
    }

    /// Page enregistrée ; une réservation perdue rend [`Pass::Fenced`], des éléments refusés
    /// [`Pass::Failed`], tout autre refus est journalisé et rend [`Pass::Stopped`] (la
    /// réservation échoit, la passe est reprise plus tard).
    async fn commit(&self, params: PollCommitParams) -> Result<PollCommitted, Pass> {
        match self
            .system
            .poll_commit(params)
            .await
            .map_err(ConnectError::from)
        {
            Ok(committed) => Ok(committed),
            Err(error) if error.is_code(POLL_FENCED) || error.is_code(POLL_NOT_FOUND) => {
                Err(Pass::Fenced)
            }
            Err(error) if error.is_code(INVALID_PARAMETERS) => Err(Pass::Failed),
            Err(error) => {
                tracing::warn!(code = %error.code(), "page d'interrogation non enregistrée");
                Err(Pass::Stopped)
            }
        }
    }

    /// Passe en échec comptée sur l'abonnement (prochaine passe repoussée).
    async fn fail(&self, poll: &str, generation: i64, code: &str) -> Pass {
        match self
            .commit(PollCommitParams {
                poll: poll.to_string(),
                generation,
                error: Some(code.to_string()),
                ..PollCommitParams::default()
            })
            .await
        {
            Ok(_) | Err(Pass::Failed) => Pass::Failed,
            Err(pass) => pass,
        }
    }
}

/// Éléments et curseur d'une page rendue par l'opération de liste d'un déclencheur
/// (`{ items: [{ key, at, type, data }], cursor }`) ; `None` hors contrat.
fn page_items(output: &Value) -> Option<(Vec<PollItem>, Option<String>)> {
    let object = output.as_object()?;
    let items = object
        .get("items")?
        .as_array()?
        .iter()
        .map(|item| {
            let item = item.as_object()?;
            let key = match item.get("key")? {
                Value::String(key) => key.clone(),
                Value::Number(number) => number.to_string(),
                _ => return None,
            };
            let text = |name: &str| item.get(name).and_then(Value::as_str).map(str::to_string);
            Some(PollItem {
                key,
                at: text("at"),
                kind: text("type"),
                data: item
                    .get("data")
                    .cloned()
                    .unwrap_or_else(|| Value::Object(Map::new()))
                    .into_value(),
            })
        })
        .collect::<Option<Vec<_>>>()?;
    let cursor = match object.get("cursor") {
        None | Some(Value::Null) => None,
        Some(Value::String(cursor)) if !cursor.is_empty() => Some(cursor.clone()),
        Some(Value::Number(number)) => Some(number.to_string()),
        Some(_) => return None,
    };
    Some((items, cursor))
}

fn number(value: u64) -> SchedulerValue {
    i64::try_from(value).unwrap_or(i64::MAX).into_value()
}

fn poll_argument(args: &SchedulerValue) -> Option<String> {
    match args {
        SchedulerValue::Object(object) => match object.get("poll") {
            Some(SchedulerValue::String(poll)) => Some(poll.clone()),
            _ => None,
        },
        _ => None,
    }
}

#[async_trait]
impl TaskHandler for PollHandler {
    fn task(&self) -> &str {
        POLL_TASK
    }

    async fn run(&self, ctx: RunContext) -> Result<TaskOutput, TaskFailure> {
        let counts = self
            .poll(poll_argument(&ctx.args), &ctx.cancellation)
            .await
            .map_err(|error| TaskFailure {
                code: error.code(),
                message: error.to_string(),
                retryable: error.is_retryable(),
            })?;
        let mut object = Object::new();
        object.insert("claimed", number(counts.claimed));
        object.insert("done", number(counts.done));
        object.insert("emitted", number(counts.emitted));
        object.insert("failed", number(counts.failed));
        object.insert("fenced", number(counts.fenced));
        object.insert("resets", number(counts.resets));
        Ok(TaskOutput::with_result(SchedulerValue::Object(object)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn page_items_follow_the_contract() {
        let (items, cursor) = page_items(&json!({
            "items": [{ "key": "a", "at": "2026-12-01T10:00:00Z", "type": "created", "data": { "id": "a" } }, { "key": 7 }],
            "cursor": 42
        }))
        .expect("page");
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].key, "a");
        assert_eq!(items[0].kind.as_deref(), Some("created"));
        assert_eq!(items[1].key, "7");
        assert_eq!(cursor.as_deref(), Some("42"));
        assert!(page_items(&json!({ "items": [{ "id": "a" }] })).is_none());
        assert!(page_items(&json!({ "events": [] })).is_none());
        assert!(page_items(&json!({ "items": [], "cursor": {} })).is_none());
        assert_eq!(page_items(&json!({ "items": [] })).expect("page").1, None);
    }

    #[test]
    fn the_poll_argument_is_read() {
        let mut object = Object::new();
        object.insert("poll", "connect_poll_state:k1".to_string().into_value());
        assert_eq!(
            poll_argument(&SchedulerValue::Object(object)).as_deref(),
            Some("connect_poll_state:k1")
        );
        assert_eq!(poll_argument(&SchedulerValue::Object(Object::new())), None);
    }
}
