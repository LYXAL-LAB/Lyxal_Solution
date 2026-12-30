-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- FONCTIONS : invitations envoyées et reçues par courrier
-- MODULE    : lyxal_calendar
-- ============================================================================
-- Le worker réserve ces messages avec les autres (fn::calendar_message_claim), compose le courrier et le
-- confie à lyxal_mail. Ici : langue du texte, sort de l'envoi, échec noté dans l'événement ; courrier reçu,
-- mis dans la même file s'il vient de quelqu'un qui peut agir.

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
        due_at = time::now(), attempts = 0, lease = NONE, reason = $reason;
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
    LET $due = (SELECT id, object, guest, method, status, attempts, due_at FROM calendar_message WHERE state = "failed" AND due_at <= $now ORDER BY due_at LIMIT $p.limit);
    LET $found = array::distinct($due.object).map(|$object| {
        LET $row = IF $object IS NONE { NONE } ELSE { (SELECT id AS object, tenant, collection, seq FROM ONLY $object WHERE collection.state = "active") };
        LET $about = $due.filter(|$one| $one.object = $object);
        -- Événement supprimé depuis, ou invité prévenu de nouveau : plus rien à noter
        IF $row == NONE { UPDATE $about.id SET state = "refused"; RETURN NONE; };
        -- Un échec impossible à noter passe derrière les autres au lieu de rester en tête
        FOR $one IN $about { UPDATE $one.id SET attempts += 1, due_at = $now + fn::calendar_retry_delay($one.attempts + 1); };
        LET $body = (SELECT content, sealed_key FROM ONLY type::record("calendar_body", record::id($object)));
        RETURN object::extend(object::extend($row, $body), { messages: $about.map(|$one| { message: $one.id, guest: $one.guest, method: $one.method, status: $one.status }) });
    });
    RETURN fn::result_ok($found.filter(|$one| $one != NONE));
} COMMENT "Événements où noter l'échec d'un courrier ({ limit (messages, 50) }) : [{ object, tenant, collection, seq, content, sealed_key, messages : [{ message, guest, method, status }] }] ; un échec sans événement est soldé ici, un échec rendu n'est rendu de nouveau qu'après un recul (fn::calendar_retry_delay). Droit : calendar.worker (session système)";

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

DEFINE FUNCTION OVERWRITE fn::calendar_correspondent_known($person: object, $address: string) -> bool {
    LET $card = fn::contacts_known({ person: { identity: <string> $person.identity, tenant: <string> $person.tenant }, address: $address });
    IF !$card.ok { THROW $card.error.code; };
    IF $card.data.known { RETURN true; };
    LET $colleague = fn::calendar_schedule_people({ tenant: <string> $person.tenant, addresses: [$address] });
    IF !$colleague.ok { THROW $colleague.error.code; };
    RETURN !array::is_empty($colleague.data);
} COMMENT "Interne : une invitation de $address peut-elle entrer seule dans l'agenda de $person ({ identity, tenant }) : adresse d'une fiche des carnets que la personne voit, ou d'un collègue qui a un agenda";

DEFINE FUNCTION OVERWRITE fn::calendar_mail_receive($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        account: { checks: [|$v: any| fn::validation_record($v, "mail_account")], required: true },
        uid: { checks: [|$v: any| fn::validation_required_string($v, 1, 1024)], required: true },
        message: { checks: [|$v: any| fn::calendar_message_check($v)], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::error_result("CALENDAR_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field }); };
    LET $p = $report.value;
    IF !fn::calendar_can({ action: "worker" }) { RETURN fn::error_result("CALENDAR_PERMISSION_DENIED", $p.language, {}); };
    LET $message = $p.message;
    IF $message.recipient IS NOT NONE OR $message.guest IS NOT NONE { RETURN fn::error_result("CALENDAR_INVALID_PARAMETERS", $p.language, { fields: { message: ["recipient_set_by_account"] } }); };
    -- Le reçu, pas le message : refusé ou effacé, celui-ci n'est plus là
    LET $receipt = type::record("calendar_message_receipt", record::id($message.message));
    IF record::exists($receipt) { RETURN fn::result_ok({ outcome: "duplicate" }); };
    LET $account = fn::mail_account_get({ account: <string> $p.account });
    IF !$account.ok { RETURN IF $account.error.code = "MAIL_ACCOUNT_NOT_FOUND" { fn::result_ok({ outcome: "no_calendar" }) } ELSE { $account }; };
    LET $owner = $account.data.identity;
    LET $tenant = $account.data.tenant;
    IF $owner IS NONE OR $account.data.state != "active" { RETURN fn::result_ok({ outcome: "no_calendar" }); };
    LET $able = fn::auth_members_permitted({ organization: <string> $tenant, permission: "calendar.access", identities: [<string> $owner] });
    IF !$able.ok { RETURN $able; };
    IF $owner NOT IN $able.data { RETURN fn::result_ok({ outcome: "no_calendar" }); };
    LET $person = { identity: $owner, tenant: $tenant };
    LET $sender = fn::sanitize_lowercase($message.sender);
    -- Sa propre invitation, revenue par une liste ou une copie : l'original est déjà dans son agenda
    IF $message.method NOT IN ["REPLY", "COUNTER"] AND $sender IN fn::calendar_addresses($person).map(|$one| string::lowercase($one)) { RETURN fn::result_ok({ outcome: "own" }); };
    LET $here = fn::calendar_uid_elsewhere({ id: NONE, owner: $owner, tenant: $tenant }, $p.uid) != NONE;
    IF !$here AND ($message.method != "REQUEST" OR !fn::calendar_correspondent_known($person, $sender)) { RETURN fn::result_ok({ outcome: "unknown" }); };
    LET $day = fn::calendar_message_day($owner);
    IF ((SELECT VALUE received FROM ONLY $day) ?? 0) >= 1000 { RETURN fn::result_ok({ outcome: "limit" }); };
    CREATE ONLY $message.message CONTENT {
        tenant: $tenant, recipient: $owner, by_mail: true, method: $message.method, sender: $sender,
        size: $message.size, content: $message.content, sealed_key: $message.sealed_key
    };
    CREATE ONLY $receipt CONTENT { tenant: $tenant };
    UPSERT $day SET origin = $owner, received = (received ?? 0) + 1 RETURN NONE;
    RETURN fn::result_ok({ outcome: "queued" });
} COMMENT "Met dans la file un message d'agenda reçu par courrier, dont l'hôte a vérifié l'expéditeur ({ account (mail_account), uid, message (fn::calendar_message_check, sans recipient ni guest ; identifiant tiré du courrier) }) : { outcome } : queued ; duplicate (déjà vu, même refusé ou effacé depuis : calendar_message_receipt) ; no_calendar (compte sans personne active qui ait un agenda) ; own (la personne en est l'organisateur) ; unknown (UID absent de ses agendas, et pas une invitation d'un correspondant connu) ; limit (1 000 par personne et par jour UTC). Rien n'est rangé hors de queued. Le worker juge ensuite organisateur, invité et SEQUENCE. Droit : calendar.worker (session système)";
