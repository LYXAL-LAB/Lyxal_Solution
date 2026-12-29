-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- FONCTIONS : complétion d'une adresse, groupes, annuaire de l'organisation
-- MODULE    : lyxal_contacts
-- ============================================================================

DEFINE FUNCTION OVERWRITE fn::contacts_members_of($group: object) -> object {
    LET $home = $group.book;
    -- Un membre de plus que rendu : il dit seulement qu'il en reste. Une égalité par UID : IN parcourrait le carnet
    LET $found = array::slice($group.members, 0, 501).map(|$uid| (SELECT display_name, emails FROM ONLY contacts_card WHERE book = $home AND uid = $uid LIMIT 1));
    RETURN {
        members: (SELECT display_name, emails[0] AS email FROM array::slice($found, 0, 500) WHERE array::len(emails) > 0),
        more: array::len($group.members) > 500
    };
} COMMENT "Interne : membres d'un groupe ($group : fiche) qui ont une adresse dans le même carnet : { members : { display_name, email }, more }, 500 lus au plus";

DEFINE FUNCTION OVERWRITE fn::contacts_book_search($book: record<contacts_book>, $starts: array<string>, $limit: int) -> array {
    LET $words = string::concat(string::slice(<string> record::id($book), 0, 12), " ", array::join($starts, " "));
    -- Rien d'autre qu'une égalité à côté de @@ : avec un OR, SurrealDB 3.3.4 quitte l'index dans une fermeture et
    -- n'exige plus qu'un seul des mots. Les fiches sans adresse ne sont pas dans l'index
    RETURN (SELECT * FROM contacts_card WITH INDEX contacts_card_search WHERE search @@ $words AND book = $book ORDER BY display_name COLLATE, id LIMIT $limit);
} COMMENT "Interne : fiches d'un carnet ($book) qui ont tous ces débuts de mots ($starts, 12 lettres au plus chacun) : groupes, et personnes qui ont une adresse, par nom ($limit au plus)";

DEFINE FUNCTION OVERWRITE fn::contacts_complete($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        search: { checks: [|$v: any| fn::validation_required_string($v, 2, 100)], required: true },
        limit: { checks: [|$v: any| fn::validation_integer($v, 1, 50)], default: 10 },
        person: { checks: [|$v: any| fn::validation_fields_execute($v, {
            identity: { checks: [|$x: any| fn::validation_record($x, "auth_identity")], required: true }, tenant: { checks: [|$x: any| fn::validation_record($x, "auth_organization")], required: true }
        }, "reject")] },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::error_result("CONTACTS_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field }); };
    LET $p = $report.value;
    LET $limit = $p.limit;
    LET $person = fn::contacts_person({ person: $p.person });
    IF $person == NONE { RETURN fn::error_result("CONTACTS_PERMISSION_DENIED", $p.language, {}); };
    -- Aucun mot de deux lettres : la clé du carnet, seule, rendrait tout le carnet
    -- Débuts rendus par l'analyseur : un mot plus long que 12 lettres, tel quel, ne trouverait rien
    LET $starts = array::distinct(search::analyze("contacts_words", $p.search));
    IF array::is_empty($starts) { RETURN fn::result_ok([]); };
    LET $own = (SELECT VALUE id FROM contacts_book WHERE owner = $person.identity AND state = "active" AND tenant = $person.tenant);
    -- Un carnet partagé que la personne a ôté de chez elle ne propose plus rien
    LET $books = array::concat($own, fn::contacts_shared($person).filter(|$one| $one.view.hidden != true).map(|$one| $one.book.id));
    LET $found = array::flatten($books.map(|$book| fn::contacts_book_search($book, $starts, $limit)));
    LET $kept = array::slice((SELECT * FROM $found ORDER BY display_name COLLATE, id), 0, $limit);
    LET $cards = $kept.map(|$card| {
        LET $group = IF $card.kind = "group" { fn::contacts_members_of($card) } ELSE { {} };
        RETURN object::extend({ source: "contact", kind: $card.kind, display_name: $card.display_name, organization: $card.organization, emails: $card.emails, card: $card.id }, $group);
    });
    LET $left = $limit - array::len($cards);
    IF $left < 1 OR !fn::contacts_settings_effective({ tenant: $person.tenant }).directory { RETURN fn::result_ok($cards); };
    LET $directory = fn::auth_organization_directory({ organization: <string> $person.tenant, search: $p.search, limit: $limit });
    IF !$directory.ok {
        -- Une session de personne ne lit pas ses collègues : seul l'hôte, en son nom, a l'annuaire
        IF $directory.error.code = "AUTH_PERMISSION_DENIED" { RETURN fn::result_ok($cards); };
        RETURN $directory;
    };
    LET $known = array::flatten($cards.emails).map(|$email| string::lowercase($email));
    LET $people = (SELECT "directory" AS source, "individual" AS kind, name AS display_name, [email] AS emails FROM $directory.data WHERE string::lowercase(email) NOT IN $known);
    RETURN fn::result_ok(array::concat($cards, array::slice($people, 0, $left)));
} COMMENT "Propose des destinataires au fil de la frappe ({ search (débuts de mots, 2 à 100 caractères, sans accent ni casse), limit (1 à 50, 10 par défaut), person }) : contacts et groupes de ses carnets et de ceux partagés avec elle ({ source: contact, kind, display_name, organization, emails, card ; groupe : members ({ display_name, email }, 500 au plus) et more }), par nom, puis, si l'organisation a ouvert son annuaire, ses personnes ({ source: directory, kind, display_name, emails }) absentes des premiers. L'annuaire n'est rendu qu'à la session système au nom de person ({ identity, tenant }), ou à qui lit les membres (auth.member.read). Droit : contacts.access";
