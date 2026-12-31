-- lyxal-test: assertions
-- Import d'un fichier de contacts : ouverture, un seul à la fois, décisions, contact semblable, écriture par
-- lot, refus par élément, limites, droits, suivi, événement, maintenance.
--
-- identité admin: { "id": "auth_session:admin", "pv": 1, "permissions": ["contacts.access", "contacts.manage", "auth.member.read"] }
-- identité jean: { "id": "auth_session:jean", "pv": 1, "permissions": ["contacts.access"] }
-- identité marie: { "id": "auth_session:marie", "pv": 1, "permissions": ["contacts.access"] }
-- identité membre: { "id": "auth_session:membre", "pv": 1, "permissions": [] }
-- identité autre: { "id": "auth_session:autre", "pv": 1, "permissions": ["contacts.access", "contacts.manage", "auth.member.read"] }
-- identité worker: { "id": "auth_session:worker", "pv": 1, "permissions": ["contacts.worker", "auth.organization.manage"] }
-- identité plateforme: { "id": "auth_session:plateforme", "pv": 1, "permissions": ["contacts.installation.manage"] }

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
    -- Rôle qui donne contacts.access : le droit de la personne est relu en base par l'import
    FOR $one IN [["alpha", ["admin", "jean", "marie"]], ["beta", ["autre"]]] {
        LET $role = type::record("auth_role", $one[0]);
        CREATE $role CONTENT { tenant: type::record("auth_organization", $one[0]), scope: "organization", key: "contacts", name: "Contacts" };
        RELATE $role->auth_role_grants->auth_permission:⟨contacts.access⟩;
        FOR $name IN $one[1] {
            LET $member = (SELECT VALUE id FROM ONLY auth_member_of WHERE in = type::record("auth_identity", $name) LIMIT 1);
            RELATE $member->auth_has_role->$role;
        };
    };
    DEFINE TABLE OVERWRITE passe SCHEMALESS PERMISSIONS FULL;
    DEFINE FUNCTION OVERWRITE fn::essai_qui($name: string) -> object {
        RETURN { identity: string::concat("auth_identity:", $name), tenant: IF $name = "autre" { "auth_organization:beta" } ELSE { "auth_organization:alpha" } };
    };
    DEFINE FUNCTION OVERWRITE fn::essai_contact($uid: string, $extra: object) -> object {
        RETURN object::extend({
            card: string::concat("contacts_card:", rand::string(20)), uid: $uid, kind: "individual", display_name: $uid, emails: [string::concat($uid, "@exemple.test")], size: 100,
            content: <bytes> "chiffre", sealed_key: "enc:v2:essai:QUJD"
        }, $extra);
    };
    DEFINE FUNCTION OVERWRITE fn::essai_lot($name: string, $options: object, $items: array) -> object {
        RETURN fn::contacts_card_put_many({ book: "a", options: $options, items: $items, person: fn::essai_qui($name) });
    };
    DEFINE FUNCTION OVERWRITE fn::essai_ouvre($name: string, $extra: object) -> object {
        RETURN fn::contacts_import_open(object::extend({ book: "a", size: 1000, options: {}, person: fn::essai_qui($name) }, $extra));
    };
};

-- préparation: carnets de jean et de marie, un contact
{
    LET $p = { identity: auth_identity:jean, tenant: auth_organization:alpha };
    LET $a = fn::contacts_book_insert($p, "a", "A", {});
    fn::contacts_book_insert({ identity: auth_identity:marie, tenant: auth_organization:alpha }, "m", "M", {});
    LET $home = (SELECT VALUE book FROM ONLY contacts_view WHERE identity = auth_identity:jean AND key = "a" LIMIT 1);
    LET $stored = fn::contacts_card_store((SELECT * FROM ONLY $home), NONE, object::extend(fn::essai_contact("elodie", { display_name: "Élodie Martin" }), { card: contacts_card:elodie, name: "elodie" }));
    IF $stored != { seq: 1 } { THROW <string> $stored; };
};

