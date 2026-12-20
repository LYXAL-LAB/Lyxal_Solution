// SPDX-License-Identifier: AGPL-3.0-only

//! Rapports émis (sous-lot 7c, plan §7.4 et §15.2) : comptes DMARC de la réception du port 25
//! (politique avec `rua=` seulement, décision temporaire non comptée), travaux créés à
//! l'écriture du registre, puis envoi de bout en bout : rapports DMARC et TLS écrits, déposés
//! dans la file sous l'origine `report`, remis au faux MX du banc d'envoi et relus par les
//! lecteurs du sous-lot 7a ; adresse `https:` servie par un faux envoi ; autorisation des
//! adresses d'un autre domaine (RFC 7489 §7.1) ; travail repris sans second dépôt.

use async_trait::async_trait;
use lyxal_mail::auth::EmbeddedSuffixList;
use lyxal_mail::dns::{MailResolver, StaticResolver};
use lyxal_mail::models::{DmarcPublished, DmarcTallyAuth, DmarcTallyKey, RecipientState};
use lyxal_mail::report::{Endpoints, TallyPolicy};
use lyxal_mail::{ReportIdentity, ReportLedger, ReportPoster, ReportSender};
use lyxal_mail_proto::report::{read_message, Report, ReportKind, ReportLimits};
use lyxal_runtime::worker::CancellationToken;
use lyxal_surreal::SurrealValue;
use std::net::IpAddr;
use std::sync::{Arc, Mutex};

use crate::outbound::{outbound, resolver, run, FakeMx, MxScript, MESSAGE};
use crate::smtp::{message, people, serve, Client, Options};
use crate::support::bench;

/// Faux envoi HTTPS : garde l'adresse et la taille de chaque rapport.
#[derive(Default)]
struct FakePoster {
    posts: Mutex<Vec<(String, usize)>>,
}

#[async_trait]
impl ReportPoster for FakePoster {
    async fn post(&self, url: &str, body: Vec<u8>) -> bool {
        self.posts
            .lock()
            .unwrap()
            .push((url.to_string(), body.len()));
        true
    }
}

#[derive(SurrealValue)]
struct Job {
    kind: String,
    state: String,
    destinations: i64,
    submissions: Vec<String>,
}

#[tokio::test]
async fn received_messages_are_counted_only_when_the_policy_asks_for_reports() {
    let bench = bench().await;
    let _ = people(&bench).await;
    let ledger = ReportLedger::new();
    let mut options = Options::new();
    options
        .resolver
        .set_txt(
            "_dmarc.alpha.test",
            &["v=DMARC1; p=reject; rua=mailto:dmarc@alpha.test"],
        )
        .set_txt("_dmarc.beta.test", &["v=DMARC1; p=quarantine"]);
    options.ledger = Some(ledger.clone());
    let server = serve(&bench, options).await;
    let (mut client, _) = Client::connect(&server).await;
    client.cmd("EHLO client.ailleurs.test").await;
    // Usurpation de alpha.test refusée par DMARC : comptée (disposition reject)
    let reply = client
        .transaction(
            "paul@ailleurs.test",
            &["jean@alpha.test"],
            &message("Patron <patron@alpha.test>", "virement", "Corps."),
        )
        .await;
    assert!(reply.starts_with("550 5.7.1"), "{reply}");
    // beta.test ne demande pas de rapport : rien n'est compté
    let reply = client
        .transaction(
            "qui@beta.test",
            &["jean@alpha.test"],
            &message("<qui@beta.test>", "promo", "Offre."),
        )
        .await;
    assert!(reply.starts_with("250 2.0.0"), "{reply}");
    assert_eq!(ledger.pending(), 1);
    let flushed = ledger.flush(&bench.system).await.expect("registre écrit");
    assert_eq!(flushed.written, 1);

    #[derive(SurrealValue)]
    struct Tally {
        source_ip: String,
        header_from: String,
        envelope_from: Option<String>,
        disposition: String,
        dkim: String,
        spf: String,
        count: i64,
    }
    let tallies = bench
        .values::<Tally>(
            "SELECT key.source_ip AS source_ip, key.header_from AS header_from, key.envelope_from AS envelope_from, key.disposition AS disposition, key.dkim AS dkim, key.spf AS spf, count FROM mail_report_tally WHERE kind = 'dmarc'",
        )
        .await;
    assert_eq!(tallies.len(), 1);
    let tally = &tallies[0];
    assert_eq!(tally.source_ip, "127.0.0.1");
    assert_eq!(tally.header_from, "alpha.test");
    assert_eq!(tally.envelope_from.as_deref(), Some("ailleurs.test"));
    assert_eq!(
        (
            tally.disposition.as_str(),
            tally.dkim.as_str(),
            tally.spf.as_str()
        ),
        ("reject", "fail", "fail")
    );
    assert_eq!(tally.count, 1);
    let rua = bench
        .values::<Vec<String>>(
            "SELECT VALUE policy.rua FROM mail_report_job WHERE kind = 'dmarc' AND domain = 'alpha.test'",
        )
        .await;
    assert_eq!(rua, vec![vec!["mailto:dmarc@alpha.test".to_string()]]);
}

