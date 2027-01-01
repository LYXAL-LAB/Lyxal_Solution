-- lyxal-test: assertions
-- Contacts : écriture, remplacement, UID, états lus, sortes, limites, suppression, déplacement, lecture par
-- nom, par période, synchronisation, maintenance, nouvelle époque ; compteurs vérifiés à chaque étape.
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

-- préparation: carnets de jean
{
    LET $p = { identity: auth_identity:jean, tenant: auth_organization:alpha };
    fn::contacts_book_insert($p, "a", "A", {});
    fn::contacts_book_insert($p, "b", "B", {});
};

-- test: écriture d'un contact : numéro 1, texte rendu à l'identique
-- en tant que: jean
{
    LET $made = fn::essai_put("a", "un.vcf", { expected: [{ book: "a", name: "un.vcf", absent: true }] });
    LET $read = fn::contacts_card_get_many({ book: "a", names: ["absent.vcf", "un.vcf"], content: true }).data;
    LET $c = fn::contacts_book_get({ book: "a" }).data;
    RETURN $made.ok AND $made.data == { created: true, epoch: $c.epoch, seq: 1, books: [{ id: $c.id, epoch: $c.epoch, seq: 1 }] } AND $c.{ seq, card_count, total_size } == { seq: 1, card_count: 1, total_size: 100 }
        AND $read.epoch == $c.epoch AND $read.items[0] == { name: "absent.vcf", card: NONE, content: NONE, sealed_key: NONE } AND $read.items[1].card.{ uid, seq, size } == { uid: "un.vcf", seq: 1, size: 100 }
        AND $read.items[1].content == <bytes> "chiffre" AND $read.items[1].sealed_key == "enc:v2:essai:QUJD" AND fn::essai_contact("a", "un.vcf").content == NONE;
};

-- test: lecture bornée : le texte de trop n'est pas lu et clôt la réponse
-- en tant que: jean
{
    LET $read = |$names: array, $max: int| fn::contacts_card_get_many({ book: "a", names: $names, content: true, max_bytes: $max }).data.items;
    LET $two = $read(["un.vcf", "absent.vcf", "un.vcf", "un.vcf"], 199);
    LET $none = $read(["un.vcf", "un.vcf"], 99);
    LET $one = $read(["un.vcf"], 100);
    RETURN array::len($two) == 3 AND $two[0].content == <bytes> "chiffre" AND $two[0].too_long == NONE AND $two[1] == { name: "absent.vcf", card: NONE, content: NONE, sealed_key: NONE }
        AND $two[2].too_long AND $two[2].card.size == 100 AND $two[2].content == NONE
        AND array::len($read(["un.vcf", "un.vcf"], 200)) == 2 AND $one[0].content != NONE AND $none.too_long == [true];
};

-- test: remplacement : même fiche exigée, numéro avancé, volume juste
-- en tant que: jean
{
    LET $old = fn::essai_contact("a", "un.vcf").card;
    LET $id = <string> $old.id;
    LET $wrong = fn::essai_put("a", "un.vcf", {}).error.code;
    LET $late = fn::essai_put("a", "un.vcf", { card: $id, expected: [{ book: "a", name: "un.vcf", seq: 9 }] }).error.code;
    LET $done = fn::essai_put("a", "un.vcf", { card: $id, size: 40, content: <bytes> "deux", expected: [{ book: "a", name: "un.vcf", seq: 1, modified_at: $old.modified_at }] });
    LET $c = fn::contacts_book_get({ book: "a" }).data;
    RETURN $wrong == "CONTACTS_CHANGED" AND $late == "CONTACTS_CHANGED" AND $done.data.{ created, seq } == { created: false, seq: 2 } AND $c.{ seq, card_count, total_size } == { seq: 2, card_count: 1, total_size: 40 };
};

-- test: UID unique dans le carnet, inchangé au remplacement ; permis dans un autre carnet
-- en tant que: jean
{
    LET $id = <string> fn::essai_contact("a", "un.vcf").card.id;
    RETURN fn::essai_put("a", "deux.vcf", { uid: "un.vcf" }).error.{ code, details } == { code: "CONTACTS_UID_CONFLICT", details: { name: "un.vcf", card: $id } }
        AND fn::essai_put("a", "un.vcf", { card: $id, uid: "autre" }).error.{ code, details } == { code: "CONTACTS_UID_CONFLICT", details: { name: "un.vcf", card: $id } }
        AND fn::essai_put("b", "un.vcf", { uid: "un.vcf" }).ok
        AND fn::essai_put("a", "vole.vcf", { card: $id }).error.code == "CONTACTS_CHANGED";
};

