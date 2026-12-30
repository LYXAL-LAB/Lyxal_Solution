-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- FONCTIONS : abonnements IMAP
-- MODULE    : lyxal_mail
-- ============================================================================
-- Lot 8, décision I10 (RFC 9051 §6.3.7, §6.3.8) : un abonnement vise un chemin, existant ou
-- non ; il survit à la suppression du dossier et suit son renommage (fn::mail_mailbox_update). Un
-- dossier créé est abonné (événement des dossiers). Lus et écrits par le titulaire du compte (et
-- le compte de service), jamais par l'administrateur de l'organisation (décision M11). Appelées à
-- chaque commande LIST, LSUB, SUBSCRIBE : entrées par fn::validation_fields_execute.

-- ----------------------------------------------------------------------------
-- fn::mail_subscription_list
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_subscription_list($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        account: { checks: [|$v: any| fn::validation_record($v, "mail_account")] },
        after: { checks: [|$v: any| fn::validation_required_string($v, 1, 1024)] },
        limit: { checks: [|$v: any| fn::validation_integer($v, 1, 2000)], default: 1000 },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    LET $target = fn::mail_session_account($p.account);
    LET $account = IF $target IS NONE { NONE } ELSE { (SELECT id, tenant FROM ONLY $target) };
    IF $account == NONE { RETURN fn::error_result("MAIL_ACCOUNT_NOT_FOUND", $p.language, {}); };
    IF !fn::mail_can({ action: "mailbox", tenant: $account.tenant, account: $account.id }) { RETURN fn::error_result("MAIL_PERMISSION_DENIED", $p.language, {}); };
    -- Chemin unique dans le compte : l'ordre des chemins est total ; une page de plus que limit
    -- dit s'il en reste (les abonnements automatiques des dossiers créés peuvent dépasser la
    -- limite de 2 000 des abonnements demandés : rien n'est tronqué sans curseur)
    LET $rows = (SELECT VALUE path FROM mail_subscription WHERE account = $account.id AND ($p.after IS NONE OR path > $p.after) ORDER BY path LIMIT $p.limit + 1);
    LET $paths = array::slice($rows, 0, $p.limit);
    LET $existing = IF array::len($paths) = 0 { [] } ELSE { (SELECT VALUE path FROM mail_mailbox WHERE account = $account.id AND path IN $paths) };
    RETURN fn::result_ok({
        items: array::map($paths, |$path| { path: $path, exists: $path IN $existing }),
        next: IF array::len($rows) > $p.limit { array::last($paths) } ELSE { NONE }
    });
} COMMENT "Abonnements IMAP d'un compte ({ account (absent : celui de la session), after (curseur : chemin), limit (1 000, 2 000 au plus) }), triés par chemin (unique dans le compte) : { items : [{ path, exists (faux : le dossier n'existe pas, \\NonExistent de LIST (SUBSCRIBED)) }], next (curseur de la page suivante, NONE à la fin) } ; tous les abonnements se lisent page par page, y compris ceux des dossiers créés au-delà de la limite des abonnements demandés. Droit : titulaire du compte";

-- ----------------------------------------------------------------------------
-- fn::mail_subscription_set
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_subscription_set($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        path: { checks: [|$v: any| fn::validation_required_string($v, 1, 4096)], required: true },
        subscribed: { checks: [|$v: any| fn::validation_boolean($v)], required: true },
        account: { checks: [|$v: any| fn::validation_record($v, "mail_account")] },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    LET $parsed = fn::mail_mailbox_path_parse($p.path);
    IF !$parsed.valid { RETURN fn::error_result("MAIL_INVALID_PARAMETERS", $p.language, { fields: { path: [$parsed.reason] } }); };
    LET $target = fn::mail_session_account($p.account);
    LET $account = IF $target IS NONE { NONE } ELSE { (SELECT id, tenant, identity, state FROM ONLY $target) };
    IF $account == NONE { RETURN fn::error_result("MAIL_ACCOUNT_NOT_FOUND", $p.language, {}); };
    IF !fn::mail_can({ action: "mailbox", tenant: $account.tenant, account: $account.id }) { RETURN fn::error_result("MAIL_PERMISSION_DENIED", $p.language, {}); };
    IF $account.state != "active" { RETURN fn::error_result(IF $account.state = "deleting" { "MAIL_ACCOUNT_DELETING" } ELSE { "MAIL_ACCOUNT_DISABLED" }, $p.language, {}); };
    LET $key = fn::mail_subscription_key($account.id, $parsed.path);
    LET $present = record::exists($key);
    -- Idempotente : un état déjà atteint ne réécrit rien
    IF $present = $p.subscribed { RETURN fn::result_ok({ path: $parsed.path, subscribed: $p.subscribed }); };
    IF $p.subscribed {
        IF array::len(SELECT VALUE id FROM mail_subscription WHERE account = $account.id LIMIT 2000) >= 2000 {
            RETURN fn::error_result("MAIL_SUBSCRIPTION_LIMIT", $p.language, { max_subscriptions: 2000 });
        };
        LET $created = (CREATE ONLY $key CONTENT { tenant: $account.tenant, account: $account.id, owner: $account.identity, path: $parsed.path });
        IF $created == NONE { RETURN fn::error_result("MAIL_WRITE_FORBIDDEN", $p.language, { table: "mail_subscription" }); };
    } ELSE {
        LET $deleted = (DELETE ONLY $key RETURN BEFORE);
        IF $deleted == NONE { RETURN fn::error_result("MAIL_WRITE_FORBIDDEN", $p.language, { table: "mail_subscription" }); };
    };
    -- JMAP (isSubscribed, RFC 8621 §2) : le dossier du chemin, s'il existe, a changé
    LET $box = (SELECT VALUE id FROM ONLY mail_mailbox WHERE account = $account.id AND path = $parsed.path LIMIT 1);
    IF $box IS NOT NONE AND (UPDATE ONLY $box SET modseq = fn::mail_modseq_next($account.id) RETURN VALUE id) IS NONE {
        RETURN fn::error_result("MAIL_WRITE_FORBIDDEN", $p.language, { table: "mail_mailbox" });
    };
    RETURN fn::result_ok({ path: $parsed.path, subscribed: $p.subscribed });
} COMMENT "Abonne ou désabonne un chemin ({ path, subscribed, account (absent : celui de la session) }) : chemin mis en forme comme un nom de dossier (fn::mail_mailbox_path_parse : segments nettoyés, INBOX quelle que soit sa casse), qu'il existe ou non (RFC 9051 §6.3.7) ; idempotente ; 2 000 abonnements au plus par compte (MAIL_SUBSCRIPTION_LIMIT) ; le dossier du chemin, s'il existe, prend un numéro de modification (isSubscribed de JMAP) ; { path (forme rangée), subscribed }. Droit : titulaire du compte";

-- ----------------------------------------------------------------------------
-- fn::mail_subscription_key (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_subscription_key($account: record<mail_account>, $path: string) -> record<mail_subscription> {
    RETURN type::record("mail_subscription", string::concat(<string> record::id($account), "_", fn::security_hash_blake3($path)));
} COMMENT "Interne : identifiant de l'abonnement du compte $account au chemin $path (mail_subscription:⟨<clé du compte>_<empreinte BLAKE3 du chemin>⟩ : clé de largeur fixe, empreinte sans usage de sécurité, unicité seulement), posé à l'inscription et vérifié par la garde";
