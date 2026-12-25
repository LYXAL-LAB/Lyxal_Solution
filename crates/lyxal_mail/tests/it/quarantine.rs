// SPDX-License-Identifier: AGPL-3.0-only

//! Quarantaine de l'anti-spam (sous-lot 11f), de bout en bout par une vraie session SMTP ou par
//! le chemin de réception de la route locale : message retenu hors des boîtes, avant tout filtre
//! Sieve et sans transfert ; liste, libération (une seule fois, même simultanée) et retrait par
//! le titulaire, nombres seulement pour l'administrateur ; raison (score, pièce jointe, DMARC) ;
//! nouvel essai de l'expéditeur, panne entre l'écriture du fichier et l'inscription, place
//! comptée, échéance, compte supprimé ; avis sur une adresse de retour jamais retenu ; journal
//! et mesures sans donnée personnelle.

use std::sync::{Arc, Mutex};

use lyxal_mail::delivery::{InboundMessage, Reception, ReceptionResult, RejectPolicy};
use lyxal_mail::models::{
    AccountRefParams, AddressCreateParams, QuarantineDeleteParams, QuarantineItem,
    QuarantineListParams, QuarantineReason, QuarantineReleaseParams, QuarantineSummaryParams,
};
use lyxal_mail::{DeliveryOutcome, DeliveryPipeline, MailError, SieveEngine, SieveSettings};
use lyxal_mail_proto::mime::{parse, MimeLimits};
use lyxal_runtime::worker::CancellationToken;
use lyxal_surreal::ToSql;

use crate::antispam::{evidence, ham, junk, junk_box, local, options, scores, send, spam_metrics};
use crate::imap_index::CaptureWriter;
use crate::smtp::{count, messages_in, people, serve, stored, Client, Options, HOSTNAME};
use crate::support::{bench, code, Bench, Person};

const FICHES: &str = "(SELECT VALUE id FROM mail_quarantine)";

/// Alpha retient au-delà de 55 points : un message sans `Message-ID` (60 points) l'est.
async fn holding(bench: &Bench) {
    scores(bench).await;
    bench
        .run("RETURN fn::mail_settings_set({ tenant: 'auth_organization:alpha', spam_quarantine_score: 55 });")
        .await;
}

async fn held(person: &Person) -> Vec<QuarantineItem> {
    person
        .store
        .quarantine_list(QuarantineListParams::default())
        .await
        .expect("quarantaine")
        .items
}

fn release(item: &QuarantineItem) -> QuarantineReleaseParams {
    QuarantineReleaseParams {
        quarantine: item.quarantine.to_sql(),
        learn: None,
    }
}

async fn used(bench: &Bench, person: &Person) -> i64 {
    bench
        .value(&format!(
            "RETURN (SELECT VALUE used_bytes FROM ONLY {});",
            person.account
        ))
        .await
}

