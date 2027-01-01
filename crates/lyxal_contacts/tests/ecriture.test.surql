-- lyxal-test: assertions
-- Écritures par identifiant et états d'un compte (JMAP) : carnet nommé par son identifiant, état exigé
-- comparé dans la transaction, carnets d'avant et d'après, carnets touchés par une fiche.
--
-- identité jean: { "id": "auth_session:jean", "pv": 1, "permissions": ["contacts.access"] }
-- identité paul: { "id": "auth_session:paul", "pv": 1, "permissions": ["contacts.access"] }
-- identité lise: { "id": "auth_session:lise", "pv": 1, "permissions": ["contacts.access"] }
-- identité autre: { "id": "auth_session:autre", "pv": 1, "permissions": ["contacts.access"] }
-- identité membre: { "id": "auth_session:membre", "pv": 1, "permissions": [] }

-- préparation: carnets a (écrit par paul, jamais ouvert), b (lu par paul) et c de jean ; un carnet d'une autre organisation
{
    CREATE auth_organization:alpha CONTENT { slug: "alpha", name: "Alpha BTP" };
    CREATE auth_organization:beta CONTENT { slug: "beta", name: "Beta Bois" };
    FOR $person IN [["jean", "alpha"], ["paul", "alpha"], ["lise", "alpha"], ["membre", "alpha"], ["autre", "beta"]] {
        LET $identity = type::record("auth_identity", $person[0]);
        LET $organization = type::record("auth_organization", $person[1]);
        CREATE $identity CONTENT { schema: auth_identity_schema:default_v1, traits: { email: string::concat($person[0], "@lyxal.test") } };
        RELATE $identity->auth_member_of->$organization;
        CREATE type::record("auth_session", $person[0]) CONTENT { identity: $identity, organization: $organization, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d };
    };
    LET $jean = { identity: auth_identity:jean, tenant: auth_organization:alpha };
    LET $a = fn::contacts_book_insert($jean, "a", "A", {}).book.id;
    LET $b = fn::contacts_book_insert($jean, "b", "B", {}).book.id;
    LET $c = fn::contacts_book_insert($jean, "c", "C", {}).book.id;
    LET $x = fn::contacts_book_insert({ identity: auth_identity:autre, tenant: auth_organization:beta }, "x", "X", {}).book.id;
    RELATE auth_identity:paul->contacts_access->$a CONTENT { tenant: auth_organization:alpha, level: "write", name: "A de Jean" };
    RELATE auth_identity:paul->contacts_access->$b CONTENT { tenant: auth_organization:alpha, level: "read", name: "B de Jean" };
    DEFINE TABLE OVERWRITE passe SCHEMALESS PERMISSIONS FULL;
    CREATE passe:x SET a = $a, b = $b, c = $c, x = $x;
    DEFINE FUNCTION OVERWRITE fn::essai_put($book: any, $card: string, $extra: object) -> object {
        RETURN fn::contacts_card_put(object::extend({
            book: $book, name: string::concat($card, ".vcf"), card: string::concat("contacts_card:", $card), uid: $card, kind: "individual", display_name: "Élodie", size: 10,
            content: <bytes> "chiffre", sealed_key: "enc:v2:essai:QUJD"
        }, $extra));
    };
    -- Ce qu'un client a lu du compte de jean
    DEFINE FUNCTION OVERWRITE fn::essai_compte() -> object { RETURN fn::contacts_account_list({}).data.find(|$one| $one.owner = auth_identity:jean); };
    DEFINE FUNCTION OVERWRITE fn::essai_fiches() -> object { RETURN { owner: "auth_identity:jean", cards: (SELECT id, epoch, seq FROM fn::essai_compte().books) }; };
    DEFINE FUNCTION OVERWRITE fn::essai_carnets() -> object { RETURN { owner: "auth_identity:jean", books: (SELECT id, name, details, sort_order, subscribed, default, level FROM fn::essai_compte().books) }; };
};

-- test: fiches : l'état exigé vaut, puis ne vaut plus, même si un autre carnet du compte a seul changé
-- en tant que: jean
{
    LET $state = fn::essai_fiches();
    LET $first = fn::essai_put(passe:x.a, "f1", { account: $state });
    LET $late = fn::essai_put(passe:x.b, "f2", { account: $state }).error.code;
    LET $gone = fn::contacts_card_delete({ book: passe:x.a, name: "f1.vcf", account: $state }).error.code;
    LET $fresh = fn::essai_put(passe:x.b, "f2", { account: fn::essai_fiches() }).ok;
    RETURN $first.data.books == [{ id: passe:x.a, epoch: passe:x.a.epoch, seq: 1 }] AND $late == "CONTACTS_STATE_CHANGED" AND $gone == "CONTACTS_STATE_CHANGED" AND $fresh
        AND fn::essai_put(passe:x.b, "f3", { account: { owner: "auth_identity:jean", cards: [] } }).error.code == "CONTACTS_STATE_CHANGED"
        AND fn::essai_put(passe:x.b, "f3", { account: { owner: "auth_identity:jean" } }).ok;
};

