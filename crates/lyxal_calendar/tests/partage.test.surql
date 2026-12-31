-- lyxal-test: assertions
-- Partages : niveaux, personne, rôle et organisation, vue propre à chacun, masquage chez soi, retrait
-- immédiat, écritures directes refusées, volume compté au propriétaire, événements sans nom.
--
-- identité jean: { "id": "auth_session:jean", "pv": 1, "permissions": ["calendar.access"] }
-- identité marie: { "id": "auth_session:marie", "pv": 1, "permissions": ["calendar.access"] }
-- identité paul: { "id": "auth_session:paul", "pv": 1, "permissions": ["calendar.access"] }
-- identité autre: { "id": "auth_session:autre", "pv": 1, "permissions": ["calendar.access"] }
-- identité admin: { "id": "auth_session:admin", "pv": 1, "permissions": ["calendar.access", "calendar.manage", "auth.member.read"] }

-- préparation: organisations, personnes, rôle, aides
{
    CREATE auth_organization:alpha CONTENT { slug: "alpha", name: "Alpha BTP" };
    CREATE auth_organization:beta CONTENT { slug: "beta", name: "Beta Bois" };
    CREATE auth_role:chantier CONTENT { tenant: auth_organization:alpha, scope: "organization", key: "chantier", name: "Chantier" };
    FOR $person IN [["jean", "alpha"], ["marie", "alpha"], ["paul", "alpha"], ["admin", "alpha"], ["autre", "beta"]] {
        LET $identity = type::record("auth_identity", $person[0]);
        LET $organization = type::record("auth_organization", $person[1]);
        CREATE $identity CONTENT { schema: auth_identity_schema:default_v1, traits: { email: string::concat($person[0], "@lyxal.test") } };
        RELATE $identity->auth_member_of->$organization;
        CREATE type::record("auth_session", $person[0]) CONTENT { identity: $identity, organization: $organization, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d };
    };
    LET $paul = (SELECT VALUE id FROM ONLY auth_member_of WHERE in = auth_identity:paul LIMIT 1);
    RELATE $paul->auth_has_role->auth_role:chantier;
    UPDATE auth_identity SET permissions_version = 1;
    DEFINE FUNCTION OVERWRITE fn::essai_put($calendar: string, $name: string, $extra: object) -> object {
        RETURN fn::calendar_object_put(object::extend({
            calendar: $calendar, name: $name, object: string::concat("calendar_object:", rand::string(20)), uid: $name, component: "VEVENT", size: 100,
            starts_at: d"2027-01-10T09:00:00Z", ends_at: d"2027-01-10T10:00:00Z", recurring: false, facts: { privacy: "public", instances: [], exact: [] }, content: <bytes> "chiffre", sealed_key: "enc:v2:essai:QUJD"
        }, $extra));
    };
    DEFINE FUNCTION OVERWRITE fn::essai_partage() -> option<object> {
        RETURN fn::calendar_home_open({}).data.find(|$one| $one.level != "owner");
    };
    -- Tables lues en direct par la personne : fiches, textes, partages
    DEFINE FUNCTION OVERWRITE fn::essai_direct() -> array {
        RETURN [array::len(SELECT VALUE id FROM calendar_object), array::len(SELECT VALUE id FROM calendar_body), array::len(SELECT VALUE id FROM calendar_access), array::len(SELECT VALUE id FROM calendar_collection WHERE owner = auth_identity:jean)];
    };
};

-- test: Jean écrit un événement et partage son agenda en lecture avec Marie
-- en tant que: jean
{
    LET $home = fn::calendar_home_open({}).data;
    LET $put = fn::essai_put("agenda", "a.ics", {});
    LET $grant = fn::calendar_access_grant({ calendar: "agenda", grantee: "auth_identity:marie", level: "read", name: "Agenda de Jean" });
    LET $list = fn::calendar_access_list({ calendar: "agenda" }).data;
    RETURN $home[0].level == "owner" AND $home[0].owner == auth_identity:jean AND $put.ok AND $grant.data.created
        AND $list.{ grantee, level, name, granted_by } == [{ grantee: auth_identity:marie, level: "read", name: "Agenda de Jean", granted_by: auth_identity:jean }];
};

