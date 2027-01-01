// SPDX-License-Identifier: AGPL-3.0-only

//! Étape « filtres » d'un compte qui a un script Sieve actif ou une réponse d'absence en cours
//! (plan du lot 10, §4.4 et §4.5, décisions V4, V6, V7 ; plan du sous-lot 12g) : réservation de la
//! remise, exécution du script, envois, messages produits, réponse d'absence, inscription.
//!
//! Ordre, pour qu'un nouvel essai ne fasse jamais rien deux fois :
//!
//! 1. **réservation** (`fn::mail_delivery_begin`) : un message déjà remis à ce compte ne rejoue
//!    pas le script ; refusé par `reject`, il reçoit le même refus (raison gardée avec la fiche
//!    d'idempotence, avis repris par la réception sous sa clé d'idempotence) ;
//! 2. **script** ([`SieveEngine::run`]) : identifiants vus réservés en base pour cette remise
//!    (`fn::mail_sieve_seen_claim`), une seule remise simultanée les voit « non vus » ;
//! 3. **envois** (redirections, réponse d'absence) mis en file **avant l'inscription** (V4), sous
//!    une clé d'idempotence tirée de l'empreinte de remise et du rang de l'action : un nouvel
//!    essai retrouve l'envoi déjà en file. Un envoi refusé (limite, redirection extérieure
//!    fermée, adresse refusée) ne bloque jamais la remise : une redirection non faite rétablit
//!    la garde implicite, une réponse d'absence non faite retire sa copie `:fcc` et son
//!    identifiant vu ;
//! 4. **messages produits** (en-têtes modifiés par `editheader`, copie `:fcc`) inscrits comme
//!    des remises à part (empreinte dérivée), leurs termes d'index calculés à nouveau ;
//! 5. **inscription** du message reçu (0 à 8 dossiers, identifiants vus à leur échéance dans
//!    la même transaction) ; aucun dossier : message écarté ou refusé (raison du refus gardée).
//!
//! Règles contre les boucles et le courrier indésirable (§4.5) : ni redirection ni réponse
//! d'absence pour un message rangé en « Junk » par la réception (quarantaine DMARC, verdict de
//! l'anti-spam), ni redirection pour un message
//! déjà passé trois fois par ce nœud, ni redirection vers une adresse du compte lui-même.

use bytes::Bytes;
use lyxal_mail_proto::sieve::{Message, MessageRef, SeenKind};

use crate::delivery::{DeliveryOutcome, RecipientTarget, TargetAccount};
use crate::dkim::ReturnToken;
use crate::error::{MailError, MailResult};
use crate::ingest::{MailIngest, ReceivedDelivery, Reservation};
use crate::models::{
    DeliverySieve, ForwardReception, SieveSeen, SubmissionBeginParams, SubmissionOrigin,
    SubmissionRecipient,
};
use crate::sieve::{
    AbsenceRun, AbsenceSkip, AccountRun, FilterPlan, SendKind, SieveEngine, SkipReason, MAX_SEEN,
};

/// Passages par ce nœud (`Received: … by <nœud>`) au-delà desquels rien n'est redirigé.
const MAX_OWN_HOPS: usize = 3;

