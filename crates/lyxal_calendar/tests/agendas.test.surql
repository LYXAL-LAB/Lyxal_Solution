-- lyxal-test: assertions
-- Agendas : premier agenda, création, lecture, modification, suppression, limites et réglages, isolement
-- entre personnes et organisations, liste et transfert de l'administrateur, gardes des écritures directes.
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
            starts_at: d"2027-01-10T09:00:00Z", ends_at: d"2027-01-10T10:00:00Z", recurring: false, facts: { privacy: "public", instances: [], exact: false }, content: <bytes> "chiffre", sealed_key: "enc:v2:essai:QUJD"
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

-- test: premier agenda créé une seule fois, acceptant tout
-- en tant que: jean
{
    LET $first = fn::calendar_home_open({}).data;
    LET $again = fn::calendar_home_open({}).data;
    RETURN array::len($first) == 1 AND $first[0].{ calendar, name, components, seq, object_count, availability, visible } == { calendar: "agenda", name: "Agenda", components: ["VEVENT", "VTODO", "VJOURNAL"], seq: 0, object_count: 0, availability: "all", visible: true }
        AND $again.collection == $first.collection AND string::len($first[0].epoch) == 12;
};

-- test: sans le droit calendar.access, rien
-- en tant que: membre
RETURN fn::calendar_home_open({}).error.code == "CALENDAR_PERMISSION_DENIED"
    AND fn::calendar_collection_create({ calendar: "a" }).error.code == "CALENDAR_PERMISSION_DENIED"
    AND fn::calendar_person({}) == NONE;

-- test: création : adresse libre du logiciel, propriétés gardées telles quelles, couleur normalisée
-- en tant que: jean
{
    LET $made = fn::calendar_collection_create({
        calendar: "Équipe chantier", name: "Chantiers\n", components: ["VEVENT"], color: "#ff8800", sort_order: 3, timezone: "Europe/Paris", description: "Suivi", availability: "none", visible: false,
        properties: [{ name: "{urn:x}alarme", value: "<a/>" }], expected: [{ calendar: "Équipe chantier", absent: true }]
    });
    RETURN $made.ok AND $made.data.{ calendar, name, color, sort_order, timezone, description, availability, visible, components } ==
        { calendar: "Équipe chantier", name: "Chantiers", color: "#FF8800", sort_order: 3, timezone: "Europe/Paris", description: "Suivi", availability: "none", visible: false, components: ["VEVENT"] }
        AND $made.data.properties == [{ name: "{urn:x}alarme", value: "<a/>" }]
        AND fn::calendar_collection_get({ calendar: "Équipe chantier" }).data == $made.data
        AND fn::calendar_collection_create({ calendar: "sans-nom" }).data.name == "sans-nom";
};

-- test: création refusée : adresse prise, entrées fausses, état lu périmé
-- en tant que: jean
RETURN fn::calendar_collection_create({ calendar: "agenda" }).error.code == "CALENDAR_KEY_EXISTS"
    AND fn::calendar_collection_create({ calendar: "agenda", expected: [{ calendar: "agenda", absent: true }] }).error.code == "CALENDAR_CHANGED"
    AND [{ calendar: "a/b" }, { calendar: ".." }, { calendar: "x", components: ["VFREEBUSY"] }, { calendar: "x", components: [] }, { calendar: "x", color: "rouge" }, { calendar: "x", timezone: "pas un fuseau" }, { calendar: "x", name: "\u0007" }, { calendar: "x", inconnu: 1 }, { calendar: "x", properties: [{ name: "a" }] }]
        .all(|$bad| fn::calendar_collection_create($bad).error.code == "CALENDAR_INVALID_PARAMETERS");