-- test: Marie le trouve chez elle à côté du sien, sans pouvoir écrire ni partager
-- en tant que: marie
{
    LET $all = fn::calendar_home_open({}).data;
    LET $one = fn::essai_partage();
    LET $key = $one.calendar;
    LET $refused = [
        fn::essai_put($key, "b.ics", {}), fn::calendar_object_delete({ calendar: $key, name: "a.ics" }),
        fn::calendar_object_move({ calendar: $key, name: "a.ics", to_calendar: "agenda", to_name: "a.ics" }),
        fn::calendar_access_grant({ calendar: $key, grantee: "auth_identity:paul", level: "read" }), fn::calendar_access_revoke({ calendar: $key, grantee: "auth_identity:marie" }),
        fn::calendar_access_list({ calendar: $key }), fn::calendar_collection_update({ calendar: $key, timezone: "Europe/Paris" }),
        fn::calendar_object_get_many({ calendar: $key, names: ["a.ics"] }), fn::calendar_object_list({ calendar: $key }), fn::calendar_changes({ calendar: $key, initial: true })
    ].map(|$one| $one.error.code);
    RETURN array::len($all) == 2 AND $all.calendar CONTAINS "agenda" AND $one.name == "Agenda de Jean" AND $one.level == "read" AND $one.owner == auth_identity:jean AND $one.object_count == 1
        AND array::distinct($refused) == ["CALENDAR_ACCESS_DENIED"] AND fn::essai_direct() == [0, 0, 1, 1];
};

-- test: un objet ne se déplace pas non plus vers un agenda en lecture
-- en tant que: marie
{
    LET $key = fn::essai_partage().calendar;
    fn::essai_put("agenda", "m.ics", {});
    LET $moved = fn::calendar_object_move({ calendar: "agenda", name: "m.ics", to_calendar: $key, to_name: "m.ics" });
    RETURN $moved.error.code == "CALENDAR_ACCESS_DENIED" AND $moved.error.details.field == "to_calendar";
};

-- test: écritures directes de Marie sans effet chez Jean
-- en tant que: marie
{
    UPDATE calendar_object SET name = "vole.ics" WHERE collection.owner = auth_identity:jean;
    DELETE calendar_object WHERE collection.owner = auth_identity:jean;
    UPDATE calendar_access SET level = "manage";
    DELETE calendar_access;
    UPDATE calendar_collection SET owner = auth_identity:marie WHERE owner = auth_identity:jean;
    RETURN fn::essai_partage().level == "read" AND fn::essai_partage().object_count == 1;
};

-- test: la session de l'hôte lit au nom de Marie, avec son niveau
{
    LET $key = (SELECT VALUE key FROM ONLY calendar_view WHERE identity = auth_identity:marie AND key != "agenda" LIMIT 1);
    LET $person = { identity: "auth_identity:marie", tenant: "auth_organization:alpha" };
    LET $read = fn::calendar_object_get_many({ calendar: $key, names: ["a.ics"], content: true, person: $person }).data;
    LET $list = fn::calendar_object_list({ calendar: $key, person: $person }).data;
    LET $changes = fn::calendar_changes({ calendar: $key, initial: true, person: $person }).data;
    RETURN $read.level == "read" AND $read.items[0].content == <bytes> "chiffre" AND $list.level == "read" AND $list.items.name == ["a.ics"] AND $changes.level == "read" AND $changes.changes.name == ["a.ics"];
};

-- test: avec le contenu, l'hôte reçoit les adresses de Jean pour le masquer ; pas pour Jean lui-même
{
    CREATE auth_address CONTENT { identity: auth_identity:jean, channel: "email", value: "jean.chantier@lyxal.test", usage: "verification", verified_at: time::now() };
    LET $key = (SELECT VALUE key FROM ONLY calendar_view WHERE identity = auth_identity:marie AND key != "agenda" LIMIT 1);
    LET $marie = { identity: "auth_identity:marie", tenant: "auth_organization:alpha" };
    LET $read = |$p: object| fn::calendar_object_get_many(object::extend({ names: ["a.ics"] }, $p)).data.addresses;
    RETURN $read({ calendar: $key, content: true, person: $marie }) CONTAINS "jean.chantier@lyxal.test"
        AND $read({ calendar: $key, person: $marie }) == []
        AND $read({ calendar: "agenda", content: true, person: object::extend($marie, { identity: "auth_identity:jean" }) }) == [];
};

