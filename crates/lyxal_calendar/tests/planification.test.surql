-- lyxal-test: assertions
-- Réunions et réglages de la boîte d'arrivée : numéro du Schedule-Tag et qui peut le garder, état attendu,
-- agenda par défaut choisi, supprimé, transféré, heures de travail d'un collègue, rescellement, départ.
--
-- identité jean: { "id": "auth_session:jean", "pv": 1, "permissions": ["calendar.access"] }
-- identité marie: { "id": "auth_session:marie", "pv": 1, "permissions": ["calendar.access"] }

-- préparation: organisation, deux personnes, droit d'avoir un agenda, aides
{
    CREATE auth_organization:alpha CONTENT { slug: "alpha", name: "Alpha BTP" };
    CREATE auth_role:agenda CONTENT { tenant: auth_organization:alpha, scope: "organization", key: "agenda", name: "Agenda" };
    RELATE auth_role:agenda->auth_role_grants->auth_permission:⟨calendar.access⟩;
    FOR $name IN ["jean", "marie"] {
        LET $identity = type::record("auth_identity", $name);
        CREATE $identity CONTENT { schema: auth_identity_schema:default_v1, traits: { email: string::concat($name, "@lyxal.test") } };
        LET $member = (RELATE ONLY $identity->auth_member_of->auth_organization:alpha RETURN VALUE id);
        RELATE $member->auth_has_role->auth_role:agenda;
        DELETE auth_address WHERE identity = $identity;
        CREATE auth_address CONTENT { identity: $identity, channel: "email", value: string::concat($name, "@lyxal.test"), usage: "verification", verified_at: time::now() };
        CREATE type::record("auth_session", $name) CONTENT { identity: $identity, organization: auth_organization:alpha, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d };
    };
    UPDATE auth_identity SET permissions_version = 1;
    DEFINE FUNCTION OVERWRITE fn::essai_object($uid: string) -> object {
        RETURN {
            object: string::concat("calendar_object:", $uid), uid: $uid, component: "VEVENT", size: 100,
            starts_at: d"2027-01-10T09:00:00Z", ends_at: d"2027-01-10T10:00:00Z", recurring: false, facts: { privacy: "public", instances: [], exact: false }, content: <bytes> "chiffre", sealed_key: "enc:v2:cle-a:QUJD"
        };
    };
    DEFINE FUNCTION OVERWRITE fn::essai_put($name: string, $extra: object) -> object {
        RETURN fn::calendar_object_put(object::extend(object::extend(fn::essai_object($name), { calendar: "agenda", name: $name }), $extra));
    };
    DEFINE FUNCTION OVERWRITE fn::essai_seq($uid: string) -> array {
        RETURN (SELECT VALUE [seq, schedule_seq] FROM ONLY type::record("calendar_object", $uid));
    };
    DEFINE FUNCTION OVERWRITE fn::essai_hours($id: string, $content: string) -> object {
        RETURN { inbox: string::concat("calendar_inbox:", $id), size: 7, content: <bytes> $content, sealed_key: "enc:v2:cle-a:QUJD" };
    };
    DEFINE FUNCTION OVERWRITE fn::essai_agenda($key: string) -> any {
        RETURN (SELECT VALUE collection FROM ONLY calendar_view WHERE identity = auth_identity:marie AND key = $key LIMIT 1);
    };
    -- Invitation de Jean réservée pour Marie, et l'agenda où elle arriverait
    DEFINE FUNCTION OVERWRITE fn::essai_message() -> object {
        LET $id = type::record("calendar_message", rand::string(20));
        CREATE $id CONTENT { tenant: auth_organization:alpha, recipient: auth_identity:marie, method: "REQUEST", sender: "jean@lyxal.test", size: 1, content: <bytes> "x", sealed_key: "enc:v2:cle-a:QUJD" };
        UPDATE $id SET lease = "bail", due_at = time::now() + 1h;
        RETURN { message: <string> $id, lease: "bail" };
    };
    DEFINE FUNCTION OVERWRITE fn::essai_open($component: string) -> any {
        RETURN fn::calendar_schedule_open({ message: fn::essai_message().message, uid: "neuf", component: $component }).data.collection;
    };
};

