-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- FONCTIONS : import d'un fichier
-- MODULE    : lyxal_calendar
-- ============================================================================
-- Appelées par la session de l'hôte, au nom de la personne qui a remis le fichier : son droit est relu à
-- chaque lot. L'hôte demande d'abord ce que deviendra chaque élément (_import_plan) : il compare les textes, que la
-- base ne sait pas lire, et ne scelle que ce qui sera écrit. L'écriture (fn::calendar_object_put_many) décide de nouveau,
-- dans sa transaction.

DEFINE FUNCTION OVERWRITE fn::calendar_import_options_check($v: any) -> object {
    RETURN fn::validation_fields_execute($v, {
        on_duplicate: { checks: [|$x: any| fn::validation_enum($x, ["skip", "replace"], true)], default: "skip" },
        elsewhere: { checks: [|$x: any| fn::validation_enum($x, ["skip", "import"], true)], default: "skip" }
    }, "reject");
} COMMENT "Interne : contrôle des choix d'un import ({ on_duplicate (skip, replace), elsewhere (skip, import) })";

DEFINE FUNCTION OVERWRITE fn::calendar_import_counts_check($v: any) -> object {
    LET $count = { checks: [|$x: any| fn::validation_integer($x, 0, 10000)], required: true };
    RETURN fn::validation_fields_execute($v, { created: $count, replaced: $count, unchanged: $count, skipped: $count, elsewhere: $count, refused: $count }, "reject");
} COMMENT "Interne : contrôle des comptes d'un import ({ created, replaced, unchanged, skipped, elsewhere, refused })";

DEFINE FUNCTION OVERWRITE fn::calendar_import_issue_check($v: any) -> object {
    RETURN fn::validation_fields_execute($v, {
        rank: { checks: [|$x: any| fn::validation_integer($x, 1, 10000)], required: true },
        code: { checks: [|$x: any| fn::validation_required_string($x, 1, 128), |$x: any| fn::validation_starts_with($x, ["CALENDAR_"], true, false)], required: true }
    }, "reject");
} COMMENT "Interne : contrôle d'un élément signalé ({ rank, code })";

DEFINE FUNCTION OVERWRITE fn::calendar_import_target($person: any, $key: string) -> object {
    LET $who = fn::calendar_person({ person: $person });
    IF $who == NONE { RETURN { code: "CALENDAR_PERMISSION_DENIED" }; };
    LET $able = fn::auth_members_permitted({ organization: <string> $who.tenant, permission: "calendar.access", identities: [<string> $who.identity] });
    IF !$able.ok OR array::is_empty($able.data) { RETURN { code: "CALENDAR_PERMISSION_DENIED" }; };
    LET $found = fn::calendar_resolve($who, $key);
    IF $found == NONE { RETURN { code: "CALENDAR_NOT_FOUND" }; };
    IF !fn::calendar_level_allows($found.level, "write") { RETURN { code: "CALENDAR_ACCESS_DENIED" }; };
    RETURN { code: NONE, person: $who, collection: $found.collection };
} COMMENT "Interne : l'agenda où une personne ($person, exigée : session système) peut encore importer : { code: NONE, person, collection }, ou { code }";

