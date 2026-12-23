-- ============================================================================
-- FONCTIONS : applications OAuth
-- MODULE    : lyxal_connect
-- ============================================================================
-- Une application de l'installation (tenant NONE) sert à toutes les organisations ; une
-- organisation peut apporter la sienne, prioritaire pour ses connexions. Le secret client est
-- écrit par l'hôte dans lyxal_secrets (secret_path) ; aucune valeur ne passe ici.
-- Connecteur à adresse choisie (HTTP générique, plan §5.2) : application propre à une connexion
-- (dedicated), d'une organisation, créée avec elle par l'hôte ; ses réglages portent les adresses
-- saisies (autorisation, jeton, révocation : HTTPS, hôtes permis par http_allowed_hosts et non
-- refusés par http_denied_hosts), les portées et l'authentification du client ; ils sont fixés à
-- la création ; l'application est supprimée avec la connexion (fn::connect_app_cleanup).
-- Signature des requêtes (lot M3, décision L50) : quand un moyen du connecteur déclare
-- request_signature, l'application porte le chemin de sa clé de signature (signing_key_path).
-- La clé est lue, importée et rangée par Rust (Connections::store_app_signing_key), qui note
-- ensuite qu'elle est rangée (fn::connect_app_signing_key_stored) ; elle est détruite avant la
-- suppression de l'application (fn::connect_app_signing_key_destroy). Aucune valeur ne passe ici.
-- Suppression d'une application partagée : l'hôte (Connections::delete_app) détruit d'abord, en
-- session système, sa clé de signature puis son secret client (fn::connect_app_secret_destroy),
-- et supprime ensuite la ligne au nom de l'appelant (fn::connect_app_delete).
-- Fermeture avant destruction : chacune de ces deux destructions ferme d'abord l'application
-- (fn::connect_app_close : disabled) dans la transaction où elle contrôle qu'aucune connexion non
-- supprimée ne s'en sert ; une connexion ne se rattache qu'à une application active et écrit sa
-- ligne (garde connect_connection_app_guard) : la création simultanée d'une connexion et la
-- fermeture entrent en conflit, une seule est validée. Une destruction en échec laisse
-- l'application désactivée ; fn::connect_app_update (state : active) la rouvre.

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
        dedicated: $app.dedicated,
        secret_path: $app.secret_path,
        signing_key_path: $app.signing_key_path,
        signing_key_configured: $app.signing_key_configured,
        state: $app.state,
        created_at: $app.created_at,
        updated_at: $app.updated_at
    };
} COMMENT "Interne : vue publique d'une application (sans secret) ; signing_key_path : chemin de sa clé de signature des requêtes dans lyxal_secrets (NONE : le connecteur ne signe pas), signing_key_configured : la clé y est rangée";

