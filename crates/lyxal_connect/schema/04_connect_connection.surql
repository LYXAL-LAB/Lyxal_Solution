-- ============================================================================
-- TABLE  : connect_connection
-- MODULE : lyxal_connect
-- RÔLE   : Connexions d'une organisation à un compte extérieur
-- ============================================================================
-- Aucun jeton, aucune clé : les identifiants sont dans lyxal_secrets au chemin secret_path
-- (connect/connections/<clé>/credentials ; clé du compte de service d'une connexion
-- oauth2_jwt_bearer comprise). Visibilité : private (propriétaire seul),
-- organization (titulaires de connect.connection.use / .read), roles (titulaires de l'un des
-- rôles listés) ; connect.connection.manage voit et gère tout. Une connexion supprimée garde sa
-- ligne (état deleted) et note la destruction de son secret (secret_destroyed_at) ; account_key n'est renseignée que hors de cet état, sous un index
-- unique : un compte extérieur n'a qu'une connexion vivante par organisation, connecteur et adresse.
-- La réservation de renouvellement (claim_*) suit le motif des baux : génération croissante,
-- écriture refusée à une génération dépassée (CONNECT_REFRESH_FENCED).

DEFINE TABLE OVERWRITE connect_connection
    TYPE NORMAL
    SCHEMAFULL
    PERMISSIONS
        FOR select WHERE fn::connect_can({ action: "worker" })
            OR fn::connect_can({ action: "connection_manage", tenant: tenant })
            OR (fn::connect_can({ action: "connection_read", tenant: tenant }) AND fn::connect_visible({ owner: owner, visibility: visibility, roles: roles, tenant: tenant }))
        FOR create WHERE fn::connect_can({ action: "connection_create", tenant: tenant }) OR fn::connect_can({ action: "connection_manage", tenant: tenant })
        FOR update WHERE fn::connect_can({ action: "worker" })
            OR fn::connect_can({ action: "connection_manage", tenant: tenant })
            OR (fn::connect_can({ action: "connection_read", tenant: tenant }) AND owner IS NOT NONE AND owner = fn::connect_caller().identity)
        FOR delete NONE
    COMMENT "Connexions des organisations aux comptes extérieurs (sans secret)";

DEFINE FIELD OVERWRITE tenant ON TABLE connect_connection
    TYPE record<auth_organization>
    REFERENCE ON DELETE CASCADE
    READONLY
    COMMENT "Organisation";

DEFINE FIELD OVERWRITE connector ON TABLE connect_connection TYPE string READONLY COMMENT "Connecteur";
DEFINE FIELD OVERWRITE major ON TABLE connect_connection TYPE int READONLY COMMENT "Version majeure du connecteur à laquelle la connexion est liée";

DEFINE FIELD OVERWRITE auth_mode ON TABLE connect_connection
    TYPE string
    READONLY
    COMMENT "Moyen d'authentification (kind d'un moyen des données du connecteur)";

-- Suppression d'une application : refusée tant qu'une connexion non supprimée s'en sert, que
-- l'appelant la voie ou non (la référence est suivie par la base, sans les permissions de
-- lecture) ; retirée des connexions supprimées. Suppression de l'organisation : applications et
-- connexions partent ensemble.
DEFINE FIELD OVERWRITE app ON TABLE connect_connection
    TYPE option<record<connect_app>>
    REFERENCE ON DELETE THEN {
        -- Organisation en cours de suppression : la connexion part avec elle (tenant CASCADE)
        IF record::exists($this.tenant) {
            IF $this.state != "deleted" { THROW "CONNECT_APP_IN_USE"; };
            UPDATE $this SET app = NONE;
        };
    }
    COMMENT "Application OAuth utilisée (OAuth seulement) ; sa suppression est refusée (CONNECT_APP_IN_USE) tant qu'une connexion non supprimée s'en sert, et la retire des connexions supprimées";

