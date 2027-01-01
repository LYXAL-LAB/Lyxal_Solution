// SPDX-License-Identifier: AGPL-3.0-only

//! Commun aux méthodes qui écrivent (RFC 8620 §5.3) : états d'avant et d'après, échéance, et
//! refus de la base traduits en erreurs d'objet.
//!
//! Chaque objet a sa transaction. `ifInState` est comparé dans celle de la première écriture ; si
//! une écriture étrangère passe ensuite entre deux objets, `oldState` est `null` : le client relit
//! les changements au lieu de sauter à `newState`.

use std::future::Future;
use std::time::Duration;

use lyxal_jmap::error::{MethodError, MethodErrorKind, SetError};
use lyxal_jmap::method::SetResponse;
use lyxal_jmap::types::Id;
use lyxal_mail_proto::jmap::mail::email::TOO_MANY_KEYWORDS;
use lyxal_mail_proto::jmap::mail::identity::FORBIDDEN_FROM;
use lyxal_mail_proto::jmap::mail::mailbox::{MAILBOX_HAS_CHILD, MAILBOX_HAS_EMAIL};
use lyxal_mail_proto::jmap::mail::sieve::{INVALID_SIEVE, SIEVE_IS_ACTIVE};
use lyxal_mail_proto::jmap::mail::submission::CANNOT_UNSEND;
use lyxal_surreal::LyxalSurrealError;
use tokio::time::Instant;

use super::{method_error, state, MailScope};
use crate::error::MailError;
use crate::ingest::CONFLICT_REPLAY;
use crate::models::{JmapStates, SyncPoint};
use lyxal_jmap::service::Call;

/// Durée après laquelle aucun objet n'est commencé : la réponse part avant la fin du délai de la
/// méthode.
pub(super) const TIME_TO_START: Duration = Duration::from_secs(20);

/// Échec d'un objet, ou de toute la méthode.
pub(super) enum Failure {
    /// Objet refusé.
    Object(SetError),
    /// Objet refusé à cause d'un autre, qui peut changer dans le même appel.
    Conflict(SetError),
    /// Dossier inconnu : selon la méthode, l'objet lui-même ou une de ses propriétés.
    NoMailbox,
    /// Méthode arrêtée.
    Method(MethodError),
}

impl From<SetError> for Failure {
    fn from(error: SetError) -> Self {
        Self::Object(error)
    }
}

impl From<MethodError> for Failure {
    fn from(error: MethodError) -> Self {
        Self::Method(error)
    }
}

impl Failure {
    /// Refus de l'objet, ou erreur qui arrête la méthode.
    pub(super) fn object(self) -> Result<SetError, MethodError> {
        match self {
            Self::Object(error) | Self::Conflict(error) => Ok(error),
            Self::NoMailbox => Ok(SetError::invalid_properties(["mailboxIds"])),
            Self::Method(error) => Err(error),
        }
    }
}

/// Peut réussir plus tard sans rien changer.
pub(super) fn try_later() -> SetError {
    SetError::new(SetError::RATE_LIMIT).describe("Try again later.")
}

/// Type d'objet écrit.
#[derive(Clone, Copy)]
pub(super) enum Written {
    Mailbox,
    Email,
    Identity,
    Submission,
    Vacation,
    Sieve,
}

impl Written {
    fn state(self, states: JmapStates) -> i64 {
        match self {
            Self::Mailbox => states.mailbox,
            Self::Email => states.email,
            Self::Identity => states.identity,
            Self::Submission => states.submission,
            Self::Vacation => states.vacation,
            Self::Sieve => states.sieve,
        }
    }
}

/// États d'une méthode qui écrit.
pub(super) struct Writer<'s> {
    scope: &'s MailScope,
    written: Written,
    /// `ifInState`, jusqu'à la première écriture.
    expected: Option<i64>,
    /// États avant la première écriture et après la dernière.
    states: Option<(i64, i64)>,
    /// Une écriture étrangère est passée entre deux objets.
    interleaved: bool,
    until: Instant,
}

