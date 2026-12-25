// SPDX-License-Identifier: AGPL-3.0-only

//! Anti-spam (lot 11).
//!
//! Socle (sous-lot 11b) : contrats Rust des fonctions `fn::mail_spam_*` lus et écrits par les
//! enveloppes `MailStore` (réglages, listes d'expéditeurs, préparation du verdict, clé, baux et
//! versions du modèle, échantillons, destinataires écrits). Les règles sont éprouvées par
//! `tests/antispam.test.surql`.
//!
//! Étape de la remise (sous-lot 11c), de bout en bout par une vraie session SMTP : verdicts
//! « légitime » et « indésirable » (dossier, mot-clé `$junk`, en-têtes `X-Spam-*`), refus
//! `550 5.7.1` quand tous les comptes refusent et « Junk » quand un seul refuse, `spamtest` de
//! Sieve et choix de l'utilisateur (`fileinto "INBOX"`, `keep`), redirection et réponse
//! d'absence sautées, transfert d'alias sauté ou refusé, listes DNS (réponse lue, réponse hors
//! de `127.0.0.0/8`, délai dépassé), analyse impossible, route locale, mesures sans donnée
//! personnelle.

use std::collections::BTreeMap;

use lyxal_mail::models::{
    SettingsGetParams, SettingsSetParams, SpamModelClaimParams, SpamModelCommitParams,
    SpamModelRefParams, SpamPrepareAccount, SpamPrepareParams, SpamSampleClaimParams,
    SpamSampleRecordItem, SpamSampleRecordParams, SpamSender, SpamSenderAddParams, SpamSenderKind,
    SpamSenderListParams, SpamSenderRemoveParams, SpamSentItem, SpamSentRecordParams,
};
use lyxal_surreal::ToSql;

use bytes::Bytes;
use lyxal_mail::delivery::{
    ForwardTarget, InboundMessage, PipelineResult, ReceivedMessage, Reception, ReceptionResult,
    RecipientTarget, RejectPolicy, RejectReason, TargetAccount,
};
use lyxal_mail::models::{AddressCreateParams, ForwardReception, MailDatetime};
use lyxal_mail::net::MemoryBudget;
use lyxal_mail::{
    DeliveryPipeline, SieveEngine, SieveSettings, SpamEngine, SpamEvidence, SpamServices,
    SpamSettings,
};
use lyxal_mail_proto::mime::{parse, MimeLimits};
use lyxal_surreal::RecordId;
use std::net::{IpAddr, Ipv4Addr};
use std::sync::Arc;
use std::time::Duration;

use crate::smtp::{count, messages_in, people, serve, stored, Client, Options, Server, HOSTNAME};
use crate::support::{bench, code, Bench, Person};

const HASH: &str = "0123456789abcdef0123456789abcdef";

