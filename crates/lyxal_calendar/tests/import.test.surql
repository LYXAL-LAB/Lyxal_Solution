-- lyxal-test: assertions
-- Import d'un fichier d'agenda : ouverture, un seul à la fois, décisions, écriture par lot, refus par élément,
-- limites, droits, suivi, événement, maintenance. Aucune invitation n'en part.
--
-- identité admin: { "id": "auth_session:admin", "pv": 1, "permissions": ["calendar.access", "calendar.manage", "auth.member.read"] }
-- identité jean: { "id": "auth_session:jean", "pv": 1, "permissions": ["calendar.access"] }
-- identité marie: { "id": "auth_session:marie", "pv": 1, "permissions": ["calendar.access"] }
-- identité membre: { "id": "auth_session:membre", "pv": 1, "permissions": [] }
-- identité autre: { "id": "auth_session:autre", "pv": 1, "permissions": ["calendar.access", "calendar.manage", "auth.member.read"] }
-- identité worker: { "id": "auth_session:worker", "pv": 1, "permissions": ["calendar.worker", "auth.organization.manage"] }
-- identité plateforme: { "id": "auth_session:plateforme", "pv": 1, "permissions": ["calendar.installation.manage"] }

-- préparation: organisations, identités, sessions, aides
{
    CREATE auth_organization:alpha CONTENT { slug: "alpha", name: "Alpha BTP" };
    CREATE auth_organization:beta CONTENT { slug: "beta", name: "Beta Bois" };
    FOR $person IN [["admin", "alpha"], ["jean", "alpha"], ["marie", "alpha"], ["membre", "alpha"], ["autre", "beta"]] {
        LET $identity = type::record("auth_identity", $person[0]);
        LET $organization = type::record("auth_organization", $person[1]);
        CREATE $identity CONTENT { schema: auth_identity_schema:default_v1, traits: { email: string::concat($person[0], "@lyxal.test") } };
        RELATE $identity->auth_member_of->$organization;
        CREATE type::record("auth_session", $person[0]) CONTENT { identity: $identity, organization: $organization, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d };
    };
    FOR $name IN ["worker", "plateforme"] {
        CREATE type::record("auth_identity", $name) CONTENT { schema: auth_identity_schema:default_v1, traits: { email: string::concat($name, "@lyxal.test") } };
        CREATE type::record("auth_session", $name) CONTENT { identity: type::record("auth_identity", $name), idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d };
    };
    -- Rôle qui donne calendar.access : le droit de la personne est relu en base par l'import
    FOR $one IN [["alpha", ["admin", "jean", "marie"]], ["beta", ["autre"]]] {
        LET $role = type::record("auth_role", $one[0]);
        CREATE $role CONTENT { tenant: type::record("auth_organization", $one[0]), scope: "organization", key: "agenda", name: "Agenda" };
        RELATE $role->auth_role_grants->auth_permission:⟨calendar.access⟩;
        FOR $name IN $one[1] {
            LET $member = (SELECT VALUE id FROM ONLY auth_member_of WHERE in = type::record("auth_identity", $name) LIMIT 1);
            RELATE $member->auth_has_role->$role;
        };
    };
    DEFINE TABLE OVERWRITE passe SCHEMALESS PERMISSIONS FULL;
    DEFINE FUNCTION OVERWRITE fn::essai_qui($name: string) -> object {
        RETURN { identity: string::concat("auth_identity:", $name), tenant: IF $name = "autre" { "auth_organization:beta" } ELSE { "auth_organization:alpha" } };
    };
    DEFINE FUNCTION OVERWRITE fn::essai_objet($uid: string, $extra: object) -> object {
        RETURN object::extend({
            object: string::concat("calendar_object:", rand::string(20)), uid: $uid, component: "VEVENT", size: 100, starts_at: d"2027-01-10T09:00:00Z", ends_at: d"2027-01-10T10:00:00Z",
            recurring: false, facts: { privacy: "public", instances: [], exact: false }, meeting: false, content: <bytes> "chiffre", sealed_key: "enc:v2:essai:QUJD"
        }, $extra);
    };
    DEFINE FUNCTION OVERWRITE fn::essai_lot($name: string, $options: object, $items: array) -> object {
        RETURN fn::calendar_object_put_many({ calendar: "a", options: $options, items: $items, person: fn::essai_qui($name) });
    };
    DEFINE FUNCTION OVERWRITE fn::essai_ouvre($name: string, $extra: object) -> object {
        RETURN fn::calendar_import_open(object::extend({ calendar: "a", size: 1000, options: {}, person: fn::essai_qui($name) }, $extra));
    };
};

