// SPDX-License-Identifier: AGPL-3.0-only

//! Avis de refus d'un filtre (`reject`, `ereject` ; question Q3, décision V8) : quand un seul des
//! comptes d'une transaction refuse le message, le serveur expéditeur a déjà reçu (ou recevra)
//! une acceptation commune. Un avis de non-remise (RFC 3464, statut `5.7.1`, raison du script)
//! est alors mis en file vers l'expéditeur **seulement s'il est authentifié** (SPF `pass` sur
//! `MAIL FROM`, ou DKIM de son domaine : même règle que les avis des transferts, lot 6) ; sinon
//! rien n'est envoyé (rétrodiffusion évitée) et le refus est compté. Écart assumé à la
//! RFC 5429, qui demande un MDN : l'avis suit le format des autres avis du serveur.
//!
//! L'avis est mis en file sous une clé d'idempotence tirée de l'empreinte de remise du compte :
//! un nouvel essai de l'expéditeur ne l'envoie jamais deux fois.

use bytes::Bytes;
use lyxal_mail_proto::dsn::{DsnAction, DsnAddress, DsnBuilder, DsnDiagnostic, DsnRecipient};
use lyxal_mail_proto::smtp::{DsnRet, EnhancedStatus, Mailbox};
use time::OffsetDateTime;

use crate::error::{MailError, MailResult};
use crate::ingest::MailIngest;
use crate::models::{
    ForwardReception, MailRecordId, SubmissionBeginParams, SubmissionOrigin, SubmissionRecipient,
};
use crate::sieve::{RejectOutcome, SieveEngine};
use lyxal_surreal::ToSql;

/// En-têtes du message joints au plus.
const MAX_ATTACHED: usize = lyxal_mail_proto::dsn::MAX_RETURNED_BYTES;

/// Refus d'un compte à signaler.
pub(crate) struct RejectNotice<'a> {
    /// Adresse inscrite du destinataire qui refuse.
    pub recipient: &'a str,
    /// Organisation du destinataire.
    pub tenant: &'a MailRecordId,
    /// Raison assainie du script.
    pub reason: &'a str,
    /// Empreinte de remise du compte (clé d'idempotence de l'avis).
    pub delivery_key: &'a str,
    /// Octets reçus (en-têtes joints à l'avis).
    pub received: &'a [u8],
    /// Le message exigeait `SMTPUTF8`.
    pub smtputf8: bool,
    /// Le message était reçu avec `REQUIRETLS` : l'avis le porte aussi (RFC 8689 §5).
    pub require_tls: bool,
}

/// Vrai si l'expéditeur de l'enveloppe est authentifié : avis permis.
pub(crate) fn authenticated(origin: &ForwardReception) -> bool {
    origin.envelope_from.is_some() && (origin.spf == "pass" || origin.envelope_dkim)
}

/// Met en file l'avis de refus vers l'expéditeur authentifié de `origin`, sinon le compte comme
/// non envoyé. Une panne de la file est rendue (refus temporaire de la transaction).
pub(crate) async fn notify(
    engine: &SieveEngine,
    ingest: &MailIngest,
    origin: &ForwardReception,
    notice: RejectNotice<'_>,
) -> MailResult<RejectOutcome> {
    let to = match &origin.envelope_from {
        Some(to) if authenticated(origin) => to.clone(),
        _ => {
            engine.counters().rejected(RejectOutcome::Suppressed);
            return Ok(RejectOutcome::Suppressed);
        }
    };
    let Some(bytes) = compose(engine.hostname(), &to, &notice) else {
        tracing::info!("avis de refus d'un filtre impossible à écrire : aucun avis");
        engine.counters().rejected(RejectOutcome::Suppressed);
        return Ok(RejectOutcome::Suppressed);
    };
    let params = SubmissionBeginParams {
        origin: Some(SubmissionOrigin::Dsn),
        from: String::new(),
        header_from: vec![format!("mailer-daemon@{}", engine.hostname())],
        recipients: vec![SubmissionRecipient {
            address: to,
            notify: None,
            orcpt: None,
        }],
        size: i64::try_from(bytes.len()).unwrap_or(i64::MAX),
        smtputf8: Some(notice.smtputf8),
        eight_bit: Some(bytes.iter().any(|byte| *byte >= 0x80)),
        dsn: None,
        client_reference: None,
        return_token: None,
        prefix: None,
        forward: None,
        tenant: Some(notice.tenant.to_sql()),
        identity: None,
        account: None,
        idempotency_key: Some(lyxal_crypto::blake3_hex(
            format!("{}|sieve-reject", notice.delivery_key).as_bytes(),
        )),
        require_tls: Some(notice.require_tls),
        tls_required_no: None,
        jmap: None,
    };
    let bytes = Bytes::from(bytes);
    let queued = crate::sieve::SEND_REPLAY
        .run_with(
            MailError::surreal,
            || {},
            || ingest.queue_submission(engine.store(), params.clone(), bytes.clone()),
        )
        .await;
    match queued {
        Ok(_) => {
            engine.counters().rejected(RejectOutcome::Notice);
            Ok(RejectOutcome::Notice)
        }
        Err(error) if error.is_business() => {
            tracing::info!(code = %error.code(), "avis de refus d'un filtre refusé par la file : aucun avis");
            engine.counters().rejected(RejectOutcome::Suppressed);
            Ok(RejectOutcome::Suppressed)
        }
        Err(error) => Err(error),
    }
}

