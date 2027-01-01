// SPDX-License-Identifier: AGPL-3.0-only

//! Notifications application fermée (RFC 8620 §7.2) : des `StateChange` chiffrés (RFC 8291) remis
//! au service push de l'appareil, signés par la clé VAPID de l'installation (RFC 8292).
//!
//! * Les abonnements sont rangés et réservés en SurrealQL (`fn::mail_push_*`) ; [`PushWorker`]
//!   envoie, entre deux transactions, sur chaque nœud. Une réservation (bail et génération) suffit
//!   à ce qu'un seul nœud envoie.
//! * Les numéros annoncés sont comparés à ceux du compte : un arrêt, une requête `LIVE` coupée ou
//!   un envoi manqué se rattrapent d'eux-mêmes, et un doublon est sans effet.
//! * Avant la preuve de l'adresse, une seule requête part : le code, à la création, jamais refaite.
//! * L'adresse d'un appareil suffit pour lui écrire : scellée en base, elle n'est dans aucun
//!   journal, aucune mesure ni aucune erreur, hôte compris.
//!
//! Les méthodes JMAP sont dans [`crate::jmap`].

mod revoked;
mod sender;
mod services;
mod vapid;
mod worker;

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use lyxal_crypto::{CryptoEngine, CryptoError, EncryptedEnvelope, KeyResolver};
use lyxal_crypto::{SecretBytes, SecretContext};
use lyxal_jmap::push::{PushKeys, PushVerification};
use lyxal_jmap::types::Id;
use lyxal_outbound::{OutboundClient, OutboundError};
use lyxal_secrets::{SecretsClient, SecretsStore};
use rand_core::{OsRng, RngCore};
use serde::{Deserialize, Serialize};
use surrealdb::types::RecordIdKey;
use tokio::sync::mpsc::{self, OwnedPermit};
use tokio::sync::Mutex;
use zeroize::Zeroizing;

use crate::changes::ChangeHub;
use crate::error::{MailError, MailResult};
use crate::models::MailRecordId;
use crate::store::MailStore;
use crate::MODULE_ID;

pub use revoked::{
    AppPasswordRevokedConsumer, APP_PASSWORD_REVOKED_HANDLER, APP_PASSWORD_REVOKED_SUBSCRIPTION,
};
use sender::Letter;
use services::Services;
use vapid::VapidKeys;
pub use vapid::VAPID_PATH;
pub use worker::PushWorker;

/// Codes en attente d'envoi ; au-delà, une création est refusée et le logiciel recommence.
const WAITING_CODES: usize = 256;
const USER_AGENT: &str = "lyxal-mail";
/// Taille du code, en octets.
const CODE_BYTES: usize = 32;

/// Rythmes de l'envoi (constantes du plan, réglables pour les essais).
#[derive(Debug, Clone)]
pub struct PushSettings {
    /// Balayage des abonnements et contrôle de la clé VAPID (1 min).
    pub sweep_interval: Duration,
    /// Lecture d'une page du balayage ; au-delà, la base est injoignable (30 s).
    pub page_timeout: Duration,
    /// Attente qui réunit les changements d'un même moment (100 ms).
    pub grouping: Duration,
    /// Attente entre deux essais d'un service push suspendu (1 min).
    pub service_retry: Duration,
}

impl Default for PushSettings {
    fn default() -> Self {
        Self {
            sweep_interval: Duration::from_secs(60),
            page_timeout: Duration::from_secs(30),
            grouping: Duration::from_millis(100),
            service_retry: Duration::from_secs(60),
        }
    }
}

/// Ce qui envoie : client HTTP sortant, et rythmes.
pub struct PushTransport {
    /// Client HTTP sortant.
    pub client: OutboundClient,
    /// Rythmes.
    pub settings: PushSettings,
}

impl PushTransport {
    /// Transport de production : adresses publiques seulement, TLS vérifié.
    ///
    /// # Errors
    ///
    /// Configuration TLS impossible.
    pub fn new() -> Result<Self, OutboundError> {
        Ok(Self {
            client: OutboundClient::new(USER_AGENT, PushService::http_settings())?,
            settings: PushSettings::default(),
        })
    }
}

/// Ce que l'hôte remet à [`PushService`].
pub struct PushParts {
    /// Session système.
    pub store: MailStore,
    /// Changements des comptes.
    pub hub: ChangeHub,
    /// Coffre-fort, pour la clé VAPID.
    pub secrets: SecretsClient,
    /// Fiches du coffre-fort.
    pub secrets_store: SecretsStore,
    /// Contact de l'exploitant, donné aux services push (`mailto:` ou `https:`).
    pub contact: String,
    /// Services push ajoutés aux services connus (noms d'hôte exacts).
    pub hosts: Vec<String>,
    /// Le nœud sert l'absence et les scripts.
    pub filters: bool,
    /// Envoi.
    pub transport: PushTransport,
}

