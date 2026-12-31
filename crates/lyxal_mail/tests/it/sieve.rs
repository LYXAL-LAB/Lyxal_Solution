// SPDX-License-Identifier: AGPL-3.0-only

//! Filtres Sieve à la réception (lot 10, sous-lot 10c), de bout en bout par une vraie session
//! SMTP : rangement et drapeaux, abandon, garde implicite, refus (`550` quand tous refusent,
//! avis à l'expéditeur authentifié seulement sinon), redirection (intérieure mise en file,
//! extérieure fermée par l'organisation : garde rétablie), réponse d'absence une fois par
//! période, en-têtes modifiés, script cassé remis sans filtre, nouvel essai sans second envoi.

use bytes::Bytes;
use lyxal_mail::delivery::{PipelineResult, ReceivedMessage, RecipientTarget, TargetAccount};
use lyxal_mail::models::{
    ActiveSieve, ForwardReception, MailDatetime, SieveActivateParams, SieveScriptListParams,
    SieveScriptPutParams, SieveSeenClaimParams, SieveSummary, VacationSetParams,
};
use lyxal_mail::{DeliveryPipeline, SieveEngine, SieveSettings};
use lyxal_mail_proto::sieve::{CompileLimits, Compiler, Profile};
use lyxal_surreal::{RecordId, ToSql};
use std::time::Instant;

use crate::smtp::{count, messages_in, people, serve, stored, Client, Options, Server, HOSTNAME};
use crate::support::{Bench, Person};

/// Écrit le script de `person` (compilé comme ManageSieve le fait) ; rend son identifiant.
pub(crate) async fn put(person: &Person, name: &str, script: &str) -> String {
    let compiled = Compiler::new(&Profile::lyxal(), CompileLimits::default())
        .compile(script.as_bytes())
        .unwrap_or_else(|error| panic!("script : {error}"));
    let summary = compiled.summary();
    let written = person
        .store
        .sieve_script_put(SieveScriptPutParams {
            account: None,
            name: name.to_string(),
            content: script.to_string(),
            summary: SieveSummary {
                editheader: summary.requires.iter().any(|r| r == "editheader"),
                include: summary.requires.iter().any(|r| r == "include"),
                requires: summary.requires,
                redirect: summary.redirect,
                redirect_dynamic: summary.redirect_dynamic,
                vacation: summary.vacation,
                reject: summary.reject,
            },
            version: None,
        })
        .await
        .expect("script écrit");
    written.script.to_sql()
}

/// Active un script de `person`, ou arrête le script actif.
pub(crate) async fn activate(person: &Person, script: Option<String>) {
    person
        .store
        .sieve_script_activate(SieveActivateParams {
            account: None,
            script,
            name: None,
        })
        .await
        .expect("script activé");
}

/// Écrit et active le script de `person`.
pub(crate) async fn install(person: &Person, name: &str, script: &str) {
    let written = put(person, name, script).await;
    activate(person, Some(written)).await;
}

pub(crate) async fn server(bench: &Bench) -> Server {
    let mut options = Options::new();
    options.sieve = Some(
        SieveEngine::new(bench.system.clone(), SieveSettings::default(), HOSTNAME).expect("moteur"),
    );
    serve(bench, options).await
}

pub(crate) fn mail(from: &str, to: &str, subject: &str) -> String {
    format!(
        "From: {from}\r\nTo: <{to}>\r\nSubject: {subject}\r\nDate: Tue, 3 Nov 2026 10:00:00 +0100\r\nMessage-ID: <{subject}@ailleurs.test>\r\n\r\nBonjour.\r\n"
    )
}

pub(crate) async fn send(server: &Server, from: &str, to: &[&str], message: &str) -> String {
    let (mut client, _) = Client::connect(server).await;
    client.cmd("EHLO client.ailleurs.test").await;
    let mail = client.cmd(&format!("MAIL FROM:<{from}>")).await;
    assert!(mail.starts_with("250 "), "{mail}");
    for recipient in to {
        let reply = client.cmd(&format!("RCPT TO:<{recipient}>")).await;
        assert!(reply.starts_with("250 "), "{reply}");
    }
    let reply = client.data(message).await;
    client.cmd("QUIT").await;
    reply
}

