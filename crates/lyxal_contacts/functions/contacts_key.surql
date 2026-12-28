-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- FONCTIONS : clés des textes après une rotation de la clé « fichiers »
-- MODULE    : lyxal_contacts
-- ============================================================================
-- Seule l'enveloppe change : ni le texte chiffré, ni le numéro du contact, ni son ETag.

DEFINE FUNCTION OVERWRITE fn::contacts_key_reseal_list($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        tenant: { checks: [|$v: any| fn::validation_record($v, "auth_organization")], required: true },
        key_id: { checks: [|$v: any| fn::validation_required_string($v, 1, 128)], required: true },
        retired_at: { checks: [|$v: any| fn::validation_datetime($v, NONE, NONE)], required: true },
        after: { checks: [|$v: any| fn::validation_record($v, "contacts_card")] },
        limit: { checks: [|$v: any| fn::validation_integer($v, 1, 1000)], default: 100 },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::error_result("CONTACTS_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field }); };
    LET $p = $report.value;
    IF !fn::contacts_can({ action: "worker" }) { RETURN fn::error_result("CONTACTS_PERMISSION_DENIED", $p.language, {}); };
    LET $tenant = $p.tenant;
    LET $key_id = $p.key_id;
    LET $last = IF $p.after IS NONE { NONE } ELSE { type::record("contacts_body", record::id($p.after)) };
    RETURN fn::result_ok({
        items: (SELECT id, card, sealed_key FROM contacts_body WHERE tenant = $tenant AND key_id = $key_id AND ($last IS NONE OR id > $last) ORDER BY id LIMIT $p.limit).map(|$row| { record: $row.card, sealed_key: $row.sealed_key }),
        -- Texte scellé juste avant la rotation et pas encore rangé : une heure de marge
        waiting: <datetime> $p.retired_at > time::now() - 1h
    });
} COMMENT "Textes d'une organisation scellés par une clé « fichiers » retirée ({ tenant, key_id, retired_at, after (dernier contact lu), limit }) : { items : { record, sealed_key }, waiting (retrait de moins d'une heure : un texte scellé juste avant peut encore arriver) }. Droit : contacts.worker";

DEFINE FUNCTION OVERWRITE fn::contacts_key_reseal($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        record: { checks: [|$v: any| fn::validation_record($v, "contacts_card")], required: true },
        expected: { checks: [|$v: any| fn::validation_required_string($v, 8, 1024)], required: true },
        sealed_key: { checks: [|$v: any| fn::validation_required_string($v, 8, 1024), |$v: any| fn::validation_starts_with($v, ["enc:v2:"], true, false)], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::error_result("CONTACTS_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field }); };
    LET $p = $report.value;
    IF !fn::contacts_can({ action: "worker" }) { RETURN fn::error_result("CONTACTS_PERMISSION_DENIED", $p.language, {}); };
    LET $body = type::record("contacts_body", record::id($p.record));
    LET $current = (SELECT VALUE sealed_key FROM ONLY $body);
    -- Contact réécrit ou supprimé entre-temps : rien à faire
    IF $current IS NONE OR $current != $p.expected { RETURN fn::result_ok({ resealed: false }); };
    LET $written = (UPDATE ONLY $body SET sealed_key = $p.sealed_key RETURN VALUE sealed_key);
    IF $written != $p.sealed_key { RETURN fn::error_result("CONTACTS_WRITE_FORBIDDEN", $p.language, { table: "contacts_body" }); };
    RETURN fn::result_ok({ resealed: true });
} COMMENT "Range l'enveloppe rescellée de la clé d'un texte ({ record, expected (enveloppe lue), sealed_key }) : { resealed }, faux si le contact a changé entre-temps. Droit : contacts.worker";
