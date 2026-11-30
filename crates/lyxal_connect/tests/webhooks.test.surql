-- lyxal-test: assertions
-- Webhooks entrants : point d'arrivée d'une connexion (déclencheur manuel) et d'une application,
-- clé illisible, résolution par la session système (même réponse pour l'inconnu, le retiré et
-- l'expiré), boîte d'arrivée dédoublonnée et événement sans corps, lecture et prise en compte par
-- l'abonné, abonnements à renouveler et expirés, purge, écritures refusées par la table.
-- connecteurs: test_echo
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
    CREATE auth_identity:autre CONTENT { schema: auth_identity_schema:default_v1, traits: { email: "autre@lyxal.test" } };
    RELATE auth_identity:autre->auth_member_of->auth_organization:beta;
    CREATE auth_session:autre CONTENT { identity: auth_identity:autre, organization: auth_organization:beta, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d };
    CREATE auth_identity:robot CONTENT { schema: auth_identity_schema:default_v1, traits: { email: "robot@lyxal.test" } };
    CREATE auth_session:robot CONTENT { identity: auth_identity:robot, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d };
    LET $begin = fn::connect_definition_publish_begin({ connector: "test_echo", version: "0.1.0", fingerprint: string::repeat("a", 64), origin: "release" });
    LET $registered = fn::connect_definition_register({
        token: $begin.data.token, connector: "test_echo", version: "0.1.0", fingerprint: string::repeat("a", 64), source: "-- test_echo",
        functions: ["connect_op_test_echo_v0_definition", "connect_op_test_echo_v0_ping_request", "connect_op_test_echo_v0_ping_response", "connect_op_test_echo_v0_message_send_request", "connect_op_test_echo_v0_message_send_response", "connect_op_test_echo_v0_items_list_request", "connect_op_test_echo_v0_items_list_response"],
        data: fn::connect_op_test_echo_v0_definition(),
        schemes: { auth: ["none", "api_key_header", "api_key_query", "basic", "bearer", "oauth2_code", "oauth2_client_credentials", "oauth2_jwt_bearer"], verification: ["stripe_v1", "slack_v0", "hmac_sha256_hex", "shared_token", "none"], handshake: ["slack_url_verification", "ms_graph_validation_token", "google_channel_sync"], encoder: ["mime_base64url"], subscription: ["google_watch", "ms_graph_subscription"] }
    });
    IF !$registered.ok { THROW "PREPARATION_REFUSEE"; };
    CREATE connect_connection:echo CONTENT { tenant: auth_organization:alpha, connector: "test_echo", major: 0, auth_mode: "bearer", owner: auth_identity:admin, label: "Écho", secret_path: "connect/connections/echo/credentials", state: "active", created_by: "system" };
    DEFINE TABLE OVERWRITE passe SCHEMALESS PERMISSIONS FULL;
};

-- test: point d'arrivée manuel d'une connexion : schéma de vérification du déclencheur, clé illisible
-- en tant que: admin
{
    LET $created = fn::connect_webhook_create({ tenant: "auth_organization:alpha", connection: "connect_connection:echo", trigger: "event", key_hash: string::repeat("A", 64), subscriber: { module: "lyxal_automation", ref: "flux-1" } });
    UPSERT passe:w SET first = <string> $created.data.id;
    RETURN $created.ok AND $created.data.kind = "webhook_manual" AND $created.data.verification = "hmac_sha256_hex" AND $created.data.state = "active"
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
    AND fn::connect_webhook_create({ tenant: "auth_organization:beta", connection: "connect_connection:echo", trigger: "event", key_hash: string::repeat("b", 64) }).error.code == "CONNECT_PERMISSION_DENIED";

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
    RETURN $resolved.ok AND $resolved.data.webhook = <record> (SELECT VALUE first FROM ONLY passe:w) AND $resolved.data.verification = "hmac_sha256_hex"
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
    CREATE connect_connection:routee CONTENT { tenant: auth_organization:alpha, connector: "test_echo", major: 0, auth_mode: "oauth2_code", app: $app.data.id, label: "Routée", secret_path: "connect/connections/routee/credentials", state: "active", created_by: "system" };
    LET $created = fn::connect_webhook_create({ app: <string> $app.data.id, trigger: "app_event", key_hash: string::repeat("c", 64) });
    LET $wrong = fn::connect_webhook_create({ app: <string> $app.data.id, trigger: "event", key_hash: string::repeat("d", 64) });
    LET $routed = fn::connect_inbox_record({ webhook: <string> $created.data.id, connection: "connect_connection:routee", provider_event_id: "Ev1", body_hash: string::repeat("2", 64), body: { team_id: "T1" } });
    LET $outsider = fn::connect_inbox_record({ webhook: <string> $created.data.id, connection: "connect_connection:echo", provider_event_id: "Ev2", body_hash: string::repeat("2", 64), body: {} });
    RETURN $created.ok AND $created.data.tenant IS NONE AND $created.data.kind = "webhook_app" AND $wrong.error.code = "CONNECT_TRIGGER_NOT_FOUND"
        AND $routed.ok AND (SELECT VALUE [tenant, connection] FROM ONLY $routed.data.inbox) == [auth_organization:alpha, connect_connection:routee]
        AND $outsider.error.code = "CONNECT_CONNECTION_NOT_FOUND";
};

