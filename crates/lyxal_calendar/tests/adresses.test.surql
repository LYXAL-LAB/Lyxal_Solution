-- lyxal-test: assertions
-- Adresses .ics secrètes : création au nom d'une personne, niveaux permis, empreinte illisible, lecture, droits relus,
-- coupures, fenêtre, textes, liste, contrôle de l'administrateur, événements, maintenance.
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
    DEFINE FUNCTION OVERWRITE fn::essai_empreinte($n: string) -> string { RETURN string::repeat($n, 64); };
    DEFINE FUNCTION OVERWRITE fn::essai_cree($name: string, $n: string, $extra: object) -> object {
        RETURN fn::calendar_feed_create(object::extend({ calendar: "a", label: "Famille", level: "busy", digest: fn::essai_empreinte($n), person: fn::essai_qui($name) }, $extra));
    };
    DEFINE FUNCTION OVERWRITE fn::essai_lit($n: string) -> any {
        LET $seen = fn::calendar_feed_open({ digest: fn::essai_empreinte($n) });
        RETURN IF $seen.ok { "ok" } ELSE { $seen.error.code };
    };
};

-- préparation: agenda de jean ; passé lointain, série ancienne, dates proches, futur lointain, tâche
{
    fn::calendar_collection_insert({ identity: auth_identity:jean, tenant: auth_organization:alpha }, "a", "Agenda de Jean", {});
    fn::calendar_collection_insert({ identity: auth_identity:marie, tenant: auth_organization:alpha }, "m", "M", {});
    LET $day = time::floor(time::now(), 1d);
    LET $put = |$name: string, $starts: datetime, $ends: datetime, $component: string| fn::calendar_object_put({
        calendar: "a", name: $name, object: string::concat("calendar_object:", $name), uid: $name, component: $component, size: 600000, starts_at: $starts,
        ends_at: $ends, recurring: false, facts: { privacy: "public", instances: [], exact: false }, content: <bytes> $name, sealed_key: "enc:v2:essai:QUJD", scheduling: false, person: fn::essai_qui("jean")
    });
    LET $made = [
        $put("proche", $day + 1d, $day + 1d + 1h, "VEVENT"), $put("vieux", $day - 100d, $day - 91d, "VEVENT"), $put("limite", $day - 100d, $day - 90d, "VEVENT"),
        $put("serie", d"2020-01-01T09:00:00Z", d"9999-12-31T00:00:00Z", "VEVENT"), $put("dernier", $day + 399d, $day + 399d + 1h, "VEVENT"),
        $put("lointain", $day + 400d, $day + 400d + 1h, "VEVENT"), $put("tache", $day, $day + 1h, "VTODO")
    ];
    IF !$made.all(|$one| $one.ok) { THROW <string> $made; };
};

-- test: niveaux qu'une organisation laisse sortir
RETURN fn::calendar_feed_level_allows("details", "details") AND fn::calendar_feed_level_allows("details", "busy") AND fn::calendar_feed_level_allows("busy", "busy")
    AND !fn::calendar_feed_level_allows("busy", "details") AND !fn::calendar_feed_level_allows("none", "busy");

-- test: création : l'empreinte n'est jamais rendue ; l'événement ne dit que des identifiants
{
    LET $made = fn::essai_cree("jean", "a", {});
    LET $sent = (SELECT * FROM event_outbox WHERE event_type = "calendar.feed.created");
    CREATE passe:une SET feed = <string> $made.data.feed;
    RETURN $made.ok AND object::keys($made.data) == ["expires_at", "feed", "label", "level"] AND $made.data.level == "busy" AND array::len($sent) == 1
        AND object::keys($sent[0].payload) == ["actor", "collection_id", "feed_id", "level", "tenant"] AND $sent[0].payload.actor == "auth_identity:jean"
        AND !string::contains(<string> $sent, fn::essai_empreinte("a")) AND !string::contains(<string> $sent, "Famille");
};