-- test: contrôles des choix, des comptes, des signalements et d'un contact
RETURN fn::contacts_import_options_check({}).value == { on_duplicate: "skip", similar: "import" }
    AND !fn::contacts_import_options_check({ on_duplicate: "merge" }).valid AND !fn::contacts_import_options_check({ ailleurs: 1 }).valid
    AND fn::contacts_import_counts_check({ created: 1, replaced: 0, unchanged: 0, skipped: 0, similar: 0, refused: 0 }).valid AND !fn::contacts_import_counts_check({ created: 1 }).valid
    AND fn::contacts_import_issue_check({ rank: 1, code: "CONTACTS_IMPORT_SIMILAR" }).valid AND !fn::contacts_import_issue_check({ rank: 0, code: "CONTACTS_X" }).valid
    AND !fn::contacts_import_issue_check({ rank: 1, code: "Élodie Martin" }).valid
    AND fn::contacts_import_item_check(fn::essai_contact("x", {})).valid
    AND [{ kind: "robot" }, { sealed_key: "clair" }, { display_name: NONE }, { nom: 1 }, { size: 0 }, { emails: [1] }].all(|$bad| !fn::contacts_import_item_check(fn::essai_contact("x", $bad)).valid)
    AND fn::contacts_person_check(fn::essai_qui("jean")).value.identity == auth_identity:jean AND !fn::contacts_person_check({ identity: "auth_identity:jean" }).valid;

-- test: où une personne peut importer : son carnet ; ni celui d'un étranger, ni sans droit, ni dans une autre organisation
RETURN fn::contacts_import_target({ identity: auth_identity:jean, tenant: auth_organization:alpha }, "a").book.owner == auth_identity:jean
    AND fn::contacts_import_target({ identity: auth_identity:marie, tenant: auth_organization:alpha }, "a").code == "CONTACTS_NOT_FOUND"
    AND fn::contacts_import_target({ identity: auth_identity:jean, tenant: auth_organization:beta }, "a").code == "CONTACTS_PERMISSION_DENIED"
    AND fn::contacts_import_target({ identity: auth_identity:membre, tenant: auth_organization:alpha }, "a").code == "CONTACTS_PERMISSION_DENIED"
    AND fn::contacts_import_target(NONE, "a").code == "CONTACTS_PERMISSION_DENIED";

-- test: décision par contact ; semblable : même nom et une adresse commune, sans regarder la casse
{
    LET $home = (SELECT VALUE book FROM ONLY contacts_card:elodie);
    LET $decide = |$options: object, $item: object| {
        LET $one = fn::contacts_import_decide($home, fn::contacts_import_options_check($options).value, $item);
        RETURN [$one.action, $one.similar];
    };
    LET $twin = { uid: "neuf", display_name: "Élodie Martin", emails: ["autre@exemple.test", "ELODIE@exemple.test"] };
    RETURN $decide({}, { uid: "neuf", display_name: "Paul", emails: [] }) == ["create", false] AND $decide({}, object::extend($twin, { uid: "elodie" })) == ["skip", false]
        AND $decide({ on_duplicate: "replace" }, object::extend($twin, { uid: "elodie" })) == ["replace", false] AND $decide({}, $twin) == ["create", true] AND $decide({ similar: "skip" }, $twin) == ["skip", true]
        AND !fn::contacts_card_similar($home, "Élodie Martin", ["autre@exemple.test"]) AND !fn::contacts_card_similar($home, "Paul", ["elodie@exemple.test"])
        AND !fn::contacts_card_similar($home, "", ["elodie@exemple.test"]) AND !fn::contacts_card_similar($home, "Élodie Martin", []);
};

-- test: ouverture : un suivi en cours, un seul par personne ; un import muet depuis deux minutes laisse la place
{
    LET $first = fn::essai_ouvre("jean", {});
    LET $second = fn::essai_ouvre("jean", { options: { on_duplicate: "replace" } });
    LET $other = fn::essai_ouvre("marie", { book: "m" });
    UPDATE $first.data.import SET heartbeat_at = time::now() - 3m;
    LET $third = fn::essai_ouvre("jean", {});
    LET $old = (SELECT * FROM ONLY $first.data.import);
    LET $row = (SELECT * FROM ONLY $third.data.import);
    CREATE passe:suivi SET import = <string> $third.data.import, perdu = <string> $first.data.import;
    RETURN $first.ok AND $second.error.code == "CONTACTS_IMPORT_BUSY" AND $other.ok AND $third.ok AND $old.state == "interrupted" AND $old.running_for == NONE AND $old.finished_at != NONE
        AND $row.{ state, total, options, issues, finished_at, book } == { state: "running", total: 0, options: { on_duplicate: "skip", similar: "import" }, issues: [], finished_at: NONE, book: "a" };
};

