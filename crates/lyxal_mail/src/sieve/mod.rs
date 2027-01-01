// SPDX-License-Identifier: AGPL-3.0-only

//! Filtres Sieve à la réception (sous-lot 10c du lot 10, plan §4.4 et §4.5 ; décisions V3, V4,
//! V7, V8) : moteur d'un nœud ([`SieveEngine`]), exécution du script actif d'un compte dans
//! l'étape « filtres » de la chaîne de remise, cache des scripts compilés, réponses aux
//! demandes de l'interprète.
//!
//! * **Script** : la résolution du destinataire rend le script actif et sa version
//!   (`fn::mail_recipient_resolve`) ; le script compilé est lu dans le cache du nœud par
//!   `(script, version)`, sinon son texte est lu par `fn::mail_sieve_prepare` (session système)
//!   puis compilé et gardé ([`SieveSettings::cache_scripts`] scripts au plus, le plus ancien
//!   retiré). Les adresses du compte (garde contre les boucles, `From` des réponses d'absence)
//!   sont gardées avec lui et relues après une minute. Un texte qui ne compile plus est noté
//!   cassé (`fn::mail_sieve_script_broken`) et le message remis sans filtre (décision du CTO du
//!   2026-12-03).
//! * **Exécution** : le message est lu une fois (`lyxal_mail_proto::sieve::parse_message`) pour
//!   tous ses comptes ; l'interprète s'exécute sur le fil de la tâche (mesure du sous-lot 10a :
//!   p99 de 34 µs pour 100 règles, sous l'objectif de 1 ms), dans les bornes de la section
//!   `[sieve]` de l'hôte, en mémoire réservée sur le budget du nœud. Il s'arrête sur une
//!   demande (script inclus, dossier existant, identifiant déjà vu) : la réponse est lue dans la
//!   base, puis l'exécution est **rejouée depuis le début** avec les réponses déjà connues (le
//!   moteur emprunte le message et son arène : il ne traverse jamais une attente). Le script est
//!   déterministe pour un même message, une même heure et les mêmes réponses ; 16 demandes au
//!   plus par exécution, au-delà la garde implicite s'applique.
//! * **Issue** : actions traduites en dossiers, abandon, refus et messages produits
//!   ([`FilterPlan`]) ; erreur d'exécution (borne, échéance, inclusion manquante) : garde
//!   implicite seule (RFC 5228 §2.10.6), comptée par motif.
//! * **Identifiants vus** (`duplicate`, `vacation`) : rangés sous une empreinte BLAKE3 de 32
//!   chiffres hexadécimaux (`lyxal_crypto`), jamais en clair. La demande de l'interprète est
//!   servie par une **réservation** en base (`fn::mail_sieve_seen_claim`, lecture et écriture
//!   dans une transaction, rejouée après un conflit) : de deux remises simultanées du même
//!   correspondant au même compte, sur un nœud ou deux, une seule voit l'identifiant non vu et
//!   envoie la réponse d'absence ou range le message ; l'autre le voit déjà vu. Réservation de
//!   15 minutes au plus, échéance de la période posée dans la transaction de l'inscription ;
//!   durée d'une réponse d'absence relevée au minimum de l'organisation
//!   (`sieve_vacation_min_seconds`), durée de `duplicate` plafonnée
//!   (`sieve_duplicate_max_seconds`).
//!
//! Aucun nom de script, aucun texte, aucune adresse ni aucun sujet n'est écrit au journal ni
//! dans les mesures.

mod absence;
mod metrics;
mod notice;
mod plan;

pub(crate) use absence::AbsenceRun;
pub use absence::AbsenceSkip;
pub use metrics::{RejectOutcome, SieveMetrics, SkipReason};
pub(crate) use notice::{notify, RejectNotice};
pub(crate) use plan::{default_target, FilterPlan, SendKind};

use lyxal_mail_proto::sieve::{
    Action, Arena, CompileError, CompileLimits, CompiledScript, Compiler, Execution,
    ExecutionParams, Input, MailboxName, Message, MessageRef, Outcome, Profile, Request, RunError,
    RunLimits, Runtime, SeenKind, SpamVerdict, Step, VirusVerdict,
};
use lyxal_surreal::{ConflictReplay, LyxalCallError, LyxalSurrealError, ToSql};
use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use crate::error::{MailError, MailResult};
use crate::models::{
    ActiveSieve, MailDatetime, MailRecordId, SettingsGetParams, SieveBrokenParams, SieveMailbox,
    SievePrepareParams, SieveScriptGetParams, SieveSeen, SieveSeenClaimParams, SieveSummary,
};
use crate::net::{MemoryBudget, MemoryClass};
use crate::store::MailStore;