pub(crate) async fn submissions(bench: &Bench, origin: &str) -> i64 {
    count(
        bench,
        &format!("(SELECT VALUE id FROM mail_submission WHERE origin = '{origin}')"),
    )
    .await
}

#[tokio::test]
async fn scripts_file_flag_discard_and_keep() {
    let bench = crate::support::bench().await;
    let (_, jean, _) = people(&bench).await;
    let archive: String = bench
        .value(&format!(
            "RETURN (SELECT VALUE path FROM ONLY {});",
            jean.archive
        ))
        .await;
    install(
        &jean,
        "tri",
        &format!(
            "require [\"fileinto\", \"imap4flags\"];\r\n\
             if header :contains \"subject\" \"rangement\" {{ fileinto :flags \"\\\\Flagged\" \"{archive}\"; stop; }}\r\n\
             if header :contains \"subject\" \"poubelle\" {{ discard; stop; }}\r\n"
        ),
    )
    .await;
    let server = server(&bench).await;
    let from = "paul@ailleurs.test";
    for subject in ["rangement", "poubelle", "ordinaire"] {
        let reply = send(
            &server,
            from,
            &["jean@alpha.test"],
            &mail(from, "jean@alpha.test", subject),
        )
        .await;
        assert!(reply.starts_with("250 "), "{subject} : {reply}");
    }
    let archived = messages_in(&bench, &jean.archive).await;
    assert_eq!(archived.len(), 1);
    let flagged: bool = bench
        .value(&format!(
            "RETURN (SELECT VALUE flagged FROM ONLY {});",
            archived[0]
        ))
        .await;
    assert!(flagged);
    // « poubelle » écarté, « ordinaire » gardé dans la boîte de réception
    let inbox = messages_in(&bench, &jean.inbox).await;
    assert_eq!(inbox.len(), 1);
    assert!(stored(&bench, &jean, &inbox[0])
        .await
        .contains("Subject: ordinaire"));
    let snapshot = server.handler.snapshot();
    assert_eq!(snapshot["sieve_executions"], 3, "{snapshot:?}");
    assert_eq!(snapshot["sieve_discarded"], 1);
    assert_eq!(snapshot["sieve_cache_misses"], 1);
    assert_eq!(snapshot["sieve_cache_hits"], 2);
    // Un nouvel essai d'un message déjà remis ne rejoue pas le script
    let reply = send(
        &server,
        from,
        &["jean@alpha.test"],
        &mail(from, "jean@alpha.test", "rangement"),
    )
    .await;
    assert!(reply.starts_with("250 "), "{reply}");
    assert_eq!(server.handler.snapshot()["sieve_executions"], 3);
    assert_eq!(messages_in(&bench, &jean.archive).await.len(), 1);
}

#[tokio::test]
async fn reject_answers_550_when_all_refuse_and_notifies_only_authenticated_senders() {
    let bench = crate::support::bench().await;
    let (_, jean, _) = people(&bench).await;
    install(
        &jean,
        "refus",
        "require \"reject\";\r\nif header :contains \"subject\" \"offre\" { reject \"Pas de demarchage\r\nmerci\"; }\r\n",
    )
    .await;
    let server = server(&bench).await;
    let from = "paul@ailleurs.test";
    // Seul destinataire : refus immédiat, raison assainie, rien d'inscrit
    let reply = send(
        &server,
        from,
        &["jean@alpha.test"],
        &mail(from, "jean@alpha.test", "offre"),
    )
    .await;
    assert_eq!(reply, "550 5.7.1 Pas de demarchage  merci");
    assert!(messages_in(&bench, &jean.inbox).await.is_empty());
    assert_eq!(submissions(&bench, "dsn").await, 0);
    // Avec marie (sans script) : acceptation commune, avis à l'expéditeur authentifié (SPF)
    let reply = send(
        &server,
        from,
        &["jean@alpha.test", "marie@alpha.test"],
        &mail(from, "jean@alpha.test", "offre2 offre"),
    )
    .await;
    assert!(reply.starts_with("250 "), "{reply}");
    assert_eq!(submissions(&bench, "dsn").await, 1);
    // Expéditeur non authentifié : aucun avis (rétrodiffusion évitée), compté
    let stranger = "x@inconnu.test";
    let reply = send(
        &server,
        stranger,
        &["jean@alpha.test", "marie@alpha.test"],
        &mail(stranger, "jean@alpha.test", "offre3 offre"),
    )
    .await;
    assert!(reply.starts_with("250 "), "{reply}");
    assert_eq!(submissions(&bench, "dsn").await, 1);
    let snapshot = server.handler.snapshot();
    assert_eq!(snapshot["sieve_rejected_smtp"], 1, "{snapshot:?}");
    assert_eq!(snapshot["sieve_rejected_notice"], 1);
    assert_eq!(snapshot["sieve_rejected_suppressed"], 1);
    assert_eq!(snapshot["messages_refused.sieve"], 1);
    assert!(messages_in(&bench, &jean.inbox).await.is_empty());
}

