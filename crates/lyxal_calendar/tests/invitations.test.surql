-- lyxal-test: assertions
-- Invitations entre collègues : adresses d'une personne, messages écrits avec l'événement ou pas du tout,
-- session système seule, bail, agenda du destinataire, conclusion en une transaction, reprises, boîte
-- d'arrivée, rescellement, purge.
--
-- identité jean: { "id": "auth_session:jean", "pv": 1, "permissions": ["calendar.access"] }
-- identité marie: { "id": "auth_session:marie", "pv": 1, "permissions": ["calendar.access"] }

-- préparation: organisations, personnes, droit d'avoir un agenda, adresses, courrier de Marie, aides
{
    CREATE auth_organization:alpha CONTENT { slug: "alpha", name: "Alpha BTP" };
    CREATE auth_organization:beta CONTENT { slug: "beta", name: "Beta Bois" };
    CREATE auth_role:agenda CONTENT { tenant: auth_organization:alpha, scope: "organization", key: "agenda", name: "Agenda" };
    RELATE auth_role:agenda->auth_role_grants->auth_permission:⟨calendar.access⟩;
    FOR $person IN [["jean", "alpha"], ["marie", "alpha"], ["paul", "alpha"], ["sans", "alpha"], ["autre", "beta"]] {
        LET $identity = type::record("auth_identity", $person[0]);
        LET $organization = type::record("auth_organization", $person[1]);
        CREATE $identity CONTENT { schema: auth_identity_schema:default_v1, traits: { email: string::concat($person[0], "@lyxal.test") } };
        LET $member = (RELATE ONLY $identity->auth_member_of->$organization RETURN VALUE id);
        IF $person[0] IN ["jean", "marie", "paul"] { RELATE $member->auth_has_role->auth_role:agenda; };
        DELETE auth_address WHERE identity = $identity;
        CREATE auth_address CONTENT { identity: $identity, channel: "email", value: string::concat($person[0], "@lyxal.test"), usage: "verification", verified_at: time::now() };
        CREATE type::record("auth_session", $person[0]) CONTENT { identity: $identity, organization: $organization, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d };
    };
    UPDATE auth_identity SET permissions_version = 1;
    CREATE auth_organization_domain:alpha CONTENT { organization: auth_organization:alpha, domain: "alpha.test", state: "verified", challenge_hash: "af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262" };
    LET $domain = fn::mail_domain_create({ auth_domain: "auth_organization_domain:alpha" });
    DEFINE FUNCTION OVERWRITE fn::essai_person($name: string) -> object {
        RETURN { identity: string::concat("auth_identity:", $name), tenant: "auth_organization:alpha" };
    };
    DEFINE FUNCTION OVERWRITE fn::essai_message($to: string, $method: string) -> object {
        RETURN { message: string::concat("calendar_message:", rand::string(20)), recipient: string::concat("auth_identity:", $to), method: $method, sender: "jean@lyxal.test", size: 90, content: <bytes> "message", sealed_key: "enc:v2:cle-a:QUJD" };
    };
    DEFINE FUNCTION OVERWRITE fn::essai_object($uid: string) -> object {
        RETURN {
            object: string::concat("calendar_object:", rand::string(20)), uid: $uid, component: "VEVENT", size: 100,
            starts_at: d"2027-01-10T09:00:00Z", ends_at: d"2027-01-10T10:00:00Z", recurring: false, facts: { privacy: "public", instances: [], exact: [] }, content: <bytes> "chiffre", sealed_key: "enc:v2:cle-a:QUJD"
        };
    };
    DEFINE FUNCTION OVERWRITE fn::essai_put($calendar: string, $name: string, $extra: object) -> object {
        RETURN fn::calendar_object_put(object::extend(object::extend(fn::essai_object($name), { calendar: $calendar, name: $name }), $extra));
    };
    -- Seul message en attente, réservé
    DEFINE FUNCTION OVERWRITE fn::essai_claim() -> any {
        UPDATE calendar_message SET due_at = time::now() - 1s WHERE state = "pending";
        RETURN fn::calendar_message_claim({}).data[0];
    };
    DEFINE FUNCTION OVERWRITE fn::essai_count() -> array {
        RETURN [(SELECT count() FROM calendar_object GROUP ALL)[0].count ?? 0, (SELECT count() FROM calendar_message GROUP ALL)[0].count ?? 0];
    };
};

