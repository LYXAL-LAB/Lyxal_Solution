-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- EVENTS : lyxal_contacts — gardes des écritures et compteurs
-- MODULE : lyxal_contacts
-- RÔLE   : Refuser une écriture qui casse une règle, puis tenir numéros, compteurs et pierres tombales
-- ============================================================================
-- Dans la transaction de chaque écriture, d'où qu'elle vienne. Un refus (THROW du code CONTACTS_*)
-- annule l'écriture ; la fonction publique l'a rendu lisible avant.

DEFINE EVENT OVERWRITE contacts_book_guard ON TABLE contacts_book
WHEN $event IN ["CREATE", "UPDATE"]
THEN {
    IF $event = "CREATE" AND $after.owner IS NOT NONE { fn::contacts_turn_take($after.tenant, $after.owner); };
    LET $refusal = fn::contacts_book_refusal($before, $after);
    IF $refusal IS NOT NONE { THROW $refusal; };
};

DEFINE EVENT OVERWRITE contacts_card_guard ON TABLE contacts_card
WHEN $event IN ["CREATE", "UPDATE", "DELETE"]
THEN {
    LET $refusal = IF $after == NONE { NONE } ELSE { fn::contacts_card_refusal($before, $after) };
    IF $refusal IS NOT NONE { THROW $refusal; };
    -- Numéro d'arrivée : celui de l'écriture qui l'a fait entrer dans son carnet
    LET $arrival = IF $after == NONE { NONE } ELSE IF $before != NONE AND $before.book = $after.book { $before.create_seq } ELSE { $after.seq };
    IF $after.create_seq != $arrival { THROW "CONTACTS_WRITE_FORBIDDEN"; };
    -- Un UID seul chez le propriétaire se cherche dans tous ses carnets : une arrivée à la fois
    IF $after.alone AND $before.book != $after.book {
        LET $owner = $after.book.owner;
        IF $owner IS NOT NONE { fn::contacts_turn_take($after.tenant, $owner); };
    };
    fn::contacts_card_apply($before, $after);
};

DEFINE EVENT OVERWRITE contacts_access_guard ON TABLE contacts_access
WHEN $event IN ["CREATE", "UPDATE"]
THEN {
    IF $event = "CREATE" AND record::exists($after.out) { fn::contacts_turn_take($after.tenant, $after.out); };
    -- Seule la garde sait si le bénéficiaire existe : qui partage ne lit pas forcément l'annuaire
    LET $refusal = IF record::exists($after.in) { fn::contacts_access_refusal($before, $after) } ELSE { "CONTACTS_GRANTEE_INVALID" };
    IF $refusal IS NOT NONE { THROW $refusal; };
};
