-- lyxal-test: assertions
-- Webhooks entrants : point d'arrivée d'une connexion (déclencheur manuel) et d'une application,
-- clé illisible, résolution par la session système (même réponse pour l'inconnu, le retiré et
-- l'expiré), boîte d'arrivée dédoublonnée et événement sans corps, lecture et prise en compte par
-- l'abonné, abonnements à renouveler et expirés, purge, écritures refusées par la table.
-- connecteurs: test_echo, webhook
--
-- identité admin: { "id": "auth_session:admin", "pv": 1, "permissions": ["connect.catalog.read", "connect.connection.read", "connect.connection.manage", "connect.webhook.manage"] }
-- identité membre: { "id": "auth_session:membre", "pv": 1, "permissions": ["connect.catalog.read", "connect.connection.read"] }
-- identité autre: { "id": "auth_session:autre", "pv": 1, "permissions": ["connect.webhook.manage"] }
-- identité robot: { "id": "auth_session:robot", "pv": 1, "permissions": ["connect.worker"] }

-- préparation: organisations, identités, sessions ; connecteur test_echo publié ; connexion active
{
    CREATE auth_organization:alpha CONTENT { slug: "alpha", name: "Alpha BTP" };
    CREATE auth_organization:beta CONTENT { slug: "beta", name: "Beta Bois" };
    FOR $n IN ["admin", "membre"] {
        CREATE type::record("auth_identity", $n) CONTENT { schema: auth_identity_schema:default_v1, traits: { email: $n + "@lyxal.test" } };
        RELATE (type::record("auth_identity", $n))->auth_member_of->auth_organization:alpha;
        CREATE type::record("auth_session", $n) CONTENT { identity: type::record("auth_identity", $n), organization: auth_organization:alpha, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d };
    };
    -- Droits effectifs de l'auteur des points d'arrivée (cycle de vie des abonnements en son nom)
    RELATE (SELECT VALUE id FROM ONLY auth_member_of WHERE in = auth_identity:admin LIMIT 1)->auth_has_role->auth_role:organization_admin;
    CREATE auth_identity:autre CONTENT { schema: auth_identity_schema:default_v1, traits: { email: "autre@lyxal.test" } };
    RELATE auth_identity:autre->auth_member_of->auth_organization:beta;
    CREATE auth_session:autre CONTENT { identity: auth_identity:autre, organization: auth_organization:beta, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d };
    CREATE auth_identity:robot CONTENT { schema: auth_identity_schema:default_v1, traits: { email: "robot@lyxal.test" } };
    CREATE auth_session:robot CONTENT { identity: auth_identity:robot, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d };
    -- Paquet test_echo enregistré puis installé (comme PackageRegistry et DefinitionInstaller)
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
    -- Paquet webhook enregistré puis installé (comme PackageRegistry et DefinitionInstaller)
    LET $generic_pkg = fn::test_connector_webhook();
    LET $generic_package = fn::connect_package_register({ connector: $generic_pkg.connector, version: $generic_pkg.version, fingerprint: $generic_pkg.fingerprint, header: $generic_pkg.header, operations: $generic_pkg.summaries, bundle: "liasse", origin: "release" });
    LET $generic = fn::connect_definition_publish_begin({ connector: $generic_pkg.connector, version: $generic_pkg.version, fingerprint: $generic_pkg.fingerprint, origin: "release" });
    LET $generic_operations = [fn::connect_operations_register({ token: $generic.data.token, connector: $generic_pkg.connector, version: $generic_pkg.version, fingerprint: $generic_pkg.fingerprint, operations: $generic_pkg.operations }).ok];
    LET $generic_registered = fn::connect_definition_register({
        token: $generic.data.token, connector: $generic_pkg.connector, version: $generic_pkg.version, fingerprint: $generic_pkg.fingerprint, bundle: "liasse",
        functions: $generic_pkg.functions, data: $generic_pkg.header, operations: $generic_pkg.profiles,
        schemes: { auth: ["none", "api_key_header", "api_key_query", "api_key_form", "basic", "bearer", "oauth2_code", "oauth2_client_credentials", "oauth2_jwt_bearer", "github_app_installation", "composite_key", "aws_sigv4"], apply: ["none", "api_key_header", "api_key_query", "api_key_form", "basic", "bearer", "composite_key", "aws_sigv4"], verification: ["hmac", "ed25519", "rsa_sha256", "shared_token"], handshake: ["slack_url_verification", "ms_graph_validation_token", "google_channel_sync", "meta_hub_challenge", "dropbox_challenge", "zoom_url_validation", "asana_hook_secret", "twitter_crc", "notion_verification_token"], encoder: ["mime_base64url", "multipart_related", "multipart_form_data", "form_brackets"], subscription: ["google_watch", "ms_graph_subscription", "stripe_webhook_endpoint", "github_hook", "shopify_webhook_subscription", "brevo_webhook", "qonto_webhook_subscription", "pennylane_webhook_subscription"], signature: ["http_signature_rsa_sha256"] }
    });
    IF !$generic_package.ok OR !array::all($generic_operations) OR !$generic_registered.ok { THROW "PREPARATION_REFUSEE"; };
    CREATE connect_connection:echo CONTENT { tenant: auth_organization:alpha, connector: "test_echo", major: 0, auth_mode: "bearer", owner: auth_identity:admin, label: "Écho", secret_path: "connect/connections/echo/credentials", state: "active", created_by: "system" };
    DEFINE TABLE OVERWRITE passe SCHEMALESS PERMISSIONS FULL;
};

-- test: point d'arrivée manuel d'une connexion : schéma de vérification du déclencheur, clé illisible
-- en tant que: admin
{
    LET $created = fn::connect_webhook_create({ tenant: "auth_organization:alpha", connection: "connect_connection:echo", trigger: "event", key_hash: string::repeat("A", 64), subscriber: { module: "lyxal_automation", ref: "flux-1" } });
    UPSERT passe:w SET first = <string> $created.data.id;
    RETURN $created.ok AND $created.data.kind = "webhook_manual" AND $created.data.verification = "hmac" AND $created.data.state = "active"
        AND $created.data.secret = "generated" AND $created.data.subscription IS NONE AND $created.data.config == {}
        AND $created.data.created_by = "auth_identity:admin"
        AND string::starts_with($created.data.secret_path, "connect/webhooks/k") AND string::ends_with($created.data.secret_path, "/signing_secret")
        AND $created.data.subscriber == { module: "lyxal_automation", ref: "flux-1" }
        AND (SELECT VALUE key_hash FROM ONLY $created.data.id) IS NONE
        AND fn::connect_webhook_get({ webhook: <string> $created.data.id }).data.trigger = "event"
        AND fn::connect_webhook_list({ tenant: "auth_organization:alpha" }).data.total = 1;
};

-- test: création refusée : déclencheur inconnu, ni connexion ni application, application d'une autre portée, droit absent
-- en tant que: admin
RETURN fn::connect_webhook_create({ tenant: "auth_organization:alpha", connection: "connect_connection:echo", trigger: "absent", key_hash: string::repeat("b", 64) }).error.code == "CONNECT_TRIGGER_NOT_FOUND"
    AND fn::connect_webhook_create({ tenant: "auth_organization:alpha", trigger: "event", key_hash: string::repeat("b", 64) }).error.code == "CONNECT_INVALID_PARAMETERS"
    AND fn::connect_webhook_create({ tenant: "auth_organization:alpha", connection: "connect_connection:absente", trigger: "event", key_hash: string::repeat("b", 64) }).error.code == "CONNECT_CONNECTION_NOT_FOUND"
    AND fn::connect_webhook_create({ tenant: "auth_organization:beta", connection: "connect_connection:echo", trigger: "event", key_hash: string::repeat("b", 64) }).error.code == "CONNECT_PERMISSION_DENIED"
    AND fn::connect_webhook_create({ tenant: "auth_organization:alpha", connection: "connect_connection:echo", connector: "webhook", trigger: "received", key_hash: string::repeat("b", 64) }).error.code == "CONNECT_INVALID_PARAMETERS"
    AND fn::connect_webhook_create({ connector: "webhook", trigger: "received", key_hash: string::repeat("b", 64) }).error.code == "CONNECT_INVALID_PARAMETERS"
    AND fn::connect_webhook_create({ tenant: "auth_organization:alpha", connector: "test_echo", trigger: "event", key_hash: string::repeat("b", 64) }).error.code == "CONNECT_TRIGGER_NOT_FOUND"
    AND fn::connect_webhook_create({ tenant: "auth_organization:alpha", connection: "connect_connection:echo", trigger: "watch", key_hash: string::repeat("b", 64) }).error.details.fields.list != NONE
    AND fn::connect_webhook_create({ tenant: "auth_organization:alpha", connection: "connect_connection:echo", trigger: "watch", key_hash: string::repeat("b", 64), config: { list: "Pas Valide" } }).error.code == "CONNECT_INPUT_INVALID"
    AND fn::connect_webhook_create({ tenant: "auth_organization:alpha", connection: "connect_connection:echo", trigger: "event", key_hash: string::repeat("b", 64), config: { inconnu: 1 } }).error.code == "CONNECT_INPUT_INVALID";

-- test: webhook générique : point d'arrivée de l'organisation, sans connexion ; connecteur désactivé : refusé
-- en tant que: admin
{
    LET $generic = fn::connect_webhook_create({ tenant: "auth_organization:alpha", connector: "webhook", trigger: "received_token", key_hash: string::repeat("5", 64) });
    UPSERT passe:w SET generic = <string> $generic.data.id;
    RETURN $generic.ok AND $generic.data.connection IS NONE AND $generic.data.app IS NONE AND $generic.data.connector = "webhook"
        AND $generic.data.verification = "shared_token" AND $generic.data.secret = "generated" AND $generic.data.tenant = auth_organization:alpha;
};

-- test: connecteur de réception désactivé pour l'organisation : création refusée
{
    UPSERT connect_settings:alpha MERGE { tenant: auth_organization:alpha, disabled_connectors: ["webhook"] };
    LET $refused = fn::connect_webhook_create({ tenant: "auth_organization:alpha", connector: "webhook", trigger: "received", key_hash: string::repeat("6", 64) });
    UPDATE connect_settings:alpha SET disabled_connectors = [];
    RETURN $refused.error.code = "CONNECT_DEFINITION_DISABLED";
};

-- test: un membre sans connect.webhook.manage ne voit pas les points d'arrivée
-- en tant que: membre
RETURN fn::connect_webhook_list({ tenant: "auth_organization:alpha" }).error.code == "CONNECT_PERMISSION_DENIED"
    AND fn::connect_webhook_get({ webhook: (SELECT VALUE first FROM ONLY passe:w) }).error.code == "CONNECT_WEBHOOK_NOT_FOUND"
    AND fn::connect_inbox_list({ tenant: "auth_organization:alpha" }).error.code == "CONNECT_PERMISSION_DENIED";

-- test: une autre organisation : rien de visible
-- en tant que: autre
RETURN fn::connect_webhook_get({ webhook: (SELECT VALUE first FROM ONLY passe:w) }).error.code == "CONNECT_WEBHOOK_NOT_FOUND"
    AND fn::connect_webhook_list({ tenant: "auth_organization:beta" }).data.total == 0;

-- test: résolution par l'empreinte de la clé (session système) ; inconnue : même réponse
{
    LET $resolved = fn::connect_webhook_resolve({ key_hash: string::repeat("a", 64) });
    RETURN $resolved.ok AND $resolved.data.webhook = <record> (SELECT VALUE first FROM ONLY passe:w) AND $resolved.data.verification = "hmac"
        AND $resolved.data.trigger.event_id = "/id" AND $resolved.data.max_bytes = 262144 AND $resolved.data.kind = "webhook_manual"
        AND fn::connect_webhook_resolve({ key_hash: string::repeat("f", 64) }).error.code = "CONNECT_WEBHOOK_NOT_FOUND"
        AND fn::connect_webhook_resolve({ key_hash: "court" }).error.code = "CONNECT_INVALID_PARAMETERS";
};

-- test: résolution réservée à la session système
-- en tant que: admin
RETURN fn::connect_webhook_resolve({ key_hash: string::repeat("a", 64) }).error.code == "CONNECT_PERMISSION_DENIED"
    AND fn::connect_inbox_record({ webhook: (SELECT VALUE first FROM ONLY passe:w), provider_event_id: "e1", body_hash: string::repeat("1", 64), body: {} }).error.code == "CONNECT_PERMISSION_DENIED";

-- test: message reçu rangé une fois ; doublon sans nouvel événement ; événement sans corps
{
    LET $webhook = (SELECT VALUE first FROM ONLY passe:w);
    LET $first = fn::connect_inbox_record({ webhook: $webhook, provider_event_id: "evt_1", event_type: "item.created", body_hash: string::repeat("1", 64), body: { id: "evt_1", type: "item.created", secret_data: "corps-confidentiel" } });
    LET $twice = fn::connect_inbox_record({ webhook: $webhook, provider_event_id: "evt_1", event_type: "item.created", body_hash: string::repeat("1", 64), body: { id: "evt_1" } });
    UPSERT passe:w SET inbox = <string> $first.data.inbox;
    LET $events = (SELECT VALUE payload FROM event_outbox WHERE event_type = "connect.webhook.received");
    RETURN $first.ok AND !$first.data.duplicate AND $twice.data.duplicate AND $twice.data.inbox = $first.data.inbox
        AND array::len($events) = 1 AND $events[0].provider_event_type = "item.created" AND $events[0].subscriber = "lyxal_automation"
        AND $events[0].connection = "connect_connection:echo" AND !string::contains(<string> $events, "corps-confidentiel")
        AND fn::connect_inbox_record({ webhook: $webhook, provider_event_id: "evt_2", body_hash: string::repeat("1", 64), body: "texte" }).error.code = "CONNECT_INVALID_PARAMETERS";
};

-- test: l'abonné lit le corps avec ses droits et note le traitement
-- en tant que: admin
{
    LET $inbox = (SELECT VALUE inbox FROM ONLY passe:w);
    LET $read = fn::connect_inbox_get({ inbox: $inbox });
    LET $acked = fn::connect_inbox_ack({ inbox: $inbox });
    LET $list = fn::connect_inbox_list({ tenant: "auth_organization:alpha" });
    RETURN $read.ok AND $read.data.body.secret_data = "corps-confidentiel" AND $read.data.provider_event_id = "evt_1"
        AND $acked.data.state = "dispatched" AND $acked.data.acknowledged_at IS NOT NONE AND $acked.data.body IS NONE
        AND $list.data.total = 1 AND $list.data.items[0].body IS NONE
        AND fn::connect_inbox_list({ tenant: "auth_organization:alpha", state: "received" }).data.total = 0
        AND fn::connect_inbox_ack({ inbox: $inbox, state: "failed" }).data.state = "failed";
};

-- test: message reçu remis à « received » par écriture directe, refusé
-- en tant que: admin
-- attendu-erreur: CONNECT_WRITE_FORBIDDEN
UPDATE <record> (SELECT VALUE inbox FROM ONLY passe:w) SET state = "received", acknowledged_at = NONE;

-- test: une autre organisation ne lit pas le message
-- en tant que: autre
RETURN fn::connect_inbox_get({ inbox: (SELECT VALUE inbox FROM ONLY passe:w) }).error.code == "CONNECT_WEBHOOK_NOT_FOUND"
    AND fn::connect_inbox_ack({ inbox: (SELECT VALUE inbox FROM ONLY passe:w) }).error.code == "CONNECT_WEBHOOK_NOT_FOUND";

-- test: webhook d'application : rattaché à l'application, message routé vers une connexion de la même application
{
    LET $app = fn::connect_app_create({ connector: "test_echo", label: "Lyxal", client_id: "lyxal-echo" });
    CREATE connect_connection:routee CONTENT { tenant: auth_organization:alpha, connector: "test_echo", major: 0, auth_mode: "oauth2_code", app: $app.data.id, label: "Routée", account_id: "T1", secret_path: "connect/connections/routee/credentials", state: "active", created_by: "system" };
    LET $created = fn::connect_webhook_create({ app: <string> $app.data.id, trigger: "app_event", key_hash: string::repeat("c", 64) });
    LET $wrong = fn::connect_webhook_create({ app: <string> $app.data.id, trigger: "event", key_hash: string::repeat("d", 64) });
    LET $routed = fn::connect_inbox_record({ webhook: <string> $created.data.id, route_key: "T1", provider_event_id: "Ev1", body_hash: string::repeat("2", 64), body: { team_id: "T1" }, headers: { "x-slack-retry-num": "1" } });
    LET $outsider = fn::connect_inbox_record({ webhook: <string> $created.data.id, route_key: "T-inconnu", provider_event_id: "Ev2", body_hash: string::repeat("2", 64), body: {} });
    LET $unrouted = fn::connect_inbox_record({ webhook: <string> $created.data.id, provider_event_id: "Ev3", body_hash: string::repeat("2", 64), body: {} });
    LET $manual_routed = fn::connect_inbox_record({ webhook: (SELECT VALUE first FROM ONLY passe:w), route_key: "T1", provider_event_id: "Ev4", body_hash: string::repeat("2", 64), body: {} });
    RETURN $created.ok AND $created.data.tenant IS NONE AND $created.data.kind = "webhook_app" AND $created.data.secret = "supplied" AND $wrong.error.code = "CONNECT_TRIGGER_NOT_FOUND"
        AND $routed.ok AND (SELECT VALUE [tenant, connection, headers] FROM ONLY $routed.data.inbox) == [auth_organization:alpha, connect_connection:routee, { "x-slack-retry-num": "1" }]
        AND $outsider.error.code = "CONNECT_CONNECTION_NOT_FOUND"
        AND $unrouted.error.code = "CONNECT_INVALID_PARAMETERS" AND $manual_routed.error.code = "CONNECT_INVALID_PARAMETERS";
};

-- préparation: abonnements créés par l'administrateur (canal d'une liste, abonnement Graph)
-- en tant que: admin
{
    LET $soon = fn::connect_webhook_create({ tenant: "auth_organization:alpha", connection: "connect_connection:echo", trigger: "watch", key_hash: string::repeat("e", 64), config: { list: "chantiers" } });
    LET $later = fn::connect_webhook_create({ tenant: "auth_organization:alpha", connection: "connect_connection:echo", trigger: "watch", key_hash: string::repeat("f", 64), config: { list: "devis" } });
    LET $graph = fn::connect_webhook_create({ tenant: "auth_organization:alpha", connection: "connect_connection:echo", trigger: "graph", key_hash: string::repeat("4", 64) });
    IF !$soon.ok OR !$later.ok OR !$graph.ok { THROW "PREPARATION_REFUSEE"; };
    UPSERT passe:w MERGE { soon: <string> $soon.data.id, later: <string> $later.data.id, graph: <string> $graph.data.id };
};

