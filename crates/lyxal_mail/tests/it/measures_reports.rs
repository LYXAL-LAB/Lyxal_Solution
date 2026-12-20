// SPDX-License-Identifier: AGPL-3.0-only

//! Mesures du lot 7 (plan du lot 7, §15.4), hors CI : essais `#[ignore]`, à lancer à la main sur
//! un binaire optimisé, un à la fois (la mémoire est lue sur tout le processus) :
//!
//! ```text
//! cargo test -p lyxal_mail --release --test it -- --ignored --nocapture --test-threads 1 measures_lot7
//! ```
//!
//! Base SurrealDB embarquée en mémoire (`mem://`) dans le processus, un seul nœud ; résolveur DNS
//! statique (le cache du résolveur du nœud est remplacé par une table en mémoire). Les relevés
//! sont reportés dans `README.md` (« Lot 7 : décisions du CTO et bilan », mesures).

use lyxal_crypto::{
    tls_client_config, DaneTlsa, TlsClientOptions, TlsServerVerification, TlsaRecord,
};
use lyxal_mail::auth::EmbeddedSuffixList;
use lyxal_mail::delivery::Reception;
use lyxal_mail::dns::{MailResolver, StaticResolver};
use lyxal_mail::models::{DmarcPublished, DmarcTallyAuth, DmarcTallyKey};
use lyxal_mail::outbound::OutboundMetrics;
use lyxal_mail::report::{Endpoints, TallyPolicy};
use lyxal_mail::tls_policy::{PolicyFetcher, StsLookup, StsResolver, TlsFailure};
use lyxal_mail::{DeliveryPipeline, ReportIdentity, ReportLedger, ReportOutcome, ReportSender};
use lyxal_mail_proto::report::write::{gzip, ReportMessage};
use lyxal_mail_proto::report::{read_document, Report, ReportKind, ReportLimits};
use lyxal_mail_proto::tls_policy::{parse_policy, StsPolicy};
use lyxal_runtime::worker::CancellationToken;
use std::net::IpAddr;
use std::sync::Arc;
use std::time::{Duration, Instant};

use crate::measures::{mean, percentile};
use crate::outbound::outbound;
use crate::reports::{day_start, receive, target};
use crate::support::bench;

/// Lignes d'un grand rapport (objectifs du §15.4).
const ROWS: usize = 10_000;

fn print_series(label: &str, durations: &mut [Duration]) {
    durations.sort();
    println!(
        "{label} : n {} | moyenne {:.4} ms | p50 {:.4} ms | p95 {:.4} ms | p99 {:.4} ms | max {:.4} ms",
        durations.len(),
        mean(durations),
        percentile(durations, 50),
        percentile(durations, 95),
        percentile(durations, 99),
        percentile(durations, 100),
    );
}

/// Mémoire résidente du processus, en Kio : (actuelle, plus haute depuis la remise à zéro).
fn memory() -> (u64, u64) {
    let status = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
    let read = |name: &str| {
        status
            .lines()
            .find(|line| line.starts_with(name))
            .and_then(|line| line.split_whitespace().nth(1))
            .and_then(|value| value.parse().ok())
            .unwrap_or(0)
    };
    (read("VmRSS:"), read("VmHWM:"))
}

/// Remet à zéro la plus haute mémoire résidente (Linux, `clear_refs` 5).
fn reset_peak() {
    let _ = std::fs::write("/proc/self/clear_refs", "5");
}

/// Lecteur de politique qui rend toujours la même politique `enforce`.
struct FixedPolicy(StsPolicy);

#[async_trait::async_trait]
impl PolicyFetcher for FixedPolicy {
    async fn fetch(&self, _domain: &str) -> Result<StsPolicy, TlsFailure> {
        Ok(self.0.clone())
    }
}

