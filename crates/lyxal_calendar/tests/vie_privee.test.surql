-- lyxal-test: assertions
-- Vie privée d'un événement, dates reçues sans leur série, valeurs personnelles, version que les invités ont : ce que chacun
-- en apprend, ce qui se compte et ce qui s'efface.
--
-- identité jean: { "id": "auth_session:jean", "pv": 1, "permissions": ["calendar.access"] }
-- identité marie: { "id": "auth_session:marie", "pv": 1, "permissions": ["calendar.access"] }
-- identité paul: { "id": "auth_session:paul", "pv": 1, "permissions": ["calendar.access"] }
-- identité autre: { "id": "auth_session:autre", "pv": 1, "permissions": ["calendar.access"] }

-- préparation: agendas a et b de jean ; a lu par marie, écrit par paul ; b lu par l'organisation
{
    CREATE auth_organization:alpha CONTENT { slug: "alpha", name: "Alpha BTP" };
    CREATE auth_organization:beta CONTENT { slug: "beta", name: "Beta Bois" };
    FOR $person IN [["jean", "alpha"], ["marie", "alpha"], ["paul", "alpha"], ["autre", "beta"]] {
        LET $identity = type::record("auth_identity", $person[0]);
        LET $organization = type::record("auth_organization", $person[1]);
        CREATE $identity CONTENT { schema: auth_identity_schema:default_v1, traits: { email: string::concat($person[0], "@lyxal.test"), name: { first: $person[0], last: "Martin" } } };
        RELATE $identity->auth_member_of->$organization;
        CREATE type::record("auth_session", $person[0]) CONTENT { identity: $identity, organization: $organization, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d };
    };
    -- marie est aussi membre de beta : même personne, autre organisation
    RELATE auth_identity:marie->auth_member_of->auth_organization:beta;
    LET $jean = { identity: auth_identity:jean, tenant: auth_organization:alpha };
    LET $a = fn::calendar_collection_insert($jean, "a", "A", {}).calendar.collection;
    LET $b = fn::calendar_collection_insert($jean, "b", "B", {}).calendar.collection;
    RELATE auth_identity:marie->calendar_access->$a CONTENT { tenant: auth_organization:alpha, level: "read", name: "A de Jean" };
    RELATE auth_identity:paul->calendar_access->$a CONTENT { tenant: auth_organization:alpha, level: "write", name: "A de Jean" };
    RELATE auth_organization:alpha->calendar_access->$b CONTENT { tenant: auth_organization:alpha, level: "read", name: "B de Jean" };
    DEFINE TABLE OVERWRITE passe SCHEMALESS PERMISSIONS FULL;
    CREATE passe:x SET a = $a, b = $b;
    DEFINE FUNCTION OVERWRITE fn::essai_qui($name: string, $tenant: string) -> any { RETURN { identity: string::concat("auth_identity:", $name), tenant: string::concat("auth_organization:", $tenant) }; };
    DEFINE FUNCTION OVERWRITE fn::essai_put($home: string, $id: string, $facts: object, $more: object) -> any {
        RETURN fn::calendar_object_put(object::extend({
            calendar: $home, name: string::concat($id, ".ics"), object: string::concat("calendar_object:", $id), uid: $id, component: "VEVENT", size: 100,
            starts_at: d"2026-06-01T08:00:00Z", ends_at: d"2026-06-01T09:00:00Z", recurring: false, facts: object::extend({ privacy: "public", instances: [], exact: [d"2026-06-01T08:00:00Z", d"2026-06-01T09:00:00Z"] }, $facts),
            content: <bytes> "chiffre", sealed_key: "enc:v2:cle-a:QUJD"
        }, $more));
    };
    -- Ce qu'une personne apprend depuis un numéro, par l'hôte
    DEFINE FUNCTION OVERWRITE fn::essai_vu($name: string, $since: int) -> any {
        LET $all = fn::calendar_account_changes({ calendars: [{ id: passe:x.a, since: $since, base: $since }], person: fn::essai_qui($name, "alpha") }).data;
        RETURN $all.{ created, updated, destroyed };
    };
    DEFINE FUNCTION OVERWRITE fn::essai_note($id: string, $personal: string, $more: object) -> any {
        RETURN fn::calendar_personal_set({ object: string::concat("calendar_object:", $id), person: $more.person, values: object::extend({ personal: string::concat("calendar_personal:", $personal), size: 50, content: <bytes> "couleur", sealed_key: "enc:v2:cle-a:QUJD" }, object::remove($more, "person")) });
    };
    DEFINE FUNCTION OVERWRITE fn::essai_volume($name: string) -> any {
        RETURN (SELECT personal_seq, personal_size FROM ONLY calendar_inbox WHERE identity = type::record("auth_identity", $name) AND tenant = auth_organization:alpha LIMIT 1);
    };
};

-- test: ce que l'hôte a lu du texte est obligatoire : un oubli est refusé, jamais « public »
-- en tant que: jean
{
    LET $base = { calendar: "a", name: "x.ics", object: "calendar_object:x", uid: "x", component: "VEVENT", size: 1, starts_at: time::now(), ends_at: time::now(), recurring: false, content: <bytes> "x", sealed_key: "enc:v2:cle-a:QUJD" };
    LET $facts = { privacy: "public", instances: [], exact: [] };
    LET $without = |$name: string| object::from_entries(object::entries($facts).filter(|$one| $one[0] != $name));
    LET $codes = [$without("privacy"), $without("instances"), $without("exact"), object::extend($facts, { privacy: "confidential" }), object::extend($facts, { instances: ["demain"] }),
        object::extend($facts, { instances: ["20260601T080000", "20260601T080000"] }), object::extend($facts, { autre: 1 })].map(|$one| fn::calendar_object_put(object::extend($base, { facts: $one })).error.code);
    RETURN $codes.all(|$one| $one == "CALENDAR_INVALID_PARAMETERS") AND fn::calendar_object_put($base).error.details.fields.facts IS NOT NONE
        AND !fn::calendar_facts_check($without("privacy")).valid AND fn::calendar_facts_check($facts).valid
        AND !fn::calendar_write_check({ calendar: "calendar_collection:x", object: "calendar_object:x", uid: "x", component: "VEVENT", size: 1, starts_at: time::now(), ends_at: time::now(), recurring: false, content: <bytes> "x", sealed_key: "enc:v2:cle-a:QUJD" }).valid
        AND !record::exists(calendar_object:x);
};

