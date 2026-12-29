-- lyxal-test: assertions
-- Partages : niveaux, personne, rôle et organisation, vue propre à chacun, masquage chez soi, retrait
-- immédiat, écritures directes refusées, volume compté au propriétaire, événements sans nom.
--
-- identité jean: { "id": "auth_session:jean", "pv": 1, "permissions": ["contacts.access"] }
-- identité marie: { "id": "auth_session:marie", "pv": 1, "permissions": ["contacts.access"] }
-- identité paul: { "id": "auth_session:paul", "pv": 1, "permissions": ["contacts.access"] }
-- identité autre: { "id": "auth_session:autre", "pv": 1, "permissions": ["contacts.access"] }
-- identité admin: { "id": "auth_session:admin", "pv": 1, "permissions": ["contacts.access", "contacts.manage", "auth.member.read"] }

-- préparation: organisations, personnes, rôle, aides
{
    CREATE auth_organization:alpha CONTENT { slug: "alpha", name: "Alpha BTP" };
    CREATE auth_organization:beta CONTENT { slug: "beta", name: "Beta Bois" };
    CREATE auth_role:chantier CONTENT { tenant: auth_organization:alpha, scope: "organization", key: "chantier", name: "Chantier" };
    FOR $person IN [["jean", "alpha"], ["marie", "alpha"], ["paul", "alpha"], ["admin", "alpha"], ["autre", "beta"]] {
        LET $identity = type::record("auth_identity", $person[0]);
        LET $organization = type::record("auth_organization", $person[1]);
        CREATE $identity CONTENT { schema: auth_identity_schema:default_v1, traits: { email: string::concat($person[0], "@lyxal.test") } };
        RELATE $identity->auth_member_of->$organization;
        CREATE type::record("auth_session", $person[0]) CONTENT { identity: $identity, organization: $organization, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d };
    };
    LET $paul = (SELECT VALUE id FROM ONLY auth_member_of WHERE in = auth_identity:paul LIMIT 1);
    RELATE $paul->auth_has_role->auth_role:chantier;
    UPDATE auth_identity SET permissions_version = 1;
    DEFINE FUNCTION OVERWRITE fn::essai_put($book: string, $name: string, $extra: object) -> object {
        RETURN fn::contacts_card_put(object::extend({
            book: $book, name: $name, card: string::concat("contacts_card:", rand::string(20)), uid: $name, kind: "individual", display_name: "Élodie Martin", emails: ["elodie@exemple.test"], size: 100,
            content: <bytes> "chiffre", sealed_key: "enc:v2:essai:QUJD"
        }, $extra));
    };
    DEFINE FUNCTION OVERWRITE fn::essai_partage() -> option<object> {
        RETURN fn::contacts_home_open({}).data.find(|$one| $one.level != "owner");
    };
    -- Tables lues en direct par la personne : fiches, textes, partages
    DEFINE FUNCTION OVERWRITE fn::essai_direct() -> array {
        RETURN [array::len(SELECT VALUE id FROM contacts_card), array::len(SELECT VALUE id FROM contacts_body), array::len(SELECT VALUE id FROM contacts_access), array::len(SELECT VALUE id FROM contacts_book WHERE owner = auth_identity:jean)];
    };
};

-- test: Jean écrit un événement et partage son carnet en lecture avec Marie
-- en tant que: jean
{
    LET $home = fn::contacts_home_open({}).data;
    LET $put = fn::essai_put("contacts", "a.vcf", {});
    LET $grant = fn::contacts_access_grant({ book: "contacts", grantee: "auth_identity:marie", level: "read", name: "Carnet de Jean" });
    LET $list = fn::contacts_access_list({ book: "contacts" }).data;
    RETURN $home[0].level == "owner" AND $home[0].owner == auth_identity:jean AND $put.ok AND $grant.data.created
        AND $list.{ grantee, level, name, granted_by } == [{ grantee: auth_identity:marie, level: "read", name: "Carnet de Jean", granted_by: auth_identity:jean }];
};

