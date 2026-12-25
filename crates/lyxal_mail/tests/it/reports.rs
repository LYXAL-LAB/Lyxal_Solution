// SPDX-License-Identifier: AGPL-3.0-only

//! Rapports DMARC et TLS reçus (sous-lot 7a), par le chemin de réception commun : adresse de
//! rapport résolue, rapport lu puis inscrit et clos, nouvel envoi reconnu, rapport étranger au
//! domaine ou illisible écarté sans erreur, compteurs du nœud, consultation sous
//! `mail.report.read`, événement sans donnée personnelle, purge.

use std::time::{SystemTime, UNIX_EPOCH};

use bytes::Bytes;
use lyxal_mail::delivery::{
    InboundMessage, ReceivedMessage, Reception, ReceptionResult, RejectPolicy,
};
use lyxal_mail::models::{
    ForwardReception, MailDatetime, RecipientKind, RecipientResolveParams, ReportGetParams,
    ReportKind, ReportListParams, ReportPurgeParams, ReportSummaryParams,
};
use lyxal_mail::{DeliveryPipeline, MailStore, ReportOutcome, ReportTarget};
use lyxal_mail_proto::mime::{parse, MimeLimits};
use lyxal_surreal::ToSql;

use crate::support::{bench, code, token, Bench};

/// Début du jour UTC d'avant-hier, en secondes.
pub(crate) fn day_start() -> u64 {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("horloge")
        .as_secs();
    now - now % 86_400 - 2 * 86_400
}

fn dmarc_xml(domain: &str, report_id: &str) -> String {
    let begin = day_start();
    let end = begin + 86_399;
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<feedback>
  <report_metadata>
    <org_name>Exemple</org_name><email>noreply-dmarc@exemple.test</email>
    <report_id>{report_id}</report_id>
    <date_range><begin>{begin}</begin><end>{end}</end></date_range>
  </report_metadata>
  <policy_published><domain>{domain}</domain><adkim>r</adkim><aspf>r</aspf><p>none</p><sp>none</sp><pct>100</pct></policy_published>
  <record>
    <row><source_ip>192.0.2.1</source_ip><count>3</count>
      <policy_evaluated><disposition>none</disposition><dkim>pass</dkim><spf>pass</spf></policy_evaluated></row>
    <identifiers><header_from>{domain}</header_from><envelope_from>{domain}</envelope_from></identifiers>
    <auth_results><dkim><domain>{domain}</domain><selector>s1</selector><result>pass</result></dkim>
      <spf><domain>{domain}</domain><scope>mfrom</scope><result>pass</result></spf></auth_results>
  </record>
  <record>
    <row><source_ip>198.51.100.7</source_ip><count>2</count>
      <policy_evaluated><disposition>none</disposition><dkim>fail</dkim><spf>fail</spf></policy_evaluated></row>
    <identifiers><header_from>{domain}</header_from></identifiers>
    <auth_results><spf><domain>ailleurs.test</domain><result>fail</result></spf></auth_results>
  </record>
</feedback>"#
    )
}

/// Date RFC 3339 (UTC) d'un nombre de secondes (jours civils de H. Hinnant).
fn rfc3339(seconds: u64) -> String {
    let days = (seconds / 86_400) as i64;
    let rest = seconds % 86_400;
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        rest / 3_600,
        rest % 3_600 / 60,
        rest % 60
    )
}

fn tls_json(domain: &str) -> String {
    let begin = day_start();
    format!(
        r#"{{
  "organization-name": "Exemple",
  "date-range": {{ "start-datetime": "{}", "end-datetime": "{}" }},
  "contact-info": "tls@exemple.test",
  "report-id": "tls-1",
  "policies": [{{
    "policy": {{ "policy-type": "sts", "policy-domain": "{domain}", "mx-host": ["mx.{domain}"] }},
    "summary": {{ "total-successful-session-count": 40, "total-failure-session-count": 2 }},
    "failure-details": [{{ "result-type": "certificate-expired", "sending-mta-ip": "203.0.113.5", "receiving-mx-hostname": "mx.{domain}", "failed-session-count": 2 }}]
  }}]
}}"#,
        rfc3339(begin),
        rfc3339(begin + 86_399)
    )
}