#[tokio::test]
async fn redirects_are_queued_inside_and_kept_when_the_organisation_closes_the_outside() {
    let bench = crate::support::bench().await;
    let (_, jean, marie) = people(&bench).await;
    install(
        &jean,
        "suivi",
        "if header :contains \"subject\" \"interne\" { redirect \"marie@alpha.test\"; }\r\n\
         if header :contains \"subject\" \"externe\" { redirect \"ami@ailleurs.test\"; }\r\n\
         if header :contains \"subject\" \"boucle\" { redirect \"jean@alpha.test\"; }\r\n",
    )
    .await;
    let server = server(&bench).await;
    let from = "paul@ailleurs.test";
    for subject in ["interne", "externe", "boucle"] {
        let reply = send(
            &server,
            from,
            &["jean@alpha.test"],
            &mail(from, "jean@alpha.test", subject),
        )
        .await;
        assert!(reply.starts_with("250 "), "{subject} : {reply}");
    }
    // Redirection intérieure : mise en file, garde implicite annulée
    assert_eq!(submissions(&bench, "redirect").await, 1);
    // Extérieure fermée par défaut, et vers le compte lui-même : non faites, message gardé
    let inbox = messages_in(&bench, &jean.inbox).await;
    assert_eq!(inbox.len(), 2);
    let snapshot = server.handler.snapshot();
    assert_eq!(snapshot["sieve_redirects"], 1, "{snapshot:?}");
    assert_eq!(snapshot["sieve_redirects_skipped_forbidden"], 1);
    // Vers l'adresse du compte : écartée par l'interprète lui-même (garde implicite)
    assert_eq!(snapshot["sieve_redirects_skipped_loop"], 0);
    // Nouvel essai du même message : l'envoi déjà en file est retrouvé
    let reply = send(
        &server,
        from,
        &["jean@alpha.test"],
        &mail(from, "jean@alpha.test", "interne"),
    )
    .await;
    assert!(reply.starts_with("250 "), "{reply}");
    assert_eq!(submissions(&bench, "redirect").await, 1);
    drop(marie);
}

