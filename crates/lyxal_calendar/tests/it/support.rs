// SPDX-License-Identifier: AGPL-3.0-only

//! Base embarquée et modules installés comme chez l'hôte ; sessions de personnes signées par une
//! méthode d'accès d'essai.

use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use futures::TryStreamExt;
use lyxal_calendar::{
    sealed_texts, CalendarDav, CalendarMaintenance, CalendarPerson, CalendarReminderWorker,
    CalendarScheduleWorker, CalendarStore, InvitationMail, ScheduleSignal, MODULE_ID,
};
use lyxal_crypto::{
    hmac::sign_hmac_sha256, CryptoEngine, EncryptedEnvelope, EncryptionKey, HmacKey, KeyId,
    KeyRingBuilder, KeyUse, ResolvedKey, SecretBytes, SecretContext, StaticKeyResolver,
};
use lyxal_dav::webdav::{
    DavBody, DavContext, DavEngine, DavHeaders, DavLimits, DavMemory, DavMethod, DavStore,
    ResourcePath,
};
use lyxal_i18n::{I18nStore, Translator};
use lyxal_mail::{
    models::{AccountCreateParams, DomainCreateParams},
    MailIngest, MailStore,
};
use lyxal_runtime::{manifest::ManifestParser, resource::ResourceProvider, RuntimeError};
use lyxal_secrets::{FileKeys, MasterKeys, SealedTexts, SecretsStore};
use lyxal_storage::{
    models::ObjectGetParams, BackendConfig, Backends, StorageService, StorageStore,
};
use lyxal_surreal::{SurrealPool, SurrealValue, ToSql};
use std::{
    path::PathBuf,
    sync::Arc,
    time::{SystemTime, UNIX_EPOCH},
};
use surrealdb::{engine::any::Any, opt::auth::Root, types::RecordId, Surreal};

const NS: &str = "calendar";
const DB: &str = "test";
const ACCESS: &str = "lyxal_test";
/// Clé d'essai, jamais une vraie clé.
const ACCESS_KEY: &str = "0123456789abcdef0123456789abcdef";
const HOST: &str = "dav.example.test";
const PREFIX: &str = "https://dav.example.test/ns/sync/";

struct Folder(PathBuf);

#[async_trait::async_trait]
impl ResourceProvider for Folder {
    async fn read(&self, path: &str) -> Result<String, RuntimeError> {
        let read = std::fs::read_to_string(self.0.join(path));
        read.map_err(|_| RuntimeError::ResourceNotFound {
            path: path.to_string(),
        })
    }
}

pub struct Bench {
    pub client: Surreal<Any>,
    pub master: MasterKeys,
    pub bodies: SealedTexts,
    pub maintenance: CalendarMaintenance,
    /// Clé applicative, commune à l'hôte des notifications.
    pub crypto: Arc<CryptoEngine<StaticKeyResolver>>,
    storage: StorageService,
    /// Dossier des courriers en file.
    _folder: tempfile::TempDir,
}

pub async fn bench() -> Bench {
    bench_on("mem://").await
}

/// Sur un serveur vide, pour une mesure : `surreal start --user root --pass root rocksdb:…`.
pub async fn bench_on(url: &str) -> Bench {
    let client = surrealdb::engine::any::connect(url).await.unwrap();
    if url.starts_with("ws://") {
        let (username, password) = ("root".to_string(), "root".to_string());
        client.signin(Root { username, password }).await.unwrap();
    }
    client.use_ns(NS).use_db(DB).await.unwrap();
    let crates = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let load = |name: &str| {
        let folder = crates.join(name);
        let manifest = ManifestParser::parse_file(folder.join("manifest.toml")).unwrap();
        (manifest, Folder(folder))
    };
    let [core, error] = [load("lyxal_core"), load("lyxal_error")];
    lyxal_runtime::schema::install_batch(&client, &[(&core.0, &core.1), (&error.0, &error.1)])
        .await
        .unwrap();
    lyxal_runtime::schema::install_runtime_schema(&client)
        .await
        .unwrap();
    for name in [
        "lyxal_event",
        "lyxal_auth",
        "lyxal_secrets",
        "lyxal_storage",
        "lyxal_infra",
        "lyxal_mail",
        "lyxal_i18n",
        "lyxal_contacts",
        MODULE_ID,
    ] {
        let (manifest, folder) = load(name);
        lyxal_runtime::schema::install_resources(&client, &manifest, &folder)
            .await
            .unwrap_or_else(|error| panic!("{name} : {error}"));
    }
    let id = KeyId::parse("vault-1").unwrap();
    let key = ResolvedKey::new(id, Arc::new(EncryptionKey::generate().unwrap()));
    let bench = opened(client, MasterKeys::from_keys(key, None).unwrap());
    bench
        .run(&format!(
            "{} CREATE auth_organization:alpha CONTENT {{ slug: 'alpha', name: 'Alpha BTP' }};
             CREATE auth_role:agenda CONTENT {{ tenant: auth_organization:alpha, scope: 'organization', key: 'agenda', name: 'Agenda' }};
             RELATE auth_role:agenda->auth_role_grants->auth_permission:⟨calendar.access⟩;",
            access()
        ))
        .await;
    bench
}