-- Application propre à une connexion (connecteur à adresse choisie) : une seule connexion non
-- supprimée s'en sert. dedicated_app recopie l'application tant que la connexion n'est pas
-- supprimée ; son index unique refuse une seconde connexion dans la même écriture, même quand
-- deux autorisations ouvertes avec la même application se concluent en même temps.
DEFINE FIELD OVERWRITE app_dedicated ON TABLE connect_connection
    TYPE bool
    DEFAULT false
    READONLY
    COMMENT "Vrai si l'application est propre à cette connexion (connect_app.dedicated), fixé à la création";

DEFINE FIELD OVERWRITE dedicated_app ON TABLE connect_connection
    TYPE option<record<connect_app>>
    VALUE IF app_dedicated AND state != "deleted" { app } ELSE { NONE }
    COMMENT "Application propre servie par la connexion tant qu'elle n'est pas supprimée (index unique : une seule connexion par application propre)";

DEFINE FIELD OVERWRITE owner ON TABLE connect_connection
    TYPE option<record<auth_identity>>
    READONLY
    COMMENT "Propriétaire (identité qui a créé ou autorisé la connexion)";

DEFINE FIELD OVERWRITE visibility ON TABLE connect_connection
    TYPE string
    DEFAULT "private"
    ASSERT $value IN ["private", "organization", "roles"]
    COMMENT "private, organization ou roles";

DEFINE FIELD OVERWRITE roles ON TABLE connect_connection
    TYPE array<string>
    DEFAULT []
    COMMENT "Rôles d'organisation (codes) qui voient et utilisent la connexion (visibilité roles)";

DEFINE FIELD OVERWRITE label ON TABLE connect_connection
    TYPE string
    ASSERT string::len($value) >= 1 AND string::len($value) <= 120
    COMMENT "Libellé";

DEFINE FIELD OVERWRITE account_id ON TABLE connect_connection TYPE option<string> COMMENT "Identifiant du compte extérieur (jamais dans un événement)";
DEFINE FIELD OVERWRITE account_label ON TABLE connect_connection TYPE option<string> COMMENT "Libellé du compte extérieur (jamais dans un événement)";
DEFINE FIELD OVERWRITE account_key ON TABLE connect_connection
    TYPE option<string>
    COMMENT "<organisation>|<connecteur>|<compte>, puis |<adresse> si la connexion en choisit une (fn::connect_account_key), hors de l'état deleted (index unique)";

DEFINE FIELD OVERWRITE config ON TABLE connect_connection
    TYPE object
    FLEXIBLE
    DEFAULT {}
    COMMENT "Configuration non secrète (adresse choisie du connecteur HTTP générique, en-tête de la clé)";

DEFINE FIELD OVERWRITE address ON TABLE connect_connection
    TYPE object
    FLEXIBLE
    DEFAULT {}
    COMMENT "Valeurs des étiquettes d'adresse (décision L42 : config saisies à la création, token rendues par le point de jeton), fixées par les fonctions du module ; non secrètes";

