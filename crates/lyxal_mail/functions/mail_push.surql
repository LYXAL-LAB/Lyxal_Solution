-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- FONCTIONS : abonnements aux notifications, application fermée (RFC 8620 §7.2)
-- MODULE    : lyxal_mail
-- ============================================================================
-- Session système seule. Celles du logiciel (_list, _create, _update, _delete) sont appelées après
-- un contrôle du titulaire et filtrent par compte et par mot de passe d'application : l'abonnement
-- d'un autre mot de passe de la même personne répond comme un absent. Celles du worker choisissent,
-- réservent et notent les envois ; l'envoi se fait entre deux transactions.

-- ----------------------------------------------------------------------------
-- Internes
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_push_states($accounts: array<record<mail_account>>) -> array<object> {
    RETURN (SELECT id AS account, tenant, states, used_bytes, quota_bytes, fn::mail_object_state_key(id).{ identity, submission, vacation, sieve } AS objects FROM $accounts);
} COMMENT "Interne : numéros rangés de comptes, lus par identifiant ([{ account, tenant, states, used_bytes, quota_bytes, objects }]), pour fn::mail_push_now ; un compte absent n'est pas rendu";

DEFINE FUNCTION OVERWRITE fn::mail_push_limits($tenants: array) -> object {
    RETURN object::from_entries(array::distinct($tenants).map(|$t| [<string> $t, fn::mail_settings_effective({ tenant: $t }).default_quota_bytes ?? -1]));
} COMMENT "Interne : limite de volume d'un compte sans limite propre, par organisation (-1 : aucune)";

DEFINE FUNCTION OVERWRITE fn::mail_push_now($read: object, $limits: object) -> object {
    LET $s = $read.states;
    LET $o = $read.objects;
    RETURN {
        Mailbox: $s.mailbox, Email: $s.email, Thread: $s.thread, EmailDelivery: $s.delivery,
        Identity: $o.identity ?? 0, EmailSubmission: $o.submission ?? 0, VacationResponse: $o.vacation ?? 0, SieveScript: $o.sieve ?? 0,
        Quota: [$read.used_bytes, $read.quota_bytes ?? $limits[<string> $read.tenant]]
    };
} COMMENT "Interne : numéros d'un compte par type JMAP ({ Mailbox, Email, Thread, EmailDelivery, Identity, EmailSubmission, VacationResponse, SieveScript, Quota : [octets pris, limite ; -1 sans limite] }), d'après fn::mail_push_states et fn::mail_push_limits";

DEFINE FUNCTION OVERWRITE fn::mail_push_numbers($accounts: array<record<mail_account>>) -> object {
    LET $rows = fn::mail_push_states($accounts);
    LET $limits = fn::mail_push_limits($rows.tenant);
    RETURN object::from_entries($rows.map(|$a| [<string> $a.account, fn::mail_push_now($a, $limits)]));
} COMMENT "Interne : numéros de quelques comptes ({ <compte> : fn::mail_push_now })";

DEFINE FUNCTION OVERWRITE fn::mail_push_types() -> array<string> {
    RETURN ["Mailbox", "Email", "Thread", "EmailDelivery", "Identity", "EmailSubmission", "VacationResponse", "SieveScript", "Quota"];
} COMMENT "Interne : types JMAP du courrier qui ont un état";

DEFINE FUNCTION OVERWRITE fn::mail_push_pending($subscription: object, $now: object, $served: array<string>) -> bool {
    LET $wanted = $subscription.types;
    LET $sent = $subscription.sent;
    RETURN $served.any(|$t| ($wanted IS NONE OR $t IN $wanted) AND $now[$t] != $sent[$t]);
} COMMENT "Interne : vrai si un type servi et voulu par l'abonnement ({ types, sent }) a changé depuis le dernier envoi ($now : numéros de son compte)";

