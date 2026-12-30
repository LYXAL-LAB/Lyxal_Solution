// SPDX-License-Identifier: AGPL-3.0-only

//! Invitations, réponses et annulations reçues par courrier dans l'hôte : un message remis en SMTP,
//! contrôlé par SPF et DMARC avec un DNS d'essai, puis l'agenda lu en CalDAV. Entre deux
//! organisations de l'installation, le courrier passe par la route locale, signé DKIM.

use std::cell::Cell;
use std::sync::Arc;
use std::time::Duration;

use base64::{engine::general_purpose::STANDARD, Engine};
use lyxal_auth::models::SessionCaller;
use lyxal_auth::{
    AppPasswordRequest, AppPasswordService, AppProtocol, AuthStore, SigningKeyService,
};
use lyxal_groupware::services::{MAIL_DKIM_SCHEDULE, MAIL_DKIM_TASK};
use lyxal_scheduler::SchedulerStore;
use lyxal_surreal::{RecordId, ToSql};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpStream;

use crate::dav::{basic, configured, Connection, Reply, HOST};
use crate::imip::{meeting, Site, CLIENT, JEAN};
use crate::mail_service::lenient_spam;
use crate::outbound::triggered;
use crate::submission::{run, value};
use crate::support::{smtp_listener, Captured};

const OLGA: &str = "olga@beta.test";
const OLGA_LOGIN: &str = "olga@exemple.fr";

/// Un message d'agenda : `text` sous `method`, dans un courrier de `from`.
fn mail(from: &str, method: &str, text: &str) -> String {
    let text = text.replace(
        "VERSION:2.0\r\n",
        &format!("VERSION:2.0\r\nMETHOD:{method}\r\n"),
    );
    announced(from, method, &text)
}

/// Courrier qui annonce `method`, quoi que dise `text`.
fn announced(from: &str, method: &str, text: &str) -> String {
    let body = STANDARD.encode(text);
    let lines: Vec<_> = body
        .as_bytes()
        .chunks(76)
        .map(|line| std::str::from_utf8(line).unwrap())
        .collect();
    let part = format!(
        "--b\r\nContent-Type: text/calendar; charset=UTF-8; method={method}\r\nContent-Transfer-Encoding: base64\r\n\r\n{}\r\n",
        lines.join("\r\n")
    );
    around(from, &part)
}

fn around(from: &str, parts: &str) -> String {
    format!(
        "From: <{from}>\r\nTo: <{JEAN}>\r\nSubject: Rendez-vous\r\nMessage-ID: <{}@ailleurs.test>\r\nDate: Mon, 04 Jan 2027 09:00:00 +0000\r\nMIME-Version: 1.0\r\nContent-Type: multipart/alternative; boundary=b\r\n\r\n--b\r\nContent-Type: text/plain\r\n\r\nBonjour.\r\n{parts}--b--\r\n",
        rand_id()
    )
}

fn rand_id() -> String {
    static NEXT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(1);
    let next = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    format!("m{next}")
}

fn sequence(text: &str, number: u32) -> String {
    let stamp = format!(
        "SEQUENCE:{number}\r\nDTSTAMP:202701{:02}T000000Z",
        number + 1
    );
    text.replace("DTSTAMP:20270101T000000Z", &stamp)
}

/// Ce que Jean a dans son agenda sous cet `UID`, déplié.
async fn found(site: &Site, uid: &str) -> Option<String> {
    let body = format!("<c:calendar-query xmlns:d=\"DAV:\" xmlns:c=\"urn:ietf:params:xml:ns:caldav\"><d:prop><c:calendar-data/></d:prop><c:filter><c:comp-filter name=\"VCALENDAR\"><c:comp-filter name=\"VEVENT\"><c:prop-filter name=\"UID\"><c:text-match>{uid}</c:text-match></c:prop-filter></c:comp-filter></c:comp-filter></c:filter></c:calendar-query>");
    let reply = site
        .ask(
            "REPORT",
            &site.agenda,
            "Depth: 1\r\nContent-Type: application/xml\r\n",
            &body,
        )
        .await;
    assert_eq!(reply.status, 207, "{}", reply.body);
    let text = reply
        .body
        .replace("&#13;", "")
        .replace('\r', "")
        .replace("\n ", "");
    text.contains(&format!("UID:{uid}\n")).then_some(text)
}

