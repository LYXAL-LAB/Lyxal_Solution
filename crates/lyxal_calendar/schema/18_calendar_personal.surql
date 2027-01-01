-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- TABLE  : calendar_personal
-- MODULE : lyxal_calendar
-- RÔLE   : Ce qu'une personne pose pour elle seule sur l'événement d'un autre
-- ============================================================================
-- Couleur, mots clés, alertes, occupé ou libre : en JSON, chiffrés comme un texte (calendar_body). Celles du propriétaire
-- restent dans le texte de l'événement. Numéro et volume tenus par la garde sur la fiche de la personne (calendar_inbox).

DEFINE TABLE OVERWRITE calendar_personal
    TYPE NORMAL
    SCHEMAFULL
    PERMISSIONS FOR select, create, update, delete WHERE fn::calendar_can({ action: "access", tenant: tenant, owner: identity }) OR fn::calendar_can({ action: "worker" })
    COMMENT "Valeurs personnelles d'un lecteur sur un événement";

DEFINE FIELD OVERWRITE tenant ON TABLE calendar_personal
    TYPE record<auth_organization>
    REFERENCE ON DELETE CASCADE
    READONLY
    COMMENT "Organisation";

DEFINE FIELD OVERWRITE identity ON TABLE calendar_personal
    TYPE record<auth_identity>
    REFERENCE ON DELETE CASCADE
    READONLY
    COMMENT "Personne";

DEFINE FIELD OVERWRITE object ON TABLE calendar_personal
    TYPE record<calendar_object>
    REFERENCE ON DELETE CASCADE
    READONLY
    COMMENT "Événement";

DEFINE FIELD OVERWRITE collection ON TABLE calendar_personal
    TYPE record<calendar_collection>
    REFERENCE ON DELETE CASCADE
    COMMENT "Agenda, recopié de l'événement : partage retiré, valeurs effacées";

DEFINE FIELD OVERWRITE seq ON TABLE calendar_personal
    TYPE int
    ASSERT $value >= 1
    COMMENT "Numéro de la dernière écriture chez la personne (calendar_inbox.personal_seq)";

DEFINE FIELD OVERWRITE size ON TABLE calendar_personal
    TYPE int
    ASSERT $value >= 1 AND $value <= 65536
    COMMENT "Taille, en octets, avant chiffrement";

DEFINE FIELD OVERWRITE content ON TABLE calendar_personal
    TYPE bytes
    ASSERT bytes::len($value) >= 1 AND bytes::len($value) <= 131072
    COMMENT "Valeurs, chiffrées";

DEFINE FIELD OVERWRITE sealed_key ON TABLE calendar_personal
    TYPE string
    ASSERT string::starts_with($value, "enc:v2:") AND string::len($value) <= 1024
    COMMENT "Clé du texte, scellée (enc:v2)";

DEFINE FIELD OVERWRITE key_id ON TABLE calendar_personal
    TYPE option<string>
    VALUE string::split($this.sealed_key, ":")[2]
    COMMENT "Clé « fichiers » que nomme l'enveloppe";

DEFINE FIELD OVERWRITE created_at ON TABLE calendar_personal
    TYPE datetime
    DEFAULT time::now()
    READONLY
    COMMENT "Création";

DEFINE FIELD OVERWRITE updated_at ON TABLE calendar_personal
    TYPE datetime
    VALUE time::now()
    COMMENT "Dernière modification";

DEFINE INDEX OVERWRITE calendar_personal_object ON TABLE calendar_personal FIELDS object, identity UNIQUE;
DEFINE INDEX OVERWRITE calendar_personal_collection ON TABLE calendar_personal FIELDS collection, identity;
DEFINE INDEX OVERWRITE calendar_personal_seq ON TABLE calendar_personal FIELDS identity, tenant, seq;
DEFINE INDEX OVERWRITE calendar_personal_key ON TABLE calendar_personal FIELDS tenant, key_id;