-- test: refus à l'ouverture : entrées, taille, carnet inconnu, personne sans droit
RETURN [{ size: 20971521 }, { size: 0 }, { options: NONE }, { options: { similar: 1 } }, { book: "a/b" }, { person: NONE }, { person: { identity: "auth_identity:jean" } }]
        .all(|$bad| fn::essai_ouvre("jean", $bad).error.code == "CONTACTS_INVALID_PARAMETERS")
    AND fn::essai_ouvre("jean", { book: "z" }).error.code == "CONTACTS_NOT_FOUND" AND fn::essai_ouvre("membre", {}).error.code == "CONTACTS_PERMISSION_DENIED"
    AND fn::essai_ouvre("autre", {}).error.code == "CONTACTS_NOT_FOUND";

-- test: une personne n'appelle ni l'ouverture, ni les lots, ni l'avance, même pour elle-même
-- en tant que: jean
RETURN fn::essai_ouvre("jean", {}).error.code == "CONTACTS_PERMISSION_DENIED"
    AND fn::essai_lot("jean", {}, [fn::essai_contact("pirate", {})]).error.code == "CONTACTS_PERMISSION_DENIED"
    AND fn::contacts_import_plan({ book: "a", options: {}, items: [{ uid: "x", size: 1, display_name: "x" }], person: fn::essai_qui("jean") }).error.code == "CONTACTS_PERMISSION_DENIED"
    AND fn::contacts_import_progress({ import: (SELECT VALUE import FROM ONLY passe:suivi), total: 1, counts: { created: 1, replaced: 0, unchanged: 0, skipped: 0, similar: 0, refused: 0 } }).error.code == "CONTACTS_PERMISSION_DENIED"
    AND (CREATE contacts_import CONTENT { tenant: auth_organization:alpha, identity: auth_identity:jean, book: "a", size: 1, options: { on_duplicate: "skip", similar: "import" } }) == []
    AND (UPDATE contacts_import SET state = "done") == [] AND (DELETE contacts_import RETURN BEFORE) == [];

-- test: lot : créés, gardés, semblable signalé ; un refus ne touche que lui ; numéros et compteurs justes
{
    LET $done = fn::essai_lot("jean", {}, [
        fn::essai_contact("un", { card: "contacts_card:premier" }), fn::essai_contact("elodie", {}), fn::essai_contact("gros", { size: 2000000 }), fn::essai_contact("un", {}),
        fn::essai_contact("deux", { display_name: "un", emails: ["un@exemple.test"] }), fn::essai_contact("groupe", { kind: "group", emails: [], members: ["un", "deux"] }), fn::essai_contact("vole", { card: "contacts_card:elodie" })
    ]);
    LET $home = (SELECT VALUE book FROM ONLY contacts_card:elodie);
    LET $c = (SELECT * FROM ONLY $home);
    LET $rows = (SELECT * FROM contacts_card WHERE book = $home ORDER BY seq);
    RETURN $done.data.outcomes.outcome == ["create", "skip", "CONTACTS_CARD_TOO_LARGE", "skip", "create", "create", "CONTACTS_CHANGED"] AND $done.data.outcomes.similar == [false, false, false, false, true, false, false]
        AND $rows.uid == ["elodie", "un", "deux", "groupe"] AND $rows.seq == [1, 2, 3, 4] AND $rows[1].name == "premier.vcf" AND $rows[3].members == ["un", "deux"]
        AND $c.{ seq, card_count, total_size } == { seq: 4, card_count: 4, total_size: 400 } AND array::len(SELECT VALUE id FROM contacts_body WHERE book = $home) == 4;
};

-- test: remplacement : même fiche, même nom, numéro avancé ; semblable ignoré sur demande
{
    LET $done = fn::essai_lot("jean", { on_duplicate: "replace", similar: "skip" }, [
        fn::essai_contact("un", { card: "contacts_card:premier", size: 50, content: <bytes> "neuf" }), fn::essai_contact("un", {}), fn::essai_contact("double", { display_name: "un", emails: ["UN@exemple.test"] })
    ]);
    LET $row = (SELECT * FROM ONLY contacts_card:premier);
    RETURN $done.data.outcomes == [{ outcome: "replace", similar: false }, { outcome: "CONTACTS_CHANGED", similar: false }, { outcome: "skip", similar: true }]
        AND $row.{ name, seq, size } == { name: "premier.vcf", seq: 5, size: 50 } AND (SELECT VALUE content FROM ONLY contacts_body:premier) == <bytes> "neuf";
};

