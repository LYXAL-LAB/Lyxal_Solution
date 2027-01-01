// SPDX-License-Identifier: AGPL-3.0-only

//! Correspondance des erreurs du courrier vers les réponses IMAP (plan du lot 8, §16.4).
//! Le texte rendu au logiciel est fixe : jamais le message de la master data ni une donnée.
//! Tout code sans correspondance rend `NO [SERVERBUG]` et est compté (aucune erreur
//! silencieuse).

use lyxal_mail_proto::imap::{ResponseCode, StatusResponse};

use crate::error::MailError;

/// Contexte d'une erreur : un dossier absent est `NONEXISTENT` pour le dossier visé, `TRYCREATE`
/// pour la cible d'un `COPY`, d'un `MOVE` ou d'un `APPEND`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ErrorContext {
    /// Dossier visé par la commande, ou message.
    Mailbox,
    /// Dossier cible d'un `COPY`, `MOVE` ou `APPEND`.
    Target,
    /// Nom de dossier reçu (`CREATE`, `RENAME`, `SUBSCRIBE`) : paramètre refusé → `CANNOT`.
    Name,
}

/// Réponse traduite, et vrai si le code n'avait aucune correspondance (à compter).
pub(crate) struct Translated {
    pub(crate) response: StatusResponse,
    pub(crate) unexpected: bool,
}

/// Réponse IMAP d'un code d'erreur.
pub(crate) fn response_for_code(code: &str, context: ErrorContext) -> Translated {
    let no = |code: ResponseCode, text: &'static str| Translated {
        response: StatusResponse::no(text).with_code(code),
        unexpected: false,
    };
    match code {
        "MAIL_MAILBOX_NOT_FOUND" if context == ErrorContext::Target => {
            no(ResponseCode::TryCreate, "Target mailbox does not exist.")
        }
        "MAIL_MAILBOX_NOT_FOUND" => no(ResponseCode::NonExistent, "Mailbox does not exist."),
        "MAIL_MAILBOX_EXISTS" => no(ResponseCode::AlreadyExists, "Mailbox already exists."),
        "MAIL_MAILBOX_HAS_CHILDREN" => no(ResponseCode::HasChildren, "Mailbox has children."),
        "MAIL_MAILBOX_PROTECTED" => no(ResponseCode::Cannot, "Operation not permitted."),
        "MAIL_MAILBOX_ROLE_TAKEN" => no(ResponseCode::UseAttr, "Special-use already taken."),
        "MAIL_MAILBOX_LIMIT"
        | "MAIL_KEYWORD_LIMIT"
        | "MAIL_MAILBOX_UID_EXHAUSTED"
        | "MAIL_MESSAGE_BATCH_TOO_LARGE"
        | "MAIL_MAILBOX_TOO_LARGE"
        | "MAIL_SUBSCRIPTION_LIMIT"
        | "MAIL_SEARCH_LIMIT" => no(ResponseCode::Limit, "Limit exceeded."),
        "MAIL_QUOTA_EXCEEDED" | "STORAGE_QUOTA_EXCEEDED" => {
            no(ResponseCode::OverQuota, "Quota exceeded.")
        }
        "MAIL_MESSAGE_TOO_LARGE" => no(ResponseCode::TooBig, "Message too large."),
        "MAIL_MESSAGE_MALFORMED" => no(ResponseCode::Parse, "Message could not be parsed."),
        "MAIL_PERMISSION_DENIED" | "MAIL_WRITE_FORBIDDEN" => {
            no(ResponseCode::NoPerm, "Permission denied.")
        }
        "MAIL_MESSAGE_NOT_FOUND" => no(ResponseCode::ExpungeIssued, "Message was expunged."),
        "MAIL_CONTENT_UNAVAILABLE"
        | "MAIL_ACCOUNT_DISABLED"
        | "MAIL_ACCOUNT_DELETING"
        | "MAIL_ACCOUNT_NOT_FOUND"
        | "MAIL_CONTENT_NOT_FOUND" => no(ResponseCode::Unavailable, "Temporarily unavailable."),
        "MAIL_INVALID_PARAMETERS" if context == ErrorContext::Name => {
            no(ResponseCode::Cannot, "Invalid mailbox name.")
        }
        "MAIL_INVALID_PARAMETERS" => Translated {
            response: StatusResponse::bad("Invalid arguments."),
            unexpected: false,
        },
        _ => Translated {
            response: StatusResponse::no("Internal server error.")
                .with_code(ResponseCode::ServerBug),
            unexpected: true,
        },
    }
}

