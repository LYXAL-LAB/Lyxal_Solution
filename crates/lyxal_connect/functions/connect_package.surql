-- ============================================================================
-- FONCTIONS : catalogue publié (paquets) et opérations
-- MODULE    : lyxal_connect
-- ============================================================================
-- Catalogue publié, installation à l'activation (décision L36) : la tâche connect.catalog_install
-- enregistre chaque paquet annoncé par la release (connect_catalog.surql,
-- fn::connect_package_register, session système), sans DEFINE FUNCTION ni
-- contrôle complet ; le paquet n'est contrôlé et installé (DefinitionInstaller, Rust) qu'au
-- premier usage dans la base : connexion créée, connecteur réactivé, ou tâche
-- connect.catalog_install pour une nouvelle empreinte d'un paquet déjà installé. Les opérations
-- sont cherchables dès l'enregistrement (fn::connect_operation_search, décision L38) ; leur
-- déclaration est écrite à l'installation (fn::connect_operations_register, décision L37).
--
-- Écriture en masse (A1 bis) : une instruction INSERT par paquet, à l'enregistrement comme à
-- l'installation ; contrôle par le moteur de lyxal_core une fois par paquet (colonnes des
-- opérations, définitions distinctes des champs d'entrée). Les fermetures ne lisent que des
-- variables courtes : une fermeture recopie son contexte à chaque appel (mesuré : 6,2 s pour
-- 1 500 appels qui lisent le paramètre du paquet, 0,23 s sans).

