// SPDX-License-Identifier: AGPL-3.0-only

//! Réponse d'absence d'un compte (RFC 8621 §8, sous-lot 12g), faite après son script : fiche lue
//! par `fn::mail_vacation_prepare`, script d'une seule action engendré par
//! `lyxal_mail_proto::sieve::absence`, exécuté par l'interprète, donc avec les règles de silence de
//! `vacation` (RFC 5230 §4.5 et §4.6, RFC 3834) : expéditeur vide ou automatique, liste, adresse du
//! compte absente de `To` et `Cc`, déjà répondu depuis moins de 7 jours.
//!
//! S'y ajoutent ici : ni pour un message indésirable, écarté, refusé ou rangé seulement en « Junk »
//! ou « Corbeille », ni après une réponse du script du compte, ni à une adresse du compte lui-même,
//! ni à un avis (`multipart/report`).
//!
//! La réponse est accessoire : seule une base injoignable fait refuser le message pour un temps ;
//! toute autre erreur est comptée et le message est remis sans réponse.

use lyxal_mail_proto::sieve::{
    absence::{runtime, Absence},
    Action, Arena, ExecutionParams, Input, Message, MessageRef, Request, RunLimits, Runtime,
    SeenKind, SpamVerdict, VirusVerdict,
};

use super::{record_key, seen_expiry, seen_hash, unix_now, Drive, FilterPlan, SieveEngine};
use crate::error::{MailError, MailResult};
use crate::models::{
    DeliveryTarget, MailRecordId, SieveMailbox, SieveSeen, SpecialUse, VacationPrepareParams,
};
use crate::net::MemoryClass;
use lyxal_surreal::ToSql;

/// Mémoire réservée pour une réponse : textes lus, entité, script, code compilé, arène et message
/// produit, à leurs bornes.
const ABSENCE_MEMORY: u64 = 6 * 1024 * 1024;

/// Motif d'une absence restée sans réponse.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AbsenceSkip {
    /// Message indésirable.
    Junk,
    /// Message écarté, refusé, ou rangé seulement en « Junk » ou « Corbeille ».
    NotFiled,
    /// Le script du compte a déjà répondu, ou décidé de ne pas répéter sa réponse.
    Script,
    /// Expéditeur vide, automatique ou de liste, avis, adresse du compte non citée.
    Automatic,
    /// Expéditeur qui est une adresse du compte.
    Own,
    /// Déjà répondu dans la période.
    Period,
    /// Limite d'envoi atteinte.
    Limit,
    /// Refusée par la file d'envoi.
    Forbidden,
    /// Absence finie entre la résolution et la remise.
    Ended,
    /// Erreur de lecture ou d'exécution : message remis sans réponse.
    Failed,
}

impl AbsenceSkip {
    /// Tous les motifs, dans l'ordre des mesures.
    pub const ALL: [Self; 10] = [
        Self::Junk,
        Self::NotFiled,
        Self::Script,
        Self::Automatic,
        Self::Own,
        Self::Period,
        Self::Limit,
        Self::Forbidden,
        Self::Ended,
        Self::Failed,
    ];

    /// Nom du motif.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Junk => "junk",
            Self::NotFiled => "not_filed",
            Self::Script => "script",
            Self::Automatic => "automatic",
            Self::Own => "own",
            Self::Period => "period",
            Self::Limit => "limit",
            Self::Forbidden => "forbidden",
            Self::Ended => "ended",
            Self::Failed => "failed",
        }
    }
}

/// Moteur des réponses d'absence du nœud.
pub(super) fn engine(limits: RunLimits, hostname: &str) -> Runtime {
    runtime(limits, hostname)
}

/// Ce que la réponse d'absence lit de la remise d'un compte.
pub(crate) struct AbsenceRun<'a> {
    /// Compte destinataire.
    pub account: &'a MailRecordId,
    /// Organisation du compte.
    pub tenant: &'a MailRecordId,
    /// Empreinte de la remise (réservation de l'identifiant vu).
    pub delivery_key: &'a str,
    /// Expéditeur de l'enveloppe.
    pub envelope_from: &'a str,
    /// Adresse de `RCPT TO` d'origine.
    pub envelope_to: &'a str,
    /// Remise décidée pour le message reçu.
    pub plan: &'a FilterPlan,
}

/// Réponse à mettre en file.
pub(crate) struct AbsenceReply {
    /// Destinataire.
    pub to: String,
    /// Adresse du compte qui répond.
    pub from: String,
    /// Message.
    pub message: Vec<u8>,
    /// Identifiant vu à noter si la réponse part.
    pub seen: SieveSeen,
}