-- test: Marie le trouve chez elle à côté du sien, sans pouvoir écrire ni partager
-- en tant que: marie
{
    LET $all = fn::contacts_home_open({}).data;
    LET $one = fn::essai_partage();
    LET $key = $one.book;
    LET $refused = [
        fn::essai_put($key, "b.vcf", {}), fn::contacts_card_delete({ book: $key, name: "a.vcf" }),
        fn::contacts_card_move({ book: $key, name: "a.vcf", to_book: "contacts", to_name: "a.vcf" }),
        fn::contacts_access_grant({ book: $key, grantee: "auth_identity:paul", level: "read" }), fn::contacts_access_revoke({ book: $key, grantee: "auth_identity:marie" }),
        fn::contacts_access_list({ book: $key })
    ].map(|$one| $one.error.code);
    RETURN array::len($all) == 2 AND $all.book CONTAINS "contacts" AND $one.name == "Carnet de Jean" AND $one.level == "read" AND $one.owner == auth_identity:jean AND $one.card_count == 1
        AND array::distinct($refused) == ["CONTACTS_ACCESS_DENIED"] AND fn::essai_direct() == [1, 1, 1, 1];
};

-- test: un contact ne se déplace pas non plus vers un carnet en lecture
-- en tant que: marie
{
    LET $key = fn::essai_partage().book;
    fn::essai_put("contacts", "m.vcf", {});
    LET $moved = fn::contacts_card_move({ book: "contacts", name: "m.vcf", to_book: $key, to_name: "m.vcf" });
    RETURN $moved.error.code == "CONTACTS_ACCESS_DENIED" AND $moved.error.details.field == "to_book";
};

-- test: écritures directes de Marie sans effet chez Jean
-- en tant que: marie
{
    UPDATE contacts_card SET name = "vole.vcf" WHERE book.owner = auth_identity:jean;
    DELETE contacts_card WHERE book.owner = auth_identity:jean;
    UPDATE contacts_access SET level = "manage";
    DELETE contacts_access;
    UPDATE contacts_book SET owner = auth_identity:marie WHERE owner = auth_identity:jean;
    RETURN fn::essai_partage().level == "read" AND fn::essai_partage().card_count == 1;
};

-- test: la session de l'hôte lit au nom de Marie, avec son niveau
{
    LET $key = (SELECT VALUE key FROM ONLY contacts_view WHERE identity = auth_identity:marie AND key != "contacts" LIMIT 1);
    LET $person = { identity: "auth_identity:marie", tenant: "auth_organization:alpha" };
    LET $read = fn::contacts_card_get_many({ book: $key, names: ["a.vcf"], content: true, person: $person }).data;
    LET $list = fn::contacts_card_list({ book: $key, person: $person }).data;
    LET $changes = fn::contacts_changes({ book: $key, initial: true, person: $person }).data;
    RETURN $read.level == "read" AND $read.items[0].content == <bytes> "chiffre" AND $list.level == "read" AND $list.items.name == ["a.vcf"] AND $changes.level == "read" AND $changes.changes.name == ["a.vcf"];
};

-- test: nom et couleur propres à Marie
-- en tant que: marie
{
    LET $key = fn::essai_partage().book;
    LET $saved = fn::contacts_book_update({ book: $key, name: "Jean (chantier)" });
    RETURN $saved.data.name == "Jean (chantier)" AND $saved.data.level == "read";
};

-- test: ceux de Jean n'ont pas bougé
-- en tant que: jean
{
    LET $mine = fn::contacts_book_get({ book: "contacts" }).data;
    RETURN $mine.name == "Contacts";
};