-- test: contexte du cycle de vie d'un abonnement (session système, au nom de l'auteur) : même forme qu'une préparation d'opération
{
    LET $prepared = fn::connect_webhook_call_prepare({ webhook: (SELECT VALUE soon FROM ONLY passe:w) });
    LET $manual = fn::connect_webhook_call_prepare({ webhook: (SELECT VALUE generic FROM ONLY passe:w) });
    RETURN $prepared.ok AND $prepared.data.call.connection = connect_connection:echo AND $prepared.data.call.operation = "subscription.watch"
        AND $prepared.data.call.apply = "bearer" AND $prepared.data.call.base_url = "https://echo.lyxal.test/v1" AND $prepared.data.call.hosts.exact == ["echo.lyxal.test"]
        AND $prepared.data.call.secret_path = "connect/connections/echo/credentials" AND $prepared.data.call.effect = "write"
        AND $prepared.data.webhook.config == { list: "chantiers" } AND $prepared.data.webhook.trigger.subscription = "google_watch"
        AND $prepared.data.webhook.trigger.subscription_options.stop_path == ["channels", "stop"]
        AND $manual.error.code = "CONNECT_WEBHOOK_NOT_FOUND"
        AND fn::connect_webhook_call_prepare({ webhook: "connect_webhook:absent" }).error.code = "CONNECT_WEBHOOK_NOT_FOUND"
        AND fn::connect_webhook_call_prepare({ webhook: 42 }).error.code = "CONNECT_INVALID_PARAMETERS";
};

