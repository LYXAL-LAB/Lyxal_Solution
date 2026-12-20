// SPDX-FileCopyrightText: 2021 Mechiel Lukkien <mechiel@ueber.net>
// SPDX-License-Identifier: MIT

//! Conformité hors ligne du lot 7 (plan du lot 7, §15.3) : cas des essais de Mox transposés en
//! essais Rust, là où `lyxal_mail_proto` a l'équivalent.
//!
//! Origine : Mox (<https://github.com/mjl-/mox>), commit figé
//! `b32f0def9763b2644ad7bd1e8b3894786e80858b`, licence MIT, « Copyright 2021 Mechiel Lukkien »
//! (avis complet : `LICENSES/MIT-Mox.txt`). Cas repris :
//!
//! * `mtasts/parse_test.go` (`TestRecord`, `TestParsePolicy`) et `mtasts/mtasts_test.go`
//!   (`TestLookup` pour la lecture des TXT, `TestMatches`) → [`mtasts_record`] ;
//! * `tlsrpt/parse_test.go` (`TestRecord`), `tlsrpt/lookup_test.go` (`TestLookup`) et
//!   `tlsrpt/report_test.go` (`TestReport` : document de la RFC 8460, messages, rapports réels)
//!   → [`tlsrpt_record`] et essais `tls_report_*` ;
//! * `dmarcrpt/parse_test.go` (`TestParseReport`, `TestParseMessageReport`) → [`dmarc_reports`].
//!
//! Les rapports réels de `testdata/dmarc-reports/` et `testdata/tlsreports/` de Mox sont copiés
//! sans modification dans `tests/corpus/mox/` (registre `SOURCES.md` §3). Ce qui relève du DNS,
//! du HTTPS ou de la poignée de main (suites de `CNAME`, lecture de la politique, classement des
//! erreurs TLS) est essayé dans `lyxal_mail` (`tests/it/mox.rs`) et `lyxal_crypto`. Écarts
//! voulus à Mox, notés à chaque cas : décrits dans le README du crate (« Conformité du lot 7 »).

#![allow(clippy::expect_used, clippy::unwrap_used, clippy::panic)]

use std::path::Path;

use lyxal_mail_proto::report::{
    dmarc, read_document, read_message, tlsrpt, Report, ReportError, ReportKind, ReportLimits,
};

fn corpus(dir: &str) -> Vec<(String, Vec<u8>)> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/corpus/mox")
        .join(dir);
    let mut files: Vec<_> = std::fs::read_dir(&root)
        .expect("corpus de Mox")
        .map(|entry| entry.expect("entrée").path())
        .collect();
    files.sort();
    files
        .into_iter()
        .map(|path| {
            let name = path.file_name().unwrap().to_string_lossy().to_string();
            (name, std::fs::read(&path).expect("lecture"))
        })
        .collect()
}

/// Remplace les fins de ligne LF par CRLF (comme `strings.ReplaceAll(…, "\n", "\r\n")` des
/// essais de Mox).
fn crlf(text: &str) -> String {
    text.replace('\n', "\r\n")
}

mod mtasts_record {
    use lyxal_mail_proto::tls_policy::{
        discover, parse_policy, MxPattern, PolicyError, StsDiscovery, StsMode, StsRecord,
    };

    fn good(txt: &str, id: &str) {
        assert_eq!(
            discover([txt]),
            StsDiscovery::Found(StsRecord { id: id.into() }),
            "{txt:?}"
        );
    }

    /// Enregistrement `v=STSv1` refusé (Mox : erreur de syntaxe) ; les versions autres que
    /// `STSv1` ne sont pas des enregistrements MTA-STS (aucune politique).
    fn bad(txt: &str) {
        assert!(
            matches!(discover([txt]), StsDiscovery::Invalid | StsDiscovery::None),
            "{txt:?} : {:?}",
            discover([txt])
        );
        assert!(
            !matches!(discover([txt]), StsDiscovery::Found(_)),
            "{txt:?}"
        );
    }

