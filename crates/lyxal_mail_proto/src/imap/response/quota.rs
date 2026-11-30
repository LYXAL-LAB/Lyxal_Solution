/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (lot 8) : porté de Stalwart `imap-proto` (`src/protocol/quota.rs`,
// commit 3adead9) ; ressource `STORAGE` seule (décision I18) ; nom du dossier de `QUOTAROOT`
// porté à part (premier argument de la réponse, RFC 9208 §5.2) et écrit dans le codage de la
// session.

//! `GETQUOTA`, `GETQUOTAROOT` (RFC 9208).

use super::{push_int, quoted_mailbox_name, quoted_string, ImapResponse};

/// Arguments de `GETQUOTA` (racine) et `GETQUOTAROOT` (dossier).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Arguments {
    /// Racine de quota (`GETQUOTA`) ou nom de dossier (`GETQUOTAROOT`).
    pub name: String,
}

/// `* QUOTA root (STORAGE used limit)` : octets ramenés en Kio (RFC 9208 §5.1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuotaItem {
    /// Racine.
    pub root: String,
    /// Volume utilisé, en octets.
    pub used_bytes: u64,
    /// Volume permis, en octets.
    pub limit_bytes: u64,
}

impl QuotaItem {
    fn serialize(&self, buf: &mut Vec<u8>) {
        buf.extend_from_slice(b"* QUOTA ");
        quoted_string(buf, &self.root);
        buf.extend_from_slice(b" (STORAGE ");
        push_int(buf, self.used_bytes / 1024);
        buf.push(b' ');
        push_int(buf, self.limit_bytes / 1024);
        buf.extend_from_slice(b")\r\n");
    }
}

/// Réponse à `GETQUOTA` (`QUOTA` seul) ou à `GETQUOTAROOT` (`QUOTAROOT` puis `QUOTA`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Response {
    /// `GETQUOTAROOT` : nom du dossier et racines (`* QUOTAROOT mailbox root…`).
    pub quota_root: Option<(String, Vec<String>)>,
    /// Lignes `QUOTA`.
    pub quotas: Vec<QuotaItem>,
    /// Noms en UTF-8.
    pub is_utf8: bool,
}

impl ImapResponse for Response {
    fn serialize_into(&self, buf: &mut Vec<u8>) {
        if let Some((mailbox_name, roots)) = &self.quota_root {
            buf.extend_from_slice(b"* QUOTAROOT ");
            quoted_mailbox_name(buf, mailbox_name, self.is_utf8);
            for root in roots {
                buf.push(b' ');
                quoted_string(buf, root);
            }
            buf.extend_from_slice(b"\r\n");
        }
        for quota in &self.quotas {
            quota.serialize(buf);
        }
    }
}
