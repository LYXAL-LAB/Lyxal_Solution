/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (lot 8) : porté de Stalwart `imap-proto` (`src/protocol/login.rs`,
// commit 3adead9) ; identifiant et mot de passe rendus en `sasl::Credentials` (mot de passe
// effacé à sa libération, masqué dans le `Debug`).

//! `LOGIN` (RFC 9051 §6.2.3).

use crate::sasl::Credentials;

/// Arguments de `LOGIN`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Arguments {
    /// Identifiant et mot de passe (mêmes contrôles que `PLAIN`).
    pub credentials: Credentials,
}
