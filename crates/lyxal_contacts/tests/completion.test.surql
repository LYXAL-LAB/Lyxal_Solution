-- lyxal-test: assertions
-- Complétion d'une adresse : débuts de mots, groupes, annuaire de l'organisation, droits.
--
-- identité admin: { "id": "auth_session:admin", "pv": 1, "permissions": ["contacts.access", "contacts.manage", "auth.member.read"] }
-- identité jean: { "id": "auth_session:jean", "pv": 1, "permissions": ["contacts.access"] }
-- identité marie: { "id": "auth_session:marie", "pv": 1, "permissions": ["contacts.access"] }
-- identité autre: { "id": "auth_session:autre", "pv": 1, "permissions": ["contacts.access", "contacts.manage", "auth.member.read"] }

-- préparation: organisations alpha et beta, identités, sessions, aide d'écriture d'un contact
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
    DEFINE FUNCTION OVERWRITE fn::essai_put($book: string, $name: string, $extra: object) -> object {
        RETURN fn::contacts_card_put(object::extend({
            book: $book, name: $name, card: string::concat("contacts_card:", rand::string(20)), uid: $name, kind: "individual", display_name: "Élodie Martin", organization: "Alpha", emails: ["elodie@exemple.test"], size: 100,
            content: <bytes> "chiffre", sealed_key: "enc:v2:essai:QUJD"
        }, $extra));
    };
};

-- préparation: carnets de jean
{
    LET $p = { identity: auth_identity:jean, tenant: auth_organization:alpha };
    fn::contacts_book_insert($p, "a", "A", {});
    fn::contacts_book_insert($p, "b", "B", {});
};

-- préparation: carnet de marie, noms des personnes, contacts de jean
{
    fn::contacts_book_insert({ identity: auth_identity:marie, tenant: auth_organization:alpha }, "a", "A", {});
    UPDATE auth_identity:marie SET traits = { email: "marie.leroy@lyxal.test", name: { first: "Élise", last: "Leroy" } };
    UPDATE auth_identity:autre SET traits = { email: "autre@lyxal.test", name: { first: "Élise", last: "Beta" } };
};

-- test: contacts de jean et de marie écrits
-- en tant que: jean
{
    RETURN [
        fn::essai_put("a", "e", { display_name: "Élodie Martin", emails: ["e.martin@chantier.test"] }),
        fn::essai_put("b", "p", { display_name: "Paul Élodieux", emails: ["paul@exemple.test"], organization: "Dupont Charpentes-Constantinoises" }),
        fn::essai_put("a", "n", { display_name: "Élodie Sans Adresse", emails: [] }),
        fn::essai_put("a", "g", { display_name: "Équipe toiture", kind: "group", emails: [], organization: NONE, members: ["e", "absent", "n"] })
    ].all(|$one| $one.ok);
};

-- test: contact de marie
-- en tant que: marie
fn::essai_put("a", "m", { display_name: "Élodie de Marie" }).ok;

-- test: débuts de mots sans accent ni casse, dans tous les carnets de la personne et eux seuls
-- en tant que: jean
{
    LET $find = |$text: string| fn::contacts_complete({ search: $text }).data.display_name;
    RETURN $find("elo") == ["Élodie Martin", "Paul Élodieux"] AND $find("ÉLODIE mar") == ["Élodie Martin"] AND $find("mar élo") == ["Élodie Martin"]
        AND $find("dupont") == ["Paul Élodieux"] AND $find("martin@chantier") == ["Élodie Martin"] AND $find("charpentes-constantinoises") == ["Paul Élodieux"] AND $find("lodie") == [] AND $find("- .") == [] AND $find("a b") == []
        AND array::len(fn::contacts_complete({ search: "elo", limit: 1 }).data) == 1;
};

-- test: un groupe rend ceux de ses membres qui ont une adresse
-- en tant que: jean
{
    LET $found = fn::contacts_complete({ search: "équipe" }).data;
    RETURN array::len($found) == 1 AND $found[0].kind == "group" AND $found[0].members == [{ display_name: "Élodie Martin", email: "e.martin@chantier.test" }] AND $found[0].more == false;
};

-- test: un contact renommé puis déplacé
-- en tant que: jean
{
    LET $a = fn::essai_put("b", "p", { card: <string> fn::contacts_card_get_many({ book: "b", names: ["p"] }).data.items[0].card.id, display_name: "Zacharie Paul", emails: ["paul@exemple.test"], organization: NONE });
    LET $b = fn::contacts_card_move({ book: "b", name: "p", to_book: "a", to_name: "p", overwrite: false });
    RETURN $a.ok AND $b.ok;
};