#[tokio::test]
async fn vacation_answers_once_per_period_and_edited_messages_are_stored() {
    let bench = crate::support::bench().await;
    let (_, jean, _) = people(&bench).await;
    install(
        &jean,
        "absence",
        "require [\"vacation\", \"editheader\"];\r\naddheader \"X-Filtre\" \"absence\";\r\nvacation :days 1 :subject \"Absent\" \"Je suis absent.\";\r\n",
    )
    .await;
    let server = server(&bench).await;
    let from = "paul@ailleurs.test";
    for subject in ["un", "deux"] {
        let reply = send(
            &server,
            from,
            &["jean@alpha.test"],
            &mail(from, "jean@alpha.test", subject),
        )
        .await;
        assert!(reply.starts_with("250 "), "{reply}");
    }
    assert_eq!(submissions(&bench, "vacation").await, 1);
    let inbox = messages_in(&bench, &jean.inbox).await;
    assert_eq!(inbox.len(), 2);
    for message in &inbox {
        assert!(stored(&bench, &jean, message)
            .await
            .contains("X-Filtre: absence"));
    }
    // Identifiant vu rangé sous empreinte, jamais l'adresse en clair
    let seen = bench
        .values::<String>("SELECT VALUE <string> id FROM mail_sieve_seen;")
        .await;
    assert_eq!(seen.len(), 1);
    assert!(!seen[0].contains("paul"), "{seen:?}");
    let snapshot = server.handler.snapshot();
    assert_eq!(snapshot["sieve_vacations"], 1, "{snapshot:?}");
    assert_eq!(snapshot["sieve_vacations_skipped_period"], 1);
    assert_eq!(snapshot["sieve_edited"], 2);
}

#[tokio::test]
async fn a_rejected_message_sent_again_is_refused_again_and_its_notice_taken_up() {
    let bench = crate::support::bench().await;
    let (_, jean, marie) = people(&bench).await;
    install(
        &jean,
        "refus",
        "require \"reject\";\r\nif header :contains \"subject\" \"offre\" { reject \"Pas de demarchage\"; }\r\n",
    )
    .await;
    let server = server(&bench).await;
    let from = "paul@ailleurs.test";
    // Nouvel essai d'un message refusé par tous : même refus, jamais « 250 » sans remise
    let alone = mail(from, "jean@alpha.test", "offre");
    for _ in 0..2 {
        let reply = send(&server, from, &["jean@alpha.test"], &alone).await;
        assert_eq!(reply, "550 5.7.1 Pas de demarchage");
    }
    assert!(messages_in(&bench, &jean.inbox).await.is_empty());
    // Destinataires mêlés : avis à l'expéditeur authentifié ; avis perdu (refus temporaire
    // pendant sa mise en file), repris au nouvel essai, sans second envoi ni doublon
    let mixed = mail(from, "jean@alpha.test", "offre2 offre");
    let both = ["jean@alpha.test", "marie@alpha.test"];
    assert!(send(&server, from, &both, &mixed).await.starts_with("250 "));
    assert_eq!(submissions(&bench, "dsn").await, 1);
    bench
        .run("DELETE mail_submission WHERE origin = 'dsn';")
        .await;
    assert!(send(&server, from, &both, &mixed).await.starts_with("250 "));
    assert_eq!(submissions(&bench, "dsn").await, 1);
    assert!(send(&server, from, &both, &mixed).await.starts_with("250 "));
    assert_eq!(submissions(&bench, "dsn").await, 1);
    assert_eq!(messages_in(&bench, &marie.inbox).await.len(), 1);
    assert!(messages_in(&bench, &jean.inbox).await.is_empty());
}

