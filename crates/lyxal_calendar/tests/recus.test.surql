-- lyxal-test: assertions
-- Invitations reçues par courrier : qui est connu, ce qui entre dans la file, une seule fois, en quelle
-- quantité ; ce que la remise en rejuge ; session de l'hôte seule.
--
-- identité jean: { "id": "auth_session:jean", "pv": 1, "permissions": ["calendar.access", "contacts.access"] }

-- préparation: organisations, Jean, Marie sa collègue, Paul sans agenda, leurs comptes, un carnet de Jean, aides
{
    FOR $one IN [["alpha", "alpha.test"], ["beta", "beta.test"]] {
        LET $tenant = type::record("auth_organization", $one[0]);
        CREATE $tenant CONTENT { slug: $one[0], name: $one[0] };
        CREATE type::record("auth_organization_domain", $one[0]) CONTENT { organization: $tenant, domain: $one[1], state: "verified", challenge_hash: "af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262" };
    };
    LET $domain = <string> fn::mail_domain_create({ auth_domain: "auth_organization_domain:alpha" }).data.id;
    CREATE auth_role:agenda CONTENT { tenant: auth_organization:alpha, scope: "organization", key: "agenda", name: "Agenda" };
    RELATE auth_role:agenda->auth_role_grants->auth_permission:⟨calendar.access⟩;
    FOR $name IN ["jean", "marie", "paul"] {
        LET $identity = type::record("auth_identity", $name);
        CREATE $identity CONTENT { schema: auth_identity_schema:default_v1, traits: { email: string::concat($name, "@lyxal.test") } };
        LET $member = (RELATE ONLY $identity->auth_member_of->auth_organization:alpha RETURN VALUE id);
        IF $name != "paul" { RELATE $member->auth_has_role->auth_role:agenda; };
        CREATE type::record("auth_session", $name) CONTENT { identity: $identity, organization: auth_organization:alpha, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d };
        LET $made = fn::mail_account_create({ identity: <string> $identity, domain: $domain, local_part: $name });
        IF !$made.ok { THROW $made.error.code; };
    };
    UPDATE auth_identity SET permissions_version = 1;
    LET $jean = { identity: auth_identity:jean, tenant: auth_organization:alpha };
    fn::contacts_book_insert($jean, "a", "A", {});
    DEFINE FUNCTION OVERWRITE fn::essai_account($name: string) -> string {
        LET $identity = type::record("auth_identity", $name);
        RETURN <string> (SELECT VALUE id FROM ONLY mail_account WHERE identity = $identity LIMIT 1);
    };
    DEFINE FUNCTION OVERWRITE fn::essai_receive($name: string, $method: string, $sender: string, $uid: string, $key: string) -> object {
        RETURN fn::calendar_mail_receive({
            account: fn::essai_account($name), uid: $uid,
            message: { message: string::concat("calendar_message:", $key), method: $method, sender: $sender, size: 90, content: <bytes> "courrier", sealed_key: "enc:v2:cle-a:QUJD" }
        });
    };
    DEFINE FUNCTION OVERWRITE fn::essai_outcome($name: string, $method: string, $sender: string, $uid: string, $key: string) -> string {
        LET $done = fn::essai_receive($name, $method, $sender, $uid, $key);
        RETURN $done.data.outcome ?? $done.error.code;
    };
};

-- test: Jean ouvre son agenda, et inscrit un client dans son carnet
-- en tant que: jean
{
    LET $card = fn::contacts_card_put({
        book: "a", name: "c", card: "contacts_card:clientclientclient00", uid: "c", kind: "individual", display_name: "Client", emails: ["Client@Ailleurs.test"], size: 100,
        content: <bytes> "chiffre", sealed_key: "enc:v2:essai:QUJD"
    });
    RETURN fn::calendar_home_open({}).ok AND $card.ok;
};

-- test: connu : fiche d'un carnet, collègue qui a un agenda ; pas un inconnu, ni un collègue sans agenda
{
    LET $jean = { identity: auth_identity:jean, tenant: auth_organization:alpha };
    LET $paul = { identity: auth_identity:paul, tenant: auth_organization:alpha };
    RETURN fn::calendar_correspondent_known($jean, "client@ailleurs.test") AND fn::calendar_correspondent_known($jean, "marie@alpha.test")
        AND !fn::calendar_correspondent_known($jean, "client2@ailleurs.test") AND !fn::calendar_correspondent_known($jean, "paul@alpha.test")
        AND !fn::calendar_correspondent_known($paul, "client@ailleurs.test");
};

