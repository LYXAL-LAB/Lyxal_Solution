// SPDX-License-Identifier: AGPL-3.0-only

//! Réponse d'absence d'un compte (sous-lot 12g) à la réception, par une vraie session SMTP et par la
//! route locale : une réponse par correspondant et par absence, silences, dates, script de la
//! personne laissé intact, message remis quand l'absence échoue.

use std::sync::Arc;

use lyxal_mail::dns::{MailResolver, StaticResolver};
use lyxal_mail::models::{MailDatetime, SubmissionOrigin, VacationSetParams};
use lyxal_mail::{MailStore, SieveEngine, SieveSettings};

use crate::outbound::{outbound, run, FakeMx, MxScript};
use crate::sieve::{install, mail, send, server, submissions};
use crate::smtp::{messages_in, people, HOSTNAME};
use crate::support::{bench, token, Bench, Person};

const PAUL: &str = "paul@ailleurs.test";
const JEAN: &str = "jean@alpha.test";

/// Absence en service, sans dates.
fn away(person: &Person) -> VacationSetParams {
    VacationSetParams {
        account: person.account.clone(),
        if_state: None,
        enabled: true,
        from_date: None,
        to_date: None,
        subject: Some("Absent jusqu'à lundi".into()),
        text_body: Some("De retour lundi.\n.\nJean".into()),
        html_body: None,
    }
}

async fn set(person: &Person, params: VacationSetParams) {
    let set = person.store.vacation_set(params).await;
    set.expect("absence réglée");
}

fn in_seconds(seconds: i64) -> Option<MailDatetime> {
    MailDatetime::from_timestamp(MailDatetime::now().timestamp() + seconds, 0)
}

/// Textes et état des scripts d'une personne.
async fn scripts(bench: &Bench) -> Vec<String> {
    bench
        .values("SELECT VALUE <string> [name, content, active, version, broken] FROM mail_sieve_script ORDER BY id;")
        .await
}

#[tokio::test]
async fn one_reply_per_person_and_per_absence_beside_the_script() {
    let bench = bench().await;
    let (_, jean, _) = people(&bench).await;
    install(
        &jean,
        "tri",
        "require \"imap4flags\";\r\nif header :contains \"subject\" \"suivi\" { addflag \"\\\\Flagged\"; }\r\n",
    )
    .await;
    let before = scripts(&bench).await;
    let server = server(&bench).await;
    let deliver = async |from: &str, subject: &str| {
        let reply = send(&server, from, &[JEAN], &mail(from, JEAN, subject)).await;
        assert!(reply.starts_with("250 "), "{reply}");
    };

    set(&jean, away(&jean)).await;
    for subject in ["un", "deux", "un"] {
        deliver(PAUL, subject).await;
    }
    deliver("anne@ailleurs.test", "trois").await;
    assert_eq!(submissions(&bench, "vacation").await, 2);
    // « un » envoyé deux fois : une seule copie
    assert_eq!(messages_in(&bench, &jean.inbox).await.len(), 3);

    // Texte corrigé : personne ne reçoit une seconde réponse ; remise en service : si
    let mut fixed = away(&jean);
    fixed.text_body = Some("De retour mardi.".into());
    set(&jean, fixed.clone()).await;
    deliver(PAUL, "quatre").await;
    assert_eq!(submissions(&bench, "vacation").await, 2);
    fixed.enabled = false;
    set(&jean, fixed.clone()).await;
    deliver("luc@ailleurs.test", "cinq").await;
    assert_eq!(submissions(&bench, "vacation").await, 2);
    fixed.enabled = true;
    set(&jean, fixed).await;
    deliver(PAUL, "six").await;
    assert_eq!(submissions(&bench, "vacation").await, 3);

    // Le script de la personne n'a jamais bougé, et il a filtré chaque message
    assert_eq!(scripts(&bench).await, before);
    let snapshot = server.handler.snapshot();
    assert_eq!(snapshot["sieve_absences"], 3, "{snapshot:?}");
    assert_eq!(snapshot["sieve_absences_skipped_period"], 2);
    assert_eq!(snapshot["sieve_executions"], 6);
    // Expéditeur vide, une seule adresse, la nôtre dans `From` ; aucune copie rangée
    let shape: bool = bench
        .value("RETURN array::all((SELECT sender, header_from, recipient_count FROM mail_submission WHERE origin = 'vacation'), |$s| $s.sender IS NONE AND $s.header_from == ['jean@alpha.test'] AND $s.recipient_count == 1);")
        .await;
    assert!(shape);
    let seen: Vec<String> = bench
        .values("SELECT VALUE <string> id FROM mail_sieve_seen;")
        .await;
    assert!(seen.iter().all(|id| !id.contains("paul")), "{seen:?}");
}