/// Ce que la remise filtrée lit du message, commun à tous ses comptes.
pub(crate) struct FilterInput<'a> {
    /// Moteur du nœud.
    pub engine: &'a SieveEngine,
    /// Service de dépôt.
    pub ingest: &'a MailIngest,
    /// Message lu par l'interprète.
    pub parsed: &'a Message<'a>,
    /// Message tel que rangé.
    pub stored: &'a Bytes,
    /// Expéditeur de l'enveloppe.
    pub sender: &'a str,
    /// Réception d'origine (avis d'une redirection).
    pub origin: &'a ForwardReception,
    /// Adresses d'auteur (`From`), 10 au plus.
    pub authors: &'a [String],
    /// Le message exigeait `SMTPUTF8`.
    pub smtputf8: bool,
    /// Quarantaine DMARC : une garde explicite du script y reste soumise.
    pub quarantine: bool,
    /// Dossier « Junk » par défaut : quarantaine DMARC, ou message jugé indésirable par
    /// l'anti-spam (ni redirection ni réponse d'absence).
    pub junk: bool,
    /// Verdict de l'anti-spam remis à `spamtest`.
    pub spam: lyxal_mail_proto::sieve::SpamVerdict,
    /// Analysé par l'antivirus.
    pub scanned: bool,
    /// Passages du message par ce nœud.
    pub hops: usize,
    /// Reçu avec `REQUIRETLS` : recopié sur les redirections et réponses d'absence (RFC 8689
    /// §4.1, §6).
    pub require_tls: bool,
}

/// Remise filtrée d'un compte.
pub(crate) async fn deliver(
    input: &FilterInput<'_>,
    recipient: &RecipientTarget,
    account: &TargetAccount,
    delivery: ReceivedDelivery,
) -> MailResult<DeliveryOutcome> {
    let ingest = input.ingest;
    let reserved = match ingest
        .reserve(
            &delivery.account,
            &delivery.raw,
            &delivery.delivery_key,
            delivery.notice,
        )
        .await?
    {
        Reservation::Duplicate { messages, rejected } => {
            return Ok(DeliveryOutcome::replayed(messages, rejected))
        }
        Reservation::Reserved(reserved) => reserved,
    };
    let script = match &account.sieve {
        None => None,
        Some(active) => {
            let run = AccountRun {
                account: &account.account,
                delivery_key: &delivery.delivery_key,
                tenant: &recipient.tenant,
                active,
                envelope_from: input.sender,
                envelope_to: &recipient.rcpt,
                address: &recipient.address,
                scanned: input.scanned,
                quarantine: input.quarantine,
                junk: input.junk,
                spam: input.spam,
            };
            input.engine.run(&run, input.parsed).await?
        }
    };
    let Some(script) = script else {
        // Sans script, ou script supprimé depuis la résolution
        let plan = FilterPlan::filed(delivery.targets.clone());
        let seen = absence(input, recipient, account, &plan, false, &delivery, 0).await?;
        let written = seen.map(|entry| DeliverySieve {
            seen: vec![entry],
            rejected: None,
        });
        return ingest.complete(reserved, delivery, written).await;
    };
    let metrics = input.engine.counters();
    let mut plan = script.plan;
    let mut seen = script.seen;
    let from = script
        .addresses
        .first()
        .cloned()
        .unwrap_or_else(|| recipient.address.clone());
    // Envois, dans l'ordre des actions
    let mut redirected = 0;
    let mut redirect_skipped = false;
    for send in plan.sends.clone() {
        let key = derived_key(&delivery.delivery_key, "send", send.rank);
        let content = match send.message {
            MessageRef::Original => without_return_path(input.stored),
            MessageRef::Produced(index) => match script.messages.get(index) {
                Some(bytes) => without_return_path(&Bytes::from(bytes.clone())),
                None => continue,
            },
        };
        match &send.kind {
            SendKind::Redirect { address } => {
                let skipped = if input.junk {
                    Some(SkipReason::Junk)
                } else if input.hops >= MAX_OWN_HOPS
                    || script
                        .addresses
                        .iter()
                        .any(|own| own.eq_ignore_ascii_case(address))
                {
                    Some(SkipReason::Loop)
                } else if redirected >= script.limits.max_redirects {
                    Some(SkipReason::Limit)
                } else {
                    redirect(input, &delivery.account, &from, address, content, key).await?
                };
                metrics.redirect(skipped);
                match skipped {
                    Some(_) => redirect_skipped = true,
                    None => redirected += 1,
                }
            }
            SendKind::Vacation { to } => {
                let skipped = if input.junk {
                    Some(SkipReason::Junk)
                } else {
                    vacation(input, &delivery.account, &from, to, content, key).await?
                };
                metrics.vacation(skipped);
                if skipped.is_some() {
                    plan.drop_message(send.message);
                    seen.retain(|(kind, _)| *kind != SeenKind::Vacation);
                }
            }
        }
    }
    if redirect_skipped {
        plan.restore_keep(input.junk);
    }
    // Messages produits : copies `:fcc`, messages modifiés
    let mut produced = Vec::new();
    for (message, targets) in &plan.deliveries {
        let MessageRef::Produced(index) = *message else {
            continue;
        };
        let Some(bytes) = script.messages.get(index) else {
            continue;
        };
        if targets.is_empty() {
            continue;
        }
        let fcc = plan.is_fcc(*message);
        let outcome = ingest
            .receive(ReceivedDelivery {
                account: delivery.account.clone(),
                tenant: delivery.tenant.clone(),
                targets: targets.clone(),
                raw: Bytes::from(bytes.clone()),
                received_at: delivery.received_at,
                delivery_key: derived_key(&delivery.delivery_key, "produced", index),
                reception: delivery.reception.clone(),
                terms: None,
                learn: None,
                notice: false,
            })
            .await?;
        if let DeliveryOutcome::Delivered { messages } = outcome {
            if fcc {
                metrics.fcc();
            } else {
                metrics.edited();
            }
            produced.extend(messages);
        }
    }
    let known = seen.len();
    let reply = absence(
        input,
        recipient,
        account,
        &plan,
        script.answered,
        &delivery,
        known,
    )
    .await?;
    seen.extend(reply.map(|entry| (SeenKind::Vacation, entry)));
    // Message reçu ; refusé : la raison est gardée avec la fiche d'idempotence, un nouvel essai
    // reçoit le même refus (et l'avis est repris par sa clé d'idempotence)
    let targets = plan.targets(MessageRef::Original).to_vec();
    let rejected = if targets.is_empty() {
        plan.reject.clone()
    } else {
        None
    };
    let main = ingest
        .complete(
            reserved,
            ReceivedDelivery {
                targets,
                ..delivery
            },
            Some(DeliverySieve {
                seen: seen.into_iter().map(|(_, entry)| entry).collect(),
                rejected,
            }),
        )
        .await?;
    Ok(merge(main, produced, &plan, metrics))
}

