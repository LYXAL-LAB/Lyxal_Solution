-- ============================================================================
-- TABLE  : connect_oauth_session
-- MODULE : lyxal_connect
-- RÔLE   : État temporaire d'un parcours d'autorisation OAuth (10 minutes, usage unique)
-- ============================================================================
-- Créée par fn::connect_oauth_begin (session de l'utilisateur), consommée par
-- fn::connect_oauth_consume (session système). L'empreinte du state, le vérificateur PKCE et
-- l'empreinte du témoin de navigateur sont illisibles (FOR select NONE) : seule la session
-- système les lit. Purgée par fn::connect_purge_due.

DEFINE TABLE OVERWRITE connect_oauth_session
    TYPE NORMAL
    SCHEMAFULL
    PERMISSIONS
        FOR select WHERE fn::connect_can({ action: "worker" }) OR fn::connect_can({ action: "connection_create", tenant: tenant }) OR fn::connect_can({ action: "connection_manage", tenant: tenant })
        FOR create WHERE fn::connect_can({ action: "connection_create", tenant: tenant }) OR fn::connect_can({ action: "connection_manage", tenant: tenant })
        FOR update NONE
        FOR delete WHERE fn::connect_can({ action: "worker" })
    COMMENT "Sessions d'autorisation OAuth (10 min, usage unique)";

DEFINE FIELD OVERWRITE tenant ON TABLE connect_oauth_session TYPE record<auth_organization> REFERENCE ON DELETE CASCADE READONLY COMMENT "Organisation";
DEFINE FIELD OVERWRITE identity ON TABLE connect_oauth_session TYPE record<auth_identity> READONLY COMMENT "Identité qui autorise (propriétaire de la connexion)";
DEFINE FIELD OVERWRITE session ON TABLE connect_oauth_session TYPE record<auth_session> READONLY COMMENT "Session lyxal_auth qui a ouvert le parcours";
DEFINE FIELD OVERWRITE connector ON TABLE connect_oauth_session TYPE string READONLY COMMENT "Connecteur";
DEFINE FIELD OVERWRITE major ON TABLE connect_oauth_session TYPE int READONLY COMMENT "Version majeure";
DEFINE FIELD OVERWRITE app ON TABLE connect_oauth_session TYPE record<connect_app> READONLY COMMENT "Application OAuth";
DEFINE FIELD OVERWRITE connection ON TABLE connect_oauth_session TYPE option<record<connect_connection>> READONLY COMMENT "Connexion à réautoriser (NONE : nouvelle connexion)";
DEFINE FIELD OVERWRITE connection_key ON TABLE connect_oauth_session TYPE string READONLY COMMENT "Clé de la connexion à créer ou à réautoriser (chemin du secret)";
DEFINE FIELD OVERWRITE scopes ON TABLE connect_oauth_session TYPE array<string> READONLY COMMENT "Portées demandées";
DEFINE FIELD OVERWRITE return_to ON TABLE connect_oauth_session TYPE string READONLY COMMENT "Chemin relatif de la console où revenir";
DEFINE FIELD OVERWRITE label ON TABLE connect_oauth_session TYPE option<string> READONLY COMMENT "Libellé de la nouvelle connexion";
DEFINE FIELD OVERWRITE address ON TABLE connect_oauth_session TYPE object FLEXIBLE DEFAULT {} READONLY COMMENT "Valeurs des étiquettes d'adresse config vérifiées au début (décision L42), reprises par la connexion";
DEFINE FIELD OVERWRITE config ON TABLE connect_oauth_session TYPE object FLEXIBLE DEFAULT {} READONLY COMMENT "Configuration non secrète d'une nouvelle connexion (adresse de base du connecteur HTTP générique), vérifiée au début comme à la création d'une connexion et recopiée par la connexion créée ; vide pour une réautorisation (la connexion garde la sienne)";
DEFINE FIELD OVERWRITE state_hash ON TABLE connect_oauth_session
    TYPE string
    READONLY
    PERMISSIONS FOR select NONE
    COMMENT "SHA-256 (hexadécimal) du state remis au fournisseur (illisible)";
DEFINE FIELD OVERWRITE code_verifier ON TABLE connect_oauth_session
    TYPE option<string>
    READONLY
    PERMISSIONS FOR select NONE
    COMMENT "Vérificateur PKCE (illisible ; NONE si la définition dit pkce = none)";
DEFINE FIELD OVERWRITE browser_hash ON TABLE connect_oauth_session
    TYPE string
    READONLY
    PERMISSIONS FOR select NONE
    COMMENT "SHA-256 (hexadécimal) du témoin de navigateur (illisible)";
DEFINE FIELD OVERWRITE expires_at ON TABLE connect_oauth_session TYPE datetime READONLY COMMENT "Échéance (10 min)";
DEFINE FIELD OVERWRITE consumed_at ON TABLE connect_oauth_session TYPE option<datetime> COMMENT "Consommation (usage unique)";
DEFINE FIELD OVERWRITE outcome ON TABLE connect_oauth_session TYPE option<string> COMMENT "Issue : completed ou code d'erreur";
DEFINE FIELD OVERWRITE created_at ON TABLE connect_oauth_session TYPE datetime DEFAULT time::now() READONLY COMMENT "Ouverture";

-- Garde : un parcours créé directement est celui de l'appelant (fn::connect_oauth_write_allowed)
DEFINE EVENT OVERWRITE connect_oauth_session_guard ON TABLE connect_oauth_session
WHEN $event = "CREATE" AND !fn::connect_caller().system
THEN {
    IF !fn::connect_oauth_write_allowed($after) {
        THROW "CONNECT_WRITE_FORBIDDEN";
    };
};

DEFINE INDEX OVERWRITE connect_oauth_session_state ON TABLE connect_oauth_session FIELDS state_hash UNIQUE;
