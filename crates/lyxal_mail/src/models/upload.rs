// SPDX-License-Identifier: AGPL-3.0-only

//! Fichiers téléversés par un logiciel JMAP (`fn::mail_upload_*`).

use lyxal_surreal::SurrealValue;

use super::content::ContentLocation;
use super::types::MailRecordId;

/// Paramètres de `fn::mail_upload_begin`.
#[derive(Debug, Clone, SurrealValue)]
pub struct UploadBeginParams {
    /// Compte (`mail_account:<clé>`).
    pub account: String,
    /// Taille annoncée ; `None` : inconnue.
    pub size: Option<i64>,
    /// Type annoncé, sans paramètre ; `None` : `application/octet-stream`.
    pub media_type: Option<String>,
}

/// Place réservée, et fichier à écrire.
#[derive(Debug, Clone, SurrealValue)]
pub struct UploadReservation {
    /// Clé de la fiche.
    pub upload: String,
    /// Clé du fichier dans le bucket.
    pub key: String,
    /// Nom du bucket chiffré de l'organisation.
    pub bucket_name: String,
    /// Taille au plus, en octets.
    pub max_size: i64,
    /// Organisation du compte.
    pub tenant: MailRecordId,
}

/// Paramètres de `fn::mail_upload_commit`.
#[derive(Debug, Clone, SurrealValue)]
pub struct UploadCommitParams {
    /// Compte (`mail_account:<clé>`).
    pub account: String,
    /// Clé de la fiche.
    pub upload: String,
    /// Fichier écrit (`storage_object:<clé>`).
    pub object: String,
}

/// Fichier téléversé.
#[derive(Debug, Clone, PartialEq, Eq, SurrealValue)]
pub struct UploadStored {
    /// Clé de la fiche.
    pub id: String,
    /// Taille, en octets.
    pub size: i64,
    /// Type annoncé.
    pub media_type: String,
}

/// Paramètres de `fn::mail_upload_release`.
#[derive(Debug, Clone, SurrealValue)]
pub struct UploadReleaseParams {
    /// Compte (`mail_account:<clé>`).
    pub account: String,
    /// Clé de la fiche.
    pub upload: String,
}

/// Résultat de `fn::mail_upload_release`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, SurrealValue)]
pub struct UploadReleased {
    /// Fiche retirée.
    pub released: bool,
}

/// Paramètres de `fn::mail_upload_open`.
#[derive(Debug, Clone, SurrealValue)]
pub struct UploadOpenParams {
    /// Compte (`mail_account:<clé>`).
    pub account: String,
    /// Clés des fiches (1 à 500).
    pub uploads: Vec<String>,
}

/// Fichier téléversé à lire.
#[derive(Debug, Clone, SurrealValue)]
pub struct UploadRow {
    /// Clé de la fiche.
    pub id: String,
    /// Taille, en octets.
    pub size: i64,
    /// Type annoncé.
    pub media_type: String,
    /// Fichier.
    pub file: ContentLocation,
}

/// Résultat de `fn::mail_upload_open`.
#[derive(Debug, Clone, SurrealValue)]
pub struct UploadRows {
    /// Fichiers du compte.
    pub uploads: Vec<UploadRow>,
    /// Clés inconnues, échues ou d'un autre compte.
    pub missing: Vec<String>,
}

/// Résultat de `fn::mail_upload_purge`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, SurrealValue)]
pub struct UploadsPurged {
    /// Fichiers retirés.
    pub purged: i64,
}