-- préparation: agendas de jean, partagés à marie en écriture (a) ; réunion gérée ici et objet d'un autre agenda
{
    LET $p = { identity: auth_identity:jean, tenant: auth_organization:alpha };
    LET $a = fn::calendar_collection_insert($p, "a", "A", {});
    fn::calendar_collection_insert($p, "b", "B", {});
    LET $m = { identity: auth_identity:marie, tenant: auth_organization:alpha };
    fn::calendar_collection_insert($m, "m", "M", {});
    LET $put = |$calendar: string, $name: string, $scheduling: bool| fn::calendar_object_put({
        calendar: $calendar, name: $name, object: string::concat("calendar_object:", $name), uid: $name, component: "VEVENT", size: 100, starts_at: d"2027-01-10T09:00:00Z",
        ends_at: d"2027-01-10T10:00:00Z", recurring: false, facts: { privacy: "public", instances: [], exact: false }, content: <bytes> "chiffre", sealed_key: "enc:v2:essai:QUJD", scheduling: $scheduling, person: fn::essai_qui("jean")
    });
    LET $made = [$put("a", "reunion", true), $put("b", "ailleurs", false)];
    IF !$made.all(|$one| $one.ok) { THROW <string> $made; };
};

-- test: contrôles des choix, des comptes, des signalements et d'un élément
RETURN fn::calendar_import_options_check({}).value == { on_duplicate: "skip", elsewhere: "skip" }
    AND !fn::calendar_import_options_check({ on_duplicate: "merge" }).valid AND !fn::calendar_import_options_check({ similar: "skip" }).valid
    AND fn::calendar_import_counts_check({ created: 1, replaced: 0, unchanged: 0, skipped: 0, elsewhere: 0, refused: 0 }).valid AND !fn::calendar_import_counts_check({ created: 1 }).valid
    AND fn::calendar_import_issue_check({ rank: 1, code: "CALENDAR_IMPORT_MEETING" }).valid AND !fn::calendar_import_issue_check({ rank: 0, code: "CALENDAR_X" }).valid
    AND !fn::calendar_import_issue_check({ rank: 1, code: "Réunion secrète" }).valid
    AND fn::calendar_import_item_check(fn::essai_objet("x", {})).valid
    AND [{ ends_at: d"2026-01-01T00:00:00Z" }, { component: "VFREEBUSY" }, { sealed_key: "clair" }, { meeting: NONE }, { nom: 1 }, { size: 0 }].all(|$bad| !fn::calendar_import_item_check(fn::essai_objet("x", $bad)).valid);

-- test: où une personne peut importer : son agenda ; ni celui d'un étranger, ni sans droit, ni dans une autre organisation
RETURN fn::calendar_import_target({ identity: auth_identity:jean, tenant: auth_organization:alpha }, "a").collection.owner == auth_identity:jean
    AND fn::calendar_import_target({ identity: auth_identity:marie, tenant: auth_organization:alpha }, "a").code == "CALENDAR_NOT_FOUND"
    AND fn::calendar_import_target({ identity: auth_identity:jean, tenant: auth_organization:beta }, "a").code == "CALENDAR_PERMISSION_DENIED"
    AND fn::calendar_import_target({ identity: auth_identity:membre, tenant: auth_organization:alpha }, "a").code == "CALENDAR_PERMISSION_DENIED"
    AND fn::calendar_import_target(NONE, "a").code == "CALENDAR_PERMISSION_DENIED";

