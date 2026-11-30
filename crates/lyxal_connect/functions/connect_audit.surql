-- ============================================================================
-- FONCTIONS : journal chaîné
-- MODULE    : lyxal_connect
-- ============================================================================
-- Le journal est écrit par les DEFINE EVENT du module (fn::connect_audit_write), dans la
-- transaction de l'opération journalisée, et par fn::connect_definition_publish_fail pour une
-- publication refusée. Actions : définitions, applications, connexions (création, autorisation,
-- portées, partage, révocation, suppression), points d'arrivée. Jamais les appels d'opérations.

-- ----------------------------------------------------------------------------
-- fn::connect_audit_write (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_audit_write($entry: object) -> object {
    LET $scope = IF $entry.tenant IS NONE { "installation" } ELSE { <string> record::id($entry.tenant) };
    LET $head = (SELECT seq, last_hash FROM ONLY type::record("connect_audit_head", $scope));
    LET $seq = ($head.seq ?? 0) + 1;
    LET $audit_entry = fn::connect_clean({
        seq: $seq,
        action: $entry.action,
        outcome: $entry.outcome ?? "success",
        actor: $entry.actor ?? fn::connect_caller().actor,
        target: $entry.target,
        details: $entry.details ?? {},
        at: time::now()
    });
    LET $chained = fn::security_audit_entry($audit_entry, $head.last_hash);
    UPSERT type::record("connect_audit_head", $scope) SET tenant = $entry.tenant, seq = $seq, last_hash = $chained.entry_hash;
    CREATE connect_audit CONTENT {
        tenant: $entry.tenant,
        scope_key: $scope,
        seq: $seq,
        event: $audit_entry,
        previous_hash: $chained.previous_hash,
        entry_hash: $chained.entry_hash,
        created_at: $chained.created_at
    };
    RETURN $audit_entry;
} COMMENT "Interne (événements du module, refus de publication) : ajoute une entrée chaînée au journal de la portée ({ tenant, action, outcome, actor, target, details }) ; auteur de l'appelant par défaut ; jamais de secret ni de texte de connecteur";

-- ----------------------------------------------------------------------------
-- fn::connect_audit_list
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_audit_list($params: object) {
    LET $report = fn::validation_object_execute($params, {
        fields: {
            tenant: { pipeline: [{ rule: "record", options: { expected_table: "auth_organization" } }] },
            action: { pipeline: [{ rule: "optional_string", options: { max_length: 64 } }] },
            since: { pipeline: [{ rule: "datetime" }] },
            limit: { pipeline: [{ rule: "integer", options: { min_value: 1, max_value: 500 } }], default: 100 },
            start: { pipeline: [{ rule: "integer", options: { min_value: 0 } }], default: 0 },
            language: { pipeline: [{ rule: "language_code", options: { allow_alpha3: false } }], default: "fr" }
        },
        unknown_keys: "reject"
    }, 30);
    IF !$report.valid { RETURN fn::connect_invalid($params, $report.by_field); };
    LET $p = $report.value;
    IF !fn::connect_can({ action: "audit", tenant: $p.tenant }) { RETURN fn::error_result("CONNECT_PERMISSION_DENIED", $p.language, {}); };
    LET $scope = IF $p.tenant IS NONE { "installation" } ELSE { <string> record::id($p.tenant) };
    LET $all = (SELECT seq, event, entry_hash, created_at FROM connect_audit
        WHERE scope_key = $scope
            AND ($p.action IS NONE OR event.action = $p.action)
            AND ($p.since IS NONE OR created_at >= $p.since)
        ORDER BY seq DESC);
    RETURN fn::result_ok({ items: array::slice($all, $p.start, $p.start + $p.limit), total: array::len($all) });
} COMMENT "Entrées du journal d'une portée ({ tenant (NONE : installation), action, since, limit (500 au plus), start }), les plus récentes d'abord : { items, total }. Droit connect.audit.read (installation : connect.installation.manage)";

-- ----------------------------------------------------------------------------
-- fn::connect_audit_verify
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_audit_verify($params: object) {
    LET $report = fn::validation_object_execute($params, {
        fields: {
            tenant: { pipeline: [{ rule: "record", options: { expected_table: "auth_organization" } }] },
            from_seq: { pipeline: [{ rule: "integer", options: { min_value: 1 } }], default: 1 },
            limit: { pipeline: [{ rule: "integer", options: { min_value: 1, max_value: 10000 } }], default: 1000 },
            language: { pipeline: [{ rule: "language_code", options: { allow_alpha3: false } }], default: "fr" }
        },
        unknown_keys: "reject"
    }, 20);
    IF !$report.valid { RETURN fn::connect_invalid($params, $report.by_field); };
    LET $p = $report.value;
    IF !fn::connect_can({ action: "audit", tenant: $p.tenant }) { RETURN fn::error_result("CONNECT_PERMISSION_DENIED", $p.language, {}); };
    LET $scope = IF $p.tenant IS NONE { "installation" } ELSE { <string> record::id($p.tenant) };
    -- L'entrée qui précède la plage sert d'ancre au lien de la première entrée vérifiée
    LET $first = IF $p.from_seq > 1 { $p.from_seq - 1 } ELSE { 1 };
    LET $entries = (SELECT seq, event, previous_hash, entry_hash FROM connect_audit
        WHERE scope_key = $scope AND seq >= $first ORDER BY seq ASC LIMIT $p.limit + 1);
    LET $head = (SELECT seq, last_hash FROM ONLY type::record("connect_audit_head", $scope));
    LET $results = fn::security_audit_verify($entries).results;
    LET $broken = array::filter(array::map($results, |$r| {
        seq: $entries[$r.index].seq,
        ok: (($r.index = 0 AND $p.from_seq > 1) OR ($r.valid_hash AND $r.valid_previous))
            AND $entries[$r.index].seq = $first + $r.index
            AND $entries[$r.index].event.seq = $entries[$r.index].seq
    }), |$r| !$r.ok);
    LET $last = $entries[array::len($entries) - 1];
    LET $complete = array::len($entries) <= $p.limit;
    LET $tail_ok = $head IS NOT NONE AND $head.seq = $last.seq AND $head.last_hash = $last.entry_hash;
    LET $head_ok = (array::len($entries) = 0 AND $head IS NONE) OR (array::len($entries) > 0 AND (!$complete OR $tail_ok));
    RETURN fn::result_ok({
        valid: array::len($broken) = 0 AND $head_ok,
        checked: array::len($entries),
        broken_at: $broken[0].seq,
        head_matches: $head_ok,
        complete: $complete
    });
} COMMENT "Vérifie la chaîne du journal d'une portée ({ tenant, from_seq, limit (10 000 au plus) }) par fn::security_audit_verify : empreintes, liens, rangs contigus et accord avec la tête de chaîne. { valid, checked, broken_at, head_matches, complete }. Droit connect.audit.read";
