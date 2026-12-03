-- ============================================================================
-- TABLE  : connect_settings
-- MODULE : lyxal_connect
-- RÔLE   : Réglages de l'installation (connect_settings:installation), surchargés par
--          organisation (connect_settings:<clé de l'organisation>)
-- ============================================================================
-- Écrits par fn::connect_settings_set, fn::connect_definition_enable et _disable ; lus par
-- fn::connect_settings_effective. Une valeur absente d'une organisation reprend celle de
-- l'installation, puis la valeur par défaut. Aucune donnée sensible.

DEFINE TABLE OVERWRITE connect_settings
    TYPE NORMAL
    SCHEMAFULL
    PERMISSIONS
        FOR select WHERE fn::connect_can({ action: "settings", tenant: tenant }) OR fn::connect_can({ action: "catalog_read", tenant: tenant })
        FOR create, update WHERE fn::connect_can({ action: "settings", tenant: tenant })
        FOR delete NONE
    COMMENT "Réglages des connecteurs : installation, surchargés par organisation";

DEFINE FIELD OVERWRITE tenant ON TABLE connect_settings
    TYPE option<record<auth_organization>>
    REFERENCE ON DELETE CASCADE
    READONLY
    COMMENT "Organisation (NONE : réglages de l'installation)";

DEFINE FIELD OVERWRITE allowed_connectors ON TABLE connect_settings
    TYPE option<array<string>>
    COMMENT "Installation seulement : connecteurs permis (NONE : tous ceux du catalogue)";

DEFINE FIELD OVERWRITE disabled_connectors ON TABLE connect_settings
    TYPE array<string>
    DEFAULT []
    COMMENT "Connecteurs désactivés pour la portée (fn::connect_definition_disable)";

DEFINE FIELD OVERWRITE http_allowed_hosts ON TABLE connect_settings
    TYPE object
    DEFAULT { exact: [], suffixes: [] }
    COMMENT "Installation seulement : hôtes permis au connecteur HTTP générique (noms exacts, suffixes de domaine)";
DEFINE FIELD OVERWRITE http_allowed_hosts.exact ON TABLE connect_settings TYPE array<string> DEFAULT [] COMMENT "Noms exacts";
DEFINE FIELD OVERWRITE http_allowed_hosts.suffixes ON TABLE connect_settings TYPE array<string> DEFAULT [] COMMENT "Suffixes de domaine (le nom lui-même et ses sous-noms)";

DEFINE FIELD OVERWRITE http_denied_hosts ON TABLE connect_settings
    TYPE object
    DEFAULT { exact: [], suffixes: [] }
    COMMENT "Hôtes refusés au connecteur HTTP générique (l'organisation ajoute aux refus de l'installation)";
DEFINE FIELD OVERWRITE http_denied_hosts.exact ON TABLE connect_settings TYPE array<string> DEFAULT [] COMMENT "Noms exacts";
DEFINE FIELD OVERWRITE http_denied_hosts.suffixes ON TABLE connect_settings TYPE array<string> DEFAULT [] COMMENT "Suffixes de domaine";

DEFINE FIELD OVERWRITE webhook_max_bytes ON TABLE connect_settings
    TYPE option<int>
    ASSERT $value IS NONE OR ($value >= 1024 AND $value <= 1048576)
    COMMENT "Taille maximale du corps d'un webhook reçu, en octets (défaut 256 Kio, 1 Mio au plus)";

DEFINE FIELD OVERWRITE inbox_retention_days ON TABLE connect_settings
    TYPE option<int>
    ASSERT $value IS NONE OR ($value >= 1 AND $value <= 30)
    COMMENT "Conservation d'un message de la boîte d'arrivée, en jours (défaut 7, de 1 à 30)";

DEFINE FIELD OVERWRITE refresh_margin_seconds ON TABLE connect_settings
    TYPE option<int>
    ASSERT $value IS NONE OR ($value >= 30 AND $value <= 3600)
    COMMENT "Installation seulement : marge de renouvellement d'un jeton avant son expiration, en secondes (défaut 300)";

DEFINE FIELD OVERWRITE refresh_failure_days ON TABLE connect_settings
    TYPE option<int>
    ASSERT $value IS NONE OR ($value >= 1 AND $value <= 30)
    COMMENT "Jours d'échecs continus de renouvellement avant abandon (défaut 4)";

DEFINE FIELD OVERWRITE usage_retention_days ON TABLE connect_settings
    TYPE option<int>
    ASSERT $value IS NONE OR ($value >= 30 AND $value <= 3650)
    COMMENT "Installation seulement : conservation des compteurs d'utilisation (connect_usage), en jours (défaut 400, de 30 à 3 650)";

DEFINE FIELD OVERWRITE connection_creation ON TABLE connect_settings
    TYPE option<string>
    ASSERT $value IS NONE OR $value IN ["members", "admins"]
    COMMENT "Qui crée une connexion : members (titulaires de connect.connection.create, défaut) ou admins (connect.connection.manage seulement)";

DEFINE FIELD OVERWRITE updated_at ON TABLE connect_settings
    TYPE datetime
    VALUE time::now()
    COMMENT "Dernière modification";