-- test: public, privé et secret : le propriétaire voit tout ; un autre ne sait rien du secret, même s'il écrit
-- en tant que: jean
fn::essai_put("a", "ouvert", {}, {}).ok AND fn::essai_put("a", "discret", { privacy: "private" }, {}).ok AND fn::essai_put("a", "secret", { privacy: "secret" }, {}).ok;

-- test: changements, lecture et parcours, propriétaire et lecteur
{
    LET $names = |$name: string| { LET $seen = fn::essai_vu($name, 0); RETURN array::sort($seen.created.id); };
    LET $scan = |$name: string, $more: object| { LET $page = fn::calendar_object_scan(object::extend({ calendars: [passe:x.a], person: fn::essai_qui($name, "alpha") }, $more)).data; RETURN array::sort($page.items.id); };
    LET $find = |$name: string| fn::calendar_object_find({ objects: [calendar_object:secret, calendar_object:discret], content: true, person: fn::essai_qui($name, "alpha") }).data.items;
    LET $all = [calendar_object:discret, calendar_object:ouvert, calendar_object:secret];
    LET $some = [calendar_object:discret, calendar_object:ouvert];
    LET $own = $find("jean");
    LET $reader = $find("marie");
    LET $writer = $find("paul");
    LET $window = { from: d"2026-06-01T00:00:00Z", until: d"2026-06-02T00:00:00Z" };
    RETURN $names("jean") == $all AND $names("marie") == $some AND $names("paul") == $some
        AND $scan("jean", {}) == $all AND $scan("marie", {}) == $some AND $scan("paul", {}) == $some
        AND $scan("jean", $window) == $all AND $scan("marie", $window) == $some
        AND $scan("jean", { uid: "secret" }) == [calendar_object:secret] AND $scan("marie", { uid: "secret" }) == []
        AND $own[0].object.privacy == "secret" AND $reader[0].object IS NONE AND $reader[0].content IS NONE AND $reader[0].collection IS NONE AND $reader[1].object.privacy == "private"
        AND $writer[0].object IS NONE;
};

-- test: devenir secret, c'est disparaître pour un lecteur ; le propriétaire voit une modification ; et l'inverse
{
    LET $as_owner = fn::calendar_object_same_form({ collection: 1, component: "VEVENT", privacy: "public" }, { collection: 1, component: "VEVENT", privacy: "private" });
    LET $turned = fn::calendar_object_same_form({ collection: 1, component: "VEVENT", privacy: "public" }, { collection: 1, component: "VEVENT", privacy: "secret" });
    UPSERT passe:marque SET seq = passe:x.a.seq;
    RETURN $as_owner AND !$turned;
};

-- test: jean le cache
-- en tant que: jean
fn::essai_put("a", "ouvert", { privacy: "secret" }, {}).ok;

-- test: supprimé pour marie, modifié pour jean
{
    LET $since = passe:marque.seq;
    LET $marie = fn::essai_vu("marie", $since);
    LET $jean = fn::essai_vu("jean", $since);
    UPSERT passe:marque SET seq = passe:x.a.seq;
    RETURN $marie == { created: [], updated: [], destroyed: [{ id: calendar_object:ouvert, instance: NONE }] }
        AND $jean == { created: [], updated: [{ id: calendar_object:ouvert, instance: NONE }], destroyed: [] };
};

-- test: jean le rouvre, et supprime le secret
-- en tant que: jean
fn::essai_put("a", "ouvert", {}, {}).ok AND fn::calendar_object_delete({ calendar: "a", name: "secret.ics" }).ok;

-- test: créé pour marie, qui n'apprend rien du secret supprimé ; jean apprend les deux
{
    LET $since = passe:marque.seq;
    RETURN fn::essai_vu("marie", $since) == { created: [{ id: calendar_object:ouvert, instance: NONE }], updated: [], destroyed: [] }
        AND fn::essai_vu("jean", $since) == { created: [], updated: [{ id: calendar_object:ouvert, instance: NONE }], destroyed: [{ id: calendar_object:secret, instance: NONE }] }
        AND (SELECT VALUE secret FROM calendar_tombstone WHERE object = calendar_object:secret) == [true];
};

-- test: dates reçues sans leur série : un événement chacune, qui arrive et part pour elle-même
-- en tant que: jean
{
    LET $start = passe:x.a.seq;
    LET $facts = |$dates: array| { instances: $dates, exact: [] };
    LET $put = [fn::essai_put("a", "dates", $facts(["20260601T080000", "20260602T080000"]), {}).ok];
    LET $first = fn::calendar_account_changes({ calendars: [{ id: passe:x.a, since: $start, base: $start }] }).data;
    LET $second_seq = passe:x.a.seq;
    LET $again = fn::essai_put("a", "dates", $facts(["20260602T080000", "20260603T080000"]), {}).ok;
    LET $second = fn::calendar_account_changes({ calendars: [{ id: passe:x.a, since: $second_seq, base: $second_seq }] }).data;
    LET $third_seq = passe:x.a.seq;
    LET $whole = fn::essai_put("a", "dates", {}, {}).ok;
    LET $third = fn::calendar_account_changes({ calendars: [{ id: passe:x.a, since: $third_seq, base: $third_seq }] }).data;
    -- D'un bout à l'autre : jamais vu avant, il n'est que créé
    LET $all = fn::calendar_account_changes({ calendars: [{ id: passe:x.a, since: $start, base: $start }] }).data;
    LET $one = |$date: any| { id: calendar_object:dates, instance: $date };
    RETURN $put == [true] AND $again AND $whole AND array::sort($first.created.instance) == ["20260601T080000", "20260602T080000"] AND $first.updated == []
        AND $second.created == [$one("20260603T080000")] AND $second.updated == [$one("20260602T080000")] AND $second.destroyed == [$one("20260601T080000")]
        AND $third.created == [$one(NONE)] AND $third.updated == [] AND array::sort($third.destroyed.instance) == ["20260602T080000", "20260603T080000"]
        AND $all.created == [$one(NONE)] AND $all.destroyed == []
        AND fn::calendar_object_left(NONE, NONE) == [];
};

