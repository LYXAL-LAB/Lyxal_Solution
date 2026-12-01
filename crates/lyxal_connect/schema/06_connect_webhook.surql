-- ============================================================================
-- TABLE  : connect_webhook
-- MODULE : lyxal_connect
-- RÔLE   : Points d'arrivée des webhooks entrants (adresse opaque /api/v1/connect/webhooks/<clé>)
-- ============================================================================
-- La clé de l'adresse est tirée par l'hôte (OsRng, 128 bits au moins) ; seule son empreinte
-- SHA-256 est rangée, illisible (FOR select NONE). Le secret de signature est dans
-- lyxal_secrets (secret_path), détruit aussitôt que le point est retiré ou expire. Rattaché à une
-- connexion (abonnement, manuel), à une application (webhook d'application routé par compte), ou
-- à la seule organisation pour un connecteur de réception sans service à appeler (webhook
-- générique).

DEFINE TABLE OVERWRITE connect_webhook
    TYPE NORMAL
    SCHEMAFULL
    PERMISSIONS
        FOR select WHERE fn::connect_can({ action: "worker" }) OR fn::connect_can({ action: "webhook_manage", tenant: tenant })
        FOR create WHERE fn::connect_can({ action: "webhook_manage", tenant: tenant })
        FOR update WHERE fn::connect_can({ action: "worker" }) OR fn::connect_can({ action: "webhook_manage", tenant: tenant })
        FOR delete NONE
    COMMENT "Points d'arrivée des webhooks entrants (sans secret)";

DEFINE FIELD OVERWRITE tenant ON TABLE connect_webhook TYPE option<record<auth_organization>> REFERENCE ON DELETE CASCADE READONLY COMMENT "Organisation (NONE : webhook d'une application de l'installation)";
DEFINE FIELD OVERWRITE connection ON TABLE connect_webhook TYPE option<record<connect_connection>> READONLY COMMENT "Connexion (abonnement, webhook manuel)";
DEFINE FIELD OVERWRITE app ON TABLE connect_webhook TYPE option<record<connect_app>> READONLY COMMENT "Application (webhook d'application)";
DEFINE FIELD OVERWRITE connector ON TABLE connect_webhook TYPE string READONLY COMMENT "Connecteur";
DEFINE FIELD OVERWRITE major ON TABLE connect_webhook TYPE int READONLY COMMENT "Version majeure";
DEFINE FIELD OVERWRITE trigger ON TABLE connect_webhook TYPE string READONLY COMMENT "Déclencheur des données du connecteur";
DEFINE FIELD OVERWRITE kind ON TABLE connect_webhook
    TYPE string
    READONLY
    ASSERT $value IN ["webhook_app", "webhook_subscription", "webhook_manual"]
    COMMENT "Sorte du déclencheur";
DEFINE FIELD OVERWRITE verification ON TABLE connect_webhook TYPE string READONLY COMMENT "Schéma de vérification (liste fermée du binaire)";
DEFINE FIELD OVERWRITE key_hash ON TABLE connect_webhook
    TYPE string
    READONLY
    PERMISSIONS FOR select NONE
    COMMENT "SHA-256 (hexadécimal) de la clé de l'adresse (illisible)";
DEFINE FIELD OVERWRITE secret_path ON TABLE connect_webhook TYPE string READONLY COMMENT "Chemin du secret de signature dans lyxal_secrets";
DEFINE FIELD OVERWRITE config ON TABLE connect_webhook TYPE object FLEXIBLE DEFAULT {} READONLY COMMENT "Configuration non secrète du déclencheur (agenda suivi, événements Stripe…), validée par le schéma config du déclencheur";
DEFINE FIELD OVERWRITE subscription_id ON TABLE connect_webhook TYPE option<string> COMMENT "Identifiant de l'abonnement chez le fournisseur (canal Google, abonnement Microsoft, point d'arrivée Stripe créé par l'API)";
DEFINE FIELD OVERWRITE subscription_resource ON TABLE connect_webhook TYPE option<string> COMMENT "Ressource de l'abonnement chez le fournisseur (resourceId d'un canal Google)";
DEFINE FIELD OVERWRITE expires_at ON TABLE connect_webhook TYPE option<datetime> COMMENT "Expiration de l'abonnement chez le fournisseur";
DEFINE FIELD OVERWRITE renewed_at ON TABLE connect_webhook TYPE option<datetime> COMMENT "Dernier renouvellement (ou création chez le fournisseur)";
DEFINE FIELD OVERWRITE renew_requested_at ON TABLE connect_webhook TYPE option<datetime> COMMENT "Renouvellement demandé par le fournisseur (notification de cycle de vie Microsoft), effacé au renouvellement";
DEFINE FIELD OVERWRITE secret_destroyed_at ON TABLE connect_webhook TYPE option<datetime> COMMENT "Destruction du secret de signature (point retiré ou expiré)";
DEFINE FIELD OVERWRITE subscriber ON TABLE connect_webhook TYPE option<object> COMMENT "Abonné : { module, ref }";
DEFINE FIELD OVERWRITE subscriber.module ON TABLE connect_webhook TYPE string COMMENT "Module abonné";
DEFINE FIELD OVERWRITE subscriber.ref ON TABLE connect_webhook TYPE option<string> COMMENT "Référence propre à l'abonné";
DEFINE FIELD OVERWRITE state ON TABLE connect_webhook
    TYPE string
    DEFAULT "active"
    ASSERT $value IN ["active", "expired", "deleted"]
    COMMENT "active, expired ou deleted";
DEFINE FIELD OVERWRITE created_by ON TABLE connect_webhook TYPE string READONLY COMMENT "Auteur";
DEFINE FIELD OVERWRITE created_at ON TABLE connect_webhook TYPE datetime DEFAULT time::now() READONLY COMMENT "Création";
DEFINE FIELD OVERWRITE updated_at ON TABLE connect_webhook TYPE datetime VALUE time::now() COMMENT "Dernière modification";

-- Garde des champs : hors session système et connect.worker, création conforme et retrait
-- seulement (fn::connect_webhook_write_allowed)
DEFINE EVENT OVERWRITE connect_webhook_fields_guard ON TABLE connect_webhook
WHEN $event IN ["CREATE", "UPDATE"] AND !fn::connect_can({ action: "worker" })
THEN {
    IF !fn::connect_webhook_write_allowed(IF $event = "CREATE" { NONE } ELSE { $before }, $after) {
        THROW "CONNECT_WRITE_FORBIDDEN";
    };
};

DEFINE INDEX OVERWRITE connect_webhook_key ON TABLE connect_webhook FIELDS key_hash UNIQUE;
DEFINE INDEX OVERWRITE connect_webhook_tenant ON TABLE connect_webhook FIELDS tenant, state;
