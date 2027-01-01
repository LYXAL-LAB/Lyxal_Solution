-- lyxal-test: assertions
-- Écriture par identifiant (JMAP) : champs en clair d'une fiche, écriture qui déplace, UID unique chez un
-- propriétaire, fiches légères par pages, rang, abonnement et choix par défaut d'un carnet.
--
-- identité jean: { "id": "auth_session:jean", "pv": 1, "permissions": ["contacts.access"] }
-- identité jean_beta: { "id": "auth_session:jean_beta", "pv": 1, "permissions": ["contacts.access"] }
-- identité marie: { "id": "auth_session:marie", "pv": 1, "permissions": ["contacts.access"] }
-- identité paul: { "id": "auth_session:paul", "pv": 1, "permissions": ["contacts.access"] }
-- identité autre: { "id": "auth_session:autre", "pv": 1, "permissions": ["contacts.access"] }
-- identité membre: { "id": "auth_session:membre", "pv": 1, "permissions": [] }

-- préparation: jean a trois carnets (a : écrit par paul, b : lu par marie, prive) et un autre dans beta, où il est aussi membre
{
    CREATE auth_organization:alpha CONTENT { slug: "alpha", name: "Alpha BTP" };
    CREATE auth_organization:beta CONTENT { slug: "beta", name: "Beta Bois" };
    FOR $person IN [["jean", "alpha"], ["marie", "alpha"], ["paul", "alpha"], ["membre", "alpha"], ["autre", "beta"]] {
        LET $identity = type::record("auth_identity", $person[0]);
        LET $organization = type::record("auth_organization", $person[1]);
        CREATE $identity CONTENT { schema: auth_identity_schema:default_v1, traits: { email: string::concat($person[0], "@lyxal.test") } };
        RELATE $identity->auth_member_of->$organization;
        CREATE type::record("auth_session", $person[0]) CONTENT { identity: $identity, organization: $organization, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d };
    };
    RELATE auth_identity:jean->auth_member_of->auth_organization:beta;
    CREATE auth_session:jean_beta CONTENT { identity: auth_identity:jean, organization: auth_organization:beta, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d };
    LET $jean = { identity: auth_identity:jean, tenant: auth_organization:alpha };
    LET $a = fn::contacts_book_insert($jean, "a", "A", {}).book.id;
    LET $b = fn::contacts_book_insert($jean, "b", "B", {}).book.id;
    LET $prive = fn::contacts_book_insert($jean, "prive", "Privé", { sort_order: 7 }).book.id;
    LET $beta = fn::contacts_book_insert({ identity: auth_identity:jean, tenant: auth_organization:beta }, "a", "A de beta", {}).book.id;
    LET $x = fn::contacts_book_insert({ identity: auth_identity:autre, tenant: auth_organization:beta }, "x", "X", {}).book.id;
    LET $mine = fn::contacts_book_insert({ identity: auth_identity:paul, tenant: auth_organization:alpha }, "mien", "Paul", {}).book.id;
    RELATE auth_identity:paul->contacts_access->$a CONTENT { tenant: auth_organization:alpha, level: "write", name: "A de Jean" };
    RELATE auth_identity:marie->contacts_access->$b CONTENT { tenant: auth_organization:alpha, level: "read", name: "B de Jean" };
    DEFINE TABLE OVERWRITE passe SCHEMALESS PERMISSIONS FULL;
    CREATE passe:x SET a = $a, b = $b, prive = $prive, beta = $beta, x = $x, mine = $mine;
    DEFINE FUNCTION OVERWRITE fn::essai_put($book: string, $card: string, $extra: object) -> object {
        RETURN fn::contacts_card_put(object::extend({
            book: $book, name: string::concat($card, ".vcf"), card: string::concat("contacts_card:", $card), uid: $card, kind: "individual", display_name: "Élodie", size: 10,
            content: <bytes> "chiffre", sealed_key: "enc:v2:essai:QUJD"
        }, $extra));
    };
    DEFINE FUNCTION OVERWRITE fn::essai_compte($book: record) -> bool {
        LET $rows = (SELECT seq, size FROM contacts_card WHERE book = $book);
        RETURN $book.card_count == array::len($rows) AND $book.total_size == math::sum($rows.size) AND $rows.all(|$one| $one.seq <= $book.seq) AND array::len(SELECT VALUE id FROM contacts_body WHERE book = $book) == array::len($rows);
    };
};

