-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- FONCTIONS : invitations entre collègues, et leur file
-- MODULE    : lyxal_calendar
-- ============================================================================
-- Les messages sont composés et lus en Rust (lyxal_dav::itip). Ici : qui est qui, écriture avec l'objet,
-- réserve sous bail, application chez le destinataire. Suites d'un courrier : calendar_mail.surql. Session système ou compte de service.

DEFINE FUNCTION OVERWRITE fn::calendar_addresses($person: object) -> array {
    LET $account = fn::auth_member_addresses({ organization: <string> $person.tenant, identity: <string> $person.identity });
    IF !$account.ok { THROW $account.error.code; };
    -- Personne partie : ses adresses de courrier ne la désignent plus non plus
    IF !fn::auth_organization_member_check({ organization: <string> $person.tenant, identity: <string> $person.identity }).data.member { RETURN []; };
    LET $mail = fn::mail_person_addresses({ tenant: <string> $person.tenant, identity: <string> $person.identity });
    IF !$mail.ok { THROW $mail.error.code; };
    RETURN array::distinct(array::concat($mail.data, $account.data));
} COMMENT "Interne : adresses électroniques d'une personne ($person : { identity, tenant }) : celles de son courrier, puis celles vérifiées de son identité ; [] si elle n'est plus membre";