-- test: invitation d'un correspondant connu : dans la file, une seule fois, et comptée
{
    LET $first = fn::essai_outcome("jean", "REQUEST", "Client@Ailleurs.test", "visite", "un");
    LET $again = fn::essai_outcome("jean", "REQUEST", "client@ailleurs.test", "visite", "un");
    LET $row = (SELECT tenant, recipient, author, object, guest, by_mail, method, sender, state FROM ONLY calendar_message:un);
    RETURN $first == "queued" AND $again == "duplicate"
        AND $row == { tenant: auth_organization:alpha, recipient: auth_identity:jean, author: NONE, object: NONE, guest: NONE, by_mail: true, method: "REQUEST", sender: "client@ailleurs.test", state: "pending" }
        AND (SELECT VALUE [sent, received] FROM calendar_message_day) == [[0, 1]];
};

-- test: un inconnu, une réponse ou une annulation d'une réunion absente : rien n'est rangé
[
    fn::essai_outcome("jean", "REQUEST", "inconnu@ailleurs.test", "visite", "refus"),
    fn::essai_outcome("jean", "REPLY", "client@ailleurs.test", "absente", "refus"),
    fn::essai_outcome("jean", "CANCEL", "client@ailleurs.test", "absente", "refus"),
    fn::essai_outcome("jean", "COUNTER", "client@ailleurs.test", "absente", "refus"),
    fn::essai_outcome("jean", "DECLINECOUNTER", "client@ailleurs.test", "absente", "refus"),
    record::exists(calendar_message:refus)
] == ["unknown", "unknown", "unknown", "unknown", "unknown", false];

-- test: sa propre invitation, d'une de ses adresses, ne revient pas dans son agenda
[fn::essai_outcome("jean", "REQUEST", "Jean@alpha.test", "visite", "soi"), fn::essai_outcome("jean", "CANCEL", "jean@alpha.test", "visite", "soi")] == ["own", "own"];

-- test: personne sans agenda, compte absent, compte désactivé
{
    LET $absent = fn::calendar_mail_receive({ account: "mail_account:absent", uid: "x", message: { message: "calendar_message:non", method: "REQUEST", sender: "client@ailleurs.test", size: 9, content: <bytes> "c", sealed_key: "enc:v2:cle-a:QUJD" } });
    LET $paul = fn::essai_outcome("paul", "REQUEST", "marie@alpha.test", "x", "non");
    LET $marie = fn::essai_account("marie");
    LET $closed = fn::mail_account_update({ account: $marie, state: "disabled" });
    LET $off = fn::essai_outcome("marie", "REQUEST", "jean@alpha.test", "x", "non");
    LET $opened = fn::mail_account_update({ account: $marie, state: "active" });
    RETURN $closed.ok AND $opened.ok AND $absent.data.outcome == "no_calendar" AND $paul == "no_calendar" AND $off == "no_calendar" AND !record::exists(calendar_message:non);
};

-- test: au plus 1 000 par personne et par jour
{
    UPDATE calendar_message_day SET received = 999;
    LET $last = fn::essai_outcome("jean", "REQUEST", "client@ailleurs.test", "autre", "dernier");
    LET $over = fn::essai_outcome("jean", "REQUEST", "client@ailleurs.test", "autre", "trop");
    RETURN $last == "queued" AND $over == "limit" AND !record::exists(calendar_message:trop);
};

-- test: destinataire choisi par l'appelant, méthode ou expéditeur refusés
{
    LET $message = { message: "calendar_message:faux", method: "REQUEST", sender: "client@ailleurs.test", size: 9, content: <bytes> "c", sealed_key: "enc:v2:cle-a:QUJD" };
    LET $ask = |$extra: object| fn::calendar_mail_receive({ account: fn::essai_account("jean"), uid: "x", message: object::extend($message, $extra) }).error.code;
    RETURN [$ask({ recipient: "auth_identity:marie" }), $ask({ method: "REFRESH" }), $ask({ sender: "" })]
        == ["CALENDAR_INVALID_PARAMETERS", "CALENDAR_INVALID_PARAMETERS", "CALENDAR_INVALID_PARAMETERS"] AND !record::exists(calendar_message:faux);
};

-- test: réservé à la session de l'hôte
-- en tant que: jean
fn::calendar_mail_receive({ account: "mail_account:x", uid: "x", message: { message: "calendar_message:x", method: "REQUEST", sender: "client@ailleurs.test", size: 9, content: <bytes> "c", sealed_key: "enc:v2:cle-a:QUJD" } }).error.code == "CALENDAR_PERMISSION_DENIED";

-- test: réservée par le worker, qui trouve l'agenda de Jean
{
    LET $taken = array::find(fn::calendar_message_claim({}).data, |$one| $one.message == calendar_message:un);
    LET $open = fn::calendar_schedule_open({ message: <string> $taken.message, uid: "visite", component: "VEVENT" }).data;
    RETURN $taken.by_mail AND $taken.recipient == auth_identity:jean AND $open.collection IS NOT NONE AND $open.found IS NONE;
};

