-- ============================================================================
-- FONCTIONS : catalogue des connecteurs
-- MODULE    : lyxal_connect
-- ============================================================================
-- Les connecteurs installés sont les versions en service de connect_definition (une par
-- connecteur et par version majeure) ; le catalogue publié (paquets enregistrés, installés à
-- l'activation) et la recherche par opération sont dans connect_package.surql. Une opération
-- est désignée par "<connecteur>@<majeure>/<opération>". Les fonctions des connecteurs
-- (fn::connect_op_*) ne sont jamais appelées ici : seules leurs données sont lues.

-- ----------------------------------------------------------------------------
-- fn::connect_definition_current (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_definition_current($connector: string, $major: option<int>) -> option<object> {
    IF $major IS NOT NONE {
        RETURN (SELECT * OMIT bundle FROM ONLY connect_definition WHERE service_key = $connector + "@" + <string> $major LIMIT 1);
    };
    -- Sans majeure : la plus haute en service
    RETURN (SELECT * OMIT bundle FROM connect_definition WHERE connector = $connector AND state = "in_service" ORDER BY major DESC LIMIT 1)[0];
} COMMENT "Interne : version en service d'un connecteur pour une majeure (la plus haute si NONE), sans la liasse du paquet ; NONE si aucune";

-- ----------------------------------------------------------------------------
-- fn::connect_definition_missing (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_definition_missing($connector: string, $major: any, $language: string) -> object {
    LET $package = IF $major IS NONE {
        (SELECT VALUE major FROM connect_package WHERE connector = $connector ORDER BY major DESC LIMIT 1)[0]
    } ELSE {
        (SELECT VALUE major FROM ONLY type::record("connect_package", [$connector, $major]))
    };
    IF $package IS NOT NONE {
        RETURN fn::error_result("CONNECT_DEFINITION_INSTALL_REQUIRED", $language, { connector: $connector, major: $package });
    };
    IF (SELECT VALUE state FROM ONLY type::record("connect_catalog_entry", $connector)) = "pending" {
        RETURN fn::error_result("CONNECT_CATALOG_REGISTERING", $language, { connector: $connector, major: $major });
    };
    RETURN fn::error_result("CONNECT_DEFINITION_NOT_FOUND", $language, { connector: $connector, major: $major });
} COMMENT "Interne : refus d'un connecteur sans version en service ($connector, $major : la plus haute si NONE) : CONNECT_DEFINITION_INSTALL_REQUIRED (avec la majeure) si un paquet est enregistré, que l'hôte installe à l'activation (DefinitionInstaller::ensure_installed) ; CONNECT_CATALOG_REGISTERING si le paquet de la release est encore en cours d'enregistrement ; sinon CONNECT_DEFINITION_NOT_FOUND";

-- ----------------------------------------------------------------------------
-- fn::connect_definition_summary (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_definition_summary($row: object) -> object {
    RETURN {
        connector: $row.connector,
        version: $row.version,
        major: $row.major,
        fingerprint: $row.fingerprint,
        origin: $row.origin,
        published_at: $row.created_at,
        labels: $row.data.labels,
        categories: $row.data.categories ?? [],
        stability: $row.data.stability,
        auth: array::map($row.data.auth ?? [], |$a| $a.kind),
        services: $row.services,
        operation_count: $row.operation_count,
        triggers: array::map($row.data.triggers ?? [], |$t| { id: $t.id, kind: $t.kind })
    };
} COMMENT "Interne : résumé d'une version pour le catalogue : identifiant, version, empreinte, origine, libellés, catégories, moyens d'authentification, services (libellés et nombre d'opérations), nombre d'opérations et déclencheurs (les opérations se lisent par fn::connect_operation_search et fn::connect_definition_operation_get)";

-- ----------------------------------------------------------------------------
-- fn::connect_definition_search (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_definition_search($connector: string, $data: object) -> string {
    LET $keys = array::distinct(array::filter(array::flatten([
        [$data.labels.name, $data.labels.description],
        array::map($data.categories ?? [], |$c| "connect.category." + $c)
    ]), |$k| type::is_string($k)));
    LET $services = $data.services ?? [];
    -- Identifiants (connecteur, catégories, services) et libellés dans les deux langues
    LET $fr = IF array::len($keys) = 0 { NONE } ELSE { fn::i18n_resolve_many({ keys: $keys, locale: "fr" }) };
    LET $en = IF array::len($keys) = 0 { NONE } ELSE { fn::i18n_resolve_many({ keys: $keys, locale: "en" }) };
    RETURN array::join(array::flatten([
        [$connector, string::replace($connector, "_", " ")],
        $data.categories ?? [],
        array::map($services.id, |$id| string::replace($id, "_", " ")),
        IF $fr.ok { $fr.data.text } ELSE { [] },
        IF $en.ok { $en.data.text } ELSE { [] },
        $services.labels.fr,
        $services.labels.en
    ]), " ");
} COMMENT "Interne (fn::connect_definition_register, fn::connect_package_register, session système) : texte de recherche d'un connecteur, français et anglais réunis (analyseur connect_search), depuis son en-tête ($data) : identifiants du connecteur, des catégories et des services, libellés du connecteur et de ses catégories traduits par le contrat public fn::i18n_resolve_many (une clé non traduite compte pour son nom), libellés des services (dans le paquet)";

-- ----------------------------------------------------------------------------
-- fn::connect_operation_ref (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_operation_ref($value: any) -> option<object> {
    IF !fn::validation_regex($value, "^[a-z][a-z0-9_]{0,63}@[0-9]{1,4}/[a-z][a-z0-9_]{0,63}$").valid { RETURN NONE; };
    LET $parts = string::split($value, "/");
    LET $head = string::split($parts[0], "@");
    RETURN { connector: $head[0], major: <int> $head[1], operation: $parts[1] };
} COMMENT "Interne : lit une désignation d'opération \"<connecteur>@<majeure>/<opération>\" ({ connector, major, operation }) ; NONE si elle est mal formée";

-- ----------------------------------------------------------------------------
-- fn::connect_definition_list
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_definition_list($params: object) {
    LET $report = fn::validation_object_execute($params, {
        fields: {
            tenant: { pipeline: [{ rule: "record", options: { expected_table: "auth_organization" } }] },
            category: { pipeline: [{ rule: "snake_case_name", options: { min_length: 1, max_length: 64 } }] },
            connector: { pipeline: [{ rule: "snake_case_name", options: { min_length: 1, max_length: 64 } }] },
            query: { pipeline: [{ rule: "required_string", options: { min_length: 1, max_length: 200 } }] },
            include_disabled: { pipeline: [{ rule: "boolean" }], default: false },
            limit: { pipeline: [{ rule: "integer", options: { min_value: 1, max_value: 500 } }], default: 100 },
            start: { pipeline: [{ rule: "integer", options: { min_value: 0 } }], default: 0 },
            language: { pipeline: [{ rule: "language_code", options: { allow_alpha3: false } }], default: "fr" }
        },
        unknown_keys: "reject"
    }, 30);
    IF !$report.valid { RETURN fn::connect_invalid($params, $report.by_field); };
    LET $p = $report.value;
    LET $allowed = IF $p.tenant IS NONE { fn::connect_can({ action: "installation" }) OR fn::connect_can({ action: "catalog_read" }) } ELSE { fn::connect_can({ action: "catalog_read", tenant: $p.tenant }) };
    IF !$allowed { RETURN fn::error_result("CONNECT_PERMISSION_DENIED", $p.language, {}); };
    -- Connecteurs désactivés montrés à l'administration seulement
    IF $p.include_disabled AND !fn::connect_can({ action: "settings", tenant: $p.tenant }) { RETURN fn::error_result("CONNECT_PERMISSION_DENIED", $p.language, {}); };
    LET $settings = fn::connect_settings_effective({ tenant: $p.tenant });
    -- Recherche plein texte (un index, français et anglais réunis) seulement si une requête est donnée
    LET $rows = IF $p.query IS NONE {
        (SELECT * OMIT bundle, search FROM connect_definition
            WHERE state = "in_service"
                AND ($p.connector IS NONE OR connector = $p.connector)
                AND ($p.category IS NONE OR $p.category IN data.categories)
            ORDER BY connector ASC, major DESC, id ASC)
    } ELSE {
        (SELECT * OMIT bundle, search FROM connect_definition
            WHERE state = "in_service"
                AND search @1@ $p.query
                AND ($p.connector IS NONE OR connector = $p.connector)
                AND ($p.category IS NONE OR $p.category IN data.categories)
            ORDER BY connector ASC, major DESC, id ASC)
    };
    LET $items = array::map(
        array::filter($rows, |$r| $p.include_disabled OR fn::connect_enabled($settings, $r.connector)),
        |$r| object::extend(fn::connect_definition_summary($r), { enabled: fn::connect_enabled($settings, $r.connector) })
    );
    RETURN fn::result_ok({ items: array::slice($items, $p.start, $p.start + $p.limit), total: array::len($items) });
} COMMENT "Connecteurs en service ({ tenant, category, connector, query (recherche plein texte dans les identifiants et les libellés traduits en français et en anglais : « courriel » trouve Gmail), include_disabled (administration), limit (500 au plus), start }) permis pour la portée, par identifiant puis majeure décroissante : { items (résumés, enabled), total }. Droit connect.catalog.read (installation : connect.installation.manage)";

-- ----------------------------------------------------------------------------
-- fn::connect_definition_get
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_definition_get($params: object) {
    LET $report = fn::validation_object_execute($params, {
        fields: {
            tenant: { pipeline: [{ rule: "record", options: { expected_table: "auth_organization" } }] },
            connector: { pipeline: [{ rule: "snake_case_name", options: { min_length: 1, max_length: 64 } }], required: true },
            major: { pipeline: [{ rule: "integer", options: { min_value: 0, max_value: 9999 } }] },
            language: { pipeline: [{ rule: "language_code", options: { allow_alpha3: false } }], default: "fr" }
        },
        unknown_keys: "reject"
    }, 20);
    IF !$report.valid { RETURN fn::connect_invalid($params, $report.by_field); };
    LET $p = $report.value;
    LET $allowed = IF $p.tenant IS NONE { fn::connect_can({ action: "installation" }) OR fn::connect_can({ action: "catalog_read" }) } ELSE { fn::connect_can({ action: "catalog_read", tenant: $p.tenant }) };
    IF !$allowed { RETURN fn::error_result("CONNECT_PERMISSION_DENIED", $p.language, {}); };
    LET $row = fn::connect_definition_current($p.connector, $p.major);
    IF $row IS NONE { RETURN fn::connect_definition_missing($p.connector, $p.major, $p.language); };
    IF !fn::connect_enabled(fn::connect_settings_effective({ tenant: $p.tenant }), $p.connector) {
        RETURN fn::error_result("CONNECT_DEFINITION_DISABLED", $p.language, { connector: $p.connector });
    };
    RETURN fn::result_ok(object::extend(fn::connect_definition_summary($row), { data: $row.data }));
} COMMENT "Version en service d'un connecteur ({ tenant, connector, major (la plus haute si absent) }) : résumé et en-tête complet (hôtes, moyens d'authentification, services, déclencheurs), sans la liasse du paquet ; les opérations se lisent par fn::connect_definition_operation_get. CONNECT_DEFINITION_NOT_FOUND, CONNECT_DEFINITION_INSTALL_REQUIRED (paquet enregistré pas encore installé), CONNECT_DEFINITION_DISABLED. Droit connect.catalog.read";

-- ----------------------------------------------------------------------------
-- fn::connect_definition_operation_get
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_definition_operation_get($params: object) {
    LET $report = fn::validation_object_execute($params, {
        fields: {
            tenant: { pipeline: [{ rule: "record", options: { expected_table: "auth_organization" } }] },
            operation: { pipeline: [{ rule: "required_string", options: { min_length: 5, max_length: 140 } }], required: true },
            language: { pipeline: [{ rule: "language_code", options: { allow_alpha3: false } }], default: "fr" }
        },
        unknown_keys: "reject"
    }, 20);
    IF !$report.valid { RETURN fn::connect_invalid($params, $report.by_field); };
    LET $p = $report.value;
    LET $ref = fn::connect_operation_ref($p.operation);
    IF $ref IS NONE { RETURN fn::connect_invalid($params, { operation: ["CONNECT_OPERATION_REF_INVALID"] }); };
    LET $definition = fn::connect_definition_get({ tenant: fn::connect_tenant_text($p.tenant), connector: $ref.connector, major: $ref.major, language: $p.language });
    IF !$definition.ok { RETURN $definition; };
    LET $operation = (SELECT * FROM ONLY type::record("connect_operation", [$ref.connector, $definition.data.version, $ref.operation]));
    IF $operation IS NONE OR $operation.declaration IS NONE { RETURN fn::error_result("CONNECT_OPERATION_NOT_FOUND", $p.language, { operation: $p.operation }); };
    RETURN fn::result_ok({
        operation: $p.operation,
        connector: $ref.connector,
        version: $definition.data.version,
        major: $ref.major,
        fingerprint: $definition.data.fingerprint,
        definition: fn::connect_operation_view($operation)
    });
} COMMENT "Opération d'un connecteur en service ({ tenant, operation : \"<connecteur>@<majeure>/<opération>\" }) : { operation, connector, version, major, fingerprint, definition ({ id, service, effect, scopes, labels, input (schéma au format de règles de lyxal_core), declaration (http, pagination, output, errors, functions, idempotency_header, max_pages) }) }. CONNECT_OPERATION_NOT_FOUND. Droit connect.catalog.read";

-- ----------------------------------------------------------------------------
-- fn::connect_definition_toggle (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_definition_toggle($params: object, $enable: bool) -> object {
    LET $report = fn::validation_object_execute($params, {
        fields: {
            tenant: { pipeline: [{ rule: "record", options: { expected_table: "auth_organization" } }] },
            connector: { pipeline: [{ rule: "snake_case_name", options: { min_length: 1, max_length: 64 } }], required: true },
            language: { pipeline: [{ rule: "language_code", options: { allow_alpha3: false } }], default: "fr" }
        },
        unknown_keys: "reject"
    }, 20);
    IF !$report.valid { RETURN fn::connect_invalid($params, $report.by_field); };
    LET $p = $report.value;
    IF !fn::connect_can({ action: "settings", tenant: $p.tenant }) { RETURN fn::error_result("CONNECT_PERMISSION_DENIED", $p.language, {}); };
    LET $key = IF $p.tenant IS NONE { "installation" } ELSE { record::id($p.tenant) };
    LET $current = (SELECT VALUE disabled_connectors FROM ONLY type::record("connect_settings", $key)) ?? [];
    LET $next = IF $enable { array::complement($current, [$p.connector]) } ELSE { array::union($current, [$p.connector]) };
    LET $saved = (UPSERT ONLY type::record("connect_settings", $key) MERGE { tenant: $p.tenant, disabled_connectors: $next });
    IF $saved == NONE { RETURN fn::error_result("CONNECT_WRITE_FORBIDDEN", $p.language, { table: "connect_settings" }); };
    RETURN fn::result_ok({ connector: $p.connector, enabled: fn::connect_enabled(fn::connect_settings_effective({ tenant: $p.tenant }), $p.connector) });
} COMMENT "Interne (fn::connect_definition_enable, _disable) : retire ou ajoute un connecteur aux connecteurs désactivés de la portée ; { connector, enabled (effectif, installation comprise) }";

-- ----------------------------------------------------------------------------
-- fn::connect_definition_enable
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_definition_enable($params: object) {
    LET $toggled = fn::connect_definition_toggle($params, true);
    IF !$toggled.ok { RETURN $toggled; };
    -- Installation à l'activation (décision L36) : le paquet enregistré le plus récent, s'il n'est
    -- pas la version en service
    LET $package = (SELECT major, version, fingerprint FROM connect_package WHERE connector = $toggled.data.connector ORDER BY major DESC LIMIT 1)[0];
    LET $current = IF $package IS NONE { NONE } ELSE { fn::connect_definition_current($toggled.data.connector, $package.major) };
    LET $required = $package IS NOT NONE AND ($current IS NONE OR ($current.fingerprint != $package.fingerprint AND fn::utils_compare_versions($package.version, $current.version) > 0));
    RETURN fn::result_ok(object::extend($toggled.data, { install_required: $required, major: $package.major }));
} COMMENT "Réactive un connecteur pour une portée ({ tenant (NONE : installation), connector }) ; { connector, enabled (effectif : un connecteur désactivé par l'installation le reste pour l'organisation), install_required (le paquet enregistré le plus récent n'est pas la version en service : l'hôte l'installe, DefinitionInstaller::ensure_installed), major (de ce paquet) }. Droit connect.settings.manage ; installation : connect.installation.manage";

-- ----------------------------------------------------------------------------
-- fn::connect_definition_disable
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_definition_disable($params: object) {
    RETURN fn::connect_definition_toggle($params, false);
} COMMENT "Désactive un connecteur pour une portée ({ tenant (NONE : installation), connector }) : il disparaît du catalogue de la portée et ses connexions ne sont plus utilisables ; { connector, enabled: false }. Droit connect.settings.manage ; installation : connect.installation.manage";

-- ----------------------------------------------------------------------------
-- fn::connect_definition_versions
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_definition_versions($params: object) {
    LET $report = fn::validation_object_execute($params, {
        fields: {
            connector: { pipeline: [{ rule: "snake_case_name", options: { min_length: 1, max_length: 64 } }], required: true },
            limit: { pipeline: [{ rule: "integer", options: { min_value: 1, max_value: 500 } }], default: 100 },
            start: { pipeline: [{ rule: "integer", options: { min_value: 0 } }], default: 0 },
            language: { pipeline: [{ rule: "language_code", options: { allow_alpha3: false } }], default: "fr" }
        },
        unknown_keys: "reject"
    }, 20);
    IF !$report.valid { RETURN fn::connect_invalid($params, $report.by_field); };
    LET $p = $report.value;
    IF !fn::connect_can({ action: "installation" }) { RETURN fn::error_result("CONNECT_PERMISSION_DENIED", $p.language, {}); };
    LET $rows = (SELECT connector, version, major, fingerprint, origin, author, state, created_at, superseded_at, id
        FROM connect_definition WHERE connector = $p.connector ORDER BY created_at DESC, id DESC);
    RETURN fn::result_ok({
        items: array::map(array::slice($rows, $p.start, $p.start + $p.limit), |$r| object::remove($r, "id")),
        total: array::len($rows)
    });
} COMMENT "Versions publiées d'un connecteur ({ connector, limit, start }), les plus récentes d'abord : { items ({ connector, version, major, fingerprint, origin, author, state, created_at, superseded_at }), total }. Droit connect.installation.manage";

-- ----------------------------------------------------------------------------
-- fn::connect_definition_source_get
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_definition_source_get($params: object) {
    LET $report = fn::validation_object_execute($params, {
        fields: {
            connector: { pipeline: [{ rule: "snake_case_name", options: { min_length: 1, max_length: 64 } }], required: true },
            version: { pipeline: [{ rule: "semantic_version", options: { allow_v_prefix: false } }], required: true },
            language: { pipeline: [{ rule: "language_code", options: { allow_alpha3: false } }], default: "fr" }
        },
        unknown_keys: "reject"
    }, 20);
    IF !$report.valid { RETURN fn::connect_invalid($params, $report.by_field); };
    LET $p = $report.value;
    IF !fn::connect_can({ action: "installation" }) { RETURN fn::error_result("CONNECT_PERMISSION_DENIED", $p.language, {}); };
    LET $row = (SELECT connector, version, fingerprint, origin, bundle FROM ONLY type::record("connect_definition", [$p.connector, $p.version]));
    IF $row IS NONE { RETURN fn::error_result("CONNECT_DEFINITION_NOT_FOUND", $p.language, { connector: $p.connector, version: $p.version }); };
    RETURN fn::result_ok($row);
} COMMENT "Paquet d'une version installée ({ connector, version }) : { connector, version, fingerprint, origin, bundle (liasse : fichiers du paquet compressés, Base64 ; lue par ConnectorPackage::from_bundle) } (retour arrière : republier ce paquet sous un nouveau numéro). Droit connect.installation.manage";