#[tokio::test]
async fn the_antispam_contracts_round_trip_through_the_store() {
    let bench = bench().await;
    let domain = bench.domain("alpha").await;
    let jean = bench.person("jean", "alpha", &domain).await;

    // Réglages : surcharges entières rangées en nombres décimaux, lues par les réglages effectifs
    bench
        .system
        .settings_set(SettingsSetParams {
            spam_scores: Some(BTreeMap::from([("RULE_A".to_string(), 3.0)])),
            spam_min_samples: Some(1),
            ..SettingsSetParams::default()
        })
        .await
        .expect("réglages de l'installation");
    bench
        .run("RETURN fn::mail_settings_set({ tenant: 'auth_organization:alpha', spam_scores: { RULE_B: -2 }, spam_quarantine_score: 12 });")
        .await;
    let view = bench
        .system
        .settings_get(SettingsGetParams {
            tenant: Some("auth_organization:alpha".to_string()),
        })
        .await
        .expect("réglages de l'organisation");
    assert_eq!(
        view.effective.spam_scores,
        BTreeMap::from([("RULE_A".to_string(), 3.0), ("RULE_B".to_string(), -2.0)])
    );
    assert_eq!(view.effective.spam_quarantine_score, Some(12.0));
    assert_eq!(view.effective.spam_junk_score, 5.0);
    assert!(view.effective.spam_enabled && view.effective.spam_learning);

    // Listes d'expéditeurs du titulaire
    let added = jean
        .store
        .spam_sender_add(SpamSenderAddParams {
            account: None,
            tenant: None,
            kind: SpamSenderKind::Allow,
            value: "Paul@Ailleurs.test".to_string(),
        })
        .await
        .expect("expéditeur approuvé");
    assert_eq!(added.value, "paul@ailleurs.test");
    let page = jean
        .store
        .spam_sender_list(SpamSenderListParams::default())
        .await
        .expect("liste");
    assert_eq!(page.items, vec![added.clone()]);
    assert!(page.cursor.is_none());

    // Préparation du verdict par le worker : approuvé seulement si l'expéditeur est authentifié
    let prepared = bench
        .system
        .spam_prepare(SpamPrepareParams {
            tenant: "auth_organization:alpha".to_string(),
            accounts: vec![SpamPrepareAccount {
                account: jean.account.clone(),
                reputation: vec![HASH.to_string()],
            }],
            replies: vec!["inconnu@ailleurs.test".to_string()],
            sender: Some(SpamSender {
                address: Some("paul@ailleurs.test".to_string()),
                domain: Some("ailleurs.test".to_string()),
                org_domain: Some("ailleurs.test".to_string()),
                authenticated: true,
            }),
        })
        .await
        .expect("préparation");
    assert_eq!(prepared.settings.min_samples, 1);
    assert!(prepared.model.is_none());
    let account = &prepared.accounts[0];
    assert!(account.allow && !account.block && !account.replied);
    assert!(prepared.reputation.is_empty());

    let removed = jean
        .store
        .spam_sender_remove(SpamSenderRemoveParams {
            entry: added.entry.to_sql(),
        })
        .await
        .expect("retrait");
    assert_eq!(removed.entry, added.entry);

    // Destinataires écrits : réputation sent_to comptée saine
    let sent = bench
        .system
        .spam_sent_record(SpamSentRecordParams {
            items: vec![SpamSentItem {
                account: jean.account.clone(),
                hash: HASH.to_string(),
            }],
        })
        .await
        .expect("destinataires écrits");
    assert_eq!(sent.recorded, 1);

    // Bail et version du modèle ; la clé scellée est posée en SurrealQL (son enveloppe reste
    // interne au crate, §12.3)
    bench
        .run("RETURN fn::mail_spam_key_set({ tenant: 'auth_organization:alpha', sealed: 'enc:v2:fichiers-alpha:AAAA', key_id: 'fichiers-alpha' });")
        .await;
    let lease = bench
        .system
        .spam_model_claim(SpamModelClaimParams {
            tenant: "auth_organization:alpha".to_string(),
            node: "n1".to_string(),
            lease_seconds: None,
            writing: None,
        })
        .await
        .expect("bail");
    assert!(lease.acquired);
    let generation = lease.generation.expect("génération");
    let committed = bench
        .system
        .spam_model_commit(SpamModelCommitParams {
            tenant: "auth_organization:alpha".to_string(),
            node: "n1".to_string(),
            generation,
            version: lease.version.expect("version"),
            object: None,
            kind: None,
            relabeled_at: None,
            cleared: Vec::new(),
            abandoned: Vec::new(),
            release: true,
        })
        .await
        .expect("version gardée");
    assert!(committed.retired.is_empty());

    // Échantillons : aucun à réserver ; un échantillon effacé est rendu manquant
    let batch = bench
        .system
        .spam_sample_claim(SpamSampleClaimParams {
            node: "n1".to_string(),
            generation: 1,
            limit: None,
            lease_seconds: None,
        })
        .await
        .expect("réservation");
    assert!(batch.samples.is_empty() && batch.until.is_none());
    let recorded = bench
        .system
        .spam_sample_record(SpamSampleRecordParams {
            node: "n1".to_string(),
            generation: 1,
            items: vec![SpamSampleRecordItem {
                sample: "mail_spam_sample:absent".to_string(),
                features: None,
                reputation: None,
            }],
        })
        .await
        .expect("inscription");
    assert_eq!(recorded.recorded, 0);
    assert_eq!(recorded.missing.len(), 1);

    // État et remise à zéro par la session système
    let status = bench
        .system
        .spam_model_status(SpamModelRefParams {
            tenant: Some("auth_organization:alpha".to_string()),
        })
        .await
        .expect("état");
    assert!(!status.active);
    let reset = bench
        .system
        .spam_model_reset(SpamModelRefParams {
            tenant: Some("auth_organization:alpha".to_string()),
        })
        .await
        .expect("remise à zéro");
    assert!(reset.reset);

    // Le titulaire n'a pas l'état du modèle
    assert_eq!(
        code(
            jean.store
                .spam_model_status(SpamModelRefParams::default())
                .await
                .map_err(lyxal_mail::MailError::from)
        ),
        "MAIL_PERMISSION_DENIED"
    );
}

// ---------------------------------------------------------------------------------------------
// Étape anti-spam de la remise (sous-lot 11c)
// ---------------------------------------------------------------------------------------------

/// Réglages de l'installation des essais : seuil « indésirable » à 50, hors d'atteinte d'un
/// message ordinaire ; un message sans `Message-ID` prend 60 points (indésirable), sans `Date`
/// 40 de plus.
pub(crate) async fn scores(bench: &Bench) {
    bench
        .run("RETURN fn::mail_settings_set({ spam_junk_score: 50, spam_scores: { MISSING_MID: 60, MISSING_DATE: 40 } });")
        .await;
}

pub(crate) fn options() -> Options {
    let mut options = Options::new();
    options.spam = Some(SpamSettings::default());
    options
}

pub(crate) fn ham(to: &str, subject: &str) -> String {
    format!(
        "From: <paul@ailleurs.test>\r\nTo: <{to}>\r\nSubject: {subject}\r\nDate: Tue, 3 Nov 2026 10:00:00 +0100\r\nMessage-ID: <{subject}@ailleurs.test>\r\nMIME-Version: 1.0\r\nContent-Type: text/plain; charset=utf-8\r\n\r\nBonjour.\r\n"
    )
}

/// Message sans `Message-ID` : 60 points.
pub(crate) fn junk(to: &str, subject: &str) -> String {
    format!(
        "From: <paul@ailleurs.test>\r\nTo: <{to}>\r\nSubject: {subject}\r\nDate: Tue, 3 Nov 2026 10:00:00 +0100\r\nX-Spam-Status: No, score=-5.0\r\nX-Spam-Flag: NO\r\nMIME-Version: 1.0\r\nContent-Type: text/plain; charset=utf-8\r\n\r\nBonjour.\r\n"
    )
}

/// Message sans `Message-ID` ni `Date` : 100 points.
fn worst(to: &str, subject: &str) -> String {
    format!(
        "From: <paul@ailleurs.test>\r\nTo: <{to}>\r\nSubject: {subject}\r\nMIME-Version: 1.0\r\nContent-Type: text/plain; charset=utf-8\r\n\r\nBonjour.\r\n"
    )
}

pub(crate) async fn send(server: &Server, to: &[&str], message: &str) -> String {
    let (mut client, _) = Client::connect(server).await;
    client.cmd("EHLO client.ailleurs.test").await;
    let reply = client.transaction("paul@ailleurs.test", to, message).await;
    client.cmd("QUIT").await;
    reply
}

pub(crate) async fn junk_box(bench: &Bench, person: &Person) -> String {
    bench
        .value(&format!(
            "RETURN <string> (SELECT VALUE id FROM ONLY mail_mailbox WHERE account = {} AND role = 'junk' LIMIT 1);",
            person.account
        ))
        .await
}