-- test: contexte du cycle de vie et notification de cycle de vie réservés à la session système
-- en tant que: robot
RETURN fn::connect_webhook_call_prepare({ webhook: (SELECT VALUE soon FROM ONLY passe:w) }).error.code == "CONNECT_PERMISSION_DENIED"
    AND fn::connect_webhook_lifecycle({ webhook: (SELECT VALUE graph FROM ONLY passe:w), event: "reauthorization_required" }).error.code == "CONNECT_PERMISSION_DENIED"
    AND fn::connect_webhook_secret_destroy({ webhook: (SELECT VALUE graph FROM ONLY passe:w) }).error.code == "CONNECT_PERMISSION_DENIED";

-- test: abonnement à renouveler, puis abonnement échu passé en expired (événement)
{
    LET $soon = (SELECT VALUE soon FROM ONLY passe:w);
    LET $later = (SELECT VALUE later FROM ONLY passe:w);
    LET $created = fn::connect_webhook_renewed({ webhook: $soon, expires_at: time::now() + 2h, subscription_id: "ch-1", subscription_resource: "res-1" });
    fn::connect_webhook_renewed({ webhook: $later, expires_at: time::now() + 5d, subscription_id: "ch-2" });
    LET $due = fn::connect_webhook_renew_due({});
    LET $renewed = fn::connect_webhook_renewed({ webhook: $soon, expires_at: time::now() + 7d, subscription_id: "ch-1b", subscription_resource: "res-1b" });
    UPDATE connect_webhook SET expires_at = time::now() - 1m WHERE id = <record> $later;
    LET $after_due = fn::connect_webhook_renew_due({ within: 1h });
    RETURN $created.data.subscription_resource = "res-1" AND $due.data.items.webhook == [<record> $soon] AND $due.data.expired = 0
        AND $due.data.items[0].subscription_resource = "res-1"
        AND $renewed.data.subscription_id = "ch-1b" AND $renewed.data.subscription_resource = "res-1b" AND $renewed.data.renewed_at IS NOT NONE
        AND $after_due.data.expired = 1 AND $after_due.data.items == []
        AND (SELECT VALUE state FROM ONLY <record> $later) = "expired"
        AND count(SELECT id FROM event_outbox WHERE event_type = "connect.webhook.expired") = 1
        AND fn::connect_webhook_resolve({ key_hash: string::repeat("f", 64) }).error.code = "CONNECT_WEBHOOK_NOT_FOUND"
        AND fn::connect_webhook_renewed({ webhook: $later, expires_at: time::now() + 1d }).error.code = "CONNECT_WEBHOOK_NOT_FOUND";
};