    #[test]
    fn record() {
        // mtasts/parse_test.go, TestRecord
        good("v=STSv1; id=20160831085700Z;", "20160831085700Z");
        good("v=STSv1; \t id=20160831085700Z  \t;", "20160831085700Z");
        good("v=STSv1; id=a", "a");
        good("v=STSv1; id=a; more=a; ext=2", "a");

        bad("v=STSv0");
        bad("v=STSv10");
        bad("v=STSv2");
        bad("v=STSv1"); // id absent
        bad("v=STSv1;"); // id absent
        bad("v=STSv1; ext=1"); // id absent
        bad("v=STSv1; id="); // id vide
        bad("v=STSv1; id=012345678901234567890123456789012"); // id trop long
        bad("v=STSv1; id=test-123"); // id invalide
        bad("v=STSv1; id=a; more="); // valeur d'extension vide
        bad("v=STSv1; id=a; a12345678901234567890123456789012=1"); // nom d'extension trop long
        bad("v=STSv1; id=a; 1%=a"); // nom d'extension invalide
        bad("v=STSv1; id=a; test=="); // valeur d'extension invalide
        bad("v=STSv1; id=a;;"); // point-virgule en trop
    }

    #[test]
    fn record_lookup() {
        // mtasts/mtasts_test.go, TestLookup : enregistrements TXT d'un nom (les suites de
        // `CNAME` et les pannes DNS relèvent du résolveur de `lyxal_mail`)
        assert_eq!(discover(Vec::<&str>::new()), StsDiscovery::None); // absent.example
        assert_eq!(discover(["bogus", "more"]), StsDiscovery::None); // other.example
        assert_eq!(
            discover(["v=STSv1; id=1"]),
            StsDiscovery::Found(StsRecord { id: "1".into() })
        );
        assert_eq!(
            discover(["v=STSv1; id=1", "bogus"]),
            StsDiscovery::Found(StsRecord { id: "1".into() })
        ); // one.example
        assert_eq!(discover(["v=STSv1; bogus"]), StsDiscovery::Invalid); // bad.example
        assert_eq!(
            discover(["v=STSv1; id=1", "v=STSv1; id=2"]),
            StsDiscovery::Invalid
        ); // multiple.example
    }