-- test: champs en clair : sorte, prénom, nom, dates de la fiche ; membres d'un groupe
-- en tant que: jean
{
    LET $clear = { given: "Élodie", surname: "Martin", card_created: d"2020-01-02T03:04:05Z", card_updated: d"2021-01-02T03:04:05Z", organization: "Alpha", emails: ["e@exemple.test"] };
    LET $kinds = ["individual", "group", "org", "location", "device", "application"];
    LET $done = [
        fn::essai_put("a", "c1", object::extend($clear, { kind: "org" })).ok,
        fn::essai_put("a", "g1", { kind: "group", members: ["c1", "ailleurs"] }).ok
    ];
    LET $read = fn::contacts_card_scan({ books: [passe:x.a] }).data;
    -- Une valeur absente d'une nouvelle écriture disparaît
    LET $again = fn::essai_put("a", "c1", {}).ok;
    RETURN $done == [true, true] AND $read.next IS NONE AND $read.items == [
            { id: contacts_card:c1, book: passe:x.a, uid: "c1", kind: "org", display_name: "Élodie", given: "Élodie", surname: "Martin", organization: "Alpha", emails: ["e@exemple.test"], members: [], created: d"2020-01-02T03:04:05Z", updated: d"2021-01-02T03:04:05Z", size: 10, clear_bytes: 105, seq: 1 },
            { id: contacts_card:g1, book: passe:x.a, uid: "g1", kind: "group", display_name: "Élodie", given: NONE, surname: NONE, organization: NONE, emails: [], members: ["c1", "ailleurs"], created: NONE, updated: NONE, size: 10, clear_bytes: 147, seq: 2 }]
        AND $again AND contacts_card:c1.{ given, surname, card_created, card_updated } == { given: NONE, surname: NONE, card_created: NONE, card_updated: NONE }
        AND $kinds.all(|$kind| fn::essai_put("prive", string::concat("k", $kind), { kind: $kind }).ok);
};

-- test: écriture qui déplace : nouveau texte, nouveau carnet, une pierre tombale, numéro d'arrivée neuf, compteurs justes
-- en tant que: jean
{
    LET $done = fn::essai_put("a", "c1", { to_book: "b", display_name: "Zoé", size: 12, content: <bytes> "neuf", expected: [{ book: "a", name: "c1.vcf", seq: 3 }] });
    LET $card = (SELECT * FROM ONLY contacts_card:c1);
    LET $body = (SELECT book, content FROM ONLY contacts_body:c1);
    RETURN $done.data.{ created, seq } == { created: false, seq: 1 } AND $done.data.epoch == passe:x.b.epoch
        AND $card.{ book, name, display_name, seq, create_seq, size } == { book: passe:x.b, name: "c1.vcf", display_name: "Zoé", seq: 1, create_seq: 1, size: 12 }
        AND $body == { book: passe:x.b, content: <bytes> "neuf" } AND fn::essai_compte(passe:x.a) AND fn::essai_compte(passe:x.b)
        AND (SELECT name, card, create_seq FROM contacts_tombstone WHERE book = passe:x.a) == [{ name: "c1.vcf", card: contacts_card:c1, create_seq: 1 }]
        -- Même carnet nommé deux fois : une simple écriture
        AND fn::essai_put("b", "c1", { to_book: "b" }).data.seq == 2;
};