-- test: notification de cycle de vie (Microsoft) : renouvellement demandé, rendu par la liste à renouveler, effacé au renouvellement
{
    LET $graph = (SELECT VALUE graph FROM ONLY passe:w);
    fn::connect_webhook_renewed({ webhook: $graph, expires_at: time::now() + 2d, subscription_id: "sub-1" });
    LET $requested = fn::connect_webhook_lifecycle({ webhook: $graph, event: "reauthorization_required" });
    LET $due = fn::connect_webhook_renew_due({ within: 1h });
    LET $renewed = fn::connect_webhook_renewed({ webhook: $graph, expires_at: time::now() + 3d });
    RETURN $requested.ok AND $requested.data.renew_requested_at IS NOT NONE
        AND $due.data.items.webhook == [<record> $graph] AND $due.data.items[0].renew_requested_at IS NOT NONE
        AND $renewed.data.renew_requested_at IS NONE AND $renewed.data.subscription_id = "sub-1"
        AND fn::connect_webhook_renew_due({ within: 1h }).data.items == []
        AND fn::connect_webhook_lifecycle({ webhook: (SELECT VALUE first FROM ONLY passe:w), event: "subscription_removed" }).error.code = "CONNECT_WEBHOOK_NOT_FOUND"
        AND fn::connect_webhook_lifecycle({ webhook: $graph, event: "missed" }).error.code = "CONNECT_INVALID_PARAMETERS";
};