-- test: Jean et Marie ouvrent leurs agendas, Marie en a deux
-- en tant que: jean
fn::calendar_home_open({}).ok AND fn::calendar_collection_create({ calendar: "inbox" }).error.code == "CALENDAR_KEY_EXISTS" AND fn::calendar_collection_create({ calendar: "outbox" }).error.code == "CALENDAR_KEY_EXISTS";

-- test: second agenda de Marie
-- en tant que: marie
fn::calendar_home_open({}).ok AND fn::calendar_collection_create({ calendar: "perso" }).ok;

-- test: adresses de qui possède l'agenda, courrier d'abord ; rien pour une personne qui n'est pas membre
{
    LET $domain = (SELECT VALUE id FROM ONLY mail_domain WHERE name = "alpha.test" LIMIT 1);
    LET $made = fn::mail_account_create({ identity: "auth_identity:marie", domain: <string> $domain, local_part: "marie" });
    LET $marie = fn::calendar_schedule_context({ person: fn::essai_person("marie"), calendar: "agenda" }).data;
    LET $own = fn::calendar_schedule_context({ person: fn::essai_person("jean") }).data;
    RETURN $made.ok AND $marie == { addresses: ["marie@alpha.test", "marie@lyxal.test"], timezone: NONE, level: "owner" } AND $own.addresses == ["jean@lyxal.test"]
        AND fn::calendar_schedule_context({ person: fn::essai_person("autre") }).data.addresses == []
        AND fn::calendar_schedule_context({ person: fn::essai_person("jean"), calendar: "rien" }).error.code == "CALENDAR_NOT_FOUND";
};

-- test: colègues trouvés par une adresse de courrier ou d'identité ; sans agenda, ailleurs ou inconnu : omis
fn::calendar_schedule_people({ tenant: "auth_organization:alpha", addresses: ["Marie@alpha.test", "paul@lyxal.test", "sans@lyxal.test", "autre@lyxal.test", "client@ailleurs.test"] }).data
    == [{ address: "Marie@alpha.test", identity: auth_identity:marie }, { address: "paul@lyxal.test", identity: auth_identity:paul }];

-- test: une personne n'emprunte ni le nom d'une autre, ni la file des messages
-- en tant que: jean
{
    LET $direct = (CREATE calendar_message CONTENT { tenant: auth_organization:alpha, recipient: auth_identity:marie, method: "REQUEST", sender: "jean@lyxal.test", size: 1, content: <bytes> "x", sealed_key: "enc:v2:cle-a:QUJD" });
    LET $refused = [
        fn::essai_put("agenda", "forge", { messages: [fn::essai_message("marie", "REQUEST")] }), fn::essai_put("agenda", "forge", { person: fn::essai_person("marie") }),
        fn::calendar_schedule_context({ person: fn::essai_person("marie") }), fn::calendar_schedule_people({ tenant: "auth_organization:alpha", addresses: ["marie@lyxal.test"] }),
        fn::calendar_message_claim({}), fn::calendar_schedule_open({ message: "calendar_message:x", uid: "x", component: "VEVENT" }),
        fn::calendar_schedule_apply({ message: "calendar_message:x", lease: "x" }), fn::calendar_message_fail({ message: "calendar_message:x", lease: "x", reason: "X", retry: true })
    ].map(|$one| $one.error.code);
    RETURN $direct == [] AND array::distinct($refused) == ["CALENDAR_PERMISSION_DENIED"] AND fn::calendar_object_list({ calendar: "agenda" }).data.items == [];
};