/// Message de rapport : une partie `content_type` portant `document`.
fn report_message(to: &str, content_type: &str, name: &str, document: &str) -> Bytes {
    Bytes::from(format!(
        "From: Rapports <noreply@exemple.test>\r\n\
         To: <{to}>\r\n\
         Subject: Report\r\n\
         Date: Tue, 3 Nov 2026 10:00:00 +0100\r\n\
         Message-ID: <{name}@exemple.test>\r\n\
         MIME-Version: 1.0\r\n\
         Content-Type: multipart/mixed; boundary=\"b\"\r\n\
         \r\n\
         --b\r\n\
         Content-Type: text/plain\r\n\
         \r\n\
         Rapport joint.\r\n\
         --b\r\n\
         Content-Type: {content_type}\r\n\
         Content-Disposition: attachment; filename=\"{name}\"\r\n\
         \r\n\
         {}\r\n\
         --b--\r\n",
        document.replace('\n', "\r\n")
    ))
}

/// Reçoit `bytes` sur l'adresse de rapport `target` ; rend l'issue du rapport.
pub(crate) async fn receive(
    reception: &Reception,
    target: &ReportTarget,
    bytes: Bytes,
) -> ReportOutcome {
    let message = ReceivedMessage {
        received: bytes.clone(),
        stored: bytes.clone(),
        sender: "noreply@exemple.test".to_string(),
        recipients: Vec::new(),
        traps: Vec::new(),
        authentication: ["pass".into(), "pass".into(), "pass".into(), "pass".into()],
        quarantine: false,
        tls: true,
        received_at: MailDatetime::now(),
        origin: Some(ForwardReception {
            envelope_from: Some("noreply@exemple.test".to_string()),
            spf: "pass".into(),
            envelope_dkim: false,
        }),
        smtputf8: false,
        require_tls: false,
        analysis: None,
    };
    let parsed = parse(&bytes, &MimeLimits::default()).expect("message lisible");
    let result = reception
        .receive(InboundMessage {
            message: &message,
            parsed: &parsed,
            returns: &[],
            forwards: &[],
            reports: std::slice::from_ref(target),
            reject: RejectPolicy::Smtp,
        })
        .await;
    match result {
        ReceptionResult::Accepted {
            reports, outcomes, ..
        } => {
            assert!(outcomes.is_empty(), "aucun dépôt en boîte");
            assert_eq!(reports.len(), 1);
            reports[0]
        }
        other => panic!("réception acceptée attendue : {other:?}"),
    }
}

pub(crate) async fn target(bench: &Bench, address: &str) -> ReportTarget {
    let resolved = bench
        .system
        .recipient_resolve(RecipientResolveParams {
            address: address.to_string(),
        })
        .await
        .expect("résolution");
    assert_eq!(resolved.kind, RecipientKind::Report);
    assert!(resolved.accounts.is_empty());
    ReportTarget::from_resolved(&resolved).expect("adresse de rapport")
}

/// Session d'un administrateur d'alpha qui lit les rapports.
async fn reader(bench: &Bench) -> MailStore {
    bench
        .run(
            "CREATE auth_identity:lectrice CONTENT { schema: auth_identity_schema:default_v1, traits: { email: 'lectrice@lyxal.test' } };
             RELATE auth_identity:lectrice->auth_member_of->auth_organization:alpha;
             CREATE auth_session:lectrice CONTENT { identity: auth_identity:lectrice, organization: auth_organization:alpha, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d };",
        )
        .await;
    let user = bench.client.clone();
    user.authenticate(token("auth_session:lectrice", &["mail.report.read"]))
        .await
        .expect("jeton de test accepté");
    MailStore::new(user)
}