/// Rejeux d'une mise en file entière (réponse d'absence, redirection, avis de refus) après un
/// conflit de transaction qui dure : remises simultanées au même compte, dont les compteurs
/// d'envoi sont partagés. La clé d'idempotence rend le rejeu sûr.
pub(crate) const SEND_REPLAY: ConflictReplay = ConflictReplay::new(6);

/// Rejeux de la réservation d'un identifiant vu (`fn::mail_sieve_seen_claim`) : la transaction
/// perdue contre une remise simultanée relit, au rejeu, la réservation de l'autre.
const CLAIM_REPLAY: ConflictReplay = ConflictReplay::new(6);

/// Demandes servies par la base au plus par exécution.
const MAX_REQUESTS: usize = 16;
/// Identifiants vus notés au plus par message (`fn::mail_delivery_commit`).
pub(crate) const MAX_SEEN: usize = 16;
/// Durée au plus d'un identifiant vu (`fn::mail_delivery_commit` : 31 jours).
const MAX_SEEN_SECONDS: u64 = 31 * 86_400;
/// Adresses du compte et réglages de l'organisation relus après ce délai.
const REFRESH: Duration = Duration::from_secs(60);
/// Organisations dont les réglages sont gardés (au-delà : table vidée).
const KNOWN_TENANTS: usize = 4_096;
/// Redirections par exécution au plus (plafond des réglages de l'organisation) ; la limite de
/// l'organisation (`sieve_max_redirects`) s'applique ensuite.
const MAX_REDIRECTS: usize = 10;

/// Réglages de la section `[sieve]` de l'hôte (plan du lot 10, §6) : protègent le nœud.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SieveSettings {
    /// Instructions au plus par exécution (1 000 à 1 000 000).
    pub max_instructions: usize,
    /// Mémoire de l'arène d'une exécution, réservée sur le budget (256 Kio à 32 Mio).
    pub max_memory_bytes: usize,
    /// Échéance d'une exécution (10 ms à 5 s), demandes à la base non comprises.
    pub deadline: Duration,
    /// Texte lu par `body` et `extracttext` (64 Kio à 16 Mio).
    pub max_body_bytes: usize,
    /// Taille d'une variable (256 à 65 536 octets).
    pub max_variable_bytes: usize,
    /// Messages produits au plus par exécution (redirections, réponse d'absence ; 0 à 10).
    pub max_out_messages: usize,
    /// Scripts compilés gardés par le nœud (0 à 1 000 000 ; 0 : compilés à chaque message).
    pub cache_scripts: usize,
}

impl Default for SieveSettings {
    fn default() -> Self {
        Self {
            max_instructions: 10_000,
            max_memory_bytes: 2 * 1024 * 1024,
            deadline: Duration::from_millis(200),
            max_body_bytes: 1024 * 1024,
            max_variable_bytes: 4_096,
            max_out_messages: 3,
            cache_scripts: 10_000,
        }
    }
}

impl SieveSettings {
    /// Contrôle des bornes ; rend le réglage fautif.
    pub fn validate(&self) -> Result<(), String> {
        let check = |ok: bool, message: &str| if ok { Ok(()) } else { Err(message.to_string()) };
        check(
            (1_000..=1_000_000).contains(&self.max_instructions),
            "sieve.max_instructions doit être compris entre 1000 et 1000000",
        )?;
        check(
            (256 * 1024..=32 * 1024 * 1024).contains(&self.max_memory_bytes),
            "sieve.max_memory_bytes doit être compris entre 262144 et 33554432",
        )?;
        check(
            (Duration::from_millis(10)..=Duration::from_millis(5_000)).contains(&self.deadline),
            "sieve.deadline_ms doit être compris entre 10 et 5000",
        )?;
        check(
            (64 * 1024..=16 * 1024 * 1024).contains(&self.max_body_bytes),
            "sieve.max_body_bytes doit être compris entre 65536 et 16777216",
        )?;
        check(
            (256..=65_536).contains(&self.max_variable_bytes),
            "sieve.max_variable_bytes doit être compris entre 256 et 65536",
        )?;
        check(
            self.max_out_messages <= 10,
            "sieve.max_out_messages doit être compris entre 0 et 10",
        )?;
        check(
            self.cache_scripts <= 1_000_000,
            "sieve.cache_scripts doit être compris entre 0 et 1000000",
        )
    }

    fn run_limits(&self) -> RunLimits {
        RunLimits {
            max_instructions: self.max_instructions,
            max_memory_bytes: self.max_memory_bytes,
            deadline: self.deadline,
            max_body_bytes: self.max_body_bytes,
            max_variable_bytes: self.max_variable_bytes,
            max_out_messages: self.max_out_messages,
            max_redirects: MAX_REDIRECTS.min(self.max_out_messages),
            ..RunLimits::default()
        }
    }
}

