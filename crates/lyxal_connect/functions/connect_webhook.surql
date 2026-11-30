-- ============================================================================
-- FONCTIONS : points d'arrivée des webhooks et boîte d'arrivée
-- MODULE    : lyxal_connect
-- ============================================================================
-- L'hôte tire la clé de l'adresse (OsRng) et ne remet ici que son empreinte SHA-256 ; il range
-- le secret de signature dans lyxal_secrets (secret_path). Réception (route de l'hôte) :
-- fn::connect_webhook_resolve → poignée de main et vérification de la signature en Rust →
-- fn::connect_inbox_record (déduplication, événement connect.webhook.received).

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
        subscription_id: $row.subscription_id,
        expires_at: $row.expires_at,
        renewed_at: $row.renewed_at,
        subscriber: $row.subscriber,
        state: $row.state,
        created_at: $row.created_at,
        updated_at: $row.updated_at
    };
} COMMENT "Interne : vue d'un point d'arrivée (sans la clé de l'adresse ni secret)";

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
            trigger: { pipeline: [{ rule: "snake_case_name", options: { min_length: 1, max_length: 64 } }], required: true },
            key_hash: { pipeline: [{ rule: "hexadecimal", options: { min_length: 64, max_length: 64, allow_prefix: false } }], required: true },
            subscriber: { pipeline: [{ rule: "is_object" }, { rule: "object", options: { schema: { fields: {
                module: { pipeline: [{ rule: "snake_case_name", options: { min_length: 1, max_length: 64 } }], required: true },
                ref: { pipeline: [{ rule: "optional_string", options: { min_length: 1, max_length: 256 } }] }
            }, unknown_keys: "reject" } } }] },
            subscription_id: { pipeline: [{ rule: "optional_string", options: { min_length: 1, max_length: 256 } }] },
            expires_at: { pipeline: [{ rule: "future_datetime", options: { allow_equal: false } }] },
            language: { pipeline: [{ rule: "language_code", options: { allow_alpha3: false } }], default: "fr" }
        },
        unknown_keys: "reject"
    }, 30);
    IF !$report.valid { RETURN fn::connect_invalid($params, $report.by_field); };
    LET $p = $report.value;
    IF ($p.connection IS NONE) = ($p.app IS NONE) { RETURN fn::connect_invalid($params, { connection: ["CONNECT_CONNECTION_OR_APP"] }); };
    IF !fn::connect_can({ action: "webhook_manage", tenant: $p.tenant }) { RETURN fn::error_result("CONNECT_PERMISSION_DENIED", $p.language, {}); };
    LET $connection = IF $p.connection IS NONE { NONE } ELSE { (SELECT * FROM ONLY $p.connection) };
    IF $p.connection IS NOT NONE AND ($connection == NONE OR $connection.tenant != $p.tenant OR $connection.state IN ["revoked", "deleted"]) {
        RETURN fn::error_result("CONNECT_CONNECTION_NOT_FOUND", $p.language, {});
    };
    LET $app = IF $p.app IS NONE { NONE } ELSE { (SELECT * FROM ONLY $p.app) };
    IF $p.app IS NOT NONE AND ($app == NONE OR $app.tenant != $p.tenant) { RETURN fn::error_result("CONNECT_APP_NOT_FOUND", $p.language, {}); };
    LET $connector = $connection.connector ?? $app.connector;
    LET $definition = fn::connect_definition_current($connector, $connection.major);
    IF $definition IS NONE { RETURN fn::error_result("CONNECT_DEFINITION_NOT_FOUND", $p.language, { connector: $connector }); };
    LET $trigger = array::find($definition.data.triggers, |$t| $t.id = $p.trigger AND $t.kind != "polling");
    -- Webhook d'application : rattaché à l'application ; abonnement et manuel : à une connexion
    IF $trigger IS NONE OR ($trigger.kind = "webhook_app") != ($p.app IS NOT NONE) {
        RETURN fn::error_result("CONNECT_TRIGGER_NOT_FOUND", $p.language, { trigger: $p.trigger });
    };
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
        subscription_id: $p.subscription_id,
        expires_at: $p.expires_at,
        subscriber: $p.subscriber,
        state: "active",
        created_by: fn::connect_caller().actor
    });
    IF $row == NONE { RETURN fn::error_result("CONNECT_WRITE_FORBIDDEN", $p.language, { table: "connect_webhook" }); };
    RETURN fn::result_ok(fn::connect_webhook_view($row));
} COMMENT "Crée un point d'arrivée ({ tenant (NONE : application de l'installation), connection (abonnement, manuel) ou app (webhook d'application), trigger (déclencheur webhook des données du connecteur), key_hash (SHA-256 hexadécimal de la clé de l'adresse, tirée par l'hôte), subscriber ({ module, ref }), subscription_id, expires_at }) ; rend le point d'arrivée et le chemin du secret de signature (rangé par l'hôte). Droit connect.webhook.manage ; installation : connect.installation.manage";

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
} COMMENT "Retire un point d'arrivée ({ webhook }) : l'adresse répond 404 ; l'hôte supprime l'abonnement chez le fournisseur et détruit le secret de signature (secret_path). Droit connect.webhook.manage";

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
        max_bytes: fn::connect_settings_effective({ tenant: $row.tenant }).webhook_max_bytes
    });
} COMMENT "Session système, à la réception : point d'arrivée actif désigné par l'empreinte de la clé de l'adresse ({ key_hash }) : { webhook, tenant, connection, app, connector, major, kind, trigger (données : poignée de main, pointeurs de l'identifiant et du type d'événement, routage), verification, secret_path, max_bytes }. Inconnu, retiré, expiré (état expired, ou échéance expires_at passée, quelle que soit la sorte du point), ou connexion révoquée : CONNECT_WEBHOOK_NOT_FOUND (même réponse)";

