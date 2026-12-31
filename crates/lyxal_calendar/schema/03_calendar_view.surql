-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- TABLE  : calendar_view
-- MODULE : lyxal_calendar
-- RÔLE   : Ce qu'une personne voit d'un agenda
-- ============================================================================
-- Adresse, nom, couleur, ordre et propriétés DAV propres à une personne. Un agenda sans vue est
-- invisible : la suppression d'un agenda retire ses vues tout de suite, et leur adresse redevient libre.

DEFINE TABLE OVERWRITE calendar_view
    TYPE NORMAL
    SCHEMAFULL
    PERMISSIONS
        FOR select WHERE type::is_record($auth, "auth_session") AND $auth.state = "active" AND $auth.expires_at > time::now() AND $auth.idle_expires_at > time::now()
            AND ((identity IS NOT NONE AND $auth.identity = identity AND $auth.organization = tenant AND $token.permissions CONTAINS "calendar.access") OR $token.permissions CONTAINS "calendar.worker")
            AND ($auth.identity ?? $auth.application).state = "active"
            AND (($auth.identity ?? $auth.application).not_before IS NONE OR $auth.created_at >= ($auth.identity ?? $auth.application).not_before)
            AND type::is_int($token.pv) AND $token.pv >= ($auth.identity ?? $auth.application).permissions_version
        FOR create, update, delete WHERE fn::calendar_can({ action: "access", tenant: tenant, owner: identity }) OR fn::calendar_can({ action: "manage", tenant: tenant }) OR fn::calendar_can({ action: "worker" })
    COMMENT "Vue d'un agenda par une personne";

DEFINE FIELD OVERWRITE tenant ON TABLE calendar_view
    TYPE record<auth_organization>
    REFERENCE ON DELETE CASCADE
    READONLY
    COMMENT "Organisation";

DEFINE FIELD OVERWRITE identity ON TABLE calendar_view
    TYPE record<auth_identity>
    REFERENCE ON DELETE CASCADE
    COMMENT "Personne";

DEFINE FIELD OVERWRITE collection ON TABLE calendar_view
    TYPE record<calendar_collection>
    REFERENCE ON DELETE CASCADE
    READONLY
    COMMENT "Agenda";

DEFINE FIELD OVERWRITE key ON TABLE calendar_view
    TYPE string
    ASSERT string::len($value) >= 1 AND string::len($value) <= 255
    COMMENT "Segment d'adresse de l'agenda chez cette personne";

DEFINE FIELD OVERWRITE name ON TABLE calendar_view
    TYPE string
    ASSERT string::len($value) >= 1 AND string::len($value) <= 255
    COMMENT "Nom affiché (displayname)";

DEFINE FIELD OVERWRITE description ON TABLE calendar_view
    TYPE option<string>
    ASSERT $value IS NONE OR string::len($value) <= 4096
    COMMENT "Description (calendar-description)";

DEFINE FIELD OVERWRITE color ON TABLE calendar_view
    TYPE option<string>
    ASSERT $value IS NONE OR string::len($value) <= 9
    COMMENT "Couleur, #RRGGBB ou #RRGGBBAA (calendar-color)";

DEFINE FIELD OVERWRITE sort_order ON TABLE calendar_view
    TYPE option<int>
    ASSERT $value IS NONE OR ($value >= 0 AND $value <= 2147483647)
    COMMENT "Ordre d'affichage (calendar-order)";

DEFINE FIELD OVERWRITE availability ON TABLE calendar_view
    TYPE string
    DEFAULT "all"
    ASSERT $value IN ["all", "attending", "none"]
    COMMENT "Ce qui occupe la personne dans son agenda : tout, ses réunions acceptées ou provisoires, rien (schedule-calendar-transp : transparent)";

DEFINE FIELD OVERWRITE visible ON TABLE calendar_view
    TYPE bool
    DEFAULT true
    COMMENT "Coché dans la liste des agendas (isVisible)";

DEFINE FIELD OVERWRITE timezone ON TABLE calendar_view
    TYPE option<string>
    ASSERT $value IS NONE OR string::len($value) <= 64
    COMMENT "Fuseau choisi par la personne pour un agenda partagé, nom IANA ; absent : celui de l'agenda";

DEFINE FIELD OVERWRITE properties ON TABLE calendar_view
    TYPE array<object>
    DEFAULT []
    ASSERT array::len($value) <= 64
    COMMENT "Autres propriétés DAV posées par un logiciel, telles que reçues : { name (nom entre accolades et espace de noms), value (élément XML) }, alarmes par défaut comprises";

DEFINE FIELD OVERWRITE properties[*].name ON TABLE calendar_view
    TYPE string
    COMMENT "Nom, espace de noms compris";

DEFINE FIELD OVERWRITE properties[*].value ON TABLE calendar_view
    TYPE string
    COMMENT "Élément XML";

DEFINE FIELD OVERWRITE created_at ON TABLE calendar_view
    TYPE datetime
    DEFAULT time::now()
    READONLY
    COMMENT "Création";

DEFINE FIELD OVERWRITE updated_at ON TABLE calendar_view
    TYPE datetime
    VALUE time::now()
    COMMENT "Dernière modification";

DEFINE FIELD OVERWRITE hidden ON TABLE calendar_view
    TYPE bool
    DEFAULT false
    COMMENT "Agenda partagé que la personne a ôté de chez elle";

DEFINE FIELD OVERWRITE reminders ON TABLE calendar_view
    TYPE string
    DEFAULT "none"
    ASSERT $value IN ["none", "on"]
    COMMENT "Rappels de cet agenda pour cette personne";

DEFINE INDEX OVERWRITE calendar_view_key ON TABLE calendar_view FIELDS identity, tenant, key UNIQUE;
DEFINE INDEX OVERWRITE calendar_view_collection ON TABLE calendar_view FIELDS collection, identity UNIQUE;
