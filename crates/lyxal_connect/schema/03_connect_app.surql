-- ============================================================================
-- TABLE  : connect_app
-- MODULE : lyxal_connect
-- RÔLE   : Applications OAuth (inscription de Lyxal chez un fournisseur)
-- ============================================================================
-- Portée de l'installation (tenant NONE, connect.installation.manage) ou d'une organisation
-- (connect.app.manage). Lisible des membres qui lisent le catalogue (parcours d'autorisation) et du
-- compte de service connect.worker (réglages : étiquettes d'adresse app, décision L42) :
-- identifiant du client et chemin du secret seulement. Le secret client est rangé dans lyxal_secrets au chemin secret_path ;
-- aucune valeur secrète dans cette table.
-- Application propre à une connexion (dedicated : connecteur à adresse choisie, HTTP générique) :
-- adresses d'autorisation, de jeton et de révocation saisies dans settings, fixées à la création
-- (garde ci-dessous) ; une seule connexion s'en sert ; supprimée avec elle, secret client détruit
-- (fn::connect_app_cleanup).

DEFINE TABLE OVERWRITE connect_app
    TYPE NORMAL
    SCHEMAFULL
    PERMISSIONS
        FOR select WHERE fn::connect_can({ action: "app_manage", tenant: tenant }) OR fn::connect_can({ action: "catalog_read", tenant: tenant }) OR fn::connect_can({ action: "worker" })
        FOR create, update, delete WHERE fn::connect_can({ action: "app_manage", tenant: tenant })
    COMMENT "Applications OAuth de l'installation ou d'une organisation (sans secret)";

DEFINE FIELD OVERWRITE tenant ON TABLE connect_app
    TYPE option<record<auth_organization>>
    REFERENCE ON DELETE CASCADE
    READONLY
    COMMENT "Organisation (NONE : application de l'installation)";

DEFINE FIELD OVERWRITE connector ON TABLE connect_app
    TYPE string
    READONLY
    COMMENT "Connecteur servi (snake_case)";

DEFINE FIELD OVERWRITE label ON TABLE connect_app
    TYPE string
    ASSERT string::len($value) >= 1 AND string::len($value) <= 120
    COMMENT "Libellé";

DEFINE FIELD OVERWRITE client_id ON TABLE connect_app
    TYPE string
    ASSERT string::len($value) >= 1 AND string::len($value) <= 512
    COMMENT "Identifiant du client chez le fournisseur (non secret)";

DEFINE FIELD OVERWRITE settings ON TABLE connect_app
    TYPE object
    FLEXIBLE
    DEFAULT {}
    COMMENT "Paramètres non secrets (locataire Microsoft…)";

DEFINE FIELD OVERWRITE dedicated ON TABLE connect_app
    TYPE bool
    DEFAULT false
    READONLY
    COMMENT "Application propre à une connexion (connecteur à adresse choisie) : réglages fixés à la création, une seule connexion, supprimée avec elle";

DEFINE FIELD OVERWRITE secret_path ON TABLE connect_app
    TYPE string
    READONLY
    COMMENT "Chemin du secret client dans lyxal_secrets (connect/apps/<clé>/client_secret)";

DEFINE FIELD OVERWRITE state ON TABLE connect_app
    TYPE string
    DEFAULT "active"
    ASSERT $value IN ["active", "disabled"]
    COMMENT "active ou disabled";

DEFINE FIELD OVERWRITE created_by ON TABLE connect_app TYPE string READONLY COMMENT "Auteur (system ou identité)";
DEFINE FIELD OVERWRITE created_at ON TABLE connect_app TYPE datetime DEFAULT time::now() READONLY COMMENT "Création";
DEFINE FIELD OVERWRITE updated_at ON TABLE connect_app TYPE datetime VALUE time::now() COMMENT "Dernière modification";

-- Garde : une application créée directement garde le chemin de son propre secret client et dit
-- vrai sur dedicated ; les réglages (adresses saisies) d'une application propre à une connexion
-- sont fixés à la création : un changement enverrait ses jetons vers un autre hôte
DEFINE EVENT OVERWRITE connect_app_fields_guard ON TABLE connect_app
WHEN ($event = "CREATE" AND !fn::connect_caller().system) OR ($event = "UPDATE" AND $before.dedicated AND $before.settings != $after.settings)
THEN {
    IF $event = "UPDATE" OR !fn::connect_app_write_allowed($after) {
        THROW "CONNECT_WRITE_FORBIDDEN";
    };
};

DEFINE INDEX OVERWRITE connect_app_scope ON TABLE connect_app FIELDS tenant, connector;
