// SPDX-License-Identifier: AGPL-3.0-only

//! Refus de lecture des arguments d'une commande IMAP. Remplace le journal `trc` de Stalwart
//! (`trc::Error`, `bad()`, `into_error()`) : aucune donnée du client n'y figure, le texte de la
//! réponse est fixe (plan §4.3).

use super::{ResponseCode, StatusResponse};

/// Arguments refusés. Le texte (anglais, comme toute réponse IMAP) est une constante ; il ne
/// recopie jamais la commande reçue.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ImapParseError {
    /// Arguments mal formés : `BAD`.
    #[error("arguments IMAP mal formés : {0}")]
    Syntax(&'static str),
    /// Borne de la syntaxe dépassée (arbre de recherche, ensemble de séquences) : `BAD [LIMIT]`.
    #[error("borne de la syntaxe IMAP dépassée : {0}")]
    Limit(&'static str),
    /// Jeu de caractères de `SEARCH CHARSET` inconnu : `NO [BADCHARSET]` (RFC 9051 §6.4.4).
    #[error("jeu de caractères de recherche inconnu")]
    BadCharset,
}

impl ImapParseError {
    /// Texte fixe de la réponse.
    pub fn text(&self) -> &'static str {
        match self {
            ImapParseError::Syntax(text) | ImapParseError::Limit(text) => text,
            ImapParseError::BadCharset => "Unsupported charset.",
        }
    }

    /// Réponse non étiquetée (`BAD`, `BAD [LIMIT]` ou `NO [BADCHARSET]`).
    pub fn response(&self) -> StatusResponse {
        match self {
            ImapParseError::Syntax(text) => StatusResponse::bad(*text),
            ImapParseError::Limit(text) => {
                StatusResponse::bad(*text).with_code(ResponseCode::Limit)
            }
            ImapParseError::BadCharset => {
                StatusResponse::no(self.text()).with_code(ResponseCode::BadCharset)
            }
        }
    }
}

/// Arguments refusés, avec l'étiquette de la commande pour la réponse.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("{error}")]
pub struct ParseFailure {
    /// Étiquette de la commande.
    pub tag: String,
    /// Cause.
    pub error: ImapParseError,
}

impl ParseFailure {
    /// Réponse étiquetée.
    pub fn response(&self) -> StatusResponse {
        self.error.response().with_tag(self.tag.clone())
    }
}

/// Raccourci : erreur de syntaxe.
pub(crate) const fn syntax(text: &'static str) -> ImapParseError {
    ImapParseError::Syntax(text)
}