-- test: l'événement et ses messages, ou rien
{
    LET $person = fn::essai_person("jean");
    LET $refused = fn::essai_put("agenda", "chantier", { person: $person, messages: [fn::essai_message("marie", "REQUEST")], expected: [{ calendar: "agenda", absent: false, seq: 99999 }] });
    LET $nothing = fn::essai_count();
    LET $put = fn::essai_put("agenda", "chantier", { person: $person, scheduling: true, messages: [fn::essai_message("marie", "REQUEST")] });
    LET $row = (SELECT * FROM ONLY calendar_message LIMIT 1);
    RETURN !$refused.ok AND $nothing == [0, 0] AND $put.ok AND fn::essai_count() == [1, 1]
        AND $row.{ tenant, recipient, method, state, attempts } == { tenant: auth_organization:alpha, recipient: auth_identity:marie, method: "REQUEST", state: "pending", attempts: 0 };
};

-- test: une réunion n'est que dans un agenda de son propriétaire
{
    LET $person = fn::essai_person("marie");
    fn::essai_put("agenda", "unique", { person: $person, scheduling: true });
    LET $twice = fn::essai_put("perso", "unique", { person: $person, scheduling: true }).error;
    LET $plain = fn::essai_put("perso", "unique", { person: $person });
    fn::calendar_object_delete({ person: $person, calendar: "agenda", name: "unique" });
    fn::calendar_object_delete({ person: $person, calendar: "perso", name: "unique" });
    RETURN $twice.code == "CALENDAR_SCHEDULE_CONFLICT" AND $twice.details == { calendar: "agenda", name: "unique" } AND $plain.ok;
};

-- test: message invisible tant qu'il n'est pas appliqué
-- en tant que: marie
fn::calendar_inbox_list({}).data == { items: [], more: false } AND (SELECT id FROM calendar_message) == [];

-- test: réservé une fois ; le bail perdu ne conclut plus ; le recul est noté
{
    LET $first = fn::calendar_message_claim({}).data;
    LET $again = fn::calendar_message_claim({}).data;
    LET $id = <string> $first[0].message;
    LET $foreign = fn::calendar_schedule_apply({ message: $id, lease: "autre" }).error.code;
    LET $foreign_fail = fn::calendar_message_fail({ message: $id, lease: "autre", reason: "X", retry: true }).error.code;
    LET $failed = fn::calendar_message_fail({ message: $id, lease: $first[0].lease, reason: "CALENDAR_DATABASE_ERROR", retry: true });
    LET $row = (SELECT * FROM ONLY $first[0].message);
    RETURN array::len($first) == 1 AND $first[0].content == <bytes> "message" AND $first[0].sender == "jean@lyxal.test" AND $again == []
        AND $foreign == "CALENDAR_MESSAGE_NOT_FOUND" AND $foreign_fail == "CALENDAR_MESSAGE_NOT_FOUND" AND $failed.data.retry
        AND $row.state == "pending" AND $row.reason == "CALENDAR_DATABASE_ERROR" AND $row.due_at > time::now() + 5s AND $row.due_at < time::now() + 11s;
};

-- test: appliqué dans le premier agenda de Marie, avec la remise ; un autre écrivain passe avant : relire
{
    LET $taken = fn::essai_claim();
    LET $id = <string> $taken.message;
    LET $open = fn::calendar_schedule_open({ message: $id, uid: "chantier", component: "VEVENT" }).data;
    LET $first = (SELECT VALUE collection FROM ONLY calendar_view WHERE identity = auth_identity:marie AND key = "agenda" LIMIT 1);
    LET $write = object::extend(fn::essai_object("chantier"), { collection: <string> $open.collection });
    LET $jean = (SELECT VALUE collection FROM ONLY calendar_view WHERE identity = auth_identity:jean AND key = "agenda" LIMIT 1);
    LET $changed = [object::extend($write, { seq: 1 }), object::extend($write, { collection: <string> $jean })].map(|$one| fn::calendar_schedule_apply({ message: $id, lease: $taken.lease, write: $one }).error.code);
    LET $done = fn::calendar_schedule_apply({ message: $id, lease: $taken.lease, write: $write });
    LET $replay = fn::calendar_schedule_apply({ message: $id, lease: $taken.lease, write: $write }).error.code;
    LET $name = (SELECT VALUE name FROM ONLY type::record($write.object));
    RETURN $open.addresses == ["marie@alpha.test", "marie@lyxal.test"] AND $open.collection == $first AND $open.found == NONE
        AND $changed == ["CALENDAR_CHANGED", "CALENDAR_CHANGED"] AND $done.data == { stored: true } AND $replay == "CALENDAR_MESSAGE_NOT_FOUND"
        AND $name == string::concat(<string> record::id(type::record($write.object)), ".ics")
        AND (SELECT VALUE payload FROM event_outbox WHERE event_type = "calendar.schedule.received") == [{ message_id: $id, identity: "auth_identity:marie", tenant: "auth_organization:alpha", method: "REQUEST" }];
};