-- test: une page se coupe entre deux objets ; un objet plus grand que la page à lui seul : refaire une synchronisation
-- en tant que: jean
{
    LET $start = passe:x.a.seq;
    fn::essai_put("a", "seul", {}, {});
    fn::essai_put("a", "dates", { instances: ["20260601T080000", "20260602T080000", "20260603T080000"] }, {});
    LET $ask = |$since: int, $limit: int| fn::calendar_account_changes({ calendars: [{ id: passe:x.a, since: $since, base: $start }], limit: $limit });
    LET $page_answer = $ask($start, 4);
    LET $page = $page_answer.data;
    LET $next = $page.reached[0].seq;
    LET $rest_answer = $ask($next, 4);
    LET $rest = $rest_answer.data;
    LET $small = $ask($next, 2);
    LET $forms = fn::calendar_changes_expand([{ id: calendar_object:y, instances: NONE, seq: 3, create_seq: 3 }], 2);
    LET $names = fn::calendar_changes_names([calendar_object:y, [calendar_object:y, "d"]]);
    LET $idle = fn::calendar_changes_read([{ id: passe:x.a, seq: $start, since: $start, base: $start, mine: true }], 5);
    RETURN $page.created.id == [calendar_object:seul] AND $page.more AND $page.reached == [{ id: passe:x.a, seq: $start + 1 }]
        AND array::len($rest.created) == 3 AND $rest.destroyed.id == [calendar_object:dates] AND !$rest.more
        AND $small.error.code == "CALENDAR_SYNC_TOKEN_EXPIRED"
        AND $forms.arrived == [true]
        AND $names == [{ id: calendar_object:y, instance: NONE }, { id: calendar_object:y, instance: "d" }]
        AND $idle == { rows: [], reached: [], more: false };
};

-- test: numéros d'arrivée : gardés tant que l'événement reste ce qu'il était, jamais choisis
{
    LET $old = { collection: 1, component: "VEVENT", privacy: "public", create_seq: 4, instances: [{ key: "a", create_seq: 4 }] };
    LET $arrival = fn::calendar_object_arrival($old, { collection: 1, component: "VEVENT", privacy: "private", seq: 9, instances: [{ key: "a" }, { key: "b" }] });
    RETURN $arrival == { create_seq: 4, instances: [{ key: "a", create_seq: 4 }, { key: "b", create_seq: 9 }] }
        AND fn::calendar_object_arrival($old, { collection: 1, component: "VEVENT", privacy: "secret", seq: 9, instances: [{ key: "a" }] }) == { create_seq: 9, instances: [{ key: "a", create_seq: 9 }] };
};

-- test: garde : une date datée d'une autre écriture est refusée
-- attendu-erreur: CALENDAR_WRITE_FORBIDDEN
UPDATE calendar_object:dates SET seq = collection.seq + 1, instances = [{ key: "20260601T080000", create_seq: 1 }];

-- test: parcours par pages : tout une fois, dans l'ordre des numéros ; tâches jamais
-- en tant que: jean
{
    fn::essai_put("b", "b1", {}, {});
    fn::essai_put("b", "tache", {}, { component: "VTODO" });
    fn::essai_put("b", "b2", {}, { starts_at: d"2030-01-01T00:00:00Z", ends_at: d"2030-01-02T00:00:00Z" });
    LET $places = [passe:x.a, passe:x.b];
    LET $all = [calendar_object:b1, calendar_object:b2, calendar_object:dates, calendar_object:discret, calendar_object:ouvert, calendar_object:seul];
    LET $whole = fn::calendar_object_scan({ calendars: $places }).data;
    LET $walk = array::fold([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12], { items: [], after: NONE, open: true }, |$acc, $n| {
        IF !$acc.open { RETURN $acc; };
        LET $page = fn::calendar_object_scan(object::extend({ calendars: $places, limit: 2 }, IF $acc.after IS NONE { {} } ELSE { { after: $acc.after } })).data;
        RETURN { items: array::concat($acc.items, $page.items.id), after: $page.next, open: $page.next IS NOT NONE };
    });
    LET $window = array::fold([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12], { items: [], after: NONE, open: true }, |$acc, $n| {
        IF !$acc.open { RETURN $acc; };
        LET $page = fn::calendar_object_scan(object::extend({ calendars: $places, limit: 2, until: d"2029-01-01T00:00:00Z" }, IF $acc.after IS NONE { {} } ELSE { { after: $acc.after } })).data;
        RETURN { items: array::concat($acc.items, $page.items.id), after: $page.next, open: $page.next IS NOT NONE };
    });
    LET $dates = $whole.items.find(|$one| $one.id == calendar_object:dates);
    LET $plain = $whole.items.find(|$one| $one.id == calendar_object:b1);
    LET $code = |$given: object| fn::calendar_object_scan($given).error.code;
    RETURN $whole.next IS NONE AND array::sort($whole.items.id) == $all
        AND array::sort($walk.items) == $all AND !$walk.open AND array::sort($window.items) == array::complement($all, [calendar_object:b2]) AND !$window.open
        AND $dates.instances == ["20260601T080000", "20260602T080000", "20260603T080000"] AND $plain.instances IS NONE AND $plain.exact == [d"2026-06-01T08:00:00Z", d"2026-06-01T09:00:00Z"]
        AND [{}, { calendars: [] }, { calendars: [passe:x.a, passe:x.a] }, { calendars: [passe:x.a], after: { calendar: passe:x.b, seq: 0 } }].map($code) == ["CALENDAR_INVALID_PARAMETERS", "CALENDAR_INVALID_PARAMETERS", "CALENDAR_INVALID_PARAMETERS", "CALENDAR_INVALID_PARAMETERS"]
        AND fn::calendar_objects_light([]) == [];
};

