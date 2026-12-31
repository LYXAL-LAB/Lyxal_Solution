-- lyxal-test: assertions
-- Carnets : premier carnet, création, lecture, modification, suppression, limites et réglages, isolement
-- entre personnes et organisations, liste et transfert de l'administrateur, gardes des écritures directes.
--
-- identité admin: { "id": "auth_session:admin", "pv": 1, "permissions": ["contacts.access", "contacts.manage", "auth.member.read"] }
-- identité jean: { "id": "auth_session:jean", "pv": 1, "permissions": ["contacts.access"] }
-- identité marie: { "id": "auth_session:marie", "pv": 1, "permissions": ["contacts.access"] }
-- identité membre: { "id": "auth_session:membre", "pv": 1, "permissions": [] }
-- identité autre: { "id": "auth_session:autre", "pv": 1, "permissions": ["contacts.access", "contacts.manage", "auth.member.read"] }
-- identité worker: { "id": "auth_session:worker", "pv": 1, "permissions": ["contacts.worker", "auth.organization.manage"] }
-- identité plateforme: { "id": "auth_session:plateforme", "pv": 1, "permissions": ["contacts.installation.manage"] }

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
    DEFINE FUNCTION OVERWRITE fn::essai_contact($book: string, $name: string) -> object {
        RETURN fn::contacts_card_get_many({ book: $book, names: [$name] }).data.items[0];
    };
    -- Compteurs, numéros et textes d'accord avec les fiches (session système)
    DEFINE FUNCTION OVERWRITE fn::essai_coherent() -> bool {
        RETURN (SELECT * FROM contacts_book WHERE state = "active").all(|$c| {
            LET $rows = (SELECT id, name, seq, size FROM contacts_card WHERE book = $c.id);
            LET $stones = (SELECT name, seq FROM contacts_tombstone WHERE book = $c.id);
            LET $numbers = array::concat($rows.seq, $stones.seq);
            RETURN $c.card_count == array::len($rows) AND $c.total_size == math::sum($rows.size)
                AND array::len(SELECT VALUE id FROM contacts_body WHERE book = $c.id) == array::len($rows)
                AND array::len(array::intersect($rows.name, $stones.name)) == 0 AND $numbers.all(|$n| $n <= $c.seq);
        });
    };
};

-- test: premier carnet créé une seule fois
-- en tant que: jean
{
    LET $first = fn::contacts_home_open({}).data;
    LET $again = fn::contacts_home_open({}).data;
    RETURN array::len($first) == 1 AND $first[0].{ book, name, seq, card_count } == { book: "contacts", name: "Contacts", seq: 0, card_count: 0 }
        AND $again.book == $first.book AND string::len($first[0].epoch) == 12;
};

-- test: sans le droit contacts.access, rien
-- en tant que: membre
RETURN fn::contacts_home_open({}).error.code == "CONTACTS_PERMISSION_DENIED"
    AND fn::contacts_book_create({ book: "a" }).error.code == "CONTACTS_PERMISSION_DENIED"
    AND fn::contacts_person({}) == NONE;

-- test: création : adresse libre du logiciel, propriétés gardées telles quelles
-- en tant que: jean
{
    LET $made = fn::contacts_book_create({
        book: "Équipe chantier", name: "Chantiers\n", description: "Suivi",
        properties: [{ name: "{urn:x}alarme", value: "<a/>" }], expected: [{ book: "Équipe chantier", absent: true }]
    });
    RETURN $made.ok AND $made.data.{ book, name, description } == { book: "Équipe chantier", name: "Chantiers", description: "Suivi" }
        AND $made.data.properties == [{ name: "{urn:x}alarme", value: "<a/>" }]
        AND fn::contacts_book_get({ book: "Équipe chantier" }).data == $made.data
        AND fn::contacts_book_create({ book: "sans-nom" }).data.name == "sans-nom";
};

-- test: création refusée : adresse prise, entrées fausses, état lu périmé
-- en tant que: jean
RETURN fn::contacts_book_create({ book: "contacts" }).error.code == "CONTACTS_KEY_EXISTS"
    AND fn::contacts_book_create({ book: "contacts", expected: [{ book: "contacts", absent: true }] }).error.code == "CONTACTS_CHANGED"
    AND [{ book: "a/b" }, { book: ".." }, { book: "x", name: "\u0007" }, { book: "x", inconnu: 1 }, { book: "x", properties: [{ name: "a" }] }]
        .all(|$bad| fn::contacts_book_create($bad).error.code == "CONTACTS_INVALID_PARAMETERS");

