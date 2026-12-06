// SPDX-License-Identifier: AGPL-3.0-only

//! Écriture des rapports émis (sous-lot 7c du programme courrier), écrite pour Lyxal OS depuis
//! les formats des RFC 7489 (annexe C, §7.2) et 8460 (§4, §5) : document XML d'un rapport DMARC
//! agrégé ([`AggregateReport::to_xml`]), document JSON d'un rapport TLS SMTP
//! ([`TlsReport::to_json`]), compression gzip ([`gzip`]) et message qui porte le rapport
//! ([`ReportMessage::write`]).
//!
//! Les documents écrits sont relus par les lecteurs du sous-lot 7a (essais d'aller-retour). Le
//! champ `envelope_to` d'une ligne DMARC n'est jamais écrit (aucune adresse de destinataire dans
//! un rapport émis, plan du lot 7, §7.4).

use base64::Engine;
use quick_xml::escape::escape;
use serde_json::{json, Map, Value};
use std::fmt::Write as _;

use super::dmarc::{AggregateReport, Record};
use super::tlsrpt::{FailureDetails, PolicyResult, TlsReport};
use super::ReportKind;

/// Longueur d'une ligne de Base64 dans le message (RFC 2045 §6.8 : 76 au plus).
const BASE64_LINE: usize = 76;

/// Compresse `document` en un fichier gzip d'un seul membre (RFC 1952), sans nom ni date
/// (sortie déterministe), DEFLATE par `miniz_oxide`.
pub fn gzip(document: &[u8]) -> Vec<u8> {
    super::gzip::gzip(document)
}

fn text(out: &mut String, name: &str, value: &str) {
    let _ = write!(out, "<{name}>{}</{name}>", escape(value));
}

fn optional(out: &mut String, name: &str, value: Option<&str>) {
    if let Some(value) = value.filter(|value| !value.is_empty()) {
        text(out, name, value);
    }
}

impl AggregateReport {
    /// Document XML du rapport (élément `feedback`, RFC 7489 annexe C), en UTF-8, sans espace
    /// de noms. Une politique `p` non précisée est écrite `none` ; `envelope_to` n'est jamais
    /// écrit.
    pub fn to_xml(&self) -> String {
        let mut out = String::with_capacity(512 + self.records.len() * 512);
        out.push_str("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<feedback>");
        out.push_str("<version>1.0</version>");
        let meta = &self.report_metadata;
        out.push_str("<report_metadata>");
        text(&mut out, "org_name", &meta.org_name);
        text(&mut out, "email", &meta.email);
        optional(
            &mut out,
            "extra_contact_info",
            meta.extra_contact_info.as_deref(),
        );
        text(&mut out, "report_id", &meta.report_id);
        let _ = write!(
            out,
            "<date_range><begin>{}</begin><end>{}</end></date_range>",
            meta.date_range.begin, meta.date_range.end
        );
        out.push_str("</report_metadata>");
        let policy = &self.policy_published;
        out.push_str("<policy_published>");
        text(&mut out, "domain", &policy.domain);
        optional(&mut out, "adkim", policy.adkim.map(|a| a.as_str()));
        optional(&mut out, "aspf", policy.aspf.map(|a| a.as_str()));
        text(&mut out, "p", policy.p.as_str().unwrap_or("none"));
        optional(&mut out, "sp", policy.sp.as_str());
        if let Some(pct) = policy.pct {
            let _ = write!(out, "<pct>{pct}</pct>");
        }
        out.push_str("</policy_published>");
        for record in &self.records {
            write_record(&mut out, record);
        }
        out.push_str("</feedback>\n");
        out
    }
}

