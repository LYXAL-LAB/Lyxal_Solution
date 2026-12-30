-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- FONCTIONS : invitations envoyées par courrier
-- MODULE    : lyxal_calendar
-- ============================================================================
-- Le worker réserve ces messages avec les autres (fn::calendar_message_claim), compose le courrier et le
-- confie à lyxal_mail. Ici : langue du texte, sort de l'envoi, échec noté dans l'événement.

DEFINE FUNCTION OVERWRITE fn::calendar_message_locale($author: record<auth_identity>, $tenant: record<auth_organization>) -> string {
    LET $wanted = fn::auth_locale_candidates({ identity: <string> $author, organization: <string> $tenant });
    IF !$wanted.ok { THROW $wanted.error.code; };
    LET $chosen = fn::i18n_locale_resolve({ candidates: $wanted.data });
    IF !$chosen.ok { THROW $chosen.error.code; };
    RETURN $chosen.data.locale;
} COMMENT "Interne : langue d'un courrier : celle de son auteur, sinon de l'organisation, sinon de l'installation";

DEFINE FUNCTION OVERWRITE fn::calendar_status_check($v: any) -> object {
    RETURN fn::validation_enum($v, ["3.7", "3.8", "5.1", "5.2"], true);
} COMMENT "Interne : contrôle du SCHEDULE-STATUS d'un échec (RFC 6638 §3.2.9)";

DEFINE FUNCTION OVERWRITE fn::calendar_message_settle($message: object, $status: string, $reason: string) -> none {
    LET $mailed = $message.author IS NOT NONE;
    LET $noted = $mailed AND $message.object IS NOT NONE AND record::exists($message.object);
    UPDATE $message.id SET state = IF $noted { "failed" } ELSE { "refused" }, status = IF $mailed { $status } ELSE { NONE },
        due_at = time::now(), lease = NONE, reason = $reason;
    RETURN NONE;
} COMMENT "Interne : abandon d'un message ($message : { id, author, object }) : failed si un événement doit montrer l'échec, sinon refused";

