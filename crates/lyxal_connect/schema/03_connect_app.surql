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
-- Clé de signature des requêtes (lot M3, décision L50) : un connecteur dont un moyen déclare
-- request_signature fait signer chaque requête par la clé privée de l'application. Elle est lue
-- par Rust et rangée dans lyxal_secrets au chemin signing_key_path, jamais ici ;
-- signing_key_configured dit seulement qu'elle y est rangée (posé en session système).
-- Fermeture avant destruction : les fonctions qui détruisent le secret client ou la clé de
-- signature passent d'abord l'application à disabled, dans la transaction où elles contrôlent
-- qu'aucune connexion non supprimée ne s'en sert (fn::connect_app_close). Tout rattachement d'une
-- connexion écrit cette ligne (guarded_at, garde connect_connection_app_guard) : une lecture
-- seule ne provoque aucun conflit sur SurrealDB 3.3.4 (isolation par instantané), deux écritures
-- de la même ligne si ; de deux transactions simultanées, une seule est validée.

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

DEFINE FIELD OVERWRITE signing_key_path ON TABLE connect_app
    TYPE option<string>
    READONLY
    COMMENT "Chemin de la clé de signature des requêtes dans lyxal_secrets (connect/apps/<clé>/signing_key), quand un moyen du connecteur déclare request_signature ; NONE sinon";

DEFINE FIELD OVERWRITE signing_key_configured ON TABLE connect_app
    TYPE bool
    DEFAULT false
    COMMENT "Vrai quand la clé de signature est rangée dans lyxal_secrets (posé par l'hôte en session système, jamais la clé)";

DEFINE FIELD OVERWRITE state ON TABLE connect_app
    TYPE string
    DEFAULT "active"
    ASSERT $value IN ["active", "disabled"]
    COMMENT "active ou disabled (désactivée : plus aucune connexion ne s'y rattache ; posé aussi par la fermeture qui précède la destruction de ses secrets)";

DEFINE FIELD OVERWRITE guarded_at ON TABLE connect_app
    TYPE option<datetime>
    COMMENT "Dernière écriture de garde : rattachement d'une connexion (garde connect_connection_app_guard) ou fermeture avant destruction (fn::connect_app_close). Ces écritures de la même ligne entrent en conflit quand elles sont simultanées ; elles ne sont ni journalisées ni publiées (connect_app_event)";

DEFINE FIELD OVERWRITE created_by ON TABLE connect_app TYPE string READONLY COMMENT "Auteur (system ou identité)";
DEFINE FIELD OVERWRITE created_at ON TABLE connect_app TYPE datetime DEFAULT time::now() READONLY COMMENT "Création";
DEFINE FIELD OVERWRITE updated_at ON TABLE connect_app TYPE datetime VALUE time::now() COMMENT "Dernière modification";

-- Garde : une application créée directement garde le chemin de son propre secret client et dit
-- vrai sur dedicated ; les réglages (adresses saisies) d'une application propre à une connexion
-- sont fixés à la création : un changement enverrait ses jetons vers un autre hôte ; l'état de
-- la clé de signature n'est posé qu'en session système, après son rangement
DEFINE EVENT OVERWRITE connect_app_fields_guard ON TABLE connect_app
WHEN ($event = "CREATE" AND !fn::connect_caller().system) OR ($event = "UPDATE" AND $before.dedicated AND $before.settings != $after.settings) OR ($event = "UPDATE" AND $before.signing_key_configured != $after.signing_key_configured AND !fn::connect_caller().system)
THEN {
    IF $event = "UPDATE" OR !fn::connect_app_write_allowed($after) {
        THROW "CONNECT_WRITE_FORBIDDEN";
    };
};

DEFINE INDEX OVERWRITE connect_app_scope ON TABLE connect_app FIELDS tenant, connector;