-- test: modification : champ absent gardé, champ effacé, nom retiré remplacé par l'adresse
-- en tant que: jean
{
    LET $before_change = fn::calendar_collection_get({ calendar: "Équipe chantier" }).data;
    LET $changed = fn::calendar_collection_update({ calendar: "Équipe chantier", color: "#00FF0080", clear: ["description", "name", "timezone"], expected: [{ calendar: "Équipe chantier", modified_at: $before_change.modified_at, seq: 0, epoch: $before_change.epoch }] }).data;
    RETURN $changed.{ name, color, description, timezone, sort_order, availability, visible } == { name: "Équipe chantier", color: "#00FF0080", description: NONE, timezone: NONE, sort_order: 3, availability: "none", visible: false }
        AND fn::calendar_collection_update({ calendar: "Équipe chantier", name: "X", expected: [{ calendar: "Équipe chantier", modified_at: $before_change.modified_at }] }).error.code == "CALENDAR_CHANGED"
        AND fn::calendar_collection_update({ calendar: "absent", name: "X" }).error.code == "CALENDAR_NOT_FOUND";
};

-- test: isolement : même adresse chez une autre personne, rien de visible, écritures directes sans effet
-- en tant que: marie
{
    LET $mine = fn::calendar_collection_create({ calendar: "Équipe chantier" });
    RETURN $mine.ok AND array::len(SELECT * FROM calendar_view) == 1 AND array::len(SELECT * FROM calendar_collection) == 1
        AND fn::calendar_collection_get({ calendar: "sans-nom" }).error.code == "CALENDAR_NOT_FOUND"
        AND array::len(UPDATE calendar_view SET name = "Volé" WHERE identity = auth_identity:jean) == 0;
};

-- test: un membre ne touche pas aux compteurs de son agenda
-- en tant que: marie
{
    LET $row = (UPDATE ONLY (SELECT VALUE id FROM ONLY calendar_collection LIMIT 1) SET seq = 50, object_count = 9, epoch = "aaaaaaaaaaaa");
    RETURN $row.seq == 0 AND $row.object_count == 0 AND $row.epoch != "aaaaaaaaaaaa";
};

-- test: un membre ne donne pas son agenda à un autre
-- en tant que: marie
RETURN array::len(UPDATE calendar_collection SET owner = auth_identity:jean) == 0 AND array::len(SELECT * FROM calendar_collection WHERE owner = auth_identity:marie) == 1;

-- test: un agenda fermé ne se rouvre pas (session système)
-- attendu-erreur: CALENDAR_WRITE_FORBIDDEN
{
    LET $c = (CREATE ONLY calendar_collection CONTENT { tenant: auth_organization:alpha, owner: auth_identity:marie, components: ["VEVENT"], epoch: "bbbbbbbbbbbb" });
    UPDATE $c.id SET state = "deleting";
    UPDATE $c.id SET state = "active";
};

-- test: suppression : invisible aussitôt, adresse libre, objets effacés plus tard
-- en tant que: jean
{
    fn::essai_put("sans-nom", "a.ics", {});
    LET $id = fn::calendar_collection_get({ calendar: "sans-nom" }).data.collection;
    LET $gone = fn::calendar_collection_delete({ calendar: "sans-nom", expected: [{ calendar: "sans-nom", seq: 1 }] });
    RETURN $gone.ok AND $gone.data.collection == $id AND fn::calendar_collection_get({ calendar: "sans-nom" }).error.code == "CALENDAR_NOT_FOUND"
        AND fn::essai_put("sans-nom", "b.ics", {}).error.code == "CALENDAR_NOT_FOUND"
        AND fn::calendar_collection_delete({ calendar: "sans-nom" }).error.code == "CALENDAR_NOT_FOUND"
        AND fn::calendar_collection_create({ calendar: "sans-nom" }).data.collection != $id
        AND !array::any(fn::calendar_home_open({}).data.collection, $id);
};

-- test: réglages : organisation plafonnée par l'installation
-- en tant que: plateforme
RETURN fn::calendar_settings_set({ max_calendars: 4, tombstone_retention_days: 60 }).data.effective.{ max_calendars, tombstone_retention_days, max_objects } == { max_calendars: 4, tombstone_retention_days: 60, max_objects: 20000 }
    AND fn::calendar_settings_set({ tenant: "auth_organization:alpha", max_calendars: 4 }).error.code == "CALENDAR_PERMISSION_DENIED"
    AND fn::calendar_settings_set({ max_objects: 1 }).error.code == "CALENDAR_INVALID_PARAMETERS";