-- ----------------------------------------------------------------------------
-- fn::connect_inbox_record
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_inbox_record($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        webhook: { checks: [|$v: any| fn::validation_record($v, "connect_webhook")], required: true },
        connection: { checks: [|$v: any| fn::validation_record($v, "connect_connection")] },
        provider_event_id: { checks: [|$v: any| fn::validation_required_string($v, 1, 256)], required: true },
        event_type: { checks: [|$v: any| fn::validation_optional_string($v, 1, 128)] },
        body_hash: { checks: [|$v: any| fn::validation_hexadecimal($v, 64, 64, false)], required: true },
        body: { checks: [|$v: any| fn::validation_object($v), |$v: any| fn::validation_max_serialized_length($v, 1048576)], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::connect_invalid($params, $report.by_field); };
    LET $p = $report.value;
    IF !fn::connect_caller().system { RETURN fn::error_result("CONNECT_PERMISSION_DENIED", $p.language, {}); };
    LET $webhook = (SELECT id, tenant, connection, app, state, expires_at FROM ONLY $p.webhook);
    IF $webhook == NONE OR $webhook.state != "active" OR ($webhook.expires_at IS NOT NONE AND $webhook.expires_at <= time::now()) { RETURN fn::error_result("CONNECT_WEBHOOK_NOT_FOUND", $p.language, {}); };
    -- Webhook d'application : connexion trouvée par le champ de routage (hôte), de la même application
    LET $routed = IF $p.connection IS NONE { NONE } ELSE { (SELECT id, tenant, app FROM ONLY $p.connection) };
    IF $p.connection IS NOT NONE AND ($routed == NONE OR $webhook.app IS NONE OR $routed.app != $webhook.app) { RETURN fn::error_result("CONNECT_CONNECTION_NOT_FOUND", $p.language, {}); };
    LET $existing = (SELECT VALUE id FROM connect_inbox WHERE webhook = $webhook.id AND provider_event_id = $p.provider_event_id LIMIT 1)[0];
    IF $existing IS NOT NONE { RETURN fn::result_ok({ inbox: $existing, duplicate: true }); };
    LET $row = (CREATE ONLY connect_inbox CONTENT {
        tenant: $routed.tenant ?? $webhook.tenant,
        webhook: $webhook.id,
        connection: $routed.id ?? $webhook.connection,
        provider_event_id: $p.provider_event_id,
        event_type: $p.event_type,
        body_hash: string::lowercase($p.body_hash),
        body: $p.body,
        state: "received"
    });
    IF $row == NONE { RETURN fn::error_result("CONNECT_WRITE_FORBIDDEN", $p.language, { table: "connect_inbox" }); };
    RETURN fn::result_ok({ inbox: $row.id, duplicate: false });
} COMMENT "Session système, après vérification de la signature : range un message reçu une seule fois ({ webhook, connection (routage d'un webhook d'application), provider_event_id, event_type, body_hash, body (objet JSON, 1 Mio au plus) }) ; doublon [point d'arrivée, identifiant] : { inbox, duplicate: true } sans nouvel événement ; sinon événement connect.webhook.received (sans corps). Point retiré, expiré ou échu : CONNECT_WEBHOOK_NOT_FOUND. { inbox, duplicate }";