/// Issue du compte : message reçu et messages produits.
fn merge(
    main: DeliveryOutcome,
    produced: Vec<crate::delivery::DeliveredMessage>,
    plan: &FilterPlan,
    metrics: &crate::sieve::SieveMetrics,
) -> DeliveryOutcome {
    match main {
        DeliveryOutcome::Delivered { mut messages } => {
            messages.extend(produced);
            DeliveryOutcome::Delivered { messages }
        }
        // Refus d'abord : une copie `:fcc` rangée ne fait pas accepter le message refusé (le
        // nouvel essai rend le même refus, lu de la fiche d'idempotence)
        DeliveryOutcome::Discarded => match &plan.reject {
            Some(reason) => DeliveryOutcome::Rejected {
                reason: reason.clone(),
            },
            None if !produced.is_empty() => DeliveryOutcome::Delivered { messages: produced },
            None => {
                metrics.discarded();
                DeliveryOutcome::Discarded
            }
        },
        other => other,
    }
}

/// Réponse d'absence du compte ; rend l'identifiant vu à noter quand elle est en file. Seule une
/// base injoignable est rendue : toute autre erreur est comptée et le message est remis.
async fn absence(
    input: &FilterInput<'_>,
    recipient: &RecipientTarget,
    account: &TargetAccount,
    plan: &FilterPlan,
    answered: bool,
    delivery: &ReceivedDelivery,
    known: usize,
) -> MailResult<Option<SieveSeen>> {
    if !account.vacation {
        return Ok(None);
    }
    let run = AbsenceRun {
        account: &account.account,
        tenant: &recipient.tenant,
        delivery_key: &delivery.delivery_key,
        envelope_from: input.sender,
        envelope_to: &recipient.rcpt,
        plan,
    };
    let reply = async {
        if input.junk {
            return Ok(Err(AbsenceSkip::Junk));
        }
        if answered {
            return Ok(Err(AbsenceSkip::Script));
        }
        if known >= MAX_SEEN {
            return Ok(Err(AbsenceSkip::Limit));
        }
        let reply = match input.engine.absence(&run, input.parsed).await? {
            Ok(reply) => reply,
            Err(skip) => return Ok(Err(skip)),
        };
        let key = derived_key(&delivery.delivery_key, "absence", 0);
        let content = Bytes::from(reply.message);
        let queued = vacation(
            input,
            &delivery.account,
            &reply.from,
            &reply.to,
            content,
            key,
        );
        Ok(match queued.await? {
            None => Ok(reply.seen),
            Some(SkipReason::Limit) => Err(AbsenceSkip::Limit),
            Some(_) => Err(AbsenceSkip::Forbidden),
        })
    };
    let result = match reply.await {
        Ok(result) => result,
        Err(error @ MailError::Surreal(_)) if error.is_unreachable() => return Err(error),
        Err(error) => {
            tracing::warn!(code = %error.code(), "réponse d'absence non faite : message remis sans elle");
            Err(AbsenceSkip::Failed)
        }
    };
    input
        .engine
        .counters()
        .absence(result.as_ref().err().copied());
    Ok(result.ok())
}

