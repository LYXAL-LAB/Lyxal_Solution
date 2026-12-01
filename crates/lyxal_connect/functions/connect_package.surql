-- ============================================================================
-- FONCTIONS : catalogue publié (paquets) et opérations
-- MODULE    : lyxal_connect
-- ============================================================================
-- Catalogue publié, installation à l'activation (décision L36) : la release enregistre chaque
-- paquet embarqué (fn::connect_package_register, session système), sans DEFINE FUNCTION ni
-- contrôle complet ; le paquet n'est contrôlé et installé (DefinitionInstaller, Rust) qu'au
-- premier usage dans la base : connexion créée, connecteur réactivé, ou tâche
-- connect.catalog_install pour une nouvelle empreinte d'un paquet déjà installé. Les opérations
-- sont cherchables dès l'enregistrement (fn::connect_operation_search, décision L38) ; leur
-- déclaration est écrite à l'installation (fn::connect_operation_register, décision L37).

-- ----------------------------------------------------------------------------
-- fn::connect_operation_search_text (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_operation_search_text($connector: string, $operation: object, $language: string) -> string {
    RETURN array::join([
        $operation.labels[$language] ?? "",
        string::replace($operation.id, "_", " "),
        string::replace($connector, "_", " "),
        string::replace($operation.service ?? "", "_", " ")
    ], " ");
} COMMENT "Interne : texte de recherche d'une opération dans une langue (libellé du paquet, identifiant, connecteur et service, mots séparés)";

-- ----------------------------------------------------------------------------
-- fn::connect_package_register
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_package_register($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        connector: { checks: [|$v: any| fn::validation_snake_case_name($v, 1, 64)], required: true },
        version: { checks: [|$v: any| fn::validation_regex($v, "^[0-9]{1,6}\\.[0-9]{1,6}\\.[0-9]{1,6}$")], required: true },
        fingerprint: { checks: [|$v: any| fn::validation_hexadecimal($v, 64, 64, false)], required: true },
        header: { checks: [|$v: any| fn::validation_object($v)], required: true },
        operations: { checks: [|$v: any| fn::validation_array_length($v, 0, 3000)], default: [] },
        bundle: { checks: [|$v: any| fn::validation_max_length($v, 33554432)], required: true },
        origin: { checks: [|$v: any| fn::validation_enum($v, ["release", "publication"], true)], required: true },
        actor: { checks: [|$v: any| fn::validation_optional_string($v, 1, 128)] },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::connect_invalid($params, $report.by_field); };
    LET $p = $report.value;
    IF !fn::connect_caller().system { RETURN fn::error_result("CONNECT_PERMISSION_DENIED", $p.language, {}); };
    LET $major = <int> string::split($p.version, ".")[0];
    LET $key = type::record("connect_package", [$p.connector, $major]);
    LET $row = (SELECT version, fingerprint FROM ONLY $key);
    IF $row IS NOT NONE {
        LET $order = fn::utils_compare_versions($p.version, $row.version);
        IF $order = 0 AND $row.fingerprint = $p.fingerprint {
            RETURN fn::result_ok({ connector: $p.connector, major: $major, version: $p.version, fingerprint: $p.fingerprint, action: "unchanged" });
        };
        IF $order = 0 { RETURN fn::error_result("CONNECT_DEFINITION_CHECKSUM_MISMATCH", $p.language, { connector: $p.connector, version: $p.version }); };
        IF $order < 0 {
            RETURN fn::result_ok({ connector: $p.connector, major: $major, version: $row.version, fingerprint: $row.fingerprint, action: "keep_newer" });
        };
    };
    -- Même numéro déjà installé avec une autre empreinte : refusé (les numéros ne reculent jamais)
    LET $installed = (SELECT VALUE fingerprint FROM ONLY type::record("connect_definition", [$p.connector, $p.version]));
    IF $installed IS NOT NONE AND $installed != $p.fingerprint {
        RETURN fn::error_result("CONNECT_DEFINITION_CHECKSUM_MISMATCH", $p.language, { connector: $p.connector, version: $p.version });
    };
    LET $services = array::map($p.header.services ?? [], |$s| { id: $s.id, labels: $s.labels, operations: array::len(array::filter($p.operations, |$o| $o.service = $s.id)) });
    LET $search = fn::connect_definition_search($p.connector, $p.header);
    -- Opérations : celles d'une version jamais installée retirées, celles d'une version installée
    -- plus montrées (la version en service s'exécute jusqu'à son remplacement)
    DELETE connect_operation WHERE connector = $p.connector AND major = $major AND version != $p.version AND installed_at IS NONE;
    UPDATE connect_operation SET listed = false WHERE connector = $p.connector AND major = $major AND version != $p.version AND listed = true;
    LET $rows = array::map($p.operations, |$o| {
        id: type::record("connect_operation", [$p.connector, $p.version, $o.id]),
        connector: $p.connector,
        major: $major,
        version: $p.version,
        operation: $o.id,
        service: $o.service,
        effect: $o.effect,
        scopes: $o.scopes ?? [],
        labels: $o.labels,
        listed: true,
        search_fr: fn::connect_operation_search_text($p.connector, $o, "fr"),
        search_en: fn::connect_operation_search_text($p.connector, $o, "en")
    });
    LET $inserted = (INSERT INTO connect_operation $rows ON DUPLICATE KEY UPDATE listed = true, service = $input.service, effect = $input.effect, scopes = $input.scopes, labels = $input.labels, search_fr = $input.search_fr, search_en = $input.search_en RETURN id);
    IF array::len($inserted) != array::len($rows) { RETURN fn::error_result("CONNECT_WRITE_FORBIDDEN", $p.language, { table: "connect_operation" }); };
    LET $saved = (UPSERT ONLY $key CONTENT {
        connector: $p.connector,
        major: $major,
        version: $p.version,
        fingerprint: $p.fingerprint,
        header: $p.header,
        services: $services,
        operations: $p.operations.id,
        bundle: $p.bundle,
        origin: $p.origin,
        author: $p.actor ?? "system",
        search_fr: $search.fr,
        search_en: $search.en,
        registered_at: time::now()
    } RETURN AFTER);
    IF $saved == NONE { RETURN fn::error_result("CONNECT_WRITE_FORBIDDEN", $p.language, { table: "connect_package" }); };
    fn::connect_audit_write({
        tenant: NONE,
        action: "package.register",
        outcome: "success",
        actor: $p.actor ?? "system",
        target: $p.connector + "@" + $p.version,
        details: { fingerprint: $p.fingerprint, origin: $p.origin, operations: array::len($p.operations), previous_version: $row.version }
    });
    RETURN fn::result_ok({ connector: $p.connector, major: $major, version: $p.version, fingerprint: $p.fingerprint, action: "registered", previous_version: $row.version });
} COMMENT "Session système (enregistrement à la release, PackageRegistry ; publication à chaud) : enregistre un paquet contrôlé par Rust ({ connector, version, fingerprint, header (connector.json), operations (résumés { id, service, effect, scopes, labels }), bundle (liasse, Base64), origin : release ou publication, actor }) sans rien installer : action registered (ligne connect_package:[connecteur, majeure], opérations cherchables, celles d'une version précédente jamais installée retirées), unchanged (même version, même empreinte), keep_newer (paquet plus récent gardé) ; même numéro et autre empreinte : CONNECT_DEFINITION_CHECKSUM_MISMATCH. Journal package.register. { connector, major, version, fingerprint, action, previous_version }";