fn write_record(out: &mut String, record: &Record) {
    let row = &record.row;
    out.push_str("<record><row>");
    if let Some(ip) = row.source_ip {
        let _ = write!(out, "<source_ip>{ip}</source_ip>");
    }
    let _ = write!(out, "<count>{}</count>", row.count);
    let evaluated = &row.policy_evaluated;
    out.push_str("<policy_evaluated>");
    text(out, "disposition", evaluated.disposition.as_str());
    text(out, "dkim", evaluated.dkim.as_str());
    text(out, "spf", evaluated.spf.as_str());
    for reason in &evaluated.reason {
        out.push_str("<reason>");
        text(out, "type", reason.kind.as_str());
        optional(out, "comment", reason.comment.as_deref());
        out.push_str("</reason>");
    }
    out.push_str("</policy_evaluated></row><identifiers>");
    text(out, "envelope_from", &record.identifiers.envelope_from);
    text(out, "header_from", &record.identifiers.header_from);
    out.push_str("</identifiers><auth_results>");
    for dkim in &record.auth_results.dkim {
        out.push_str("<dkim>");
        text(out, "domain", &dkim.domain);
        optional(out, "selector", Some(dkim.selector.as_str()));
        text(out, "result", dkim.result.as_str());
        optional(out, "human_result", dkim.human_result.as_deref());
        out.push_str("</dkim>");
    }
    for spf in &record.auth_results.spf {
        out.push_str("<spf>");
        text(out, "domain", &spf.domain);
        text(out, "scope", spf.scope.as_str());
        text(out, "result", spf.result.as_str());
        optional(out, "human_result", spf.human_result.as_deref());
        out.push_str("</spf>");
    }
    out.push_str("</auth_results></record>");
}

fn rfc3339(timestamp: i64) -> String {
    mail_parser::DateTime::from_timestamp(timestamp).to_rfc3339()
}

fn failure_json(detail: &FailureDetails) -> Value {
    let mut object = Map::new();
    object.insert("result-type".into(), detail.result_type.as_str().into());
    if let Some(ip) = detail.sending_mta_ip {
        object.insert("sending-mta-ip".into(), ip.to_string().into());
    }
    if let Some(mx) = &detail.receiving_mx_hostname {
        object.insert("receiving-mx-hostname".into(), mx.as_str().into());
    }
    if let Some(ip) = detail.receiving_ip {
        object.insert("receiving-ip".into(), ip.to_string().into());
    }
    object.insert(
        "failed-session-count".into(),
        detail.failed_session_count.into(),
    );
    Value::Object(object)
}

fn policy_json(result: &PolicyResult) -> Value {
    let mut policy = Map::new();
    policy.insert(
        "policy-type".into(),
        result.policy.policy_type.as_str().into(),
    );
    if !result.policy.policy_string.is_empty() {
        policy.insert(
            "policy-string".into(),
            result.policy.policy_string.clone().into(),
        );
    }
    policy.insert(
        "policy-domain".into(),
        result.policy.policy_domain.as_str().into(),
    );
    if !result.policy.mx_host.is_empty() {
        policy.insert("mx-host".into(), result.policy.mx_host.clone().into());
    }
    let mut entry = Map::new();
    entry.insert("policy".into(), Value::Object(policy));
    entry.insert(
        "summary".into(),
        json!({
            "total-successful-session-count": result.summary.successful_sessions,
            "total-failure-session-count": result.summary.failed_sessions,
        }),
    );
    if !result.failure_details.is_empty() {
        entry.insert(
            "failure-details".into(),
            result.failure_details.iter().map(failure_json).collect(),
        );
    }
    Value::Object(entry)
}

impl TlsReport {
    /// Document JSON du rapport (RFC 8460 §4), dates en RFC 3339 (UTC).
    pub fn to_json(&self) -> Vec<u8> {
        let mut report = Map::new();
        if let Some(name) = &self.organization_name {
            report.insert("organization-name".into(), name.as_str().into());
        }
        report.insert(
            "date-range".into(),
            json!({
                "start-datetime": rfc3339(self.date_range.start),
                "end-datetime": rfc3339(self.date_range.end),
            }),
        );
        if let Some(contact) = &self.contact_info {
            report.insert("contact-info".into(), contact.as_str().into());
        }
        report.insert("report-id".into(), self.report_id.as_str().into());
        report.insert(
            "policies".into(),
            self.policies.iter().map(policy_json).collect(),
        );
        // Sérialiser une valeur construite ici ne peut pas échouer (clés textuelles)
        serde_json::to_vec(&Value::Object(report)).unwrap_or_default()
    }
}