impl<'s> Writer<'s> {
    /// Compare `ifInState` à l'état courant.
    ///
    /// # Errors
    ///
    /// `stateMismatch`, ou service indisponible.
    pub(super) async fn open(
        scope: &'s MailScope,
        written: Written,
        if_in_state: Option<&str>,
    ) -> Result<Self, MethodError> {
        let mut writer = Self {
            scope,
            written,
            expected: None,
            states: None,
            interleaved: false,
            until: Instant::now() + TIME_TO_START,
        };
        if let Some(text) = if_in_state {
            // L'état d'une page de `/changes` n'est pas un état entier : il ne convient jamais
            let expected = state::read(text).filter(|point| point.state == point.base);
            let current = writer.current().await?;
            if expected.is_none_or(|expected| expected.state != current) {
                return Err(MethodErrorKind::StateMismatch.into());
            }
            writer.expected = Some(current);
        }
        Ok(writer)
    }

    async fn current(&self) -> Result<i64, MethodError> {
        let read = self.scope.mail.store.jmap_states(self.scope.grant.scope());
        Ok(self.written.state(read.await.map_err(method_error)?))
    }

    /// État exigé de la prochaine écriture.
    pub(super) fn if_state(&self) -> Option<i64> {
        self.expected
    }

    /// Vrai quand il est trop tard pour commencer un objet.
    pub(super) fn is_late(&self) -> bool {
        Instant::now() >= self.until
    }

    /// Note une écriture faite.
    pub(super) fn note(&mut self, old: i64, new: i64) {
        self.expected = None;
        self.states = Some(match self.states {
            Some((first, last)) => {
                self.interleaved |= last != old;
                (first, new)
            }
            None => (old, new),
        });
    }

    /// Note une écriture faite dont les états sont inconnus : le client relira les changements.
    pub(super) fn note_unknown(&mut self) {
        self.expected = None;
        self.interleaved = true;
    }

    /// `oldState` et `newState`.
    pub(super) async fn states(&self) -> Result<(Option<String>, String), MethodError> {
        let write = |state| state::write(SyncPoint::at(state));
        let (first, last) = match self.states {
            Some(states) => states,
            None => {
                let current = self.current().await?;
                (current, current)
            }
        };
        Ok(((!self.interleaved).then(|| write(first)), write(last)))
    }

    /// Finit une réponse `/set`.
    pub(super) async fn finish(&self, response: &mut SetResponse) -> Result<(), MethodError> {
        let (old, new) = self.states().await?;
        response.account_id = Some(self.scope.id.clone());
        response.old_state = Some(old);
        response.new_state = Some(new);
        Ok(())
    }
}

/// Exécute une écriture. Annulée par un conflit, elle est rejouée ; son issue inconnue arrête la
/// méthode, dont l'échec est alors partiel.
///
/// # Errors
///
/// Refus de l'objet, ou erreur de toute la méthode.
pub(super) async fn write<T, F>(
    call: &mut Call<'_>,
    attempt: impl FnMut() -> F,
) -> Result<T, Failure>
where
    F: Future<Output = Result<T, LyxalSurrealError>>,
{
    let wrote = std::mem::replace(&mut call.wrote, true);
    let error = match CONFLICT_REPLAY.run(attempt).await {
        Ok(done) => return Ok(done),
        Err(error) => error,
    };
    let conflict = error.is_transient_conflict();
    let error = MailError::from(error);
    if conflict {
        call.wrote = wrote;
        return Err(try_later().into());
    }
    if !error.is_business() {
        return Err(method_error(error).into());
    }
    call.wrote = wrote;
    Err(refusal(error))
}

