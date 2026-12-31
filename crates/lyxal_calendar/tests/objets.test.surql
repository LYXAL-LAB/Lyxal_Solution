-- lyxal-test: assertions
-- Objets : écriture, remplacement, UID, états lus, sortes, limites, suppression, déplacement, lecture par
-- nom, par période, synchronisation, maintenance, nouvelle époque ; compteurs vérifiés à chaque étape.
--
-- identité admin: { "id": "auth_session:admin", "pv": 1, "permissions": ["calendar.access", "calendar.manage", "auth.member.read"] }
-- identité jean: { "id": "auth_session:jean", "pv": 1, "permissions": ["calendar.access"] }
-- identité marie: { "id": "auth_session:marie", "pv": 1, "permissions": ["calendar.access"] }
-- identité membre: { "id": "auth_session:membre", "pv": 1, "permissions": [] }
-- identité autre: { "id": "auth_session:autre", "pv": 1, "permissions": ["calendar.access", "calendar.manage", "auth.member.read"] }
-- identité worker: { "id": "auth_session:worker", "pv": 1, "permissions": ["calendar.worker", "auth.organization.manage"] }
-- identité plateforme: { "id": "auth_session:plateforme", "pv": 1, "permissions": ["calendar.installation.manage"] }

-- préparation: organisations alpha et beta, identités, sessions, aide d'écriture d'un objet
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
    DEFINE TABLE OVERWRITE passe SCHEMALESS PERMISSIONS FULL;
    DEFINE FUNCTION OVERWRITE fn::essai_put($calendar: string, $name: string, $extra: object) -> object {
        RETURN fn::calendar_object_put(object::extend({
            calendar: $calendar, name: $name, object: string::concat("calendar_object:", rand::string(20)), uid: $name, component: "VEVENT", size: 100,
            starts_at: d"2027-01-10T09:00:00Z", ends_at: d"2027-01-10T10:00:00Z", recurring: false, facts: { privacy: "public", instances: [], exact: [] }, content: <bytes> "chiffre", sealed_key: "enc:v2:essai:QUJD"
        }, $extra));
    };
    DEFINE FUNCTION OVERWRITE fn::essai_objet($calendar: string, $name: string) -> object {
        RETURN fn::calendar_object_get_many({ calendar: $calendar, names: [$name] }).data.items[0];
    };
    -- Compteurs, numéros et textes d'accord avec les fiches (session système)
    DEFINE FUNCTION OVERWRITE fn::essai_coherent() -> bool {
        RETURN (SELECT * FROM calendar_collection WHERE state = "active").all(|$c| {
            LET $rows = (SELECT id, name, seq, size FROM calendar_object WHERE collection = $c.id);
            LET $stones = (SELECT name, seq FROM calendar_tombstone WHERE collection = $c.id);
            LET $numbers = array::concat($rows.seq, $stones.seq);
            RETURN $c.object_count == array::len($rows) AND $c.total_size == math::sum($rows.size)
                AND array::len(SELECT VALUE id FROM calendar_body WHERE collection = $c.id) == array::len($rows)
                AND array::len(array::intersect($rows.name, $stones.name)) == 0 AND $numbers.all(|$n| $n <= $c.seq);
        });
    };
};

-- préparation: agendas de jean
{
    LET $p = { identity: auth_identity:jean, tenant: auth_organization:alpha };
    fn::calendar_collection_insert($p, "a", "A", {});
    fn::calendar_collection_insert($p, "b", "B", { components: ["VEVENT"] });
};

