-- lyxal-test: assertions
-- Rappels : allumés par agenda et par personne, ligne d'examen tenue par les écritures, réservation, publication,
-- droits relus, événements privés, bornes par personne, échecs, maintenance.
--
-- identité admin: { "id": "auth_session:admin", "pv": 1, "permissions": ["calendar.access", "calendar.manage", "auth.member.read"] }
-- identité jean: { "id": "auth_session:jean", "pv": 1, "permissions": ["calendar.access"] }
-- identité marie: { "id": "auth_session:marie", "pv": 1, "permissions": ["calendar.access"] }
-- identité worker: { "id": "auth_session:worker", "pv": 1, "permissions": ["calendar.worker", "auth.organization.manage"] }

-- préparation: organisation, personnes, sessions, aides
{
    CREATE auth_organization:alpha CONTENT { slug: "alpha", name: "Alpha BTP" };
    LET $role = (CREATE ONLY auth_role:agenda CONTENT { tenant: auth_organization:alpha, scope: "organization", key: "agenda", name: "Agenda" });
    RELATE auth_role:agenda->auth_role_grants->auth_permission:⟨calendar.access⟩;
    FOR $name IN ["admin", "jean", "marie", "paul"] {
        LET $identity = type::record("auth_identity", $name);
        CREATE $identity CONTENT { schema: auth_identity_schema:default_v1, traits: { email: string::concat($name, "@lyxal.test") } };
        LET $member = (RELATE ONLY $identity->auth_member_of->auth_organization:alpha);
        RELATE ($member.id)->auth_has_role->auth_role:agenda;
        CREATE type::record("auth_session", $name) CONTENT { identity: $identity, organization: auth_organization:alpha, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d };
    };
    CREATE auth_identity:worker CONTENT { schema: auth_identity_schema:default_v1, traits: { email: "worker@lyxal.test" } };
    CREATE auth_session:worker CONTENT { identity: auth_identity:worker, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d };
    DEFINE FUNCTION OVERWRITE fn::essai_put($name: string, $extra: object) -> object {
        LET $known = (SELECT VALUE id FROM ONLY calendar_object WHERE name = $name LIMIT 1);
        RETURN fn::calendar_object_put(object::extend({
            calendar: "a", name: $name, object: <string> ($known ?? type::record("calendar_object", rand::string(20))), uid: $name, component: "VEVENT", size: 100,
            starts_at: d"2027-01-10T09:00:00Z", ends_at: d"2027-01-10T10:00:00Z", recurring: false, facts: { privacy: "public", instances: [], exact: false }, alarm: true, content: <bytes> "chiffre", sealed_key: "enc:v2:essai:QUJD"
        }, $extra));
    };
    DEFINE FUNCTION OVERWRITE fn::essai_ligne($name: string) -> any {
        LET $object = (SELECT VALUE id FROM ONLY calendar_object WHERE name = $name LIMIT 1);
        RETURN IF $object IS NONE { NONE } ELSE { (SELECT * FROM ONLY type::record("calendar_alarm", record::id($object))) };
    };
    DEFINE FUNCTION OVERWRITE fn::essai_rappel($name: string, $extra: object) -> object {
        RETURN object::extend({
            event_id: rand::uuid::v7(), identity: string::concat("auth_identity:", $name), private: false, alarm_id: "a1", trigger_at: time::now(), starts_at: time::now() + 10m,
            timezone: "Europe/Paris", expires_at: time::now() + 1h, secret: "enc:v2:essai:QUJD"
        }, $extra);
    };
    DEFINE FUNCTION OVERWRITE fn::essai_dort($row: any) -> bool { RETURN $row.due_at >= d"9999-01-01T00:00:00Z"; };
    DEFINE FUNCTION OVERWRITE fn::essai_publies() -> array { RETURN (SELECT payload, source, producer, created_at FROM event_outbox WHERE event_type = "calendar.alarm.due" ORDER BY created_at); };
};

