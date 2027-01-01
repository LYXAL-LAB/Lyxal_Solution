-- lyxal-test: assertions
-- Comptes d'une personne, changements d'un compte par identifiant et lecture par identifiant : propriétaire,
-- lecteur, écrivain, étranger, autre organisation ; nom repris, déplacements, pages coupées, purge.
--
-- identité jean: { "id": "auth_session:jean", "pv": 1, "permissions": ["contacts.access"] }
-- identité marie: { "id": "auth_session:marie", "pv": 1, "permissions": ["contacts.access"] }
-- identité paul: { "id": "auth_session:paul", "pv": 1, "permissions": ["contacts.access"] }
-- identité lise: { "id": "auth_session:lise", "pv": 1, "permissions": ["contacts.access"] }
-- identité autre: { "id": "auth_session:autre", "pv": 1, "permissions": ["contacts.access"] }
-- identité membre: { "id": "auth_session:membre", "pv": 1, "permissions": [] }

-- préparation: deux organisations, carnets a et b de jean, a et b lus par marie, a écrit par paul, rien pour lise
{
    CREATE auth_organization:alpha CONTENT { slug: "alpha", name: "Alpha BTP" };
    CREATE auth_organization:beta CONTENT { slug: "beta", name: "Beta Bois" };
    FOR $person IN [["jean", "alpha"], ["marie", "alpha"], ["paul", "alpha"], ["lise", "alpha"], ["membre", "alpha"], ["autre", "beta"]] {
        LET $identity = type::record("auth_identity", $person[0]);
        LET $organization = type::record("auth_organization", $person[1]);
        CREATE $identity CONTENT { schema: auth_identity_schema:default_v1, traits: { email: string::concat($person[0], "@lyxal.test"), name: { first: $person[0], last: "Martin" } } };
        RELATE $identity->auth_member_of->$organization;
        CREATE type::record("auth_session", $person[0]) CONTENT { identity: $identity, organization: $organization, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d };
    };
    -- jean est aussi membre de beta : même personne, autre organisation
    RELATE auth_identity:jean->auth_member_of->auth_organization:beta;
    LET $jean = { identity: auth_identity:jean, tenant: auth_organization:alpha };
    LET $a = fn::contacts_book_insert($jean, "a", "A", { description: "Chantiers" }).book.id;
    LET $b = fn::contacts_book_insert($jean, "b", "B", {}).book.id;
    fn::contacts_book_insert({ identity: auth_identity:autre, tenant: auth_organization:beta }, "x", "X", {});
    RELATE auth_identity:marie->contacts_access->$a CONTENT { tenant: auth_organization:alpha, level: "read", name: "A de Jean" };
    RELATE auth_identity:marie->contacts_access->$b CONTENT { tenant: auth_organization:alpha, level: "read", name: "B de Jean" };
    RELATE auth_identity:paul->contacts_access->$a CONTENT { tenant: auth_organization:alpha, level: "write", name: "A de Jean" };
    DEFINE TABLE OVERWRITE passe SCHEMALESS PERMISSIONS FULL;
    CREATE passe:x SET a = $a, b = $b;
    DEFINE FUNCTION OVERWRITE fn::essai_put($book: string, $name: string, $card: record) -> any {
        RETURN fn::contacts_card_put({ book: $book, name: $name, card: <string> $card, uid: <string> $card, kind: "individual", display_name: "Élodie", size: 10, content: <bytes> "chiffre", sealed_key: "enc:v2:essai:QUJD" }).ok;
    };
    -- Client à jour de ses deux carnets, puis ce qui a changé depuis (session système, au nom de quelqu'un)
    DEFINE FUNCTION OVERWRITE fn::essai_marques() -> array { RETURN (SELECT id, seq AS since, seq AS base FROM [passe:x.a, passe:x.b]); };
    DEFINE FUNCTION OVERWRITE fn::essai_depuis($marks: array) -> any { RETURN fn::contacts_account_changes({ books: $marks }).data.{ created, updated, destroyed, more }; };
};

-- test: compte du propriétaire : ses carnets, le premier créé par défaut
-- en tant que: jean
{
    LET $all = fn::contacts_account_list({});
    LET $books = $all.data[0].books;
    RETURN $all.ok AND array::len($all.data) == 1 AND $all.data[0].owner == auth_identity:jean AND $all.data[0].name IS NONE AND $books.book == ["a", "b"]
        AND $books[0].{ name, subscribed, default, level, seq, floor, card_count } == { name: "A", subscribed: true, default: true, level: "owner", seq: 0, floor: 0, card_count: 0 }
        AND $books[0].id == passe:x.a AND string::len($books[0].epoch) == 12 AND !$books[1].default;
};

-- test: compte d'un autre : son propre compte d'abord, même vide ; partage jamais ouvert compris
-- en tant que: marie
{
    LET $all = fn::contacts_account_list({}).data;
    RETURN $all.owner == [auth_identity:marie, auth_identity:jean] AND $all[0].books == [] AND $all[1].books.name == ["A de Jean", "B de Jean"]
        AND $all[1].books.level == ["read", "read"] AND $all[1].books[0].book IS NONE AND $all[1].books.subscribed == [true, true] AND !$all[1].books[0].default;
};

-- test: partage ôté de chez soi : rendu, dit non suivi
-- en tant que: marie
{
    fn::contacts_home_open({});
    LET $hidden = fn::contacts_shared_set({ id: <string> passe:x.b, hidden: true }).ok;
    LET $books = fn::contacts_account_list({}).data[1].books;
    RETURN $hidden AND $books.subscribed == [true, false] AND $books[0].book IS NOT NONE;
};

-- test: noms des propriétaires : session système seulement ; autre organisation : rien des carnets de celle-ci
{
    LET $of = |$name: string, $tenant: string| fn::contacts_account_list({ person: { identity: string::concat("auth_identity:", $name), tenant: string::concat("auth_organization:", $tenant) } });
    LET $marie = $of("marie", "alpha");
    LET $away = $of("jean", "beta");
    LET $other = $of("marie", "beta");
    RETURN $marie.data.name == ["marie Martin", "jean Martin"] AND $away.data.owner == [auth_identity:jean] AND $away.data[0].books == [] AND array::len($other.data) == 1 AND $other.data[0].books == [];
};

-- test: détails d'un carnet : description de sa propre vue ; l'empreinte ne change qu'avec elle
-- en tant que: jean
{
    LET $mark = || fn::contacts_account_list({}).data[0].books.details;
    LET $first = $mark();
    fn::contacts_book_update({ book: "a", sort_order: 4 });
    LET $same = $mark();
    fn::contacts_book_update({ book: "a", clear: ["description"] });
    LET $second = $mark();
    fn::contacts_book_update({ book: "a", sort_order: 0, description: "Chantiers" });
    LET $read = fn::contacts_account_details({ books: [passe:x.b, passe:x.a, contacts_book:inconnu] }).data;
    RETURN $first.all(|$one| string::len($one) == 16) AND $first[0] != $first[1] AND $same == $first AND $second == [$first[1], $first[1]] AND $mark() == $first AND array::len($read) == 2
        AND $read.find(|$one| $one.id = passe:x.a) == { id: passe:x.a, description: "Chantiers" } AND $read.find(|$one| $one.id = passe:x.b) == { id: passe:x.b, description: NONE };
};

-- test: détails : rien de la vue d'un autre ; un carnet inconnu ou d'ailleurs n'est pas rendu
-- en tant que: marie
RETURN fn::contacts_account_details({ books: [passe:x.a, contacts_book:inconnu] }).data == [{ id: passe:x.a, description: NONE }] AND fn::contacts_account_details({ books: [] }).error.code == "CONTACTS_INVALID_PARAMETERS";

-- test: droits refusés : sans permission, ou au nom d'un autre
-- en tant que: membre
{
    LET $p = { identity: "auth_identity:jean", tenant: "auth_organization:alpha" };
    RETURN [{}, { person: $p }].all(|$who| [fn::contacts_account_list($who), fn::contacts_account_changes($who), fn::contacts_account_details(object::extend({ books: [passe:x.a] }, $who)), fn::contacts_card_find(object::extend({ cards: [contacts_card:c1] }, $who))]
        .all(|$answer| $answer.error.code == "CONTACTS_PERMISSION_DENIED"));
};

-- préparation: numéros de départ
UPSERT passe:marques SET zero = fn::essai_marques();

-- test: créée, puis modifiée ; créée et supprimée entre deux lectures : rien
-- en tant que: jean
{
    fn::essai_put("a", "un.vcf", contacts_card:c1);
    fn::essai_put("a", "deux.vcf", contacts_card:c2);
    LET $first = fn::essai_depuis(passe:marques.zero);
    LET $marks = fn::essai_marques();
    fn::essai_put("a", "un.vcf", contacts_card:c1);
    fn::essai_put("b", "trois.vcf", contacts_card:c3);
    fn::contacts_card_delete({ book: "b", name: "trois.vcf" });
    LET $second = fn::essai_depuis($marks);
    RETURN $first == { created: [contacts_card:c1, contacts_card:c2], updated: [], destroyed: [], more: false }
        AND $second == { created: [], updated: [contacts_card:c1], destroyed: [], more: false }
        AND fn::essai_depuis(fn::essai_marques()) == { created: [], updated: [], destroyed: [], more: false };
};

-- test: nom supprimé puis repris par une autre fiche : les deux sont dites ; CardDAV ne voit que le nom
-- en tant que: jean
{
    LET $marks = fn::essai_marques();
    LET $book = fn::contacts_book_get({ book: "a" }).data;
    fn::contacts_card_delete({ book: "a", name: "deux.vcf" });
    fn::essai_put("a", "deux.vcf", contacts_card:c4);
    LET $dav = fn::contacts_changes({ book: "a", epoch: $book.epoch, since: $book.seq }).data.changes;
    RETURN fn::essai_depuis($marks) == { created: [contacts_card:c4], updated: [], destroyed: [contacts_card:c2], more: false }
        AND array::len($dav) == 1 AND $dav[0].name == "deux.vcf" AND $dav[0].card.id == contacts_card:c4
        AND (SELECT name, card, create_seq FROM contacts_tombstone WHERE card = contacts_card:c2) == [{ name: NONE, card: contacts_card:c2, create_seq: 2 }];
};

-- test: renommée : modifiée, sans pierre tombale à son identifiant ; numéro d'arrivée gardé
-- en tant que: jean
{
    LET $marks = fn::essai_marques();
    LET $was = contacts_card:c1.create_seq;
    LET $done = fn::contacts_card_move({ book: "a", name: "un.vcf", to_book: "a", to_name: "uno.vcf" }).ok;
    LET $changes = fn::essai_depuis($marks);
    LET $stones = (SELECT VALUE card FROM contacts_tombstone WHERE name = "un.vcf");
    -- L'ancien nom repris : la ligne ne dit plus rien, elle disparaît
    LET $count = array::len(SELECT VALUE id FROM contacts_tombstone);
    fn::essai_put("a", "un.vcf", contacts_card:c5);
    RETURN $done AND $changes == { created: [], updated: [contacts_card:c1], destroyed: [], more: false } AND $stones == [NONE] AND contacts_card:c1.create_seq == $was
        AND array::len(SELECT VALUE id FROM contacts_tombstone) == $count - 1;
};

-- test: déplacée dans le compte : modifiée, à l'aller comme au retour ; supprimée ensuite : supprimée
-- en tant que: jean
{
    LET $marks = fn::essai_marques();
    fn::contacts_card_move({ book: "a", name: "uno.vcf", to_book: "b", to_name: "uno.vcf" });
    LET $away = fn::essai_depuis($marks);
    LET $later = fn::essai_marques();
    fn::contacts_card_move({ book: "b", name: "uno.vcf", to_book: "a", to_name: "uno.vcf" });
    LET $back = [fn::essai_depuis($marks), fn::essai_depuis($later)];
    LET $last = fn::essai_marques();
    fn::contacts_card_move({ book: "a", name: "uno.vcf", to_book: "b", to_name: "uno.vcf" });
    fn::contacts_card_delete({ book: "b", name: "uno.vcf" });
    LET $gone = [fn::essai_depuis($marks), fn::essai_depuis($later), fn::essai_depuis($last)];
    LET $moved = { created: [], updated: [contacts_card:c1], destroyed: [], more: false };
    LET $out = { created: [], updated: [], destroyed: [contacts_card:c1], more: false };
    RETURN $away == $moved AND $back == [$moved, $moved] AND $gone == [$out, $out, $out];
};

-- test: carnet vu pour la première fois : ses fiches sont créées ; un seul carnet demandé : une fiche partie est supprimée
-- en tant que: jean
{
    LET $marks = fn::essai_marques();
    fn::contacts_card_move({ book: "a", name: "un.vcf", to_book: "b", to_name: "un.vcf" });
    LET $only = fn::contacts_account_changes({ books: [$marks[0]] }).data;
    LET $new = fn::contacts_account_changes({ books: [$marks[0]], initial: [$marks[1].id] }).data;
    LET $fresh = fn::contacts_account_changes({ initial: $marks.id }).data;
    RETURN $only.destroyed == [contacts_card:c5] AND $new.updated == [contacts_card:c5] AND $new.destroyed == [] AND $new.created == []
        AND array::sort($fresh.created) == [contacts_card:c4, contacts_card:c5] AND $fresh.updated == [] AND $fresh.destroyed == [] AND $fresh.reached.id == $marks.id;
};

-- test: pages : chaque carnet avance à son tour ; déplacée puis supprimée entre deux pages, une fiche reste dite supprimée
-- en tant que: jean
{
    LET $marks = fn::essai_marques();
    FOR $n IN [6, 7, 8] { fn::essai_put("a", string::concat("n", <string> $n), type::record("contacts_card", string::concat("c", <string> $n))); };
    -- c4 quitte a, connue du client, pour b
    fn::contacts_card_move({ book: "a", name: "deux.vcf", to_book: "b", to_name: "deux.vcf" });
    LET $one = fn::contacts_account_changes({ books: $marks, limit: 4 }).data;
    LET $next = [{ id: $marks[0].id, since: $one.reached[0].seq, base: $marks[0].base }, $marks[1]];
    fn::contacts_card_delete({ book: "b", name: "deux.vcf" });
    LET $two = fn::contacts_account_changes({ books: $next, limit: 4 }).data;
    LET $first = fn::contacts_account_changes({ books: $marks, limit: 1 }).data;
    RETURN array::len($one.created) == 3 AND $one.destroyed == [] AND $one.more AND array::len($one.reached) == 1
        AND $two.created == [] AND $two.destroyed == [contacts_card:c4] AND !$two.more AND $two.reached.id == [$marks[1].id]
        AND $first.created == [contacts_card:c6] AND $first.reached == [{ id: $marks[0].id, seq: $marks[0].since + 1 }];
};

-- test: numéros inconnus, doublons et entrées fausses
-- en tant que: jean
{
    LET $m = fn::essai_marques()[0];
    LET $code = |$given: object| fn::contacts_account_changes($given).error.code;
    LET $late = $code({ books: [object::extend($m, { since: $m.since + 1 })] });
    LET $odd = $code({ books: [object::extend($m, { since: 1 })] });
    LET $twice = [$code({ books: [$m, $m] }), $code({ books: [$m], initial: [$m.id] })];
    LET $bad = [{ books: [{ id: $m.id }] }, { books: [1] }, { books: [{ id: "contacts_book:x", since: 0, base: 0 }] }, { initial: [contacts_card:c1] }, { limit: 0 }, { limit: 5001 }, { autre: 1 }].map($code);
    RETURN $late == "CONTACTS_SYNC_TOKEN_EXPIRED" AND $odd == "CONTACTS_SYNC_TOKEN_EXPIRED" AND $twice == ["CONTACTS_INVALID_PARAMETERS", "CONTACTS_INVALID_PARAMETERS"]
        AND $bad.all(|$one| $one == "CONTACTS_INVALID_PARAMETERS") AND $code({ books: [], initial: [contacts_book:absent] }) == "CONTACTS_NOT_FOUND";
};

-- test: lecteur et écrivain reçoivent les mêmes changements, même ôté de chez soi ; un étranger ne sait rien
-- en tant que: marie
{
    LET $a = passe:x.a;
    LET $b = passe:x.b;
    LET $read = fn::contacts_account_changes({ initial: [$a, $b] });
    LET $find = fn::contacts_card_find({ cards: [contacts_card:c5], content: true }).data;
    RETURN array::len($read.data.created) == 4 AND $find.books.level == ["read"] AND $find.items[0].content == <bytes> "chiffre" AND $find.items[0].book == $b;
};

-- test: écrivain d'un seul carnet : l'autre est introuvable, ses fiches aussi
-- en tant que: paul
{
    LET $found = fn::contacts_card_find({ cards: [contacts_card:c6, contacts_card:c5, contacts_card:inconnue] }).data;
    RETURN fn::contacts_account_changes({ initial: [passe:x.a] }).ok AND fn::contacts_account_changes({ initial: [passe:x.a, passe:x.b] }).error.code == "CONTACTS_NOT_FOUND"
        AND $found.items[0].card.name == "n6" AND $found.items[1] == { id: contacts_card:c5, book: NONE, card: NONE } AND $found.items[2] == { id: contacts_card:inconnue, book: NONE, card: NONE };
};

-- test: étranger de la même organisation
-- en tant que: lise
RETURN fn::contacts_account_list({}).data.owner == [auth_identity:lise] AND fn::contacts_account_changes({ initial: [passe:x.a] }).error.code == "CONTACTS_NOT_FOUND"
    AND fn::contacts_card_find({ cards: [contacts_card:c6], content: true }).data == { books: [], items: [{ id: contacts_card:c6, book: NONE, card: NONE, content: NONE, sealed_key: NONE }] };

-- test: autre organisation, par sa session
-- en tant que: autre
RETURN fn::contacts_account_list({}).data[0].books.book == ["x"] AND fn::contacts_account_changes({ initial: [passe:x.a] }).error.code == "CONTACTS_NOT_FOUND"
    AND fn::contacts_card_find({ cards: [contacts_card:c6] }).data.items == [{ id: contacts_card:c6, book: NONE, card: NONE }];

-- test: autre organisation, session système : le propriétaire même n'y lit rien ; droits par personne
{
    LET $as = |$name: string, $tenant: string| { identity: string::concat("auth_identity:", $name), tenant: string::concat("auth_organization:", $tenant) };
    LET $a = passe:x.a;
    LET $see = |$who: object| [fn::contacts_account_changes({ initial: [$a], person: $who }).error.code, fn::contacts_card_find({ cards: [contacts_card:c6], person: $who }).data.items[0].card.name];
    RETURN $see($as("jean", "alpha")) == [NONE, "n6"] AND $see($as("marie", "alpha")) == [NONE, "n6"]
        AND $see($as("jean", "beta")) == ["CONTACTS_NOT_FOUND", NONE] AND $see($as("marie", "beta")) == ["CONTACTS_NOT_FOUND", NONE] AND $see($as("lise", "alpha")) == ["CONTACTS_NOT_FOUND", NONE] AND $see($as("autre", "beta")) == ["CONTACTS_NOT_FOUND", NONE]
        AND array::len(fn::contacts_readable({ identity: auth_identity:paul, tenant: auth_organization:alpha }, [$a, passe:x.b])) == 1;
};

-- test: lecture bornée en octets ; ordre et doublon demandés gardés
-- en tant que: jean
{
    LET $read = fn::contacts_card_find({ cards: [contacts_card:c7, contacts_card:absente, contacts_card:c6, contacts_card:c8], content: true, max_bytes: 19 }).data.items;
    LET $code = |$given: object| fn::contacts_card_find($given).error.code;
    LET $bad = [{ cards: [] }, { cards: ["contacts_card:c7"] }, { cards: [contacts_book:x] }, {}].map($code);
    RETURN $read.id == [contacts_card:c7, contacts_card:absente, contacts_card:c6] AND $read[0].sealed_key == "enc:v2:essai:QUJD" AND $read[1].card IS NONE AND $read[2].too_long AND $read[2].content IS NONE
        AND $bad.all(|$one| $one == "CONTACTS_INVALID_PARAMETERS");
};

-- test: numéro d'arrivée posé par la garde, jamais choisi
-- attendu-erreur: CONTACTS_WRITE_FORBIDDEN
UPDATE contacts_card:c6 SET seq = book.seq + 1, create_seq = 1;

-- test: fiche reprise dix fois sous le même nom : dix lignes, une seule nommée au plus
-- en tant que: jean
{
    LET $marks = fn::essai_marques();
    LET $stones = array::len(SELECT VALUE id FROM contacts_tombstone);
    FOR $n IN 0..10 {
        fn::essai_put("b", "dix.vcf", type::record("contacts_card", string::concat("d", <string> $n)));
        fn::contacts_card_delete({ book: "b", name: "dix.vcf" });
    };
    LET $rows = (SELECT name FROM contacts_tombstone WHERE book = $marks[1].id AND seq > $marks[1].since);
    RETURN array::len($rows) == 10 AND array::len($rows.filter(|$row| $row.name IS NOT NONE)) == 1 AND array::len(SELECT VALUE id FROM contacts_tombstone) == $stones + 10
        AND fn::essai_depuis($marks) == { created: [], updated: [], destroyed: [], more: false };
};

-- préparation: les mêmes lignes, plus vieilles que leur conservation
{
    LET $old = (SELECT * OMIT id, created_at FROM contacts_tombstone);
    DELETE contacts_tombstone;
    FOR $row IN $old { CREATE contacts_tombstone CONTENT object::extend($row, { created_at: time::now() - 100d }); };
};

-- test: la purge les retire toutes, sans nom comprises, et la borne avance ; un état plus ancien ne se calcule plus
{
    LET $b = passe:x.b;
    LET $purged = fn::contacts_purge({ step: "tombstones" }).data;
    LET $seq = $b.seq;
    LET $person = { identity: "auth_identity:jean", tenant: "auth_organization:alpha" };
    LET $ask = |$since: int, $base: int| fn::contacts_account_changes({ books: [{ id: $b, since: $since, base: $base }], person: $person });
    LET $new = $ask(0, 0);
    LET $old = $ask(1, 1);
    LET $middle = $ask($seq, 1);
    LET $now = $ask($seq, $seq);
    RETURN $purged.done > 10 AND array::len(SELECT VALUE id FROM contacts_tombstone) == 0 AND $b.floor == $seq
        AND $new.ok AND $old.error.code == "CONTACTS_SYNC_TOKEN_EXPIRED" AND $middle.error.code == "CONTACTS_SYNC_TOKEN_EXPIRED" AND $now.ok;
};

-- préparation: lecture des noms en panne
{
    DEFINE FUNCTION OVERWRITE fn::auth_member_names($params: object) { RETURN fn::error_result("AUTH_PERMISSION_DENIED", "fr", {}); };
};

-- test: noms illisibles : une erreur du module, sans personne nommée, jamais des comptes sans nom
{
    LET $all = fn::contacts_account_list({ person: { identity: "auth_identity:marie", tenant: "auth_organization:alpha" } });
    RETURN !$all.ok AND $all.error.code == "CONTACTS_NAMES_UNAVAILABLE" AND !string::contains(<string> $all.error, "marie");
};