#[tokio::test]
async fn a_held_message_stays_out_of_the_mailboxes_until_its_owner_releases_it_once() {
    let bench = bench().await;
    let (_, jean, marie) = people(&bench).await;
    let beta = bench.domain("beta").await;
    let luc = bench.person("luc", "beta", &beta).await;
    holding(&bench).await;
    // Un script ne sort pas un message de la quarantaine de l'organisation
    crate::sieve::install(
        &jean,
        "tri",
        "require [\"fileinto\", \"vacation\"];\r\nvacation :days 1 \"Absent.\";\r\nfileinto \"INBOX\";\r\nredirect \"marie@alpha.test\";\r\n",
    )
    .await;
    let mut options = options();
    options.sieve = Some(
        SieveEngine::new(bench.system.clone(), SieveSettings::default(), HOSTNAME).expect("moteur"),
    );
    let server = serve(&bench, options).await;
    let message = junk("jean@alpha.test", "retenu");
    // luc (beta, sans quarantaine) reçoit le même message en « Junk »
    let to = ["jean@alpha.test", "luc@beta.test"];
    let reply = send(&server, &to, &message).await;
    assert!(reply.starts_with("250 "), "{reply}");
    assert!(messages_in(&bench, &jean.inbox).await.is_empty());
    assert_eq!(
        messages_in(&bench, &junk_box(&bench, &luc).await)
            .await
            .len(),
        1
    );
    assert_eq!(
        count(&bench, "(SELECT VALUE id FROM mail_message)").await,
        1
    );
    assert_eq!(
        count(&bench, "(SELECT VALUE id FROM mail_submission)").await,
        0,
        "ni redirection ni réponse d'absence"
    );
    assert!(used(&bench, &jean).await > 0, "place comptée");
    let snapshot = spam_metrics(&server);
    assert_eq!(snapshot["verdict.quarantine"], 1, "{snapshot:?}");
    assert_eq!(snapshot["quarantined.score"], 1);

    // Nouvel essai de l'expéditeur : reconnu, rien de plus
    let reply = send(&server, &to, &message).await;
    assert!(reply.starts_with("250 "), "{reply}");
    assert_eq!(count(&bench, FICHES).await, 1);
    assert_eq!(spam_metrics(&server)["quarantined.score"], 1);

    // Titulaire seul ; nombres pour l'administrateur
    let items = held(&jean).await;
    assert_eq!(items.len(), 1);
    let item = &items[0];
    assert_eq!(item.reason, QuarantineReason::Score);
    assert_eq!(item.envelope.subject.as_deref(), Some("retenu"));
    assert_eq!(item.envelope.from.as_deref(), Some("paul@ailleurs.test"));
    assert!(!format!("{item:?}").contains("ailleurs"));
    assert!(held(&marie).await.is_empty());
    let foreign = QuarantineListParams {
        account: Some(jean.account.clone()),
        ..QuarantineListParams::default()
    };
    for other in [&marie, &luc] {
        assert_eq!(
            code(
                other
                    .store
                    .quarantine_release(release(item))
                    .await
                    .map_err(MailError::from)
            ),
            "MAIL_QUARANTINE_NOT_FOUND"
        );
        assert!(other.store.quarantine_list(foreign.clone()).await.is_err());
    }
    let summary = bench
        .system
        .quarantine_summary(QuarantineSummaryParams {
            tenant: Some("auth_organization:alpha".to_string()),
            ..QuarantineSummaryParams::default()
        })
        .await
        .expect("résumé");
    assert_eq!(summary.accounts.len(), 1);
    assert_eq!(summary.accounts[0].count, 1);

    // Deux libérations au même instant : une seule inscription
    let (first, second) = tokio::join!(
        jean.store.quarantine_release(release(item)),
        jean.store.quarantine_release(release(item))
    );
    assert!(first.is_ok() || second.is_ok(), "{first:?} {second:?}");
    assert!(!(first.is_ok() && second.is_ok()), "{first:?} {second:?}");
    assert_eq!(
        code(
            jean.store
                .quarantine_release(release(item))
                .await
                .map_err(MailError::from)
        ),
        "MAIL_QUARANTINE_RELEASED"
    );
    let inbox = messages_in(&bench, &jean.inbox).await;
    assert_eq!(inbox.len(), 1);
    let text = stored(&bench, &jean, &inbox[0]).await;
    assert!(text.contains("Subject: retenu") && text.ends_with("Bonjour.\r\n"));
    let verdict: String = bench
        .value(&format!(
            "RETURN (SELECT VALUE reception.spam.verdict FROM ONLY {});",
            inbox[0]
        ))
        .await;
    assert_eq!(verdict, "quarantine");
    assert!(held(&jean).await.is_empty());
    // L'expéditeur réessaie après la libération : toujours reconnu
    let reply = send(&server, &to, &message).await;
    assert!(reply.starts_with("250 "), "{reply}");
    assert_eq!(messages_in(&bench, &jean.inbox).await.len(), 1);
    assert_eq!(count(&bench, FICHES).await, 1);
}