/// Accès des personnes, défini par l'hôte à chaque démarrage.
fn access() -> String {
    format!("DEFINE ACCESS {ACCESS} ON DATABASE TYPE RECORD WITH JWT ALGORITHM HS256 KEY '{ACCESS_KEY}';")
}

/// Ce que l'hôte tient en mémoire sur cette base : rien d'une exécution précédente.
fn opened(client: Surreal<Any>, master: MasterKeys) -> Bench {
    let secrets = SecretsStore::new(client.clone());
    let keys = FileKeys::new(secrets, Some(master.clone()), MODULE_ID).with_cache();
    let bodies = sealed_texts(&keys);
    let folder = tempfile::tempdir().unwrap();
    let root = folder.path().to_path_buf();
    let backends = Backends::new().with("default", BackendConfig::Disk { root });
    let files = StorageStore::new(client.clone());
    let keys = FileKeys::new(
        SecretsStore::new(client.clone()),
        Some(master.clone()),
        lyxal_mail::MODULE_ID,
    );
    let storage = StorageService::new(files.clone(), Arc::new(backends.unwrap()));
    Bench {
        maintenance: CalendarMaintenance::new(
            CalendarStore::new(client.clone()),
            bodies.clone(),
            2,
        ),
        crypto: Arc::new(application_crypto()),
        client,
        master,
        bodies,
        storage: storage.with_file_keys(keys, files),
        _folder: folder,
    }
}

fn application_crypto() -> CryptoEngine<StaticKeyResolver> {
    let id = KeyId::parse("app-1").unwrap();
    let key = ResolvedKey::new(id, Arc::new(EncryptionKey::generate().unwrap()));
    let mut ring = KeyRingBuilder::new();
    ring.insert_resolved(key, KeyUse::Active).unwrap();
    CryptoEngine::new(StaticKeyResolver::new(Arc::new(ring.build().unwrap())))
}

impl Bench {
    /// Le worker des rappels d'un nœud.
    pub fn reminders(&self) -> CalendarReminderWorker<StaticKeyResolver> {
        let store = CalendarStore::new(self.client.clone());
        CalendarReminderWorker::new(store, self.bodies.clone(), self.crypto.clone()).unwrap()
    }

    /// Titre et lieu d'un rappel, comme les lit l'hôte des notifications.
    pub fn opened(&self, event_id: &str, secret: &str) -> serde_json::Value {
        let context = SecretContext::with_tenant(
            "alpha",
            MODULE_ID,
            "calendar_alarm_due",
            event_id,
            "secret",
        );
        let envelope = EncryptedEnvelope::parse(secret).unwrap();
        let text = self.crypto.open(&envelope, &context.unwrap()).unwrap();
        serde_json::from_slice(text.expose_secret()).unwrap()
    }

    /// Requête sous la session système.
    pub async fn run(&self, query: &str) {
        let answer = self.client.query(query.to_string()).await.unwrap();
        answer.check().unwrap();
    }

    pub async fn values<T: SurrealValue>(&self, query: &str) -> Vec<T> {
        let mut answer = self.client.query(query.to_string()).await.unwrap();
        answer.take(0).unwrap()
    }

    /// Personne de l'organisation alpha, connectée.
    pub async fn person(&self, name: &str) -> Person {
        self.run(&format!(
            "CREATE auth_identity:{name} CONTENT {{ schema: auth_identity_schema:default_v1, traits: {{ email: '{name}@lyxal.test' }} }};
             RELATE auth_identity:{name}->auth_member_of->auth_organization:alpha;
             CREATE auth_session:{name} CONTENT {{ identity: auth_identity:{name}, organization: auth_organization:alpha, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d }};"
        ))
        .await;
        self.session(name).await
    }

    /// Personne invitable : une adresse vérifiée et le droit d'avoir un agenda.
    pub async fn colleague(&self, name: &str) -> Person {
        let person = self.person(name).await;
        self.run(&format!(
            "DELETE auth_address WHERE identity = auth_identity:{name};
             CREATE auth_address CONTENT {{ identity: auth_identity:{name}, channel: 'email', value: '{name}@lyxal.test', usage: 'verification', verified_at: time::now() }};
             FOR $member IN (SELECT VALUE id FROM auth_member_of WHERE in = auth_identity:{name}) {{ RELATE $member->auth_has_role->auth_role:agenda; }};"
        ))
        .await;
        person
    }