-- test: renouvellement des abonnements réservé à la session système et à connect.worker
-- en tant que: admin
RETURN fn::connect_webhook_renew_due({}).error.code == "CONNECT_PERMISSION_DENIED"
    AND fn::connect_webhook_renewed({ webhook: (SELECT VALUE soon FROM ONLY passe:w), expires_at: time::now() + 1d }).error.code == "CONNECT_PERMISSION_DENIED"
    AND fn::connect_purge_due({}).error.code == "CONNECT_PERMISSION_DENIED";

-- test: le compte de service connect.worker liste les abonnements et lit la boîte d'arrivée
-- en tant que: robot
RETURN fn::connect_webhook_renew_due({ within: 30d }).data.items.webhook == [<record> (SELECT VALUE graph FROM ONLY passe:w), <record> (SELECT VALUE soon FROM ONLY passe:w)]
    AND fn::connect_inbox_list({ tenant: "auth_organization:alpha" }).data.total = 2;

-- test: point d'arrivée retiré : adresse inconnue, événement ; connexion supprimée : points retirés
-- en tant que: admin
{
    LET $deleted = fn::connect_webhook_delete({ webhook: (SELECT VALUE first FROM ONLY passe:w) });
    RETURN $deleted.data.state = "deleted" AND fn::connect_webhook_delete({ webhook: (SELECT VALUE first FROM ONLY passe:w) }).error.code = "CONNECT_WEBHOOK_NOT_FOUND"
        AND fn::connect_webhook_list({ tenant: "auth_organization:alpha", state: "deleted" }).data.total = 1;
};