-- test: parcours par octets : chaque page tient, aucune n'est vide, rien ne manque
-- en tant que: jean
{
    LET $places = [passe:x.a, passe:x.b];
    LET $whole = fn::calendar_object_scan({ calendars: $places }).data.items;
    LET $walk = |$more: object| array::fold(array::range(1..=12), { items: [], after: NONE, open: true, fits: true }, |$acc, $n| {
        IF !$acc.open { RETURN $acc; };
        LET $page = fn::calendar_object_scan(object::extend(object::extend({ calendars: $places, max_bytes: 150 }, $more), IF $acc.after IS NONE { {} } ELSE { { after: $acc.after } })).data;
        LET $fits = array::len($page.items) = 1 OR math::sum($page.items.clear_bytes) <= 150;
        RETURN { items: array::concat($acc.items, $page.items.id), after: $page.next, open: $page.next IS NOT NONE, fits: $acc.fits AND $fits AND array::len($page.items) > 0 };
    });
    LET $all = $walk({});
    LET $window = $walk({ until: d"2029-01-01T00:00:00Z" });
    LET $uid = $walk({ uid: "b1", max_bytes: 1 });
    RETURN math::sum($whole.clear_bytes) > 150 AND $all.fits AND !$all.open AND array::sort($all.items) == array::sort($whole.id)
        AND $window.fits AND !$window.open AND array::sort($window.items) == array::complement(array::sort($whole.id), [calendar_object:b2])
        AND $uid.items == [calendar_object:b1]
        AND fn::calendar_object_scan({ calendars: $places, max_bytes: 2097153 }).error.code == "CALENDAR_INVALID_PARAMETERS";
};

-- test: page coupée : dans l'ordre des agendas puis des numéros, un événement au moins, suite du dernier rendu
-- en tant que: jean
{
    LET $one = |$id: string, $calendar: string, $seq: int| { id: $id, collection: $calendar, seq: $seq, clear_bytes: 74 };
    LET $rows = [$one("c", "deux", 1), $one("b", "un", 7), $one("a", "un", 3)];
    LET $cut = |$most: int| { LET $page = fn::calendar_objects_page(["un", "deux"], $rows, { calendar: "deux", seq: 9 }, $most); RETURN [$page.items.id, $page.next]; };
    RETURN $cut(222) == [["c", "b", "a"], { calendar: "deux", seq: 9 }] AND $cut(221) == [["a", "b"], { calendar: "un", seq: 7 }] AND $cut(1) == [["a"], { calendar: "un", seq: 3 }];
};

-- test: le poids d'un événement vient de ce qu'il a en clair, jamais de qui l'écrit
{
    LET $dates = calendar_object:dates.clear_bytes;
    LET $plain = calendar_object:b1.clear_bytes;
    UPDATE calendar_object:b1 SET seq = collection.seq + 1, clear_bytes = 0;
    RETURN $dates == string::len(calendar_object:dates.uid) + 3 * 64 AND $plain == 2 AND calendar_object:b1.clear_bytes == 2;
};

-- test: parcours : un lecteur par l'hôte seulement ; une autre organisation, jamais
{
    LET $code = |$name: string, $tenant: string| fn::calendar_object_scan({ calendars: [passe:x.a], person: fn::essai_qui($name, $tenant) }).error.code;
    RETURN $code("marie", "alpha") IS NONE AND $code("marie", "beta") == "CALENDAR_NOT_FOUND" AND $code("autre", "beta") == "CALENDAR_NOT_FOUND" AND $code("jean", "beta") == "CALENDAR_NOT_FOUND";
};

-- test: un lecteur, par sa propre session : rien
-- en tant que: marie
fn::calendar_object_scan({ calendars: [passe:x.a] }).error.code == "CALENDAR_NOT_FOUND"
    AND fn::essai_note("ouvert", "marie1", {}).error.code == "CALENDAR_OBJECT_NOT_FOUND";

-- test: valeurs personnelles : un lecteur les pose sur l'événement public d'un autre, par l'hôte
{
    LET $marie = { person: fn::essai_qui("marie", "alpha") };
    LET $start = passe:x.a.seq;
    LET $first = fn::essai_note("ouvert", "marie1", $marie);
    LET $same = fn::essai_note("ouvert", "marie1", object::extend($marie, { size: 70, expected: $first.data.seq }));
    LET $late = fn::essai_note("ouvert", "marie1", object::extend($marie, { expected: $first.data.seq }));
    LET $twin = fn::essai_note("ouvert", "marie2", $marie);
    LET $read = fn::calendar_object_find({ objects: [calendar_object:ouvert], content: true, person: $marie.person }).data.items[0];
    LET $owner = fn::calendar_object_find({ objects: [calendar_object:ouvert], content: true, person: fn::essai_qui("jean", "alpha") }).data.items[0];
    -- Ses 70 octets comptent avec ceux du texte
    LET $bounded = |$who: object, $bytes: int| fn::calendar_object_find({ objects: [calendar_object:ouvert], content: true, max_bytes: calendar_object:ouvert.size + $bytes, person: $who }).data.items[0].too_long;
    LET $cut = [$bounded($marie.person, 69), $bounded($marie.person, 70), $bounded(fn::essai_qui("jean", "alpha"), 0)];
    RETURN $first.data == { personal: calendar_personal:marie1, seq: 1 } AND $same.data.seq == 2 AND $late.error.code == "CALENDAR_CHANGED" AND $twin.error.code == "CALENDAR_CHANGED"
        AND fn::essai_volume("marie") == { personal_seq: 2, personal_size: 70 } AND $read.personal == { id: calendar_personal:marie1, seq: 2, content: <bytes> "couleur", sealed_key: "enc:v2:cle-a:QUJD" } AND $owner.personal IS NONE
        -- L'événement n'a pas bougé, ni le volume de son propriétaire
        AND passe:x.a.seq == $start AND fn::calendar_volume(auth_organization:alpha, auth_identity:marie) == 70 AND $cut == [true, NONE, NONE];
};

