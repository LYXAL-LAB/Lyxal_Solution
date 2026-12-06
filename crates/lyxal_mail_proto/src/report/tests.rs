// SPDX-License-Identifier: AGPL-3.0-only

//! Essais de la lecture des rapports reçus (sous-lot 7a), écrits pour Lyxal OS.

use super::dmarc::{Alignment, Disposition, DkimStatus, DmarcStatus, Policy, SpfScope, SpfStatus};
use super::gzip::tests::gzip;
use super::tlsrpt::{FailureType, PolicyType};
use super::*;
use base64::Engine;
use miniz_oxide::deflate::compress_to_vec;

pub(super) const DMARC_XML: &str = r#"<?xml version="1.0" encoding="UTF-8" ?>
<feedback xmlns="urn:ietf:params:xml:ns:dmarc-2.0">
  <version>1.0</version>
  <report_metadata>
    <org_name>Exemple &amp; Fils</org_name>
    <email>noreply-dmarc@example.net</email>
    <report_id><![CDATA[17000000.1]]></report_id>
    <date_range><begin>1700000000</begin><end>1700086400</end></date_range>
    <unknown><deep><deeper>x</deeper></deep></unknown>
  </report_metadata>
  <policy_published>
    <domain>lyxal.test</domain>
    <adkim>r</adkim>
    <aspf>s</aspf>
    <p>quarantine</p>
    <sp>none</sp>
    <pct>100</pct>
  </policy_published>
  <record>
    <row>
      <source_ip>192.0.2.1</source_ip>
      <count>3</count>
      <policy_evaluated>
        <disposition>none</disposition>
        <dkim>pass</dkim>
        <spf>fail</spf>
        <reason><type>forwarded</type><comment>liste</comment></reason>
      </policy_evaluated>
    </row>
    <identifiers><header_from>lyxal.test</header_from><envelope_from>lyxal.test</envelope_from></identifiers>
    <auth_results>
      <dkim><domain>lyxal.test</domain><selector>s1</selector><result>pass</result></dkim>
      <spf><domain>lyxal.test</domain><scope>mfrom</scope><result>softfail</result></spf>
    </auth_results>
  </record>
  <record>
    <row><source_ip>2001:db8::1</source_ip><count>1</count>
      <policy_evaluated><disposition>reject</disposition><dkim>fail</dkim><spf>fail</spf></policy_evaluated>
    </row>
    <identifiers><header_from>lyxal.test</header_from></identifiers>
    <auth_results><spf><domain>spam.example</domain><result>fail</result></spf></auth_results>
  </record>
</feedback>"#;

pub(super) const TLS_JSON: &str = r#"{
  "organization-name": "Exemple Inc.",
  "date-range": { "start-datetime": "2023-11-14T00:00:00Z", "end-datetime": "2023-11-14T23:59:59Z" },
  "contact-info": "smtp-tls-reporting@example.net",
  "report-id": "2023-11-14T00:00:00Z_lyxal.test",
  "policies": [
    {
      "policy": { "policy-type": "sts", "policy-string": ["version: STSv1", "mode: testing"],
                  "policy-domain": "lyxal.test", "mx-host": ["mx.lyxal.test"] },
      "summary": { "total-successful-session-count": 10, "total-failure-session-count": 2 },
      "failure-details": [
        { "result-type": "certificate-expired", "sending-mta-ip": "198.51.100.7",
          "receiving-mx-hostname": "mx.lyxal.test", "receiving-ip": "", "failed-session-count": 2 }
      ]
    },
    {
      "policy": { "policy-type": "something-new", "policy-domain": "lyxal.test" },
      "summary": { "total-successful-session-count": 0, "total-failure-session-count": 0 },
      "failure-details": [ { "result-type": "unheard-of" } ]
    }
  ]
}"#;