-- test: Marie ôte le carnet de chez elle, puis le remontre avec ses réglages
-- en tant que: marie
{
    LET $one = fn::essai_partage();
    LET $removed = fn::contacts_book_delete({ book: $one.book });
    LET $gone = fn::essai_partage() == NONE AND fn::contacts_book_get({ book: $one.book }).error.code == "CONTACTS_NOT_FOUND";
    LET $listed = fn::contacts_shared_list({}).data;
    LET $shown = fn::contacts_shared_set({ id: <string> $one.id, hidden: false });
    LET $foreign = fn::contacts_shared_set({ id: "contacts_book:absent", hidden: false }).error.code;
    RETURN $removed.ok AND $gone AND array::len($listed) == 1 AND $listed[0].{ level, owner, book, hidden } == { level: "read", owner: auth_identity:jean, book: $one.book, hidden: true }
        AND $shown.data.hidden == false AND fn::essai_partage().name == "Jean (chantier)" AND $foreign == "CONTACTS_NOT_FOUND";
};

-- test: partage à un rôle (écrire) et à l'organisation (lire)
-- en tant que: jean
{
    LET $kept = fn::contacts_book_get({ book: "contacts" }).data.card_count == 1;
    LET $role = fn::contacts_access_grant({ book: "contacts", grantee: "auth_role:chantier", level: "write" });
    LET $all = fn::contacts_access_grant({ book: "contacts", grantee: "auth_organization:alpha", level: "read" });
    LET $bad = [
        fn::contacts_access_grant({ book: "contacts", grantee: "auth_identity:jean", level: "read" }), fn::contacts_access_grant({ book: "contacts", grantee: "auth_organization:beta", level: "read" }),
        fn::contacts_access_grant({ book: "contacts", grantee: "auth_session:marie", level: "read" }),
        fn::contacts_access_grant({ book: "contacts", grantee: "auth_identity:marie", level: "owner" }), fn::contacts_access_grant({ book: "absent", grantee: "auth_identity:marie", level: "read" })
    ].map(|$one| $one.error.code);
    RETURN $kept AND $role.ok AND $all.ok AND $bad == ["CONTACTS_GRANTEE_INVALID", "CONTACTS_GRANTEE_INVALID", "CONTACTS_INVALID_PARAMETERS", "CONTACTS_INVALID_PARAMETERS", "CONTACTS_NOT_FOUND"];
};

-- test: bénéficiaire qui n'existe pas
-- attendu-erreur: CONTACTS_GRANTEE_INVALID
-- en tant que: jean
fn::contacts_access_grant({ book: "contacts", grantee: "auth_identity:absent", level: "read" });

-- test: Paul écrit par son rôle, dans le carnet de Jean
-- en tant que: paul
{
    LET $one = fn::essai_partage();
    LET $put = fn::essai_put($one.book, "p.vcf", {});
    LET $again = fn::contacts_card_get_many({ book: $one.book, names: ["a.vcf", "p.vcf"], content: true });
    fn::essai_put($one.book, "q.vcf", {});
    LET $removed = fn::contacts_card_delete({ book: $one.book, name: "q.vcf" });
    LET $final = fn::contacts_book_get({ book: $one.book }).data;
    RETURN $one.level == "write" AND $put.data.seq == 2 AND $again.data.items.all(|$item| $item.content == <bytes> "chiffre") AND $removed.ok
        AND $final.card_count == 2 AND $final.seq == 4 AND fn::contacts_access_list({ book: $one.book }).error.code == "CONTACTS_ACCESS_DENIED";
};

-- test: carnet de toute l'organisation : l'administrateur le lit en direct, sans écrire
-- en tant que: admin
{
    LET $one = fn::essai_partage();
    LET $read = fn::contacts_card_get_many({ book: $one.book, names: ["a.vcf"], content: true }).data;
    RETURN $one.level == "read" AND $read.level == "read" AND $read.items[0].content == <bytes> "chiffre" AND fn::essai_put($one.book, "x.vcf", {}).error.code == "CONTACTS_ACCESS_DENIED"
        AND fn::contacts_card_list({ book: $one.book }).data.items.name == ["a.vcf", "p.vcf"] AND fn::contacts_changes({ book: $one.book, initial: true }).data.level == "read";
};

