// SPDX-License-Identifier: AGPL-3.0-only

//! Quarantaine (`fn::mail_quarantine_*`, lot 11) : messages retenus hors des boîtes, listés,
//! libérés ou retirés par leur titulaire ; nombres seulement pour l'administrateur.

use lyxal_surreal::SurrealValue;

use super::types::{MailDatetime, MailRecordId};

/// Raison pour laquelle un message est retenu.
#[derive(Debug, Clone, Copy, PartialEq, Eq, SurrealValue)]
#[surreal(untagged, rename_all = "snake_case")]
pub enum QuarantineReason {
    /// Score au-delà du seuil de l'organisation.
    Score,
    /// Idem, le message porte une pièce jointe dangereuse.
    Attachment,
    /// Idem, le domaine de l'auteur demande la quarantaine (DMARC).
    Dmarc,
}

/// Paramètres de `fn::mail_quarantine_list`.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct QuarantineListParams {
    /// Compte (absent : compte de la session).
    pub account: Option<String>,
    /// Dernière fiche de la page précédente.
    pub cursor: Option<String>,
    /// Taille de la page (100 au plus).
    pub limit: Option<i64>,
}

/// Enveloppe d'un message retenu ; données personnelles, masquées en `Debug`.
#[derive(Clone, PartialEq, Eq, SurrealValue)]
pub struct QuarantineEnvelope {
    /// Date de l'en-tête.
    pub date: Option<MailDatetime>,
    /// Auteur, avec son nom affiché.
    pub from: Option<String>,
    /// Sujet.
    pub subject: Option<String>,
}

impl std::fmt::Debug for QuarantineEnvelope {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("QuarantineEnvelope([REDACTED])")
    }
}

/// Message retenu.
#[derive(Debug, Clone, PartialEq, SurrealValue)]
pub struct QuarantineItem {
    /// Fiche.
    pub quarantine: MailRecordId,
    /// Réception.
    pub received_at: MailDatetime,
    /// Échéance : retiré sans être remis.
    pub expires_at: MailDatetime,
    /// Score.
    pub score: f64,
    /// Raison.
    pub reason: QuarantineReason,
    /// Taille en octets.
    pub size: i64,
    /// Enveloppe.
    pub envelope: QuarantineEnvelope,
}

/// Résultat de `fn::mail_quarantine_list`, du plus récent au plus ancien.
#[derive(Debug, Clone, SurrealValue)]
pub struct QuarantinePage {
    /// Messages retenus.
    pub items: Vec<QuarantineItem>,
    /// Curseur de la page suivante (absent : fin).
    pub cursor: Option<MailRecordId>,
}

/// Paramètres de `fn::mail_quarantine_release`.
#[derive(Debug, Clone, SurrealValue)]
pub struct QuarantineReleaseParams {
    /// Fiche.
    pub quarantine: String,
    /// Apprendre le message comme sain (vrai par défaut).
    pub learn: Option<bool>,
}

/// Résultat de `fn::mail_quarantine_release`.
#[derive(Debug, Clone, PartialEq, Eq, SurrealValue)]
pub struct QuarantineReleased {
    /// Message inscrit.
    pub message: MailRecordId,
    /// UID dans la boîte de réception.
    pub uid: i64,
    /// Boîte de réception.
    pub mailbox: MailRecordId,
}

/// Paramètres de `fn::mail_quarantine_delete`.
#[derive(Debug, Clone, SurrealValue)]
pub struct QuarantineDeleteParams {
    /// Fiche.
    pub quarantine: String,
}

/// Résultat de `fn::mail_quarantine_delete`.
#[derive(Debug, Clone, PartialEq, Eq, SurrealValue)]
pub struct QuarantineDeleted {
    /// Fiche retirée.
    pub quarantine: MailRecordId,
}

/// Paramètres de `fn::mail_quarantine_summary`.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct QuarantineSummaryParams {
    /// Organisation (absente : celle de la session).
    pub tenant: Option<String>,
    /// Dernier compte de la page précédente.
    pub cursor: Option<String>,
    /// Taille de la page (500 au plus).
    pub limit: Option<i64>,
}

/// Messages retenus d'un compte, en nombre.
#[derive(Debug, Clone, PartialEq, Eq, SurrealValue)]
pub struct QuarantineCount {
    /// Compte.
    pub account: MailRecordId,
    /// Messages retenus.
    pub count: i64,
    /// Réception du plus ancien.
    pub oldest: Option<MailDatetime>,
}

/// Résultat de `fn::mail_quarantine_summary`.
#[derive(Debug, Clone, SurrealValue)]
pub struct QuarantineSummary {
    /// Comptes qui ont des messages retenus.
    pub accounts: Vec<QuarantineCount>,
    /// Curseur de la page suivante (absent : fin).
    pub cursor: Option<MailRecordId>,
}