-- test: décision par élément
{
    LET $c = (SELECT * FROM ONLY calendar_collection WHERE owner = auth_identity:jean AND id = (SELECT VALUE collection FROM ONLY calendar_object:reunion) LIMIT 1);
    LET $decide = |$options: object, $uid: string, $meeting: bool| fn::calendar_import_decide($c, fn::calendar_import_options_check($options).value, $uid, $meeting).action;
    RETURN $decide({}, "neuf", false) == "create" AND $decide({}, "reunion", false) == "skip" AND $decide({ on_duplicate: "replace" }, "reunion", false) == "meeting"
        AND $decide({}, "ailleurs", false) == "elsewhere" AND $decide({ elsewhere: "import" }, "ailleurs", false) == "create" AND $decide({ elsewhere: "import" }, "ailleurs", true) == "elsewhere";
};

-- test: ouverture : un suivi en cours, un seul par personne ; un import muet depuis deux minutes laisse la place
{
    LET $first = fn::essai_ouvre("jean", {});
    LET $second = fn::essai_ouvre("jean", { options: { on_duplicate: "replace" } });
    LET $other = fn::essai_ouvre("marie", { calendar: "m" });
    UPDATE $first.data.import SET heartbeat_at = time::now() - 3m;
    LET $third = fn::essai_ouvre("jean", {});
    LET $old = (SELECT * FROM ONLY $first.data.import);
    LET $row = (SELECT * FROM ONLY $third.data.import);
    CREATE passe:suivi SET import = <string> $third.data.import, perdu = <string> $first.data.import;
    RETURN $first.ok AND $second.error.code == "CALENDAR_IMPORT_BUSY" AND $other.ok AND $third.ok AND $old.state == "interrupted" AND $old.running_for == NONE AND $old.finished_at != NONE
        AND $row.{ state, total, options, issues, finished_at, calendar } == { state: "running", total: 0, options: { on_duplicate: "skip", elsewhere: "skip" }, issues: [], finished_at: NONE, calendar: "a" };
};

-- test: refus à l'ouverture : entrées, taille, agenda inconnu, personne sans droit
RETURN [{ size: 20971521 }, { size: 0 }, { options: NONE }, { options: { elsewhere: 1 } }, { calendar: "a/b" }, { person: NONE }, { person: { identity: "auth_identity:jean" } }]
        .all(|$bad| fn::essai_ouvre("jean", $bad).error.code == "CALENDAR_INVALID_PARAMETERS")
    AND fn::essai_ouvre("jean", { calendar: "z" }).error.code == "CALENDAR_NOT_FOUND" AND fn::essai_ouvre("membre", {}).error.code == "CALENDAR_PERMISSION_DENIED"
    AND fn::essai_ouvre("autre", {}).error.code == "CALENDAR_NOT_FOUND";

-- test: une personne n'appelle ni l'ouverture, ni les lots, ni l'avance, même pour elle-même
-- en tant que: jean
RETURN fn::essai_ouvre("jean", {}).error.code == "CALENDAR_PERMISSION_DENIED"
    AND fn::essai_lot("jean", {}, [fn::essai_objet("pirate", {})]).error.code == "CALENDAR_PERMISSION_DENIED"
    AND fn::calendar_import_plan({ calendar: "a", options: {}, items: [{ uid: "x", size: 1, meeting: false }], person: fn::essai_qui("jean") }).error.code == "CALENDAR_PERMISSION_DENIED"
    AND fn::calendar_import_progress({ import: (SELECT VALUE import FROM ONLY passe:suivi), total: 1, counts: { created: 1, replaced: 0, unchanged: 0, skipped: 0, elsewhere: 0, refused: 0 } }).error.code == "CALENDAR_PERMISSION_DENIED"
    AND (CREATE calendar_import CONTENT { tenant: auth_organization:alpha, identity: auth_identity:jean, calendar: "a", size: 1, options: { on_duplicate: "skip", elsewhere: "skip" } }) == []
    AND (UPDATE calendar_import SET state = "done") == [] AND (DELETE calendar_import RETURN BEFORE) == [];