-- test: une contre-proposition refusée ou effacée ne revient pas quand le même courrier est relivré ; un courrier nouveau, si
{
    UPDATE calendar_message_day SET received = 0;
    LET $jean = { identity: "auth_identity:jean", tenant: "auth_organization:alpha" };
    LET $put = fn::calendar_object_put({
        person: $jean, calendar: "agenda", name: "chantier", object: "calendar_object:chantier", uid: "chantier", component: "VEVENT", size: 100, scheduling: true,
        starts_at: d"2027-01-10T09:00:00Z", ends_at: d"2027-01-10T10:00:00Z", recurring: false, facts: { privacy: "public", instances: [], exact: false }, content: <bytes> "chiffre", sealed_key: "enc:v2:cle-a:QUJD"
    });
    DEFINE FUNCTION OVERWRITE fn::essai_counter($key: string) -> array {
        LET $outcome = fn::essai_outcome("jean", "COUNTER", "client@ailleurs.test", "chantier", $key);
        LET $seq = (SELECT VALUE seq FROM ONLY calendar_object:chantier);
        FOR $one IN fn::calendar_message_claim({}).data.filter(|$one| $one.method = "COUNTER") {
            LET $done = fn::calendar_schedule_apply({ message: <string> $one.message, lease: $one.lease, proposal: { object: "calendar_object:chantier", seq: $seq } });
            IF !$done.ok { THROW $done.error.code; };
        };
        RETURN [$outcome, array::len(SELECT id FROM calendar_message WHERE method = "COUNTER")];
    };
    LET $first = fn::essai_counter("contre");
    LET $refused = fn::calendar_proposal_send({
        person: $jean, object: "calendar_object:chantier", seq: $put.data.seq, declined: "client@ailleurs.test",
        message: { message: "calendar_message:refuse", method: "DECLINECOUNTER", guest: string::repeat("a", 64), sender: "jean@alpha.test", size: 9, content: <bytes> "c", sealed_key: "enc:v2:cle-a:QUJD" }
    });
    LET $again = fn::essai_counter("contre");
    LET $other = fn::essai_counter("contre2");
    RETURN [$put.ok, $first, $refused.ok, $again, $other] == [true, ["queued", 1], true, ["duplicate", 0], ["queued", 1]];
};

-- test: Jean l'efface de sa boîte d'arrivée
-- en tant que: jean
fn::calendar_inbox_delete({ name: "contre2.ics" }).data == { deleted: true };

-- test: effacée, elle ne revient pas non plus
fn::essai_counter("contre2") == ["duplicate", 0];

-- test: un reçu ne dit ni qui, ni de qui ; Jean ne le lit pas
(SELECT * OMIT id, created_at FROM ONLY calendar_message_receipt:contre) == { tenant: auth_organization:alpha };

-- test: même par une lecture directe
-- en tant que: jean
(SELECT * FROM calendar_message_receipt) == [];

-- test: reçus gardés autant que les messages, effacés après eux, par étapes
{
    LET $old = time::now() - 31d;
    LET $kept = array::len(SELECT id FROM calendar_message_receipt);
    FOR $one IN ["r1", "r2", "r3"] { CREATE type::record("calendar_message_receipt", $one) CONTENT { tenant: auth_organization:alpha, created_at: $old }; };
    CREATE calendar_message:r1 CONTENT { tenant: auth_organization:alpha, recipient: auth_identity:jean, by_mail: true, method: "COUNTER", sender: "client@ailleurs.test", size: 1, content: <bytes> "x", sealed_key: "enc:v2:cle-a:QUJD", created_at: $old };
    LET $left = || array::len(SELECT id FROM calendar_message_receipt) - $kept;
    LET $first = [fn::calendar_purge({ step: "messages", limit: 1 }).data, $left()];
    LET $second = [fn::calendar_purge({ step: "messages", limit: 2 }).data, $left()];
    LET $third = [fn::calendar_purge({ step: "messages", limit: 2 }).data, $left()];
    RETURN $first == [{ done: 1, after: NONE, more: true }, 3] AND $second == [{ done: 0, after: NONE, more: true }, 1]
        AND $third == [{ done: 0, after: NONE, more: false }, 0] AND !record::exists(calendar_message:r1);
};

-- test: les reçus d'une organisation supprimée partent avec elle
{
    CREATE calendar_message_receipt:beta CONTENT { tenant: auth_organization:beta };
    DELETE auth_organization:beta;
    RETURN !record::exists(calendar_message_receipt:beta) AND record::exists(calendar_message_receipt:contre);
};

-- test: Jean efface la fiche du client avant la remise
-- en tant que: jean
fn::contacts_card_delete({ book: "a", name: "c" }).ok;

-- test: l'invitation n'ouvre plus rien
{
    LET $open = fn::calendar_schedule_open({ message: "calendar_message:un", uid: "visite", component: "VEVENT" });
    RETURN $open.ok AND $open.data.collection IS NONE AND $open.data.found IS NONE;
};
