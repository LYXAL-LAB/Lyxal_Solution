// SPDX-License-Identifier: AGPL-3.0-only

//! Correspondance des erreurs du courrier vers les réponses ManageSieve (plan du lot 10, §9.4).
//! Le texte rendu au logiciel est fixe : jamais le message de la master data ni une donnée (le
//! texte d'une erreur de compilation est rendu par la session, pas ici). Tout code sans
//! correspondance rend `NO (TRYLATER)` et est compté (aucune erreur silencieuse).

use lyxal_mail_proto::managesieve::ResponseCode;

use crate::error::MailError;

/// Réponse `NO` traduite, et vrai si le code n'avait aucune correspondance (à compter).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Translated {
    pub(crate) code: Option<ResponseCode>,
    pub(crate) text: &'static str,
    pub(crate) unexpected: bool,
}

const fn translated(code: Option<ResponseCode>, text: &'static str) -> Translated {
    Translated {
        code,
        text,
        unexpected: false,
    }
}

/// Réponse ManageSieve d'un code d'erreur.
pub(crate) fn response_for_code(code: &str) -> Translated {
    match code {
        "MAIL_SIEVE_SCRIPT_NOT_FOUND" => {
            translated(Some(ResponseCode::NonExistent), "There is no such script.")
        }
        "MAIL_SIEVE_SCRIPT_EXISTS" => translated(
            Some(ResponseCode::AlreadyExists),
            "A script with that name already exists.",
        ),
        "MAIL_SIEVE_SCRIPT_ACTIVE" => translated(
            Some(ResponseCode::Active),
            "The active script cannot be deleted.",
        ),
        "MAIL_SIEVE_SCRIPT_LIMIT" => translated(
            Some(ResponseCode::QuotaMaxScripts),
            "Too many scripts for this account.",
        ),
        "MAIL_SIEVE_SCRIPT_TOO_LARGE" => translated(
            Some(ResponseCode::QuotaMaxSize),
            "Script exceeds the maximum size.",
        ),
        "MAIL_SIEVE_SPACE_EXCEEDED" => {
            translated(Some(ResponseCode::Quota), "Script storage quota exceeded.")
        }
        "MAIL_SIEVE_NAME_INVALID" => translated(None, "Invalid script name."),
        "MAIL_SIEVE_SCRIPT_INVALID" => translated(None, "Script does not compile."),
        "MAIL_SIEVE_VERSION_CONFLICT" => translated(
            Some(ResponseCode::TryLater),
            "Script changed concurrently, try again.",
        ),
        "MAIL_PERMISSION_DENIED" | "MAIL_WRITE_FORBIDDEN" => translated(None, "Permission denied."),
        "MAIL_ACCOUNT_DISABLED" | "MAIL_ACCOUNT_DELETING" => {
            translated(None, "Account unavailable.")
        }
        "MAIL_ACCOUNT_NOT_FOUND" => {
            translated(Some(ResponseCode::TryLater), "Temporarily unavailable.")
        }
        _ => Translated {
            code: Some(ResponseCode::TryLater),
            text: "Internal server error.",
            unexpected: true,
        },
    }
}

/// Réponse ManageSieve d'une erreur d'un service : une panne qui peut passer (base) rend
/// `NO (TRYLATER)`.
pub(crate) fn response_for(error: &MailError) -> Translated {
    if !error.is_business() && error.is_retryable() {
        return translated(Some(ResponseCode::TryLater), "Temporarily unavailable.");
    }
    response_for_code(&error.code())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_mapped_code_has_its_response() {
        let cases = [
            (
                "MAIL_SIEVE_SCRIPT_NOT_FOUND",
                Some(ResponseCode::NonExistent),
            ),
            (
                "MAIL_SIEVE_SCRIPT_EXISTS",
                Some(ResponseCode::AlreadyExists),
            ),
            ("MAIL_SIEVE_SCRIPT_ACTIVE", Some(ResponseCode::Active)),
            (
                "MAIL_SIEVE_SCRIPT_LIMIT",
                Some(ResponseCode::QuotaMaxScripts),
            ),
            (
                "MAIL_SIEVE_SCRIPT_TOO_LARGE",
                Some(ResponseCode::QuotaMaxSize),
            ),
            ("MAIL_SIEVE_SPACE_EXCEEDED", Some(ResponseCode::Quota)),
            ("MAIL_SIEVE_NAME_INVALID", None),
            ("MAIL_SIEVE_SCRIPT_INVALID", None),
            ("MAIL_SIEVE_VERSION_CONFLICT", Some(ResponseCode::TryLater)),
            ("MAIL_PERMISSION_DENIED", None),
            ("MAIL_WRITE_FORBIDDEN", None),
            ("MAIL_ACCOUNT_DISABLED", None),
            ("MAIL_ACCOUNT_DELETING", None),
            ("MAIL_ACCOUNT_NOT_FOUND", Some(ResponseCode::TryLater)),
        ];
        for (name, expected) in cases {
            let response = response_for_code(name);
            assert_eq!(response.code, expected, "{name}");
            assert!(!response.unexpected, "{name}");
        }
        let unknown = response_for_code("MAIL_DOMAIN_EXISTS");
        assert!(unknown.unexpected);
        assert_eq!(unknown.code, Some(ResponseCode::TryLater));
        let unavailable = response_for(&MailError::Unavailable("essai".into()));
        assert_eq!(unavailable.code, Some(ResponseCode::TryLater));
        assert!(!unavailable.unexpected);
    }
}