-- test: refus à la création : entrées, niveau non permis, agenda inconnu, personne sans droit ou d'ailleurs
RETURN [{ label: "" }, { label: string::repeat("x", 65) }, { level: "all" }, { digest: "abc" }, { digest: string::repeat("z", 64) }, { expires_at: time::now() - 1d }, { person: NONE }, { calendar: "a/b" }, { nom: 1 }]
        .all(|$bad| fn::essai_cree("jean", "b", $bad).error.code == "CALENDAR_INVALID_PARAMETERS")
    AND fn::essai_cree("jean", "b", { level: "details" }).error.code == "CALENDAR_FEED_LEVEL_FORBIDDEN" AND fn::essai_cree("jean", "b", { calendar: "z" }).error.code == "CALENDAR_NOT_FOUND"
    AND fn::essai_cree("membre", "b", {}).error.code == "CALENDAR_NOT_FOUND" AND fn::essai_cree("autre", "b", {}).error.code == "CALENDAR_NOT_FOUND" AND fn::essai_cree("marie", "b", {}).error.code == "CALENDAR_NOT_FOUND";

-- test: une personne n'appelle ni la création ni la lecture, et n'écrit pas la table
-- en tant que: jean
RETURN fn::essai_cree("jean", "c", {}).error.code == "CALENDAR_PERMISSION_DENIED" AND fn::essai_lit("a") == "CALENDAR_PERMISSION_DENIED"
    AND fn::calendar_feed_window({ feed: (SELECT VALUE feed FROM ONLY passe:une) }).error.code == "CALENDAR_PERMISSION_DENIED"
    AND fn::calendar_feed_texts({ feed: (SELECT VALUE feed FROM ONLY passe:une), objects: ["calendar_object:proche"], max_bytes: 2000000 }).error.code == "CALENDAR_PERMISSION_DENIED"
    AND (CREATE calendar_feed CONTENT { tenant: auth_organization:alpha, collection: (SELECT VALUE collection FROM ONLY calendar_view WHERE key = "a" LIMIT 1), created_by: auth_identity:jean, label: "x", digest: fn::essai_empreinte("d"), level: "details" }) == []
    AND (DELETE calendar_feed RETURN BEFORE) == [];

-- test: le propriétaire voit ses adresses, jamais leur empreinte, et ne change pas le jour de lecture
-- en tant que: jean
{
    LET $seen = fn::calendar_feed_list({ calendar: "a" });
    LET $rows = (SELECT * FROM calendar_feed);
    UPDATE calendar_feed SET last_read_on = time::now();
    RETURN array::len($seen.data.items) == 1 AND $seen.data.items[0].label == "Famille" AND array::len($rows) == 1 AND $rows[0].digest == NONE AND $rows[0].label == "Famille"
        AND (SELECT VALUE last_read_on FROM calendar_feed) == [NONE];
};

-- test: ni un collègue sans partage, ni une personne d'ailleurs ne les voient ou ne les coupent
-- en tant que: marie
RETURN (SELECT * FROM calendar_feed) == [] AND fn::calendar_feed_revoke({ feed: (SELECT VALUE feed FROM ONLY passe:une) }).error.code == "CALENDAR_FEED_NOT_FOUND"
    AND fn::calendar_feed_list({ calendar: "a" }).error.code == "CALENDAR_NOT_FOUND" AND fn::calendar_feed_audit({ tenant: "auth_organization:alpha" }).error.code == "CALENDAR_PERMISSION_DENIED";

-- test: l'administrateur d'une autre organisation ne voit rien
-- en tant que: autre
RETURN (SELECT * FROM calendar_feed) == [] AND fn::calendar_feed_audit({ tenant: "auth_organization:alpha" }).error.code == "CALENDAR_PERMISSION_DENIED";

-- test: l'administrateur les compte, sans libellé ni empreinte
-- en tant que: admin
{
    LET $seen = fn::calendar_feed_audit({ tenant: "auth_organization:alpha" });
    LET $rows = (SELECT * FROM calendar_feed);
    RETURN array::len($seen.data.items) == 1 AND $seen.data.after == NONE AND $seen.data.items[0].created_by == auth_identity:jean AND $seen.data.items[0].level == "busy"
        AND $seen.data.items[0].label == NONE AND $seen.data.items[0].digest == NONE AND $rows[0].label == NONE AND $rows[0].digest == NONE;
};