-- test: point d'arrivée retiré : réactivation par écriture directe, refusée
-- en tant que: admin
-- attendu-erreur: CONNECT_WRITE_FORBIDDEN
UPDATE <record> (SELECT VALUE first FROM ONLY passe:w) SET state = "active";

-- test: échéance d'un abonnement prolongée par écriture directe, refusée
-- en tant que: admin
-- attendu-erreur: CONNECT_WRITE_FORBIDDEN
UPDATE <record> (SELECT VALUE soon FROM ONLY passe:w) SET expires_at = time::now() + 365d, renewed_at = time::now();

-- test: point d'arrivée créé directement au chemin du secret de signature d'un autre, refusé
-- en tant que: admin
-- attendu-erreur: CONNECT_WRITE_FORBIDDEN
CREATE connect_webhook:voleur CONTENT {
    tenant: auth_organization:alpha, connection: connect_connection:echo, connector: "test_echo", major: 0, trigger: "event",
    kind: "webhook_manual", verification: "hmac", key_hash: string::repeat("9", 64),
    secret_path: "connect/webhooks/" + record::id(<record> (SELECT VALUE soon FROM ONLY passe:w)) + "/signing_secret",
    state: "active", created_by: "auth_identity:admin"
};

-- test: écritures directes sans effet
-- en tant que: admin
RETURN (SELECT VALUE state FROM ONLY <record> (SELECT VALUE first FROM ONLY passe:w)) = "deleted"
    AND (SELECT VALUE expires_at FROM ONLY <record> (SELECT VALUE soon FROM ONLY passe:w)) < time::now() + 30d
    AND (SELECT VALUE state FROM ONLY <record> (SELECT VALUE inbox FROM ONLY passe:w)) = "failed"
    AND array::len(SELECT id FROM connect_webhook WHERE id = connect_webhook:voleur) = 0;

-- test: adresse retirée : résolution et rangement refusés
RETURN fn::connect_webhook_resolve({ key_hash: string::repeat("a", 64) }).error.code == "CONNECT_WEBHOOK_NOT_FOUND"
    AND fn::connect_inbox_record({ webhook: (SELECT VALUE first FROM ONLY passe:w), provider_event_id: "evt_9", body_hash: string::repeat("1", 64), body: {} }).error.code == "CONNECT_WEBHOOK_NOT_FOUND"
    AND count(SELECT id FROM event_outbox WHERE event_type = "connect.webhook.deleted") = 1
    AND count(SELECT id FROM event_outbox WHERE event_type = "connect.webhook.created") = 6;

-- test: secret de signature d'un point retiré détruit aussitôt, malgré la protection contre la purge ; point actif ou inconnu : refusé
{
    LET $first = (SELECT VALUE first FROM ONLY passe:w);
    fn::secrets_settings_set({ tenant: "auth_organization:alpha", purge_protection: true });
    LET $fiche = fn::secrets_secret_create({ tenant: "auth_organization:alpha", path: "connect/webhooks/" + <string> record::id(<record> $first) + "/signing_secret", kind: "signing_key", consumers: ["lyxal_connect"], visibility: "restricted" });
    LET $destroyed = fn::connect_webhook_secret_destroy({ webhook: $first });
    LET $again = fn::connect_webhook_secret_destroy({ webhook: $first });
    RETURN $fiche.ok AND $destroyed.ok AND $destroyed.data.secret_destroyed_at IS NOT NONE AND !record::exists(<record> $fiche.data.id)
        AND $again.ok AND $again.data.secret_destroyed_at = $destroyed.data.secret_destroyed_at
        AND fn::connect_webhook_secret_destroy({ webhook: (SELECT VALUE generic FROM ONLY passe:w) }).error.code = "CONNECT_WEBHOOK_STATE_INVALID"
        AND fn::connect_webhook_secret_destroy({ webhook: "connect_webhook:absent" }).error.code = "CONNECT_WEBHOOK_NOT_FOUND";
};

-- préparation: points d'arrivée actifs dont l'échéance est passée, avant la tâche de fond (abonnement et manuel)
{
    CREATE connect_webhook:echu CONTENT {
        tenant: auth_organization:alpha, connection: connect_connection:echo, connector: "test_echo", major: 0, trigger: "watch",
        kind: "webhook_subscription", verification: "shared_token", key_hash: string::repeat("7", 64),
        secret_path: "connect/webhooks/echu/signing_secret", expires_at: time::now() - 1m, state: "active", created_by: "system"
    };
    CREATE connect_webhook:manuel_echu CONTENT {
        tenant: auth_organization:alpha, connection: connect_connection:echo, connector: "test_echo", major: 0, trigger: "event",
        kind: "webhook_manual", verification: "hmac", key_hash: string::repeat("8", 64),
        secret_path: "connect/webhooks/manuel_echu/signing_secret", expires_at: time::now() - 1s, state: "active", created_by: "system"
    };
};

