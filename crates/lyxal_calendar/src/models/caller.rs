// SPDX-License-Identifier: AGPL-3.0-only

//! Appelant d'une session, lu par le contrat public de `lyxal_auth`.

use super::CalendarRecordId;
use lyxal_surreal::SurrealValue;

/// Paramètres de `fn::auth_context` : aucun.
#[derive(Debug, Clone, Copy, SurrealValue)]
pub(crate) struct CallerContextParams {}

/// Ce que `fn::auth_context` dit d'une personne.
#[derive(Debug, Clone, SurrealValue)]
pub(crate) struct CallerContext {
    /// Absente pour un compte de service.
    pub(crate) identity: Option<CalendarRecordId>,
    /// Organisation de la session.
    pub(crate) organization: Option<CalendarRecordId>,
}