-- ----------------------------------------------------------------------------
-- fn::connect_package_get
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_package_get($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        connector: { checks: [|$v: any| fn::validation_snake_case_name($v, 1, 64)], required: true },
        major: { checks: [|$v: any| fn::validation_integer($v, 0, 9999)] },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::connect_invalid($params, $report.by_field); };
    LET $p = $report.value;
    IF !fn::connect_can({ action: "installation" }) AND !fn::connect_can({ action: "worker" }) { RETURN fn::error_result("CONNECT_PERMISSION_DENIED", $p.language, {}); };
    LET $row = IF $p.major IS NONE {
        (SELECT * FROM connect_package WHERE connector = $p.connector ORDER BY major DESC LIMIT 1)[0]
    } ELSE {
        (SELECT * FROM ONLY type::record("connect_package", [$p.connector, $p.major]))
    };
    IF $row IS NONE { RETURN fn::error_result("CONNECT_PACKAGE_NOT_FOUND", $p.language, { connector: $p.connector, major: $p.major }); };
    LET $current = fn::connect_definition_current($row.connector, $row.major);
    RETURN fn::result_ok({
        connector: $row.connector,
        major: $row.major,
        version: $row.version,
        fingerprint: $row.fingerprint,
        origin: $row.origin,
        author: $row.author,
        bundle: $row.bundle,
        installed: IF $current IS NONE { NONE } ELSE { { version: $current.version, fingerprint: $current.fingerprint } }
    });
} COMMENT "Session système, connect.worker ou connect.installation.manage (installation d'un paquet, DefinitionInstaller) : paquet enregistré ({ connector, major (le plus haut si absent) }) avec sa liasse : { connector, major, version, fingerprint, origin, author, bundle, installed ({ version, fingerprint } en service, NONE si aucune) }. CONNECT_PACKAGE_NOT_FOUND";

