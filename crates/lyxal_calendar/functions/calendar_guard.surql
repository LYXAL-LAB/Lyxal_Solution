-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- FONCTIONS : gardes des écritures et compteurs (internes)
-- MODULE    : lyxal_calendar
-- ============================================================================
-- Appelées par les événements des tables, dans la transaction de l'écriture, et par les fonctions
-- publiques avant d'écrire : une règle n'existe qu'ici.

DEFINE FUNCTION OVERWRITE fn::calendar_object_refusal($previous: any, $next: any) -> option<string> {
    LET $collection = (SELECT * FROM ONLY $next.collection);
    IF $collection == NONE OR $collection.state != "active" OR $collection.tenant != $next.tenant { RETURN "CALENDAR_WRITE_FORBIDDEN"; };
    IF $previous != NONE AND $previous.tenant != $next.tenant { RETURN "CALENDAR_WRITE_FORBIDDEN"; };
    IF $next.seq != $collection.seq + 1 { RETURN "CALENDAR_CHANGED"; };
    -- Seule une réponse d'invité appliquée par l'hôte laisse le Schedule-Tag en l'état
    LET $tag = $next.schedule_seq;
    IF $tag IS NOT NONE AND $tag != $next.seq AND ($tag != $previous.schedule_seq OR $next.collection != $previous.collection OR !fn::calendar_can({ action: "worker" })) { RETURN "CALENDAR_WRITE_FORBIDDEN"; };
    IF $next.component NOT IN $collection.components { RETURN "CALENDAR_COMPONENT_NOT_SUPPORTED"; };
    LET $limits = fn::calendar_settings_effective({ tenant: $next.tenant });
    IF $next.size > $limits.max_object_bytes AND $next.size > ($previous.size ?? 0) { RETURN "CALENDAR_OBJECT_TOO_LARGE"; };
    LET $entering = $previous == NONE OR $previous.collection != $next.collection;
    IF $entering AND $collection.object_count >= $limits.max_objects { RETURN "CALENDAR_OBJECT_LIMIT"; };
    -- Venu de l'agenda d'un autre, l'objet compte en entier pour son nouveau propriétaire
    LET $counted = IF $entering AND $previous != NONE AND $previous.collection.owner != $collection.owner { 0 } ELSE { ($previous.size ?? 0) + ($previous.announced ?? 0) };
    LET $added = $next.size + ($next.announced ?? 0) - $counted;
    IF $added > 0 AND $collection.owner IS NOT NONE AND fn::calendar_volume($collection.tenant, $collection.owner) + $added > $limits.quota_bytes { RETURN "CALENDAR_QUOTA_EXCEEDED"; };
    RETURN NONE;
} COMMENT "Interne : code du refus d'une écriture d'objet ($previous, $next), ou NONE : agenda actif de la même organisation, numéro suivant de l'agenda, Schedule-Tag suivant ou gardé par l'hôte seul, composant accepté, taille, nombre d'objets et volume du propriétaire, version envoyée gardée comprise. Un objet déjà trop gros peut encore rapetisser, et une écriture qui n'ajoute rien passe toujours";

DEFINE FUNCTION OVERWRITE fn::calendar_object_same_form($previous: any, $next: any) -> bool {
    RETURN $previous != NONE AND $next != NONE AND $previous.collection = $next.collection AND $previous.component = $next.component
        AND ($previous.component != "VEVENT" OR (($previous.privacy = "secret") = ($next.privacy = "secret") AND ($previous.instances IS NONE) = ($next.instances IS NONE)));
} COMMENT "Interne : un objet reste-t-il pour JMAP ce qu'il était ($previous, $next) : même agenda, même composant, toujours ou jamais secret, toujours ou jamais des dates sans leur série";