-- test: lot : créés, gardés, déjà ailleurs ; un refus ne touche que lui ; numéros et compteurs justes ; aucun message
{
    LET $before_rows = array::len(SELECT VALUE id FROM calendar_message);
    LET $done = fn::essai_lot("jean", {}, [
        fn::essai_objet("un", { object: "calendar_object:premier" }), fn::essai_objet("reunion", {}), fn::essai_objet("ailleurs", {}), fn::essai_objet("gros", { size: 2000000 }), fn::essai_objet("un", {}),
        fn::essai_objet("deux", { meeting: true, recurring: true }), fn::essai_objet("vole", { object: "calendar_object:reunion" })
    ]);
    LET $home = (SELECT VALUE collection FROM ONLY calendar_object:reunion);
    LET $c = (SELECT * FROM ONLY $home);
    LET $rows = (SELECT * FROM calendar_object WHERE collection = $home ORDER BY seq);
    RETURN $done.data.outcomes == ["create", "skip", "elsewhere", "CALENDAR_OBJECT_TOO_LARGE", "skip", "create", "CALENDAR_CHANGED"]
        AND $rows.uid == ["reunion", "un", "deux"] AND $rows.seq == [1, 2, 3] AND $rows[1].name == "premier.ics" AND $rows.schedule_seq == [1, NONE, NONE] AND $rows[2].recurring
        AND $c.{ seq, object_count, total_size } == { seq: 3, object_count: 3, total_size: 300 } AND array::len(SELECT VALUE id FROM calendar_body WHERE collection = $home) == 3
        AND array::len(SELECT VALUE id FROM calendar_message) == $before_rows;
};

-- test: remplacement : même fiche, même nom, numéro avancé ; réunion gérée ici jamais remplacée ; déjà ailleurs importé sur demande
{
    LET $options = { on_duplicate: "replace", elsewhere: "import" };
    LET $done = fn::essai_lot("jean", $options, [
        fn::essai_objet("un", { object: "calendar_object:premier", size: 50, content: <bytes> "neuf" }), fn::essai_objet("un", {}), fn::essai_objet("reunion", { object: "calendar_object:reunion" }),
        fn::essai_objet("ailleurs", {}), fn::essai_objet("ailleurs2", {})
    ]);
    LET $row = (SELECT * FROM ONLY calendar_object:premier);
    RETURN $done.data.outcomes == ["replace", "CALENDAR_CHANGED", "CALENDAR_IMPORT_MEETING", "create", "create"] AND $row.{ name, seq, size } == { name: "premier.ics", seq: 4, size: 50 }
        AND (SELECT VALUE content FROM ONLY calendar_body:premier) == <bytes> "neuf" AND (SELECT VALUE content FROM ONLY calendar_body:reunion) == <bytes> "chiffre";
};

-- test: plan : décision et texte seulement s'il a la même taille
{
    LET $done = fn::calendar_import_plan({ calendar: "a", options: {}, person: fn::essai_qui("jean"), items: [
        { uid: "un", size: 50, meeting: false }, { uid: "un", size: 51, meeting: false }, { uid: "neuf", size: 10, meeting: true }
    ] }).data.items;
    LET $home = (SELECT VALUE collection FROM ONLY calendar_object:reunion);
    RETURN $done == [
            { action: "skip", object: calendar_object:premier, content: <bytes> "neuf", sealed_key: "enc:v2:essai:QUJD" },
            { action: "skip", object: calendar_object:premier, content: NONE, sealed_key: NONE }, { action: "create", object: NONE, content: NONE, sealed_key: NONE }
        ] AND fn::calendar_import_write($home, { on_duplicate: "skip", elsewhere: "skip" }, fn::essai_objet("un", {})) == "skip"
        AND fn::calendar_import_plan({ calendar: "a", options: {}, person: fn::essai_qui("jean"), items: [] }).error.code == "CALENDAR_INVALID_PARAMETERS"
        AND fn::calendar_import_plan({ calendar: "a", options: {}, person: fn::essai_qui("marie"), items: [{ uid: "un", size: 50, meeting: false }] }).error.code == "CALENDAR_NOT_FOUND";
};