-- test: nom et couleur propres à Marie
-- en tant que: marie
{
    LET $key = fn::essai_partage().calendar;
    LET $saved = fn::calendar_collection_update({ calendar: $key, name: "Jean (chantier)", color: "#ff0000" });
    LET $refused = fn::calendar_collection_update({ calendar: $key, name: "Autre", timezone: "Europe/Paris" }).error.code;
    RETURN $saved.data.name == "Jean (chantier)" AND $saved.data.level == "read" AND $refused == "CALENDAR_ACCESS_DENIED" AND fn::essai_partage().name == "Jean (chantier)";
};

-- test: ceux de Jean n'ont pas bougé
-- en tant que: jean
{
    LET $mine = fn::calendar_collection_get({ calendar: "agenda" }).data;
    RETURN $mine.name == "Agenda" AND $mine.color IS NONE;
};

-- test: Marie ôte l'agenda de chez elle, puis le remontre avec ses réglages
-- en tant que: marie
{
    LET $one = fn::essai_partage();
    LET $removed = fn::calendar_collection_delete({ calendar: $one.calendar });
    LET $gone = fn::essai_partage() == NONE AND fn::calendar_collection_get({ calendar: $one.calendar }).error.code == "CALENDAR_NOT_FOUND";
    LET $listed = fn::calendar_shared_list({}).data;
    LET $shown = fn::calendar_shared_set({ collection: <string> $one.collection, hidden: false });
    LET $foreign = fn::calendar_shared_set({ collection: "calendar_collection:absent", hidden: false }).error.code;
    RETURN $removed.ok AND $gone AND array::len($listed) == 1 AND $listed[0].{ level, owner, calendar, hidden } == { level: "read", owner: auth_identity:jean, calendar: $one.calendar, hidden: true }
        AND $shown.data.hidden == false AND fn::essai_partage().name == "Jean (chantier)" AND $foreign == "CALENDAR_NOT_FOUND";
};

-- test: partage à un rôle (écrire) et à l'organisation (occupé ou libre)
-- en tant que: jean
{
    LET $kept = fn::calendar_collection_get({ calendar: "agenda" }).data.object_count == 1;
    LET $role = fn::calendar_access_grant({ calendar: "agenda", grantee: "auth_role:chantier", level: "write" });
    LET $all = fn::calendar_access_grant({ calendar: "agenda", grantee: "auth_organization:alpha", level: "freebusy" });
    LET $bad = [
        fn::calendar_access_grant({ calendar: "agenda", grantee: "auth_identity:jean", level: "read" }), fn::calendar_access_grant({ calendar: "agenda", grantee: "auth_organization:beta", level: "read" }),
        fn::calendar_access_grant({ calendar: "agenda", grantee: "auth_session:marie", level: "read" }),
        fn::calendar_access_grant({ calendar: "agenda", grantee: "auth_identity:marie", level: "owner" }), fn::calendar_access_grant({ calendar: "absent", grantee: "auth_identity:marie", level: "read" })
    ].map(|$one| $one.error.code);
    RETURN $kept AND $role.ok AND $all.ok AND $bad == ["CALENDAR_GRANTEE_INVALID", "CALENDAR_GRANTEE_INVALID", "CALENDAR_INVALID_PARAMETERS", "CALENDAR_INVALID_PARAMETERS", "CALENDAR_NOT_FOUND"];
};

-- test: bénéficiaire qui n'existe pas
-- attendu-erreur: CALENDAR_GRANTEE_INVALID
-- en tant que: jean
fn::calendar_access_grant({ calendar: "agenda", grantee: "auth_identity:absent", level: "read" });

-- test: Paul écrit par son rôle, dans l'agenda de Jean
-- en tant que: paul
{
    LET $one = fn::essai_partage();
    LET $put = fn::essai_put($one.calendar, "p.ics", {});
    LET $again = fn::calendar_object_get_many({ calendar: $one.calendar, names: ["a.ics", "p.ics"], content: true });
    fn::essai_put($one.calendar, "q.ics", {});
    LET $removed = fn::calendar_object_delete({ calendar: $one.calendar, name: "q.ics" });
    LET $final = fn::calendar_collection_get({ calendar: $one.calendar }).data;
    RETURN $one.level == "write" AND $put.data.seq == 2 AND $again.data.items.all(|$item| $item.content == <bytes> "chiffre") AND $removed.ok
        AND $final.object_count == 2 AND $final.seq == 4 AND fn::calendar_access_list({ calendar: $one.calendar }).error.code == "CALENDAR_ACCESS_DENIED";
};

