-- lyxal-test: assertions
-- Reprise des suppressions chez le fournisseur restées en échec (PR A5, plan §5.5 et §15
-- point 4) : reprise ouverte par l'échec d'une suppression au retrait d'un point ou à la
-- suppression d'une connexion (une par abonnement), réservation sous bail à génération, issue
-- notée (réussite : ligne supprimée ; échec : recul exponentiel ; échéance : abandon, événement
-- connect.webhook.remote_cleanup_failed), garde de génération ; jeton d'une connexion supprimée
-- gardé tant que des reprises restent (ni destruction ni purge, renouvellement permis, état
-- inchangé), rendu à l'hôte à la fin des reprises, détruit après la garde de 7 jours ; droits
-- (session système seulement, lecture par connect.webhook.manage, écritures directes refusées).
-- connecteurs: test_echo
--
-- identité admin: { "id": "auth_session:admin", "pv": 1, "permissions": ["connect.catalog.read", "connect.connection.read", "connect.connection.use", "connect.connection.manage", "connect.webhook.manage"] }
-- identité membre: { "id": "auth_session:membre", "pv": 1, "permissions": ["connect.catalog.read", "connect.connection.read", "connect.connection.use"] }
-- identité robot: { "id": "auth_session:robot", "pv": 1, "permissions": ["connect.worker"] }

-- préparation: organisations, identités, sessions ; connecteur test_echo publié ; connexions et points d'arrivée retirés
{
    CREATE auth_organization:alpha CONTENT { slug: "alpha", name: "Alpha BTP" };
    FOR $n IN ["admin", "membre"] {
        CREATE type::record("auth_identity", $n) CONTENT { schema: auth_identity_schema:default_v1, traits: { email: $n + "@lyxal.test" } };
        RELATE (type::record("auth_identity", $n))->auth_member_of->auth_organization:alpha;
        CREATE type::record("auth_session", $n) CONTENT { identity: type::record("auth_identity", $n), organization: auth_organization:alpha, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d };
    };
    CREATE auth_identity:robot CONTENT { schema: auth_identity_schema:default_v1, traits: { email: "robot@lyxal.test" } };
    CREATE auth_session:robot CONTENT { identity: auth_identity:robot, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d };
    LET $begin_pkg = fn::test_connector_test_echo();
    LET $begin_package = fn::connect_package_register({ connector: $begin_pkg.connector, version: $begin_pkg.version, fingerprint: $begin_pkg.fingerprint, header: $begin_pkg.header, operations: $begin_pkg.summaries, bundle: "liasse", origin: "release" });
    LET $begin = fn::connect_definition_publish_begin({ connector: $begin_pkg.connector, version: $begin_pkg.version, fingerprint: $begin_pkg.fingerprint, origin: "release" });
    LET $begin_operations = [fn::connect_operations_register({ token: $begin.data.token, connector: $begin_pkg.connector, version: $begin_pkg.version, fingerprint: $begin_pkg.fingerprint, operations: $begin_pkg.operations }).ok];
    LET $registered = fn::connect_definition_register({
        token: $begin.data.token, connector: $begin_pkg.connector, version: $begin_pkg.version, fingerprint: $begin_pkg.fingerprint, bundle: "liasse",
        functions: $begin_pkg.functions, data: $begin_pkg.header, operations: $begin_pkg.profiles,
        schemes: { auth: ["none", "api_key_header", "api_key_query", "api_key_form", "basic", "bearer", "oauth2_code", "oauth2_client_credentials", "oauth2_jwt_bearer", "github_app_installation", "composite_key", "aws_sigv4"], apply: ["none", "api_key_header", "api_key_query", "api_key_form", "basic", "bearer", "composite_key", "aws_sigv4"], verification: ["hmac", "ed25519", "rsa_sha256", "shared_token"], handshake: ["slack_url_verification", "ms_graph_validation_token", "google_channel_sync", "meta_hub_challenge", "dropbox_challenge", "zoom_url_validation", "asana_hook_secret", "twitter_crc", "notion_verification_token"], encoder: ["mime_base64url", "multipart_related", "multipart_form_data", "form_brackets"], subscription: ["google_watch", "ms_graph_subscription", "stripe_webhook_endpoint", "github_hook", "shopify_webhook_subscription", "brevo_webhook", "qonto_webhook_subscription", "pennylane_webhook_subscription"], signature: ["http_signature_rsa_sha256"] }
    });
    IF !$begin_package.ok OR !array::all($begin_operations) OR !$registered.ok { THROW "PREPARATION_REFUSEE"; };
    CREATE connect_connection:vive CONTENT { tenant: auth_organization:alpha, connector: "test_echo", major: 0, auth_mode: "bearer", owner: auth_identity:admin, label: "Vive", secret_path: "connect/connections/vive/credentials", state: "active", created_by: "system" };
    CREATE connect_connection:partie CONTENT { tenant: auth_organization:alpha, connector: "test_echo", major: 0, auth_mode: "oauth2_code", owner: auth_identity:admin, label: "Partie", scopes: ["echo:read"], secret_path: "connect/connections/partie/credentials", state: "active", created_by: "system" };
    CREATE connect_webhook:retire CONTENT {
        tenant: auth_organization:alpha, connection: connect_connection:vive, connector: "test_echo", major: 0, trigger: "watch",
        kind: "webhook_subscription", verification: "shared_token", key_hash: string::repeat("1", 64), config: { list: "commandes" },
        secret_path: "connect/webhooks/retire/signing_secret", subscription_id: "canal-1", subscription_resource: "ressource-1",
        expires_at: time::now() + 1d, state: "deleted", created_by: "auth_identity:admin"
    };
    CREATE connect_webhook:abonne CONTENT {
        tenant: auth_organization:alpha, connection: connect_connection:partie, connector: "test_echo", major: 0, trigger: "graph",
        kind: "webhook_subscription", verification: "shared_token", key_hash: string::repeat("2", 64),
        secret_path: "connect/webhooks/abonne/signing_secret", subscription_id: "abo-1",
        expires_at: time::now() + 1d, state: "active", created_by: "auth_identity:admin"
    };
    CREATE connect_webhook:manuel CONTENT {
        tenant: auth_organization:alpha, connection: connect_connection:vive, connector: "test_echo", major: 0, trigger: "event",
        kind: "webhook_manual", verification: "hmac", key_hash: string::repeat("3", 64),
        secret_path: "connect/webhooks/manuel/signing_secret", state: "deleted", created_by: "auth_identity:admin"
    };
    DEFINE TABLE OVERWRITE passe SCHEMALESS PERMISSIONS FULL;
};

