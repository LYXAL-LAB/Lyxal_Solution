-- lyxal-test: assertions
-- Comptes d'une personne, changements d'un compte par identifiant et lecture par identifiant : propriétaire,
-- lecteur, écrivain, étranger, autre organisation ; nom repris, déplacements, pages coupées, purge.
--
-- identité jean: { "id": "auth_session:jean", "pv": 1, "permissions": ["calendar.access"] }
-- identité marie: { "id": "auth_session:marie", "pv": 1, "permissions": ["calendar.access"] }
-- identité paul: { "id": "auth_session:paul", "pv": 1, "permissions": ["calendar.access"] }
-- identité lise: { "id": "auth_session:lise", "pv": 1, "permissions": ["calendar.access"] }
-- identité autre: { "id": "auth_session:autre", "pv": 1, "permissions": ["calendar.access"] }
-- identité membre: { "id": "auth_session:membre", "pv": 1, "permissions": [] }

-- préparation: deux organisations, agendas a et b de jean, a et b lus par marie, a écrit par paul, rien pour lise
{
    CREATE auth_organization:alpha CONTENT { slug: "alpha", name: "Alpha BTP" };
    CREATE auth_organization:beta CONTENT { slug: "beta", name: "Beta Bois" };
    FOR $person IN [["jean", "alpha"], ["marie", "alpha"], ["paul", "alpha"], ["lise", "alpha"], ["membre", "alpha"], ["autre", "beta"]] {
        LET $identity = type::record("auth_identity", $person[0]);
        LET $organization = type::record("auth_organization", $person[1]);
        CREATE $identity CONTENT { schema: auth_identity_schema:default_v1, traits: { email: string::concat($person[0], "@lyxal.test"), name: { first: $person[0], last: "Martin" } } };
        RELATE $identity->auth_member_of->$organization;
        CREATE type::record("auth_session", $person[0]) CONTENT { identity: $identity, organization: $organization, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d };
    };
    -- jean est aussi membre de beta : même personne, autre organisation
    RELATE auth_identity:jean->auth_member_of->auth_organization:beta;
    LET $jean = { identity: auth_identity:jean, tenant: auth_organization:alpha };
    LET $a = fn::calendar_collection_insert($jean, "a", "A", { description: "Chantiers", components: ["VEVENT", "VTODO"], sort_order: 3 }).calendar.collection;
    LET $b = fn::calendar_collection_insert($jean, "b", "B", { components: ["VEVENT", "VTODO"] }).calendar.collection;
    fn::calendar_collection_insert({ identity: auth_identity:autre, tenant: auth_organization:beta }, "x", "X", {});
    RELATE auth_identity:marie->calendar_access->$a CONTENT { tenant: auth_organization:alpha, level: "read", name: "A de Jean" };
    RELATE auth_identity:marie->calendar_access->$b CONTENT { tenant: auth_organization:alpha, level: "read", name: "B de Jean" };
    RELATE auth_identity:paul->calendar_access->$a CONTENT { tenant: auth_organization:alpha, level: "write", name: "A de Jean" };
    RELATE auth_identity:lise->calendar_access->$b CONTENT { tenant: auth_organization:alpha, level: "freebusy", name: "B de Jean" };
    DEFINE TABLE OVERWRITE passe SCHEMALESS PERMISSIONS FULL;
    CREATE passe:x SET a = $a, b = $b;
    DEFINE FUNCTION OVERWRITE fn::essai_put($home: string, $name: string, $object: record) -> any {
        RETURN fn::essai_ecrit($home, $name, $object, "VEVENT");
    };
    DEFINE FUNCTION OVERWRITE fn::essai_ecrit($home: string, $name: string, $object: record, $component: string) -> any {
        RETURN fn::calendar_object_put({ calendar: $home, name: $name, object: <string> $object, uid: <string> $object, component: $component, size: 10, starts_at: d"2026-06-01T08:00:00Z", ends_at: d"2026-06-01T09:00:00Z", recurring: false, facts: { privacy: "public", instances: [], exact: [] }, alarm: false, content: <bytes> "chiffre", sealed_key: "enc:v2:essai:QUJD" }).ok;
    };
    -- Client à jour de ses deux agendas, puis ce qui a changé depuis (session système, au nom de quelqu'un)
    DEFINE FUNCTION OVERWRITE fn::essai_marques() -> array { RETURN (SELECT id, seq AS since, seq AS base FROM [passe:x.a, passe:x.b]); };
    DEFINE FUNCTION OVERWRITE fn::essai_depuis($marks: array) -> any { LET $all = fn::calendar_account_changes({ calendars: $marks }).data; RETURN { created: $all.created.id, updated: $all.updated.id, destroyed: $all.destroyed.id, more: $all.more }; };
};

-- test: compte du propriétaire : ses agendas, le premier créé par défaut
-- en tant que: jean
{
    LET $all = fn::calendar_account_list({});
    LET $list = $all.data[0].calendars;
    RETURN $all.ok AND array::len($all.data) == 1 AND $all.data[0].owner == auth_identity:jean AND $all.data[0].name IS NONE AND $list.calendar == ["a", "b"]
        AND $list[0].{ name, subscribed, default, level, seq, floor, visible, availability, object_count } == { name: "A", subscribed: true, default: true, level: "owner", seq: 0, floor: 0, visible: true, availability: "all", object_count: NONE }
        AND $list[0].sort_order == 3 AND $list[0].id == passe:x.a AND string::len($list[0].epoch) == 12 AND !$list[1].default;
};

-- test: compte d'un autre : son propre compte d'abord, même vide ; partage jamais ouvert compris
-- en tant que: marie
{
    LET $all = fn::calendar_account_list({}).data;
    RETURN $all.owner == [auth_identity:marie, auth_identity:jean] AND $all[0].calendars == [] AND $all[1].calendars.name == ["A de Jean", "B de Jean"]
        AND $all[1].calendars.level == ["read", "read"] AND $all[1].calendars[0].calendar IS NONE AND $all[1].calendars.subscribed == [true, true] AND !$all[1].calendars[0].default;
};

-- test: partage ôté de chez soi : rendu, dit non suivi
-- en tant que: marie
{
    fn::calendar_home_open({});
    LET $hidden = fn::calendar_shared_set({ collection: <string> passe:x.b, hidden: true }).ok;
    LET $list = fn::calendar_account_list({}).data[1].calendars;
    RETURN $hidden AND $list.subscribed == [true, false] AND $list[0].calendar IS NOT NONE;
};

-- test: noms des propriétaires : session système seulement ; autre organisation : rien des agendas de celle-ci
{
    LET $of = |$name: string, $tenant: string| fn::calendar_account_list({ person: { identity: string::concat("auth_identity:", $name), tenant: string::concat("auth_organization:", $tenant) } });
    LET $marie = $of("marie", "alpha");
    LET $away = $of("jean", "beta");
    LET $other = $of("marie", "beta");
    RETURN $marie.data.name == ["marie Martin", "jean Martin"] AND $away.data.owner == [auth_identity:jean] AND $away.data[0].calendars == [] AND array::len($other.data) == 1 AND $other.data[0].calendars == [];
};

-- test: détails d'un agenda : description et alarmes de sa propre vue ; l'empreinte ne change qu'avec elles
-- en tant que: jean
{
    LET $mark = || fn::calendar_account_list({}).data[0].calendars.details;
    LET $alarms = fn::calendar_alarm_properties().map(|$name| { name: $name, value: "<alarme/>" });
    LET $other = { name: "{urn:essai}autre", value: "<autre/>" };
    LET $first = $mark();
    fn::calendar_collection_update({ calendar: "a", properties: [$other], sort_order: 4 });
    LET $same = $mark();
    fn::calendar_collection_update({ calendar: "a", properties: [$other, $alarms[0], $alarms[1]] });
    LET $second = $mark();
    LET $read = fn::calendar_account_details({ calendars: [passe:x.b, passe:x.a, calendar_collection:inconnu] }).data;
    fn::calendar_collection_update({ calendar: "a", clear: ["description"] });
    LET $last = $mark();
    fn::calendar_collection_update({ calendar: "a", properties: [], description: "Chantiers", sort_order: 3 });
    RETURN array::len($alarms) == 2 AND $first.all(|$one| string::len($one) == 16) AND $first[0] != $first[1] AND $same == $first AND $second[0] != $first[0] AND $second[1] == $first[1]
        AND $last[0] != $second[0] AND $mark() == $first AND array::len($read) == 2
        AND $read.find(|$one| $one.id = passe:x.a) == { id: passe:x.a, description: "Chantiers", alarms: $alarms } AND $read.find(|$one| $one.id = passe:x.b) == { id: passe:x.b, description: NONE, alarms: [] };
};

-- test: détails : rien de la vue d'un autre, rien d'un agenda qui n'est pas lu
-- en tant que: lise
RETURN fn::calendar_account_details({ calendars: [passe:x.a, passe:x.b] }).data == [] AND fn::calendar_account_details({ calendars: [] }).error.code == "CALENDAR_INVALID_PARAMETERS";

-- test: détails d'un partage jamais ouvert
-- en tant que: paul
RETURN fn::calendar_account_details({ calendars: [passe:x.a] }).data == [{ id: passe:x.a, description: NONE, alarms: [] }];

-- test: droits refusés : sans permission, ou au nom d'un autre
-- en tant que: membre
{
    LET $p = { identity: "auth_identity:jean", tenant: "auth_organization:alpha" };
    RETURN [{}, { person: $p }].all(|$who| [fn::calendar_account_list($who), fn::calendar_account_changes($who), fn::calendar_account_details(object::extend({ calendars: [passe:x.a] }, $who)), fn::calendar_object_find(object::extend({ objects: [calendar_object:c1] }, $who))]
        .all(|$answer| $answer.error.code == "CALENDAR_PERMISSION_DENIED"));
};

-- préparation: numéros de départ
UPSERT passe:marques SET zero = fn::essai_marques();

-- test: créé, puis modifié ; créé et supprimé entre deux lectures : rien
-- en tant que: jean
{
    fn::essai_put("a", "un.ics", calendar_object:c1);
    fn::essai_put("a", "deux.ics", calendar_object:c2);
    LET $first = fn::essai_depuis(passe:marques.zero);
    LET $marks = fn::essai_marques();
    fn::essai_put("a", "un.ics", calendar_object:c1);
    fn::essai_put("b", "trois.ics", calendar_object:c3);
    fn::calendar_object_delete({ calendar: "b", name: "trois.ics" });
    LET $second = fn::essai_depuis($marks);
    RETURN $first == { created: [calendar_object:c1, calendar_object:c2], updated: [], destroyed: [], more: false }
        AND $second == { created: [], updated: [calendar_object:c1], destroyed: [], more: false }
        AND fn::essai_depuis(fn::essai_marques()) == { created: [], updated: [], destroyed: [], more: false };
};

-- test: nom supprimé puis repris par un autre objet : les deux sont dits ; CalDAV ne voit que le nom
-- en tant que: jean
{
    LET $marks = fn::essai_marques();
    LET $home = fn::calendar_collection_get({ calendar: "a" }).data;
    fn::calendar_object_delete({ calendar: "a", name: "deux.ics" });
    fn::essai_put("a", "deux.ics", calendar_object:c4);
    LET $dav = fn::calendar_changes({ calendar: "a", epoch: $home.epoch, since: $home.seq }).data.changes;
    RETURN fn::essai_depuis($marks) == { created: [calendar_object:c4], updated: [], destroyed: [calendar_object:c2], more: false }
        AND array::len($dav) == 1 AND $dav[0].name == "deux.ics" AND $dav[0].object.object == calendar_object:c4
        AND (SELECT name, object, create_seq FROM calendar_tombstone WHERE object = calendar_object:c2) == [{ name: NONE, object: calendar_object:c2, create_seq: 2 }];
};

-- test: renommé : modifié, sans pierre tombale à son identifiant ; numéro d'arrivée gardé
-- en tant que: jean
{
    LET $marks = fn::essai_marques();
    LET $was = calendar_object:c1.create_seq;
    LET $done = fn::calendar_object_move({ calendar: "a", name: "un.ics", to_calendar: "a", to_name: "uno.ics" }).ok;
    LET $changes = fn::essai_depuis($marks);
    LET $stones = (SELECT VALUE object FROM calendar_tombstone WHERE name = "un.ics");
    -- L'ancien nom repris : la ligne ne dit plus rien, elle disparaît
    LET $count = array::len(SELECT VALUE id FROM calendar_tombstone);
    fn::essai_put("a", "un.ics", calendar_object:c5);
    RETURN $done AND $changes == { created: [], updated: [calendar_object:c1], destroyed: [], more: false } AND $stones == [NONE] AND calendar_object:c1.create_seq == $was
        AND array::len(SELECT VALUE id FROM calendar_tombstone) == $count - 1;
};

-- test: déplacé dans le compte : modifié, à l'aller comme au retour ; supprimé ensuite : supprimé
-- en tant que: jean
{
    LET $marks = fn::essai_marques();
    fn::calendar_object_move({ calendar: "a", name: "uno.ics", to_calendar: "b", to_name: "uno.ics" });
    LET $away = fn::essai_depuis($marks);
    LET $later = fn::essai_marques();
    fn::calendar_object_move({ calendar: "b", name: "uno.ics", to_calendar: "a", to_name: "uno.ics" });
    LET $back = [fn::essai_depuis($marks), fn::essai_depuis($later)];
    LET $last = fn::essai_marques();
    fn::calendar_object_move({ calendar: "a", name: "uno.ics", to_calendar: "b", to_name: "uno.ics" });
    fn::calendar_object_delete({ calendar: "b", name: "uno.ics" });
    LET $gone = [fn::essai_depuis($marks), fn::essai_depuis($later), fn::essai_depuis($last)];
    LET $moved = { created: [], updated: [calendar_object:c1], destroyed: [], more: false };
    LET $out = { created: [], updated: [], destroyed: [calendar_object:c1], more: false };
    RETURN $away == $moved AND $back == [$moved, $moved] AND $gone == [$out, $out, $out];
};

-- test: agenda vu pour la première fois : ses objets sont créés ; un seul agenda demandé : un objet parti est supprimé
-- en tant que: jean
{
    LET $marks = fn::essai_marques();
    fn::calendar_object_move({ calendar: "a", name: "un.ics", to_calendar: "b", to_name: "un.ics" });
    LET $only = fn::calendar_account_changes({ calendars: [$marks[0]] }).data;
    LET $new = fn::calendar_account_changes({ calendars: [$marks[0]], initial: [$marks[1].id] }).data;
    LET $fresh = fn::calendar_account_changes({ initial: $marks.id }).data;
    RETURN $only.destroyed.id == [calendar_object:c5] AND $new.updated.id == [calendar_object:c5] AND $new.destroyed.id == [] AND $new.created.id == []
        AND array::sort($fresh.created.id) == [calendar_object:c4, calendar_object:c5] AND $fresh.updated.id == [] AND $fresh.destroyed.id == [] AND $fresh.reached.id == $marks.id;
};

-- test: pages : chaque agenda avance à son tour ; déplacé puis supprimé entre deux pages, un objet reste dit supprimé
-- en tant que: jean
{
    LET $marks = fn::essai_marques();
    FOR $n IN [6, 7, 8] { fn::essai_put("a", string::concat("n", <string> $n), type::record("calendar_object", string::concat("c", <string> $n))); };
    -- c4 quitte a, connu du client, pour b
    fn::calendar_object_move({ calendar: "a", name: "deux.ics", to_calendar: "b", to_name: "deux.ics" });
    LET $one = fn::calendar_account_changes({ calendars: $marks, limit: 4 }).data;
    LET $next = [{ id: $marks[0].id, since: $one.reached[0].seq, base: $marks[0].base }, $marks[1]];
    fn::calendar_object_delete({ calendar: "b", name: "deux.ics" });
    LET $two = fn::calendar_account_changes({ calendars: $next, limit: 4 }).data;
    LET $first = fn::calendar_account_changes({ calendars: $marks, limit: 1 }).data;
    RETURN array::len($one.created) == 3 AND $one.destroyed.id == [] AND $one.more AND array::len($one.reached) == 1
        AND $two.created.id == [] AND $two.destroyed.id == [calendar_object:c4] AND !$two.more AND $two.reached.id == [$marks[1].id]
        AND $first.created.id == [calendar_object:c6] AND $first.reached == [{ id: $marks[0].id, seq: $marks[0].since + 1 }];
};

-- test: tâche : ni créée ni modifiée ; un événement devenu tâche est supprimé pour JMAP, puis modifié ou créé s'il redevient événement
-- en tant que: jean
{
    LET $marks = fn::essai_marques();
    fn::essai_ecrit("a", "tache.ics", calendar_object:t1, "VTODO");
    fn::essai_ecrit("a", "e.ics", calendar_object:t2, "VEVENT");
    LET $new = fn::essai_depuis($marks);
    LET $later = fn::essai_marques();
    fn::essai_ecrit("a", "e.ics", calendar_object:t2, "VTODO");
    LET $turned = fn::essai_depuis($later);
    LET $between = fn::essai_marques();
    LET $stone = (SELECT name, create_seq FROM calendar_tombstone WHERE object = calendar_object:t2);
    fn::essai_ecrit("a", "e.ics", calendar_object:t2, "VEVENT");
    LET $again = [fn::essai_depuis($later), fn::essai_depuis($between), fn::essai_depuis($marks)];
    fn::calendar_object_delete({ calendar: "a", name: "tache.ics" });
    fn::calendar_object_delete({ calendar: "a", name: "e.ics" });
    RETURN $new == { created: [calendar_object:t2], updated: [], destroyed: [], more: false } AND $turned == { created: [], updated: [], destroyed: [calendar_object:t2], more: false }
        AND $stone == [{ name: NONE, create_seq: $later[0].since }]
        AND $again == [{ created: [], updated: [calendar_object:t2], destroyed: [], more: false }, { created: [calendar_object:t2], updated: [], destroyed: [], more: false }, { created: [calendar_object:t2], updated: [], destroyed: [], more: false }];
};

-- test: numéros inconnus, doublons et entrées fausses
-- en tant que: jean
{
    LET $m = fn::essai_marques()[0];
    LET $code = |$given: object| fn::calendar_account_changes($given).error.code;
    LET $late = $code({ calendars: [object::extend($m, { since: $m.since + 1 })] });
    LET $odd = $code({ calendars: [object::extend($m, { since: 1 })] });
    LET $twice = [$code({ calendars: [$m, $m] }), $code({ calendars: [$m], initial: [$m.id] })];
    LET $bad = [{ calendars: [{ id: $m.id }] }, { calendars: [1] }, { calendars: [{ id: "calendar_collection:x", since: 0, base: 0 }] }, { initial: [calendar_object:c1] }, { limit: 0 }, { limit: 5001 }, { autre: 1 }].map($code);
    RETURN $late == "CALENDAR_SYNC_TOKEN_EXPIRED" AND $odd == "CALENDAR_SYNC_TOKEN_EXPIRED" AND $twice == ["CALENDAR_INVALID_PARAMETERS", "CALENDAR_INVALID_PARAMETERS"]
        AND $bad.all(|$one| $one == "CALENDAR_INVALID_PARAMETERS") AND $code({ calendars: [], initial: [calendar_collection:absent] }) == "CALENDAR_NOT_FOUND";
};

-- test: un lecteur ne reçoit rien par sa session, que l'hôte masque ; par l'hôte : le texte et les adresses du propriétaire
-- en tant que: marie
RETURN fn::calendar_account_changes({ initial: [passe:x.a, passe:x.b] }).error.code == "CALENDAR_NOT_FOUND"
    AND fn::calendar_object_find({ objects: [calendar_object:c5], content: true }).data == { calendars: [], items: [{ id: calendar_object:c5, collection: NONE, object: NONE, content: NONE, sealed_key: NONE, announced: NONE, personal: NONE }] };

-- test: même lecteur, au nom de qui l'hôte lit
{
    CREATE auth_address CONTENT { identity: auth_identity:jean, channel: "email", value: "jean@lyxal.test", usage: "verification", verified_at: time::now() };
    LET $who = { identity: "auth_identity:marie", tenant: "auth_organization:alpha" };
    LET $own = { identity: "auth_identity:jean", tenant: "auth_organization:alpha" };
    LET $read = fn::calendar_account_changes({ initial: [passe:x.a, passe:x.b], person: $who }).data;
    LET $find = fn::calendar_object_find({ objects: [calendar_object:c5], content: true, person: $who }).data;
    LET $list = fn::calendar_object_find({ objects: [calendar_object:c5], person: $who }).data;
    LET $mine = fn::calendar_object_find({ objects: [calendar_object:c5], content: true, person: $own }).data;
    RETURN array::len($read.created) == 4 AND $find.calendars[0].{ level, addresses } == { level: "read", addresses: ["jean@lyxal.test"] } AND $find.items[0].content == <bytes> "chiffre"
        AND $find.items[0].collection == passe:x.b AND $list.calendars[0].addresses == [] AND $mine.calendars[0].{ level, addresses } == { level: "owner", addresses: [] };
};

-- test: écrivain d'un seul agenda : l'autre est introuvable, ses objets aussi
-- en tant que: paul
{
    LET $found = fn::calendar_object_find({ objects: [calendar_object:c6, calendar_object:c5, calendar_object:inconnue] }).data;
    RETURN fn::calendar_account_changes({ initial: [passe:x.a] }).ok AND fn::calendar_account_changes({ initial: [passe:x.a, passe:x.b] }).error.code == "CALENDAR_NOT_FOUND"
        AND $found.items[0].object.name == "n6" AND $found.items[1] == { id: calendar_object:c5, collection: NONE, object: NONE } AND $found.items[2] == { id: calendar_object:inconnue, collection: NONE, object: NONE };
};

-- test: étranger de la même organisation
-- en tant que: lise
RETURN fn::calendar_account_list({}).data.owner == [auth_identity:lise] AND fn::calendar_account_changes({ initial: [passe:x.a] }).error.code == "CALENDAR_NOT_FOUND"
    AND fn::calendar_object_find({ objects: [calendar_object:c6], content: true }).data == { calendars: [], items: [{ id: calendar_object:c6, collection: NONE, object: NONE, content: NONE, sealed_key: NONE, announced: NONE, personal: NONE }] };

-- test: autre organisation, par sa session
-- en tant que: autre
RETURN fn::calendar_account_list({}).data[0].calendars.calendar == ["x"] AND fn::calendar_account_changes({ initial: [passe:x.a] }).error.code == "CALENDAR_NOT_FOUND"
    AND fn::calendar_object_find({ objects: [calendar_object:c6] }).data.items == [{ id: calendar_object:c6, collection: NONE, object: NONE }];

-- test: autre organisation, session système : le propriétaire même n'y lit rien ; droits par personne
{
    LET $as = |$name: string, $tenant: string| { identity: string::concat("auth_identity:", $name), tenant: string::concat("auth_organization:", $tenant) };
    LET $a = passe:x.a;
    LET $see = |$who: object| [fn::calendar_account_changes({ initial: [$a], person: $who }).error.code, fn::calendar_object_find({ objects: [calendar_object:c6], person: $who }).data.items[0].object.name];
    RETURN $see($as("jean", "alpha")) == [NONE, "n6"] AND $see($as("marie", "alpha")) == [NONE, "n6"]
        AND $see($as("jean", "beta")) == ["CALENDAR_NOT_FOUND", NONE] AND $see($as("marie", "beta")) == ["CALENDAR_NOT_FOUND", NONE] AND $see($as("lise", "alpha")) == ["CALENDAR_NOT_FOUND", NONE] AND $see($as("autre", "beta")) == ["CALENDAR_NOT_FOUND", NONE]
        AND array::len(fn::calendar_readable({ identity: auth_identity:paul, tenant: auth_organization:alpha }, [$a, passe:x.b], "write")) == 1;
};

-- test: lecture bornée en octets ; ordre et doublon demandés gardés
-- en tant que: jean
{
    LET $read = fn::calendar_object_find({ objects: [calendar_object:c7, calendar_object:absente, calendar_object:c6, calendar_object:c8], content: true, max_bytes: 19 }).data.items;
    LET $code = |$given: object| fn::calendar_object_find($given).error.code;
    LET $bad = [{ objects: [] }, { objects: ["calendar_object:c7"] }, { objects: [calendar_collection:x] }, {}].map($code);
    RETURN $read.id == [calendar_object:c7, calendar_object:absente, calendar_object:c6] AND $read[0].sealed_key == "enc:v2:essai:QUJD" AND $read[1].object IS NONE AND $read[2].too_long AND $read[2].content IS NONE
        AND $bad.all(|$one| $one == "CALENDAR_INVALID_PARAMETERS");
};

-- test: numéro d'arrivée posé par la garde, jamais choisi
-- attendu-erreur: CALENDAR_WRITE_FORBIDDEN
UPDATE calendar_object:c6 SET seq = collection.seq + 1, create_seq = 1;

-- test: objet repris dix fois sous le même nom : dix lignes, une seule nommée au plus
-- en tant que: jean
{
    LET $marks = fn::essai_marques();
    LET $stones = array::len(SELECT VALUE id FROM calendar_tombstone);
    FOR $n IN 0..10 {
        fn::essai_put("b", "dix.ics", type::record("calendar_object", string::concat("d", <string> $n)));
        fn::calendar_object_delete({ calendar: "b", name: "dix.ics" });
    };
    LET $rows = (SELECT name FROM calendar_tombstone WHERE collection = $marks[1].id AND seq > $marks[1].since);
    RETURN array::len($rows) == 10 AND array::len($rows.filter(|$row| $row.name IS NOT NONE)) == 1 AND array::len(SELECT VALUE id FROM calendar_tombstone) == $stones + 10
        AND fn::essai_depuis($marks) == { created: [], updated: [], destroyed: [], more: false };
};

-- préparation: les mêmes lignes, plus vieilles que leur conservation
{
    LET $old = (SELECT * OMIT id, created_at FROM calendar_tombstone);
    DELETE calendar_tombstone;
    FOR $row IN $old { CREATE calendar_tombstone CONTENT object::extend($row, { created_at: time::now() - 100d }); };
};

-- test: la purge les retire toutes, sans nom comprises, et la borne avance ; un état plus ancien ne se calcule plus
{
    LET $b = passe:x.b;
    LET $purged = fn::calendar_purge({ step: "tombstones" }).data;
    LET $seq = $b.seq;
    LET $person = { identity: "auth_identity:jean", tenant: "auth_organization:alpha" };
    LET $ask = |$since: int, $base: int| fn::calendar_account_changes({ calendars: [{ id: $b, since: $since, base: $base }], person: $person });
    LET $new = $ask(0, 0);
    LET $old = $ask(1, 1);
    LET $middle = $ask($seq, 1);
    LET $now = $ask($seq, $seq);
    RETURN $purged.done > 10 AND array::len(SELECT VALUE id FROM calendar_tombstone) == 0 AND $b.floor == $seq
        AND $new.ok AND $old.error.code == "CALENDAR_SYNC_TOKEN_EXPIRED" AND $middle.error.code == "CALENDAR_SYNC_TOKEN_EXPIRED" AND $now.ok;
};

-- préparation: lecture des noms en panne
{
    DEFINE FUNCTION OVERWRITE fn::auth_member_names($params: object) { RETURN fn::error_result("AUTH_PERMISSION_DENIED", "fr", {}); };
};

-- test: noms illisibles : une erreur du module, sans personne nommée, jamais des comptes sans nom
{
    LET $all = fn::calendar_account_list({ person: { identity: "auth_identity:marie", tenant: "auth_organization:alpha" } });
    RETURN !$all.ok AND $all.error.code == "CALENDAR_NAMES_UNAVAILABLE" AND !string::contains(<string> $all.error, "marie");
};