-- test: refus : taille, entrées
-- en tant que: jean
RETURN fn::essai_put("a", "gros.vcf", { size: 1048577 }).error.code == "CONTACTS_CARD_TOO_LARGE"
    AND [{ sealed_key: "en clair" }, { kind: "robot" }, { size: 0 }, { emails: [1] }, { emails: "a@b.test" }, { display_name: NONE }, { content: "texte" }, { name: "a/b" }]
        .all(|$bad| fn::essai_put("a", "x.vcf", $bad).error.code == "CONTACTS_INVALID_PARAMETERS");

-- test: autre personne : introuvable, aucune fiche ni texte visibles
-- en tant que: marie
RETURN fn::essai_put("a", "x.vcf", {}).error.code == "CONTACTS_NOT_FOUND" AND array::len(SELECT * FROM contacts_card) == 0
    AND array::len(SELECT * FROM contacts_body) == 0 AND array::len(DELETE contacts_card RETURN BEFORE) == 0
    AND [fn::contacts_card_get_many({ book: "a", names: ["un.vcf"] }), fn::contacts_card_list({ book: "a" }), fn::contacts_changes({ book: "a", initial: true }), fn::contacts_card_delete({ book: "a", name: "un.vcf" }), fn::contacts_card_move({ book: "a", name: "un.vcf", to_book: "b", to_name: "z.vcf" })]
        .all(|$r| $r.error.code == "CONTACTS_NOT_FOUND");

-- test: suppression puis renaissance : pierre tombale posée puis retirée
-- en tant que: jean
{
    fn::essai_put("a", "ephemere.vcf", {});
    LET $since = fn::contacts_book_get({ book: "a" }).data;
    LET $gone = fn::contacts_card_delete({ book: "a", name: "ephemere.vcf", expected: [{ book: "a", name: "ephemere.vcf", seq: $since.seq }] });
    LET $seen = fn::contacts_changes({ book: "a", epoch: $since.epoch, since: $since.seq }).data;
    fn::essai_put("a", "ephemere.vcf", {});
    LET $back = fn::contacts_changes({ book: "a", epoch: $since.epoch, since: $since.seq }).data;
    RETURN $gone.ok AND $seen.changes == [{ name: "ephemere.vcf", seq: $since.seq + 1 }] AND $seen.seq == $since.seq + 1 AND !$seen.more
        AND array::len($back.changes) == 1 AND $back.changes[0].card.seq == $since.seq + 2
        AND fn::contacts_card_delete({ book: "a", name: "absent.vcf" }).error.code == "CONTACTS_CARD_NOT_FOUND"
        AND fn::contacts_card_delete({ book: "a", name: "un.vcf", expected: [{ book: "a", name: "un.vcf", seq: 99 }] }).error.code == "CONTACTS_CHANGED";
};

-- test: déplacement : refus, puis remplacement de la destination
-- en tant que: jean
{
    LET $a = fn::contacts_book_get({ book: "a" }).data;
    LET $b = fn::contacts_book_get({ book: "b" }).data;
    LET $m = { book: "a", name: "un.vcf", to_book: "b", to_name: "un.vcf" };
    LET $there = <string> fn::essai_contact("b", "un.vcf").card.id;
    LET $refused = fn::contacts_card_move($m).error.code;
    LET $uid = fn::contacts_card_move(object::extend($m, { to_name: "neuf.vcf" })).error;
    LET $moved = fn::contacts_card_move(object::extend($m, { overwrite: true }));
    LET $a2 = fn::contacts_book_get({ book: "a" }).data;
    LET $b2 = fn::contacts_book_get({ book: "b" }).data;
    RETURN $refused == "CONTACTS_NAME_EXISTS" AND $uid.{ code, details } == { code: "CONTACTS_UID_CONFLICT", details: { name: "un.vcf", card: $there } }
        AND $moved.data == { created: false, epoch: $b.epoch, seq: $b.seq + 2 }
        AND $a2.{ seq, card_count, total_size } == { seq: $a.seq + 1, card_count: $a.card_count - 1, total_size: $a.total_size - 40 }
        AND $b2.{ seq, card_count, total_size } == { seq: $b.seq + 2, card_count: 1, total_size: 40 }
        AND fn::contacts_changes({ book: "a", epoch: $a.epoch, since: $a.seq }).data.changes == [{ name: "un.vcf", seq: $a.seq + 1 }]
        AND fn::contacts_card_get_many({ book: "b", names: ["un.vcf"], content: true }).data.items[0].content == <bytes> "deux";
};