#[tokio::test]
async fn simultaneous_messages_answer_once_and_detect_duplicates_once() {
    let bench = crate::support::bench().await;
    let (_, jean, _) = people(&bench).await;
    install(
        &jean,
        "absence",
        "require [\"vacation\", \"duplicate\"];\r\n\
         if duplicate { discard; stop; }\r\n\
         vacation :days 1 \"Je suis absent.\";\r\n",
    )
    .await;
    let server = server(&bench).await;
    let from = "paul@ailleurs.test";
    // Deux messages différents, même Message-ID, remis en même temps au même compte
    let message = |subject: &str| {
        format!(
            "From: {from}\r\nTo: <jean@alpha.test>\r\nSubject: {subject}\r\nDate: Tue, 3 Nov 2026 10:00:00 +0100\r\nMessage-ID: <double@ailleurs.test>\r\n\r\nBonjour.\r\n"
        )
    };
    let (one, two) = (message("un"), message("deux"));
    let (first, second) = tokio::join!(
        send(&server, from, &["jean@alpha.test"], &one),
        send(&server, from, &["jean@alpha.test"], &two)
    );
    assert!(
        first.starts_with("250 ") && second.starts_with("250 "),
        "{first} {second}"
    );
    assert_eq!(submissions(&bench, "vacation").await, 1);
    assert_eq!(messages_in(&bench, &jean.inbox).await.len(), 1);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_seen_identifier_is_claimed_by_one_delivery_only() {
    let bench = crate::support::bench().await;
    let (_, jean, _) = people(&bench).await;
    let hash = "ab".repeat(16);
    let expires_at = MailDatetime::from_timestamp(
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |elapsed| elapsed.as_secs() as i64)
            + 86_400,
        0,
    )
    .unwrap_or_default();
    let claim = |delivery: usize| {
        let store = bench.system.clone();
        let params = SieveSeenClaimParams {
            account: jean.account.clone(),
            delivery_key: format!("{delivery:064x}"),
            hash: hash.clone(),
            expires_at,
        };
        tokio::spawn(async move {
            lyxal_surreal::ConflictReplay::new(10)
                .run(|| store.sieve_seen_claim(params.clone()))
                .await
                .expect("réservation")
                .seen
        })
    };
    // Huit remises simultanées : une seule voit l'identifiant non vu
    let tasks: Vec<_> = (1..=8).map(claim).collect();
    let mut unseen = 0;
    for task in tasks {
        if !task.await.expect("tâche") {
            unseen += 1;
        }
    }
    assert_eq!(unseen, 1);
    // Nouvel essai de la remise qui a réservé : toujours non vu pour elle, vu pour une autre
    let holder: String = bench
        .value(&format!(
            "RETURN (SELECT VALUE delivery FROM ONLY fn::mail_sieve_seen_key({}, '{hash}'));",
            jean.account
        ))
        .await;
    let winner = usize::from_str_radix(&holder, 16).expect("empreinte");
    assert!(!claim(winner).await.expect("tâche"));
    assert!(claim(9).await.expect("tâche"));
    // Réservation courte : l'échéance de la période est posée par l'inscription
    let lease: i64 = bench
        .value(&format!(
            "RETURN <int> duration::secs((SELECT VALUE expires_at FROM ONLY fn::mail_sieve_seen_key({}, '{hash}')) - time::now());",
            jean.account
        ))
        .await;
    assert!(lease <= 15 * 60, "réservation courte : {lease} s");
}

#[tokio::test]
async fn a_refused_redirect_keeps_the_message_beside_the_vacation_copy() {
    let bench = crate::support::bench().await;
    let (_, jean, _) = people(&bench).await;
    let archive: String = bench
        .value(&format!(
            "RETURN (SELECT VALUE path FROM ONLY {});",
            jean.archive
        ))
        .await;
    install(
        &jean,
        "absence",
        &format!(
            "require [\"vacation\", \"fcc\"];\r\n\
             vacation :fcc \"{archive}\" :days 1 \"Je suis absent.\";\r\n\
             redirect \"ami@ailleurs.test\";\r\n"
        ),
    )
    .await;
    let server = server(&bench).await;
    let from = "paul@ailleurs.test";
    let reply = send(
        &server,
        from,
        &["jean@alpha.test"],
        &mail(from, "jean@alpha.test", "absent"),
    )
    .await;
    assert!(reply.starts_with("250 "), "{reply}");
    assert_eq!(submissions(&bench, "vacation").await, 1);
    // Copie de la réponse rangée ; redirection extérieure fermée : garde implicite rétablie
    // malgré cette copie
    assert_eq!(messages_in(&bench, &jean.archive).await.len(), 1);
    let inbox = messages_in(&bench, &jean.inbox).await;
    assert_eq!(inbox.len(), 1);
    assert!(stored(&bench, &jean, &inbox[0])
        .await
        .contains("Subject: absent"));
}