-- test: réglages de l'organisation
-- en tant que: admin
RETURN fn::calendar_settings_set({ tenant: "auth_organization:alpha", max_calendars: 900, max_objects: 100 }).data.effective.{ max_calendars, max_objects } == { max_calendars: 4, max_objects: 100 }
    AND fn::calendar_settings_set({ tenant: "auth_organization:alpha", max_calendars: 3 }).data.effective.max_calendars == 3
    AND fn::calendar_settings_set({ tenant: "auth_organization:alpha", clear: ["max_objects"] }).data.effective.max_objects == 20000
    AND fn::calendar_settings_set({ tenant: "auth_organization:alpha", tombstone_retention_days: 10 }).error.details.fields == { tombstone_retention_days: ["installation_only"] }
    AND fn::calendar_settings_set({ max_calendars: 10 }).error.code == "CALENDAR_PERMISSION_DENIED"
    AND fn::calendar_settings_get({ tenant: "auth_organization:beta" }).error.code == "CALENDAR_PERMISSION_DENIED";

-- test: un membre lit les limites et bute sur le nombre d'agendas
-- en tant que: jean
RETURN fn::calendar_settings_get({ tenant: "auth_organization:alpha" }).data.effective.max_calendars == 3
    AND fn::calendar_collection_create({ calendar: "de-trop" }).error.code == "CALENDAR_COLLECTION_LIMIT"
    AND fn::calendar_settings_effective({ tenant: auth_organization:alpha }).max_calendars == 3;

-- test: un tour pris par création
{
    LET $tour = type::record("calendar_turn", [auth_organization:alpha, auth_identity:jean]);
    LET $first = (SELECT VALUE taken FROM ONLY $tour);
    fn::calendar_turn_take(auth_organization:alpha, auth_identity:jean);
    RETURN $first >= 1 AND (SELECT VALUE taken FROM ONLY $tour) == $first + 1;
};

-- test: l'administrateur voit propriétaires et compteurs, jamais un nom ni une vue
-- en tant que: admin
{
    LET $list = fn::calendar_collection_list({ tenant: "auth_organization:alpha", identity: "auth_identity:jean" }).data;
    LET $page = fn::calendar_collection_list({ tenant: "auth_organization:alpha", limit: 1 }).data;
    RETURN array::len($list.items) == 4 AND !$list.more AND $page.more AND $list.items.all(|$item| $item.name == NONE AND $item.epoch == NONE)
        AND array::len(SELECT * FROM calendar_view) == 0 AND array::len(SELECT * FROM calendar_object) == 0 AND array::len(SELECT * FROM calendar_body) == 0
        AND fn::calendar_collection_list({ tenant: "auth_organization:beta" }).error.code == "CALENDAR_PERMISSION_DENIED";
};

-- test: un administrateur ne prend pas l'agenda d'une personne présente par une écriture directe
-- en tant que: admin
-- attendu-erreur: CALENDAR_OWNER_PRESENT
UPDATE calendar_collection SET owner = auth_identity:admin WHERE owner = auth_identity:marie AND state = "active";

-- test: un administrateur ne supprime pas l'agenda d'autrui
-- en tant que: admin
-- attendu-erreur: CALENDAR_WRITE_FORBIDDEN
UPDATE calendar_collection SET state = "deleting" WHERE owner = auth_identity:marie AND state = "active";