-- test: échec d'une suppression au retrait d'un point : reprise ouverte (une par abonnement), journal ; réussite ou échec sans reprise demandée : rien d'ouvert
{
    LET $opened = fn::connect_webhook_remote_delete_record({ webhook: "connect_webhook:retire", outcome: "failed", code: "CONNECT_REMOTE_UNAVAILABLE", retry: true });
    LET $again = fn::connect_webhook_remote_delete_record({ webhook: "connect_webhook:retire", outcome: "failed", code: "CONNECT_REMOTE_UNAVAILABLE", retry: true });
    LET $removed = fn::connect_webhook_remote_delete_record({ webhook: "connect_webhook:retire", outcome: "removed", retry: true });
    LET $plain = fn::connect_webhook_remote_delete_record({ webhook: "connect_webhook:retire", outcome: "failed", code: "CONNECT_REMOTE_UNAVAILABLE" });
    LET $other = fn::connect_webhook_remote_delete_record({ webhook: "connect_webhook:retire", outcome: "failed", retry: true, subscription_id: "canal-0", subscription_resource: "ressource-0" });
    LET $row = (SELECT * FROM ONLY $opened.data.cleanup);
    LET $second = (SELECT * FROM ONLY $other.data.cleanup);
    UPSERT passe:p SET retire = <string> $row.id, autre = <string> $second.id;
    LET $entry = (SELECT VALUE event FROM connect_audit WHERE event.action = "webhook.remote_delete" ORDER BY seq ASC LIMIT 1)[0];
    RETURN $opened.ok AND $again.data.cleanup = $opened.data.cleanup AND $removed.data.cleanup IS NONE AND $plain.data.cleanup IS NONE
        AND $row.tenant = auth_organization:alpha AND $row.connection = connect_connection:vive AND $row.webhook = connect_webhook:retire
        AND $row.subscription = "google_watch" AND $row.trigger_data == { id: "watch", subscription: "google_watch", subscription_options: { path: ["lists", ":list", "watch"], stop_path: ["channels", "stop"], ttl_seconds: 86400 } }
        AND $row.config == { list: "commandes" } AND $row.subscription_id = "canal-1" AND $row.subscription_resource = "ressource-1"
        AND !$row.previous AND $row.attempts = 1 AND $row.last_code = "CONNECT_REMOTE_UNAVAILABLE" AND $row.state = "pending"
        AND $row.next_attempt_at > time::now() + 4m AND $row.next_attempt_at < time::now() + 6m
        AND $row.deadline > time::now() + 6d AND $row.deadline < time::now() + 8d
        AND $second.subscription_id = "canal-0" AND $second.subscription_resource = "ressource-0"
        AND $entry.details.cleanup = <string> $row.id AND $entry.outcome = "failure"
        AND count(SELECT id FROM connect_remote_cleanup) = 2;
};