-- test: renommage dans le même carnet, sur un nom pris ou libre
-- en tant que: jean
{
    fn::essai_put("b", "cible.vcf", {});
    LET $b = fn::contacts_book_get({ book: "b" }).data;
    LET $over = fn::contacts_card_move({ book: "b", name: "un.vcf", to_book: "b", to_name: "cible.vcf", overwrite: true });
    LET $changes = fn::contacts_changes({ book: "b", epoch: $b.epoch, since: $b.seq }).data.changes;
    LET $one = fn::contacts_changes({ book: "b", epoch: $b.epoch, since: $b.seq, limit: 1 }).data;
    RETURN $over.data.seq == $b.seq + 2 AND array::sort($changes.name) == ["cible.vcf", "un.vcf"] AND $one.changes == $changes AND !$one.more
        AND fn::contacts_book_get({ book: "b" }).data.card_count == 1
        AND fn::contacts_card_move({ book: "b", name: "cible.vcf", to_book: "b", to_name: "cible.vcf" }).error.code == "CONTACTS_INVALID_PARAMETERS"
        AND fn::contacts_card_move({ book: "b", name: "cible.vcf", to_book: "nulle", to_name: "x" }).error.code == "CONTACTS_NOT_FOUND"
        AND fn::contacts_card_move({ book: "b", name: "rien.vcf", to_book: "a", to_name: "x" }).error.code == "CONTACTS_CARD_NOT_FOUND";
};

-- test: compteurs, textes et pierres tombales d'accord
RETURN fn::essai_coherent();

-- test: liste par nom, pages, valeurs lisibles d'une fiche
-- en tant que: jean
{
    fn::contacts_book_create({ book: "p" });
    FOR $name IN ["avant.vcf", "dans.vcf", "futur.vcf", "serie.vcf"] { fn::essai_put("p", $name, {}); };
    fn::essai_put("p", "groupe.vcf", { kind: "group", display_name: "", organization: NONE, emails: [], members: [" pas encore là", "avant.vcf"] });
    LET $page = fn::contacts_card_list({ book: "p", limit: 2 }).data;
    LET $rest = fn::contacts_card_list({ book: "p", after: "dans.vcf" }).data;
    RETURN $page.items.name == ["avant.vcf", "dans.vcf"] AND $page.more AND $rest.items.name == ["futur.vcf", "groupe.vcf", "serie.vcf"] AND !$rest.more
        AND $page.items[0].{ kind, display_name, organization, emails } == { kind: "individual", display_name: "Élodie Martin", organization: "Alpha", emails: ["elodie@exemple.test"] }
        AND (SELECT VALUE members FROM ONLY contacts_card WHERE kind = "group" LIMIT 1) == [" pas encore là", "avant.vcf"]
        AND $rest.items[1].{ kind, display_name, organization, emails } == { kind: "group", display_name: "", organization: NONE, emails: [] };
};

-- test: synchronisation : première, par pages à borne fixe, jeton faux
-- en tant que: jean
{
    LET $c = fn::contacts_book_get({ book: "p" }).data;
    LET $first = fn::contacts_changes({ book: "p", initial: true, limit: 2 }).data;
    fn::essai_put("p", "pendant.vcf", {});
    LET $second = fn::contacts_changes({ book: "p", initial: true, epoch: $first.epoch, since: $first.seq, until: $first.until, limit: 10 }).data;
    LET $next = fn::contacts_changes({ book: "p", epoch: $c.epoch, since: $second.seq }).data;
    LET $none = fn::contacts_changes({ book: "p", epoch: $c.epoch, since: $next.seq }).data;
    RETURN $first.more AND $first.{ seq, until } == { seq: 2, until: 5 } AND $second.changes.seq == [3, 4, 5] AND !$second.more AND $second.seq == 5
        AND $next.changes.name == ["pendant.vcf"] AND $none.changes == [] AND $none.seq == 6
        AND [{ epoch: "inconnue", since: 1 }, { epoch: $c.epoch, since: 99 }, { since: 1 }].all(|$bad| fn::contacts_changes(object::extend({ book: "p" }, $bad)).error.code == "CONTACTS_SYNC_TOKEN_EXPIRED");
};

