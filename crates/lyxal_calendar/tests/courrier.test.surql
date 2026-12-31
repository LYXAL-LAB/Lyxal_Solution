-- lyxal-test: assertions
-- Invitations envoyées par courrier : rangées avec l'événement, réservées avec leur langue, confiées à
-- lyxal_mail, échec noté une fois dans l'événement sans changer son Schedule-Tag, échec d'un message
-- dépassé ou d'un événement supprimé soldé, session de l'hôte seule, rescellement.
--
-- identité jean: { "id": "auth_session:jean", "pv": 1, "permissions": ["calendar.access"] }

-- préparation: organisation, Jean et son agenda, aides
{
    CREATE auth_organization:alpha CONTENT { slug: "alpha", name: "Alpha BTP", locale: "en" };
    CREATE auth_role:agenda CONTENT { tenant: auth_organization:alpha, scope: "organization", key: "agenda", name: "Agenda" };
    RELATE auth_role:agenda->auth_role_grants->auth_permission:⟨calendar.access⟩;
    CREATE auth_identity:jean CONTENT { schema: auth_identity_schema:default_v1, traits: { email: "jean@lyxal.test" } };
    LET $member = (RELATE ONLY auth_identity:jean->auth_member_of->auth_organization:alpha RETURN VALUE id);
    RELATE $member->auth_has_role->auth_role:agenda;
    CREATE auth_session:jean CONTENT { identity: auth_identity:jean, organization: auth_organization:alpha, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d };
    UPDATE auth_identity SET permissions_version = 1;
    DEFINE FUNCTION OVERWRITE fn::essai_person() -> object {
        RETURN { identity: "auth_identity:jean", tenant: "auth_organization:alpha" };
    };
    DEFINE FUNCTION OVERWRITE fn::essai_guest($name: string) -> string { RETURN crypto::blake3($name); };
    DEFINE FUNCTION OVERWRITE fn::essai_mail($guest: string, $method: string) -> object {
        RETURN { message: string::concat("calendar_message:", rand::string(20)), guest: fn::essai_guest($guest), method: $method, sender: "jean@lyxal.test", size: 90, content: <bytes> "courrier", sealed_key: "enc:v2:cle-a:QUJD" };
    };
    DEFINE FUNCTION OVERWRITE fn::essai_put($name: string, $object: string, $messages: array) -> object {
        RETURN fn::calendar_object_put({
            person: fn::essai_person(), calendar: "agenda", name: $name, object: $object, uid: $name, component: "VEVENT", size: 100,
            starts_at: d"2027-01-10T09:00:00Z", ends_at: d"2027-01-10T10:00:00Z", recurring: false, facts: { privacy: "public", instances: [], exact: false }, content: <bytes> "chiffre", sealed_key: "enc:v2:cle-a:QUJD",
            scheduling: true, messages: $messages
        });
    };
    DEFINE FUNCTION OVERWRITE fn::essai_claim() -> any {
        UPDATE calendar_message SET due_at = time::now() - 1s WHERE state = "pending";
        RETURN fn::calendar_message_claim({}).data[0];
    };
    -- Réservé puis confié à lyxal_mail
    DEFINE FUNCTION OVERWRITE fn::essai_sent() -> string {
        LET $taken = fn::essai_claim();
        LET $sent = fn::calendar_message_sent({ message: <string> $taken.message, lease: $taken.lease });
        IF !$sent.ok { THROW $sent.error.code; };
        RETURN <string> $taken.message;
    };
    DEFINE FUNCTION OVERWRITE fn::essai_write($open: object) -> object {
        RETURN {
            collection: <string> $open.collection, seq: $open.seq, answers: false, object: <string> $open.object, uid: "visite", component: "VEVENT", size: 111,
            starts_at: d"2027-01-10T09:00:00Z", ends_at: d"2027-01-10T10:00:00Z", recurring: false, facts: { privacy: "public", instances: [], exact: false }, content: <bytes> "note", sealed_key: "enc:v2:cle-a:QUJE"
        };
    };
};

-- test: Jean ouvre son agenda
-- en tant que: jean
fn::calendar_home_open({}).ok;