fn message(content_type: &str, name: &str, body: &[u8]) -> Vec<u8> {
    let encoded = base64::engine::general_purpose::STANDARD.encode(body);
    format!(
        "From: rapports@example.net\r\nTo: dmarc-reports@lyxal.test\r\nSubject: Report\r\n\
         MIME-Version: 1.0\r\nContent-Type: multipart/mixed; boundary=\"b\"\r\n\r\n\
         --b\r\nContent-Type: text/plain\r\n\r\nRapport joint.\r\n\
         --b\r\nContent-Type: {content_type}\r\nContent-Transfer-Encoding: base64\r\n\
         Content-Disposition: attachment; filename=\"{name}\"\r\n\r\n{encoded}\r\n--b--\r\n"
    )
    .into_bytes()
}

/// Archive ZIP d'une entrée comprimée (DEFLATE), pour les essais.
fn zip(name: &str, data: &[u8]) -> Vec<u8> {
    let packed = compress_to_vec(data, 6);
    let crc = super::gzip::crc32(data);
    let mut out = Vec::new();
    let local = |out: &mut Vec<u8>| {
        out.extend_from_slice(b"PK\x03\x04");
        out.extend_from_slice(&[20, 0, 0, 0, 8, 0, 0, 0, 0, 0]);
        out.extend_from_slice(&crc.to_le_bytes());
        out.extend_from_slice(&(packed.len() as u32).to_le_bytes());
        out.extend_from_slice(&(data.len() as u32).to_le_bytes());
        out.extend_from_slice(&(name.len() as u16).to_le_bytes());
        out.extend_from_slice(&[0, 0]);
        out.extend_from_slice(name.as_bytes());
        out.extend_from_slice(&packed);
    };
    local(&mut out);
    let central_start = out.len();
    out.extend_from_slice(b"PK\x01\x02");
    out.extend_from_slice(&[20, 0, 20, 0, 0, 0, 8, 0, 0, 0, 0, 0]);
    out.extend_from_slice(&crc.to_le_bytes());
    out.extend_from_slice(&(packed.len() as u32).to_le_bytes());
    out.extend_from_slice(&(data.len() as u32).to_le_bytes());
    out.extend_from_slice(&(name.len() as u16).to_le_bytes());
    out.extend_from_slice(&[0; 12]);
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(name.as_bytes());
    let central_len = out.len() - central_start;
    out.extend_from_slice(b"PK\x05\x06");
    out.extend_from_slice(&[0, 0, 0, 0, 1, 0, 1, 0]);
    out.extend_from_slice(&(central_len as u32).to_le_bytes());
    out.extend_from_slice(&(central_start as u32).to_le_bytes());
    out.extend_from_slice(&[0, 0]);
    out
}

fn dmarc(report: Report) -> dmarc::AggregateReport {
    match report {
        Report::Dmarc(report) => *report,
        Report::Tls(_) => panic!("rapport TLS inattendu"),
    }
}

fn tls(report: Report) -> tlsrpt::TlsReport {
    match report {
        Report::Tls(report) => *report,
        Report::Dmarc(_) => panic!("rapport DMARC inattendu"),
    }
}

#[test]
fn a_dmarc_document_is_read_with_its_fallback_values() {
    let limits = ReportLimits::default();
    let report = dmarc(read_document(DMARC_XML.as_bytes(), ReportKind::Dmarc, &limits).unwrap());
    let metadata = &report.report_metadata;
    assert_eq!(metadata.org_name, "Exemple & Fils");
    assert_eq!(metadata.report_id, "17000000.1");
    assert_eq!(metadata.date_range.begin, 1_700_000_000);
    assert_eq!(metadata.date_range.end, 1_700_086_400);
    let policy = &report.policy_published;
    assert_eq!(policy.domain, "lyxal.test");
    assert_eq!(policy.adkim, Some(Alignment::Relaxed));
    assert_eq!(policy.aspf, Some(Alignment::Strict));
    assert_eq!(policy.p, Policy::Quarantine);
    assert_eq!(policy.sp, Policy::None);
    assert_eq!(policy.pct, Some(100));
    assert_eq!(report.records.len(), 2);
    let first = &report.records[0];
    assert_eq!(first.row.source_ip, Some("192.0.2.1".parse().unwrap()));
    assert_eq!(first.row.count, 3);
    assert_eq!(first.row.policy_evaluated.disposition, Disposition::None);
    assert_eq!(first.row.policy_evaluated.dkim, DmarcStatus::Pass);
    assert_eq!(first.row.policy_evaluated.spf, DmarcStatus::Fail);
    assert_eq!(first.auth_results.dkim[0].result, DkimStatus::Pass);
    assert_eq!(first.auth_results.spf[0].scope, SpfScope::MailFrom);
    assert_eq!(first.auth_results.spf[0].result, SpfStatus::SoftFail);
    let second = &report.records[1];
    assert_eq!(second.row.source_ip, Some("2001:db8::1".parse().unwrap()));
    assert_eq!(second.row.policy_evaluated.disposition, Disposition::Reject);
    assert_eq!(second.auth_results.spf[0].scope, SpfScope::Unspecified);
}

