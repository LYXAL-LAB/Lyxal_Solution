-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- TABLE  : contacts_body
-- MODULE : lyxal_contacts
-- RÔLE   : Textes chiffrés des contacts
-- ============================================================================
-- Même clé que la fiche du contact. Texte vCard reçu, à l'octet près, chiffré par lyxal_crypto (flux
-- v1) sous une clé propre à chaque écriture, elle-même scellée par la clé « fichiers » de
-- l'organisation (lyxal_secrets). La base ne lit jamais un téléphone ni une adresse postale.

DEFINE TABLE OVERWRITE contacts_body
    TYPE NORMAL
    SCHEMAFULL
    PERMISSIONS
        FOR select WHERE (type::is_record($auth, "auth_session") AND $auth.state = "active" AND $auth.expires_at > time::now() AND $auth.idle_expires_at > time::now()
            AND ((book.owner IS NOT NONE AND $auth.identity = book.owner AND $auth.organization = tenant AND $token.permissions CONTAINS "contacts.access") OR $token.permissions CONTAINS "contacts.worker")
            AND ($auth.identity ?? $auth.application).state = "active"
            AND (($auth.identity ?? $auth.application).not_before IS NONE OR $auth.created_at >= ($auth.identity ?? $auth.application).not_before)
            AND type::is_int($token.pv) AND $token.pv >= ($auth.identity ?? $auth.application).permissions_version)
            OR fn::contacts_can({ action: "read", book: book })
        FOR create, update, delete WHERE fn::contacts_can({ action: "access", tenant: tenant, owner: book.owner }) OR fn::contacts_can({ action: "write", book: book }) OR fn::contacts_can({ action: "worker" })
    COMMENT "Textes chiffrés des contacts";

DEFINE FIELD OVERWRITE tenant ON TABLE contacts_body
    TYPE record<auth_organization>
    REFERENCE ON DELETE CASCADE
    READONLY
    COMMENT "Organisation";

DEFINE FIELD OVERWRITE card ON TABLE contacts_body
    TYPE record<contacts_card>
    REFERENCE ON DELETE CASCADE
    READONLY
    ASSERT record::id($value) = record::id($this.id)
    COMMENT "Contact";

DEFINE FIELD OVERWRITE book ON TABLE contacts_body
    TYPE record<contacts_book>
    REFERENCE ON DELETE CASCADE
    COMMENT "Carnet, recopié du contact : clé du droit de lecture";

DEFINE FIELD OVERWRITE content ON TABLE contacts_body
    TYPE bytes
    ASSERT bytes::len($value) >= 1 AND bytes::len($value) <= 1114112
    COMMENT "Texte chiffré";

DEFINE FIELD OVERWRITE sealed_key ON TABLE contacts_body
    TYPE string
    ASSERT string::starts_with($value, "enc:v2:") AND string::len($value) <= 1024
    COMMENT "Clé du texte, scellée (enc:v2)";

DEFINE FIELD OVERWRITE key_id ON TABLE contacts_body
    TYPE option<string>
    VALUE string::split($this.sealed_key, ":")[2]
    COMMENT "Clé « fichiers » que nomme l'enveloppe";

DEFINE FIELD OVERWRITE created_at ON TABLE contacts_body
    TYPE datetime
    DEFAULT time::now()
    READONLY
    COMMENT "Création";

DEFINE FIELD OVERWRITE updated_at ON TABLE contacts_body
    TYPE datetime
    VALUE time::now()
    COMMENT "Dernière modification";

DEFINE INDEX OVERWRITE contacts_body_object ON TABLE contacts_body FIELDS card UNIQUE;
DEFINE INDEX OVERWRITE contacts_body_key ON TABLE contacts_body FIELDS tenant, key_id;