/// Réglages des scripts d'une organisation lus à la remise.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct OrgLimits {
    /// Redirections au plus par message.
    pub max_redirects: usize,
    /// Délai minimal entre deux réponses d'absence à un même expéditeur, en secondes.
    pub vacation_min_seconds: u64,
    /// Durée au plus d'un identifiant de `duplicate`, en secondes.
    pub duplicate_max_seconds: u64,
}

/// Script compilé gardé par le nœud, avec ce que la remise lit du compte.
struct CachedScript {
    compiled: CompiledScript,
    account: AccountFacts,
}

/// Adresses du compte (relues après [`REFRESH`]).
#[derive(Clone)]
struct AccountFacts {
    addresses: Vec<String>,
    subaddress: bool,
    loaded: Instant,
}

/// Table bornée, plus ancien retiré d'abord.
struct Bounded<V> {
    entries: HashMap<(String, i64), V>,
    order: VecDeque<(String, i64)>,
    capacity: usize,
}

impl<V> Bounded<V> {
    fn new(capacity: usize) -> Self {
        Self {
            entries: HashMap::new(),
            order: VecDeque::new(),
            capacity,
        }
    }

    fn insert(&mut self, key: (String, i64), value: V) {
        if self.capacity == 0 {
            return;
        }
        if self.entries.insert(key.clone(), value).is_none() {
            self.order.push_back(key);
        }
        while self.entries.len() > self.capacity {
            match self.order.pop_front() {
                Some(oldest) => {
                    self.entries.remove(&oldest);
                }
                None => break,
            }
        }
    }
}

struct EngineInner {
    store: MailStore,
    hostname: String,
    compiler: Compiler,
    runtime: Runtime,
    /// Moteur des réponses d'absence (`[sieve]` borne les scripts des personnes, pas elles).
    absences: Runtime,
    settings: SieveSettings,
    memory: Option<MemoryBudget>,
    scripts: Mutex<Bounded<Arc<CachedScript>>>,
    includes: Mutex<Bounded<CompiledScript>>,
    tenants: Mutex<HashMap<String, (Instant, OrgLimits)>>,
    metrics: Arc<SieveMetrics>,
}

/// Moteur Sieve d'un nœud : compilateur, interprète, caches, mesures. Clonable : les clones
/// partagent caches et mesures.
#[derive(Clone)]
pub struct SieveEngine {
    inner: Arc<EngineInner>,
}

/// Ce qu'une exécution reçoit de la remise pour un compte.
pub(crate) struct AccountRun<'a> {
    /// Compte destinataire.
    pub account: &'a MailRecordId,
    /// Empreinte de la remise (réservation des identifiants vus).
    pub delivery_key: &'a str,
    /// Organisation du compte.
    pub tenant: &'a MailRecordId,
    /// Script actif rendu par la résolution.
    pub active: &'a ActiveSieve,
    /// Expéditeur de l'enveloppe (vide pour `<>`).
    pub envelope_from: &'a str,
    /// Adresse de `RCPT TO` d'origine (sous-adresse comprise).
    pub envelope_to: &'a str,
    /// Adresse inscrite qui a désigné le compte (secours sans adresse propre).
    pub address: &'a str,
    /// Message analysé par l'antivirus (sain).
    pub scanned: bool,
    /// Quarantaine DMARC : dossier « Junk » même pour une garde explicite.
    pub quarantine: bool,
    /// Dossier de la garde implicite « Junk » : quarantaine DMARC, ou message jugé indésirable
    /// par l'anti-spam (une garde explicite, choix de l'utilisateur, l'emporte sur ce verdict).
    pub junk: bool,
    /// Verdict de l'anti-spam remis à `spamtest`.
    pub spam: SpamVerdict,
}

/// Compile un script reçu d'une personne (UTF-8 exigé, `max` octets) ; rend son texte, sans copie,
/// et ce que la base en garde. Calcul à faire hors de la boucle asynchrone.
///
/// # Errors
///
/// Première erreur, avec sa ligne ; elle peut reprendre une partie du script : jamais journalisée.
pub(crate) fn check_script(
    profile: &Profile,
    script: Vec<u8>,
    max: usize,
) -> Result<(String, SieveSummary), ScriptError> {
    let text = String::from_utf8(script).map_err(|_| ScriptError::NotUtf8)?;
    let limits = CompileLimits {
        max_script_bytes: max,
        ..CompileLimits::default()
    };
    let compiled = Compiler::new(profile, limits)
        .compile(text.as_bytes())
        .map_err(ScriptError::Compile)?;
    let summary = compiled.summary();
    Ok((
        text,
        SieveSummary {
            requires: summary.requires,
            redirect: summary.redirect,
            redirect_dynamic: summary.redirect_dynamic,
            vacation: summary.vacation,
            reject: summary.reject,
            editheader: summary.editheader,
            include: summary.include,
        },
    ))
}