-- test: ouverture : ni nom au niveau occupé, ni titre ; le jour de lecture est noté une fois ; adresse inconnue
{
    LET $seen = fn::calendar_feed_open({ digest: fn::essai_empreinte("a") });
    LET $again = fn::calendar_feed_open({ digest: fn::essai_empreinte("a") });
    RETURN $seen.ok AND $seen == $again AND $seen.data.name == NONE AND $seen.data.level == "busy" AND $seen.data.seq == 7 AND $seen.data.day == time::floor(time::now(), 1d)
        AND (SELECT VALUE last_read_on FROM calendar_feed) == [time::floor(time::now(), 1d)] AND fn::essai_lit("f") == "CALENDAR_FEED_NOT_FOUND"
        AND fn::calendar_feed_open({ digest: "abc" }).error.code == "CALENDAR_INVALID_PARAMETERS";
};

-- test: fenêtre : 90 jours passés, 400 à venir, du plus tôt au plus tard, sans tâche ; la fin manque au-delà de la limite
{
    LET $feed = (SELECT VALUE feed FROM ONLY passe:une);
    LET $all = fn::calendar_feed_window({ feed: $feed }).data;
    LET $some = fn::calendar_feed_window({ feed: $feed, limit: 2 }).data;
    RETURN $all.objects == [calendar_object:serie, calendar_object:limite, calendar_object:proche, calendar_object:dernier] AND !$all.more AND $all.addresses == []
        AND $some.objects == [calendar_object:serie, calendar_object:limite] AND $some.more AND !fn::calendar_feed_window({ feed: $feed, limit: 5001 }).ok;
};

-- test: textes : dans l'ordre, par volume ; un objet disparu ou d'un autre agenda manque, sans arrêter la suite
{
    LET $feed = (SELECT VALUE feed FROM ONLY passe:une);
    LET $read = |$objects: array| fn::calendar_feed_texts({ feed: $feed, objects: $objects, max_bytes: 1300000 }).data;
    LET $page = $read(["calendar_object:serie", "calendar_object:limite", "calendar_object:proche"]);
    LET $other = fn::calendar_object_put({ calendar: "m", name: "chez-marie", object: "calendar_object:chezmarie", uid: "chez-marie", component: "VEVENT", size: 10, starts_at: time::now(), ends_at: time::now(),
        recurring: false, facts: { privacy: "public", instances: [], exact: false }, content: <bytes> "x", sealed_key: "enc:v2:essai:QUJD", scheduling: false, person: fn::essai_qui("marie") });
    LET $gone = $read(["calendar_object:rien", "calendar_object:chezmarie", "calendar_object:proche"]);
    RETURN $page.taken == 2 AND $page.items.object == [calendar_object:serie, calendar_object:limite] AND $page.items[0].content == <bytes> "serie" AND $page.items[0].sealed_key == "enc:v2:essai:QUJD"
        AND $other.ok AND $gone.taken == 3 AND $gone.items.object == [calendar_object:proche];
};

-- test: réglage de l'organisation, plafonné par l'installation ; détails : le nom de l'agenda ; resserré : coupé aussitôt
{
    LET $before_all = fn::calendar_settings_effective({ tenant: auth_organization:alpha }).feed_level;
    LET $open = fn::calendar_settings_set({ tenant: "auth_organization:alpha", feed_level: "details" }).data.effective.feed_level;
    LET $made = fn::essai_cree("jean", "c", { level: "details", label: "Détails" });
    LET $name = fn::calendar_feed_open({ digest: fn::essai_empreinte("c") }).data.name;
    fn::calendar_settings_set({ feed_level: "busy" });
    LET $capped = [fn::calendar_settings_effective({ tenant: auth_organization:alpha }).feed_level, fn::essai_lit("c"), fn::essai_lit("a")];
    fn::calendar_settings_set({ clear: ["feed_level"] });
    fn::calendar_settings_set({ tenant: "auth_organization:alpha", feed_level: "none" });
    LET $none = [fn::essai_lit("c"), fn::essai_lit("a"), fn::essai_cree("jean", "d", {}).error.code];
    fn::calendar_settings_set({ tenant: "auth_organization:alpha", feed_level: "details" });
    RETURN $before_all == "busy" AND $open == "details" AND $made.ok AND $name == "Agenda de Jean" AND $capped == ["busy", "CALENDAR_FEED_NOT_FOUND", "ok"]
        AND $none == ["CALENDAR_FEED_NOT_FOUND", "CALENDAR_FEED_NOT_FOUND", "CALENDAR_FEED_LEVEL_FORBIDDEN"] AND fn::essai_lit("c") == "ok" AND !fn::calendar_settings_set({ feed_level: "all" }).ok;
};