-- test: limites de l'organisation : nombre de contacts et volume de la personne
{
    CREATE contacts_settings:alpha CONTENT { tenant: auth_organization:alpha, quota_bytes: 1048576 };
    RETURN fn::contacts_settings_effective({ tenant: auth_organization:alpha }).quota_bytes == 1048576;
};

-- test: volume épuisé : ajout refusé, rapetissement permis
-- en tant que: jean
{
    LET $big = fn::essai_put("p", "gros.vcf", { size: 1047000 });
    LET $id = <string> fn::essai_contact("p", "gros.vcf").card.id;
    RETURN $big.ok AND fn::essai_put("p", "encore.vcf", { size: 2000 }).error.code == "CONTACTS_QUOTA_EXCEEDED"
        AND fn::essai_put("p", "gros.vcf", { card: $id, size: 1000 }).ok AND fn::essai_put("p", "encore.vcf", { size: 2000 }).ok;
};

-- test: nombre de contacts : garde de la base
{
    LET $c = (SELECT * FROM ONLY contacts_book WHERE card_count > 0 LIMIT 1);
    LET $o = { tenant: $c.tenant, book: $c.id, name: "z", kind: "individual", display_name: "Z", seq: $c.seq + 1, size: 1 };
    UPDATE contacts_settings:alpha SET max_cards = 100;
    UPDATE $c.id SET card_count = 100;
    LET $full = fn::contacts_card_refusal(NONE, $o);
    LET $late = fn::contacts_card_refusal(NONE, object::extend($o, { seq: 1 }));
    UPDATE $c.id SET card_count = $c.card_count;
    RETURN $full == "CONTACTS_CARD_LIMIT" AND $late == "CONTACTS_CHANGED" AND fn::contacts_card_refusal(NONE, object::extend($o, { tenant: auth_organization:beta })) == "CONTACTS_WRITE_FORBIDDEN" AND fn::essai_coherent();
};

-- test: écriture directe hors séquence refusée par la garde
-- attendu-erreur: CONTACTS_CHANGED
UPDATE contacts_card SET seq = 1000;

-- test: maintenance réservée au compte de service
-- en tant que: jean
RETURN fn::contacts_purge({ step: "tombstones" }).error.code == "CONTACTS_PERMISSION_DENIED" AND fn::contacts_sync_reset({}).error.code == "CONTACTS_PERMISSION_DENIED"
    AND array::len(DELETE contacts_tombstone RETURN BEFORE) == 0;

-- test: lecture au nom d'une personne : session système seule
{
    LET $p = { identity: "auth_identity:jean", tenant: "auth_organization:alpha" };
    LET $read = fn::contacts_card_get_many({ book: "a", names: ["zz"], person: $p });
    LET $list = fn::contacts_card_list({ book: "a", person: $p });
    LET $sync = fn::contacts_changes({ book: "a", initial: true, person: $p });
    LET $other = fn::contacts_card_list({ book: "a", person: object::extend($p, { tenant: "auth_organization:beta" }) }).error.code;
    RETURN $read.ok AND $list.ok AND array::len($list.data.items) > 0 AND array::len($sync.data.changes) == array::len($list.data.items) AND $other == "CONTACTS_NOT_FOUND"
        AND fn::contacts_card_list({ book: "a", person: { identity: "auth_identity:jean" } }).error.code == "CONTACTS_INVALID_PARAMETERS";
};

-- test: une personne ne lit pas au nom d'une autre, ni du sien
-- en tant que: marie
RETURN ["jean", "marie"].all(|$name| {
    LET $p = { identity: string::concat("auth_identity:", $name), tenant: "auth_organization:alpha" };
    RETURN [fn::contacts_card_get_many({ book: "a", names: ["zz"], person: $p }), fn::contacts_card_list({ book: "a", person: $p }), fn::contacts_changes({ book: "a", initial: true, person: $p })]
        .all(|$result| $result.error.code == "CONTACTS_PERMISSION_DENIED");
});