#[test]
fn a_dmarc_report_is_read_from_gzip_zip_and_plain_parts() {
    let limits = ReportLimits::default();
    for raw in [
        message(
            "application/gzip",
            "r.xml.gz",
            &gzip(DMARC_XML.as_bytes(), None),
        ),
        message(
            "application/octet-stream",
            "r.zip",
            &zip("r.xml", DMARC_XML.as_bytes()),
        ),
        message("text/xml", "r.xml", DMARC_XML.as_bytes()),
    ] {
        let report = dmarc(read_message(&raw, ReportKind::Dmarc, &limits).unwrap());
        assert_eq!(report.records.len(), 2);
    }
}

#[test]
fn a_tls_report_is_read_with_its_fallback_values() {
    let limits = ReportLimits::default();
    let raw = message(
        "application/tlsrpt+gzip",
        "r.json.gz",
        &gzip(TLS_JSON.as_bytes(), Some("r.json")),
    );
    let report = tls(read_message(&raw, ReportKind::Tls, &limits).unwrap());
    assert_eq!(report.organization_name.as_deref(), Some("Exemple Inc."));
    assert_eq!(report.date_range.start, 1_699_920_000);
    assert_eq!(report.date_range.end, 1_699_920_000 + 86_399);
    assert_eq!(report.policies.len(), 2);
    let first = &report.policies[0];
    assert_eq!(first.policy.policy_type, PolicyType::Sts);
    assert_eq!(first.summary.successful_sessions, 10);
    assert_eq!(first.summary.failed_sessions, 2);
    let detail = &first.failure_details[0];
    assert_eq!(detail.result_type, FailureType::CertificateExpired);
    assert_eq!(detail.sending_mta_ip, Some("198.51.100.7".parse().unwrap()));
    assert_eq!(detail.receiving_ip, None);
    assert_eq!(report.policies[1].policy.policy_type, PolicyType::Other);
    assert_eq!(
        report.policies[1].failure_details[0].result_type,
        FailureType::Other
    );
}

#[test]
fn parts_of_the_other_kind_are_not_candidates() {
    let limits = ReportLimits::default();
    let raw = message("application/tlsrpt+json", "r.json", TLS_JSON.as_bytes());
    assert_eq!(
        read_message(&raw, ReportKind::Dmarc, &limits),
        Err(ReportError::NotFound)
    );
    assert!(read_message(b"\x00\x01", ReportKind::Dmarc, &limits).is_err());
}

#[test]
fn a_decompression_bomb_is_refused_by_size_and_ratio() {
    let mut limits = ReportLimits::default();
    let mut bomb = b"<feedback>".to_vec();
    bomb.resize(8 << 20, b' ');
    let packed = gzip(&bomb, None);
    let raw = message("application/gzip", "r.xml.gz", &packed);
    // Rapport de décompression : 8 Mio depuis quelques Kio dépassent 1:200.
    assert_eq!(
        read_message(&raw, ReportKind::Dmarc, &limits),
        Err(ReportError::TooLarge)
    );
    limits.max_ratio = usize::MAX;
    limits.max_decompressed_bytes = 1 << 20;
    assert_eq!(
        read_message(&raw, ReportKind::Dmarc, &limits),
        Err(ReportError::TooLarge)
    );
    let raw = message("application/zip", "r.zip", &zip("r.xml", &bomb));
    assert_eq!(
        read_message(&raw, ReportKind::Dmarc, &limits),
        Err(ReportError::TooLarge)
    );
}

