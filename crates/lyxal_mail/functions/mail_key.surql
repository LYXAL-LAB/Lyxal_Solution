-- ============================================================================
-- FONCTIONS : enveloppes du courrier scellées par la clé « fichiers » d'une organisation
-- MODULE    : lyxal_mail
-- ============================================================================
-- Clé de recherche de chaque compte (mail_account.search_key) et clé de hachage de l'anti-spam
-- (mail_spam_model.key). Après une rotation de la clé « fichiers » (lyxal_secrets), la tâche
-- mail.maintenance les rescelle par la nouvelle clé, puis libère l'ancienne
-- (fn::secrets_tenant_key_release) ; la clé HMAC scellée ne change jamais : jetons de l'index et
-- traits du modèle restent valables.

-- ----------------------------------------------------------------------------
-- fn::mail_key_reseal_list
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_key_reseal_list($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        tenant: { checks: [|$v: any| fn::validation_record($v, "auth_organization")], required: true },
        key_id: { checks: [|$v: any| fn::validation_required_string($v, 1, 128)], required: true },
        retired_at: { checks: [|$v: any| fn::validation_datetime($v)], required: true },
        after: { checks: [|$v: any| fn::validation_record($v, "mail_account")] },
        limit: { checks: [|$v: any| fn::validation_integer($v, 1, 1000)], default: 100 },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    IF !fn::mail_can({ action: "worker" }) { RETURN fn::error_result("MAIL_PERMISSION_DENIED", $p.language, {}); };
    LET $tenant = $p.tenant;
    LET $key_id = $p.key_id;
    LET $after = $p.after;
    LET $accounts = (SELECT id, search_key.sealed AS sealed FROM mail_account
        WHERE tenant = $tenant AND search_key.key_id = $key_id AND ($after IS NONE OR id > $after) ORDER BY id LIMIT $p.limit);
    LET $model = (SELECT key FROM ONLY fn::mail_spam_model_key($tenant));
    RETURN fn::result_ok({
        accounts: $accounts,
        model: IF $model.key.key_id = $key_id { $model.key.sealed } ELSE { NONE },
        -- Enveloppe scellée juste avant la rotation et pas encore posée : une heure de marge
        waiting: <datetime> $p.retired_at > time::now() - 1h
    });
} COMMENT "Enveloppes du courrier d'une organisation scellées par une clé « fichiers » retirée ({ tenant, key_id, retired_at : retrait de la clé, after : dernier compte lu, limit }) : { accounts: [{ id, sealed }] : clés de recherche, par identifiant, model : clé de hachage de l'anti-spam (NONE : aucune), waiting : retrait de moins d'une heure, une enveloppe scellée juste avant peut encore être posée }. Sans enveloppe ni attente, le courrier libère la clé. Droit : session système, compte de service";

-- ----------------------------------------------------------------------------
-- fn::mail_key_reseal
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_key_reseal($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        tenant: { checks: [|$v: any| fn::validation_record($v, "auth_organization")], required: true },
        account: { checks: [|$v: any| fn::validation_record($v, "mail_account")] },
        expected_key_id: { checks: [|$v: any| fn::validation_required_string($v, 1, 128)], required: true },
        sealed: { checks: [|$v: any| fn::validation_required_string($v, 8, 4096), |$v: any| fn::validation_starts_with($v, ["enc:v2:"], true, false)], required: true },
        key_id: { checks: [|$v: any| fn::validation_required_string($v, 1, 128), |$v: any| fn::validation_regex($v, "^[A-Za-z0-9._-]+$")], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    IF string::split($p.sealed, ":")[2] != $p.key_id { RETURN fn::error_result("MAIL_INVALID_PARAMETERS", $p.language, { fields: { key_id: ["mismatch"] } }); };
    IF !fn::mail_can({ action: "worker" }) { RETURN fn::error_result("MAIL_PERMISSION_DENIED", $p.language, {}); };
    LET $id = $p.account ?? fn::mail_spam_model_key($p.tenant);
    LET $row = (SELECT tenant, search_key, key FROM ONLY $id);
    LET $current = IF $p.account IS NONE { $row.key } ELSE { $row.search_key };
    -- Enveloppe déjà rescellée, clé retirée par une remise à zéro ou compte supprimé : rien à écrire
    IF $row == NONE OR $row.tenant != $p.tenant OR $current IS NONE OR $current.key_id != $p.expected_key_id { RETURN fn::result_ok({ resealed: false }); };
    -- Même création : la clé HMAC est la même, seule l'enveloppe change (gardes)
    LET $key = { sealed: $p.sealed, key_id: $p.key_id, created_at: $current.created_at };
    LET $written = IF $p.account IS NONE {
        (UPDATE ONLY $id SET key = $key RETURN VALUE key)
    } ELSE {
        (UPDATE ONLY $id SET search_key = $key RETURN VALUE search_key)
    };
    IF $written != $key { RETURN fn::error_result("MAIL_WRITE_FORBIDDEN", $p.language, { table: record::tb($id) }); };
    RETURN fn::result_ok({ resealed: true });
} COMMENT "Range une enveloppe rescellée après la rotation de la clé « fichiers » ({ tenant, account : clé de recherche de ce compte (NONE : clé de hachage de l'anti-spam), expected_key_id : clé retirée qui la scellait, sealed, key_id : nouvelle enveloppe et clé qu'elle nomme }) : { resealed } ; faux si l'enveloppe n'est plus celle attendue. La clé HMAC et sa date de création ne changent pas. Droit : session système, compte de service";