-- test: nom pris à l'arrivée : celui de l'identifiant ; pris aussi : refus sans rien écrire
-- en tant que: jean
{
    fn::essai_put("a", "d1", { name: "pris.vcf" });
    fn::essai_put("b", "d2", { name: "pris.vcf" });
    LET $renamed = fn::essai_put("a", "d1", { name: "pris.vcf", to_book: "b" }).ok;
    fn::essai_put("a", "d3", { name: "pris.vcf" });
    fn::essai_put("b", "d4", { name: "d3.vcf" });
    LET $seq = [passe:x.a.seq, passe:x.b.seq];
    RETURN $renamed AND contacts_card:d1.{ book, name } == { book: passe:x.b, name: "d1.vcf" }
        AND fn::essai_put("a", "d3", { name: "pris.vcf", to_book: "b" }).error.code == "CONTACTS_NAME_EXISTS" AND [passe:x.a.seq, passe:x.b.seq] == $seq;
};

-- test: déplacement refusé : fiche absente, carnet inconnu, UID déjà à l'arrivée, état périmé
-- en tant que: jean
{
    fn::essai_put("b", "e2", { uid: "double" });
    fn::essai_put("a", "e1", { uid: "double" });
    RETURN fn::essai_put("a", "neuf", { to_book: "b" }).error.code == "CONTACTS_CARD_NOT_FOUND" AND fn::essai_put("a", "e1", { uid: "double", to_book: "zz" }).error.code == "CONTACTS_NOT_FOUND"
        AND fn::essai_put("a", "e1", { uid: "double", to_book: "b" }).error == fn::error_result("CONTACTS_UID_CONFLICT", "fr", { name: "e2.vcf", card: "contacts_card:e2" }).error
        AND fn::essai_put("a", "e1", { uid: "double", to_book: "prive", expected: [{ book: "a", name: "e1.vcf", seq: 1 }] }).error.code == "CONTACTS_CHANGED"
        AND contacts_card:e1.book == passe:x.a;
};

-- test: UID unique chez un propriétaire : refusé dans un autre carnet, avec la fiche ; un double déjà là se modifie et change de carnet
-- en tant que: jean
{
    LET $twin = fn::essai_put("prive", "u1", { uid: "g1", unique_uid: true });
    LET $here = fn::essai_put("a", "u2", { uid: "g1", unique_uid: true });
    RETURN $twin.error.code == "CONTACTS_UID_EXISTS" AND $twin.error.details == { card: "contacts_card:g1" } AND $here.error.code == "CONTACTS_UID_EXISTS"
        AND !record::exists(contacts_card:u1) AND fn::essai_put("prive", "u3", { uid: "libre", unique_uid: true }).ok
        AND fn::essai_put("a", "e1", { uid: "double", unique_uid: true }).ok AND fn::essai_put("a", "e1", { uid: "double", unique_uid: true, to_book: "prive" }).ok;
};

-- test: UID seul : l'arrivée d'une fiche prend le tour du propriétaire, une modification non, une écriture ordinaire jamais
-- en tant que: jean
{
    LET $done = [fn::essai_put("a", "t1", { unique_uid: true }).ok, fn::essai_put("a", "t1", { unique_uid: true }).ok, fn::essai_put("a", "t1", { unique_uid: true, to_book: "b" }).ok, contacts_card:t1.alone,
        fn::essai_put("b", "t1", {}).ok, contacts_card:t1.alone IS NONE, fn::essai_put("a", "t2", {}).ok];
    RETURN $done == [true, true, true, true, true, true, true];
};

-- test: les tours pris : trois carnets, puis u3, e1 arrivé dans « prive », t1 deux fois
RETURN (SELECT VALUE taken FROM ONLY contacts_turn WHERE place = auth_identity:jean AND tenant = auth_organization:alpha LIMIT 1) == 7;

-- préparation: paul ouvre ses carnets partagés ; l'adresse du carnet a chez lui est notée
{
    LET $paul = { identity: auth_identity:paul, tenant: auth_organization:alpha };
    LET $view = fn::contacts_share_open($paul, fn::contacts_shared($paul)[0]);
    UPDATE passe:x SET chez_paul = $view.key;
};

