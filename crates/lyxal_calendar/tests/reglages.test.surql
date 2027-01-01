-- lyxal-test: assertions
-- Agendas désignés par leur identifiant : réglages de chacun, partage ôté de chez soi ou jamais ouvert, suppression seulement
-- s'il est vide, et fonctions internes de la version envoyée et des valeurs personnelles.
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
};

-- test: Marie règle un partage jamais ouvert : il reçoit sa vue, ceux de Jean ne bougent pas
-- en tant que: marie
{
    LET $done = fn::calendar_collection_update({ id: <string> passe:x.a, color: "#112233", visible: false, availability: "attending", own_timezone: "Europe/Lisbon" });
    LET $again = fn::calendar_collection_update({ calendar: $done.data.calendar, sort_order: 4 }).data;
    RETURN $done.ok AND $done.data.{ name, color, visible, availability, own_timezone, timezone, level } == { name: "A de Jean", color: "#112233", visible: false, availability: "attending", own_timezone: "Europe/Lisbon", timezone: NONE, level: "read" }
        AND $again.{ collection, visible, sort_order } == { collection: passe:x.a, visible: false, sort_order: 4 };
};

-- test: elle l'ôte de chez elle, le retrouve par son identifiant, efface son fuseau
-- en tant que: marie
{
    LET $id = <string> passe:x.a;
    LET $off = fn::calendar_collection_update({ id: $id, subscribed: false });
    LET $listed = fn::calendar_account_list({}).data;
    LET $row = array::flatten($listed.calendars).find(|$one| $one.id = passe:x.a);
    LET $gone = fn::calendar_collection_get({ calendar: $off.data.calendar }).error.code;
    LET $on = fn::calendar_collection_update({ id: $id, subscribed: true, clear: ["own_timezone"] });
    RETURN $off.ok AND !$row.subscribed AND $gone == "CALENDAR_NOT_FOUND" AND $on.ok AND $on.data.own_timezone IS NONE AND $on.data.color == "#112233";
};

-- test: refus : le fuseau de l'agenda d'un autre, deux façons de le nommer ou aucune, un agenda sans droit
-- en tant que: marie
{
    LET $id = <string> passe:x.a;
    RETURN fn::calendar_collection_update({ id: $id, timezone: "Europe/Paris" }).error.code == "CALENDAR_ACCESS_DENIED"
        AND fn::calendar_collection_update({ id: $id, calendar: "a", color: "#112233" }).error.code == "CALENDAR_INVALID_PARAMETERS"
        AND fn::calendar_collection_update({ color: "#112233" }).error.code == "CALENDAR_INVALID_PARAMETERS"
        AND fn::calendar_collection_update({ id: $id, availability: "parfois" }).error.code == "CALENDAR_INVALID_PARAMETERS"
        AND fn::calendar_collection_update({ id: "calendar_collection:inconnu", color: "#112233" }).error.code == "CALENDAR_NOT_FOUND";
};

-- test: une autre organisation : l'identifiant ne dit rien
-- en tant que: autre
fn::calendar_collection_update({ id: <string> passe:x.b, color: "#112233" }).error.code == "CALENDAR_NOT_FOUND" AND fn::calendar_collection_open(fn::calendar_person({}), passe:x.b) == NONE;

-- test: le sien : ni ôté de chez soi, ni fuseau à part
-- en tant que: jean
{
    LET $id = <string> passe:x.a;
    LET $color = fn::calendar_collection_get({ calendar: "a" }).data;
    RETURN fn::calendar_collection_update({ id: $id, subscribed: false }).error.code == "CALENDAR_INVALID_PARAMETERS"
        AND fn::calendar_collection_update({ id: $id, own_timezone: "Europe/Paris" }).error.code == "CALENDAR_INVALID_PARAMETERS"
        AND fn::calendar_collection_update({ id: $id, timezone: "Europe/Paris" }).data.timezone == "Europe/Paris"
        AND $color.color IS NONE AND $color.visible AND $color.availability == "all";
};