-- test: rotation de la clé « fichiers » : enveloppes listées par pages, rangées si inchangées, ETag gardé
-- en tant que: worker
{
    LET $page = { tenant: "auth_organization:alpha", key_id: "essai", retired_at: time::now() - 2h };
    LET $all = fn::contacts_key_reseal_list($page).data;
    LET $first = fn::contacts_key_reseal_list(object::extend($page, { limit: 1 })).data.items;
    LET $rest = fn::contacts_key_reseal_list(object::extend($page, { after: <string> $first[0].record })).data.items;
    LET $id = <string> $first[0].record;
    LET $before_seq = (SELECT VALUE seq FROM ONLY $first[0].record);
    LET $done = fn::contacts_key_reseal({ record: $id, expected: "enc:v2:essai:QUJD", sealed_key: "enc:v2:neuve:QUJD" }).data.resealed;
    LET $late = fn::contacts_key_reseal({ record: $id, expected: "enc:v2:essai:QUJD", sealed_key: "enc:v2:neuve:REVG" }).data.resealed;
    LET $left = fn::contacts_key_reseal_list($page).data.items;
    RETURN array::len($all.items) > 1 AND !$all.waiting AND $rest == array::slice($all.items, 1) AND $done AND !$late AND $left == $rest
        AND (SELECT VALUE seq FROM ONLY $first[0].record) == $before_seq AND (SELECT VALUE sealed_key FROM ONLY type::record("contacts_body", record::id($first[0].record))) == "enc:v2:neuve:QUJD"
        AND fn::contacts_key_reseal_list(object::extend($page, { retired_at: time::now() })).data.waiting;
};

-- test: rotation : réservée à la maintenance
-- en tant que: jean
RETURN fn::contacts_key_reseal_list({ tenant: "auth_organization:alpha", key_id: "essai", retired_at: time::now() }).error.code == "CONTACTS_PERMISSION_DENIED"
    AND fn::contacts_key_reseal({ record: "contacts_card:x", expected: "enc:v2:a:b", sealed_key: "enc:v2:b:b" }).error.code == "CONTACTS_PERMISSION_DENIED";

-- préparation: suppressions vieillies, carnet p supprimé, marie partie depuis longtemps
{
    LET $a = (SELECT VALUE book FROM ONLY contacts_view WHERE key = "a" LIMIT 1);
    DELETE contacts_tombstone WHERE book = $a;
    CREATE contacts_tombstone CONTENT { tenant: auth_organization:alpha, book: $a, name: "vieux", seq: 3, created_at: time::now() - 100d };
    UPDATE (SELECT VALUE book FROM ONLY contacts_view WHERE key = "p" LIMIT 1) SET state = "deleting";
    fn::contacts_book_insert({ identity: auth_identity:marie, tenant: auth_organization:alpha }, "m", "M", {});
    fn::contacts_book_insert({ identity: auth_identity:admin, tenant: auth_organization:alpha }, "i", "I", {});
    DELETE auth_member_of WHERE in = auth_identity:marie;
    UPDATE contacts_book SET departed_at = time::now() WHERE owner = auth_identity:admin;
};

-- test: suppressions oubliées : le plancher avance
-- en tant que: worker
RETURN fn::contacts_purge({ step: "tombstones" }).data == { done: 1, after: NONE, more: false } AND fn::contacts_purge({ step: "tombstones" }).data.done == 0;

-- test: un jeton plus ancien que le plancher est refusé
-- en tant que: jean
{
    LET $c = fn::contacts_book_get({ book: "a" }).data;
    RETURN fn::contacts_changes({ book: "a", epoch: $c.epoch, since: 2 }).error.code == "CONTACTS_SYNC_TOKEN_EXPIRED" AND fn::contacts_changes({ book: "a", epoch: $c.epoch, since: 3 }).ok
        AND fn::contacts_changes({ book: "a", initial: true }).ok;
};