-- Compte de service (moyen oauth2_jwt_bearer, plan §5.3) : adresse du compte, identifiant de sa
-- clé et utilisateur incarné (délégation à l'échelle du domaine), non secrets, fixés à la
-- création (une connexion par utilisateur délégué) ; la clé privée est dans lyxal_secrets
-- (secret_path), jamais lue par SurrealQL.
-- Type objet littéral : toute autre clé est refusée (la clé privée ne peut pas y être glissée).
DEFINE FIELD OVERWRITE service_account ON TABLE connect_connection
    TYPE option<{ client_email: string, key_id: option<string>, subject: option<string> }>
    READONLY
    COMMENT "Compte de service d'une connexion oauth2_jwt_bearer, fixé à la création : client_email (émetteur de l'assertion), key_id (kid), subject (utilisateur incarné, sub ; absent : le compte lui-même) ; sans clé privée";

-- Application GitHub (moyen github_app_installation, PR A7) : identifiant de l'application,
-- émetteur du jeton de l'application, non secret, fixé à la création ; la clé privée est dans
-- lyxal_secrets (secret_path), l'installation dans les étiquettes d'adresse (address).
DEFINE FIELD OVERWRITE app_installation ON TABLE connect_connection
    TYPE option<{ app_id: string }>
    READONLY
    COMMENT "Application GitHub d'une connexion github_app_installation, fixée à la création : app_id (numéro ou identifiant client de l'application) ; sans clé privée";

DEFINE FIELD OVERWRITE scopes ON TABLE connect_connection
    TYPE array<string>
    DEFAULT []
    COMMENT "Portées accordées par le fournisseur";

DEFINE FIELD OVERWRITE secret_path ON TABLE connect_connection
    TYPE string
    READONLY
    COMMENT "Chemin des identifiants dans lyxal_secrets";

DEFINE FIELD OVERWRITE state ON TABLE connect_connection
    TYPE string
    DEFAULT "pending"
    ASSERT $value IN ["pending", "active", "reauth_required", "error", "revoked", "deleted"]
    COMMENT "pending, active, reauth_required, error, revoked ou deleted";

DEFINE FIELD OVERWRITE token_expires_at ON TABLE connect_connection TYPE option<datetime> COMMENT "Expiration du jeton d'accès en cours";
DEFINE FIELD OVERWRITE last_refresh_success ON TABLE connect_connection TYPE option<datetime> COMMENT "Dernier renouvellement réussi";
DEFINE FIELD OVERWRITE last_refresh_failure ON TABLE connect_connection TYPE option<datetime> COMMENT "Dernier renouvellement en échec";
DEFINE FIELD OVERWRITE refresh_failing_since ON TABLE connect_connection TYPE option<datetime> COMMENT "Début de la série d'échecs de renouvellement en cours";
DEFINE FIELD OVERWRITE refresh_attempts ON TABLE connect_connection TYPE int DEFAULT 0 COMMENT "Échecs de renouvellement depuis le dernier succès";
DEFINE FIELD OVERWRITE refresh_exhausted ON TABLE connect_connection TYPE bool DEFAULT false COMMENT "Abandon après refresh_failure_days jours d'échecs continus";
DEFINE FIELD OVERWRITE last_error_code ON TABLE connect_connection TYPE option<string> COMMENT "Code de la dernière erreur (renouvellement, essai)";
DEFINE FIELD OVERWRITE claim_node ON TABLE connect_connection TYPE option<string> COMMENT "Nœud qui détient la réservation de renouvellement";
DEFINE FIELD OVERWRITE claim_until ON TABLE connect_connection TYPE option<datetime> COMMENT "Fin de la réservation";
DEFINE FIELD OVERWRITE claim_generation ON TABLE connect_connection TYPE int DEFAULT 0 COMMENT "Génération de la réservation (croissante)";
DEFINE FIELD OVERWRITE last_test_at ON TABLE connect_connection TYPE option<datetime> COMMENT "Dernier essai";
DEFINE FIELD OVERWRITE last_test_ok ON TABLE connect_connection TYPE option<bool> COMMENT "Résultat du dernier essai";
DEFINE FIELD OVERWRITE last_used_at ON TABLE connect_connection TYPE option<datetime> COMMENT "Dernier usage (mis à jour au plus une fois par minute)";
DEFINE FIELD OVERWRITE created_by ON TABLE connect_connection TYPE string READONLY COMMENT "Auteur (system ou identité)";
DEFINE FIELD OVERWRITE created_at ON TABLE connect_connection TYPE datetime DEFAULT time::now() READONLY COMMENT "Création";
DEFINE FIELD OVERWRITE updated_at ON TABLE connect_connection TYPE datetime VALUE time::now() COMMENT "Dernière modification";
DEFINE FIELD OVERWRITE revoked_at ON TABLE connect_connection TYPE option<datetime> COMMENT "Révocation";
DEFINE FIELD OVERWRITE deleted_at ON TABLE connect_connection TYPE option<datetime> COMMENT "Suppression";
DEFINE FIELD OVERWRITE secret_destroyed_at ON TABLE connect_connection
    TYPE option<datetime>
    COMMENT "Destruction du secret d'une connexion supprimée (fn::connect_connection_secret_destroy) ; absente sur une connexion supprimée : nettoyage restant, repris par la tâche connect.purge";
DEFINE FIELD OVERWRITE cleanup_until ON TABLE connect_connection
    TYPE option<datetime>
    COMMENT "Connexion supprimée dont des suppressions chez le fournisseur restent à reprendre (connect_remote_cleanup) : jeton gardé, ni révoqué ni détruit, jusqu'à la fin des reprises et au plus jusqu'à cette date (suppression + 7 jours) ; posé par fn::connect_connection_cleanup_hold, seule la session système l'écrit";

DEFINE INDEX OVERWRITE connect_connection_account ON TABLE connect_connection FIELDS account_key UNIQUE;
DEFINE INDEX OVERWRITE connect_connection_tenant ON TABLE connect_connection FIELDS tenant, connector;
DEFINE INDEX OVERWRITE connect_connection_app ON TABLE connect_connection FIELDS app;
DEFINE INDEX OVERWRITE connect_connection_dedicated_app ON TABLE connect_connection FIELDS dedicated_app UNIQUE;
DEFINE INDEX OVERWRITE connect_connection_cleanup ON TABLE connect_connection FIELDS state, secret_destroyed_at;

-- Garde des champs gérés par le runtime (état, portées, compte extérieur, renouvellement,
-- réservation, essais, dernier usage, chemin du secret, compte de service) : hors session système et connect.worker,
-- une écriture directe est refusée si elle sort de ce que font les fonctions publiques de
-- l'appelant (fn::connect_connection_write_allowed). Les permissions de la table disent qui écrit
-- une ligne ; cette garde dit quels champs.
DEFINE EVENT OVERWRITE connect_connection_fields_guard ON TABLE connect_connection
WHEN $event IN ["CREATE", "UPDATE"] AND !fn::connect_can({ action: "worker" })
THEN {
    IF !fn::connect_connection_write_allowed(IF $event = "CREATE" { NONE } ELSE { $before }, $after) {
        THROW "CONNECT_WRITE_FORBIDDEN";
    };
};

-- Garde : une connexion ne se rattache qu'à une application active, et le rattachement écrit la
-- ligne de l'application (guarded_at). Sans cette écriture, la création d'une connexion (qui ne
-- fait que lire l'application) et la fermeture de l'application avant la destruction de ses
-- secrets (qui ne fait que lire les connexions) seraient toutes deux validées (isolation par
-- instantané de SurrealDB 3.3.4) ; avec elle, les deux transactions écrivent la même ligne et
-- l'une des deux échoue en conflit (erreur passagère de la base, rendue à son appelant) ; rejouée,
-- elle lit l'état validé par l'autre.
-- L'écriture se fait ici parce que l'auteur d'une connexion n'a pas le droit de modifier
-- l'application (connect.app.manage) : un événement de table s'exécute sans les permissions.
DEFINE EVENT OVERWRITE connect_connection_app_guard ON TABLE connect_connection
WHEN $after.app IS NOT NONE AND $after.state != "deleted" AND ($event = "CREATE" OR ($event = "UPDATE" AND $before.app != $after.app))
THEN {
    LET $attached = (UPDATE ONLY $after.app SET guarded_at = time::now() WHERE state = "active" RETURN AFTER);
    IF $attached == NONE {
        THROW "CONNECT_APP_DISABLED";
    };
};

-- Garde : une connexion supprimée ne revit pas
DEFINE EVENT OVERWRITE connect_connection_guard ON TABLE connect_connection
WHEN $event = "UPDATE" AND $before.state = "deleted" AND $after.state != "deleted"
THEN {
    THROW "CONNECT_CONNECTION_STATE_INVALID";
};
