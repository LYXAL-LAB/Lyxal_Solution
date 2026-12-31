-- lyxal-test: assertions
-- Contre-propositions : une par invité et par occurrence dans la boîte de l'organisateur, sans toucher à la
-- réunion ; refus et retrait ensemble ; retirées par une nouvelle date, une annulation ou une suppression.
--
-- identité jean: { "id": "auth_session:jean", "pv": 1, "permissions": ["calendar.access"] }
-- identité marie: { "id": "auth_session:marie", "pv": 1, "permissions": ["calendar.access"] }

-- préparation: organisation, Jean qui organise, Marie et Paul ses collègues, aides
{
    CREATE auth_organization:alpha CONTENT { slug: "alpha", name: "Alpha BTP" };
    CREATE auth_role:agenda CONTENT { tenant: auth_organization:alpha, scope: "organization", key: "agenda", name: "Agenda" };
    RELATE auth_role:agenda->auth_role_grants->auth_permission:⟨calendar.access⟩;
    FOR $name IN ["jean", "marie", "paul"] {
        LET $identity = type::record("auth_identity", $name);
        CREATE $identity CONTENT { schema: auth_identity_schema:default_v1, traits: { email: string::concat($name, "@lyxal.test") } };
        LET $member = (RELATE ONLY $identity->auth_member_of->auth_organization:alpha RETURN VALUE id);
        RELATE $member->auth_has_role->auth_role:agenda;
        DELETE auth_address WHERE identity = $identity;
        CREATE auth_address CONTENT { identity: $identity, channel: "email", value: string::concat($name, "@lyxal.test"), usage: "verification", verified_at: time::now() };
        CREATE type::record("auth_session", $name) CONTENT { identity: $identity, organization: auth_organization:alpha, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d };
    };
    UPDATE auth_identity SET permissions_version = 1;
    DEFINE FUNCTION OVERWRITE fn::essai_person($name: string) -> object {
        RETURN { identity: string::concat("auth_identity:", $name), tenant: "auth_organization:alpha" };
    };
    DEFINE FUNCTION OVERWRITE fn::essai_message($from: string, $to: string, $method: string) -> object {
        LET $base = { message: string::concat("calendar_message:", rand::string(20)), method: $method, sender: string::concat($from, "@lyxal.test"), size: 90, content: <bytes> "message", sealed_key: "enc:v2:cle-a:QUJD" };
        RETURN object::extend($base, IF $to = "dehors" { { guest: string::repeat("a", 64) } } ELSE { { recipient: string::concat("auth_identity:", $to) } });
    };
    DEFINE FUNCTION OVERWRITE fn::essai_put($name: string, $extra: object) -> object {
        RETURN fn::calendar_object_put(object::extend({
            person: fn::essai_person("jean"), calendar: "agenda", name: $name, object: string::concat("calendar_object:", $name), uid: $name, component: "VEVENT", size: 100,
            starts_at: d"2027-01-10T09:00:00Z", ends_at: d"2027-01-10T10:00:00Z", recurring: true, facts: { privacy: "public", instances: [], exact: false }, content: <bytes> "chiffre", sealed_key: "enc:v2:cle-a:QUJD"
        }, $extra));
    };
    -- Proposition de Marie ou Paul, mise en file, réservée et remise
    DEFINE FUNCTION OVERWRITE fn::essai_propose($from: string, $name: string, $instance: option<datetime>) -> any {
        LET $message = fn::essai_message($from, "jean", "COUNTER");
        CREATE ONLY type::record($message.message) CONTENT {
            tenant: auth_organization:alpha, recipient: auth_identity:jean, method: "COUNTER", sender: $message.sender, size: 90, content: $message.content, sealed_key: $message.sealed_key, lease: "bail"
        };
        LET $object = type::record("calendar_object", $name);
        RETURN fn::calendar_schedule_apply({ message: $message.message, lease: "bail", proposal: { object: <string> $object, seq: (SELECT VALUE seq FROM ONLY $object), instance: $instance } });
    };
    DEFINE FUNCTION OVERWRITE fn::essai_open($name: string) -> array {
        LET $object = type::record("calendar_object", $name);
        RETURN array::sort((SELECT VALUE [sender, instance] FROM calendar_message WHERE object = $object AND method = "COUNTER"));
    };
};