-- ----------------------------------------------------------------------------
-- fn::connect_app_methods (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_app_methods($connector: any) -> any {
    IF !type::is_string($connector) { RETURN NONE; };
    LET $definition = fn::connect_definition_current($connector, NONE);
    RETURN IF $definition IS NOT NONE { $definition.data.auth } ELSE {
        (SELECT VALUE header.auth FROM connect_package WHERE connector = $connector ORDER BY major DESC LIMIT 1)[0]
    };
} COMMENT "Interne : moyens d'authentification d'un connecteur : ceux de la version en service, sinon de l'en-tête du paquet enregistré (contrôlé par Rust), qui n'est installé qu'à la première connexion (décision L36) ; NONE : connecteur inconnu";

-- ----------------------------------------------------------------------------
-- fn::connect_app_signing_path (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_app_signing_path($connector: any, $key: string) -> option<string> {
    LET $methods = fn::connect_app_methods($connector) ?? [];
    RETURN IF array::any($methods, |$a| $a.request_signature IS NOT NONE) { "connect/apps/" + $key + "/signing_key" } ELSE { NONE };
} COMMENT "Interne : chemin de la clé de signature des requêtes de l'application de clé $key (connect/apps/<clé>/signing_key) quand un moyen du connecteur déclare request_signature ; NONE sinon";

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
    -- Connecteur à adresse choisie : application propre à une connexion d'une organisation
    LET $dedicated = fn::connect_user_chosen($p.connector);
    IF $dedicated AND $p.tenant IS NONE { RETURN fn::connect_invalid($params, { tenant: ["CORE_VALIDATION_REQUIRED"] }); };
    IF !fn::connect_can({ action: "app_manage", tenant: $p.tenant }) { RETURN fn::error_result("CONNECT_PERMISSION_DENIED", $p.language, {}); };
    -- Moyens de la version en service, sinon de l'en-tête du paquet enregistré : l'application
    -- doit exister avant le parcours OAuth qui installe le paquet
    LET $methods = fn::connect_app_methods($p.connector);
    IF $methods IS NONE { RETURN fn::connect_definition_missing($p.connector, NONE, $p.language); };
    IF !array::any($methods, |$a| string::starts_with($a.kind, "oauth2_")) {
        RETURN fn::error_result("CONNECT_DEFINITION_INVALID", $p.language, { connector: $p.connector, reason: "no_oauth" });
    };
    -- Application propre : adresses saisies vérifiées par le Core puis par les hôtes permis
    LET $checked = IF $dedicated { fn::connect_app_chosen_check($p.settings) } ELSE { { valid: true, value: $p.settings, by_field: {} } };
    IF !$checked.valid {
        RETURN fn::connect_invalid($params, object::from_entries(array::map(object::entries($checked.by_field), |$e| ["settings." + $e[0], $e[1]])));
    };
    IF $dedicated AND !fn::connect_app_chosen_allowed($checked.value, $p.tenant) {
        RETURN fn::error_result("CONNECT_DESTINATION_FORBIDDEN", $p.language, { connector: $p.connector });
    };
    LET $key = fn::connect_new_key();
    LET $app = (CREATE ONLY type::record("connect_app", $key) CONTENT {
        tenant: $p.tenant,
        connector: $p.connector,
        label: $p.label,
        client_id: $p.client_id,
        settings: $checked.value,
        dedicated: $dedicated,
        secret_path: "connect/apps/" + $key + "/client_secret",
        signing_key_path: fn::connect_app_signing_path($p.connector, $key),
        signing_key_configured: false,
        state: "active",
        created_by: fn::connect_caller().actor
    });
    IF $app == NONE { RETURN fn::error_result("CONNECT_WRITE_FORBIDDEN", $p.language, { table: "connect_app" }); };
    RETURN fn::result_ok(fn::connect_app_view($app));
} COMMENT "Crée une application OAuth ({ tenant (NONE : installation), connector (connecteur à moyen OAuth), label, client_id, settings (non secrets) }) ; rend l'application et le chemin de son secret client dans lyxal_secrets (écrit par l'hôte). Connecteur dont un moyen déclare request_signature (signature des requêtes) : l'application rend aussi le chemin de sa clé de signature (signing_key_path), que l'hôte importe et range (signing_key_configured faux jusque-là : appels refusés en CONNECT_SIGNING_KEY_INVALID). Connecteur à adresse choisie (HTTP générique) : application propre à une connexion (dedicated), d'une organisation (tenant exigé), réglages { authorize_url, token_url (exigée), revoke_url (HTTPS, hôtes permis par http_allowed_hosts et non refusés : CONNECT_DESTINATION_FORBIDDEN), scopes, scope_separator (space, comma), client_auth (client_secret_basic, client_secret_post), pkce (S256, none), account_id_pointer, account_label_pointer (compte extérieur dans la réponse du point de jeton) } vérifiés par le Core (CONNECT_INVALID_PARAMETERS, champs settings.*) et fixés à la création. Droit connect.app.manage ; installation : connect.installation.manage";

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
    -- Application propre à une connexion : adresses saisies fixées à la création
    IF $loaded.app.dedicated AND $p.settings IS NOT NONE { RETURN fn::connect_invalid($params, { settings: ["CORE_VALIDATION_NOT_ALLOWED"] }); };
    LET $updated = (UPDATE ONLY $p.app SET
        label = $p.label ?? label,
        client_id = $p.client_id ?? client_id,
        settings = $p.settings ?? settings,
        state = $p.state ?? state
        RETURN AFTER);
    IF $updated == NONE { RETURN fn::error_result("CONNECT_WRITE_FORBIDDEN", $p.language, { table: "connect_app" }); };
    RETURN fn::result_ok(fn::connect_app_view($updated));
} COMMENT "Modifie une application ({ app, label, client_id, settings, state : active pour la réactiver }) ; un champ absent est conservé ; les réglages d'une application propre à une connexion sont fixés à la création (CONNECT_INVALID_PARAMETERS). Droit connect.app.manage ; installation : connect.installation.manage";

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
    -- Application propre à une connexion : supprimée avec elle, secret client compris
    -- (fn::connect_app_cleanup ; jamais servie : fn::connect_app_discard ou la purge)
    IF $loaded.app.dedicated { RETURN fn::connect_invalid($params, { app: ["CORE_VALIDATION_NOT_ALLOWED"] }); };
    -- Clé de signature encore rangée : l'hôte la détruit d'abord (fn::connect_app_signing_key_destroy,
    -- session système) ; supprimer la ligne ici la laisserait dans le coffre-fort
    IF $loaded.app.signing_key_configured { RETURN fn::connect_invalid($params, { app: ["CORE_VALIDATION_NOT_ALLOWED"] }); };
    -- Une application qui sert encore une connexion non supprimée reste en place : connexions
    -- visibles ici ; connexions invisibles de l'appelant refusées par la référence (connect_connection.app)
    IF array::len(SELECT VALUE id FROM connect_connection WHERE app = $loaded.app.id AND state != "deleted" LIMIT 1) > 0 {
        RETURN fn::error_result("CONNECT_APP_IN_USE", $loaded.language, {});
    };
    LET $deleted = (DELETE ONLY $loaded.app.id RETURN BEFORE);
    IF $deleted == NONE { RETURN fn::error_result("CONNECT_WRITE_FORBIDDEN", $loaded.language, { table: "connect_app" }); };
    RETURN fn::result_ok({ app: $deleted.id });
} COMMENT "Supprime une application ({ app }) qui ne sert plus aucune connexion non supprimée (CONNECT_APP_IN_USE sinon, rendu, ou levé par la référence de connect_connection.app pour une connexion que l'appelant ne voit pas) ; rend { app }. Son secret client est détruit avant, par l'hôte en session système (Connections::delete_app, fn::connect_app_secret_destroy) : cette fonction ne lit pas le coffre-fort. Application propre à une connexion refusée (CONNECT_INVALID_PARAMETERS) : supprimée avec sa connexion. Application dont la clé de signature est encore rangée refusée (CONNECT_INVALID_PARAMETERS) : l'hôte détruit d'abord la clé (Connections::delete_app, fn::connect_app_signing_key_destroy). Droit connect.app.manage ; installation : connect.installation.manage";