-- test: complétion dans un carnet partagé, jamais ouvert compris, sauf s'il est ôté
-- en tant que: admin
{
    LET $key = fn::essai_partage().book;
    DELETE contacts_view WHERE key = $key;
    LET $first = array::len(fn::contacts_complete({ search: "elo" }).data);
    LET $id = fn::essai_partage().id;
    LET $hidden = fn::contacts_shared_set({ id: <string> $id, hidden: true }).ok;
    LET $second = array::len(fn::contacts_complete({ search: "elo" }).data);
    fn::contacts_shared_set({ id: <string> $id, hidden: false });
    RETURN $first == 2 AND $hidden AND $second == 0;
};

-- test: la session de l'hôte complète au nom de la personne, avec ses seuls partages
{
    LET $of = |$name: string, $tenant: string| array::len(fn::contacts_complete({ search: "elo", person: { identity: string::concat("auth_identity:", $name), tenant: string::concat("auth_organization:", $tenant) } }).data);
    RETURN $of("admin", "alpha") == 2 AND $of("autre", "beta") == 0;
};

-- test: une autre organisation ne voit rien, même nommée dans un partage écrit en direct
-- en tant que: autre
fn::essai_partage() == NONE AND fn::contacts_shared_list({}).data == [] AND fn::essai_direct() == [0, 0, 0, 0];

-- test: partage direct à une personne d'une autre organisation : sans effet
-- en tant que: jean
{
    LET $target = fn::contacts_book_get({ book: "contacts" }).data.id;
    RETURN fn::contacts_access_grant({ book: "contacts", grantee: "auth_identity:autre", level: "manage" }).ok AND fn::contacts_access_list({ book: "contacts" }).data.grantee CONTAINS auth_identity:autre AND $target != NONE;
};

-- test: elle ne voit toujours rien
-- en tant que: autre
fn::essai_partage() == NONE AND fn::contacts_shared_list({}).data == [];

-- test: l'hôte non plus, en son nom : rien d'une autre organisation dans la complétion
{
    LET $person = { identity: auth_identity:autre, tenant: auth_organization:beta };
    LET $found = fn::contacts_complete({ search: "elo", person: { identity: "auth_identity:autre", tenant: "auth_organization:beta" } });
    RETURN array::len(SELECT VALUE id FROM contacts_access WHERE in = auth_identity:autre) == 1 AND $found.ok AND $found.data == [] AND fn::contacts_shared($person) == [];
};

-- test: qui peut lire les membres apprend l'erreur
-- en tant que: admin
{
    fn::contacts_home_open({});
    RETURN fn::contacts_access_grant({ book: "contacts", grantee: "auth_identity:autre", level: "read" }).error.code == "CONTACTS_GRANTEE_INVALID";
};

-- test: volume compté au propriétaire en entier, même quand un autre écrit
{
    CREATE contacts_settings CONTENT { tenant: auth_organization:alpha, quota_bytes: 1048576 };
    LET $home = (SELECT VALUE id FROM ONLY contacts_book WHERE owner = auth_identity:jean LIMIT 1);
    CREATE contacts_book:second CONTENT { tenant: auth_organization:alpha, owner: auth_identity:jean, epoch: "abcdefghijkl" };
    UPDATE contacts_book:second SET total_size = 1048300;
    RETURN $home != NONE;
};

-- test: Paul ne voit pas l'autre carnet plein de Jean, la garde le compte
-- attendu-erreur: CONTACTS_QUOTA_EXCEEDED
-- en tant que: paul
fn::essai_put(fn::essai_partage().book, "trop.vcf", { size: 200 });

-- test: un contact déplacé chez Jean compte aussi dans son volume
-- attendu-erreur: CONTACTS_QUOTA_EXCEEDED
-- en tant que: paul
{
    fn::contacts_home_open({});
    fn::essai_put("contacts", "gros.vcf", { size: 200 });
    RETURN fn::contacts_card_move({ book: "contacts", name: "gros.vcf", to_book: fn::essai_partage().book, to_name: "gros.vcf" });
};

