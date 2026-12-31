-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- FONCTIONS : import d'un fichier
-- MODULE    : lyxal_contacts
-- ============================================================================
-- Appelées par la session de l'hôte, au nom de la personne qui a remis le fichier : son droit est relu à
-- chaque lot. L'hôte demande d'abord ce que deviendra chaque élément (_import_plan) : il compare les textes, que la
-- base ne sait pas lire, et ne scelle que ce qui sera écrit. L'écriture (fn::contacts_card_put_many) décide de nouveau,
-- dans sa transaction.

DEFINE FUNCTION OVERWRITE fn::contacts_import_options_check($v: any) -> object {
    RETURN fn::validation_fields_execute($v, {
        on_duplicate: { checks: [|$x: any| fn::validation_enum($x, ["skip", "replace"], true)], default: "skip" },
        similar: { checks: [|$x: any| fn::validation_enum($x, ["import", "skip"], true)], default: "import" }
    }, "reject");
} COMMENT "Interne : contrôle des choix d'un import ({ on_duplicate (skip, replace), similar (import, skip) })";

DEFINE FUNCTION OVERWRITE fn::contacts_import_counts_check($v: any) -> object {
    LET $count = { checks: [|$x: any| fn::validation_integer($x, 0, 10000)], required: true };
    RETURN fn::validation_fields_execute($v, { created: $count, replaced: $count, unchanged: $count, skipped: $count, similar: $count, refused: $count }, "reject");
} COMMENT "Interne : contrôle des comptes d'un import ({ created, replaced, unchanged, skipped, similar, refused })";

DEFINE FUNCTION OVERWRITE fn::contacts_import_issue_check($v: any) -> object {
    RETURN fn::validation_fields_execute($v, {
        rank: { checks: [|$x: any| fn::validation_integer($x, 1, 10000)], required: true },
        code: { checks: [|$x: any| fn::validation_required_string($x, 1, 128), |$x: any| fn::validation_starts_with($x, ["CONTACTS_"], true, false)], required: true }
    }, "reject");
} COMMENT "Interne : contrôle d'un élément signalé ({ rank, code })";

DEFINE FUNCTION OVERWRITE fn::contacts_import_target($person: any, $key: string) -> object {
    LET $who = fn::contacts_person({ person: $person });
    IF $who == NONE { RETURN { code: "CONTACTS_PERMISSION_DENIED" }; };
    LET $able = fn::auth_members_permitted({ organization: <string> $who.tenant, permission: "contacts.access", identities: [<string> $who.identity] });
    IF !$able.ok OR array::is_empty($able.data) { RETURN { code: "CONTACTS_PERMISSION_DENIED" }; };
    LET $found = fn::contacts_resolve($who, $key);
    IF $found == NONE { RETURN { code: "CONTACTS_NOT_FOUND" }; };
    IF !fn::contacts_level_allows($found.level, "write") { RETURN { code: "CONTACTS_ACCESS_DENIED" }; };
    RETURN { code: NONE, person: $who, book: $found.book };
} COMMENT "Interne : le carnet où une personne ($person, exigée : session système) peut encore importer : { code: NONE, person, book }, ou { code }";

