-- ============================================================================
-- TABLE  : connect_webhook
-- MODULE : lyxal_connect
-- RÔLE   : Points d'arrivée des webhooks entrants (adresse opaque /api/v1/connect/webhooks/<clé>)
-- ============================================================================
-- La clé de l'adresse est tirée par l'hôte (OsRng, 128 bits au moins) ; seule son empreinte
-- SHA-256 est rangée, illisible (FOR select NONE). Le secret de signature est dans
-- lyxal_secrets (secret_path), détruit aussitôt que le point est retiré ou expire. Rotation sans
-- coupure (PR A4) : nouveau secret rangé à un autre chemin (rotation en attente), puis l'ancien
-- reste accepté jusqu'à previous_valid_until et est détruit par la tâche connect.purge ; un
-- abonnement recréé chez le fournisseur garde l'ancien (previous_subscription) jusqu'à la fin du
-- chevauchement, où la même tâche le supprime au mieux avant de détruire l'ancien secret
-- (décision du CTO du 2026-12-02). Rattaché à une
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
DEFINE FIELD OVERWRITE secret_path ON TABLE connect_webhook TYPE string COMMENT "Chemin du secret de signature en service dans lyxal_secrets (changé par la seule bascule d'une rotation, session système)";
DEFINE FIELD OVERWRITE config ON TABLE connect_webhook TYPE object FLEXIBLE DEFAULT {} READONLY COMMENT "Configuration non secrète du déclencheur (agenda suivi, événements Stripe…), validée par le schéma config du déclencheur";
DEFINE FIELD OVERWRITE subscription_id ON TABLE connect_webhook TYPE option<string> COMMENT "Identifiant de l'abonnement chez le fournisseur (canal Google, abonnement Microsoft, point d'arrivée Stripe créé par l'API)";
DEFINE FIELD OVERWRITE subscription_resource ON TABLE connect_webhook TYPE option<string> COMMENT "Ressource de l'abonnement chez le fournisseur (resourceId d'un canal Google)";
DEFINE FIELD OVERWRITE expires_at ON TABLE connect_webhook TYPE option<datetime> COMMENT "Expiration de l'abonnement chez le fournisseur";
DEFINE FIELD OVERWRITE renewed_at ON TABLE connect_webhook TYPE option<datetime> COMMENT "Dernier renouvellement (ou création chez le fournisseur)";
DEFINE FIELD OVERWRITE renew_requested_at ON TABLE connect_webhook TYPE option<datetime> COMMENT "Renouvellement demandé par le fournisseur (notification de cycle de vie Microsoft), effacé au renouvellement";
DEFINE FIELD OVERWRITE secret_destroyed_at ON TABLE connect_webhook TYPE option<datetime> COMMENT "Destruction du secret de signature (point retiré ou expiré)";
DEFINE FIELD OVERWRITE previous_secret_path ON TABLE connect_webhook TYPE option<string> COMMENT "Rotation : chemin de l'ancien secret de signature, encore accepté jusqu'à previous_valid_until, puis détruit (tâche connect.purge)";
DEFINE FIELD OVERWRITE previous_valid_until ON TABLE connect_webhook TYPE option<datetime> COMMENT "Rotation : fin du chevauchement (ancien secret refusé au-delà)";
DEFINE FIELD OVERWRITE previous_subscription ON TABLE connect_webhook
    TYPE option<{ subscription_id: string, resource: option<string>, expires_at: option<datetime>, attempts: int, failed_at: option<datetime> }>
    COMMENT "Rotation qui a recréé l'abonnement chez le fournisseur (canal Google, abonnement Microsoft, point Stripe, Qonto, Pennylane) : ancien abonnement (identifiant, ressource, échéance) gardé pendant le chevauchement pour que ses renvois ne soient pas perdus, jamais renouvelé ; supprimé au mieux chez le fournisseur à la fin du chevauchement par la tâche connect.purge avant la destruction de l'ancien secret (décision du CTO du 2026-12-02), ou au retrait du point et à la suppression de la connexion ; échecs comptés (attempts, failed_at), abandon après trois essais (previous_subscriptions_abandoned) ; écrit par la seule session système";
DEFINE FIELD OVERWRITE previous_subscriptions_abandoned ON TABLE connect_webhook TYPE int DEFAULT 0 ASSERT $value >= 0 COMMENT "Anciens abonnements dont la suppression chez le fournisseur a été abandonnée (journal : webhook.remote_delete, outcome abandoned)";
DEFINE FIELD OVERWRITE rotation ON TABLE connect_webhook
    TYPE option<{ secret_path: string, overlap: duration, requested_by: string, requested_at: datetime, remote_at: option<datetime> }>
    COMMENT "Rotation en attente : chemin du nouveau secret (rangé par l'hôte, accepté dès son rangement), chevauchement demandé, auteur, demande, envoi du nouveau secret à un abonnement modifié en place (remote_at, posé avant l'écriture chez le fournisseur : la rotation n'est plus jamais abandonnée sans confirmation que le fournisseur a gardé l'ancien) ; effacée à la bascule ou à l'abandon";
DEFINE FIELD OVERWRITE rotation_unsettled_at ON TABLE connect_webhook TYPE option<datetime> COMMENT "Bascule dont l'écriture en place chez le fournisseur (crochet GitHub, webhook Brevo) n'est pas confirmée : ancien et nouveau secrets acceptés, ancien jamais détruit, jusqu'à la confirmation (nouveau secret réécrit par la tâche connect.webhook_renew)";
DEFINE FIELD OVERWRITE rotations_unsettled ON TABLE connect_webhook TYPE int DEFAULT 0 ASSERT $value >= 0 COMMENT "Bascules à issue inconnue chez le fournisseur (journal : webhook.rotate_unsettled)";
DEFINE FIELD OVERWRITE rotations ON TABLE connect_webhook TYPE int DEFAULT 0 ASSERT $value >= 0 COMMENT "Rotations commencées (rang du chemin du secret suivant)";
DEFINE FIELD OVERWRITE url_reveals ON TABLE connect_webhook TYPE int DEFAULT 0 ASSERT $value >= 0 COMMENT "Réaffichages de l'adresse (chacun journalisé : webhook.url_reveal)";
DEFINE FIELD OVERWRITE url_revealed_at ON TABLE connect_webhook TYPE option<datetime> COMMENT "Dernier réaffichage de l'adresse";
DEFINE FIELD OVERWRITE secret_learned_at ON TABLE connect_webhook TYPE option<datetime> COMMENT "Secret de signature reçu à la poignée de main (origine handshake : Asana, Notion) et rangé, une seule fois (posé après le rangement réussi)";
DEFINE FIELD OVERWRITE secret_learning ON TABLE connect_webhook
    TYPE option<{ token: string, until: datetime }>
    COMMENT "Rangement en cours du secret reçu à la poignée de main : jeton de la réservation et échéance (5 minutes) ; une réservation échue (arrêt du nœud) est reprise par la poignée de main suivante ; effacée à la confirmation ou à la levée";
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
DEFINE INDEX OVERWRITE connect_webhook_previous ON TABLE connect_webhook FIELDS previous_valid_until;