-- test: lot refusé en entier : entrées, étranger, personne sans droit
RETURN fn::essai_lot("jean", {}, []).error.code == "CALENDAR_INVALID_PARAMETERS" AND fn::essai_lot("jean", {}, [fn::essai_objet("x", { name: "x.ics" })]).error.code == "CALENDAR_INVALID_PARAMETERS"
    AND fn::essai_lot("marie", {}, [fn::essai_objet("x", {})]).error.code == "CALENDAR_NOT_FOUND" AND fn::essai_lot("membre", {}, [fn::essai_objet("x", {})]).error.code == "CALENDAR_PERMISSION_DENIED"
    AND (SELECT VALUE id FROM calendar_object WHERE uid = "x") == [];

-- test: agenda partagé : le lecteur ne peut pas importer, le délégué si
{
    LET $home = (SELECT VALUE collection FROM ONLY calendar_object:reunion);
    LET $link = (RELATE ONLY auth_identity:marie->calendar_access->$home CONTENT { tenant: auth_organization:alpha, level: "read", name: "A", granted_by: auth_identity:jean });
    CREATE calendar_view CONTENT { tenant: auth_organization:alpha, identity: auth_identity:marie, collection: $home, key: "partage", name: "A" };
    LET $put = || fn::calendar_object_put_many({ calendar: "partage", options: {}, items: [fn::essai_objet("de-marie", {})], person: fn::essai_qui("marie") });
    LET $reader = $put();
    UPDATE $link.id SET level = "write";
    LET $writer = $put();
    RETURN $reader.error.code == "CALENDAR_ACCESS_DENIED" AND $writer.data.outcomes == ["create"];
};

-- test: agenda plein : l'élément de trop est refusé, le reste gardé
{
    LET $home = (SELECT VALUE collection FROM ONLY calendar_object:reunion);
    LET $count = (SELECT VALUE object_count FROM ONLY $home);
    fn::calendar_settings_set({ tenant: "auth_organization:alpha", max_objects: 100 });
    UPDATE $home SET object_count = 99;
    LET $done = fn::essai_lot("jean", {}, [fn::essai_objet("dernier", {}), fn::essai_objet("de-trop", {})]);
    UPDATE $home SET object_count = $count + 1;
    fn::calendar_settings_set({ tenant: "auth_organization:alpha", max_objects: 10000 });
    RETURN $done.data.outcomes == ["create", "CALENDAR_OBJECT_LIMIT"];
};

-- test: avance rejouable, puis fin : comptes, signalements, événement sans donnée ; plus rien après la fin
{
    LET $import = (SELECT VALUE import FROM ONLY passe:suivi);
    LET $counts = { created: 4, replaced: 1, unchanged: 0, skipped: 2, elsewhere: 1, refused: 2 };
    LET $issues = [{ rank: 4, code: "CALENDAR_OBJECT_TOO_LARGE" }, { rank: 9, code: "CALENDAR_IMPORT_ITEM_INVALID" }];
    LET $sent = || array::len(SELECT VALUE id FROM event_outbox WHERE event_type = "calendar.import.finished" AND payload.import_id = $import);
    LET $step = || fn::calendar_import_progress({ import: $import, total: 10, counts: $counts, issues: $issues });
    LET $twice = [$step(), $step()];
    LET $quiet = $sent();
    LET $end = fn::calendar_import_progress({ import: $import, total: 10, counts: $counts, issues: $issues, state: "failed", error: "CALENDAR_OBJECT_LIMIT" });
    LET $late = $step();
    LET $payload = (SELECT VALUE payload FROM ONLY event_outbox WHERE event_type = "calendar.import.finished" AND payload.import_id = $import LIMIT 1);
    RETURN $twice.all(|$one| $one.ok) AND $quiet == 0 AND $end.ok AND $late.error.code == "CALENDAR_IMPORT_NOT_FOUND" AND $sent() == 1
        AND object::keys($payload) == ["counts", "error", "identity", "import_id", "state", "tenant", "total"] AND $payload.counts == $counts AND $payload.state == "failed"
        AND fn::calendar_import_progress({ import: $import, total: 1, counts: $counts, error: "Réunion de Marie" }).error.code == "CALENDAR_INVALID_PARAMETERS";
};