-- test: fonctions internes : point sans connexion ou déclencheur sans abonnement, recul, abandon d'une ligne absente
RETURN fn::connect_remote_cleanup_open({ id: connect_webhook:x, tenant: NONE, connection: NONE, connector: "test_echo", major: 0, trigger: "watch" }, "s", NONE, false, NONE) IS NONE
    AND fn::connect_remote_cleanup_open((SELECT * FROM ONLY connect_webhook:manuel), "s", NONE, false, NONE) IS NONE
    AND fn::connect_remote_cleanup_delay(1) = 5m AND fn::connect_remote_cleanup_delay(2) = 10m
    AND fn::connect_remote_cleanup_delay(4) = 40m AND fn::connect_remote_cleanup_delay(30) = 1d
    AND !fn::connect_remote_cleanup_abandon({ id: connect_remote_cleanup:absente }, NONE, NONE)
    AND fn::connect_remote_cleanup_item({ id: connect_remote_cleanup:x, connection: connect_connection:absente, connector: "test_echo", major: 0, tenant: auth_organization:alpha, trigger: "watch", claim_generation: 1 }).code = "CONNECT_CONNECTION_NOT_FOUND"
    AND fn::connect_remote_cleanup_item({ id: connect_remote_cleanup:x, connection: connect_connection:vive, connector: "absent", major: 0, tenant: auth_organization:alpha, trigger: "watch", claim_generation: 1 }).code = "CONNECT_DEFINITION_NOT_FOUND";

-- test: reprises lisibles par connect.webhook.manage de l'organisation
-- en tant que: admin
RETURN count(SELECT id FROM connect_remote_cleanup) = 2;

-- test: reprises invisibles sans connect.webhook.manage
-- en tant que: membre
RETURN count(SELECT id FROM connect_remote_cleanup) = 0;

-- test: reprise créée directement par une personne : refusée par la table
-- en tant que: admin
RETURN array::len(CREATE connect_remote_cleanup CONTENT {
    tenant: auth_organization:alpha, connection: connect_connection:vive, webhook: connect_webhook:retire, connector: "test_echo", major: 0,
    trigger: "watch", subscription: "google_watch", trigger_data: {}, subscription_id: "faux", attempts: 1,
    next_attempt_at: time::now(), deadline: time::now() + 1d
}) = 0 AND count(SELECT id FROM connect_remote_cleanup) = 2;

-- test: reprise modifiée ou supprimée directement par une personne : sans effet
-- en tant que: admin
{
    UPDATE connect_remote_cleanup SET attempts = 99;
    DELETE connect_remote_cleanup;
    RETURN count(SELECT id FROM connect_remote_cleanup WHERE attempts < 99) = 2;
};