-- test: modification : champ absent gardé, champ effacé, nom retiré remplacé par l'adresse
-- en tant que: jean
{
    LET $before_change = fn::contacts_book_get({ book: "Équipe chantier" }).data;
    LET $changed = fn::contacts_book_update({ book: "Équipe chantier", clear: ["description", "name"], expected: [{ book: "Équipe chantier", modified_at: $before_change.modified_at, seq: 0, epoch: $before_change.epoch }] }).data;
    RETURN $changed.{ name, description, properties } == { name: "Équipe chantier", description: NONE, properties: $before_change.properties }
        AND fn::contacts_book_update({ book: "Équipe chantier", name: "X", expected: [{ book: "Équipe chantier", modified_at: $before_change.modified_at }] }).error.code == "CONTACTS_CHANGED"
        AND fn::contacts_book_update({ book: "absent", name: "X" }).error.code == "CONTACTS_NOT_FOUND";
};

-- test: isolement : même adresse chez une autre personne, rien de visible, écritures directes sans effet
-- en tant que: marie
{
    LET $mine = fn::contacts_book_create({ book: "Équipe chantier" });
    RETURN $mine.ok AND array::len(SELECT * FROM contacts_view) == 1 AND array::len(SELECT * FROM contacts_book) == 1
        AND fn::contacts_book_get({ book: "sans-nom" }).error.code == "CONTACTS_NOT_FOUND"
        AND array::len(UPDATE contacts_view SET name = "Volé" WHERE identity = auth_identity:jean) == 0;
};

-- test: un membre ne touche pas aux compteurs de son carnet
-- en tant que: marie
{
    LET $row = (UPDATE ONLY (SELECT VALUE id FROM ONLY contacts_book LIMIT 1) SET seq = 50, card_count = 9, epoch = "aaaaaaaaaaaa");
    RETURN $row.seq == 0 AND $row.card_count == 0 AND $row.epoch != "aaaaaaaaaaaa";
};

-- test: un membre ne donne pas son carnet à un autre
-- en tant que: marie
RETURN array::len(UPDATE contacts_book SET owner = auth_identity:jean) == 0 AND array::len(SELECT * FROM contacts_book WHERE owner = auth_identity:marie) == 1;

-- test: un carnet fermé ne se rouvre pas (session système)
-- attendu-erreur: CONTACTS_WRITE_FORBIDDEN
{
    LET $c = (CREATE ONLY contacts_book CONTENT { tenant: auth_organization:alpha, owner: auth_identity:marie, epoch: "bbbbbbbbbbbb" });
    UPDATE $c.id SET state = "deleting";
    UPDATE $c.id SET state = "active";
};

-- test: suppression : invisible aussitôt, adresse libre, contacts effacés plus tard
-- en tant que: jean
{
    fn::essai_put("sans-nom", "a.vcf", {});
    LET $id = fn::contacts_book_get({ book: "sans-nom" }).data.id;
    LET $gone = fn::contacts_book_delete({ book: "sans-nom", expected: [{ book: "sans-nom", seq: 1 }] });
    RETURN $gone.ok AND $gone.data.book == $id AND fn::contacts_book_get({ book: "sans-nom" }).error.code == "CONTACTS_NOT_FOUND"
        AND fn::essai_put("sans-nom", "b.vcf", {}).error.code == "CONTACTS_NOT_FOUND"
        AND fn::contacts_book_delete({ book: "sans-nom" }).error.code == "CONTACTS_NOT_FOUND"
        AND fn::contacts_book_create({ book: "sans-nom" }).data.id != $id
        AND !array::any(fn::contacts_home_open({}).data.id, $id);
};

-- test: réglages : organisation plafonnée par l'installation
-- en tant que: plateforme
RETURN fn::contacts_settings_set({ max_books: 4, tombstone_retention_days: 60 }).data.effective.{ max_books, tombstone_retention_days, max_cards } == { max_books: 4, tombstone_retention_days: 60, max_cards: 20000 }
    AND fn::contacts_settings_set({ tenant: "auth_organization:alpha", max_books: 4 }).error.code == "CONTACTS_PERMISSION_DENIED"
    AND fn::contacts_settings_set({ max_cards: 1 }).error.code == "CONTACTS_INVALID_PARAMETERS";

