-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- EVENTS : lyxal_calendar — gardes des écritures et compteurs
-- MODULE : lyxal_calendar
-- RÔLE   : Refuser une écriture qui casse une règle, puis tenir numéros, compteurs et pierres tombales
-- ============================================================================
-- Dans la transaction de chaque écriture, d'où qu'elle vienne. Un refus (THROW du code CALENDAR_*)
-- annule l'écriture ; la fonction publique l'a rendu lisible avant.

DEFINE EVENT OVERWRITE calendar_collection_guard ON TABLE calendar_collection
WHEN $event IN ["CREATE", "UPDATE"]
THEN {
    IF $event = "CREATE" AND $after.owner IS NOT NONE { fn::calendar_turn_take($after.tenant, $after.owner); };
    LET $refusal = fn::calendar_collection_refusal($before, $after);
    IF $refusal IS NOT NONE { THROW $refusal; };
    IF $event = "UPDATE" AND ($before.owner != $after.owner OR $before.state != $after.state) { fn::calendar_feed_cut($after.id); };
    -- Une date sans fuseau sonne à une autre heure
    IF $event = "UPDATE" AND $before.timezone != $after.timezone { fn::calendar_alarm_wake($after.id, false); };
};

DEFINE EVENT OVERWRITE calendar_view_reminders ON TABLE calendar_view
WHEN $event = "UPDATE" AND $before.reminders != "on" AND $after.reminders = "on"
THEN { fn::calendar_alarm_wake($after.collection, true); };

DEFINE EVENT OVERWRITE calendar_object_guard ON TABLE calendar_object
WHEN $event IN ["CREATE", "UPDATE", "DELETE"]
THEN {
    LET $refusal = IF $after == NONE { NONE } ELSE { fn::calendar_object_refusal($before, $after) };
    IF $refusal IS NOT NONE { THROW $refusal; };
    -- Numéro d'arrivée : celui de l'écriture qui l'a fait entrer dans son agenda
    LET $arrival = IF $after == NONE { NONE } ELSE IF $before != NONE AND $before.collection = $after.collection AND $before.component = $after.component { $before.create_seq } ELSE { $after.seq };
    IF $after.create_seq != $arrival { THROW "CALENDAR_WRITE_FORBIDDEN"; };
    fn::calendar_object_apply($before, $after);
};

DEFINE EVENT OVERWRITE calendar_access_guard ON TABLE calendar_access
WHEN $event IN ["CREATE", "UPDATE"]
THEN {
    IF $event = "CREATE" AND record::exists($after.out) { fn::calendar_turn_take($after.tenant, $after.out); };
    -- Seule la garde sait si le bénéficiaire existe : qui partage ne lit pas forcément l'annuaire
    LET $refusal = IF record::exists($after.in) { fn::calendar_access_refusal($before, $after) } ELSE { "CALENDAR_GRANTEE_INVALID" };
    IF $refusal IS NOT NONE { THROW $refusal; };
};