-- test: reprises réservées à la session système (même pour connect.worker)
-- en tant que: robot
RETURN fn::connect_remote_cleanup_due({}).error.code == "CONNECT_PERMISSION_DENIED"
    AND fn::connect_remote_cleanup_claim({ node: "n1" }).error.code == "CONNECT_PERMISSION_DENIED"
    AND fn::connect_remote_cleanup_record({ cleanup: (SELECT VALUE retire FROM ONLY passe:p), generation: 1, outcome: "removed" }).error.code == "CONNECT_PERMISSION_DENIED"
    AND fn::connect_connection_cleanup_hold({ connection: "connect_connection:vive" }).error.code == "CONNECT_PERMISSION_DENIED"
    AND fn::connect_webhook_remote_delete_record({ webhook: "connect_webhook:retire", outcome: "failed", retry: true }).error.code == "CONNECT_PERMISSION_DENIED";

-- test: rien de dû avant le recul ; paramètres refusés
RETURN fn::connect_remote_cleanup_claim({ node: "n1" }).data.item IS NONE
    AND fn::connect_remote_cleanup_claim({}).error.code == "CONNECT_INVALID_PARAMETERS"
    AND fn::connect_remote_cleanup_due({ limit: 1000 }).error.code == "CONNECT_INVALID_PARAMETERS"
    AND fn::connect_remote_cleanup_claim({ node: "n1", lease: 1s }).error.code == "CONNECT_INVALID_PARAMETERS"
    AND fn::connect_remote_cleanup_record({ cleanup: (SELECT VALUE retire FROM ONLY passe:p), generation: 1, outcome: "gone" }).error.code == "CONNECT_INVALID_PARAMETERS";