#[tokio::test]
async fn a_broken_script_is_marked_and_the_message_delivered_unfiltered() {
    let bench = crate::support::bench().await;
    let (_, jean, _) = people(&bench).await;
    install(&jean, "casse", "discard;\r\n").await;
    bench
        .run("UPDATE mail_sieve_script SET content = 'if true {', size = 9, version += 1;")
        .await;
    let server = server(&bench).await;
    let from = "paul@ailleurs.test";
    let reply = send(
        &server,
        from,
        &["jean@alpha.test"],
        &mail(from, "jean@alpha.test", "casse"),
    )
    .await;
    assert!(reply.starts_with("250 "), "{reply}");
    assert_eq!(messages_in(&bench, &jean.inbox).await.len(), 1);
    let broken: Vec<bool> = bench
        .values("SELECT VALUE broken IS NOT NONE FROM mail_sieve_script;")
        .await;
    assert_eq!(broken, [true]);
    assert_eq!(server.handler.snapshot()["sieve_broken"], 1);
}

/// Message de 10 Kio reçu de `sender` pour `person`, remis par la chaîne sans dialogue SMTP.
fn received(
    person: &Person,
    address: &str,
    sender: &str,
    id: usize,
    active: Option<ActiveSieve>,
    absent: bool,
) -> ReceivedMessage {
    let bytes = crate::measures::message(&format!("sieve-{id}"));
    let bytes = Bytes::from(
        String::from_utf8_lossy(&bytes)
            .replace("paul@ailleurs.test", sender)
            .into_bytes(),
    );
    ReceivedMessage {
        received: bytes.clone(),
        stored: bytes,
        sender: sender.to_string(),
        recipients: vec![RecipientTarget {
            address: address.to_string(),
            rcpt: address.to_string(),
            tenant: RecordId::new("auth_organization", "alpha"),
            accounts: vec![TargetAccount {
                account: RecordId::parse_simple(&person.account).expect("compte"),
                sieve: active,
                vacation: absent,
            }],
        }],
        traps: Vec::new(),
        authentication: ["pass".into(), "pass".into(), "pass".into(), "pass".into()],
        quarantine: false,
        tls: true,
        received_at: MailDatetime::now(),
        origin: Some(ForwardReception {
            envelope_from: Some(sender.to_string()),
            spf: "pass".into(),
            envelope_dkim: false,
        }),
        smtputf8: false,
        require_tls: false,
        analysis: None,
    }
}

/// Script actif d'une personne, tel que la résolution le rend.
async fn active_script(person: &Person) -> Option<ActiveSieve> {
    let list = person
        .store
        .sieve_script_list(SieveScriptListParams::default())
        .await
        .expect("scripts");
    list.items
        .iter()
        .find(|item| item.active)
        .map(|item| ActiveSieve {
            script: item.script.clone(),
            version: item.version,
        })
}

/// Latences triées (ms) de `n` remises successives à `person` (un expéditeur par message, ou le
/// même pour tous ; `absent` : compte absent),
/// puis débit de `n` autres remises, 8 à la fois.
async fn series(
    pipeline: &DeliveryPipeline,
    person: &Person,
    address: &str,
    n: usize,
    first: usize,
    (absent, one_sender): (bool, bool),
) -> (Vec<f64>, f64) {
    let sender = |id: usize| match one_sender {
        true => "toujours@ailleurs.test".to_string(),
        false => format!("s{id}@ailleurs.test"),
    };
    let active = active_script(person).await;
    let mut latencies = Vec::with_capacity(n);
    for id in first..first + n {
        let message = received(person, address, &sender(id), id, active.clone(), absent);
        let begun = Instant::now();
        let result = pipeline.deliver(&message).await;
        assert!(
            matches!(result, PipelineResult::Delivered { .. }),
            "{result:?}"
        );
        latencies.push(begun.elapsed().as_secs_f64() * 1000.0);
    }
    latencies.sort_by(f64::total_cmp);
    let begun = Instant::now();
    let ids: Vec<usize> = (first + n..first + 2 * n).collect();
    for chunk in ids.chunks(8) {
        let messages: Vec<ReceivedMessage> = chunk
            .iter()
            .map(|id| received(person, address, &sender(*id), *id, active.clone(), absent))
            .collect();
        let results =
            futures::future::join_all(messages.iter().map(|message| pipeline.deliver(message)))
                .await;
        for result in results {
            assert!(
                matches!(result, PipelineResult::Delivered { .. }),
                "{result:?}"
            );
        }
    }
    (latencies, n as f64 / begun.elapsed().as_secs_f64())
}

