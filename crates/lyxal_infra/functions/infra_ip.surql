-- ============================================================================
-- FONCTIONS : adresses IP, nom inverse (PTR) et serveurs (contrat public, administration)
-- MODULE    : lyxal_infra
-- ============================================================================
-- Contrat public stable (README.md) : fn::infra_ip_reverse_declare. Les adresses et les serveurs
-- sont lus chez l'hébergeur par la tâche infra.inventory (fonctions du worker dans
-- infra_inventory.surql) ; une adresse ne reçoit un nom inverse voulu qu'une fois inventoriée.
-- Lyxal n'écrit le nom inverse que s'il est celui par défaut de l'hébergeur ou celui qu'il a
-- écrit lui-même (reverse_applied) ; un nom humain est un conflit, levé par une personne
-- (fn::infra_ip_conflict_resolve).

-- ----------------------------------------------------------------------------
-- fn::infra__inventory_key (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::infra__inventory_key($table: string, $account: record<infra_account>, $provider_id: string) -> record {
    RETURN type::record($table, string::slice(fn::security_hash_string(string::join("\n", <string> $account, $provider_id), "blake3"), 0, 32));
} COMMENT "Interne : clé opaque d'une ligne d'inventaire ($table : infra_ip ou infra_server), 32 premiers chiffres hexadécimaux du BLAKE3 du compte et de l'identifiant du fournisseur (jamais d'adresse ni de nom dans l'identifiant)";

-- ----------------------------------------------------------------------------
-- fn::infra__ip_view (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::infra__ip_view($row: object) -> object {
    RETURN $row.{ id, account, provider_id, address, version, provider_zone, region, server, missing, reverse_observed, reverse, owner, subject, mail_host, reverse_applied, state, conflict, resolution, error, written_at, published_at, declared_at, seen_at, updated_at };
} COMMENT "Interne : vue d'une adresse IP pour l'administration";

-- ----------------------------------------------------------------------------
-- fn::infra__inventory_enqueue (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::infra__inventory_enqueue() -> object {
    -- Seul un appelant qui peut lancer la tâche la met en file ; sinon l'inventaire suivant
    -- (toutes les 15 minutes) reprend la demande
    LET $task = scheduler_task:⟨infra.inventory⟩;
    IF !record::exists($task) OR !fn::scheduler_can({ action: "write", task: $task }) { RETURN { queued: 0, codes: [] }; };
    LET $enqueued = fn::scheduler_run_enqueue({ task: "infra.inventory", args: {}, delay: 10s, unique_key: "inventory" });
    RETURN IF $enqueued.ok { { queued: 1, codes: [] } } ELSE { { queued: 0, codes: [$enqueued.error.code] } };
} COMMENT "Interne : met en file la tâche infra.inventory (départ dans 10 s, unique pendant une minute) quand l'appelant peut la lancer ; sinon rien (l'inventaire périodique reprend). Rend { queued, codes }";

-- ----------------------------------------------------------------------------
-- fn::infra_ip_reverse_declare
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::infra_ip_reverse_declare($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        address: { checks: [|$v: any| fn::validation_ip($v, NONE)], required: true },
        reverse: { checks: [|$v: any| fn::validation_dns_name($v, false, false, NONE)] },
        owner: { checks: [|$v: any| fn::validation_snake_case_name($v, 1, 64)], required: true },
        subject: { checks: [|$v: any| fn::validation_required_string($v, 1, 128)], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::infra__invalid($params, $report.by_field); };
    LET $p = $report.value;
    LET $refused = fn::infra__contract_refusal($p.owner);
    IF $refused IS NOT NONE { RETURN fn::error_result($refused, $p.language, {}); };
    LET $address = fn::sanitize_lowercase($p.address);
    LET $row = array::first(SELECT * FROM infra_ip WHERE address = $address AND missing = false ORDER BY id ASC);
    IF $row IS NONE { RETURN fn::error_result("INFRA_IP_NOT_FOUND", $p.language, {}); };
    -- Nom inverse tenu par un autre couple (propriétaire, sujet), y compris pendant sa remise par défaut
    IF $row.owner IS NOT NONE AND ($row.owner != $p.owner OR $row.subject != $p.subject) {
        RETURN fn::error_result("INFRA_IP_OWNED", $p.language, { ip: <string> $row.id });
    };
    LET $same = IF $p.reverse IS NONE { $row.owner IS NONE OR ($row.reverse IS NONE AND $row.state IN ["pending", "unmanaged"]) }
        ELSE { $row.reverse = $p.reverse AND $row.owner = $p.owner AND $row.subject = $p.subject };
    IF $same { RETURN fn::result_ok({ ip: $row.id, state: $row.state, changed: false, queued: 0 }); };
    -- Retrait : un nom écrit par Lyxal (reverse_applied, ou écriture d'issue inconnue restée sent)
    -- est remis par défaut au prochain inventaire (seulement s'il est encore celui écrit, décidé
    -- par le plan) ; sinon le propriétaire est oublié tout de suite
    LET $restore = $p.reverse IS NONE AND ($row.reverse_applied IS NOT NONE OR $row.reverse_sent);
    LET $kept = $p.reverse IS NOT NONE OR $restore;
    LET $updated = (UPDATE ONLY $row.id SET
        reverse = $p.reverse,
        owner = IF $kept { $p.owner } ELSE { NONE },
        subject = IF $kept { $p.subject } ELSE { NONE },
        state = IF $kept { "pending" } ELSE { "unmanaged" },
        conflict = NONE, resolution = NONE, error = NONE,
        written_at = NONE, published_at = NONE,
        declared_at = time::now());
    IF $updated == NONE { RETURN fn::error_result("INFRA_WRITE_FORBIDDEN", $p.language, { table: "infra_ip" }); };
    LET $queued = IF $kept { fn::infra__inventory_enqueue().queued } ELSE { 0 };
    RETURN fn::result_ok({ ip: $updated.id, state: $updated.state, changed: true, queued: $queued });
} COMMENT "Contrat public : nom inverse (PTR) voulu d'une adresse IP inventoriée ({ address : forme canonique, IPv6 compressée en minuscules ; reverse : nom DNS, absent pour retirer le souhait ; owner : identifiant de module ou manual ; subject : clé opaque ; language }). Lyxal vérifie que le nom résout vers l'adresse (A ou AAAA), puis l'écrit chez l'hébergeur, puis vérifie le DNS inverse. Retrait : un nom écrit par Lyxal (y compris par une écriture d'issue inconnue) est remis par défaut au prochain inventaire, seulement s'il est encore celui écrit. Une déclaration identique n'écrit rien (changed faux). Refus : adresse non inventoriée (INFRA_IP_NOT_FOUND), nom inverse tenu par un autre propriétaire ou sujet (INFRA_IP_OWNED). Un changement demande un inventaire (queued). Rend { ip, state, changed, queued }. Droit infra.records.declare (manual : infra.manage), session système";

-- ----------------------------------------------------------------------------
-- fn::infra_ip_list
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::infra_ip_list($params: object) {
    LET $report = fn::validation_object_execute($params, {
        fields: {
            account: { pipeline: [{ rule: "record", options: { expected_table: "infra_account" } }] },
            state: { pipeline: [{ rule: "enum", options: { allowed: ["unmanaged", "pending", "waiting_forward", "written", "published", "conflict", "yielded", "failed"], case_sensitive: true } }] },
            mail_host: { pipeline: [{ rule: "boolean" }] },
            limit: { pipeline: [{ rule: "integer", options: { min_value: 1, max_value: 500 } }], default: 100 },
            start: { pipeline: [{ rule: "integer", options: { min_value: 0 } }], default: 0 },
            language: { pipeline: [{ rule: "language_code", options: { allow_alpha3: false } }], default: "fr" }
        },
        unknown_keys: "reject"
    }, 20);
    IF !$report.valid { RETURN fn::infra__invalid($params, $report.by_field); };
    LET $p = $report.value;
    IF !fn::infra_can({ action: "read" }) { RETURN fn::error_result("INFRA_PERMISSION_DENIED", $p.language, {}); };
    LET $rows = (SELECT * FROM infra_ip
        WHERE ($p.account IS NONE OR account = $p.account) AND ($p.state IS NONE OR state = $p.state) AND ($p.mail_host IS NONE OR mail_host = $p.mail_host)
        ORDER BY version ASC, address ASC, id ASC);
    RETURN fn::result_ok({ items: array::map(array::slice($rows, $p.start, $p.start + $p.limit), |$r| fn::infra__ip_view($r)), total: array::len($rows) });
} COMMENT "Adresses IP inventoriées ({ account, state, mail_host, limit (500 au plus), start }), par famille et adresse : { items, total } (nom inverse observé, voulu et écrit par Lyxal, état, conflit). Droit infra.read";

-- ----------------------------------------------------------------------------
-- fn::infra_server_list
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::infra_server_list($params: object) {
    LET $report = fn::validation_object_execute($params, {
        fields: {
            account: { pipeline: [{ rule: "record", options: { expected_table: "infra_account" } }] },
            smtp_blocked: { pipeline: [{ rule: "boolean" }] },
            limit: { pipeline: [{ rule: "integer", options: { min_value: 1, max_value: 500 } }], default: 100 },
            start: { pipeline: [{ rule: "integer", options: { min_value: 0 } }], default: 0 },
            language: { pipeline: [{ rule: "language_code", options: { allow_alpha3: false } }], default: "fr" }
        },
        unknown_keys: "reject"
    }, 20);
    IF !$report.valid { RETURN fn::infra__invalid($params, $report.by_field); };
    LET $p = $report.value;
    IF !fn::infra_can({ action: "read" }) { RETURN fn::error_result("INFRA_PERMISSION_DENIED", $p.language, {}); };
    LET $rows = (SELECT id, account, provider_id, name, provider_zone, state, type, public_ips, security_groups, smtp_blocked, seen_at, updated_at FROM infra_server
        WHERE ($p.account IS NONE OR account = $p.account) AND ($p.smtp_blocked IS NONE OR smtp_blocked = $p.smtp_blocked)
        ORDER BY name ASC, id ASC);
    RETURN fn::result_ok({ items: array::slice($rows, $p.start, $p.start + $p.limit), total: array::len($rows) });
} COMMENT "Serveurs inventoriés, en lecture seule ({ account, smtp_blocked, limit (500 au plus), start }), par nom : { items : [{ id, account, provider_id, name, provider_zone, state, type, public_ips, security_groups, smtp_blocked, seen_at, updated_at }], total }. smtp_blocked : courrier sortant bloqué par le groupe de sécurité (ouverture par la console de l'hébergeur). Droit infra.read";

-- ----------------------------------------------------------------------------
-- fn::infra_ip_update
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::infra_ip_update($params: object) {
    LET $report = fn::validation_object_execute($params, {
        fields: {
            ip: { pipeline: [{ rule: "record", options: { expected_table: "infra_ip" } }], required: true },
            mail_host: { pipeline: [{ rule: "boolean" }], required: true },
            language: { pipeline: [{ rule: "language_code", options: { allow_alpha3: false } }], default: "fr" }
        },
        unknown_keys: "reject"
    }, 10);
    IF !$report.valid { RETURN fn::infra__invalid($params, $report.by_field); };
    LET $p = $report.value;
    IF !fn::infra_can({ action: "manage" }) { RETURN fn::error_result("INFRA_PERMISSION_DENIED", $p.language, {}); };
    IF !record::exists($p.ip) { RETURN fn::error_result("INFRA_IP_NOT_FOUND", $p.language, { ip: <string> $p.ip }); };
    LET $updated = (UPDATE ONLY $p.ip SET mail_host = $p.mail_host);
    IF $updated == NONE { RETURN fn::error_result("INFRA_WRITE_FORBIDDEN", $p.language, { table: "infra_ip" }); };
    RETURN fn::result_ok(fn::infra__ip_view($updated));
} COMMENT "Déclare qu'une adresse IP porte un nœud lyxal-groupware ({ ip, mail_host }) : la sonde signale alors le blocage SMTP de son serveur. Droit infra.manage";

-- ----------------------------------------------------------------------------
-- fn::infra_ip_conflict_resolve
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::infra_ip_conflict_resolve($params: object) {
    LET $report = fn::validation_object_execute($params, {
        fields: {
            ip: { pipeline: [{ rule: "record", options: { expected_table: "infra_ip" } }], required: true },
            action: { pipeline: [{ rule: "enum", options: { allowed: ["take_over", "yield"], case_sensitive: true } }], required: true },
            language: { pipeline: [{ rule: "language_code", options: { allow_alpha3: false } }], default: "fr" }
        },
        unknown_keys: "reject"
    }, 10);
    IF !$report.valid { RETURN fn::infra__invalid($params, $report.by_field); };
    LET $p = $report.value;
    IF !fn::infra_can({ action: "manage" }) { RETURN fn::error_result("INFRA_PERMISSION_DENIED", $p.language, {}); };
    LET $row = (SELECT * FROM ONLY $p.ip);
    IF $row == NONE OR $row.state != "conflict" { RETURN fn::error_result("INFRA_IP_NOT_FOUND", $p.language, { ip: <string> $p.ip, state: $row.state }); };
    LET $resolution = { action: $p.action, actor: fn::infra__actor(), at: time::now(), applied_at: NONE };
    LET $updated = (UPDATE ONLY $row.id SET state = IF $p.action = "take_over" { "pending" } ELSE { "yielded" }, resolution = $resolution);
    IF $updated == NONE { RETURN fn::error_result("INFRA_WRITE_FORBIDDEN", $p.language, { table: "infra_ip" }); };
    LET $noted = fn::infra__change_write({ ip: $row.id, action: "resolve", before: { reason: $row.conflict.reason, observed: $row.conflict.observed }, after: { action: $p.action } });
    IF $noted IS NONE { THROW "INFRA_WRITE_FORBIDDEN"; };
    LET $queued = IF $p.action = "take_over" { fn::infra__inventory_enqueue().queued } ELSE { 0 };
    RETURN fn::result_ok(object::extend(fn::infra__ip_view($updated), { queued: $queued }));
} COMMENT "Lève le conflit du nom inverse d'une adresse IP ({ ip, action : take_over ou yield }) : take_over remplace le nom humain au prochain inventaire (une fois, après le contrôle du nom), yield le laisse et met le souhait en sommeil (yielded, jusqu'à une nouvelle déclaration qui le change). Noté au journal avec son auteur. Adresse absente ou hors conflit : INFRA_IP_NOT_FOUND. Droit infra.manage";