-- test: un changement retrouve l'objet, même rangé dans un autre agenda
{
    LET $person = fn::essai_person("marie");
    LET $name = fn::calendar_object_list({ person: $person, calendar: "agenda" }).data.items[0].name;
    LET $collection = (SELECT VALUE collection FROM ONLY calendar_view WHERE identity = auth_identity:marie AND key = "perso" LIMIT 1);
    LET $object = (SELECT VALUE id FROM ONLY calendar_object WHERE name = $name LIMIT 1);
    -- Rangé par Marie dans son second agenda
    LET $gone = fn::calendar_object_delete({ person: $person, calendar: "agenda", name: $name });
    fn::essai_put("perso", $name, { person: $person, uid: "chantier" });
    fn::essai_put("agenda", "chantier", { person: fn::essai_person("jean"), object: <string> (SELECT VALUE id FROM ONLY calendar_object WHERE name = "chantier" LIMIT 1), messages: [fn::essai_message("marie", "REQUEST")] });
    LET $taken = fn::essai_claim();
    LET $open = fn::calendar_schedule_open({ message: <string> $taken.message, uid: "chantier", component: "VEVENT" }).data;
    LET $write = object::extend(fn::essai_object("chantier"), { collection: <string> $open.collection, object: <string> $open.found.object, seq: $open.found.seq, size: 222 });
    LET $done = fn::calendar_schedule_apply({ message: <string> $taken.message, lease: $taken.lease, write: $write });
    LET $row = (SELECT name, size, collection FROM ONLY $open.found.object);
    RETURN $gone.data.object == $object AND $open.collection == $collection AND $open.found.content == <bytes> "chiffre" AND $open.found.sealed_key == "enc:v2:cle-a:QUJD"
        AND $done.ok AND $row == { name: $name, size: 222, collection: $collection };
};

-- test: une réponse ou une annulation n'ouvre pas d'agenda, une invitation si
{
    fn::calendar_object_delete({ person: fn::essai_person("jean"), calendar: "agenda", name: "chantier", messages: [fn::essai_message("paul", "CANCEL")] });
    LET $cancel = fn::essai_claim();
    LET $closed = fn::calendar_schedule_open({ message: <string> $cancel.message, uid: "chantier", component: "VEVENT" }).data;
    LET $quiet = fn::calendar_schedule_apply({ message: <string> $cancel.message, lease: $cancel.lease });
    fn::essai_put("agenda", "accueil", { person: fn::essai_person("jean"), messages: [fn::essai_message("paul", "REQUEST")] });
    LET $request = fn::essai_claim();
    LET $opened = fn::calendar_schedule_open({ message: <string> $request.message, uid: "accueil", component: "VEVENT" }).data;
    LET $second = fn::calendar_schedule_open({ message: <string> $request.message, uid: "accueil", component: "VEVENT" }).data;
    LET $dead = fn::calendar_message_fail({ message: <string> $request.message, lease: $request.lease, reason: "NOT_ADDRESSED", retry: false });
    RETURN $closed.collection == NONE AND $quiet.data == { stored: false } AND $opened.collection IS NOT NONE AND $second.collection == $opened.collection
        AND !$dead.data.retry AND (SELECT state, reason FROM ONLY $request.message) == { state: "refused", reason: "NOT_ADDRESSED" };
};