-- test: un destinataire par message, collègue ou invité, jamais les deux ni aucun
{
    LET $mail = fn::essai_mail("client", "REQUEST");
    LET $both = object::extend($mail, { recipient: "auth_identity:jean" });
    LET $none = object::remove($mail, "guest");
    LET $long = object::extend($mail, { guest: "client@ailleurs.test" });
    RETURN [$both, $none, $long].map(|$one| fn::essai_put("refus", "calendar_object:refus", [$one]).error.code) == ["CALENDAR_INVALID_PARAMETERS", "CALENDAR_INVALID_PARAMETERS", "CALENDAR_INVALID_PARAMETERS"]
        AND !record::exists(calendar_object:refus);
};

-- test: rangé avec l'événement, au nom du propriétaire de l'agenda ; réservé avec la langue de l'organisation
{
    LET $put = fn::essai_put("visite", "calendar_object:visite", [fn::essai_mail("client", "REQUEST")]);
    LET $row = (SELECT tenant, recipient, author, object, guest, state FROM ONLY calendar_message LIMIT 1);
    LET $taken = fn::essai_claim();
    RETURN $put.ok AND $row == { tenant: auth_organization:alpha, recipient: NONE, author: auth_identity:jean, object: calendar_object:visite, guest: fn::essai_guest("client"), state: "pending" }
        AND $taken.author == auth_identity:jean AND $taken.recipient IS NONE AND $taken.locale == "en" AND $taken.method == "REQUEST";
};

-- test: langue : celle de la personne d'abord, connue seulement
{
    LET $of = |$text: any| {
        UPDATE auth_identity:jean SET traits.locale = $text;
        RETURN fn::calendar_message_locale(auth_identity:jean, auth_organization:alpha);
    };
    LET $found = ["fr", "xx-inconnue"].map(|$one| $of($one));
    UPDATE auth_identity:jean SET traits.locale = NONE;
    RETURN $found == ["fr", "en"];
};

-- test: une personne ne peut ni ranger un courrier, ni en conclure un
-- en tant que: jean
{
    LET $id = "calendar_message:x";
    RETURN array::distinct([
        fn::essai_put("forge", "calendar_object:forge", [fn::essai_mail("client", "REQUEST")]), fn::calendar_message_sent({ message: $id, lease: "x" }),
        fn::calendar_message_outcome({ message: $id, status: "5.2", reason: "x" }), fn::calendar_status_open({}), fn::calendar_status_apply({ messages: [$id] })
    ].map(|$one| $one.error.code)) == ["CALENDAR_PERMISSION_DENIED"];
};

-- test: confié à lyxal_mail sous bail, une fois ; il n'est plus à reprendre et ne passe pas par la boîte d'arrivée
{
    LET $taken = fn::essai_claim();
    LET $id = <string> $taken.message;
    LET $foreign = fn::calendar_message_sent({ message: $id, lease: "autre" }).error.code;
    LET $sent = fn::calendar_message_sent({ message: $id, lease: $taken.lease });
    LET $again = fn::calendar_message_sent({ message: $id, lease: $taken.lease }).error.code;
    RETURN $foreign == "CALENDAR_MESSAGE_NOT_FOUND" AND $sent.data == { sent: true } AND $again == "CALENDAR_MESSAGE_NOT_FOUND"
        AND fn::essai_claim() == NONE AND fn::calendar_inbox_list({ person: fn::essai_person() }).data.items == [] AND fn::calendar_status_open({}).data == []
        AND (SELECT id FROM event_outbox WHERE event_type IN ["calendar.schedule.received", "calendar.schedule.failed"]) == [];
};