-- test: écriture d'un objet : numéro 1, texte rendu à l'identique
-- en tant que: jean
{
    LET $made = fn::essai_put("a", "un.ics", { expected: [{ calendar: "a", name: "un.ics", absent: true }] });
    LET $read = fn::calendar_object_get_many({ calendar: "a", names: ["absent.ics", "un.ics"], content: true }).data;
    LET $c = fn::calendar_collection_get({ calendar: "a" }).data;
    RETURN $made.ok AND $made.data == { created: true, epoch: $c.epoch, seq: 1, schedule_seq: NONE } AND $c.{ seq, object_count, total_size } == { seq: 1, object_count: 1, total_size: 100 }
        AND $read.epoch == $c.epoch AND $read.items[0] == { name: "absent.ics", object: NONE, content: NONE, sealed_key: NONE, announced: NONE } AND $read.items[1].object.{ uid, seq, size } == { uid: "un.ics", seq: 1, size: 100 }
        AND $read.items[1].content == <bytes> "chiffre" AND $read.items[1].sealed_key == "enc:v2:essai:QUJD" AND fn::essai_objet("a", "un.ics").content == NONE;
};

-- test: lecture bornée : le texte de trop n'est pas lu et clôt la réponse
-- en tant que: jean
{
    LET $read = |$names: array, $max: int| fn::calendar_object_get_many({ calendar: "a", names: $names, content: true, max_bytes: $max }).data.items;
    LET $two = $read(["un.ics", "absent.ics", "un.ics", "un.ics"], 199);
    LET $none = $read(["un.ics", "un.ics"], 99);
    LET $one = $read(["un.ics"], 100);
    RETURN array::len($two) == 3 AND $two[0].content == <bytes> "chiffre" AND $two[0].too_long == NONE AND $two[1] == { name: "absent.ics", object: NONE, content: NONE, sealed_key: NONE, announced: NONE }
        AND $two[2].too_long AND $two[2].object.size == 100 AND $two[2].content == NONE
        AND array::len($read(["un.ics", "un.ics"], 200)) == 2 AND $one[0].content != NONE AND $none.too_long == [true];
};

-- test: remplacement : même fiche exigée, numéro avancé, volume juste
-- en tant que: jean
{
    LET $old = fn::essai_objet("a", "un.ics").object;
    LET $id = <string> $old.object;
    LET $wrong = fn::essai_put("a", "un.ics", {}).error.code;
    LET $late = fn::essai_put("a", "un.ics", { object: $id, expected: [{ calendar: "a", name: "un.ics", seq: 9 }] }).error.code;
    LET $done = fn::essai_put("a", "un.ics", { object: $id, size: 40, content: <bytes> "deux", expected: [{ calendar: "a", name: "un.ics", seq: 1, modified_at: $old.modified_at }] });
    LET $c = fn::calendar_collection_get({ calendar: "a" }).data;
    RETURN $wrong == "CALENDAR_CHANGED" AND $late == "CALENDAR_CHANGED" AND $done.data.{ created, seq } == { created: false, seq: 2 } AND $c.{ seq, object_count, total_size } == { seq: 2, object_count: 1, total_size: 40 };
};

-- test: UID unique dans l'agenda, inchangé au remplacement ; permis dans un autre agenda
-- en tant que: jean
{
    LET $id = <string> fn::essai_objet("a", "un.ics").object.object;
    RETURN fn::essai_put("a", "deux.ics", { uid: "un.ics" }).error.{ code, details } == { code: "CALENDAR_UID_CONFLICT", details: { name: "un.ics" } }
        AND fn::essai_put("a", "un.ics", { object: $id, uid: "autre" }).error.{ code, details } == { code: "CALENDAR_UID_CONFLICT", details: { name: "un.ics" } }
        AND fn::essai_put("b", "un.ics", { uid: "un.ics" }).ok
        AND fn::essai_put("a", "vole.ics", { object: $id }).error.code == "CALENDAR_CHANGED";
};