-- test: niveau manage : Marie partage à son tour, et ne supprime pas le carnet de Jean
-- en tant que: jean
{
    LET $changed = fn::contacts_access_grant({ book: "contacts", grantee: "auth_identity:marie", level: "manage" });
    RETURN $changed.data.created == false AND $changed.data.access.name == "Carnet de Jean" AND fn::contacts_access_revoke({ book: "contacts", grantee: "auth_identity:autre" }).data.removed
        AND fn::contacts_access_revoke({ book: "contacts", grantee: "auth_identity:autre" }).data.removed == false;
};

-- test: Marie retire le rôle
-- en tant que: marie
{
    LET $key = fn::essai_partage().book;
    LET $removed = fn::contacts_access_revoke({ book: $key, grantee: "auth_role:chantier" });
    RETURN $removed.data.removed AND array::len(fn::contacts_access_list({ book: $key }).data) == 2;
};

-- test: Paul n'écrit plus, tout de suite
-- en tant que: paul
fn::essai_partage().level == "read";

-- test: adhésion suspendue : plus de partage
{
    UPDATE auth_member_of SET state = "suspended" WHERE in = auth_identity:marie;
    LET $home = (SELECT * FROM ONLY contacts_book WHERE owner = auth_identity:jean AND card_count > 0 LIMIT 1);
    LET $marie = { identity: auth_identity:marie, tenant: auth_organization:alpha };
    LET $suspended = fn::contacts_level($marie, $home);
    UPDATE auth_member_of SET state = "active" WHERE in = auth_identity:marie;
    UPDATE auth_identity SET permissions_version = 1;
    RETURN $suspended IS NONE AND fn::contacts_level($marie, $home) == "manage" AND fn::contacts_level({ identity: auth_identity:marie, tenant: auth_organization:beta }, $home) IS NONE;
};

-- test: fonctions internes
{
    LET $home = (SELECT * FROM ONLY contacts_book WHERE owner = auth_identity:jean AND card_count > 0 LIMIT 1);
    RETURN fn::contacts_best_level(["read", "write"]) == "write" AND fn::contacts_best_level([]) IS NONE AND !fn::contacts_level_allows(NONE, "read") AND fn::contacts_level_allows("read", "read") AND !fn::contacts_level_allows("read", "write")
        AND !fn::contacts_level_allows("write", "share") AND fn::contacts_grantees({ identity: auth_identity:paul, tenant: auth_organization:alpha }) CONTAINS auth_role:chantier AND !fn::contacts_grantee_check("auth_session:x").valid
        AND fn::contacts_access_refusal(NONE, { tenant: auth_organization:beta, in: auth_identity:marie, out: $home.id }) == "CONTACTS_WRITE_FORBIDDEN"
        AND fn::contacts_access_refusal({ in: auth_identity:paul, out: $home.id }, { tenant: auth_organization:alpha, in: auth_identity:marie, out: $home.id }) == "CONTACTS_WRITE_FORBIDDEN"
        AND array::len(fn::contacts_shared({ identity: auth_identity:marie, tenant: auth_organization:alpha })) == 1;
};

-- test: événements de partage sans nom ni adresse
{
    LET $rows = (SELECT event_type, payload FROM event_outbox WHERE event_type IN ["contacts.access.granted", "contacts.access.revoked"]);
    RETURN array::len($rows.filter(|$row| $row.event_type = "contacts.access.revoked")) == 2 AND $rows.all(|$row| object::keys($row.payload) == ["book_id", "grantee_id", "level", "tenant"] AND !(<string> $row.payload CONTAINS "Carnet"));
};

-- test: carnet supprimé par Jean : disparu partout
-- en tant que: jean
fn::contacts_book_delete({ book: "contacts" }).ok;

-- test: Marie ne le voit plus
-- en tant que: marie
fn::essai_partage() == NONE AND fn::contacts_shared_list({}).data == [];

-- test: carnet effacé : partages et vues partis avec lui
{
    FOR $step IN <array>(0..20) { fn::contacts_purge({ step: "deleting" }); };
    RETURN array::len(SELECT VALUE id FROM contacts_access) == 0 AND array::len(SELECT VALUE id FROM contacts_view WHERE string::starts_with(key, "partage-")) == 0;
};