-- test: Marie ouvre trois agendas : le premier, un second, un de tâches
-- en tant que: marie
fn::calendar_home_open({}).ok AND fn::calendar_collection_create({ calendar: "chantier" }).ok AND fn::calendar_collection_create({ calendar: "taches", components: ["VTODO"] }).ok;

-- test: seule une réunion a un numéro ; il suit chaque écriture, et la réunion qui n'en est plus une le perd
-- en tant que: marie
{
    LET $plain = fn::essai_put("seul", {}).data;
    LET $meeting = fn::essai_put("reunion", { scheduling: true }).data;
    LET $again = fn::essai_put("reunion", { scheduling: true }).data;
    LET $read = fn::calendar_object_list({ calendar: "agenda" }).data.items;
    LET $changes = fn::calendar_changes({ calendar: "agenda", initial: true }).data.changes;
    LET $gone = fn::essai_put("reunion", {}).data;
    LET $back = fn::essai_put("reunion", { scheduling: true }).data;
    RETURN $plain.schedule_seq IS NONE AND $meeting.{ seq, schedule_seq } == { seq: 2, schedule_seq: 2 } AND $again.schedule_seq == 3
        AND $read.{ name, schedule_seq } == [{ name: "reunion", schedule_seq: 3 }, { name: "seul", schedule_seq: NONE }]
        AND $changes.find(|$one| $one.name = "reunion").object.schedule_seq == 3
        AND $gone.schedule_seq IS NONE AND $back.{ seq, schedule_seq } == { seq: 5, schedule_seq: 5 };
};

-- test: une réponse appliquée par l'hôte avance l'ETag seul ; un autre message avance les deux
{
    LET $write = object::extend(fn::essai_object("reunion"), { collection: <string> fn::essai_agenda("agenda") });
    LET $answer = fn::calendar_schedule_apply(object::extend(fn::essai_message(), { write: object::extend($write, { seq: 5, answers: true }) }));
    LET $answered = fn::essai_seq("reunion");
    LET $change = fn::calendar_schedule_apply(object::extend(fn::essai_message(), { write: object::extend($write, { seq: 6 }) }));
    LET $changed = fn::essai_seq("reunion");
    -- Un objet qui n'avait pas de numéro en reçoit un, réponse ou pas
    LET $first = fn::calendar_schedule_apply(object::extend(fn::essai_message(), { write: object::extend(object::extend(fn::essai_object("seul"), { collection: <string> fn::essai_agenda("agenda") }), { seq: 1, answers: true }) }));
    RETURN $answer.ok AND $answered == [6, 5] AND $change.ok AND $changed == [7, 7] AND $first.ok AND fn::essai_seq("seul") == [8, 8];
};

-- préparation: une réponse arrive sur la réunion de Marie
fn::calendar_schedule_apply(object::extend(fn::essai_message(), { write: object::extend(fn::essai_object("reunion"), { collection: <string> fn::essai_agenda("agenda"), seq: 7, answers: true }) }));

-- test: état attendu : le numéro de la réunion vaut encore, celui de l'objet non ; déplacée, elle en change
-- en tant que: marie
{
    LET $epoch = fn::calendar_collection_get({ calendar: "agenda" }).data.epoch;
    LET $if = |$state: object| [object::extend({ calendar: "agenda", name: "reunion", epoch: $epoch }, $state)];
    LET $first = fn::calendar_object_list({ calendar: "agenda" }).data.items[0].{ seq, schedule_seq };
    LET $stale = [$if({ seq: 7 }), $if({ schedule_seq: 5 }), $if({ schedule_seq: 7, epoch: "autre" }), [{ calendar: "agenda", name: "seul", schedule_seq: 7 }], [{ calendar: "agenda", schedule_seq: 7 }]]
        .map(|$expected| fn::essai_put("reunion", { scheduling: true, expected: $expected }).error.code);
    LET $deleted = fn::calendar_object_delete({ calendar: "agenda", name: "reunion", expected: $if({ schedule_seq: 5 }) }).error.code;
    LET $moved = fn::calendar_object_move({ calendar: "agenda", name: "reunion", to_calendar: "chantier", to_name: "autre", expected: $if({ schedule_seq: 7 }) });
    LET $home = fn::calendar_object_move({ calendar: "chantier", name: "autre", to_calendar: "agenda", to_name: "reunion" }).data;
    LET $put = fn::essai_put("reunion", { scheduling: true, expected: $if({ schedule_seq: $home.schedule_seq }) });
    RETURN $first == { seq: 9, schedule_seq: 7 } AND array::distinct($stale) == ["CALENDAR_CHANGED"] AND $deleted == "CALENDAR_CHANGED"
        AND $moved.data.{ seq, schedule_seq } == { seq: 1, schedule_seq: 1 } AND $home.schedule_seq == $home.seq AND $put.data.schedule_seq == $home.seq + 1;
};

