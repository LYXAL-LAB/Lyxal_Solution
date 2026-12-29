-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- TABLE  : calendar_tombstone
-- MODULE : lyxal_calendar
-- RÔLE   : Objets supprimés, pour la synchronisation
-- ============================================================================
-- Une par nom, retirée si le nom renaît. Écrites par la garde des objets seule ; oubliées après
-- tombstone_retention_days par la maintenance, qui avance alors floor.

DEFINE TABLE OVERWRITE calendar_tombstone
    TYPE NORMAL
    SCHEMAFULL
    PERMISSIONS
        FOR select WHERE (type::is_record($auth, "auth_session") AND $auth.state = "active" AND $auth.expires_at > time::now() AND $auth.idle_expires_at > time::now()
            AND ((collection.owner IS NOT NONE AND $auth.identity = collection.owner AND $auth.organization = tenant AND $token.permissions CONTAINS "calendar.access") OR $token.permissions CONTAINS "calendar.worker")
            AND ($auth.identity ?? $auth.application).state = "active"
            AND (($auth.identity ?? $auth.application).not_before IS NONE OR $auth.created_at >= ($auth.identity ?? $auth.application).not_before)
            AND type::is_int($token.pv) AND $token.pv >= ($auth.identity ?? $auth.application).permissions_version)
            OR fn::calendar_can({ action: "write", collection: collection })
        FOR create, update NONE
        FOR delete WHERE fn::calendar_can({ action: "worker" })
    COMMENT "Objets supprimés, pour la synchronisation";

DEFINE FIELD OVERWRITE tenant ON TABLE calendar_tombstone
    TYPE record<auth_organization>
    REFERENCE ON DELETE CASCADE
    READONLY
    COMMENT "Organisation";

DEFINE FIELD OVERWRITE collection ON TABLE calendar_tombstone
    TYPE record<calendar_collection>
    REFERENCE ON DELETE CASCADE
    READONLY
    COMMENT "Agenda";

DEFINE FIELD OVERWRITE name ON TABLE calendar_tombstone
    TYPE string
    READONLY
    COMMENT "Nom de l'objet disparu";

DEFINE FIELD OVERWRITE seq ON TABLE calendar_tombstone
    TYPE int
    ASSERT $value >= 1
    COMMENT "Numéro de la suppression";

DEFINE FIELD OVERWRITE created_at ON TABLE calendar_tombstone
    TYPE datetime
    DEFAULT time::now()
    READONLY
    COMMENT "Suppression : point de départ de la conservation";

DEFINE INDEX OVERWRITE calendar_tombstone_name ON TABLE calendar_tombstone FIELDS collection, name UNIQUE;
DEFINE INDEX OVERWRITE calendar_tombstone_seq ON TABLE calendar_tombstone FIELDS collection, seq;
DEFINE INDEX OVERWRITE calendar_tombstone_created ON TABLE calendar_tombstone FIELDS created_at;