-- test: refus : sorte, taille, entrées
-- en tant que: jean
RETURN fn::essai_put("b", "t.ics", { component: "VTODO" }).error.code == "CALENDAR_COMPONENT_NOT_SUPPORTED"
    AND fn::essai_put("a", "gros.ics", { size: 1048577 }).error.code == "CALENDAR_OBJECT_TOO_LARGE"
    AND [{ sealed_key: "en clair" }, { component: "VALARM" }, { size: 0 }, { ends_at: d"2020-01-01T00:00:00Z" }, { content: "texte" }, { name: "a/b" }, { starts_at: "hier" }]
        .all(|$bad| fn::essai_put("a", "x.ics", $bad).error.code == "CALENDAR_INVALID_PARAMETERS");

-- test: autre personne : introuvable, aucune fiche ni texte visibles
-- en tant que: marie
RETURN fn::essai_put("a", "x.ics", {}).error.code == "CALENDAR_NOT_FOUND" AND array::len(SELECT * FROM calendar_object) == 0
    AND array::len(SELECT * FROM calendar_body) == 0 AND array::len(DELETE calendar_object RETURN BEFORE) == 0
    AND [fn::calendar_object_get_many({ calendar: "a", names: ["un.ics"] }), fn::calendar_object_list({ calendar: "a" }), fn::calendar_changes({ calendar: "a", initial: true }), fn::calendar_object_delete({ calendar: "a", name: "un.ics" }), fn::calendar_object_move({ calendar: "a", name: "un.ics", to_calendar: "b", to_name: "z.ics" })]
        .all(|$r| $r.error.code == "CALENDAR_NOT_FOUND");

-- test: suppression puis renaissance : pierre tombale posée puis retirée
-- en tant que: jean
{
    fn::essai_put("a", "ephemere.ics", {});
    LET $since = fn::calendar_collection_get({ calendar: "a" }).data;
    LET $gone = fn::calendar_object_delete({ calendar: "a", name: "ephemere.ics", expected: [{ calendar: "a", name: "ephemere.ics", seq: $since.seq }] });
    LET $seen = fn::calendar_changes({ calendar: "a", epoch: $since.epoch, since: $since.seq }).data;
    fn::essai_put("a", "ephemere.ics", {});
    LET $back = fn::calendar_changes({ calendar: "a", epoch: $since.epoch, since: $since.seq }).data;
    RETURN $gone.ok AND $seen.changes == [{ name: "ephemere.ics", seq: $since.seq + 1 }] AND $seen.seq == $since.seq + 1 AND !$seen.more
        AND array::len($back.changes) == 1 AND $back.changes[0].object.seq == $since.seq + 2
        AND fn::calendar_object_delete({ calendar: "a", name: "absent.ics" }).error.code == "CALENDAR_OBJECT_NOT_FOUND"
        AND fn::calendar_object_delete({ calendar: "a", name: "un.ics", expected: [{ calendar: "a", name: "un.ics", seq: 99 }] }).error.code == "CALENDAR_CHANGED";
};

-- test: déplacement : refus, puis remplacement de la destination
-- en tant que: jean
{
    LET $a = fn::calendar_collection_get({ calendar: "a" }).data;
    LET $b = fn::calendar_collection_get({ calendar: "b" }).data;
    LET $m = { calendar: "a", name: "un.ics", to_calendar: "b", to_name: "un.ics" };
    LET $refused = fn::calendar_object_move($m).error.code;
    LET $uid = fn::calendar_object_move(object::extend($m, { to_name: "neuf.ics" })).error;
    LET $moved = fn::calendar_object_move(object::extend($m, { overwrite: true }));
    LET $a2 = fn::calendar_collection_get({ calendar: "a" }).data;
    LET $b2 = fn::calendar_collection_get({ calendar: "b" }).data;
    RETURN $refused == "CALENDAR_NAME_EXISTS" AND $uid.{ code, details } == { code: "CALENDAR_UID_CONFLICT", details: { name: "un.ics" } }
        AND $moved.data == { created: false, epoch: $b.epoch, seq: $b.seq + 2, schedule_seq: NONE }
        AND $a2.{ seq, object_count, total_size } == { seq: $a.seq + 1, object_count: $a.object_count - 1, total_size: $a.total_size - 40 }
        AND $b2.{ seq, object_count, total_size } == { seq: $b.seq + 2, object_count: 1, total_size: 40 }
        AND fn::calendar_changes({ calendar: "a", epoch: $a.epoch, since: $a.seq }).data.changes == [{ name: "un.ics", seq: $a.seq + 1 }]
        AND fn::calendar_object_get_many({ calendar: "b", names: ["un.ics"], content: true }).data.items[0].content == <bytes> "deux";
};