#[tokio::test]
async fn the_reason_names_the_attachment_or_the_dmarc_policy_and_the_local_route_holds_too() {
    let bench = bench().await;
    let (domain, jean, _) = people(&bench).await;
    holding(&bench).await;
    bench
        .system
        .address_create(AddressCreateParams {
            domain: domain.clone(),
            local_part: "equipe".to_string(),
            kind: "alias".to_string(),
            account: None,
            targets: Some(vec![jean.account.clone()]),
            senders: None,
            forward_to: Some(vec!["externe@ailleurs.test".to_string()]),
        })
        .await
        .expect("alias");
    let mut asked: Options = options();
    asked
        .resolver
        .set_txt("_dmarc.usurpe.test", &["v=DMARC1; p=quarantine"]);
    let server = serve(&bench, asked).await;

    // Pièce jointe dangereuse, par un alias qui transfère : retenu, jamais transféré
    let attached = junk("equipe@alpha.test", "facture").replace(
        "Content-Type: text/plain; charset=utf-8\r\n\r\nBonjour.\r\n",
        "Content-Type: multipart/mixed; boundary=\"b\"\r\n\r\n--b\r\nContent-Type: text/plain; charset=utf-8\r\n\r\nBonjour.\r\n--b\r\nContent-Type: application/octet-stream\r\nContent-Disposition: attachment; filename=\"facture.exe\"\r\nContent-Transfer-Encoding: base64\r\n\r\nTVqQAAMAAAAEAAAA\r\n--b--\r\n",
    );
    let reply = send(&server, &["equipe@alpha.test"], &attached).await;
    assert!(reply.starts_with("250 "), "{reply}");
    assert_eq!(server.handler.snapshot()["forwards_junk"], 1);
    assert_eq!(
        count(&bench, "(SELECT VALUE id FROM mail_submission)").await,
        0
    );

    // Politique DMARC `quarantine` : au-delà du seuil, retenu pour cette raison ; en dessous,
    // « Junk » comme avant
    let forged = junk("jean@alpha.test", "usurpe").replace("paul@ailleurs", "patron@usurpe");
    let reply = send(&server, &["jean@alpha.test"], &forged).await;
    assert!(reply.starts_with("250 "), "{reply}");
    let forged = ham("jean@alpha.test", "leger").replace("paul@ailleurs", "patron@usurpe");
    let reply = send(&server, &["jean@alpha.test"], &forged).await;
    assert!(reply.starts_with("250 "), "{reply}");
    assert_eq!(
        messages_in(&bench, &junk_box(&bench, &jean).await)
            .await
            .len(),
        1
    );

    // Route locale entre organisations
    let engine = server.spam.clone().expect("moteur");
    let pipeline = DeliveryPipeline::new(bench.ingest.clone()).with_spam(engine);
    let raw = junk("jean@alpha.test", "local");
    let message = local(&jean, &raw, Some(evidence(true)));
    let parsed = parse(raw.as_bytes(), &MimeLimits::default()).expect("message lisible");
    let result = Reception::new(bench.system.clone(), pipeline)
        .receive(InboundMessage {
            message: &message,
            parsed: &parsed,
            returns: &[],
            forwards: &[],
            reports: &[],
            reject: RejectPolicy::Local,
        })
        .await;
    let ReceptionResult::Accepted { outcomes, .. } = result else {
        panic!("{result:?}");
    };
    assert!(
        matches!(outcomes[0].outcome, DeliveryOutcome::Quarantined { .. }),
        "{outcomes:?}"
    );

    // Du plus récent au plus ancien
    let reasons: Vec<_> = held(&jean).await.iter().map(|item| item.reason).collect();
    assert_eq!(
        reasons,
        [
            QuarantineReason::Score,
            QuarantineReason::Dmarc,
            QuarantineReason::Attachment
        ]
    );
    let snapshot = spam_metrics(&server);
    for key in [
        "quarantined.score",
        "quarantined.dmarc",
        "quarantined.attachment",
    ] {
        assert_eq!(snapshot[key], 1, "{snapshot:?}");
    }
    assert!(messages_in(&bench, &jean.inbox).await.is_empty());
}