-- test: refusées : au propriétaire, sur un événement privé ou secret, dans une autre organisation, à un étranger
{
    LET $code = |$id: string, $name: string, $tenant: string| fn::essai_note($id, "essai", { person: fn::essai_qui($name, $tenant) }).error.code;
    RETURN $code("ouvert", "jean", "alpha") == "CALENDAR_INVALID_PARAMETERS" AND $code("discret", "marie", "alpha") == "CALENDAR_ACCESS_DENIED" AND $code("absent", "marie", "alpha") == "CALENDAR_OBJECT_NOT_FOUND"
        AND $code("ouvert", "marie", "beta") == "CALENDAR_OBJECT_NOT_FOUND" AND $code("ouvert", "autre", "beta") == "CALENDAR_OBJECT_NOT_FOUND" AND $code("tache", "marie", "alpha") == "CALENDAR_OBJECT_NOT_FOUND"
        AND fn::essai_note("ouvert", "essai", { size: 65537, person: fn::essai_qui("marie", "alpha") }).error.code == "CALENDAR_INVALID_PARAMETERS" AND fn::essai_note("ouvert", "essai", {}).error.code == "CALENDAR_PERMISSION_DENIED"
        AND fn::calendar_personal_refusal(NONE, { object: calendar_object:discret, collection: passe:x.a, tenant: auth_organization:alpha, identity: auth_identity:marie, seq: 3, size: 1 }) == "CALENDAR_WRITE_FORBIDDEN"
        AND array::len(SELECT VALUE id FROM calendar_personal) == 1;
};

-- test: changements : ses valeurs sont dites modifiées, à elle seule, une fois
{
    LET $ask = |$name: string, $personal: int| {
        LET $seq = passe:x.a.seq;
        RETURN fn::calendar_account_changes({ calendars: [{ id: passe:x.a, since: $seq, base: $seq }], personal: $personal, person: fn::essai_qui($name, "alpha") });
    };
    LET $answer = $ask("marie", 0);
    LET $marie = $answer.data;
    LET $idle = $ask("marie", 2);
    LET $ahead = $ask("marie", 3);
    LET $paul = $ask("paul", 0);
    LET $rows = fn::calendar_changes_personal({ identity: auth_identity:marie, tenant: auth_organization:beta }, [passe:x.a], 0, 10);
    RETURN $marie.updated == [{ id: calendar_object:ouvert, instance: NONE }] AND $marie.created == [] AND $marie.personal == 2 AND !$marie.more AND $idle.data.updated == []
        AND $ahead.error.code == "CALENDAR_SYNC_TOKEN_EXPIRED" AND $paul.data.updated == []
        AND fn::calendar_account_list({ person: fn::essai_qui("marie", "alpha") }).data.personal_seq == [2, 2]
        AND fn::calendar_account_list({ person: fn::essai_qui("marie", "beta") }).data.personal_seq == [0]
        AND $rows.rows == [];
};

-- test: valeurs de paul, qui écrit, par sa propre session ; quota compté chez qui les écrit
-- en tant que: paul
fn::essai_note("ouvert", "paul1", {}).ok;

-- préparation: installation presque pleine
fn::calendar_settings_set({ quota_bytes: 1048576 });

-- test: au-delà de son volume, refusé ; celui du propriétaire n'y change rien
{
    UPDATE calendar_inbox SET personal_size = 1048570 WHERE identity = auth_identity:marie AND tenant = auth_organization:alpha;
    LET $marie = { person: fn::essai_qui("marie", "alpha") };
    LET $full = fn::essai_note("seul", "marie2", $marie).error.code;
    LET $small = fn::essai_note("ouvert", "marie1", object::extend($marie, { size: 60, expected: 2 })).ok;
    UPDATE calendar_inbox SET personal_size = 60 WHERE identity = auth_identity:marie AND tenant = auth_organization:alpha;
    LET $free = fn::essai_note("seul", "marie2", $marie).ok;
    RETURN $full == "CALENDAR_QUOTA_EXCEEDED" AND $small AND $free AND fn::essai_volume("marie").personal_size == 110;
};

-- test: l'événement change d'agenda : les valeurs de qui le lit encore le suivent, les autres partent
-- en tant que: jean
fn::calendar_object_move({ calendar: "a", name: "seul.ics", to_calendar: "b", to_name: "seul.ics" }).ok;

-- test: marie lit b par l'organisation
{
    RETURN (SELECT VALUE collection FROM ONLY calendar_personal:marie2) == passe:x.b AND fn::essai_volume("marie").personal_size == 110
        AND fn::calendar_personal_reads((SELECT id, tenant, owner, state FROM ONLY passe:x.b), auth_identity:marie)
        AND !fn::calendar_personal_reads((SELECT id, tenant, owner, state FROM ONLY passe:x.b), auth_identity:jean);
};

-- test: partage retiré : ses valeurs partent dans la même écriture, celles d'un autre restent
-- en tant que: jean
fn::calendar_access_revoke({ calendar: "a", grantee: "auth_identity:marie" }).ok;

-- test: rendus au volume de marie
{
    RETURN !record::exists(calendar_personal:marie1) AND record::exists(calendar_personal:marie2) AND record::exists(calendar_personal:paul1) AND fn::essai_volume("marie").personal_size == 50;
};

-- test: partage rendu : elles ne reviennent pas ; ramené à occupé ou libre : celles de paul partent
-- en tant que: jean
fn::calendar_access_grant({ calendar: "a", grantee: "auth_identity:marie", level: "read" }).ok AND fn::calendar_access_grant({ calendar: "a", grantee: "auth_identity:paul", level: "freebusy" }).ok;

-- test: rien pour marie, rien pour paul
{
    LET $read = fn::calendar_object_find({ objects: [calendar_object:ouvert], content: true, person: fn::essai_qui("marie", "alpha") }).data.items[0];
    RETURN $read.object IS NOT NONE AND $read.personal IS NONE AND !record::exists(calendar_personal:paul1) AND fn::essai_volume("paul").personal_size == 0;
};

-- test: l'événement devient secret : les valeurs des lecteurs partent
-- en tant que: jean
fn::essai_put("b", "seul", { privacy: "secret" }, {}).ok;

-- test: plus rien
RETURN !record::exists(calendar_personal:marie2) AND fn::essai_volume("marie") == { personal_seq: 4, personal_size: 0 };

-- test: un délégué écrit l'événement et ses valeurs ensemble, l'agenda nommé par son identifiant ; tout ou rien
-- en tant que: jean
{
    RETURN fn::essai_put("a", "duo", {}, {}).ok;
};

-- test: préparation : agenda jamais ouvert par paul
{
    LET $home = passe:x.a;
    DELETE calendar_access WHERE in = auth_identity:paul AND out = $home;
    DELETE calendar_view WHERE identity = auth_identity:paul;
    RELATE auth_identity:paul->calendar_access->$home CONTENT { tenant: auth_organization:alpha, level: "write", name: "A de Jean" };
    RETURN true;
};