-- test: point d'arrivée échu, encore actif en base : résolution et rangement refusés (même réponse)
RETURN fn::connect_webhook_resolve({ key_hash: string::repeat("7", 64) }).error.code == "CONNECT_WEBHOOK_NOT_FOUND"
    AND fn::connect_webhook_resolve({ key_hash: string::repeat("8", 64) }).error.code == "CONNECT_WEBHOOK_NOT_FOUND"
    AND fn::connect_inbox_record({ webhook: "connect_webhook:echu", provider_event_id: "late-1", body_hash: string::repeat("1", 64), body: {} }).error.code == "CONNECT_WEBHOOK_NOT_FOUND"
    AND (SELECT VALUE state FROM ONLY connect_webhook:echu) = "active";

-- préparation: points échus retirés (la suite compte les points d'arrivée)
{
    UPDATE connect_webhook:echu, connect_webhook:manuel_echu SET state = "deleted";
};

-- test: connexion supprimée : ses points d'arrivée retirés avec elle
{
    LET $deleted = fn::connect_connection_delete({ connection: "connect_connection:echo" });
    LET $graph = <record> (SELECT VALUE graph FROM ONLY passe:w);
    LET $fiche = fn::secrets_secret_create({ tenant: "auth_organization:alpha", path: "connect/webhooks/" + <string> record::id($graph) + "/signing_secret", kind: "signing_key", consumers: ["lyxal_connect"], visibility: "restricted" });
    LET $cleaned = fn::connect_connection_secret_destroy({ connection: "connect_connection:echo" });
    RETURN $deleted.ok AND (SELECT VALUE state FROM ONLY <record> (SELECT VALUE soon FROM ONLY passe:w)) = "deleted"
        AND $cleaned.ok AND $cleaned.data.secret_destroyed_at IS NOT NONE
        AND (SELECT VALUE [state, secret_destroyed_at IS NOT NONE] FROM ONLY $graph) == ["deleted", true]
        AND !record::exists(<record> $fiche.data.id)
        AND fn::connect_webhook_view((SELECT * FROM ONLY <record> (SELECT VALUE soon FROM ONLY passe:w))).subscription_id = "ch-1b"
        AND fn::connect_webhook_load({ webhook: "connect_webhook:absent" }).error.error.code = "CONNECT_WEBHOOK_NOT_FOUND"
        AND fn::connect_inbox_view((SELECT * FROM ONLY <record> (SELECT VALUE inbox FROM ONLY passe:w)), false).body IS NONE;
};

-- test: purge : sessions d'autorisation et jetons échus, messages au-delà de la conservation
{
    CREATE connect_publication:vieux CONTENT { connector: "x", version: "0.0.1", fingerprint: string::repeat("0", 64), origin: "release", actor: "system", expires_at: time::now() - 2h };
    CREATE connect_oauth_session:vieille CONTENT {
        tenant: auth_organization:alpha, identity: auth_identity:admin, session: auth_session:admin, connector: "test_echo", major: 0,
        app: (SELECT VALUE id FROM connect_app LIMIT 1)[0], connection_key: "kvieille", scopes: [], return_to: "/",
        state_hash: string::repeat("7", 64), browser_hash: string::repeat("7", 64), expires_at: time::now() - 2h
    };
    UPSERT connect_settings:alpha MERGE { tenant: auth_organization:alpha, inbox_retention_days: 1 };
    CREATE connect_inbox:vieux CONTENT { tenant: auth_organization:alpha, webhook: <record> (SELECT VALUE first FROM ONLY passe:w), source: <record> (SELECT VALUE first FROM ONLY passe:w), provider_event_id: "old", body_hash: string::repeat("3", 64), body: {}, received_at: time::now() - 2d };
    LET $purged = fn::connect_purge_due({});
    RETURN $purged.data == { oauth_sessions: 1, publications: 1, inbox: 1, secrets_destroyed: 0, secrets_held: 0, secrets_failed: 0, rotations_finished: 0, rotations_failed: 0, usage: 0, usage_batches: 0, poll_seen: 0 }
        AND !record::exists(connect_inbox:vieux) AND record::exists(<record> (SELECT VALUE inbox FROM ONLY passe:w))
        AND !record::exists(connect_publication:vieux) AND !record::exists(connect_oauth_session:vieille);
};

-- test: le compte de service connect.worker purge
-- en tant que: robot
RETURN fn::connect_purge_due({ limit: 10 }).data == { oauth_sessions: 0, publications: 0, inbox: 0, secrets_destroyed: 0, secrets_held: 0, secrets_failed: 0, rotations_finished: 0, rotations_failed: 0, usage: 0, usage_batches: 0, poll_seen: 0 };

-- test: fonctions internes : incohérences d'un déclencheur, contexte d'un appel, nettoyage du secret d'un point actif
RETURN fn::connect_trigger_problems({ id: "t", kind: "webhook_manual", verification: "hmac", secret: "generated" }) == [["triggers.t", "CONNECT_SIGNATURE_REQUIRED"]]
    AND fn::connect_trigger_problems({ id: "t", kind: "webhook_subscription", verification: "shared_token", secret: "generated", signature: { header: "x-jeton", pointer: "/jeton" } }) == [["triggers.t", "CONNECT_SIGNATURE_REQUIRED"], ["triggers.t", "CONNECT_SUBSCRIPTION_REQUIRED"]]
    AND fn::connect_trigger_problems({ id: "t", kind: "webhook_app", verification: "hmac", secret: "generated" }) == [["triggers.t", "CONNECT_SIGNATURE_REQUIRED"], ["triggers.t", "CONNECT_ROUTE_REQUIRED"], ["triggers.t", "CONNECT_SECRET_SUPPLIED_REQUIRED"]]
    AND fn::connect_trigger_problems({ id: "t", kind: "webhook_manual", verification: "hmac", secret: "provider", signature: { header: "x-signature" }, keep_headers: ["x-signature"] }) == [["triggers.t", "CONNECT_SUBSCRIPTION_REQUIRED"], ["triggers.t", "CONNECT_HEADER_NOT_KEPT"]]
    AND array::all(fn::test_connector_webhook().header.triggers, |$t| fn::connect_trigger_problems(object::extend($t, { secret: "generated" })) == [])
    AND fn::connect_call_context(
        { id: connect_connection:x, tenant: auth_organization:alpha, state: "active", connector: "test_echo", major: 0, auth_mode: "bearer", secret_path: "p", config: {} },
        { version: "0.1.0", fingerprint: "f", data: { auth: [{ kind: "bearer", apply: "bearer" }], destination: "declared" } },
        { base_url: "https://echo.lyxal.test/v1", hosts: { exact: ["echo.lyxal.test"], suffixes: [] } },
        { operation: "subscription.watch", effect: "write" }
    ) == {
        connection: connect_connection:x, tenant: auth_organization:alpha, state: "active", connector: "test_echo", major: 0, version: "0.1.0", fingerprint: "f",
        auth_mode: "bearer", apply: "bearer", auth: { kind: "bearer", apply: "bearer" }, app: NONE, secret_path: "p", token_expires_at: NONE, config: {},
        account: { id: NONE, label: NONE }, service_account: NONE, app_installation: NONE, granted_scopes: NONE, destination: "declared", base_url: "https://echo.lyxal.test/v1", hosts: { exact: ["echo.lyxal.test"], suffixes: [] }, address: {},
        rate_limit: NONE, test_operation: NONE, whoami_operation: NONE, operation: "subscription.watch", effect: "write"
    }
    AND fn::connect_webhook_secret_cleanup({ state: "active", secret_destroyed_at: NONE }).code = "CONNECT_WEBHOOK_STATE_INVALID"
    AND fn::connect_webhook_secret_cleanup({ state: "deleted", secret_destroyed_at: time::now() }).done;

-- test: connecteur de réception seule refusé s'il déclare un service à appeler (adresse, opération, moyen d'authentification)
{
    LET $check = |$data: object| fn::connect_definition_check({ data: $data, connector: "webhook", version: "0.2.0", major: 0, operations: [], schemes: { auth: ["none", "bearer"], apply: ["none", "bearer"], verification: ["hmac", "shared_token"], handshake: [], encoder: [], subscription: [], signature: [] } });
    LET $base = object::extend(fn::test_connector_webhook().header, { version: "0.2.0" });
    LET $valid = $check($base);
    LET $address = $check(object::extend($base, { base_url: "https://exemple.fr", hosts: { exact: ["exemple.fr"], suffixes: [] } }));
    LET $secret = $check(object::extend($base, { auth: [{ kind: "bearer", apply: "bearer" }] }));
    LET $unsigned = $check(object::extend($base, { triggers: [{ id: "x", kind: "webhook_manual", verification: "hmac" }] }));
    RETURN $valid.valid
        AND $address.by_field.destination == ["CONNECT_DESTINATION_NONE_INVALID"]
        AND $secret.by_field.destination == ["CONNECT_DESTINATION_NONE_INVALID"]
        AND $unsigned.by_field["triggers.x"] == ["CONNECT_SIGNATURE_REQUIRED"];
};