#[tokio::test]
async fn a_failed_inscription_is_asked_again_and_removals_free_the_file() {
    let bench = bench().await;
    let (_, jean, marie) = people(&bench).await;
    holding(&bench).await;
    let server = serve(&bench, options()).await;
    let message = junk("jean@alpha.test", "panne");

    // Panne après l'écriture du fichier : refus temporaire, l'expéditeur garde le message
    bench
        .run("DEFINE EVENT OVERWRITE panne ON TABLE mail_quarantine WHEN $event = 'CREATE' THEN { THROW 'panne' };")
        .await;
    let reply = send(&server, &["jean@alpha.test"], &message).await;
    assert!(reply.starts_with("451 "), "{reply}");
    assert_eq!(count(&bench, FICHES).await, 0);
    assert_eq!(used(&bench, &jean).await, 0);
    assert_eq!(
        count(&bench, "(SELECT VALUE id FROM mail_delivery)").await,
        0,
        "rien ne dit le message remis"
    );
    bench
        .run("REMOVE EVENT panne ON TABLE mail_quarantine;")
        .await;
    let reply = send(&server, &["jean@alpha.test"], &message).await;
    assert!(reply.starts_with("250 "), "{reply}");
    let items = held(&jean).await;
    assert_eq!(items.len(), 1);
    assert_eq!(used(&bench, &jean).await, items[0].size);

    // Boîte pleine : refusé comme toute remise, rien n'est accepté puis perdu
    bench
        .run(&format!("UPDATE {} SET quota_bytes = 1;", jean.account))
        .await;
    let (mut client, _) = Client::connect(&server).await;
    client.cmd("EHLO client.ailleurs.test").await;
    client.cmd("MAIL FROM:<paul@ailleurs.test>").await;
    let reply = client.cmd("RCPT TO:<jean@alpha.test>").await;
    assert!(reply.starts_with("452 "), "{reply}");
    // La place du message retenu est déjà comptée : il se libère quand même
    let released = jean
        .store
        .quarantine_release(release(&items[0]))
        .await
        .expect("libération");
    assert_eq!(released.mailbox.to_sql(), jean.inbox);
    assert_eq!(used(&bench, &jean).await, items[0].size);
    bench
        .run(&format!("UPDATE {} SET quota_bytes = NONE;", jean.account))
        .await;

    // Retrait par le titulaire : contenu libéré, puis retiré avec son fichier par la maintenance
    let reply = send(
        &server,
        &["jean@alpha.test", "marie@alpha.test"],
        &junk("jean@alpha.test", "retire"),
    )
    .await;
    assert!(reply.starts_with("250 "), "{reply}");
    let item = held(&jean).await.remove(0);
    jean.store
        .quarantine_delete(QuarantineDeleteParams {
            quarantine: item.quarantine.to_sql(),
        })
        .await
        .expect("retrait");
    let freed = "(SELECT VALUE id FROM mail_content WHERE state = 'released')";
    assert_eq!(count(&bench, freed).await, 1);
    let report = bench
        .maintenance
        .run(&CancellationToken::new())
        .await
        .expect("maintenance");
    assert_eq!(report.released, 1);
    assert_eq!(count(&bench, freed).await, 0);
    assert_eq!(held(&marie).await.len(), 1, "la copie de marie reste");

    // Compte supprimé : sa quarantaine part avec lui
    bench
        .system
        .account_delete(AccountRefParams {
            account: marie.account.clone(),
        })
        .await
        .expect("suppression");
    for _ in 0..3 {
        bench
            .maintenance
            .run(&CancellationToken::new())
            .await
            .expect("maintenance");
    }
    assert_eq!(
        count(
            &bench,
            &format!(
                "(SELECT VALUE id FROM mail_quarantine WHERE account = {})",
                marie.account
            )
        )
        .await,
        0
    );
    assert_eq!(messages_in(&bench, &jean.inbox).await.len(), 1);
}

#[tokio::test]
async fn a_message_to_refuse_that_another_recipient_accepts_is_held_not_shown() {
    let bench = bench().await;
    let (_, jean, _) = people(&bench).await;
    let beta = bench.domain("beta").await;
    let luc = bench.person("luc", "beta", &beta).await;
    holding(&bench).await;
    bench
        .run("RETURN fn::mail_settings_set({ tenant: 'auth_organization:alpha', spam_reject_score: 58 });")
        .await;
    let server = serve(&bench, options()).await;
    // luc accepte : la transaction n'est pas refusée ; jean ne voit pas pour autant en « Junk »
    // un message pire que ceux que son organisation retient (décision J79)
    let to = ["jean@alpha.test", "luc@beta.test"];
    let reply = send(&server, &to, &junk("jean@alpha.test", "pire")).await;
    assert!(reply.starts_with("250 "), "{reply}");
    assert_eq!(held(&jean).await.len(), 1);
    assert!(messages_in(&bench, &junk_box(&bench, &jean).await)
        .await
        .is_empty());
    assert_eq!(
        messages_in(&bench, &junk_box(&bench, &luc).await)
            .await
            .len(),
        1
    );
    // Seul destinataire : refusé, rien de retenu
    let reply = send(
        &server,
        &["jean@alpha.test"],
        &junk("jean@alpha.test", "seul"),
    )
    .await;
    assert!(reply.starts_with("550 5.7.1"), "{reply}");
    assert_eq!(held(&jean).await.len(), 1);
}

