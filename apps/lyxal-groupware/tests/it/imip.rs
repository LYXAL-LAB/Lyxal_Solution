// SPDX-License-Identifier: AGPL-3.0-only

//! Invitations par courrier dans l'hôte : une réunion enregistrée par CalDAV, un message reçu par
//! un serveur SMTP d'essai, et l'échec d'un envoi lu dans la réunion.

use std::net::SocketAddr;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use lyxal_auth::models::SessionCaller;
use lyxal_auth::{
    AppPasswordRequest, AppPasswordService, AppProtocol, AuthStore, SigningKeyService,
};
use lyxal_groupware::runtime::Started;
use lyxal_host::database::Database;
use lyxal_surreal::ToSql;
use mail_parser::MessageParser;
use surrealdb::engine::any::Any;
use surrealdb::types::RecordId;
use surrealdb::Surreal;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream, UdpSocket};

use crate::dav::{basic, configured, delivered_on, Connection, Reply, DAV, EVENT, HOST};
use crate::submission::{run, value, Passwords, JEAN_LOGIN};
use crate::support::{database, Captured, TestCertificates};

pub(crate) const JEAN: &str = "jean@alpha.test";
pub(crate) const CLIENT: &str = "client@ailleurs.test";

/// Textes publiés : SPF de l'adresse d'essai, et DMARC, que `sansdmarc.test` n'a pas.
const TEXTS: [(&str, &str); 7] = [
    ("ailleurs.test", "v=spf1 ip4:127.0.0.1 -all"),
    ("_dmarc.ailleurs.test", "v=DMARC1; p=none"),
    ("sansdmarc.test", "v=spf1 ip4:127.0.0.1 -all"),
    ("pirate.test", "v=spf1 ip4:127.0.0.1 -all"),
    ("_dmarc.pirate.test", "v=DMARC1; p=none"),
    ("_dmarc.alpha.test", "v=DMARC1; p=none"),
    ("_dmarc.beta.test", "v=DMARC1; p=none"),
];

/// DNS d'essai : tout nom sous `ailleurs.test` est à 127.0.0.1, sans `MX` ; [`TEXTS`] ; les
/// autres n'existent pas.
pub(crate) async fn dns() -> String {
    let socket = UdpSocket::bind("127.0.0.1:0").await.unwrap();
    let address = socket.local_addr().unwrap();
    tokio::spawn(async move {
        let mut buffer = [0u8; 512];
        while let Ok((read, peer)) = socket.recv_from(&mut buffer).await {
            let mut end = 12;
            while end < read && buffer[end] != 0 {
                end += usize::from(buffer[end]) + 1;
            }
            let (mut name, mut at) = (String::new(), 12);
            while at < end {
                let next = at + 1 + usize::from(buffer[at]);
                name = format!("{name}.{}", String::from_utf8_lossy(&buffer[at + 1..next]));
                at = next;
            }
            let name = name.trim_start_matches('.').to_lowercase();
            let text = TEXTS.iter().find(|(one, _)| *one == name);
            let elsewhere = name.ends_with("ailleurs.test");
            let known = elsewhere || text.is_some();
            let asks_address = elsewhere && buffer[end + 2] == 1;
            let text = text.filter(|_| buffer[end + 2] == 16);
            let mut answer = buffer[..end + 5].to_vec();
            answer[2] = 0x80 | (buffer[2] & 0x79);
            answer[3] = if known { 0x80 } else { 0x83 };
            answer[6..12].fill(0);
            if let Some((_, text)) = text {
                answer[7] = 1;
                let size = u8::try_from(text.len()).unwrap();
                answer.extend([0xc0, 12, 0, 16, 0, 1, 0, 0, 0, 60, 0, size + 1, size]);
                answer.extend(text.as_bytes());
            } else if asks_address {
                answer[7] = 1;
                // Même nom, type A, classe IN, 60 s, 4 octets
                answer.extend([0xc0, 12, 0, 1, 0, 1, 0, 0, 0, 60, 0, 4, 127, 0, 0, 1]);
            }
            let _ = socket.send_to(&answer, peer).await;
        }
    });
    format!("\n[dns]\nservers = [\"{address}\"]\ntimeout_seconds = 2\nattempts = 2\n")
}