/// Refus de [`check_script`], montré à la personne.
#[derive(Debug, thiserror::Error)]
pub(crate) enum ScriptError {
    /// Texte qui n'est pas de l'UTF-8.
    #[error("Script is not valid UTF-8.")]
    NotUtf8,
    /// Script faux.
    #[error("{0}")]
    Compile(CompileError),
}

/// Issue de l'exécution du script d'un compte.
pub(crate) struct ScriptRun {
    /// Remise décidée.
    pub plan: FilterPlan,
    /// Messages produits par le script (désignés par `MessageRef::Produced`).
    pub messages: Vec<Vec<u8>>,
    /// Identifiants vus à noter dans la transaction de l'inscription, avec leur nature (celui
    /// d'une réponse d'absence non envoyée est retiré).
    pub seen: Vec<(SeenKind, SieveSeen)>,
    /// Le script a répondu à l'expéditeur, ou déjà dans la période : l'absence du compte se tait.
    pub answered: bool,
    /// Adresses du compte (la première est son adresse d'envoi).
    pub addresses: Vec<String>,
    /// Réglages de l'organisation.
    pub limits: OrgLimits,
}

/// Pas d'une exécution rejouée.
enum Drive {
    Finished(Outcome),
    Pending(Request),
}

impl SieveEngine {
    /// Moteur sur la session système de l'hôte (`store`), au nom du nœud `hostname`
    /// (`smtp.hostname` : `environment "host"`, `Message-ID` des réponses d'absence).
    pub fn new(
        store: MailStore,
        settings: SieveSettings,
        hostname: &str,
    ) -> Result<Self, MailError> {
        settings.validate().map_err(MailError::Unavailable)?;
        let profile = Profile::lyxal();
        let compile_limits = CompileLimits {
            max_string_bytes: settings.max_variable_bytes.max(4_096),
            ..CompileLimits::default()
        };
        Ok(Self {
            inner: Arc::new(EngineInner {
                compiler: Compiler::new(&profile, compile_limits),
                runtime: Runtime::new(&profile, settings.run_limits(), hostname),
                absences: absence::engine(RunLimits::default(), hostname),
                scripts: Mutex::new(Bounded::new(settings.cache_scripts)),
                includes: Mutex::new(Bounded::new(settings.cache_scripts)),
                tenants: Mutex::new(HashMap::new()),
                metrics: Arc::new(SieveMetrics::default()),
                memory: None,
                hostname: hostname.to_string(),
                settings,
                store,
            }),
        })
    }

    /// Réserve l'arène de chaque exécution sur ce budget (classe « réception ») ; un budget
    /// épuisé fait refuser la remise pour un temps (`MAIL_CONTENT_UNAVAILABLE`).
    pub fn with_memory(self, budget: MemoryBudget) -> Self {
        let inner = match Arc::try_unwrap(self.inner) {
            Ok(mut inner) => {
                inner.memory = Some(budget);
                inner
            }
            Err(shared) => EngineInner {
                store: shared.store.clone(),
                hostname: shared.hostname.clone(),
                compiler: shared.compiler.clone(),
                runtime: shared.runtime.clone(),
                absences: shared.absences.clone(),
                settings: shared.settings,
                memory: Some(budget),
                scripts: Mutex::new(Bounded::new(shared.settings.cache_scripts)),
                includes: Mutex::new(Bounded::new(shared.settings.cache_scripts)),
                tenants: Mutex::new(HashMap::new()),
                metrics: shared.metrics.clone(),
            },
        };
        Self {
            inner: Arc::new(inner),
        }
    }

    /// Mesures du moteur.
    pub fn metrics(&self) -> Arc<SieveMetrics> {
        self.inner.metrics.clone()
    }

    /// Mesures du moteur, empruntées.
    pub(crate) fn counters(&self) -> &SieveMetrics {
        &self.inner.metrics
    }

    /// Session système de l'hôte (mise en file des envois du script).
    pub(crate) fn store(&self) -> &MailStore {
        &self.inner.store
    }

    /// Nom du nœud (`smtp.hostname`).
    pub(crate) fn hostname(&self) -> &str {
        &self.inner.hostname
    }

