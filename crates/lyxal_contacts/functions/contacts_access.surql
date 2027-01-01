-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- FONCTIONS : droits, réglages effectifs, carnet d'une adresse, états attendus
-- MODULE    : lyxal_contacts
-- ============================================================================
-- Contrôle unique des droits (fn::contacts_can), appelé par les permissions des tables et une fois par
-- fonction publique. La règle allégée des tables ne lit pas le niveau d'assurance : seule
-- fn::contacts_can le contrôle.

DEFINE FUNCTION OVERWRITE fn::contacts_can($params: object) -> bool {
    IF fn::auth_session_valid({}).system { RETURN true; };
    IF $params.action = "worker" { RETURN fn::auth_has_permission({ permission: "contacts.worker" }); };
    IF $params.action = "manage" {
        RETURN IF $params.tenant IS NONE { fn::auth_has_permission({ permission: "contacts.installation.manage" }) }
            ELSE { fn::auth_has_permission({ permission: "contacts.manage", tenant: $params.tenant }) };
    };
    IF $params.action = "settings" {
        RETURN $params.tenant IS NONE OR ["contacts.access", "contacts.manage"].any(|$permission| fn::auth_has_permission({ permission: $permission, tenant: $params.tenant }))
            OR fn::auth_has_permission({ permission: "contacts.worker" });
    };
    IF $params.action = "access" {
        RETURN $params.tenant IS NOT NONE AND $params.owner IS NOT NONE AND $auth IS NOT NONE AND $params.owner = $auth.identity
            AND fn::auth_has_permission({ permission: "contacts.access", tenant: $params.tenant });
    };
    IF $params.action = "shared" {
        LET $person = fn::contacts_person({});
        RETURN $person != NONE AND $person.tenant = $params.tenant AND ($params.grantee = $person.identity OR $params.grantee IN fn::contacts_grantees($person));
    };
    IF $params.action IN ["read", "write", "share"] {
        LET $person = fn::contacts_person({});
        IF $person == NONE { RETURN false; };
        LET $book = (SELECT id, tenant, owner, state FROM ONLY $params.book);
        RETURN $book != NONE AND $book.state = "active" AND fn::contacts_level_allows(fn::contacts_level($person, $book), $params.action);
    };
    RETURN false;
} COMMENT "Interne : vrai si l'appelant peut effectuer l'action ({ action, tenant, owner, book, grantee }) : session système → toujours ; access → la personne elle-même, avec contacts.access dans l'organisation ; manage → contacts.manage dans l'organisation (contacts.installation.manage sans tenant), jamais un contenu ; settings → lecture des limites ; worker → contacts.worker ; read, write, share → son niveau sur le carnet book ; shared → le partage au bénéficiaire grantee le concerne. Jamais d'erreur";

DEFINE FUNCTION OVERWRITE fn::contacts_settings_effective($params: object) -> object {
    LET $base = (SELECT * FROM ONLY contacts_settings WHERE scope_key = "installation" LIMIT 1) ?? {};
    LET $own = IF $params.tenant IS NONE { {} } ELSE { (SELECT * FROM ONLY contacts_settings WHERE scope_key = <string> record::id($params.tenant) LIMIT 1) ?? {} };
    -- Limite de l'organisation, plafonnée par celle de l'installation, ou par défaut
    LET $limit = |$name: string, $default: int| math::min([$own[$name] ?? $base[$name] ?? $default, $base[$name] ?? $default]);
    RETURN {
        max_card_bytes: $limit("max_card_bytes", 1048576),
        max_cards: $limit("max_cards", 20000),
        max_books: $limit("max_books", 50),
        quota_bytes: $limit("quota_bytes", 1073741824),
        tombstone_retention_days: $base.tombstone_retention_days ?? 90,
        departed_retention_days: $base.departed_retention_days ?? 30,
        directory: $own.directory ?? false
    };
} COMMENT "Interne : limites effectives ({ tenant }) : celle de l'organisation, plafonnée par celle de l'installation (1 Mio par contact, 20 000 contacts par carnet, 50 carnets et 1 Gio par personne sans réglage) ; conservation des suppressions (90 jours) et des carnets d'une personne partie (30 jours), de l'installation seulement ; annuaire de l'organisation (directory), fermé sans réglage";

DEFINE FUNCTION OVERWRITE fn::contacts_person_check($v: any) -> object {
    RETURN fn::validation_fields_execute($v, {
        identity: { checks: [|$x: any| fn::validation_record($x, "auth_identity")], required: true },
        tenant: { checks: [|$x: any| fn::validation_record($x, "auth_organization")], required: true }
    }, "reject");
} COMMENT "Interne : contrôle du paramètre person des fonctions appelées par la session de l'hôte ({ identity, tenant })";

DEFINE FUNCTION OVERWRITE fn::contacts_person($params: object) -> option<object> {
    -- Lectures par la session de l'hôte : le droit a été contrôlé avant, au nom de la personne
    IF $params.person IS NOT NONE { RETURN IF fn::auth_session_valid({}).system { $params.person } ELSE { NONE }; };
    LET $context = fn::auth_context({});
    IF !$context.ok OR $context.data.identity IS NONE OR $context.data.organization IS NONE { RETURN NONE; };
    LET $person = { identity: $context.data.identity, tenant: $context.data.organization };
    RETURN IF fn::contacts_can({ action: "access", tenant: $person.tenant, owner: $person.identity }) { $person } ELSE { NONE };
} COMMENT "Interne : personne de la session ({}) : { identity, tenant (organisation active) } si elle peut se servir de ses carnets, sinon NONE ; { person } : cette personne, pour la session système seule";