    #[test]
    fn policies() {
        // mtasts/parse_test.go, TestParsePolicy
        let policy = parse_policy(
            b"version: STSv1\nmode: testing\nmx: mx1.example.com\nmx: mx2.example.com\nmx: mx.backup-example.com\nmax_age: 1296000\n",
        )
        .expect("politique");
        assert_eq!(policy.mode, StsMode::Testing);
        assert_eq!(policy.max_age, 1_296_000);
        assert_eq!(
            policy.mx,
            [
                "mx1.example.com",
                "mx2.example.com",
                "mx.backup-example.com"
            ]
            .iter()
            .map(|mx| MxPattern::parse(mx).unwrap())
            .collect::<Vec<_>>()
        );

        let policy =
            parse_policy(b"version: STSv1\nmode: enforce\t\nmx: *.example.com \nmax_age: 0 \n")
                .expect("politique");
        assert_eq!(policy.mode, StsMode::Enforce);
        assert_eq!(policy.max_age, 0);
        assert_eq!(policy.mx, vec![MxPattern::parse("*.example.com").unwrap()]);

        let policy = parse_policy(
            b"version:STSv1\r\nmode:\tenforce\r\nmx:  \t\t *.example.com\nmax_age: 1\nmore:ext e  ns ion",
        )
        .expect("politique avec extension");
        assert_eq!(policy.mode, StsMode::Enforce);
        assert_eq!(policy.max_age, 1);
        assert_eq!(policy.mx, vec![MxPattern::parse("*.example.com").unwrap()]);

        let bad = |body: &str, error: PolicyError| {
            assert_eq!(parse_policy(body.as_bytes()), Err(error), "{body:?}");
        };
        bad("", PolicyError::Version); // version absente
        bad("version:STSv0\nmode:none\nmax_age:0", PolicyError::Version);
        bad("version:STSv10\nmode:none\nmax_age:0", PolicyError::Version);
        bad("version:STSv2\nmode:none\nmax_age:0", PolicyError::Version);
        bad(
            "version:STSv1\nmax_age:0\nmx:example.com",
            PolicyError::Mode,
        ); // mode absent
        bad("version:STSv1\nmode:none", PolicyError::MaxAge); // max_age absent
        bad("version:STSv1\nmax_age:0\nmode:enforce", PolicyError::Mx); // mx absent
        bad("version:STSv1\nmax_age:0\nmode:testing", PolicyError::Mx); // mx absent
        bad("max_age:0\nmode:none", PolicyError::Version); // version absente
        bad(
            "version:STSv1\nmode:none\nmax_age:01234567890",
            PolicyError::MaxAge,
        ); // trop long
        bad("version:STSv1\nmode:bad\nmax_age:1", PolicyError::Mode);
        bad("version:STSv1\nmode:none\nmax_age:a", PolicyError::MaxAge);
        bad(
            "version:STSv1\nmode:enforce\nmax_age:0\nmx:",
            PolicyError::Mx,
        ); // valeur absente
        bad(
            "version:STSv1\nmode:enforce\nmax_age:0\nmx:*.*.example",
            PolicyError::Mx,
        );
        bad(
            "version:STSv1\nmode:enforce\nmax_age:0\nmx:**.example",
            PolicyError::Mx,
        );
        bad(
            "version:STSv1\nmode:enforce\nmax_age:0\nmx:**.example-",
            PolicyError::Mx,
        );
        bad(
            "version:STSv1\nmode:enforce\nmax_age:0\nmx:test.example-",
            PolicyError::Mx,
        );
        bad(
            "version:STSv1\nmode:none\nmax_age:0\nmx: møx.example",
            PolicyError::Mx,
        ); // U-label

        // Écart voulu à Mox : une extension mal formée (`ext:` vide, nom trop long ou invalide)
        // est ignorée comme tout champ inconnu (RFC 8461 §3.2) au lieu de rendre la politique
        // invalide, ce qui la priverait de son effet.
        for body in [
            "version:STSv1\nmode:none\nmax_age:0\next:",
            "version:STSv1\nmode:none\nmax_age:0\na12345678901234567890123456789012:123",
            "version:STSv1\nmode:none\nmax_age:0\n_bad:test",
        ] {
            assert_eq!(
                parse_policy(body.as_bytes()).map(|policy| policy.mode),
                Ok(StsMode::None),
                "{body:?}"
            );
        }
    }

    #[test]
    fn matches() {
        // mtasts/mtasts_test.go, TestMatches
        let policy = parse_policy(
            b"version: STSv1\nmode: enforce\nmax_age: 1\nmx: a.example\nmx: *.b.example\n",
        )
        .expect("politique");
        assert!(policy.allows("a.example"));
        assert!(policy.allows("sub.b.example"));
        assert!(!policy.allows("b.example"));
        assert!(!policy.allows("sub.sub.b.example"));
        assert!(!policy.allows("other"));
    }
}

mod tlsrpt_record {
    use lyxal_mail_proto::tls_policy::discover_tlsrpt;

    fn good(txt: &str, uris: &[&str]) {
        assert_eq!(
            discover_tlsrpt([txt]),
            Some(uris.iter().map(|uri| (*uri).to_string()).collect()),
            "{txt:?}"
        );
    }

    fn bad(txt: &str) {
        assert_eq!(discover_tlsrpt([txt]), None, "{txt:?}");
    }