/// Un nœud qui reçoit du courrier ; le client est dans le carnet de Jean.
struct Post {
    site: Site,
    received: Cell<i64>,
}

impl Post {
    async fn start(name: &str) -> Self {
        let site = Site::start_with(name, &smtp_listener("smtp", "")).await;
        lenient_spam(&site.client).await;
        let post = Self {
            site,
            received: Cell::new(0),
        };
        post.card("client", CLIENT).await;
        post
    }

    async fn card(&self, name: &str, address: &str) {
        let home = self.site.agenda.replace("/calendars/", "/contacts/");
        let home = home.trim_end_matches("agenda/");
        self.site.ask("PROPFIND", home, "Depth: 1\r\n", "").await;
        let card = format!(
            "BEGIN:VCARD\r\nVERSION:3.0\r\nUID:{name}\r\nFN:{name}\r\nN:{name};;;;\r\nEMAIL:{address}\r\nEND:VCARD\r\n"
        );
        let path = format!("{home}contacts/{name}.vcf");
        let made = self
            .site
            .ask("PUT", &path, "Content-Type: text/vcard\r\n", &card)
            .await;
        assert_eq!(made.status, 201, "{}", made.body);
    }

    /// Remet un message de `sender` (enveloppe) à Jean, et attend que les agendas l'aient traité.
    async fn give(&self, sender: &str, message: &str) {
        self.send(sender, message).await;
        self.received.set(self.received.get() + 1);
        self.settled().await;
    }

    async fn send(&self, sender: &str, message: &str) {
        let address = self.site.started.mail.local_addrs("smtp")[0];
        let mut stream = BufReader::new(TcpStream::connect(address).await.unwrap());
        let body = format!("{message}.\r\n");
        let commands = [
            ("", "220"),
            ("EHLO poste.ailleurs.test\r\n", "250"),
            (&format!("MAIL FROM:<{sender}>\r\n"), "250"),
            (&format!("RCPT TO:<{JEAN}>\r\n"), "250"),
            ("DATA\r\n", "354"),
            (&body, "250"),
            ("QUIT\r\n", "221"),
        ];
        for (command, expected) in commands {
            stream
                .get_mut()
                .write_all(command.as_bytes())
                .await
                .unwrap();
            let mut line = String::new();
            loop {
                line.clear();
                stream.read_line(&mut line).await.unwrap();
                if line.as_bytes().get(3) != Some(&b'-') {
                    break;
                }
            }
            assert!(line.starts_with(expected), "{expected} : {line}");
        }
    }

    async fn settled(&self) {
        for _ in 0..300 {
            let state: String = value(
                &self.site.client,
                "RETURN array::join([
                    array::len(SELECT * FROM event_delivery WHERE subscription.handler_name = 'calendar.mail_received' AND status = 'delivered'),
                    array::len(SELECT * FROM event_delivery WHERE subscription.handler_name = 'calendar.mail_received' AND status IN ['failed', 'dead_letter', 'dropped']),
                    array::len(SELECT * FROM calendar_message WHERE state = 'pending')
                 ], ' ');",
            )
            .await;
            let state: Vec<i64> = state.split(' ').map(|one| one.parse().unwrap()).collect();
            assert_eq!(state[1], 0, "un événement en échec");
            if state[0] >= self.received.get() && state[2] == 0 {
                return;
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        panic!("courrier non traité");
    }

    /// Lignes rangées dans la file des agendas.
    async fn queued(&self) -> i64 {
        value(
            &self.site.client,
            "RETURN array::len(SELECT * FROM calendar_message WHERE by_mail)",
        )
        .await
    }
}