-- test: une personne ne garde pas l'ancien numéro d'une réunion qu'elle modifie
-- en tant que: marie
-- attendu-erreur: CALENDAR_WRITE_FORBIDDEN
UPDATE calendar_object:reunion SET seq = collection.seq + 1;

-- test: rien de réglé : premier agenda
-- en tant que: marie
fn::calendar_inbox_settings({}).data == { inbox: NONE, calendar: "agenda", availability: NONE };

-- test: qui n'a pas d'agenda n'a pas de défaut
-- en tant que: jean
fn::calendar_inbox_settings({ content: true }).data == { inbox: NONE, calendar: NONE, availability: NONE };

-- test: Jean partage son agenda avec Marie
-- en tant que: jean
fn::calendar_home_open({}).ok AND fn::calendar_access_grant({ calendar: "agenda", grantee: "auth_identity:marie", level: "write" }).ok;

-- test: réglages refusés : rien n'est écrit
-- en tant que: marie
{
    LET $shared = fn::calendar_home_open({}).data.find(|$one| $one.level = "write").calendar;
    LET $hours = fn::essai_hours("a", "heures");
    LET $codes = [
        { calendar: "absent", availability: $hours }, { calendar: $shared }, { calendar: "taches" }, { calendar: "" }, { clear: ["autre"] },
        { availability: { inbox: "calendar_inbox:a", size: 7 } }, { availability: object::extend($hours, { size: 65537 }) }, { availability: object::extend($hours, { sealed_key: "clair" }) }
    ].map(|$params| fn::calendar_inbox_settings_set($params).error.code);
    RETURN $codes == ["CALENDAR_NOT_FOUND", "CALENDAR_ACCESS_DENIED", "CALENDAR_COMPONENT_NOT_SUPPORTED", "CALENDAR_INVALID_PARAMETERS", "CALENDAR_INVALID_PARAMETERS", "CALENDAR_INVALID_PARAMETERS", "CALENDAR_INVALID_PARAMETERS", "CALENDAR_INVALID_PARAMETERS"]
        AND fn::calendar_inbox_settings_set({ clear: ["calendar", "availability"] }).data == { inbox: NONE } AND (SELECT id FROM calendar_inbox) == [];
};

-- test: agenda et heures écrits ensemble, puis l'un sans l'autre ; une autre fiche est refusée
-- en tant que: marie
{
    LET $set = fn::calendar_inbox_settings_set({ calendar: "chantier", availability: fn::essai_hours("marie", "heures") });
    LET $read = fn::calendar_inbox_settings({ content: true }).data;
    LET $light = fn::calendar_inbox_settings({}).data;
    LET $other = fn::calendar_inbox_settings_set({ availability: fn::essai_hours("autre", "x") }).error.code;
    LET $cleared = fn::calendar_inbox_settings_set({ clear: ["availability"] });
    LET $kept = fn::calendar_inbox_settings({ content: true }).data;
    LET $row = (SELECT size, content, sealed_key, key_id FROM ONLY calendar_inbox:marie);
    LET $back = fn::calendar_inbox_settings_set({ clear: ["calendar"], availability: fn::essai_hours("marie", "encore") });
    LET $first = fn::calendar_inbox_settings({ content: true }).data;
    RETURN $set.data == { inbox: calendar_inbox:marie } AND $read == { inbox: calendar_inbox:marie, calendar: "chantier", availability: { content: <bytes> "heures", sealed_key: "enc:v2:cle-a:QUJD" } }
        AND $light.availability IS NONE AND $other == "CALENDAR_CHANGED" AND $cleared.ok AND $kept == { inbox: calendar_inbox:marie, calendar: "chantier", availability: NONE }
        AND $row == { size: NONE, content: NONE, sealed_key: NONE, key_id: NONE }
        AND $back.ok AND $first.calendar == "agenda" AND $first.availability.content == <bytes> "encore" AND fn::calendar_inbox_settings_set({ calendar: "chantier" }).ok;
};

