-- lyxal-test: assertions
-- Temps occupé des collègues : qui se laisse interroger, réglage de l'organisation, partage, agendas hors
-- des disponibilités, organisation voisine, textes d'une période par pages, session système seule.
--
-- identité marie: { "id": "auth_session:marie", "pv": 1, "permissions": ["calendar.access"] }
-- identité chef: { "id": "auth_session:chef", "pv": 1, "permissions": ["calendar.access", "calendar.manage"] }

-- préparation: organisations, personnes, droit d'avoir un agenda, aides
{
    CREATE auth_organization:alpha CONTENT { slug: "alpha", name: "Alpha BTP" };
    CREATE auth_organization:beta CONTENT { slug: "beta", name: "Beta Bois" };
    CREATE auth_role:agenda CONTENT { tenant: auth_organization:alpha, scope: "organization", key: "agenda", name: "Agenda" };
    CREATE auth_role:agendab CONTENT { tenant: auth_organization:beta, scope: "organization", key: "agenda", name: "Agenda" };
    RELATE auth_role:agenda->auth_role_grants->auth_permission:⟨calendar.access⟩;
    RELATE auth_role:agendab->auth_role_grants->auth_permission:⟨calendar.access⟩;
    FOR $person IN [["jean", "alpha", "agenda"], ["marie", "alpha", "agenda"], ["chef", "alpha", "agenda"], ["autre", "beta", "agendab"]] {
        LET $identity = type::record("auth_identity", $person[0]);
        LET $organization = type::record("auth_organization", $person[1]);
        LET $role = type::record("auth_role", $person[2]);
        CREATE $identity CONTENT { schema: auth_identity_schema:default_v1, traits: { email: string::concat($person[0], "@lyxal.test") } };
        LET $member = (RELATE ONLY $identity->auth_member_of->$organization RETURN VALUE id);
        RELATE $member->auth_has_role->$role;
        DELETE auth_address WHERE identity = $identity;
        CREATE auth_address CONTENT { identity: $identity, channel: "email", value: string::concat($person[0], "@lyxal.test"), usage: "verification", verified_at: time::now() };
        CREATE type::record("auth_session", $person[0]) CONTENT { identity: $identity, organization: $organization, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d };
    };
    UPDATE auth_identity SET permissions_version = 1;
    DEFINE FUNCTION OVERWRITE fn::essai_ask($addresses: array) -> object {
        RETURN fn::calendar_busy_people({ person: { identity: "auth_identity:jean", tenant: "auth_organization:alpha" }, addresses: $addresses });
    };
    DEFINE FUNCTION OVERWRITE fn::essai_agenda($key: string) -> string {
        RETURN <string> (SELECT VALUE collection FROM ONLY calendar_view WHERE identity = auth_identity:marie AND key = $key LIMIT 1);
    };
    DEFINE FUNCTION OVERWRITE fn::essai_put($name: string, $component: string, $from: datetime, $size: int) -> bool {
        RETURN fn::calendar_object_put({
            calendar: "agenda", name: $name, object: string::concat("calendar_object:", rand::string(20)), uid: $name, component: $component, size: $size,
            starts_at: $from, ends_at: $from + 1h, recurring: false, facts: { privacy: "public", instances: [], exact: false }, content: <bytes> $name, sealed_key: "enc:v2:cle-a:QUJD"
        }).ok;
    };
    DEFINE FUNCTION OVERWRITE fn::essai_texts($params: object) -> object {
        RETURN fn::calendar_busy_texts(object::extend({ calendar: fn::essai_agenda("agenda"), from: d"2027-01-10T00:00:00Z", until: d"2027-01-11T00:00:00Z", max_bytes: 1048576 }, $params));
    };
};

-- test: Marie a trois agendas, dont un hors de ses disponibilités et un de tâches
-- en tant que: marie
fn::calendar_home_open({}).ok
    AND fn::calendar_collection_create({ calendar: "chantier", timezone: "Europe/Paris" }).ok
    AND fn::calendar_collection_create({ calendar: "perso" }).ok AND fn::calendar_collection_update({ calendar: "perso", availability: "none" }).ok
    AND fn::calendar_collection_create({ calendar: "taches", components: ["VTODO"] }).ok;