/// Un message reçu : expéditeur d'enveloppe, destinataire, texte.
pub(crate) type Received = Arc<Mutex<Vec<(String, String, String)>>>;

/// Serveur SMTP d'essai ; il refuse `refuse@`.
pub(crate) async fn server() -> (u16, Received) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let received = Received::default();
    let kept = received.clone();
    tokio::spawn(async move {
        while let Ok((stream, _)) = listener.accept().await {
            tokio::spawn(session(stream, kept.clone()));
        }
    });
    (port, received)
}

async fn session(stream: TcpStream, received: Received) -> std::io::Result<()> {
    let mut stream = BufReader::new(stream);
    stream.get_mut().write_all(b"220 mx ESMTP\r\n").await?;
    let (mut from, mut to) = (String::new(), String::new());
    loop {
        let mut line = String::new();
        if stream.read_line(&mut line).await? == 0 {
            return Ok(());
        }
        let line = line.trim_end();
        let address = || {
            let inside = line
                .split_once('<')
                .and_then(|(_, rest)| rest.split_once('>'));
            inside.map(|(address, _)| address.to_string()).unwrap()
        };
        let reply = match line.split([' ', ':']).next().unwrap() {
            "EHLO" => "250-mx\r\n250 8BITMIME",
            "MAIL" => {
                from = address();
                "250 ok"
            }
            "RCPT" if address().starts_with("refuse@") => "550 5.1.1 inconnu",
            "RCPT" => {
                to = address();
                "250 ok"
            }
            "DATA" => {
                stream.get_mut().write_all(b"354 go\r\n").await?;
                let mut text = Vec::new();
                while !text.ends_with(b"\r\n.\r\n") {
                    text.push(stream.read_u8().await?);
                }
                let text = String::from_utf8(text).unwrap();
                let message = (from.clone(), to.clone(), text);
                received.lock().unwrap().push(message);
                "250 2.0.0 ok"
            }
            "QUIT" => return stream.get_mut().write_all(b"221 au revoir\r\n").await,
            _ => "250 ok",
        };
        stream
            .get_mut()
            .write_all(format!("{reply}\r\n").as_bytes())
            .await?;
    }
}

/// Hôte tel que livré, envoi actif vers le serveur d'essai.
pub(crate) struct Site {
    pub(crate) started: Started,
    _database: Database,
    pub(crate) client: Surreal<Any>,
    passwords: Passwords,
    pub(crate) https: SocketAddr,
    pub(crate) agenda: String,
    received: Received,
    _certificates: TestCertificates,
    _files: tempfile::TempDir,
}

impl Site {
    pub(crate) async fn start(name: &str) -> Self {
        Self::start_with(name, "").await
    }

    pub(crate) async fn start_with(name: &str, more: &str) -> Self {
        Self::start_on(database(name).await.into(), name, more).await
    }

    pub(crate) async fn start_on(database: Database, name: &str, more: &str) -> Self {
        let certificates = TestCertificates::new();
        let files = tempfile::tempdir().unwrap();
        let (port, received) = server().await;
        let extra = format!(
            "{DAV}[storage.disk]\nroot = \"{}\"\n[outbound]\nenabled = true\nsmtp_port = {port}\nallow_private_networks = true\nmta_sts = false\n{}{more}",
            files.path().display(),
            dns().await,
        );
        let (started, database, passwords, https) =
            delivered_on(database, &certificates, name, &extra).await;
        let client = database.fixed().clone();
        let identity: String = value(
            &client,
            "SELECT VALUE record::id(identity) FROM ONLY auth_session:jean",
        )
        .await;
        let site = Self {
            agenda: format!("/dav/alpha/calendars/{identity}/agenda/"),
            started,
            _database: database,
            client,
            passwords,
            https,
            received,
            _certificates: certificates,
            _files: files,
        };
        let home = site.agenda.trim_end_matches("agenda/").to_string();
        let listed = site.ask("PROPFIND", &home, "Depth: 1\r\n", "").await;
        assert_eq!(listed.status, 207, "{}", listed.body);
        site
    }

