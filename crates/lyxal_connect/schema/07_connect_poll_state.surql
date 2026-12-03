-- ============================================================================
-- TABLE  : connect_poll_state
-- MODULE : lyxal_connect
-- RÔLE   : Abonnements d'interrogation (déclencheurs polling, décision L21)
-- ============================================================================
-- Un abonnement d'interrogation lie une connexion à un déclencheur polling de son connecteur
-- (avec la configuration de ce déclencheur). La tâche connect.poll le réserve sous bail à
-- génération (claim_*, comme le renouvellement des jetons), appelle l'opération de liste du
-- déclencheur, puis fn::connect_poll_commit range les nouveautés (déduplication déclarée par le
-- déclencheur : clé unique ou plus grand horodatage, fenêtre des clés déjà vues) dans la boîte
-- d'arrivée, garde le curseur du fournisseur et fixe la prochaine passe. Premier passage : le
-- curseur courant est pris sans signaler l'existant (primed_at). Aucun secret, aucun corps : le
-- curseur est une valeur du fournisseur (historyId de Gmail, syncToken de l'agenda), les clés
-- vues des identifiants. Écrite par la session système après sa création, sauf l'intervalle
-- (fn::connect_trigger_update, garde des champs) ; supprimée au désabonnement et avec sa connexion.

DEFINE TABLE OVERWRITE connect_poll_state
    TYPE NORMAL
    SCHEMAFULL
    PERMISSIONS
        FOR select WHERE fn::connect_can({ action: "worker" }) OR fn::connect_can({ action: "webhook_manage", tenant: tenant })
        FOR create WHERE fn::connect_can({ action: "webhook_manage", tenant: tenant })
        FOR update WHERE fn::connect_can({ action: "worker" }) OR fn::connect_can({ action: "webhook_manage", tenant: tenant })
        FOR delete WHERE fn::connect_can({ action: "worker" }) OR fn::connect_can({ action: "webhook_manage", tenant: tenant })
    COMMENT "Abonnements d'interrogation des déclencheurs polling (sans secret)";

DEFINE FIELD OVERWRITE tenant ON TABLE connect_poll_state TYPE record<auth_organization> REFERENCE ON DELETE CASCADE READONLY COMMENT "Organisation";
DEFINE FIELD OVERWRITE connection ON TABLE connect_poll_state TYPE record<connect_connection> READONLY COMMENT "Connexion interrogée";
DEFINE FIELD OVERWRITE connector ON TABLE connect_poll_state TYPE string READONLY COMMENT "Connecteur";
DEFINE FIELD OVERWRITE major ON TABLE connect_poll_state TYPE int READONLY COMMENT "Version majeure";
DEFINE FIELD OVERWRITE trigger ON TABLE connect_poll_state TYPE string READONLY COMMENT "Déclencheur polling des données du connecteur";
DEFINE FIELD OVERWRITE config ON TABLE connect_poll_state TYPE object FLEXIBLE DEFAULT {} READONLY COMMENT "Configuration non secrète du déclencheur (libellé Gmail, agenda suivi…), validée par son schéma config et remise en entrées de l'opération de liste";
DEFINE FIELD OVERWRITE config_key ON TABLE connect_poll_state TYPE string READONLY COMMENT "SHA-256 de la configuration (un seul abonnement par connexion, déclencheur et configuration)";
DEFINE FIELD OVERWRITE dedup ON TABLE connect_poll_state
    TYPE string
    READONLY
    ASSERT $value IN ["key", "timestamp"]
    COMMENT "Déduplication déclarée par le déclencheur : key (clé unique de chaque élément) ou timestamp (plus grand horodatage vu, et clé)";
DEFINE FIELD OVERWRITE interval_seconds ON TABLE connect_poll_state
    TYPE int
    ASSERT $value >= 60 AND $value <= 86400
    COMMENT "Intervalle entre deux passes, en secondes (60 à 86 400)";
DEFINE FIELD OVERWRITE cursor ON TABLE connect_poll_state
    TYPE option<string>
    ASSERT $value IS NONE OR string::len($value) <= 4096
    COMMENT "Curseur du fournisseur après la dernière passe terminée (historyId, syncToken…) ; NONE : aucun";
DEFINE FIELD OVERWRITE page ON TABLE connect_poll_state TYPE option<object> FLEXIBLE COMMENT "Page suivante d'une passe inachevée (rendue par la fonction de réponse : next), reprise à la passe suivante avec le même curseur";
DEFINE FIELD OVERWRITE primed_at ON TABLE connect_poll_state TYPE option<datetime> COMMENT "Fin du premier passage (curseur pris sans signaler l'existant) ; NONE : premier passage à faire";
DEFINE FIELD OVERWRITE seen ON TABLE connect_poll_state TYPE array<string> DEFAULT [] COMMENT "Fenêtre des dernières clés vues (500 au plus), pour ne signaler un élément qu'une fois";
DEFINE FIELD OVERWRITE high_water ON TABLE connect_poll_state TYPE option<datetime> COMMENT "Repère de la déduplication timestamp : plus grand horodatage vu par les passes terminées, fixe pendant une passe (élément plus ancien écarté)";
DEFINE FIELD OVERWRITE pass_high_water ON TABLE connect_poll_state TYPE option<datetime> COMMENT "Plus grand horodatage vu par la passe en cours (toutes ses pages, même reprise à une autre exécution de la tâche), promu dans high_water à la fin de la passe ; NONE hors passe";
DEFINE FIELD OVERWRITE next_run_at ON TABLE connect_poll_state TYPE datetime COMMENT "Prochaine passe";
DEFINE FIELD OVERWRITE last_run_at ON TABLE connect_poll_state TYPE option<datetime> COMMENT "Dernière réservation";
DEFINE FIELD OVERWRITE last_success_at ON TABLE connect_poll_state TYPE option<datetime> COMMENT "Dernière passe réussie";
DEFINE FIELD OVERWRITE last_error_code ON TABLE connect_poll_state TYPE option<string> COMMENT "Code de la dernière passe en échec (sans détail sensible)";
DEFINE FIELD OVERWRITE failures ON TABLE connect_poll_state TYPE int DEFAULT 0 COMMENT "Passes en échec de suite (remis à 0 par une passe réussie)";
DEFINE FIELD OVERWRITE items_total ON TABLE connect_poll_state TYPE int DEFAULT 0 COMMENT "Éléments signalés depuis l'abonnement";
DEFINE FIELD OVERWRITE batch ON TABLE connect_poll_state TYPE option<object> FLEXIBLE COMMENT "Dernier lot signalé : { seq, count, inbox } (source de l'événement connect.trigger.items)";
DEFINE FIELD OVERWRITE batch_seq ON TABLE connect_poll_state TYPE int DEFAULT 0 COMMENT "Numéro du dernier lot signalé";
DEFINE FIELD OVERWRITE cursor_resets ON TABLE connect_poll_state TYPE int DEFAULT 0 COMMENT "Curseurs refusés par le fournisseur puis repris neufs (événement connect.trigger.cursor_reset)";
DEFINE FIELD OVERWRITE claim_node ON TABLE connect_poll_state TYPE option<string> COMMENT "Nœud qui tient la réservation";
DEFINE FIELD OVERWRITE claim_until ON TABLE connect_poll_state TYPE option<datetime> COMMENT "Fin de la réservation";
DEFINE FIELD OVERWRITE claim_generation ON TABLE connect_poll_state TYPE int DEFAULT 0 COMMENT "Génération de la réservation (croissante ; écriture refusée à une génération dépassée : CONNECT_POLL_FENCED)";
DEFINE FIELD OVERWRITE subscriber ON TABLE connect_poll_state TYPE option<object> COMMENT "Abonné : { module, ref }";
DEFINE FIELD OVERWRITE subscriber.module ON TABLE connect_poll_state TYPE string COMMENT "Module abonné";
DEFINE FIELD OVERWRITE subscriber.ref ON TABLE connect_poll_state TYPE option<string> COMMENT "Référence propre à l'abonné";
DEFINE FIELD OVERWRITE created_by ON TABLE connect_poll_state TYPE string READONLY COMMENT "Auteur (identité au nom de qui l'opération de liste est appelée)";
DEFINE FIELD OVERWRITE created_at ON TABLE connect_poll_state TYPE datetime DEFAULT time::now() READONLY COMMENT "Création";
DEFINE FIELD OVERWRITE updated_at ON TABLE connect_poll_state TYPE datetime VALUE time::now() COMMENT "Dernière modification";

-- Garde des champs : hors session système et connect.worker, création conforme et modification
-- de l'intervalle seulement (fn::connect_poll_write_allowed)
DEFINE EVENT OVERWRITE connect_poll_state_fields_guard ON TABLE connect_poll_state
WHEN $event IN ["CREATE", "UPDATE"] AND !fn::connect_can({ action: "worker" })
THEN {
    IF !fn::connect_poll_write_allowed(IF $event = "CREATE" { NONE } ELSE { $before }, $after) {
        THROW "CONNECT_WRITE_FORBIDDEN";
    };
};

DEFINE INDEX OVERWRITE connect_poll_state_unique ON TABLE connect_poll_state FIELDS connection, trigger, config_key UNIQUE;
DEFINE INDEX OVERWRITE connect_poll_state_due ON TABLE connect_poll_state FIELDS next_run_at;
DEFINE INDEX OVERWRITE connect_poll_state_tenant ON TABLE connect_poll_state FIELDS tenant;
