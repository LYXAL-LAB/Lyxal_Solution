-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- TABLE  : mail_upload
-- MODULE : lyxal_mail
-- RÔLE   : Fichier téléversé par un logiciel JMAP, en attente d'être mis dans un message
-- ============================================================================
-- RFC 8620 §6.1. Rangé chiffré par lyxal_storage dans le bucket lyxal-mail de l'organisation,
-- hors du volume de la boîte. États : pending (fichier en cours d'écriture), stored. Retiré avec
-- son fichier après 24 h, ou plus tôt pour faire place à un nouveau quand le compte a atteint sa
-- limite ; jamais pendant l'heure qui suit sa dernière utilisation (kept_until). La clé de la fiche
-- est l'identifiant du contenu JMAP.

DEFINE TABLE OVERWRITE mail_upload
    TYPE NORMAL
    SCHEMAFULL
    PERMISSIONS
        FOR select, create, update, delete WHERE fn::mail_can({ action: "worker" })
    COMMENT "Fichier téléversé par un logiciel JMAP, en attente d'être mis dans un message";

DEFINE FIELD OVERWRITE tenant ON TABLE mail_upload
    TYPE record<auth_organization>
    REFERENCE ON DELETE CASCADE
    READONLY
    COMMENT "Organisation du compte";

DEFINE FIELD OVERWRITE account ON TABLE mail_upload
    TYPE record<mail_account>
    REFERENCE ON DELETE CASCADE
    READONLY
    COMMENT "Compte qui a téléversé le fichier, seul à pouvoir le lire";

DEFINE FIELD OVERWRITE key ON TABLE mail_upload
    TYPE string
    READONLY
    ASSERT string::len($value) >= 1 AND string::len($value) <= 512
    COMMENT "Clé du fichier dans le bucket lyxal-mail : <clé du compte>/upload/<UUID v7> (aucune donnée personnelle)";

DEFINE FIELD OVERWRITE object ON TABLE mail_upload
    TYPE option<record<storage_object>>
    REFERENCE
    COMMENT "Fiche du fichier dans lyxal_storage, posée à l'état stored";

DEFINE FIELD OVERWRITE state ON TABLE mail_upload
    TYPE string
    DEFAULT "pending"
    ASSERT $value IN ["pending", "stored"]
    COMMENT "État : pending, stored";

DEFINE FIELD OVERWRITE size ON TABLE mail_upload
    TYPE int
    ASSERT $value >= 0 AND $value <= 5368709120
    COMMENT "Taille en clair, en octets ; pending : place réservée";

DEFINE FIELD OVERWRITE media_type ON TABLE mail_upload
    TYPE string
    READONLY
    ASSERT string::len($value) >= 1 AND string::len($value) <= 255
    COMMENT "Type annoncé par le logiciel, sans paramètre";

DEFINE FIELD OVERWRITE kept_until ON TABLE mail_upload
    TYPE datetime
    COMMENT "Avant cette date, jamais retiré pour faire place à un autre";

DEFINE FIELD OVERWRITE expires_at ON TABLE mail_upload
    TYPE datetime
    COMMENT "Date de retrait par la maintenance";

DEFINE FIELD OVERWRITE created_at ON TABLE mail_upload
    TYPE datetime
    DEFAULT time::now()
    READONLY
    COMMENT "Création";

DEFINE INDEX OVERWRITE mail_upload_key ON TABLE mail_upload FIELDS key UNIQUE;
DEFINE INDEX OVERWRITE mail_upload_account ON TABLE mail_upload FIELDS account;
DEFINE INDEX OVERWRITE mail_upload_expires ON TABLE mail_upload FIELDS expires_at;