-- test: un carnet que la personne ne lit pas ne lui apprend rien : l'UID du carnet privé de jean ne se devine pas
-- en tant que: paul
{
    LET $key = passe:x.chez_paul;
    LET $secret = fn::essai_put($key, "p1", { uid: "libre", unique_uid: true });
    LET $seen = fn::essai_put($key, "p2", { uid: "g1", unique_uid: true });
    -- Chez lui, un UID connu de jean seulement est libre ; en changeant de propriétaire, il est relu
    LET $own = fn::essai_put("mien", "p3", { uid: "g1", unique_uid: true });
    LET $arrives = fn::essai_put("mien", "p3", { uid: "g1", unique_uid: true, to_book: $key });
    RETURN $secret.ok AND $seen.error.details == { card: "contacts_card:g1" } AND $own.ok AND $arrives.error.code == "CONTACTS_UID_EXISTS";
};

-- test: écrire dans le carnet d'arrivée est exigé : un lecteur ne déplace rien vers lui ; autre organisation : carnet inconnu
-- en tant que: marie
{
    fn::contacts_home_open({});
    LET $shared = fn::contacts_account_list({}).data[1].books[0];
    fn::essai_put("contacts", "m1", {});
    RETURN $shared.level == "read" AND fn::essai_put("contacts", "m1", { to_book: $shared.book }).error.code == "CONTACTS_ACCESS_DENIED"
        AND fn::essai_put($shared.book, "c1", { to_book: "contacts" }).error.code == "CONTACTS_ACCESS_DENIED";
};

-- test: autre organisation : l'écriture ne voit que les carnets de l'organisation active ; l'UID d'alpha est libre dans beta
-- en tant que: jean_beta
RETURN fn::essai_put("a", "z1", { uid: "g1", unique_uid: true }).ok AND contacts_card:z1.book == passe:x.beta
    AND fn::essai_put("a", "z1", { uid: "g1", to_book: "prive" }).error.code == "CONTACTS_NOT_FOUND"
    AND fn::contacts_uid_holder({ identity: auth_identity:jean, tenant: auth_organization:beta }, auth_identity:jean, "c1", contacts_card:z1) IS NONE;

-- test: fiches légères par pages : toutes, une fois, quelle que soit la page ; carnets vides passés
-- en tant que: jean
{
    LET $books = [passe:x.a, passe:x.b, passe:x.prive];
    LET $all = (SELECT VALUE id FROM contacts_card WHERE book IN $books ORDER BY id);
    LET $sizes = [1, 2, 3, 5, 7, 100].map(|$limit| {
        LET $end = array::fold(<array> 0..60, { got: [], after: NONE, open: true, most: 0 }, |$acc, $n| {
            IF !$acc.open { RETURN $acc; };
            LET $page = fn::contacts_card_scan(IF $acc.after IS NONE { { books: $books, limit: $limit } } ELSE { { books: $books, limit: $limit, after: $acc.after } }).data;
            RETURN { got: array::concat($acc.got, $page.items.id), after: $page.next, open: $page.next IS NOT NONE, most: math::max([$acc.most, array::len($page.items)]) };
        });
        RETURN !$end.open AND $end.most <= $limit AND array::sort($end.got) == $all;
    });
    RETURN array::len($all) > 12 AND $sizes == [true, true, true, true, true, true];
};