DEFINE FUNCTION OVERWRITE fn::calendar_schedule_context($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        person: { checks: [|$v: any| fn::calendar_person_check($v)], required: true },
        calendar: { checks: [|$v: any| fn::calendar_place_check($v)] },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::error_result("CALENDAR_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field }); };
    LET $p = $report.value;
    LET $person = fn::calendar_person({ person: $p.person });
    IF $person == NONE { RETURN fn::error_result("CALENDAR_PERMISSION_DENIED", $p.language, {}); };
    IF $p.calendar IS NONE { RETURN fn::result_ok({ addresses: fn::calendar_addresses($person), timezone: NONE, level: NONE }); };
    LET $found = fn::calendar_resolve($person, $p.calendar);
    IF $found == NONE { RETURN fn::error_result("CALENDAR_NOT_FOUND", $p.language, {}); };
    LET $owner = $found.collection.owner;
    RETURN fn::result_ok({
        addresses: IF $owner IS NONE { [] } ELSE { fn::calendar_addresses({ identity: $owner, tenant: $found.collection.tenant }) },
        timezone: $found.collection.timezone,
        level: $found.level
    });
} COMMENT "Au nom de qui un agenda invite ({ person, calendar }) : { addresses (celles de son propriétaire), timezone, level (celui de la personne) } ; sans calendar : adresses de la personne elle-même. Session système";

DEFINE FUNCTION OVERWRITE fn::calendar_schedule_people($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        tenant: { checks: [|$v: any| fn::validation_record($v, "auth_organization")], required: true },
        addresses: { checks: [|$v: any| fn::validation_array_of_strings($v, false, NONE, NONE), |$v: any| fn::validation_array_length($v, 1, 200)], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::error_result("CALENDAR_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field }); };
    LET $p = $report.value;
    IF !fn::calendar_can({ action: "worker" }) { RETURN fn::error_result("CALENDAR_PERMISSION_DENIED", $p.language, {}); };
    LET $tenant = <string> $p.tenant;
    LET $mail = fn::mail_address_people({ tenant: $tenant, addresses: $p.addresses });
    IF !$mail.ok { RETURN $mail; };
    LET $left = array::complement($p.addresses, $mail.data.address);
    LET $members = IF array::is_empty($left) { fn::result_ok([]) } ELSE { fn::auth_address_members({ organization: $tenant, addresses: $left }) };
    IF !$members.ok { RETURN $members; };
    LET $all = array::concat($mail.data, $members.data);
    LET $able = fn::auth_members_permitted({ organization: $tenant, permission: "calendar.access", identities: array::distinct($all.identity).map(|$one| <string> $one) });
    IF !$able.ok { RETURN $able; };
    RETURN fn::result_ok($all.filter(|$one| $one.identity IN $able.data));
} COMMENT "Collègues à qui sont des adresses ({ tenant, addresses (1 à 200) }) et qui ont un agenda (calendar.access) : [{ address (telle que donnée), identity }] ; les autres adresses sont omises. Droit : calendar.worker, avec la lecture des membres et du courrier de l'organisation (session système)";

DEFINE FUNCTION OVERWRITE fn::calendar_message_check($v: any) -> object {
    RETURN fn::validation_fields_execute($v, {
        message: { checks: [|$x: any| fn::validation_record($x, "calendar_message")], required: true },
        recipient: { checks: [|$x: any| fn::validation_record($x, "auth_identity")] },
        guest: { checks: [|$x: any| fn::validation_regex($x, "^[0-9a-f]{64}$")] },
        method: { checks: [|$x: any| fn::validation_enum($x, ["REQUEST", "REPLY", "CANCEL", "COUNTER", "DECLINECOUNTER"], true)], required: true },
        sender: { checks: [|$x: any| fn::validation_required_string($x, 1, 1024)], required: true },
        size: { checks: [|$x: any| fn::validation_integer($x, 1, 1048576)], required: true },
        content: { checks: [|$x: any| fn::validation_bytes($x, 1, 1114112)], required: true },
        sealed_key: { checks: [|$x: any| fn::validation_required_string($x, 8, 1024), |$x: any| fn::validation_starts_with($x, ["enc:v2:"], true, false)], required: true }
    }, "reject");
} COMMENT "Interne : contrôle d'un message ({ message (identifiant lié à la clé du texte), recipient (collègue) ou guest (empreinte d'un invité d'ailleurs), method, sender, size, content, sealed_key })";

DEFINE FUNCTION OVERWRITE fn::calendar_messages_refusal($person: object, $messages: array) -> option<string> {
    IF array::is_empty($messages) { RETURN NONE; };
    -- Une session de personne ne peut pas parler au nom d'une adresse
    IF !fn::auth_session_valid({}).system { RETURN "CALENDAR_PERMISSION_DENIED"; };
    IF array::any($messages, |$one| ($one.recipient IS NONE) = ($one.guest IS NONE)) { RETURN "CALENDAR_INVALID_PARAMETERS"; };
    LET $sent = (SELECT VALUE sent FROM ONLY fn::calendar_message_day($person.identity)) ?? 0;
    RETURN IF $sent + array::len($messages) > 1000 { "CALENDAR_MESSAGE_LIMIT" } ELSE { NONE };
} COMMENT "Interne : refus des messages d'une écriture ($person, $messages), ou NONE : session système seule, un destinataire par message (collègue ou invité d'ailleurs), 1 000 messages par personne et par jour UTC";

DEFINE FUNCTION OVERWRITE fn::calendar_message_day($identity: record<auth_identity>) -> record {
    RETURN type::record("calendar_message_day", [$identity, time::format(time::now(), "%Y-%m-%d")]);
} COMMENT "Interne : compte du jour (UTC) des messages d'une personne";

DEFINE FUNCTION OVERWRITE fn::calendar_messages_insert($person: object, $messages: array, $object: record<calendar_object>, $owner: option<record<auth_identity>>) -> none {
    LET $guests = array::map($messages, |$one| $one.guest).filter(|$one| $one IS NOT NONE);
    -- L'échec tardif d'un message d'avant ne vaut plus pour ces invités
    IF !array::is_empty($guests) { UPDATE calendar_message SET object = NONE WHERE object = $object AND guest IN $guests; };
    LET $kept = IF record::exists($object) { $object } ELSE { NONE };
    FOR $one IN $messages {
        LET $mailed = $one.guest IS NOT NONE;
        CREATE ONLY $one.message CONTENT {
            tenant: $person.tenant, recipient: $one.recipient, method: $one.method, sender: $one.sender,
            guest: $one.guest, author: IF $mailed { $owner } ELSE { NONE }, object: IF $mailed { $kept } ELSE { NONE },
            size: $one.size, content: $one.content, sealed_key: $one.sealed_key
        };
    };
    IF !array::is_empty($messages) { UPSERT fn::calendar_message_day($person.identity) SET origin = $person.identity, sent = (sent ?? 0) + array::len($messages) RETURN NONE; };
    RETURN NONE;
} COMMENT "Interne : range et compte les messages d'une écriture, dans sa transaction ($person : qui écrit ; $object : l'objet écrit ou supprimé ; $owner : propriétaire de l'agenda, auteur des courriers)";

DEFINE FUNCTION OVERWRITE fn::calendar_uid_elsewhere($collection: object, $uid: string) -> option<object> {
    LET $home = $collection.id;
    LET $owner = $collection.owner;
    LET $tenant = $collection.tenant;
    IF $owner IS NONE { RETURN NONE; };
    LET $others = (SELECT VALUE id FROM calendar_collection WHERE owner = $owner AND state = "active" AND tenant = $tenant AND id != $home);
    RETURN $others.map(|$one| (SELECT id, collection, name FROM ONLY calendar_object WHERE collection = $one AND uid = $uid LIMIT 1)).find(|$one| $one != NONE);
} COMMENT "Interne : objet de même UID dans un autre agenda du même propriétaire ({ id, collection, name }), ou NONE";

DEFINE FUNCTION OVERWRITE fn::calendar_message_claim($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        limit: { checks: [|$v: any| fn::validation_integer($v, 1, 100)], default: 20 },
        lease_seconds: { checks: [|$v: any| fn::validation_integer($v, 10, 3600)], default: 120 },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::error_result("CALENDAR_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field }); };
    LET $p = $report.value;
    IF !fn::calendar_can({ action: "worker" }) { RETURN fn::error_result("CALENDAR_PERMISSION_DENIED", $p.language, {}); };
    LET $now = time::now();
    LET $due = (SELECT id, due_at, created_at FROM calendar_message WHERE state = "pending" AND due_at <= $now ORDER BY due_at, created_at LIMIT $p.limit);
    LET $lease = rand::string(20);
    LET $until = $now + duration::from_secs($p.lease_seconds);
    RETURN fn::result_ok($due.map(|$one| {
        LET $row = (UPDATE ONLY $one.id SET lease = $lease, due_at = $until, attempts += 1 RETURN id AS message, tenant, recipient, author, by_mail, method, sender, content, sealed_key, lease);
        RETURN IF $row.author IS NONE { $row } ELSE { object::extend($row, { locale: fn::calendar_message_locale($row.author, $row.tenant) }) };
    }));
} COMMENT "Réserve les messages dus, du plus ancien au plus récent ({ limit (20), lease_seconds (120) }) : [{ message, tenant, recipient, author, by_mail, locale (courrier : langue de son auteur), method, sender, content, sealed_key, lease }]. Sans conclusion avant la fin du bail, un message est repris. Droit : calendar.worker";

DEFINE FUNCTION OVERWRITE fn::calendar_schedule_open($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        message: { checks: [|$v: any| fn::validation_record($v, "calendar_message")], required: true },
        uid: { checks: [|$v: any| fn::validation_required_string($v, 1, 1024)], required: true },
        component: { checks: [|$v: any| fn::validation_enum($v, ["VEVENT", "VTODO", "VJOURNAL"], true)], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::error_result("CALENDAR_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field }); };
    LET $p = $report.value;
    IF !fn::calendar_can({ action: "worker" }) { RETURN fn::error_result("CALENDAR_PERMISSION_DENIED", $p.language, {}); };
    LET $message = (SELECT tenant, recipient, method, by_mail, sender FROM ONLY $p.message);
    IF $message == NONE { RETURN fn::error_result("CALENDAR_MESSAGE_NOT_FOUND", $p.language, {}); };
    LET $person = { identity: $message.recipient, tenant: $message.tenant };
    LET $addresses = fn::calendar_addresses($person);
    LET $target = fn::calendar_uid_open($person, $p.uid);
    IF $target != NONE { RETURN fn::result_ok(object::extend({ addresses: $addresses }, $target)); };
    -- Seule une invitation ouvre un agenda à qui n'en a pas ; par courrier, celle d'un correspondant connu :
    -- la réunion trouvée à la réception a pu être supprimée depuis
    IF $message.method != "REQUEST" OR ($message.by_mail AND !fn::calendar_correspondent_known($person, $message.sender)) { RETURN fn::result_ok({ addresses: $addresses, collection: NONE, timezone: NONE, found: NONE }); };
    LET $owner = $person.identity;
    LET $tenant = $person.tenant;
    LET $home = fn::calendar_inbox_default($person, $p.component);
    IF $home != NONE { RETURN fn::result_ok({ addresses: $addresses, collection: $home.id, timezone: $home.timezone, found: NONE }); };
    LET $taken = (SELECT VALUE id FROM ONLY calendar_view WHERE identity = $owner AND tenant = $tenant AND key = "agenda" LIMIT 1) IS NOT NONE;
    LET $created = fn::calendar_collection_insert($person, IF $taken { string::concat("agenda-", rand::string(16)) } ELSE { "agenda" }, "Agenda", {});
    IF $created.code IS NOT NONE { RETURN fn::error_result($created.code, $p.language, {}); };
    RETURN fn::result_ok({ addresses: $addresses, collection: $created.calendar.collection, timezone: NONE, found: NONE });
} COMMENT "Où appliquer un message chez son destinataire ({ message, uid, component }) : { addresses (les siennes), collection, timezone, found : { object, seq, content, sealed_key } }. found : l'objet de cet UID dans un de ses agendas ; NONE : à créer dans collection, l'agenda de ses invitations (fn::calendar_inbox_default), ouvert au besoin pour une invitation (NONE pour un autre message, ou l'invitation par courrier d'un inconnu). Droit : calendar.worker (session système)";

DEFINE FUNCTION OVERWRITE fn::calendar_write_check($v: any) -> object {
    RETURN fn::validation_fields_execute($v, {
        collection: { checks: [|$x: any| fn::validation_record($x, "calendar_collection")], required: true },
        seq: { checks: [|$x: any| fn::validation_integer($x, 1, NONE)] },
        answers: { checks: [|$x: any| fn::validation_boolean($x)], default: false },
        object: { checks: [|$x: any| fn::validation_record($x, "calendar_object")], required: true },
        uid: { checks: [|$x: any| fn::validation_required_string($x, 1, 1024)], required: true },
        component: { checks: [|$x: any| fn::validation_enum($x, ["VEVENT", "VTODO", "VJOURNAL"], true)], required: true },
        size: { checks: [|$x: any| fn::validation_integer($x, 1, 1073741824)], required: true },
        starts_at: { checks: [|$x: any| fn::validation_datetime($x, NONE, NONE)], required: true },
        ends_at: { checks: [|$x: any| fn::validation_datetime($x, NONE, NONE)], required: true },
        recurring: { checks: [|$x: any| fn::validation_boolean($x)], required: true },
        alarm: { checks: [|$x: any| fn::validation_boolean($x)], default: false },
        facts: { checks: [|$x: any| fn::calendar_facts_check($x)], required: true },
        content: { checks: [|$x: any| fn::validation_bytes($x, 1, 1114112)], required: true },
        sealed_key: { checks: [|$x: any| fn::validation_required_string($x, 8, 1024), |$x: any| fn::validation_starts_with($x, ["enc:v2:"], true, false)], required: true }
    }, "reject");
} COMMENT "Interne : contrôle d'un objet écrit par le worker ({ collection, seq (numéro lu ; absent : objet nouveau), answers, object, uid, component, size, starts_at, ends_at, recurring, alarm, facts, content, sealed_key })";

DEFINE FUNCTION OVERWRITE fn::calendar_proposal_check($v: any) -> object {
    RETURN fn::validation_fields_execute($v, {
        object: { checks: [|$x: any| fn::validation_record($x, "calendar_object")], required: true },
        seq: { checks: [|$x: any| fn::validation_integer($x, 1, NONE)], required: true },
        instance: { checks: [|$x: any| fn::validation_datetime($x, NONE, NONE)] }
    }, "reject");
} COMMENT "Interne : contrôle de la réunion que vise une contre-proposition ({ object, seq (numéro lu), instance (date d'origine de l'occurrence ; absente : la réunion entière) })";

DEFINE FUNCTION OVERWRITE fn::calendar_schedule_apply($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        message: { checks: [|$v: any| fn::validation_record($v, "calendar_message")], required: true },
        lease: { checks: [|$v: any| fn::validation_required_string($v, 1, 64)], required: true },
        write: { checks: [|$v: any| fn::calendar_write_check($v)] },
        proposal: { checks: [|$v: any| fn::calendar_proposal_check($v)] },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::error_result("CALENDAR_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field }); };
    LET $p = $report.value;
    IF !fn::calendar_can({ action: "worker" }) { RETURN fn::error_result("CALENDAR_PERMISSION_DENIED", $p.language, {}); };
    LET $message = (SELECT id, recipient, tenant, method, sender, state, lease FROM ONLY $p.message);
    -- Bail expiré et repris par un autre, ou message effacé avec son destinataire
    IF $message == NONE OR $message.state != "pending" OR $message.lease != $p.lease { RETURN fn::error_result("CALENDAR_MESSAGE_NOT_FOUND", $p.language, {}); };
    LET $write = $p.write;
    IF $write IS NOT NONE {
        LET $collection = (SELECT * FROM ONLY $write.collection);
        IF $collection == NONE OR $collection.state != "active" OR $collection.owner != $message.recipient OR $collection.tenant != $message.tenant { RETURN fn::error_result("CALENDAR_CHANGED", $p.language, {}); };
        LET $previous = (SELECT * FROM ONLY $write.object);
        LET $uid = $write.uid;
        IF $write.seq IS NONE {
            IF $previous != NONE OR fn::calendar_uid_elsewhere({ id: NONE, owner: $message.recipient, tenant: $message.tenant }, $uid) != NONE { RETURN fn::error_result("CALENDAR_CHANGED", $p.language, {}); };
        } ELSE IF $previous == NONE OR $previous.seq != $write.seq OR $previous.collection != $collection.id OR $previous.uid != $uid { RETURN fn::error_result("CALENDAR_CHANGED", $p.language, {}); };
        LET $name = $previous.name ?? string::concat(<string> record::id($write.object), ".ics");
        LET $stored = fn::calendar_object_store($collection, $previous, object::extend($write, { name: $name, scheduling: true }));
        IF $stored.code IS NOT NONE { RETURN fn::error_result($stored.code, $p.language, {}); };
    };
    LET $proposal = $p.proposal;
    IF $proposal IS NOT NONE {
        IF $message.method != "COUNTER" OR $write IS NOT NONE { RETURN fn::error_result("CALENDAR_INVALID_PARAMETERS", $p.language, { fields: { proposal: ["not_a_counter"] } }); };
        LET $meeting = (SELECT seq, collection.owner AS owner FROM ONLY $proposal.object);
        IF $meeting == NONE OR $meeting.seq != $proposal.seq OR $meeting.owner != $message.recipient { RETURN fn::error_result("CALENDAR_CHANGED", $p.language, {}); };
        -- La dernière proposition d'un invité remplace la précédente
        fn::calendar_proposals_close($proposal.object, [$message.sender], [$proposal.instance]);
    };
    UPDATE $message.id SET state = "delivered", lease = NONE, reason = NONE, object = $proposal.object, instance = $proposal.instance;
    RETURN fn::result_ok({ stored: $write IS NOT NONE });
} COMMENT "Conclut un message réservé ({ message, lease, write, proposal }) : l'objet du destinataire et la remise dans la même transaction. write : { collection, seq (numéro lu ; absent : objet nouveau), answers (rien que des réponses d'invités : le Schedule-Tag reste), object, uid, component, size, starts_at, ends_at, recurring, alarm, content, sealed_key }, absent si le message ne change rien. proposal (fn::calendar_proposal_check) : réunion que vise une contre-proposition ; elle remplace la précédente du même invité pour la même occurrence. CALENDAR_CHANGED : relire et recommencer ; CALENDAR_MESSAGE_NOT_FOUND : bail perdu. Droit : calendar.worker";

DEFINE FUNCTION OVERWRITE fn::calendar_retry_delay($attempts: int) -> duration {
    RETURN duration::from_secs(math::min([3600, 10 * math::pow(2, math::max([0, math::min([$attempts, 12]) - 1]))]));
} COMMENT "Interne : attente après $attempts essais : 10 s, 20 s, 40 s… une heure au plus";

DEFINE FUNCTION OVERWRITE fn::calendar_message_fail($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        message: { checks: [|$v: any| fn::validation_record($v, "calendar_message")], required: true },
        lease: { checks: [|$v: any| fn::validation_required_string($v, 1, 64)], required: true },
        reason: { checks: [|$v: any| fn::validation_required_string($v, 1, 128)], required: true },
        retry: { checks: [|$v: any| fn::validation_boolean($v)], required: true },
        status: { checks: [|$v: any| fn::calendar_status_check($v)], default: "5.1" },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::error_result("CALENDAR_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field }); };
    LET $p = $report.value;
    IF !fn::calendar_can({ action: "worker" }) { RETURN fn::error_result("CALENDAR_PERMISSION_DENIED", $p.language, {}); };
    LET $message = (SELECT id, state, lease, attempts, author, object FROM ONLY $p.message);
    IF $message == NONE OR $message.state != "pending" OR $message.lease != $p.lease { RETURN fn::error_result("CALENDAR_MESSAGE_NOT_FOUND", $p.language, {}); };
    -- Abandon au douzième essai, six heures environ
    LET $again = $p.retry AND $message.attempts < 12;
    IF $again { UPDATE $message.id SET due_at = time::now() + fn::calendar_retry_delay($message.attempts), lease = NONE, reason = $p.reason; }
    ELSE { fn::calendar_message_settle($message, $p.status, $p.reason); };
    RETURN fn::result_ok({ retry: $again });
} COMMENT "Note l'échec d'un message réservé ({ message, lease, reason (code), retry, status (courrier : SCHEDULE-STATUS de l'abandon, 5.1 par défaut) }) : { retry } ; repris avec recul, ou abandonné (fn::calendar_message_settle) si l'échec est définitif ou au douzième essai. Droit : calendar.worker";