/// Mots-clés d'un message, joints par une virgule.
async fn keywords(bench: &Bench, message: &str) -> String {
    bench
        .value(&format!(
            "RETURN array::join((SELECT VALUE keywords FROM ONLY {message}), ',');"
        ))
        .await
}

pub(crate) fn spam_metrics(server: &Server) -> BTreeMap<String, u64> {
    server.spam.as_ref().expect("moteur").snapshot()
}

#[tokio::test]
async fn ham_stays_in_the_inbox_and_junk_is_filed_marked_and_stamped() {
    let bench = bench().await;
    let (_, jean, _) = people(&bench).await;
    scores(&bench).await;
    let server = serve(&bench, options()).await;
    let reply = send(
        &server,
        &["jean@alpha.test"],
        &ham("jean@alpha.test", "sain"),
    )
    .await;
    assert!(reply.starts_with("250 "), "{reply}");
    let reply = send(
        &server,
        &["jean@alpha.test"],
        &junk("jean@alpha.test", "douteux"),
    )
    .await;
    assert!(reply.starts_with("250 "), "{reply}");

    let inbox = messages_in(&bench, &jean.inbox).await;
    assert_eq!(inbox.len(), 1);
    let text = stored(&bench, &jean, &inbox[0]).await;
    assert!(text.contains("Subject: sain"));
    assert!(text.contains("\r\nX-Spam-Status: No, score="), "{text}");
    assert!(
        text.contains(", required=50.00\r\nX-Spam-Score: "),
        "{text}"
    );
    let verdict: String = bench
        .value(&format!(
            "RETURN (SELECT VALUE reception.spam.verdict FROM ONLY {});",
            inbox[0]
        ))
        .await;
    assert_eq!(verdict, "ham");

    let filed = messages_in(&bench, &junk_box(&bench, &jean).await).await;
    assert_eq!(filed.len(), 1);
    let text = stored(&bench, &jean, &filed[0]).await;
    assert!(text.contains("Subject: douteux"));
    // Les nôtres après notre `Return-Path`, ceux de l'expéditeur retirés
    assert!(
        text.starts_with("Return-Path: <paul@ailleurs.test>\r\nX-Spam-Status: Yes, score="),
        "{text}"
    );
    assert_eq!(text.matches("X-Spam-Status:").count(), 1, "{text}");
    assert!(!text.contains("X-Spam-Flag"), "{text}");
    let verdict: String = bench
        .value(&format!(
            "RETURN (SELECT VALUE reception.spam.verdict FROM ONLY {});",
            filed[0]
        ))
        .await;
    assert_eq!(verdict, "junk");
    assert_eq!(keywords(&bench, &filed[0]).await, "$junk");
    let score: f64 = bench
        .value(&format!(
            "RETURN (SELECT VALUE reception.spam.score FROM ONLY {});",
            filed[0]
        ))
        .await;
    assert!((50.0..80.0).contains(&score), "score {score}");

    // Mesures : comptes, verdicts, étiquettes par nom de règle ; ni adresse, ni domaine, ni sujet
    let snapshot = spam_metrics(&server);
    assert_eq!(snapshot["analysed"], 2, "{snapshot:?}");
    assert_eq!(snapshot["verdict.ham"], 1);
    assert_eq!(snapshot["verdict.junk"], 1);
    assert_eq!(snapshot["tag.MISSING_MID"], 1);
    assert_eq!(snapshot["phase1_count"], 2);
    for key in snapshot.keys() {
        let key = key.to_ascii_lowercase();
        for word in ["@", "alpha", "ailleurs", "paul", "jean", "douteux", "127."] {
            assert!(!key.contains(word), "{key}");
        }
    }
}

#[tokio::test]
async fn a_message_all_accounts_reject_is_refused_and_one_rejection_files_it_as_junk() {
    let bench = bench().await;
    let (_, jean, marie) = people(&bench).await;
    let beta = bench.domain("beta").await;
    let luc = bench.person("luc", "beta", &beta).await;
    scores(&bench).await;
    // alpha refuse à partir de 80 points ; beta ne refuse jamais
    bench
        .run("RETURN fn::mail_settings_set({ tenant: 'auth_organization:alpha', spam_reject_score: 80 });")
        .await;
    let server = serve(&bench, options()).await;

    // Tous les comptes (alpha) refusent : 550 neutre, rien d'inscrit
    let message = worst("jean@alpha.test", "refus");
    let reply = send(&server, &["jean@alpha.test", "marie@alpha.test"], &message).await;
    assert_eq!(reply.trim_end(), "550 5.7.1 Message refused");
    assert_eq!(
        count(&bench, "(SELECT VALUE id FROM mail_message)").await,
        0
    );
    assert_eq!(server.handler.snapshot()["messages_refused.spam"], 1);
    assert_eq!(spam_metrics(&server)["smtp_refused"], 1);

    // Un compte d'une organisation qui ne refuse pas : accepté ; « Junk » pour tous
    let reply = send(&server, &["jean@alpha.test", "luc@beta.test"], &message).await;
    assert!(reply.starts_with("250 "), "{reply}");
    assert_eq!(
        messages_in(&bench, &junk_box(&bench, &jean).await)
            .await
            .len(),
        1
    );
    assert_eq!(
        messages_in(&bench, &junk_box(&bench, &luc).await)
            .await
            .len(),
        1
    );
    assert!(messages_in(&bench, &jean.inbox).await.is_empty());
    let snapshot = spam_metrics(&server);
    // Un verdict par compte : deux au premier envoi, un au second
    assert_eq!(snapshot["reject_downgraded"], 1, "{snapshot:?}");
    assert_eq!(snapshot["verdict.reject"], 3);

    // Sous le seuil de refus : indésirable, jamais refusé
    let reply = send(
        &server,
        &["marie@alpha.test"],
        &junk("marie@alpha.test", "seuil"),
    )
    .await;
    assert!(reply.starts_with("250 "), "{reply}");
    assert_eq!(
        messages_in(&bench, &junk_box(&bench, &marie).await)
            .await
            .len(),
        1
    );
}

