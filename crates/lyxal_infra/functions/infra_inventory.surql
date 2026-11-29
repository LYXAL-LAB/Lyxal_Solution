-- ============================================================================
-- FONCTIONS : worker de l'inventaire (adresses IP, serveurs, DNS inverse)
-- MODULE    : lyxal_infra
-- ============================================================================
-- Appelées par la tâche infra.inventory exécutée dans lyxal-server : droit infra.worker ou
-- session système. Une passe d'un compte : fn::infra_inventory_claim, lecture chez l'hébergeur
-- (Rust), fn::infra_inventory_observe, fn::infra_inventory_plan, puis pour chaque nom inverse à
-- écrire : contrôle du nom sur les serveurs faisant autorité (Rust), fn::infra_ip_reverse_begin
-- (intention notée avant l'appel), écriture chez l'hébergeur (Rust),
-- fn::infra_ip_reverse_result ; vérification du DNS inverse (Rust, fn::infra_ip_verify_result) ;
-- fn::infra_inventory_release. Toute écriture d'une passe exige le jeton de réservation du compte
-- (INFRA_ZONE_CLAIM_LOST). Un échec de l'inventaire n'arrête jamais le DNS du compte : il est
-- noté dans inventory_error, jamais dans l'état du compte.

-- ----------------------------------------------------------------------------
-- fn::infra__inventory_check (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::infra__inventory_check($account: record<infra_account>, $claim: string) -> object {
    LET $row = (SELECT * FROM ONLY $account);
    IF $row == NONE { RETURN { code: "INFRA_ACCOUNT_NOT_FOUND", account: NONE }; };
    IF $row.inventory_claim != $claim OR $row.inventory_locked_until IS NONE OR $row.inventory_locked_until <= time::now() { RETURN { code: "INFRA_ZONE_CLAIM_LOST", account: NONE }; };
    RETURN { code: NONE, account: $row };
} COMMENT "Interne : { code : NONE, account } si le compte est réservé pour l'inventaire par ce jeton et que la réservation court ; sinon { code : INFRA_ACCOUNT_NOT_FOUND ou INFRA_ZONE_CLAIM_LOST }";

-- ----------------------------------------------------------------------------
-- fn::infra_inventory_due
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::infra_inventory_due($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        limit: { checks: [|$v: any| fn::validation_integer($v, 1, 100)], default: 20 },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    LET $refusal = fn::infra__worker_refusal($report, $params);
    IF $refusal IS NOT NONE { RETURN $refusal; };
    LET $p = $report.value;
    LET $rows = (SELECT id, inventoried_at FROM infra_account
        WHERE state = "active" AND (inventory_locked_until IS NONE OR inventory_locked_until <= time::now()) ORDER BY inventoried_at ASC, id ASC);
    RETURN fn::result_ok({ items: array::map(array::slice($rows, 0, $p.limit), |$a| { account: $a.id }) });
} COMMENT "Worker : comptes actifs à inventorier ({ limit : 100 au plus }), non réservés, le moins récemment inventorié d'abord : { items : [{ account }] }. Droit infra.worker, session système";

-- ----------------------------------------------------------------------------
-- fn::infra_inventory_claim
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::infra_inventory_claim($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        account: { checks: [|$v: any| fn::validation_record($v, "infra_account")], required: true },
        ttl_seconds: { checks: [|$v: any| fn::validation_integer($v, 60, 900)], default: 300 },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    LET $refusal = fn::infra__worker_refusal($report, $params);
    IF $refusal IS NOT NONE { RETURN $refusal; };
    LET $p = $report.value;
    IF !record::exists($p.account) { RETURN fn::error_result("INFRA_ACCOUNT_NOT_FOUND", $p.language, { account: <string> $p.account }); };
    LET $claim_token = <string> rand::uuid::v7();
    LET $until = time::now() + <duration> (<string> $p.ttl_seconds + "s");
    LET $claimed = (UPDATE ONLY $p.account SET inventory_claim = $claim_token, inventory_claimed_at = time::now(), inventory_locked_until = $until
        WHERE inventory_locked_until IS NONE OR inventory_locked_until <= time::now());
    IF $claimed == NONE { RETURN fn::error_result("INFRA_ZONE_CLAIM_LOST", $p.language, { account: <string> $p.account }); };
    RETURN fn::result_ok({
        account: $claimed.id,
        claim: $claim_token,
        locked_until: $until,
        provider: $claimed.provider,
        credentials_path: $claimed.credentials_path,
        settings: $claimed.settings,
        state: $claimed.state
    });
} COMMENT "Worker : réserve un compte pour une passe d'inventaire ({ account, ttl_seconds : 60 à 900, 300 par défaut }) : jeton (UUID) rendu avec ce qu'il faut pour appeler l'hébergeur (provider, credentials_path, settings, state ; chemin du secret, jamais de valeur) ; compte déjà réservé : INFRA_ZONE_CLAIM_LOST. Droit infra.worker, session système";

-- ----------------------------------------------------------------------------
-- fn::infra__inventory_ip (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::infra__inventory_ip($item: any, $index: int) -> object {
    LET $report = fn::validation_fields_execute($item, {
        provider_id: { checks: [|$v: any| fn::validation_required_string($v, 1, 128)], required: true },
        address: { checks: [|$v: any| fn::validation_ip($v, NONE)], required: true },
        version: { checks: [|$v: any| fn::validation_enum($v, ["v4", "v6"], true)], required: true },
        provider_zone: { checks: [|$v: any| fn::validation_required_string($v, 1, 32)] },
        region: { checks: [|$v: any| fn::validation_required_string($v, 1, 32)] },
        server: { checks: [|$v: any| fn::validation_required_string($v, 1, 128)] },
        reverse: { checks: [|$v: any| fn::validation_required_string($v, 1, 255)] }
    }, "reject");
    RETURN IF $report.valid { { valid: true, value: object::extend($report.value, { address: fn::sanitize_lowercase($report.value.address) }), errors: {} } }
        ELSE { { valid: false, value: NONE, errors: object::from_entries(array::map(object::entries($report.by_field), |$e| ["ips[" + <string> $index + "]." + $e[0], $e[1]])) } };
} COMMENT "Interne : adresse IP lue chez le fournisseur ($item, rang $index) contrôlée par fn::validation_fields_execute (provider_id, address, version : v4 ou v6, provider_zone, region, server : identifiant du serveur, reverse : nom inverse lu, absent pour le nom par défaut) ; adresse en minuscules. Rend { valid, value, errors }";

-- ----------------------------------------------------------------------------
-- fn::infra__inventory_server (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::infra__inventory_server($item: any, $index: int) -> object {
    LET $report = fn::validation_fields_execute($item, {
        provider_id: { checks: [|$v: any| fn::validation_required_string($v, 1, 128)], required: true },
        name: { checks: [|$v: any| fn::validation_max_length($v, 255)], required: true },
        provider_zone: { checks: [|$v: any| fn::validation_required_string($v, 1, 32)] },
        state: { checks: [|$v: any| fn::validation_required_string($v, 1, 32)], required: true },
        type: { checks: [|$v: any| fn::validation_max_length($v, 64)], required: true },
        public_ips: { checks: [|$v: any| fn::validation_array_of_strings($v, false, 1, 64), |$v: any| fn::validation_array_length($v, 0, 64)], default: [] },
        security_groups: { checks: [|$v: any| fn::validation_array_of_strings($v, false, 1, 128), |$v: any| fn::validation_array_length($v, 0, 16)], default: [] },
        smtp_blocked: { checks: [|$v: any| fn::validation_boolean($v)], required: true }
    }, "reject");
    RETURN IF $report.valid { { valid: true, value: $report.value, errors: {} } }
        ELSE { { valid: false, value: NONE, errors: object::from_entries(array::map(object::entries($report.by_field), |$e| ["servers[" + <string> $index + "]." + $e[0], $e[1]])) } };
} COMMENT "Interne : serveur lu chez le fournisseur ($item, rang $index) contrôlé par fn::validation_fields_execute (provider_id, name, provider_zone, state, type, public_ips : 64 au plus, security_groups : 16 au plus, smtp_blocked). Rend { valid, value, errors }";

-- ----------------------------------------------------------------------------
-- fn::infra__inventory_servers (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::infra__inventory_servers($account: record<infra_account>, $servers: array) -> object {
    -- Écriture par différence : seules les lignes nouvelles ou changées sont écrites
    LET $incoming = array::map($servers, |$s| object::extend($s, { id: fn::infra__inventory_key("infra_server", $account, $s.provider_id) }));
    LET $start = time::now();
    FOR $s IN $incoming {
        LET $old = (SELECT name, provider_zone, state, type, public_ips, security_groups, smtp_blocked FROM ONLY $s.id);
        IF $old == NONE OR $old.name != $s.name OR $old.provider_zone != $s.provider_zone OR $old.state != $s.state OR $old.type != $s.type
            OR $old.public_ips != $s.public_ips OR $old.security_groups != $s.security_groups OR $old.smtp_blocked != $s.smtp_blocked {
            UPSERT $s.id CONTENT { account: $account, provider_id: $s.provider_id, name: $s.name, provider_zone: $s.provider_zone, state: $s.state,
                type: $s.type, public_ips: $s.public_ips, security_groups: $s.security_groups, smtp_blocked: $s.smtp_blocked, seen_at: time::now() };
        };
    };
    LET $removed = (DELETE infra_server WHERE account = $account AND id NOT IN $incoming.id RETURN BEFORE);
    IF count(SELECT id FROM infra_server WHERE account = $account) != array::len($incoming) { THROW "INFRA_WRITE_FORBIDDEN"; };
    RETURN {
        total: array::len($incoming),
        written: count(SELECT id FROM infra_server WHERE account = $account AND seen_at >= $start),
        removed: array::len($removed),
        by_provider: fn::utils_collection_index_by(array::map($incoming, |$s| { provider_id: $s.provider_id, id: $s.id }), "provider_id")
    };
} COMMENT "Interne : serveurs d'un compte ($account, $servers contrôlés) écrits par différence (lignes nouvelles ou changées), disparus supprimés ; rend { total, written, removed, by_provider (identifiant du fournisseur → clé) }";

-- ----------------------------------------------------------------------------
-- fn::infra__inventory_ips (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::infra__inventory_ips($account: record<infra_account>, $ips: array, $servers: object) -> object {
    LET $incoming = array::map($ips, |$i| object::extend($i, {
        id: fn::infra__inventory_key("infra_ip", $account, $i.provider_id),
        server_id: IF $i.server IS NONE { NONE } ELSE { $servers[$i.server].id }
    }));
    LET $start = time::now();
    FOR $i IN $incoming {
        LET $old = (SELECT * FROM ONLY $i.id);
        IF $old == NONE {
            CREATE $i.id CONTENT { account: $account, provider_id: $i.provider_id, address: $i.address, version: $i.version, provider_zone: $i.provider_zone,
                region: $i.region, server: $i.server_id, reverse_observed: $i.reverse, state: "unmanaged", seen_at: time::now() };
        } ELSE IF $old.missing OR $old.address != $i.address OR $old.version != $i.version OR $old.provider_zone != $i.provider_zone
            OR $old.region != $i.region OR $old.server != $i.server_id OR $old.reverse_observed != $i.reverse {
            -- Adresse revenue : le souhait reprend (pending), sinon rien n'est voulu
            LET $back = $old.missing;
            UPDATE $i.id SET address = $i.address, version = $i.version, provider_zone = $i.provider_zone, region = $i.region, server = $i.server_id,
                reverse_observed = $i.reverse, missing = false, seen_at = time::now(),
                state = IF !$back { state } ELSE IF reverse IS NOT NONE OR reverse_applied IS NOT NONE { "pending" } ELSE { "unmanaged" },
                error = IF $back { NONE } ELSE { error };
        };
    };
    -- Disparues : oubliées si rien n'y est voulu ni écrit ; sinon gardées en échec (INFRA_IP_NOT_FOUND)
    LET $gone = (SELECT id, reverse, reverse_applied, missing FROM infra_ip WHERE account = $account AND id NOT IN $incoming.id);
    LET $forgotten = array::filter($gone, |$g| $g.reverse IS NONE AND $g.reverse_applied IS NONE).id;
    LET $kept = array::filter($gone, |$g| ($g.reverse IS NOT NONE OR $g.reverse_applied IS NOT NONE) AND !$g.missing).id;
    LET $removed = IF array::len($forgotten) = 0 { [] } ELSE { (DELETE $forgotten RETURN BEFORE) };
    LET $marked = IF array::len($kept) = 0 { [] } ELSE {
        (UPDATE $kept SET missing = true, state = "failed", error = { code: "INFRA_IP_NOT_FOUND", at: time::now() } RETURN id)
    };
    IF array::len($removed) != array::len($forgotten) OR array::len($marked) != array::len($kept)
        OR count(SELECT id FROM infra_ip WHERE account = $account AND missing = false) != array::len($incoming) { THROW "INFRA_WRITE_FORBIDDEN"; };
    RETURN {
        total: array::len($incoming),
        written: count(SELECT id FROM infra_ip WHERE account = $account AND seen_at >= $start),
        removed: array::len($removed),
        missing: count(SELECT id FROM infra_ip WHERE account = $account AND missing = true)
    };
} COMMENT "Interne : adresses IP d'un compte ($account, $ips contrôlées, $servers : identifiant du fournisseur → clé du serveur) écrites par différence ; une adresse revenue reprend son souhait (pending) ; disparue : supprimée si rien n'y est voulu ni écrit, sinon gardée (missing, failed, INFRA_IP_NOT_FOUND). Rend { total, written, removed, missing }";

-- ----------------------------------------------------------------------------
-- fn::infra_inventory_observe
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::infra_inventory_observe($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        account: { checks: [|$v: any| fn::validation_record($v, "infra_account")], required: true },
        claim: { checks: [|$v: any| fn::validation_uuid_v7($v, true)], required: true },
        ips: { checks: [|$v: any| fn::validation_array_objects($v, false), |$v: any| fn::validation_array_length($v, 0, 1000)], required: true },
        servers: { checks: [|$v: any| fn::validation_array_objects($v, false), |$v: any| fn::validation_array_length($v, 0, 1000)], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    LET $refusal = fn::infra__worker_refusal($report, $params);
    IF $refusal IS NOT NONE { RETURN $refusal; };
    LET $p = $report.value;
    LET $ips = array::map($p.ips, |$item, $index| fn::infra__inventory_ip($item, $index));
    LET $servers = array::map($p.servers, |$item, $index| fn::infra__inventory_server($item, $index));
    LET $errors = array::fold(array::filter(array::concat($ips, $servers), |$c| !$c.valid), {}, |$acc, $c| object::extend($acc, $c.errors));
    IF !object::is_empty($errors) { RETURN fn::infra__invalid($params, $errors); };
    LET $unique = fn::validation_array_unique(array::concat($ips.value.provider_id, array::map($servers.value, |$s| "server " + $s.provider_id)));
    IF !$unique.valid { RETURN fn::infra__invalid($params, { ips: [$unique.code] }); };
    LET $held = fn::infra__inventory_check($p.account, $p.claim);
    IF $held.code IS NOT NONE { RETURN fn::error_result($held.code, $p.language, { account: <string> $p.account }); };
    LET $written_servers = fn::infra__inventory_servers($p.account, $servers.value);
    LET $written_ips = fn::infra__inventory_ips($p.account, $ips.value, $written_servers.by_provider);
    RETURN fn::result_ok({
        account: $p.account,
        ips: $written_ips.total,
        ips_written: $written_ips.written,
        ips_removed: $written_ips.removed,
        ips_missing: $written_ips.missing,
        servers: $written_servers.total,
        servers_written: $written_servers.written,
        servers_removed: $written_servers.removed
    });
} COMMENT "Worker : inventaire lu chez le fournisseur pour le compte réservé ({ account, claim, ips : 1 000 au plus × { provider_id, address (forme canonique), version : v4 ou v6, provider_zone, region, server (identifiant du serveur chez le fournisseur), reverse (nom inverse lu, absent pour le nom par défaut) }, servers : 1 000 au plus × { provider_id, name, provider_zone, state, type, public_ips, security_groups, smtp_blocked } }) écrit par différence dans infra_server et infra_ip ; une adresse disparue qui porte un souhait est gardée en échec (INFRA_IP_NOT_FOUND). Rend { account, ips, ips_written, ips_removed, ips_missing, servers, servers_written, servers_removed }. Droit infra.worker, session système ; jeton exigé";

-- ----------------------------------------------------------------------------
-- fn::infra__ip_plan (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::infra__ip_plan($row: object, $sent: array) -> object {
    LET $wanted = $row.reverse;
    LET $observed = $row.reverse_observed;
    LET $applied = $row.reverse_applied;
    -- Retrait : remis par défaut seulement si le nom est encore celui écrit par Lyxal
    -- (reverse_applied, ou nom visé par une écriture de Lyxal d'issue inconnue restée sent, alors
    -- repris comme écrit par Lyxal)
    IF $wanted IS NONE {
        LET $journal = $observed IS NOT NONE AND $observed != $applied AND array::any($sent, |$s| $s.ip = $row.id AND $s.after.reverse = $observed);
        IF $observed IS NOT NONE AND ($observed = $applied OR $journal) {
            RETURN { action: "restore", conflict: NONE, satisfied: false, forget: false, adopt: $journal };
        };
        RETURN { action: NONE, conflict: NONE, satisfied: false, forget: true, adopt: false };
    };
    -- Nom déjà servi chez l'hébergeur : satisfait ; repris comme écrit par Lyxal seulement si une
    -- écriture de Lyxal d'issue inconnue (restée sent) visait ce nom
    IF $observed = $wanted {
        RETURN { action: NONE, conflict: NONE, satisfied: true, forget: false, adopt: $applied != $wanted AND array::any($sent, |$s| $s.ip = $row.id AND $s.after.reverse = $wanted) };
    };
    LET $take = $row.resolution.action = "take_over" AND $row.resolution.applied_at IS NONE;
    -- Nom par défaut de l'hébergeur, ou nom écrit par Lyxal : Lyxal écrit le nom voulu
    IF $observed IS NONE OR $observed = $applied OR $take { RETURN { action: "set", conflict: NONE, satisfied: false, forget: false, adopt: false }; };
    -- Nom humain : conflit, rien n'est écrit
    RETURN {
        action: NONE,
        conflict: { reason: IF $applied IS NONE { "foreign_value" } ELSE { "drift_modified" }, observed: $observed },
        satisfied: false, forget: false, adopt: false
    };
} COMMENT "Interne : décision pour le nom inverse d'une adresse ($row ; $sent : écritures reverse_set restées sent) : retrait (souhait absent) : restore si le nom est encore celui écrit par Lyxal (adopt si seule une écriture d'issue inconnue le visait), sinon forget (propriétaire oublié, rien n'est touché) ; nom voulu déjà servi : satisfied (adopt si une écriture de Lyxal d'issue inconnue le visait) ; nom par défaut, nom écrit par Lyxal ou take_over : set ; nom humain : conflict (foreign_value, ou drift_modified si Lyxal avait écrit un autre nom). Rend { action, conflict, satisfied, forget, adopt }";

-- ----------------------------------------------------------------------------
-- fn::infra__ip_sent_close (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::infra__ip_sent_close($entries: array, $observed: option<string>) -> bool {
    LET $closed = array::map($entries, |$s| {
        LET $target = IF type::is_string($s.after.reverse) { $s.after.reverse } ELSE { NONE };
        RETURN (UPDATE ONLY $s.id SET state = IF $target = $observed { "done" } ELSE { "failed" });
    });
    RETURN array::all($closed, |$c| $c != NONE);
} COMMENT "Interne : clôt les écritures reverse_set d'une adresse restées sent ($entries : { id, after }) par constat ($observed : nom inverse servi, NONE pour le nom par défaut) : done si le nom qu'elles visaient est servi, failed sinon. Vrai si toutes sont closes (faux : écriture filtrée)";

-- ----------------------------------------------------------------------------
-- fn::infra__ip_apply_plan (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::infra__ip_apply_plan($row: object, $decision: object, $sent: array) -> object {
    IF $decision.conflict IS NOT NONE {
        -- Conflit : noté une fois (à l'entrée ou au changement de cause)
        IF $row.state = "conflict" AND $row.conflict.reason = $decision.conflict.reason AND $row.conflict.observed = $decision.conflict.observed {
            RETURN { kind: "conflict", written: true };
        };
        LET $updated = (UPDATE ONLY $row.id SET state = "conflict", conflict = object::extend($decision.conflict, { at: time::now() }));
        LET $noted = fn::infra__change_write({ ip: $row.id, action: "conflict", after: $decision.conflict });
        RETURN { kind: "conflict", written: $updated != NONE AND $noted IS NOT NONE };
    };
    -- Écritures d'issue inconnue tranchées par le nom lu (oubli, nom satisfait, reprise) : closes
    LET $closing = $decision.forget OR $decision.satisfied OR $decision.adopt;
    LET $closed = IF $closing { fn::infra__ip_sent_close($sent, $row.reverse_observed) } ELSE { true };
    IF $decision.forget {
        LET $updated = (UPDATE ONLY $row.id SET reverse_applied = NONE, reverse_sent = false, owner = NONE, subject = NONE, state = "unmanaged", conflict = NONE, resolution = NONE, error = NONE, written_at = NONE, published_at = NONE);
        RETURN { kind: "forgotten", written: $updated != NONE AND $closed };
    };
    IF $decision.satisfied {
        IF $row.state IN ["written", "published"] AND !$decision.adopt AND array::len($sent) = 0 { RETURN { kind: "satisfied", written: true }; };
        LET $updated = (UPDATE ONLY $row.id SET
            state = IF state IN ["written", "published"] { state } ELSE { "written" },
            written_at = IF state IN ["written", "published"] { written_at } ELSE { time::now() },
            reverse_applied = IF $decision.adopt { reverse_observed } ELSE { reverse_applied },
            reverse_sent = false,
            conflict = NONE, error = NONE,
            resolution = IF resolution.action = "take_over" AND resolution.applied_at IS NONE { object::extend(resolution, { applied_at: time::now() }) } ELSE { resolution });
        RETURN { kind: "satisfied", written: $updated != NONE AND $closed };
    };
    -- Écriture à faire : un nom écrit puis changé (souhait ou nom par défaut remis par une personne)
    -- repasse en pending ; remise par défaut d'un nom repris d'une écriture d'issue inconnue : noté
    -- comme écrit par Lyxal
    IF $row.state IN ["written", "published", "conflict"] OR $decision.adopt {
        LET $updated = (UPDATE ONLY $row.id SET state = "pending", conflict = NONE, written_at = NONE, published_at = NONE,
            reverse_applied = IF $decision.adopt { reverse_observed } ELSE { reverse_applied },
            reverse_sent = IF $decision.adopt { false } ELSE { reverse_sent });
        RETURN { kind: "write", written: $updated != NONE AND $closed };
    };
    RETURN { kind: "write", written: true };
} COMMENT "Interne : état d'une adresse après sa décision ($row, $decision de fn::infra__ip_plan, $sent : ses écritures reverse_set restées sent) : conflit noté au journal à son entrée ; propriétaire oublié ; nom satisfait : written (vérification du DNS inverse), écriture reprise si adopt, take_over consommé ; écriture à faire : pending, nom observé repris comme écrit par Lyxal si adopt (remise par défaut). Oubli, nom satisfait et reprise closent les écritures sent (fn::infra__ip_sent_close, reverse_sent effacé). Rend { kind : conflict, forgotten, satisfied, write ; written (faux : écriture filtrée) }";

-- ----------------------------------------------------------------------------
-- fn::infra_inventory_plan
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::infra_inventory_plan($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        account: { checks: [|$v: any| fn::validation_record($v, "infra_account")], required: true },
        claim: { checks: [|$v: any| fn::validation_uuid_v7($v, true)], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    LET $refusal = fn::infra__worker_refusal($report, $params);
    IF $refusal IS NOT NONE { RETURN $refusal; };
    LET $p = $report.value;
    LET $held = fn::infra__inventory_check($p.account, $p.claim);
    IF $held.code IS NOT NONE { RETURN fn::error_result($held.code, $p.language, { account: <string> $p.account }); };
    -- Souhaits et écritures de Lyxal à tenir ; yielded (valeur humaine laissée) et failed attendent une nouvelle déclaration
    LET $rows = (SELECT * FROM infra_ip WHERE account = $p.account AND missing = false
        AND state IN ["pending", "waiting_forward", "written", "published", "conflict"] ORDER BY id ASC);
    LET $sent = (SELECT id, ip, after FROM infra_change WHERE action = "reverse_set" AND state = "sent" AND ip IN $rows.id);
    LET $outcomes = array::map($rows, |$row| {
        LET $decision = fn::infra__ip_plan($row, $sent);
        RETURN { row: $row, decision: $decision, applied: fn::infra__ip_apply_plan($row, $decision, array::filter($sent, |$s| $s.ip = $row.id)) };
    });
    IF array::any($outcomes, |$o| !$o.applied.written) { THROW "INFRA_WRITE_FORBIDDEN"; };
    LET $writes = array::filter($outcomes, |$o| $o.decision.action IS NOT NONE);
    LET $items = array::map($writes, |$o| {
        LET $zone = IF $o.decision.action = "set" { fn::infra__covering_zone($o.row.reverse) } ELSE { NONE };
        RETURN {
            ip: $o.row.id,
            action: $o.decision.action,
            reverse: IF $o.decision.action = "set" { $o.row.reverse } ELSE { NONE },
            address: $o.row.address,
            version: $o.row.version,
            provider_id: $o.row.provider_id,
            provider_zone: $o.row.provider_zone,
            region: $o.row.region,
            nameservers: IF $zone IS NONE { [] } ELSE { (SELECT VALUE nameservers FROM ONLY $zone.id) ?? [] }
        };
    });
    LET $verify = (SELECT id, address, reverse, written_at FROM infra_ip WHERE account = $p.account AND missing = false AND state = "written" ORDER BY id ASC);
    RETURN fn::result_ok({
        account: $p.account,
        items: $items,
        verify: array::map($verify, |$v| { ip: $v.id, address: $v.address, reverse: $v.reverse, written_at: $v.written_at }),
        conflicts: array::len(array::filter($outcomes, |$o| $o.applied.kind = "conflict")),
        satisfied: array::len(array::filter($outcomes, |$o| $o.applied.kind = "satisfied"))
    });
} COMMENT "Worker : plan du DNS inverse du compte réservé ({ account, claim }) après son inventaire : décisions par adresse (fn::infra__ip_plan) et états tenus à jour (conflits notés au journal) ; rend { account, items : [{ ip, action : set ou restore, reverse (nom voulu ; NONE pour remettre le nom par défaut), address, version, provider_id, provider_zone, region, nameservers (serveurs de noms de la zone rattachée qui couvre le nom, vide sinon : résolveur récursif) }], verify : [{ ip, address, reverse, written_at }] (DNS inverse à vérifier), conflicts, satisfied }. Droit infra.worker, session système ; jeton exigé";

-- ----------------------------------------------------------------------------
-- fn::infra_ip_reverse_begin
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::infra_ip_reverse_begin($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        account: { checks: [|$v: any| fn::validation_record($v, "infra_account")], required: true },
        claim: { checks: [|$v: any| fn::validation_uuid_v7($v, true)], required: true },
        ip: { checks: [|$v: any| fn::validation_record($v, "infra_ip")], required: true },
        reverse: { checks: [|$v: any| fn::validation_dns_name($v, false, false, NONE)] },
        forward: { checks: [|$v: any| fn::validation_enum($v, ["ok", "missing"], true)], default: "ok" },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    LET $refusal = fn::infra__worker_refusal($report, $params);
    IF $refusal IS NOT NONE { RETURN $refusal; };
    LET $p = $report.value;
    LET $held = fn::infra__inventory_check($p.account, $p.claim);
    IF $held.code IS NOT NONE { RETURN fn::error_result($held.code, $p.language, { account: <string> $p.account }); };
    LET $row = (SELECT * FROM ONLY $p.ip);
    IF $row == NONE OR $row.account != $p.account OR $row.missing { RETURN fn::error_result("INFRA_IP_NOT_FOUND", $p.language, { ip: <string> $p.ip }); };
    -- Nom voulu changé depuis le plan (nouvelle déclaration, retrait) : le contrôle du nom ne vaut
    -- que pour le nom prévu ; rien n'est envoyé ni noté, l'inventaire suivant refait le plan
    IF $row.reverse != $p.reverse { RETURN fn::result_ok({ ip: $row.id, send: false, stale: true, change: NONE, reverse: NONE, state: $row.state }); };
    LET $restore = $row.reverse IS NONE;
    IF $restore AND $row.reverse_applied IS NONE { RETURN fn::error_result("INFRA_IP_NOT_FOUND", $p.language, { ip: <string> $p.ip, state: $row.state }); };
    -- Le nom voulu ne résout pas encore vers l'adresse : Scaleway refuserait le nom inverse
    IF !$restore AND $p.forward = "missing" {
        LET $waiting = (UPDATE ONLY $row.id SET state = "waiting_forward", error = { code: "INFRA_IP_FORWARD_MISSING", at: time::now() });
        IF $waiting == NONE { RETURN fn::error_result("INFRA_WRITE_FORBIDDEN", $p.language, { table: "infra_ip" }); };
        RETURN fn::result_ok({ ip: $row.id, send: false, stale: false, change: NONE, reverse: NONE, state: $waiting.state });
    };
    -- Intention notée avant l'appel (sent) ; l'issue est posée par fn::infra_ip_reverse_result
    LET $entry = fn::infra__change_write({ ip: $row.id, action: "reverse_set", state: "sent", before: { reverse: $row.reverse_observed }, after: { reverse: $row.reverse } });
    IF $entry IS NONE { THROW "INFRA_WRITE_FORBIDDEN"; };
    LET $updated = (UPDATE ONLY $row.id SET state = "pending", reverse_sent = true, error = IF state = "waiting_forward" { NONE } ELSE { error });
    IF $updated == NONE { THROW "INFRA_WRITE_FORBIDDEN"; };
    RETURN fn::result_ok({ ip: $row.id, send: true, stale: false, change: $entry.id, reverse: $row.reverse, state: $updated.state });
} COMMENT "Worker : début de l'écriture du nom inverse d'une adresse du compte réservé ({ account, claim, ip, reverse : nom prévu par le plan et contrôlé, absent pour une remise par défaut, forward : ok (le nom voulu résout vers l'adresse sur les serveurs faisant autorité) ou missing }) : nom voulu différent du nom prévu (déclaration changée depuis le plan) : stale, rien n'est envoyé ni noté ; missing : waiting_forward (INFRA_IP_FORWARD_MISSING), rien n'est envoyé ; sinon une entrée sent au journal (reverse_set, avant : nom observé, après : nom voulu ou NULL pour le nom par défaut), avant l'appel. Rend { ip, send, stale, change, reverse, state }. Adresse absente ou sans rien à écrire : INFRA_IP_NOT_FOUND. Droit infra.worker, session système ; jeton exigé";

-- ----------------------------------------------------------------------------
-- fn::infra_ip_reverse_result
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::infra_ip_reverse_result($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        account: { checks: [|$v: any| fn::validation_record($v, "infra_account")], required: true },
        claim: { checks: [|$v: any| fn::validation_uuid_v7($v, true)], required: true },
        change: { checks: [|$v: any| fn::validation_record($v, "infra_change")], required: true },
        ok: { checks: [|$v: any| fn::validation_boolean($v)], required: true },
        provider_status: { checks: [|$v: any| fn::validation_integer($v, 100, 599)] },
        code: { checks: [|$v: any| fn::validation_enum($v, ["INFRA_PROVIDER_AUTH", "INFRA_PROVIDER_REJECTED", "INFRA_PROVIDER_NOT_FOUND", "INFRA_PROVIDER_QUOTA", "INFRA_PROVIDER_RATE_LIMITED", "INFRA_PROVIDER_UNAVAILABLE", "INFRA_PROVIDER_RESPONSE_INVALID", "INFRA_CREDENTIALS_UNAVAILABLE"], true)] },
        retryable: { checks: [|$v: any| fn::validation_boolean($v)], default: false },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    LET $refusal = fn::infra__worker_refusal($report, $params);
    IF $refusal IS NOT NONE { RETURN $refusal; };
    LET $p = $report.value;
    IF !$p.ok AND $p.code IS NONE { RETURN fn::infra__invalid($params, { code: ["CORE_VALIDATION_REQUIRED"] }); };
    LET $held = fn::infra__inventory_check($p.account, $p.claim);
    IF $held.code IS NOT NONE { RETURN fn::error_result($held.code, $p.language, { account: <string> $p.account }); };
    LET $entry = (SELECT id, ip, action, state, after FROM ONLY $p.change);
    LET $row = IF $entry.ip IS NONE { NONE } ELSE { (SELECT * FROM ONLY $entry.ip) };
    IF $entry == NONE OR $entry.action != "reverse_set" OR $entry.state != "sent" OR $row == NONE OR $row.account != $p.account {
        RETURN fn::infra__invalid($params, { change: ["CORE_VALIDATION_NOT_ALLOWED"] });
    };
    LET $closed = (UPDATE ONLY $entry.id SET state = IF $p.ok { "done" } ELSE { "failed" }, provider_status = $p.provider_status, code = IF $p.ok { NONE } ELSE { $p.code });
    IF $closed == NONE { THROW "INFRA_WRITE_FORBIDDEN"; };
    -- Nom voulu de l'intention (NULL au journal pour le nom par défaut)
    LET $target = IF type::is_string($entry.after.reverse) { $entry.after.reverse } ELSE { NONE };
    LET $restored = $p.ok AND $target IS NONE;
    -- Écritures plus anciennes de l'adresse restées sent : closes par le nom maintenant servi
    -- après une réussite ; sinon toujours preuve de propriété (reverse_sent)
    LET $older = (SELECT id, after FROM infra_change WHERE ip = $row.id AND state = "sent" AND action = "reverse_set");
    IF $p.ok AND !fn::infra__ip_sent_close($older, $target) { THROW "INFRA_WRITE_FORBIDDEN"; };
    LET $unresolved = !$p.ok AND array::len($older) > 0;
    LET $updated = IF $restored {
        -- Nom par défaut remis : propriétaire oublié, sauf nouvelle déclaration entre-temps
        (UPDATE ONLY $row.id SET reverse_observed = NONE, reverse_applied = NONE, reverse_sent = false, error = NONE,
            owner = IF reverse IS NONE { NONE } ELSE { owner }, subject = IF reverse IS NONE { NONE } ELSE { subject },
            state = IF reverse IS NONE { "unmanaged" } ELSE { "pending" })
    } ELSE IF $p.ok {
        (UPDATE ONLY $row.id SET reverse_observed = $target, reverse_applied = $target, reverse_sent = false, error = NONE, conflict = NONE,
            state = IF reverse = $target { "written" } ELSE { "pending" }, written_at = time::now(), published_at = NONE,
            resolution = IF resolution.action = "take_over" AND resolution.applied_at IS NONE { object::extend(resolution, { applied_at: time::now() }) } ELSE { resolution })
    } ELSE IF $p.retryable {
        (UPDATE ONLY $row.id SET reverse_sent = $unresolved, error = { code: $p.code, at: time::now() })
    } ELSE {
        (UPDATE ONLY $row.id SET reverse_sent = $unresolved, state = "failed", error = { code: $p.code, at: time::now() })
    };
    IF $updated == NONE { THROW "INFRA_WRITE_FORBIDDEN"; };
    RETURN fn::result_ok({ ip: $row.id, state: $updated.state });
} COMMENT "Worker : issue de l'écriture du nom inverse chez le fournisseur ({ account, claim, change (entrée sent reverse_set d'une adresse du compte), ok, provider_status, code (INFRA_PROVIDER_*, si ok est faux), retryable }) : entrée du journal done ou failed ; réussite : écritures plus anciennes de l'adresse restées sent closes par le nom servi (fn::infra__ip_sent_close), sinon gardées comme preuve (reverse_sent) ; nom écrit : written (DNS inverse à vérifier), noté comme écrit par Lyxal, take_over consommé ; nom par défaut remis : unmanaged, propriétaire oublié ; échec passager : état gardé, erreur notée ; échec définitif : failed. Rend { ip, state }. Droit infra.worker, session système ; jeton exigé";

-- ----------------------------------------------------------------------------
-- fn::infra_ip_verify_result
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::infra_ip_verify_result($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        account: { checks: [|$v: any| fn::validation_record($v, "infra_account")], required: true },
        claim: { checks: [|$v: any| fn::validation_uuid_v7($v, true)], required: true },
        ip: { checks: [|$v: any| fn::validation_record($v, "infra_ip")], required: true },
        written_at: { checks: [|$v: any| fn::validation_datetime($v, NONE, NONE)], required: true },
        published: { checks: [|$v: any| fn::validation_boolean($v)], required: true },
        code: { checks: [|$v: any| fn::validation_enum($v, ["INFRA_DNS_UNAVAILABLE"], true)] },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    LET $refusal = fn::infra__worker_refusal($report, $params);
    IF $refusal IS NOT NONE { RETURN $refusal; };
    LET $p = $report.value;
    LET $held = fn::infra__inventory_check($p.account, $p.claim);
    IF $held.code IS NOT NONE { RETURN fn::error_result($held.code, $p.language, { account: <string> $p.account }); };
    LET $row = (SELECT id, account, state, written_at FROM ONLY $p.ip);
    IF $row == NONE OR $row.account != $p.account { RETURN fn::error_result("INFRA_IP_NOT_FOUND", $p.language, { ip: <string> $p.ip }); };
    -- Adresse changée depuis la question (nouvelle écriture, retrait) : réponse ignorée
    IF $row.state != "written" OR $row.written_at != <datetime> $p.written_at { RETURN fn::result_ok({ ip: $row.id, state: $row.state, skipped: true }); };
    LET $expired = time::now() > $row.written_at + <duration> (<string> fn::infra__settings().verify_timeout_hours + "h");
    LET $updated = IF $p.published {
        (UPDATE ONLY $row.id SET state = "published", published_at = time::now(), error = NONE)
    } ELSE IF $expired {
        (UPDATE ONLY $row.id SET state = "failed", error = { code: "INFRA_DNS_NOT_PUBLISHED", at: time::now() })
    } ELSE {
        (UPDATE ONLY $row.id SET error = IF $p.code IS NONE { error } ELSE { { code: $p.code, at: time::now() } })
    };
    IF $updated == NONE { RETURN fn::error_result("INFRA_WRITE_FORBIDDEN", $p.language, { table: "infra_ip" }); };
    RETURN fn::result_ok({ ip: $row.id, state: $updated.state, skipped: false });
} COMMENT "Worker : réponse du DNS inverse pour une adresse dont le nom est écrit ({ account, claim, ip, written_at (rendu par fn::infra_inventory_plan), published : le DNS inverse sert le nom voulu, code : INFRA_DNS_UNAVAILABLE si la question n'a pas abouti }) : published ; sinon nouvel essai au prochain inventaire ; au-delà de verify_timeout_hours, failed (INFRA_DNS_NOT_PUBLISHED). Adresse changée depuis : ignorée (skipped). Rend { ip, state, skipped }. Droit infra.worker, session système ; jeton exigé";

-- ----------------------------------------------------------------------------
-- fn::infra_inventory_release
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::infra_inventory_release($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        account: { checks: [|$v: any| fn::validation_record($v, "infra_account")], required: true },
        claim: { checks: [|$v: any| fn::validation_uuid_v7($v, true)], required: true },
        outcome: { checks: [|$v: any| fn::validation_enum($v, ["done", "failed"], true)], required: true },
        code: { checks: [|$v: any| fn::validation_enum($v, ["INFRA_PROVIDER_AUTH", "INFRA_PROVIDER_REJECTED", "INFRA_PROVIDER_NOT_FOUND", "INFRA_PROVIDER_QUOTA", "INFRA_PROVIDER_RATE_LIMITED", "INFRA_PROVIDER_UNAVAILABLE", "INFRA_PROVIDER_RESPONSE_INVALID", "INFRA_CREDENTIALS_UNAVAILABLE", "INFRA_DNS_UNAVAILABLE", "INFRA_WRITE_FORBIDDEN", "INFRA_PASS_CANCELLED"], true)] },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    LET $refusal = fn::infra__worker_refusal($report, $params);
    IF $refusal IS NOT NONE { RETURN $refusal; };
    LET $p = $report.value;
    LET $failed = $p.outcome = "failed";
    IF $failed AND $p.code IS NONE { RETURN fn::infra__invalid($params, { code: ["CORE_VALIDATION_REQUIRED"] }); };
    LET $held = fn::infra__inventory_check($p.account, $p.claim);
    IF $held.code IS NOT NONE { RETURN fn::error_result($held.code, $p.language, { account: <string> $p.account }); };
    -- Passe interrompue par l'arrêt de sa tâche : réservation levée seulement
    LET $cancelled = $failed AND $p.code = "INFRA_PASS_CANCELLED";
    LET $updated = (UPDATE ONLY $p.account SET
        inventory_claim = NONE, inventory_claimed_at = NONE, inventory_locked_until = NONE,
        inventoried_at = IF $failed { inventoried_at } ELSE { time::now() },
        inventory_error = IF $cancelled { inventory_error } ELSE IF $failed { { code: $p.code, at: time::now() } } ELSE { NONE }
        WHERE inventory_claim = $p.claim);
    IF $updated == NONE { RETURN fn::error_result("INFRA_ZONE_CLAIM_LOST", $p.language, { account: <string> $p.account }); };
    RETURN fn::result_ok({ account: $updated.id, inventoried_at: $updated.inventoried_at, error_code: $updated.inventory_error.code });
} COMMENT "Worker : fin de la passe d'inventaire d'un compte ({ account, claim, outcome : done ou failed ; code si failed : INFRA_PROVIDER_*, INFRA_CREDENTIALS_UNAVAILABLE, INFRA_DNS_UNAVAILABLE, INFRA_WRITE_FORBIDDEN, INFRA_PASS_CANCELLED }) : réservation levée ; réussite : inventoried_at, erreur effacée ; échec : inventory_error (l'état du compte et son DNS ne changent pas) ; passe interrompue : réservation levée seulement. Rend { account, inventoried_at, error_code }. Droit infra.worker, session système ; jeton exigé";
