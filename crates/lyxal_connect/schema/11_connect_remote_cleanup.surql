-- ============================================================================
-- TABLE  : connect_remote_cleanup
-- MODULE : lyxal_connect
-- RÔLE   : Suppressions chez le fournisseur restées en échec, reprises par connect.purge
-- ============================================================================
-- Plan §5.5. Quand la suppression d'un abonnement chez le fournisseur échoue au retrait d'un point
-- d'arrivée ou à la suppression d'une connexion (canal Google, abonnement Microsoft Graph, point
-- Stripe créé par l'API, abonnements du lot B ; ancien abonnement d'une rotation), une ligne est
-- écrite ici AVANT la destruction des secrets (fn::connect_webhook_remote_delete_record,
-- fn::connect_webhook_previous_removed). La tâche connect.purge la reprend
-- (fn::connect_remote_cleanup_claim, réservation sous bail à génération, une à la fois ; issue notée par
-- fn::connect_remote_cleanup_record) avec un recul exponentiel (5 minutes, doublé à chaque échec,
-- 24 heures au plus), tant que le jeton de la connexion existe, jusqu'à l'échéance (7 jours après
-- le premier échec) : au-delà, la suppression est abandonnée (événement
-- connect.webhook.remote_cleanup_failed, code CONNECT_CLEANUP_EXHAUSTED). Une ligne n'existe que
-- tant que la suppression reste à faire : supprimée dès la réussite, ou à l'abandon. Le jeton d'une
-- connexion supprimée qui a des suppressions à reprendre est gardé (cleanup_until de la connexion,
-- 7 jours au plus) puis révoqué et détruit. Aucun secret : identifiant de l'abonnement chez le
-- fournisseur, données du déclencheur (schéma et options d'abonnement, jamais de valeur saisie),
-- configuration non secrète du point d'arrivée. Écrite par la session système seulement.

DEFINE TABLE OVERWRITE connect_remote_cleanup
    TYPE NORMAL
    SCHEMAFULL
    PERMISSIONS
        FOR select WHERE fn::connect_can({ action: "worker" }) OR fn::connect_can({ action: "webhook_manage", tenant: tenant })
        FOR create, update, delete WHERE fn::connect_can({ action: "worker" })
    COMMENT "Suppressions chez le fournisseur restées en échec, reprises par la tâche connect.purge (sans secret)";

DEFINE FIELD OVERWRITE tenant ON TABLE connect_remote_cleanup TYPE record<auth_organization> REFERENCE ON DELETE CASCADE READONLY COMMENT "Organisation";
DEFINE FIELD OVERWRITE connection ON TABLE connect_remote_cleanup TYPE record<connect_connection> READONLY COMMENT "Connexion dont le jeton sert à la suppression";
DEFINE FIELD OVERWRITE webhook ON TABLE connect_remote_cleanup TYPE record<connect_webhook> READONLY COMMENT "Point d'arrivée retiré (journal)";
DEFINE FIELD OVERWRITE connector ON TABLE connect_remote_cleanup TYPE string READONLY COMMENT "Connecteur";
DEFINE FIELD OVERWRITE major ON TABLE connect_remote_cleanup TYPE int READONLY COMMENT "Version majeure";
DEFINE FIELD OVERWRITE trigger ON TABLE connect_remote_cleanup TYPE string READONLY COMMENT "Déclencheur du point d'arrivée";
DEFINE FIELD OVERWRITE subscription ON TABLE connect_remote_cleanup
    TYPE string
    READONLY
    ASSERT $value IN ["google_watch", "ms_graph_subscription", "stripe_webhook_endpoint", "github_hook", "shopify_webhook_subscription", "brevo_webhook", "qonto_webhook_subscription", "pennylane_webhook_subscription"]
    COMMENT "Schéma d'abonnement de la liste fermée (suppression faite en Rust)";
DEFINE FIELD OVERWRITE trigger_data ON TABLE connect_remote_cleanup TYPE object FLEXIBLE READONLY COMMENT "Données du déclencheur au moment de l'échec (schéma et options d'abonnement : chemins, événements) ; jamais de secret";
DEFINE FIELD OVERWRITE config ON TABLE connect_remote_cleanup TYPE object FLEXIBLE DEFAULT {} READONLY COMMENT "Configuration non secrète du point d'arrivée (segments :nom des chemins)";
DEFINE FIELD OVERWRITE subscription_id ON TABLE connect_remote_cleanup
    TYPE string
    READONLY
    ASSERT string::len($value) >= 1 AND string::len($value) <= 512
    COMMENT "Identifiant de l'abonnement chez le fournisseur";
DEFINE FIELD OVERWRITE subscription_resource ON TABLE connect_remote_cleanup
    TYPE option<string>
    READONLY
    ASSERT $value IS NONE OR string::len($value) <= 512
    COMMENT "Ressource de l'abonnement (resourceId d'un canal Google)";
DEFINE FIELD OVERWRITE previous ON TABLE connect_remote_cleanup TYPE bool DEFAULT false READONLY COMMENT "Ancien abonnement recréé par une rotation";
DEFINE FIELD OVERWRITE attempts ON TABLE connect_remote_cleanup TYPE int ASSERT $value >= 1 COMMENT "Essais en échec (le premier : celui du retrait ou de la suppression)";
DEFINE FIELD OVERWRITE next_attempt_at ON TABLE connect_remote_cleanup TYPE datetime COMMENT "Prochain essai (recul exponentiel)";
DEFINE FIELD OVERWRITE deadline ON TABLE connect_remote_cleanup TYPE datetime READONLY COMMENT "Échéance des reprises (7 jours après le premier échec) : abandon au-delà";
DEFINE FIELD OVERWRITE last_code ON TABLE connect_remote_cleanup TYPE option<string> ASSERT $value IS NONE OR string::len($value) <= 128 COMMENT "Code du dernier échec (sans détail sensible)";
DEFINE FIELD OVERWRITE state ON TABLE connect_remote_cleanup
    TYPE string
    DEFAULT "pending"
    ASSERT $value IN ["pending", "abandoned"]
    COMMENT "pending : à reprendre ; abandoned : abandon noté (événement connect.webhook.remote_cleanup_failed), la ligne est supprimée dans la même transaction";
DEFINE FIELD OVERWRITE claim_node ON TABLE connect_remote_cleanup TYPE option<string> COMMENT "Nœud qui tient la réservation de l'essai";
DEFINE FIELD OVERWRITE claim_until ON TABLE connect_remote_cleanup TYPE option<datetime> COMMENT "Fin de la réservation";
DEFINE FIELD OVERWRITE claim_generation ON TABLE connect_remote_cleanup TYPE int DEFAULT 0 COMMENT "Génération de la réservation (croissante ; issue refusée à une génération dépassée : CONNECT_CLEANUP_FENCED)";
DEFINE FIELD OVERWRITE created_at ON TABLE connect_remote_cleanup TYPE datetime DEFAULT time::now() READONLY COMMENT "Premier échec";
DEFINE FIELD OVERWRITE updated_at ON TABLE connect_remote_cleanup TYPE datetime VALUE time::now() COMMENT "Dernière modification";

DEFINE INDEX OVERWRITE connect_remote_cleanup_unique ON TABLE connect_remote_cleanup FIELDS webhook, subscription_id UNIQUE;
DEFINE INDEX OVERWRITE connect_remote_cleanup_due ON TABLE connect_remote_cleanup FIELDS next_attempt_at;
DEFINE INDEX OVERWRITE connect_remote_cleanup_deadline ON TABLE connect_remote_cleanup FIELDS deadline;
DEFINE INDEX OVERWRITE connect_remote_cleanup_connection ON TABLE connect_remote_cleanup FIELDS connection;