DEFINE FUNCTION OVERWRITE fn::calendar_object_arrival($previous: any, $next: object) -> object {
    LET $same = fn::calendar_object_same_form($previous, $next);
    LET $known = IF $same AND $next.instances IS NOT NONE { object::from_entries(($previous.instances ?? []).map(|$one| [$one.key, $one.create_seq])) } ELSE { {} };
    RETURN {
        create_seq: IF $same { $previous.create_seq } ELSE { $next.seq },
        instances: IF $next.instances IS NONE { NONE } ELSE { $next.instances.map(|$one| { key: $one.key, create_seq: $known[$one.key] ?? $next.seq }) }
    };
} COMMENT "Interne : numéros d'arrivée d'une écriture ($previous, $next : { collection, component, privacy, instances ([{ key }] ou NONE), seq }) : { create_seq, instances }. Gardés tant que l'objet reste ce qu'il était, celui de l'écriture sinon ; une date nouvelle prend celui de l'écriture";

DEFINE FUNCTION OVERWRITE fn::calendar_object_left($previous: any, $next: any) -> array {
    IF $previous == NONE OR $previous.component != "VEVENT" { RETURN []; };
    LET $same = fn::calendar_object_same_form($previous, $next);
    IF $previous.instances IS NONE { RETURN IF $same { [] } ELSE { [{ instance: NONE, create_seq: $previous.create_seq }] }; };
    LET $kept = IF $same { $next.instances.key } ELSE { [] };
    LET $left = array::complement($previous.instances.key, $kept);
    RETURN (SELECT key AS instance, create_seq FROM $previous.instances WHERE key IN $left);
} COMMENT "Interne : ce qu'un client JMAP avait de cet objet et qui n'existe plus ($previous, $next) : [{ instance (absent : l'événement entier), create_seq }]";

DEFINE FUNCTION OVERWRITE fn::calendar_object_apply($previous: any, $next: any) -> none {
    fn::calendar_alarm_follow($previous, $next);
    -- L'objet quitte son agenda : supprimé, déplacé ou renommé
    LET $leaves = $previous != NONE AND ($next == NONE OR $next.collection != $previous.collection);
    LET $unnamed = $previous != NONE AND ($leaves OR $next.name != $previous.name);
    -- JMAP ne connaît que les événements : en devenir autre chose, ou changer de nature, c'est disparaître
    LET $left_forms = fn::calendar_object_left($previous, $next);
    IF $unnamed OR !array::is_empty($left_forms) {
        LET $home = $previous.collection;
        LET $left = (SELECT id, tenant, seq, state FROM ONLY $home);
        IF $left != NONE AND $left.state = "active" AND record::exists($left.tenant) {
            LET $seq = IF $leaves { $left.seq + 1 } ELSE { $next.seq };
            LET $name = IF $unnamed { $previous.name } ELSE { NONE };
            IF array::is_empty($left_forms) { CREATE calendar_tombstone CONTENT { tenant: $left.tenant, collection: $left.id, name: $name, seq: $seq }; };
            -- Le nom, unique, est porté par la première
            FOR $index IN 0..array::len($left_forms) {
                CREATE calendar_tombstone CONTENT {
                    tenant: $left.tenant, collection: $left.id, name: IF $index = 0 { $name } ELSE { NONE }, seq: $seq,
                    object: $previous.id, instance: $left_forms[$index].instance, create_seq: $left_forms[$index].create_seq, secret: $previous.privacy = "secret"
                };
            };
            IF $leaves {
                UPDATE $left.id SET seq = $seq, object_count -= 1, total_size -= $previous.size + ($previous.announced ?? 0);
            };
        };
    };
    -- Valeurs personnelles : suivent l'événement, partent avec lui ou quand il devient secret
    IF $previous != NONE AND ($next == NONE OR $next.component != "VEVENT" OR ($next.privacy = "secret" AND $previous.privacy != "secret")) { LET $object = $previous.id; DELETE calendar_personal WHERE object = $object; }
    ELSE IF $leaves { fn::calendar_personal_follow($next.id, $next.collection); };
    IF $next == NONE { RETURN NONE; };
    LET $same = $previous != NONE AND $previous.collection = $next.collection;
    LET $place = $next.collection;
    LET $arriving = $next.name;
    IF !$same OR $previous.name != $next.name {
        -- Au plus une : le nom est unique. Sans object, elle ne dit plus rien
        LET $stone = (SELECT id, object FROM ONLY calendar_tombstone WHERE collection = $place AND name = $arriving LIMIT 1);
        IF $stone.object IS NOT NONE { UPDATE $stone.id SET name = NONE RETURN NONE; } ELSE IF $stone != NONE { DELETE $stone.id; };
    };
    UPDATE $next.collection SET seq = $next.seq, object_count += IF $same { 0 } ELSE { 1 }, total_size += $next.size + ($next.announced ?? 0) - IF $same { $previous.size + ($previous.announced ?? 0) } ELSE { 0 };
    RETURN NONE;
} COMMENT "Interne : suites d'une écriture d'objet ($previous, $next) : numéro et compteurs de l'agenda, pierres tombales de ce que JMAP n'y voit plus (fn::calendar_object_left), nom effacé où il arrive ; valeurs personnelles et rappels à examiner. Sans effet dans un agenda en cours de suppression";

