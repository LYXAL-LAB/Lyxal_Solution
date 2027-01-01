// SPDX-License-Identifier: AGPL-3.0-only

//! Base embarquée et modules installés comme chez l'hôte ; sessions de personnes signées par une
//! méthode d'accès d'essai.

use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use lyxal_contacts::{
    sealed_texts, ContactsDav, ContactsMaintenance, ContactsPerson, ContactsStore, MODULE_ID,
};
use lyxal_crypto::{
    hmac::sign_hmac_sha256, EncryptionKey, HmacKey, KeyId, ResolvedKey, SecretBytes,
};
use lyxal_dav::webdav::{
    DavBody, DavContext, DavEngine, DavFailure, DavHeaders, DavLimits, DavMemory, DavMethod,
    DavStore, ResourcePath,
};
use lyxal_runtime::{manifest::ManifestParser, resource::ResourceProvider, RuntimeError};
use lyxal_secrets::{FileKeys, MasterKeys, SealedTexts, SecretsStore};
use lyxal_surreal::{SurrealPool, SurrealValue};
use std::{
    path::PathBuf,
    sync::Arc,
    time::{SystemTime, UNIX_EPOCH},
};
use surrealdb::{engine::any::Any, opt::auth::Root, types::RecordId, Surreal};

const NS: &str = "contacts";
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
    pub maintenance: ContactsMaintenance,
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
    for name in ["lyxal_event", "lyxal_auth", "lyxal_secrets", MODULE_ID] {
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
            "{} CREATE auth_organization:alpha CONTENT {{ slug: 'alpha', name: 'Alpha BTP' }};",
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
    Bench {
        maintenance: ContactsMaintenance::new(
            ContactsStore::new(client.clone()),
            bodies.clone(),
            2,
        ),
        client,
        master,
        bodies,
    }
}

impl Bench {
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
    /// Le poids rangé dans chaque fiche est celui de ce qu'elle a en clair ; rend leur nombre.
    pub async fn weights_hold(&self) -> usize {
        let held = self.values::<bool>(
            r#"SELECT VALUE clear_bytes == bytes::len(<bytes> string::concat(uid, display_name, given ?? "", surname ?? "",
                organization ?? "", array::join(emails, ""), array::join(members, ""))) + 64 * (array::len(emails) + array::len(members))
                FROM contacts_card"#,
        );
        let held = held.await;
        assert!(held.iter().all(|held| *held), "{held:?}");
        held.len()
    }

    pub async fn person(&self, name: &str) -> Person {
        self.run(&format!(
            "CREATE auth_identity:{name} CONTENT {{ schema: auth_identity_schema:default_v1, traits: {{ email: '{name}@lyxal.test' }} }};
             RELATE auth_identity:{name}->auth_member_of->auth_organization:alpha;
             CREATE auth_session:{name} CONTENT {{ identity: auth_identity:{name}, organization: auth_organization:alpha, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d }};"
        ))
        .await;
        self.session(name).await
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
        let person = ContactsPerson {
            identity: RecordId::new("auth_identity", name),
            organization: RecordId::new("auth_organization", "alpha"),
            home: path(&format!("/dav/alpha/contacts/{name}/")),
            principal: path(&format!("/dav/alpha/principals/{name}/")),
        };
        let store = ContactsDav::new(
            ContactsStore::new(user.clone()),
            ContactsStore::new(self.client.clone()),
            self.bodies.clone(),
            person.clone(),
        );
        Person {
            pool: user.clone().into(),
            books: ContactsStore::new(user),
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
        "jti": session, "id": session, "pv": 1, "permissions": ["contacts.access"],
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
    pub pool: SurrealPool,
    pub store: Arc<dyn DavStore>,
    pub books: ContactsStore,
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

    /// Même demande, dont le magasin peut échouer : trop d'écritures au même moment.
    pub async fn try_send(
        &self,
        method: &str,
        address: &str,
        headers: &[(&str, &str)],
        body: &str,
    ) -> Result<Reply, DavFailure> {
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
            .await?;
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
        Ok(Reply {
            status: reply.status,
            headers: reply.headers,
            body: text,
        })
    }

    pub async fn put(&self, address: &str, text: &str) -> Reply {
        self.send(
            "PUT",
            address,
            &[("content-type", "text/vcard; charset=utf-8")],
            text,
        )
        .await
    }

    /// Adresse du destinataire d'un `MOVE` ou d'un `COPY`.
    pub fn destination(&self, address: &str) -> String {
        format!("https://{HOST}{}{address}", self.home)
    }
}

/// Fiche 3.0.
pub fn card(uid: &str, name: &str) -> String {
    format!(
        "BEGIN:VCARD\r\nVERSION:3.0\r\nUID:{uid}\r\nFN:{name}\r\nN:{name};;;;\r\n\
         EMAIL;TYPE=WORK:{uid}@exemple.test\r\nEND:VCARD\r\n"
    )
}