-- préparation: agenda de jean, partagé à marie (lecture) et à paul (écriture)
{
    LET $p = { identity: auth_identity:jean, tenant: auth_organization:alpha };
    LET $a = fn::calendar_collection_insert($p, "a", "A", {}).calendar.collection;
    fn::calendar_collection_insert($p, "b", "B", {});
    FOR $one IN [["marie", "read"], ["paul", "write"]] {
        LET $identity = type::record("auth_identity", $one[0]);
        RELATE $identity->calendar_access->$a SET tenant = auth_organization:alpha, level = $one[1], name = "A";
        CREATE calendar_view CONTENT { tenant: auth_organization:alpha, identity: $identity, collection: $a, key: "a", name: "A" };
    };
};

-- test: l'écriture d'un objet avec alarme pose sa ligne, une écriture sans alarme la retire, sa suppression aussi
-- en tant que: jean
{
    LET $put = [fn::essai_put("un.ics", {}), fn::essai_put("deux.ics", {}), fn::essai_put("trois.ics", {}), fn::essai_put("sans.ics", { alarm: false })].all(|$one| $one.ok);
    LET $two = fn::essai_put("deux.ics", { alarm: false }).ok;
    LET $three = fn::calendar_object_delete({ calendar: "a", name: "trois.ics" }).ok;
    RETURN $put AND $two AND $three AND (SELECT VALUE id FROM calendar_alarm) == [];
};

-- test: une seule ligne reste, invisible de la personne, à examiner tout de suite
{
    LET $row = fn::essai_ligne("un.ics");
    RETURN count(SELECT id FROM calendar_alarm) == 1 AND $row.since <= time::now() AND $row.due_at = $row.since AND $row.generation > time::micros(time::now() - 1m) AND $row.collection.owner == auth_identity:jean;
};

-- test: personne n'a allumé les rappels : la ligne s'endort, rien n'est rendu
-- en tant que: worker
{
    LET $claimed = fn::calendar_alarm_claim({ limit: 10 });
    RETURN $claimed.data.items == [] AND $claimed.data.waiting == 1 AND fn::calendar_alarm_claim({}).data.waiting == 0;
};

-- test: éteints par défaut ; allumer réveille la ligne, sans rien rattraper
-- en tant que: jean
{
    LET $off = fn::calendar_collection_get({ calendar: "a" }).data.reminders == false;
    LET $on = fn::calendar_reminders_set({ calendar: "a", enabled: true });
    LET $refused = [fn::calendar_reminders_set({ calendar: "absent", enabled: true }), fn::calendar_reminders_set({ calendar: "a" })].map(|$one| $one.error.code);
    RETURN $off AND $on.data == { calendar: "a", enabled: true } AND fn::calendar_collection_get({ calendar: "a" }).data.reminders == true AND $refused == ["CALENDAR_NOT_FOUND", "CALENDAR_INVALID_PARAMETERS"];
};

-- test: marie et paul les allument aussi
-- en tant que: marie
{ RETURN fn::calendar_reminders_set({ calendar: "a", enabled: true }).ok; };

-- préparation: paul
{ UPDATE calendar_view SET reminders = "on" WHERE identity = auth_identity:paul; };

-- test: réservation : texte, personnes et niveaux ; une seconde n'a plus rien
{
    LET $row = fn::essai_ligne("un.ics");
    LET $claimed = fn::calendar_alarm_claim({ limit: 10, lease_seconds: 60 }).data;
    LET $one = $claimed.items[0];
    LET $after_claim = fn::essai_ligne("un.ics");
    RETURN !fn::essai_dort($row) AND $row.since > time::now() - 1m AND array::len($claimed.items) == 1 AND $one.content == <bytes> "chiffre" AND $one.sealed_key == "enc:v2:essai:QUJD" AND $one.generation == $row.generation + 1
        AND $one.tenant == auth_organization:alpha AND $one.object == $row.object AND $one.since == $row.since
        AND array::sort($one.people.map(|$who| [<string> $who.identity, $who.level])) == [["auth_identity:jean", "owner"], ["auth_identity:marie", "read"], ["auth_identity:paul", "write"]]
        AND $claimed.next_at > time::now() + 50s AND $after_claim.due_at > time::now() + 50s AND fn::calendar_alarm_claim({}).data.items == [];
};