impl SieveEngine {
    /// Réponse d'absence à `message`, ou le motif du silence.
    pub(crate) async fn absence(
        &self,
        run: &AbsenceRun<'_>,
        message: &Message<'_>,
    ) -> MailResult<Result<AbsenceReply, AbsenceSkip>> {
        if run.envelope_from.is_empty() || is_report(message) {
            return Ok(Err(AbsenceSkip::Automatic));
        }
        if !run.plan.files_received() {
            return Ok(Err(AbsenceSkip::NotFiled));
        }
        let _memory = match &self.inner.memory {
            Some(budget) => {
                let mut reservation = budget.reservation(MemoryClass::Inbound, ABSENCE_MEMORY);
                if reservation
                    .try_reserve_within_limit(ABSENCE_MEMORY)
                    .is_err()
                {
                    return Err(MailError::Unavailable(
                        "mémoire des filtres épuisée".to_string(),
                    ));
                }
                Some(reservation)
            }
            None => None,
        };
        let prepared = self
            .inner
            .store
            .vacation_prepare(VacationPrepareParams {
                account: run.account.to_sql(),
            })
            .await?;
        let Some(reply) = prepared.vacation else {
            return Ok(Err(AbsenceSkip::Ended));
        };
        if !files_loudly(run.plan, &prepared.quiet) {
            return Ok(Err(AbsenceSkip::NotFiled));
        }
        let subaddress = prepared.separator.as_deref();
        if senders(run.envelope_from, message)
            .any(|sender| is_own(sender, &prepared.addresses, subaddress))
        {
            return Ok(Err(AbsenceSkip::Own));
        }
        let script = Absence {
            episode: reply.episode,
            subject: reply.subject.as_deref(),
            text: reply.text_body.as_deref(),
            html: reply.html_body.as_deref(),
            addresses: &prepared.addresses,
        }
        .compile();
        let (Ok(script), Some(from)) = (script, prepared.addresses.first()) else {
            return Ok(Err(AbsenceSkip::Failed));
        };
        let limits = self.limits(run.tenant).await?;
        let params = ExecutionParams {
            envelope_from: run.envelope_from,
            envelope_to: run.envelope_to,
            account_address: from,
            account_name: "",
            domain: from.rsplit_once('@').map_or("", |(_, domain)| domain),
            subaddress: subaddress == Some("+"),
            spam: SpamVerdict::Unknown,
            virus: VirusVerdict::Unknown,
            now: unix_now(),
        };
        let absences = &self.inner.absences;
        let mut arena = Arena::new();
        // Une seule demande : a-t-on déjà répondu à cet expéditeur ?
        let request = match self.drive(absences, &script, message, &mut arena, &params, &[]) {
            Drive::Pending(request) => request,
            Drive::Finished(outcome) => {
                return Ok(Err(if outcome.error.is_some() {
                    AbsenceSkip::Failed
                } else {
                    AbsenceSkip::Automatic
                }))
            }
        };
        let Request::Seen {
            kind: SeenKind::Vacation,
            id,
            expiry_seconds,
            ..
        } = &request
        else {
            return Ok(Err(AbsenceSkip::Failed));
        };
        let seen = SieveSeen {
            hash: seen_hash(SeenKind::Vacation, id),
            expires_at: seen_expiry(SeenKind::Vacation, *expiry_seconds, &limits),
        };
        if self
            .claim(run.account, run.delivery_key, seen.clone())
            .await?
        {
            return Ok(Err(AbsenceSkip::Period));
        }
        let answers = [(request, Input::Bool(false))];
        let outcome = match self.drive(absences, &script, message, &mut arena, &params, &answers) {
            Drive::Finished(outcome) if outcome.error.is_none() => outcome,
            _ => return Ok(Err(AbsenceSkip::Failed)),
        };
        let mut messages = outcome.messages;
        Ok(outcome
            .actions
            .into_iter()
            .find_map(|action| match action {
                Action::Vacation {
                    to,
                    message: MessageRef::Produced(index),
                } if index < messages.len() => Some(AbsenceReply {
                    to,
                    from: from.to_string(),
                    message: messages.swap_remove(index),
                    seen: seen.clone(),
                }),
                _ => None,
            })
            .ok_or(AbsenceSkip::Failed))
    }
}