-- test: renommage dans le même agenda, sur un nom pris ou libre
-- en tant que: jean
{
    fn::essai_put("b", "cible.ics", {});
    LET $b = fn::calendar_collection_get({ calendar: "b" }).data;
    LET $over = fn::calendar_object_move({ calendar: "b", name: "un.ics", to_calendar: "b", to_name: "cible.ics", overwrite: true });
    LET $changes = fn::calendar_changes({ calendar: "b", epoch: $b.epoch, since: $b.seq }).data.changes;
    LET $one = fn::calendar_changes({ calendar: "b", epoch: $b.epoch, since: $b.seq, limit: 1 }).data;
    RETURN $over.data.seq == $b.seq + 2 AND array::sort($changes.name) == ["cible.ics", "un.ics"] AND $one.changes == $changes AND !$one.more
        AND fn::calendar_collection_get({ calendar: "b" }).data.object_count == 1
        AND fn::calendar_object_move({ calendar: "b", name: "cible.ics", to_calendar: "b", to_name: "cible.ics" }).error.code == "CALENDAR_INVALID_PARAMETERS"
        AND fn::calendar_object_move({ calendar: "b", name: "cible.ics", to_calendar: "nulle", to_name: "x" }).error.code == "CALENDAR_NOT_FOUND"
        AND fn::calendar_object_move({ calendar: "b", name: "rien.ics", to_calendar: "a", to_name: "x" }).error.code == "CALENDAR_OBJECT_NOT_FOUND";
};

-- test: une sorte refusée par la destination ne supprime pas l'objet remplacé
-- en tant que: jean
{
    fn::essai_put("a", "tache.ics", { component: "VTODO", starts_at: d"0001-01-01T00:00:00Z", ends_at: d"9999-12-31T00:00:00Z" });
    RETURN fn::calendar_object_move({ calendar: "a", name: "tache.ics", to_calendar: "b", to_name: "cible.ics", overwrite: true }).error.code == "CALENDAR_COMPONENT_NOT_SUPPORTED"
        AND fn::essai_objet("b", "cible.ics").object != NONE AND fn::essai_objet("a", "tache.ics").object != NONE;
};

-- test: compteurs, textes et pierres tombales d'accord
RETURN fn::essai_coherent();

-- test: période : bornes, série sans fin, tâche sans date, sortes, pages par nom
-- en tant que: jean
{
    fn::calendar_collection_create({ calendar: "p" });
    fn::essai_put("p", "avant.ics", { starts_at: d"2026-01-01T00:00:00Z", ends_at: d"2026-01-02T00:00:00Z" });
    fn::essai_put("p", "dans.ics", {});
    fn::essai_put("p", "serie.ics", { starts_at: d"2020-01-01T00:00:00Z", ends_at: d"9999-12-31T00:00:00Z", recurring: true });
    fn::essai_put("p", "tache.ics", { component: "VTODO", starts_at: d"0001-01-01T00:00:00Z", ends_at: d"9999-12-31T00:00:00Z" });
    fn::essai_put("p", "futur.ics", { starts_at: d"2028-01-01T00:00:00Z", ends_at: d"2028-01-02T00:00:00Z" });
    LET $names = |$q: object| fn::calendar_object_list(object::extend({ calendar: "p" }, $q)).data.items.name;
    LET $page = fn::calendar_object_list({ calendar: "p", limit: 2 }).data;
    RETURN $names({ from: d"2027-01-01T00:00:00Z", until: d"2027-02-01T00:00:00Z" }) == ["dans.ics", "serie.ics", "tache.ics"]
        AND $names({ from: d"2027-06-01T00:00:00Z" }) == ["futur.ics", "serie.ics", "tache.ics"] AND $names({ until: d"2026-06-01T00:00:00Z" }) == ["avant.ics", "serie.ics", "tache.ics"]
        AND $names({ components: ["VTODO"] }) == ["tache.ics"] AND $page.items.name == ["avant.ics", "dans.ics"] AND $page.more
        AND $names({ after: "dans.ics" }) == ["futur.ics", "serie.ics", "tache.ics"];
};