// Un seul fil : le journal capturé est celui de ce fil
#[tokio::test]
async fn an_invitation_received_by_mail_enters_the_calendar() {
    let (logs, _guard): (Captured, _) = crate::support::capture_logs();
    let post = Post::start("imip_received").await;
    // Le client prétend que Jean a accepté : il n'a encore rien répondu
    let first = meeting(
        "visite",
        CLIENT,
        &[("ACCEPTED", CLIENT), ("ACCEPTED", JEAN)],
    );
    post.give(CLIENT, &mail(CLIENT, "REQUEST", &first)).await;
    let text = found(&post.site, "visite").await.unwrap();
    assert!(
        text.contains(&format!("PARTSTAT=NEEDS-ACTION:mailto:{JEAN}")),
        "{text}"
    );
    assert!(text.contains(&format!("PARTSTAT=ACCEPTED:mailto:{CLIENT}")));
    assert!(!text.contains("METHOD:"));

    // Le même message annoncé deux fois, puis le même courrier renvoyé : rien ne change
    run(
        &post.site.client,
        "LET $first = (SELECT event_type, producer, source, payload FROM ONLY event_outbox WHERE event_type = 'mail.message.received' LIMIT 1);
         LET $again = fn::event_publish(object::extend($first, { event_id: rand::uuid::v7(), metadata: {} }));
         IF !$again.ok { THROW <string> $again.error; };",
    )
    .await;
    post.received.set(post.received.get() + 1);
    post.settled().await;
    assert_eq!(post.queued().await, 1);
    post.give(CLIENT, &mail(CLIENT, "REQUEST", &first)).await;
    assert_eq!(post.queued().await, 2);
    assert_eq!(found(&post.site, "visite").await.unwrap(), text);

    // Jean répond peut-être ; le client renvoie sa version, où il aurait accepté
    let path = text
        .split("href>")
        .nth(1)
        .unwrap()
        .split("</")
        .next()
        .unwrap()
        .to_string();
    let copy = post.site.ask("GET", &path, "", "").await.body;
    let maybe = copy.replace("PARTSTAT=NEEDS-ACTION", "PARTSTAT=TENTATIVE");
    let done = post
        .site
        .ask("PUT", &path, "Content-Type: text/calendar\r\n", &maybe)
        .await;
    assert_eq!(done.status, 204, "{}", done.body);
    post.give(CLIENT, &mail(CLIENT, "REQUEST", &first)).await;
    let text = found(&post.site, "visite").await.unwrap();
    assert!(text.contains("PARTSTAT=TENTATIVE"), "{text}");

    // Mise à jour, puis une version dépassée
    let moved = |hour: &str, number| {
        let text = first.replace("T090000Z", &format!("T{hour}0000Z"));
        mail(CLIENT, "REQUEST", &sequence(&text, number))
    };
    post.give(CLIENT, &moved("14", 2)).await;
    let updated = found(&post.site, "visite").await.unwrap();
    assert!(updated.contains("20270110T140000Z"), "{updated}");
    post.give(CLIENT, &moved("16", 1)).await;
    assert_eq!(found(&post.site, "visite").await.unwrap(), updated);

    // Annulation d'un autre que l'organisateur, même connu, puis de l'organisateur
    post.card("autre", "autre@ailleurs.test").await;
    let cancel = |organizer: &str| {
        let guests = [("NEEDS-ACTION", JEAN)];
        let text = sequence(&meeting("visite", organizer, &guests), 3);
        text.replace("SUMMARY", "STATUS:CANCELLED\r\nSUMMARY")
    };
    for organizer in [CLIENT, "autre@ailleurs.test"] {
        let forged = mail("autre@ailleurs.test", "CANCEL", &cancel(organizer));
        post.give("autre@ailleurs.test", &forged).await;
        assert_eq!(found(&post.site, "visite").await.unwrap(), updated);
    }
    post.give(CLIENT, &mail(CLIENT, "CANCEL", &cancel(CLIENT)))
        .await;
    let cancelled = found(&post.site, "visite").await.unwrap();
    assert!(cancelled.contains("STATUS:CANCELLED"), "{cancelled}");
    post.site.stop().await;

    let logs = logs.text();
    for hidden in [CLIENT, JEAN, "autre@", "Réunion", "visite"] {
        assert!(!logs.contains(hidden), "{hidden}");
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_reply_received_by_mail_is_shown_in_the_meeting() {
    let post = Post::start("imip_reply").await;
    let guests = [
        ("NEEDS-ACTION", CLIENT),
        ("NEEDS-ACTION", "tiers@sansdmarc.test"),
    ];
    let mine = sequence(&meeting("chantier", JEAN, &guests), 2);
    post.site.put("chantier", &mine).await;
    let answer = |guest: &str, status: &str, number| {
        let text = sequence(&meeting("chantier", JEAN, &[(status, guest)]), number);
        // Répondu après l'envoi
        text.replace("DTSTAMP:202701", "DTSTAMP:202702")
    };
    let waiting = format!("PARTSTAT=NEEDS-ACTION:mailto:{CLIENT}");
    let untouched = |text: &str| {
        let text = text.replace(";SCHEDULE-STATUS=1.1", "");
        assert!(text.contains(&waiting), "{text}");
        assert!(
            !text.contains("ACCEPTED") && !text.contains("DECLINED"),
            "{text}"
        );
    };

    // Un autre répond pour le client, un inconnu s'invite, l'expéditeur est falsifié, DMARC
    // est absent, la réunion a changé depuis
    let refused = [
        ("autre@ailleurs.test", "autre@ailleurs.test", CLIENT, 2),
        (
            "autre@ailleurs.test",
            "autre@ailleurs.test",
            "autre@ailleurs.test",
            2,
        ),
        ("x@pirate.test", CLIENT, CLIENT, 2),
        (
            "tiers@sansdmarc.test",
            "tiers@sansdmarc.test",
            "tiers@sansdmarc.test",
            2,
        ),
        (CLIENT, CLIENT, CLIENT, 1),
    ];
    for (envelope, from, guest, number) in refused {
        let message = mail(from, "REPLY", &answer(guest, "ACCEPTED", number));
        post.give(envelope, &message).await;
        untouched(&post.site.read("chantier").await.0);
    }
    // Une réponse à une réunion que Jean n'a pas
    let absent = answer(CLIENT, "ACCEPTED", 2).replace("UID:chantier", "UID:absente");
    post.give(CLIENT, &mail(CLIENT, "REPLY", &absent)).await;
    assert!(found(&post.site, "absente").await.is_none());

    let accepted = || mail(CLIENT, "REPLY", &answer(CLIENT, "ACCEPTED", 2));
    post.give(CLIENT, &accepted()).await;
    let (text, tag) = post.site.read("chantier").await;
    assert!(text.contains("PARTSTAT=ACCEPTED"), "{text}");
    post.give(CLIENT, &accepted()).await;
    assert_eq!(post.site.read("chantier").await, (text, tag));
    post.site.stop().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn mail_that_may_not_act_changes_nothing() {
    let post = Post::start("imip_refused").await;
    let unknown = "inconnu@ailleurs.test";
    let from = |organizer: &str| meeting("piege", organizer, &[("NEEDS-ACTION", JEAN)]);
    let sent = |organizer: &str| mail(organizer, "REQUEST", &from(organizer));
    post.card("tiers", "tiers@sansdmarc.test").await;

    let crowd: String = (0..1_000)
        .map(|n| format!("ATTENDEE:mailto:n{n}@ailleurs.test\r\n"))
        .collect();
    let crowd = from(CLIENT).replace("END:VEVENT", &format!("{crowd}END:VEVENT"));
    let deep = from(CLIENT).replace("END:VEVENT", &"BEGIN:VALARM\r\n".repeat(20_000));
    let long = format!("DESCRIPTION:{}\r\nEND:VEVENT", "x".repeat(1_200_000));
    let long = from(CLIENT).replace("END:VEVENT", &long);
    let part = |method: &str| {
        let text = from(CLIENT).replace("VERSION:2.0", &format!("VERSION:2.0\r\nMETHOD:{method}"));
        format!("--b\r\nContent-Type: text/calendar; method={method}\r\n\r\n{text}")
    };
    let refused = [
        ("inconnu", unknown, sent(unknown)),
        ("expéditeur falsifié", "x@pirate.test", sent(CLIENT)),
        (
            "DMARC absent",
            "tiers@sansdmarc.test",
            sent("tiers@sansdmarc.test"),
        ),
        (
            "organisateur différent",
            CLIENT,
            mail(CLIENT, "REQUEST", &from("autre@ailleurs.test")),
        ),
        (
            "lui-même invité par un autre",
            CLIENT,
            mail(CLIENT, "REQUEST", &from(JEAN)),
        ),
        (
            "méthodes différentes",
            CLIENT,
            announced(
                CLIENT,
                "REQUEST",
                &from(CLIENT).replace("VERSION:2.0", "VERSION:2.0\r\nMETHOD:CANCEL"),
            ),
        ),
        (
            "deux agendas",
            CLIENT,
            around(CLIENT, &format!("{}{}", part("REQUEST"), part("CANCEL"))),
        ),
        (
            "publication",
            CLIENT,
            mail(CLIENT, "PUBLISH", &from(CLIENT)),
        ),
        (
            "contre-proposition",
            CLIENT,
            mail(CLIENT, "COUNTER", &from(CLIENT)),
        ),
        ("mille invités", CLIENT, mail(CLIENT, "REQUEST", &crowd)),
        ("imbriqué", CLIENT, mail(CLIENT, "REQUEST", &deep)),
        ("trop long", CLIENT, mail(CLIENT, "REQUEST", &long)),
    ];
    for (case, envelope, message) in refused {
        post.give(envelope, &message).await;
        assert!(found(&post.site, "piege").await.is_none(), "{case}");
    }
    // Rangés puis refusés par le moteur : les deux seuls que rien n'écarte avant
    assert_eq!(post.queued().await, 2);

    // Indésirable ; puis retenu en quarantaine et libéré par Jean : le verdict reste
    let scores = async |set: &str| {
        let set = format!("LET $set = fn::mail_settings_set({{ {set} }}); IF !$set.ok {{ THROW <string> $set.error; }};");
        run(&post.site.client, &set).await;
    };
    scores("spam_junk_score: 0").await;
    post.send(CLIENT, &sent(CLIENT)).await;
    scores("spam_junk_score: 0, spam_quarantine_score: 0").await;
    post.send(CLIENT, &sent(CLIENT)).await;
    run(
        &post.site.client,
        "LET $held = (SELECT VALUE id FROM mail_quarantine);
         IF array::len($held) != 1 { THROW <string> $held; };
         LET $freed = fn::mail_quarantine_release({ quarantine: <string> $held[0] });
         IF !$freed.ok { THROW <string> $freed.error; };",
    )
    .await;
    scores("spam_junk_score: 100, clear: ['spam_quarantine_score']").await;
    post.received.set(post.received.get() + 2);
    post.settled().await;
    let verdicts: String = value(
        &post.site.client,
        "RETURN array::join(array::sort((SELECT VALUE reception.spam.verdict FROM mail_message WHERE reception.spam.verdict IN ['junk', 'quarantine'])), ' ')",
    )
    .await;
    assert_eq!(verdicts, "junk quarantine");
    assert!(found(&post.site, "piege").await.is_none());
    assert_eq!(post.queued().await, 2);

    // Une règle énorme est rangée comme elle est, sans être déroulée
    let endless = from(CLIENT).replace("UID:piege", "UID:regle").replace(
        "END:VEVENT",
        "RRULE:FREQ=SECONDLY;COUNT=2000000000\r\nEND:VEVENT",
    );
    let started = std::time::Instant::now();
    post.give(CLIENT, &mail(CLIENT, "REQUEST", &endless)).await;
    assert!(started.elapsed() < Duration::from_secs(15));
    assert_eq!(post.queued().await, 3);
    post.site.stop().await;
}

/// Olga, d'une autre organisation de la même installation : son mot de passe et son agenda.
async fn olga(site: &Site, name: &str) -> (String, String) {
    run(
        &site.client,
        "CREATE auth_organization:beta CONTENT { slug: 'beta', name: 'Beta Bois' };
         CREATE auth_organization_domain:beta CONTENT { organization: auth_organization:beta, domain: 'beta.test', state: 'verified', challenge_hash: 'af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262' };
         fn::auth_identity_create({ traits: { email: 'olga@exemple.fr' }, organization: 'auth_organization:beta' });
         LET $olga = (SELECT VALUE identity FROM ONLY auth_credential_identifier WHERE value = 'olga@exemple.fr' LIMIT 1);
         CREATE auth_session:olga CONTENT { identity: $olga, organization: auth_organization:beta, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d };
         LET $domain = <string> fn::mail_domain_create({ auth_domain: 'auth_organization_domain:beta' }).data.id;
         LET $made = fn::mail_account_create({ identity: <string> $olga, domain: $domain, local_part: 'olga' });
         IF !$made.ok { THROW $made.error.code; };",
    )
    .await;
    let identity: RecordId = value(
        &site.client,
        "SELECT VALUE identity FROM ONLY auth_session:olga",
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
        session: RecordId::parse_simple("auth_session:olga").unwrap(),
        identity: Some(identity.clone()),
        application: None,
        organization: Some(RecordId::parse_simple("auth_organization:beta").unwrap()),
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
    let password = issued.password.expose_secret().to_string();
    (password, format!("/dav/beta/calendars/{key}/agenda/"))
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn another_organization_of_the_installation_is_checked_like_any_other() {
    let post = Post::start("imip_local").await;
    let site = &post.site;
    let (password, agenda) = olga(site, "imip_local").await;
    let ask = async |method: &str, path: &str, headers: &str, body: &str| -> Reply {
        let headers = format!("{}{headers}", basic(OLGA_LOGIN, &password));
        let mut connection = Connection::open(site.https, HOST).await;
        connection.send(method, path, &headers, body).await;
        connection.reply().await
    };
    for home in [agenda.clone(), agenda.replace("/calendars/", "/contacts/")] {
        let home = home.trim_end_matches("agenda/").to_string();
        let listed = ask("PROPFIND", &home, "Depth: 1\r\n", "").await;
        assert_eq!(listed.status, 207, "{}", listed.body);
    }
    let card = format!(
        "{}contacts/jean.vcf",
        agenda
            .replace("/calendars/", "/contacts/")
            .trim_end_matches("agenda/")
    );
    let text = format!("BEGIN:VCARD\r\nVERSION:3.0\r\nUID:jean\r\nFN:Jean\r\nN:Jean;;;;\r\nEMAIL:{JEAN}\r\nEND:VCARD\r\n");
    let made = ask("PUT", &card, "Content-Type: text/vcard\r\n", &text).await;
    assert_eq!(made.status, 201, "{}", made.body);
    let members = async || {
        let listed = ask("PROPFIND", &agenda, "Depth: 1\r\n", "").await.body;
        let paths = listed.split("href>").filter(|one| one.contains(".ics</"));
        let paths = paths.map(|one| one.split("</").next().unwrap_or_default().to_string());
        paths.collect::<Vec<_>>()
    };
    let handled = async |count: i64| {
        post.received.set(count);
        post.settled().await;
    };

    // Sans signature DKIM, rien ne prouve que Jean écrit : l'invitation reste dans la boîte
    let guests = [("NEEDS-ACTION", OLGA)];
    site.put("premiere", &meeting("premiere", JEAN, &guests))
        .await;
    handled(1).await;
    assert!(members().await.is_empty());

    // Clés des deux domaines en service, comme après leur publication
    let scheduler = SchedulerStore::new(site.client.clone());
    triggered(&scheduler, MAIL_DKIM_TASK, MAIL_DKIM_SCHEDULE).await;
    run(
        &site.client,
        "FOR $key IN (SELECT VALUE <string> id FROM mail_dkim_key) {
             LET $done = fn::mail_dkim_key_activate({ key: $key });
             IF !$done.ok { THROW <string> $done.error; };
         };",
    )
    .await;
    site.put("commune", &meeting("commune", JEAN, &guests))
        .await;
    handled(2).await;
    let there = members().await;
    let [address] = &there[..] else {
        panic!("une réunion attendue : {there:?}");
    };
    let copy = ask("GET", address, "", "").await.body.replace("\r\n ", "");
    let waiting = format!("PARTSTAT=NEEDS-ACTION:mailto:{OLGA}");
    assert!(
        copy.contains("UID:commune") && copy.contains(&waiting),
        "{copy}"
    );

    // Olga accepte dans son agenda, Jean le voit dans le sien
    let accepted = copy.replace(&waiting, &format!("PARTSTAT=ACCEPTED:mailto:{OLGA}"));
    let done = ask("PUT", address, "Content-Type: text/calendar\r\n", &accepted).await;
    assert_eq!(done.status, 204, "{}", done.body);
    let (text, _) = site.shown("commune", "PARTSTAT=ACCEPTED").await;
    assert!(text.contains(&format!("mailto:{OLGA}")), "{text}");
    post.site.stop().await;
}