-- test: fiches légères par pages d'octets : toutes, une fois ; chaque page tient ou n'a qu'une fiche
-- en tant que: jean
{
    LET $books = [passe:x.b, passe:x.a, passe:x.prive];
    LET $all = (SELECT VALUE id FROM contacts_card WHERE book IN $books ORDER BY id);
    LET $weigh = |$items: array| math::sum(SELECT VALUE bytes::len(<bytes> string::concat(uid, display_name, given ?? "", surname ?? "", organization ?? "", array::join(emails, ""), array::join(members, ""))) + 64 * (array::len(emails) + array::len(members)) FROM $items);
    LET $read = |$asked: object| array::fold(<array> 0..60, { got: [], after: NONE, open: true, fits: true }, |$acc, $n| {
        IF !$acc.open { RETURN $acc; };
        LET $page = fn::contacts_card_scan(IF $acc.after IS NONE { $asked } ELSE { object::extend($asked, { after: $acc.after }) }).data;
        LET $fits = math::sum($page.items.clear_bytes) == $weigh($page.items) AND (array::len($page.items) <= 1 OR $weigh($page.items) <= $asked.max_bytes);
        RETURN { got: array::concat($acc.got, $page.items.id), after: $page.next, open: $page.next IS NOT NONE, fits: $acc.fits AND $fits };
    });
    LET $pages = [1, 20, 60, 200].map(|$bytes| $read({ books: $books, limit: 5, max_bytes: $bytes }));
    LET $double = $read({ books: $books, uid: "double", max_bytes: 1 });
    RETURN $pages.all(|$one| !$one.open AND $one.fits AND array::sort($one.got) == $all)
        AND !$double.open AND array::sort($double.got) == [contacts_card:e1, contacts_card:e2]
        AND fn::contacts_card_scan({ books: $books, max_bytes: 2097153 }).error.code == "CONTACTS_INVALID_PARAMETERS";
};

-- test: page coupée : dans l'ordre des carnets puis des numéros, une fiche au moins, suite de la dernière rendue
-- en tant que: jean
{
    LET $one = |$id: string, $book: string, $seq: int| { id: $id, book: $book, seq: $seq, uid: $id, display_name: "1234", emails: ["a@b.c"], members: [], clear_bytes: 74 };
    LET $rows = [$one("c", "deux", 1), $one("b", "un", 7), $one("a", "un", 3)];
    -- 74 octets chacune : 1 d'UID, 4 de nom, 5 d'adresse et 64 pour cette adresse
    LET $cut = |$most: int| { LET $page = fn::contacts_cards_page(["un", "deux"], $rows, { book: "deux", seq: 9 }, $most); RETURN [$page.items.id, $page.next]; };
    RETURN $cut(222) == [["c", "b", "a"], { book: "deux", seq: 9 }] AND $cut(221) == [["a", "b"], { book: "un", seq: 7 }] AND $cut(1) == [["a"], { book: "un", seq: 3 }];
};

-- test: le poids d'une fiche vient de ce qu'elle a en clair, jamais de qui l'écrit
{
    LET $one = (SELECT VALUE id FROM contacts_card WHERE string::len(display_name) > 0 LIMIT 1)[0];
    LET $held = $one.clear_bytes;
    UPDATE $one SET seq = book.seq + 1, clear_bytes = 0;
    LET $same = $one.clear_bytes;
    UPDATE $one SET seq = book.seq + 1, display_name += "é";
    LET $more = $one.clear_bytes;
    UPDATE $one SET seq = book.seq + 1, display_name = string::slice(display_name, 0, string::len(display_name) - 1);
    RETURN $held > 0 AND $same == $held AND $more == $held + 2 AND $one.clear_bytes == $held;
};

-- test: fiches légères par UID, dans chaque carnet ; entrées refusées
-- en tant que: jean
{
    LET $books = [passe:x.a, passe:x.b, passe:x.prive];
    LET $found = fn::contacts_card_scan({ books: $books, uid: "double" }).data;
    LET $bad = [{ books: [] }, { books: [passe:x.a, passe:x.a] }, { books: ["a"] }, { books: $books, limit: 5001 }, { books: $books, after: { book: passe:x.beta, seq: 0 } }, { books: $books, after: { book: passe:x.a } }];
    RETURN array::sort($found.items.id) == [contacts_card:e1, contacts_card:e2] AND $found.next IS NONE AND fn::contacts_card_scan({ books: $books, uid: "absent" }).data.items == []
        AND $bad.all(|$one| fn::contacts_card_scan($one).error.code == "CONTACTS_INVALID_PARAMETERS");
};

