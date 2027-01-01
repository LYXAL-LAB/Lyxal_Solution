// SPDX-License-Identifier: AGPL-3.0-only

//! Issue d'un script traduite en remise (plan du lot 10, §4.4, points 5 et 6) : dossiers de
//! remise par message (reçu, ou modifié par le script), abandon, refus, messages à envoyer.
//!
//! Les valeurs tirées du script (chemins, identifiants de dossier, rôles, mots-clés) sont mises
//! en forme ici pour que `fn::mail_delivery_commit` les accepte toujours : chemin en NFC, mot-clé
//! qui est un atome IMAP, identifiant de dossier lisible ; une valeur hors de ces formes est
//! écartée (le dossier par défaut s'applique, RFC 5228 §4.1), jamais transmise telle quelle.

use lyxal_mail_proto::sieve::{Action, MessageRef, Outcome};
use unicode_normalization::UnicodeNormalization;

use crate::models::{DeliveryTarget, SpecialUse};

/// Dossiers de remise au plus par message (`fn::mail_delivery_commit`).
pub(crate) const MAX_TARGETS: usize = 8;
/// Mots-clés au plus par dossier de remise.
const MAX_KEYWORDS: usize = 100;
/// Taille au plus d'un mot-clé, en octets.
const MAX_KEYWORD_BYTES: usize = 255;
/// Taille au plus d'un chemin de dossier, en caractères.
const MAX_PATH_CHARS: usize = 1_024;
/// Taille au plus d'un identifiant de dossier (`:mailboxid`).
const MAX_ID_BYTES: usize = 64;
/// Taille au plus de la raison d'un refus rendue à l'expéditeur.
pub(crate) const MAX_REASON: usize = 200;

/// Message produit par le script et à envoyer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum SendKind {
    /// Redirection (`redirect`) vers une adresse.
    Redirect {
        /// Adresse de destination.
        address: String,
    },
    /// Réponse d'absence (`vacation`) à l'expéditeur de l'enveloppe.
    Vacation {
        /// Destinataire.
        to: String,
    },
}

/// Envoi décidé par le script, avec son rang dans les actions (clé d'idempotence).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PlannedSend {
    /// Rang de l'action dans l'issue.
    pub rank: usize,
    /// Nature et destinataire.
    pub kind: SendKind,
    /// Message envoyé.
    pub message: MessageRef,
}

/// Remise d'un compte décidée par son script.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct FilterPlan {
    /// Dossiers de remise par message : message reçu (`Original`), ou message produit (modifié
    /// par `editheader`, copie `:fcc` d'une réponse d'absence).
    pub deliveries: Vec<(MessageRef, Vec<DeliveryTarget>)>,
    /// `discard` exécuté.
    pub discard: bool,
    /// Refus (`reject`, `ereject`) : raison assainie (ASCII imprimable, 200 caractères).
    pub reject: Option<String>,
    /// Redirections et réponses d'absence, dans l'ordre.
    pub sends: Vec<PlannedSend>,
}

/// Dossier par défaut de la réception : « Junk » en quarantaine DMARC, sinon boîte de réception.
pub(crate) fn default_target(junk: bool) -> DeliveryTarget {
    DeliveryTarget::special_use(if junk {
        SpecialUse::Junk
    } else {
        SpecialUse::Inbox
    })
}

impl FilterPlan {
    /// Remise décidée par l'issue d'un script. `junk` : dossier de la garde implicite « Junk »
    /// (quarantaine DMARC, ou verdict de l'anti-spam) ; `quarantine` : quarantaine DMARC, qui
    /// s'impose aussi à une garde explicite. Une garde explicite (`keep`) range en boîte de
    /// réception un message que seul l'anti-spam juge indésirable : le choix de l'utilisateur
    /// l'emporte (plan du lot 11, §4.3), comme `fileinto "INBOX"`.
    pub(crate) fn from_outcome(outcome: &Outcome, quarantine: bool, junk: bool) -> Self {
        let mut plan = Self::default();
        for (rank, action) in outcome.actions.iter().enumerate() {
            match action {
                Action::Keep {
                    flags,
                    message,
                    explicit,
                } => {
                    let mut target = default_target(if *explicit { quarantine } else { junk });
                    apply_flags(&mut target, flags);
                    plan.push(*message, target);
                }
                Action::FileInto {
                    mailbox,
                    mailbox_id,
                    special_use,
                    create,
                    flags,
                    message,
                } => {
                    let mut target = file_target(
                        mailbox,
                        mailbox_id.as_deref(),
                        special_use.as_deref(),
                        *create,
                    );
                    apply_flags(&mut target, flags);
                    plan.push(*message, target);
                }
                Action::Discard => plan.discard = true,
                Action::Reject { reason, .. } => plan.reject = Some(sanitize_reason(reason)),
                Action::Redirect { address, message } => plan.sends.push(PlannedSend {
                    rank,
                    kind: SendKind::Redirect {
                        address: address.clone(),
                    },
                    message: *message,
                }),
                Action::Vacation { to, message } => plan.sends.push(PlannedSend {
                    rank,
                    kind: SendKind::Vacation { to: to.clone() },
                    message: *message,
                }),
            }
        }
        plan
    }