/// Refus d'une écriture qui n'a pas eu lieu : la seule table.
pub(super) fn refusal(error: MailError) -> Failure {
    let code = error.code();
    let named = |name: &str| SetError::invalid_properties([name]);
    Failure::Object(match code.as_str() {
        "MAIL_MAILBOX_EXISTS" => return Failure::Conflict(named("name")),
        "MAIL_MAILBOX_ROLE_TAKEN" => return Failure::Conflict(named("role")),
        "MAIL_MAILBOX_HAS_CHILDREN" => {
            return Failure::Conflict(SetError::new(MAILBOX_HAS_CHILD));
        }
        "MAIL_MAILBOX_NOT_EMPTY" => SetError::new(MAILBOX_HAS_EMAIL),
        "MAIL_MAILBOX_PROTECTED" => SetError::new(SetError::FORBIDDEN),
        "MAIL_MAILBOX_NOT_FOUND" => return Failure::NoMailbox,
        "MAIL_KEYWORD_LIMIT" => SetError::new(TOO_MANY_KEYWORDS),
        "MAIL_QUOTA_EXCEEDED" | "MAIL_UPLOAD_QUOTA_EXCEEDED" | "MAIL_MAILBOX_LIMIT" => {
            SetError::new(SetError::OVER_QUOTA)
        }
        "MAIL_MESSAGE_TOO_LARGE" => SetError::new(SetError::TOO_LARGE),
        "MAIL_SENDER_FORBIDDEN" => SetError::new(FORBIDDEN_FROM),
        "MAIL_IDENTITY_NOT_FOUND" | "MAIL_SUBMISSION_NOT_FOUND" => {
            SetError::new(SetError::NOT_FOUND)
        }
        "MAIL_IDENTITY_LIMIT_REACHED" => SetError::new(SetError::OVER_QUOTA),
        "MAIL_IDENTITY_PROTECTED" => SetError::new(SetError::FORBIDDEN),
        "MAIL_SIEVE_SCRIPT_NOT_FOUND" => SetError::new(SetError::NOT_FOUND),
        "MAIL_SIEVE_NAME_INVALID" => named("name"),
        "MAIL_SIEVE_SCRIPT_EXISTS" => {
            let existing = error.detail("script").and_then(|script| script.as_str());
            match existing.and_then(Id::new) {
                Some(existing) => SetError::already_exists(&existing),
                None => return Failure::Method(super::unreadable("script existant")),
            }
        }
        "MAIL_SIEVE_SCRIPT_TOO_LARGE" => SetError::new(SetError::TOO_LARGE),
        "MAIL_SIEVE_SCRIPT_LIMIT" | "MAIL_SIEVE_SPACE_EXCEEDED" => {
            SetError::new(SetError::OVER_QUOTA)
        }
        "MAIL_SIEVE_SCRIPT_ACTIVE" => SetError::new(SIEVE_IS_ACTIVE),
        "MAIL_SIEVE_SCRIPT_INVALID" => {
            SetError::new(INVALID_SIEVE).describe("The script no longer compiles.")
        }
        "MAIL_PUSH_NOT_FOUND" => SetError::new(SetError::NOT_FOUND),
        "MAIL_PUSH_VERIFICATION_INVALID" => named("verificationCode"),
        "MAIL_PUSH_LIMIT_REACHED" => SetError::new(SetError::OVER_QUOTA),
        "MAIL_PUSH_RATE_LIMITED" => try_later(),
        "MAIL_SUBMISSION_NOT_CANCELABLE" => SetError::new(CANNOT_UNSEND),
        "MAIL_INVALID_PARAMETERS" => {
            let fields = error.invalid_fields();
            let names = fields.iter().filter_map(|(field, _)| property(field));
            let names: Vec<&str> = names.collect();
            if names.is_empty() {
                return Failure::Method(method_error(error));
            }
            let refused = SetError::invalid_properties(names);
            if fields
                .iter()
                .any(|(_, codes)| codes.iter().any(|code| code == "cycle"))
            {
                return Failure::Conflict(refused);
            }
            refused
        }
        _ if error.is_retryable() => {
            tracing::warn!(code = %code, "JMAP : écriture remise à plus tard");
            try_later()
        }
        _ => return Failure::Method(method_error(error)),
    })
}