    /// Donne un compte de courrier, `<name>@lyxal.test`, à une personne.
    pub async fn mailbox(&self, name: &str) {
        let system = MailStore::new(self.client.clone());
        if self
            .values::<RecordId>("SELECT VALUE id FROM mail_domain;")
            .await
            .is_empty()
        {
            self.run("CREATE auth_organization_domain:alpha CONTENT { organization: auth_organization:alpha, domain: 'lyxal.test', state: 'verified', challenge_hash: 'af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262' };
                      RELATE auth_role:agenda->auth_role_grants->auth_permission:⟨mail.send⟩;")
                .await;
            let domain = DomainCreateParams {
                auth_domain: "auth_organization_domain:alpha".to_string(),
                subaddress_separator: None,
                dmarc_report_local: None,
                tls_report_local: None,
                mta_sts: None,
            };
            system.domain_create(domain).await.unwrap();
        }
        let domains: Vec<RecordId> = self.values("SELECT VALUE id FROM mail_domain;").await;
        let account = AccountCreateParams {
            identity: format!("auth_identity:{name}"),
            domain: domains[0].to_sql(),
            local_part: name.to_string(),
            quota_bytes: None,
        };
        system.account_create(account).await.unwrap();
    }

    /// Courriers mis en file, dans l'ordre : expéditeur d'enveloppe et octets.
    pub async fn queued(&self) -> Vec<(String, Vec<u8>)> {
        let senders = "SELECT VALUE sender FROM (SELECT sender, created_at FROM mail_submission WHERE state = 'queued' ORDER BY created_at);";
        let files = "SELECT VALUE object FROM (SELECT content.object AS object, created_at FROM mail_submission WHERE state = 'queued' ORDER BY created_at);";
        let senders: Vec<String> = self.values(senders).await;
        let files: Vec<RecordId> = self.values(files).await;
        let mut found = Vec::new();
        for (sender, file) in senders.into_iter().zip(files) {
            let file = ObjectGetParams::by_id(file.to_sql());
            let content = self.storage.open(file, None).await.unwrap().content;
            let chunks: Vec<_> = content.try_collect().await.unwrap();
            found.push((sender, chunks.concat()));
        }
        found
    }

    /// Le worker de l'hôte, sur cette base.
    pub fn worker(&self) -> CalendarScheduleWorker {
        let system = MailStore::new(self.client.clone());
        let ingest = MailIngest::new(system.clone(), self.storage.clone(), "default");
        let translator = Translator::new(I18nStore::new(self.client.clone()));
        CalendarScheduleWorker::new(
            CalendarStore::new(self.client.clone()),
            self.bodies.clone(),
            ScheduleSignal::default(),
            InvitationMail::new(system, ingest, translator),
        )
        .unwrap()
    }

    /// Remet toutes les invitations dues, comme le worker ; rend leur nombre.
    pub async fn deliver(&self) -> usize {
        let worker = self.worker();
        let mut total = 0;
        loop {
            match worker.deliver_pending().await.unwrap() {
                0 => return total,
                count => total += count,
            }
        }
    }

    /// Autre base, faite de la sauvegarde `file`, avec la même clé maîtresse.
    pub async fn restored(&self, file: &std::path::Path) -> Bench {
        let client = surrealdb::engine::any::connect("mem://").await.unwrap();
        client.use_ns(NS).use_db(DB).await.unwrap();
        client.import(file).await.unwrap();
        let bench = opened(client, self.master.clone());
        bench.run(&access()).await;
        bench
    }

    /// Nouvelle connexion d'une personne qui existe.
    pub async fn session(&self, name: &str) -> Person {
        let user = self.client.clone();
        user.authenticate(token(&format!("auth_session:{name}")))
            .await
            .unwrap();
        let person = CalendarPerson {
            identity: RecordId::new("auth_identity", name),
            organization: RecordId::new("auth_organization", "alpha"),
            home: path(&format!("/dav/alpha/calendars/{name}/")),
            principal: path(&format!("/dav/alpha/principals/{name}/")),
        };
        let store = CalendarDav::new(
            CalendarStore::new(user.clone()),
            CalendarStore::new(self.client.clone()),
            self.bodies.clone(),
            person.clone(),
            ScheduleSignal::default(),
        );
        Person {
            calendars: CalendarStore::new(user.clone()),
            pool: user.into(),
            store: Arc::new(store),
            principal: person.principal,
            home: person.home.to_string(),
        }
    }
}

pub fn path(text: &str) -> ResourcePath {
    ResourcePath::parse(text).unwrap()
}

/// Jeton HS256 d'une session.
fn token(session: &str) -> String {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    let now = now.as_secs();
    let head = serde_json::json!({ "alg": "HS256", "typ": "JWT" });
    let body = serde_json::json!({
        "ns": NS, "db": DB, "ac": ACCESS, "iat": now, "nbf": now, "exp": now + 900,
        "jti": session, "id": session, "pv": 1, "permissions": ["calendar.access"],
    });
    let encode = |text: String| URL_SAFE_NO_PAD.encode(text);
    let signed = format!("{}.{}", encode(head.to_string()), encode(body.to_string()));
    let key = SecretBytes::new(ACCESS_KEY.as_bytes().to_vec()).unwrap();
    let mac = sign_hmac_sha256(&HmacKey::import(key).unwrap(), signed.as_bytes()).unwrap();
    format!("{signed}.{}", URL_SAFE_NO_PAD.encode(mac))
}

struct Unlimited;

impl DavMemory for Unlimited {
    fn hold(&mut self, _: usize) -> bool {
        true
    }
}

pub struct Person {
    pub store: Arc<dyn DavStore>,
    pub calendars: CalendarStore,
    pub pool: SurrealPool,
    principal: ResourcePath,
    home: String,
}

#[derive(Debug)]
pub struct Reply {
    pub status: u16,
    headers: Vec<(&'static str, String)>,
    pub body: String,
}

impl Reply {
    pub fn header(&self, name: &str) -> &str {
        let found = self.headers.iter().find(|(other, _)| *other == name);
        found.map_or("", |(_, value)| value.as_str())
    }