-- test: suite, par l'hôte : la vue du partage jamais ouvert est créée, le refus ne laisse rien
{
    LET $paul = fn::essai_qui("paul", "alpha");
    LET $home = passe:x.a;
    LET $values = { personal: "calendar_personal:duo", size: 50, content: <bytes> "couleur", sealed_key: "enc:v2:cle-a:QUJD" };
    LET $before_seq = calendar_object:duo.seq;
    LET $late = fn::essai_put("", "duo", {}, { calendar: $home, size: 60, person: $paul, values: object::extend($values, { expected: 9 }) });
    LET $own = fn::essai_put("", "duo", {}, { calendar: $home, size: 60, person: fn::essai_qui("jean", "alpha"), values: $values });
    LET $private = fn::essai_put("", "duo", { privacy: "private" }, { calendar: $home, size: 60, person: $paul, values: $values });
    LET $nothing = [calendar_object:duo.seq == $before_seq, record::exists(calendar_personal:duo)];
    LET $both = fn::essai_put("", "duo", {}, { calendar: $home, size: 60, person: $paul, values: $values, expected: [{ calendar: passe:x.a, name: "duo.ics", seq: $before_seq }] });
    LET $context = fn::calendar_schedule_context({ person: $paul, calendar: $home });
    LET $table = fn::calendar_schedule_context({ person: $paul, calendar: auth_identity:paul });
    LET $gone = fn::calendar_object_delete({ person: $paul, calendar: $home, name: "duo.ics" });
    RETURN $late.error.code == "CALENDAR_CHANGED" AND $own.error.code == "CALENDAR_INVALID_PARAMETERS" AND $private.error.code == "CALENDAR_ACCESS_DENIED" AND $nothing == [true, false]
        AND $both.ok AND $context.ok AND $table.error.code == "CALENDAR_INVALID_PARAMETERS" AND $gone.ok AND !record::exists(calendar_personal:duo)
        AND fn::calendar_place_check("a").valid AND !fn::calendar_place_check("a/b").valid;
};

-- test: écrit sans prévenir : la version que les invités ont est gardée une fois, et comptée chez le propriétaire
-- en tant que: jean
{
    LET $size = passe:x.a.total_size;
    fn::essai_put("a", "ouvert", {}, { size: 40, content: <bytes> "deux", invitations: "held" });
    LET $one = [passe:x.a.total_size - $size, calendar_object:ouvert.announced, calendar_announced:ouvert.content];
    fn::essai_put("a", "ouvert", {}, { size: 30, content: <bytes> "trois", invitations: "held", draft: true });
    LET $two = [passe:x.a.total_size - $size, calendar_object:ouvert.announced, calendar_announced:ouvert.content];
    -- Une écriture qui ne sait pas, un envoi refusé par exemple, ne l'efface pas
    LET $refused = fn::essai_put("a", "ouvert", {}, { size: 2000000, invitations: "sent" }).ok;
    fn::essai_put("a", "ouvert", {}, { size: 30, content: <bytes> "quatre" });
    LET $kept = [passe:x.a.total_size - $size, calendar_announced:ouvert.content, calendar_object:ouvert.draft];
    LET $find = fn::calendar_object_find({ objects: [calendar_object:ouvert], content: true }).data.items[0];
    fn::essai_put("a", "ouvert", {}, { size: 30, content: <bytes> "quatre", invitations: "sent" });
    LET $sent = [passe:x.a.total_size - $size, calendar_object:ouvert.announced, calendar_object:ouvert.draft];
    RETURN $one == [40, 100, <bytes> "chiffre"] AND $two == [30, 100, <bytes> "chiffre"] AND !$refused AND $kept == [30, <bytes> "chiffre", true]
        AND $find.announced == { content: <bytes> "chiffre", sealed_key: "enc:v2:cle-a:QUJD" } AND $find.object.announced == 100
        AND $sent == [-70, NONE, NONE] AND !record::exists(calendar_announced:ouvert);
};

-- test: réunion neuve pas encore annoncée ; déplacée, puis supprimée : tout est rendu
-- en tant que: jean
{
    LET $size = [passe:x.a.total_size, passe:x.b.total_size];
    fn::essai_put("a", "neuve", {}, { invitations: "held", draft: true });
    LET $none = calendar_announced:neuve.{ object, content, sealed_key };
    fn::essai_put("a", "gardee", {}, {});
    fn::essai_put("a", "gardee", {}, { size: 10, invitations: "held" });
    fn::calendar_object_move({ calendar: "a", name: "gardee.ics", to_calendar: "b", to_name: "gardee.ics" });
    LET $moved = [calendar_announced:gardee.collection == passe:x.b, passe:x.a.total_size - $size[0], passe:x.b.total_size - $size[1]];
    fn::calendar_object_delete({ calendar: "a", name: "neuve.ics" });
    fn::calendar_object_delete({ calendar: "b", name: "gardee.ics" });
    RETURN $none == { object: calendar_object:neuve, content: NONE, sealed_key: NONE } AND $moved == [true, 100, 110]
        AND [passe:x.a.total_size, passe:x.b.total_size] == $size AND !record::exists(calendar_announced:neuve) AND !record::exists(calendar_announced:gardee);
};

-- test: écrit et change d'agenda d'un coup ; un nom pris là-bas ne gêne pas
-- en tant que: jean
{
    fn::essai_put("a", "vaetvient", {}, {});
    fn::essai_put("b", "occupe", {}, { name: "choisi.ics" });
    -- L'adresse gardée est prise : celle de l'identifiant
    fn::calendar_object_move({ calendar: "a", name: "vaetvient.ics", to_calendar: "a", to_name: "choisi.ics" });
    LET $gone = fn::essai_put("a", "vaetvient", { privacy: "private" }, { name: "choisi.ics", to_calendar: "b", size: 42 });
    LET $read = (SELECT collection, name, size, privacy, seq FROM ONLY calendar_object:vaetvient);
    LET $absent = fn::essai_put("a", "jamais", {}, { to_calendar: "b" }).error.code;
    LET $unknown = fn::essai_put("b", "vaetvient", {}, { to_calendar: "inconnu" }).error.code;
    RETURN $gone.ok AND !$gone.data.created AND $gone.data.seq == passe:x.b.seq AND $read == { collection: passe:x.b, name: "vaetvient.ics", size: 42, privacy: "private", seq: passe:x.b.seq } AND $absent == "CALENDAR_OBJECT_NOT_FOUND" AND $unknown == "CALENDAR_NOT_FOUND";
};

