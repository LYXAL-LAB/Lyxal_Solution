-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- TABLE  : contacts_book
-- MODULE : lyxal_contacts
-- RÔLE   : Carnets
-- ============================================================================
-- Un carnet appartient à une personne (owner). Ce que chacun en voit (adresse, nom) est dans
-- contacts_view. seq avance d'un à chaque contact écrit ou supprimé : il ordonne la synchronisation, et
-- deux écritures simultanées se heurtent sur cette ligne, donc un numéro plus petit n'apparaît jamais
-- après un plus grand. epoch change après une restauration de la base : les ETag et les jetons d'avant
-- ne valent plus rien. Compteurs et seq tenus par la garde des contacts.

DEFINE TABLE OVERWRITE contacts_book
    TYPE NORMAL
    SCHEMAFULL
    PERMISSIONS
        FOR select WHERE (type::is_record($auth, "auth_session") AND $auth.state = "active" AND $auth.expires_at > time::now() AND $auth.idle_expires_at > time::now()
            AND ((owner IS NOT NONE AND $auth.identity = owner AND $auth.organization = tenant AND $token.permissions CONTAINS "contacts.access") OR $token.permissions CONTAINS "contacts.worker")
            AND ($auth.identity ?? $auth.application).state = "active"
            AND (($auth.identity ?? $auth.application).not_before IS NONE OR $auth.created_at >= ($auth.identity ?? $auth.application).not_before)
            AND type::is_int($token.pv) AND $token.pv >= ($auth.identity ?? $auth.application).permissions_version)
            OR fn::contacts_can({ action: "manage", tenant: tenant }) OR fn::contacts_can({ action: "read", book: id })
        FOR create WHERE fn::contacts_can({ action: "access", tenant: tenant, owner: owner })
        FOR update WHERE fn::contacts_can({ action: "access", tenant: tenant, owner: owner }) OR fn::contacts_can({ action: "worker" }) OR fn::contacts_can({ action: "manage", tenant: tenant })
        FOR delete WHERE fn::contacts_can({ action: "worker" })
    COMMENT "Carnets d'adresses";

DEFINE FIELD OVERWRITE tenant ON TABLE contacts_book
    TYPE record<auth_organization>
    REFERENCE ON DELETE CASCADE
    READONLY
    COMMENT "Organisation";

DEFINE FIELD OVERWRITE owner ON TABLE contacts_book
    TYPE option<record<auth_identity>>
    REFERENCE ON DELETE UNSET
    COMMENT "Propriétaire (NONE : personne supprimée)";

DEFINE FIELD OVERWRITE epoch ON TABLE contacts_book
    TYPE string
    ASSERT string::len($value) = 12
    PERMISSIONS FOR update WHERE fn::contacts_can({ action: "worker" })
    COMMENT "Époque des numéros : tirée au sort, changée après une restauration";

DEFINE FIELD OVERWRITE seq ON TABLE contacts_book
    TYPE int
    DEFAULT 0
    ASSERT $value >= 0
    PERMISSIONS FOR update WHERE fn::contacts_can({ action: "worker" })
    COMMENT "Numéro de la dernière modification d'un contact";

DEFINE FIELD OVERWRITE floor ON TABLE contacts_book
    TYPE int
    DEFAULT 0
    ASSERT $value >= 0
    PERMISSIONS FOR update WHERE fn::contacts_can({ action: "worker" })
    COMMENT "Plus grand numéro d'une suppression oubliée : un jeton plus ancien est refusé";

DEFINE FIELD OVERWRITE card_count ON TABLE contacts_book
    TYPE int
    DEFAULT 0
    ASSERT $value >= 0
    PERMISSIONS FOR update WHERE fn::contacts_can({ action: "worker" })
    COMMENT "Nombre de contacts";

DEFINE FIELD OVERWRITE total_size ON TABLE contacts_book
    TYPE int
    DEFAULT 0
    ASSERT $value >= 0
    PERMISSIONS FOR update WHERE fn::contacts_can({ action: "worker" })
    COMMENT "Volume des textes, en octets, avant chiffrement";

DEFINE FIELD OVERWRITE state ON TABLE contacts_book
    TYPE string
    DEFAULT "active"
    ASSERT $value IN ["active", "deleting"]
    COMMENT "active, ou deleting : invisible, effacé par étapes par la maintenance";

DEFINE FIELD OVERWRITE departed_at ON TABLE contacts_book
    TYPE option<datetime>
    PERMISSIONS FOR update WHERE fn::contacts_can({ action: "worker" })
    COMMENT "Départ du propriétaire constaté par la maintenance (supprimé, ou plus membre de l'organisation)";

DEFINE FIELD OVERWRITE created_at ON TABLE contacts_book
    TYPE datetime
    DEFAULT time::now()
    READONLY
    COMMENT "Création";

DEFINE FIELD OVERWRITE updated_at ON TABLE contacts_book
    TYPE datetime
    VALUE time::now()
    COMMENT "Dernière modification";

DEFINE INDEX OVERWRITE contacts_book_owner ON TABLE contacts_book FIELDS owner, state;
DEFINE INDEX OVERWRITE contacts_book_tenant ON TABLE contacts_book FIELDS tenant;
DEFINE INDEX OVERWRITE contacts_book_state ON TABLE contacts_book FIELDS state;