-- test: échec rapporté deux fois, noté une ; publié sans adresse ; l'événement garde son Schedule-Tag
{
    LET $id = <string> (SELECT VALUE id FROM ONLY calendar_message LIMIT 1);
    LET $params = { message: $id, status: "5.2", reason: "mail_failed" };
    LET $first = fn::calendar_message_outcome($params).data;
    LET $twice = fn::calendar_message_outcome($params).data;
    LET $published = (SELECT VALUE payload FROM event_outbox WHERE event_type = "calendar.schedule.failed");
    LET $open = fn::calendar_status_open({}).data;
    LET $read = (SELECT seq, schedule_seq FROM ONLY calendar_object:visite);
    LET $write = fn::essai_write($open[0]);
    LET $stale = fn::calendar_status_apply({ messages: [$id], write: object::extend($write, { seq: 999 }) }).error.code;
    LET $done = fn::calendar_status_apply({ messages: [$id], write: $write });
    LET $replay = fn::calendar_status_apply({ messages: [$id], write: $write }).error.code;
    LET $written = (SELECT seq, schedule_seq, size FROM ONLY calendar_object:visite);
    RETURN $first == { noted: true } AND $twice == { noted: false }
        AND $published == [{ message_id: $id, identity: "auth_identity:jean", tenant: "auth_organization:alpha", object_id: "calendar_object:visite", method: "REQUEST", status: "5.2" }]
        AND array::len($open) == 1 AND $open[0].content == <bytes> "chiffre" AND $open[0].messages == [{ message: type::record($id), guest: fn::essai_guest("client"), method: "REQUEST", status: "5.2" }]
        AND $stale == "CALENDAR_CHANGED" AND $done.data == { stored: true } AND $replay == "CALENDAR_CHANGED"
        AND $written.seq > $read.seq AND $written.schedule_seq == $read.schedule_seq AND $written.size == 111 AND fn::calendar_status_open({}).data == [];
};

-- test: une nouvelle invitation au même invité prend la place ; l'échec tardif de l'ancienne n'est plus noté
{
    fn::essai_put("visite", "calendar_object:visite", [fn::essai_mail("client", "REQUEST"), fn::essai_mail("voisin", "REQUEST")]);
    LET $old = fn::essai_sent();
    LET $guest = (SELECT VALUE guest FROM ONLY type::record($old));
    LET $name = IF $guest == fn::essai_guest("client") { "client" } ELSE { "voisin" };
    fn::essai_put("visite", "calendar_object:visite", [fn::essai_mail($name, "REQUEST")]);
    LET $noted = fn::calendar_message_outcome({ message: $old, status: "5.1", reason: "mail_expired" }).data.noted;
    RETURN $noted AND (SELECT state, object FROM ONLY type::record($old)) == { object: NONE, state: "refused" } AND fn::calendar_status_open({}).data == []
        AND array::len(SELECT id FROM calendar_message WHERE object = calendar_object:visite AND state = "pending") == 2;
};

-- test: abandon avant l'envoi : son code, 5.1 par défaut ; un essai de plus ne change rien
{
    LET $ends = |$extra: object| {
        LET $taken = fn::essai_claim();
        LET $failed = fn::calendar_message_fail(object::extend({ message: <string> $taken.message, lease: $taken.lease, reason: "MAIL_SENDER_FORBIDDEN", retry: false }, $extra));
        RETURN (SELECT VALUE [state, status] FROM ONLY $taken.message);
    };
    LET $again = $ends({ retry: true, status: "3.8" });
    LET $sender = $ends({ status: "3.8" });
    LET $rest = $ends({});
    RETURN $again == ["pending", NONE] AND array::sort([$sender, $rest]) == [["failed", "3.8"], ["failed", "5.1"]]
        AND array::len(fn::calendar_status_open({}).data[0].messages) == 2
        AND fn::calendar_message_fail({ message: "calendar_message:x", lease: "x", reason: "X", retry: true, status: "2.0" }).error.code == "CALENDAR_INVALID_PARAMETERS";
};