-- ----------------------------------------------------------------------------
-- fn::connect_operation_search_text (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_operation_search_text($connector: string, $operation: object) -> string {
    RETURN array::join([
        $operation.labels.fr ?? "",
        $operation.labels.en ?? "",
        string::replace($operation.id, "_", " "),
        string::replace($connector, "_", " "),
        string::replace($operation.service ?? "", "_", " ")
    ], " ");
} COMMENT "Interne : texte de recherche d'une opération, français et anglais réunis (libellés du paquet, identifiant, connecteur et service, mots séparés ; analyseur connect_search)";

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
        digest: { checks: [|$v: any| fn::validation_hexadecimal($v, 64, 64, false)] },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::connect_invalid($params, $report.by_field); };
    LET $p = $report.value;
    IF !fn::connect_caller().system { RETURN fn::error_result("CONNECT_PERMISSION_DENIED", $p.language, {}); };
    LET $major = <int> string::split($p.version, ".")[0];
    -- Paquet embarqué : l'annonce de la release fait foi ; un binaire qui porte une autre liasse
    -- (ancien nœud encore en marche) n'écrit rien
    LET $entry = IF $p.digest IS NONE { NONE } ELSE { (SELECT * FROM ONLY type::record("connect_catalog_entry", $p.connector)) };
    IF $entry IS NOT NONE AND $entry.digest != $p.digest {
        RETURN fn::result_ok({ connector: $p.connector, major: $major, version: $p.version, fingerprint: $p.fingerprint, action: "not_announced" });
    };
    LET $key = type::record("connect_package", [$p.connector, $major]);
    LET $row = (SELECT version, fingerprint FROM ONLY $key);
    IF $row IS NOT NONE {
        LET $order = fn::utils_compare_versions($p.version, $row.version);
        IF $order = 0 AND $row.fingerprint = $p.fingerprint {
            fn::connect_catalog_settle($entry);
            RETURN fn::result_ok({ connector: $p.connector, major: $major, version: $p.version, fingerprint: $p.fingerprint, action: "unchanged" });
        };
        IF $order = 0 { RETURN fn::error_result("CONNECT_DEFINITION_CHECKSUM_MISMATCH", $p.language, { connector: $p.connector, version: $p.version }); };
        IF $order < 0 {
            fn::connect_catalog_settle($entry);
            RETURN fn::result_ok({ connector: $p.connector, major: $major, version: $row.version, fingerprint: $row.fingerprint, action: "keep_newer" });
        };
    };
    -- Même numéro déjà installé avec une autre empreinte : refusé (les numéros ne reculent jamais)
    LET $installed = (SELECT VALUE fingerprint FROM ONLY type::record("connect_definition", [$p.connector, $p.version]));
    IF $installed IS NOT NONE AND $installed != $p.fingerprint {
        RETURN fn::error_result("CONNECT_DEFINITION_CHECKSUM_MISMATCH", $p.language, { connector: $p.connector, version: $p.version });
    };
    -- Variables courtes lues par les fermetures (une fermeture recopie son contexte à chaque appel)
    LET $connector = $p.connector;
    LET $version = $p.version;
    LET $operations = $p.operations;
    LET $per_service = $operations.service;
    LET $services = array::map($p.header.services ?? [], |$s| { id: $s.id, labels: $s.labels, operations: array::len($per_service[WHERE $this = $s.id]) });
    LET $search = fn::connect_definition_search($connector, $p.header);
    -- Opérations : celles d'une version jamais installée retirées, celles d'une version installée
    -- plus montrées (la version en service s'exécute jusqu'à son remplacement)
    DELETE connect_operation:[$connector, NONE]..[$connector, ..] WHERE major = $major AND version != $version AND installed_at IS NONE;
    UPDATE connect_operation:[$connector, NONE]..[$connector, ..] SET listed = false WHERE major = $major AND version != $version AND listed = true;
    -- Une instruction INSERT pour tout le paquet ; une ligne déjà là (version publiée à chaud,
    -- installée avant d'être enregistrée) a le même contenu : même numéro, même empreinte
    LET $rows = array::map($operations, |$o| {
        id: type::record("connect_operation", [$connector, $version, $o.id]),
        connector: $connector,
        major: $major,
        version: $version,
        operation: $o.id,
        service: $o.service,
        effect: $o.effect,
        scopes: $o.scopes ?? [],
        labels: $o.labels,
        listed: true,
        search: fn::connect_operation_search_text($connector, $o)
    });
    LET $inserted = (INSERT INTO connect_operation $rows ON DUPLICATE KEY UPDATE listed = true RETURN id);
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
        search: $search,
        registered_at: time::now()
    } RETURN AFTER);
    IF $saved == NONE { RETURN fn::error_result("CONNECT_WRITE_FORBIDDEN", $p.language, { table: "connect_package" }); };
    fn::connect_catalog_settle($entry);
    fn::connect_audit_write({
        tenant: NONE,
        action: "package.register",
        outcome: "success",
        actor: $p.actor ?? "system",
        target: $p.connector + "@" + $p.version,
        details: { fingerprint: $p.fingerprint, origin: $p.origin, operations: array::len($p.operations), previous_version: $row.version }
    });
    RETURN fn::result_ok({ connector: $p.connector, major: $major, version: $p.version, fingerprint: $p.fingerprint, action: "registered", previous_version: $row.version });
} COMMENT "Session système (enregistrement à la release, PackageRegistry ; publication à chaud) : enregistre un paquet contrôlé par Rust ({ connector, version, fingerprint, header (connector.json), operations (résumés { id, service, effect, scopes, labels }), bundle (liasse, Base64), origin : release ou publication, actor, digest (empreinte de la liasse d'un paquet embarqué) }) sans rien installer : action registered (ligne connect_package:[connecteur, majeure], opérations cherchables, celles d'une version précédente jamais installée retirées), unchanged (même version, même empreinte), keep_newer (paquet plus récent gardé), not_announced (la release annoncée porte une autre liasse de ce connecteur : rien n'est écrit) ; l'annonce de la release est soldée dans la même transaction ; même numéro et autre empreinte : CONNECT_DEFINITION_CHECKSUM_MISMATCH. Journal package.register. { connector, major, version, fingerprint, action, previous_version }";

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
    LET $entry = (SELECT state, code FROM ONLY type::record("connect_catalog_entry", $p.connector));
    IF $row IS NONE AND $entry.state = "pending" { RETURN fn::error_result("CONNECT_CATALOG_REGISTERING", $p.language, { connector: $p.connector, major: $p.major }); };
    IF $row IS NONE { RETURN fn::error_result("CONNECT_PACKAGE_NOT_FOUND", $p.language, { connector: $p.connector, major: $p.major, refused: $entry.code }); };
    LET $current = fn::connect_definition_current($row.connector, $row.major);
    RETURN fn::result_ok({
        connector: $row.connector,
        major: $row.major,
        version: $row.version,
        fingerprint: $row.fingerprint,
        origin: $row.origin,
        author: $row.author,
        bundle: $row.bundle,
        pending: $entry.state = "pending",
        installed: IF $current IS NONE { NONE } ELSE { { version: $current.version, fingerprint: $current.fingerprint } }
    });
} COMMENT "Session système, connect.worker ou connect.installation.manage (installation d'un paquet, DefinitionInstaller) : paquet enregistré ({ connector, major (le plus haut si absent) }) avec sa liasse : { connector, major, version, fingerprint, origin, author, bundle, pending (vrai : la release annonce une nouvelle liasse, pas encore enregistrée), installed ({ version, fingerprint } en service, NONE si aucune) }. CONNECT_CATALOG_REGISTERING (paquet de la release, enregistrement en cours), CONNECT_PACKAGE_NOT_FOUND";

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
        (SELECT * OMIT bundle, header.auth, search FROM connect_package
            WHERE ($p.category IS NONE OR $p.category IN header.categories)
            ORDER BY connector ASC, major DESC)
    } ELSE {
        (SELECT * OMIT bundle, header.auth, search FROM connect_package
            WHERE search @1@ $p.query
                AND ($p.category IS NONE OR $p.category IN header.categories)
            ORDER BY connector ASC, major DESC)
    };
    LET $items = array::filter(array::map(
        array::filter($rows, |$r| fn::connect_enabled($settings, $r.connector)),
        |$r| fn::connect_package_summary($r)
    ), |$i| $p.installed IS NONE OR ($i.install_state != "none") = $p.installed);
    LET $page = fn::utils_collection_paginate($items, $p.cursor, $p.limit);
    RETURN fn::result_ok({ items: $page.items, total: $page.total, next: IF $p.cursor < $page.page_count { $p.cursor + 1 } ELSE { NONE }, catalog: fn::connect_catalog_progress() });
} COMMENT "Catalogue publié ({ tenant, category, query (recherche plein texte dans les identifiants, les libellés traduits du connecteur et de ses catégories et les libellés des services), installed (vrai : paquets installés ; faux : jamais installés), cursor (numéro de page, 1 par défaut), limit (500 au plus) }) : paquets enregistrés des connecteurs permis pour la portée, par identifiant puis majeure décroissante : { items ({ connector, major, version, fingerprint, origin, labels, categories, stability, services, operation_count, install_state : none, current ou stale (version en service d'une autre empreinte), installed_version }), total, next (page suivante, NONE sur la dernière), catalog ({ state : registering (paquets de la release encore en cours d'enregistrement), ready ou failed, registered, refused, total } ; NONE sans release annoncée) }. Droit connect.catalog.read (installation : connect.installation.manage)";