-- ----------------------------------------------------------------------------
-- fn::connect_app_choose (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_app_choose($tenant: record<auth_organization>, $connector: string) -> object {
    LET $own = (SELECT * FROM connect_app WHERE tenant = $tenant AND connector = $connector AND !dedicated ORDER BY created_at ASC, id ASC);
    LET $installation = (SELECT * FROM connect_app WHERE tenant IS NONE AND connector = $connector AND !dedicated ORDER BY created_at ASC, id ASC);
    LET $chosen = array::find($own, |$a| $a.state = "active") ?? array::find($installation, |$a| $a.state = "active");
    IF $chosen IS NONE {
        RETURN { code: IF array::len($own) + array::len($installation) > 0 { "CONNECT_APP_DISABLED" } ELSE { "CONNECT_APP_NOT_CONFIGURED" }, app: NONE };
    };
    RETURN { code: NONE, app: $chosen };
} COMMENT "Interne : application d'une organisation et d'un connecteur, lue avec les droits de l'appelant : la première active de l'organisation, sinon de l'installation (jamais une application propre à une connexion) ; { code (CONNECT_APP_NOT_CONFIGURED, CONNECT_APP_DISABLED), app }";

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
    LET $dedicated = fn::connect_user_chosen($new_row.connector);
    RETURN $new_row.created_by = fn::connect_caller().actor
        AND $new_row.secret_path = "connect/apps/" + <string> record::id($new_row.id) + "/client_secret"
        AND $new_row.signing_key_path = fn::connect_app_signing_path($new_row.connector, <string> record::id($new_row.id))
        AND !$new_row.signing_key_configured
        AND $new_row.dedicated = $dedicated
        AND (!$dedicated OR ($new_row.tenant IS NOT NONE AND fn::connect_app_chosen_check($new_row.settings).valid AND fn::connect_app_chosen_allowed($new_row.settings, $new_row.tenant)));
} COMMENT "Interne (garde de connect_app, création hors session système) : vrai si l'auteur est l'appelant, si le chemin du secret client est celui de l'application elle-même (jamais celui d'une autre, que l'hôte écraserait), si le chemin de la clé de signature est celui de l'application quand son connecteur signe ses requêtes et NONE sinon, si la clé n'est pas dite rangée, et si dedicated dit vrai (connecteur à adresse choisie : organisation, réglages vérifiés par le Core, hôtes permis)";