fn percentile(sorted: &[f64], p: f64) -> f64 {
    let index = ((sorted.len() as f64 - 1.0) * p).round() as usize;
    sorted[index.min(sorted.len() - 1)]
}

/// Mesures du §12 du plan du lot 10 pour 10c, hors CI :
///
/// ```text
/// cargo test -p lyxal_mail --release --test it -- --ignored --nocapture sieve::measures
/// ```
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "mesure, hors CI"]
async fn measures_delivery_with_and_without_a_script() {
    let (bench, engine_name) = crate::support::measure_bench().await;
    let (_, jean, marie) = people(&bench).await;
    let rules: String = (0..20)
        .map(|i| {
            format!(
                "if header :contains \"subject\" \"motif-{i}\" {{ fileinto :flags \"\\\\Flagged\" \"Projets/{i}\"; stop; }}\r\n"
            )
        })
        .collect();
    install(
        &jean,
        "regles",
        &format!("require [\"fileinto\", \"imap4flags\"];\r\n{rules}"),
    )
    .await;
    let engine =
        SieveEngine::new(bench.system.clone(), SieveSettings::default(), HOSTNAME).expect("moteur");
    let pipeline = DeliveryPipeline::new(bench.ingest.clone()).with_sieve(engine.clone());
    let n = 200;
    // Échauffement, puis sans script, avec un script de 20 règles, avec une réponse d'absence
    series(
        &pipeline,
        &marie,
        "marie@alpha.test",
        20,
        1_000_000,
        (false, false),
    )
    .await;
    let (plain, plain_rate) =
        series(&pipeline, &marie, "marie@alpha.test", n, 0, (false, false)).await;
    let (filtered, filtered_rate) = series(
        &pipeline,
        &jean,
        "jean@alpha.test",
        n,
        10_000,
        (false, false),
    )
    .await;
    install(
        &jean,
        "absence",
        "require \"vacation\";\r\nvacation :days 1 \"Absent\";\r\n",
    )
    .await;
    let (vacation, vacation_rate) = series(
        &pipeline,
        &jean,
        "jean@alpha.test",
        n,
        20_000,
        (false, false),
    )
    .await;
    // Absence réglée (sous-lot 12g), sans script : réponse neuve à chacun, puis déjà faite
    let away = VacationSetParams {
        account: marie.account.clone(),
        if_state: None,
        enabled: true,
        from_date: None,
        to_date: None,
        subject: None,
        text_body: Some("Absente".into()),
        html_body: None,
    };
    marie.store.vacation_set(away).await.expect("absence");
    let marie_address = "marie@alpha.test";
    let (absent, absent_rate) =
        series(&pipeline, &marie, marie_address, n, 30_000, (true, false)).await;
    let (again, again_rate) =
        series(&pipeline, &marie, marie_address, n, 40_000, (true, true)).await;
    let metrics = engine.metrics().snapshot();
    println!("moteur : {engine_name}");
    for (name, sorted, rate) in [
        ("sans script", &plain, plain_rate),
        ("script de 20 règles", &filtered, filtered_rate),
        ("script `vacation`, réponse neuve", &vacation, vacation_rate),
        ("absence, réponse neuve", &absent, absent_rate),
        ("absence, déjà répondu", &again, again_rate),
    ] {
        println!(
            "{name} : p50 {:.1} ms, p95 {:.1} ms, p99 {:.1} ms ; {rate:.0} remises/s (8 à la fois)",
            percentile(sorted, 0.5),
            percentile(sorted, 0.95),
            percentile(sorted, 0.99)
        );
    }
    println!(
        "exécutions {} ; durée moyenne {} µs (demandes à la base comprises), plus longue {} µs ; réponses d'absence {}",
        metrics["sieve_executions"],
        metrics["sieve_run_micros"] / metrics["sieve_executions"].max(1),
        metrics["sieve_run_micros_max"],
        metrics["sieve_vacations"]
    );
}