DEFINE FUNCTION OVERWRITE fn::calendar_turn_take($tenant: record<auth_organization>, $place: record) -> none {
    UPSERT type::record("calendar_turn", [$tenant, $place]) SET tenant = $tenant, place = $place, taken = (taken ?? 0) + 1 RETURN NONE;
    RETURN NONE;
} COMMENT "Interne : prend le tour de créer sous un plafond ($place : personne ou agenda), avant de compter ; deux créations simultanées se heurtent ici et l'une est rejouée";

DEFINE FUNCTION OVERWRITE fn::calendar_collection_refusal($previous: any, $next: any) -> option<string> {
    IF $previous == NONE {
        IF $next.state != "active" OR $next.seq != 0 OR $next.floor != 0 OR $next.object_count != 0 OR $next.total_size != 0 OR $next.departed_at IS NOT NONE { RETURN "CALENDAR_WRITE_FORBIDDEN"; };
        LET $limit = fn::calendar_settings_effective({ tenant: $next.tenant }).max_calendars;
        RETURN IF array::len(SELECT VALUE id FROM calendar_collection WHERE owner = $next.owner AND state = "active" AND tenant = $next.tenant AND id != $next.id) >= $limit { "CALENDAR_COLLECTION_LIMIT" } ELSE { NONE };
    };
    IF $previous.state = "deleting" AND $next.state != "deleting" { RETURN "CALENDAR_WRITE_FORBIDDEN"; };
    -- Un administrateur ne supprime pas l'agenda d'autrui
    IF $previous.state != $next.state AND !fn::calendar_can({ action: "access", tenant: $next.tenant, owner: $previous.owner }) AND !fn::calendar_can({ action: "worker" }) { RETURN "CALENDAR_WRITE_FORBIDDEN"; };
    IF $previous.owner = $next.owner OR $next.owner IS NONE { RETURN NONE; };
    -- Transfert : administrateur, propriétaire parti, destinataire membre actif, d'où que vienne l'écriture
    IF !fn::calendar_can({ action: "manage", tenant: $next.tenant }) { RETURN "CALENDAR_WRITE_FORBIDDEN"; };
    IF fn::calendar_owner_present($previous) != false { RETURN "CALENDAR_OWNER_PRESENT"; };
    LET $member = fn::auth_organization_member_check({ organization: <string> $next.tenant, identity: <string> $next.owner });
    RETURN IF $member.ok AND $member.data.member { NONE } ELSE { "CALENDAR_WRITE_FORBIDDEN" };
} COMMENT "Interne : code du refus d'une écriture d'agenda ($previous, $next), ou NONE : créé vide et actif, dans la limite d'agendas de la personne ; jamais rouvert ; fermé par son propriétaire ou la maintenance ; donné par un administrateur à un membre actif, une fois le propriétaire parti";