-- test: un seul UID par compte, dit quand on peut le voir
-- en tant que: jean
{
    fn::essai_put("a", "cache", { privacy: "secret" }, {});
    LET $twin = fn::essai_put("b", "double", {}, { uid: "cache", unique_uid: true }).error;
    LET $free = fn::essai_put("b", "libre", {}, { unique_uid: true }).ok;
    LET $again = fn::essai_put("b", "libre", {}, { unique_uid: true }).ok;
    RETURN $twin.code == "CALENDAR_UID_EXISTS" AND $twin.details.object == "calendar_object:cache" AND $free AND $again;
};

-- test: l'UID d'un secret, demandé par qui écrit chez son propriétaire : refus neutre
-- en tant que: marie
fn::calendar_home_open({}).ok;

-- préparation: paul écrit de nouveau dans a
UPDATE calendar_access SET level = "write" WHERE in = auth_identity:paul;

-- test: paul n'apprend rien
-- en tant que: paul
{
    LET $home = fn::calendar_home_open({}).data.find(|$one| $one.collection == passe:x.a).calendar;
    LET $try = |$uid: string, $scheduling: bool| fn::essai_put($home, "essai", {}, { uid: $uid, unique_uid: true, scheduling: $scheduling }).error;
    LET $open = $try("discret", false);
    LET $hidden = $try("cache", false);
    LET $meeting = $try("cache", true);
    RETURN $open.code == "CALENDAR_UID_EXISTS" AND $open.details.object == "calendar_object:discret" AND $hidden.code == "CALENDAR_ACCESS_DENIED" AND $meeting.code == "CALENDAR_ACCESS_DENIED"
        AND !string::contains(<string> $hidden, "cache") AND !string::contains(<string> $meeting, "cache")
        AND fn::calendar_uid_holder({ identity: auth_identity:paul, tenant: auth_organization:alpha }, auth_identity:jean, "cache", calendar_object:essai) IS NONE;
};

-- préparation: valeurs de marie, et une version gardée, sous une clé retirée
{
    fn::essai_note("ouvert", "marie3", { person: fn::essai_qui("marie", "alpha"), sealed_key: "enc:v2:vieille:QUJD" });
    fn::essai_put("a", "ouvert", {}, { sealed_key: "enc:v2:vieille:QUJD", person: fn::essai_qui("jean", "alpha") });
    fn::essai_put("a", "ouvert", {}, { sealed_key: "enc:v2:cle-a:QUJD", invitations: "held", person: fn::essai_qui("jean", "alpha") });
};

-- test: rotation : une clé qui ne scelle plus que ces deux textes n'est pas libre ; rescellés un à un, ils ne bougent pas
{
    LET $list = |$after: any| fn::calendar_key_reseal_list(object::extend({ tenant: "auth_organization:alpha", key_id: "vieille", retired_at: time::now() - 2h, limit: 1 }, IF $after IS NONE { {} } ELSE { { after: <string> $after } })).data;
    LET $first_page = $list(NONE);
    LET $first = $first_page.items;
    LET $second_page = $list($first[0].record);
    LET $second = $second_page.items;
    LET $third = $list($second[0].record);
    LET $seqs = [passe:x.a.seq, fn::essai_volume("marie")];
    LET $done = [$first[0], $second[0]].map(|$one| fn::calendar_key_reseal({ record: <string> $one.record, expected: $one.sealed_key, sealed_key: "enc:v2:neuve:QUJD" }).data.resealed);
    LET $clean = $list(NONE);
    RETURN $first.record == [calendar_personal:marie3] AND $second.record == [calendar_announced:ouvert] AND $third.items == [] AND $done == [true, true] AND $clean.items == []
        AND [passe:x.a.seq, fn::essai_volume("marie")] == $seqs AND calendar_announced:ouvert.key_id == "neuve" AND calendar_personal:marie3.key_id == "neuve"
        AND fn::calendar_key_rows("calendar_personal", auth_organization:beta, "neuve", NONE, 10) == [];
};

-- test: nettoyer un agenda ne touche pas aux valeurs de qui le lit encore
{
    fn::calendar_personal_prune(passe:x.a, NONE);
    fn::calendar_personal_follow(calendar_object:ouvert, passe:x.a);
    RETURN record::exists(calendar_personal:marie3);
};

-- préparation: rôle qui lit c, tenu par paul
{
    CREATE auth_role:chantier CONTENT { tenant: auth_organization:alpha, scope: "organization", key: "chantier", name: "Chantier" };
    LET $paul = (SELECT VALUE id FROM ONLY auth_member_of WHERE in = auth_identity:paul AND out = auth_organization:alpha LIMIT 1);
    RELATE $paul->auth_has_role->auth_role:chantier;
    LET $c = fn::calendar_collection_insert({ identity: auth_identity:jean, tenant: auth_organization:alpha }, "c", "C", {}).calendar.collection;
    UPDATE passe:x SET c = $c;
    RELATE auth_role:chantier->calendar_access->$c CONTENT { tenant: auth_organization:alpha, level: "read", name: "C de Jean" };
    fn::essai_put("c", "c1", {}, { person: fn::essai_qui("jean", "alpha") });
    fn::essai_note("c1", "paul2", { person: fn::essai_qui("paul", "alpha") });
};

-- test: rôle perdu : la maintenance efface ses valeurs ; avant, elle ne touche à rien
{
    LET $before_loss = [fn::calendar_purge({ step: "personal" }).data.done, record::exists(calendar_personal:paul2)];
    LET $paul = (SELECT VALUE id FROM ONLY auth_member_of WHERE in = auth_identity:paul AND out = auth_organization:alpha LIMIT 1);
    DELETE auth_has_role WHERE in = $paul;
    LET $after_loss = [fn::calendar_purge({ step: "personal" }).data.done, record::exists(calendar_personal:paul2)];
    RETURN $before_loss == [0, true] AND $after_loss == [1, false] AND fn::essai_volume("paul").personal_size == 0
        AND fn::calendar_personal_sweep({ identity: auth_identity:paul, tenant: auth_organization:beta }) == 0;
};