/// Redirection mise en file (origine `redirect`) ; `Some` : non faite, pour ce motif.
async fn redirect(
    input: &FilterInput<'_>,
    account: &str,
    from: &str,
    address: &str,
    content: Bytes,
    key: String,
) -> MailResult<Option<SkipReason>> {
    let token = ReturnToken::generate()?;
    let params = SubmissionBeginParams {
        origin: Some(SubmissionOrigin::Redirect),
        from: from.to_string(),
        header_from: if input.authors.is_empty() {
            vec![from.to_string()]
        } else {
            input.authors.to_vec()
        },
        recipients: vec![SubmissionRecipient {
            address: address.to_string(),
            notify: None,
            orcpt: None,
        }],
        size: i64::try_from(content.len()).unwrap_or(i64::MAX),
        smtputf8: Some(input.smtputf8 || !address.is_ascii()),
        eight_bit: Some(content.iter().any(|byte| *byte >= 0x80)),
        dsn: None,
        client_reference: None,
        return_token: Some(token.as_str().to_string()),
        prefix: None,
        forward: Some(input.origin.clone()),
        tenant: None,
        identity: None,
        account: Some(account.to_string()),
        idempotency_key: Some(key),
        require_tls: Some(input.require_tls),
        tls_required_no: None,
        jmap: None,
    };
    queue(input, params, content).await
}