#[tokio::test]
#[ignore = "mesure, hors CI"]
async fn measures_lot7_sts_policy_in_cache() {
    let bench = bench().await;
    let mut dns = StaticResolver::new();
    dns.set_txt("_mta-sts.ailleurs.test", &["v=STSv1; id=20261207"]);
    let dns: Arc<dyn MailResolver> = Arc::new(dns);
    let policy = parse_policy(
        b"version: STSv1\r\nmode: enforce\r\nmx: mx.ailleurs.test\r\nmx: *.ailleurs.test\r\nmax_age: 604800\r\n",
    )
    .expect("politique");
    let fetcher: Arc<dyn PolicyFetcher> = Arc::new(FixedPolicy(policy));
    let resolver = |dns: Arc<dyn MailResolver>| {
        StsResolver::new(
            dns,
            bench.system.clone(),
            fetcher.clone(),
            Arc::new(OutboundMetrics::default()),
        )
    };
    // Première lecture : TXT, politique lue, rangée dans le cache partagé
    let node = resolver(dns.clone());
    assert!(matches!(
        node.lookup("ailleurs.test").await,
        StsLookup::Policy(_)
    ));

    // Cache mémoire du nœud (5 minutes) : cas de chaque envoi après le premier
    let mut memory = Vec::with_capacity(10_000);
    for _ in 0..10_000 {
        let start = Instant::now();
        let lookup = node.lookup("ailleurs.test").await;
        memory.push(start.elapsed());
        assert!(matches!(lookup, StsLookup::Policy(_)));
    }
    print_series(
        "MTA-STS, politique dans le cache mémoire du nœud",
        &mut memory,
    );

    // Nœud sans la politique en mémoire : TXT (résolveur) et cache partagé en base
    let mut shared = Vec::with_capacity(300);
    for _ in 0..300 {
        let fresh = resolver(dns.clone());
        let start = Instant::now();
        let lookup = fresh.lookup("ailleurs.test").await;
        shared.push(start.elapsed());
        assert!(matches!(lookup, StsLookup::Policy(_)));
    }
    print_series(
        "MTA-STS, politique dans le cache partagé (TXT + base), mémoire du nœud vide",
        &mut shared,
    );

    // Référence : domaine sans politique (TXT absent), mémoire du nœud vide
    let mut absent = Vec::with_capacity(300);
    for _ in 0..300 {
        let fresh = resolver(dns.clone());
        let start = Instant::now();
        let lookup = fresh.lookup("sans-politique.test").await;
        absent.push(start.elapsed());
        assert!(matches!(lookup, StsLookup::NoPolicy));
    }
    print_series(
        "MTA-STS, domaine sans politique, mémoire du nœud vide",
        &mut absent,
    );
}

#[test]
#[ignore = "mesure, hors CI"]
fn measures_lot7_dane_client_config() {
    let ee = TlsaRecord::from_parts(3, 1, 1, &[0xab; 32])
        .expect("TLSA")
        .expect("utilisable");
    let ta = TlsaRecord::from_parts(2, 0, 1, &[0xcd; 32])
        .expect("TLSA")
        .expect("utilisable");
    let tlsa = Arc::new(
        DaneTlsa::new(
            vec![ee, ta],
            vec!["mx.ailleurs.test".to_string(), "ailleurs.test".to_string()],
        )
        .expect("ensemble TLSA"),
    );
    let options = TlsClientOptions {
        verification: TlsServerVerification::Dane(tlsa),
        ..TlsClientOptions::default()
    };
    for _ in 0..100 {
        tls_client_config(&options).expect("configuration");
    }
    let mut dane = Vec::with_capacity(10_000);
    for _ in 0..10_000 {
        let start = Instant::now();
        let config = tls_client_config(&options).expect("configuration");
        dane.push(start.elapsed());
        drop(config);
    }
    print_series("Configuration TLS DANE (deux TLSA)", &mut dane);
    let webpki = TlsClientOptions::default();
    let mut reference = Vec::with_capacity(10_000);
    for _ in 0..10_000 {
        let start = Instant::now();
        let config = tls_client_config(&webpki).expect("configuration");
        reference.push(start.elapsed());
        drop(config);
    }
    print_series("Configuration TLS WebPki (référence)", &mut reference);
}

fn dmarc_key(index: usize) -> DmarcTallyKey {
    DmarcTallyKey {
        source_ip: format!("198.51.{}.{}", index / 250 % 250, index % 250 + 1),
        header_from: "ailleurs.test".to_string(),
        envelope_from: Some("ailleurs.test".to_string()),
        disposition: "none".to_string(),
        dkim: "pass".to_string(),
        spf: "pass".to_string(),
        auth: DmarcTallyAuth::default(),
        reason: None,
    }
}

fn published() -> DmarcPublished {
    DmarcPublished {
        p: "none".to_string(),
        sp: None,
        pct: 100,
        adkim: "r".to_string(),
        aspf: "r".to_string(),
        rua: vec!["mailto:dmarc@ailleurs.test".to_string()],
    }
}

