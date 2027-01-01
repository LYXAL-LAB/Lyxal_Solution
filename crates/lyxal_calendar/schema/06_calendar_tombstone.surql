-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- TABLE  : calendar_tombstone
-- MODULE : lyxal_calendar
-- RÔLE   : Objets supprimés, pour la synchronisation
-- ============================================================================
-- Une par départ. Le nom sert à CalDAV : effacé, et non la ligne, quand il renaît ; object sert à JMAP, qui
-- sinon garderait pour toujours un objet supprimé. Écrites par la garde des objets seule ; oubliées après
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
    TYPE option<string>
    COMMENT "Nom de l'objet disparu (CalDAV) ; absent une fois le nom repris";

DEFINE FIELD OVERWRITE object ON TABLE calendar_tombstone
    TYPE option<record<calendar_object>>
    READONLY
    COMMENT "Événement qui a quitté l'agenda ou n'est plus un événement (JMAP) ; absent pour un simple renommage, une tâche ou une note";

DEFINE FIELD OVERWRITE create_seq ON TABLE calendar_tombstone
    TYPE option<int>
    READONLY
    COMMENT "Son numéro d'arrivée dans l'agenda : dit si un client l'avait reçu";

DEFINE FIELD OVERWRITE instance ON TABLE calendar_tombstone
    TYPE option<string>
    READONLY
    COMMENT "Date partie d'un objet reçu sans sa série ; absent : l'événement entier";

DEFINE FIELD OVERWRITE secret ON TABLE calendar_tombstone
    TYPE bool
    DEFAULT false
    READONLY
    COMMENT "Événement secret : seul le propriétaire apprend son départ";

DEFINE FIELD OVERWRITE seq ON TABLE calendar_tombstone
    TYPE int
    ASSERT $value >= 1
    COMMENT "Numéro de la suppression";

DEFINE FIELD OVERWRITE created_at ON TABLE calendar_tombstone
    TYPE datetime
    DEFAULT time::now()
    READONLY
    COMMENT "Suppression : point de départ de la conservation";

-- Plusieurs lignes sans nom y tiennent
DEFINE INDEX OVERWRITE calendar_tombstone_name ON TABLE calendar_tombstone FIELDS collection, name UNIQUE;
DEFINE INDEX OVERWRITE calendar_tombstone_seq ON TABLE calendar_tombstone FIELDS collection, seq;
DEFINE INDEX OVERWRITE calendar_tombstone_object ON TABLE calendar_tombstone FIELDS object;
DEFINE INDEX OVERWRITE calendar_tombstone_created ON TABLE calendar_tombstone FIELDS created_at;