-- test: suivi : lu par son auteur
-- en tant que: jean
{
    LET $suivi = (SELECT * FROM ONLY passe:suivi);
    LET $read = fn::calendar_import_get({ import: $suivi.import }).data;
    RETURN $read.{ calendar, state, error, total } == { calendar: "a", state: "failed", error: "CALENDAR_OBJECT_LIMIT", total: 10 } AND $read.counts.created == 4 AND $read.issues[1] == { rank: 9, code: "CALENDAR_IMPORT_ITEM_INVALID" }
        AND $read.finished_at != NONE AND fn::calendar_import_get({ import: $suivi.perdu }).data.state == "interrupted" AND array::len(SELECT * FROM calendar_import) == 2
        AND fn::calendar_import_get({ import: "calendar_import:absent" }).error.code == "CALENDAR_IMPORT_NOT_FOUND" AND fn::calendar_import_get({ import: "calendar_object:x" }).error.code == "CALENDAR_INVALID_PARAMETERS";
};

-- test: suivi : invisible pour une collègue
-- en tant que: marie
RETURN fn::calendar_import_get({ import: (SELECT VALUE import FROM ONLY passe:suivi) }).error.code == "CALENDAR_IMPORT_NOT_FOUND" AND (SELECT VALUE identity FROM calendar_import).all(|$one| $one == auth_identity:marie);

-- test: suivi : invisible pour une administratrice et pour une autre organisation
-- en tant que: admin
RETURN fn::calendar_import_get({ import: (SELECT VALUE import FROM ONLY passe:suivi) }).error.code == "CALENDAR_IMPORT_NOT_FOUND" AND (SELECT * FROM calendar_import) == [];

-- test: suivi : refusé sans le droit d'avoir des agendas
-- en tant que: membre
RETURN fn::calendar_import_get({ import: (SELECT VALUE import FROM ONLY passe:suivi) }).error.code == "CALENDAR_PERMISSION_DENIED" AND (SELECT * FROM calendar_import) == [];

-- test: maintenance : import muet interrompu, suivi de plus de trente jours effacé
-- en tant que: worker
{
    LET $running = (SELECT VALUE id FROM ONLY calendar_import WHERE state = "running" LIMIT 1);
    LET $idle = fn::calendar_purge({ step: "imports" }).data.done;
    UPDATE $running SET heartbeat_at = time::now() - 3m;
    LET $step = fn::calendar_purge({ step: "imports" }).data;
    RETURN $idle == 0 AND $step == { done: 1, after: NONE, more: false } AND (SELECT VALUE state FROM ONLY $running) == "interrupted";
};

-- test: maintenance : conservation
{
    LET $old = (CREATE ONLY calendar_import CONTENT { tenant: auth_organization:alpha, identity: auth_identity:admin, calendar: "a", size: 1, state: "done", options: { on_duplicate: "skip", elsewhere: "skip" }, created_at: time::now() - 31d }).id;
    LET $kept = array::len(SELECT VALUE id FROM calendar_import) - 1;
    LET $step = fn::calendar_purge({ step: "imports" }).data;
    RETURN $step.done == 1 AND !record::exists($old) AND array::len(SELECT VALUE id FROM calendar_import) == $kept;
};