/// Réponse IMAP d'une erreur d'un service : une panne qui peut passer (base, stockage, clés)
/// rend `NO [UNAVAILABLE]`.
pub(crate) fn response_for(error: &MailError, context: ErrorContext) -> Translated {
    if !error.is_business() && error.is_retryable() {
        let conflict = matches!(error, MailError::Surreal(base) if base.is_transient_conflict());
        tracing::warn!(code = %error.code(), conflict, "IMAP : commande remise à plus tard");
        return Translated {
            response: StatusResponse::no("Temporarily unavailable.")
                .with_code(ResponseCode::Unavailable),
            unexpected: false,
        };
    }
    response_for_code(&error.code(), context)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn code(name: &str, context: ErrorContext) -> Option<ResponseCode> {
        response_for_code(name, context).response.code
    }

    #[test]
    fn every_mapped_code_has_its_response() {
        let cases = [
            ("MAIL_MAILBOX_NOT_FOUND", Some(ResponseCode::NonExistent)),
            ("MAIL_MAILBOX_EXISTS", Some(ResponseCode::AlreadyExists)),
            ("MAIL_MAILBOX_HAS_CHILDREN", Some(ResponseCode::HasChildren)),
            ("MAIL_MAILBOX_PROTECTED", Some(ResponseCode::Cannot)),
            ("MAIL_MAILBOX_ROLE_TAKEN", Some(ResponseCode::UseAttr)),
            ("MAIL_MAILBOX_LIMIT", Some(ResponseCode::Limit)),
            ("MAIL_KEYWORD_LIMIT", Some(ResponseCode::Limit)),
            ("MAIL_MAILBOX_UID_EXHAUSTED", Some(ResponseCode::Limit)),
            ("MAIL_MESSAGE_BATCH_TOO_LARGE", Some(ResponseCode::Limit)),
            ("MAIL_SUBSCRIPTION_LIMIT", Some(ResponseCode::Limit)),
            ("MAIL_QUOTA_EXCEEDED", Some(ResponseCode::OverQuota)),
            ("STORAGE_QUOTA_EXCEEDED", Some(ResponseCode::OverQuota)),
            ("MAIL_MESSAGE_TOO_LARGE", Some(ResponseCode::TooBig)),
            ("MAIL_MESSAGE_MALFORMED", Some(ResponseCode::Parse)),
            ("MAIL_PERMISSION_DENIED", Some(ResponseCode::NoPerm)),
            ("MAIL_WRITE_FORBIDDEN", Some(ResponseCode::NoPerm)),
            ("MAIL_CONTENT_UNAVAILABLE", Some(ResponseCode::Unavailable)),
            ("MAIL_ACCOUNT_DISABLED", Some(ResponseCode::Unavailable)),
            ("MAIL_ACCOUNT_DELETING", Some(ResponseCode::Unavailable)),
            ("MAIL_MESSAGE_NOT_FOUND", Some(ResponseCode::ExpungeIssued)),
            ("MAIL_INVALID_PARAMETERS", None),
        ];
        for (name, expected) in cases {
            assert_eq!(code(name, ErrorContext::Mailbox), expected, "{name}");
            assert!(!response_for_code(name, ErrorContext::Mailbox).unexpected);
        }
        assert_eq!(
            code("MAIL_MAILBOX_NOT_FOUND", ErrorContext::Target),
            Some(ResponseCode::TryCreate)
        );
        assert_eq!(
            code("MAIL_INVALID_PARAMETERS", ErrorContext::Name),
            Some(ResponseCode::Cannot)
        );
        let unknown = response_for_code("MAIL_DOMAIN_EXISTS", ErrorContext::Mailbox);
        assert!(unknown.unexpected);
        assert_eq!(unknown.response.code, Some(ResponseCode::ServerBug));
    }
}
