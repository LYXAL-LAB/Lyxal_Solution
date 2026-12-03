-- ============================================================================
-- FONCTIONS : compteurs d'utilisation (PR A6, plan §5.6)
-- MODULE    : lyxal_connect
-- ============================================================================
-- Chaque nœud cumule en mémoire les appels d'opérations (UsageLedger, Rust) et les écrit une
-- fois par minute par fn::connect_usage_flush (session système, par lots de 500 au plus ; chaque
-- lot porte un identifiant tiré par le nœud, inscrit dans connect_usage_batch dans la même
-- transaction : un lot renvoyé après une réponse perdue n'est pas compté deux fois) ; la
-- lecture passe par fn::connect_usage_list (droit connect.audit.read). Aucune donnée personnelle
-- ni secret : des nombres d'appels et d'octets par jour, organisation, connexion et service.

-- ----------------------------------------------------------------------------
-- fn::connect_usage_flush
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_usage_flush($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        batch: { checks: [|$v: any| fn::validation_uuid($v)], required: true },
        items: { checks: [|$v: any| fn::validation_array_objects($v, false), |$v: any| fn::validation_array_length($v, 1, 500)], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::connect_invalid($params, $report.by_field); };
    LET $p = $report.value;
    -- Compteurs écrits par la session système de l'hôte seulement (aucune écriture d'un utilisateur)
    IF !fn::connect_caller().system { RETURN fn::error_result("CONNECT_PERMISSION_DENIED", $p.language, {}); };
    -- Lot déjà ajouté (réponse perdue, lot renvoyé par le nœud) : rien n'est ajouté une seconde fois
    LET $batch = type::record("connect_usage_batch", $p.batch);
    IF record::exists($batch) { RETURN fn::result_ok({ written: 0, skipped: 0, replayed: true }); };
    LET $now = time::now();
    -- Jour d'un cumul : dans la conservation, au plus demain (horloges des nœuds décalées)
    LET $oldest = time::floor($now, 1d) - duration::from_days(fn::connect_settings_effective({}).usage_retention_days);
    LET $latest = $now + 1d;
    -- Cumuls contrôlés un à un par le moteur de lyxal_core
    LET $checks = array::map($p.items, |$i| fn::validation_fields_execute($i, {
        tenant: { checks: [|$v: any| fn::validation_record($v, "auth_organization")], required: true },
        connection: { checks: [|$v: any| fn::validation_record($v, "connect_connection")], required: true },
        service: { checks: [|$v: any| fn::validation_optional_string($v, 1, 64)] },
        day: { checks: [|$v: any| fn::validation_datetime($v, $oldest, $latest)], required: true },
        succeeded: { checks: [|$v: any| fn::validation_integer($v, 0, 1000000000)], default: 0 },
        refused: { checks: [|$v: any| fn::validation_integer($v, 0, 1000000000)], default: 0 },
        failed: { checks: [|$v: any| fn::validation_integer($v, 0, 1000000000)], default: 0 },
        bytes_sent: { checks: [|$v: any| fn::validation_integer($v, 0, NONE)], default: 0 },
        bytes_received: { checks: [|$v: any| fn::validation_integer($v, 0, NONE)], default: 0 }
    }, "reject"));
    LET $refused = array::filter(array::map($checks, |$c, $n| IF $c.valid { NONE } ELSE { { index: $n, fields: $c.by_field } }), |$c| $c IS NOT NONE);
    IF array::len($refused) > 0 { RETURN fn::connect_invalid($params, { items: $refused }); };
    LET $items = array::map($checks, |$c| $c.value);
    -- Lot inscrit dans la même transaction que les ajouts (deux envois simultanés : le second
    -- échoue sur la clé et, rejoué, trouve le lot inscrit)
    LET $marked = (CREATE ONLY $batch CONTENT { at: $now, items: array::len($items) } RETURN id);
    IF $marked == NONE { RETURN fn::error_result("CONNECT_WRITE_FORBIDDEN", $p.language, { table: "connect_usage_batch" }); };
    -- Connexions lues une fois (organisation et connecteur font foi, pas le cumul)
    LET $rows = (SELECT id, tenant, connector FROM array::distinct(array::map($items, |$i| $i.connection)));
    LET $known = object::from_entries(array::map($rows, |$r| [<string> $r.id, $r]));
    LET $outcomes = array::map($items, |$i| {
        LET $row = $known[<string> $i.connection];
        -- Connexion inconnue ou d'une autre organisation (refus d'un appel mal adressé) : écarté
        IF $row IS NONE OR $row.tenant != $i.tenant { RETURN "skipped"; };
        LET $day = time::floor($i.day, 1d);
        LET $service = $i.service ?? "";
        LET $saved = (UPSERT ONLY type::record("connect_usage", [$i.tenant, $day, $i.connection, $service]) SET
            tenant = $i.tenant, day = $day, connection = $i.connection, connector = $row.connector, service = $service,
            succeeded += $i.succeeded, refused += $i.refused, failed += $i.failed,
            bytes_sent += $i.bytes_sent, bytes_received += $i.bytes_received
            RETURN id);
        RETURN IF $saved == NONE { "forbidden" } ELSE { "written" };
    });
    IF "forbidden" IN $outcomes { RETURN fn::error_result("CONNECT_WRITE_FORBIDDEN", $p.language, { table: "connect_usage" }); };
    RETURN fn::result_ok({
        written: array::len(array::filter($outcomes, |$o| $o = "written")),
        skipped: array::len(array::filter($outcomes, |$o| $o = "skipped")),
        replayed: false
    });
} COMMENT "Session système : écrit les compteurs cumulés en mémoire par un nœud ({ batch : UUID du lot tiré par le nœud et gardé jusqu'à la confirmation, items : 1 à 500 cumuls { tenant, connection, service (absent : refus avant la préparation), day (jour UTC du cumul, dans la conservation usage_retention_days, au plus demain), succeeded, refused, failed, bytes_sent, bytes_received } }) : chaque cumul est ajouté à la ligne [organisation, jour, connexion, service] de connect_usage (UPSERT, connecteur lu sur la connexion) ; cumul d'une connexion inconnue ou d'une autre organisation écarté (skipped) ; lot inscrit dans connect_usage_batch dans la même transaction, lot déjà inscrit (réponse perdue puis lot renvoyé) : rien n'est ajouté (replayed). { written, skipped, replayed }. Jamais une écriture par appel : la tâche du nœud écrit une fois par minute";