-- test: occupé ou libre : l'agenda n'est pas chez l'administrateur, qui n'en lit rien
-- en tant que: admin
fn::essai_partage() == NONE AND fn::calendar_shared_list({}).data.{ level, calendar, hidden } == [{ level: "freebusy", calendar: NONE, hidden: false }]
    AND (SELECT VALUE id FROM calendar_object WHERE collection.owner = auth_identity:jean) == [];

-- test: une autre organisation ne voit rien, même nommée dans un partage écrit en direct
-- en tant que: autre
fn::essai_partage() == NONE AND fn::calendar_shared_list({}).data == [] AND fn::essai_direct() == [0, 0, 0, 0];

-- test: partage direct à une personne d'une autre organisation : sans effet
-- en tant que: jean
{
    LET $target = fn::calendar_collection_get({ calendar: "agenda" }).data.collection;
    RETURN fn::calendar_access_grant({ calendar: "agenda", grantee: "auth_identity:autre", level: "manage" }).ok AND fn::calendar_access_list({ calendar: "agenda" }).data.grantee CONTAINS auth_identity:autre AND $target != NONE;
};

-- test: elle ne voit toujours rien
-- en tant que: autre
fn::essai_partage() == NONE AND fn::calendar_shared_list({}).data == [];

-- test: l'hôte non plus, en son nom
array::len(SELECT VALUE id FROM calendar_access WHERE in = auth_identity:autre) == 1 AND fn::calendar_shared({ identity: auth_identity:autre, tenant: auth_organization:beta }) == [];

-- test: qui peut lire les membres apprend l'erreur
-- en tant que: admin
{
    fn::calendar_home_open({});
    RETURN fn::calendar_access_grant({ calendar: "agenda", grantee: "auth_identity:autre", level: "read" }).error.code == "CALENDAR_GRANTEE_INVALID";
};

-- test: enregistrer en changeant d'agenda ne vaut que chez le même propriétaire
-- en tant que: paul
{
    fn::calendar_home_open({});
    fn::essai_put("agenda", "prete.ics", {});
    LET $sent = fn::essai_put("agenda", "prete.ics", { to_calendar: fn::essai_partage().calendar }).error;
    fn::calendar_object_delete({ calendar: "agenda", name: "prete.ics" });
    RETURN $sent.code == "CALENDAR_ACCESS_DENIED" AND $sent.details.field == "to_calendar";
};

-- test: volume compté au propriétaire en entier, même quand un autre écrit
{
    CREATE calendar_settings CONTENT { tenant: auth_organization:alpha, quota_bytes: 1048576 };
    LET $home = (SELECT VALUE id FROM ONLY calendar_collection WHERE owner = auth_identity:jean LIMIT 1);
    CREATE calendar_collection:second CONTENT { tenant: auth_organization:alpha, owner: auth_identity:jean, components: ["VEVENT"], epoch: "abcdefghijkl" };
    UPDATE calendar_collection:second SET total_size = 1048300;
    RETURN $home != NONE;
};

-- test: Paul ne voit pas l'autre agenda plein de Jean, la garde le compte
-- attendu-erreur: CALENDAR_QUOTA_EXCEEDED
-- en tant que: paul
fn::essai_put(fn::essai_partage().calendar, "trop.ics", { size: 200 });

-- test: un objet déplacé chez Jean compte aussi dans son volume
-- attendu-erreur: CALENDAR_QUOTA_EXCEEDED
-- en tant que: paul
{
    fn::calendar_home_open({});
    fn::essai_put("agenda", "gros.ics", { size: 200 });
    RETURN fn::calendar_object_move({ calendar: "agenda", name: "gros.ics", to_calendar: fn::essai_partage().calendar, to_name: "gros.ics" });
};