#[tokio::test]
async fn a_notice_on_a_return_address_is_never_held() {
    use crate::outbound::{outbound, FakeMx, MxScript};

    let out = outbound().await;
    let jean = out.bench.person("jean", "alpha", &out.domain).await;
    let mx = FakeMx::start(MxScript::default()).await;
    let (_, address) = crate::returns::sent_by_jean(&out, &mx, "paul@ailleurs.test").await;
    holding(&out.bench).await;
    let server = serve(&out.bench, options()).await;
    let notice = crate::returns::report(&address, "paul@ailleurs.test", "failed", "5.1.1");
    let (head, body) = notice.split_once("Message-ID:").expect("avis");
    let notice = format!("{head}{}", body.split_once("\r\n").expect("ligne").1);
    let (mut client, _) = Client::connect(&server).await;
    client.cmd("EHLO mx.distant.test").await;
    let reply = client.transaction("", &[&address], &notice).await;
    assert!(reply.starts_with("250 "), "{reply}");
    assert_eq!(count(&out.bench, FICHES).await, 0);
    let filed = messages_in(&out.bench, &junk_box(&out.bench, &jean).await).await;
    assert_eq!(filed.len(), 1);
}

/// Mots des essais qui ne doivent apparaître ni au journal ni aux mesures : adresses, domaines,
/// sujets, texte.
const PERSONAL: &[&str] = &[
    "ailleurs",
    "paul",
    "jean",
    "marie",
    "alpha.test",
    "douteux",
    "retenu",
    "Bonjour",
    "127.0.0.1",
];

#[tokio::test]
async fn neither_the_log_nor_the_metrics_name_a_person_a_domain_or_a_subject() {
    let captured = Arc::new(Mutex::new(Vec::<u8>::new()));
    let writer = {
        let captured = captured.clone();
        move || CaptureWriter(captured.clone())
    };
    let subscriber = tracing_subscriber::fmt()
        .with_env_filter(
            "off,lyxal_mail::spam=trace,lyxal_mail::delivery=trace,lyxal_mail::ingest=trace",
        )
        .with_ansi(false)
        .with_writer(writer)
        .finish();
    let _guard = tracing::subscriber::set_default(subscriber);
    let _other = tracing::Dispatch::new(tracing::subscriber::NoSubscriber::default());

    let bench = bench().await;
    people(&bench).await;
    holding(&bench).await;
    bench
        .run("RETURN fn::mail_settings_set({ tenant: 'auth_organization:alpha', spam_quarantine_score: 80 });")
        .await;
    let server = serve(&bench, options()).await;
    let to = ["jean@alpha.test", "marie@alpha.test"];
    for text in [
        ham(to[0], "sujet-sain"),
        junk(to[0], "douteux"),
        junk(to[0], "retenu").replace("Date: Tue, 3 Nov 2026 10:00:00 +0100\r\n", ""),
    ] {
        let reply = send(&server, &to, &text).await;
        assert!(reply.starts_with("250 "), "{reply}");
    }
    let snapshot = spam_metrics(&server);
    assert_eq!(snapshot["quarantined.score"], 2, "{snapshot:?}");
    let log = String::from_utf8(captured.lock().unwrap().clone()).expect("journal");
    assert_eq!(
        log.matches("message analysé par l'anti-spam").count(),
        3,
        "{log}"
    );
    for word in PERSONAL {
        assert!(!log.contains(word), "{word} : {log}");
        assert!(!snapshot.keys().any(|key| key.contains(word)), "{word}");
    }
    // Événement publié sans adresse, domaine ni sujet
    let events: Vec<String> = bench
        .values("SELECT VALUE <string> payload FROM event_outbox WHERE event_type = 'mail.spam.quarantined';")
        .await;
    assert_eq!(events.len(), 2);
    for event in events {
        for word in ["ailleurs", "paul", "retenu", "@"] {
            assert!(!event.contains(word), "{event}");
        }
    }
}