-- test: publication : chacun le sien, pas l'événement privé au lecteur seul, la ligne avance ; aucune donnée en clair
{
    LET $row = fn::essai_ligne("un.ics");
    LET $next = time::now() + 1h;
    LET $done = fn::calendar_alarm_commit({
        object: <string> $row.object, generation: $row.generation, until: time::now() + 30s, next_at: $next,
        fired: [fn::essai_rappel("jean", { occurrence: d"2027-01-10T09:00:00Z" }), fn::essai_rappel("marie", { private: true }), fn::essai_rappel("paul", { private: true }), fn::essai_rappel("admin", {})]
    });
    LET $moved = fn::essai_ligne("un.ics");
    RETURN $done.data == { published: 2, limited: 0, dropped: 2 } AND $moved.due_at <= $next AND $moved.due_at >= $next - 30s AND $moved.since == $moved.due_at AND $moved.generation == $row.generation;
};

-- test: contenu des événements
{
    LET $all = fn::essai_publies();
    LET $one = $all[0];
    RETURN $all.payload.identity == ["auth_identity:jean", "auth_identity:paul"] AND $one.producer == "lyxal_calendar" AND $one.source == fn::essai_ligne("un.ics").object
        AND object::keys($one.payload) == ["alarm_id", "all_day", "calendar_id", "expires_at", "identity", "object_id", "occurrence", "secret", "starts_at", "tenant", "timezone", "trigger_at"];
};

-- test: conclusion périmée après une écriture, une réservation reprise ou une suppression : rien n'est publié
{
    LET $row = fn::essai_ligne("un.ics");
    LET $before_count = array::len(fn::essai_publies());
    LET $stale = fn::calendar_alarm_commit({ object: <string> $row.object, generation: $row.generation - 1, until: time::now(), fired: [fn::essai_rappel("jean", {})] });
    LET $gone = fn::calendar_alarm_commit({ object: "calendar_object:absent", generation: 1 });
    LET $failed = fn::calendar_alarm_fail({ object: <string> $row.object, generation: $row.generation - 1 });
    RETURN [$stale, $gone, $failed].map(|$one| $one.error.code) == ["CALENDAR_ALARM_STALE", "CALENDAR_ALARM_STALE", "CALENDAR_ALARM_STALE"] AND array::len(fn::essai_publies()) == $before_count;
};

-- test: une écriture ramène l'examen à maintenant et change la génération
-- en tant que: jean
{ RETURN fn::essai_put("un.ics", { size: 90 }).ok; };

-- test: elle ne perd pas l'alarme en cours : since n'avance jamais
{
    LET $row = fn::essai_ligne("un.ics");
    UPDATE $row.id SET since = time::now() - 5m, due_at = time::now() + 1m;
    fn::calendar_alarm_follow({ alarm: true }, (SELECT * FROM ONLY $row.object));
    LET $moved = fn::essai_ligne("un.ics");
    RETURN $row.due_at <= time::now() AND $moved.since < time::now() - 4m AND $moved.due_at <= time::now() AND $moved.generation == $row.generation + 1;
};

-- test: échec : repris de plus en plus tard
{
    LET $one = fn::calendar_alarm_claim({}).data.items[0];
    LET $first = fn::calendar_alarm_fail({ object: <string> $one.object, generation: $one.generation }).data;
    LET $second = fn::calendar_alarm_fail({ object: <string> $one.object, generation: $one.generation }).data;
    RETURN $first.attempts == 1 AND $first.next_try < time::now() + 11s AND $second.attempts == 2 AND $second.next_try > time::now() + 15s;
};

