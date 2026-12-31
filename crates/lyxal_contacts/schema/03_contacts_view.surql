-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- TABLE  : contacts_view
-- MODULE : lyxal_contacts
-- RÔLE   : Ce qu'une personne voit d'un carnet
-- ============================================================================
-- Adresse, nom et propriétés DAV propres à une personne. Un carnet sans vue est
-- invisible : la suppression d'un carnet retire ses vues tout de suite, et leur adresse redevient libre.

DEFINE TABLE OVERWRITE contacts_view
    TYPE NORMAL
    SCHEMAFULL
    PERMISSIONS
        FOR select WHERE type::is_record($auth, "auth_session") AND $auth.state = "active" AND $auth.expires_at > time::now() AND $auth.idle_expires_at > time::now()
            AND ((identity IS NOT NONE AND $auth.identity = identity AND $auth.organization = tenant AND $token.permissions CONTAINS "contacts.access") OR $token.permissions CONTAINS "contacts.worker")
            AND ($auth.identity ?? $auth.application).state = "active"
            AND (($auth.identity ?? $auth.application).not_before IS NONE OR $auth.created_at >= ($auth.identity ?? $auth.application).not_before)
            AND type::is_int($token.pv) AND $token.pv >= ($auth.identity ?? $auth.application).permissions_version
        FOR create, update, delete WHERE fn::contacts_can({ action: "access", tenant: tenant, owner: identity }) OR fn::contacts_can({ action: "manage", tenant: tenant }) OR fn::contacts_can({ action: "worker" })
    COMMENT "Vue d'un carnet par une personne";

DEFINE FIELD OVERWRITE tenant ON TABLE contacts_view
    TYPE record<auth_organization>
    REFERENCE ON DELETE CASCADE
    READONLY
    COMMENT "Organisation";

DEFINE FIELD OVERWRITE identity ON TABLE contacts_view
    TYPE record<auth_identity>
    REFERENCE ON DELETE CASCADE
    COMMENT "Personne";

DEFINE FIELD OVERWRITE book ON TABLE contacts_view
    TYPE record<contacts_book>
    REFERENCE ON DELETE CASCADE
    READONLY
    COMMENT "Carnet";

DEFINE FIELD OVERWRITE key ON TABLE contacts_view
    TYPE string
    ASSERT string::len($value) >= 1 AND string::len($value) <= 255
    COMMENT "Segment d'adresse du carnet chez cette personne";

DEFINE FIELD OVERWRITE name ON TABLE contacts_view
    TYPE string
    ASSERT string::len($value) >= 1 AND string::len($value) <= 255
    COMMENT "Nom affiché (displayname)";

DEFINE FIELD OVERWRITE description ON TABLE contacts_view
    TYPE option<string>
    ASSERT $value IS NONE OR string::len($value) <= 4096
    COMMENT "Description (addressbook-description)";

DEFINE FIELD OVERWRITE properties ON TABLE contacts_view
    TYPE array<object>
    DEFAULT []
    ASSERT array::len($value) <= 64
    COMMENT "Autres propriétés DAV posées par un logiciel, telles que reçues : { name (nom entre accolades et espace de noms), value (élément XML) }";

DEFINE FIELD OVERWRITE properties[*].name ON TABLE contacts_view
    TYPE string
    COMMENT "Nom, espace de noms compris";

DEFINE FIELD OVERWRITE properties[*].value ON TABLE contacts_view
    TYPE string
    COMMENT "Élément XML";

DEFINE FIELD OVERWRITE hidden ON TABLE contacts_view
    TYPE bool
    DEFAULT false
    COMMENT "Carnet partagé que la personne a ôté de chez elle";

DEFINE FIELD OVERWRITE sort_order ON TABLE contacts_view
    TYPE int
    DEFAULT 0
    ASSERT $value >= 0 AND $value <= 2147483647
    COMMENT "Ordre d'affichage : le plus petit d'abord";

DEFINE FIELD OVERWRITE default_at ON TABLE contacts_view
    TYPE option<datetime>
    COMMENT "Choisi comme carnet par défaut : la date la plus récente l'emporte ; une seule ligne à écrire, donc jamais deux carnets par défaut";

DEFINE FIELD OVERWRITE created_at ON TABLE contacts_view
    TYPE datetime
    DEFAULT time::now()
    READONLY
    COMMENT "Création";

DEFINE FIELD OVERWRITE updated_at ON TABLE contacts_view
    TYPE datetime
    VALUE time::now()
    COMMENT "Dernière modification";

DEFINE INDEX OVERWRITE contacts_view_key ON TABLE contacts_view FIELDS identity, tenant, key UNIQUE;
DEFINE INDEX OVERWRITE contacts_view_collection ON TABLE contacts_view FIELDS book, identity UNIQUE;
