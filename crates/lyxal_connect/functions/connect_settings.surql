-- ============================================================================
-- FONCTIONS : réglages
-- MODULE    : lyxal_connect
-- ============================================================================

-- ----------------------------------------------------------------------------
-- fn::connect_hosts_rule (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_hosts_rule() -> object {
    LET $names = { pipeline: [
        { rule: "array_of_strings", options: { allow_empty: true } },
        { rule: "array_length", options: { max_length: 100 } },
        { rule: "array_unique" },
        { rule: "each", options: { pipeline: [{ rule: "hostname", options: { allow_single_label: false } }] } }
    ], default: [] };
    RETURN { pipeline: [{ rule: "is_object" }, { rule: "object", options: { schema: { fields: { exact: $names, suffixes: $names }, unknown_keys: "reject" } } }] };
} COMMENT "Interne : règle du moteur de lyxal_core pour une liste d'hôtes { exact, suffixes } (noms d'hôte en minuscules, 100 au plus par liste)";

-- ----------------------------------------------------------------------------
-- fn::connect_settings_effective (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_settings_effective($params: object) -> object {
    LET $base = (SELECT * FROM ONLY connect_settings:installation) ?? {};
    LET $own = IF $params.tenant IS NONE { {} } ELSE {
        (SELECT * FROM ONLY type::record("connect_settings", record::id($params.tenant))) ?? {}
    };
    RETURN {
        allowed_connectors: $base.allowed_connectors,
        disabled_connectors: array::union($base.disabled_connectors ?? [], $own.disabled_connectors ?? []),
        http_allowed_hosts: {
            exact: $base.http_allowed_hosts.exact ?? [],
            suffixes: $base.http_allowed_hosts.suffixes ?? []
        },
        http_denied_hosts: {
            exact: array::union($base.http_denied_hosts.exact ?? [], $own.http_denied_hosts.exact ?? []),
            suffixes: array::union($base.http_denied_hosts.suffixes ?? [], $own.http_denied_hosts.suffixes ?? [])
        },
        webhook_max_bytes: $own.webhook_max_bytes ?? $base.webhook_max_bytes ?? 262144,
        inbox_retention_days: $own.inbox_retention_days ?? $base.inbox_retention_days ?? 7,
        refresh_margin_seconds: $base.refresh_margin_seconds ?? 300,
        refresh_failure_days: $own.refresh_failure_days ?? $base.refresh_failure_days ?? 4,
        usage_retention_days: $base.usage_retention_days ?? 400,
        connection_creation: $own.connection_creation ?? $base.connection_creation ?? "members"
    };
} COMMENT "Interne : réglages effectifs ({ tenant }) : organisation, sinon installation, sinon valeurs par défaut (tous connecteurs permis, aucun hôte HTTP générique permis, webhook de 256 Kio, boîte d'arrivée 7 jours, marge de renouvellement 300 s, abandon après 4 jours d'échecs, compteurs d'utilisation gardés 400 jours, connexions créées par les membres). Les connecteurs et hôtes refusés de l'organisation s'ajoutent à ceux de l'installation";

-- ----------------------------------------------------------------------------
-- fn::connect_enabled (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_enabled($settings: object, $connector: string) -> bool {
    RETURN ($settings.allowed_connectors IS NONE OR $connector IN $settings.allowed_connectors) AND $connector NOT IN $settings.disabled_connectors;
} COMMENT "Interne : vrai si le connecteur est permis par des réglages effectifs (liste permise de l'installation, connecteurs désactivés) ; la même règle est écrite dans la condition de fn::connect_operation_search (une ligne lue par opération trouvée)";

-- ----------------------------------------------------------------------------
-- fn::connect_settings_get
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_settings_get($params: object) {
    LET $report = fn::validation_object_execute($params, {
        fields: {
            tenant: { pipeline: [{ rule: "record", options: { expected_table: "auth_organization" } }] },
            language: { pipeline: [{ rule: "language_code", options: { allow_alpha3: false } }], default: "fr" }
        },
        unknown_keys: "reject"
    }, 10);
    IF !$report.valid { RETURN fn::connect_invalid($params, $report.by_field); };
    LET $p = $report.value;
    IF !fn::connect_can({ action: "settings", tenant: $p.tenant }) AND ($p.tenant IS NONE OR !fn::connect_can({ action: "catalog_read", tenant: $p.tenant })) {
        RETURN fn::error_result("CONNECT_PERMISSION_DENIED", $p.language, {});
    };
    LET $key = IF $p.tenant IS NONE { "installation" } ELSE { record::id($p.tenant) };
    LET $own = (SELECT * OMIT id, tenant FROM ONLY type::record("connect_settings", $key)) ?? {};
    RETURN fn::result_ok({ effective: fn::connect_settings_effective({ tenant: $p.tenant }), own: $own });
} COMMENT "Réglages d'une portée ({ tenant (NONE : installation) }) : { effective (valeurs appliquées), own (valeurs propres à la portée) }. Droit connect.settings.manage ou connect.catalog.read de l'organisation ; installation : connect.installation.manage";

-- ----------------------------------------------------------------------------
-- fn::connect_settings_set
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_settings_set($params: object) {
    LET $report = fn::validation_object_execute($params, {
        fields: {
            tenant: { pipeline: [{ rule: "record", options: { expected_table: "auth_organization" } }] },
            allowed_connectors: { pipeline: [{ rule: "array_of_strings", options: { allow_empty: true } }, { rule: "array_unique" }, { rule: "each", options: { pipeline: [{ rule: "snake_case_name", options: { min_length: 1, max_length: 64 } }] } }] },
            http_allowed_hosts: fn::connect_hosts_rule(),
            http_denied_hosts: fn::connect_hosts_rule(),
            webhook_max_bytes: { pipeline: [{ rule: "integer", options: { min_value: 1024, max_value: 1048576 } }] },
            inbox_retention_days: { pipeline: [{ rule: "integer", options: { min_value: 1, max_value: 30 } }] },
            refresh_margin_seconds: { pipeline: [{ rule: "integer", options: { min_value: 30, max_value: 3600 } }] },
            refresh_failure_days: { pipeline: [{ rule: "integer", options: { min_value: 1, max_value: 30 } }] },
            usage_retention_days: { pipeline: [{ rule: "integer", options: { min_value: 30, max_value: 3650 } }] },
            connection_creation: { pipeline: [{ rule: "enum", options: { allowed: ["members", "admins"], case_sensitive: true } }] },
            language: { pipeline: [{ rule: "language_code", options: { allow_alpha3: false } }], default: "fr" }
        },
        unknown_keys: "reject"
    }, 40);
    IF !$report.valid { RETURN fn::connect_invalid($params, $report.by_field); };
    LET $p = $report.value;
    -- Réglages propres à l'installation : refusés pour une organisation
    LET $installation_only = array::filter(["allowed_connectors", "http_allowed_hosts", "refresh_margin_seconds", "usage_retention_days"], |$k| $p.tenant IS NOT NONE AND $p[$k] IS NOT NONE);
    IF array::len($installation_only) > 0 {
        RETURN fn::connect_invalid($params, object::from_entries(array::map($installation_only, |$k| [$k, ["CONNECT_INSTALLATION_ONLY"]])));
    };
    IF !fn::connect_can({ action: "settings", tenant: $p.tenant }) { RETURN fn::error_result("CONNECT_PERMISSION_DENIED", $p.language, {}); };
    LET $key = IF $p.tenant IS NONE { "installation" } ELSE { record::id($p.tenant) };
    LET $changes = object::from_entries(array::filter(object::entries(object::remove(object::remove($p, "language"), "tenant")), |$e| $e[1] IS NOT NONE));
    LET $saved = (UPSERT ONLY type::record("connect_settings", $key) MERGE object::extend($changes, { tenant: $p.tenant }));
    IF $saved == NONE { RETURN fn::error_result("CONNECT_WRITE_FORBIDDEN", $p.language, { table: "connect_settings" }); };
    RETURN fn::result_ok({ effective: fn::connect_settings_effective({ tenant: $p.tenant }), own: object::remove(object::remove($saved, "id"), "tenant") });
} COMMENT "Modifie les réglages d'une portée ({ tenant (NONE : installation), allowed_connectors, http_allowed_hosts, refresh_margin_seconds et usage_retention_days (30 à 3 650 jours) : installation seulement, http_denied_hosts ({ exact, suffixes }), webhook_max_bytes (1 024 à 1 048 576), inbox_retention_days (1 à 30), refresh_failure_days (1 à 30), connection_creation (members, admins) }) ; un champ absent est conservé. Droit connect.settings.manage ; installation : connect.installation.manage";
