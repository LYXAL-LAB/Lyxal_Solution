-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- TABLE  : contacts_tombstone
-- MODULE : lyxal_contacts
-- RÔLE   : Contacts supprimés, pour la synchronisation
-- ============================================================================
-- Une par nom, retirée si le nom renaît. Écrites par la garde des contacts seule ; oubliées après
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
    TYPE string
    READONLY
    COMMENT "Nom du contact disparu";

DEFINE FIELD OVERWRITE seq ON TABLE contacts_tombstone
    TYPE int
    ASSERT $value >= 1
    COMMENT "Numéro de la suppression";

DEFINE FIELD OVERWRITE created_at ON TABLE contacts_tombstone
    TYPE datetime
    DEFAULT time::now()
    READONLY
    COMMENT "Suppression : point de départ de la conservation";

DEFINE INDEX OVERWRITE contacts_tombstone_name ON TABLE contacts_tombstone FIELDS book, name UNIQUE;
DEFINE INDEX OVERWRITE contacts_tombstone_seq ON TABLE contacts_tombstone FIELDS book, seq;
DEFINE INDEX OVERWRITE contacts_tombstone_created ON TABLE contacts_tombstone FIELDS created_at;