    /// Exécute le script actif d'un compte sur `message` (lu par `parse_message`) ; `None` :
    /// remise sans filtre (script supprimé ou cassé entre la résolution et la remise). Une
    /// panne de la base est rendue : la remise est refusée pour un temps, l'expéditeur
    /// réessaie (idempotence de la remise).
    pub(crate) async fn run(
        &self,
        run: &AccountRun<'_>,
        message: &Message<'_>,
    ) -> MailResult<Option<ScriptRun>> {
        let Some(script) = self.script(run).await? else {
            return Ok(None);
        };
        let limits = self.limits(run.tenant).await?;
        let _memory = match &self.inner.memory {
            Some(budget) => {
                let bytes = self.inner.settings.max_memory_bytes as u64;
                let mut reservation = budget.reservation(MemoryClass::Inbound, bytes);
                if reservation.try_reserve_within_limit(bytes).is_err() {
                    return Err(MailError::Unavailable(
                        "mémoire des filtres épuisée".to_string(),
                    ));
                }
                Some(reservation)
            }
            None => None,
        };
        let account_address = script
            .account
            .addresses
            .first()
            .map_or(run.address, String::as_str);
        let domain = account_address
            .rsplit_once('@')
            .map_or("", |(_, domain)| domain);
        let now = unix_now();
        let params = ExecutionParams {
            envelope_from: run.envelope_from,
            envelope_to: run.envelope_to,
            account_address,
            account_name: "",
            domain,
            subaddress: script.account.subaddress,
            spam: run.spam,
            virus: if run.scanned {
                VirusVerdict::Clean
            } else {
                VirusVerdict::Unknown
            },
            now,
        };
        let started = Instant::now();
        let mut arena = Arena::new();
        let mut answers: Vec<(Request, Input)> = Vec::new();
        let mut mailboxes: Option<Vec<SieveMailbox>> = None;
        let outcome = loop {
            match self.drive(
                &self.inner.runtime,
                &script.compiled,
                message,
                &mut arena,
                &params,
                &answers,
            ) {
                Drive::Finished(outcome) => break outcome,
                Drive::Pending(_) if answers.len() >= MAX_REQUESTS => {
                    break keep_only(RunError::AwaitingInput)
                }
                Drive::Pending(request) => {
                    self.inner.metrics.request();
                    let input = self.answer(run, &request, &limits, &mut mailboxes).await?;
                    answers.push((request, input));
                }
            }
        };
        let micros = u64::try_from(started.elapsed().as_micros()).unwrap_or(u64::MAX);
        self.inner
            .metrics
            .executed(outcome.instructions, micros, outcome.error.as_ref());
        let seen = if outcome.error.is_none() {
            self.seen(&answers, &limits)
        } else {
            Vec::new()
        };
        let answered = outcome.error.is_none()
            && answers.iter().any(|(request, _)| {
                matches!(
                    request,
                    Request::Seen {
                        kind: SeenKind::Vacation,
                        ..
                    }
                )
            });
        Ok(Some(ScriptRun {
            answered,
            plan: FilterPlan::from_outcome(&outcome, run.quarantine, run.junk),
            messages: outcome.messages,
            seen,
            addresses: script.account.addresses.clone(),
            limits,
        }))
    }

    /// Exécution depuis le début, réponses connues remises dans l'ordre des demandes.
    fn drive(
        &self,
        runtime: &Runtime,
        script: &CompiledScript,
        message: &Message<'_>,
        arena: &mut Arena,
        params: &ExecutionParams<'_>,
        answers: &[(Request, Input)],
    ) -> Drive {
        let mut execution = Execution::new(runtime, script, message, arena, params.clone());
        let mut used = 0;
        loop {
            match execution.step() {
                Step::Finished(outcome) => return Drive::Finished(outcome),
                Step::Pending(request) => match answers.get(used) {
                    Some((asked, input)) if *asked == request => {
                        used += 1;
                        execution.resume(input.clone());
                    }
                    // Le script ne refait pas les mêmes demandes : garde implicite
                    Some(_) => return Drive::Finished(keep_only(RunError::AwaitingInput)),
                    None => return Drive::Pending(request),
                },
            }
        }
    }