-- test: les réglages de Marie n'existent pas pour Jean
-- en tant que: jean
{
    LET $seen = (SELECT id FROM calendar_inbox);
    LET $changed = (UPDATE calendar_inbox:marie SET default_calendar = NONE);
    LET $forged = (CREATE calendar_inbox CONTENT { tenant: auth_organization:alpha, identity: auth_identity:marie });
    RETURN $seen == [] AND $changed == [] AND $forged == [] AND fn::calendar_busy_availability({ availability: "calendar_inbox:marie" }).error.code == "CALENDAR_PERMISSION_DENIED";
};

-- test: les invitations arrivent dans l'agenda choisi ; une tâche, qu'il accepte aussi
{
    LET $marie = { identity: auth_identity:marie, tenant: auth_organization:alpha };
    RETURN fn::essai_open("VEVENT") == fn::essai_agenda("chantier") AND fn::essai_open("VTODO") == fn::essai_agenda("chantier")
        AND fn::calendar_inbox_default($marie, "VEVENT").id == fn::essai_agenda("chantier") AND fn::calendar_inbox_default({ identity: auth_identity:absent, tenant: $marie.tenant }, "VEVENT") == NONE;
};

-- test: l'hôte lit les heures d'un collègue ; retirées, plus rien
{
    LET $people = fn::calendar_busy_people({ person: { identity: "auth_identity:jean", tenant: "auth_organization:alpha" }, addresses: ["marie@lyxal.test", "jean@lyxal.test"] }).data.people;
    LET $marie = $people.find(|$one| $one.identity = auth_identity:marie);
    RETURN $marie.availability == calendar_inbox:marie AND $people.find(|$one| $one.identity = auth_identity:jean).availability IS NONE
        AND fn::calendar_busy_availability({ availability: <string> $marie.availability }).data == { inbox: calendar_inbox:marie, content: <bytes> "encore", sealed_key: "enc:v2:cle-a:QUJD" }
        AND fn::calendar_busy_availability({ availability: "calendar_inbox:absent" }).data == { inbox: NONE, content: NONE, sealed_key: NONE }
        AND fn::calendar_busy_availability({ availability: "calendar_object:x" }).error.code == "CALENDAR_INVALID_PARAMETERS";
};

-- test: heures rescellées avec les autres textes, page par page
{
    LET $base = { tenant: "auth_organization:alpha", key_id: "cle-a", retired_at: time::now() - 2h };
    LET $all = fn::calendar_key_reseal_list($base).data.items;
    LET $first = fn::calendar_key_reseal_list(object::extend($base, { limit: 1 })).data.items;
    LET $second = fn::calendar_key_reseal_list(object::extend($base, { limit: 1, after: <string> $first[0].record })).data.items;
    LET $rest = fn::calendar_key_reseal_list(object::extend($base, { after: <string> $second[0].record })).data.items;
    LET $done = fn::calendar_key_reseal({ record: "calendar_inbox:marie", expected: "enc:v2:cle-a:QUJD", sealed_key: "enc:v2:cle-b:QUJD" });
    LET $row = (SELECT key_id, content FROM ONLY calendar_inbox:marie);
    RETURN array::distinct($all.map(|$one| record::tb($one.record))) == ["calendar_inbox", "calendar_message", "calendar_object"] AND array::concat($first, $second, $rest) == $all
        AND $done.data.resealed AND $row == { key_id: "cle-b", content: <bytes> "encore" } AND fn::calendar_sealed_check("calendar_inbox:a").valid
        AND "calendar_inbox" NOT IN fn::calendar_key_reseal_list($base).data.items.map(|$one| record::tb($one.record));
};

