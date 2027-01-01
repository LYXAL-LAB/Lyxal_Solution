-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- FONCTIONS : clés des textes après une rotation de la clé « fichiers »
-- MODULE    : lyxal_calendar
-- ============================================================================
-- Seule l'enveloppe change : ni le texte chiffré, ni le numéro de l'objet, ni son ETag.

DEFINE FUNCTION OVERWRITE fn::calendar_sealed_check($v: any) -> object {
    LET $table = string::split(<string> $v, ":")[0];
    RETURN fn::validation_record($v, IF $table IN ["calendar_inbox", "calendar_message", "calendar_personal", "calendar_announced"] { $table } ELSE { "calendar_object" });
} COMMENT "Interne : contrôle de l'identifiant d'un texte scellé : objet, version envoyée gardée, valeurs personnelles, message d'invitation ou réglages d'une boîte d'arrivée";

DEFINE FUNCTION OVERWRITE fn::calendar_key_rows($table: string, $tenant: record<auth_organization>, $key_id: string, $after: any, $limit: int) -> array {
    -- L'ordre des tables, puis des identifiants : un texte rescellé quitte la liste sans décaler les suivants
    LET $order = ["calendar_inbox", "calendar_message", "calendar_personal", "calendar_announced", "calendar_body"];
    LET $last = IF $after IS NONE { NONE } ELSE IF record::tb($after) = "calendar_object" { type::record("calendar_body", record::id($after)) } ELSE { $after };
    LET $rank = IF $last IS NONE { 0 } ELSE { array::find_index($order, record::tb($last)) };
    IF $limit <= 0 OR array::find_index($order, $table) < $rank { RETURN []; };
    LET $from = IF $last IS NOT NONE AND record::tb($last) = $table { $last } ELSE { NONE };
    LET $rows = (SELECT id, sealed_key FROM type::table($table) WHERE tenant = $tenant AND key_id = $key_id AND ($from IS NONE OR id > $from) ORDER BY id LIMIT $limit);
    RETURN $rows.map(|$row| { record: IF $table = "calendar_body" { type::record("calendar_object", record::id($row.id)) } ELSE { $row.id }, sealed_key: $row.sealed_key });
} COMMENT "Interne : enveloppes d'une table de textes ($table) scellées par une clé, après le dernier record lu ($after, de cette table ou d'une autre), $limit au plus : [{ record, sealed_key }]";

DEFINE FUNCTION OVERWRITE fn::calendar_key_reseal_list($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        tenant: { checks: [|$v: any| fn::validation_record($v, "auth_organization")], required: true },
        key_id: { checks: [|$v: any| fn::validation_required_string($v, 1, 128)], required: true },
        retired_at: { checks: [|$v: any| fn::validation_datetime($v, NONE, NONE)], required: true },
        after: { checks: [|$v: any| fn::calendar_sealed_check($v)] },
        limit: { checks: [|$v: any| fn::validation_integer($v, 1, 1000)], default: 100 },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::error_result("CALENDAR_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field }); };
    LET $p = $report.value;
    IF !fn::calendar_can({ action: "worker" }) { RETURN fn::error_result("CALENDAR_PERMISSION_DENIED", $p.language, {}); };
    LET $tenant = $p.tenant;
    LET $key_id = $p.key_id;
    LET $last = $p.after;
    LET $boxes = fn::calendar_key_rows("calendar_inbox", $tenant, $key_id, $last, $p.limit);
    LET $messages = fn::calendar_key_rows("calendar_message", $tenant, $key_id, $last, $p.limit - array::len($boxes));
    LET $some = array::concat($boxes, $messages);
    LET $personal = fn::calendar_key_rows("calendar_personal", $tenant, $key_id, $last, $p.limit - array::len($some));
    LET $more = array::concat($some, $personal);
    LET $announced = fn::calendar_key_rows("calendar_announced", $tenant, $key_id, $last, $p.limit - array::len($more));
    LET $others = array::concat($more, $announced);
    LET $bodies = fn::calendar_key_rows("calendar_body", $tenant, $key_id, $last, $p.limit - array::len($others));
    RETURN fn::result_ok({
        items: array::concat($others, $bodies),
        -- Texte scellé juste avant la rotation et pas encore rangé : une heure de marge
        waiting: <datetime> $p.retired_at > time::now() - 1h
    });
} COMMENT "Textes d'une organisation (heures de travail, invitations, valeurs personnelles, versions envoyées gardées et objets) scellés par une clé « fichiers » retirée ({ tenant, key_id, retired_at, after (dernier record lu), limit }) : { items : { record, sealed_key }, waiting (retrait de moins d'une heure : un texte scellé juste avant peut encore arriver) }. Droit : calendar.worker";

DEFINE FUNCTION OVERWRITE fn::calendar_key_reseal($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        record: { checks: [|$v: any| fn::calendar_sealed_check($v)], required: true },
        expected: { checks: [|$v: any| fn::validation_required_string($v, 8, 1024)], required: true },
        sealed_key: { checks: [|$v: any| fn::validation_required_string($v, 8, 1024), |$v: any| fn::validation_starts_with($v, ["enc:v2:"], true, false)], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::error_result("CALENDAR_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field }); };
    LET $p = $report.value;
    IF !fn::calendar_can({ action: "worker" }) { RETURN fn::error_result("CALENDAR_PERMISSION_DENIED", $p.language, {}); };
    LET $body = IF record::tb($p.record) = "calendar_object" { type::record("calendar_body", record::id($p.record)) } ELSE { $p.record };
    LET $current = (SELECT VALUE sealed_key FROM ONLY $body);
    -- Objet réécrit ou supprimé entre-temps : rien à faire
    IF $current IS NONE OR $current != $p.expected { RETURN fn::result_ok({ resealed: false }); };
    LET $written = (UPDATE ONLY $body SET sealed_key = $p.sealed_key RETURN VALUE sealed_key);
    IF $written != $p.sealed_key { RETURN fn::error_result("CALENDAR_WRITE_FORBIDDEN", $p.language, { table: record::tb($body) }); };
    RETURN fn::result_ok({ resealed: true });
} COMMENT "Range l'enveloppe rescellée de la clé d'un texte ({ record, expected (enveloppe lue), sealed_key }) : { resealed }, faux si l'objet a changé entre-temps. Droit : calendar.worker";