-- test: reprises dues réservées une à la fois sous bail à génération (la plus ancienne d'abord, la suivante non réservée en attendant son tour), avec le contexte de l'appel ; réservée deux fois : non ; issue à une autre génération : refusée
{
    UPDATE <record> (SELECT VALUE retire FROM ONLY passe:p) SET next_attempt_at = time::now() - 2s;
    UPDATE <record> (SELECT VALUE autre FROM ONLY passe:p) SET next_attempt_at = time::now() - 1s;
    LET $sweep = fn::connect_remote_cleanup_due({});
    LET $due = fn::connect_remote_cleanup_claim({ node: "n1" });
    LET $waiting = (SELECT claim_until, claim_generation FROM ONLY <record> (SELECT VALUE autre FROM ONLY passe:p));
    LET $twice = fn::connect_remote_cleanup_claim({ node: "n2" });
    LET $again = fn::connect_remote_cleanup_claim({ node: "n2" });
    -- L'autre reprise rendue à son attente (réservation de n2 levée)
    UPDATE <record> (SELECT VALUE autre FROM ONLY passe:p) SET claim_node = NONE, claim_until = NONE, next_attempt_at = time::now() + 1h;
    LET $item = $due.data.item;
    LET $fenced = fn::connect_remote_cleanup_record({ cleanup: <string> $item.cleanup, generation: $item.generation + 1, outcome: "removed" });
    UPSERT passe:p SET generation = $item.generation;
    RETURN $item.cleanup = <record> (SELECT VALUE retire FROM ONLY passe:p) AND $item.generation = 1
        AND $item.code IS NONE AND $item.call.connection = connect_connection:vive AND $item.call.base_url = "https://echo.lyxal.test/v1"
        AND $item.call.auth_mode = "bearer" AND $item.call.effect = "write" AND $item.call.operation = "subscription.watch"
        AND $item.trigger.subscription = "google_watch" AND $item.config == { list: "commandes" }
        AND $item.subscription_id = "canal-1" AND $item.subscription_resource = "ressource-1" AND !$item.previous AND $item.attempts = 1
        AND $sweep.data.released == [] AND $sweep.data.abandoned = 0
        AND $waiting.claim_until IS NONE AND $waiting.claim_generation = 0
        AND $twice.data.item.cleanup = <record> (SELECT VALUE autre FROM ONLY passe:p) AND $again.data.item IS NONE AND $fenced.error.code = "CONNECT_CLEANUP_FENCED";
};

-- test: essai en échec : compté, prochain essai après un recul doublé, réservation libérée
{
    LET $cleanup = (SELECT VALUE retire FROM ONLY passe:p);
    LET $failed = fn::connect_remote_cleanup_record({ cleanup: $cleanup, generation: (SELECT VALUE generation FROM ONLY passe:p), outcome: "failed", code: "CONNECT_REMOTE_UNAVAILABLE" });
    LET $row = (SELECT * FROM ONLY <record> $cleanup);
    LET $replayed = fn::connect_remote_cleanup_record({ cleanup: $cleanup, generation: (SELECT VALUE generation FROM ONLY passe:p), outcome: "failed" });
    RETURN $failed.ok AND $failed.data.outcome = "failed" AND $failed.data.attempts = 2 AND !$failed.data.released
        AND $failed.data.next_attempt_at > time::now() + 9m AND $failed.data.next_attempt_at < time::now() + 11m
        AND $row.attempts = 2 AND $row.claim_until IS NONE AND $row.last_code = "CONNECT_REMOTE_UNAVAILABLE"
        AND $replayed.error.code = "CONNECT_CLEANUP_FENCED"
        AND count(SELECT id FROM connect_audit WHERE event.action = "webhook.remote_delete" AND event.details.retry = true AND event.details.attempts = 2) = 1;
};

-- test: essai réussi : reprise finie (ligne supprimée), journalisée ; connexion active : rien à rendre
{
    LET $cleanup = (SELECT VALUE retire FROM ONLY passe:p);
    UPDATE <record> $cleanup SET next_attempt_at = time::now() - 1s;
    LET $due = fn::connect_remote_cleanup_claim({ node: "n1" });
    LET $item = $due.data.item;
    LET $removed = fn::connect_remote_cleanup_record({ cleanup: $cleanup, generation: $item.generation, outcome: "removed" });
    RETURN $item.cleanup = <record> $cleanup AND $item.generation = 2 AND $removed.ok AND $removed.data.outcome = "removed" AND !$removed.data.released
        AND !record::exists(<record> $cleanup)
        AND count(SELECT id FROM connect_audit WHERE event.action = "webhook.remote_delete" AND event.details.retry = true AND event.details.outcome = "removed") = 1;
};

-- test: sonde : reprises à faire, et en retard de plus de 2 heures (tâche connect.purge arrêtée)
{
    LET $initial = fn::connect_health({}).data;
    UPDATE <record> (SELECT VALUE autre FROM ONLY passe:p) SET next_attempt_at = time::now() - 3h;
    LET $late = fn::connect_health({}).data;
    UPDATE <record> (SELECT VALUE autre FROM ONLY passe:p) SET next_attempt_at = time::now() + 1h;
    RETURN $initial.remote_cleanups_pending = 1 AND $initial.remote_cleanups_overdue = 0
        AND $late.remote_cleanups_pending = 1 AND $late.remote_cleanups_overdue = 1;
};

-- test: dernier essai avant l'échéance en échec : abandon (journal, événement connect.webhook.remote_cleanup_failed sans identifiant chez le fournisseur ni secret), ligne supprimée
{
    LET $cleanup = (SELECT VALUE autre FROM ONLY passe:p);
    UPDATE <record> $cleanup SET next_attempt_at = time::now() - 1s, attempts = 12;
    LET $due = fn::connect_remote_cleanup_claim({ node: "n1" });
    LET $item = $due.data.item;
    -- Échéance ramenée sous le recul suivant : la ligne est recréée telle quelle (deadline en lecture seule)
    LET $row = (SELECT * FROM ONLY <record> $cleanup);
    DELETE <record> $cleanup;
    CREATE <record> $cleanup CONTENT object::extend(object::remove($row, ["id", "updated_at"]), { deadline: time::now() + 1h });
    LET $abandoned = fn::connect_remote_cleanup_record({ cleanup: $cleanup, generation: $item.generation, outcome: "failed", code: "CONNECT_REMOTE_REJECTED" });
    LET $published = (SELECT VALUE payload FROM event_outbox WHERE event_type = "connect.webhook.remote_cleanup_failed" LIMIT 1)[0];
    LET $entry = (SELECT VALUE event FROM connect_audit WHERE event.action = "webhook.remote_cleanup_abandon" LIMIT 1)[0];
    RETURN $abandoned.ok AND $abandoned.data.outcome = "abandoned" AND $abandoned.data.attempts = 13 AND $abandoned.data.next_attempt_at IS NONE
        AND !record::exists(<record> $cleanup)
        AND $published.code = "CONNECT_CLEANUP_EXHAUSTED" AND $published.last_code = "CONNECT_REMOTE_REJECTED" AND $published.webhook = "connect_webhook:retire"
        AND $published.connection = "connect_connection:vive" AND $published.attempts = 13
        AND !string::contains(<string> $published, "canal") AND !string::contains(<string> $published, "ressource")
        AND $entry.outcome = "failure" AND $entry.details.code = "CONNECT_CLEANUP_EXHAUSTED";
};

-- test: échéance passée sans essai possible : abandonnée par la reprise suivante
{
    CREATE connect_remote_cleanup:echue CONTENT {
        tenant: auth_organization:alpha, connection: connect_connection:vive, webhook: connect_webhook:retire, connector: "test_echo", major: 0,
        trigger: "watch", subscription: "google_watch", trigger_data: { id: "watch", subscription: "google_watch", subscription_options: {} },
        subscription_id: "canal-9", attempts: 3, next_attempt_at: time::now() + 1d, deadline: time::now() - 1s
    };
    LET $due = fn::connect_remote_cleanup_due({});
    RETURN $due.data.abandoned = 1 AND !record::exists(connect_remote_cleanup:echue)
        AND count(SELECT id FROM event_outbox WHERE event_type = "connect.webhook.remote_cleanup_failed") = 2;
};

-- préparation: suppression de la connexion partie dont l'abonnement n'a pas pu être supprimé
{
    UPDATE connect_connection:partie SET state = "deleted", deleted_at = time::now(), account_key = NONE;
    UPDATE connect_webhook:abonne SET state = "deleted";
    LET $opened = fn::connect_webhook_remote_delete_record({ webhook: "connect_webhook:abonne", outcome: "failed", code: "CONNECT_REMOTE_UNAVAILABLE", retry: true });
    UPSERT passe:p SET abonne = <string> $opened.data.cleanup;
};

-- test: connexion supprimée avec une reprise : jeton gardé (cleanup_until), secrets de signature détruits, destruction et purge sans effet ; rien à rendre
{
    LET $held = fn::connect_connection_cleanup_hold({ connection: "connect_connection:partie" });
    LET $replayed = fn::connect_connection_cleanup_hold({ connection: "connect_connection:partie" });
    LET $destroy = fn::connect_connection_secret_destroy({ connection: "connect_connection:partie" });
    UPDATE connect_connection:partie SET deleted_at = time::now() - 1h;
    LET $purged = fn::connect_purge_due({});
    LET $due = fn::connect_remote_cleanup_due({});
    LET $hook = (SELECT * FROM ONLY connect_webhook:abonne);
    RETURN $held.ok AND $held.data.cleanup_until > time::now() + 6d AND $held.data.secret_destroyed_at IS NONE
        AND $replayed.data.cleanup_until = $held.data.cleanup_until
        AND $destroy.ok AND $destroy.data.secret_destroyed_at IS NONE AND $destroy.data.cleanup_until = $held.data.cleanup_until
        AND $hook.secret_destroyed_at IS NOT NONE AND $purged.data.secrets_destroyed = 0 AND $purged.data.secrets_failed = 0
        AND (SELECT VALUE secret_destroyed_at FROM ONLY connect_connection:partie) IS NONE
        AND $due.data.released == [];
};

-- test: jeton gardé renouvelable (réservation à génération) ; échec du renouvellement : la connexion reste supprimée
{
    LET $claim = fn::connect_refresh_claim({ connection: "connect_connection:partie", node: "n1" });
    LET $failed = fn::connect_refresh_fail({ connection: "connect_connection:partie", node: "n1", generation: $claim.data.generation, code: "CONNECT_REMOTE_AUTH_FAILED", reauth: true });
    RETURN $claim.ok AND $failed.ok AND $failed.data.state = "deleted" AND !$failed.data.exhausted
        AND (SELECT VALUE state FROM ONLY connect_connection:partie) = "deleted"
        AND fn::connect_refresh_claim({ connection: "connect_connection:vive", node: "n1" }).error.code = "CONNECT_CONNECTION_STATE_INVALID";
};

-- test: dernière reprise finie : connexion rendue à l'hôte (à révoquer puis détruire), puis secrets détruits
{
    LET $cleanup = (SELECT VALUE abonne FROM ONLY passe:p);
    UPDATE <record> $cleanup SET next_attempt_at = time::now() - 1s;
    LET $due = fn::connect_remote_cleanup_claim({ node: "n1" });
    LET $item = $due.data.item;
    LET $removed = fn::connect_remote_cleanup_record({ cleanup: $cleanup, generation: $item.generation, outcome: "removed" });
    LET $released = fn::connect_remote_cleanup_due({});
    LET $destroyed = fn::connect_connection_secret_destroy({ connection: "connect_connection:partie" });
    RETURN $item.call.state = "deleted" AND $item.call.auth_mode = "oauth2_code"
        AND $removed.data.released AND $released.data.released == [connect_connection:partie]
        AND $destroyed.ok AND $destroyed.data.secret_destroyed_at IS NOT NONE AND $destroyed.data.cleanup_until IS NONE
        AND fn::connect_remote_cleanup_due({}).data.released == []
        AND fn::connect_refresh_claim({ connection: "connect_connection:partie", node: "n1" }).error.code = "CONNECT_CONNECTION_STATE_INVALID";
};

-- préparation: connexion supprimée il y a 8 jours dont une reprise reste en attente
{
    CREATE connect_connection:longue CONTENT { tenant: auth_organization:alpha, connector: "test_echo", major: 0, auth_mode: "bearer", owner: auth_identity:admin, label: "Longue", secret_path: "connect/connections/longue/credentials", state: "deleted", deleted_at: time::now() - 8d, created_by: "system" };
    CREATE connect_webhook:ancien CONTENT {
        tenant: auth_organization:alpha, connection: connect_connection:longue, connector: "test_echo", major: 0, trigger: "watch",
        kind: "webhook_subscription", verification: "shared_token", key_hash: string::repeat("4", 64), config: { list: "x" },
        secret_path: "connect/webhooks/ancien/signing_secret", subscription_id: "canal-a", state: "deleted", created_by: "auth_identity:admin"
    };
    LET $opened = fn::connect_webhook_remote_delete_record({ webhook: "connect_webhook:ancien", outcome: "failed", retry: true });
    IF $opened.data.cleanup IS NONE { THROW "PREPARATION_REFUSEE"; };
};

-- test: garde de 7 jours échue : rien de gardé, reprise restante abandonnée (événement), secrets détruits
{
    LET $held = fn::connect_connection_hold_set((SELECT * FROM ONLY connect_connection:longue));
    LET $destroyed = fn::connect_connection_secret_destroy({ connection: "connect_connection:longue" });
    RETURN !$held.held AND $destroyed.ok AND $destroyed.data.secret_destroyed_at IS NOT NONE
        AND count(SELECT id FROM connect_remote_cleanup WHERE connection = connect_connection:longue) = 0
        AND count(SELECT id FROM event_outbox WHERE event_type = "connect.webhook.remote_cleanup_failed") = 3
        AND fn::connect_connection_cleanup_hold({ connection: "connect_connection:vive" }).error.code = "CONNECT_CONNECTION_STATE_INVALID";
};