#[tokio::test]
async fn sieve_reads_the_verdict_and_the_user_choice_wins_over_junk() {
    let bench = bench().await;
    let (_, jean, marie) = people(&bench).await;
    scores(&bench).await;
    // jean : `spamtest` voit l'indésirable ; son `fileinto "INBOX"` l'emporte ; redirection et
    // réponse d'absence ne partent pas pour un indésirable
    crate::sieve::install(
        &jean,
        "tri",
        "require [\"spamtest\", \"relational\", \"comparator-i;ascii-numeric\", \"fileinto\", \"imap4flags\", \"vacation\"];\r\n\
         vacation :days 1 \"Absent.\";\r\n\
         if spamtest :value \"ge\" :comparator \"i;ascii-numeric\" \"5\" { fileinto :flags \"vu-par-spamtest\" \"INBOX\"; redirect \"marie@alpha.test\"; }\r\n",
    )
    .await;
    // marie : garde explicite
    crate::sieve::install(&marie, "garde", "keep;\r\n").await;
    let mut options = options();
    options.sieve = Some(
        SieveEngine::new(bench.system.clone(), SieveSettings::default(), HOSTNAME).expect("moteur"),
    );
    let server = serve(&bench, options).await;
    let reply = send(
        &server,
        &["jean@alpha.test", "marie@alpha.test"],
        &junk("jean@alpha.test", "choix"),
    )
    .await;
    assert!(reply.starts_with("250 "), "{reply}");
    let inbox = messages_in(&bench, &jean.inbox).await;
    assert_eq!(inbox.len(), 1, "fileinto INBOX l'emporte");
    let keywords = keywords(&bench, &inbox[0]).await;
    assert!(keywords.contains("vu-par-spamtest"), "{keywords}");
    assert!(messages_in(&bench, &junk_box(&bench, &jean).await)
        .await
        .is_empty());
    assert_eq!(
        messages_in(&bench, &marie.inbox).await.len(),
        1,
        "keep explicite"
    );
    // Ni redirection ni réponse d'absence
    assert_eq!(
        count(&bench, "(SELECT VALUE id FROM mail_submission)").await,
        0
    );
    let snapshot = server.handler.snapshot();
    assert_eq!(snapshot["sieve_redirects_skipped_junk"], 1, "{snapshot:?}");
    assert_eq!(snapshot["sieve_vacations_skipped_junk"], 1);

    // Message légitime d'un autre correspondant : `spamtest` sous 5, garde implicite en boîte
    // de réception, réponse d'absence envoyée
    let (mut client, _) = Client::connect(&server).await;
    client.cmd("EHLO client.ailleurs.test").await;
    let reply = client
        .transaction(
            "anne@ailleurs.test",
            &["jean@alpha.test"],
            &ham("jean@alpha.test", "sain").replace("paul@", "anne@"),
        )
        .await;
    assert!(reply.starts_with("250 "), "{reply}");
    assert_eq!(messages_in(&bench, &jean.inbox).await.len(), 2);
    assert_eq!(
        count(
            &bench,
            "(SELECT VALUE id FROM mail_submission WHERE origin = 'vacation')"
        )
        .await,
        1
    );
}

#[tokio::test]
async fn a_junk_message_is_not_forwarded_and_is_refused_when_forwarding_is_all_it_asks() {
    let bench = bench().await;
    let (domain, jean, _) = people(&bench).await;
    scores(&bench).await;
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
    let server = serve(&bench, options()).await;
    let forwards = "(SELECT VALUE id FROM mail_submission WHERE origin = 'forward')";

    // Alias à compte et à cible extérieure : rangé en « Junk », transfert sauté et compté
    let reply = send(
        &server,
        &["equipe@alpha.test"],
        &junk("equipe@alpha.test", "equipe"),
    )
    .await;
    assert!(reply.starts_with("250 "), "{reply}");
    assert_eq!(
        messages_in(&bench, &junk_box(&bench, &jean).await)
            .await
            .len(),
        1
    );
    assert_eq!(count(&bench, forwards).await, 0);
    assert_eq!(server.handler.snapshot()["forwards_junk"], 1);
    assert_eq!(spam_metrics(&server)["forwards_skipped"], 1);

    // Message légitime : transféré
    let reply = send(
        &server,
        &["equipe@alpha.test"],
        &ham("equipe@alpha.test", "sain"),
    )
    .await;
    assert!(reply.starts_with("250 "), "{reply}");
    assert_eq!(count(&bench, forwards).await, 1);

    // Alias dont plus aucun compte n'est servi : le transfert est tout ce que le message
    // demande ; indésirable, il est refusé (l'expéditeur est prévenu par son serveur)
    let engine = server.spam.clone().expect("moteur");
    let pipeline = DeliveryPipeline::new(bench.ingest.clone()).with_spam(engine.clone());
    let reception = Reception::new(bench.system.clone(), pipeline);
    let raw = junk("equipe@alpha.test", "relais");
    let mut message = local(&jean, &raw, Some(evidence(false)));
    message.recipients[0].address = "equipe@alpha.test".to_string();
    message.recipients[0].rcpt = "equipe@alpha.test".to_string();
    message.recipients[0].accounts.clear();
    let parsed = parse(raw.as_bytes(), &MimeLimits::default()).expect("message lisible");
    let forwards_asked = [ForwardTarget {
        alias: "equipe@alpha.test".to_string(),
        to: vec!["externe@ailleurs.test".to_string()],
    }];
    let result = reception
        .receive(InboundMessage {
            message: &message,
            parsed: &parsed,
            returns: &[],
            forwards: &forwards_asked,
            reports: &[],
            reject: RejectPolicy::Smtp,
        })
        .await;
    assert!(
        matches!(
            result,
            ReceptionResult::Rejected {
                reason: RejectReason::Spam
            }
        ),
        "{result:?}"
    );
    assert_eq!(count(&bench, forwards).await, 1);
    assert_eq!(engine.snapshot()["smtp_refused"], 1);
}