    #[test]
    fn record() {
        // tlsrpt/parse_test.go, TestRecord
        good(
            "v=TLSRPTv1; rua=mailto:tlsrpt@mox.example;",
            &["mailto:tlsrpt@mox.example"],
        );
        good(
            "v=TLSRPTv1; rua=mailto:tlsrpt@mox.example , \t\t https://mox.example/tlsrpt  ",
            &["mailto:tlsrpt@mox.example", "https://mox.example/tlsrpt"],
        );
        good(
            "v=TLSRPTv1; rua=mailto:tlsrpt@mox.example; ext=yes",
            &["mailto:tlsrpt@mox.example"],
        );
        // Champ `rua` répété : toutes les adresses gardées
        good(
            "v=TLSRPTv1 ; rua=mailto:x@x.example; rua=mailto:y@x.example",
            &["mailto:x@x.example", "mailto:y@x.example"],
        );

        bad("v=TLSRPTv0");
        bad("v=TLSRPTv10");
        bad("v=TLSRPTv2");
        bad("v=TLSRPTv1"); // rua absent
        bad("v=TLSRPTv1;"); // rua absent
        bad("v=TLSRPTv1; ext=1"); // rua absent
        bad("v=TLSRPTv1; rua="); // rua vide
        bad("v=TLSRPTv1; rua=noscheme");
        bad("v=TLSRPTv1; rua=,, ,"); // adresses vides
        bad("v=TLSRPTv1; rua=mailto:x@x.example; more="); // valeur d'extension vide
        bad("v=TLSRPTv1; rua=mailto:x@x.example; a12345678901234567890123456789012=1");
        bad("v=TLSRPTv1; rua=mailto:x@x.example; 1%=a"); // nom d'extension invalide
        bad("v=TLSRPTv1; rua=mailto:x@x.example; test=="); // valeur d'extension invalide
        bad("v=TLSRPTv1; rua=mailto:x@x.example;;"); // point-virgule en trop
        bad("v=TLSRPTv1; rua=mailto:x@x.example other"); // caractères en trop
        bad("v=TLSRPTv1; rua=http://bad/%"); // adresse invalide
    }

    #[test]
    fn record_lookup() {
        // tlsrpt/lookup_test.go, TestLookup (TXT d'un nom ; pannes DNS dans `lyxal_mail`)
        let basic = "v=TLSRPTv1; rua=mailto:tlsrpt@basic.example";
        assert_eq!(
            discover_tlsrpt([basic]),
            Some(vec!["mailto:tlsrpt@basic.example".to_string()])
        );
        assert_eq!(
            discover_tlsrpt([basic, "other"]),
            Some(vec!["mailto:tlsrpt@basic.example".to_string()])
        );
        assert_eq!(discover_tlsrpt([basic, basic]), None); // multiple.example
        assert_eq!(discover_tlsrpt(Vec::<&str>::new()), None); // absent.example
        assert_eq!(discover_tlsrpt(["other"]), None); // other.example
        assert_eq!(discover_tlsrpt(["v=TLSRPTv1; bad"]), None); // malformed.example
    }
}

/// Document de la RFC 8460 (annexe B), tel que repris par `tlsrpt/report_test.go`.
const REPORT_JSON: &str = r#"{
     "organization-name": "Company-X",
     "date-range": {
       "start-datetime": "2016-04-01T00:00:00Z",
       "end-datetime": "2016-04-01T23:59:59Z"
     },
     "contact-info": "sts-reporting@company-x.example",
     "report-id": "5065427c-23d3-47ca-b6e0-946ea0e8c4be",
     "policies": [{
       "policy": {
         "policy-type": "sts",
         "policy-string": ["version: STSv1","mode: testing",
               "mx: *.mail.company-y.example","max_age: 86400"],
         "policy-domain": "company-y.example",
         "mx-host": ["*.mail.company-y.example"]
       },
       "summary": {
         "total-successful-session-count": 5326,
         "total-failure-session-count": 303
       },
       "failure-details": [{
         "result-type": "certificate-expired",
         "sending-mta-ip": "2001:db8:abcd:0012::1",
         "receiving-mx-hostname": "mx1.mail.company-y.example",
         "failed-session-count": 100
       }, {
         "result-type": "starttls-not-supported",
         "sending-mta-ip": "2001:db8:abcd:0013::1",
         "receiving-mx-hostname": "mx2.mail.company-y.example",
         "receiving-ip": "203.0.113.56",
         "failed-session-count": 200,
         "additional-information": "https://reports.company-x.example/report_info ? id = 5065427 c - 23 d3# StarttlsNotSupported "
       }, {
         "result-type": "validation-failure",
         "sending-mta-ip": "198.51.100.62",
         "receiving-ip": "203.0.113.58",
         "receiving-mx-hostname": "mx-backup.mail.company-y.example",
         "failed-session-count": 3,
         "failure-reason-code": "X509_V_ERR_PROXY_PATH_LENGTH_EXCEEDED"
       }]
     }]
   }"#;