    fn push(&mut self, message: MessageRef, target: DeliveryTarget) {
        match self
            .deliveries
            .iter_mut()
            .find(|(known, _)| *known == message)
        {
            Some((_, targets)) => {
                if targets.len() < MAX_TARGETS {
                    targets.push(target);
                }
            }
            None => self.deliveries.push((message, vec![target])),
        }
    }

    /// Dossiers de remise d'un message (vide : aucun).
    pub(crate) fn targets(&self, message: MessageRef) -> &[DeliveryTarget] {
        self.deliveries
            .iter()
            .find(|(known, _)| *known == message)
            .map_or(&[], |(_, targets)| targets.as_slice())
    }

    /// Vrai si `message` est la copie `:fcc` d'une réponse d'absence (message annexe, pas le
    /// message reçu).
    pub(crate) fn is_fcc(&self, message: MessageRef) -> bool {
        self.sends
            .iter()
            .any(|send| send.message == message && matches!(send.kind, SendKind::Vacation { .. }))
    }

    /// Remise du message reçu dans `targets`, sans script.
    pub(crate) fn filed(targets: Vec<DeliveryTarget>) -> Self {
        Self {
            deliveries: vec![(MessageRef::Original, targets)],
            ..Self::default()
        }
    }

    /// Dossiers du message reçu (tel quel, ou modifié par `editheader`) ; les copies `:fcc` des
    /// réponses d'absence ne comptent pas.
    pub(crate) fn received_targets(&self) -> impl Iterator<Item = &DeliveryTarget> {
        self.deliveries
            .iter()
            .filter(|(message, _)| !self.is_fcc(*message))
            .flat_map(|(_, targets)| targets)
    }

    /// Vrai si le message reçu est rangé quelque part.
    pub(crate) fn files_received(&self) -> bool {
        self.received_targets().next().is_some()
    }

    /// Garde implicite rétablie (RFC 5228 §2.10.6) après une redirection non faite qui l'avait
    /// annulée : message reçu rangé nulle part (une copie `:fcc` ne le remplace pas), ni abandon
    /// ni refus.
    pub(crate) fn restore_keep(&mut self, junk: bool) {
        if !self.files_received() && !self.discard && self.reject.is_none() {
            self.push(MessageRef::Original, default_target(junk));
        }
    }

    /// Retire les dossiers d'un message produit (copie `:fcc` d'une réponse d'absence non
    /// envoyée).
    pub(crate) fn drop_message(&mut self, message: MessageRef) {
        self.deliveries.retain(|(known, _)| *known != message);
    }
}

/// Raison d'un refus rendue à l'expéditeur : ASCII imprimable (tout autre caractère, fins de
/// ligne comprises, devient une espace), 200 caractères au plus, espaces de bord retirées.
pub(crate) fn sanitize_reason(reason: &str) -> String {
    let text: String = reason
        .chars()
        .map(|c| if (' '..='~').contains(&c) { c } else { ' ' })
        .take(MAX_REASON)
        .collect();
    let text = text.trim();
    if text.is_empty() {
        "Message rejected".to_string()
    } else {
        text.to_string()
    }
}

/// Rôle SPECIAL-USE d'un dossier nommé par un script (`\Junk`, `junk`), s'il est connu.
fn role(name: &str) -> Option<SpecialUse> {
    match name.trim_start_matches('\\').to_ascii_lowercase().as_str() {
        "inbox" => Some(SpecialUse::Inbox),
        "drafts" => Some(SpecialUse::Drafts),
        "sent" => Some(SpecialUse::Sent),
        "junk" => Some(SpecialUse::Junk),
        "trash" => Some(SpecialUse::Trash),
        "archive" => Some(SpecialUse::Archive),
        _ => None,
    }
}