/// Enveloppe des adresses : la clé applicative de l'hôte, quel que soit son fournisseur.
trait Envelopes: Send + Sync {
    fn seal(&self, secret: &SecretBytes, context: &SecretContext) -> Result<String, CryptoError>;
    fn open(&self, sealed: &str, context: &SecretContext) -> Result<SecretBytes, CryptoError>;
}

impl<R: KeyResolver> Envelopes for CryptoEngine<R> {
    fn seal(&self, secret: &SecretBytes, context: &SecretContext) -> Result<String, CryptoError> {
        Ok(CryptoEngine::seal(self, secret, context)?.encode())
    }

    fn open(&self, sealed: &str, context: &SecretContext) -> Result<SecretBytes, CryptoError> {
        CryptoEngine::open(self, &EncryptedEnvelope::parse(sealed)?, context)
    }
}

/// Adresse et clés d'un appareil.
pub(crate) struct Target {
    pub(crate) url: Zeroizing<String>,
    pub(crate) keys: PushKeys,
}

/// Forme scellée d'un [`Target`].
#[derive(Serialize, Deserialize)]
struct SealedTarget {
    url: Zeroizing<String>,
    p256dh: String,
    auth: Zeroizing<String>,
}

/// Mesures du nœud, sans adresse, hôte ni compte.
#[derive(Default)]
struct PushMetrics {
    codes: AtomicU64,
    accepted: AtomicU64,
    busy: AtomicU64,
    refused: AtomicU64,
    held_back: AtomicU64,
    removed: AtomicU64,
    failures: AtomicU64,
}

fn count(counter: &AtomicU64) {
    counter.fetch_add(1, Ordering::Relaxed);
}

struct Inner {
    store: MailStore,
    hub: ChangeHub,
    vapid: VapidKeys,
    envelopes: Arc<dyn Envelopes>,
    client: OutboundClient,
    contact: String,
    filters: bool,
    services: Services,
    settings: PushSettings,
    codes: mpsc::Sender<Letter>,
    /// Pris par le worker, rendu à son arrêt.
    waiting: Mutex<mpsc::Receiver<Letter>>,
    metrics: PushMetrics,
}

/// Notifications application fermée du nœud. Clonable : les clones partagent l'état.
#[derive(Clone)]
pub struct PushService(Arc<Inner>);

/// Ce qu'une création doit ranger et envoyer.
pub(crate) struct Draft {
    pub(crate) id: Id,
    pub(crate) target: String,
    pub(crate) vapid_key: String,
    pub(crate) vapid_version: i64,
    pub(crate) code: String,
    letter: Letter,
    place: OwnedPermit<Letter>,
}

impl Draft {
    /// Remet le code au worker, qui l'envoie une fois. À appeler une fois l'abonnement rangé.
    pub(crate) fn send_code(self) {
        self.place.send(self.letter);
    }
}

/// Pourquoi un abonnement ne peut être préparé.
pub(crate) enum DraftError {
    /// Adresse d'aucun service push permis.
    Url,
    /// Clés de l'appareil inutilisables.
    Keys,
    /// Réessayer plus tard.
    Busy,
}

fn locked(_: CryptoError) -> MailError {
    MailError::Unavailable("clé applicative (adresse d'un appareil)".into())
}

fn tenant_key(tenant: &MailRecordId) -> MailResult<&str> {
    match &tenant.key {
        RecordIdKey::String(key) => Ok(key),
        _ => Err(MailError::Unavailable(
            "organisation d'un abonnement".into(),
        )),
    }
}