/// Message de la RFC 8460 (annexe A), tel que repris par `tlsrpt/report_test.go`.
fn tlsrpt_message() -> String {
    crlf(&format!(
        "From: tlsrpt@mail.sender.example.com
Date: Fri, May 09 2017 16:54:30 -0800
To: mts-sts-tlsrpt@example.net
Subject: Report Domain: example.net
Submitter: mail.sender.example.com
Report-ID: <735ff.e317+bf22029@example.net>
TLS-Report-Domain: example.net
TLS-Report-Submitter: mail.sender.example.com
MIME-Version: 1.0
Content-Type: multipart/report; report-type=\"tlsrpt\";
\tboundary=\"----=_NextPart_000_024E_01CC9B0A.AFE54C00\"
Content-Language: en-us

This is a multipart message in MIME format.

------=_NextPart_000_024E_01CC9B0A.AFE54C00
Content-Type: text/plain; charset=\"us-ascii\"
Content-Transfer-Encoding: 7bit

This is an aggregate TLS report from mail.sender.example.com

------=_NextPart_000_024E_01CC9B0A.AFE54C00
Content-Type: application/tlsrpt+json
Content-Transfer-Encoding: 8bit
Content-Disposition: attachment;
\tfilename=\"mail.sender.example!example.com!1013662812!1013749130.json.gz\"

{REPORT_JSON}

------=_NextPart_000_024E_01CC9B0A.AFE54C00--
"
    ))
}

/// Même rapport sans `multipart` (`tlsrptMessage2` de Mox).
fn tlsrpt_message_single() -> String {
    crlf(&format!(
        "From: tlsrpt@mail.sender.example.com
To: mts-sts-tlsrpt@example.net
Subject: Report Domain: example.net
Report-ID: <735ff.e317+bf22029@example.net>
TLS-Report-Domain: example.net
TLS-Report-Submitter: mail.sender.example.com
MIME-Version: 1.0
Content-Type: application/tlsrpt+json
Content-Transfer-Encoding: 8bit
Content-Disposition: attachment;
\tfilename=\"mail.sender.example!example.com!1013662812!1013749130.json.gz\"

{REPORT_JSON}
"
    ))
}

fn tls_report(report: Result<Report, ReportError>) -> tlsrpt::TlsReport {
    match report {
        Ok(Report::Tls(report)) => *report,
        other => panic!("rapport TLS attendu : {other:?}"),
    }
}

#[test]
fn tls_report_of_the_rfc() {
    // tlsrpt/report_test.go, TestReport : document seul
    let report = tls_report(read_document(
        REPORT_JSON.as_bytes(),
        ReportKind::Tls,
        &ReportLimits::default(),
    ));
    assert_eq!(report.organization_name.as_deref(), Some("Company-X"));
    assert_eq!(report.report_id, "5065427c-23d3-47ca-b6e0-946ea0e8c4be");
    assert_eq!(report.date_range.start, 1_459_468_800);
    assert_eq!(report.date_range.end, 1_459_555_199);
    let policy = &report.policies[0];
    assert_eq!(policy.policy.policy_type, tlsrpt::PolicyType::Sts);
    assert_eq!(policy.policy.policy_domain, "company-y.example");
    assert_eq!(policy.policy.policy_string.len(), 4);
    assert_eq!(policy.summary.successful_sessions, 5326);
    assert_eq!(policy.summary.failed_sessions, 303);
    let details = &policy.failure_details;
    assert_eq!(details.len(), 3);
    assert_eq!(
        details[0].result_type,
        tlsrpt::FailureType::CertificateExpired
    );
    assert_eq!(
        details[0].sending_mta_ip,
        Some("2001:db8:abcd:12::1".parse().unwrap())
    );
    assert_eq!(
        details[1].result_type,
        tlsrpt::FailureType::StartTlsNotSupported
    );
    assert_eq!(
        details[1].receiving_ip,
        Some("203.0.113.56".parse().unwrap())
    );
    assert_eq!(details[1].failed_session_count, 200);
    assert_eq!(
        details[2].result_type,
        tlsrpt::FailureType::ValidationFailure
    );
    assert_eq!(
        details[2].receiving_mx_hostname.as_deref(),
        Some("mx-backup.mail.company-y.example")
    );
}