/// Message qui porte un rapport émis (RFC 7489 §7.2.1.1, RFC 8460 §5.3).
#[derive(Debug, Clone)]
pub struct ReportMessage<'a> {
    /// Sorte du rapport.
    pub kind: ReportKind,
    /// Adresse de l'expéditeur (`From`).
    pub from: &'a str,
    /// Nom affiché de l'expéditeur (organisation qui rapporte).
    pub from_name: &'a str,
    /// Adresse du destinataire (`To`).
    pub to: &'a str,
    /// Domaine de la politique (domaine sur lequel porte le rapport).
    pub policy_domain: &'a str,
    /// Domaine qui rapporte (`Submitter`, `TLS-Report-Submitter`).
    pub submitter: &'a str,
    /// Identifiant du rapport (lettres et chiffres).
    pub report_id: &'a str,
    /// Début de la période, en secondes Unix.
    pub begin: i64,
    /// Fin de la période, en secondes Unix.
    pub end: i64,
    /// Date du message, en secondes Unix.
    pub date: i64,
    /// Document compressé par [`gzip`].
    pub attachment: &'a [u8],
}

fn header_text(value: &str) -> String {
    value
        .chars()
        .filter(|c| !c.is_control())
        .map(|c| if c == '"' || c == '\\' { ' ' } else { c })
        .collect()
}

impl ReportMessage<'_> {
    /// Nom de la pièce jointe : `<submitter>!<policy-domain>!<begin>!<end>!<id>.xml.gz` (DMARC)
    /// ou `.json.gz` (TLS).
    pub fn attachment_name(&self) -> String {
        let extension = match self.kind {
            ReportKind::Dmarc => "xml.gz",
            ReportKind::Tls => "json.gz",
        };
        format!(
            "{}!{}!{}!{}!{}.{extension}",
            self.submitter, self.policy_domain, self.begin, self.end, self.report_id
        )
    }

    /// Message entier (fins de ligne CRLF, ASCII) : en-têtes, partie texte, rapport compressé
    /// en Base64. DMARC : `multipart/mixed` et pièce `application/gzip` ; TLS :
    /// `multipart/report; report-type="tlsrpt"`, en-têtes `TLS-Report-Domain` et
    /// `TLS-Report-Submitter`, pièce `application/tlsrpt+gzip`. `Message-ID` est ajouté par la
    /// préparation de l'envoi.
    pub fn write(&self) -> Vec<u8> {
        let boundary = format!("lyxal-report-{}", self.report_id);
        let name = self.attachment_name();
        let mut out = String::with_capacity(1024 + self.attachment.len() * 4 / 3);
        let _ = write!(
            out,
            "From: \"{}\" <{}>\r\nTo: <{}>\r\nDate: {}\r\nSubject: Report Domain: {} Submitter: {} Report-ID: <{}>\r\nMIME-Version: 1.0\r\n",
            header_text(self.from_name),
            self.from,
            self.to,
            mail_parser::DateTime::from_timestamp(self.date).to_rfc822(),
            self.policy_domain,
            self.submitter,
            self.report_id
        );
        let (content_type, media, intro) = match self.kind {
            ReportKind::Dmarc => (
                format!("multipart/mixed; boundary=\"{boundary}\""),
                "application/gzip",
                "This is a DMARC aggregate report (RFC 7489).",
            ),
            ReportKind::Tls => {
                let _ = write!(
                    out,
                    "TLS-Report-Domain: {}\r\nTLS-Report-Submitter: {}\r\n",
                    self.policy_domain, self.submitter
                );
                (
                    format!("multipart/report; report-type=\"tlsrpt\"; boundary=\"{boundary}\""),
                    "application/tlsrpt+gzip",
                    "This is an aggregate TLS report (RFC 8460).",
                )
            }
        };
        let _ = write!(
            out,
            "Content-Type: {content_type}\r\n\r\n--{boundary}\r\nContent-Type: text/plain; charset=us-ascii\r\nContent-Transfer-Encoding: 7bit\r\n\r\n{intro}\r\nReport domain: {}\r\nSubmitter: {}\r\nReport-ID: {}\r\n\r\n--{boundary}\r\nContent-Type: {media}; name=\"{name}\"\r\nContent-Transfer-Encoding: base64\r\nContent-Disposition: attachment; filename=\"{name}\"\r\n\r\n",
            self.policy_domain, self.submitter, self.report_id
        );
        let encoded = base64::engine::general_purpose::STANDARD.encode(self.attachment);
        for line in encoded.as_bytes().chunks(BASE64_LINE) {
            // Base64 : ASCII seulement
            out.push_str(std::str::from_utf8(line).unwrap_or_default());
            out.push_str("\r\n");
        }
        let _ = write!(out, "--{boundary}--\r\n");
        out.into_bytes()
    }
}