-- test: sans until, la ligne n'avance pas et son bail est prolongé ; sans next_at, elle disparaît
{
    LET $row = fn::essai_ligne("un.ics");
    LET $first = fn::calendar_alarm_commit({ object: <string> $row.object, generation: $row.generation, fired: [fn::essai_rappel("jean", {})] }).data.published;
    LET $held = fn::essai_ligne("un.ics");
    LET $kept = $held.since == $row.since AND $held.generation == $row.generation AND $held.due_at > time::now() + 110s AND $held.served IS NONE;
    LET $last = fn::calendar_alarm_commit({ object: <string> $row.object, generation: $row.generation, until: time::now() });
    RETURN $first == 1 AND $kept AND $last.ok AND fn::essai_ligne("un.ics") == NONE;
};

-- test: par pages, dans l'ordre des personnes ; une page sans droit n'arrête rien ; un arrêt reprend à la suivante
{
    fn::calendar_alarm_follow(NONE, (SELECT * FROM ONLY calendar_object WHERE name = "un.ics" LIMIT 1));
    LET $a = fn::essai_ligne("un.ics").collection;
    UPDATE calendar_view SET hidden = true WHERE collection = $a AND identity = auth_identity:jean;
    LET $first = fn::calendar_alarm_readers($a, NONE, 1);
    LET $claimed = fn::calendar_alarm_claim({}).data.items[0];
    LET $of = { object: <string> $claimed.object, generation: $claimed.generation };
    LET $two = fn::calendar_alarm_page(object::extend($of, { served: "auth_identity:jean", limit: 1 })).data;
    LET $rest = fn::calendar_alarm_page(object::extend($of, { served: "auth_identity:marie" })).data;
    LET $begun = time::now() - 1m;
    LET $part = fn::calendar_alarm_commit(object::extend($of, { served: "auth_identity:marie", pass_at: $begun, lease_seconds: 60 }));
    LET $held = fn::essai_ligne("un.ics");
    UPDATE $held.id SET due_at = time::now();
    LET $again = fn::calendar_alarm_claim({}).data.items[0];
    LET $stale = [fn::calendar_alarm_page(object::extend($of, { served: "auth_identity:jean" })), fn::calendar_alarm_commit($of)].error.code;
    LET $last = fn::calendar_alarm_commit({ object: $of.object, generation: $again.generation, until: time::now(), next_at: time::now() + 1h }).ok;
    LET $moved = fn::essai_ligne("un.ics");
    UPDATE calendar_view SET hidden = false WHERE collection = $a;
    RETURN $first == { people: [], more: auth_identity:jean } AND $claimed.people.identity == [auth_identity:marie, auth_identity:paul] AND $claimed.more IS NONE AND $claimed.pass_at IS NONE
        AND $two == { people: [{ identity: auth_identity:marie, level: "read" }], more: auth_identity:marie } AND $rest.people.identity == [auth_identity:paul] AND $rest.more IS NONE
        AND $part.ok AND $held.served == auth_identity:marie AND $held.pass_at == $begun AND $held.generation == $of.generation AND $held.due_at < time::now() + 61s
        AND $again.people == [] AND $again.more == auth_identity:marie AND $again.pass_at == $begun AND $again.generation == $of.generation + 1
        AND $stale == ["CALENDAR_ALARM_STALE", "CALENDAR_ALARM_STALE"] AND $last AND $moved.served IS NONE AND $moved.pass_at IS NONE;
};

-- test: l'objet réécrit pendant un examen : tout est repris du début
{
    LET $row = fn::essai_ligne("un.ics");
    UPDATE $row.id SET served = auth_identity:marie, pass_at = time::now();
    fn::calendar_alarm_follow({ alarm: true }, (SELECT * FROM ONLY $row.object));
    LET $written = fn::essai_ligne("un.ics");
    DELETE $row.id;
    fn::calendar_alarm_follow(NONE, (SELECT * FROM ONLY $row.object));
    LET $new = fn::essai_ligne("un.ics");
    DELETE $row.id;
    RETURN fn::calendar_alarm_allowed($row.collection) AND fn::calendar_alarm_people($row.collection, [auth_identity:paul, auth_identity:absent]) == [{ identity: auth_identity:paul, level: "write" }] AND $written.served IS NONE AND $written.pass_at IS NONE AND $new.generation > $written.generation;
};