/// Message dont le corps cite un lien vers `domaine`.
fn linked(to: &str, subject: &str, domain: &str) -> String {
    ham(to, subject).replace(
        "Bonjour.",
        &format!("Voir https://{domain}/offre maintenant."),
    )
}

#[tokio::test]
async fn dns_lists_tag_only_on_answers_inside_127_and_never_hold_the_delivery() {
    let bench = bench().await;
    let (_, jean, _) = people(&bench).await;
    // Zone du catalogue activée par l'exploitant ; une zone hors catalogue est ignorée
    bench
        .run("RETURN fn::mail_settings_set({ spam_junk_score: 50, spam_scores: { DBL_SPAM: 60 }, spam_dnsbl: ['dbl.spamhaus.org', 'bl.spamcop.net'] });")
        .await;
    let mut options = options();
    options.resolver.set_ips(
        "liste-essai.com.dbl.spamhaus.org",
        &[IpAddr::V4(Ipv4Addr::new(127, 0, 1, 2))],
    );
    // Réponse hors de 127.0.0.0/8 : refus de l'opérateur ou zone détournée
    options.resolver.set_ips(
        "detournee-essai.net.dbl.spamhaus.org",
        &[IpAddr::V4(Ipv4Addr::new(203, 0, 113, 7))],
    );
    let server = serve(&bench, options).await;
    for (subject, domain) in [
        ("liste", "liste-essai.com"),
        ("detournee", "detournee-essai.net"),
        ("propre", "propre-essai.org"),
    ] {
        let reply = send(
            &server,
            &["jean@alpha.test"],
            &linked("jean@alpha.test", subject, domain),
        )
        .await;
        assert!(reply.starts_with("250 "), "{subject} : {reply}");
    }
    let filed = messages_in(&bench, &junk_box(&bench, &jean).await).await;
    assert_eq!(filed.len(), 1);
    assert!(stored(&bench, &jean, &filed[0])
        .await
        .contains("Subject: liste"));
    assert_eq!(messages_in(&bench, &jean.inbox).await.len(), 2);
    let snapshot = spam_metrics(&server);
    assert_eq!(
        snapshot["dns.dnsbl.STWT_DBL_SPAMHAUS_DOMAIN.listed"], 1,
        "{snapshot:?}"
    );
    assert_eq!(snapshot["dns.dnsbl.STWT_DBL_SPAMHAUS_DOMAIN.refused"], 1);
    assert!(snapshot["dns.dnsbl.STWT_DBL_SPAMHAUS_DOMAIN.clean"] >= 1);
    assert_eq!(snapshot["tag.DBL_SPAM"], 1);
    assert_eq!(snapshot["dnsbl_zones_ignored"], 1);
    assert!(
        !snapshot.keys().any(|key| key.contains("SPAMCOP")),
        "{snapshot:?}"
    );
}

#[tokio::test]
async fn a_dns_deadline_passed_leaves_the_message_delivered_without_the_tag() {
    let bench = bench().await;
    let (_, jean, _) = people(&bench).await;
    bench
        .run("RETURN fn::mail_settings_set({ spam_junk_score: 50, spam_scores: { DBL_SPAM: 60 }, spam_dnsbl: ['dbl.spamhaus.org'] });")
        .await;
    let mut options = options();
    options.spam = Some(SpamSettings {
        dns_deadline_ms: 200,
        ..SpamSettings::default()
    });
    options.resolver.set_ips(
        "liste-essai.com.dbl.spamhaus.org",
        &[IpAddr::V4(Ipv4Addr::new(127, 0, 1, 2))],
    );
    options.resolver.set_delay(Duration::from_millis(600));
    let server = serve(&bench, options).await;
    let reply = send(
        &server,
        &["jean@alpha.test"],
        &linked("jean@alpha.test", "lent", "liste-essai.com"),
    )
    .await;
    assert!(reply.starts_with("250 "), "{reply}");
    assert_eq!(messages_in(&bench, &jean.inbox).await.len(), 1);
    let snapshot = spam_metrics(&server);
    assert!(
        snapshot["dns.dnsbl.STWT_DBL_SPAMHAUS_DOMAIN.timeout"] >= 1,
        "{snapshot:?}"
    );
    assert!(!snapshot.contains_key("tag.DBL_SPAM"));
    assert_eq!(snapshot["verdict.ham"], 1);
}

#[tokio::test]
async fn an_organisation_that_turns_the_filter_off_gets_unscanned_mail() {
    let bench = bench().await;
    let (_, jean, _) = people(&bench).await;
    scores(&bench).await;
    bench
        .run("RETURN fn::mail_settings_set({ tenant: 'auth_organization:alpha', spam_enabled: false });")
        .await;
    let server = serve(&bench, options()).await;
    let reply = send(
        &server,
        &["jean@alpha.test"],
        &junk("jean@alpha.test", "coupe"),
    )
    .await;
    assert!(reply.starts_with("250 "), "{reply}");
    let inbox = messages_in(&bench, &jean.inbox).await;
    assert_eq!(inbox.len(), 1);
    let verdict: String = bench
        .value(&format!(
            "RETURN (SELECT VALUE reception.spam.verdict FROM ONLY {});",
            inbox[0]
        ))
        .await;
    assert_eq!(verdict, "not_scanned");
    // Sans verdict : aucun en-tête ajouté, ceux de l'expéditeur retirés quand même
    assert!(!stored(&bench, &jean, &inbox[0]).await.contains("X-Spam-"));
    assert_eq!(spam_metrics(&server)["not_scanned.disabled"], 1);
}