-- test: il est retrouvé sous son nouveau nom, plus par l'ancienne organisation
-- en tant que: jean
{
    RETURN fn::contacts_complete({ search: "zach" }).data.display_name == ["Zacharie Paul"] AND fn::contacts_complete({ search: "dupont" }).data == [];
};

-- test: annuaire fermé sans réglage, même pour l'hôte
fn::contacts_complete({ search: "elise", person: { identity: "auth_identity:jean", tenant: "auth_organization:alpha" } }).data == [];

-- test: l'organisation ouvre son annuaire, jamais l'installation
-- en tant que: admin
{
    LET $r = fn::contacts_settings_set({ tenant: "auth_organization:alpha", directory: true });
    IF !$r.ok { THROW <string> $r; };
    RETURN $r.data.effective.directory;
};

-- test: réglage refusé à l'installation
fn::contacts_settings_set({ directory: true }).error.code == "CONTACTS_INVALID_PARAMETERS";

-- test: l'hôte propose au nom de jean les personnes de son organisation seulement, nom et adresse
{
    LET $ask = |$text: string| fn::contacts_complete({ search: $text, person: { identity: "auth_identity:jean", tenant: "auth_organization:alpha" } }).data;
    RETURN $ask("elise") == [{ source: "directory", kind: "individual", display_name: "Élise Leroy", emails: ["marie.leroy@lyxal.test"] }] AND array::len($ask("leroy marie")) == 1;
};

-- test: une personne ne lit pas ses collègues par sa propre session
-- en tant que: jean
fn::contacts_complete({ search: "elise" }).data == [];

-- test: annuaire de lyxal_auth réservé à qui lit les membres
-- en tant que: jean
fn::auth_organization_directory({ organization: "auth_organization:alpha", search: "elise" }).error.code == "AUTH_PERMISSION_DENIED";

-- test: une collègue déjà dans les contacts n'est pas proposée deux fois
-- en tant que: admin
{
    fn::contacts_home_open({});
    LET $made = fn::essai_put("contacts", "m", { display_name: "Élise L.", emails: ["Marie.Leroy@lyxal.test"] });
    LET $found = fn::contacts_complete({ search: "elise" }).data;
    RETURN $made.ok AND $found.source == ["contact"];
};

-- test: au nom d'une autre personne, sans être l'hôte
-- en tant que: marie
fn::contacts_complete({ search: "elo", person: { identity: "auth_identity:jean", tenant: "auth_organization:alpha" } }).error.code == "CONTACTS_PERMISSION_DENIED";

-- test: une lettre ne suffit pas
-- en tant que: jean
fn::contacts_complete({ search: "e" }).error.code == "CONTACTS_INVALID_PARAMETERS";

-- test: annuaire refusé à une autre organisation
-- en tant que: autre
fn::auth_organization_directory({ organization: "auth_organization:alpha", search: "elise" }).error.code == "AUTH_PERMISSION_DENIED";

-- test: recherche dans un seul carnet ; groupe de plus de 500 membres coupé et signalé
{
    LET $book = (SELECT VALUE book FROM ONLY contacts_view WHERE identity = auth_identity:jean AND key = "a" LIMIT 1);
    LET $big = fn::contacts_members_of({ book: $book, members: array::concat(["e"], array::repeat("absent", 500)) });
    RETURN fn::contacts_book_search($book, ["elo", "mar"], 5).display_name == ["Élodie Martin"] AND fn::contacts_book_search($book, ["elo"], 0) == []
        AND $big.more AND $big.members.display_name == ["Élodie Martin"];
};

-- test: adresse connue : égalité exacte sans casse, carnets de la personne seuls, pas l'annuaire
{
    LET $known = |$who: string, $address: string| fn::contacts_known({ person: { identity: string::concat("auth_identity:", $who), tenant: "auth_organization:alpha" }, address: $address }).data.known;
    LET $jean = { identity: auth_identity:jean, tenant: auth_organization:alpha };
    RETURN $known("jean", "E.Martin@Chantier.test") AND $known("jean", "paul@exemple.test") AND !$known("jean", "martin@chantier.test") AND !$known("jean", "e.martin@chantier.tes")
        AND !$known("marie", "e.martin@chantier.test") AND !$known("jean", "marie.leroy@lyxal.test") AND !$known("jean", "a@b")
        AND array::len(fn::contacts_visible_books($jean)) >= 2
        AND fn::contacts_book_words(contacts_book:abc, ["elo", "mar"]) == "abc elo mar";
};

-- test: adresse connue d'une personne, sans être l'hôte
-- en tant que: marie
fn::contacts_known({ person: { identity: "auth_identity:jean", tenant: "auth_organization:alpha" }, address: "paul@exemple.test" }).error.code == "CONTACTS_PERMISSION_DENIED";