-- test: abandon au douzième essai
{
    fn::essai_put("agenda", "panne", { person: fn::essai_person("jean"), messages: [fn::essai_message("paul", "REQUEST")] });
    UPDATE calendar_message SET attempts = 10 WHERE state = "pending";
    LET $eleventh = fn::essai_claim();
    LET $again = fn::calendar_message_fail({ message: <string> $eleventh.message, lease: $eleventh.lease, reason: "PANNE", retry: true }).data.retry;
    LET $last = fn::essai_claim();
    RETURN $again AND !fn::calendar_message_fail({ message: <string> $last.message, lease: $last.lease, reason: "PANNE", retry: true }).data.retry;
};

-- test: Marie lit sa boîte d'arrivée et y efface un message ; celui de Paul lui est inconnu
-- en tant que: marie
{
    LET $box = fn::calendar_inbox_list({}).data.items;
    LET $page = fn::calendar_inbox_list({ limit: 1 }).data;
    LET $next = fn::calendar_inbox_list({ after: $page.items[0].name }).data;
    LET $read = fn::calendar_inbox_get({ names: [$box[1].name, "absent.ics", "sans-suffixe", ".ics"], max_bytes: 1048576 }).data;
    LET $sizes = fn::calendar_inbox_get({ names: [$box[1].name] }).data[0];
    LET $removed = fn::calendar_inbox_delete({ name: $box[0].name });
    RETURN array::len($box) == 2 AND $box.method == ["REQUEST", "REQUEST"] AND $page.more AND $next == { items: [$box[1]], more: false }
        AND $read.{ name, content } == [{ name: $box[1].name, content: <bytes> "message" }]
        AND $sizes.size == $box[1].size AND $sizes.content IS NONE AND $sizes.sealed_key IS NONE
        AND $removed.ok AND fn::calendar_inbox_delete({ name: $box[0].name }).error.code == "CALENDAR_MESSAGE_NOT_FOUND"
        AND array::len(SELECT id FROM calendar_message) == 1;
};

-- test: boîte de Paul par l'hôte, refusée à Marie ; les messages refusés n'y sont pas
fn::calendar_inbox_list({ person: fn::essai_person("paul") }).data.items.method == ["CANCEL"];

-- test: boîte de Paul, demandée par Marie
-- en tant que: marie
fn::calendar_inbox_list({ person: fn::essai_person("paul") }).error.code == "CALENDAR_PERMISSION_DENIED"
    AND fn::calendar_inbox_get({ names: [], person: fn::essai_person("paul") }).error.code == "CALENDAR_PERMISSION_DENIED";

-- test: 200 destinataires au plus par écriture, 1 000 messages par personne et par jour
{
    LET $person = fn::essai_person("jean");
    LET $many = |$count: int| array::range(0, $count).map(|$n| fn::essai_message("marie", "REQUEST"));
    LET $wide = fn::essai_put("agenda", "large", { person: $person, messages: $many(201) });
    -- Les messages effacés par leurs destinataires restent comptés
    LET $day = fn::calendar_message_day(auth_identity:jean);
    LET $noted = (SELECT VALUE sent FROM ONLY $day);
    UPDATE $day SET sent = 998;
    LET $counted = fn::essai_count();
    LET $limit = fn::essai_put("agenda", "large", { person: $person, messages: $many(3) });
    LET $gone = fn::calendar_object_delete({ person: $person, calendar: "agenda", name: "accueil", messages: $many(3) });
    RETURN $noted > (SELECT id FROM calendar_message WHERE sender = "jean@lyxal.test").len() AND $wide.error.code == "CALENDAR_INVALID_PARAMETERS" AND $limit.error.code == "CALENDAR_MESSAGE_LIMIT" AND $gone.error.code == "CALENDAR_MESSAGE_LIMIT"
        AND fn::essai_count() == $counted AND fn::essai_put("agenda", "large", { person: $person }).ok;
};