#[tokio::test]
async fn a_dmarc_report_is_recorded_once_and_read_back() {
    let bench = bench().await;
    let domain = bench.domain("alpha").await;
    let pipeline = DeliveryPipeline::new(bench.ingest.clone());
    let reception = Reception::new(bench.system.clone(), pipeline.clone());
    let target = target(&bench, "DMARC-Reports@alpha.test").await;
    assert_eq!(target.kind, ReportKind::Dmarc);
    assert_eq!(target.domain_id.to_sql(), domain);

    let message = report_message(
        "dmarc-reports@alpha.test",
        "application/xml",
        "exemple!alpha.test!1.xml",
        &dmarc_xml("alpha.test", "r-1"),
    );
    assert_eq!(
        receive(&reception, &target, message.clone()).await,
        ReportOutcome::Recorded
    );
    // Nouvel envoi de l'émetteur : reconnu, rien n'est réécrit
    assert_eq!(
        receive(&reception, &target, message).await,
        ReportOutcome::Duplicate
    );
    // Rapport d'un autre domaine, puis message sans rapport : écartés, acceptés
    let foreign = report_message(
        "dmarc-reports@alpha.test",
        "application/xml",
        "f.xml",
        &dmarc_xml("beta.test", "r-2"),
    );
    assert_eq!(
        receive(&reception, &target, foreign).await,
        ReportOutcome::Discarded("foreign_domain")
    );
    let empty = report_message("dmarc-reports@alpha.test", "text/plain", "x.txt", "rien");
    assert_eq!(
        receive(&reception, &target, empty).await,
        ReportOutcome::Discarded("not_found")
    );
    let counters = pipeline.reports().snapshot();
    assert_eq!(counters.get("report_recorded_dmarc"), Some(&1));
    assert_eq!(counters.get("report_duplicate"), Some(&1));
    assert_eq!(counters.get("report_discarded_foreign_domain"), Some(&1));
    assert_eq!(counters.get("report_discarded_not_found"), Some(&1));
    assert_eq!(counters.get("report_rows"), Some(&2));

    // Événement : identifiants et compteurs, ni adresse IP ni émetteur ni domaine
    let payload = bench
        .value::<String>(
            "RETURN <string> (SELECT VALUE payload FROM ONLY event_outbox WHERE event_type = 'mail.report.received' LIMIT 1);",
        )
        .await;
    for word in ["192.0.2", "198.51", "Exemple", "alpha.test", "@"] {
        assert!(!payload.contains(word), "{word} dans la charge utile");
    }

    // Consultation par une lectrice de l'organisation
    let reader = reader(&bench).await;
    let begin = MailDatetime::from_timestamp(day_start() as i64, 0).expect("date");
    let end = MailDatetime::from_timestamp(day_start() as i64 + 86_400, 0).expect("date");
    let list = reader
        .report_list(ReportListParams {
            domain: domain.clone(),
            kind: None,
            from: begin,
            to: end,
            after: None,
            limit: None,
        })
        .await
        .expect("liste");
    assert_eq!(list.items.len(), 1);
    let item = &list.items[0];
    assert_eq!((item.messages, item.failures), (5, 2));
    assert!(item.authenticated);
    assert_eq!(item.reporter.report_id, "r-1");
    let detail = reader
        .report_get(ReportGetParams {
            report: item.report.to_sql(),
            rows_after: None,
            rows_limit: None,
        })
        .await
        .expect("rapport");
    assert_eq!(detail.rows.len(), 2);
    assert_eq!(detail.rows[1].source_ip.as_deref(), Some("198.51.100.7"));
    assert_eq!(detail.rows[1].failures, 2);
    assert_eq!(
        detail.rows[0].auth.as_ref().map(|auth| auth.dkim.len()),
        Some(1)
    );
    assert_eq!(
        detail.policy.and_then(|policy| policy.p).as_deref(),
        Some("none")
    );
    let summary = reader
        .report_summary(ReportSummaryParams {
            domain: domain.clone(),
            from: begin,
            to: end,
        })
        .await
        .expect("résumé");
    assert_eq!(summary.days.len(), 1);
    assert_eq!(
        (summary.days[0].dmarc_pass, summary.days[0].dmarc_fail),
        (3, 2)
    );
    assert_eq!(summary.failing_sources.len(), 1);
    assert_eq!(summary.failing_sources[0].source_ip, "198.51.100.7");
    // Période trop longue
    assert_eq!(
        code(
            reader
                .report_summary(ReportSummaryParams {
                    domain,
                    from: begin,
                    to: MailDatetime::from_timestamp(day_start() as i64 + 100 * 86_400, 0)
                        .expect("date"),
                })
                .await
                .map_err(Into::into)
        ),
        "MAIL_REPORT_RANGE_INVALID"
    );

    // Purge : rien d'échu
    let purged = bench
        .system
        .report_purge(ReportPurgeParams::default())
        .await
        .expect("purge");
    assert_eq!(purged.reports, 0);
}