-- test: 60 rappels par heure et par personne, puis 300 par jour
{
    LET $now = time::now();
    LET $key = [auth_identity:jean, time::format($now, "%Y-%m-%d"), time::hour($now)];
    UPSERT type::record("calendar_reminder_count", $key) SET identity = auth_identity:jean, sent = 59;
    LET $hour = [fn::calendar_reminder_take(auth_identity:jean), fn::calendar_reminder_take(auth_identity:jean)];
    UPDATE type::record("calendar_reminder_count", $key) SET sent = 0;
    UPSERT type::record("calendar_reminder_count", [$key[0], $key[1], ($key[2] + 1) % 24]) SET identity = auth_identity:jean, sent = 299;
    LET $day = [fn::calendar_reminder_take(auth_identity:jean), fn::calendar_reminder_take(auth_identity:jean), fn::calendar_reminder_take(auth_identity:marie)];
    RETURN $hour == [true, false] AND $day == [true, false, true];
};

-- test: au-delà, écarté et compté
{
    fn::calendar_alarm_follow(NONE, (SELECT * FROM ONLY calendar_object WHERE name = "un.ics" LIMIT 1));
    LET $row = fn::essai_ligne("un.ics");
    LET $done = fn::calendar_alarm_commit({ object: <string> $row.object, generation: $row.generation, until: time::now(), next_at: time::now(), fired: [fn::essai_rappel("jean", {}), fn::essai_rappel("marie", {})] });
    RETURN $done.data == { published: 1, limited: 1, dropped: 0 };
};

-- test: partage retiré, agenda masqué : plus personne ; propriétaire éteint aussi
{
    LET $a = fn::essai_ligne("un.ics").collection;
    DELETE calendar_access WHERE in = auth_identity:marie;
    UPDATE calendar_view SET hidden = true WHERE identity = auth_identity:paul;
    LET $owner = fn::calendar_alarm_readers($a, NONE, 500);
    LET $among = fn::calendar_alarm_among($a, [auth_identity:marie, auth_identity:paul, auth_identity:absent]);
    LET $one = fn::calendar_alarm_among($a, [auth_identity:marie, auth_identity:jean]).identity;
    UPDATE calendar_view SET reminders = "none" WHERE identity = auth_identity:jean;
    LET $nobody = fn::calendar_alarm_readers($a, NONE, 500);
    UPDATE calendar_view SET reminders = "none" WHERE collection = $a;
    RETURN $owner.people.identity == [auth_identity:jean] AND $owner.more IS NONE AND $among == [] AND $one == [auth_identity:jean] AND $nobody == { people: [], more: NONE } AND fn::calendar_alarm_readers($a, NONE, 500) IS NONE;
};

-- préparation: jean rallume seul
{ UPDATE calendar_view SET reminders = "on" WHERE identity = auth_identity:jean AND key = "a"; };

-- test: l'administrateur interdit les rappels de l'organisation
-- en tant que: admin
{
    LET $set = fn::calendar_settings_set({ tenant: "auth_organization:alpha", reminders_allowed: false });
    RETURN $set.data.effective.reminders_allowed == false;
};

-- test: personne ne peut plus les allumer, chacun peut les éteindre
-- en tant que: jean
{ RETURN fn::calendar_reminders_set({ calendar: "b", enabled: true }).error.code == "CALENDAR_REMINDERS_DISABLED" AND fn::calendar_reminders_set({ calendar: "b", enabled: false }).ok; };

-- test: allumés mais interdits : nouvel examen dans une heure, sans texte
-- en tant que: worker
{
    LET $claimed = fn::calendar_alarm_claim({}).data;
    LET $row = fn::essai_ligne("un.ics");
    RETURN $claimed.items == [] AND $claimed.waiting == 1 AND $row.due_at > time::now() + 59m AND $row.due_at < time::now() + 61m;
};