#[test]
fn tls_report_messages() {
    // tlsrpt/report_test.go, TestReport : messages
    let limits = ReportLimits::default();
    for raw in [tlsrpt_message(), tlsrpt_message_single()] {
        let report = tls_report(read_message(raw.as_bytes(), ReportKind::Tls, &limits));
        assert_eq!(report.policies[0].failure_details.len(), 3);
    }
    // Partie `application/json` : jamais lue comme rapport TLS. Mox la refuse faute de partie
    // `application/tlsrpt+json` ; ici le nom `….json.gz` la désigne comme gzip, illisible.
    let wrong_type = tlsrpt_message().replace("application/tlsrpt+json", "application/json");
    assert!(read_message(wrong_type.as_bytes(), ReportKind::Tls, &limits).is_err());
    // Écart voulu à Mox : le type de l'enveloppe (`multipart/report` ou autre) n'est pas
    // exigé ; seule la partie du rapport compte, comme Stalwart `smtp-report`.
    let related = tlsrpt_message().replace("multipart/report", "multipart/related");
    tls_report(read_message(related.as_bytes(), ReportKind::Tls, &limits));
}

#[test]
fn tls_report_real() {
    // tlsrpt/report_test.go, TestReport : rapports réels de `testdata/tlsreports`
    let files = corpus("tls");
    assert_eq!(files.len(), 2);
    for (name, raw) in files {
        let report = tls_report(read_message(
            &raw,
            ReportKind::Tls,
            &ReportLimits::default(),
        ));
        assert_eq!(report.policies.len(), 1, "{name}");
        assert_eq!(
            report.policies[0].policy.policy_domain, "test.xmox.nl",
            "{name}"
        );
        assert_eq!(report.policies[0].summary.failed_sessions, 0, "{name}");
    }
}

mod dmarc_reports {
    use super::*;

    /// Document de `dmarcrpt/parse_test.go` (`reportExample`).
    const REPORT_EXAMPLE: &str = r#"<?xml version="1.0" encoding="UTF-8" ?>
<feedback>
  <report_metadata>
    <org_name>google.com</org_name>
    <email>noreply-dmarc-support@google.com</email>
    <extra_contact_info>https://support.google.com/a/answer/2466580</extra_contact_info>
    <report_id>10051505501689795560</report_id>
    <date_range>
      <begin>1596412800</begin>
      <end>1596499199</end>
    </date_range>
  </report_metadata>
  <policy_published>
    <domain>example.org</domain>
    <adkim>r</adkim>
    <aspf>r</aspf>
    <p>reject</p>
    <sp>reject</sp>
    <pct>100</pct>
  </policy_published>
  <record>
    <row>
      <source_ip>127.0.0.1</source_ip>
      <count>1</count>
      <policy_evaluated>
        <disposition>none</disposition>
        <dkim>pass</dkim>
        <spf>pass</spf>
      </policy_evaluated>
    </row>
    <identifiers>
      <header_from>example.org</header_from>
    </identifiers>
    <auth_results>
      <dkim>
        <domain>example.org</domain>
        <result>pass</result>
        <selector>example</selector>
      </dkim>
      <spf>
        <domain>example.org</domain>
        <result>pass</result>
      </spf>
    </auth_results>
  </record>
</feedback>
"#;

    fn dmarc_report(report: Result<Report, ReportError>) -> dmarc::AggregateReport {
        match report {
            Ok(Report::Dmarc(report)) => *report,
            other => panic!("rapport DMARC attendu : {other:?}"),
        }
    }