-- test: fiches légères : ni le carnet d'un autre, ni celui d'une autre organisation, même mêlé au sien
-- en tant que: marie
RETURN [[passe:x.a], [passe:x.b, passe:x.prive], [passe:x.x], [passe:x.beta]].all(|$books| fn::contacts_card_scan({ books: $books }).error.code == "CONTACTS_NOT_FOUND")
    AND fn::contacts_card_scan({ books: [passe:x.b] }).data.items.id CONTAINS contacts_card:c1;

-- test: au nom de quelqu'un : session système seule, avec les droits de cette personne dans cette organisation
{
    LET $of = |$name: string, $tenant: string, $book: record| fn::contacts_card_scan({ books: [$book], person: { identity: string::concat("auth_identity:", $name), tenant: string::concat("auth_organization:", $tenant) } });
    LET $mine = $of("marie", "alpha", passe:x.b);
    LET $refused = [$of("marie", "alpha", passe:x.a), $of("jean", "beta", passe:x.a), $of("jean", "alpha", passe:x.beta), $of("autre", "beta", passe:x.b)];
    RETURN $mine.ok AND array::len($mine.data.items) == passe:x.b.card_count AND $refused.all(|$one| $one.error.code == "CONTACTS_NOT_FOUND");
};

-- test: refusé sans le droit d'avoir des carnets
-- en tant que: membre
RETURN [fn::contacts_card_scan({ books: [passe:x.a] }), fn::contacts_card_scan({ books: [passe:x.a], person: { identity: "auth_identity:jean", tenant: "auth_organization:alpha" } }),
    fn::contacts_book_default_set({ book: "a" }), fn::contacts_book_update({ book: passe:x.a })].all(|$one| $one.error.code == "CONTACTS_PERMISSION_DENIED");

-- test: rang d'un carnet : à la création, puis changé ; bornes
-- en tant que: jean
{
    LET $rank = |$key: string| fn::contacts_account_list({}).data[0].books.find(|$one| $one.book = $key).sort_order;
    LET $first = [$rank("a"), $rank("prive")];
    LET $made = fn::contacts_book_create({ book: "range", sort_order: 3 }).ok;
    LET $changed = fn::contacts_book_update({ book: "a", sort_order: 9 }).ok;
    LET $kept = fn::contacts_book_update({ book: "a", name: "A bis" }).ok;
    RETURN $first == [0, 7] AND $made AND $rank("range") == 3 AND $changed AND $kept AND $rank("a") == 9
        AND [-1, 2147483648, "x"].all(|$bad| fn::contacts_book_update({ book: "a", sort_order: $bad }).error.code == "CONTACTS_INVALID_PARAMETERS" AND fn::contacts_book_create({ book: "non", sort_order: $bad }).error.code == "CONTACTS_INVALID_PARAMETERS");
};

-- test: carnet par défaut : le plus ancien, puis le dernier choisi ; supprimé, le choix d'avant revaut
-- en tant que: jean
{
    LET $default = || fn::contacts_account_list({}).data[0].books.filter(|$one| $one.default).book;
    LET $first = $default();
    LET $one = fn::contacts_book_default_set({ book: "b" });
    LET $second = $default();
    fn::contacts_book_default_set({ book: "range" });
    LET $third = $default();
    LET $gone = fn::contacts_book_delete({ book: "range", if_empty: true }).ok;
    RETURN $first == ["a"] AND $one.data == { book: passe:x.b } AND $second == ["b"] AND $third == ["range"] AND $gone AND $default() == ["b"]
        AND fn::contacts_book_default_set({ book: "zz" }).error.code == "CONTACTS_NOT_FOUND" AND fn::contacts_book_default_set({}).error.code == "CONTACTS_INVALID_PARAMETERS";
};

-- test: le choix d'une personne vaut dans une organisation ; ailleurs, l'adresse n'est pas la même
-- en tant que: jean_beta
RETURN fn::contacts_account_list({}).data[0].books.{ book, default } == [{ book: "a", default: true }] AND fn::contacts_book_default_set({ book: "b" }).error.code == "CONTACTS_NOT_FOUND";