-- test: l'interdiction levée, le fuseau changé fait relire les alarmes
{
    UPDATE calendar_settings SET reminders_allowed = NONE;
    LET $a = fn::essai_ligne("un.ics").collection;
    UPDATE $a SET timezone = "Europe/Paris";
    LET $awake = fn::essai_ligne("un.ics").due_at <= time::now();
    UPDATE calendar_alarm SET due_at = d"9999-12-31T00:00:00Z";
    fn::calendar_alarm_wake($a, false);
    LET $asleep = fn::essai_dort(fn::essai_ligne("un.ics"));
    fn::calendar_alarm_wake($a, true);
    RETURN $awake AND $asleep AND fn::essai_ligne("un.ics").due_at <= time::now();
};

-- test: l'objet déplacé emmène sa ligne
-- en tant que: jean
{ RETURN fn::calendar_object_move({ calendar: "a", name: "un.ics", to_calendar: "b", to_name: "un.ics" }).ok; };

-- test: elle suit son nouvel agenda
{ RETURN fn::essai_ligne("un.ics").collection == (SELECT VALUE collection FROM ONLY calendar_object WHERE name = "un.ics" LIMIT 1); };

-- test: réservation et rappel, morceaux internes
{
    LET $row = fn::essai_ligne("un.ics");
    LET $item = fn::calendar_alarm_item($row.id, time::now() + 1m, { people: [] });
    LET $good = fn::essai_rappel("jean", {});
    LET $bad = [object::extend($good, { secret: "clair" }), object::extend($good, { event_id: "x" }), object::remove($good, "identity"), object::extend($good, { titre: "x" })];
    LET $count = array::len(fn::essai_publies());
    fn::calendar_alarm_publish($row, fn::calendar_alarm_fired_check($good).value);
    RETURN $item.generation == $row.generation + 1 AND $item.content == <bytes> "chiffre" AND fn::calendar_alarm_fired_check($good).valid AND $bad.all(|$one| !fn::calendar_alarm_fired_check($one).valid)
        AND array::len(fn::essai_publies()) == $count + 1;
};

-- test: sans droit du worker
-- en tant que: jean
{
    LET $codes = [fn::calendar_alarm_claim({}), fn::calendar_alarm_commit({ object: "calendar_object:x", generation: 1 }), fn::calendar_alarm_fail({ object: "calendar_object:x", generation: 1 }), fn::calendar_alarm_page({ object: "calendar_object:x", generation: 1, served: "auth_identity:jean" })].map(|$one| $one.error.code);
    UPDATE calendar_alarm SET due_at = time::now();
    RETURN array::distinct($codes) == ["CALENDAR_PERMISSION_DENIED"] AND (SELECT id FROM calendar_reminder_count) == [];
};

-- test: bornes des paramètres
{
    LET $codes = [fn::calendar_alarm_claim({ limit: 101 }), fn::calendar_alarm_claim({ lease_seconds: 5 }), fn::calendar_alarm_page({ object: "calendar_object:x", generation: 1 }), fn::calendar_alarm_commit({ object: "calendar_object:x", generation: 1, fired: array::repeat(fn::essai_rappel("jean", {}), 101) }), fn::calendar_alarm_fail({ object: "x:y", generation: 1 })].map(|$one| $one.error.code);
    RETURN array::distinct($codes) == ["CALENDAR_INVALID_PARAMETERS"];
};

-- test: maintenance : comptes de plus de deux jours, puis l'agenda supprimé emporte les lignes
-- en tant que: worker
{
    LET $kept = fn::calendar_purge({ step: "reminders" }).data.done;
    LET $more = fn::calendar_purge({ step: "reminders", limit: 1 }).data;
    RETURN $kept == 0 AND $more == { done: 0, after: NONE, more: false };
};

-- test: un vieux compte part
{
    CREATE type::record("calendar_reminder_count", [auth_identity:jean, "2020-01-01", 3]) CONTENT { identity: auth_identity:jean, sent: 1, created_at: d"2020-01-01T03:00:00Z" };
    LET $done = fn::calendar_purge({ step: "reminders" }).data.done;
    DELETE calendar_object WHERE name = "un.ics";
    RETURN $done == 1;
};

-- test: plus aucune ligne sans objet
{ RETURN (SELECT id FROM calendar_alarm) == []; };