    /// Réponse de la base à une demande de l'interprète.
    async fn answer(
        &self,
        run: &AccountRun<'_>,
        request: &Request,
        limits: &OrgLimits,
        mailboxes: &mut Option<Vec<SieveMailbox>>,
    ) -> MailResult<Input> {
        match request {
            Request::Include { name } => Ok(Input::Script(self.include(run, name).await?)),
            Request::MailboxExists {
                mailboxes: names,
                special_use,
            } => {
                if mailboxes.is_none() {
                    let prepared = self
                        .inner
                        .store
                        .sieve_prepare(SievePrepareParams {
                            account: run.account.to_sql(),
                            script: run.active.script.to_sql(),
                            version: run.active.version,
                            content: Some(false),
                            mailboxes: Some(true),
                        })
                        .await?;
                    *mailboxes = Some(prepared.mailboxes.unwrap_or_default());
                }
                let known = mailboxes.as_deref().unwrap_or_default();
                Ok(Input::Bool(mailboxes_exist(known, names, special_use)))
            }
            Request::Seen {
                kind,
                id,
                expiry_seconds,
                ..
            } => {
                let entry = SieveSeen {
                    hash: seen_hash(*kind, id),
                    expires_at: seen_expiry(*kind, *expiry_seconds, limits),
                };
                let seen = self.claim(run.account, run.delivery_key, entry).await?;
                if seen && *kind == SeenKind::Vacation {
                    self.inner.metrics.vacation(Some(SkipReason::Period));
                }
                Ok(Input::Bool(seen))
            }
        }
    }

    /// Réserve un identifiant vu pour cette remise ; vrai s'il l'était déjà. Une remise
    /// simultanée, sur ce nœud ou un autre, le voit alors déjà vu.
    async fn claim(
        &self,
        account: &MailRecordId,
        delivery_key: &str,
        entry: SieveSeen,
    ) -> MailResult<bool> {
        let params = SieveSeenClaimParams {
            account: account.to_sql(),
            delivery_key: delivery_key.to_string(),
            hash: entry.hash,
            expires_at: entry.expires_at,
        };
        let claim = CLAIM_REPLAY
            .run(|| self.inner.store.sieve_seen_claim(params.clone()))
            .await?;
        Ok(claim.seen)
    }

    /// Script personnel inclus (`include :personal`), compilé et gardé par version ; absent,
    /// invisible ou qui ne compile pas : `None` (l'exécution s'arrête, garde implicite).
    async fn include(
        &self,
        run: &AccountRun<'_>,
        name: &str,
    ) -> MailResult<Option<CompiledScript>> {
        let found = self
            .inner
            .store
            .sieve_script_get(SieveScriptGetParams {
                script: None,
                account: Some(run.account.to_sql()),
                name: Some(name.to_string()),
            })
            .await;
        let script = match found {
            Ok(script) => script,
            Err(error) if is_business(&error) => return Ok(None),
            Err(error) => return Err(error.into()),
        };
        let key = (script.script.to_sql(), script.version);
        if let Some(compiled) = self.includes().entries.get(&key) {
            return Ok(Some(compiled.clone()));
        }
        match self.inner.compiler.compile(script.content.as_bytes()) {
            Ok(compiled) => {
                self.includes().insert(key, compiled.clone());
                Ok(Some(compiled))
            }
            Err(_) => {
                self.inner.metrics.broken();
                Ok(None)
            }
        }
    }

    /// Script compilé du compte, du cache ou relu ; `None` : supprimé ou cassé depuis la
    /// résolution.
    async fn script(&self, run: &AccountRun<'_>) -> MailResult<Option<Arc<CachedScript>>> {
        let key = (run.active.script.to_sql(), run.active.version);
        let cached = self.scripts().entries.get(&key).cloned();
        if let Some(cached) = &cached {
            if cached.account.loaded.elapsed() < REFRESH {
                self.inner.metrics.cache(true);
                return Ok(Some(cached.clone()));
            }
        }
        self.inner.metrics.cache(cached.is_some());
        let prepared = self
            .inner
            .store
            .sieve_prepare(SievePrepareParams {
                account: run.account.to_sql(),
                script: key.0.clone(),
                version: key.1,
                content: Some(cached.is_none()),
                mailboxes: Some(false),
            })
            .await;
        let prepared = match prepared {
            Ok(prepared) => prepared,
            // Script supprimé ou désactivé entre la résolution et la remise
            Err(error) if is_business(&error) => return Ok(None),
            Err(error) => return Err(error.into()),
        };
        if prepared.broken {
            return Ok(None);
        }
        let account = AccountFacts {
            addresses: prepared.addresses,
            subaddress: prepared.separator.as_deref() == Some("+"),
            loaded: Instant::now(),
        };
        let version = prepared.version;
        let compiled = match (prepared.content, cached) {
            (Some(content), _) => match self.inner.compiler.compile(content.as_bytes()) {
                Ok(compiled) => compiled,
                Err(_) => {
                    self.inner.metrics.broken();
                    tracing::warn!("script Sieve actif qui ne compile plus : remise sans filtre, script noté cassé");
                    self.inner
                        .store
                        .sieve_script_broken(SieveBrokenParams {
                            script: key.0.clone(),
                            version,
                        })
                        .await?;
                    return Ok(None);
                }
            },
            (None, Some(cached)) => cached.compiled.clone(),
            (None, None) => return Ok(None),
        };
        let entry = Arc::new(CachedScript { compiled, account });
        let mut scripts = self.scripts();
        scripts.insert((key.0, version), entry.clone());
        self.inner.metrics.cached(scripts.entries.len());
        Ok(Some(entry))
    }