DEFINE FUNCTION OVERWRITE fn::calendar_message_sent($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        message: { checks: [|$v: any| fn::validation_record($v, "calendar_message")], required: true },
        lease: { checks: [|$v: any| fn::validation_required_string($v, 1, 64)], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::error_result("CALENDAR_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field }); };
    LET $p = $report.value;
    IF !fn::calendar_can({ action: "worker" }) { RETURN fn::error_result("CALENDAR_PERMISSION_DENIED", $p.language, {}); };
    LET $message = (SELECT id, state, lease, author FROM ONLY $p.message);
    -- Bail repris par un autre, ou échec de l'envoi déjà connu
    IF $message == NONE OR $message.author IS NONE OR $message.state != "pending" OR $message.lease != $p.lease { RETURN fn::error_result("CALENDAR_MESSAGE_NOT_FOUND", $p.language, {}); };
    UPDATE $message.id SET state = "sent", lease = NONE, reason = NONE;
    RETURN fn::result_ok({ sent: true });
} COMMENT "Note qu'un courrier réservé est dans la file d'envoi de lyxal_mail ({ message, lease }) : { sent }. CALENDAR_MESSAGE_NOT_FOUND : bail perdu, ou sort de l'envoi déjà connu. Droit : calendar.worker";

DEFINE FUNCTION OVERWRITE fn::calendar_message_outcome($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        message: { checks: [|$v: any| fn::validation_record($v, "calendar_message")], required: true },
        status: { checks: [|$v: any| fn::calendar_status_check($v)], required: true },
        reason: { checks: [|$v: any| fn::validation_required_string($v, 1, 128)], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::error_result("CALENDAR_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field }); };
    LET $p = $report.value;
    IF !fn::calendar_can({ action: "worker" }) { RETURN fn::error_result("CALENDAR_PERMISSION_DENIED", $p.language, {}); };
    LET $message = (SELECT id, state, author, object FROM ONLY $p.message);
    -- Message d'un autre, purgé, ou échec déjà noté : l'événement peut être livré deux fois
    IF $message == NONE OR $message.author IS NONE OR $message.state NOT IN ["pending", "sent"] { RETURN fn::result_ok({ noted: false }); };
    fn::calendar_message_settle($message, $p.status, $p.reason);
    RETURN fn::result_ok({ noted: true });
} COMMENT "Échec de l'envoi d'un courrier, rapporté par lyxal_mail ({ message, status (SCHEDULE-STATUS), reason (code) }) : { noted } ; faux si le message est inconnu ou déjà soldé, la même nouvelle pouvant arriver deux fois. Droit : calendar.worker";

DEFINE FUNCTION OVERWRITE fn::calendar_status_open($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        limit: { checks: [|$v: any| fn::validation_integer($v, 1, 200)], default: 50 },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::error_result("CALENDAR_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field }); };
    LET $p = $report.value;
    IF !fn::calendar_can({ action: "worker" }) { RETURN fn::error_result("CALENDAR_PERMISSION_DENIED", $p.language, {}); };
    LET $now = time::now();
    LET $due = (SELECT id, object, guest, method, status, due_at FROM calendar_message WHERE state = "failed" AND due_at <= $now ORDER BY due_at LIMIT $p.limit);
    LET $found = array::distinct($due.object).map(|$object| {
        LET $row = IF $object IS NONE { NONE } ELSE { (SELECT id AS object, tenant, collection, seq FROM ONLY $object WHERE collection.state = "active") };
        LET $about = $due.filter(|$one| $one.object = $object);
        -- Événement supprimé depuis, ou invité prévenu de nouveau : plus rien à noter
        IF $row == NONE { UPDATE $about.id SET state = "refused"; RETURN NONE; };
        LET $body = (SELECT content, sealed_key FROM ONLY type::record("calendar_body", record::id($object)));
        RETURN object::extend(object::extend($row, $body), { messages: $about.map(|$one| { message: $one.id, guest: $one.guest, method: $one.method, status: $one.status }) });
    });
    RETURN fn::result_ok($found.filter(|$one| $one != NONE));
} COMMENT "Événements où noter l'échec d'un courrier ({ limit (messages, 50) }) : [{ object, tenant, collection, seq, content, sealed_key, messages : [{ message, guest, method, status }] }] ; un échec sans événement est soldé ici. Droit : calendar.worker (session système)";

DEFINE FUNCTION OVERWRITE fn::calendar_status_apply($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        messages: { checks: [|$v: any| fn::validation_array_length($v, 1, 200), |$v: any| $v.map(|$one| fn::validation_record($one, "calendar_message"))], required: true },
        write: { checks: [|$v: any| fn::calendar_write_check($v)] },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::error_result("CALENDAR_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field }); };
    LET $p = $report.value;
    IF !fn::calendar_can({ action: "worker" }) { RETURN fn::error_result("CALENDAR_PERMISSION_DENIED", $p.language, {}); };
    LET $rows = (SELECT id, object, state FROM $p.messages);
    LET $write = $p.write;
    IF $write IS NOT NONE {
        -- Un message soldé ou détaché depuis la lecture : son état ne vaut plus
        IF array::len($rows) != array::len($p.messages) OR array::any($rows, |$one| $one.state != "failed" OR $one.object != $write.object) { RETURN fn::error_result("CALENDAR_CHANGED", $p.language, {}); };
        LET $collection = (SELECT * FROM ONLY $write.collection);
        LET $previous = (SELECT * FROM ONLY $write.object);
        IF $collection == NONE OR $collection.state != "active" OR $previous == NONE OR $previous.seq != $write.seq OR $previous.collection != $collection.id OR $previous.uid != $write.uid { RETURN fn::error_result("CALENDAR_CHANGED", $p.language, {}); };
        LET $stored = fn::calendar_object_store($collection, $previous, object::extend($write, { name: $previous.name, scheduling: true, answers: true }));
        IF $stored.code IS NOT NONE { RETURN fn::error_result($stored.code, $p.language, {}); };
    };
    UPDATE $rows.id SET state = "refused" WHERE state = "failed";
    RETURN fn::result_ok({ stored: $write IS NOT NONE });
} COMMENT "Note des échecs dans un événement et solde leurs messages, ensemble ({ messages (ceux de fn::calendar_status_open), write (fn::calendar_write_check) ; absent si l'événement n'a plus à changer }) : { stored }. Le Schedule-Tag reste. CALENDAR_CHANGED : l'événement ou un message a changé depuis la lecture. Droit : calendar.worker";