-- test: cinquante échecs impossibles à noter : chacun repoussé, le suivant n'attend pas derrière eux
{
    LET $copies = (SELECT * OMIT id FROM ONLY calendar_message WHERE state = "failed" LIMIT 1);
    LET $many = array::range(0, 50).map(|$n| type::record("calendar_message", string::concat("bloque", <string> $n)));
    FOR $id IN $many { CREATE $id CONTENT object::extend($copies, { due_at: time::now() - 1h, attempts: 0 }); };
    UPDATE calendar_message SET due_at = time::now() - 1m WHERE state = "failed" AND id NOT IN $many;
    LET $first = array::flatten(fn::calendar_status_open({}).data.messages).message;
    LET $next = array::flatten(fn::calendar_status_open({}).data.messages).message;
    LET $waiting = (SELECT attempts, due_at FROM ONLY calendar_message:bloque0);
    LET $none = fn::calendar_status_open({}).data;
    DELETE $many;
    RETURN array::len($first) == 50 AND array::complement($first, $many) == [] AND array::len($next) == 2 AND array::intersect($next, $many) == [] AND $none == []
        AND $waiting.attempts == 1 AND $waiting.due_at > time::now() + 5s AND $waiting.due_at < time::now() + 11s
        AND [0, 1, 2, 9, 10, 400].map(|$n| fn::calendar_retry_delay($n)) == [10s, 10s, 20s, 2560s, 1h, 1h];
};

-- test: événement supprimé avant que l'échec soit noté : messages soldés, son annulation part sans lui
{
    LET $gone = fn::calendar_object_delete({ person: fn::essai_person(), calendar: "agenda", name: "visite", messages: [fn::essai_mail("client", "CANCEL")] });
    UPDATE calendar_message SET due_at = time::now() - 1s WHERE state = "failed";
    LET $open = fn::calendar_status_open({}).data;
    LET $cancel = fn::essai_sent();
    LET $noted = fn::calendar_message_outcome({ message: $cancel, status: "5.2", reason: "mail_bounced" }).data.noted;
    RETURN $gone.ok AND $open == [] AND $noted AND (SELECT VALUE object FROM ONLY type::record($cancel)) IS NONE
        AND array::distinct(SELECT VALUE state FROM calendar_message) == ["refused"];
};

-- test: message d'un collègue ou inconnu : aucun sort d'envoi ; réunion illisible soldée sans écriture
{
    CREATE calendar_message:collegue CONTENT { tenant: auth_organization:alpha, recipient: auth_identity:jean, method: "REPLY", sender: "x@lyxal.test", size: 1, content: <bytes> "x", sealed_key: "enc:v2:cle-a:QUJD", lease: "bail" };
    LET $foreign = ["calendar_message:collegue", "calendar_message:absent"].map(|$one| fn::calendar_message_outcome({ message: $one, status: "5.2", reason: "x" }).data.noted);
    LET $sent = fn::calendar_message_sent({ message: "calendar_message:collegue", lease: "bail" }).error.code;
    DELETE calendar_message:collegue;
    fn::essai_put("casse", "calendar_object:casse", [fn::essai_mail("client", "REQUEST")]);
    LET $id = fn::essai_sent();
    fn::calendar_message_outcome({ message: $id, status: "5.2", reason: "mail_failed" });
    LET $quiet = fn::calendar_status_apply({ messages: [$id] });
    RETURN $foreign == [false, false] AND $sent == "CALENDAR_MESSAGE_NOT_FOUND" AND $quiet.data == { stored: false } AND (SELECT VALUE state FROM ONLY type::record($id)) == "refused";
};

-- test: aides internes : objet écrit par le worker, SCHEDULE-STATUS, abandon d'un message entre collègues
{
    LET $write = fn::essai_write({ collection: calendar_collection:a, seq: 1, object: calendar_object:a });
    CREATE calendar_message:collegue CONTENT { tenant: auth_organization:alpha, recipient: auth_identity:jean, method: "REPLY", sender: "x@lyxal.test", size: 1, content: <bytes> "x", sealed_key: "enc:v2:cle-a:QUJD" };
    fn::calendar_message_settle({ id: calendar_message:collegue }, "5.1", "unknown");
    RETURN fn::calendar_write_check($write).valid AND !fn::calendar_write_check(object::extend($write, { component: "VCARD" })).valid
        AND fn::calendar_status_check("3.8").valid AND !fn::calendar_status_check("1.2").valid
        AND (SELECT VALUE [state, status, reason] FROM ONLY calendar_message:collegue) == ["refused", NONE, "unknown"];
};
