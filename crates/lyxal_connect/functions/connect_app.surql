-- ============================================================================
-- FONCTIONS : applications OAuth
-- MODULE    : lyxal_connect
-- ============================================================================
-- Une application de l'installation (tenant NONE) sert à toutes les organisations ; une
-- organisation peut apporter la sienne, prioritaire pour ses connexions. Le secret client est
-- écrit par l'hôte dans lyxal_secrets (secret_path) ; aucune valeur ne passe ici.

-- ----------------------------------------------------------------------------
-- fn::connect_app_view (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_app_view($app: object) -> object {
    RETURN {
        id: $app.id,
        tenant: $app.tenant,
        connector: $app.connector,
        label: $app.label,
        client_id: $app.client_id,
        settings: $app.settings,
        secret_path: $app.secret_path,
        state: $app.state,
        created_at: $app.created_at,
        updated_at: $app.updated_at
    };
} COMMENT "Interne : vue publique d'une application (sans secret)";

-- ----------------------------------------------------------------------------
-- fn::connect_app_load (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_app_load($params: object) -> object {
    LET $report = fn::validation_object_execute($params, {
        fields: {
            app: { pipeline: [{ rule: "record", options: { expected_table: "connect_app" } }], required: true },
            language: { pipeline: [{ rule: "language_code", options: { allow_alpha3: false } }], default: "fr" }
        },
        unknown_keys: "reject"
    }, 10);
    IF !$report.valid { RETURN { error: fn::connect_invalid($params, $report.by_field) }; };
    LET $p = $report.value;
    LET $app = (SELECT * FROM ONLY $p.app);
    -- Ligne invisible (autre organisation) ou absente : même réponse
    IF $app == NONE { RETURN { error: fn::error_result("CONNECT_APP_NOT_FOUND", $p.language, {}) }; };
    IF !fn::connect_can({ action: "app_manage", tenant: $app.tenant }) { RETURN { error: fn::error_result("CONNECT_PERMISSION_DENIED", $p.language, {}) }; };
    RETURN { app: $app, language: $p.language };
} COMMENT "Interne : application désignée ({ app }) lue avec les droits de l'appelant : { app, language } ou { error } (CONNECT_APP_NOT_FOUND, CONNECT_PERMISSION_DENIED)";

-- ----------------------------------------------------------------------------
-- fn::connect_app_create
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_app_create($params: object) {
    LET $report = fn::validation_object_execute($params, {
        fields: {
            tenant: { pipeline: [{ rule: "record", options: { expected_table: "auth_organization" } }] },
            connector: { pipeline: [{ rule: "snake_case_name", options: { min_length: 1, max_length: 64 } }], required: true },
            label: { pipeline: [{ rule: "required_string", options: { min_length: 1, max_length: 120 } }], required: true },
            client_id: { pipeline: [{ rule: "required_string", options: { min_length: 1, max_length: 512 } }], required: true },
            settings: { pipeline: [{ rule: "is_object" }, { rule: "max_serialized_length", options: { max_length: 4096 } }], default: {} },
            language: { pipeline: [{ rule: "language_code", options: { allow_alpha3: false } }], default: "fr" }
        },
        unknown_keys: "reject"
    }, 20);
    IF !$report.valid { RETURN fn::connect_invalid($params, $report.by_field); };
    LET $p = $report.value;
    IF !fn::connect_can({ action: "app_manage", tenant: $p.tenant }) { RETURN fn::error_result("CONNECT_PERMISSION_DENIED", $p.language, {}); };
    -- Moyens d'authentification de la version en service ; sinon de l'en-tête du paquet enregistré
    -- (contrôlé par Rust), qui n'est installé qu'à la première connexion (décision L36) :
    -- l'application doit exister avant le parcours OAuth qui installe le paquet
    LET $definition = fn::connect_definition_current($p.connector, NONE);
    LET $methods = IF $definition IS NOT NONE { $definition.data.auth } ELSE {
        (SELECT VALUE header.auth FROM connect_package WHERE connector = $p.connector ORDER BY major DESC LIMIT 1)[0]
    };
    IF $methods IS NONE { RETURN fn::connect_definition_missing($p.connector, NONE, $p.language); };
    IF !array::any($methods, |$a| string::starts_with($a.kind, "oauth2_")) {
        RETURN fn::error_result("CONNECT_DEFINITION_INVALID", $p.language, { connector: $p.connector, reason: "no_oauth" });
    };
    LET $key = fn::connect_new_key();
    LET $app = (CREATE ONLY type::record("connect_app", $key) CONTENT {
        tenant: $p.tenant,
        connector: $p.connector,
        label: $p.label,
        client_id: $p.client_id,
        settings: $p.settings,
        secret_path: "connect/apps/" + $key + "/client_secret",
        state: "active",
        created_by: fn::connect_caller().actor
    });
    IF $app == NONE { RETURN fn::error_result("CONNECT_WRITE_FORBIDDEN", $p.language, { table: "connect_app" }); };
    RETURN fn::result_ok(fn::connect_app_view($app));
} COMMENT "Crée une application OAuth ({ tenant (NONE : installation), connector (connecteur à moyen OAuth), label, client_id, settings (non secrets) }) ; rend l'application et le chemin de son secret client dans lyxal_secrets (écrit par l'hôte). Droit connect.app.manage ; installation : connect.installation.manage";

-- ----------------------------------------------------------------------------
-- fn::connect_app_update
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_app_update($params: object) {
    LET $report = fn::validation_object_execute($params, {
        fields: {
            app: { pipeline: [{ rule: "record", options: { expected_table: "connect_app" } }], required: true },
            label: { pipeline: [{ rule: "required_string", options: { min_length: 1, max_length: 120 } }] },
            client_id: { pipeline: [{ rule: "required_string", options: { min_length: 1, max_length: 512 } }] },
            settings: { pipeline: [{ rule: "is_object" }, { rule: "max_serialized_length", options: { max_length: 4096 } }] },
            state: { pipeline: [{ rule: "enum", options: { allowed: ["active"], case_sensitive: true } }] },
            language: { pipeline: [{ rule: "language_code", options: { allow_alpha3: false } }], default: "fr" }
        },
        unknown_keys: "reject"
    }, 20);
    IF !$report.valid { RETURN fn::connect_invalid($params, $report.by_field); };
    LET $p = $report.value;
    LET $loaded = fn::connect_app_load({ app: <string> $p.app, language: $p.language });
    IF $loaded.error IS NOT NONE { RETURN $loaded.error; };
    LET $updated = (UPDATE ONLY $p.app SET
        label = $p.label ?? label,
        client_id = $p.client_id ?? client_id,
        settings = $p.settings ?? settings,
        state = $p.state ?? state
        RETURN AFTER);
    IF $updated == NONE { RETURN fn::error_result("CONNECT_WRITE_FORBIDDEN", $p.language, { table: "connect_app" }); };
    RETURN fn::result_ok(fn::connect_app_view($updated));
} COMMENT "Modifie une application ({ app, label, client_id, settings, state : active pour la réactiver }) ; un champ absent est conservé. Droit connect.app.manage ; installation : connect.installation.manage";

-- ----------------------------------------------------------------------------
-- fn::connect_app_get
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_app_get($params: object) {
    LET $loaded = fn::connect_app_load($params);
    IF $loaded.error IS NOT NONE { RETURN $loaded.error; };
    RETURN fn::result_ok(fn::connect_app_view($loaded.app));
} COMMENT "Application ({ app }), sans secret. Droit connect.app.manage ; installation : connect.installation.manage";

-- ----------------------------------------------------------------------------
-- fn::connect_app_list
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_app_list($params: object) {
    LET $report = fn::validation_object_execute($params, {
        fields: {
            tenant: { pipeline: [{ rule: "record", options: { expected_table: "auth_organization" } }] },
            connector: { pipeline: [{ rule: "snake_case_name", options: { min_length: 1, max_length: 64 } }] },
            limit: { pipeline: [{ rule: "integer", options: { min_value: 1, max_value: 500 } }], default: 100 },
            start: { pipeline: [{ rule: "integer", options: { min_value: 0 } }], default: 0 },
            language: { pipeline: [{ rule: "language_code", options: { allow_alpha3: false } }], default: "fr" }
        },
        unknown_keys: "reject"
    }, 20);
    IF !$report.valid { RETURN fn::connect_invalid($params, $report.by_field); };
    LET $p = $report.value;
    IF !fn::connect_can({ action: "app_manage", tenant: $p.tenant }) { RETURN fn::error_result("CONNECT_PERMISSION_DENIED", $p.language, {}); };
    LET $rows = (SELECT * FROM connect_app WHERE tenant = $p.tenant AND ($p.connector IS NONE OR connector = $p.connector) ORDER BY connector ASC, created_at ASC, id ASC);
    RETURN fn::result_ok({ items: array::map(array::slice($rows, $p.start, $p.start + $p.limit), |$a| fn::connect_app_view($a)), total: array::len($rows) });
} COMMENT "Applications d'une portée ({ tenant (NONE : installation), connector, limit, start }), par connecteur puis création : { items, total }. Droit connect.app.manage ; installation : connect.installation.manage";

-- ----------------------------------------------------------------------------
-- fn::connect_app_disable
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_app_disable($params: object) {
    LET $loaded = fn::connect_app_load($params);
    IF $loaded.error IS NOT NONE { RETURN $loaded.error; };
    LET $updated = (UPDATE ONLY $loaded.app.id SET state = "disabled" RETURN AFTER);
    IF $updated == NONE { RETURN fn::error_result("CONNECT_WRITE_FORBIDDEN", $loaded.language, { table: "connect_app" }); };
    RETURN fn::result_ok(fn::connect_app_view($updated));
} COMMENT "Désactive une application ({ app }) : plus aucune autorisation ni renouvellement ne passe par elle. Droit connect.app.manage ; installation : connect.installation.manage";

-- ----------------------------------------------------------------------------
-- fn::connect_app_delete
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_app_delete($params: object) {
    LET $loaded = fn::connect_app_load($params);
    IF $loaded.error IS NOT NONE { RETURN $loaded.error; };
    -- Une application qui sert encore une connexion non supprimée reste en place : connexions
    -- visibles ici ; connexions invisibles de l'appelant refusées par la référence (connect_connection.app)
    IF array::len(SELECT VALUE id FROM connect_connection WHERE app = $loaded.app.id AND state != "deleted" LIMIT 1) > 0 {
        RETURN fn::error_result("CONNECT_APP_IN_USE", $loaded.language, {});
    };
    LET $deleted = (DELETE ONLY $loaded.app.id RETURN BEFORE);
    IF $deleted == NONE { RETURN fn::error_result("CONNECT_WRITE_FORBIDDEN", $loaded.language, { table: "connect_app" }); };
    RETURN fn::result_ok({ app: $deleted.id, secret_path: $deleted.secret_path });
} COMMENT "Supprime une application ({ app }) qui ne sert plus aucune connexion non supprimée (CONNECT_APP_IN_USE sinon, rendu, ou levé par la référence de connect_connection.app pour une connexion que l'appelant ne voit pas) ; rend le chemin de son secret client, que l'hôte détruit. Droit connect.app.manage ; installation : connect.installation.manage";

-- ----------------------------------------------------------------------------
-- fn::connect_app_choose (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_app_choose($tenant: record<auth_organization>, $connector: string) -> object {
    LET $own = (SELECT * FROM connect_app WHERE tenant = $tenant AND connector = $connector ORDER BY created_at ASC, id ASC);
    LET $installation = (SELECT * FROM connect_app WHERE tenant IS NONE AND connector = $connector ORDER BY created_at ASC, id ASC);
    LET $chosen = array::find($own, |$a| $a.state = "active") ?? array::find($installation, |$a| $a.state = "active");
    IF $chosen IS NONE {
        RETURN { code: IF array::len($own) + array::len($installation) > 0 { "CONNECT_APP_DISABLED" } ELSE { "CONNECT_APP_NOT_CONFIGURED" }, app: NONE };
    };
    RETURN { code: NONE, app: $chosen };
} COMMENT "Interne : application d'une organisation et d'un connecteur, lue avec les droits de l'appelant : la première active de l'organisation, sinon de l'installation ; { code (CONNECT_APP_NOT_CONFIGURED, CONNECT_APP_DISABLED), app }";

-- ----------------------------------------------------------------------------
-- fn::connect_app_resolve
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_app_resolve($params: object) {
    LET $report = fn::validation_object_execute($params, {
        fields: {
            tenant: { pipeline: [{ rule: "record", options: { expected_table: "auth_organization" } }], required: true },
            connector: { pipeline: [{ rule: "snake_case_name", options: { min_length: 1, max_length: 64 } }], required: true },
            language: { pipeline: [{ rule: "language_code", options: { allow_alpha3: false } }], default: "fr" }
        },
        unknown_keys: "reject"
    }, 10);
    IF !$report.valid { RETURN fn::connect_invalid($params, $report.by_field); };
    LET $p = $report.value;
    IF !fn::connect_caller().system { RETURN fn::error_result("CONNECT_PERMISSION_DENIED", $p.language, {}); };
    LET $chosen = fn::connect_app_choose($p.tenant, $p.connector);
    IF $chosen.code IS NOT NONE { RETURN fn::error_result($chosen.code, $p.language, { connector: $p.connector }); };
    RETURN fn::result_ok({ app: fn::connect_app_view($chosen.app), scope: IF $chosen.app.tenant IS NONE { "installation" } ELSE { "organization" } });
} COMMENT "Session système : application à utiliser pour une organisation et un connecteur ({ tenant, connector }) : la première active de l'organisation, sinon de l'installation ; { app, scope (installation, organization) }. CONNECT_APP_NOT_CONFIGURED (aucune), CONNECT_APP_DISABLED (toutes désactivées)";

-- ----------------------------------------------------------------------------
-- fn::connect_app_write_allowed (interne, garde de la table)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_app_write_allowed($new_row: object) -> bool {
    RETURN $new_row.created_by = fn::connect_caller().actor
        AND $new_row.secret_path = "connect/apps/" + <string> record::id($new_row.id) + "/client_secret";
} COMMENT "Interne (garde de connect_app, création hors session système) : vrai si l'auteur est l'appelant et si le chemin du secret client est celui de l'application elle-même (jamais celui d'une autre, que l'hôte écraserait)";