    /// Réglages des scripts de l'organisation, gardés une minute.
    async fn limits(&self, tenant: &MailRecordId) -> MailResult<OrgLimits> {
        let key = tenant.to_sql();
        if let Some((loaded, limits)) = self.tenants().get(&key) {
            if loaded.elapsed() < REFRESH {
                return Ok(*limits);
            }
        }
        let view = self
            .inner
            .store
            .settings_get(SettingsGetParams {
                tenant: Some(key.clone()),
            })
            .await?;
        let effective = view.effective;
        let limits = OrgLimits {
            max_redirects: usize::try_from(effective.sieve_max_redirects).unwrap_or(0),
            vacation_min_seconds: u64::try_from(effective.sieve_vacation_min_seconds)
                .unwrap_or(86_400),
            duplicate_max_seconds: u64::try_from(effective.sieve_duplicate_max_seconds)
                .unwrap_or(604_800),
        };
        let mut tenants = self.tenants();
        if tenants.len() >= KNOWN_TENANTS {
            tenants.clear();
        }
        tenants.insert(key, (Instant::now(), limits));
        Ok(limits)
    }

    /// Identifiants vus à noter : non vus, ou `:last` ; durée bornée par l'organisation.
    fn seen(&self, answers: &[(Request, Input)], limits: &OrgLimits) -> Vec<(SeenKind, SieveSeen)> {
        let mut seen: Vec<(SeenKind, SieveSeen)> = Vec::new();
        let mut dropped = 0;
        for (request, input) in answers {
            let (
                Request::Seen {
                    kind,
                    id,
                    expiry_seconds,
                    last,
                },
                Input::Bool(found),
            ) = (request, input)
            else {
                continue;
            };
            if *found && !*last {
                continue;
            }
            let hash = seen_hash(*kind, id);
            if seen.iter().any(|(_, known)| known.hash == hash) {
                continue;
            }
            if seen.len() >= MAX_SEEN {
                dropped += 1;
                continue;
            }
            seen.push((
                *kind,
                SieveSeen {
                    hash,
                    expires_at: seen_expiry(*kind, *expiry_seconds, limits),
                },
            ));
        }
        if dropped > 0 {
            self.inner.metrics.seen_truncated(dropped);
        }
        seen
    }

    fn scripts(&self) -> std::sync::MutexGuard<'_, Bounded<Arc<CachedScript>>> {
        self.inner
            .scripts
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    fn includes(&self) -> std::sync::MutexGuard<'_, Bounded<CompiledScript>> {
        self.inner
            .includes
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    fn tenants(&self) -> std::sync::MutexGuard<'_, HashMap<String, (Instant, OrgLimits)>> {
        self.inner
            .tenants
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }
}

/// Heure du système en secondes depuis l'époque Unix.
fn unix_now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| i64::try_from(elapsed.as_secs()).unwrap_or(0))
}

/// Échéance d'un identifiant vu : durée demandée relevée au minimum de l'organisation pour une
/// réponse d'absence, plafonnée pour `duplicate`, de 1 s à 31 jours.
fn seen_expiry(kind: SeenKind, expiry_seconds: u64, limits: &OrgLimits) -> MailDatetime {
    let seconds = match kind {
        SeenKind::Vacation => expiry_seconds.max(limits.vacation_min_seconds),
        SeenKind::Duplicate => expiry_seconds.min(limits.duplicate_max_seconds),
    }
    .clamp(1, MAX_SEEN_SECONDS);
    let expires = unix_now().saturating_add(i64::try_from(seconds).unwrap_or(i64::MAX));
    MailDatetime::from_timestamp(expires, 0).unwrap_or_default()
}

/// Issue d'une exécution arrêtée : garde implicite seule.
fn keep_only(error: RunError) -> Outcome {
    Outcome {
        actions: vec![Action::Keep {
            flags: Vec::new(),
            message: MessageRef::Original,
            explicit: false,
        }],
        messages: Vec::new(),
        error: Some(error),
        instructions: 0,
    }
}

fn is_business(error: &LyxalSurrealError) -> bool {
    matches!(error, LyxalSurrealError::Call(LyxalCallError::Business(_)))
}

/// Empreinte d'un identifiant vu : BLAKE3 de sa nature et de son texte, 32 chiffres
/// hexadécimaux ; le compte est dans l'identifiant de la fiche.
pub(crate) fn seen_hash(kind: SeenKind, id: &str) -> String {
    let tag = match kind {
        SeenKind::Duplicate => "duplicate",
        SeenKind::Vacation => "vacation",
    };
    let mut hex = lyxal_crypto::blake3_hex(format!("{tag}\0{id}").as_bytes());
    hex.truncate(32);
    hex
}