-- préparation: écritures des points d'arrivée et de la boîte d'arrivée refusées par la table
{
    DEFINE TABLE OVERWRITE connect_webhook TYPE NORMAL SCHEMAFULL PERMISSIONS FOR select FULL FOR create, update, delete NONE;
    DEFINE TABLE OVERWRITE connect_inbox TYPE NORMAL SCHEMAFULL PERMISSIONS FOR select FULL FOR create, update, delete NONE;
    CREATE connect_connection:echo2 CONTENT { tenant: auth_organization:alpha, connector: "test_echo", major: 0, auth_mode: "bearer", label: "Écho 2", secret_path: "connect/connections/echo2/credentials", state: "active", created_by: "system" };
};

-- test: écritures refusées par la table, erreur explicite
-- en tant que: admin
RETURN fn::connect_webhook_create({ tenant: "auth_organization:alpha", connection: "connect_connection:echo2", trigger: "event", key_hash: string::repeat("9", 64) }).error.code == "CONNECT_WRITE_FORBIDDEN"
    AND fn::connect_webhook_delete({ webhook: (SELECT VALUE soon FROM ONLY passe:w) }).error.code == "CONNECT_WEBHOOK_NOT_FOUND"
    AND fn::connect_inbox_ack({ inbox: (SELECT VALUE inbox FROM ONLY passe:w) }).error.code == "CONNECT_WRITE_FORBIDDEN";

-- test: abonnement renouvelé par le compte de service : écriture refusée par la table
-- en tant que: robot
RETURN fn::connect_webhook_renewed({ webhook: (SELECT VALUE soon FROM ONLY passe:w), expires_at: time::now() + 1d }).error.code == "CONNECT_WEBHOOK_NOT_FOUND";