#[tokio::test]
async fn an_absence_starts_and_ends_at_its_dates() {
    let bench = bench().await;
    let (_, jean, _) = people(&bench).await;
    let server = server(&bench).await;
    for (rank, (from_date, to_date, answers)) in [
        (in_seconds(3_600), None, false),
        (None, in_seconds(-1), false),
        (in_seconds(-3_600), in_seconds(3_600), true),
    ]
    .into_iter()
    .enumerate()
    {
        let mut params = away(&jean);
        (params.from_date, params.to_date) = (from_date, to_date);
        set(&jean, params).await;
        let before = submissions(&bench, "vacation").await;
        let subject = format!("dates-{rank}");
        let reply = send(&server, PAUL, &[JEAN], &mail(PAUL, JEAN, &subject)).await;
        assert!(reply.starts_with("250 "), "{reply}");
        let sent = submissions(&bench, "vacation").await - before;
        assert_eq!(sent == 1, answers, "{rank}");
    }
}

#[tokio::test]
async fn an_absence_stays_silent_when_it_should() {
    let bench = bench().await;
    let (_, jean, _) = people(&bench).await;
    let server = server(&bench).await;
    set(&jean, away(&jean)).await;
    let with = |headers: &str, subject: &str| {
        let message = mail(PAUL, JEAN, subject);
        message.replacen("Date:", &format!("{headers}\r\nDate:"), 1)
    };
    let own = mail("Jean <jean@alpha.test>", JEAN, "soi");
    let report = with(
        "MIME-Version: 1.0\r\nContent-Type: multipart/report; report-type=delivery-status; boundary=b",
        "avis",
    );
    for (what, from, message) in [
        ("expéditeur vide", "", mail(PAUL, JEAN, "vide")),
        (
            "automatique",
            PAUL,
            with("Auto-Submitted: auto-replied", "auto"),
        ),
        ("liste", PAUL, with("List-Id: <l.ailleurs.test>", "liste")),
        ("non cité", PAUL, mail(PAUL, "autre@ailleurs.test", "cache")),
        ("soi-même, From", PAUL, own),
        (
            "soi-même, enveloppe",
            JEAN,
            mail("anne@divers.test", JEAN, "enveloppe"),
        ),
        (
            "soi-même, Sender",
            PAUL,
            with("Sender: jean@alpha.test", "sender"),
        ),
        ("avis", PAUL, report),
    ] {
        let reply = send(&server, from, &[JEAN], &message).await;
        assert!(reply.starts_with("250 "), "{what} : {reply}");
        assert_eq!(submissions(&bench, "vacation").await, 0, "{what}");
    }
    let inbox = messages_in(&bench, &jean.inbox).await.len();
    assert_eq!(inbox, 8);

    // Script : écarté, refusé, redirigé sans copie, rangé en « Junk » ou en « Corbeille », réponse
    // déjà faite
    let trash: String = bench
        .value(&format!(
            "RETURN (SELECT VALUE path FROM ONLY mail_mailbox WHERE account = {} AND role = 'trash' LIMIT 1);",
            jean.account
        ))
        .await;
    for (rank, (script, accepted, answers)) in [
        ("discard;".to_string(), true, 0),
        ("require \"reject\"; reject \"Non\";".to_string(), false, 0),
        ("redirect \"marie@alpha.test\";".to_string(), true, 0),
        (
            format!("require \"fileinto\"; fileinto \"{trash}\";"),
            true,
            0,
        ),
        (
            "require [\"fileinto\", \"special-use\"]; fileinto :specialuse \"\\\\Junk\" \"x\";"
                .to_string(),
            true,
            0,
        ),
        (
            "require \"vacation\"; vacation \"Script\";".to_string(),
            true,
            1,
        ),
        (
            "require \"vacation\"; vacation \"Script\";".to_string(),
            true,
            0,
        ),
        (
            format!("require [\"fileinto\", \"copy\"]; fileinto :copy \"{trash}\";"),
            true,
            1,
        ),
    ]
    .into_iter()
    .enumerate()
    {
        install(&jean, "essai", &script).await;
        let before = submissions(&bench, "vacation").await;
        let reply = send(
            &server,
            PAUL,
            &[JEAN],
            &mail(PAUL, JEAN, &format!("s{rank}")),
        )
        .await;
        assert_eq!(reply.starts_with("250 "), accepted, "{script} : {reply}");
        let sent = submissions(&bench, "vacation").await - before;
        assert_eq!(sent, answers, "{script}");
    }
    let snapshot = server.handler.snapshot();
    assert_eq!(snapshot["sieve_absences"], 1, "{snapshot:?}");
    assert_eq!(snapshot["sieve_absences_skipped_automatic"], 5);
    assert_eq!(snapshot["sieve_absences_skipped_own"], 3);
    assert_eq!(snapshot["sieve_absences_skipped_not_filed"], 5);
    assert_eq!(snapshot["sieve_absences_skipped_script"], 2);
}