/// Vrai si tous les dossiers nommés existent et portent les rôles demandés ; sans dossier
/// nommé : chaque rôle est porté par un dossier du compte (`specialuse_exists`, RFC 8579).
fn mailboxes_exist(known: &[SieveMailbox], names: &[MailboxName], roles: &[String]) -> bool {
    let wanted: Vec<String> = roles
        .iter()
        .map(|role| role.trim_start_matches('\\').to_ascii_lowercase())
        .collect();
    let has_roles = |mailbox: &SieveMailbox| {
        wanted
            .iter()
            .all(|role| mailbox.role.as_deref() == Some(role.as_str()))
    };
    if names.is_empty() {
        return wanted.iter().all(|role| {
            known
                .iter()
                .any(|mailbox| mailbox.role.as_deref() == Some(role.as_str()))
        });
    }
    names.iter().all(|name| {
        known.iter().any(|mailbox| {
            let matches = match name {
                MailboxName::Path(path) => {
                    mailbox.path == *path
                        || (path.eq_ignore_ascii_case("inbox")
                            && mailbox.role.as_deref() == Some("inbox"))
                }
                MailboxName::Id(id) => record_key(&mailbox.id) == *id,
            };
            matches && has_roles(mailbox)
        })
    })
}

/// Clé d'un identifiant (`mail_mailbox:<clé>` → `<clé>`), comme l'`OBJECTID` d'IMAP.
fn record_key(id: &MailRecordId) -> String {
    let text = id.to_sql();
    match text.split_once(':') {
        Some((_, key)) => key
            .trim_start_matches('⟨')
            .trim_end_matches('⟩')
            .trim_matches('`')
            .to_string(),
        None => text,
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    fn mailbox(key: &str, path: &str, role: Option<&str>) -> SieveMailbox {
        SieveMailbox {
            id: MailRecordId::new("mail_mailbox", key),
            path: path.to_string(),
            role: role.map(str::to_string),
        }
    }

    #[test]
    fn mailbox_existence_follows_paths_ids_and_roles() {
        let known = vec![
            mailbox("m1", "INBOX", Some("inbox")),
            mailbox("m2", "Junk", Some("junk")),
            mailbox("m3", "Projets/2026", None),
        ];
        let path = |p: &str| MailboxName::Path(p.to_string());
        assert!(mailboxes_exist(&known, &[path("Projets/2026")], &[]));
        assert!(mailboxes_exist(&known, &[path("inbox")], &[]));
        assert!(!mailboxes_exist(&known, &[path("Projets")], &[]));
        assert!(mailboxes_exist(
            &known,
            &[MailboxName::Id("m3".into())],
            &[]
        ));
        assert!(mailboxes_exist(&known, &[path("Junk")], &["\\Junk".into()]));
        assert!(!mailboxes_exist(
            &known,
            &[path("INBOX")],
            &["\\Junk".into()]
        ));
        assert!(mailboxes_exist(&known, &[], &["\\Junk".into()]));
        assert!(!mailboxes_exist(&known, &[], &["\\Archive".into()]));
    }

    #[test]
    fn seen_hashes_separate_kinds_and_have_32_digits() {
        let duplicate = seen_hash(SeenKind::Duplicate, "id-1");
        let vacation = seen_hash(SeenKind::Vacation, "id-1");
        assert_eq!(duplicate.len(), 32);
        assert!(duplicate.bytes().all(|b| b.is_ascii_hexdigit()));
        assert_ne!(duplicate, vacation);
    }

    #[test]
    fn settings_are_bounded() {
        assert!(SieveSettings::default().validate().is_ok());
        let wrong = SieveSettings {
            max_instructions: 10,
            ..SieveSettings::default()
        };
        assert!(wrong.validate().unwrap_err().contains("max_instructions"));
        let wrong = SieveSettings {
            deadline: Duration::from_secs(10),
            ..SieveSettings::default()
        };
        assert!(wrong.validate().unwrap_err().contains("deadline_ms"));
    }

    #[test]
    fn the_bounded_table_drops_the_oldest() {
        let mut table = Bounded::new(2);
        table.insert(("a".into(), 1), 1);
        table.insert(("b".into(), 1), 2);
        table.insert(("c".into(), 1), 3);
        assert!(!table.entries.contains_key(&("a".to_string(), 1)));
        assert_eq!(table.entries.len(), 2);
        let mut none = Bounded::new(0);
        none.insert(("a".into(), 1), 1);
        assert!(none.entries.is_empty());
    }
}