-- ----------------------------------------------------------------------------
-- fn::connect_package_summary (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_package_summary($row: object) -> object {
    LET $current = fn::connect_definition_current($row.connector, $row.major);
    RETURN {
        connector: $row.connector,
        major: $row.major,
        version: $row.version,
        fingerprint: $row.fingerprint,
        origin: $row.origin,
        labels: $row.header.labels,
        categories: $row.header.categories ?? [],
        stability: $row.header.stability ?? "beta",
        services: $row.services,
        operation_count: array::len($row.operations),
        install_state: IF $current IS NONE { "none" } ELSE IF $current.fingerprint = $row.fingerprint { "current" } ELSE { "stale" },
        installed_version: $current.version
    };
} COMMENT "Interne (fn::connect_package_list) : résumé d'un paquet enregistré pour le catalogue, avec l'état de son installation (none, current, stale : version en service d'une autre empreinte)";

-- ----------------------------------------------------------------------------
-- fn::connect_package_list
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_package_list($params: object) {
    LET $report = fn::validation_object_execute($params, {
        fields: {
            tenant: { pipeline: [{ rule: "record", options: { expected_table: "auth_organization" } }] },
            category: { pipeline: [{ rule: "snake_case_name", options: { min_length: 1, max_length: 64 } }] },
            query: { pipeline: [{ rule: "required_string", options: { min_length: 1, max_length: 200 } }] },
            installed: { pipeline: [{ rule: "boolean" }] },
            cursor: { pipeline: [{ rule: "integer", options: { min_value: 1, max_value: 100000 } }], default: 1 },
            limit: { pipeline: [{ rule: "integer", options: { min_value: 1, max_value: 500 } }], default: 100 },
            language: { pipeline: [{ rule: "language_code", options: { allow_alpha3: false } }], default: "fr" }
        },
        unknown_keys: "reject"
    }, 30);
    IF !$report.valid { RETURN fn::connect_invalid($params, $report.by_field); };
    LET $p = $report.value;
    LET $allowed = IF $p.tenant IS NONE { fn::connect_can({ action: "installation" }) OR fn::connect_can({ action: "catalog_read" }) OR fn::connect_can({ action: "worker" }) } ELSE { fn::connect_can({ action: "catalog_read", tenant: $p.tenant }) };
    IF !$allowed { RETURN fn::error_result("CONNECT_PERMISSION_DENIED", $p.language, {}); };
    LET $settings = fn::connect_settings_effective({ tenant: $p.tenant });
    LET $rows = IF $p.query IS NONE {
        (SELECT * OMIT bundle, header.auth, search_fr, search_en FROM connect_package
            WHERE ($p.category IS NONE OR $p.category IN header.categories)
            ORDER BY connector ASC, major DESC)
    } ELSE {
        (SELECT * OMIT bundle, header.auth, search_fr, search_en FROM connect_package
            WHERE (search_fr @1@ $p.query OR search_en @2@ $p.query)
                AND ($p.category IS NONE OR $p.category IN header.categories)
            ORDER BY connector ASC, major DESC)
    };
    LET $items = array::filter(array::map(
        array::filter($rows, |$r| fn::connect_enabled($settings, $r.connector)),
        |$r| fn::connect_package_summary($r)
    ), |$i| $p.installed IS NONE OR ($i.install_state != "none") = $p.installed);
    LET $page = fn::utils_collection_paginate($items, $p.cursor, $p.limit);
    RETURN fn::result_ok({ items: $page.items, total: $page.total, next: IF $p.cursor < $page.page_count { $p.cursor + 1 } ELSE { NONE } });
} COMMENT "Catalogue publié ({ tenant, category, query (recherche plein texte dans les identifiants, les libellés traduits du connecteur et de ses catégories et les libellés des services), installed (vrai : paquets installés ; faux : jamais installés), cursor (numéro de page, 1 par défaut), limit (500 au plus) }) : paquets enregistrés des connecteurs permis pour la portée, par identifiant puis majeure décroissante : { items ({ connector, major, version, fingerprint, origin, labels, categories, stability, services, operation_count, install_state : none, current ou stale (version en service d'une autre empreinte), installed_version }), total, next (page suivante, NONE sur la dernière) }. Droit connect.catalog.read (installation : connect.installation.manage)";

-- ----------------------------------------------------------------------------
-- fn::connect_operation_register
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_operation_register($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        token: { checks: [|$v: any| fn::validation_record($v, "connect_publication")], required: true },
        connector: { checks: [|$v: any| fn::validation_snake_case_name($v, 1, 64)], required: true },
        version: { checks: [|$v: any| fn::validation_regex($v, "^[0-9]{1,6}\\.[0-9]{1,6}\\.[0-9]{1,6}$")], required: true },
        fingerprint: { checks: [|$v: any| fn::validation_hexadecimal($v, 64, 64, false)], required: true },
        operation: { checks: [|$v: any| fn::validation_object($v)], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::connect_invalid($params, $report.by_field); };
    LET $p = $report.value;
    IF !fn::connect_caller().system { RETURN fn::error_result("CONNECT_PERMISSION_DENIED", $p.language, {}); };
    LET $ticket = fn::connect_publication_ticket($p.token, $p.connector, $p.version, $p.fingerprint);
    IF $ticket.code IS NOT NONE { RETURN fn::error_result($ticket.code, $p.language, { connector: $p.connector, version: $p.version }); };
    -- Déclaration contrôlée par le moteur de lyxal_core (forme ; la cohérence fine est contrôlée
    -- en Rust par ConnectorPackage::check)
    LET $object = |$v: any| fn::validation_object($v);
    LET $checked = fn::validation_fields_execute($p.operation, {
        id: { checks: [|$v: any| fn::validation_snake_case_name($v, 1, 64)], required: true },
        service: { checks: [|$v: any| fn::validation_snake_case_name($v, 1, 64)], required: true },
        effect: { checks: [|$v: any| fn::validation_enum($v, ["read", "write"], true)], required: true },
        scopes: { checks: [|$v: any| fn::validation_array_length($v, 0, 50)], default: [] },
        labels: { checks: [$object], required: true },
        input: { checks: [$object], default: { fields: {}, unknown_keys: "reject" } },
        http: { checks: [$object] },
        pagination: { checks: [$object] },
        output: { checks: [$object] },
        errors: { checks: [$object] },
        idempotency_header: { checks: [|$v: any| fn::validation_regex($v, "^[a-z0-9][a-z0-9-]{0,63}$")] },
        max_pages: { checks: [|$v: any| fn::validation_integer($v, 1, 100)] },
        functions: { checks: [$object], default: {} }
    }, "reject");
    IF !$checked.valid {
        RETURN fn::error_result("CONNECT_OPERATION_DECLARATION_INVALID", $p.language, { connector: $p.connector, version: $p.version, operation: $p.operation.id, fields: $checked.by_field });
    };
    LET $op = $checked.value;
    -- Schéma d'entrée : un schéma invalide est refusé par lyxal_core (CORE_INVALID_ARGUMENT,
    -- transaction d'installation annulée)
    fn::connect_input_check({}, $op.input);
    LET $id = type::record("connect_operation", [$p.connector, $p.version, $op.id]);
    LET $listed = (SELECT VALUE listed FROM ONLY $id);
    LET $saved = (UPSERT ONLY $id CONTENT {
        connector: $p.connector,
        major: <int> string::split($p.version, ".")[0],
        version: $p.version,
        operation: $op.id,
        service: $op.service,
        effect: $op.effect,
        scopes: $op.scopes,
        labels: $op.labels,
        listed: $listed ?? false,
        search_fr: fn::connect_operation_search_text($p.connector, $op, "fr"),
        search_en: fn::connect_operation_search_text($p.connector, $op, "en"),
        input: $op.input,
        declaration: fn::connect_declared_compact({
            http: $op.http,
            pagination: $op.pagination,
            output: $op.output,
            errors: $op.errors,
            functions: $op.functions,
            idempotency_header: $op.idempotency_header,
            max_pages: $op.max_pages
        }),
        installed_at: time::now()
    } RETURN AFTER);
    IF $saved == NONE { RETURN fn::error_result("CONNECT_WRITE_FORBIDDEN", $p.language, { table: "connect_operation" }); };
    RETURN fn::result_ok({ id: $p.connector + "@" + <string> $saved.major + "/" + $op.id });
} COMMENT "Session système (DefinitionInstaller, dans la transaction d'installation, avant fn::connect_definition_register) : enregistre une opération déclarée d'un paquet ({ token, connector, version, fingerprint, operation : { id, service, effect, scopes, labels, input, http, pagination, output, errors, idempotency_header, max_pages, functions } }) : jeton conforme, forme contrôlée par le moteur de lyxal_core (CONNECT_OPERATION_DECLARATION_INVALID), schéma d'entrée vérifié par le moteur du Core, ligne connect_operation:[connecteur, version, opération] avec sa déclaration. { id (<connecteur>@<majeure>/<opération>) }";

-- ----------------------------------------------------------------------------
-- fn::connect_operation_view (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_operation_view($row: object) -> object {
    RETURN {
        id: $row.operation,
        service: $row.service,
        effect: $row.effect,
        scopes: $row.scopes,
        labels: $row.labels,
        input: $row.input,
        declaration: $row.declaration
    };
} COMMENT "Interne : vue d'une opération installée (identifiant, service, effet, portées, libellés, schéma d'entrée, déclaration)";

-- ----------------------------------------------------------------------------
-- fn::connect_operation_call (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_operation_call($definition: object, $operation: string, $continuation: bool) -> any {
    LET $row = (SELECT * FROM ONLY type::record("connect_operation", [$definition.connector, $definition.version, $operation]));
    IF $row IS NONE OR $row.declaration IS NONE { RETURN NONE; };
    LET $own = $row.declaration.functions ?? {};
    LET $prefix = "connect_op_" + $definition.connector + "_v" + <string> $definition.major + "_" + $operation;
    LET $pagination = $row.declaration.pagination;
    -- Suite par une autre opération (continue_operation) : sa déclaration, un niveau seulement
    LET $next = IF $continuation AND $pagination.style = "continue_operation" { fn::connect_operation_call($definition, $pagination.operation, false) } ELSE { NONE };
    RETURN {
        operation: $operation,
        service: $row.service,
        effect: $row.effect,
        scopes: $row.scopes,
        input_schema: $row.input,
        request_function: IF $own.request = true { $prefix + "_request" } ELSE { "connect_declared_request" },
        response_function: IF $own.response = true { $prefix + "_response" } ELSE { "connect_declared_response" },
        declaration: $row.declaration,
        idempotency_header: $row.declaration.idempotency_header,
        max_pages: $row.declaration.max_pages ?? 1,
        continuation: IF $next IS NONE { NONE } ELSE { object::remove($next, ["continuation", "input_schema"]) }
    };
} COMMENT "Interne (fn::connect_operation_prepare, fn::connect_definition_auth) : appel d'une opération de la version en service ($definition, $operation) : effet, portées, schéma d'entrée, fonctions à appeler (fonctions propres fn::connect_op_<id>_v<majeure>_<opération>_request / _response, sinon fonctions déclarées du module), déclaration, en-tête d'idempotence, plafond de pages et, si $continuation, l'opération de suite d'une pagination continue_operation (sans sa propre suite) ; NONE si l'opération n'est pas installée";

-- ----------------------------------------------------------------------------
-- fn::connect_operation_search
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_operation_search($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        tenant: { checks: [|$v: any| fn::validation_record($v, "auth_organization")] },
        query: { checks: [|$v: any| fn::validation_required_string($v, 1, 200)], required: true },
        category: { checks: [|$v: any| fn::validation_snake_case_name($v, 1, 64)] },
        connector: { checks: [|$v: any| fn::validation_snake_case_name($v, 1, 64)] },
        service: { checks: [|$v: any| fn::validation_snake_case_name($v, 1, 64)] },
        limit: { checks: [|$v: any| fn::validation_integer($v, 1, 50)], default: 20 },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::connect_invalid($params, $report.by_field); };
    LET $p = $report.value;
    LET $allowed = IF $p.tenant IS NONE { fn::connect_can({ action: "installation" }) OR fn::connect_can({ action: "catalog_read" }) } ELSE { fn::connect_can({ action: "catalog_read", tenant: $p.tenant }) };
    IF !$allowed { RETURN fn::error_result("CONNECT_PERMISSION_DENIED", $p.language, {}); };
    LET $settings = fn::connect_settings_effective({ tenant: $p.tenant });
    -- Préfiltre par catégorie : connecteurs dont le paquet la déclare
    LET $in_category = IF $p.category IS NONE { NONE } ELSE { (SELECT VALUE connector FROM connect_package WHERE $p.category IN header.categories) };
    LET $rows = (SELECT connector, major, version, operation, service, effect, scopes, labels, installed_at
        FROM connect_operation
        WHERE listed = true
            AND (search_fr @1@ $p.query OR search_en @2@ $p.query)
            AND ($p.connector IS NONE OR connector = $p.connector)
            AND ($p.service IS NONE OR service = $p.service)
            AND ($in_category IS NONE OR connector IN $in_category)
        ORDER BY connector ASC, operation ASC
        LIMIT 200);
    LET $items = array::slice(array::filter($rows, |$r| fn::connect_enabled($settings, $r.connector)), 0, $p.limit);
    RETURN fn::result_ok({ items: array::map($items, |$r| {
        operation: $r.connector + "@" + <string> $r.major + "/" + $r.operation,
        connector: $r.connector,
        major: $r.major,
        version: $r.version,
        service: $r.service,
        effect: $r.effect,
        scopes: $r.scopes,
        label: $r.labels[$p.language] ?? $r.labels.fr,
        installed: $r.installed_at IS NOT NONE
    }) });
} COMMENT "Recherche par opération ({ tenant, query (plein texte : libellés du paquet en français et en anglais, identifiants), category, connector, service (préfiltres), limit (50 au plus) }) dans les opérations des paquets enregistrés des connecteurs permis, par connecteur puis opération : { items ({ operation (<connecteur>@<majeure>/<opération>), connector, major, version, service, effect, scopes, label (dans la langue demandée), installed }) }. Droit connect.catalog.read";
