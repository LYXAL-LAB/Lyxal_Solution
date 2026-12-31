-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- TABLE  : contacts_tombstone
-- MODULE : lyxal_contacts
-- RÔLE   : Contacts supprimés, pour la synchronisation
-- ============================================================================
-- Une par départ. Le nom sert à CardDAV : effacé, et non la ligne, quand il renaît ; card sert à JMAP, qui
-- sinon garderait pour toujours un contact supprimé. Écrites par la garde des contacts seule ; oubliées après
-- tombstone_retention_days par la maintenance, qui avance alors floor.

DEFINE TABLE OVERWRITE contacts_tombstone
    TYPE NORMAL
    SCHEMAFULL
    PERMISSIONS
        FOR select WHERE (type::is_record($auth, "auth_session") AND $auth.state = "active" AND $auth.expires_at > time::now() AND $auth.idle_expires_at > time::now()
            AND ((book.owner IS NOT NONE AND $auth.identity = book.owner AND $auth.organization = tenant AND $token.permissions CONTAINS "contacts.access") OR $token.permissions CONTAINS "contacts.worker")
            AND ($auth.identity ?? $auth.application).state = "active"
            AND (($auth.identity ?? $auth.application).not_before IS NONE OR $auth.created_at >= ($auth.identity ?? $auth.application).not_before)
            AND type::is_int($token.pv) AND $token.pv >= ($auth.identity ?? $auth.application).permissions_version)
            OR fn::contacts_can({ action: "read", book: book })
        FOR create, update NONE
        FOR delete WHERE fn::contacts_can({ action: "worker" })
    COMMENT "Contacts supprimés, pour la synchronisation";

DEFINE FIELD OVERWRITE tenant ON TABLE contacts_tombstone
    TYPE record<auth_organization>
    REFERENCE ON DELETE CASCADE
    READONLY
    COMMENT "Organisation";

DEFINE FIELD OVERWRITE book ON TABLE contacts_tombstone
    TYPE record<contacts_book>
    REFERENCE ON DELETE CASCADE
    READONLY
    COMMENT "Carnet";

DEFINE FIELD OVERWRITE name ON TABLE contacts_tombstone
    TYPE option<string>
    COMMENT "Nom du contact disparu (CardDAV) ; absent une fois le nom repris";

DEFINE FIELD OVERWRITE card ON TABLE contacts_tombstone
    TYPE option<record<contacts_card>>
    READONLY
    COMMENT "Ce qui a quitté le carnet (JMAP) ; absent pour un simple renommage";

DEFINE FIELD OVERWRITE create_seq ON TABLE contacts_tombstone
    TYPE option<int>
    READONLY
    COMMENT "Son numéro d'arrivée dans le carnet : dit si un client l'avait reçu";

DEFINE FIELD OVERWRITE seq ON TABLE contacts_tombstone
    TYPE int
    ASSERT $value >= 1
    COMMENT "Numéro de la suppression";

DEFINE FIELD OVERWRITE created_at ON TABLE contacts_tombstone
    TYPE datetime
    DEFAULT time::now()
    READONLY
    COMMENT "Suppression : point de départ de la conservation";

-- Plusieurs lignes sans nom y tiennent
DEFINE INDEX OVERWRITE contacts_tombstone_name ON TABLE contacts_tombstone FIELDS book, name UNIQUE;
DEFINE INDEX OVERWRITE contacts_tombstone_seq ON TABLE contacts_tombstone FIELDS book, seq;
DEFINE INDEX OVERWRITE contacts_tombstone_card ON TABLE contacts_tombstone FIELDS card;
DEFINE INDEX OVERWRITE contacts_tombstone_created ON TABLE contacts_tombstone FIELDS created_at;