-- test: agenda choisi supprimé : le premier le remplace
-- en tant que: marie
fn::calendar_collection_delete({ calendar: "chantier" }).ok AND fn::calendar_inbox_settings({}).data.calendar == "agenda";

-- test: les invitations y arrivent aussi, et la suppression finie efface le choix
{
    LET $open = fn::essai_open("VEVENT") == fn::essai_agenda("agenda");
    LET $still = (SELECT VALUE default_calendar FROM ONLY calendar_inbox:marie);
    FOR $step IN 1..=3 { fn::calendar_purge({ step: "deleting" }); };
    RETURN $open AND $still IS NOT NONE AND (SELECT VALUE default_calendar FROM ONLY calendar_inbox:marie) IS NONE AND record::exists(calendar_inbox:marie);
};

-- test: Marie choisit un autre agenda
-- en tant que: marie
fn::calendar_collection_create({ calendar: "cede" }).ok AND fn::calendar_inbox_settings_set({ calendar: "cede" }).ok AND fn::calendar_inbox_settings({}).data.calendar == "cede";

-- préparation: agenda choisi transféré à Jean, avec le droit de l'administrateur
{
    LET $given = fn::essai_agenda("cede");
    DELETE auth_member_of WHERE in = auth_identity:marie;
    LET $moved = fn::calendar_collection_transfer({ collection: <string> $given, identity: "auth_identity:jean" });
    IF !$moved.ok { THROW $moved.error.code; };
    LET $member = (RELATE ONLY auth_identity:marie->auth_member_of->auth_organization:alpha RETURN VALUE id);
    RELATE $member->auth_has_role->auth_role:agenda;
};

-- test: agenda choisi transféré : le choix ne désigne plus celui d'un autre
{
    LET $marie = { identity: auth_identity:marie, tenant: auth_organization:alpha };
    RETURN fn::calendar_inbox_default($marie, "VEVENT").id == fn::essai_agenda("agenda") AND fn::essai_open("VEVENT") == fn::essai_agenda("agenda");
};

-- test: personne partie, sans agenda : ses réglages datés, rendus si elle revient, effacés après le délai
{
    CREATE calendar_inbox:jean CONTENT { tenant: auth_organization:alpha, identity: auth_identity:jean };
    LET $step = |$after: any| fn::calendar_purge({ step: "settings", limit: 1, after: $after }).data;
    LET $quiet = fn::calendar_purge({ step: "settings" }).data;
    LET $member = (SELECT * FROM ONLY auth_member_of WHERE in = auth_identity:marie LIMIT 1);
    DELETE $member.id;
    DELETE calendar_collection WHERE owner = auth_identity:marie;
    LET $first = $step(NONE);
    LET $noted = $step(<string> $first.after);
    LET $dated = (SELECT VALUE departed_at FROM ONLY calendar_inbox:marie);
    LET $again = fn::calendar_purge({ step: "settings" }).data;
    RELATE auth_identity:marie->auth_member_of->auth_organization:alpha;
    LET $back = fn::calendar_purge({ step: "settings" }).data;
    LET $free = (SELECT VALUE departed_at FROM ONLY calendar_inbox:marie);
    DELETE auth_member_of WHERE in = auth_identity:marie;
    fn::calendar_purge({ step: "settings" });
    UPDATE calendar_inbox:marie SET departed_at = time::now() - 40d;
    LET $gone = fn::calendar_purge({ step: "settings" }).data;
    RETURN $quiet.done == 0 AND $first.more AND $first.done == 0 AND $noted.done == 1 AND $dated IS NOT NONE AND $again.done == 0
        AND $back.done == 1 AND $free IS NONE AND $gone.done == 1 AND !record::exists(calendar_inbox:marie) AND record::exists(calendar_inbox:jean)
        AND fn::calendar_purge({ step: "settings", after: "calendar_collection:x" }).error.code == "CALENDAR_INVALID_PARAMETERS";
};