impl PushService {
    /// Service sur ce que l'hôte lui remet ; `crypto` : clé applicative, la même sur tous les
    /// nœuds.
    pub fn new<R: KeyResolver + 'static>(parts: PushParts, crypto: Arc<CryptoEngine<R>>) -> Self {
        let settings = parts.transport.settings;
        let (codes, waiting) = mpsc::channel(WAITING_CODES);
        Self(Arc::new(Inner {
            store: parts.store,
            hub: parts.hub,
            vapid: VapidKeys::new(parts.secrets, parts.secrets_store),
            envelopes: crypto,
            client: parts.transport.client,
            contact: parts.contact,
            filters: parts.filters,
            services: Services::new(&parts.hosts, settings.service_retry),
            settings,
            codes,
            waiting: Mutex::new(waiting),
            metrics: PushMetrics::default(),
        }))
    }

    /// Clé publique à annoncer (RFC 9749 §3) ; `None` tant qu'elle n'a pas été lue.
    pub(crate) fn public_key(&self) -> Option<String> {
        self.0.vapid.held().map(|key| key.public.clone())
    }

    /// Prépare un abonnement : adresse contrôlée et scellée, code tiré et chiffré pour l'appareil.
    /// Rien n'est rangé ni envoyé.
    pub(crate) fn draft(
        &self,
        tenant: &MailRecordId,
        url: String,
        keys: PushKeys,
    ) -> Result<Draft, DraftError> {
        let url = Zeroizing::new(url);
        self.0.services.find(&url).map_err(|_| DraftError::Url)?;
        let key = self.0.vapid.held().ok_or(DraftError::Busy)?;
        let place = self
            .0
            .codes
            .clone()
            .try_reserve_owned()
            .map_err(|_| DraftError::Busy)?;
        let id = crate::dkim::ReturnToken::generate().map_err(|_| DraftError::Busy)?;
        let id = Id::new(id.as_str()).ok_or(DraftError::Busy)?;
        let mut code = [0; CODE_BYTES];
        OsRng
            .try_fill_bytes(&mut code)
            .map_err(|_| DraftError::Busy)?;
        let code = URL_SAFE_NO_PAD.encode(code);
        let verification = PushVerification {
            push_subscription_id: id.clone(),
            verification_code: code.clone(),
        };
        let text = serde_json::to_vec(&verification).map_err(|_| DraftError::Busy)?;
        let target = Target { url, keys };
        let letter = Letter::seal(&target, &text, true).map_err(|_| DraftError::Keys)?;
        let sealed = self
            .seal(tenant, id.as_str(), &target)
            .map_err(|_| DraftError::Busy)?;
        Ok(Draft {
            id,
            target: sealed,
            vapid_key: key.public.clone(),
            vapid_version: key.version,
            code,
            letter,
            place,
        })
    }

    /// Un abonnement vient d'être prouvé : son compte est suivi, sans attendre le balayage.
    pub(crate) fn verified(&self, account: &MailRecordId) {
        self.0.hub.push_follow(account);
    }

    fn context(tenant: &MailRecordId, id: &str) -> MailResult<SecretContext> {
        let tenant = tenant_key(tenant)?;
        let resource = "mail_push_subscription";
        SecretContext::with_tenant(tenant, MODULE_ID, resource, id, "target").map_err(locked)
    }

    fn seal(&self, tenant: &MailRecordId, id: &str, target: &Target) -> MailResult<String> {
        let unreadable = |_| MailError::Unavailable("adresse d'un appareil".into());
        let text = serde_json::to_vec(&SealedTarget {
            url: target.url.clone(),
            p256dh: URL_SAFE_NO_PAD.encode(target.keys.p256dh),
            auth: Zeroizing::new(URL_SAFE_NO_PAD.encode(target.keys.auth)),
        });
        let secret = SecretBytes::new(text.map_err(unreadable)?).map_err(locked)?;
        let context = Self::context(tenant, id)?;
        self.0.envelopes.seal(&secret, &context).map_err(locked)
    }

    fn open(&self, tenant: &MailRecordId, id: &str, sealed: &str) -> MailResult<Target> {
        let unreadable = || MailError::Unavailable("adresse d'un appareil illisible".into());
        let context = Self::context(tenant, id)?;
        let opened = self.0.envelopes.open(sealed, &context).map_err(locked)?;
        let target: SealedTarget =
            serde_json::from_slice(opened.expose_secret()).map_err(|_| unreadable())?;
        let decode = |text: &str| URL_SAFE_NO_PAD.decode(text).map_err(|_| unreadable());
        let keys = PushKeys {
            p256dh: decode(&target.p256dh)?
                .try_into()
                .map_err(|_| unreadable())?,
            auth: decode(&target.auth)?.try_into().map_err(|_| unreadable())?,
        };
        Ok(Target {
            url: target.url,
            keys,
        })
    }

    /// Ce qui ne va pas, pour la sonde du module.
    pub(crate) fn problem(&self) -> Option<String> {
        if self.0.vapid.held().is_none() {
            return Some(format!(
                "notifications JMAP : clé VAPID illisible dans le coffre-fort ({VAPID_PATH}), aucun envoi"
            ));
        }
        let suspended = self.0.services.suspended();
        (suspended > 0).then(|| {
            format!("notifications JMAP : {suspended} service(s) push refusent ou ne répondent plus, envois suspendus (clé VAPID, [jmap] push_contact, réseau)")
        })
    }

    /// Mesures du nœud, sans adresse, hôte ni compte.
    pub fn snapshot(&self) -> BTreeMap<String, u64> {
        let metrics = &self.0.metrics;
        let counted = [
            ("codes_sent", &metrics.codes),
            ("accepted", &metrics.accepted),
            ("busy", &metrics.busy),
            ("refused", &metrics.refused),
            ("held_back", &metrics.held_back),
            ("removed", &metrics.removed),
            ("failures", &metrics.failures),
        ];
        let counted = counted.map(|(name, value)| (name.to_owned(), value.load(Ordering::Relaxed)));
        let mut snapshot = BTreeMap::from(counted);
        let gauge = |value| u64::try_from(value).unwrap_or(u64::MAX);
        let suspended = self.0.services.suspended();
        snapshot.insert("services_suspended".to_owned(), gauge(suspended));
        let followed = self.0.hub.push_followed();
        snapshot.insert("accounts".to_owned(), gauge(followed));
        snapshot
    }
}