-- test: réglages de l'organisation
-- en tant que: admin
RETURN fn::contacts_settings_set({ tenant: "auth_organization:alpha", max_books: 900, max_cards: 100 }).data.effective.{ max_books, max_cards } == { max_books: 4, max_cards: 100 }
    AND fn::contacts_settings_set({ tenant: "auth_organization:alpha", max_books: 3 }).data.effective.max_books == 3
    AND fn::contacts_settings_set({ tenant: "auth_organization:alpha", clear: ["max_cards"] }).data.effective.max_cards == 20000
    AND fn::contacts_settings_set({ tenant: "auth_organization:alpha", tombstone_retention_days: 10 }).error.details.fields == { tombstone_retention_days: ["installation_only"] }
    AND fn::contacts_settings_set({ max_books: 10 }).error.code == "CONTACTS_PERMISSION_DENIED"
    AND fn::contacts_settings_get({ tenant: "auth_organization:beta" }).error.code == "CONTACTS_PERMISSION_DENIED";

-- test: un membre lit les limites et bute sur le nombre de carnets
-- en tant que: jean
RETURN fn::contacts_settings_get({ tenant: "auth_organization:alpha" }).data.effective.max_books == 3
    AND fn::contacts_book_create({ book: "de-trop" }).error.code == "CONTACTS_BOOK_LIMIT"
    AND fn::contacts_settings_effective({ tenant: auth_organization:alpha }).max_books == 3;

-- test: un tour pris par création
{
    LET $tour = type::record("contacts_turn", [auth_organization:alpha, auth_identity:jean]);
    LET $first = (SELECT VALUE taken FROM ONLY $tour);
    fn::contacts_turn_take(auth_organization:alpha, auth_identity:jean);
    RETURN $first >= 1 AND (SELECT VALUE taken FROM ONLY $tour) == $first + 1;
};

-- test: l'administrateur voit propriétaires et compteurs, jamais un nom ni une vue
-- en tant que: admin
{
    LET $list = fn::contacts_book_list({ tenant: "auth_organization:alpha", identity: "auth_identity:jean" }).data;
    LET $page = fn::contacts_book_list({ tenant: "auth_organization:alpha", limit: 1 }).data;
    RETURN array::len($list.items) == 4 AND !$list.more AND $page.more AND $list.items.all(|$item| $item.name == NONE AND $item.epoch == NONE)
        AND array::len(SELECT * FROM contacts_view) == 0 AND array::len(SELECT * FROM contacts_card) == 0 AND array::len(SELECT * FROM contacts_body) == 0
        AND fn::contacts_book_list({ tenant: "auth_organization:beta" }).error.code == "CONTACTS_PERMISSION_DENIED";
};

-- test: un administrateur ne prend pas le carnet d'une personne présente par une écriture directe
-- en tant que: admin
-- attendu-erreur: CONTACTS_OWNER_PRESENT
UPDATE contacts_book SET owner = auth_identity:admin WHERE owner = auth_identity:marie AND state = "active";

-- test: un administrateur ne supprime pas le carnet d'autrui
-- en tant que: admin
-- attendu-erreur: CONTACTS_WRITE_FORBIDDEN
UPDATE contacts_book SET state = "deleting" WHERE owner = auth_identity:marie AND state = "active";

-- test: le carnet d'une personne présente ne se transfère pas
-- en tant que: admin
{
    LET $id = <string> (SELECT VALUE id FROM ONLY contacts_book WHERE owner = auth_identity:marie AND state = "active" LIMIT 1);
    RETURN fn::contacts_book_transfer({ book: $id, identity: "auth_identity:admin" }).error.code == "CONTACTS_OWNER_PRESENT"
        AND fn::contacts_book_transfer({ book: $id, identity: "auth_identity:autre" }).error.code == "CONTACTS_INVALID_PARAMETERS"
        AND fn::contacts_book_transfer({ book: "contacts_book:absent", identity: "auth_identity:admin" }).error.code == "CONTACTS_NOT_FOUND";
};

-- préparation: marie quitte l'organisation après avoir écrit
{
    LET $m = (SELECT VALUE id FROM ONLY contacts_book WHERE owner = auth_identity:marie AND state = "active" LIMIT 1);
    CREATE contacts_card:demarie CONTENT { tenant: auth_organization:alpha, book: $m, name: "m.vcf", uid: "m", kind: "individual", display_name: "M", seq: 1, size: 10 };
    CREATE contacts_body:demarie CONTENT { tenant: auth_organization:alpha, card: contacts_card:demarie, book: $m, content: <bytes> "x", sealed_key: "enc:v2:essai:QUJD" };
    DELETE auth_member_of WHERE in = auth_identity:marie;
    UPSERT passe:m SET id_carnet = <string> $m;
};