-- test: messages et objets rescellés après une rotation, page par page
{
    LET $base = { tenant: "auth_organization:alpha", key_id: "cle-a", retired_at: time::now() - 2h };
    LET $all = fn::calendar_key_reseal_list($base).data.items;
    LET $first = fn::calendar_key_reseal_list(object::extend($base, { limit: 3 })).data.items;
    LET $rest = fn::calendar_key_reseal_list(object::extend($base, { after: <string> array::last($first).record })).data.items;
    LET $from_objects = fn::calendar_key_reseal_list(object::extend($base, { after: <string> array::last($all).record })).data.items;
    FOR $one IN $all { fn::calendar_key_reseal({ record: <string> $one.record, expected: $one.sealed_key, sealed_key: "enc:v2:cle-c:QUJD" }); };
    LET $tables = array::distinct($all.map(|$one| record::tb($one.record)));
    RETURN $tables == ["calendar_message", "calendar_object"] AND array::concat($first, $rest) == $all AND $from_objects == []
        AND fn::calendar_key_reseal_list($base).data.items == [] AND array::len(fn::calendar_key_reseal_list(object::extend($base, { key_id: "cle-c" })).data.items) == array::len($all);
};

-- test: invitations effacées après 30 jours, par étapes
{
    LET $none = fn::calendar_purge({ step: "messages" }).data;
    CREATE calendar_message_day:vieux CONTENT { origin: auth_identity:paul, sent: 1, created_at: time::now() - 31d };
    CREATE calendar_message:vieux CONTENT { tenant: auth_organization:alpha, recipient: auth_identity:paul, method: "REPLY", sender: "x@lyxal.test", size: 1, content: <bytes> "x", sealed_key: "enc:v2:cle-b:QUJD", created_at: time::now() - 31d };
    LET $done = fn::calendar_purge({ step: "messages" }).data;
    RETURN $none == { done: 0, after: NONE, more: false } AND $done.done == 1 AND !record::exists(calendar_message:vieux) AND !record::exists(calendar_message_day:vieux);
};

-- test: aides internes : contrôles, écriture d'un objet, file des messages, objet d'un autre agenda
{
    LET $paul = { identity: auth_identity:paul, tenant: auth_organization:alpha };
    LET $home = (SELECT * FROM ONLY calendar_collection WHERE owner = auth_identity:paul LIMIT 1);
    LET $draft = fn::essai_object("interne");
    LET $stored = fn::calendar_object_store($home, NONE, object::extend($draft, { object: type::record($draft.object), name: "interne.ics" }));
    LET $refused = fn::calendar_object_store($home, NONE, object::extend(fn::essai_object("autre"), { object: calendar_object:absent, name: "autre.ics" }));
    LET $checked = fn::calendar_message_check(fn::essai_message("paul", "REPLY"));
    fn::calendar_messages_insert($paul, [$checked.value], calendar_object:absent, NONE);
    RETURN $stored.seq == $home.seq + 1 AND $refused.code == "CALENDAR_CHANGED"
        AND $checked.valid AND !fn::calendar_message_check(object::extend(fn::essai_message("paul", "REPLY"), { method: "PUBLISH" })).valid
        AND (SELECT recipient, method FROM ONLY $checked.value.message) == { method: "REPLY", recipient: auth_identity:paul }
        AND fn::calendar_uid_elsewhere({ id: NONE, owner: $paul.identity, tenant: $paul.tenant }, "interne").name == "interne.ics" AND fn::calendar_uid_elsewhere($home, "interne") == NONE
        AND fn::calendar_messages_refusal($paul, []) IS NONE AND fn::calendar_messages_refusal($paul, [$checked.value]) IS NONE
        AND fn::calendar_addresses($paul) == ["paul@lyxal.test"] AND fn::calendar_addresses({ identity: auth_identity:autre, tenant: auth_organization:alpha }) == []
        AND fn::calendar_person_check(fn::essai_person("paul")).value == $paul AND !fn::calendar_person_check({ identity: "auth_identity:paul" }).valid
        AND fn::calendar_sealed_check("calendar_message:a").valid AND fn::calendar_sealed_check("calendar_object:a").valid AND !fn::calendar_sealed_check("calendar_body:a").valid
        AND fn::calendar_inbox_record("a.ics") == calendar_message:a;
};