/// Réponse d'absence mise en file (origine `vacation`, expéditeur vide) ; `From` du script
/// refusé pour ce compte : remplacé par l'adresse du compte, une fois.
async fn vacation(
    input: &FilterInput<'_>,
    account: &str,
    own: &str,
    to: &str,
    content: Bytes,
    key: String,
) -> MailResult<Option<SkipReason>> {
    let header_from = first_from(&content).unwrap_or_else(|| own.to_string());
    let params = |content: &Bytes, header_from: String| SubmissionBeginParams {
        origin: Some(SubmissionOrigin::Vacation),
        from: String::new(),
        header_from: vec![header_from],
        recipients: vec![SubmissionRecipient {
            address: to.to_string(),
            notify: None,
            orcpt: None,
        }],
        size: i64::try_from(content.len()).unwrap_or(i64::MAX),
        // Corps 8 bits seul : `8BITMIME` suffit (RFC 6531 §3.1)
        smtputf8: Some(!to.is_ascii() || !header(content).is_ascii()),
        eight_bit: Some(content.iter().any(|byte| *byte >= 0x80)),
        dsn: None,
        client_reference: None,
        return_token: None,
        prefix: None,
        forward: None,
        tenant: None,
        identity: None,
        account: Some(account.to_string()),
        idempotency_key: Some(key.clone()),
        require_tls: Some(input.require_tls),
        tls_required_no: None,
        jmap: None,
    };
    let first = params(&content, header_from.clone());
    match submit(input, first, content.clone()).await {
        Err(error)
            if error.is_business()
                && error.code() == "MAIL_SENDER_FORBIDDEN"
                && !header_from.eq_ignore_ascii_case(own) =>
        {
            let content = replace_from(&content, own);
            let second = params(&content, own.to_string());
            queue(input, second, content).await
        }
        result => skip_of(result),
    }
}

async fn queue(
    input: &FilterInput<'_>,
    params: SubmissionBeginParams,
    content: Bytes,
) -> MailResult<Option<SkipReason>> {
    skip_of(submit(input, params, content).await)
}

/// Mise en file d'un envoi du script, rejouée en entier après un conflit de transaction qui
/// dure (remises simultanées au même compte : compteurs d'envoi partagés). Sûr : la clé
/// d'idempotence rend l'envoi déjà en file, et un dépôt resté `pending` est abandonné puis
/// refait par `fn::mail_submission_begin`.
pub(crate) async fn submit(
    input: &FilterInput<'_>,
    params: SubmissionBeginParams,
    content: Bytes,
) -> MailResult<crate::models::SubmissionQueued> {
    crate::sieve::SEND_REPLAY
        .run_with(
            MailError::surreal,
            || {},
            || {
                input
                    .ingest
                    .queue_submission(input.engine.store(), params.clone(), content.clone())
            },
        )
        .await
}

/// Motif d'un envoi refusé par la file ; une panne est rendue (refus temporaire).
fn skip_of<T>(result: MailResult<T>) -> MailResult<Option<SkipReason>> {
    match result {
        Ok(_) => Ok(None),
        Err(error) if error.is_business() && error.code() == "MAIL_SEND_LIMIT_EXCEEDED" => {
            Ok(Some(SkipReason::Limit))
        }
        Err(error) if error.is_business() => {
            tracing::info!(code = %error.code(), "envoi d'un filtre refusé par la file : remise sans cet envoi");
            Ok(Some(SkipReason::Forbidden))
        }
        Err(error) => Err(error),
    }
}

/// Clé dérivée de l'empreinte de remise (64 chiffres hexadécimaux) : envoi ou message produit
/// de rang `rank`.
fn derived_key(delivery_key: &str, purpose: &str, rank: usize) -> String {
    lyxal_crypto::blake3_hex(format!("{delivery_key}|sieve-{purpose}|{rank}").as_bytes())
}

/// Contenu sans notre `Return-Path` (posé par la remise finale).
pub(crate) fn without_return_path(stored: &Bytes) -> Bytes {
    match stored.iter().position(|byte| *byte == b'\n') {
        Some(end) if stored.starts_with(b"Return-Path:") => stored.slice(end + 1..),
        _ => stored.clone(),
    }
}

/// Champ d'en-tête de tête (lignes de continuation comprises) : fin, en octets.
fn first_field_end(content: &[u8]) -> usize {
    let mut end = 0;
    while let Some(offset) = content[end..].iter().position(|byte| *byte == b'\n') {
        end += offset + 1;
        if !matches!(content.get(end), Some(b' ' | b'\t')) {
            break;
        }
    }
    end
}

/// En-tête d'un message.
fn header(content: &[u8]) -> &[u8] {
    let end = content.windows(4).position(|window| window == b"\r\n\r\n");
    end.map_or(content, |end| &content[..end])
}

