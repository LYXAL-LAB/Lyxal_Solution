// SPDX-License-Identifier: AGPL-3.0-only

//! Invitations envoyées par courrier : ce qui est mis dans la file de `lyxal_mail`, relu par un
//! lecteur de courrier, et ce que la réunion dit de l'envoi.

use crate::{
    invitations::{meeting, read, team, DEPTH},
    support::{event, Bench, Person},
};
use lyxal_mail_proto::spam::{
    Analysis, Answer, DkimResult, DkimSignature, DmarcResult, IprevResult, MessageTexts, RuleSet,
    SpamInput, SpfResult, TextLimits,
};
use mail_parser::MessageParser;
use surrealdb::types::RecordId;

const MEETING: &str = "agenda/reunion.ics";
const CLIENT: &str = "client@ailleurs.test";

/// Anne et Bruno, avec un compte de courrier.
pub async fn correspondents() -> (Bench, Person, Person) {
    let (bench, anne, bruno) = team().await;
    bench.mailbox("anne").await;
    bench.mailbox("bruno").await;
    (bench, anne, bruno)
}

pub struct Mail {
    pub raw: String,
    pub from: (Option<String>, String),
    pub to: Vec<String>,
    pub subject: String,
    pub text: String,
    pub html: Option<String>,
    /// Méthode annoncée et iCalendar déplié.
    pub method: String,
    pub calendar: String,
    pub attached: Option<String>,
}

fn opened(raw: Vec<u8>) -> Mail {
    let message = MessageParser::default().parse(&raw).unwrap();
    let from = message.from().unwrap();
    let from = from.first().unwrap();
    let parts = message.parts().filter(|part| {
        part.content_type()
            .is_some_and(|kind| kind.ctype() == "text" && kind.subtype() == Some("calendar"))
    });
    let [calendar] = &parts.collect::<Vec<_>>()[..] else {
        panic!("une partie text/calendar attendue");
    };
    let kind = calendar.content_type().unwrap();
    assert_eq!(kind.attribute("charset"), Some("UTF-8"));
    let content = calendar.text().unwrap().to_string();
    let attached = message.attachments().find(|part| {
        part.content_type()
            .is_some_and(|kind| kind.subtype() == Some("ics"))
    });
    let attached = attached.map(|part| {
        assert_eq!(part.attachment_name(), Some("invite.ics"));
        assert_eq!(part.decoded().as_ref(), content.as_bytes());
        content.clone()
    });
    let to = message.to().unwrap();
    let to = to.mailboxes();
    Mail {
        from: (
            from.name().map(str::to_string),
            from.address().unwrap().to_string(),
        ),
        to: to.map(|one| one.address().unwrap().to_string()).collect(),
        subject: message.subject().unwrap().to_string(),
        html: message.body_html(0).map(|html| html.to_string()),
        text: message.body_text(0).unwrap().replace("\r\n", "\n"),
        method: kind.attribute("method").unwrap().to_string(),
        calendar: content.replace("\r\n ", ""),
        attached,
        raw: String::from_utf8(raw).unwrap(),
    }
}

pub async fn mails(bench: &Bench) -> Vec<Mail> {
    let queued = bench.queued().await.into_iter();
    queued
        .map(|(sender, raw)| {
            let mail = opened(raw);
            assert_eq!(mail.from.1, sender);
            mail
        })
        .collect()
}

/// Le dernier courrier mis en file.
pub async fn last(bench: &Bench, count: usize) -> Mail {
    let mut mails = mails(bench).await;
    assert_eq!(mails.len(), count);
    mails.pop().unwrap()
}

async fn put(person: &Person, text: &str) {
    let done = person.put(MEETING, text).await;
    assert!(matches!(done.status, 201 | 204), "{}", done.body);
}

/// Réunion à Paris, au titre, au nom et au lieu hostiles.
fn hostile() -> String {
    let text = meeting(&[CLIENT, "autre@ailleurs.test"]);
    text.replace(
        "SUMMARY:Chantier\r\n",
        "SUMMARY:Toiture «\u{a0}été\u{a0}»\\nBcc: pirate@mal.test\r\n\
         LOCATION:12\\, rue Haute\\nX-Lieu: 1\r\nDESCRIPTION:Bonjour\\, voici le plan.\\n.\\nÀ jeudi\r\n",
    )
    .replace(
        "ORGANIZER:",
        "ORGANIZER;CN=\"Anne Dupré^nBcc: pirate@mal.test\":",
    )
    .replace(
        "DTSTART:20270110T090000Z\r\nDTEND:20270110T100000Z",
        "DTSTART;TZID=Europe/Paris:20270709T100000\r\nDTEND;TZID=Europe/Paris:20270709T113000",
    )
}