-- test: Jean ouvre son agenda
-- en tant que: jean
fn::calendar_home_open({}).ok;

-- test: Marie aussi
-- en tant que: marie
fn::calendar_home_open({}).ok;

-- test: remise dans la boîte de l'organisateur, la réunion reste telle quelle ; la dernière d'un invité remplace la précédente
{
    LET $put = fn::essai_put("chantier", { scheduling: true });
    LET $first = fn::essai_propose("marie", "chantier", NONE);
    LET $again = fn::essai_propose("marie", "chantier", NONE);
    LET $other = fn::essai_propose("paul", "chantier", NONE);
    LET $one = fn::essai_propose("marie", "chantier", d"2027-01-17T09:00:00Z");
    RETURN $put.ok AND $first.data == { stored: false } AND $again.ok AND $other.ok AND $one.ok
        AND fn::essai_open("chantier") == [["marie@lyxal.test", NONE], ["marie@lyxal.test", d"2027-01-17T09:00:00Z"], ["paul@lyxal.test", NONE]]
        AND (SELECT VALUE seq FROM ONLY calendar_object:chantier) == $put.data.seq;
};

-- test: l'organisateur les lit dans sa boîte d'arrivée
-- en tant que: jean
array::len(fn::calendar_inbox_list({}).data.items) == 3;

-- test: la réunion a changé depuis la lecture, est à un autre, ou le message n'est pas une contre-proposition
{
    CREATE calendar_message:essai CONTENT { tenant: auth_organization:alpha, recipient: auth_identity:marie, method: "COUNTER", sender: "paul@lyxal.test", size: 1, content: <bytes> "x", sealed_key: "enc:v2:cle-a:QUJD", lease: "bail" };
    LET $seq = (SELECT VALUE seq FROM ONLY calendar_object:chantier);
    LET $apply = |$at: int| fn::calendar_schedule_apply({ message: "calendar_message:essai", lease: "bail", proposal: { object: "calendar_object:chantier", seq: $at } }).error.code;
    LET $theirs = $apply($seq);
    CREATE calendar_message:sien CONTENT { tenant: auth_organization:alpha, recipient: auth_identity:jean, method: "REPLY", sender: "paul@lyxal.test", size: 1, content: <bytes> "x", sealed_key: "enc:v2:cle-a:QUJD", lease: "bail" };
    LET $stale = $apply($seq + 1);
    LET $reply = fn::calendar_schedule_apply({ message: "calendar_message:sien", lease: "bail", proposal: { object: "calendar_object:chantier", seq: $seq } }).error.code;
    DELETE [calendar_message:essai, calendar_message:sien];
    RETURN [$theirs, $stale, $reply] == ["CALENDAR_CHANGED", "CALENDAR_CHANGED", "CALENDAR_INVALID_PARAMETERS"];
};

-- test: réunion retrouvée par son UID, dans ses propres agendas seulement
{
    LET $found = fn::calendar_proposal_open({ person: fn::essai_person("jean"), uid: "chantier" }).data;
    LET $absent = fn::calendar_proposal_open({ person: fn::essai_person("jean"), uid: "autre" }).error.code;
    LET $theirs = fn::calendar_proposal_open({ person: fn::essai_person("marie"), uid: "chantier" }).error.code;
    RETURN $found.found.object == calendar_object:chantier AND $found.addresses == ["jean@lyxal.test"] AND $found.found.content == (<bytes> "chiffre")
        AND [$absent, $theirs] == ["CALENDAR_OBJECT_NOT_FOUND", "CALENDAR_OBJECT_NOT_FOUND"];
};