/// Dossier d'un `fileinto` (ou d'un `:fcc`) : identifiant, rôle, puis chemin ; rien de
/// lisible : boîte de réception.
fn file_target(
    mailbox: &str,
    mailbox_id: Option<&str>,
    special_use: Option<&str>,
    create: bool,
) -> DeliveryTarget {
    let mut target = DeliveryTarget::default();
    if let Some(id) = mailbox_id.filter(|id| {
        !id.is_empty()
            && id.len() <= MAX_ID_BYTES
            && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
    }) {
        target.mailbox = Some(format!("mail_mailbox:{id}"));
    }
    target.special_use = special_use.and_then(role);
    let path: String = mailbox.nfc().collect();
    if path.eq_ignore_ascii_case("inbox") {
        target.special_use.get_or_insert(SpecialUse::Inbox);
    } else if !path.is_empty()
        && path.chars().count() <= MAX_PATH_CHARS
        && !path.chars().any(char::is_control)
    {
        target.path = Some(path);
        target.create = create;
    }
    if target.mailbox.is_none() && target.special_use.is_none() && target.path.is_none() {
        target.special_use = Some(SpecialUse::Inbox);
    }
    target
}

/// Atome IMAP (RFC 9051 §9, `atom` sans les caractères spéciaux).
fn is_atom(keyword: &str) -> bool {
    !keyword.is_empty()
        && keyword.len() <= MAX_KEYWORD_BYTES
        && keyword.bytes().all(|b| {
            (0x21..0x7f).contains(&b)
                && !matches!(b, b'(' | b')' | b'{' | b'%' | b'*' | b'"' | b'\\' | b']')
        })
}