#[test]
#[ignore = "mesure, hors CI"]
fn measures_lot7_dmarc_collection() {
    // Clés de 1 000 sources différentes, comme au port 25 ; clé et politique construites
    // pour chaque message, comme à la réception
    let ledger = ReportLedger::new();
    let rounds = 200_000;
    let start = Instant::now();
    for index in 0..rounds {
        ledger.record_dmarc("ailleurs.test", dmarc_key(index % 1_000), published());
    }
    let whole = start.elapsed();
    println!(
        "Collecte DMARC : {rounds} messages, {:.3} µs par message (clé et politique construites comprises), {} clés",
        whole.as_secs_f64() * 1e6 / rounds as f64,
        ledger.pending()
    );
    let keys: Vec<_> = (0..1_000).map(dmarc_key).collect();
    let policy = published();
    let start = Instant::now();
    for index in 0..rounds {
        ledger.record_dmarc("ailleurs.test", keys[index % 1_000].clone(), policy.clone());
    }
    println!(
        "Collecte DMARC : {:.3} µs par message (copie d'une clé prête)",
        start.elapsed().as_secs_f64() * 1e6 / rounds as f64
    );
}

#[tokio::test]
#[ignore = "mesure, hors CI"]
async fn measures_lot7_ledger_batches() {
    let bench = bench().await;
    let mut dmarc = Vec::new();
    let mut tls = Vec::new();
    for round in 0..10 {
        // Un lot de 500 clés DMARC neuves
        let ledger = ReportLedger::new();
        for index in 0..500 {
            ledger.record_dmarc(&format!("d{round}.test"), dmarc_key(index), published());
        }
        let start = Instant::now();
        let flushed = ledger.flush(&bench.system).await.expect("lot écrit");
        dmarc.push(start.elapsed());
        assert_eq!(flushed.batches, 1);
        assert_eq!(flushed.written, 500);

        // Un lot de 500 clés TLS neuves (échecs : MX et adresses gardés)
        let ledger = ReportLedger::new();
        for index in 0..500 {
            let mx = format!("mx{index}.t{round}.test");
            let ip: IpAddr = format!("203.0.{}.{}", index / 250, index % 250 + 1)
                .parse()
                .unwrap();
            ledger.record_tls(
                &format!("t{round}.test"),
                TallyPolicy::NoPolicyFound,
                Some(TlsFailure::StarttlsNotSupported),
                Endpoints {
                    mx: &mx,
                    mx_ip: ip,
                    local_ip: None,
                },
            );
        }
        let start = Instant::now();
        let flushed = ledger.flush(&bench.system).await.expect("lot écrit");
        tls.push(start.elapsed());
        assert_eq!(flushed.batches, 1);
    }
    print_series("Écriture d'un lot de 500 comptes DMARC", &mut dmarc);
    print_series("Écriture d'un lot de 500 comptes TLS", &mut tls);
}

/// Document DMARC de `rows` lignes (sources différentes) pour `domain`.
fn big_dmarc_xml(domain: &str, report_id: &str, rows: usize) -> String {
    let begin = day_start();
    let end = begin + 86_399;
    let mut xml = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<feedback>
  <report_metadata><org_name>Exemple</org_name><email>noreply-dmarc@exemple.test</email><report_id>{report_id}</report_id><date_range><begin>{begin}</begin><end>{end}</end></date_range></report_metadata>
  <policy_published><domain>{domain}</domain><adkim>r</adkim><aspf>r</aspf><p>none</p><sp>none</sp><pct>100</pct></policy_published>
"#
    );
    for index in 0..rows {
        let (a, b) = (index / 250 % 250, index % 250 + 1);
        let (dkim, spf) = if index % 7 == 0 {
            ("fail", "fail")
        } else {
            ("pass", "pass")
        };
        xml.push_str(&format!(
            "  <record><row><source_ip>198.51.{a}.{b}</source_ip><count>{}</count><policy_evaluated><disposition>none</disposition><dkim>{dkim}</dkim><spf>{spf}</spf></policy_evaluated></row><identifiers><header_from>{domain}</header_from><envelope_from>{domain}</envelope_from></identifiers><auth_results><dkim><domain>{domain}</domain><selector>s{}</selector><result>{dkim}</result></dkim><spf><domain>{domain}</domain><scope>mfrom</scope><result>{spf}</result></spf></auth_results></record>\n",
            index % 5 + 1,
            index % 3
        ));
    }
    xml.push_str("</feedback>\n");
    xml
}