/// Avis de non-remise `5.7.1` (en-têtes du message joints) ; `None` si une adresse est
/// illisible.
fn compose(hostname: &str, to: &str, notice: &RejectNotice<'_>) -> Option<Vec<u8>> {
    let from = Mailbox::parse(&format!("MAILER-DAEMON@{hostname}"))?;
    let to = Mailbox::parse(to)?;
    let now = OffsetDateTime::now_utc();
    let message_id = format!(
        "reject.{}@{hostname}",
        &lyxal_crypto::blake3_hex(notice.delivery_key.as_bytes())[..32]
    );
    let header_end = notice
        .received
        .windows(4)
        .position(|window| window == b"\r\n\r\n")
        .map_or(notice.received.len(), |end| end + 4);
    let original = &notice.received[..header_end.min(MAX_ATTACHED)];
    let recipients = [DsnRecipient {
        original_recipient: None,
        final_recipient: DsnAddress {
            address_type: if notice.recipient.is_ascii() {
                "rfc822"
            } else {
                "utf-8"
            }
            .to_string(),
            address: notice.recipient.to_string(),
        },
        action: DsnAction::Failed,
        status: EnhancedStatus::new(5, 7, 1)?,
        remote_mta: None,
        diagnostic: Some(DsnDiagnostic::smtp(format!("550 5.7.1 {}", notice.reason))),
        last_attempt_date: Some(now),
        will_retry_until: None,
    }];
    DsnBuilder {
        reporting_mta: hostname,
        from: &from,
        to: &to,
        message_id: &message_id,
        date: now,
        original_message_id: None,
        international: notice.smtputf8,
        original_envelope_id: None,
        arrival_date: now,
        future_release_request: None,
        recipients: &recipients,
        ret: DsnRet::Headers,
        original,
    }
    .build()
    .ok()
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    fn origin(from: Option<&str>, spf: &str, dkim: bool) -> ForwardReception {
        ForwardReception {
            envelope_from: from.map(str::to_string),
            spf: spf.to_string(),
            envelope_dkim: dkim,
        }
    }

    #[test]
    fn only_an_authenticated_sender_gets_a_notice() {
        assert!(authenticated(&origin(Some("a@b.test"), "pass", false)));
        assert!(authenticated(&origin(Some("a@b.test"), "fail", true)));
        assert!(!authenticated(&origin(Some("a@b.test"), "softfail", false)));
        assert!(!authenticated(&origin(None, "pass", true)));
    }

    #[test]
    fn the_notice_carries_the_reason_and_the_headers_only() {
        let notice = RejectNotice {
            recipient: "jean@alpha.test",
            tenant: &MailRecordId::new("auth_organization", "o"),
            reason: "Je ne veux pas de ce message",
            delivery_key: "abc",
            received: b"From: a@b.test\r\nSubject: Offre\r\n\r\nCorps secret\r\n",
            smtputf8: false,
            require_tls: false,
        };
        let bytes = compose("mx.alpha.test", "a@b.test", &notice).unwrap();
        let text = String::from_utf8_lossy(&bytes);
        assert!(text.contains("5.7.1"));
        assert!(text.contains("Je ne veux pas de ce message"));
        assert!(text.contains("Subject: Offre"));
        assert!(!text.contains("Corps secret"));
    }
}