#[tokio::test]
async fn a_tls_report_is_recorded_with_its_failures() {
    let bench = bench().await;
    let domain = bench.domain("alpha").await;
    let pipeline = DeliveryPipeline::new(bench.ingest.clone());
    let reception = Reception::new(bench.system.clone(), pipeline.clone());
    let target = target(&bench, "tls-reports@alpha.test").await;
    assert_eq!(target.kind, ReportKind::Tls);
    let message = report_message(
        "tls-reports@alpha.test",
        "application/tlsrpt+json",
        "exemple!alpha.test!1.json",
        &tls_json("alpha.test"),
    );
    assert_eq!(
        receive(&reception, &target, message).await,
        ReportOutcome::Recorded
    );
    assert_eq!(
        pipeline.reports().snapshot().get("report_recorded_tls"),
        Some(&1)
    );
    let sums = bench
        .values::<i64>(&format!(
            "RETURN (SELECT VALUE [messages, failures] FROM ONLY mail_report WHERE domain = {domain} LIMIT 1);"
        ))
        .await;
    assert_eq!(sums, vec![42, 2]);
}

#[tokio::test]
async fn the_port_25_accepts_a_report_and_a_mailbox_in_one_transaction() {
    use crate::smtp::{count, people, serve, Client, Options};
    let bench = bench().await;
    let (_, jean, _) = people(&bench).await;
    let server = serve(&bench, Options::new()).await;
    let (mut client, _) = Client::connect(&server).await;
    client.cmd("EHLO client.exemple.test").await;
    let message = String::from_utf8(
        report_message(
            "dmarc-reports@alpha.test",
            "application/xml",
            "r.xml",
            &dmarc_xml("alpha.test", "smtp-1"),
        )
        .to_vec(),
    )
    .expect("texte");
    let reply = client
        .transaction(
            "noreply@exemple.test",
            &["dmarc-reports@alpha.test", "jean@alpha.test"],
            &message,
        )
        .await;
    assert!(reply.starts_with("250 "), "{reply}");
    assert_eq!(
        count(
            &bench,
            "(SELECT VALUE id FROM mail_report WHERE state = 'closed')"
        )
        .await,
        1
    );
    assert_eq!(
        count(
            &bench,
            &format!(
                "(SELECT VALUE id FROM mail_message WHERE account = {})",
                jean.account
            )
        )
        .await,
        1
    );
    // Partie locale qui n'est pas celle d'une adresse de rapport : inconnue
    client.cmd("RSET").await;
    client.cmd("MAIL FROM:<noreply@exemple.test>").await;
    let refused = client.cmd("RCPT TO:<dmarc-rapports@alpha.test>").await;
    assert!(refused.starts_with("550 5.1.1"), "{refused}");
}