#[test]
fn a_part_too_large_is_refused_before_decoding() {
    let limits = ReportLimits {
        max_part_bytes: 100,
        ..ReportLimits::default()
    };
    let raw = message("text/xml", "r.xml", DMARC_XML.as_bytes());
    assert_eq!(
        read_message(&raw, ReportKind::Dmarc, &limits),
        Err(ReportError::TooLarge)
    );
}

#[test]
fn records_beyond_the_bound_are_refused() {
    let limits = ReportLimits {
        max_dmarc_records: 100_000,
        ..ReportLimits::default()
    };
    let record = "<record><row><source_ip>192.0.2.1</source_ip><count>1</count></row></record>";
    let mut document = String::from(
        "<feedback><report_metadata><org_name>o</org_name><report_id>r</report_id>\
         </report_metadata><policy_published><domain>lyxal.test</domain></policy_published>",
    );
    for _ in 0..100_001 {
        document.push_str(record);
    }
    document.push_str("</feedback>");
    assert_eq!(
        read_document(document.as_bytes(), ReportKind::Dmarc, &limits),
        Err(ReportError::Limits("records"))
    );
}

#[test]
fn deep_documents_and_long_texts_are_refused() {
    let limits = ReportLimits::default();
    let mut deep = String::from("<feedback><report_metadata><x>");
    for _ in 0..40 {
        deep.push_str("<y>");
    }
    assert_eq!(
        read_document(deep.as_bytes(), ReportKind::Dmarc, &limits),
        Err(ReportError::Limits("depth"))
    );
    let long = format!(
        "<feedback><report_metadata><org_name>{}</org_name></report_metadata></feedback>",
        "a".repeat(2_000)
    );
    assert_eq!(
        read_document(long.as_bytes(), ReportKind::Dmarc, &limits),
        Err(ReportError::Limits("text"))
    );
    let deep_json = format!("{}{}", "[".repeat(40), "]".repeat(40));
    assert_eq!(
        read_document(deep_json.as_bytes(), ReportKind::Tls, &limits),
        Err(ReportError::Limits("depth"))
    );
    let many = TLS_JSON.replace(
        "\"policies\": [",
        &format!(
            "\"policies\": [{}",
            "{\"policy\":{\"policy-type\":\"sts\"},\"summary\":{}},".repeat(1_001)
        ),
    );
    assert_eq!(
        read_document(many.as_bytes(), ReportKind::Tls, &limits),
        Err(ReportError::Limits("policies"))
    );
}

#[test]
fn malformed_documents_are_parse_errors() {
    let limits = ReportLimits::default();
    for (document, kind) in [
        (&b"<feedback><report_metadata>"[..], ReportKind::Dmarc),
        (b"<other/>", ReportKind::Dmarc),
        (b"<feedback></feedback>", ReportKind::Dmarc),
        (b"{\"policies\": []}", ReportKind::Tls),
        (b"not json", ReportKind::Tls),
    ] {
        let error = read_document(document, kind, &limits).unwrap_err();
        assert_eq!(error.reason(), "parse", "{error:?}");
    }
}

#[test]
fn truncated_dmarc_documents_are_parse_errors() {
    let limits = ReportLimits::default();
    let without_root_end = DMARC_XML.replace("</feedback>", "");
    let inside_a_record =
        &DMARC_XML[..DMARC_XML.find("<count>3</count>").unwrap() + "<count>3</count>".len()];
    let inside_a_value = &DMARC_XML[..DMARC_XML.find("<p>quar").unwrap() + "<p>quar".len()];
    for document in [without_root_end.as_str(), inside_a_record, inside_a_value] {
        let error = read_document(document.as_bytes(), ReportKind::Dmarc, &limits).unwrap_err();
        assert_eq!(error.reason(), "parse", "{error:?}");
    }
}