/// Message remis par la chaîne sans dialogue SMTP, comme le fait la route locale.
pub(crate) fn local(
    person: &Person,
    bytes: &str,
    analysis: Option<SpamEvidence>,
) -> ReceivedMessage {
    let bytes = Bytes::from(bytes.to_string());
    ReceivedMessage {
        received: bytes.clone(),
        stored: bytes,
        sender: "paul@beta.test".to_string(),
        recipients: vec![RecipientTarget {
            address: "jean@alpha.test".to_string(),
            rcpt: "jean@alpha.test".to_string(),
            tenant: RecordId::new("auth_organization", "alpha"),
            accounts: vec![TargetAccount::plain(
                RecordId::parse_simple(&person.account).expect("compte"),
            )],
        }],
        traps: Vec::new(),
        authentication: ["none".into(), "none".into(), "none".into(), "none".into()],
        quarantine: false,
        tls: true,
        received_at: MailDatetime::now(),
        origin: Some(ForwardReception {
            envelope_from: Some("paul@beta.test".to_string()),
            spf: "none".into(),
            envelope_dkim: true,
        }),
        smtputf8: false,
        require_tls: false,
        analysis,
    }
}

pub(crate) fn evidence(local_route: bool) -> SpamEvidence {
    SpamEvidence {
        remote_ip: IpAddr::V4(Ipv4Addr::LOCALHOST),
        ehlo: None,
        spf_mail_from: None,
        spf_ehlo: None,
        dkim: Vec::new(),
        arc: None,
        dmarc: None,
        dmarc_pass: Vec::new(),
        dmarc_policy: None,
        iprev: None,
        iprev_ptr: None,
        eight_bit: false,
        local_route,
    }
}

#[tokio::test]
async fn the_local_route_never_refuses_and_asks_no_dns_question() {
    let bench = bench().await;
    let (_, jean, _) = people(&bench).await;
    bench
        .run("RETURN fn::mail_settings_set({ spam_junk_score: 50, spam_reject_score: 80, spam_scores: { MISSING_MID: 60, MISSING_DATE: 40 }, spam_dnsbl: ['dbl.spamhaus.org'] });")
        .await;
    let resolver = crate::smtp::resolver();
    let resolver = Arc::new(resolver);
    let engine = SpamEngine::new(
        SpamServices {
            store: bench.system.clone(),
            resolver: resolver.clone(),
            secrets: None,
            budget: MemoryBudget::new(64 << 20),
            learning: None,
        },
        SpamSettings::default(),
    )
    .expect("moteur");
    let pipeline = DeliveryPipeline::new(bench.ingest.clone()).with_spam(engine.clone());
    let reception = Reception::new(bench.system.clone(), pipeline.clone());
    let raw = worst("jean@alpha.test", "local")
        .replace("Bonjour.", "Voir https://liste-essai.com/offre.");
    let message = local(&jean, &raw, Some(evidence(true)));
    let parsed = parse(raw.as_bytes(), &MimeLimits::default()).expect("message lisible");
    let asked = resolver.queries();
    let result = reception
        .receive(InboundMessage {
            message: &message,
            parsed: &parsed,
            returns: &[],
            forwards: &[],
            reports: &[],
            reject: RejectPolicy::Local,
        })
        .await;
    assert!(
        matches!(result, ReceptionResult::Accepted { .. }),
        "{result:?}"
    );
    assert_eq!(
        resolver.queries(),
        asked,
        "aucune question DNS sur la route locale"
    );
    assert_eq!(
        messages_in(&bench, &junk_box(&bench, &jean).await)
            .await
            .len(),
        1
    );
    let snapshot = engine.snapshot();
    assert_eq!(snapshot["verdict.reject"], 1, "{snapshot:?}");
    assert_eq!(snapshot["reject_downgraded"], 1);
    assert!(!snapshot.contains_key("smtp_refused"));

    // Avis déposé par le serveur (aucune analyse demandée) : jamais analysé, copie inchangée
    let notice = local(&jean, &junk("jean@alpha.test", "avis"), None);
    let delivered = pipeline.deliver(&notice).await;
    assert!(
        matches!(delivered, PipelineResult::Delivered { .. }),
        "{delivered:?}"
    );
    let inbox = messages_in(&bench, &jean.inbox).await;
    assert_eq!(inbox.len(), 1);
    assert!(stored(&bench, &jean, &inbox[0])
        .await
        .contains("X-Spam-Flag: NO"));
    assert_eq!(engine.snapshot()["analysed"], 1);
}

#[tokio::test]
async fn a_notice_on_a_return_address_is_never_refused() {
    use crate::outbound::{outbound, FakeMx, MxScript};
    use lyxal_mail::models::RecipientState;

    let out = outbound().await;
    let jean = out.bench.person("jean", "alpha", &out.domain).await;
    let mx = FakeMx::start(MxScript::default()).await;
    let (submission, address) = crate::returns::sent_by_jean(&out, &mx, "paul@ailleurs.test").await;
    // Tout message sans `Message-ID` est à refuser pour l'organisation
    out.bench
        .run("RETURN fn::mail_settings_set({ spam_junk_score: 50, spam_reject_score: 55, spam_scores: { MISSING_MID: 60 } });")
        .await;
    let server = serve(&out.bench, options()).await;
    let notice = crate::returns::report(&address, "paul@ailleurs.test", "failed", "5.1.1");
    let (head, body) = notice.split_once("Message-ID:").expect("avis");
    let notice = format!("{head}{}", body.split_once("\r\n").expect("ligne").1);
    let (mut client, _) = Client::connect(&server).await;
    client.cmd("EHLO mx.distant.test").await;
    let reply = client.transaction("", &[&address], &notice).await;
    assert!(reply.starts_with("250 "), "{reply}");
    assert_eq!(out.states(&submission).await[0].1, RecipientState::Bounced);
    let snapshot = spam_metrics(&server);
    assert_eq!(snapshot["analysed"], 1, "{snapshot:?}");
    assert!(!snapshot.contains_key("smtp_refused"));
    assert_eq!(server.handler.snapshot()["messages_refused.spam"], 0);
    // Rangé en « Junk » du compte expéditeur (décision J43), marqué `$junk`
    let filed = messages_in(&out.bench, &junk_box(&out.bench, &jean).await).await;
    assert_eq!(filed.len(), 1);
    assert_eq!(keywords(&out.bench, &filed[0]).await, "$junk");
    assert!(messages_in(&out.bench, &jean.inbox).await.is_empty());
    // Une réponse automatique saine reste en boîte de réception
    let reply = client
        .transaction(
            "auto@ailleurs.test",
            &[&address],
            &ham("jean@alpha.test", "absent"),
        )
        .await;
    assert!(reply.starts_with("250 "), "{reply}");
    assert_eq!(messages_in(&out.bench, &jean.inbox).await.len(), 1);
    // Le même message pour un compte ordinaire est refusé
    let reply = client.transaction("", &["jean@alpha.test"], &notice).await;
    assert!(reply.starts_with("550 5.7.1"), "{reply}");
}

