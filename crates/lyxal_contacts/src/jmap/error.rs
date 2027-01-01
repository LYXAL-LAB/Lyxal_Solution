// SPDX-License-Identifier: AGPL-3.0-only

//! Erreurs de `lyxal_contacts` rendues en erreurs de méthode JMAP : la seule table.

use crate::{
    search::{SearchError, SearchLimit, SearchLimits},
    ContactsError,
};
use lyxal_jmap::error::{MethodError, MethodErrorKind};

/// Erreur de méthode d'un échec. Ce qui n'est pas de la faute du client est journalisé avec son seul
/// code.
pub(super) fn method_error(error: impl Into<ContactsError>) -> MethodError {
    let error = error.into();
    match error.refusal() {
        Some("CONTACTS_SYNC_TOKEN_EXPIRED") => {
            return MethodErrorKind::CannotCalculateChanges.into();
        }
        Some("CONTACTS_PERMISSION_DENIED") => return MethodErrorKind::AccountNotFound.into(),
        // Carnet fermé depuis l'ouverture des comptes : la requête suivante ne le verra plus
        Some("CONTACTS_NOT_FOUND") => return MethodErrorKind::ServerUnavailable.into(),
        _ => {}
    }
    let code = error.code();
    if error.is_retryable() {
        tracing::warn!(code = %code, "JMAP : contacts momentanément indisponibles");
        return MethodErrorKind::ServerUnavailable.into();
    }
    tracing::error!(code = %code, "JMAP : échec d'une méthode des contacts");
    MethodErrorKind::ServerFail.into()
}

/// Refus d'une recherche trop large, dit au client.
pub(super) fn search_error(error: SearchError) -> MethodError {
    let limits = SearchLimits::default();
    let text = match error {
        SearchError::Failed(error) => return method_error(error),
        SearchError::NoRoom => return MethodErrorKind::RequestTooLarge.into(),
        SearchError::Busy => return MethodErrorKind::ServerUnavailable.into(),
        SearchError::TooWide(SearchLimit::Scanned) => format!(
            "This account has more than {} contacts. Search one address book at a time.",
            limits.scanned
        ),
        SearchError::TooWide(SearchLimit::Opened | SearchLimit::Bytes) => format!(
            "This search has to read the full text of too many contacts (at most {} contacts and \
             {} MiB). Narrow it with an address book, or search by name or email address.",
            limits.opened,
            limits.bytes / (1024 * 1024)
        ),
    };
    MethodError::new(MethodErrorKind::UnsupportedFilter, text)
}

/// Donnée rangée illisible.
pub(super) fn unreadable(what: &'static str) -> MethodError {
    tracing::error!(what, "JMAP : donnée rangée illisible");
    MethodErrorKind::ServerFail.into()
}
