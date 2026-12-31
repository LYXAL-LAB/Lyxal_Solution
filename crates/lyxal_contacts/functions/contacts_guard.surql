-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- FONCTIONS : gardes des écritures et compteurs (internes)
-- MODULE    : lyxal_contacts
-- ============================================================================
-- Appelées par les événements des tables, dans la transaction de l'écriture, et par les fonctions
-- publiques avant d'écrire : une règle n'existe qu'ici.

DEFINE FUNCTION OVERWRITE fn::contacts_card_refusal($previous: any, $next: any) -> option<string> {
    LET $book = (SELECT * FROM ONLY $next.book);
    IF $book == NONE OR $book.state != "active" OR $book.tenant != $next.tenant { RETURN "CONTACTS_WRITE_FORBIDDEN"; };
    IF $previous != NONE AND $previous.tenant != $next.tenant { RETURN "CONTACTS_WRITE_FORBIDDEN"; };
    IF $next.seq != $book.seq + 1 { RETURN "CONTACTS_CHANGED"; };
    LET $limits = fn::contacts_settings_effective({ tenant: $next.tenant });
    IF $next.size > $limits.max_card_bytes AND $next.size > ($previous.size ?? 0) { RETURN "CONTACTS_CARD_TOO_LARGE"; };
    LET $entering = $previous == NONE OR $previous.book != $next.book;
    IF $entering AND $book.card_count >= $limits.max_cards { RETURN "CONTACTS_CARD_LIMIT"; };
    -- Venu du carnet d'un autre, le contact compte en entier pour son nouveau propriétaire
    LET $counted = IF $entering AND $previous != NONE AND $previous.book.owner != $book.owner { 0 } ELSE { $previous.size ?? 0 };
    LET $added = $next.size - $counted;
    IF $added > 0 AND $book.owner IS NOT NONE
        AND math::sum(SELECT VALUE total_size FROM contacts_book WHERE owner = $book.owner AND state = "active" AND tenant = $book.tenant) + $added > $limits.quota_bytes { RETURN "CONTACTS_QUOTA_EXCEEDED"; };
    RETURN NONE;
} COMMENT "Interne : code du refus d'une écriture de contact ($previous, $next), ou NONE : carnet actif de la même organisation, numéro suivant du carnet, taille, nombre de contacts et volume de la personne. Un contact déjà trop gros peut encore rapetisser, et une écriture qui n'ajoute rien passe toujours";

DEFINE FUNCTION OVERWRITE fn::contacts_card_apply($previous: any, $next: any) -> none {
    -- Le contact quitte son carnet : supprimé, déplacé ou renommé
    IF $previous != NONE AND ($next == NONE OR $next.book != $previous.book OR $next.name != $previous.name) {
        LET $home = $previous.book;
        LET $left = (SELECT id, tenant, seq, state FROM ONLY $home);
        IF $left != NONE AND $left.state = "active" AND record::exists($left.tenant) {
            LET $seq = IF $next != NONE AND $next.book = $previous.book { $next.seq } ELSE { $left.seq + 1 };
            LET $leaves = $next == NONE OR $next.book != $previous.book;
            CREATE contacts_tombstone CONTENT {
                tenant: $left.tenant, book: $left.id, name: $previous.name, seq: $seq,
                card: IF $leaves { $previous.id } ELSE { NONE }, create_seq: IF $leaves { $previous.create_seq } ELSE { NONE }
            };
            IF $leaves {
                UPDATE $left.id SET seq = $seq, card_count -= 1, total_size -= $previous.size;
            };
        };
    };
    IF $next == NONE { RETURN NONE; };
    LET $same = $previous != NONE AND $previous.book = $next.book;
    LET $place = $next.book;
    LET $arriving = $next.name;
    IF !$same OR $previous.name != $next.name {
        -- Au plus une : le nom est unique. Sans card, elle ne dit plus rien
        LET $stone = (SELECT id, card FROM ONLY contacts_tombstone WHERE book = $place AND name = $arriving LIMIT 1);
        IF $stone.card IS NOT NONE { UPDATE $stone.id SET name = NONE RETURN NONE; } ELSE IF $stone != NONE { DELETE $stone.id; };
    };
    UPDATE $next.book SET seq = $next.seq, card_count += IF $same { 0 } ELSE { 1 }, total_size += $next.size - IF $same { $previous.size } ELSE { 0 };
    RETURN NONE;
} COMMENT "Interne : suites d'une écriture de contact ($previous, $next) : numéro et compteurs du carnet, pierre tombale posée où il n'est plus, et son nom effacé où il arrive. Sans effet dans un carnet en cours de suppression";

DEFINE FUNCTION OVERWRITE fn::contacts_turn_take($tenant: record<auth_organization>, $place: record) -> none {
    UPSERT type::record("contacts_turn", [$tenant, $place]) SET tenant = $tenant, place = $place, taken = (taken ?? 0) + 1 RETURN NONE;
    RETURN NONE;
} COMMENT "Interne : prend le tour de créer sous un plafond ($place : personne ou carnet), avant de compter ; deux créations simultanées se heurtent ici et l'une est rejouée";

DEFINE FUNCTION OVERWRITE fn::contacts_book_refusal($previous: any, $next: any) -> option<string> {
    IF $previous == NONE {
        IF $next.state != "active" OR $next.seq != 0 OR $next.floor != 0 OR $next.card_count != 0 OR $next.total_size != 0 OR $next.departed_at IS NOT NONE { RETURN "CONTACTS_WRITE_FORBIDDEN"; };
        LET $limit = fn::contacts_settings_effective({ tenant: $next.tenant }).max_books;
        RETURN IF array::len(SELECT VALUE id FROM contacts_book WHERE owner = $next.owner AND state = "active" AND tenant = $next.tenant AND id != $next.id) >= $limit { "CONTACTS_BOOK_LIMIT" } ELSE { NONE };
    };
    IF $previous.state = "deleting" AND $next.state != "deleting" { RETURN "CONTACTS_WRITE_FORBIDDEN"; };
    -- Un administrateur ne supprime pas le carnet d'autrui
    IF $previous.state != $next.state AND !fn::contacts_can({ action: "access", tenant: $next.tenant, owner: $previous.owner }) AND !fn::contacts_can({ action: "worker" }) { RETURN "CONTACTS_WRITE_FORBIDDEN"; };
    IF $previous.owner = $next.owner OR $next.owner IS NONE { RETURN NONE; };
    -- Transfert : administrateur, propriétaire parti, destinataire membre actif, d'où que vienne l'écriture
    IF !fn::contacts_can({ action: "manage", tenant: $next.tenant }) { RETURN "CONTACTS_WRITE_FORBIDDEN"; };
    IF fn::contacts_owner_present($previous) != false { RETURN "CONTACTS_OWNER_PRESENT"; };
    LET $member = fn::auth_organization_member_check({ organization: <string> $next.tenant, identity: <string> $next.owner });
    RETURN IF $member.ok AND $member.data.member { NONE } ELSE { "CONTACTS_WRITE_FORBIDDEN" };
} COMMENT "Interne : code du refus d'une écriture de carnet ($previous, $next), ou NONE : créé vide et actif, dans la limite de carnets de la personne ; jamais rouvert ; fermé par son propriétaire ou la maintenance ; donné par un administrateur à un membre actif, une fois le propriétaire parti";