/// Adresse du `From` de tête d'une réponse d'absence (premier champ écrit par l'interprète).
fn first_from(content: &[u8]) -> Option<String> {
    if !content.starts_with(b"From:") {
        return None;
    }
    let field = std::str::from_utf8(&content[5..first_field_end(content)]).ok()?;
    let address = match (field.rfind('<'), field.rfind('>')) {
        (Some(start), Some(end)) if start < end => &field[start + 1..end],
        _ => field,
    }
    .trim();
    (address.contains('@') && !address.contains(char::is_whitespace)).then(|| address.to_string())
}

/// Réponse d'absence dont le `From` de tête devient l'adresse du compte.
fn replace_from(content: &Bytes, own: &str) -> Bytes {
    let end = if content.starts_with(b"From:") {
        first_field_end(content)
    } else {
        0
    };
    let mut bytes = format!("From: <{own}>\r\n").into_bytes();
    bytes.extend_from_slice(&content[end..]);
    Bytes::from(bytes)
}

/// Passages du message par ce nœud : champs `Received` de tête qui portent `by <nœud>`.
pub(crate) fn own_hops(stored: &[u8], hostname: &str) -> usize {
    let needle = format!("by {}", hostname.to_ascii_lowercase());
    let mut count = 0;
    let mut start = 0;
    while start < stored.len() {
        let end = start + first_field_end(&stored[start..]);
        if end == start || matches!(stored[start], b'\r' | b'\n') {
            break;
        }
        let field = &stored[start..end];
        if field.len() > 9 && field[..9].eq_ignore_ascii_case(b"received:") {
            let text = String::from_utf8_lossy(field).to_ascii_lowercase();
            if text.contains(&needle) {
                count += 1;
            }
        }
        start = end;
    }
    count
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn our_return_path_is_removed_from_a_forwarded_copy() {
        let stored =
            Bytes::from_static(b"Return-Path: <x@a.test>\r\nReceived: by mx\r\n\r\nCorps\r\n");
        assert_eq!(
            without_return_path(&stored),
            Bytes::from_static(b"Received: by mx\r\n\r\nCorps\r\n")
        );
        let plain = Bytes::from_static(b"Received: by mx\r\n\r\nCorps\r\n");
        assert_eq!(without_return_path(&plain), plain);
    }

    #[test]
    fn hops_through_this_node_are_counted_in_the_header_only() {
        let stored = b"Return-Path: <a@b.test>\r\nReceived: from x\r\n\tby MX.alpha.test with ESMTP\r\nReceived: by mx.alpha.test with LOCAL\r\nReceived: by other.test\r\nSubject: s\r\n\r\nReceived: by mx.alpha.test\r\n";
        assert_eq!(own_hops(stored, "mx.alpha.test"), 2);
        assert_eq!(own_hops(b"\r\nReceived: by mx\r\n", "mx"), 0);
    }

    #[test]
    fn the_vacation_from_is_read_and_replaced() {
        let reply = Bytes::from_static(
            b"From: \"Jean\"\r\n <jean@alpha.test>\r\nTo: a@b.test\r\nSubject: Auto\r\n\r\nAbsent\r\n",
        );
        assert_eq!(first_from(&reply).as_deref(), Some("jean@alpha.test"));
        let replaced = replace_from(&reply, "j.dupont@alpha.test");
        assert!(replaced.starts_with(b"From: <j.dupont@alpha.test>\r\nTo: a@b.test\r\n"));
        assert_eq!(first_from(b"To: x@y\r\n"), None);
    }

    #[test]
    fn derived_keys_are_distinct_and_hexadecimal() {
        let send = derived_key("k", "send", 0);
        assert_eq!(send.len(), 64);
        assert_ne!(send, derived_key("k", "send", 1));
        assert_ne!(send, derived_key("k", "produced", 0));
    }
}