-- test: transfert du carnet d'une personne partie
-- en tant que: admin
{
    LET $id = (SELECT VALUE id_carnet FROM ONLY passe:m);
    LET $given = fn::contacts_book_transfer({ book: $id, identity: "auth_identity:jean" });
    RETURN $given.ok AND $given.data.owner == auth_identity:jean AND array::len(SELECT * FROM contacts_card) == 0;
};

-- test: le nouveau propriétaire lit le carnet transféré, l'ancien ne le voit plus
-- en tant que: jean
{
    LET $new = fn::contacts_home_open({}).data.filter(|$c| $c.name == "Carnet transféré")[0];
    RETURN $new.card_count == 1 AND fn::contacts_card_get_many({ book: $new.book, names: ["m.vcf"], content: true }).data.items[0].content == <bytes> "x";
};

-- test: événements publiés sans nom, ni UID, ni adresse
{
    LET $events = (SELECT event_type, payload FROM event_outbox WHERE producer = "lyxal_contacts");
    LET $text = <string> $events.payload;
    RETURN ["contacts.book.created", "contacts.book.updated", "contacts.book.deleted", "contacts.card.changed"].all(|$t| $t IN $events.event_type)
        AND !string::contains($text, "ics") AND !string::contains($text, "Chantiers") AND !string::contains($text, "lyxal.test");
};

-- test: fonctions internes : droits et refus
{
    LET $c = (SELECT * FROM ONLY contacts_book WHERE state = "active" LIMIT 1);
    RETURN fn::contacts_can({ action: "worker" }) AND fn::contacts_owner_present({ tenant: auth_organization:alpha, owner: NONE }) == false
        AND fn::contacts_book_refusal($c, object::extend($c, { state: "deleting" })) == NONE
        AND fn::contacts_book_insert({ identity: auth_identity:admin, tenant: auth_organization:alpha }, "k", "K", {}).book.book == "k"
        AND fn::contacts_project({ key: "a", updated_at: d"2027-01-01T00:00:00Z" }, { updated_at: d"2028-01-01T00:00:00Z" }, "owner").modified_at == d"2028-01-01T00:00:00Z";
};

-- test: suppression d'une organisation : rien ne reste
{
    DELETE auth_organization:alpha;
    RETURN array::len(SELECT * FROM contacts_card) == 0 AND array::len(SELECT * FROM contacts_body) == 0 AND array::len(SELECT * FROM contacts_view) == 0
        AND array::len(SELECT * FROM contacts_book) == 0 AND array::len(SELECT * FROM contacts_tombstone) == 0 AND array::len(SELECT * FROM contacts_settings) == 1;
};

-- test: propriété du dossier : un seul carnet la garde, les autres propriétés restent, refus sans rien changer
-- en tant que: autre
{
    fn::contacts_home_open({});
    fn::contacts_book_create({ book: "fiche a", name: "A", properties: [{ name: "{urn:x}autre", value: "<a/>" }] });
    fn::contacts_book_create({ book: "fiche b", name: "B" });
    LET $where = || (SELECT key, properties FROM contacts_view WHERE properties.name CONTAINS "{urn:x}moi" ORDER BY key).map(|$one| [$one.key, $one.properties.find(|$two| $two.name == "{urn:x}moi").value]);
    LET $set = |$book: any, $value: any| fn::contacts_home_property_set({ name: "{urn:x}moi", book: $book, value: $value });
    LET $first = $set("fiche a", "<un/>");
    LET $one = $where();
    LET $moved = $set("fiche b", "<deux/>");
    LET $two = $where();
    LET $same = $set("fiche b", "<deux/>");
    LET $codes = [$set("absent", "<x/>"), $set("fiche a", NONE), $set(NONE, "<x/>"), $set("fiche a", string::repeat("x", 16380))].map(|$bad| $bad.error.code);
    LET $kept = $where();
    LET $removed = $set(NONE, NONE);
    RETURN $first.data.changed == 1 AND $one == [["fiche a", "<un/>"]] AND $moved.data.changed == 2 AND $two == [["fiche b", "<deux/>"]] AND $same.data.changed == 0
        AND $codes == ["CONTACTS_NOT_FOUND", "CONTACTS_INVALID_PARAMETERS", "CONTACTS_INVALID_PARAMETERS", "CONTACTS_INVALID_PARAMETERS"] AND $kept == $two
        AND $removed.ok AND $where() == [] AND fn::contacts_book_get({ book: "fiche a" }).data.properties == [{ name: "{urn:x}autre", value: "<a/>" }];
};

-- test: propriété du dossier refusée sans droit
-- en tant que: worker
fn::contacts_home_property_set({ name: "{urn:x}moi" }).error.code == "CONTACTS_PERMISSION_DENIED";