-- test: l'agenda d'une personne présente ne se transfère pas
-- en tant que: admin
{
    LET $id = <string> (SELECT VALUE id FROM ONLY calendar_collection WHERE owner = auth_identity:marie AND state = "active" LIMIT 1);
    RETURN fn::calendar_collection_transfer({ collection: $id, identity: "auth_identity:admin" }).error.code == "CALENDAR_OWNER_PRESENT"
        AND fn::calendar_collection_transfer({ collection: $id, identity: "auth_identity:autre" }).error.code == "CALENDAR_INVALID_PARAMETERS"
        AND fn::calendar_collection_transfer({ collection: "calendar_collection:absent", identity: "auth_identity:admin" }).error.code == "CALENDAR_NOT_FOUND";
};

-- préparation: marie quitte l'organisation après avoir écrit
{
    LET $m = (SELECT VALUE id FROM ONLY calendar_collection WHERE owner = auth_identity:marie AND state = "active" LIMIT 1);
    CREATE calendar_object:demarie CONTENT { tenant: auth_organization:alpha, collection: $m, name: "m.ics", uid: "m", component: "VEVENT", seq: 1, size: 10, starts_at: time::now(), ends_at: time::now() + 1h, recurring: false, privacy: "public", exact: false };
    CREATE calendar_body:demarie CONTENT { tenant: auth_organization:alpha, object: calendar_object:demarie, collection: $m, content: <bytes> "x", sealed_key: "enc:v2:essai:QUJD" };
    DELETE auth_member_of WHERE in = auth_identity:marie;
    UPSERT passe:m SET id_agenda = <string> $m;
};

-- test: transfert de l'agenda d'une personne partie
-- en tant que: admin
{
    LET $id = (SELECT VALUE id_agenda FROM ONLY passe:m);
    LET $given = fn::calendar_collection_transfer({ collection: $id, identity: "auth_identity:jean" });
    RETURN $given.ok AND $given.data.owner == auth_identity:jean AND array::len(SELECT * FROM calendar_object) == 0;
};

-- test: le nouveau propriétaire lit l'agenda transféré, l'ancien ne le voit plus
-- en tant que: jean
{
    LET $new = fn::calendar_home_open({}).data.filter(|$c| $c.name == "Agenda transféré")[0];
    RETURN $new.object_count == 1 AND fn::calendar_object_get_many({ calendar: $new.calendar, names: ["m.ics"], content: true }).data.items[0].content == <bytes> "x";
};

-- test: événements publiés sans nom, ni UID, ni adresse
{
    LET $events = (SELECT event_type, payload FROM event_outbox WHERE producer = "lyxal_calendar");
    LET $text = <string> $events.payload;
    RETURN ["calendar.collection.created", "calendar.collection.updated", "calendar.collection.deleted", "calendar.object.changed"].all(|$t| $t IN $events.event_type)
        AND !string::contains($text, ".ics") AND !string::contains($text, "Chantiers") AND !string::contains($text, "lyxal.test");
};

-- test: fonctions internes : droits et refus
{
    LET $c = (SELECT * FROM ONLY calendar_collection WHERE state = "active" LIMIT 1);
    RETURN fn::calendar_can({ action: "worker" }) AND fn::calendar_owner_present({ tenant: auth_organization:alpha, owner: NONE }) == false
        AND fn::calendar_collection_refusal($c, object::extend($c, { state: "deleting" })) == NONE
        AND fn::calendar_collection_insert({ identity: auth_identity:admin, tenant: auth_organization:alpha }, "k", "K", {}).calendar.calendar == "k"
        AND fn::calendar_project({ key: "a", updated_at: d"2027-01-01T00:00:00Z" }, { updated_at: d"2028-01-01T00:00:00Z" }, "owner").modified_at == d"2028-01-01T00:00:00Z";
};

-- test: suppression d'une organisation : rien ne reste
{
    DELETE auth_organization:alpha;
    RETURN array::len(SELECT * FROM calendar_object) == 0 AND array::len(SELECT * FROM calendar_body) == 0 AND array::len(SELECT * FROM calendar_view) == 0
        AND array::len(SELECT * FROM calendar_collection) == 0 AND array::len(SELECT * FROM calendar_tombstone) == 0 AND array::len(SELECT * FROM calendar_settings) == 1;
};