-- test: synchronisation : première, par pages à borne fixe, jeton faux
-- en tant que: jean
{
    LET $c = fn::calendar_collection_get({ calendar: "p" }).data;
    LET $first = fn::calendar_changes({ calendar: "p", initial: true, limit: 2 }).data;
    fn::essai_put("p", "pendant.ics", {});
    LET $second = fn::calendar_changes({ calendar: "p", initial: true, epoch: $first.epoch, since: $first.seq, until: $first.until, limit: 10 }).data;
    LET $next = fn::calendar_changes({ calendar: "p", epoch: $c.epoch, since: $second.seq }).data;
    LET $none = fn::calendar_changes({ calendar: "p", epoch: $c.epoch, since: $next.seq }).data;
    RETURN $first.more AND $first.{ seq, until } == { seq: 2, until: 5 } AND $second.changes.seq == [3, 4, 5] AND !$second.more AND $second.seq == 5
        AND $next.changes.name == ["pendant.ics"] AND $none.changes == [] AND $none.seq == 6
        AND [{ epoch: "inconnue", since: 1 }, { epoch: $c.epoch, since: 99 }, { since: 1 }].all(|$bad| fn::calendar_changes(object::extend({ calendar: "p" }, $bad)).error.code == "CALENDAR_SYNC_TOKEN_EXPIRED");
};

-- test: limites de l'organisation : nombre d'objets et volume de la personne
{
    CREATE calendar_settings:alpha CONTENT { tenant: auth_organization:alpha, quota_bytes: 1048576 };
    RETURN fn::calendar_settings_effective({ tenant: auth_organization:alpha }).quota_bytes == 1048576;
};

-- test: volume épuisé : ajout refusé, rapetissement permis
-- en tant que: jean
{
    LET $big = fn::essai_put("p", "gros.ics", { size: 1047000 });
    LET $id = <string> fn::essai_objet("p", "gros.ics").object.object;
    RETURN $big.ok AND fn::essai_put("p", "encore.ics", { size: 2000 }).error.code == "CALENDAR_QUOTA_EXCEEDED"
        AND fn::essai_put("p", "gros.ics", { object: $id, size: 1000 }).ok AND fn::essai_put("p", "encore.ics", { size: 2000 }).ok;
};

-- test: nombre d'objets : garde de la base
{
    LET $c = (SELECT * FROM ONLY calendar_collection WHERE object_count > 0 LIMIT 1);
    LET $o = { tenant: $c.tenant, collection: $c.id, name: "z", component: "VEVENT", seq: $c.seq + 1, size: 1 };
    UPDATE calendar_settings:alpha SET max_objects = 100;
    UPDATE $c.id SET object_count = 100;
    LET $full = fn::calendar_object_refusal(NONE, $o);
    LET $late = fn::calendar_object_refusal(NONE, object::extend($o, { seq: 1 }));
    UPDATE $c.id SET object_count = $c.object_count;
    RETURN $full == "CALENDAR_OBJECT_LIMIT" AND $late == "CALENDAR_CHANGED" AND fn::calendar_object_refusal(NONE, object::extend($o, { tenant: auth_organization:beta })) == "CALENDAR_WRITE_FORBIDDEN" AND fn::essai_coherent();
};

