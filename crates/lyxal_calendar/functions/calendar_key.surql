-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- FONCTIONS : clés des textes après une rotation de la clé « fichiers »
-- MODULE    : lyxal_calendar
-- ============================================================================
-- Seule l'enveloppe change : ni le texte chiffré, ni le numéro de l'objet, ni son ETag.

DEFINE FUNCTION OVERWRITE fn::calendar_sealed_check($v: any) -> object {
    LET $table = string::split(<string> $v, ":")[0];
    RETURN fn::validation_record($v, IF $table IN ["calendar_inbox", "calendar_message"] { $table } ELSE { "calendar_object" });
} COMMENT "Interne : contrôle de l'identifiant d'un texte scellé : objet, message d'invitation ou réglages d'une boîte d'arrivée";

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
    -- Boîtes d'arrivée, messages, puis objets : l'ordre des identifiants
    LET $reached = IF $p.after IS NONE { "" } ELSE { record::tb($p.after) };
    LET $in_bodies = $reached = "calendar_object";
    LET $last = IF $in_bodies { type::record("calendar_body", record::id($p.after)) } ELSE { NONE };
    LET $last_inbox = IF $reached = "calendar_inbox" { $p.after } ELSE { NONE };
    LET $last_message = IF $reached = "calendar_message" { $p.after } ELSE { NONE };
    LET $boxes = IF $reached NOT IN ["", "calendar_inbox"] { [] } ELSE { (SELECT id AS record, sealed_key FROM calendar_inbox WHERE tenant = $tenant AND key_id = $key_id AND ($last_inbox IS NONE OR id > $last_inbox) ORDER BY record LIMIT $p.limit) };
    LET $room = $p.limit - array::len($boxes);
    LET $messages = IF $in_bodies OR $room = 0 { [] } ELSE { (SELECT id AS record, sealed_key FROM calendar_message WHERE tenant = $tenant AND key_id = $key_id AND ($last_message IS NONE OR id > $last_message) ORDER BY record LIMIT $room) };
    LET $left = $room - array::len($messages);
    LET $bodies = IF $left = 0 { [] } ELSE { (SELECT id, object, sealed_key FROM calendar_body WHERE tenant = $tenant AND key_id = $key_id AND ($last IS NONE OR id > $last) ORDER BY id LIMIT $left) };
    RETURN fn::result_ok({
        items: array::concat($boxes, $messages, $bodies.map(|$row| { record: $row.object, sealed_key: $row.sealed_key })),
        -- Texte scellé juste avant la rotation et pas encore rangé : une heure de marge
        waiting: <datetime> $p.retired_at > time::now() - 1h
    });
} COMMENT "Textes d'une organisation (heures de travail, invitations et objets) scellés par une clé « fichiers » retirée ({ tenant, key_id, retired_at, after (dernier record lu), limit }) : { items : { record, sealed_key }, waiting (retrait de moins d'une heure : un texte scellé juste avant peut encore arriver) }. Droit : calendar.worker";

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