-- test: refus : le message part, la contre-proposition refusée est retirée, les autres restent, la réunion n'est pas écrite
{
    LET $seq = (SELECT VALUE seq FROM ONLY calendar_object:chantier);
    LET $ask = { person: fn::essai_person("jean"), object: "calendar_object:chantier", seq: $seq, message: fn::essai_message("jean", "marie", "DECLINECOUNTER"), declined: "marie@lyxal.test" };
    LET $stale = fn::calendar_proposal_send(object::extend($ask, { seq: $seq + 1 })).error.code;
    LET $known = array::len(fn::essai_open("chantier"));
    LET $sent = fn::calendar_proposal_send($ask);
    LET $row = (SELECT recipient, sender, state, object FROM ONLY type::record($ask.message.message));
    RETURN $stale == "CALENDAR_CHANGED" AND $known == 3 AND $sent.data == { queued: true }
        AND $row == { recipient: auth_identity:marie, sender: "jean@lyxal.test", state: "pending", object: NONE }
        AND fn::essai_open("chantier") == [["marie@lyxal.test", d"2027-01-17T09:00:00Z"], ["paul@lyxal.test", NONE]]
        AND (SELECT VALUE seq FROM ONLY calendar_object:chantier) == $seq
        AND (SELECT VALUE sent FROM ONLY fn::calendar_message_day(auth_identity:jean)) == 1;
};

-- test: contre-proposition par courrier : liée à la réunion, où un échec sera noté
{
    LET $seq = (SELECT VALUE seq FROM ONLY calendar_object:chantier);
    LET $message = fn::essai_message("jean", "dehors", "COUNTER");
    LET $sent = fn::calendar_proposal_send({ person: fn::essai_person("jean"), object: "calendar_object:chantier", seq: $seq, message: $message });
    LET $row = (SELECT author, object, recipient FROM ONLY type::record($message.message));
    DELETE type::record($message.message);
    RETURN $sent.ok AND $row == { author: auth_identity:jean, object: calendar_object:chantier, recipient: NONE };
};

-- test: méthode, personne et réunion contrôlées
{
    LET $seq = (SELECT VALUE seq FROM ONLY calendar_object:chantier);
    LET $ask = { person: fn::essai_person("jean"), object: "calendar_object:chantier", seq: $seq, message: fn::essai_message("jean", "marie", "COUNTER") };
    LET $try = |$extra: object| fn::calendar_proposal_send(object::extend($ask, $extra)).error.code;
    RETURN [
        $try({ declined: "marie@lyxal.test" }), $try({ message: fn::essai_message("jean", "marie", "REQUEST") }), $try({ person: fn::essai_person("marie") }), $try({ object: "calendar_object:rien" })
    ] == ["CALENDAR_INVALID_PARAMETERS", "CALENDAR_INVALID_PARAMETERS", "CALENDAR_OBJECT_NOT_FOUND", "CALENDAR_OBJECT_NOT_FOUND"];
};

-- test: session de l'hôte seule
-- en tant que: marie
[
    fn::calendar_proposal_open({ person: fn::essai_person("jean"), uid: "chantier" }).error.code,
    fn::calendar_proposal_send({ person: fn::essai_person("jean"), object: "calendar_object:chantier", seq: 1, message: fn::essai_message("jean", "marie", "COUNTER") }).error.code
] == ["CALENDAR_PERMISSION_DENIED", "CALENDAR_PERMISSION_DENIED"];