-- test: niveau manage : Marie partage à son tour, et ne supprime pas l'agenda de Jean
-- en tant que: jean
{
    LET $changed = fn::calendar_access_grant({ calendar: "agenda", grantee: "auth_identity:marie", level: "manage" });
    RETURN $changed.data.created == false AND $changed.data.access.name == "Agenda de Jean" AND fn::calendar_access_revoke({ calendar: "agenda", grantee: "auth_identity:autre" }).data.removed
        AND fn::calendar_access_revoke({ calendar: "agenda", grantee: "auth_identity:autre" }).data.removed == false;
};

-- test: Marie retire le rôle
-- en tant que: marie
{
    LET $key = fn::essai_partage().calendar;
    LET $removed = fn::calendar_access_revoke({ calendar: $key, grantee: "auth_role:chantier" });
    RETURN $removed.data.removed AND array::len(fn::calendar_access_list({ calendar: $key }).data) == 2;
};

-- test: Paul n'a plus rien, tout de suite
-- en tant que: paul
fn::essai_partage() == NONE AND (SELECT VALUE id FROM calendar_object WHERE collection.owner = auth_identity:jean) == [];

-- test: adhésion suspendue : plus de partage
{
    UPDATE auth_member_of SET state = "suspended" WHERE in = auth_identity:marie;
    LET $home = (SELECT * FROM ONLY calendar_collection WHERE owner = auth_identity:jean AND object_count > 0 LIMIT 1);
    LET $marie = { identity: auth_identity:marie, tenant: auth_organization:alpha };
    LET $suspended = fn::calendar_level($marie, $home);
    UPDATE auth_member_of SET state = "active" WHERE in = auth_identity:marie;
    UPDATE auth_identity SET permissions_version = 1;
    RETURN $suspended IS NONE AND fn::calendar_level($marie, $home) == "manage" AND fn::calendar_level({ identity: auth_identity:marie, tenant: auth_organization:beta }, $home) IS NONE;
};

-- test: fonctions internes
{
    LET $home = (SELECT * FROM ONLY calendar_collection WHERE owner = auth_identity:jean AND object_count > 0 LIMIT 1);
    RETURN fn::calendar_best_level(["read", "write", "freebusy"]) == "write" AND fn::calendar_best_level([]) IS NONE AND !fn::calendar_level_allows(NONE, "read") AND fn::calendar_level_allows("respond", "read") AND !fn::calendar_level_allows("respond", "write")
        AND !fn::calendar_level_allows("write", "share") AND fn::calendar_grantees({ identity: auth_identity:paul, tenant: auth_organization:alpha }) CONTAINS auth_role:chantier AND !fn::calendar_grantee_check("auth_session:x").valid
        AND fn::calendar_access_refusal(NONE, { tenant: auth_organization:beta, in: auth_identity:marie, out: $home.id }) == "CALENDAR_WRITE_FORBIDDEN"
        AND fn::calendar_access_refusal({ in: auth_identity:paul, out: $home.id }, { tenant: auth_organization:alpha, in: auth_identity:marie, out: $home.id }) == "CALENDAR_WRITE_FORBIDDEN"
        AND array::len(fn::calendar_shared({ identity: auth_identity:marie, tenant: auth_organization:alpha })) == 1;
};

-- test: événements de partage sans nom ni adresse
{
    LET $rows = (SELECT event_type, payload FROM event_outbox WHERE event_type IN ["calendar.access.granted", "calendar.access.revoked"]);
    RETURN array::len($rows.filter(|$row| $row.event_type = "calendar.access.revoked")) == 2 AND $rows.all(|$row| object::keys($row.payload) == ["collection_id", "grantee_id", "level", "tenant"] AND !(<string> $row.payload CONTAINS "Agenda"));
};

-- test: agenda supprimé par Jean : disparu partout
-- en tant que: jean
fn::calendar_collection_delete({ calendar: "agenda" }).ok;

-- test: Marie ne le voit plus
-- en tant que: marie
fn::essai_partage() == NONE AND fn::calendar_shared_list({}).data == [];

-- test: agenda effacé : partages et vues partis avec lui
{
    FOR $step IN <array>(0..20) { fn::calendar_purge({ step: "deleting" }); };
    RETURN array::len(SELECT VALUE id FROM calendar_access) == 0 AND array::len(SELECT VALUE id FROM calendar_view WHERE string::starts_with(key, "partage-")) == 0;
};