-- test: carnet supprimé effacé par étapes
-- en tant que: worker
{
    LET $one = fn::contacts_purge({ step: "deleting", limit: 5 }).data;
    LET $steps = [1, 2, 3, 4, 5].map(|$n| fn::contacts_purge({ step: "deleting", limit: 5 }).data.more);
    RETURN $one == { done: 5, after: NONE, more: true } AND $steps[4] == false AND array::len(SELECT * FROM contacts_book WHERE state = "deleting") == 0;
};

-- test: personne partie : date notée, retirée au retour, carnet gardé pendant le délai
-- en tant que: worker
{
    LET $noted = fn::contacts_purge({ step: "departed" }).data;
    LET $again = fn::contacts_purge({ step: "departed" }).data;
    LET $dates = (SELECT owner, departed_at FROM contacts_book WHERE departed_at IS NOT NONE);
    LET $paged = fn::contacts_purge({ step: "departed", limit: 1 }).data;
    RETURN $noted.done == 2 AND $again.done == 0 AND !$again.more AND $dates.owner == [auth_identity:marie] AND $paged.more AND fn::contacts_purge({ step: "departed", limit: 1, after: <string> $paged.after }).data.after != $paged.after;
};

-- préparation: départ de marie vieilli au-delà du délai
UPDATE contacts_book SET departed_at = time::now() - 40d WHERE owner = auth_identity:marie;

-- test: délai passé : carnet supprimé
-- en tant que: worker
RETURN fn::contacts_purge({ step: "departed" }).data.done == 1 AND (SELECT VALUE state FROM ONLY contacts_book WHERE owner = auth_identity:marie LIMIT 1) == "deleting";

-- test: les vues de la personne partie sont retirées tout de suite, son adresse est libre
RETURN array::len(SELECT * FROM contacts_view WHERE identity = auth_identity:marie) == 0;

-- test: après une restauration : nouvelle époque, jetons d'avant refusés
{
    LET $old = (SELECT VALUE epoch FROM contacts_book);
    LET $page = fn::contacts_sync_reset({ limit: 1 }).data;
    LET $rest = fn::contacts_sync_reset({ after: <string> $page.after }).data;
    RETURN $page.more AND $page.done + $rest.done == array::len($old) AND array::len(array::intersect($old, (SELECT VALUE epoch FROM contacts_book))) == 0;
};

-- test: fonctions internes
{
    LET $p = { identity: auth_identity:jean, tenant: auth_organization:alpha };
    fn::contacts_card_apply(NONE, NONE);
    RETURN fn::contacts_resolve($p, "a").view.name == "A" AND fn::contacts_resolve($p, "zz") == NONE AND fn::contacts_cards_project([{ id: 1, name: "n" }])[0].name == "n"
        AND fn::contacts_expected_holds($p, [{ book: "zz", absent: true }]) AND !fn::contacts_expected_holds($p, [{ book: "a", absent: true }]);
};

-- test: ordre des pages, sans ORDER BY : noms de toute sorte, changements et suppressions mêlés
-- en tant que: jean
{
    fn::contacts_book_create({ book: "ordre" });
    LET $names = ["z", "é", "a b", "a", "Z", "ab", "0", "~", "a-", "ÿ", "00", "😀"];
    FOR $name IN $names { fn::essai_put("ordre", $name, {}); };
    LET $list = array::fold([1, 2, 3, 4, 5], [], |$all, $page| array::concat($all, fn::contacts_card_list(object::extend({ book: "ordre", limit: 3 }, IF $all == [] { {} } ELSE { { after: array::last($all) } })).data.items.name));
    LET $start = fn::contacts_changes({ book: "ordre", initial: true }).data;
    FOR $name IN ["Z", "a b", "~"] { fn::contacts_card_delete({ book: "ordre", name: $name }); };
    fn::essai_put("ordre", "neuf", {});
    fn::contacts_card_delete({ book: "ordre", name: "é" });
    LET $pages = array::fold([1, 2, 3], { seq: $start.seq, names: [] }, |$done, $page| {
        LET $next = fn::contacts_changes({ book: "ordre", epoch: $start.epoch, since: $done.seq, limit: 2 }).data;
        RETURN { seq: $next.seq, names: array::concat($done.names, $next.changes.name) };
    });
    RETURN $list == array::sort($names) AND $start.changes.name == $names AND $pages.names == ["Z", "a b", "~", "neuf", "é"] AND $pages.seq == $start.seq + 5;
};
