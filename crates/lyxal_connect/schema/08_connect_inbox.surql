-- ============================================================================
-- TABLE  : connect_inbox
-- MODULE : lyxal_connect
-- RÔLE   : Boîte d'arrivée : messages reçus et vérifiés, éléments trouvés par interrogation,
--          une fois chacun
-- ============================================================================
-- Écrite par fn::connect_inbox_record (webhook : session système, après vérification de la
-- signature par l'hôte) et par fn::connect_poll_commit (nouveautés d'un abonnement
-- d'interrogation). Déduplication par l'index unique [source, identifiant chez le fournisseur]
-- (source : le point d'arrivée ou l'abonnement d'interrogation).
-- Le corps (objet JSON borné) est gardé inbox_retention_days jours (7 par défaut) puis purgé ;
-- il n'est jamais recopié dans un événement.

DEFINE TABLE OVERWRITE connect_inbox
    TYPE NORMAL
    SCHEMAFULL
    PERMISSIONS
        FOR select, update WHERE fn::connect_can({ action: "worker" }) OR fn::connect_can({ action: "webhook_manage", tenant: tenant })
        FOR create NONE
        FOR delete WHERE fn::connect_can({ action: "worker" })
    COMMENT "Messages reçus et vérifiés des webhooks entrants";

DEFINE FIELD OVERWRITE tenant ON TABLE connect_inbox TYPE option<record<auth_organization>> REFERENCE ON DELETE CASCADE READONLY COMMENT "Organisation";
DEFINE FIELD OVERWRITE webhook ON TABLE connect_inbox TYPE option<record<connect_webhook>> READONLY COMMENT "Point d'arrivée (message reçu par webhook)";
DEFINE FIELD OVERWRITE poll ON TABLE connect_inbox TYPE option<record<connect_poll_state>> READONLY COMMENT "Abonnement d'interrogation (élément trouvé par interrogation)";
DEFINE FIELD OVERWRITE source ON TABLE connect_inbox TYPE record<connect_webhook | connect_poll_state> READONLY COMMENT "Source : le point d'arrivée ou l'abonnement d'interrogation (clé de la déduplication)";
DEFINE FIELD OVERWRITE connection ON TABLE connect_inbox TYPE option<record<connect_connection>> READONLY COMMENT "Connexion (routage d'un webhook d'application compris)";
DEFINE FIELD OVERWRITE provider_event_id ON TABLE connect_inbox TYPE string READONLY COMMENT "Identifiant de l'événement chez le fournisseur (clé de l'élément pour une interrogation)";
DEFINE FIELD OVERWRITE event_type ON TABLE connect_inbox TYPE option<string> READONLY COMMENT "Type d'événement chez le fournisseur";
DEFINE FIELD OVERWRITE body_hash ON TABLE connect_inbox TYPE string READONLY COMMENT "SHA-256 (hexadécimal) du corps reçu";
DEFINE FIELD OVERWRITE body ON TABLE connect_inbox TYPE object FLEXIBLE READONLY COMMENT "Corps reçu (objet JSON borné ; un élément d'un lot pour un déclencheur qui en reçoit plusieurs ; données de l'élément rendues par la fonction de réponse pour une interrogation)";
DEFINE FIELD OVERWRITE headers ON TABLE connect_inbox TYPE option<object> FLEXIBLE READONLY COMMENT "En-têtes gardés, déclarés par le déclencheur (keep_headers : X-Goog-Resource-State…), jamais un en-tête de signature ni de jeton";
DEFINE FIELD OVERWRITE state ON TABLE connect_inbox
    TYPE string
    DEFAULT "received"
    ASSERT $value IN ["received", "dispatched", "failed"]
    COMMENT "received, dispatched ou failed";
DEFINE FIELD OVERWRITE received_at ON TABLE connect_inbox TYPE datetime DEFAULT time::now() READONLY COMMENT "Réception";
DEFINE FIELD OVERWRITE acknowledged_at ON TABLE connect_inbox TYPE option<datetime> COMMENT "Traitement constaté par l'abonné";

-- Garde des champs : hors session système et connect.worker, prise en compte seulement
-- (fn::connect_inbox_write_allowed)
DEFINE EVENT OVERWRITE connect_inbox_fields_guard ON TABLE connect_inbox
WHEN $event = "UPDATE" AND !fn::connect_can({ action: "worker" })
THEN {
    IF !fn::connect_inbox_write_allowed($before, $after) {
        THROW "CONNECT_WRITE_FORBIDDEN";
    };
};

DEFINE INDEX OVERWRITE connect_inbox_dedup ON TABLE connect_inbox FIELDS source, provider_event_id UNIQUE;
DEFINE INDEX OVERWRITE connect_inbox_received ON TABLE connect_inbox FIELDS received_at;