-- ----------------------------------------------------------------------------
-- fn::connect_user_chosen (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_user_chosen($connector: any) -> bool {
    IF !type::is_string($connector) { RETURN false; };
    LET $definition = fn::connect_definition_current($connector, NONE);
    LET $destination = IF $definition IS NOT NONE { $definition.data.destination } ELSE {
        (SELECT VALUE header.destination FROM connect_package WHERE connector = $connector ORDER BY major DESC LIMIT 1)[0]
    };
    RETURN $destination = "user_chosen";
} COMMENT "Interne : vrai si le connecteur est à adresse choisie (destination user_chosen de la version en service, sinon de l'en-tête du paquet enregistré, installé à la première connexion)";

-- ----------------------------------------------------------------------------
-- fn::connect_app_chosen_check (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_app_chosen_check($settings: any) -> object {
    LET $https = { pipeline: [{ rule: "max_length", options: { max_length: 2048 } }, { rule: "http_url", options: { allow_http: false, allow_https: true } }] };
    LET $pointer = { pipeline: [{ rule: "regex", options: { pattern: "^(/[A-Za-z0-9._~-]{1,64}){1,8}$" } }] };
    RETURN fn::validation_object_execute($settings ?? {}, {
        fields: {
            authorize_url: $https,
            token_url: object::extend($https, { required: true }),
            revoke_url: $https,
            scopes: { pipeline: [{ rule: "array_of_strings", options: { allow_empty: true } }, { rule: "array_length", options: { max_length: 100 } }, { rule: "array_unique" }, { rule: "each", options: { pipeline: [{ rule: "regex", options: { pattern: "^[\\x21\\x23-\\x5B\\x5D-\\x7E]{1,256}$" } }] } }], default: [] },
            scope_separator: { pipeline: [{ rule: "enum", options: { allowed: ["space", "comma"], case_sensitive: true } }], default: "space" },
            client_auth: { pipeline: [{ rule: "enum", options: { allowed: ["client_secret_basic", "client_secret_post"], case_sensitive: true } }], default: "client_secret_basic" },
            pkce: { pipeline: [{ rule: "enum", options: { allowed: ["S256", "none"], case_sensitive: true } }], default: "S256" },
            account_id_pointer: $pointer,
            account_label_pointer: $pointer
        },
        unknown_keys: "reject"
    }, 40);
} COMMENT "Interne : réglages d'une application propre à une connexion (connecteur à adresse choisie), vérifiés par le moteur unique de lyxal_core : authorize_url, token_url (exigée), revoke_url (HTTPS, 2 048 caractères au plus), scopes (portées permises et demandées par défaut), scope_separator (space par défaut, comma), client_auth (client_secret_basic par défaut, client_secret_post), pkce (S256 par défaut, none), account_id_pointer et account_label_pointer (pointeurs JSON du compte extérieur dans la réponse du point de jeton) ; clés inconnues refusées. { valid, value, by_field }";

-- ----------------------------------------------------------------------------
-- fn::connect_app_chosen_allowed (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_app_chosen_allowed($settings: any, $tenant: option<record<auth_organization>>) -> bool {
    LET $rules = fn::connect_settings_effective({ tenant: $tenant });
    LET $urls = array::filter([$settings.authorize_url, $settings.token_url, $settings.revoke_url], |$u| $u IS NOT NONE);
    RETURN array::all($urls, |$u| fn::validation_http_url($u, false, true).valid AND fn::connect_host_declared($u, $rules.http_allowed_hosts) AND !fn::connect_host_declared($u, $rules.http_denied_hosts));
} COMMENT "Interne : vrai si chaque adresse saisie d'une application propre à une connexion (autorisation, jeton, révocation) est en HTTPS et d'un hôte permis par http_allowed_hosts de l'installation et non refusé par http_denied_hosts (installation et organisation) ; relu à chaque usage (réglages changés depuis la création)";

-- ----------------------------------------------------------------------------
-- fn::connect_oauth_entry (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_oauth_entry($definition: object, $declared: any, $app: any) -> object {
    IF $definition.data.destination != "user_chosen" OR !string::starts_with($declared.kind ?? "", "oauth2_") { RETURN { auth: $declared }; };
    IF $app IS NONE OR !$app.dedicated { RETURN { code: "CONNECT_APP_NOT_FOUND", details: {} }; };
    LET $s = $app.settings ?? {};
    IF $s.token_url IS NONE OR ($declared.kind = "oauth2_code" AND $s.authorize_url IS NONE) {
        RETURN { code: "CONNECT_INVALID_PARAMETERS", details: { fields: { "app.settings.authorize_url": ["CORE_VALIDATION_REQUIRED"] } } };
    };
    IF !fn::connect_app_chosen_allowed($s, $app.tenant) { RETURN { code: "CONNECT_DESTINATION_FORBIDDEN", details: {} }; };
    RETURN { auth: object::extend($declared, fn::connect_declared_compact({
        authorize_url: $s.authorize_url,
        token_url: $s.token_url,
        revoke_url: $s.revoke_url,
        default_scopes: $s.scopes ?? [],
        scope_separator: IF $s.scope_separator = "comma" { "," } ELSE IF $s.scope_separator = "space" { " " } ELSE { NONE },
        client_auth: $s.client_auth,
        pkce: $s.pkce,
        token_fields: fn::connect_declared_compact({ account_id: $s.account_id_pointer, account_label: $s.account_label_pointer }),
        -- Compte extérieur sans pointeur : l'application elle-même (une seule connexion s'en sert)
        account_default: "app:" + <string> record::id($app.id)
    })) };
} COMMENT "Interne : moyen OAuth effectif ({ auth } ou { code, details }) d'un moyen déclaré ($declared) de la version $definition avec l'application $app : tel que déclaré pour un connecteur à hôtes déclarés ; pour un connecteur à adresse choisie, complété par les réglages de son application propre (adresses saisies, portées, séparateur, authentification du client, PKCE, pointeurs du compte extérieur, compte par défaut app:<clé>), adresses relues contre les hôtes permis (CONNECT_DESTINATION_FORBIDDEN), application propre exigée (CONNECT_APP_NOT_FOUND), adresse d'autorisation exigée pour oauth2_code (CONNECT_INVALID_PARAMETERS)";

-- ----------------------------------------------------------------------------
-- fn::connect_app_cleanup (interne)
-- ----------------------------------------------------------------------------
-- Session système seulement : sous un autre appelant, la fiche du secret peut être invisible et
-- passerait pour absente.

DEFINE FUNCTION OVERWRITE fn::connect_app_cleanup($app: object) -> object {
    IF !$app.dedicated { RETURN { done: false, code: "CONNECT_INVALID_PARAMETERS" }; };
    IF !fn::connect_caller().system { RETURN { done: false, code: "CONNECT_PERMISSION_DENIED" }; };
    IF array::len(SELECT VALUE id FROM connect_connection WHERE app = $app.id AND state != "deleted" LIMIT 1) > 0 { RETURN { done: false, code: "CONNECT_APP_IN_USE" }; };
    LET $fiche = fn::secrets_secret_get({ tenant: <string> $app.tenant, path: $app.secret_path });
    IF !$fiche.ok AND $fiche.error.code != "SECRETS_SECRET_NOT_FOUND" { RETURN { done: false, code: $fiche.error.code }; };
    LET $destroyed = IF !$fiche.ok { { ok: true } } ELSE { fn::secrets_consumer_secret_destroy({ secret: <string> $fiche.data.id, consumer: "lyxal_connect" }) };
    IF !$destroyed.ok { RETURN { done: false, code: $destroyed.error.code }; };
    LET $deleted = (DELETE ONLY $app.id RETURN BEFORE);
    IF $deleted == NONE { RETURN { done: false, code: "CONNECT_WRITE_FORBIDDEN" }; };
    RETURN { done: true, code: NONE };
} COMMENT "Interne (session système) : supprime une application propre à une connexion ($app) qu'aucune connexion non supprimée ne sert (CONNECT_APP_IN_USE) : secret client détruit aussitôt par le contrat public de lyxal_secrets (fiche absente : rien à faire), puis la ligne (retirée des connexions supprimées par la référence). { done, code }";

-- ----------------------------------------------------------------------------
-- fn::connect_app_discard
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_app_discard($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        app: { checks: [|$v: any| fn::validation_record($v, "connect_app")], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::connect_invalid($params, $report.by_field); };
    LET $p = $report.value;
    IF !fn::connect_caller().system { RETURN fn::error_result("CONNECT_PERMISSION_DENIED", $p.language, {}); };
    LET $app = (SELECT * FROM ONLY $p.app);
    IF $app == NONE { RETURN fn::error_result("CONNECT_APP_NOT_FOUND", $p.language, {}); };
    LET $cleanup = fn::connect_app_cleanup($app);
    IF $cleanup.code = "CONNECT_APP_IN_USE" OR $cleanup.code = "CONNECT_INVALID_PARAMETERS" OR $cleanup.code = "CONNECT_WRITE_FORBIDDEN" { RETURN fn::error_result($cleanup.code, $p.language, {}); };
    IF !$cleanup.done { RETURN fn::error_result("CONNECT_SECRET_UNAVAILABLE", $p.language, { cause: $cleanup.code }); };
    RETURN fn::result_ok({ app: $p.app });
} COMMENT "Session système : retire une application propre à une connexion ({ app }) qu'aucune connexion non supprimée ne sert (connexion qui n'a pas pu être créée ou parcours abandonné) : secret client détruit aussitôt, puis la ligne. CONNECT_APP_IN_USE, CONNECT_INVALID_PARAMETERS (application partagée), refus du coffre-fort : CONNECT_SECRET_UNAVAILABLE (details.cause)";

-- ----------------------------------------------------------------------------
-- fn::connect_app_close (interne)
-- ----------------------------------------------------------------------------
-- Session système seulement. L'écriture de la ligne est faite même si l'application est déjà
-- désactivée : c'est elle qui entre en conflit avec le rattachement simultané d'une connexion.

DEFINE FUNCTION OVERWRITE fn::connect_app_close($app: object) -> object {
    IF !fn::connect_caller().system { RETURN { closed: false, code: "CONNECT_PERMISSION_DENIED" }; };
    IF array::len(SELECT VALUE id FROM connect_connection WHERE app = $app.id AND state != "deleted" LIMIT 1) > 0 { RETURN { closed: false, code: "CONNECT_APP_IN_USE" }; };
    LET $closed = (UPDATE ONLY $app.id SET state = "disabled", guarded_at = time::now() RETURN AFTER);
    IF $closed == NONE { RETURN { closed: false, code: "CONNECT_WRITE_FORBIDDEN" }; };
    RETURN { closed: true, code: NONE };
} COMMENT "Interne (session système) : ferme une application ($app) aux nouveaux usages avant la destruction de ses secrets : contrôle qu'aucune connexion non supprimée ne s'en sert (CONNECT_APP_IN_USE) et la passe à disabled dans la même écriture ; la ligne est écrite même déjà désactivée, pour entrer en conflit avec le rattachement simultané d'une connexion (garde connect_connection_app_guard). { closed, code }";

-- ----------------------------------------------------------------------------
-- fn::connect_app_signing_key_stored
-- ----------------------------------------------------------------------------
-- Session système seulement : l'hôte vient de ranger la clé importée par lyxal_crypto ; le droit
-- de l'appelant (connect.app.manage) a été contrôlé par la lecture de l'application à son nom.

DEFINE FUNCTION OVERWRITE fn::connect_app_signing_key_stored($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        app: { checks: [|$v: any| fn::validation_record($v, "connect_app")], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::connect_invalid($params, $report.by_field); };
    LET $p = $report.value;
    IF !fn::connect_caller().system { RETURN fn::error_result("CONNECT_PERMISSION_DENIED", $p.language, {}); };
    LET $app = (SELECT * FROM ONLY $p.app);
    IF $app == NONE { RETURN fn::error_result("CONNECT_APP_NOT_FOUND", $p.language, {}); };
    -- Connecteur qui ne signe pas ses requêtes : aucune clé à ranger
    IF $app.signing_key_path IS NONE { RETURN fn::connect_invalid($params, { app: ["CORE_VALIDATION_NOT_ALLOWED"] }); };
    LET $updated = (UPDATE ONLY $app.id SET signing_key_configured = true RETURN AFTER);
    IF $updated == NONE { RETURN fn::error_result("CONNECT_WRITE_FORBIDDEN", $p.language, { table: "connect_app" }); };
    RETURN fn::result_ok(fn::connect_app_view($updated));
} COMMENT "Session système : note que la clé de signature des requêtes d'une application ({ app }) est rangée dans lyxal_secrets à son chemin signing_key_path (l'hôte vient de l'y écrire, importée par lyxal_crypto ; aucune valeur ne passe ici) ; rend l'application (signing_key_configured vrai). Application d'un connecteur qui ne signe pas ses requêtes : CONNECT_INVALID_PARAMETERS ; CONNECT_APP_NOT_FOUND";

-- ----------------------------------------------------------------------------
-- fn::connect_app_signing_key_destroy
-- ----------------------------------------------------------------------------
-- Session système seulement : sous un autre appelant, la fiche de la clé peut être invisible et
-- passerait pour absente.

DEFINE FUNCTION OVERWRITE fn::connect_app_signing_key_destroy($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        app: { checks: [|$v: any| fn::validation_record($v, "connect_app")], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::connect_invalid($params, $report.by_field); };
    LET $p = $report.value;
    IF !fn::connect_caller().system { RETURN fn::error_result("CONNECT_PERMISSION_DENIED", $p.language, {}); };
    LET $app = (SELECT * FROM ONLY $p.app);
    IF $app == NONE { RETURN fn::error_result("CONNECT_APP_NOT_FOUND", $p.language, {}); };
    IF $app.signing_key_path IS NONE { RETURN fn::connect_invalid($params, { app: ["CORE_VALIDATION_NOT_ALLOWED"] }); };
    -- Une application qui sert encore une connexion non supprimée garde sa clé ; sinon elle est
    -- fermée aux nouveaux usages dans cette même écriture, avant la destruction
    LET $close = fn::connect_app_close($app);
    IF !$close.closed { RETURN fn::error_result($close.code, $p.language, {}); };
    LET $scope = IF $app.tenant IS NONE { {} } ELSE { { tenant: <string> $app.tenant } };
    LET $fiche = fn::secrets_secret_get(object::extend($scope, { path: $app.signing_key_path }));
    IF !$fiche.ok AND $fiche.error.code != "SECRETS_SECRET_NOT_FOUND" { RETURN fn::error_result("CONNECT_SECRET_UNAVAILABLE", $p.language, { cause: $fiche.error.code }); };
    LET $destroyed = IF !$fiche.ok { { ok: true } } ELSE { fn::secrets_consumer_secret_destroy({ secret: <string> $fiche.data.id, consumer: "lyxal_connect" }) };
    IF !$destroyed.ok { RETURN fn::error_result("CONNECT_SECRET_UNAVAILABLE", $p.language, { cause: $destroyed.error.code }); };
    LET $updated = (UPDATE ONLY $app.id SET signing_key_configured = false RETURN AFTER);
    IF $updated == NONE { RETURN fn::error_result("CONNECT_WRITE_FORBIDDEN", $p.language, { table: "connect_app" }); };
    RETURN fn::result_ok(fn::connect_app_view($updated));
} COMMENT "Session système : détruit aussitôt la clé de signature des requêtes d'une application ({ app }) qu'aucune connexion non supprimée ne sert (CONNECT_APP_IN_USE), par le contrat public de lyxal_secrets (fiche absente : rien à faire), avant la suppression de l'application ; l'application est d'abord fermée aux nouveaux usages (state disabled) dans la même écriture que ce contrôle, et le reste si la destruction échoue (fn::connect_app_update la rouvre) ; rend l'application (signing_key_configured faux, state disabled). Application d'un connecteur qui ne signe pas ses requêtes : CONNECT_INVALID_PARAMETERS ; refus du coffre-fort : CONNECT_SECRET_UNAVAILABLE (details.cause) ; CONNECT_APP_NOT_FOUND";

-- ----------------------------------------------------------------------------
-- fn::connect_app_secret_destroy
-- ----------------------------------------------------------------------------
-- Session système seulement : sous un autre appelant, la fiche du secret client peut être
-- invisible et passerait pour absente. Appelée par l'hôte avant fn::connect_app_delete.

DEFINE FUNCTION OVERWRITE fn::connect_app_secret_destroy($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        app: { checks: [|$v: any| fn::validation_record($v, "connect_app")], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::connect_invalid($params, $report.by_field); };
    LET $p = $report.value;
    IF !fn::connect_caller().system { RETURN fn::error_result("CONNECT_PERMISSION_DENIED", $p.language, {}); };
    LET $app = (SELECT * FROM ONLY $p.app);
    IF $app == NONE { RETURN fn::error_result("CONNECT_APP_NOT_FOUND", $p.language, {}); };
    -- Application propre à une connexion : secret détruit avec elle (fn::connect_app_cleanup)
    IF $app.dedicated { RETURN fn::connect_invalid($params, { app: ["CORE_VALIDATION_NOT_ALLOWED"] }); };
    -- Une application qui sert encore une connexion non supprimée garde son secret client ;
    -- sinon elle est fermée aux nouveaux usages dans cette même écriture, avant la destruction
    LET $close = fn::connect_app_close($app);
    IF !$close.closed { RETURN fn::error_result($close.code, $p.language, {}); };
    LET $scope = IF $app.tenant IS NONE { {} } ELSE { { tenant: <string> $app.tenant } };
    LET $fiche = fn::secrets_secret_get(object::extend($scope, { path: $app.secret_path }));
    IF !$fiche.ok AND $fiche.error.code != "SECRETS_SECRET_NOT_FOUND" { RETURN fn::error_result("CONNECT_SECRET_UNAVAILABLE", $p.language, { cause: $fiche.error.code }); };
    -- Aucun secret rangé : rien à détruire (rejeu, ou application créée sans secret)
    IF !$fiche.ok { RETURN fn::result_ok({ app: $app.id, destroyed: false }); };
    -- Fiche que ce module ne possède pas seul (autre consommateur, visibilité plus large) : jamais
    -- détruite ici, laissée à qui la tient
    IF $fiche.data.consumers != ["lyxal_connect"] OR $fiche.data.visibility != "restricted" OR $fiche.data.kind = "managed_token" {
        RETURN fn::result_ok({ app: $app.id, destroyed: false });
    };
    LET $destroyed = fn::secrets_consumer_secret_destroy({ secret: <string> $fiche.data.id, consumer: "lyxal_connect" });
    IF !$destroyed.ok { RETURN fn::error_result("CONNECT_SECRET_UNAVAILABLE", $p.language, { cause: $destroyed.error.code }); };
    RETURN fn::result_ok({ app: $app.id, destroyed: true });
} COMMENT "Session système : détruit aussitôt le secret client d'une application partagée ({ app }) qu'aucune connexion non supprimée ne sert (CONNECT_APP_IN_USE), par le contrat public de lyxal_secrets, avant la suppression de l'application (Connections::delete_app) ; l'application est d'abord fermée aux nouveaux usages (state disabled) dans la même écriture que ce contrôle : aucune connexion ne s'y rattache plus (CONNECT_APP_DISABLED), et elle le reste si la destruction échoue (fn::connect_app_update la rouvre) ; rend { app, destroyed }. destroyed faux : aucune fiche à son chemin (rejouable), ou fiche que lyxal_connect ne possède pas seul (autre consommateur, visibilité non restricted), jamais détruite. Application propre à une connexion : CONNECT_INVALID_PARAMETERS (détruite avec sa connexion) ; refus du coffre-fort : CONNECT_SECRET_UNAVAILABLE (details.cause) ; CONNECT_APP_NOT_FOUND";