/// Message de rapport DMARC compressé (gzip, Base64) porté comme un rapport émis par Lyxal.
fn big_dmarc_message(domain: &str, report_id: &str, rows: usize) -> Vec<u8> {
    let xml = big_dmarc_xml(domain, report_id, rows);
    let compressed = gzip(xml.as_bytes());
    let begin = day_start() as i64;
    ReportMessage {
        kind: ReportKind::Dmarc,
        from: "noreply-dmarc@exemple.test",
        from_name: "Exemple",
        to: &format!("dmarc-reports@{domain}"),
        policy_domain: domain,
        submitter: "exemple.test",
        report_id,
        begin,
        end: begin + 86_399,
        date: begin + 90_000,
        attachment: &compressed,
    }
    .write()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "mesure, hors CI"]
async fn measures_lot7_large_dmarc_report_received() {
    let bench = bench().await;
    bench.domain("alpha").await;
    let pipeline = DeliveryPipeline::new(bench.ingest.clone());
    let reception = Reception::new(bench.system.clone(), pipeline.clone());
    let target = target(&bench, "dmarc-reports@alpha.test").await;
    // Chauffe : un petit rapport
    let small = big_dmarc_message("alpha.test", "chauffe", 10);
    assert_eq!(
        receive(&reception, &target, small.into()).await,
        ReportOutcome::Recorded
    );
    for round in 0..3 {
        let message = big_dmarc_message("alpha.test", &format!("grand-{round}"), ROWS);
        let size = message.len();
        let (before, _) = memory();
        reset_peak();
        let start = Instant::now();
        let outcome = receive(&reception, &target, message.into()).await;
        let elapsed = start.elapsed();
        let (_, peak) = memory();
        assert_eq!(outcome, ReportOutcome::Recorded);
        println!(
            "Rapport DMARC reçu de {ROWS} lignes (message de {} Kio, gzip) : lu et inscrit en {:.3} s ; mémoire résidente {} Mio avant, pointe {} Mio (+{} Mio)",
            size / 1024,
            elapsed.as_secs_f64(),
            before / 1024,
            peak / 1024,
            peak.saturating_sub(before) / 1024
        );
    }
    let rows = bench
        .value::<i64>("RETURN count(SELECT id FROM mail_report_row)")
        .await;
    println!("Lignes inscrites : {rows}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "mesure, hors CI"]
async fn measures_lot7_large_dmarc_report_composed() {
    // Composition seule (document, gzip, message), sans base
    let xml = big_dmarc_xml("ailleurs.test", "compose", ROWS);
    let Ok(Report::Dmarc(report)) =
        read_document(xml.as_bytes(), ReportKind::Dmarc, &ReportLimits::default())
    else {
        panic!("rapport DMARC");
    };
    let mut compose = Vec::new();
    for _ in 0..5 {
        let start = Instant::now();
        let document = report.to_xml();
        let compressed = gzip(document.as_bytes());
        let message = ReportMessage {
            kind: ReportKind::Dmarc,
            from: "noreply@alpha.test",
            from_name: "Alpha Courrier",
            to: "dmarc@ailleurs.test",
            policy_domain: "ailleurs.test",
            submitter: "alpha.test",
            report_id: "compose",
            begin: 0,
            end: 86_399,
            date: 90_000,
            attachment: &compressed,
        }
        .write();
        compose.push(start.elapsed());
        assert!(message.len() > 1_000);
    }
    print_series(
        &format!("Composition d'un rapport DMARC de {ROWS} lignes (document, gzip, message)"),
        &mut compose,
    );

    // De bout en bout : comptes en base, lus par pages, rapport composé et déposé dans la file
    let out = outbound().await;
    let mut dns = StaticResolver::new();
    dns.set_mx("ailleurs.test", &[(10, "mx.ailleurs.test")]);
    let dns: Arc<dyn MailResolver> = Arc::new(out.provision(dns).await);
    let ledger = ReportLedger::new();
    for index in 0..ROWS {
        ledger.record_dmarc("ailleurs.test", dmarc_key(index), published());
    }
    ledger
        .flush(&out.bench.system)
        .await
        .expect("comptes écrits");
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
    let start = Instant::now();
    let report = sender
        .run(&CancellationToken::new())
        .await
        .expect("passage");
    let elapsed = start.elapsed();
    assert_eq!((report.jobs, report.sent, report.truncated), (1, 1, 0));
    println!(
        "Rapport DMARC émis de {ROWS} lignes : comptes lus, composé et déposé en {:.3} s",
        elapsed.as_secs_f64()
    );
}
