-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- TABLE  : calendar_settings
-- MODULE : lyxal_calendar
-- RÔLE   : Limites des agendas (installation, réglage par organisation)
-- ============================================================================
-- Une ligne par portée. La limite d'une organisation est plafonnée par celle de l'installation
-- (fn::calendar_settings_effective). Aucune donnée sensible.

DEFINE TABLE OVERWRITE calendar_settings
    TYPE NORMAL
    SCHEMAFULL
    PERMISSIONS
        FOR select WHERE tenant IS NONE OR fn::calendar_can({ action: "settings", tenant: tenant })
        FOR create, update WHERE fn::calendar_can({ action: "manage", tenant: tenant })
        FOR delete NONE
    COMMENT "Limites des agendas";

DEFINE FIELD OVERWRITE tenant ON TABLE calendar_settings
    TYPE option<record<auth_organization>>
    REFERENCE ON DELETE CASCADE
    READONLY
    COMMENT "Organisation (NONE : installation)";

DEFINE FIELD OVERWRITE scope_key ON TABLE calendar_settings
    TYPE string
    VALUE IF $this.tenant IS NONE { "installation" } ELSE { <string> record::id($this.tenant) }
    COMMENT "Portée d'unicité : installation ou clé de l'organisation";

DEFINE FIELD OVERWRITE max_object_bytes ON TABLE calendar_settings
    TYPE option<int>
    ASSERT $value IS NONE OR ($value >= 10240 AND $value <= 1048576)
    COMMENT "Taille maximale d'un événement ou d'une tâche, en octets (10 Kio à 1 Mio)";

DEFINE FIELD OVERWRITE max_objects ON TABLE calendar_settings
    TYPE option<int>
    ASSERT $value IS NONE OR ($value >= 100 AND $value <= 100000)
    COMMENT "Nombre maximal d'objets d'un agenda (100 à 100 000)";

DEFINE FIELD OVERWRITE max_calendars ON TABLE calendar_settings
    TYPE option<int>
    ASSERT $value IS NONE OR ($value >= 1 AND $value <= 1000)
    COMMENT "Nombre maximal d'agendas d'une personne (1 à 1 000)";

DEFINE FIELD OVERWRITE quota_bytes ON TABLE calendar_settings
    TYPE option<int>
    ASSERT $value IS NONE OR ($value >= 1048576 AND $value <= 1099511627776)
    COMMENT "Volume maximal des agendas d'une personne, en octets (1 Mio à 1 Tio)";

DEFINE FIELD OVERWRITE tombstone_retention_days ON TABLE calendar_settings
    TYPE option<int>
    ASSERT $value IS NONE OR ($this.tenant IS NONE AND $value >= 7 AND $value <= 400)
    COMMENT "Installation seulement : conservation des suppressions pour la synchronisation, en jours (7 à 400)";

DEFINE FIELD OVERWRITE departed_retention_days ON TABLE calendar_settings
    TYPE option<int>
    ASSERT $value IS NONE OR ($this.tenant IS NONE AND $value >= 1 AND $value <= 400)
    COMMENT "Installation seulement : conservation des agendas d'une personne partie, en jours (1 à 400)";

DEFINE FIELD OVERWRITE freebusy_open ON TABLE calendar_settings
    TYPE option<bool>
    COMMENT "Chaque membre voit quand ses collègues sont occupés ; faux : seulement par un partage";

DEFINE FIELD OVERWRITE reminders_allowed ON TABLE calendar_settings
    TYPE option<bool>
    COMMENT "Chaque membre peut allumer les rappels d'un agenda";

DEFINE FIELD OVERWRITE feed_level ON TABLE calendar_settings
    TYPE option<string>
    ASSERT $value IS NONE OR $value IN ["none", "busy", "details"]
    COMMENT "Ce que les adresses .ics laissent sortir : rien, occupé ou libre, les détails";

DEFINE FIELD OVERWRITE created_at ON TABLE calendar_settings
    TYPE datetime
    DEFAULT time::now()
    READONLY
    COMMENT "Création";

DEFINE FIELD OVERWRITE updated_at ON TABLE calendar_settings
    TYPE datetime
    VALUE time::now()
    COMMENT "Dernière modification";

DEFINE INDEX OVERWRITE calendar_settings_scope ON TABLE calendar_settings FIELDS scope_key UNIQUE;