-- test: sans réglage, un collègue répond pour ses agendas qui comptent ; inconnu et organisation voisine omis
{
    LET $found = fn::essai_ask(["Marie@lyxal.test", "autre@lyxal.test", "inconnu@ailleurs.test"]).data;
    LET $marie = $found.people[0];
    LET $agendas = [fn::essai_agenda("agenda"), fn::essai_agenda("chantier")];
    RETURN $found.addresses == [{ address: "Marie@lyxal.test", identity: auth_identity:marie }] AND array::len($found.people) == 1
        AND $marie.addresses == ["marie@lyxal.test"] AND array::len($marie.calendars) == 2
        AND $marie.calendars.map(|$one| <string> $one.calendar) ALLINSIDE $agendas
        AND $marie.calendars.filter(|$one| $one.timezone == "Europe/Paris").len() == 1;
};

-- test: l'organisation referme les disponibilités
-- en tant que: chef
fn::calendar_settings_set({ tenant: "auth_organization:alpha", freebusy_open: false }).data.effective.freebusy_open == false
    AND fn::calendar_settings_set({ tenant: "auth_organization:alpha", freebusy_open: "non" }).error.code == "CALENDAR_INVALID_PARAMETERS";

-- test: fermées, un collègue qui n'a rien partagé est comme un inconnu ; chacun lit toujours les siennes
{
    LET $none = fn::essai_ask(["marie@lyxal.test"]);
    LET $own = fn::essai_ask(["jean@lyxal.test"]).data;
    RETURN $none.ok AND $none.data == { addresses: [], people: [] } AND $own.people.identity == [auth_identity:jean];
};

-- test: Marie partage l'un de ses agendas, occupé ou libre seulement
-- en tant que: marie
fn::calendar_access_grant({ calendar: "chantier", grantee: "auth_identity:jean", level: "freebusy" }).ok;

-- test: seul l'agenda partagé répond
fn::essai_ask(["marie@lyxal.test"]).data.people[0].calendars.map(|$one| <string> $one.calendar) == [fn::essai_agenda("chantier")];

-- test: le réglage retiré, les disponibilités se rouvrent
-- en tant que: chef
fn::calendar_settings_set({ tenant: "auth_organization:alpha", clear: ["freebusy_open"] }).data.effective.freebusy_open == true;

-- test: événements de Marie, avant, pendant et après la journée, et une tâche
-- en tant que: marie
fn::essai_put("a", "VEVENT", d"2027-01-10T09:00:00Z", 700000) AND fn::essai_put("b", "VEVENT", d"2027-01-10T11:00:00Z", 700000)
    AND fn::essai_put("c", "VEVENT", d"2027-01-10T13:00:00Z", 1000) AND fn::essai_put("t", "VTODO", d"2027-01-10T09:00:00Z", 1000)
    AND fn::essai_put("veille", "VEVENT", d"2027-01-09T09:00:00Z", 1000) AND fn::essai_put("apres", "VEVENT", d"2027-01-12T09:00:00Z", 1000);

-- test: événements de la journée seuls, par pages bornées en octets
{
    LET $first = fn::essai_texts({}).data;
    LET $second = fn::essai_texts({ after: $first.next }).data;
    LET $whole = fn::essai_texts({ max_bytes: 4194304 }).data;
    RETURN $first.items.content == [<bytes> "a"] AND $first.next == "a" AND $first.items[0].sealed_key == "enc:v2:cle-a:QUJD"
        AND $second.items.content == [<bytes> "b", <bytes> "c"] AND $second.next == NONE
        AND array::len($whole.items) == 3 AND $whole.next == NONE
        AND fn::essai_texts({ from: d"2028-01-01T00:00:00Z", until: d"2028-01-02T00:00:00Z" }).data == { items: [], next: NONE };
};

-- test: une personne n'emprunte ni l'une ni l'autre
-- en tant que: marie
fn::essai_ask(["jean@lyxal.test"]).error.code == "CALENDAR_PERMISSION_DENIED"
    AND fn::essai_texts({}).error.code == "CALENDAR_PERMISSION_DENIED";

-- test: demandes mal formées
fn::essai_ask([]).error.code == "CALENDAR_INVALID_PARAMETERS" AND fn::essai_texts({ max_bytes: 1 }).error.code == "CALENDAR_INVALID_PARAMETERS"
    AND fn::calendar_busy_people({ addresses: ["a@b.c"] }).error.code == "CALENDAR_INVALID_PARAMETERS";

-- test: agendas d'un collègue, vus de près : fermés et sans partage, rien ; à soi, tout
{
    LET $jean = { identity: auth_identity:jean, tenant: auth_organization:alpha };
    LET $marie = { identity: auth_identity:marie, tenant: auth_organization:alpha };
    RETURN fn::calendar_busy_calendars($jean, auth_identity:marie, false, []) == NONE
        AND array::len(fn::calendar_busy_calendars($marie, auth_identity:marie, false, [])) == 2;
};