#[test]
fn only_the_bounded_number_of_candidate_parts_is_tried() {
    let limits = ReportLimits {
        max_candidate_parts: 1,
        ..ReportLimits::default()
    };
    let raw = format!(
        "From: a@example.net\r\nMIME-Version: 1.0\r\nContent-Type: multipart/mixed; boundary=\"b\"\r\n\r\n\
         --b\r\nContent-Type: text/xml\r\n\r\n<broken>\r\n\
         --b\r\nContent-Type: text/xml\r\n\r\n{DMARC_XML}\r\n--b--\r\n"
    );
    assert_eq!(
        read_message(raw.as_bytes(), ReportKind::Dmarc, &limits)
            .unwrap_err()
            .reason(),
        "parse"
    );
    let report = read_message(raw.as_bytes(), ReportKind::Dmarc, &ReportLimits::default());
    assert!(report.is_ok());
}

// Écriture des rapports émis (sous-lot 7c) : chaque document écrit est relu par la lecture.

#[test]
fn a_written_dmarc_document_is_read_back_identically() {
    let limits = ReportLimits::default();
    let report = dmarc(read_document(DMARC_XML.as_bytes(), ReportKind::Dmarc, &limits).unwrap());
    let xml = report.to_xml();
    assert!(xml.contains("Exemple &amp; Fils"));
    let again = dmarc(read_document(xml.as_bytes(), ReportKind::Dmarc, &limits).unwrap());
    assert_eq!(again, report);
}

#[test]
fn a_written_tls_document_is_read_back_identically() {
    let limits = ReportLimits::default();
    let report = tls(read_document(TLS_JSON.as_bytes(), ReportKind::Tls, &limits).unwrap());
    assert_eq!(
        report.policies[0].policy.policy_string,
        vec!["version: STSv1".to_string(), "mode: testing".to_string()]
    );
    let json = report.to_json();
    let again = tls(read_document(&json, ReportKind::Tls, &limits).unwrap());
    assert_eq!(again, report);
}

#[test]
fn a_written_message_carries_a_readable_report() {
    let limits = ReportLimits::default();
    let report = dmarc(read_document(DMARC_XML.as_bytes(), ReportKind::Dmarc, &limits).unwrap());
    let attachment = write::gzip(report.to_xml().as_bytes());
    let message = write::ReportMessage {
        kind: ReportKind::Dmarc,
        from: "dmarc-reports@rapporteur.test",
        from_name: "Rapporteur \"essai\"",
        to: "rua@lyxal.test",
        policy_domain: "lyxal.test",
        submitter: "rapporteur.test",
        report_id: "0123456789abcdef",
        begin: 1_700_000_000,
        end: 1_700_086_399,
        date: 1_700_090_000,
        attachment: &attachment,
    };
    assert_eq!(
        message.attachment_name(),
        "rapporteur.test!lyxal.test!1700000000!1700086399!0123456789abcdef.xml.gz"
    );
    let raw = message.write();
    let text = std::str::from_utf8(&raw).unwrap();
    assert!(text.is_ascii());
    assert!(text.contains(
        "Subject: Report Domain: lyxal.test Submitter: rapporteur.test Report-ID: <0123456789abcdef>\r\n"
    ));
    assert!(text.contains("From: \"Rapporteur  essai \" <dmarc-reports@rapporteur.test>\r\n"));
    assert!(text.lines().all(|line| line.len() <= 998));
    let again = dmarc(read_message(&raw, ReportKind::Dmarc, &limits).unwrap());
    assert_eq!(again, report);

    let tls_report = tls(read_document(TLS_JSON.as_bytes(), ReportKind::Tls, &limits).unwrap());
    let attachment = write::gzip(&tls_report.to_json());
    let message = write::ReportMessage {
        kind: ReportKind::Tls,
        attachment: &attachment,
        ..message
    };
    assert!(message.attachment_name().ends_with(".json.gz"));
    let raw = message.write();
    let text = std::str::from_utf8(&raw).unwrap();
    assert!(text.contains("Content-Type: multipart/report; report-type=\"tlsrpt\""));
    assert!(text.contains("TLS-Report-Domain: lyxal.test\r\n"));
    assert!(text.contains("TLS-Report-Submitter: rapporteur.test\r\n"));
    let again = tls(read_message(&raw, ReportKind::Tls, &limits).unwrap());
    assert_eq!(again, tls_report);
}