    #[test]
    fn parse_report() {
        // dmarcrpt/parse_test.go, TestParseReport
        let report = dmarc_report(read_document(
            REPORT_EXAMPLE.as_bytes(),
            ReportKind::Dmarc,
            &ReportLimits::default(),
        ));
        let metadata = &report.report_metadata;
        assert_eq!(metadata.org_name, "google.com");
        assert_eq!(metadata.email, "noreply-dmarc-support@google.com");
        assert_eq!(
            metadata.extra_contact_info.as_deref(),
            Some("https://support.google.com/a/answer/2466580")
        );
        assert_eq!(metadata.report_id, "10051505501689795560");
        assert_eq!(metadata.date_range.begin, 1_596_412_800);
        assert_eq!(metadata.date_range.end, 1_596_499_199);
        let published = &report.policy_published;
        assert_eq!(published.domain, "example.org");
        assert_eq!(published.adkim, Some(dmarc::Alignment::Relaxed));
        assert_eq!(published.aspf, Some(dmarc::Alignment::Relaxed));
        assert_eq!(published.p, dmarc::Policy::Reject);
        assert_eq!(published.sp, dmarc::Policy::Reject);
        assert_eq!(published.pct, Some(100));
        assert_eq!(report.records.len(), 1);
        let record = &report.records[0];
        assert_eq!(record.row.source_ip, Some("127.0.0.1".parse().unwrap()));
        assert_eq!(record.row.count, 1);
        assert_eq!(
            record.row.policy_evaluated.disposition,
            dmarc::Disposition::None
        );
        assert_eq!(record.row.policy_evaluated.dkim, dmarc::DmarcStatus::Pass);
        assert_eq!(record.row.policy_evaluated.spf, dmarc::DmarcStatus::Pass);
        assert_eq!(record.identifiers.header_from, "example.org");
        assert_eq!(record.auth_results.dkim.len(), 1);
        assert_eq!(record.auth_results.dkim[0].domain, "example.org");
        assert_eq!(record.auth_results.dkim[0].selector, "example");
        assert_eq!(record.auth_results.dkim[0].result, dmarc::DkimStatus::Pass);
        assert_eq!(record.auth_results.spf.len(), 1);
        assert_eq!(record.auth_results.spf[0].domain, "example.org");
        assert_eq!(record.auth_results.spf[0].result, dmarc::SpfStatus::Pass);
    }

    #[test]
    fn parse_message_report() {
        // dmarcrpt/parse_test.go, TestParseMessageReport : rapports réels de
        // `testdata/dmarc-reports` (Google, Mail.ru, Outlook, XS4ALL, Yahoo)
        let files = corpus("dmarc");
        assert_eq!(files.len(), 5);
        for (name, raw) in files {
            let report = dmarc_report(read_message(
                &raw,
                ReportKind::Dmarc,
                &ReportLimits::default(),
            ));
            assert_eq!(report.policy_published.domain, "ueber.net", "{name}");
            assert!(!report.records.is_empty(), "{name}");
        }

        // Aucun rapport dans un message simple
        assert_eq!(
            read_message(
                b"From: <mjl@mox.example>\r\n\r\nNo report.\r\n",
                ReportKind::Dmarc,
                &ReportLimits::default()
            ),
            Err(ReportError::NotFound)
        );

        // Aucun rapport dans un message en plusieurs parties
        let multipart = crlf(
            r#"From: <mjl@mox.example>
To: <mjl@mox.example>
Subject: Report Domain: mox.example Submitter: mail.mox.example
MIME-Version: 1.0
Content-Type: multipart/alternative; boundary="===============5735553800636657282=="

--===============5735553800636657282==
Content-Type: text/plain
MIME-Version: 1.0

test

--===============5735553800636657282==
Content-Type: text/html
MIME-Version: 1.0

<html></html>

--===============5735553800636657282==--
"#,
        );
        assert_eq!(
            read_message(
                multipart.as_bytes(),
                ReportKind::Dmarc,
                &ReportLimits::default()
            ),
            Err(ReportError::NotFound)
        );
    }
}