DEFINE FUNCTION OVERWRITE fn::contacts_grantees($person: object) -> array {
    LET $roles = fn::auth_organization_member_roles({ organization: <string> $person.tenant, identity: <string> $person.identity });
    RETURN IF $roles.ok AND $roles.data.member { array::concat([$person.identity, $person.tenant], $roles.data.roles.map(|$key| type::record("auth_role", $key))) } ELSE { [] };
} COMMENT "Interne : ce au nom de quoi une personne ($person : { identity, tenant }) reçoit un partage : elle-même, son organisation, les rôles de son adhésion ; [] sans adhésion active";

DEFINE FUNCTION OVERWRITE fn::contacts_best_level($levels: array) -> option<string> {
    RETURN array::last(["read", "write", "manage", "owner"].filter(|$level| $level IN $levels));
} COMMENT "Interne : le plus fort des niveaux donnés, ou NONE";

DEFINE FUNCTION OVERWRITE fn::contacts_level($person: object, $book: object) -> option<string> {
    IF $book.tenant != $person.tenant { RETURN NONE; };
    IF $book.owner = $person.identity { RETURN "owner"; };
    LET $id = $book.id;
    LET $shares = (SELECT in, level FROM contacts_access WHERE out = $id);
    IF array::is_empty($shares) { RETURN NONE; };
    LET $grantees = fn::contacts_grantees($person);
    RETURN fn::contacts_best_level($shares.filter(|$share| $share.in IN $grantees).level);
} COMMENT "Interne : niveau d'une personne ($person) sur un carnet ($book : { id, tenant, owner }) : owner, sinon le plus fort de ses partages ; NONE sans partage";

DEFINE FUNCTION OVERWRITE fn::contacts_level_allows($level: option<string>, $action: string) -> bool {
    RETURN $level IS NOT NONE AND $level IN (IF $action = "read" { ["read", "write", "manage", "owner"] } ELSE IF $action = "write" { ["write", "manage", "owner"] } ELSE { ["manage", "owner"] });
} COMMENT "Interne : vrai si un niveau permet de lire (read), d'écrire (write) ou de partager (share)";

DEFINE FUNCTION OVERWRITE fn::contacts_place_check($v: any) -> object {
    RETURN IF type::is_record($v) { object::extend(fn::validation_array_of_records([$v], "contacts_book", false), { value: $v }) } ELSE { fn::validation_path_segment($v, 255) };
} COMMENT "Interne : contrôle d'un carnet nommé par son adresse chez la personne (texte), ou par son identifiant (record)";

DEFINE FUNCTION OVERWRITE fn::contacts_resolve($person: object, $key: any) -> option<object> {
    IF type::is_record($key) { RETURN fn::contacts_book_open($person, $key); };
    LET $view = (SELECT * FROM ONLY contacts_view WHERE identity = $person.identity AND tenant = $person.tenant AND key = $key LIMIT 1);
    IF $view == NONE OR $view.hidden { RETURN NONE; };
    LET $book = (SELECT * FROM ONLY $view.book);
    IF $book == NONE OR $book.state != "active" { RETURN NONE; };
    LET $level = fn::contacts_level($person, $book);
    RETURN IF $level IS NONE { NONE } ELSE { { view: $view, book: $book, level: $level } };
} COMMENT "Interne : carnet que la personne ($person : { identity, tenant }) lit à cette adresse ($key : texte), le sien ou partagé : { view, book, level }, ou NONE ; par son identifiant ($key : record), masqué ou jamais ouvert compris (fn::contacts_book_open)";

DEFINE FUNCTION OVERWRITE fn::contacts_project($view: object, $book: object, $level: string) -> object {
    RETURN {
        id: $book.id, owner: $book.owner, level: $level, book: $view.key, name: $view.name, description: $view.description, properties: $view.properties,
        epoch: $book.epoch, seq: $book.seq, card_count: $book.card_count, total_size: $book.total_size,
        created_at: $book.created_at, modified_at: time::max([$view.updated_at, $book.updated_at])
    };
} COMMENT "Interne : carnet rendu à une personne : sa vue ($view), l'état du carnet ($book) et son niveau ($level)";

DEFINE FUNCTION OVERWRITE fn::contacts_expected_holds($person: object, $expected: array) -> bool {
    -- Un partage jamais ouvert reçoit sa vue d'abord : une fermeture ne l'écrit pas
    FOR $state IN $expected.filter(|$one| type::is_record($one.book)) { fn::contacts_resolve($person, $state.book); };
    RETURN array::all($expected, |$state| {
        LET $found = fn::contacts_resolve($person, $state.book);
        LET $home = $found.book.id;
        LET $name = $state.name;
        LET $card = IF $found == NONE OR $name IS NONE { NONE } ELSE {
            (SELECT seq, updated_at FROM ONLY contacts_card WHERE book = $home AND name = $name LIMIT 1)
        };
        LET $present = IF $state.name IS NONE { $found != NONE } ELSE { $card != NONE };
        IF !$present { RETURN $state.absent == true; };
        IF $state.absent == true { RETURN false; };
        LET $seq = $card.seq ?? $found.book.seq;
        LET $modified = $card.updated_at ?? time::max([$found.view.updated_at, $found.book.updated_at]);
        RETURN ($state.seq IS NONE OR $state.seq = $seq) AND ($state.epoch IS NONE OR $state.epoch = $found.book.epoch) AND ($state.modified_at IS NONE OR $state.modified_at = $modified);
    });
} COMMENT "Interne : vrai si chaque état lu par l'appelant vaut encore, dans la transaction de l'écriture ($expected : { book, name (absent : le carnet lui-même), absent, seq, epoch, modified_at }, chacun facultatif). Une ressource invisible compte comme absente";