/// Drapeaux d'`imap4flags` (RFC 5232) : drapeaux système connus, mots-clés qui sont des atomes ;
/// le reste (`\Recent`, drapeau inconnu, mot-clé illisible) est écarté.
fn apply_flags(target: &mut DeliveryTarget, flags: &[String]) {
    for flag in flags {
        match flag.to_ascii_lowercase().as_str() {
            "\\seen" => target.seen = true,
            "\\answered" => target.answered = true,
            "\\flagged" => target.flagged = true,
            "\\deleted" => target.deleted = true,
            "\\draft" => target.draft = true,
            system if system.starts_with('\\') => {}
            _ => {
                if is_atom(flag)
                    && target.keywords.len() < MAX_KEYWORDS
                    && !target
                        .keywords
                        .iter()
                        .any(|known| known.eq_ignore_ascii_case(flag))
                {
                    target.keywords.push(flag.clone());
                }
            }
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    fn outcome(actions: Vec<Action>) -> Outcome {
        Outcome {
            actions,
            messages: Vec::new(),
            error: None,
            instructions: 0,
        }
    }

    #[test]
    fn fileinto_targets_are_shaped_for_the_commit() {
        let plan = FilterPlan::from_outcome(
            &outcome(vec![
                Action::FileInto {
                    mailbox: "Projets/Cafe\u{301}".into(),
                    mailbox_id: None,
                    special_use: None,
                    create: true,
                    flags: vec!["\\Seen".into(), "$Label1".into(), "bad flag".into()],
                    message: MessageRef::Original,
                },
                Action::FileInto {
                    mailbox: "Ailleurs".into(),
                    mailbox_id: Some("m0192ab".into()),
                    special_use: Some("\\Junk".into()),
                    create: false,
                    flags: vec!["\\Recent".into(), "\\Flagged".into()],
                    message: MessageRef::Original,
                },
                Action::FileInto {
                    mailbox: "INBOX".into(),
                    mailbox_id: Some("bad id".into()),
                    special_use: None,
                    create: true,
                    flags: Vec::new(),
                    message: MessageRef::Original,
                },
            ]),
            false,
            false,
        );
        let targets = plan.targets(MessageRef::Original);
        assert_eq!(targets.len(), 3);
        assert_eq!(targets[0].path.as_deref(), Some("Projets/Café"));
        assert!(targets[0].create && targets[0].seen);
        assert_eq!(targets[0].keywords, vec!["$Label1".to_string()]);
        assert_eq!(targets[1].mailbox.as_deref(), Some("mail_mailbox:m0192ab"));
        assert_eq!(targets[1].special_use, Some(SpecialUse::Junk));
        assert!(targets[1].flagged && !targets[1].seen);
        assert_eq!(targets[2].special_use, Some(SpecialUse::Inbox));
        assert_eq!(targets[2].mailbox, None);
        assert_eq!(targets[2].path, None);
    }

    #[test]
    fn keep_follows_the_quarantine_and_produced_messages_are_apart() {
        let plan = FilterPlan::from_outcome(
            &outcome(vec![
                Action::Keep {
                    flags: Vec::new(),
                    message: MessageRef::Produced(0),
                    explicit: false,
                },
                Action::Redirect {
                    address: "a@b.test".into(),
                    message: MessageRef::Original,
                },
            ]),
            true,
            true,
        );
        assert!(plan.targets(MessageRef::Original).is_empty());
        assert_eq!(
            plan.targets(MessageRef::Produced(0))[0].special_use,
            Some(SpecialUse::Junk)
        );
        assert_eq!(plan.sends.len(), 1);
        assert_eq!(plan.sends[0].rank, 1);
    }

    #[test]
    fn an_explicit_keep_wins_over_the_spam_verdict_but_not_over_the_quarantine() {
        let keep = |explicit| {
            outcome(vec![Action::Keep {
                flags: Vec::new(),
                message: MessageRef::Original,
                explicit,
            }])
        };
        let folder = |plan: FilterPlan| plan.targets(MessageRef::Original)[0].special_use;
        // Indésirable pour l'anti-spam seulement : la garde implicite suit le verdict, la
        // garde explicite range en boîte de réception
        assert_eq!(
            folder(FilterPlan::from_outcome(&keep(false), false, true)),
            Some(SpecialUse::Junk)
        );
        assert_eq!(
            folder(FilterPlan::from_outcome(&keep(true), false, true)),
            Some(SpecialUse::Inbox)
        );
        // Quarantaine DMARC : même une garde explicite reste en « Junk »
        assert_eq!(
            folder(FilterPlan::from_outcome(&keep(true), true, true)),
            Some(SpecialUse::Junk)
        );
    }

    #[test]
    fn the_implicit_keep_comes_back_unless_discarded_or_rejected() {
        let mut plan = FilterPlan::from_outcome(
            &outcome(vec![Action::Redirect {
                address: "a@b.test".into(),
                message: MessageRef::Original,
            }]),
            false,
            false,
        );
        assert!(!plan.files_received());
        plan.restore_keep(false);
        assert_eq!(
            plan.targets(MessageRef::Original)[0].special_use,
            Some(SpecialUse::Inbox)
        );
        let mut discarded = FilterPlan::from_outcome(&outcome(vec![Action::Discard]), false, false);
        discarded.restore_keep(false);
        assert!(!discarded.files_received());
    }

    #[test]
    fn a_vacation_copy_does_not_stand_for_the_received_message() {
        // `vacation :fcc "Sent"` puis `redirect` extérieur refusé : la copie de la réponse est
        // rangée, le message reçu doit retrouver la garde implicite
        let mut plan = FilterPlan::from_outcome(
            &outcome(vec![
                Action::FileInto {
                    mailbox: "Sent".into(),
                    mailbox_id: None,
                    special_use: None,
                    create: false,
                    flags: Vec::new(),
                    message: MessageRef::Produced(0),
                },
                Action::Vacation {
                    to: "paul@ailleurs.test".into(),
                    message: MessageRef::Produced(0),
                },
                Action::Redirect {
                    address: "ami@ailleurs.test".into(),
                    message: MessageRef::Original,
                },
            ]),
            false,
            false,
        );
        assert!(plan.is_fcc(MessageRef::Produced(0)));
        assert!(!plan.is_fcc(MessageRef::Original));
        assert!(!plan.files_received());
        plan.restore_keep(false);
        assert_eq!(
            plan.targets(MessageRef::Original)[0].special_use,
            Some(SpecialUse::Inbox)
        );
        assert_eq!(plan.targets(MessageRef::Produced(0)).len(), 1);
        // Message modifié par `editheader` et rangé : c'est le message reçu, pas de garde en plus
        let mut edited = FilterPlan::from_outcome(
            &outcome(vec![
                Action::Keep {
                    flags: Vec::new(),
                    message: MessageRef::Produced(0),
                    explicit: false,
                },
                Action::Redirect {
                    address: "ami@ailleurs.test".into(),
                    message: MessageRef::Produced(0),
                },
            ]),
            false,
            false,
        );
        assert!(edited.files_received());
        edited.restore_keep(false);
        assert!(edited.targets(MessageRef::Original).is_empty());
    }

    #[test]
    fn targets_are_capped_and_reasons_sanitized() {
        let actions = (0..12)
            .map(|i| Action::FileInto {
                mailbox: format!("D{i}"),
                mailbox_id: None,
                special_use: None,
                create: false,
                flags: Vec::new(),
                message: MessageRef::Original,
            })
            .chain([Action::Reject {
                extended: true,
                reason: "Non merci\r\nBcc: x@y.test é".into(),
            }])
            .collect();
        let plan = FilterPlan::from_outcome(&outcome(actions), false, false);
        assert_eq!(plan.targets(MessageRef::Original).len(), MAX_TARGETS);
        assert_eq!(plan.reject.as_deref(), Some("Non merci  Bcc: x@y.test"));
        assert_eq!(sanitize_reason("\r\n"), "Message rejected");
        assert_eq!(sanitize_reason(&"x".repeat(500)).len(), MAX_REASON);
    }
}