/// Vrai si le message reçu est rangé ailleurs qu'en « Junk », en « Corbeille » ou marqué effacé.
fn files_loudly(plan: &FilterPlan, quiet: &[SieveMailbox]) -> bool {
    let is_quiet = |target: &DeliveryTarget| {
        let role = target.special_use;
        let folder = |known: &SieveMailbox| {
            target.mailbox.as_deref().is_some_and(|id| {
                id.split_once(':')
                    .is_some_and(|(_, key)| key == record_key(&known.id))
            }) || target.path.as_deref() == Some(known.path.as_str())
        };
        target.deleted
            || matches!(role, Some(SpecialUse::Junk | SpecialUse::Trash))
            || quiet.iter().any(folder)
    };
    plan.received_targets().any(|target| !is_quiet(target))
}

/// Adresses qui écrivent : enveloppe, `From` et `Sender`.
fn senders<'a>(envelope: &'a str, message: &'a Message<'_>) -> impl Iterator<Item = &'a str> {
    let header = [message.from(), message.sender()]
        .into_iter()
        .flatten()
        .flat_map(|field| field.mailboxes())
        .filter_map(|mailbox| mailbox.address());
    std::iter::once(envelope).chain(header)
}

/// Vrai si `sender` est une adresse du compte, sous-adresse comprise.
fn is_own(sender: &str, addresses: &[String], separator: Option<&str>) -> bool {
    let plain = match (sender.rsplit_once('@'), separator) {
        (Some((local, domain)), Some(separator)) if !separator.is_empty() => {
            let user = local.split_once(separator).map_or(local, |(user, _)| user);
            Some(format!("{user}@{domain}"))
        }
        _ => None,
    };
    addresses.iter().any(|own| {
        own.eq_ignore_ascii_case(sender)
            || plain
                .as_deref()
                .is_some_and(|plain| own.eq_ignore_ascii_case(plain))
    })
}

/// Avis de remise, de lecture ou rapport (RFC 6522) : jamais de réponse automatique.
fn is_report(message: &Message<'_>) -> bool {
    message.content_type().is_some_and(|content_type| {
        content_type.ctype().eq_ignore_ascii_case("multipart")
            && content_type
                .subtype()
                .is_some_and(|subtype| subtype.eq_ignore_ascii_case("report"))
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use lyxal_mail_proto::sieve::parse_message;

    fn plan(targets: Vec<DeliveryTarget>) -> FilterPlan {
        FilterPlan::filed(targets)
    }

    #[test]
    fn only_a_message_filed_in_view_gets_a_reply() {
        let quiet = [SieveMailbox {
            id: MailRecordId::new("mail_mailbox", "corbeille"),
            path: "Corbeille".to_string(),
            role: Some("trash".to_string()),
        }];
        let path = |path: &str| DeliveryTarget {
            path: Some(path.to_string()),
            ..DeliveryTarget::default()
        };
        let role = DeliveryTarget::special_use;
        let trash = DeliveryTarget {
            mailbox: Some("mail_mailbox:corbeille".to_string()),
            ..DeliveryTarget::default()
        };
        let deleted = DeliveryTarget {
            deleted: true,
            ..role(SpecialUse::Inbox)
        };
        for silent in [
            vec![],
            vec![role(SpecialUse::Junk)],
            vec![role(SpecialUse::Trash), path("Corbeille")],
            vec![trash.clone()],
            vec![deleted],
        ] {
            assert!(!files_loudly(&plan(silent.clone()), &quiet), "{silent:?}");
        }
        assert!(files_loudly(&plan(vec![role(SpecialUse::Inbox)]), &quiet));
        assert!(files_loudly(&plan(vec![trash, path("Clients")]), &quiet));
    }

    #[test]
    fn own_addresses_are_found_with_their_subaddress() {
        let own = ["jean@a.test".to_string(), "equipe@a.test".to_string()];
        assert!(is_own("Jean@A.test", &own, None));
        assert!(is_own("equipe+x@a.test", &own, Some("+")));
        assert!(!is_own("equipe+x@a.test", &own, None));
        assert!(!is_own("jean@b.test", &own, Some("+")));
        assert!(!is_own("", &own, Some("+")));
    }

    #[test]
    fn senders_and_reports_are_read_from_the_header() {
        let raw = b"From: a@x.test, B <b@x.test>\r\nSender: c@x.test\r\nContent-Type: Multipart/Report; boundary=x\r\n\r\n--x--\r\n";
        let message = parse_message(raw).unwrap();
        let all: Vec<_> = senders("e@x.test", &message).collect();
        assert_eq!(all, ["e@x.test", "a@x.test", "b@x.test", "c@x.test"]);
        assert!(is_report(&message));
        assert!(!is_report(
            &parse_message(b"From: a@x.test\r\n\r\nx").unwrap()
        ));
    }
}