-- test: au plus 1 000 messages par jour
{
    UPDATE calendar_message_day SET sent = 1000 WHERE id = fn::calendar_message_day(auth_identity:jean);
    LET $seq = (SELECT VALUE seq FROM ONLY calendar_object:chantier);
    LET $over = fn::calendar_proposal_send({ person: fn::essai_person("jean"), object: "calendar_object:chantier", seq: $seq, message: fn::essai_message("jean", "marie", "DECLINECOUNTER"), declined: "paul@lyxal.test" });
    UPDATE calendar_message_day SET sent = 0;
    RETURN $over.error.code == "CALENDAR_MESSAGE_LIMIT" AND array::len(fn::essai_open("chantier")) == 2;
};

-- test: nouvelle date : les propositions des invités prévenus sont retirées ; un autre changement les garde
{
    LET $kept = fn::essai_put("chantier", { scheduling: true });
    LET $known = array::len(fn::essai_open("chantier"));
    LET $moved = fn::essai_put("chantier", { scheduling: true, settles: [{ senders: ["paul@lyxal.test"] }] });
    RETURN $kept.ok AND $known == 2 AND $moved.ok AND fn::essai_open("chantier") == [["marie@lyxal.test", d"2027-01-17T09:00:00Z"]];
};

-- test: une date changée : les propositions pour elle seule sont retirées ; la réunion entière : toutes celles des invités prévenus
{
    LET $dates = [NONE, d"2027-01-17T09:00:00Z", d"2027-01-24T09:00:00Z"];
    LET $made = array::flatten(["marie", "paul"].map(|$from| $dates.map(|$at| fn::essai_propose($from, "chantier", $at).ok)));
    LET $both = ["marie@lyxal.test", "paul@lyxal.test"];
    LET $one = fn::essai_put("chantier", { scheduling: true, settles: [{ senders: $both, instances: [d"2027-01-17T09:00:00Z"] }] });
    LET $left = fn::essai_open("chantier");
    LET $all = fn::essai_put("chantier", { scheduling: true, settles: [{ senders: ["marie@lyxal.test"], instances: [d"2027-01-24T09:00:00Z"] }, { senders: ["paul@lyxal.test"] }] });
    RETURN array::all($made) AND $one.ok AND $all.ok
        AND $left == [["marie@lyxal.test", NONE], ["marie@lyxal.test", d"2027-01-24T09:00:00Z"], ["paul@lyxal.test", NONE], ["paul@lyxal.test", d"2027-01-24T09:00:00Z"]]
        AND fn::essai_open("chantier") == [["marie@lyxal.test", NONE]];
};

-- test: réunion supprimée : plus aucune
{
    LET $gone = fn::calendar_object_delete({ person: fn::essai_person("jean"), calendar: "agenda", name: "chantier" });
    RETURN $gone.ok AND (SELECT VALUE id FROM calendar_message WHERE method = "COUNTER") == [];
};

-- test: contrôles internes, et retrait de toutes
{
    fn::essai_put("autre", { scheduling: true });
    LET $made = fn::essai_propose("paul", "autre", NONE);
    LET $other = fn::calendar_uid_open({ identity: auth_identity:jean, tenant: auth_organization:alpha }, "autre");
    fn::calendar_proposals_close(calendar_object:autre, NONE, NONE);
    RETURN $made.ok AND $other.found.object == calendar_object:autre AND fn::essai_open("autre") == []
        AND fn::calendar_uid_open({ identity: auth_identity:jean, tenant: auth_organization:alpha }, "rien") == NONE
        AND fn::calendar_proposal_check({ object: "calendar_object:x", seq: 1 }).valid AND !fn::calendar_proposal_check({ object: "calendar_object:x" }).valid
        AND fn::calendar_settle_check({ senders: ["a@lyxal.test"], instances: [d"2027-01-17T09:00:00Z"] }).valid AND fn::calendar_settle_check({ senders: ["a@lyxal.test"] }).valid
        AND !fn::calendar_settle_check({ senders: [] }).valid AND !fn::calendar_settle_check({ senders: ["a@lyxal.test"], instances: ["demain"] }).valid
        AND !fn::calendar_settle_check("a@lyxal.test").valid;
};