-- test: partagé, jamais ouvert : ce qu'un client a lu d'une fiche par l'identifiant se compare
-- en tant que: paul
{
    LET $b = passe:x.b;
    LET $read = fn::essai_compte().books.find(|$one| $one.id = $b);
    LET $ask = |$seq: int| fn::contacts_expected_holds({ identity: auth_identity:paul, tenant: auth_organization:alpha }, [{ book: $b, name: "f2.vcf", seq: $seq, epoch: $read.epoch }]);
    RETURN $read.book IS NONE AND $ask(contacts_card:f2.seq) AND !$ask(99);
};

-- test: fiche déplacée : les deux carnets touchés, chacun avancé d'un numéro ; supprimée : le sien
-- en tant que: jean
{
    LET $held = [passe:x.a.seq, passe:x.b.seq];
    LET $moved = fn::essai_put(passe:x.a, "f1", { to_book: passe:x.b, account: { owner: "auth_identity:jean" } }).data.books;
    LET $left = (SELECT id, seq FROM $moved ORDER BY seq);
    LET $gone = fn::contacts_card_delete({ book: passe:x.b, name: "f1.vcf" }).data;
    RETURN $left == [{ id: passe:x.a, seq: $held[0] + 1 }, { id: passe:x.b, seq: $held[1] + 1 }] AND $gone == { card: contacts_card:f1, books: [{ id: passe:x.b, epoch: passe:x.b.epoch, seq: $held[1] + 2 }] };
};

-- test: fonctions internes : carnets du compte, état exigé, numéros atteints, résultat avec les carnets d'avant et d'après
-- en tant que: jean
{
    LET $jean = { identity: auth_identity:jean, tenant: auth_organization:alpha };
    LET $mine = { owner: auth_identity:jean };
    LET $now = fn::contacts_account_state($jean, $mine);
    LET $cards = (SELECT id, epoch, seq FROM $now);
    LET $with = fn::contacts_with_state($jean, $mine, [], { ok: 1 });
    RETURN fn::contacts_account_books($jean).book == $now AND $now.book == ["a", "b", "c"] AND fn::contacts_account_state($jean, NONE) IS NONE
        AND fn::contacts_cards_hold($jean, { owner: auth_identity:jean, cards: $cards }) AND !fn::contacts_cards_hold($jean, { owner: auth_identity:jean, cards: [$cards[0]] }) AND fn::contacts_cards_hold($jean, $mine)
        AND fn::contacts_books_hold($now, { books: array::reverse($now) }) AND !fn::contacts_books_hold($now, { books: [] }) AND fn::contacts_books_hold($now, NONE)
        AND fn::contacts_reached([$cards[0].id, $cards[0].id]) == [$cards[0]]
        AND $with == { ok: 1, account: { before: [], after: $now } } AND fn::contacts_with_state($jean, NONE, NONE, { ok: 1 }) == { ok: 1 };
};

-- test: fonctions internes : contrôle du compte et du carnet nommés par un client
RETURN fn::contacts_account_check({ owner: "auth_identity:jean", cards: [] }).valid AND !fn::contacts_account_check({ cards: [3] }).valid AND !fn::contacts_account_check({ owner: "contacts_book:a" }).valid
    AND fn::contacts_place_check("a").valid AND fn::contacts_place_check(contacts_book:a).valid AND !fn::contacts_place_check("a/b").valid AND !fn::contacts_place_check(auth_identity:jean).valid;

-- test: le carnet n'est pas dans le compte nommé, ou ce n'est pas un carnet
-- en tant que: jean
RETURN fn::essai_put(passe:x.a, "f4", { account: { owner: "auth_identity:paul" } }).error.code == "CONTACTS_NOT_FOUND" AND fn::essai_put(passe:x.a, "f4", { account: {} }).error.code == "CONTACTS_NOT_FOUND"
    AND fn::contacts_card_delete({ book: passe:x.b, name: "f2.vcf", account: { owner: "auth_identity:paul" } }).error.code == "CONTACTS_NOT_FOUND"
    AND [auth_identity:jean, 3, NONE, "a/b"].all(|$bad| fn::essai_put($bad, "f4", {}).error.code == "CONTACTS_INVALID_PARAMETERS")
    AND [{ owner: 3 }, { owner: "auth_identity:jean", cards: 3 }, { owner: "auth_identity:jean", books: ["a"] }, { inconnu: 1 }].all(|$bad| fn::essai_put("a", "f4", { account: $bad }).error.code == "CONTACTS_INVALID_PARAMETERS");

-- test: partagé, jamais ouvert, puis ôté de chez soi : une fiche s'y crée par l'identifiant ; par l'adresse, il reste introuvable
-- en tant que: paul
{
    LET $a = passe:x.a;
    LET $first = fn::essai_put($a, "p1", { account: fn::essai_fiches() }).ok;
    LET $key = fn::essai_compte().books[0].book;
    LET $off = fn::contacts_shared_set({ id: <string> $a, hidden: true }).ok;
    RETURN $first AND $off AND fn::essai_put($a, "p2", { account: fn::essai_fiches() }).ok AND fn::essai_put($key, "p3", {}).error.code == "CONTACTS_NOT_FOUND" AND fn::contacts_card_delete({ book: $a, name: "p2.vcf" }).ok;
};