-- test: plan : décision et texte seulement s'il a la même taille
{
    LET $plan = |$name: string, $items: array| fn::contacts_import_plan({ book: "a", options: {}, person: fn::essai_qui($name), items: $items });
    LET $item = { uid: "un", size: 50, display_name: "un", emails: [] };
    LET $home = (SELECT VALUE book FROM ONLY contacts_card:elodie);
    RETURN ($plan("jean", [$item, object::extend($item, { size: 51 }), object::extend($item, { uid: "neuf" })])).data.items == [
            { action: "skip", similar: false, card: contacts_card:premier, content: <bytes> "neuf", sealed_key: "enc:v2:essai:QUJD" },
            { action: "skip", similar: false, card: contacts_card:premier, content: NONE, sealed_key: NONE }, { action: "create", similar: false, card: NONE, content: NONE, sealed_key: NONE }
        ] AND fn::contacts_import_write($home, { on_duplicate: "skip", similar: "import" }, fn::essai_contact("un", {})) == { outcome: "skip", similar: false }
        AND ($plan("jean", [])).error.code == "CONTACTS_INVALID_PARAMETERS" AND ($plan("marie", [$item])).error.code == "CONTACTS_NOT_FOUND";
};

-- test: lot refusé en entier : entrées, étranger, personne sans droit
RETURN fn::essai_lot("jean", {}, []).error.code == "CONTACTS_INVALID_PARAMETERS" AND fn::essai_lot("jean", {}, [fn::essai_contact("x", { name: "x.ics" })]).error.code == "CONTACTS_INVALID_PARAMETERS"
    AND fn::essai_lot("marie", {}, [fn::essai_contact("x", {})]).error.code == "CONTACTS_NOT_FOUND" AND fn::essai_lot("membre", {}, [fn::essai_contact("x", {})]).error.code == "CONTACTS_PERMISSION_DENIED"
    AND (SELECT VALUE id FROM contacts_card WHERE uid = "x") == [];

-- test: carnet partagé : le lecteur ne peut pas importer, le délégué si
{
    LET $home = (SELECT VALUE book FROM ONLY contacts_card:elodie);
    LET $link = (RELATE ONLY auth_identity:marie->contacts_access->$home CONTENT { tenant: auth_organization:alpha, level: "read", name: "A", granted_by: auth_identity:jean });
    CREATE contacts_view CONTENT { tenant: auth_organization:alpha, identity: auth_identity:marie, book: $home, key: "partage", name: "A" };
    LET $put = || fn::contacts_card_put_many({ book: "partage", options: {}, items: [fn::essai_contact("de-marie", {})], person: fn::essai_qui("marie") });
    LET $reader = $put();
    UPDATE $link.id SET level = "write";
    LET $writer = $put();
    RETURN $reader.error.code == "CONTACTS_ACCESS_DENIED" AND $writer.data.outcomes.outcome == ["create"];
};

-- test: carnet plein : l'élément de trop est refusé, le reste gardé
{
    LET $home = (SELECT VALUE book FROM ONLY contacts_card:elodie);
    LET $count = (SELECT VALUE card_count FROM ONLY $home);
    fn::contacts_settings_set({ tenant: "auth_organization:alpha", max_cards: 100 });
    UPDATE $home SET card_count = 99;
    LET $done = fn::essai_lot("jean", {}, [fn::essai_contact("dernier", {}), fn::essai_contact("de-trop", {})]);
    UPDATE $home SET card_count = $count + 1;
    fn::contacts_settings_set({ tenant: "auth_organization:alpha", max_cards: 10000 });
    RETURN $done.data.outcomes.outcome == ["create", "CONTACTS_CARD_LIMIT"];
};

