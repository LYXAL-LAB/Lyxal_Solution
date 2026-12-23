-- ============================================================================
-- FONCTIONS : points d'arrivée des webhooks et boîte d'arrivée
-- MODULE    : lyxal_connect
-- ============================================================================
-- L'hôte tire la clé de l'adresse (OsRng) et ne remet ici que son empreinte SHA-256 ; il range
-- le secret de signature dans lyxal_secrets (secret_path). Réception (route de l'hôte) :
-- fn::connect_webhook_resolve → poignée de main et vérification de la signature en Rust →
-- fn::connect_inbox_record (déduplication, événement connect.webhook.received). Abonnements chez
-- le fournisseur (canal Google, abonnement Microsoft, point d'arrivée Stripe) : créés,
-- renouvelés et supprimés par le Rust de l'hôte avec le contexte de fn::connect_webhook_call_prepare.

-- ----------------------------------------------------------------------------
-- fn::connect_webhook_view (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_webhook_view($row: object) -> object {
    RETURN {
        id: $row.id,
        tenant: $row.tenant,
        connection: $row.connection,
        app: $row.app,
        connector: $row.connector,
        major: $row.major,
        trigger: $row.trigger,
        kind: $row.kind,
        verification: $row.verification,
        secret_path: $row.secret_path,
        config: $row.config ?? {},
        subscription_id: $row.subscription_id,
        subscription_resource: $row.subscription_resource,
        expires_at: $row.expires_at,
        renewed_at: $row.renewed_at,
        renew_requested_at: $row.renew_requested_at,
        secret_destroyed_at: $row.secret_destroyed_at,
        previous_secret_path: $row.previous_secret_path,
        previous_valid_until: $row.previous_valid_until,
        previous_subscription_id: $row.previous_subscription.subscription_id,
        previous_subscription_resource: $row.previous_subscription.resource,
        previous_subscription_expires_at: $row.previous_subscription.expires_at,
        previous_subscription_attempts: $row.previous_subscription.attempts,
        previous_subscriptions_abandoned: $row.previous_subscriptions_abandoned ?? 0,
        rotation_requested_at: $row.rotation.requested_at,
        rotations: $row.rotations ?? 0,
        rotation_unsettled_at: $row.rotation_unsettled_at,
        rotations_unsettled: $row.rotations_unsettled ?? 0,
        url_revealed_at: $row.url_revealed_at,
        secret_learned_at: $row.secret_learned_at,
        secret_learning_until: $row.secret_learning.until,
        subscriber: $row.subscriber,
        state: $row.state,
        created_by: $row.created_by,
        created_at: $row.created_at,
        updated_at: $row.updated_at
    };
} COMMENT "Interne : vue d'un point d'arrivée (sans la clé de l'adresse ni secret) : chemins des secrets en service et précédent (rotation), fin du chevauchement, ancien abonnement recréé gardé jusqu'à la fin du chevauchement (previous_subscription_* : identifiant, ressource, échéance, essais de suppression en échec ; previous_subscriptions_abandoned), rotation en attente, bascule à issue inconnue chez le fournisseur (rotation_unsettled_at, rotations_unsettled), dernier réaffichage de l'adresse, secret reçu à la poignée de main et réservation de son rangement en cours (secret_learning_until ; jamais le jeton)";

-- ----------------------------------------------------------------------------
-- fn::connect_webhook_trigger (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_webhook_trigger($row: object) -> option<object> {
    LET $definition = fn::connect_definition_current($row.connector, $row.major);
    RETURN array::find($definition.data.triggers ?? [], |$t| $t.id = $row.trigger);
} COMMENT "Interne : données du déclencheur d'un point d'arrivée dans la version en service de son connecteur (NONE : déclencheur retiré)";

-- ----------------------------------------------------------------------------
-- fn::connect_webhook_load (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_webhook_load($params: object) -> object {
    LET $report = fn::validation_object_execute($params, {
        fields: {
            webhook: { pipeline: [{ rule: "record", options: { expected_table: "connect_webhook" } }], required: true },
            language: { pipeline: [{ rule: "language_code", options: { allow_alpha3: false } }], default: "fr" }
        },
        unknown_keys: "reject"
    }, 10);
    IF !$report.valid { RETURN { error: fn::connect_invalid($params, $report.by_field) }; };
    LET $p = $report.value;
    LET $row = (SELECT * FROM ONLY $p.webhook);
    IF $row == NONE { RETURN { error: fn::error_result("CONNECT_WEBHOOK_NOT_FOUND", $p.language, {}) }; };
    IF !fn::connect_can({ action: "webhook_manage", tenant: $row.tenant }) { RETURN { error: fn::error_result("CONNECT_PERMISSION_DENIED", $p.language, {}) }; };
    RETURN { row: $row, language: $p.language };
} COMMENT "Interne : point d'arrivée désigné ({ webhook }) lu avec les droits de l'appelant ; { row, language } ou { error }";

-- ----------------------------------------------------------------------------
-- fn::connect_webhook_create
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_webhook_create($params: object) {
    LET $report = fn::validation_object_execute($params, {
        fields: {
            tenant: { pipeline: [{ rule: "record", options: { expected_table: "auth_organization" } }] },
            connection: { pipeline: [{ rule: "record", options: { expected_table: "connect_connection" } }] },
            app: { pipeline: [{ rule: "record", options: { expected_table: "connect_app" } }] },
            connector: { pipeline: [{ rule: "snake_case_name", options: { min_length: 1, max_length: 64 } }] },
            trigger: { pipeline: [{ rule: "snake_case_name", options: { min_length: 1, max_length: 64 } }], required: true },
            key_hash: { pipeline: [{ rule: "hexadecimal", options: { min_length: 64, max_length: 64, allow_prefix: false } }], required: true },
            config: { pipeline: [{ rule: "is_object" }, { rule: "max_serialized_length", options: { max_length: 4096 } }], default: {} },
            subscriber: { pipeline: [{ rule: "is_object" }, { rule: "object", options: { schema: { fields: {
                module: { pipeline: [{ rule: "snake_case_name", options: { min_length: 1, max_length: 64 } }], required: true },
                ref: { pipeline: [{ rule: "optional_string", options: { min_length: 1, max_length: 256 } }] }
            }, unknown_keys: "reject" } } }] },
            language: { pipeline: [{ rule: "language_code", options: { allow_alpha3: false } }], default: "fr" }
        },
        unknown_keys: "reject"
    }, 30);
    IF !$report.valid { RETURN fn::connect_invalid($params, $report.by_field); };
    LET $p = $report.value;
    -- Rattachement : une connexion (abonnement, manuel), une application (webhook d'application),
    -- ou un connecteur de réception seule pour l'organisation (webhook générique)
    IF array::len(array::filter([$p.connection, $p.app, $p.connector], |$v| $v IS NOT NONE)) != 1 {
        RETURN fn::connect_invalid($params, { connection: ["CONNECT_CONNECTION_OR_APP"] });
    };
    IF $p.connector IS NOT NONE AND $p.tenant IS NONE { RETURN fn::connect_invalid($params, { tenant: ["CORE_VALIDATION_REQUIRED"] }); };
    IF !fn::connect_can({ action: "webhook_manage", tenant: $p.tenant }) { RETURN fn::error_result("CONNECT_PERMISSION_DENIED", $p.language, {}); };
    LET $connection = IF $p.connection IS NONE { NONE } ELSE { (SELECT * FROM ONLY $p.connection) };
    IF $p.connection IS NOT NONE AND ($connection == NONE OR $connection.tenant != $p.tenant OR $connection.state IN ["revoked", "deleted"]) {
        RETURN fn::error_result("CONNECT_CONNECTION_NOT_FOUND", $p.language, {});
    };
    LET $app = IF $p.app IS NONE { NONE } ELSE { (SELECT * FROM ONLY $p.app) };
    IF $p.app IS NOT NONE AND ($app == NONE OR $app.tenant != $p.tenant) { RETURN fn::error_result("CONNECT_APP_NOT_FOUND", $p.language, {}); };
    LET $connector = $connection.connector ?? $app.connector ?? $p.connector;
    LET $definition = fn::connect_definition_current($connector, $connection.major);
    IF $definition IS NONE { RETURN fn::connect_definition_missing($connector, $connection.major, $p.language); };
    IF !fn::connect_enabled(fn::connect_settings_effective({ tenant: $p.tenant }), $connector) {
        RETURN fn::error_result("CONNECT_DEFINITION_DISABLED", $p.language, { connector: $connector });
    };
    -- Connecteur de réception seule : sans connexion ; tout autre : jamais sans connexion ni application
    IF ($definition.data.destination = "none") != ($p.connector IS NOT NONE) {
        RETURN fn::error_result("CONNECT_TRIGGER_NOT_FOUND", $p.language, { trigger: $p.trigger });
    };
    LET $trigger = array::find($definition.data.triggers, |$t| $t.id = $p.trigger AND $t.kind != "polling");
    -- Webhook d'application : rattaché à l'application ; abonnement et manuel : à une connexion
    IF $trigger IS NONE OR ($trigger.kind = "webhook_app") != ($p.app IS NOT NONE) {
        RETURN fn::error_result("CONNECT_TRIGGER_NOT_FOUND", $p.language, { trigger: $p.trigger });
    };
    -- Portées exigées par le déclencheur, pour une connexion OAuth (autorisation progressive)
    LET $missing = IF $connection.auth_mode IN ["oauth2_code", "oauth2_jwt_bearer"] { array::complement($trigger.scopes ?? [], $connection.scopes ?? []) } ELSE { [] };
    IF array::len($missing) > 0 { RETURN fn::error_result("CONNECT_SCOPE_MISSING", $p.language, { missing: $missing }); };
    -- Configuration du déclencheur : schéma config de ses données (format de règles de lyxal_core)
    LET $checked = fn::connect_input_check($p.config, $trigger.config ?? { fields: {}, unknown_keys: "reject" });
    IF !$checked.valid { RETURN fn::error_result("CONNECT_INPUT_INVALID", $p.language, { fields: $checked.by_field }); };
    LET $key = fn::connect_new_key();
    LET $row = (CREATE ONLY type::record("connect_webhook", $key) CONTENT {
        tenant: $p.tenant,
        connection: $p.connection,
        app: $p.app,
        connector: $connector,
        major: $definition.major,
        trigger: $p.trigger,
        kind: $trigger.kind,
        verification: $trigger.verification,
        key_hash: string::lowercase($p.key_hash),
        secret_path: "connect/webhooks/" + $key + "/signing_secret",
        config: $checked.value,
        subscriber: $p.subscriber,
        state: "active",
        created_by: fn::connect_caller().actor
    });
    IF $row == NONE { RETURN fn::error_result("CONNECT_WRITE_FORBIDDEN", $p.language, { table: "connect_webhook" }); };
    RETURN fn::result_ok(object::extend(fn::connect_webhook_view($row), { secret: $trigger.secret ?? "generated", secret_encoding: $trigger.signature.secret_encoding, secret_prefix: $trigger.signature.secret_prefix, subscription: $trigger.subscription, handshake: $trigger.handshake }));
} COMMENT "Crée un point d'arrivée ({ tenant (NONE : application de l'installation), connection (abonnement, manuel), app (webhook d'application) ou connector (connecteur de réception seule, destination none : webhook générique), trigger (déclencheur webhook des données du connecteur), key_hash (SHA-256 hexadécimal de la clé de l'adresse, tirée par l'hôte), config (configuration du déclencheur, validée par son schéma config : CONNECT_INPUT_INVALID), subscriber ({ module, ref }) }) ; connecteur permis, portées du déclencheur accordées (CONNECT_SCOPE_MISSING). Rend le point d'arrivée, le chemin du secret de signature (rangé par l'hôte), l'origine du secret (secret : generated, supplied, provider, handshake), le cycle de vie de l'abonnement chez le fournisseur (subscription) et la poignée de main (handshake). Droit connect.webhook.manage ; installation : connect.installation.manage";

-- ----------------------------------------------------------------------------
-- fn::connect_webhook_get
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_webhook_get($params: object) {
    LET $loaded = fn::connect_webhook_load($params);
    IF $loaded.error IS NOT NONE { RETURN $loaded.error; };
    RETURN fn::result_ok(fn::connect_webhook_view($loaded.row));
} COMMENT "Point d'arrivée ({ webhook }), sans clé ni secret. Droit connect.webhook.manage";

-- ----------------------------------------------------------------------------
-- fn::connect_webhook_list
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_webhook_list($params: object) {
    LET $report = fn::validation_object_execute($params, {
        fields: {
            tenant: { pipeline: [{ rule: "record", options: { expected_table: "auth_organization" } }] },
            connection: { pipeline: [{ rule: "record", options: { expected_table: "connect_connection" } }] },
            state: { pipeline: [{ rule: "enum", options: { allowed: ["active", "expired", "deleted"], case_sensitive: true } }] },
            limit: { pipeline: [{ rule: "integer", options: { min_value: 1, max_value: 500 } }], default: 100 },
            start: { pipeline: [{ rule: "integer", options: { min_value: 0 } }], default: 0 },
            language: { pipeline: [{ rule: "language_code", options: { allow_alpha3: false } }], default: "fr" }
        },
        unknown_keys: "reject"
    }, 20);
    IF !$report.valid { RETURN fn::connect_invalid($params, $report.by_field); };
    LET $p = $report.value;
    IF !fn::connect_can({ action: "webhook_manage", tenant: $p.tenant }) { RETURN fn::error_result("CONNECT_PERMISSION_DENIED", $p.language, {}); };
    LET $rows = (SELECT * FROM connect_webhook
        WHERE tenant = $p.tenant
            AND ($p.connection IS NONE OR connection = $p.connection)
            AND (($p.state IS NONE AND state != "deleted") OR state = $p.state)
        ORDER BY created_at DESC, id DESC);
    RETURN fn::result_ok({ items: array::map(array::slice($rows, $p.start, $p.start + $p.limit), |$r| fn::connect_webhook_view($r)), total: array::len($rows) });
} COMMENT "Points d'arrivée d'une portée ({ tenant, connection, state (sans état : tous sauf deleted), limit, start }), les plus récents d'abord : { items, total }. Droit connect.webhook.manage";

-- ----------------------------------------------------------------------------
-- fn::connect_webhook_delete
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_webhook_delete($params: object) {
    LET $loaded = fn::connect_webhook_load($params);
    IF $loaded.error IS NOT NONE { RETURN $loaded.error; };
    IF $loaded.row.state = "deleted" { RETURN fn::error_result("CONNECT_WEBHOOK_NOT_FOUND", $loaded.language, {}); };
    LET $updated = (UPDATE ONLY $loaded.row.id SET state = "deleted" RETURN AFTER);
    IF $updated == NONE { RETURN fn::error_result("CONNECT_WRITE_FORBIDDEN", $loaded.language, { table: "connect_webhook" }); };
    RETURN fn::result_ok(fn::connect_webhook_view($updated));
} COMMENT "Retire un point d'arrivée ({ webhook }) : l'adresse répond 404 ; l'hôte supprime l'abonnement chez le fournisseur au mieux (et l'ancien abonnement d'une rotation encore gardé pendant le chevauchement) puis détruit aussitôt le secret de signature (fn::connect_webhook_secret_destroy). Droit connect.webhook.manage";

-- ----------------------------------------------------------------------------
-- fn::connect_webhook_resolve
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_webhook_resolve($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        key_hash: { checks: [|$v: any| fn::validation_hexadecimal($v, 64, 64, false)], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::connect_invalid($params, $report.by_field); };
    LET $p = $report.value;
    IF !fn::connect_caller().system { RETURN fn::error_result("CONNECT_PERMISSION_DENIED", $p.language, {}); };
    LET $row = (SELECT * FROM ONLY connect_webhook WHERE key_hash = string::lowercase($p.key_hash) LIMIT 1);
    -- Clé inconnue, point retiré ou expiré (état, ou échéance passée avant la tâche de fond),
    -- connexion révoquée : même réponse
    IF $row == NONE OR $row.state != "active" OR ($row.expires_at IS NOT NONE AND $row.expires_at <= time::now()) { RETURN fn::error_result("CONNECT_WEBHOOK_NOT_FOUND", $p.language, {}); };
    LET $connection = IF $row.connection IS NONE { NONE } ELSE { (SELECT state FROM ONLY $row.connection) };
    IF $row.connection IS NOT NONE AND ($connection == NONE OR $connection.state IN ["revoked", "deleted"]) { RETURN fn::error_result("CONNECT_WEBHOOK_NOT_FOUND", $p.language, {}); };
    LET $definition = fn::connect_definition_current($row.connector, $row.major);
    LET $trigger = array::find($definition.data.triggers ?? [], |$t| $t.id = $row.trigger);
    IF $trigger IS NONE { RETURN fn::error_result("CONNECT_WEBHOOK_NOT_FOUND", $p.language, {}); };
    RETURN fn::result_ok({
        webhook: $row.id,
        tenant: $row.tenant,
        connection: $row.connection,
        app: $row.app,
        connector: $row.connector,
        major: $row.major,
        kind: $row.kind,
        trigger: $trigger,
        verification: $row.verification,
        secret_path: $row.secret_path,
        -- Rotation : ancien secret pendant le chevauchement, nouveau dès son rangement
        -- (bascule à issue inconnue chez le fournisseur : ancien secret accepté jusqu'à la confirmation)
        previous_secret_path: IF $row.rotation_unsettled_at IS NOT NONE OR ($row.previous_valid_until IS NOT NONE AND $row.previous_valid_until > time::now()) { $row.previous_secret_path } ELSE { NONE },
        pending_secret_path: $row.rotation.secret_path,
        -- Ancien abonnement recréé, gardé jusqu'à la fin du chevauchement : ses messages sont
        -- reçus (ancien secret), ses notifications de cycle de vie ignorées (jamais renouvelé)
        previous_subscription_id: $row.previous_subscription.subscription_id,
        -- Secret reçu à la poignée de main (Asana, Notion) : attendu tant qu'il n'est pas reçu
        awaiting_secret: ($trigger.secret ?? "generated") = "handshake" AND $row.secret_learned_at IS NONE,
        config: $row.config ?? {},
        subscription_id: $row.subscription_id,
        subscription_resource: $row.subscription_resource,
        max_bytes: fn::connect_settings_effective({ tenant: $row.tenant }).webhook_max_bytes
    });
} COMMENT "Session système, à la réception : point d'arrivée actif désigné par l'empreinte de la clé de l'adresse ({ key_hash }) : { webhook, tenant, connection, app, connector, major, kind, trigger (données : poignée de main, signature, pointeurs de l'identifiant et du type d'événement, en-têtes gardés, lot, routage), verification, secret_path, previous_secret_path (rotation : ancien secret encore accepté, jusqu'à la fin du chevauchement, ou jusqu'à la confirmation d'une bascule à issue inconnue chez le fournisseur), pending_secret_path (rotation en attente : nouveau secret, accepté dès son rangement), previous_subscription_id (ancien abonnement recréé, gardé jusqu'à la fin du chevauchement : ses messages sont reçus, ses notifications de cycle de vie ignorées), awaiting_secret (secret attendu de la poignée de main), config, subscription_id, subscription_resource, max_bytes }. Inconnu, retiré, expiré (état expired, ou échéance expires_at passée, quelle que soit la sorte du point), ou connexion révoquée : CONNECT_WEBHOOK_NOT_FOUND (même réponse)";

-- ----------------------------------------------------------------------------
-- fn::connect_inbox_record
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_inbox_record($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        webhook: { checks: [|$v: any| fn::validation_record($v, "connect_webhook")], required: true },
        route_key: { checks: [|$v: any| fn::validation_optional_string($v, 1, 256)] },
        provider_event_id: { checks: [|$v: any| fn::validation_required_string($v, 1, 256)], required: true },
        event_type: { checks: [|$v: any| fn::validation_optional_string($v, 1, 128)] },
        body_hash: { checks: [|$v: any| fn::validation_hexadecimal($v, 64, 64, false)], required: true },
        body: { checks: [|$v: any| fn::validation_object($v), |$v: any| fn::validation_max_serialized_length($v, 1048576)], required: true },
        headers: { checks: [|$v: any| fn::validation_object($v), |$v: any| fn::validation_max_serialized_length($v, 8192)] },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::connect_invalid($params, $report.by_field); };
    LET $p = $report.value;
    IF !fn::connect_caller().system { RETURN fn::error_result("CONNECT_PERMISSION_DENIED", $p.language, {}); };
    LET $webhook = (SELECT id, tenant, connection, app, state, expires_at FROM ONLY $p.webhook);
    IF $webhook == NONE OR $webhook.state != "active" OR ($webhook.expires_at IS NOT NONE AND $webhook.expires_at <= time::now()) { RETURN fn::error_result("CONNECT_WEBHOOK_NOT_FOUND", $p.language, {}); };
    -- Webhook d'application : connexion de la même application dont le compte extérieur est la
    -- valeur du champ de routage (team_id de Slack) ; sans routage hors webhook d'application
    IF ($webhook.app IS NOT NONE) != ($p.route_key IS NOT NONE) { RETURN fn::connect_invalid($params, { route_key: ["CONNECT_ROUTE_REQUIRED"] }); };
    LET $routed = IF $webhook.app IS NONE { NONE } ELSE {
        (SELECT id, tenant FROM connect_connection WHERE app = $webhook.app AND account_id = $p.route_key AND state NOT IN ["revoked", "deleted"] ORDER BY created_at ASC LIMIT 1)[0]
    };
    IF $webhook.app IS NOT NONE AND $routed IS NONE { RETURN fn::error_result("CONNECT_CONNECTION_NOT_FOUND", $p.language, {}); };
    LET $existing = (SELECT VALUE id FROM connect_inbox WHERE source = $webhook.id AND provider_event_id = $p.provider_event_id LIMIT 1)[0];
    IF $existing IS NOT NONE { RETURN fn::result_ok({ inbox: $existing, duplicate: true }); };
    LET $row = (CREATE ONLY connect_inbox CONTENT {
        tenant: $routed.tenant ?? $webhook.tenant,
        webhook: $webhook.id,
        source: $webhook.id,
        connection: $routed.id ?? $webhook.connection,
        provider_event_id: $p.provider_event_id,
        event_type: $p.event_type,
        body_hash: string::lowercase($p.body_hash),
        body: $p.body,
        headers: $p.headers,
        state: "received"
    });
    IF $row == NONE { RETURN fn::error_result("CONNECT_WRITE_FORBIDDEN", $p.language, { table: "connect_inbox" }); };
    RETURN fn::result_ok({ inbox: $row.id, duplicate: false });
} COMMENT "Session système, après vérification de la signature : range un message reçu une seule fois ({ webhook, route_key (webhook d'application : compte extérieur lu au champ de routage, la connexion de l'application dont c'est le compte reçoit le message ; aucune : CONNECT_CONNECTION_NOT_FOUND), provider_event_id, event_type, body_hash, body (objet JSON, 1 Mio au plus), headers (en-têtes gardés, 8 Kio au plus) }) ; doublon [point d'arrivée, identifiant] : { inbox, duplicate: true } sans nouvel événement ; sinon événement connect.webhook.received (sans corps). Point retiré, expiré ou échu : CONNECT_WEBHOOK_NOT_FOUND. { inbox, duplicate }";

-- ----------------------------------------------------------------------------
-- fn::connect_inbox_view (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_inbox_view($row: object, $with_body: bool) -> object {
    RETURN object::extend({
        id: $row.id,
        tenant: $row.tenant,
        webhook: $row.webhook,
        poll: $row.poll,
        connection: $row.connection,
        provider_event_id: $row.provider_event_id,
        event_type: $row.event_type,
        body_hash: $row.body_hash,
        state: $row.state,
        received_at: $row.received_at,
        acknowledged_at: $row.acknowledged_at
    }, IF $with_body { { body: $row.body, headers: $row.headers } } ELSE { {} });
} COMMENT "Interne : vue d'un message de la boîte d'arrivée (point d'arrivée, ou abonnement d'interrogation ; corps et en-têtes gardés sur demande)";

-- ----------------------------------------------------------------------------
-- fn::connect_inbox_list
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_inbox_list($params: object) {
    LET $report = fn::validation_object_execute($params, {
        fields: {
            tenant: { pipeline: [{ rule: "record", options: { expected_table: "auth_organization" } }] },
            webhook: { pipeline: [{ rule: "record", options: { expected_table: "connect_webhook" } }] },
            poll: { pipeline: [{ rule: "record", options: { expected_table: "connect_poll_state" } }] },
            state: { pipeline: [{ rule: "enum", options: { allowed: ["received", "dispatched", "failed"], case_sensitive: true } }] },
            limit: { pipeline: [{ rule: "integer", options: { min_value: 1, max_value: 500 } }], default: 100 },
            start: { pipeline: [{ rule: "integer", options: { min_value: 0 } }], default: 0 },
            language: { pipeline: [{ rule: "language_code", options: { allow_alpha3: false } }], default: "fr" }
        },
        unknown_keys: "reject"
    }, 20);
    IF !$report.valid { RETURN fn::connect_invalid($params, $report.by_field); };
    LET $p = $report.value;
    IF !fn::connect_can({ action: "webhook_manage", tenant: $p.tenant }) AND !fn::connect_can({ action: "worker" }) { RETURN fn::error_result("CONNECT_PERMISSION_DENIED", $p.language, {}); };
    LET $rows = (SELECT * FROM connect_inbox
        WHERE tenant = $p.tenant
            AND ($p.webhook IS NONE OR webhook = $p.webhook)
            AND ($p.poll IS NONE OR poll = $p.poll)
            AND ($p.state IS NONE OR state = $p.state)
        ORDER BY received_at DESC, id DESC);
    RETURN fn::result_ok({ items: array::map(array::slice($rows, $p.start, $p.start + $p.limit), |$r| fn::connect_inbox_view($r, false)), total: array::len($rows) });
} COMMENT "Messages reçus et éléments trouvés par interrogation d'une portée ({ tenant, webhook, poll (abonnement d'interrogation), state, limit, start }), les plus récents d'abord, sans corps : { items, total }. Droit connect.webhook.manage ou connect.worker";

-- ----------------------------------------------------------------------------
-- fn::connect_inbox_get
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_inbox_get($params: object) {
    LET $report = fn::validation_object_execute($params, {
        fields: {
            inbox: { pipeline: [{ rule: "record", options: { expected_table: "connect_inbox" } }], required: true },
            language: { pipeline: [{ rule: "language_code", options: { allow_alpha3: false } }], default: "fr" }
        },
        unknown_keys: "reject"
    }, 10);
    IF !$report.valid { RETURN fn::connect_invalid($params, $report.by_field); };
    LET $p = $report.value;
    LET $row = (SELECT * FROM ONLY $p.inbox);
    IF $row == NONE { RETURN fn::error_result("CONNECT_WEBHOOK_NOT_FOUND", $p.language, {}); };
    RETURN fn::result_ok(fn::connect_inbox_view($row, true));
} COMMENT "Message reçu avec son corps et ses en-têtes gardés ({ inbox }) : lecture du consommateur d'un événement connect.webhook.received ou connect.trigger.items, avec ses droits (connect.webhook.manage de l'organisation ou connect.worker ; ligne invisible sinon : CONNECT_WEBHOOK_NOT_FOUND)";

-- ----------------------------------------------------------------------------
-- fn::connect_inbox_ack
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_inbox_ack($params: object) {
    LET $report = fn::validation_object_execute($params, {
        fields: {
            inbox: { pipeline: [{ rule: "record", options: { expected_table: "connect_inbox" } }], required: true },
            state: { pipeline: [{ rule: "enum", options: { allowed: ["dispatched", "failed"], case_sensitive: true } }], default: "dispatched" },
            language: { pipeline: [{ rule: "language_code", options: { allow_alpha3: false } }], default: "fr" }
        },
        unknown_keys: "reject"
    }, 10);
    IF !$report.valid { RETURN fn::connect_invalid($params, $report.by_field); };
    LET $p = $report.value;
    LET $row = (SELECT id FROM ONLY $p.inbox);
    IF $row == NONE { RETURN fn::error_result("CONNECT_WEBHOOK_NOT_FOUND", $p.language, {}); };
    LET $updated = (UPDATE ONLY $row.id SET state = $p.state, acknowledged_at = time::now() RETURN AFTER);
    IF $updated == NONE { RETURN fn::error_result("CONNECT_WRITE_FORBIDDEN", $p.language, { table: "connect_inbox" }); };
    RETURN fn::result_ok(fn::connect_inbox_view($updated, false));
} COMMENT "Note le traitement d'un message reçu par son abonné ({ inbox, state : dispatched (défaut) ou failed }). Droit connect.webhook.manage ou connect.worker";

-- ----------------------------------------------------------------------------
-- fn::connect_webhook_call_prepare
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_webhook_call_prepare($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        webhook: { checks: [|$v: any| fn::validation_record($v, "connect_webhook")], required: true },
        teardown: { checks: [|$v: any| fn::validation_boolean($v)], default: false },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::connect_invalid($params, $report.by_field); };
    LET $p = $report.value;
    IF !fn::connect_caller().system { RETURN fn::error_result("CONNECT_PERMISSION_DENIED", $p.language, {}); };
    LET $hook = (SELECT * FROM ONLY $p.webhook);
    IF $hook == NONE OR $hook.connection IS NONE { RETURN fn::error_result("CONNECT_WEBHOOK_NOT_FOUND", $p.language, {}); };
    LET $row = (SELECT * FROM ONLY $hook.connection);
    IF $row == NONE { RETURN fn::error_result("CONNECT_CONNECTION_NOT_FOUND", $p.language, {}); };
    -- Suppression d'une connexion (décision du CTO) : abonnement supprimé chez le fournisseur
    -- avant la révocation du jeton et la destruction des secrets ; la suppression a déjà été
    -- autorisée par fn::connect_connection_delete
    IF $p.teardown AND ($row.state != "deleted" OR $row.secret_destroyed_at IS NOT NONE OR $hook.secret_destroyed_at IS NOT NONE) {
        RETURN fn::error_result("CONNECT_CONNECTION_STATE_INVALID", $p.language, { state: $row.state });
    };
    IF !$p.teardown AND $row.state = "reauth_required" { RETURN fn::error_result("CONNECT_REAUTH_REQUIRED", $p.language, { connection: $row.id }); };
    IF !$p.teardown AND $row.state != "active" { RETURN fn::error_result("CONNECT_CONNECTION_STATE_INVALID", $p.language, { state: $row.state }); };
    -- Au nom de l'auteur du point d'arrivée : il doit pouvoir encore utiliser la connexion
    LET $actor = IF string::starts_with($hook.created_by, "auth_identity:") { <record> $hook.created_by } ELSE { NONE };
    IF !$p.teardown AND ($actor IS NONE OR !fn::connect_operation_rights($row, $actor, true, false)) { RETURN fn::error_result("CONNECT_CONNECTION_NOT_USABLE", $p.language, {}); };
    LET $settings = fn::connect_settings_effective({ tenant: $row.tenant });
    IF !$p.teardown AND !fn::connect_enabled($settings, $row.connector) { RETURN fn::error_result("CONNECT_DEFINITION_DISABLED", $p.language, { connector: $row.connector }); };
    LET $definition = fn::connect_definition_current($row.connector, $row.major);
    IF $definition IS NONE { RETURN fn::error_result("CONNECT_DEFINITION_NOT_FOUND", $p.language, { connector: $row.connector, major: $row.major }); };
    LET $trigger = array::find($definition.data.triggers ?? [], |$t| $t.id = $hook.trigger);
    IF $trigger IS NONE OR $trigger.subscription IS NONE { RETURN fn::error_result("CONNECT_TRIGGER_NOT_FOUND", $p.language, { trigger: $hook.trigger }); };
    LET $missing = IF $row.auth_mode IN ["oauth2_code", "oauth2_jwt_bearer"] { array::complement($trigger.scopes ?? [], $row.scopes) } ELSE { [] };
    IF array::len($missing) > 0 { RETURN fn::error_result("CONNECT_SCOPE_MISSING", $p.language, { missing: $missing }); };
    LET $destination = fn::connect_operation_destination($definition, $row, $settings);
    IF $destination.code IS NOT NONE { RETURN fn::error_result($destination.code, $p.language, { connector: $row.connector }); };
    RETURN fn::result_ok({
        call: fn::connect_call_context($row, $definition, $destination, {
            operation: "subscription." + $trigger.id,
            effect: "write",
            scopes: $trigger.scopes ?? [],
            request_function: "",
            response_function: "",
            input: {},
            idempotency_header: NONE,
            idempotency_key: NONE,
            max_pages: 1
        }),
        webhook: {
            id: $hook.id,
            state: $hook.state,
            trigger: $trigger,
            config: $hook.config ?? {},
            subscription_id: $hook.subscription_id,
            subscription_resource: $hook.subscription_resource,
            expires_at: $hook.expires_at,
            secret_path: $hook.secret_path
        }
    });
} COMMENT "Session système : contexte d'un appel du cycle de vie de l'abonnement d'un point d'arrivée chez le fournisseur ({ webhook, teardown } : création, renouvellement, suppression, faits en Rust par le schéma subscription du déclencheur), au nom de l'auteur du point d'arrivée : connexion active (CONNECT_REAUTH_REQUIRED, CONNECT_CONNECTION_STATE_INVALID), droit d'usage de l'auteur (CONNECT_CONNECTION_NOT_USABLE), connecteur permis, portées du déclencheur accordées (CONNECT_SCOPE_MISSING). teardown (suppression d'une connexion, décision du CTO) : connexion supprimée dont les secrets ne sont pas encore détruits (sinon CONNECT_CONNECTION_STATE_INVALID), sans contrôle du droit de l'auteur ni du connecteur permis (suppression déjà autorisée), pour supprimer l'abonnement chez le fournisseur avant la révocation du jeton. { call (même forme que fn::connect_operation_prepare : moyen d'authentification, chemin du secret, adresse de base et hôtes permis, débit), webhook ({ id, state, trigger, config, subscription_id, subscription_resource, expires_at, secret_path }) }";

-- ----------------------------------------------------------------------------
-- fn::connect_webhook_lifecycle
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_webhook_lifecycle($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        webhook: { checks: [|$v: any| fn::validation_record($v, "connect_webhook")], required: true },
        event: { checks: [|$v: any| fn::validation_enum($v, ["reauthorization_required", "subscription_removed"], true)], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::connect_invalid($params, $report.by_field); };
    LET $p = $report.value;
    IF !fn::connect_caller().system { RETURN fn::error_result("CONNECT_PERMISSION_DENIED", $p.language, {}); };
    LET $updated = (UPDATE ONLY $p.webhook SET renew_requested_at = time::now() WHERE state = "active" AND kind = "webhook_subscription" RETURN AFTER);
    IF $updated == NONE { RETURN fn::error_result("CONNECT_WEBHOOK_NOT_FOUND", $p.language, {}); };
    RETURN fn::result_ok(fn::connect_webhook_view($updated));
} COMMENT "Session système, à la réception d'une notification de cycle de vie vérifiée (Microsoft Graph : reauthorizationRequired, subscriptionRemoved) : demande le renouvellement de l'abonnement ({ webhook, event : reauthorization_required ou subscription_removed }) ; la tâche connect.webhook_renew le renouvelle (ou le recrée) à son prochain passage. Point retiré, expiré ou sans abonnement : CONNECT_WEBHOOK_NOT_FOUND";

-- ----------------------------------------------------------------------------
-- fn::connect_webhook_renew_due
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_webhook_renew_due($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        within: { checks: [|$v: any| fn::validation_duration($v, 1m, 30d)], default: 24h },
        limit: { checks: [|$v: any| fn::validation_integer($v, 1, 500)], default: 100 },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::connect_invalid($params, $report.by_field); };
    LET $p = $report.value;
    IF !fn::connect_can({ action: "worker" }) { RETURN fn::error_result("CONNECT_PERMISSION_DENIED", $p.language, {}); };
    LET $now = time::now();
    -- Abonnements échus : expirés (événement connect.webhook.expired)
    LET $expired = (UPDATE connect_webhook SET state = "expired" WHERE state = "active" AND kind = "webhook_subscription" AND expires_at IS NOT NONE AND expires_at <= $now RETURN id);
    -- Bascules à issue inconnue chez le fournisseur : nouveau secret à réécrire (unsettled)
    LET $rows = (SELECT id, tenant, connection, connector, major, trigger, subscription_id, subscription_resource, expires_at, renew_requested_at, rotation_unsettled_at IS NOT NONE AS unsettled FROM connect_webhook
        WHERE state = "active" AND kind = "webhook_subscription"
            AND (rotation_unsettled_at IS NOT NONE OR renew_requested_at IS NOT NONE OR (expires_at IS NOT NONE AND expires_at <= $now + $p.within))
        ORDER BY expires_at ASC, id ASC LIMIT $p.limit);
    RETURN fn::result_ok({ items: array::map($rows, |$r| object::extend($r, { webhook: $r.id })), expired: array::len($expired) });
} COMMENT "Abonnements à renouveler ({ within (24 h par défaut, de 1 min à 30 jours), limit }) : actifs, expirant dans la fenêtre, dont le fournisseur a demandé le renouvellement (renew_requested_at), ou dont la dernière bascule est à issue inconnue chez le fournisseur (unsettled : nouveau secret à réécrire, fn::connect_webhook_rotate_settled), les plus pressés d'abord ; les abonnements déjà échus passent en expired (événement connect.webhook.expired). { items ({ webhook, tenant, connection, connector, major, trigger, subscription_id, subscription_resource, expires_at, renew_requested_at, unsettled }), expired }. Session système ou connect.worker";

-- ----------------------------------------------------------------------------
-- fn::connect_webhook_renewed
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_webhook_renewed($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        webhook: { checks: [|$v: any| fn::validation_record($v, "connect_webhook")], required: true },
        expires_at: { checks: [|$v: any| fn::validation_datetime($v, time::now(), NONE)] },
        subscription_id: { checks: [|$v: any| fn::validation_optional_string($v, 1, 256)] },
        subscription_resource: { checks: [|$v: any| fn::validation_optional_string($v, 1, 256)] },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::connect_invalid($params, $report.by_field); };
    LET $p = $report.value;
    IF !fn::connect_can({ action: "worker" }) { RETURN fn::error_result("CONNECT_PERMISSION_DENIED", $p.language, {}); };
    LET $updated = (UPDATE ONLY $p.webhook SET
        expires_at = $p.expires_at ?? expires_at,
        subscription_id = $p.subscription_id ?? subscription_id,
        subscription_resource = $p.subscription_resource ?? subscription_resource,
        renewed_at = time::now(),
        renew_requested_at = NONE
        WHERE state = "active"
        RETURN AFTER);
    IF $updated == NONE { RETURN fn::error_result("CONNECT_WEBHOOK_NOT_FOUND", $p.language, {}); };
    RETURN fn::result_ok(fn::connect_webhook_view($updated));
} COMMENT "Enregistre la création ou le renouvellement d'un abonnement chez le fournisseur ({ webhook, expires_at (futur ; sans : inchangée, ex. point d'arrivée Stripe sans échéance), subscription_id, subscription_resource }) ; la demande de renouvellement du fournisseur est effacée. Point d'arrivée retiré ou expiré : CONNECT_WEBHOOK_NOT_FOUND. Session système ou connect.worker";

-- ----------------------------------------------------------------------------
-- fn::connect_webhook_secret_cleanup (interne)
-- ----------------------------------------------------------------------------
-- Session système seulement : sous un autre appelant, la fiche du secret peut être invisible et
-- passerait pour absente (destruction notée à tort).

DEFINE FUNCTION OVERWRITE fn::connect_webhook_fiche_destroy($row: object, $path: option<string>) -> option<string> {
    IF $path IS NONE { RETURN NONE; };
    -- Contrat public de lyxal_secrets : destruction immédiate par le seul consommateur (décision
    -- du CTO) ; fiche absente (jamais rangée) : rien à détruire
    LET $destroyed = fn::secrets_consumer_secret_destroy(object::extend(
        IF $row.tenant IS NONE { {} } ELSE { { tenant: <string> $row.tenant } },
        { path: $path, consumer: "lyxal_connect" }
    ));
    RETURN IF !$destroyed.ok AND $destroyed.error.code != "SECRETS_SECRET_NOT_FOUND" { $destroyed.error.code } ELSE { NONE };
} COMMENT "Interne (session système) : détruit aussitôt une fiche de secret de signature d'un point d'arrivée ($row, chemin $path ; NONE : rien) par le contrat public fn::secrets_consumer_secret_destroy ; fiche absente : rien à faire. Code du refus de lyxal_secrets, NONE sinon";

DEFINE FUNCTION OVERWRITE fn::connect_webhook_secret_cleanup($row: object) -> object {
    IF $row.secret_destroyed_at IS NOT NONE { RETURN { done: true, code: NONE, row: $row }; };
    IF $row.state NOT IN ["deleted", "expired"] { RETURN { done: false, code: "CONNECT_WEBHOOK_STATE_INVALID", row: $row }; };
    IF !fn::connect_caller().system { RETURN { done: false, code: "CONNECT_PERMISSION_DENIED", row: $row }; };
    -- Secret en service, ancien secret d'une rotation et nouveau secret d'une rotation en attente
    LET $codes = array::filter([
        fn::connect_webhook_fiche_destroy($row, $row.secret_path),
        fn::connect_webhook_fiche_destroy($row, $row.previous_secret_path),
        fn::connect_webhook_fiche_destroy($row, $row.rotation.secret_path)
    ], |$c| $c IS NOT NONE);
    IF array::len($codes) > 0 { RETURN { done: false, code: $codes[0], row: $row }; };
    LET $marked = (UPDATE ONLY $row.id SET secret_destroyed_at = time::now(), previous_secret_path = NONE, previous_valid_until = NONE, rotation = NONE RETURN AFTER);
    IF $marked == NONE { RETURN { done: false, code: "CONNECT_WRITE_FORBIDDEN", row: $row }; };
    RETURN { done: true, code: NONE, row: $marked };
} COMMENT "Interne : détruit aussitôt les secrets de signature d'un point d'arrivée retiré ou expiré ($row : secret en service, ancien secret et nouveau secret d'une rotation) par le contrat public fn::secrets_consumer_secret_destroy (fiche absente : rien à faire) puis note secret_destroyed_at ; déjà détruit : rien. Session système seulement. { done, code (refus, code de lyxal_secrets ou CONNECT_*), row }";

-- ----------------------------------------------------------------------------
-- fn::connect_webhook_secret_destroy
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_webhook_secret_destroy($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        webhook: { checks: [|$v: any| fn::validation_record($v, "connect_webhook")], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::connect_invalid($params, $report.by_field); };
    LET $p = $report.value;
    IF !fn::connect_caller().system { RETURN fn::error_result("CONNECT_PERMISSION_DENIED", $p.language, {}); };
    LET $row = (SELECT * FROM ONLY $p.webhook);
    IF $row == NONE { RETURN fn::error_result("CONNECT_WEBHOOK_NOT_FOUND", $p.language, {}); };
    LET $cleanup = fn::connect_webhook_secret_cleanup($row);
    IF $cleanup.code = "CONNECT_WEBHOOK_STATE_INVALID" { RETURN fn::error_result("CONNECT_WEBHOOK_STATE_INVALID", $p.language, { state: $row.state }); };
    IF $cleanup.code = "CONNECT_WRITE_FORBIDDEN" { RETURN fn::error_result("CONNECT_WRITE_FORBIDDEN", $p.language, { table: "connect_webhook" }); };
    IF !$cleanup.done { RETURN fn::error_result("CONNECT_SECRET_UNAVAILABLE", $p.language, { cause: $cleanup.code }); };
    RETURN fn::result_ok(fn::connect_webhook_view($cleanup.row));
} COMMENT "Session système : détruit aussitôt le secret de signature d'un point d'arrivée retiré ou expiré ({ webhook }), après la suppression au mieux de l'abonnement chez le fournisseur ; puis secret_destroyed_at noté. Rejouable (déjà détruit : point rendu tel quel). Point actif : CONNECT_WEBHOOK_STATE_INVALID ; refus du coffre-fort : CONNECT_SECRET_UNAVAILABLE (details.cause), la tâche connect.purge reprend";

-- ----------------------------------------------------------------------------
-- fn::connect_webhook_write_allowed (interne, garde de la table)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_webhook_write_allowed($old_row: option<object>, $new_row: object) -> bool {
    IF $old_row IS NONE {
        LET $connection = IF $new_row.connection IS NONE { NONE } ELSE { (SELECT tenant FROM ONLY $new_row.connection) };
        LET $app = IF $new_row.app IS NONE { NONE } ELSE { (SELECT tenant FROM ONLY $new_row.app) };
        RETURN $new_row.state = "active" AND $new_row.renewed_at IS NONE AND $new_row.renew_requested_at IS NONE
            AND $new_row.secret_destroyed_at IS NONE AND $new_row.subscription_id IS NONE
            AND $new_row.subscription_resource IS NONE AND $new_row.expires_at IS NONE
            AND $new_row.previous_secret_path IS NONE AND $new_row.previous_valid_until IS NONE AND $new_row.rotation IS NONE
            AND $new_row.rotations = 0 AND $new_row.url_reveals = 0 AND $new_row.url_revealed_at IS NONE AND $new_row.secret_learned_at IS NONE
            AND $new_row.rotation_unsettled_at IS NONE AND $new_row.rotations_unsettled = 0 AND $new_row.secret_learning IS NONE
            AND $new_row.previous_subscription IS NONE AND $new_row.previous_subscriptions_abandoned = 0
            AND $new_row.created_by = fn::connect_caller().actor
            AND $new_row.secret_path = fn::connect_webhook_secret_base($new_row.id)
            AND ($new_row.connection IS NONE OR ($connection != NONE AND $connection.tenant == $new_row.tenant))
            AND ($new_row.app IS NONE OR ($app != NONE AND $app.tenant == $new_row.tenant));
    };
    LET $changed = fn::connect_changed_fields($old_row, $new_row);
    -- Retrait
    IF $changed == ["state"] { RETURN $new_row.state = "deleted"; };
    -- Réaffichage de l'adresse (fn::connect_webhook_url_reveal) : compté et daté
    IF array::sort($changed) == ["url_revealed_at", "url_reveals"] {
        RETURN $old_row.state = "active" AND $new_row.url_reveals = $old_row.url_reveals + 1 AND $new_row.url_revealed_at IS NOT NONE;
    };
    -- Rotation demandée (fn::connect_webhook_rotate_begin) : nouveau chemin du point lui-même,
    -- au rang suivant, par l'appelant, sans chevauchement en cours
    IF array::sort($changed) == ["rotation", "rotations"] {
        RETURN $old_row.state = "active" AND $old_row.previous_secret_path IS NONE AND $old_row.previous_subscription IS NONE AND $new_row.rotation IS NOT NONE
            AND $new_row.rotations = $old_row.rotations + 1
            AND $new_row.rotation.secret_path = fn::connect_webhook_secret_base($new_row.id) + "_r" + <string> $new_row.rotations
            AND $new_row.rotation.requested_by = fn::connect_caller().actor;
    };
    RETURN false;
} COMMENT "Interne (garde de connect_webhook, hors session système et connect.worker) : vrai si l'écriture directe ($old_row NONE : création) suit les fonctions publiques : création active sans abonnement (ni ancien abonnement), échéance, rotation ni réaffichage, auteur = appelant, chemin du secret de signature du point lui-même, connexion ou application de la même portée ; ensuite, retrait (état deleted), réaffichage de l'adresse compté, ou demande de rotation (chemin suivant du point, auteur = appelant, aucun chevauchement en cours). Échéance, abonnement, ancien abonnement d'une rotation, renouvellement, bascule d'une rotation et destruction des secrets restent à la session système et au worker";

-- ----------------------------------------------------------------------------
-- fn::connect_webhook_secret_base (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_webhook_secret_base($id: record<connect_webhook>) -> string {
    RETURN "connect/webhooks/" + <string> record::id($id) + "/signing_secret";
} COMMENT "Interne : chemin du premier secret de signature d'un point d'arrivée dans lyxal_secrets ; une rotation range le suivant au même chemin suffixé de _r<rang>";

-- ----------------------------------------------------------------------------
-- fn::connect_inbox_write_allowed (interne, garde de la table)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_inbox_write_allowed($old_row: object, $new_row: object) -> bool {
    RETURN array::len(array::complement(fn::connect_changed_fields($old_row, $new_row), ["state", "acknowledged_at"])) = 0
        AND $new_row.state IN ["dispatched", "failed"] AND $new_row.acknowledged_at IS NOT NONE;
} COMMENT "Interne (garde de connect_inbox, hors session système et connect.worker) : vrai si l'écriture directe est une prise en compte (fn::connect_inbox_ack : état dispatched ou failed, horodatée)";

-- ----------------------------------------------------------------------------
-- fn::connect_webhook_teardown_list
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_webhook_teardown_list($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        connection: { checks: [|$v: any| fn::validation_record($v, "connect_connection")], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::connect_invalid($params, $report.by_field); };
    LET $p = $report.value;
    IF !fn::connect_caller().system { RETURN fn::error_result("CONNECT_PERMISSION_DENIED", $p.language, {}); };
    LET $row = (SELECT id, state, secret_destroyed_at FROM ONLY $p.connection);
    IF $row == NONE { RETURN fn::error_result("CONNECT_CONNECTION_NOT_FOUND", $p.language, {}); };
    IF $row.state != "deleted" OR $row.secret_destroyed_at IS NOT NONE { RETURN fn::error_result("CONNECT_CONNECTION_STATE_INVALID", $p.language, { state: $row.state }); };
    -- Abonnement en service, et ancien abonnement d'une rotation encore gardé (chevauchement)
    LET $hooks = (SELECT id, connector, trigger, previous_subscription, created_at FROM connect_webhook
        WHERE connection = $row.id AND (subscription_id IS NOT NONE OR previous_subscription IS NOT NONE) AND secret_destroyed_at IS NONE
        ORDER BY created_at ASC, id ASC);
    RETURN fn::result_ok({ items: array::map($hooks, |$h| {
        webhook: $h.id,
        connector: $h.connector,
        trigger: $h.trigger,
        previous_subscription_id: $h.previous_subscription.subscription_id,
        previous_subscription_resource: $h.previous_subscription.resource
    }) });
} COMMENT "Session système, à la suppression d'une connexion (décision du CTO) : points d'arrivée de la connexion supprimée ({ connection }) qui ont un abonnement chez le fournisseur (canal Google, abonnement Microsoft Graph, point d'arrivée Stripe créé par l'API) et dont le secret n'est pas encore détruit, à supprimer chez le fournisseur avant la révocation du jeton, avec l'ancien abonnement d'une rotation encore gardé pendant le chevauchement : { items ({ webhook, connector, trigger, previous_subscription_id, previous_subscription_resource }) }. Connexion non supprimée, ou secrets déjà détruits : CONNECT_CONNECTION_STATE_INVALID";

-- ----------------------------------------------------------------------------
-- fn::connect_webhook_remote_delete_record
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_webhook_remote_delete_record($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        webhook: { checks: [|$v: any| fn::validation_record($v, "connect_webhook")], required: true },
        outcome: { checks: [|$v: any| fn::validation_enum($v, ["removed", "failed"], true)], required: true },
        code: { checks: [|$v: any| fn::validation_optional_string($v, 1, 128)] },
        retry: { checks: [|$v: any| fn::validation_boolean($v)], default: false },
        subscription_id: { checks: [|$v: any| fn::validation_optional_string($v, 1, 512)] },
        subscription_resource: { checks: [|$v: any| fn::validation_optional_string($v, 1, 512)] },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::connect_invalid($params, $report.by_field); };
    LET $p = $report.value;
    -- Journal écrit par la fonction elle-même : session système seulement
    IF !fn::connect_caller().system { RETURN fn::error_result("CONNECT_PERMISSION_DENIED", $p.language, {}); };
    LET $row = (SELECT id, tenant, connection, connector, major, trigger, config, subscription_id, subscription_resource FROM ONLY $p.webhook);
    IF $row == NONE { RETURN fn::error_result("CONNECT_WEBHOOK_NOT_FOUND", $p.language, {}); };
    -- Retrait d'un point ou suppression d'une connexion (retry) : reprise ouverte avant la
    -- destruction des secrets (abonnement désigné, sinon celui noté sur le point)
    LET $subscription_id = $p.subscription_id ?? $row.subscription_id;
    LET $cleanup = IF $p.outcome = "failed" AND $p.retry AND $subscription_id IS NOT NONE {
        fn::connect_remote_cleanup_open($row, $subscription_id, IF $p.subscription_id IS NONE { $row.subscription_resource } ELSE { $p.subscription_resource }, false, $p.code)
    } ELSE { NONE };
    LET $entry = fn::connect_audit_write({
        tenant: $row.tenant,
        action: "webhook.remote_delete",
        outcome: IF $p.outcome = "failed" { "failure" } ELSE { "success" },
        target: <string> $row.id,
        details: {
            connector: $row.connector,
            trigger: $row.trigger,
            connection: IF $row.connection IS NONE { NONE } ELSE { <string> $row.connection },
            previous: false,
            outcome: $p.outcome,
            code: $p.code,
            cleanup: IF $cleanup IS NONE { NONE } ELSE { <string> $cleanup }
        }
    });
    RETURN fn::result_ok({ webhook: $row.id, seq: $entry.seq, cleanup: $cleanup });
} COMMENT "Session système : note au journal l'issue de la suppression d'un abonnement chez le fournisseur ({ webhook, outcome : removed ou failed (au mieux : un échec n'empêche ni le retrait du point d'arrivée ni la suppression de la connexion), code (code d'erreur, sans détail sensible), retry (retrait du point ou suppression de la connexion : un échec ouvre une reprise par la tâche connect.purge, connect_remote_cleanup, avant la destruction des secrets), subscription_id et subscription_resource (abonnement supprimé, s'il n'est pas celui noté sur le point) }) ; { webhook, seq, cleanup (reprise ouverte ; NONE sinon) }";