-- test: le carnet d'un autre ne se choisit pas
-- en tant que: paul
RETURN fn::contacts_book_default_set({ book: passe:x.chez_paul }).error.code == "CONTACTS_ACCESS_DENIED";

-- test: suppression refusée s'il reste des contacts, et rien ne change
-- en tant que: jean
RETURN fn::contacts_book_delete({ book: "prive", if_empty: true }).error.code == "CONTACTS_BOOK_NOT_EMPTY" AND fn::contacts_book_get({ book: "prive" }).ok
    AND fn::contacts_book_delete({ book: "prive" }).ok;

-- préparation: partage neuf du carnet b à paul, jamais ouvert ; un partage de x (beta) écrit en direct, sans effet
{
    LET $b = passe:x.b;
    RELATE auth_identity:paul->contacts_access->$b CONTENT { tenant: auth_organization:alpha, level: "read", name: "B de Jean" };
};

-- test: abonnement par identifiant : un partage jamais ouvert reçoit sa vue, s'ôte et se remontre ; une seule vue
-- en tant que: paul
{
    LET $b = passe:x.b;
    LET $subscribed = || fn::contacts_account_list({}).data[1].books.find(|$one| $one.id = $b).subscribed;
    LET $first = $subscribed();
    LET $off = fn::contacts_book_update({ book: $b, subscribed: false, sort_order: 4, name: "Chez Jean" });
    LET $hidden = $subscribed();
    LET $unseen = fn::contacts_book_get({ book: $off.data.book }).error.code;
    LET $kept = fn::contacts_book_update({ book: $b, sort_order: 5 }).ok AND $subscribed() == false;
    LET $on = fn::contacts_book_update({ book: $b, subscribed: true });
    RETURN $first AND $off.data.name == "Chez Jean" AND $hidden == false AND $unseen == "CONTACTS_NOT_FOUND" AND $kept AND $on.data.book == $off.data.book AND $subscribed()
        AND fn::contacts_book_get({ book: $on.data.book }).ok AND array::len(SELECT VALUE id FROM contacts_view WHERE book = $b AND identity = auth_identity:paul) == 1;
};

-- test: son propre carnet reste chez soi
-- en tant que: jean
RETURN fn::contacts_book_update({ book: "a", subscribed: false }).error.code == "CONTACTS_INVALID_PARAMETERS" AND fn::contacts_book_update({ book: "a", subscribed: true }).ok
    AND fn::contacts_book_update({ book: passe:x.a, name: "A ter" }).data.name == "A ter"
    AND [{}, { book: NONE }, { book: auth_identity:jean }].all(|$bad| fn::contacts_book_update($bad).error.code == "CONTACTS_INVALID_PARAMETERS");

-- test: par identifiant : carnet non partagé, d'une autre organisation ou supprimé : introuvable, sans vue créée
-- en tant que: marie
{
    LET $count = array::len(SELECT VALUE id FROM contacts_view WHERE identity = auth_identity:marie);
    RETURN [passe:x.a, passe:x.x, passe:x.beta, passe:x.prive].all(|$id| fn::contacts_book_update({ book: $id, sort_order: 1 }).error.code == "CONTACTS_NOT_FOUND")
        AND array::len(SELECT VALUE id FROM contacts_view WHERE identity = auth_identity:marie) == $count;
};

-- test: une personne n'ouvre pas dans une organisation ce qu'on lui partage dans une autre
{
    LET $b = passe:x.b;
    RETURN fn::contacts_book_open({ identity: auth_identity:marie, tenant: auth_organization:beta }, $b) IS NONE AND fn::contacts_book_open({ identity: auth_identity:jean, tenant: auth_organization:beta }, $b) IS NONE
        AND fn::contacts_book_open({ identity: auth_identity:jean, tenant: auth_organization:alpha }, $b).level == "owner" AND fn::contacts_cards_light([{ id: 1, name: "n", uid: "u" }])[0].uid == "u";
};