#[tokio::test(flavor = "multi_thread")]
async fn a_guest_from_elsewhere_gets_a_mail() {
    let (bench, anne, _) = correspondents().await;
    put(&anne, &hostile()).await;
    let mine = read(&anne, MEETING).await;
    for guest in [CLIENT, "autre@ailleurs.test"] {
        assert!(
            mine.contains(&format!("SCHEDULE-STATUS=1.1:mailto:{guest}")),
            "{mine}"
        );
    }
    assert_eq!(bench.deliver().await, 2);

    let mails = mails(&bench).await;
    let mut reached: Vec<_> = mails.iter().flat_map(|mail| mail.to.clone()).collect();
    reached.sort();
    assert_eq!(reached, ["autre@ailleurs.test", CLIENT]);
    let mail = mails.iter().find(|mail| mail.to == [CLIENT]).unwrap();
    assert_eq!(mail.from.1, "anne@lyxal.test");
    assert_eq!(
        mail.from.0.as_deref(),
        Some("Anne Dupré Bcc: pirate@mal.test")
    );
    assert_eq!(
        mail.subject,
        "Invitation : Toiture « été » Bcc: pirate@mal.test"
    );
    let text = mail.text.replace('\u{202f}', " ");
    assert_eq!(
        text,
        "Anne Dupré Bcc: pirate@mal.test vous invite.\n\nToiture « été » Bcc: pirate@mal.test\n\
         Date : 9 juillet 2027 10:00 – 11:30 (Europe/Paris)\n\
         Lieu : 12, rue Haute X-Lieu: 1\n\nBonjour, voici le plan.\n.\nÀ jeudi\n"
    );
    assert_eq!(mail.method, "REQUEST");
    assert!(mail.calendar.contains("METHOD:REQUEST"));
    assert!(!mail.calendar.contains("SCHEDULE-STATUS"));
    assert!(mail.attached.is_some());

    // Rien d'un utilisateur ne devient un en-tête ; les autres invités ne sont que dans l'agenda
    let (head, _) = mail.raw.split_once("\r\n\r\n").unwrap();
    let names: Vec<_> = head
        .lines()
        .filter(|line| !line.starts_with(' '))
        .map(|line| line.split_once(':').unwrap().0)
        .collect();
    assert_eq!(
        names,
        [
            "From",
            "To",
            "Subject",
            "Auto-Submitted",
            "MIME-Version",
            "Content-Type"
        ]
    );
    assert!(!head.contains("pirate") && !mail.text.contains("autre@"));
    assert!(!mail.raw.lines().any(|line| line.starts_with("Bcc")));
    assert!(mail.raw.is_ascii() && mail.raw.lines().all(|line| line.len() <= 78));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_mail_says_what_changed() {
    let (bench, anne, _) = correspondents().await;
    let sent = meeting(&[CLIENT]);
    put(&anne, &sent).await;
    bench.deliver().await;
    assert_eq!(last(&bench, 1).await.subject, "Invitation : Chantier");
    let moved = sent.replace("T090000Z", "T093000Z");
    put(&anne, &moved).await;
    bench.deliver().await;
    let mail = last(&bench, 2).await;
    assert_eq!(mail.subject, "Nouvelle date : Chantier");
    assert!(mail
        .text
        .contains("anne@lyxal.test a changé les dates de cette invitation."));
    assert!(
        mail.text.contains("10 janvier 2027 09:30 – 10:00 (UTC)"),
        "{}",
        mail.text
    );
    assert_eq!(mail.from.0, None);

    // Écrit deux fois à l'identique : une nouvelle de trop
    put(&anne, &moved).await;
    assert_eq!(bench.deliver().await, 0);
    put(&anne, &moved.replace("Chantier", "Toiture")).await;
    bench.deliver().await;
    assert_eq!(last(&bench, 3).await.subject, "Mise à jour : Toiture");

    let gone = anne.send("DELETE", MEETING, &[], "").await;
    assert_eq!(gone.status, 204);
    bench.deliver().await;
    let mail = last(&bench, 4).await;
    assert_eq!(
        (mail.subject.as_str(), mail.method.as_str()),
        ("Annulé : Toiture", "CANCEL")
    );
    assert!(mail.calendar.contains("STATUS:CANCELLED") && mail.attached.is_some());
}

/// Le HTML dit la même chose que le texte, et rien ne s'y exécute ; un titre et un nom ordinaires
/// sont écrits en clair.
#[tokio::test(flavor = "multi_thread")]
async fn a_mail_has_a_page_and_plain_headers() {
    let (bench, anne, _) = correspondents().await;
    let long = "Point <b>gros oeuvre</b> & \"second\" lot avec toutes les entreprises du chantier de la rue Haute";
    let sent = meeting(&[CLIENT])
        .replace("SUMMARY:Chantier", &format!("SUMMARY:{long}"))
        .replace("ORGANIZER:", "ORGANIZER;CN=\"Anne O'Brien, AMO\":");
    put(&anne, &sent).await;
    bench.deliver().await;
    let mail = last(&bench, 1).await;
    assert_eq!(mail.subject, format!("Invitation : {long}"));
    assert_eq!(mail.from.0.as_deref(), Some("Anne O'Brien, AMO"));
    assert!(!mail.raw.contains("=?UTF-8?"), "{}", mail.raw);
    assert!(mail.raw.lines().all(|line| line.len() <= 78));
    let html = mail.html.unwrap();
    assert!(html.contains("<html lang=\"fr\">"), "{html}");
    assert!(html.contains("Point &lt;b&gt;gros oeuvre&lt;/b&gt; &amp; &quot;second&quot;"));
    assert!(html.contains("Anne O&#39;Brien, AMO vous invite.</p>\r\n<p>Point"));
    assert!(!html.contains("<b>") && !html.contains("href"));
}

/// Serveur qui envoie nos courriers.
const HOST: &str = "mx.exemple.fr";

/// Étiquettes et score de `raw` reçu d'un autre serveur, avec les règles livrées ; DKIM et DMARC
/// vérifiés.
fn score(rules: &RuleSet, raw: &str) -> (f32, String) {
    let raw =
        format!("Date: Sun, 20 Dec 2026 10:00:00 +0000\r\nMessage-ID: <0190e8@{HOST}>\r\n{raw}");
    let message = MessageParser::default().parse(&raw).unwrap();
    let from = message.from().unwrap().first().unwrap().address().unwrap();
    let to = message.to().unwrap().first().unwrap().address().unwrap();
    let domain = from.split_once('@').unwrap().1;
    let texts = MessageTexts::new(&message, TextLimits::default());
    let input = SpamInput {
        remote_ip: [192, 0, 2, 1].into(),
        ehlo_domain: Some(HOST),
        env_from: from,
        env_rcpt_to: vec![to],
        spf_mail_from: Some(SpfResult::Pass),
        spf_ehlo: Some(SpfResult::Pass),
        dkim: vec![DkimSignature {
            result: DkimResult::Pass,
            domain,
        }],
        dmarc: Some(DmarcResult::Pass),
        iprev: Some(IprevResult::Pass),
        iprev_ptr: Some(HOST),
        received_at: 1_797_760_810,
        ..SpamInput::default()
    };
    let analysis = Analysis::new(rules, &message, &texts, input);
    let answers = vec![Answer::Exists(true); analysis.questions().len()];
    let score = analysis.finish(&answers).score(rules.scores());
    (score.total, score.result_list())
}

/// Les courriers que nous écrivons, jugés par notre anti-spam tel que livré. Les domaines `.test`
/// des essais ne sont pas dans la liste des suffixes publics : l'expéditeur y est jugé invalide.
#[tokio::test(flavor = "multi_thread")]
async fn our_mails_are_not_junk() {
    let (bench, anne, bruno) = correspondents().await;
    let named = |text: String| text.replace("ORGANIZER:", "ORGANIZER;CN=Anne Martin:");
    let sent = named(meeting(&[CLIENT]));
    put(&anne, &sent).await;
    bench.deliver().await;
    put(&anne, &hostile()).await;
    bench.deliver().await;
    anne.send("DELETE", MEETING, &[], "").await;
    let invited = meeting(&["bruno@lyxal.test"]).replace("anne@lyxal.test", CLIENT);
    put(&bruno, &invited).await;
    put(
        &bruno,
        &invited.replace("NEEDS-ACTION;RSVP=TRUE", "ACCEPTED"),
    )
    .await;
    bench.deliver().await;
    let mails = mails(&bench).await;
    let methods: std::collections::BTreeSet<_> =
        mails.iter().map(|one| one.method.as_str()).collect();
    assert_eq!(
        methods.into_iter().collect::<Vec<_>>(),
        ["CANCEL", "REPLY", "REQUEST"]
    );

    let rules = RuleSet::embedded().unwrap();
    for mail in &mails {
        let (total, why) = score(&rules, &mail.raw.replace(".test", ".fr"));
        assert!(total < 0.0, "{} : {total} {why}", mail.subject);
        // Le même, d'un domaine qui n'existe pas : quatre points de plus, et rien d'autre
        let (tested, _) = score(&rules, &mail.raw);
        assert!((tested - total - 4.0).abs() < 0.01, "{tested} {total}");
    }
}

/// En anglais ; journées entières et longue série.
#[tokio::test(flavor = "multi_thread")]
async fn a_mail_speaks_the_language_of_its_author() {
    let (bench, anne, _) = correspondents().await;
    bench
        .run("UPDATE auth_identity:anne SET traits.locale = 'en';")
        .await;
    let sent = meeting(&[CLIENT])
        .replace("DTSTART:20270110T090000Z", "DTSTART;VALUE=DATE:20270110")
        .replace("DTEND:20270110T100000Z", "DTEND;VALUE=DATE:20270113")
        .replace("SUMMARY:Chantier\r\n", "");
    put(&anne, &sent).await;
    bench.deliver().await;
    let mail = last(&bench, 1).await;
    assert_eq!(mail.subject, "Invitation: Untitled");
    assert_eq!(
        mail.text,
        "anne@lyxal.test has invited you.\n\nUntitled\n\
         Date: January 10, 2027 – January 12, 2027\n"
    );

    let series = event("serie", "Weekly").replace(
        "SUMMARY:",
        "RRULE:FREQ=WEEKLY;COUNT=40\r\nORGANIZER:mailto:anne@lyxal.test\r\n\
         ATTENDEE:mailto:anne@lyxal.test\r\nATTENDEE:mailto:client@ailleurs.test\r\nSUMMARY:",
    );
    assert_eq!(anne.put("agenda/serie.ics", &series).await.status, 201);
    bench.deliver().await;
    let text = last(&bench, 2).await.text;
    assert!(text.contains("\nDates:\n- January 10, 2027 "), "{text}");
    assert!(text.ends_with("- and more dates\n"), "{text}");
    assert_eq!(text.matches("\n- ").count(), 11);
}

/// Bruno, invité par quelqu'un d'ailleurs.
#[tokio::test(flavor = "multi_thread")]
async fn a_guest_answers_an_organizer_from_elsewhere() {
    let (bench, _, bruno) = correspondents().await;
    let invited = meeting(&["bruno@lyxal.test"]).replace("anne@lyxal.test", CLIENT);
    put(&bruno, &invited).await;
    assert_eq!(bench.deliver().await, 0);
    for (count, (status, subject, sentence)) in [
        (
            "ACCEPTED",
            "Accepté : Chantier",
            "a accepté votre invitation.",
        ),
        ("TENTATIVE", "Peut-être : Chantier", "viendra peut-être."),
        (
            "DECLINED",
            "Refusé : Chantier",
            "a refusé votre invitation.",
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let said = invited.replace("NEEDS-ACTION;RSVP=TRUE", status);
        put(&bruno, &said).await;
        let mine = read(&bruno, MEETING).await;
        assert!(
            mine.contains(&format!("ORGANIZER;SCHEDULE-STATUS=1.1:mailto:{CLIENT}")),
            "{mine}"
        );
        assert_eq!(bench.deliver().await, 1);
        let mail = last(&bench, count + 1).await;
        assert_eq!(
            (mail.subject.as_str(), &mail.to[..]),
            (subject, &[CLIENT.to_string()][..])
        );
        assert_eq!(mail.method, "REPLY");
        assert!(mail
            .text
            .starts_with(&format!("bruno@lyxal.test {sentence}")));
        assert!(mail.calendar.contains(&format!("PARTSTAT={status}")));
        assert!(mail.attached.is_none());
    }

    // Supprimer sans répondre, puis en répondant
    for (says, count) in [("F", 3), ("T", 4)] {
        let said = invited.replace("NEEDS-ACTION;RSVP=TRUE", "ACCEPTED");
        if says == "T" {
            put(&bruno, &said.replace("UID:reunion", "UID:autre")).await;
            bench.deliver().await;
        }
        let gone = bruno
            .send("DELETE", MEETING, &[("schedule-reply", says)], "")
            .await;
        assert_eq!(gone.status, 204);
        bench.deliver().await;
        let sent = mails(&bench).await;
        let declined = sent
            .iter()
            .filter(|mail| mail.subject.starts_with("Refusé"));
        assert_eq!(declined.count(), count - 2, "{says}");
    }
}

/// Un message repris après un arrêt retrouve l'envoi déjà en file.
#[tokio::test(flavor = "multi_thread")]
async fn a_mail_sent_again_is_sent_once() {
    let (bench, anne, _) = correspondents().await;
    put(&anne, &meeting(&[CLIENT])).await;
    assert_eq!(bench.deliver().await, 1);
    bench
        .run("UPDATE calendar_message SET state = 'pending', due_at = time::now() - 1s, lease = NONE;")
        .await;
    assert_eq!(bench.deliver().await, 1);
    let states: Vec<String> = bench
        .values("SELECT VALUE state FROM calendar_message;")
        .await;
    assert_eq!(states, ["sent"]);
    assert_eq!(mails(&bench).await.len(), 1);
    let all: Vec<RecordId> = bench.values("SELECT VALUE id FROM mail_submission;").await;
    assert_eq!(all.len(), 1);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_failure_is_shown_in_the_meeting() {
    let (bench, anne, bruno) = team().await;
    // Anne n'a pas de compte de courrier
    put(&anne, &meeting(&["bruno@lyxal.test", CLIENT])).await;
    let tag = async || {
        let reply = anne.send("GET", MEETING, &[], "").await;
        let tags = ["schedule-tag", "etag"].map(|name| reply.header(name).to_string());
        (tags[0].clone(), tags[1].clone())
    };
    let (kept, changed) = tag().await;
    bench.deliver().await;
    assert_eq!(bench.worker().note_failures().await.unwrap(), 1);
    let mine = read(&anne, MEETING).await;
    assert!(
        mine.contains("SCHEDULE-STATUS=3.8:mailto:client@ailleurs.test"),
        "{mine}"
    );
    assert!(mine.contains("SCHEDULE-STATUS=1.2:mailto:bruno@lyxal.test"));
    let (same, other) = tag().await;
    assert_eq!(same, kept);
    assert_ne!(other, changed);
    assert_eq!(bench.worker().note_failures().await.unwrap(), 0);
    let copy = crate::invitations::listed(&bruno, "agenda/")
        .await
        .remove(0);
    assert!(!read(&bruno, &copy).await.contains("SCHEDULE-STATUS"));

    // Le compte existe, l'invitation repart, puis le serveur de l'invité la refuse
    bench.mailbox("anne").await;
    put(&anne, &mine.replace("Chantier", "Toiture")).await;
    assert!(read(&anne, MEETING)
        .await
        .contains("SCHEDULE-STATUS=1.1:mailto:client"));
    bench.deliver().await;
    assert_eq!(bench.worker().note_failures().await.unwrap(), 0);
    bench
        .run("LET $sent = (SELECT VALUE id FROM calendar_message WHERE state = 'sent');
              LET $told = fn::calendar_message_outcome({ message: <string> $sent[0], status: '5.2', reason: 'mail_failed' });
              IF !$told.ok OR !$told.data.noted { THROW 'refus'; };")
        .await;
    assert_eq!(bench.worker().note_failures().await.unwrap(), 1);
    let mine = read(&anne, MEETING).await;
    assert!(
        mine.contains("SCHEDULE-STATUS=5.2:mailto:client@ailleurs.test"),
        "{mine}"
    );
    let told: Vec<String> = bench
        .values("SELECT VALUE event_type FROM event_outbox WHERE event_type = 'calendar.schedule.failed';")
        .await;
    assert_eq!(told.len(), 2);
}

/// Une réunion supprimée n'a plus où montrer un échec ; l'organisateur gère lui-même un invité
/// `SCHEDULE-AGENT=CLIENT`.
#[tokio::test(flavor = "multi_thread")]
async fn nothing_is_said_when_there_is_nothing_to_say() {
    let (bench, anne, _) = team().await;
    anne.send("PROPFIND", "", DEPTH, "").await;
    let own = meeting(&[CLIENT]).replace("RSVP=TRUE", "SCHEDULE-AGENT=CLIENT");
    put(&anne, &own).await;
    assert_eq!(bench.deliver().await, 0);
    put(&anne, &meeting(&[CLIENT])).await;
    let gone = anne.send("DELETE", MEETING, &[], "").await;
    assert_eq!(gone.status, 204);
    bench.deliver().await;
    assert_eq!(bench.worker().note_failures().await.unwrap(), 0);
    let states: Vec<String> = bench
        .values("SELECT VALUE state FROM calendar_message WHERE state != 'refused';")
        .await;
    assert!(states.is_empty(), "{states:?}");
}
