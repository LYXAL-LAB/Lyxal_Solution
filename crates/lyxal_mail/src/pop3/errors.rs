// SPDX-License-Identifier: AGPL-3.0-only

//! Correspondance des erreurs du courrier vers les réponses POP3 (plan du lot 9, §8.4).
//! Le texte rendu au logiciel est fixe : jamais le message de la master data ni une donnée.
//! Tout code sans correspondance rend `-ERR [SYS/TEMP]` et est compté (aucune erreur
//! silencieuse).

use lyxal_mail_proto::pop3::ResponseCode;

use crate::error::MailError;

/// Réponse `-ERR` traduite, et vrai si le code n'avait aucune correspondance (à compter).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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

/// Réponse POP3 d'un code d'erreur.
pub(crate) fn response_for_code(code: &str) -> Translated {
    match code {
        "MAIL_MESSAGE_NOT_FOUND" => translated(None, "Message no longer exists."),
        "MAIL_PERMISSION_DENIED" | "MAIL_WRITE_FORBIDDEN" => {
            translated(Some(ResponseCode::SysPerm), "Permission denied.")
        }
        "MAIL_ACCOUNT_DISABLED" | "MAIL_ACCOUNT_DELETING" => {
            translated(Some(ResponseCode::SysPerm), "Mailbox unavailable.")
        }
        "MAIL_MAILBOX_NOT_FOUND"
        | "MAIL_ACCOUNT_NOT_FOUND"
        | "MAIL_CONTENT_UNAVAILABLE"
        | "MAIL_CONTENT_NOT_FOUND" => {
            translated(Some(ResponseCode::SysTemp), "Temporarily unavailable.")
        }
        _ => Translated {
            code: Some(ResponseCode::SysTemp),
            text: "Internal server error.",
            unexpected: true,
        },
    }
}

/// Réponse POP3 d'une erreur d'un service : une panne qui peut passer (base, stockage, clés)
/// rend `-ERR [SYS/TEMP]`.
pub(crate) fn response_for(error: &MailError) -> Translated {
    if !error.is_business() && error.is_retryable() {
        return translated(Some(ResponseCode::SysTemp), "Temporarily unavailable.");
    }
    response_for_code(&error.code())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_mapped_code_has_its_response() {
        let cases = [
            ("MAIL_MESSAGE_NOT_FOUND", None),
            ("MAIL_PERMISSION_DENIED", Some(ResponseCode::SysPerm)),
            ("MAIL_WRITE_FORBIDDEN", Some(ResponseCode::SysPerm)),
            ("MAIL_ACCOUNT_DISABLED", Some(ResponseCode::SysPerm)),
            ("MAIL_ACCOUNT_DELETING", Some(ResponseCode::SysPerm)),
            ("MAIL_MAILBOX_NOT_FOUND", Some(ResponseCode::SysTemp)),
            ("MAIL_ACCOUNT_NOT_FOUND", Some(ResponseCode::SysTemp)),
            ("MAIL_CONTENT_UNAVAILABLE", Some(ResponseCode::SysTemp)),
            ("MAIL_CONTENT_NOT_FOUND", Some(ResponseCode::SysTemp)),
        ];
        for (name, expected) in cases {
            let response = response_for_code(name);
            assert_eq!(response.code, expected, "{name}");
            assert!(!response.unexpected, "{name}");
        }
        let unknown = response_for_code("MAIL_DOMAIN_EXISTS");
        assert!(unknown.unexpected);
        assert_eq!(unknown.code, Some(ResponseCode::SysTemp));
        let unavailable = response_for(&MailError::Unavailable("essai".into()));
        assert_eq!(unavailable.code, Some(ResponseCode::SysTemp));
        assert!(!unavailable.unexpected);
    }
}