#[tokio::test]
async fn a_failed_absence_never_holds_a_message() {
    let bench = bench().await;
    let (_, jean, _) = people(&bench).await;
    // Script cassé : l'absence répond quand même
    install(&jean, "casse", "keep;").await;
    bench
        .run("UPDATE mail_sieve_script SET content = 'fileinto;', size = 9, version += 1;")
        .await;
    let server = server(&bench).await;
    set(&jean, away(&jean)).await;
    let deliver = async |from: &str| {
        let subject = from.split('@').next().unwrap();
        let reply = send(&server, from, &[JEAN], &mail(from, JEAN, subject)).await;
        assert!(reply.starts_with("250 "), "{reply}");
    };
    deliver(PAUL).await;
    assert_eq!(submissions(&bench, "vacation").await, 1);

    // Lecture refusée par la base, puis réponse illisible
    for (rank, broken) in [
        "THROW 'panne'",
        "RETURN { ok: true, data: 3 }",
        "RETURN fn::error_result('MAIL_PERMISSION_DENIED', 'fr', {})",
    ]
    .iter()
    .enumerate()
    {
        bench
            .run(&format!(
                "DEFINE FUNCTION OVERWRITE fn::mail_vacation_prepare($params: object) {{ {broken}; }};"
            ))
            .await;
        deliver(&format!("p{rank}@ailleurs.test")).await;
    }
    assert_eq!(submissions(&bench, "vacation").await, 1);
    assert_eq!(messages_in(&bench, &jean.inbox).await.len(), 4);
    let snapshot = server.handler.snapshot();
    assert_eq!(snapshot["sieve_absences_skipped_failed"], 3, "{snapshot:?}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn simultaneous_messages_get_one_reply() {
    let bench = bench().await;
    let (_, jean, _) = people(&bench).await;
    set(&jean, away(&jean)).await;
    let server = server(&bench).await;
    let messages: Vec<String> = (0..6)
        .map(|n| mail(PAUL, JEAN, &format!("ensemble-{n}")))
        .collect();
    let sent = messages
        .iter()
        .map(|message| send(&server, PAUL, &[JEAN], message));
    for reply in futures::future::join_all(sent).await {
        assert!(reply.starts_with("250 "), "{reply}");
    }
    assert_eq!(submissions(&bench, "vacation").await, 1);
    assert_eq!(messages_in(&bench, &jean.inbox).await.len(), 6);
}

#[tokio::test]
async fn an_absence_answers_between_organisations_by_the_local_route() {
    let mut out = outbound().await;
    let engine = SieveEngine::new(out.bench.system.clone(), SieveSettings::default(), HOSTNAME);
    out.sieve = Some(engine.expect("moteur"));
    let beta = out.bench.domain("beta").await;
    let marie = out.bench.person("marie", "beta", &beta).await;
    let alpha = out.domain.clone();
    let jean = out.bench.person("jean", "alpha", &alpha).await;
    set(&marie, away(&marie)).await;
    // Les deux sont absents : la réponse de l'une ne fait pas répondre l'autre
    set(&jean, away(&jean)).await;
    let mx = FakeMx::start(MxScript::default()).await;
    let resolver = out.provision(StaticResolver::new()).await;
    let resolver: Arc<dyn MailResolver> = Arc::new(resolver);
    let raw = mail(JEAN, "marie@beta.test", "local");
    let user = jean.client.clone();
    let rights = ["mail.mailbox.access", "mail.send"];
    user.authenticate(token("auth_session:jean", &rights))
        .await
        .unwrap();
    let submission = out
        .send(
            &MailStore::new(user),
            SubmissionOrigin::Submission,
            JEAN,
            &["marie@beta.test"],
            &raw,
        )
        .await;
    let running = run(out.worker(&mx, resolver, None));
    out.wait_final(&submission).await;
    let reply: String = out
        .bench
        .value("RETURN (SELECT VALUE <string> id FROM ONLY mail_submission WHERE origin = 'vacation' LIMIT 1);")
        .await;
    out.wait_final(&reply).await;
    running.stop().await;
    assert_eq!(messages_in(&out.bench, &marie.inbox).await.len(), 1);
    // La réponse arrive dans la boîte de l'auteur, sans connexion réseau
    assert_eq!(messages_in(&out.bench, &jean.inbox).await.len(), 1);
    assert_eq!(submissions(&out.bench, "vacation").await, 1);
    assert_eq!(mx.log.lock().unwrap().connections, 0);
}