/// Propriété JMAP d'un paramètre refusé ; `None` : une faute du serveur.
fn property(field: &str) -> Option<&'static str> {
    Some(match field {
        "name" => "name",
        "parent" => "parentId",
        "role" => "role",
        "sort_order" => "sortOrder",
        "address" => "email",
        "reply_to" => "replyTo",
        "bcc" => "bcc",
        "text_signature" => "textSignature",
        "html_signature" => "htmlSignature",
        "enabled" => "isEnabled",
        "from_date" => "fromDate",
        "to_date" => "toDate",
        "subject" => "subject",
        "text_body" => "textBody",
        "html_body" => "htmlBody",
        "content" => "blobId",
        "device_client_id" => "deviceClientId",
        "expires" => "expires",
        "types" => "types",
        "code" => "verificationCode",
        "add" | "remove" | "replace" | "keywords" => "keywords",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    fn refused(code: &str, retryable: bool) -> Failure {
        refusal(MailError::Refused {
            code: code.into(),
            retryable,
        })
    }

    #[test]
    fn each_refusal_has_its_kind() {
        for (code, retryable, kind) in [
            ("MAIL_MAILBOX_EXISTS", false, "invalidProperties"),
            ("MAIL_MAILBOX_HAS_CHILDREN", false, "mailboxHasChild"),
            ("MAIL_MAILBOX_NOT_EMPTY", false, "mailboxHasEmail"),
            ("MAIL_MAILBOX_PROTECTED", false, "forbidden"),
            ("MAIL_KEYWORD_LIMIT", false, "tooManyKeywords"),
            ("MAIL_QUOTA_EXCEEDED", false, "overQuota"),
            ("MAIL_MESSAGE_TOO_LARGE", false, "tooLarge"),
            ("MAIL_CONTENT_UNAVAILABLE", true, "rateLimit"),
            ("MAIL_IDENTITY_NOT_FOUND", false, "notFound"),
            ("MAIL_IDENTITY_LIMIT_REACHED", false, "overQuota"),
            ("MAIL_IDENTITY_PROTECTED", false, "forbidden"),
            ("MAIL_SENDER_FORBIDDEN", false, "forbiddenFrom"),
            ("MAIL_SUBMISSION_NOT_CANCELABLE", false, "cannotUnsend"),
            ("MAIL_SIEVE_SCRIPT_NOT_FOUND", false, "notFound"),
            ("MAIL_SIEVE_NAME_INVALID", false, "invalidProperties"),
            ("MAIL_SIEVE_SCRIPT_TOO_LARGE", false, "tooLarge"),
            ("MAIL_SIEVE_SCRIPT_LIMIT", false, "overQuota"),
            ("MAIL_SIEVE_SPACE_EXCEEDED", false, "overQuota"),
            ("MAIL_SIEVE_SCRIPT_ACTIVE", false, "sieveIsActive"),
            ("MAIL_SIEVE_SCRIPT_INVALID", false, "invalidSieve"),
        ] {
            let error = refused(code, retryable).object().unwrap();
            assert_eq!(error.kind(), kind, "{code}");
        }
        // Un nom pris, un enfant ou un cycle : un autre objet du même appel peut les lever
        assert!(matches!(
            refused("MAIL_MAILBOX_EXISTS", false),
            Failure::Conflict(_)
        ));
        for (code, kind) in [
            ("MAIL_STATE_MISMATCH", MethodErrorKind::StateMismatch),
            ("MAIL_ACCOUNT_DISABLED", MethodErrorKind::AccountReadOnly),
            ("MAIL_WRITE_FORBIDDEN", MethodErrorKind::ServerFail),
        ] {
            let error = refused(code, false).object().unwrap_err();
            assert_eq!(error.kind, kind, "{code}");
        }
    }
}