    /// Texte entre deux balises, préfixe d'espace de noms compris.
    pub fn between(&self, open: &str, close: &str) -> &str {
        let rest = self.body.split_once(open).map_or("", |(_, rest)| rest);
        rest.split_once(close).map_or("", |(text, _)| text)
    }
}

impl Person {
    /// Requête d'un logiciel ; `address` part du dossier de la personne, ou du site par `/`.
    pub async fn send(
        &self,
        method: &str,
        address: &str,
        headers: &[(&str, &str)],
        body: &str,
    ) -> Reply {
        self.try_send(method, address, headers, body).await.unwrap()
    }

    /// Comme [`Person::send`] ; `None` : le magasin est en panne.
    pub async fn try_send(
        &self,
        method: &str,
        address: &str,
        headers: &[(&str, &str)],
        body: &str,
    ) -> Option<Reply> {
        let context = DavContext {
            principal: self.principal.clone(),
            principals: path("/dav/alpha/principals/"),
            authority: HOST.to_string(),
            sync_prefix: PREFIX.to_string(),
        };
        let engine = DavEngine::new(self.store.clone(), context);
        let headers = headers
            .iter()
            .map(|(name, value)| (*name, value.as_bytes()));
        let headers = DavHeaders::read(headers, HOST).unwrap();
        let limits = DavLimits::default();
        let call = DavMethod::parse(method).read(&headers, body.as_bytes().to_vec(), &limits);
        let address = match address.starts_with('/') {
            true => path(address),
            false => path(&format!("{}{address}", self.home)),
        };
        let reply = engine
            .answer(&address, &headers, call.unwrap(), &mut Unlimited)
            .await
            .ok()?;
        let mut text = String::new();
        match reply.body {
            DavBody::Empty | DavBody::Length(_) => {}
            DavBody::Document(document) => text = document,
            DavBody::Content(bytes) => text = String::from_utf8(bytes).unwrap(),
            DavBody::Listing(mut listing) => {
                while let Some(chunk) = listing.next(&mut Unlimited).await.unwrap() {
                    text.push_str(&chunk);
                }
            }
        }
        Some(Reply {
            status: reply.status,
            headers: reply.headers,
            body: text,
        })
    }

    pub async fn put(&self, address: &str, text: &str) -> Reply {
        self.send(
            "PUT",
            address,
            &[("content-type", "text/calendar; charset=utf-8")],
            text,
        )
        .await
    }

    /// Adresse du destinataire d'un `MOVE` ou d'un `COPY`.
    pub fn destination(&self, address: &str) -> String {
        format!("https://{HOST}{}{address}", self.home)
    }
}

/// Événement d'une heure.
pub fn event(uid: &str, summary: &str) -> String {
    format!(
        "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//Essai//FR\r\nBEGIN:VEVENT\r\nUID:{uid}\r\n\
         DTSTAMP:20270101T000000Z\r\nDTSTART:20270110T090000Z\r\nDTEND:20270110T100000Z\r\n\
         SUMMARY:{summary}\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n"
    )
}

/// Temps processeur déjà pris, en millisecondes : une machine partagée ne le change presque pas.
pub fn cpu_ms() -> u64 {
    let stat = std::fs::read_to_string("/proc/self/stat").unwrap();
    let fields = stat.rsplit(')').next().unwrap().split_whitespace();
    let ticks = fields
        .skip(11)
        .take(2)
        .map(|one| one.parse::<u64>().unwrap());
    ticks.sum::<u64>() * 10
}
