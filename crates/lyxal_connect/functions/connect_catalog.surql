-- ============================================================================
-- FONCTIONS : annonce et avancement du catalogue de la release
-- MODULE    : lyxal_connect
-- ============================================================================
-- Le hook install annonce les paquets embarqués (identifiant et empreinte de la liasse) et lance
-- la tâche connect.catalog_install ; elle enregistre les paquets en attente un par un
-- (fn::connect_package_register, qui solde l'annonce dans sa transaction). Un paquet refusé est
-- noté (fn::connect_catalog_refuse) et n'arrête ni les autres ni l'hôte. Un paquet déjà enregistré
-- avec la même empreinte de liasse n'est pas repris.

-- ----------------------------------------------------------------------------
-- fn::connect_catalog_progress (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_catalog_progress() -> option<object> {
    LET $catalog = (SELECT * FROM ONLY connect_catalog:current);
    IF $catalog IS NONE { RETURN NONE; };
    -- Lignes non enregistrées seulement : aucune ligne lue une fois le catalogue complet
    LET $pending = count(SELECT id FROM connect_catalog_entry WHERE state = "pending");
    LET $refused = count(SELECT id FROM connect_catalog_entry WHERE state = "refused");
    RETURN {
        state: IF $pending > 0 { "registering" } ELSE IF $refused > 0 { "failed" } ELSE { "ready" },
        registered: $catalog.total - $pending - $refused,
        refused: $refused,
        total: $catalog.total
    };
} COMMENT "Interne (fn::connect_package_list, fn::connect_operation_search, fn::connect_health, fn::connect_catalog_status) : avancement du catalogue de la release : { state : registering (paquets en attente), ready (tous enregistrés), failed (aucun en attente, un refusé au moins), registered, refused, total } ; NONE si aucune release n'a été annoncée";

-- ----------------------------------------------------------------------------
-- fn::connect_catalog_announce
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_catalog_announce($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        packages: { checks: [|$v: any| fn::validation_array_length($v, 0, 2000), |$v: any| fn::validation_array_objects($v, false)], required: true },
        reduced: { checks: [|$v: any| fn::validation_boolean($v)], default: false },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::connect_invalid($params, $report.by_field); };
    LET $p = $report.value;
    LET $form = fn::validation_fields_execute({ connector: $p.packages.connector, digest: $p.packages.digest }, {
        connector: { checks: [|$v: any| array::map($v, |$x| fn::validation_snake_case_name($x, 1, 64)), |$v: any| fn::validation_array_unique($v)], required: true },
        digest: { checks: [|$v: any| array::map($v, |$x| fn::validation_hexadecimal($x, 64, 64, false))], required: true }
    }, "reject");
    IF !$form.valid { RETURN fn::connect_invalid($params, $form.by_field); };
    IF !fn::connect_caller().system { RETURN fn::error_result("CONNECT_PERMISSION_DENIED", $p.language, {}); };
    -- Déjà enregistrés avec la même liasse : gardés ; tout le reste est à enregistrer (un refus
    -- d'une release précédente est repris)
    LET $kept = array::map((SELECT connector, digest FROM connect_catalog_entry WHERE state = "registered"), |$e| $e.connector + ":" + $e.digest);
    LET $pending = $p.packages[WHERE (connector + ":" + digest) NOT IN $kept];
    LET $settled = array::complement($p.packages.connector, $pending.connector);
    DELETE connect_catalog_entry WHERE connector NOT IN $settled;
    LET $rows = array::map($pending, |$e| { id: type::record("connect_catalog_entry", $e.connector), connector: $e.connector, digest: $e.digest, state: "pending" });
    LET $inserted = IF array::len($rows) = 0 { [] } ELSE { (INSERT INTO connect_catalog_entry $rows RETURN id) };
    IF array::len($inserted) != array::len($rows) { THROW "CONNECT_WRITE_FORBIDDEN"; };
    LET $catalog = (UPSERT ONLY connect_catalog:current CONTENT { total: array::len($p.packages), reduced: $p.reduced, announced_at: time::now() } RETURN AFTER);
    IF $catalog == NONE { THROW "CONNECT_WRITE_FORBIDDEN"; };
    -- Lancement dans la même transaction : jamais d'annonce sans tâche
    IF array::len($rows) > 0 {
        LET $run = fn::scheduler_run_enqueue({ task: "connect.catalog_install", unique_key: "connect.catalog_install" });
        IF !$run.ok { THROW $run.error.code; };
    };
    RETURN fn::result_ok(fn::connect_catalog_progress());
} COMMENT "Session système (hook install) : annonce les paquets de la release ({ packages : [{ connector, digest (empreinte SHA-256 de la liasse) }] (2 000 au plus), reduced (catalogue réduit par connect.packages, essais) }) : ceux qui ne sont pas déjà enregistrés avec cette liasse passent en attente, ceux qui ne sont plus dans la release quittent l'annonce (leur paquet reste au catalogue), et la tâche connect.catalog_install est lancée dans la même transaction s'il en reste. Rejouable. { state, registered, refused, total }";

-- ----------------------------------------------------------------------------
-- fn::connect_catalog_status
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_catalog_status($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::connect_invalid($params, $report.by_field); };
    LET $p = $report.value;
    IF !fn::connect_can({ action: "installation" }) AND !fn::connect_can({ action: "worker" }) { RETURN fn::error_result("CONNECT_PERMISSION_DENIED", $p.language, {}); };
    LET $catalog = (SELECT * FROM ONLY connect_catalog:current);
    RETURN fn::result_ok({
        progress: fn::connect_catalog_progress(),
        reduced: $catalog.reduced ?? false,
        announced_at: $catalog.announced_at,
        pending: (SELECT connector, digest FROM connect_catalog_entry WHERE state = "pending" ORDER BY connector),
        refused: (SELECT connector, code FROM connect_catalog_entry WHERE state = "refused" ORDER BY connector)
    });
} COMMENT "Session système, connect.worker ou connect.installation.manage : état du catalogue de la release ({}) : { progress ({ state, registered, refused, total }, NONE si rien n'a été annoncé), reduced, announced_at, pending ([{ connector, digest }] à enregistrer), refused ([{ connector, code }]) }";

-- ----------------------------------------------------------------------------
-- fn::connect_catalog_refuse
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_catalog_refuse($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        connector: { checks: [|$v: any| fn::validation_snake_case_name($v, 1, 64)], required: true },
        digest: { checks: [|$v: any| fn::validation_hexadecimal($v, 64, 64, false)], required: true },
        code: { checks: [|$v: any| fn::validation_required_string($v, 1, 128)], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::connect_invalid($params, $report.by_field); };
    LET $p = $report.value;
    IF !fn::connect_caller().system { RETURN fn::error_result("CONNECT_PERMISSION_DENIED", $p.language, {}); };
    LET $noted = (UPDATE type::record("connect_catalog_entry", $p.connector) SET state = "refused", code = $p.code, settled_at = time::now()
        WHERE digest = $p.digest AND state = "pending" RETURN AFTER);
    IF array::len($noted) = 0 { RETURN fn::result_ok({ connector: $p.connector, noted: false }); };
    fn::connect_audit_write({
        tenant: NONE,
        action: "package.refuse",
        outcome: "failure",
        actor: "system",
        target: $p.connector,
        details: { code: $p.code }
    });
    RETURN fn::result_ok({ connector: $p.connector, noted: true });
} COMMENT "Session système (enregistrement du catalogue) : note un paquet annoncé que l'enregistrement refuse ({ connector, digest (de la liasse), code }) : il sort de l'attente, l'état du catalogue passe à failed une fois les autres enregistrés, et la release suivante le reprend. Sans effet (noted : faux) si l'annonce porte une autre liasse ou n'attend plus ce paquet. Journal package.refuse. { connector, noted }";

-- ----------------------------------------------------------------------------
-- fn::connect_catalog_settle (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_catalog_settle($entry: option<object>) -> bool {
    IF $entry IS NONE OR $entry.state = "registered" { RETURN false; };
    LET $settled = (UPDATE ONLY $entry.id SET state = "registered", code = NONE, settled_at = time::now() RETURN AFTER);
    IF $settled == NONE { THROW "CONNECT_WRITE_FORBIDDEN"; };
    RETURN true;
} COMMENT "Interne (fn::connect_package_register, dans sa transaction) : solde l'annonce d'un paquet ($entry : sa ligne connect_catalog_entry, NONE si non annoncé) ; vrai si elle était en attente ou refusée";
