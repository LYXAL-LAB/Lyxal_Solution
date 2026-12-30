// SPDX-License-Identifier: AGPL-3.0-only

//! Erreurs de `lyxal_mail` rendues en erreurs de méthode JMAP : la seule table.

use lyxal_mail_proto::jmap::core::error::{MethodError, MethodErrorKind};

use crate::error::MailError;

/// Erreur de méthode d'un échec. Ce qui n'est pas de la faute du client est journalisé avec son
/// seul code : ni compte, ni identifiant, ni texte.
pub(super) fn method_error(error: impl Into<MailError>) -> MethodError {
    let error = error.into();
    let code = error.code();
    match code.as_str() {
        "MAIL_CHANGES_UNAVAILABLE" | "MAIL_CHANGES_TOO_OLD" | "MAIL_QUERY_CHANGES_UNSUPPORTED" => {
            MethodErrorKind::CannotCalculateChanges.into()
        }
        "MAIL_QUERY_CHANGES_TOO_MANY" => MethodErrorKind::TooManyChanges.into(),
        "MAIL_SEARCH_LIMIT" => MethodErrorKind::UnsupportedFilter.into(),
        "MAIL_ACCOUNT_NOT_FOUND" | "MAIL_PERMISSION_DENIED" => {
            MethodErrorKind::AccountNotFound.into()
        }
        // Désactivé ou supprimé depuis le contrôle du titulaire
        "MAIL_ACCOUNT_DISABLED" | "MAIL_ACCOUNT_DELETING" => {
            MethodErrorKind::AccountReadOnly.into()
        }
        "MAIL_STATE_MISMATCH" => MethodErrorKind::StateMismatch.into(),
        "MAIL_INVALID_PARAMETERS" => MethodErrorKind::InvalidArguments.into(),
        _ if error.is_retryable() => {
            tracing::warn!(code = %code, "JMAP : service momentanément indisponible");
            MethodErrorKind::ServerUnavailable.into()
        }
        _ => {
            tracing::error!(code = %code, "JMAP : échec d'une méthode");
            MethodErrorKind::ServerFail.into()
        }
    }
}

/// Donnée rangée illisible : jamais rendue incomplète sans le dire.
pub(super) fn unreadable(what: &'static str) -> MethodError {
    tracing::error!(what, "JMAP : donnée rangée illisible");
    MethodErrorKind::ServerFail.into()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn refused(code: &str, retryable: bool) -> MethodErrorKind {
        method_error(MailError::Refused {
            code: code.into(),
            retryable,
        })
        .kind
    }

    #[test]
    fn each_code_has_its_kind() {
        use MethodErrorKind::{
            AccountNotFound, AccountReadOnly, CannotCalculateChanges, InvalidArguments, ServerFail,
            ServerUnavailable, StateMismatch, TooManyChanges, UnsupportedFilter,
        };
        for (code, retryable, kind) in [
            ("MAIL_CHANGES_UNAVAILABLE", false, CannotCalculateChanges),
            ("MAIL_CHANGES_TOO_OLD", false, CannotCalculateChanges),
            (
                "MAIL_QUERY_CHANGES_UNSUPPORTED",
                false,
                CannotCalculateChanges,
            ),
            ("MAIL_QUERY_CHANGES_TOO_MANY", false, TooManyChanges),
            ("MAIL_QUERY_CURSOR_INVALID", false, ServerFail),
            ("MAIL_SEARCH_LIMIT", false, UnsupportedFilter),
            ("MAIL_ACCOUNT_NOT_FOUND", false, AccountNotFound),
            ("MAIL_PERMISSION_DENIED", false, AccountNotFound),
            ("MAIL_INVALID_PARAMETERS", false, InvalidArguments),
            ("MAIL_ACCOUNT_DISABLED", false, AccountReadOnly),
            ("MAIL_STATE_MISMATCH", false, StateMismatch),
            ("MAIL_AUTRE", true, ServerUnavailable),
            ("MAIL_AUTRE", false, ServerFail),
        ] {
            assert_eq!(refused(code, retryable), kind, "{code}");
        }
        assert_eq!(
            method_error(MailError::Unavailable("clés".into())).kind,
            ServerUnavailable
        );
    }
}