DEFINE FUNCTION OVERWRITE fn::contacts_import_open($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        book: { checks: [|$v: any| fn::validation_path_segment($v, 255)], required: true },
        size: { checks: [|$v: any| fn::validation_integer($v, 1, 20971520)], required: true },
        options: { checks: [|$v: any| fn::contacts_import_options_check($v)], required: true },
        person: { checks: [|$v: any| fn::contacts_person_check($v)], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::error_result("CONTACTS_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field }); };
    LET $p = $report.value;
    LET $target = fn::contacts_import_target($p.person, $p.book);
    IF $target.code IS NOT NONE { RETURN fn::error_result($target.code, $p.language, {}); };
    LET $mine = <string> $target.person.identity;
    LET $running = (SELECT id, heartbeat_at FROM ONLY contacts_import WHERE running_for = $mine LIMIT 1);
    IF $running != NONE {
        IF $running.heartbeat_at > time::now() - 2m { RETURN fn::error_result("CONTACTS_IMPORT_BUSY", $p.language, {}); };
        UPDATE $running.id SET state = "interrupted";
    };
    LET $made = (CREATE ONLY contacts_import CONTENT { tenant: $target.person.tenant, identity: $target.person.identity, book: $p.book, size: $p.size, options: $p.options });
    IF $made == NONE { RETURN fn::error_result("CONTACTS_WRITE_FORBIDDEN", $p.language, { table: "contacts_import" }); };
    RETURN fn::result_ok({ import: $made.id });
} COMMENT "Ouvre le suivi d'un fichier reçu ({ book, size (20 Mio au plus), options (fn::contacts_import_options_check), person }) : { import }. Un import sans signe de vie depuis 2 minutes est d'abord dit interrompu. CONTACTS_IMPORT_BUSY si la personne en a un autre en cours. Session système, au nom d'une personne qui écrit dans le carnet";

DEFINE FUNCTION OVERWRITE fn::contacts_card_similar($book: record<contacts_book>, $display_name: string, $emails: array) -> bool {
    IF $display_name = "" OR array::is_empty($emails) { RETURN false; };
    LET $sought = $emails.map(|$one| string::lowercase($one));
    RETURN (SELECT VALUE emails FROM contacts_card WHERE book = $book AND display_name = $display_name LIMIT 100).any(|$known| $known.map(|$one| string::lowercase($one)) CONTAINSANY $sought);
} COMMENT "Interne : vrai si le carnet a déjà un contact du même nom qui partage une adresse électronique (100 homonymes regardés)";

DEFINE FUNCTION OVERWRITE fn::contacts_import_decide($book: record<contacts_book>, $options: object, $item: object) -> object {
    LET $uid = $item.uid;
    LET $previous = (SELECT * FROM ONLY contacts_card WHERE book = $book AND uid = $uid LIMIT 1);
    IF $previous != NONE { RETURN { action: IF $options.on_duplicate = "skip" { "skip" } ELSE { "replace" }, previous: $previous, similar: false }; };
    LET $similar = fn::contacts_card_similar($book, $item.display_name, $item.emails);
    RETURN { action: IF $similar AND $options.similar = "skip" { "skip" } ELSE { "create" }, previous: NONE, similar: $similar };
} COMMENT "Interne : ce que devient un contact d'un import ($item : { uid, display_name, emails }) : { action (create, replace, skip : gardé tel quel, ou semblable ignoré), previous, similar }";

DEFINE FUNCTION OVERWRITE fn::contacts_import_plan($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        book: { checks: [|$v: any| fn::validation_path_segment($v, 255)], required: true },
        options: { checks: [|$v: any| fn::contacts_import_options_check($v)], required: true },
        items: { checks: [|$v: any| fn::validation_array_length($v, 1, 100), |$v: any| $v.map(|$one| fn::validation_fields_execute($one, {
            uid: { checks: [|$x: any| fn::validation_required_string($x, 1, 1024)], required: true },
            size: { checks: [|$x: any| fn::validation_integer($x, 1, 1073741824)], required: true },
            display_name: { checks: [|$x: any| fn::validation_max_length($x, 255)], required: true },
            emails: { checks: [|$x: any| fn::validation_array_of_strings($x, true, NONE, 320), |$x: any| fn::validation_array_length($x, 0, 50)], default: [] }
        }, "reject"))], required: true },
        person: { checks: [|$v: any| fn::contacts_person_check($v)], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::error_result("CONTACTS_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field }); };
    LET $p = $report.value;
    LET $target = fn::contacts_import_target($p.person, $p.book);
    IF $target.code IS NOT NONE { RETURN fn::error_result($target.code, $p.language, {}); };
    LET $home = $target.book.id;
    RETURN fn::result_ok({ items: $p.items.map(|$item| {
        LET $choice = fn::contacts_import_decide($home, $p.options, $item);
        LET $previous = $choice.previous;
        LET $body = IF $previous != NONE AND $previous.size = $item.size { (SELECT content, sealed_key FROM ONLY type::record("contacts_body", record::id($previous.id))) } ELSE { NONE };
        RETURN { action: $choice.action, similar: $choice.similar, card: $previous.id, content: $body.content, sealed_key: $body.sealed_key };
    }) });
} COMMENT "Ce que deviendrait chaque contact d'un lot ({ book, options, items ([{ uid, size (avant chiffrement), display_name, emails }], 1 à 100), person }) : { items: [{ action, similar (fn::contacts_import_decide), card (celui qui porte déjà l'UID), content, sealed_key (son texte, s'il a la même taille : l'hôte compare) }] }. Session système, au nom d'une personne qui écrit dans le carnet";

DEFINE FUNCTION OVERWRITE fn::contacts_import_item_check($v: any) -> object {
    RETURN fn::validation_fields_execute($v, {
        card: { checks: [|$x: any| fn::validation_record($x, "contacts_card")], required: true },
        uid: { checks: [|$x: any| fn::validation_required_string($x, 1, 1024)], required: true },
        kind: { checks: [|$x: any| fn::validation_enum($x, ["individual", "group", "org", "location", "device", "application"], true)], required: true },
        display_name: { checks: [|$x: any| fn::validation_max_length($x, 255)], required: true },
        given: { checks: [|$x: any| fn::validation_max_length($x, 255)] },
        surname: { checks: [|$x: any| fn::validation_max_length($x, 255)] },
        card_created: { checks: [|$x: any| fn::validation_datetime($x, NONE, NONE)] },
        card_updated: { checks: [|$x: any| fn::validation_datetime($x, NONE, NONE)] },
        organization: { checks: [|$x: any| fn::validation_max_length($x, 255)] },
        emails: { checks: [|$x: any| fn::validation_array_of_strings($x, true, NONE, 320), |$x: any| fn::validation_array_length($x, 0, 50)], default: [] },
        members: { checks: [|$x: any| fn::validation_array_length($x, 0, 5000), |$x: any| object::extend(fn::validation_array_of_strings($x, true, NONE, 1024), { value: $x })], default: [] },
        size: { checks: [|$x: any| fn::validation_integer($x, 1, 1073741824)], required: true },
        content: { checks: [|$x: any| fn::validation_bytes($x, 1, 1114112)], required: true },
        sealed_key: { checks: [|$x: any| fn::validation_required_string($x, 8, 1024), |$x: any| fn::validation_starts_with($x, ["enc:v2:"], true, false)], required: true }
    }, "reject");
} COMMENT "Interne : contrôle d'un contact d'un lot (fn::contacts_card_put_many)";

DEFINE FUNCTION OVERWRITE fn::contacts_import_write($home: record<contacts_book>, $options: object, $item: object) -> object {
    LET $choice = fn::contacts_import_decide($home, $options, $item);
    IF $choice.action = "skip" { RETURN { outcome: "skip", similar: $choice.similar }; };
    LET $previous = $choice.previous;
    -- La clé du texte est liée au contact : l'identifiant annoncé est celui de la fiche, ou un nouveau
    IF (IF $previous == NONE { record::exists($item.card) } ELSE { $previous.id != $item.card }) { RETURN { outcome: "CONTACTS_CHANGED", similar: false }; };
    -- Relu à chaque contact : numéro, compteurs et volume viennent d'avancer
    LET $stored = fn::contacts_card_store((SELECT * FROM ONLY $home), $previous, object::extend($item, {
        name: IF $previous == NONE { string::concat(record::id($item.card), ".vcf") } ELSE { $previous.name }
    }));
    RETURN IF $stored.code IS NONE { { outcome: $choice.action, similar: $choice.similar } } ELSE { { outcome: $stored.code, similar: false } };
} COMMENT "Interne : écrit un contact d'un import dans le carnet $home : { outcome (create, replace, skip, ou le code du refus), similar }";

DEFINE FUNCTION OVERWRITE fn::contacts_card_put_many($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        book: { checks: [|$v: any| fn::validation_path_segment($v, 255)], required: true },
        options: { checks: [|$v: any| fn::contacts_import_options_check($v)], required: true },
        items: { checks: [|$v: any| fn::validation_array_length($v, 1, 100), |$v: any| $v.map(|$one| fn::contacts_import_item_check($one))], required: true },
        person: { checks: [|$v: any| fn::contacts_person_check($v)], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::error_result("CONTACTS_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field }); };
    LET $p = $report.value;
    LET $target = fn::contacts_import_target($p.person, $p.book);
    IF $target.code IS NOT NONE { RETURN fn::error_result($target.code, $p.language, {}); };
    RETURN fn::result_ok({ outcomes: $p.items.map(|$item| fn::contacts_import_write($target.book.id, $p.options, $item)) });
} COMMENT "Écrit un lot de contacts d'un import, tous dans la même transaction ({ book, options (fn::contacts_import_options_check), items (1 à 100, fn::contacts_import_item_check : comme fn::contacts_card_put, sans nom), person }) : { outcomes: [{ outcome (create, replace, skip, ou le code de son refus, qui ne touche que lui), similar (même nom et même adresse qu'un autre contact) }] }. Session système, au nom d'une personne qui écrit dans le carnet";

DEFINE FUNCTION OVERWRITE fn::contacts_import_progress($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        import: { checks: [|$v: any| fn::validation_record($v, "contacts_import")], required: true },
        total: { checks: [|$v: any| fn::validation_integer($v, 0, 10000)], required: true },
        counts: { checks: [|$v: any| fn::contacts_import_counts_check($v)], required: true },
        issues: { checks: [|$v: any| fn::validation_array_length($v, 0, 100), |$v: any| $v.map(|$one| fn::contacts_import_issue_check($one))], default: [] },
        state: { checks: [|$v: any| fn::validation_enum($v, ["running", "done", "interrupted", "failed"], true)], default: "running" },
        error: { checks: [|$v: any| fn::validation_required_string($v, 1, 128), |$v: any| fn::validation_starts_with($v, ["CONTACTS_"], true, false)] },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::error_result("CONTACTS_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field }); };
    LET $p = $report.value;
    IF !fn::contacts_can({ action: "worker" }) { RETURN fn::error_result("CONTACTS_PERMISSION_DENIED", $p.language, {}); };
    LET $kept = (UPDATE $p.import SET total = $p.total, counts = $p.counts, issues = $p.issues, state = $p.state, error = $p.error, heartbeat_at = time::now() WHERE state = "running" RETURN VALUE id);
    IF array::is_empty($kept) { RETURN fn::error_result("CONTACTS_IMPORT_NOT_FOUND", $p.language, {}); };
    RETURN fn::result_ok({ import: $kept[0] });
} COMMENT "Avance d'un import en cours, ou sa fin ({ import, total, counts et issues depuis le début (appel rejouable), state (running ; done, interrupted, failed : définitif), error }) : { import }. CONTACTS_IMPORT_NOT_FOUND s'il est fini ou effacé : l'hôte s'arrête. Droit : contacts.worker";

DEFINE FUNCTION OVERWRITE fn::contacts_import_get($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        import: { checks: [|$v: any| fn::validation_record($v, "contacts_import")], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::error_result("CONTACTS_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field }); };
    LET $p = $report.value;
    LET $person = fn::contacts_person({});
    IF $person == NONE { RETURN fn::error_result("CONTACTS_PERMISSION_DENIED", $p.language, {}); };
    LET $import = (SELECT * FROM ONLY $p.import);
    IF $import == NONE OR $import.identity != $person.identity OR $import.tenant != $person.tenant { RETURN fn::error_result("CONTACTS_IMPORT_NOT_FOUND", $p.language, {}); };
    LET $lost = $import.state = "running" AND $import.heartbeat_at < time::now() - 2m;
    RETURN fn::result_ok({
        import: $import.id, book: $import.book, state: IF $lost { "interrupted" } ELSE { $import.state }, error: $import.error, options: $import.options,
        total: $import.total, counts: $import.counts, issues: $import.issues, created_at: $import.created_at, finished_at: $import.finished_at
    });
} COMMENT "Suivi d'un import ({ import }) : { import, book, state (running, done, interrupted, failed), error (code de l'arrêt), options, total, counts, issues ([{ rank, code }], 100 au plus), created_at, finished_at }. Droit : la personne qui a remis le fichier, dans la même organisation";