-- test: écriture directe hors séquence refusée par la garde
-- attendu-erreur: CALENDAR_CHANGED
UPDATE calendar_object SET seq = 1000;

-- test: maintenance réservée au compte de service
-- en tant que: jean
RETURN fn::calendar_purge({ step: "tombstones" }).error.code == "CALENDAR_PERMISSION_DENIED" AND fn::calendar_sync_reset({}).error.code == "CALENDAR_PERMISSION_DENIED"
    AND array::len(DELETE calendar_tombstone RETURN BEFORE) == 0;

-- test: lecture au nom d'une personne : session système seule
{
    LET $p = { identity: "auth_identity:jean", tenant: "auth_organization:alpha" };
    LET $read = fn::calendar_object_get_many({ calendar: "a", names: ["zz"], person: $p });
    LET $list = fn::calendar_object_list({ calendar: "a", person: $p });
    LET $sync = fn::calendar_changes({ calendar: "a", initial: true, person: $p });
    LET $other = fn::calendar_object_list({ calendar: "a", person: object::extend($p, { tenant: "auth_organization:beta" }) }).error.code;
    RETURN $read.ok AND $list.ok AND array::len($list.data.items) > 0 AND array::len($sync.data.changes) == array::len($list.data.items) AND $other == "CALENDAR_NOT_FOUND"
        AND fn::calendar_object_list({ calendar: "a", person: { identity: "auth_identity:jean" } }).error.code == "CALENDAR_INVALID_PARAMETERS";
};

-- test: une personne ne lit pas au nom d'une autre, ni du sien
-- en tant que: marie
RETURN ["jean", "marie"].all(|$name| {
    LET $p = { identity: string::concat("auth_identity:", $name), tenant: "auth_organization:alpha" };
    RETURN [fn::calendar_object_get_many({ calendar: "a", names: ["zz"], person: $p }), fn::calendar_object_list({ calendar: "a", person: $p }), fn::calendar_changes({ calendar: "a", initial: true, person: $p })]
        .all(|$result| $result.error.code == "CALENDAR_PERMISSION_DENIED");
});

-- test: rotation de la clé « fichiers » : enveloppes listées par pages, rangées si inchangées, ETag gardé
-- en tant que: worker
{
    LET $page = { tenant: "auth_organization:alpha", key_id: "essai", retired_at: time::now() - 2h };
    LET $all = fn::calendar_key_reseal_list($page).data;
    LET $first = fn::calendar_key_reseal_list(object::extend($page, { limit: 1 })).data.items;
    LET $rest = fn::calendar_key_reseal_list(object::extend($page, { after: <string> $first[0].record })).data.items;
    LET $id = <string> $first[0].record;
    LET $before_seq = (SELECT VALUE seq FROM ONLY $first[0].record);
    LET $done = fn::calendar_key_reseal({ record: $id, expected: "enc:v2:essai:QUJD", sealed_key: "enc:v2:neuve:QUJD" }).data.resealed;
    LET $late = fn::calendar_key_reseal({ record: $id, expected: "enc:v2:essai:QUJD", sealed_key: "enc:v2:neuve:REVG" }).data.resealed;
    LET $left = fn::calendar_key_reseal_list($page).data.items;
    RETURN array::len($all.items) > 1 AND !$all.waiting AND $rest == array::slice($all.items, 1) AND $done AND !$late AND $left == $rest
        AND (SELECT VALUE seq FROM ONLY $first[0].record) == $before_seq AND (SELECT VALUE sealed_key FROM ONLY type::record("calendar_body", record::id($first[0].record))) == "enc:v2:neuve:QUJD"
        AND fn::calendar_key_reseal_list(object::extend($page, { retired_at: time::now() })).data.waiting;
};