/// Transaction d'un expéditeur choisi.
async fn send_from(server: &Server, from: &str, to: &[&str], message: &str) -> String {
    let (mut client, _) = Client::connect(server).await;
    client.cmd("EHLO client.ailleurs.test").await;
    let reply = client.transaction(from, to, message).await;
    client.cmd("QUIT").await;
    reply
}

async fn sizes(bench: &Bench, person: &Person) -> (usize, usize) {
    let junk = junk_box(bench, person).await;
    (
        messages_in(bench, &person.inbox).await.len(),
        messages_in(bench, &junk).await.len(),
    )
}

#[tokio::test]
async fn sender_lists_weigh_on_their_account_only_and_approve_authenticated_senders_only() {
    let bench = bench().await;
    let (_, jean, marie) = people(&bench).await;
    scores(&bench).await;
    let server = serve(&bench, options()).await;
    let both = ["jean@alpha.test", "marie@alpha.test"];
    for value in ["paul@ailleurs.test", "@libre.test"] {
        jean.store
            .spam_sender_add(SpamSenderAddParams {
                account: None,
                tenant: None,
                kind: SpamSenderKind::Allow,
                value: value.to_string(),
            })
            .await
            .expect("expéditeur approuvé");
    }

    // Approuvé et authentifié (SPF aligné, DMARC) : en boîte de jean, « Junk » de marie
    let reply = send(&server, &both, &junk("jean@alpha.test", "approuve")).await;
    assert!(reply.starts_with("250 "), "{reply}");
    assert_eq!(sizes(&bench, &jean).await, (1, 0));
    assert_eq!(sizes(&bench, &marie).await, (0, 1));

    // Approuvé mais non authentifié (ni SPF, ni DKIM, ni DMARC) : la liste ne sert pas
    let forged = junk("jean@alpha.test", "imite").replace("paul@ailleurs.test", "eve@libre.test");
    let reply = send_from(&server, "eve@libre.test", &["jean@alpha.test"], &forged).await;
    assert!(reply.starts_with("250 "), "{reply}");
    assert_eq!(sizes(&bench, &jean).await, (1, 1));

    // Bloqué par l'organisation : « Junk » de tous, même sain, même approuvé par le compte, et
    // jamais refusé de ce seul fait
    bench
        .run("LET $added = fn::mail_spam_sender_add({ tenant: 'auth_organization:alpha', kind: 'block', value: '@ailleurs.test' }); IF !$added.ok { THROW $added.error.code; };")
        .await;
    bench
        .run("RETURN fn::mail_settings_set({ spam_reject_score: 55 });")
        .await;
    let reply = send(&server, &both, &ham("jean@alpha.test", "bloque")).await;
    assert!(reply.starts_with("250 "), "{reply}");
    assert_eq!(sizes(&bench, &jean).await, (1, 2));
    assert_eq!(sizes(&bench, &marie).await, (0, 2));

    let snapshot = spam_metrics(&server);
    assert_eq!(snapshot["tag.USER_BLOCK"], 2, "{snapshot:?}");
    for key in snapshot.keys().map(|key| key.to_ascii_lowercase()) {
        for word in ["@", "alpha", "ailleurs", "libre", "paul", "jean"] {
            assert!(!key.contains(word), "{key}");
        }
    }
}

#[tokio::test]
async fn an_address_the_account_wrote_to_is_known_to_this_account_only() {
    use crate::outbound::{outbound, FakeMx, MxScript};

    let mut out = outbound().await;
    let jean = out.bench.person("jean", "alpha", &out.domain).await;
    let marie = out.bench.person("marie", "alpha", &out.domain).await;
    out.bench
        .run("RETURN fn::mail_settings_set({ spam_junk_score: 50, spam_scores: { MISSING_MID: 60, REP_SENT_TO: -30 } });")
        .await;
    let worker = crate::smtp::spam_engine(
        &out.bench,
        "n1",
        Arc::new(crate::smtp::resolver()),
        SpamSettings::default(),
    );
    out.spam = Some(worker.clone());
    let mx = FakeMx::start(MxScript::default()).await;

    // Envoi d'un module : aucun compte n'écrit ; envoi de jean : son destinataire est compté
    out.module_send(&["module@ailleurs.test"], crate::outbound::MESSAGE)
        .await;
    crate::returns::sent_by_jean(&out, &mx, "paul@ailleurs.test").await;
    let rows: Vec<String> = out
        .bench
        .values("SELECT VALUE string::concat(<string> account, ' ', kind, ' ', <string> ham, ' ', <string> spam) FROM mail_spam_reputation;")
        .await;
    assert_eq!(rows, vec![format!("{} sent_to 1 0", jean.account)]);
    assert_eq!(worker.snapshot()["reputation.sent"], 1);
    let clear: i64 = out
        .bench
        .value("RETURN count(SELECT id FROM mail_spam_reputation WHERE string::contains(<string> hash, 'paul') OR string::contains(<string> hash, 'ailleurs'));")
        .await;
    assert_eq!(clear, 0);

    let server = serve(&out.bench, options()).await;
    let both = ["jean@alpha.test", "marie@alpha.test"];
    let reply = send(&server, &both, &junk("jean@alpha.test", "suite")).await;
    assert!(reply.starts_with("250 "), "{reply}");
    assert_eq!(sizes(&out.bench, &jean).await, (1, 0));
    assert_eq!(sizes(&out.bench, &marie).await, (0, 1));
    assert_eq!(spam_metrics(&server)["tag.REP_SENT_TO"], 1);
}