-- test: un partage ouvert deux fois est refusé par sa vue unique ; un seul reste
{
    LET $marie = { identity: auth_identity:marie, tenant: auth_organization:alpha };
    LET $shared = fn::calendar_shared($marie).find(|$one| $one.id = passe:x.b);
    LET $view = fn::calendar_share_open($marie, $shared);
    LET $open = fn::calendar_collection_open($marie, passe:x.b);
    RETURN $view.name == "B de Jean" AND $open.view.id == $view.id AND $open.level == "read" AND $open.collection.id == passe:x.b;
};

-- test: réunions acceptées seulement : dit par l'agenda de la personne
{
    UPDATE calendar_view SET availability = "attending" WHERE identity = auth_identity:jean AND collection = passe:x.b;
    LET $all = fn::calendar_busy_calendars({ identity: auth_identity:jean, tenant: auth_organization:alpha }, auth_identity:jean, true, []);
    RETURN $all.find(|$one| $one.calendar = passe:x.b).attending AND !$all.find(|$one| $one.calendar = passe:x.a).attending;
};

-- test: suppression seulement s'il est vide, tâche comprise
-- en tant que: jean
{
    LET $task = fn::calendar_object_put({ calendar: "b", name: "t.ics", object: "calendar_object:tache", uid: "t", component: "VTODO", size: 10, starts_at: time::now(), ends_at: time::now(), recurring: false,
        facts: { privacy: "public", instances: [], exact: [] }, content: <bytes> "x", sealed_key: "enc:v2:cle-a:QUJD" });
    LET $full = fn::calendar_collection_delete({ calendar: "b", if_empty: true }).error.code;
    LET $gone = fn::calendar_object_delete({ calendar: "b", name: "t.ics" });
    RETURN $task.ok AND $full == "CALENDAR_NOT_EMPTY" AND $gone.ok AND fn::calendar_collection_delete({ calendar: "b", if_empty: true }).ok;
};

-- test: dates exactes : deux dates dans l'ordre, ou aucune
{
    LET $check = |$dates: any| fn::calendar_facts_check({ privacy: "public", instances: [], exact: $dates }).valid;
    LET $results = [[], [time::now(), time::now()], [time::now()], ["demain", "plus tard"], true].map(|$one| $check($one));
    RETURN $results == [true, true, false, false, false] AND fn::calendar_privacies(false) == ["public", "private"] AND "secret" IN fn::calendar_privacies(true);
};

-- test: un texte d'import sans ce qui en a été lu est refusé
{
    LET $item = { object: "calendar_object:i", uid: "i", component: "VEVENT", size: 1, starts_at: time::now(), ends_at: time::now(), recurring: false, alarm: false, meeting: false, content: <bytes> "x", sealed_key: "enc:v2:cle-a:QUJD" };
    RETURN !fn::calendar_import_item_check($item).valid AND fn::calendar_import_item_check(object::extend($item, { facts: { privacy: "secret", instances: [], exact: [] } })).valid;
};

-- test: numéro et volume des valeurs personnelles : le numéro ne recule jamais
{
    LET $row = { identity: auth_identity:paul, tenant: auth_organization:alpha };
    fn::calendar_personal_apply(NONE, object::extend($row, { seq: 3, size: 40 }));
    fn::calendar_personal_apply(object::extend($row, { seq: 3, size: 40 }), object::extend($row, { seq: 2, size: 10 }));
    LET $mark = (SELECT personal_seq, personal_size FROM ONLY calendar_inbox WHERE identity = auth_identity:paul LIMIT 1);
    RETURN $mark == { personal_seq: 3, personal_size: 10 };
};

-- test: version envoyée : gardée, suivie dans un autre agenda, effacée une fois les invités prévenus
{
    LET $saved = { id: calendar_object:suivi, tenant: auth_organization:alpha, collection: passe:x.a, announced: 7 };
    fn::calendar_announced_follow(NONE, $saved, { content: <bytes> "ancien", sealed_key: "enc:v2:cle-a:QUJD" });
    LET $kept = (SELECT VALUE content FROM ONLY calendar_announced:suivi);
    LET $moved = object::extend($saved, { collection: passe:x.b });
    fn::calendar_announced_follow($saved, $moved, NONE);
    LET $place = (SELECT VALUE collection FROM ONLY calendar_announced:suivi);
    fn::calendar_announced_follow($moved, object::extend($moved, { announced: NONE }), NONE);
    RETURN $kept == <bytes> "ancien" AND $place == passe:x.b AND !record::exists(calendar_announced:suivi);
};