-- test: rotation : réservée à la maintenance
-- en tant que: jean
RETURN fn::calendar_key_reseal_list({ tenant: "auth_organization:alpha", key_id: "essai", retired_at: time::now() }).error.code == "CALENDAR_PERMISSION_DENIED"
    AND fn::calendar_key_reseal({ record: "calendar_object:x", expected: "enc:v2:a:b", sealed_key: "enc:v2:b:b" }).error.code == "CALENDAR_PERMISSION_DENIED";

-- préparation: suppressions vieillies, agenda p supprimé, marie partie depuis longtemps
{
    LET $a = (SELECT VALUE collection FROM ONLY calendar_view WHERE key = "a" LIMIT 1);
    DELETE calendar_tombstone WHERE collection = $a;
    CREATE calendar_tombstone CONTENT { tenant: auth_organization:alpha, collection: $a, name: "vieux", seq: 3, created_at: time::now() - 100d };
    UPDATE (SELECT VALUE collection FROM ONLY calendar_view WHERE key = "p" LIMIT 1) SET state = "deleting";
    fn::calendar_collection_insert({ identity: auth_identity:marie, tenant: auth_organization:alpha }, "m", "M", {});
    fn::calendar_collection_insert({ identity: auth_identity:admin, tenant: auth_organization:alpha }, "i", "I", {});
    DELETE auth_member_of WHERE in = auth_identity:marie;
    UPDATE calendar_collection SET departed_at = time::now() WHERE owner = auth_identity:admin;
};

-- test: suppressions oubliées : le plancher avance
-- en tant que: worker
RETURN fn::calendar_purge({ step: "tombstones" }).data == { done: 1, after: NONE, more: false } AND fn::calendar_purge({ step: "tombstones" }).data.done == 0;

-- test: un jeton plus ancien que le plancher est refusé
-- en tant que: jean
{
    LET $c = fn::calendar_collection_get({ calendar: "a" }).data;
    RETURN fn::calendar_changes({ calendar: "a", epoch: $c.epoch, since: 2 }).error.code == "CALENDAR_SYNC_TOKEN_EXPIRED" AND fn::calendar_changes({ calendar: "a", epoch: $c.epoch, since: 3 }).ok
        AND fn::calendar_changes({ calendar: "a", initial: true }).ok;
};

-- test: agenda supprimé effacé par étapes
-- en tant que: worker
{
    LET $one = fn::calendar_purge({ step: "deleting", limit: 5 }).data;
    LET $steps = [1, 2, 3, 4, 5].map(|$n| fn::calendar_purge({ step: "deleting", limit: 5 }).data.more);
    RETURN $one == { done: 5, after: NONE, more: true } AND $steps[4] == false AND array::len(SELECT * FROM calendar_collection WHERE state = "deleting") == 0;
};

-- test: personne partie : date notée, retirée au retour, agenda gardé pendant le délai
-- en tant que: worker
{
    LET $noted = fn::calendar_purge({ step: "departed" }).data;
    LET $again = fn::calendar_purge({ step: "departed" }).data;
    LET $dates = (SELECT owner, departed_at FROM calendar_collection WHERE departed_at IS NOT NONE);
    LET $paged = fn::calendar_purge({ step: "departed", limit: 1 }).data;
    RETURN $noted.done == 2 AND $again.done == 0 AND !$again.more AND $dates.owner == [auth_identity:marie] AND $paged.more AND fn::calendar_purge({ step: "departed", limit: 1, after: <string> $paged.after }).data.after != $paged.after;
};

-- préparation: départ de marie vieilli au-delà du délai
UPDATE calendar_collection SET departed_at = time::now() - 40d WHERE owner = auth_identity:marie;

-- test: délai passé : agenda supprimé
-- en tant que: worker
RETURN fn::calendar_purge({ step: "departed" }).data.done == 1 AND (SELECT VALUE state FROM ONLY calendar_collection WHERE owner = auth_identity:marie LIMIT 1) == "deleting";