-- test: une adresse créée au niveau manage cesse avec le partage, ou quand il baisse ; le niveau write ne suffit pas
{
    LET $home = (SELECT VALUE collection FROM ONLY calendar_view WHERE key = "a" AND identity = auth_identity:jean LIMIT 1);
    CREATE calendar_view CONTENT { tenant: auth_organization:alpha, identity: auth_identity:marie, collection: $home, key: "jean", name: "Chez Jean" };
    LET $share = |$level: string| {
        DELETE calendar_access WHERE out = $home;
        RELATE auth_identity:marie->calendar_access->$home CONTENT { tenant: auth_organization:alpha, level: $level, name: "Jean" };
    };
    $share("write");
    LET $denied = fn::essai_cree("marie", "9", { calendar: "jean" }).error.code;
    $share("manage");
    LET $made = fn::essai_cree("marie", "9", { calendar: "jean", level: "details" });
    LET $opened = fn::calendar_feed_open({ digest: fn::essai_empreinte("9") }).data.name;
    $share("write");
    LET $lowered = fn::essai_lit("9");
    $share("manage");
    LET $restored = fn::essai_lit("9");
    DELETE calendar_access WHERE out = $home;
    LET $removed = fn::essai_lit("9");
    DELETE $made.data.feed;
    RETURN $denied == "CALENDAR_ACCESS_DENIED" AND $made.ok AND $opened == "Chez Jean" AND [$lowered, $restored, $removed] == ["CALENDAR_FEED_NOT_FOUND", "ok", "CALENDAR_FEED_NOT_FOUND"];
};

-- test: échue : même réponse qu'une inconnue, et absente des listes
{
    LET $made = fn::essai_cree("jean", "e", { expires_at: time::now() + 1s });
    LET $first = fn::essai_lit("e");
    sleep(1100ms);
    RETURN $made.ok AND $first == "ok" AND fn::essai_lit("e") == "CALENDAR_FEED_NOT_FOUND" AND array::len(fn::calendar_feed_audit({ tenant: "auth_organization:alpha" }).data.items) == 2;
};

-- test: le propriétaire coupe : aussitôt, une fois pour toutes, un seul événement avec son auteur
-- en tant que: jean
{
    LET $feed = (SELECT VALUE feed FROM ONLY passe:une);
    LET $cut = fn::calendar_feed_revoke({ feed: $feed });
    LET $again = fn::calendar_feed_revoke({ feed: $feed });
    LET $at = (SELECT VALUE revoked_at FROM ONLY type::record($feed));
    UPDATE type::record($feed) SET revoked_at = NONE;
    RETURN $cut.data == { revoked: true } AND $again.data == { revoked: true } AND $at != NONE AND (SELECT VALUE revoked_at FROM ONLY type::record($feed)) == $at;
};

-- test: après la coupure
{
    LET $sent = (SELECT * FROM event_outbox WHERE event_type = "calendar.feed.revoked");
    RETURN fn::essai_lit("a") == "CALENDAR_FEED_NOT_FOUND" AND array::len($sent) == 1 AND $sent[0].payload.actor == "auth_identity:jean";
};

-- test: dix adresses en cours par agenda
{
    LET $made = ["1", "2", "3", "4", "5", "6", "7", "8", "9"].map(|$n| fn::essai_cree("jean", $n, {}).ok);
    RETURN $made.all(|$one| $one) AND fn::essai_cree("jean", "0", {}).error.code == "CALENDAR_FEED_LIMIT";
};

-- test: l'administrateur coupe ; ses pages se suivent
-- en tant que: admin
{
    LET $one = fn::calendar_feed_audit({ tenant: "auth_organization:alpha", limit: 4 }).data;
    LET $two = fn::calendar_feed_audit({ tenant: "auth_organization:alpha", limit: 10, after: <string> $one.after }).data;
    -- Celle au niveau « details » sert encore plus bas
    LET $other = (SELECT * FROM $two.items WHERE level = "busy")[0];
    LET $cut = fn::calendar_feed_revoke({ feed: <string> $other.feed });
    RETURN array::len($one.items) == 4 AND array::len($two.items) == 6 AND $two.after == NONE AND $cut.ok AND array::len(fn::calendar_feed_audit({ tenant: "auth_organization:alpha" }).data.items) == 9;
};