-- ----------------------------------------------------------------------------
-- fn::connect_inbox_view (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_inbox_view($row: object, $with_body: bool) -> object {
    RETURN object::extend({
        id: $row.id,
        tenant: $row.tenant,
        webhook: $row.webhook,
        connection: $row.connection,
        provider_event_id: $row.provider_event_id,
        event_type: $row.event_type,
        body_hash: $row.body_hash,
        state: $row.state,
        received_at: $row.received_at,
        acknowledged_at: $row.acknowledged_at
    }, IF $with_body { { body: $row.body } } ELSE { {} });
} COMMENT "Interne : vue d'un message de la boîte d'arrivée (corps sur demande)";

-- ----------------------------------------------------------------------------
-- fn::connect_inbox_list
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_inbox_list($params: object) {
    LET $report = fn::validation_object_execute($params, {
        fields: {
            tenant: { pipeline: [{ rule: "record", options: { expected_table: "auth_organization" } }] },
            webhook: { pipeline: [{ rule: "record", options: { expected_table: "connect_webhook" } }] },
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
            AND ($p.state IS NONE OR state = $p.state)
        ORDER BY received_at DESC, id DESC);
    RETURN fn::result_ok({ items: array::map(array::slice($rows, $p.start, $p.start + $p.limit), |$r| fn::connect_inbox_view($r, false)), total: array::len($rows) });
} COMMENT "Messages reçus d'une portée ({ tenant, webhook, state, limit, start }), les plus récents d'abord, sans corps : { items, total }. Droit connect.webhook.manage ou connect.worker";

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
} COMMENT "Message reçu avec son corps ({ inbox }) : lecture du consommateur d'un événement connect.webhook.received, avec ses droits (connect.webhook.manage de l'organisation ou connect.worker ; ligne invisible sinon : CONNECT_WEBHOOK_NOT_FOUND)";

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
    LET $rows = (SELECT id, tenant, connection, connector, major, trigger, subscription_id, expires_at FROM connect_webhook
        WHERE state = "active" AND kind = "webhook_subscription" AND expires_at IS NOT NONE AND expires_at <= $now + $p.within
        ORDER BY expires_at ASC, id ASC LIMIT $p.limit);
    RETURN fn::result_ok({ items: array::map($rows, |$r| object::extend($r, { webhook: $r.id })), expired: array::len($expired) });
} COMMENT "Abonnements à renouveler ({ within (24 h par défaut, de 1 min à 30 jours), limit }) : actifs, expirant dans la fenêtre, les plus pressés d'abord ; les abonnements déjà échus passent en expired (événement connect.webhook.expired). { items ({ webhook, tenant, connection, connector, major, trigger, subscription_id, expires_at }), expired }. Session système ou connect.worker";

-- ----------------------------------------------------------------------------
-- fn::connect_webhook_renewed
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_webhook_renewed($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        webhook: { checks: [|$v: any| fn::validation_record($v, "connect_webhook")], required: true },
        expires_at: { checks: [|$v: any| fn::validation_datetime($v, time::now(), NONE)], required: true },
        subscription_id: { checks: [|$v: any| fn::validation_optional_string($v, 1, 256)] },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::connect_invalid($params, $report.by_field); };
    LET $p = $report.value;
    IF !fn::connect_can({ action: "worker" }) { RETURN fn::error_result("CONNECT_PERMISSION_DENIED", $p.language, {}); };
    LET $updated = (UPDATE ONLY $p.webhook SET
        expires_at = $p.expires_at,
        subscription_id = $p.subscription_id ?? subscription_id,
        renewed_at = time::now()
        WHERE state = "active"
        RETURN AFTER);
    IF $updated == NONE { RETURN fn::error_result("CONNECT_WEBHOOK_NOT_FOUND", $p.language, {}); };
    RETURN fn::result_ok(fn::connect_webhook_view($updated));
} COMMENT "Enregistre le renouvellement d'un abonnement chez le fournisseur ({ webhook, expires_at (futur), subscription_id }). Point d'arrivée retiré ou expiré : CONNECT_WEBHOOK_NOT_FOUND. Session système ou connect.worker";

-- ----------------------------------------------------------------------------
-- fn::connect_webhook_write_allowed (interne, garde de la table)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_webhook_write_allowed($old_row: option<object>, $new_row: object) -> bool {
    IF $old_row IS NONE {
        LET $connection = IF $new_row.connection IS NONE { NONE } ELSE { (SELECT tenant FROM ONLY $new_row.connection) };
        LET $app = IF $new_row.app IS NONE { NONE } ELSE { (SELECT tenant FROM ONLY $new_row.app) };
        RETURN $new_row.state = "active" AND $new_row.renewed_at IS NONE
            AND $new_row.created_by = fn::connect_caller().actor
            AND $new_row.secret_path = "connect/webhooks/" + <string> record::id($new_row.id) + "/signing_secret"
            AND ($new_row.connection IS NONE OR ($connection != NONE AND $connection.tenant == $new_row.tenant))
            AND ($new_row.app IS NONE OR ($app != NONE AND $app.tenant == $new_row.tenant));
    };
    RETURN fn::connect_changed_fields($old_row, $new_row) == ["state"] AND $new_row.state = "deleted";
} COMMENT "Interne (garde de connect_webhook, hors session système et connect.worker) : vrai si l'écriture directe ($old_row NONE : création) suit les fonctions publiques : création active, auteur = appelant, chemin du secret de signature du point lui-même, connexion ou application de la même portée ; ensuite, retrait seulement (état deleted). Échéance, abonnement et renouvellement restent au worker";

-- ----------------------------------------------------------------------------
-- fn::connect_inbox_write_allowed (interne, garde de la table)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_inbox_write_allowed($old_row: object, $new_row: object) -> bool {
    RETURN array::len(array::complement(fn::connect_changed_fields($old_row, $new_row), ["state", "acknowledged_at"])) = 0
        AND $new_row.state IN ["dispatched", "failed"] AND $new_row.acknowledged_at IS NOT NONE;
} COMMENT "Interne (garde de connect_inbox, hors session système et connect.worker) : vrai si l'écriture directe est une prise en compte (fn::connect_inbox_ack : état dispatched ou failed, horodatée)";