#[tokio::test]
async fn a_trap_teaches_spam_and_weighs_on_the_copies_of_its_message() {
    let bench = bench().await;
    let (domain, jean, _) = people(&bench).await;
    bench
        .run("RETURN fn::mail_settings_set({ spam_junk_score: 50, spam_scores: { SPAM_TRAP: 90 } });")
        .await;
    bench
        .run(&format!("LET $trap = fn::mail_address_create({{ domain: '{domain}', local_part: 'offres', kind: 'trap' }}); IF !$trap.ok {{ THROW $trap.error.code; }};"))
        .await;
    let server = serve(&bench, options()).await;
    let samples = || async {
        let rows: Vec<String> = bench
            .values("SELECT VALUE string::concat(label, ' ', source, ' ', <string> (account ?? 'sans'), ' ', <string> (content ?? 'sans')) FROM mail_spam_sample;")
            .await;
        rows
    };

    // Seul destinataire : accepté, appris, remis à personne ; une fois par message
    let alone = ham("offres@alpha.test", "appat");
    for _ in 0..2 {
        let reply = send(&server, &["offres@alpha.test"], &alone).await;
        assert!(reply.starts_with("250 "), "{reply}");
    }
    assert_eq!(samples().await, vec!["spam trap sans sans".to_string()]);
    assert_eq!(count(&bench, "SELECT VALUE id FROM mail_message").await, 0);
    assert_eq!(
        count(&bench, "SELECT VALUE id FROM mail_spam_reputation").await,
        0
    );
    let snapshot = spam_metrics(&server);
    assert_eq!(
        (snapshot["traps.recorded"], snapshot["traps.known"]),
        (1, 1)
    );

    // Piège et compte ensemble : l'exemplaire du compte est indésirable
    let to = ["jean@alpha.test", "offres@alpha.test"];
    let reply = send(&server, &to, &ham("jean@alpha.test", "copie")).await;
    assert!(reply.starts_with("250 "), "{reply}");
    assert_eq!(sizes(&bench, &jean).await, (0, 1));
    assert_eq!(samples().await.len(), 2);

    // Appris par l'entraîneur comme tout échantillon
    let engine = server.spam.as_ref().expect("moteur");
    let report = engine
        .trainer()
        .expect("entraîneur")
        .train_pending()
        .await
        .expect("apprentissage");
    assert_eq!((report.claimed, report.trained), (2, 2), "{report:?}");
    assert_eq!(
        count(&bench, "SELECT VALUE id FROM mail_spam_reputation").await,
        0
    );

    // Réglage coupé : ni appris, ni pesé ; l'adresse reste acceptée
    bench
        .run("RETURN fn::mail_settings_set({ tenant: 'auth_organization:alpha', spam_traps: false });")
        .await;
    let reply = send(&server, &to, &ham("jean@alpha.test", "coupe")).await;
    assert!(reply.starts_with("250 "), "{reply}");
    assert_eq!(sizes(&bench, &jean).await, (1, 1));
    assert_eq!(samples().await.len(), 2);
}

/// Coût de la préparation d'un verdict avec huit fiches de réputation et une liste par compte.
#[tokio::test]
#[ignore = "mesure"]
async fn reputation_measures() {
    let bench = bench().await;
    let domain = bench.domain("alpha").await;
    let mut accounts = Vec::new();
    for rank in 0..64 {
        accounts.push(
            bench
                .person(&format!("m{rank}"), "alpha", &domain)
                .await
                .account,
        );
    }
    let hash = |n: usize| format!("{n:032x}");
    for chunk in accounts.chunks(50) {
        let items = chunk
            .iter()
            .flat_map(|account| {
                (0..8).map(|n| SpamSentItem {
                    account: account.clone(),
                    hash: hash(n),
                })
            })
            .collect();
        bench
            .system
            .spam_sent_record(SpamSentRecordParams { items })
            .await
            .expect("réputation");
    }
    for size in [1, 64] {
        for known in [0, 8] {
            let params = SpamPrepareParams {
                tenant: "auth_organization:alpha".to_string(),
                accounts: accounts[..size]
                    .iter()
                    .map(|account| SpamPrepareAccount {
                        account: account.clone(),
                        reputation: (0..known).map(hash).collect(),
                    })
                    .collect(),
                replies: Vec::new(),
                sender: Some(SpamSender {
                    address: Some("paul@ailleurs.test".to_string()),
                    domain: Some("ailleurs.test".to_string()),
                    org_domain: Some("ailleurs.test".to_string()),
                    authenticated: true,
                }),
            };
            let mut times = Vec::new();
            for _ in 0..200 {
                let started = std::time::Instant::now();
                let prepared = bench
                    .system
                    .spam_prepare(params.clone())
                    .await
                    .expect("préparation");
                times.push(started.elapsed());
                assert_eq!(prepared.reputation.len(), known * size);
            }
            times.sort();
            println!(
                "préparation : {size} compte(s), {known} fiche(s) : p50 {:?}, p95 {:?}",
                times[100], times[190]
            );
        }
    }
}