-- test: lecteur : refusé ; étranger, autre organisation : introuvable, et rien n'est écrit
-- en tant que: paul
RETURN fn::essai_put(passe:x.b, "r1", {}).error.code == "CONTACTS_ACCESS_DENIED" AND fn::contacts_card_delete({ book: passe:x.b, name: "f2.vcf" }).error.code == "CONTACTS_ACCESS_DENIED"
    AND fn::contacts_book_delete({ book: passe:x.a, account: { owner: "auth_identity:jean" } }).error.code == "CONTACTS_ACCESS_DENIED"
    AND fn::contacts_book_default_set({ book: passe:x.a }).error.code == "CONTACTS_ACCESS_DENIED"
    AND fn::essai_compte().books.subscribed == [false, true];

-- test: un étranger
-- en tant que: lise
RETURN [fn::essai_put(passe:x.a, "r1", {}), fn::contacts_card_delete({ book: passe:x.a, name: "p1.vcf" }), fn::contacts_book_delete({ book: passe:x.a }), fn::contacts_book_default_set({ book: passe:x.a }), fn::contacts_book_update({ book: passe:x.a, name: "Vol" })]
    .all(|$one| $one.error.code == "CONTACTS_NOT_FOUND");

-- test: une autre organisation, dans les deux sens
-- en tant que: autre
RETURN [fn::essai_put(passe:x.a, "r1", {}), fn::contacts_book_delete({ book: passe:x.a }), fn::essai_put(passe:x.x, "r1", { account: { owner: "auth_identity:jean" } })].all(|$one| $one.error.code == "CONTACTS_NOT_FOUND");

-- test: sans le droit d'avoir des carnets
-- en tant que: membre
RETURN [fn::essai_put(passe:x.a, "r1", { account: { owner: "auth_identity:jean" } }), fn::contacts_book_create({ book: "m", account: { owner: "auth_identity:membre" } }), fn::contacts_book_delete({ book: passe:x.a })].all(|$one| $one.error.code == "CONTACTS_PERMISSION_DENIED");

-- test: rien de tout cela n'a été écrit
RETURN !record::exists(contacts_card:r1) AND passe:x.a.card_count == 1 AND passe:x.x.card_count == 0;

-- test: carnets : avant et après chaque écriture ; l'état exigé vaut puis ne vaut plus
-- en tant que: jean
{
    LET $state = fn::essai_carnets();
    LET $made = fn::contacts_book_create({ book: "neuf", name: "Neuf", description: "Essai", sort_order: 2, account: $state }).data;
    LET $late = [fn::contacts_book_create({ book: "non", account: $state }), fn::contacts_book_update({ book: passe:x.a, name: "A2", account: $state }), fn::contacts_book_delete({ book: passe:x.a, account: $state }), fn::contacts_book_default_set({ book: passe:x.b, account: $state })];
    LET $named = fn::contacts_book_update({ book: $made.id, name: "Nommé", account: fn::essai_carnets() }).data.account;
    LET $chosen = fn::contacts_book_default_set({ book: $made.id, account: fn::essai_carnets() }).data.account;
    LET $removed = fn::contacts_book_delete({ book: $made.id, if_empty: true, account: fn::essai_carnets() }).data.account;
    RETURN $made.account.before.book == ["a", "b", "c"] AND $made.account.after.book == ["a", "b", "c", "neuf"] AND $late.all(|$one| $one.error.code == "CONTACTS_STATE_CHANGED")
        AND $named.before == $made.account.after AND $named.after[3].{ id, name, details, sort_order } == { id: $made.id, name: "Nommé", details: $made.account.after[3].details, sort_order: 2 }
        AND $chosen.before.default == [true, false, false, false] AND $chosen.after.default == [false, false, false, true]
        AND $removed.before == $chosen.after AND $removed.after == $made.account.before AND fn::essai_carnets() == $state;
};

-- test: l'écriture d'une fiche ne change pas l'état des carnets
-- en tant que: jean
{
    LET $state = fn::essai_carnets();
    RETURN fn::essai_put(passe:x.c, "c1", {}).ok AND fn::contacts_book_update({ book: passe:x.c, sort_order: 3, account: $state }).ok
        AND fn::contacts_book_delete({ book: passe:x.c, if_empty: true, account: fn::essai_carnets() }).error.code == "CONTACTS_BOOK_NOT_EMPTY";
};

-- test: première écriture d'une personne sans carnet : son compte vide est un état exigible
-- en tant que: lise
{
    LET $made = fn::contacts_book_create({ book: "premier", account: { owner: "auth_identity:lise", books: [] } }).data.account;
    RETURN $made.before == [] AND $made.after.{ book, default } == [{ book: "premier", default: true }] AND fn::contacts_book_create({ book: "autre", account: { owner: "auth_identity:lise", books: [] } }).error.code == "CONTACTS_STATE_CHANGED";
};