    pub(crate) async fn ask(&self, method: &str, path: &str, headers: &str, body: &str) -> Reply {
        let headers = format!("{}{headers}", basic(JEAN_LOGIN, &self.passwords.dav));
        let mut connection = Connection::open(self.https, HOST).await;
        connection.send(method, path, &headers, body).await;
        connection.reply().await
    }

    /// En-tête de connexion de jean.
    pub(crate) fn basic(&self) -> String {
        basic(JEAN_LOGIN, &self.passwords.dav)
    }

    pub(crate) async fn put(&self, name: &str, text: &str) {
        let path = format!("{}{name}.ics", self.agenda);
        let done = self
            .ask("PUT", &path, "Content-Type: text/calendar\r\n", text)
            .await;
        assert!(matches!(done.status, 201 | 204), "{}", done.body);
    }

    /// Texte déplié et `Schedule-Tag`.
    pub(crate) async fn read(&self, name: &str) -> (String, String) {
        let path = format!("{}{name}.ics", self.agenda);
        let read = self.ask("GET", &path, "", "").await;
        assert_eq!(read.status, 200, "{}", read.body);
        let tag = read.header("schedule-tag").unwrap_or_default().to_string();
        (read.body.replace("\r\n ", ""), tag)
    }

    /// Les messages reçus, quand il y en a `count`.
    pub(crate) async fn messages(&self, count: usize) -> Vec<(String, String, String)> {
        for _ in 0..300 {
            let received = self.received.lock().unwrap().clone();
            assert!(received.len() <= count, "un message de trop");
            if received.len() == count {
                return received;
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        panic!("{count} messages attendus");
    }

    /// Texte de `name` quand il contient `expected`.
    pub(crate) async fn shown(&self, name: &str, expected: &str) -> (String, String) {
        let mut last = String::new();
        // Sans atteindre la limite de connexions d'une adresse
        for _ in 0..40 {
            let (text, tag) = self.read(name).await;
            if text.contains(expected) {
                return (text, tag);
            }
            last = text;
            tokio::time::sleep(Duration::from_secs(1)).await;
        }
        panic!("{expected} attendu : {last}");
    }

    /// Jean et son logiciel d'agendas.
    pub(crate) fn jean(&self) -> Person {
        Person {
            login: JEAN_LOGIN.to_string(),
            password: self.passwords.dav.clone(),
            https: self.https,
            agenda: self.agenda.clone(),
        }
    }

    /// Attend que tous les messages en file soient partis ou arrivés.
    pub(crate) async fn quiet(&self) {
        let left = "RETURN array::len(SELECT * FROM calendar_message WHERE state = 'pending')";
        for _ in 0..300 {
            if value::<i64>(&self.client, left).await == 0 {
                return;
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        panic!("messages non traités");
    }

    pub(crate) async fn stop(self) {
        self.started.runtime.stop_all().await.unwrap();
        self.started.mail.close();
    }
}

pub(crate) fn meeting(uid: &str, organizer: &str, guests: &[(&str, &str)]) -> String {
    let guests = guests
        .iter()
        .map(|(status, guest)| format!("ATTENDEE;PARTSTAT={status}:mailto:{guest}\r\n"));
    let people = format!(
        "SUMMARY:Réunion {uid}\r\nORGANIZER:mailto:{organizer}\r\n{}END:VEVENT",
        guests.collect::<String>()
    );
    EVENT
        .replace("UID:rdv", &format!("UID:{uid}"))
        .replace("END:VEVENT", &people)
}

/// iCalendar du message, déplié.
pub(crate) fn calendar(message: &str) -> String {
    let message = MessageParser::default().parse(message).unwrap();
    let mut parts = message.parts().filter(|part| {
        let kind = part.content_type();
        kind.is_some_and(|kind| kind.subtype() == Some("calendar"))
    });
    let text = parts.next().unwrap().text().unwrap();
    text.replace("\r\n ", "")
}

/// Une personne de l'installation et son logiciel d'agendas.
pub(crate) struct Person {
    pub(crate) login: String,
    pub(crate) password: String,
    https: SocketAddr,
    pub(crate) agenda: String,
}

impl Person {
    /// Identité `who@exemple.fr`, déjà dans l'organisation d'essai `organization`.
    pub(crate) async fn new(site: &Site, name: &str, who: &str, organization: &str) -> Self {
        let login = format!("{who}@exemple.fr");
        run(
            &site.client,
            &format!("LET $who = (SELECT VALUE identity FROM ONLY auth_credential_identifier WHERE value = '{login}' LIMIT 1);
                      CREATE auth_session:{who} CONTENT {{ identity: $who, organization: auth_organization:{organization}, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d }};"),
        )
        .await;
        let identity: RecordId = value(
            &site.client,
            &format!("SELECT VALUE identity FROM ONLY auth_session:{who}"),
        )
        .await;
        let config = configured(name, "");
        let crypto = lyxal_host::services::application_crypto(&config.crypto, "LYXAL_GROUPWARE")
            .unwrap()
            .unwrap();
        let store = AuthStore::new(site.client.clone());
        let keys = Arc::new(SigningKeyService::new(store.clone(), crypto));
        let database = &config.database;
        let service = AppPasswordService::new(
            store,
            keys,
            database.namespace.clone(),
            database.database.clone(),
        );
        let caller = SessionCaller {
            session: RecordId::new("auth_session", who),
            identity: Some(identity.clone()),
            application: None,
            organization: Some(RecordId::new("auth_organization", organization)),
            kind: "interactive".into(),
        };
        let request = AppPasswordRequest {
            name: "Agendas".to_string(),
            permissions: ["calendar.access", "contacts.access"]
                .map(str::to_string)
                .to_vec(),
            protocols: vec![AppProtocol::Dav.as_str().to_string()],
            expires_at: None,
        };
        let issued = service.create(&caller, request).await.unwrap();
        let key = identity.to_sql().replace("auth_identity:", "");
        let key = key.trim_matches(['`', '⟨', '⟩']);
        let person = Self {
            login,
            password: issued.password.expose_secret().to_string(),
            https: site.https,
            agenda: format!("/dav/{organization}/calendars/{key}/agenda/"),
        };
        person
            .members(person.agenda.trim_end_matches("agenda/"))
            .await;
        person
    }

    pub(crate) async fn ask(&self, method: &str, path: &str, headers: &str, body: &str) -> Reply {
        let headers = format!("{}{headers}", self.basic());
        let mut connection = Connection::open(self.https, HOST).await;
        connection.send(method, path, &headers, body).await;
        connection.reply().await
    }

    pub(crate) async fn put(&self, path: &str, text: &str) -> Reply {
        let headers = "Content-Type: text/calendar\r\n";
        self.ask("PUT", path, headers, text).await
    }

    /// Texte déplié.
    pub(crate) async fn read(&self, path: &str) -> String {
        let read = self.ask("GET", path, "", "").await;
        assert_eq!(read.status, 200, "{}", read.body);
        read.body.replace("\r\n ", "")
    }

    /// Adresses des objets d'une collection.
    pub(crate) async fn members(&self, path: &str) -> Vec<String> {
        let listed = self.ask("PROPFIND", path, "Depth: 1\r\n", "").await;
        assert_eq!(listed.status, 207, "{}", listed.body);
        let paths = listed
            .body
            .split("href>")
            .filter(|one| one.contains(".ics</"));
        let paths = paths.map(|one| one.split("</").next().unwrap_or_default().to_string());
        paths.collect()
    }

    /// La seule réunion de l'agenda.
    pub(crate) async fn only(&self) -> String {
        let mut found = self.members(&self.agenda).await;
        assert_eq!(found.len(), 1, "{found:?}");
        found.remove(0)
    }

    /// Messages de cette méthode dans la boîte d'arrivée, et leur adresse.
    pub(crate) async fn arrived(&self, method: &str) -> Vec<(String, String)> {
        let mut found = Vec::new();
        for one in self
            .members(&self.agenda.replace("agenda/", "inbox/"))
            .await
        {
            let text = self.read(&one).await;
            if text.contains(&format!("METHOD:{method}\r\n")) {
                found.push((one, text));
            }
        }
        found
    }

    /// Dépose un message dans la boîte de départ.
    pub(crate) async fn post(&self, text: &str) -> Reply {
        let path = self.agenda.replace("agenda/", "outbox/");
        let headers = "Content-Type: text/calendar\r\n";
        self.ask("POST", &path, headers, text).await
    }

    /// En-tête de connexion.
    pub(crate) fn basic(&self) -> String {
        basic(&self.login, &self.password)
    }
}

// Un seul fil : le journal capturé est celui de ce fil
#[tokio::test]
async fn a_meeting_reaches_a_guest_from_elsewhere() {
    let (logs, _guard): (Captured, _) = crate::support::capture_logs();
    let site = Site::start("imip_invitation").await;
    let sent = meeting("chantier", JEAN, &[("NEEDS-ACTION", CLIENT)]);
    site.put("chantier", &sent).await;
    let (text, _) = site.read("chantier").await;
    let status = format!("SCHEDULE-STATUS=1.1:mailto:{CLIENT}");
    assert!(text.contains(&status), "{text}");

    let messages = site.messages(1).await;
    let (from, to, message) = &messages[0];
    // Adresse de retour à jeton de lyxal_mail
    assert!(
        from.starts_with("rp=") && from.ends_with("@alpha.test"),
        "{from}"
    );
    assert_eq!(to, CLIENT);
    let head = message.split("\r\n\r\n").next().unwrap();
    assert!(head.contains(&format!("From: {JEAN}\r\n")) && head.contains("Message-ID: <"));
    assert!(message.contains("text/calendar; method=REQUEST; charset=UTF-8"));
    assert!(message.contains("filename=\"invite.ics\""));
    let invited = calendar(message);
    assert!(invited.contains("SUMMARY:Réunion chantier") && invited.contains("METHOD:REQUEST"));

    // Message repris après l'arrêt d'un nœud : l'envoi est déjà fait
    run(&site.client, "UPDATE calendar_message SET state = 'pending', due_at = time::now() - 1s, lease = 'perdu';").await;
    let later = meeting("autre", JEAN, &[("NEEDS-ACTION", CLIENT)]);
    site.put("autre", &later).await;
    let messages = site.messages(2).await;
    assert!(calendar(&messages[1].2).contains("UID:autre"));
    for _ in 0..100 {
        let left: i64 = value(
            &site.client,
            "RETURN array::len(SELECT * FROM calendar_message WHERE state != 'sent')",
        )
        .await;
        if left == 0 {
            break;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    let sent: i64 = value(
        &site.client,
        "RETURN array::len(SELECT * FROM calendar_message WHERE state = 'sent')",
    )
    .await;
    assert_eq!(sent, 2);

    let gone = site
        .ask("DELETE", &format!("{}chantier.ics", site.agenda), "", "")
        .await;
    assert_eq!(gone.status, 204);
    let messages = site.messages(3).await;
    assert!(messages[2].2.contains("method=CANCEL"));
    assert!(calendar(&messages[2].2).contains("STATUS:CANCELLED"));

    // Réponse à un organisateur d'ailleurs, puis suppression sans réponse
    let invited = |status| meeting("client", CLIENT, &[(status, JEAN)]);
    site.put("client", &invited("NEEDS-ACTION")).await;
    site.put("client", &invited("ACCEPTED")).await;
    let messages = site.messages(4).await;
    assert_eq!(messages[3].1, CLIENT);
    assert!(messages[3].2.contains("method=REPLY"));
    assert!(calendar(&messages[3].2).contains(&format!("PARTSTAT=ACCEPTED:mailto:{JEAN}")));
    let address = format!("{}client.ics", site.agenda);
    let gone = site
        .ask("DELETE", &address, "Schedule-Reply: F\r\n", "")
        .await;
    assert_eq!(gone.status, 204);
    tokio::time::sleep(Duration::from_secs(2)).await;
    site.messages(4).await;
    site.stop().await;
    let logs = logs.text();
    assert!(logs.contains("envoi"), "{logs}");
    for hidden in [CLIENT, JEAN, "Réunion", "ailleurs.test"] {
        assert!(!logs.contains(hidden), "{hidden}");
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_failed_invitation_is_shown_in_the_meeting() {
    let site = Site::start("imip_failure").await;
    let guests = [
        ("NEEDS-ACTION", CLIENT),
        ("NEEDS-ACTION", "refuse@ailleurs.test"),
        ("NEEDS-ACTION", "perdu@inconnu.test"),
    ];
    site.put("chantier", &meeting("chantier", JEAN, &guests))
        .await;
    let (_, tag) = site.read("chantier").await;
    assert!(!tag.is_empty());
    site.messages(1).await;
    // Refusé par le serveur ; domaine qui n'existe pas
    site.shown("chantier", "SCHEDULE-STATUS=5.2:mailto:refuse@")
        .await;
    let (text, same) = site
        .shown("chantier", "SCHEDULE-STATUS=5.2:mailto:perdu@")
        .await;
    assert!(text.contains(&format!("SCHEDULE-STATUS=1.1:mailto:{CLIENT}")));
    assert_eq!(same, tag);

    // Accepté, puis rendu
    let submission: RecordId = value(
        &site.client,
        "RETURN (SELECT VALUE submission FROM ONLY mail_queue_recipient WHERE state = 'delivered' LIMIT 1)",
    )
    .await;
    run(
        &site.client,
        &format!(
            "LET $told = fn::mail_return_record({{ submission: '{}', items: [{{ final_recipient: '{CLIENT}', action: 'failed', status: '5.1.1' }}] }});
             IF !$told.ok OR $told.data.bounced != 1 {{ THROW 'avis refusé'; }};",
            submission.to_sql()
        ),
    )
    .await;
    let expected = format!("SCHEDULE-STATUS=5.2:mailto:{CLIENT}");
    let (_, same) = site.shown("chantier", &expected).await;
    assert_eq!(same, tag);

    // Une adresse vérifiée de Jean, que le courrier de l'organisation n'écrit pas
    run(
        &site.client,
        &format!("DELETE auth_address WHERE identity = auth_session:jean.identity; CREATE auth_address CONTENT {{ identity: auth_session:jean.identity, channel: 'email', value: '{JEAN_LOGIN}', usage: 'verification', verified_at: time::now() }};"),
    )
    .await;
    site.put(
        "refusee",
        &meeting("refusee", JEAN_LOGIN, &[("NEEDS-ACTION", CLIENT)]),
    )
    .await;
    let expected = format!("SCHEDULE-STATUS=3.8:mailto:{CLIENT}");
    site.shown("refusee", &expected).await;
    site.messages(1).await;
    site.stop().await;
}