DEFINE FUNCTION OVERWRITE fn::mail_push_expiry($asked: option<datetime>, $password: option<datetime>) -> datetime {
    LET $now = time::now();
    LET $limits = [$now + 30d, $password ?? $now + 30d];
    RETURN time::min(array::append($limits, $asked ?? $now + 7d));
} COMMENT "Interne : expiration retenue : celle demandée, 7 jours sans demande, 30 au plus, jamais après celle du mot de passe";

DEFINE FUNCTION OVERWRITE fn::mail_push_permitted($app_passwords: array<record<auth_app_password>>) -> object {
    LET $checked = fn::auth_app_password_permitted({ app_passwords: $app_passwords, permission: "mail.mailbox.access", protocol: "jmap" });
    RETURN IF $checked.ok { { rows: $checked.data.app_passwords } } ELSE { { code: "MAIL_PERMISSION_DENIED" } };
} COMMENT "Interne : mots de passe qui ouvrent encore une boîte par JMAP ({ rows : [{ app_password, expires_at }] }), par le contrat public de lyxal_auth ; { code } si la session n'est pas celle du système";

-- ----------------------------------------------------------------------------
-- Logiciel : PushSubscription/get et /set
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_push_subscription_list($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        account: { checks: [|$v: any| fn::validation_record($v, "mail_account")], required: true },
        app_password: { checks: [|$v: any| fn::validation_record($v, "auth_app_password")], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    IF !fn::mail_can({ action: "worker" }) { RETURN fn::error_result("MAIL_PERMISSION_DENIED", $p.language, {}); };
    LET $now = time::now();
    LET $rows = (SELECT id, device_client_id, types, code, verified_at, expires_at, kept_until, account FROM mail_push_subscription WHERE app_password = $p.app_password);
    RETURN fn::result_ok({ subscriptions: $rows.filter(|$one| $one.account = $p.account AND $one.kept_until > $now).map(|$one| {
        id: <string> record::id($one.id), device_client_id: $one.device_client_id, types: $one.types, expires: $one.expires_at,
        code: IF $one.verified_at IS NONE { NONE } ELSE { $one.code }
    }) });
} COMMENT "Abonnements d'un compte créés par un mot de passe d'application ({ account, app_password }) : { subscriptions : [{ id, device_client_id, types (NONE : tous), expires, code (seulement s'il a été renvoyé) }] }, jamais l'adresse ni les clés. Droit : session système après contrôle du titulaire";

DEFINE FUNCTION OVERWRITE fn::mail_push_subscription_create($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        account: { checks: [|$v: any| fn::validation_record($v, "mail_account")], required: true },
        app_password: { checks: [|$v: any| fn::validation_record($v, "auth_app_password")], required: true },
        id: { checks: [|$v: any| fn::validation_regex($v, "^[0-9a-z]{26}$")], required: true },
        device_client_id: { checks: [|$v: any| fn::validation_required_string($v, 1, 2048)], required: true },
        types: { checks: [|$v: any| fn::validation_array_length($v, 0, 64), |$v: any| fn::validation_array_of_strings($v, false, 1, 64)], nullable: true },
        target: { checks: [|$v: any| fn::validation_required_string($v, 8, 8192)], required: true },
        vapid_key: { checks: [|$v: any| fn::validation_required_string($v, 80, 100)], required: true },
        vapid_version: { checks: [|$v: any| fn::validation_integer($v, 1, NONE)], required: true },
        code: { checks: [|$v: any| fn::validation_required_string($v, 32, 128)], required: true },
        expires: { checks: [|$v: any| fn::validation_future_datetime($v, NONE, false, NONE, NONE)] },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    IF !fn::mail_can({ action: "worker" }) { RETURN fn::error_result("MAIL_PERMISSION_DENIED", $p.language, {}); };
    LET $account = (SELECT id, tenant, state FROM ONLY $p.account);
    IF $account IS NONE { RETURN fn::error_result("MAIL_ACCOUNT_NOT_FOUND", $p.language, {}); };
    IF $account.state != "active" { RETURN fn::error_result(IF $account.state = "deleting" { "MAIL_ACCOUNT_DELETING" } ELSE { "MAIL_ACCOUNT_DISABLED" }, $p.language, {}); };
    LET $checked = fn::mail_push_permitted([$p.app_password]);
    LET $password = $checked.rows[0];
    IF $password IS NONE { RETURN fn::error_result("MAIL_PERMISSION_DENIED", $p.language, {}); };
    LET $now = time::now();
    LET $turn_id = type::record("mail_push_account", record::id($account.id));
    LET $turn = (SELECT since, created FROM ONLY $turn_id);
    LET $running = $turn IS NOT NONE AND $turn.since > $now - 1h;
    IF $running AND $turn.created >= 20 { RETURN fn::error_result("MAIL_PUSH_RATE_LIMITED", $p.language, { per_hour: 20 }); };
    LET $kept = (SELECT VALUE kept_until FROM mail_push_subscription WHERE account = $account.id);
    IF array::len($kept.filter(|$until| $until > $now)) >= 20 { RETURN fn::error_result("MAIL_PUSH_LIMIT_REACHED", $p.language, { max: 20 }); };
    LET $counted = (UPSERT ONLY $turn_id SET account = $account.id, since = IF $running { $turn.since } ELSE { $now }, created = IF $running { $turn.created + 1 } ELSE { 1 });
    IF $counted IS NONE { RETURN fn::error_result("MAIL_WRITE_FORBIDDEN", $p.language, { table: "mail_push_account" }); };
    LET $numbers = fn::mail_push_numbers([$account.id]);
    LET $created = (CREATE ONLY type::record("mail_push_subscription", $p.id) CONTENT {
        account: $account.id, tenant: $account.tenant, app_password: $p.app_password, device_client_id: $params.device_client_id, types: $p.types ?? NONE,
        target: $p.target, vapid_key: $p.vapid_key, vapid_version: $p.vapid_version, code: $p.code,
        expires_at: fn::mail_push_expiry($p.expires, $password.expires_at), sent: $numbers[<string> $account.id]
    });
    IF $created IS NONE { RETURN fn::error_result("MAIL_WRITE_FORBIDDEN", $p.language, { table: "mail_push_subscription" }); };
    RETURN fn::result_ok({ id: $p.id, expires: $created.expires_at });
} COMMENT "Crée un abonnement ({ account, app_password, id (26 caractères tirés au sort), device_client_id, types (absent : tous), target (enveloppe scellée), vapid_key, vapid_version, code, expires (futur ; absent : 7 jours) }) : compte actif, mot de passe encore permis ; 20 abonnements par compte (MAIL_PUSH_LIMIT_REACHED), 20 créations par heure et par compte, même détruites depuis (MAIL_PUSH_RATE_LIMITED) ; { id, expires (30 jours au plus, jamais après celle du mot de passe) }. La création note l'envoi du code : l'appelant l'envoie une fois, jamais deux. Droit : session système après contrôle du titulaire";

DEFINE FUNCTION OVERWRITE fn::mail_push_subscription_update($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        account: { checks: [|$v: any| fn::validation_record($v, "mail_account")], required: true },
        app_password: { checks: [|$v: any| fn::validation_record($v, "auth_app_password")], required: true },
        id: { checks: [|$v: any| fn::validation_required_string($v, 1, 255)], required: true },
        code: { checks: [|$v: any| fn::validation_required_string($v, 1, 2048)] },
        expires: { checks: [|$v: any| fn::validation_future_datetime($v, NONE, false, NONE, NONE)], nullable: true },
        types: { checks: [|$v: any| fn::validation_array_length($v, 0, 64), |$v: any| fn::validation_array_of_strings($v, false, 1, 64)], nullable: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    IF !fn::mail_can({ action: "worker" }) { RETURN fn::error_result("MAIL_PERMISSION_DENIED", $p.language, {}); };
    LET $row = (SELECT id, account, app_password, code, expires_at, kept_until FROM ONLY type::record("mail_push_subscription", $p.id));
    IF $row IS NONE OR $row.account != $p.account OR $row.app_password != $p.app_password OR $row.kept_until <= time::now() {
        RETURN fn::error_result("MAIL_PUSH_NOT_FOUND", $p.language, {});
    };
    IF $p.code IS NOT NONE AND $params.code != $row.code { RETURN fn::error_result("MAIL_PUSH_VERIFICATION_INVALID", $p.language, {}); };
    -- Absent : inchangé ; NULL : valeur par défaut (expires) ou tous les types (types)
    LET $keys = object::keys($params);
    LET $expires = IF "expires" IN $keys {
        LET $checked = fn::mail_push_permitted([$p.app_password]);
        LET $password = $checked.rows[0];
        IF $password IS NONE { RETURN fn::error_result("MAIL_PERMISSION_DENIED", $p.language, {}); };
        fn::mail_push_expiry($p.expires ?? NONE, $password.expires_at)
    } ELSE { $row.expires_at };
    LET $updated = (UPDATE ONLY $row.id SET
        verified_at = IF $p.code IS NONE { verified_at } ELSE { verified_at ?? time::now() },
        types = IF "types" IN $keys { $p.types ?? NONE } ELSE { types },
        expires_at = $expires);
    IF $updated IS NONE { RETURN fn::error_result("MAIL_WRITE_FORBIDDEN", $p.language, { table: "mail_push_subscription" }); };
    RETURN fn::result_ok({ expires: $updated.expires_at, verified: $updated.verified_at IS NOT NONE });
} COMMENT "Modifie un abonnement ({ account, app_password, id, code, expires, types }) : code renvoyé par le logiciel (faux : MAIL_PUSH_VERIFICATION_INVALID, rien n'est écrit), expiration (absente : inchangée ; NULL : 7 jours) et types (absents : inchangés ; NULL : tous) ; { expires, verified } ; absent, expiré ou d'un autre mot de passe : MAIL_PUSH_NOT_FOUND. Droit : session système après contrôle du titulaire";

DEFINE FUNCTION OVERWRITE fn::mail_push_subscription_delete($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        account: { checks: [|$v: any| fn::validation_record($v, "mail_account")], required: true },
        app_password: { checks: [|$v: any| fn::validation_record($v, "auth_app_password")], required: true },
        id: { checks: [|$v: any| fn::validation_required_string($v, 1, 255)], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    IF !fn::mail_can({ action: "worker" }) { RETURN fn::error_result("MAIL_PERMISSION_DENIED", $p.language, {}); };
    LET $row = (SELECT id, account, app_password, code, expires_at, kept_until FROM ONLY type::record("mail_push_subscription", $p.id));
    IF $row IS NONE OR $row.account != $p.account OR $row.app_password != $p.app_password OR $row.kept_until <= time::now() {
        RETURN fn::error_result("MAIL_PUSH_NOT_FOUND", $p.language, {});
    };
    LET $removed = (DELETE ONLY $row.id RETURN BEFORE);
    IF $removed IS NONE { RETURN fn::error_result("MAIL_WRITE_FORBIDDEN", $p.language, { table: "mail_push_subscription" }); };
    RETURN fn::result_ok({ deleted: true });
} COMMENT "Détruit un abonnement ({ account, app_password, id }), donc son adresse et ses clés ; absent, expiré ou d'un autre mot de passe : MAIL_PUSH_NOT_FOUND. Droit : session système après contrôle du titulaire";

-- ----------------------------------------------------------------------------
-- Worker lyxal_mail:mail.jmap_push
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_push_sweep($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        after: { checks: [|$v: any| fn::validation_required_string($v, 1, 255)] },
        served: { checks: [|$v: any| fn::validation_array_length($v, 1, 9), |$v: any| fn::validation_array_of_strings($v, false, 1, 64)], required: true },
        limit: { checks: [|$v: any| fn::validation_integer($v, 1, 1000)], default: 1000 },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    IF !fn::mail_can({ action: "worker" }) { RETURN fn::error_result("MAIL_PERMISSION_DENIED", $p.language, {}); };
    LET $now = time::now();
    LET $start = $p.after ?? "";
    -- Numéros lus avec chaque abonnement : une fermeture qui porterait ceux de toute la page les recopierait à chaque ligne
    LET $rows = (SELECT id, account, types, sent, verified_at, kept_until, due_at, claimed_until,
        account.tenant AS tenant, account.states AS states, account.used_bytes AS used_bytes, account.quota_bytes AS quota_bytes,
        fn::mail_object_state_key(account).{ identity, submission, vacation, sieve } AS objects
        FROM type::record("mail_push_subscription", $start>..) LIMIT $p.limit);
    LET $live = $rows.filter(|$one| $one.verified_at IS NOT NONE AND $one.kept_until > $now AND $one.tenant IS NOT NONE);
    LET $accounts = array::distinct($live.account);
    LET $limits = fn::mail_push_limits($live.tenant);
    LET $served = $p.served;
    LET $ready = $live.filter(|$one| ($one.due_at IS NONE OR $one.due_at <= $now) AND ($one.claimed_until IS NONE OR $one.claimed_until <= $now)
        AND fn::mail_push_pending($one, fn::mail_push_now($one, $limits), $served));
    RETURN fn::result_ok({
        accounts: $accounts, ready: array::distinct($ready.account),
        next: IF array::len($rows) < $p.limit { NONE } ELSE { <string> record::id(array::last($rows).id) }
    });
} COMMENT "Balayage d'une page d'abonnements, sans rien écrire ({ after, served (types servis par le nœud), limit }) : { accounts (comptes qui ont un abonnement vérifié), ready (parmi eux, ceux qui ont un envoi à faire maintenant), next (suite ; NONE : fini) }. Compare des états, pas des événements : rattrape une requête LIVE coupée, un arrêt et un bail abandonné. Droit : session système";

DEFINE FUNCTION OVERWRITE fn::mail_push_claim($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        accounts: { checks: [|$v: any| fn::validation_array_length($v, 1, 100), |$v: any| fn::validation_array_of_records($v, "mail_account", false)], required: true },
        served: { checks: [|$v: any| fn::validation_array_length($v, 1, 9), |$v: any| fn::validation_array_of_strings($v, false, 1, 64)], required: true },
        vapid_key: { checks: [|$v: any| fn::validation_required_string($v, 80, 100)], required: true },
        vapid_version: { checks: [|$v: any| fn::validation_integer($v, 1, NONE)], required: true },
        limit: { checks: [|$v: any| fn::validation_integer($v, 1, 100)], default: 32 },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    IF !fn::mail_can({ action: "worker" }) { RETURN fn::error_result("MAIL_PERMISSION_DENIED", $p.language, {}); };
    LET $now = time::now();
    LET $accounts = (SELECT VALUE id FROM $p.accounts WHERE state = "active");
    LET $rows = (SELECT * FROM mail_push_subscription WHERE account IN $accounts).filter(|$one| $one.verified_at IS NOT NONE AND $one.kept_until > $now);
    LET $numbers = fn::mail_push_numbers(array::distinct($rows.account));
    LET $pending = $rows.filter(|$one| ($one.claimed_until IS NONE OR $one.claimed_until <= $now) AND fn::mail_push_pending($one, $numbers[<string> $one.account], $p.served));
    -- Autre clé publique : remplacée depuis, sauf si c'est ce nœud qui tient l'ancienne
    LET $replaced = $pending.filter(|$one| $one.vapid_key != $p.vapid_key AND $one.vapid_version <= $p.vapid_version);
    LET $current = $pending.filter(|$one| $one.vapid_key = $p.vapid_key);
    LET $due = $current.filter(|$one| $one.due_at IS NONE OR $one.due_at <= $now);
    LET $chosen = array::slice($due, 0, $p.limit);
    LET $checked = fn::mail_push_permitted(array::distinct($chosen.app_password));
    IF $checked.code IS NOT NONE { RETURN fn::error_result($checked.code, $p.language, {}); };
    LET $permitted = $checked.rows.app_password;
    LET $lost = array::concat($replaced, $chosen.filter(|$one| $one.app_password NOT IN $permitted));
    IF array::len($lost) > 0 { DELETE $lost.id; };
    LET $kept = $chosen.filter(|$one| $one.app_password IN $permitted);
    LET $claimed = (UPDATE $kept.id SET claimed_until = $now + 2m, generation += 1 RETURN AFTER);
    IF array::len($claimed) != array::len($kept) { RETURN fn::error_result("MAIL_WRITE_FORBIDDEN", $p.language, { table: "mail_push_subscription" }); };
    LET $later = array::concat(
        $current.filter(|$one| $one.due_at IS NOT NONE AND $one.due_at > $now).map(|$one| { account: $one.account, at: $one.due_at }),
        array::slice($due, $p.limit).map(|$one| { account: $one.account, at: $now }));
    RETURN fn::result_ok({
        claimed: $claimed.map(|$one| { id: <string> record::id($one.id), account: $one.account, tenant: $one.tenant, generation: $one.generation, target: $one.target, types: $one.types, sent: $one.sent, now: $numbers[<string> $one.account] }),
        later: array::group($later.map(|$one| $one.account)).map(|$account| { account: $account, wait: math::max([0, duration::millis(time::min($later.filter(|$one| $one.account = $account).at) - $now)]) }),
        removed: array::len($lost),
        stale_key: $pending.any(|$one| $one.vapid_key != $p.vapid_key AND $one.vapid_version > $p.vapid_version)
    });
} COMMENT "Réserve pour deux minutes les envois à faire maintenant pour des comptes ({ accounts (100 au plus), served, vapid_key, vapid_version (clé tenue par le nœud), limit }) : abonnements vérifiés dont un type servi et voulu a changé ; mot de passe d'application recontrôlé juste avant, abonnement détruit s'il n'ouvre plus la boîte ou si la clé VAPID a été remplacée depuis ; { claimed : [{ id, account, tenant, generation, target, types, sent (numéros connus de l'appareil), now }], later : [{ account, wait (millisecondes avant le prochain envoi possible) }], removed, stale_key (le nœud tient une clé remplacée : à relire) }. Deux nœuds ne réservent jamais le même envoi : l'un des deux est rejoué. Droit : session système";

DEFINE FUNCTION OVERWRITE fn::mail_push_record($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        id: { checks: [|$v: any| fn::validation_required_string($v, 1, 255)], required: true },
        generation: { checks: [|$v: any| fn::validation_integer($v, 1, NONE)], required: true },
        outcome: { checks: [|$v: any| fn::validation_enum($v, ["sent", "retry", "refused", "unknown", "gone"], true)], required: true },
        sent: { checks: [|$v: any| fn::validation_object($v)] },
        retry_after: { checks: [|$v: any| fn::validation_integer($v, 0, NONE)] },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    IF !fn::mail_can({ action: "worker" }) { RETURN fn::error_result("MAIL_PERMISSION_DENIED", $p.language, {}); };
    LET $row = (SELECT id, generation, attempts, refusals FROM ONLY type::record("mail_push_subscription", $p.id));
    IF $row IS NONE { RETURN fn::error_result("MAIL_PUSH_NOT_FOUND", $p.language, {}); };
    IF $row.generation != $p.generation { RETURN fn::error_result("MAIL_PUSH_STALE_CLAIM", $p.language, {}); };
    LET $now = time::now();
    IF $p.outcome = "gone" OR ($p.outcome = "refused" AND $row.refusals + 1 >= 10) {
        LET $removed = (DELETE ONLY $row.id RETURN BEFORE);
        IF $removed IS NONE { RETURN fn::error_result("MAIL_WRITE_FORBIDDEN", $p.language, { table: "mail_push_subscription" }); };
        RETURN fn::result_ok({ removed: true });
    };
    IF $p.outcome = "sent" AND $p.sent IS NONE { RETURN fn::error_result("MAIL_INVALID_PARAMETERS", $p.language, { fields: { sent: { code: "CORE_VALIDATION_REQUIRED" } } }); };
    -- 1 minute, doublée à chaque échec, 6 heures au plus ; jamais avant ce que le service demande, un jour au plus
    LET $wait = math::max([math::min([21600, 60 * math::pow(2, math::min([$row.attempts, 9]))]), math::min([$p.retry_after ?? 0, 86400])]);
    LET $written = IF $p.outcome = "sent" {
        (UPDATE ONLY $row.id SET sent = $p.sent, due_at = $now + 10s, claimed_until = NONE, attempts = 0, refusals = 0)
    } ELSE {
        (UPDATE ONLY $row.id SET due_at = $now + duration::from_secs($wait), claimed_until = NONE, attempts += 1, refusals += IF $p.outcome = "refused" { 1 } ELSE { 0 })
    };
    IF $written IS NONE { RETURN fn::error_result("MAIL_WRITE_FORBIDDEN", $p.language, { table: "mail_push_subscription" }); };
    RETURN fn::result_ok({ removed: false });
} COMMENT "Note l'issue d'un envoi réservé ({ id, generation, outcome, sent (numéros annoncés, exigés pour sent), retry_after (secondes) }) : sent (accepté : 10 s avant le suivant), retry (service occupé ou injoignable : 1 minute à 6 heures, jamais avant retry_after), refused (refus pour cet abonnement : le dixième de suite le détruit), unknown (refus dont rien ne dit s'il vise cet abonnement : repris, jamais compté), gone (abonnement clos par le service : détruit) ; { removed } ; réservation dépassée : MAIL_PUSH_STALE_CLAIM. Droit : session système";

DEFINE FUNCTION OVERWRITE fn::mail_push_revoke($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        app_password: { checks: [|$v: any| fn::validation_record($v, "auth_app_password")], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    IF !fn::mail_can({ action: "worker" }) { RETURN fn::error_result("MAIL_PERMISSION_DENIED", $p.language, {}); };
    LET $removed = (DELETE mail_push_subscription WHERE app_password = $p.app_password RETURN BEFORE);
    RETURN fn::result_ok({ removed: array::len($removed) });
} COMMENT "Détruit les abonnements d'un mot de passe d'application révoqué ({ app_password }, qui peut ne plus exister) : { removed } ; rejouable. Appelée à la réception de auth.app_password.revoked. Droit : session système";

DEFINE FUNCTION OVERWRITE fn::mail_push_purge($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        limit: { checks: [|$v: any| fn::validation_integer($v, 1, 1000)], default: 500 },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    IF !fn::mail_can({ action: "worker" }) { RETURN fn::error_result("MAIL_PERMISSION_DENIED", $p.language, {}); };
    LET $ended = (SELECT VALUE id FROM mail_push_subscription WHERE kept_until <= time::now() LIMIT $p.limit);
    LET $removed = (DELETE $ended RETURN BEFORE);
    IF array::len($removed) != array::len($ended) { RETURN fn::error_result("MAIL_WRITE_FORBIDDEN", $p.language, { table: "mail_push_subscription" }); };
    RETURN fn::result_ok({ purged: array::len($removed) });
} COMMENT "Supprime les abonnements expirés et ceux que le logiciel n'a pas prouvés en 24 h ({ limit (500 par défaut, 1 000 au plus) }) : { purged }. Droit : session système";