-- test: adhésion suspendue, organisation désactivée, rôle retiré : la même réponse, même au milieu d'une lecture
{
    LET $feed = (SELECT VALUE id FROM ONLY calendar_feed WHERE label = "Détails" LIMIT 1);
    LET $all = || [fn::essai_lit("c"), fn::calendar_feed_window({ feed: <string> $feed }).error.code, fn::calendar_feed_texts({ feed: <string> $feed, objects: ["calendar_object:proche"], max_bytes: 2000000 }).error.code];
    LET $member = (SELECT VALUE id FROM ONLY auth_member_of WHERE in = auth_identity:jean LIMIT 1);
    UPDATE $member SET state = "suspended";
    LET $suspended = $all();
    UPDATE $member SET state = "active";
    UPDATE auth_organization:alpha SET state = "suspended";
    LET $closed = $all();
    UPDATE auth_organization:alpha SET state = "active";
    LET $role = (SELECT * FROM ONLY auth_has_role WHERE in = $member LIMIT 1);
    DELETE $role.id;
    LET $unable = $all();
    RELATE $member->auth_has_role->auth_role:alpha;
    LET $refused = ["CALENDAR_FEED_NOT_FOUND", "CALENDAR_FEED_NOT_FOUND", "CALENDAR_FEED_NOT_FOUND"];
    RETURN $suspended == $refused AND $closed == $refused AND $unable == $refused AND fn::essai_lit("c") == "ok" AND fn::calendar_feed_live(NONE) == NONE;
};

-- test: agenda supprimé : toutes coupées, dans la même écriture
{
    LET $home = (SELECT VALUE collection FROM ONLY calendar_view WHERE key = "a" AND identity = auth_identity:jean LIMIT 1);
    UPDATE $home SET state = "deleting";
    RETURN (SELECT VALUE id FROM calendar_feed WHERE revoked_at IS NONE AND expires_at IS NONE) == [] AND fn::essai_lit("c") == "CALENDAR_FEED_NOT_FOUND"
        AND fn::calendar_feed_cut($home) == NONE;
};

-- test: transfert : l'adresse de la personne partie ne suit pas l'agenda chez son repreneur
{
    LET $made = fn::essai_cree("marie", "b", { calendar: "m" });
    LET $home = (SELECT VALUE collection FROM ONLY $made.data.feed);
    LET $first = fn::essai_lit("b");
    DELETE auth_member_of WHERE in = auth_identity:marie;
    LET $gone = fn::essai_lit("b");
    LET $moved = fn::calendar_collection_transfer({ collection: <string> $home, identity: "auth_identity:jean" });
    RETURN $first == "ok" AND $gone == "CALENDAR_FEED_NOT_FOUND" AND $moved.ok AND fn::essai_lit("b") == "CALENDAR_FEED_NOT_FOUND" AND (SELECT VALUE revoked_at FROM ONLY $made.data.feed) != NONE;
};

-- test: maintenance : échue depuis plus de 90 jours, pas avant ; le reste part avec l'agenda
{
    LET $old = |$n: string, $age: duration| (CREATE ONLY calendar_feed CONTENT { tenant: auth_organization:alpha, collection: (SELECT VALUE collection FROM ONLY calendar_object:chezmarie), created_by: auth_identity:jean, label: "x", digest: fn::essai_empreinte($n), level: "busy", expires_at: time::now() - $age });
    LET $rows = [$old("x", 91d), $old("y", 89d)];
    LET $purged = fn::calendar_purge({ step: "feeds" }).data;
    LET $left = $rows.map(|$one| record::exists($one.id));
    LET $home = (SELECT VALUE collection FROM ONLY type::record((SELECT VALUE feed FROM ONLY passe:une)));
    LET $count = array::len(SELECT VALUE id FROM calendar_feed);
    DELETE calendar_object WHERE collection = $home;
    DELETE $home;
    RETURN $purged == { done: 1, after: NONE, more: false } AND $left == [false, true] AND $count == 14 AND array::len(SELECT VALUE id FROM calendar_feed) == 2;
};