#[tokio::test]
async fn dmarc_and_tls_reports_are_written_queued_delivered_and_never_sent_twice() {
    let out = outbound().await;
    let mx = FakeMx::start(MxScript::default()).await;
    let mut dns = resolver("mx.ailleurs.test", &["ailleurs.test"]);
    dns.set_mx("tiers.test", &[(10, "mx.tiers.test")])
        .set_ips("mx.tiers.test", &["127.0.0.1".parse::<IpAddr>().unwrap()])
        .set_txt(
            "_smtp._tls.ailleurs.test",
            &["v=TLSRPTv1; rua=mailto:tls@ailleurs.test,https://rapports.ailleurs.test/tlsrpt"],
        )
        .set_txt("ailleurs.test._report._dmarc.tiers.test", &["v=DMARC1"]);
    let dns: Arc<dyn MailResolver> = Arc::new(out.provision(dns).await);
    // Clés DKIM du nœud ouvertes une fois (cache) : les envois réservés ensemble se préparent
    // sans ouvrir la même clé en même temps
    let warm = out.module_send(&["paul@ailleurs.test"], MESSAGE).await;
    let running = run(out.worker(&mx, dns.clone(), None));
    out.wait_final(&warm).await;
    running.stop().await;

    // Comptes du jour : un message reçu (DMARC) et une connexion TLS de l'envoi
    let ledger = ReportLedger::new();
    let source: IpAddr = "192.0.2.7".parse().unwrap();
    ledger.record_dmarc(
        "ailleurs.test",
        DmarcTallyKey {
            source_ip: source.to_string(),
            header_from: "ailleurs.test".to_string(),
            envelope_from: Some("ailleurs.test".to_string()),
            disposition: "none".to_string(),
            dkim: "pass".to_string(),
            spf: "pass".to_string(),
            auth: DmarcTallyAuth::default(),
            reason: None,
        },
        DmarcPublished {
            p: "none".to_string(),
            sp: None,
            pct: 100,
            adkim: "r".to_string(),
            aspf: "r".to_string(),
            rua: vec![
                "mailto:dmarc@ailleurs.test".to_string(),
                "mailto:externe@tiers.test!50m".to_string(),
            ],
        },
    );
    ledger.record_tls(
        "ailleurs.test",
        TallyPolicy::NoPolicyFound,
        None,
        Endpoints {
            mx: "mx.ailleurs.test",
            mx_ip: "127.0.0.1".parse().unwrap(),
            local_ip: None,
        },
    );
    ledger
        .flush(&out.bench.system)
        .await
        .expect("registre écrit");
    // Jour clos : travaux dus tout de suite
    out.bench
        .values::<lyxal_surreal::Value>("UPDATE mail_report_job SET next_at = time::now() - 1s")
        .await;

    let poster = Arc::new(FakePoster::default());
    let sender = ReportSender::new(
        out.bench.system.clone(),
        out.bench.ingest.clone(),
        dns.clone(),
        Arc::new(EmbeddedSuffixList),
        ReportIdentity {
            organization: "Alpha Courrier".to_string(),
            contact: "postmaster@alpha.test".to_string(),
            from: "noreply@alpha.test".to_string(),
        },
        Some(poster.clone()),
    );
    let cancel = CancellationToken::new();
    let report = sender.run(&cancel).await.expect("passage");
    assert_eq!((report.jobs, report.sent, report.failed), (2, 2, 0));
    assert_eq!(
        report.messages, 3,
        "deux adresses DMARC, une adresse TLS en mailto:"
    );
    assert_eq!(report.posts, 1);
    assert_eq!(
        poster.posts.lock().unwrap()[0].0,
        "https://rapports.ailleurs.test/tlsrpt"
    );

    let jobs = out
        .bench
        .values::<Job>(
            "SELECT kind, state, destinations, submissions.map(|$s| <string> $s) AS submissions FROM mail_report_job ORDER BY kind",
        )
        .await;
    assert_eq!(jobs.len(), 2);
    assert_eq!(
        (jobs[0].kind.as_str(), jobs[0].state.as_str()),
        ("dmarc", "sent")
    );
    assert_eq!(jobs[0].destinations, 2);
    assert_eq!(jobs[0].submissions.len(), 2);
    assert_eq!(
        (jobs[1].kind.as_str(), jobs[1].state.as_str()),
        ("tls", "sent")
    );
    assert_eq!(jobs[1].destinations, 2);
    assert_eq!(jobs[1].submissions.len(), 1);

    // Remise par le worker d'envoi au faux MX
    let running = run(out.worker(&mx, dns.clone(), None));
    for job in &jobs {
        for submission in &job.submissions {
            let states = out.wait_final(submission).await;
            assert!(
                states
                    .iter()
                    .all(|(_, state, _)| *state == RecipientState::Delivered),
                "{states:?}"
            );
        }
    }
    running.stop().await;
    let messages: Vec<_> = mx
        .messages()
        .into_iter()
        .filter(|(_, recipients, _)| !recipients[0].contains("paul@"))
        .collect();
    assert_eq!(messages.len(), 3);
    let mut dmarc = 0;
    let mut tls = 0;
    for (from, recipients, bytes) in &messages {
        assert!(from.ends_with("@alpha.test>"), "{from}");
        let text = String::from_utf8_lossy(bytes);
        assert!(text.contains("DKIM-Signature:"), "rapport signé");
        if recipients[0].contains("tls@") {
            let Report::Tls(read) =
                read_message(bytes, ReportKind::Tls, &ReportLimits::default()).expect("TLS relu")
            else {
                panic!("rapport TLS attendu");
            };
            assert_eq!(read.organization_name.as_deref(), Some("Alpha Courrier"));
            assert_eq!(read.policies.len(), 1);
            assert_eq!(read.policies[0].summary.successful_sessions, 1);
            tls += 1;
        } else {
            let Report::Dmarc(read) =
                read_message(bytes, ReportKind::Dmarc, &ReportLimits::default())
                    .expect("DMARC relu")
            else {
                panic!("rapport DMARC attendu");
            };
            assert_eq!(read.policy_published.domain, "ailleurs.test");
            assert_eq!(read.report_metadata.email, "postmaster@alpha.test");
            assert_eq!(read.records.len(), 1);
            assert_eq!(read.records[0].row.count, 1);
            assert_eq!(read.records[0].identifiers.envelope_to, None);
            dmarc += 1;
        }
    }
    assert_eq!((dmarc, tls), (2, 1));

    // Rien de dû ensuite ; un travail repris (panne avant la clôture) ne dépose pas deux fois
    let again = sender.run(&cancel).await.expect("passage");
    assert_eq!(again.jobs, 0);
    out.bench
        .values::<lyxal_surreal::Value>(
            "UPDATE mail_report_job SET state = 'pending', finished_at = NONE, next_at = time::now() - 1s WHERE kind = 'dmarc'",
        )
        .await;
    let replay = sender.run(&cancel).await.expect("passage");
    assert_eq!((replay.jobs, replay.sent), (1, 1));
    // Cumuls des trois passages du nœud (`/metrics` de l'hôte)
    let totals = sender.snapshot();
    assert_eq!(
        (
            totals["passes"],
            totals["pass_errors"],
            totals["jobs"],
            totals["sent"]
        ),
        (3, 0, 3, 3)
    );
    // Trois dépôts au premier passage, deux au rejeu (dédoublonnés par la clé
    // d'idempotence : « mêmes envois » ci-dessous)
    assert_eq!((totals["messages"], totals["posts"]), (5, 1));
    let replayed = out
        .bench
        .values::<Job>(
            "SELECT kind, state, destinations, submissions.map(|$s| <string> $s) AS submissions FROM mail_report_job WHERE kind = 'dmarc'",
        )
        .await;
    assert_eq!(replayed[0].submissions, jobs[0].submissions, "mêmes envois");
    let count = out
        .bench
        .value::<i64>("RETURN count(SELECT id FROM mail_submission WHERE origin = 'report')")
        .await;
    assert_eq!(count, 3);
}