-- test: les vues de la personne partie sont retirées tout de suite, son adresse est libre
RETURN array::len(SELECT * FROM calendar_view WHERE identity = auth_identity:marie) == 0;

-- test: après une restauration : nouvelle époque, jetons d'avant refusés
{
    LET $old = (SELECT VALUE epoch FROM calendar_collection);
    LET $page = fn::calendar_sync_reset({ limit: 1 }).data;
    LET $rest = fn::calendar_sync_reset({ after: <string> $page.after }).data;
    RETURN $page.more AND $page.done + $rest.done == array::len($old) AND array::len(array::intersect($old, (SELECT VALUE epoch FROM calendar_collection))) == 0;
};

-- test: fonctions internes
{
    LET $p = { identity: auth_identity:jean, tenant: auth_organization:alpha };
    fn::calendar_object_apply(NONE, NONE);
    RETURN fn::calendar_resolve($p, "a").view.name == "A" AND fn::calendar_resolve($p, "zz") == NONE AND fn::calendar_objects_project([{ id: 1, name: "n" }])[0].name == "n"
        AND fn::calendar_expected_holds($p, [{ calendar: "zz", absent: true }]) AND !fn::calendar_expected_holds($p, [{ calendar: "a", absent: true }]);
};

-- test: ordre des pages, sans ORDER BY : noms de toute sorte, changements et suppressions mêlés
-- en tant que: jean
{
    fn::calendar_collection_create({ calendar: "ordre" });
    LET $names = ["z", "é", "a b", "a", "Z", "ab", "0", "~", "a-", "ÿ", "00", "😀"];
    FOR $name IN $names { fn::essai_put("ordre", $name, {}); };
    LET $list = array::fold([1, 2, 3, 4, 5], [], |$all, $page| array::concat($all, fn::calendar_object_list(object::extend({ calendar: "ordre", limit: 3 }, IF $all == [] { {} } ELSE { { after: array::last($all) } })).data.items.name));
    LET $start = fn::calendar_changes({ calendar: "ordre", initial: true }).data;
    FOR $name IN ["Z", "a b", "~"] { fn::calendar_object_delete({ calendar: "ordre", name: $name }); };
    fn::essai_put("ordre", "neuf", {});
    fn::calendar_object_delete({ calendar: "ordre", name: "é" });
    LET $pages = array::fold([1, 2, 3], { seq: $start.seq, names: [] }, |$done, $page| {
        LET $next = fn::calendar_changes({ calendar: "ordre", epoch: $start.epoch, since: $done.seq, limit: 2 }).data;
        RETURN { seq: $next.seq, names: array::concat($done.names, $next.changes.name) };
    });
    RETURN $list == array::sort($names) AND $start.changes.name == $names AND $pages.names == ["Z", "a b", "~", "neuf", "é"] AND $pages.seq == $start.seq + 5;
};

-- test: une tâche reçoit des dates sans leur série, puis les perd
-- en tant que: jean
{
    LET $dates = |$list: array| { facts: { privacy: "public", instances: $list, exact: [] } };
    LET $made = fn::essai_put("ordre", "tache", { component: "VTODO" }).data.seq;
    LET $id = fn::essai_objet("ordre", "tache").object.object;
    LET $own = { component: "VTODO", object: <string> $id };
    LET $two = fn::essai_put("ordre", "tache", object::extend($own, $dates(["20270110T090000", "20270111T090000"]))).data.seq;
    LET $dated = (SELECT VALUE instances FROM ONLY $id);
    LET $none = fn::essai_put("ordre", "tache", $own).ok;
    RETURN $made > 0 AND $dated.key == ["20270110T090000", "20270111T090000"] AND $dated.create_seq == [$two, $two] AND $none AND (SELECT VALUE instances FROM ONLY $id) IS NONE;
};