-- préparation: paul lit c par un partage à lui, puis part de l'organisation
{
    RELATE auth_identity:paul->calendar_access->(passe:x.c) CONTENT { tenant: auth_organization:alpha, level: "read", name: "C de Jean" };
    fn::essai_note("c1", "paul3", { person: fn::essai_qui("paul", "alpha") });
    DELETE auth_member_of WHERE in = auth_identity:paul;
};

-- test: personne partie : après le délai, ni valeurs ni fiche
{
    LET $noted = [fn::calendar_purge({ step: "settings" }).data.done, record::exists(calendar_personal:paul3)];
    UPDATE calendar_inbox SET departed_at = time::now() - 40d WHERE identity = auth_identity:paul;
    LET $gone = [fn::calendar_purge({ step: "settings" }).data.done, record::exists(calendar_personal:paul3)];
    RETURN $noted == [1, true] AND $gone == [1, false] AND fn::essai_volume("paul") IS NONE;
};

-- préparation: marie lit c
{
    RELATE auth_identity:marie->calendar_access->(passe:x.c) CONTENT { tenant: auth_organization:alpha, level: "read", name: "C de Jean" };
    fn::essai_note("c1", "marie4", { person: fn::essai_qui("marie", "alpha") });
};

-- test: valeurs préparées puis rangées, avec l'événement ou seules
{
    LET $who = { identity: auth_identity:marie, tenant: auth_organization:alpha };
    LET $own = (SELECT seq FROM ONLY calendar_personal:marie4).seq;
    LET $values = { personal: calendar_personal:marie4, expected: $own, size: 30, content: <bytes> "neuf", sealed_key: "enc:v2:cle-a:QUJD" };
    LET $on = (SELECT id, collection, privacy FROM ONLY calendar_object:c1);
    LET $next = |$level: string, $privacy: string, $more: object| fn::calendar_personal_next($who, object::extend($on, { privacy: $privacy }), $level, object::extend($values, $more));
    LET $refused = [$next("owner", "public", {}), $next("read", "private", {}), $next("read", "public", { expected: NONE }), $next("read", "public", { personal: calendar_personal:autre4 })];
    LET $saved = fn::calendar_personal_save($next("read", "public", {}), $on.collection);
    RETURN $refused.code == ["CALENDAR_INVALID_PARAMETERS", "CALENDAR_ACCESS_DENIED", "CALENDAR_CHANGED", "CALENDAR_CHANGED"] AND $saved.id == calendar_personal:marie4 AND $saved.size == 30 AND $saved.seq > $own
        AND fn::calendar_values_check(object::extend($values, { personal: "calendar_personal:marie4" })).valid AND !fn::calendar_values_check({ personal: "calendar_object:c1", size: 0 }).valid;
};

-- test: identité supprimée : rien ne reste d'elle
{
    LET $had = record::exists(calendar_personal:marie4);
    DELETE auth_identity:marie;
    RETURN $had AND array::len(SELECT VALUE id FROM calendar_personal WHERE identity = auth_identity:marie) == 0 AND array::len(SELECT VALUE id FROM calendar_inbox WHERE identity = auth_identity:marie) == 0 AND record::exists(calendar_object:c1);
};

-- test: événement supprimé, puis agenda fermé : ses valeurs partent
{
    CREATE auth_identity:lise CONTENT { schema: auth_identity_schema:default_v1, traits: { email: "lise@lyxal.test", name: { first: "Lise", last: "Martin" } } };
    RELATE auth_identity:lise->auth_member_of->auth_organization:alpha;
    RELATE auth_identity:lise->calendar_access->(passe:x.c) CONTENT { tenant: auth_organization:alpha, level: "read", name: "C de Jean" };
    fn::essai_put("c", "c2", {}, { person: fn::essai_qui("jean", "alpha") });
    LET $lise = { person: fn::essai_qui("lise", "alpha") };
    LET $put = [fn::essai_note("c1", "lise1", $lise).ok, fn::essai_note("c2", "lise2", $lise).ok];
    DELETE calendar_object:c1;
    LET $one = [record::exists(calendar_personal:lise1), fn::essai_volume("lise").personal_size];
    UPDATE passe:x.c SET state = "deleting";
    RETURN $put == [true, true] AND $one == [false, 50] AND !record::exists(calendar_personal:lise2) AND fn::essai_volume("lise").personal_size == 0;
};

-- test: page coupée : les valeurs des objets qu'elle ne rend pas ne sont pas lues
{
    CREATE auth_identity:nina CONTENT { schema: auth_identity_schema:default_v1, traits: { email: "nina@lyxal.test", name: { first: "Nina", last: "Martin" } } };
    RELATE auth_identity:nina->auth_member_of->auth_organization:alpha;
    RELATE auth_identity:nina->calendar_access->(passe:x.b) CONTENT { tenant: auth_organization:alpha, level: "read", name: "B de Jean" };
    LET $nina = { person: fn::essai_qui("nina", "alpha") };
    LET $jean = { person: fn::essai_qui("jean", "alpha") };
    LET $put = [fn::essai_put("b", "lu", {}, $jean).ok, fn::essai_put("b", "coupe", {}, $jean).ok, fn::essai_put("b", "loin", {}, $jean).ok,
        fn::essai_note("lu", "lu", $nina).ok, fn::essai_note("coupe", "coupe", $nina).ok, fn::essai_note("loin", "loin", $nina).ok];
    LET $read = |$bytes: int| fn::calendar_object_find({ objects: [calendar_object:lu, calendar_object:coupe, calendar_object:loin], content: true, max_bytes: $bytes, person: $nina.person }).data.items;
    LET $whole = $read(450);
    -- Lire la dernière valeur est désormais une panne
    DEFINE FIELD OVERWRITE content ON TABLE calendar_personal TYPE any COMPUTED { IF object = calendar_object:loin { THROW "valeur lue" }; RETURN <bytes> "couleur"; };
    LET $cut = $read(299);
    RETURN $put.all(|$one| $one) AND array::len($whole) == 3 AND $whole.all(|$one| $one.personal.content == <bytes> "couleur")
        AND array::len($cut) == 2 AND $cut[0].personal.id == calendar_personal:lu AND $cut[1].too_long;
};