#[tokio::test]
async fn a_report_without_a_usable_destination_is_skipped() {
    let out = outbound().await;
    let mut dns = StaticResolver::new();
    // Adresse d'un autre domaine sans autorisation publiée : non servie
    dns.set_mx("tiers.test", &[(10, "mx.tiers.test")]);
    let dns: Arc<dyn MailResolver> = Arc::new(dns);
    let ledger = ReportLedger::new();
    ledger.record_dmarc(
        "ailleurs.test",
        DmarcTallyKey {
            source_ip: "192.0.2.8".to_string(),
            header_from: "ailleurs.test".to_string(),
            envelope_from: None,
            disposition: "none".to_string(),
            dkim: "fail".to_string(),
            spf: "fail".to_string(),
            auth: DmarcTallyAuth::default(),
            reason: Some("arc=pass as[1].d=liste.test as[1].s=arc".to_string()),
        },
        DmarcPublished {
            p: "none".to_string(),
            sp: None,
            pct: 100,
            adkim: "r".to_string(),
            aspf: "r".to_string(),
            rua: vec!["mailto:externe@tiers.test".to_string()],
        },
    );
    // TLS sans enregistrement _smtp._tls : aucune destination
    ledger.record_tls(
        "ailleurs.test",
        TallyPolicy::NoPolicyFound,
        None,
        Endpoints {
            mx: "mx.ailleurs.test",
            mx_ip: "127.0.0.1".parse().unwrap(),
            local_ip: None,
        },
    );
    ledger
        .flush(&out.bench.system)
        .await
        .expect("registre écrit");
    out.bench
        .values::<lyxal_surreal::Value>("UPDATE mail_report_job SET next_at = time::now() - 1s")
        .await;
    let sender = ReportSender::new(
        out.bench.system.clone(),
        out.bench.ingest.clone(),
        dns,
        Arc::new(EmbeddedSuffixList),
        ReportIdentity {
            organization: "Alpha Courrier".to_string(),
            contact: "postmaster@alpha.test".to_string(),
            from: "noreply@alpha.test".to_string(),
        },
        None,
    );
    let report = sender
        .run(&CancellationToken::new())
        .await
        .expect("passage");
    assert_eq!((report.jobs, report.skipped, report.messages), (2, 2, 0));
    let states = out
        .bench
        .values::<String>("SELECT VALUE state FROM mail_report_job")
        .await;
    assert!(states.iter().all(|state| state == "skipped"), "{states:?}");
}
