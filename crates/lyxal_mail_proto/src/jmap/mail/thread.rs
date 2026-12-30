// SPDX-License-Identifier: AGPL-3.0-only

//! Fil (`Thread`, RFC 8621 §3).

use serde::Serialize;

use crate::jmap::core::types::Id;

/// Fil : ses messages visibles, du plus ancien au plus récent.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Thread {
    /// Identifiant.
    pub id: Id,
    /// Messages, par `receivedAt` croissant.
    pub email_ids: Vec<Id>,
}

impl Thread {
    /// Propriétés rendues.
    pub const PROPERTIES: [&'static str; 2] = ["id", "emailIds"];
}