-- test: avance rejouable, puis fin : comptes, signalements, événement sans donnée ; plus rien après la fin
{
    LET $import = (SELECT VALUE import FROM ONLY passe:suivi);
    LET $counts = { created: 4, replaced: 1, unchanged: 0, skipped: 2, similar: 1, refused: 2 };
    LET $issues = [{ rank: 4, code: "CONTACTS_CARD_TOO_LARGE" }, { rank: 9, code: "CONTACTS_IMPORT_ITEM_INVALID" }];
    LET $sent = || array::len(SELECT VALUE id FROM event_outbox WHERE event_type = "contacts.import.finished" AND payload.import_id = $import);
    LET $step = || fn::contacts_import_progress({ import: $import, total: 10, counts: $counts, issues: $issues });
    LET $twice = [$step(), $step()];
    LET $quiet = $sent();
    LET $end = fn::contacts_import_progress({ import: $import, total: 10, counts: $counts, issues: $issues, state: "failed", error: "CONTACTS_CARD_LIMIT" });
    LET $late = $step();
    LET $payload = (SELECT VALUE payload FROM ONLY event_outbox WHERE event_type = "contacts.import.finished" AND payload.import_id = $import LIMIT 1);
    RETURN $twice.all(|$one| $one.ok) AND $quiet == 0 AND $end.ok AND $late.error.code == "CONTACTS_IMPORT_NOT_FOUND" AND $sent() == 1
        AND object::keys($payload) == ["counts", "error", "identity", "import_id", "state", "tenant", "total"] AND $payload.counts == $counts AND $payload.state == "failed"
        AND fn::contacts_import_progress({ import: $import, total: 1, counts: $counts, error: "Réunion de Marie" }).error.code == "CONTACTS_INVALID_PARAMETERS";
};

-- test: suivi : lu par son auteur
-- en tant que: jean
{
    LET $suivi = (SELECT * FROM ONLY passe:suivi);
    LET $read = fn::contacts_import_get({ import: $suivi.import }).data;
    RETURN $read.{ book, state, error, total } == { book: "a", state: "failed", error: "CONTACTS_CARD_LIMIT", total: 10 } AND $read.counts.created == 4 AND $read.issues[1] == { rank: 9, code: "CONTACTS_IMPORT_ITEM_INVALID" }
        AND $read.finished_at != NONE AND fn::contacts_import_get({ import: $suivi.perdu }).data.state == "interrupted" AND array::len(SELECT * FROM contacts_import) == 2
        AND fn::contacts_import_get({ import: "contacts_import:absent" }).error.code == "CONTACTS_IMPORT_NOT_FOUND" AND fn::contacts_import_get({ import: "contacts_card:x" }).error.code == "CONTACTS_INVALID_PARAMETERS";
};

-- test: suivi : invisible pour une collègue
-- en tant que: marie
RETURN fn::contacts_import_get({ import: (SELECT VALUE import FROM ONLY passe:suivi) }).error.code == "CONTACTS_IMPORT_NOT_FOUND" AND (SELECT VALUE identity FROM contacts_import).all(|$one| $one == auth_identity:marie);

-- test: suivi : invisible pour une administratrice et pour une autre organisation
-- en tant que: admin
RETURN fn::contacts_import_get({ import: (SELECT VALUE import FROM ONLY passe:suivi) }).error.code == "CONTACTS_IMPORT_NOT_FOUND" AND (SELECT * FROM contacts_import) == [];

-- test: suivi : refusé sans le droit d'avoir des carnets
-- en tant que: membre
RETURN fn::contacts_import_get({ import: (SELECT VALUE import FROM ONLY passe:suivi) }).error.code == "CONTACTS_PERMISSION_DENIED" AND (SELECT * FROM contacts_import) == [];

-- test: maintenance : import muet interrompu, suivi de plus de trente jours effacé
-- en tant que: worker
{
    LET $running = (SELECT VALUE id FROM ONLY contacts_import WHERE state = "running" LIMIT 1);
    LET $idle = fn::contacts_purge({ step: "imports" }).data.done;
    UPDATE $running SET heartbeat_at = time::now() - 3m;
    LET $step = fn::contacts_purge({ step: "imports" }).data;
    RETURN $idle == 0 AND $step == { done: 1, after: NONE, more: false } AND (SELECT VALUE state FROM ONLY $running) == "interrupted";
};

-- test: maintenance : conservation
{
    LET $old = (CREATE ONLY contacts_import CONTENT { tenant: auth_organization:alpha, identity: auth_identity:admin, book: "a", size: 1, state: "done", options: { on_duplicate: "skip", similar: "import" }, created_at: time::now() - 31d }).id;
    LET $kept = array::len(SELECT VALUE id FROM contacts_import) - 1;
    LET $step = fn::contacts_purge({ step: "imports" }).data;
    RETURN $step.done == 1 AND !record::exists($old) AND array::len(SELECT VALUE id FROM contacts_import) == $kept;
};