-- ----------------------------------------------------------------------------
-- fn::connect_usage_list
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_usage_list($params: object) {
    LET $report = fn::validation_object_execute($params, {
        fields: {
            tenant: { pipeline: [{ rule: "record", options: { expected_table: "auth_organization" } }], required: true },
            from: { pipeline: [{ rule: "datetime" }] },
            to: { pipeline: [{ rule: "datetime" }] },
            connection: { pipeline: [{ rule: "record", options: { expected_table: "connect_connection" } }] },
            connector: { pipeline: [{ rule: "snake_case_name", options: { min_length: 1, max_length: 64 } }] },
            limit: { pipeline: [{ rule: "integer", options: { min_value: 1, max_value: 1000 } }], default: 200 },
            start: { pipeline: [{ rule: "integer", options: { min_value: 0 } }], default: 0 },
            language: { pipeline: [{ rule: "language_code", options: { allow_alpha3: false } }], default: "fr" }
        },
        unknown_keys: "reject"
    }, 30);
    IF !$report.valid { RETURN fn::connect_invalid($params, $report.by_field); };
    LET $p = $report.value;
    IF !fn::connect_can({ action: "audit", tenant: $p.tenant }) { RETURN fn::error_result("CONNECT_PERMISSION_DENIED", $p.language, {}); };
    -- Période en jours entiers (UTC) : 30 derniers jours par défaut, 400 jours au plus
    LET $to = time::floor($p.to ?? time::now(), 1d);
    LET $from = time::floor($p.from ?? ($to - 29d), 1d);
    IF $from > $to OR $to - $from >= 400d { RETURN fn::error_result("CONNECT_USAGE_RANGE_INVALID", $p.language, { max_days: 400 }); };
    -- Plage d'identifiants [organisation, jour, …] : aucun index, aucune autre organisation lue
    LET $rows = (SELECT day, connection, connector, service, succeeded, refused, failed, bytes_sent, bytes_received
        FROM connect_usage:[$p.tenant, $from]..[$p.tenant, $to + 1d]
        WHERE ($p.connection IS NONE OR connection = $p.connection) AND ($p.connector IS NONE OR connector = $p.connector)
        ORDER BY day DESC, connector ASC, connection ASC, service ASC);
    RETURN fn::result_ok({
        from: $from,
        to: $to,
        items: array::slice($rows, $p.start, $p.start + $p.limit),
        total: array::len($rows),
        totals: {
            succeeded: math::sum($rows.succeeded),
            refused: math::sum($rows.refused),
            failed: math::sum($rows.failed),
            bytes_sent: math::sum($rows.bytes_sent),
            bytes_received: math::sum($rows.bytes_received)
        }
    });
} COMMENT "Compteurs d'utilisation d'une organisation ({ tenant, from, to (jours UTC inclus ; 30 derniers jours par défaut, 400 jours au plus, sinon CONNECT_USAGE_RANGE_INVALID), connection, connector, limit (1 000 au plus), start }) : { from, to, items (une ligne par jour, connexion et service : day, connection, connector, service, succeeded, refused, failed, bytes_sent, bytes_received ; les plus récents d'abord), total (lignes), totals (sommes de la période filtrée) }. Droit connect.audit.read de l'organisation";