DEFINE FUNCTION OVERWRITE fn::calendar_import_open($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        calendar: { checks: [|$v: any| fn::validation_path_segment($v, 255)], required: true },
        size: { checks: [|$v: any| fn::validation_integer($v, 1, 20971520)], required: true },
        options: { checks: [|$v: any| fn::calendar_import_options_check($v)], required: true },
        person: { checks: [|$v: any| fn::calendar_person_check($v)], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::error_result("CALENDAR_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field }); };
    LET $p = $report.value;
    LET $target = fn::calendar_import_target($p.person, $p.calendar);
    IF $target.code IS NOT NONE { RETURN fn::error_result($target.code, $p.language, {}); };
    LET $mine = <string> $target.person.identity;
    LET $running = (SELECT id, heartbeat_at FROM ONLY calendar_import WHERE running_for = $mine LIMIT 1);
    IF $running != NONE {
        IF $running.heartbeat_at > time::now() - 2m { RETURN fn::error_result("CALENDAR_IMPORT_BUSY", $p.language, {}); };
        UPDATE $running.id SET state = "interrupted";
    };
    LET $made = (CREATE ONLY calendar_import CONTENT { tenant: $target.person.tenant, identity: $target.person.identity, calendar: $p.calendar, size: $p.size, options: $p.options });
    IF $made == NONE { RETURN fn::error_result("CALENDAR_WRITE_FORBIDDEN", $p.language, { table: "calendar_import" }); };
    RETURN fn::result_ok({ import: $made.id });
} COMMENT "Ouvre le suivi d'un fichier reçu ({ calendar, size (20 Mio au plus), options (fn::calendar_import_options_check), person }) : { import }. Un import sans signe de vie depuis 2 minutes est d'abord dit interrompu. CALENDAR_IMPORT_BUSY si la personne en a un autre en cours. Session système, au nom d'une personne qui écrit dans l'agenda";

DEFINE FUNCTION OVERWRITE fn::calendar_import_decide($collection: object, $options: object, $uid: string, $meeting: bool) -> object {
    LET $home = $collection.id;
    LET $previous = (SELECT * FROM ONLY calendar_object WHERE collection = $home AND uid = $uid LIMIT 1);
    IF $previous != NONE {
        RETURN { action: IF $options.on_duplicate = "skip" { "skip" } ELSE IF $previous.schedule_seq IS NOT NONE { "meeting" } ELSE { "replace" }, previous: $previous };
    };
    LET $elsewhere = IF $meeting OR $options.elsewhere = "skip" { fn::calendar_uid_elsewhere($collection, $uid) } ELSE { NONE };
    RETURN { action: IF $elsewhere == NONE { "create" } ELSE { "elsewhere" }, previous: NONE };
} COMMENT "Interne : ce que devient un élément d'un import ($uid, $meeting : il a un organisateur) : { action, previous } ; create, replace, skip (déjà là, gardé), elsewhere (déjà dans un autre agenda du propriétaire), meeting (réunion gérée ici, jamais remplacée : ses invités ont la version de Lyxal)";

DEFINE FUNCTION OVERWRITE fn::calendar_import_plan($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        calendar: { checks: [|$v: any| fn::validation_path_segment($v, 255)], required: true },
        options: { checks: [|$v: any| fn::calendar_import_options_check($v)], required: true },
        items: { checks: [|$v: any| fn::validation_array_length($v, 1, 100), |$v: any| $v.map(|$one| fn::validation_fields_execute($one, {
            uid: { checks: [|$x: any| fn::validation_required_string($x, 1, 1024)], required: true },
            size: { checks: [|$x: any| fn::validation_integer($x, 1, 1073741824)], required: true },
            meeting: { checks: [|$x: any| fn::validation_boolean($x)], required: true }
        }, "reject"))], required: true },
        person: { checks: [|$v: any| fn::calendar_person_check($v)], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::error_result("CALENDAR_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field }); };
    LET $p = $report.value;
    LET $target = fn::calendar_import_target($p.person, $p.calendar);
    IF $target.code IS NOT NONE { RETURN fn::error_result($target.code, $p.language, {}); };
    RETURN fn::result_ok({ items: $p.items.map(|$item| {
        LET $choice = fn::calendar_import_decide($target.collection, $p.options, $item.uid, $item.meeting);
        LET $previous = $choice.previous;
        LET $body = IF $previous != NONE AND $previous.size = $item.size { (SELECT content, sealed_key FROM ONLY type::record("calendar_body", record::id($previous.id))) } ELSE { NONE };
        RETURN { action: $choice.action, object: $previous.id, content: $body.content, sealed_key: $body.sealed_key };
    }) });
} COMMENT "Ce que deviendrait chaque élément d'un lot ({ calendar, options, items ([{ uid, size (avant chiffrement), meeting }], 1 à 100), person }) : { items: [{ action (fn::calendar_import_decide), object (celui qui porte déjà l'UID), content, sealed_key (son texte, s'il a la même taille : l'hôte compare) }] }. Session système, au nom d'une personne qui écrit dans l'agenda";

DEFINE FUNCTION OVERWRITE fn::calendar_import_item_check($v: any) -> object {
    RETURN fn::validation_fields_execute($v, {
        object: { checks: [|$x: any| fn::validation_record($x, "calendar_object")], required: true },
        uid: { checks: [|$x: any| fn::validation_required_string($x, 1, 1024)], required: true },
        component: { checks: [|$x: any| fn::validation_enum($x, ["VEVENT", "VTODO", "VJOURNAL"], true)], required: true },
        size: { checks: [|$x: any| fn::validation_integer($x, 1, 1073741824)], required: true },
        starts_at: { checks: [|$x: any| fn::validation_datetime($x, NONE, NONE)], required: true },
        ends_at: { checks: [|$x: any| fn::validation_datetime($x, NONE, NONE), |$x: any| object::extend(fn::validation_compare($x, $v.starts_at, "gte"), { value: $x })], required: true },
        recurring: { checks: [|$x: any| fn::validation_boolean($x)], required: true },
        alarm: { checks: [|$x: any| fn::validation_boolean($x)], default: false },
        facts: { checks: [|$x: any| fn::calendar_facts_check($x)], required: true },
        meeting: { checks: [|$x: any| fn::validation_boolean($x)], required: true },
        content: { checks: [|$x: any| fn::validation_bytes($x, 1, 1114112)], required: true },
        sealed_key: { checks: [|$x: any| fn::validation_required_string($x, 8, 1024), |$x: any| fn::validation_starts_with($x, ["enc:v2:"], true, false)], required: true }
    }, "reject");
} COMMENT "Interne : contrôle d'un objet d'un lot (fn::calendar_object_put_many)";

DEFINE FUNCTION OVERWRITE fn::calendar_import_write($home: record<calendar_collection>, $options: object, $item: object) -> string {
    -- Relu à chaque élément : numéro, compteurs et volume viennent d'avancer
    LET $collection = (SELECT * FROM ONLY $home);
    LET $choice = fn::calendar_import_decide($collection, $options, $item.uid, $item.meeting);
    IF $choice.action = "meeting" { RETURN "CALENDAR_IMPORT_MEETING"; };
    IF $choice.action IN ["skip", "elsewhere"] { RETURN $choice.action; };
    LET $previous = $choice.previous;
    -- La clé du texte est liée à l'objet : l'identifiant annoncé est celui de la fiche, ou un nouveau
    IF (IF $previous == NONE { record::exists($item.object) } ELSE { $previous.id != $item.object }) { RETURN "CALENDAR_CHANGED"; };
    LET $stored = fn::calendar_object_store($collection, $previous, object::extend($item, {
        name: IF $previous == NONE { string::concat(record::id($item.object), ".ics") } ELSE { $previous.name }, scheduling: false
    }));
    RETURN $stored.code ?? $choice.action;
} COMMENT "Interne : écrit un élément d'un import dans l'agenda $home : create, replace, skip, elsewhere, ou le code de son refus";

DEFINE FUNCTION OVERWRITE fn::calendar_object_put_many($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        calendar: { checks: [|$v: any| fn::validation_path_segment($v, 255)], required: true },
        options: { checks: [|$v: any| fn::calendar_import_options_check($v)], required: true },
        items: { checks: [|$v: any| fn::validation_array_length($v, 1, 100), |$v: any| $v.map(|$one| fn::calendar_import_item_check($one))], required: true },
        person: { checks: [|$v: any| fn::calendar_person_check($v)], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::error_result("CALENDAR_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field }); };
    LET $p = $report.value;
    LET $target = fn::calendar_import_target($p.person, $p.calendar);
    IF $target.code IS NOT NONE { RETURN fn::error_result($target.code, $p.language, {}); };
    RETURN fn::result_ok({ outcomes: $p.items.map(|$item| fn::calendar_import_write($target.collection.id, $p.options, $item)) });
} COMMENT "Écrit un lot d'objets d'un import, tous dans la même transaction ({ calendar, options (fn::calendar_import_options_check), items (1 à 100, fn::calendar_import_item_check : comme fn::calendar_object_put, sans nom ni messages, avec meeting), person }) : { outcomes : pour chaque élément, create, replace, skip, elsewhere, ou le code de son refus, qui ne touche que lui }. N'envoie aucune invitation et n'en prépare aucune. Session système, au nom d'une personne qui écrit dans l'agenda";

DEFINE FUNCTION OVERWRITE fn::calendar_import_progress($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        import: { checks: [|$v: any| fn::validation_record($v, "calendar_import")], required: true },
        total: { checks: [|$v: any| fn::validation_integer($v, 0, 10000)], required: true },
        counts: { checks: [|$v: any| fn::calendar_import_counts_check($v)], required: true },
        issues: { checks: [|$v: any| fn::validation_array_length($v, 0, 100), |$v: any| $v.map(|$one| fn::calendar_import_issue_check($one))], default: [] },
        state: { checks: [|$v: any| fn::validation_enum($v, ["running", "done", "interrupted", "failed"], true)], default: "running" },
        error: { checks: [|$v: any| fn::validation_required_string($v, 1, 128), |$v: any| fn::validation_starts_with($v, ["CALENDAR_"], true, false)] },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::error_result("CALENDAR_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field }); };
    LET $p = $report.value;
    IF !fn::calendar_can({ action: "worker" }) { RETURN fn::error_result("CALENDAR_PERMISSION_DENIED", $p.language, {}); };
    LET $kept = (UPDATE $p.import SET total = $p.total, counts = $p.counts, issues = $p.issues, state = $p.state, error = $p.error, heartbeat_at = time::now() WHERE state = "running" RETURN VALUE id);
    IF array::is_empty($kept) { RETURN fn::error_result("CALENDAR_IMPORT_NOT_FOUND", $p.language, {}); };
    RETURN fn::result_ok({ import: $kept[0] });
} COMMENT "Avance d'un import en cours, ou sa fin ({ import, total, counts et issues depuis le début (appel rejouable), state (running ; done, interrupted, failed : définitif), error }) : { import }. CALENDAR_IMPORT_NOT_FOUND s'il est fini ou effacé : l'hôte s'arrête. Droit : calendar.worker";

DEFINE FUNCTION OVERWRITE fn::calendar_import_get($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        import: { checks: [|$v: any| fn::validation_record($v, "calendar_import")], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::error_result("CALENDAR_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field }); };
    LET $p = $report.value;
    LET $person = fn::calendar_person({});
    IF $person == NONE { RETURN fn::error_result("CALENDAR_PERMISSION_DENIED", $p.language, {}); };
    LET $import = (SELECT * FROM ONLY $p.import);
    IF $import == NONE OR $import.identity != $person.identity OR $import.tenant != $person.tenant { RETURN fn::error_result("CALENDAR_IMPORT_NOT_FOUND", $p.language, {}); };
    LET $lost = $import.state = "running" AND $import.heartbeat_at < time::now() - 2m;
    RETURN fn::result_ok({
        import: $import.id, calendar: $import.calendar, state: IF $lost { "interrupted" } ELSE { $import.state }, error: $import.error, options: $import.options,
        total: $import.total, counts: $import.counts, issues: $import.issues, created_at: $import.created_at, finished_at: $import.finished_at
    });
} COMMENT "Suivi d'un import ({ import }) : { import, calendar, state (running, done, interrupted, failed), error (code de l'arrêt), options, total, counts, issues ([{ rank, code }], 100 au plus), created_at, finished_at }. Droit : la personne qui a remis le fichier, dans la même organisation";