-- test: abonnement à renouveler, puis abonnement échu passé en expired (événement)
{
    LET $soon = fn::connect_webhook_create({ tenant: "auth_organization:alpha", connection: "connect_connection:echo", trigger: "watch", key_hash: string::repeat("e", 64), subscription_id: "ch-1", expires_at: time::now() + 2h });
    LET $later = fn::connect_webhook_create({ tenant: "auth_organization:alpha", connection: "connect_connection:echo", trigger: "watch", key_hash: string::repeat("f", 64), subscription_id: "ch-2", expires_at: time::now() + 5d });
    UPSERT passe:w SET soon = <string> $soon.data.id;
    LET $due = fn::connect_webhook_renew_due({});
    LET $renewed = fn::connect_webhook_renewed({ webhook: <string> $soon.data.id, expires_at: time::now() + 7d, subscription_id: "ch-1b" });
    UPDATE connect_webhook SET expires_at = time::now() - 1m WHERE id = $later.data.id;
    LET $after_due = fn::connect_webhook_renew_due({ within: 1h });
    RETURN $due.data.items.webhook == [$soon.data.id] AND $due.data.expired = 0
        AND $renewed.data.subscription_id = "ch-1b" AND $renewed.data.renewed_at IS NOT NONE
        AND $after_due.data.expired = 1 AND $after_due.data.items == []
        AND (SELECT VALUE state FROM ONLY $later.data.id) = "expired"
        AND count(SELECT id FROM event_outbox WHERE event_type = "connect.webhook.expired") = 1
        AND fn::connect_webhook_resolve({ key_hash: string::repeat("f", 64) }).error.code = "CONNECT_WEBHOOK_NOT_FOUND"
        AND fn::connect_webhook_renewed({ webhook: <string> $later.data.id, expires_at: time::now() + 1d }).error.code = "CONNECT_WEBHOOK_NOT_FOUND";
};

-- test: renouvellement des abonnements réservé à la session système et à connect.worker
-- en tant que: admin
RETURN fn::connect_webhook_renew_due({}).error.code == "CONNECT_PERMISSION_DENIED"
    AND fn::connect_webhook_renewed({ webhook: (SELECT VALUE soon FROM ONLY passe:w), expires_at: time::now() + 1d }).error.code == "CONNECT_PERMISSION_DENIED"
    AND fn::connect_purge_due({}).error.code == "CONNECT_PERMISSION_DENIED";

-- test: le compte de service connect.worker liste les abonnements et lit la boîte d'arrivée
-- en tant que: robot
RETURN fn::connect_webhook_renew_due({ within: 30d }).data.items.webhook == [<record> (SELECT VALUE soon FROM ONLY passe:w)]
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
    kind: "webhook_manual", verification: "hmac_sha256_hex", key_hash: string::repeat("9", 64),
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
    AND count(SELECT id FROM event_outbox WHERE event_type = "connect.webhook.created") = 4;

-- préparation: points d'arrivée actifs dont l'échéance est passée, avant la tâche de fond (abonnement et manuel)
{
    CREATE connect_webhook:echu CONTENT {
        tenant: auth_organization:alpha, connection: connect_connection:echo, connector: "test_echo", major: 0, trigger: "watch",
        kind: "webhook_subscription", verification: "shared_token", key_hash: string::repeat("7", 64),
        secret_path: "connect/webhooks/echu/signing_secret", expires_at: time::now() - 1m, state: "active", created_by: "system"
    };
    CREATE connect_webhook:manuel_echu CONTENT {
        tenant: auth_organization:alpha, connection: connect_connection:echo, connector: "test_echo", major: 0, trigger: "event",
        kind: "webhook_manual", verification: "hmac_sha256_hex", key_hash: string::repeat("8", 64),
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
    RETURN $deleted.ok AND (SELECT VALUE state FROM ONLY <record> (SELECT VALUE soon FROM ONLY passe:w)) = "deleted"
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
    CREATE connect_inbox:vieux CONTENT { tenant: auth_organization:alpha, webhook: <record> (SELECT VALUE first FROM ONLY passe:w), provider_event_id: "old", body_hash: string::repeat("3", 64), body: {}, received_at: time::now() - 2d };
    LET $purged = fn::connect_purge_due({});
    RETURN $purged.data == { oauth_sessions: 1, publications: 1, inbox: 1, secrets_destroyed: 0, secrets_failed: 0 }
        AND !record::exists(connect_inbox:vieux) AND record::exists(<record> (SELECT VALUE inbox FROM ONLY passe:w))
        AND !record::exists(connect_publication:vieux) AND !record::exists(connect_oauth_session:vieille);
};

-- test: le compte de service connect.worker purge
-- en tant que: robot
RETURN fn::connect_purge_due({ limit: 10 }).data == { oauth_sessions: 0, publications: 0, inbox: 0, secrets_destroyed: 0, secrets_failed: 0 };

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