-- ----------------------------------------------------------------------------
-- fn::connect_operations_register
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_operations_register($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        token: { checks: [|$v: any| fn::validation_record($v, "connect_publication")], required: true },
        connector: { checks: [|$v: any| fn::validation_snake_case_name($v, 1, 64)], required: true },
        version: { checks: [|$v: any| fn::validation_regex($v, "^[0-9]{1,6}\\.[0-9]{1,6}\\.[0-9]{1,6}$")], required: true },
        fingerprint: { checks: [|$v: any| fn::validation_hexadecimal($v, 64, 64, false)], required: true },
        operations: { checks: [|$v: any| fn::validation_array_length($v, 0, 3000), |$v: any| fn::validation_array_objects($v, false)], default: [] },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::connect_invalid($params, $report.by_field); };
    LET $p = $report.value;
    IF !fn::connect_caller().system { RETURN fn::error_result("CONNECT_PERMISSION_DENIED", $p.language, {}); };
    LET $ticket = fn::connect_publication_ticket($p.token, $p.connector, $p.version, $p.fingerprint);
    IF $ticket.code IS NOT NONE { RETURN fn::error_result($ticket.code, $p.language, { connector: $p.connector, version: $p.version }); };
    -- Variables courtes lues par les fermetures (une fermeture recopie son contexte à chaque appel)
    LET $connector = $p.connector;
    LET $version = $p.version;
    LET $major = <int> string::split($version, ".")[0];
    -- Lire une variable la recopie : le tableau des opérations (jusqu'à 16 Mio) est lu le moins
    -- possible ; une vue sans les schémas d'entrée sert aux colonnes
    LET $operations = $p.operations;
    LET $view = array::map($operations, |$o| object::remove($o, "input"));
    LET $inputs = ($operations.input)[WHERE $this IS NOT NONE];
    LET $fields = ($inputs.fields)[WHERE $this IS NOT NONE];
    -- Forme des déclarations par le moteur de lyxal_core, une fois pour tout le paquet, colonne par
    -- colonne (la cohérence fine est contrôlée en Rust par ConnectorPackage::check) ; une colonne
    -- facultative ne porte que les valeurs données. Les schémas d'entrée, volumineux, sont
    -- contrôlés par les primitives, hors du rapport (mesuré : 13 s dans le rapport pour un paquet
    -- de 16 Mio, 2,5 s hors du rapport)
    LET $names = |$v: any| array::map($v, |$x| fn::validation_snake_case_name($x, 1, 64));
    LET $objects = |$v: any| fn::validation_array_objects($v, true);
    LET $form = fn::validation_fields_execute({
        id: $view.id,
        service: array::distinct($view.service),
        effect: array::distinct($view.effect),
        scopes: ($view.scopes)[WHERE $this IS NOT NONE],
        scopes_any: ($view.scopes_any)[WHERE $this IS NOT NONE],
        labels: $view.labels,
        unknown_keys: array::distinct(($inputs.unknown_keys)[WHERE $this IS NOT NONE]),
        http: ($view.http)[WHERE $this IS NOT NONE],
        pagination: ($view.pagination)[WHERE $this IS NOT NONE],
        output: ($view.output)[WHERE $this IS NOT NONE],
        output_format: array::distinct(($view.output.format)[WHERE $this IS NOT NONE]),
        errors: ($view.errors)[WHERE $this IS NOT NONE],
        functions: ($view.functions)[WHERE $this IS NOT NONE],
        requires: ($inputs.requires)[WHERE $this IS NOT NONE],
        zoned: ($inputs.zoned)[WHERE $this IS NOT NONE],
        idempotency_header: ($view.idempotency_header)[WHERE $this IS NOT NONE],
        max_pages: ($view.max_pages)[WHERE $this IS NOT NONE]
    }, {
        id: { checks: [$names, |$v: any| fn::validation_array_unique($v)], required: true },
        service: { checks: [$names], required: true },
        effect: { checks: [|$v: any| array::map($v, |$x| fn::validation_enum($x, ["read", "write"], true))], required: true },
        scopes: { checks: [|$v: any| array::map($v, |$x| fn::validation_array_length($x, 0, 50))] },
        scopes_any: { checks: [|$v: any| array::map($v, |$x| fn::validation_array_length($x, 1, 50))] },
        labels: { checks: [|$v: any| fn::validation_array_objects($v, false)], required: true },
        unknown_keys: { checks: [|$v: any| array::map($v, |$x| fn::validation_enum($x, ["reject", "strip", "keep"], true))] },
        requires: { checks: [$objects] },
        zoned: { checks: [$objects] },
        http: { checks: [$objects] },
        pagination: { checks: [$objects] },
        output: { checks: [$objects] },
        output_format: { checks: [|$v: any| array::map($v, |$x| fn::validation_enum($x, ["text", "binary", "any", "raw", "multipart"], true))] },
        errors: { checks: [$objects] },
        functions: { checks: [$objects] },
        idempotency_header: { checks: [|$v: any| array::map($v, |$x| fn::validation_regex($x, "^[a-z0-9][a-z0-9-]{0,63}$"))] },
        max_pages: { checks: [|$v: any| array::map($v, |$x| fn::validation_integer($x, 1, 100))] }
    }, "reject");
    -- Page suivante posée dans le corps, rang rendu par le service, départage : mêmes règles que
    -- ConnectorPackage::check, pour les seules opérations qui s'en servent
    LET $paged = array::filter($view, |$o| type::is_object($o.pagination) AND ($o.pagination.tie IS NOT NONE OR $o.pagination.increasing = true OR $o.pagination.field IS NOT NONE));
    LET $misplaced = array::map(array::filter($paged, |$o| !fn::connect_declared_page_valid($o)), |$o| $o.id);
    LET $schemas = fn::validation_array_objects($inputs, true);
    LET $schema_fields = fn::validation_array_objects($fields, true);
    IF !$form.valid OR !$schemas.valid OR !$schema_fields.valid OR array::len($misplaced) > 0 {
        RETURN fn::error_result("CONNECT_OPERATION_DECLARATION_INVALID", $p.language, { connector: $connector, version: $version, fields: object::extend($form.by_field, object::extend(
            object::extend(IF array::is_empty($misplaced) { {} } ELSE { { "pagination.field": $misplaced } }, IF $schemas.valid { {} } ELSE { { input: [$schemas.code] } }),
            IF $schema_fields.valid { {} } ELSE { { "input.fields": [$schema_fields.code] } }
        )) });
    };
    -- Schémas d'entrée : chaque définition de champ distincte du paquet est vérifiée une fois par le
    -- moteur de lyxal_core, 25 par appel ; un schéma invalide est refusé par lyxal_core
    -- (CORE_INVALID_ARGUMENT ou CORE_UNSUPPORTED_OPTION, transaction d'installation annulée)
    LET $definitions = array::distinct(array::flatten(array::map($fields, |$schema| object::values($schema))));
    FOR $batch IN 0..((array::len($definitions) + 24) / 25) {
        LET $part = array::slice($definitions, $batch * 25, ($batch + 1) * 25);
        fn::validation_object_execute({}, { fields: object::from_entries(array::map($part, |$definition, $index| ["d" + <string> $index, $definition])), unknown_keys: "reject" }, 100);
    };
    -- Une instruction INSERT pour tout le paquet : les lignes enregistrées au catalogue reçoivent
    -- leur déclaration (même numéro, même empreinte : même contenu), les autres sont créées (paquet
    -- publié à chaud, enregistré après son installation)
    LET $now = time::now();
    LET $rows = array::map($operations, |$o| {
        id: type::record("connect_operation", [$connector, $version, $o.id]),
        connector: $connector,
        major: $major,
        version: $version,
        operation: $o.id,
        service: $o.service,
        effect: $o.effect,
        scopes: $o.scopes ?? [],
        labels: $o.labels,
        listed: false,
        search: fn::connect_operation_search_text($connector, $o),
        input: $o.input ?? { fields: {}, unknown_keys: "reject" },
        declaration: fn::connect_declared_compact({
            scopes_any: $o.scopes_any,
            http: $o.http,
            pagination: $o.pagination,
            output: $o.output,
            errors: $o.errors,
            functions: $o.functions ?? {},
            idempotency_header: $o.idempotency_header,
            max_pages: $o.max_pages
        }),
        installed_at: $now
    });
    LET $inserted = (INSERT INTO connect_operation $rows ON DUPLICATE KEY UPDATE input = $input.input, declaration = $input.declaration, installed_at = $input.installed_at RETURN id);
    IF array::len($inserted) != array::len($rows) { RETURN fn::error_result("CONNECT_WRITE_FORBIDDEN", $p.language, { table: "connect_operation" }); };
    RETURN fn::result_ok({ connector: $connector, version: $version, operations: array::len($rows) });
} COMMENT "Session système (DefinitionInstaller, dans la transaction d'installation, avant fn::connect_definition_register) : enregistre les opérations déclarées d'un paquet ({ token, connector, version, fingerprint, operations (3 000 au plus) : [{ id, service, effect, scopes, scopes_any, labels, input, http, pagination, output, errors, idempotency_header, max_pages, functions }] }) : jeton conforme ; forme contrôlée par le moteur de lyxal_core une fois pour le paquet, colonne par colonne (CONNECT_OPERATION_DECLARATION_INVALID) ; schémas d'entrée vérifiés par le moteur du Core, chaque définition de champ distincte une fois ; une instruction INSERT des lignes connect_operation:[connecteur, version, opération] avec leur déclaration (listed inchangé pour une ligne déjà enregistrée). { connector, version, operations (nombre) }";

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
    -- Un seul index plein texte (français et anglais réunis). Les connecteurs non permis sont
    -- écartés avant la limite (ils ne masquent pas les autres). Tri par pertinence (BM25) des
    -- 500 premières opérations trouvées : la lecture de l'index s'arrête là (un mot présent
    -- dans 51 000 opérations : 25 ms, contre 1,1 s pour les classer toutes) ; partial dit qu'il y
    -- en avait plus. search::score exige une variable simple dans la condition @1@ (3.3.4 :
    -- $p.query y est refusé, « no MATCHES clause found »). Connecteurs permis : règle de
    -- fn::connect_enabled écrite dans la condition (un appel de fonction par ligne lue : 70 ms de
    -- plus pour 1 000 lignes) ; filtres lus dans des variables simples
    LET $query = $p.query;
    LET $allowed = $settings.allowed_connectors;
    LET $disabled = $settings.disabled_connectors;
    LET $only_connector = $p.connector;
    LET $only_service = $p.service;
    LET $found = (SELECT connector, major, version, operation, service, effect, scopes, labels, installed_at, search::score(1) AS score
        FROM connect_operation
        WHERE search @1@ $query
            AND listed = true
            AND ($only_connector IS NONE OR connector = $only_connector)
            AND ($only_service IS NONE OR service = $only_service)
            AND ($in_category IS NONE OR connector IN $in_category)
            AND ($allowed IS NONE OR connector IN $allowed)
            AND connector NOT IN $disabled
        LIMIT 501);
    LET $rows = (SELECT * FROM array::slice($found, 0, 500) ORDER BY score DESC, connector ASC, operation ASC LIMIT $p.limit);
    RETURN fn::result_ok({ items: array::map($rows, |$r| {
        operation: $r.connector + "@" + <string> $r.major + "/" + $r.operation,
        connector: $r.connector,
        major: $r.major,
        version: $r.version,
        service: $r.service,
        effect: $r.effect,
        scopes: $r.scopes,
        label: $r.labels[$p.language] ?? $r.labels.fr,
        installed: $r.installed_at IS NOT NONE
    }), partial: array::len($found) > 500, catalog: fn::connect_catalog_progress() });
} COMMENT "Recherche par opération ({ tenant, query (plein texte : libellés du paquet en français et en anglais, identifiants), category, connector, service (préfiltres), limit (50 au plus) }) dans les opérations des paquets enregistrés des connecteurs permis, par pertinence (BM25, parmi les 500 premières trouvées) puis connecteur et opération : { items ({ operation (<connecteur>@<majeure>/<opération>), connector, major, version, service, effect, scopes, label (dans la langue demandée), installed }), partial (plus de 500 opérations trouvées : affiner la requête ou préfiltrer), catalog (avancement du catalogue, comme fn::connect_package_list : une recherche est incomplète tant que state est registering) }. Droit connect.catalog.read";
