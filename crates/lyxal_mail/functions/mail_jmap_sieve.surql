-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- FONCTIONS : scripts Sieve par JMAP (RFC 9661)
-- MODULE    : lyxal_mail
-- ============================================================================
-- Mêmes scripts, mêmes limites et même garde que ManageSieve : chaque écriture ouvre l'état du
-- type sieve (fn::mail_jmap_write_open), puis appelle la fonction de ManageSieve. Appelées au nom du
-- titulaire, ou par la session système de l'hôte après un contrôle du titulaire (preuve
-- AccountGrant) : chaque script est donc comparé au compte ici. Un script d'autrui et un script
-- inconnu ont la même réponse. Aucune ne lit ni n'écrit la réponse d'absence.

-- ----------------------------------------------------------------------------
-- Internes
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_jmap_sieve_find($account: record<mail_account>, $script: string) -> option<object> {
    LET $row = (SELECT id, account, name, version, active, size FROM ONLY type::record("mail_sieve_script", $script));
    RETURN IF $row != NONE AND $row.account = $account { $row } ELSE { NONE };
} COMMENT "Interne : script de clé $script du compte $account, sans son texte : { id, account, name, version, active, size } ; NONE s'il est inconnu ou d'un autre compte";

DEFINE FUNCTION OVERWRITE fn::mail_jmap_sieve_open($params: object, $fields: object) -> object {
    LET $report = fn::validation_fields_execute($params, object::extend($fields, {
        account: { checks: [|$v: any| fn::validation_record($v, "mail_account")], required: true },
        if_state: { checks: [|$v: any| fn::validation_integer($v, 0, NONE)] },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }), "reject");
    IF !$report.valid { RETURN { error: fn::mail_sieve_params_error($report, $params.language) }; };
    LET $p = $report.value;
    LET $owner = fn::mail_sieve_owner_check($p.account, true, false);
    IF $owner.code IS NOT NONE { RETURN { error: fn::error_result($owner.code, $p.language, {}) }; };
    LET $opened = fn::mail_jmap_write_open($p.account, $p.if_state, "sieve");
    IF $opened.code IS NOT NONE { RETURN { error: fn::error_result($opened.code, $p.language, {}) }; };
    LET $row = IF $p.script IS NONE { NONE } ELSE { fn::mail_jmap_sieve_find($p.account, $p.script) };
    RETURN { params: $p, state: $opened.state, script: $row };
} COMMENT "Interne : ouverture d'une écriture de SieveScript/set ($params ; $fields : règles des champs propres à la fonction) : titulaire, compte actif, ifInState : { params (contrôlés), state (d'avant l'écriture), script (script nommé par params.script, s'il est du compte) }, ou { error }";

DEFINE FUNCTION OVERWRITE fn::mail_jmap_sieve_done($account: record<mail_account>, $opened: object, $extra: object) -> any {
    RETURN fn::result_ok(object::extend($extra, { old_state: $opened.state, new_state: fn::mail_jmap_type_state({ id: $account }, "sieve").state }));
} COMMENT "Interne : réponse d'une écriture de SieveScript/set : $extra et { old_state, new_state }";

-- ----------------------------------------------------------------------------
-- fn::mail_jmap_sieve_list
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_jmap_sieve_list($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        account: { checks: [|$v: any| fn::validation_record($v, "mail_account")] },
        scripts: { checks: [|$v: any| fn::validation_array_of_strings($v, false, 1, 64), |$v: any| fn::validation_array_length($v, 1, 500)] },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    LET $loaded = fn::mail_changes_account($p.account);
    IF $loaded.code IS NOT NONE { RETURN fn::error_result($loaded.code, $p.language, {}); };
    LET $account = $loaded.account.id;
    -- 256 scripts au plus par compte (plafond du réglage de l'organisation)
    LET $rows = IF $p.scripts IS NONE {
        (SELECT id, name, version, active, size FROM mail_sieve_script WHERE account = $account ORDER BY id LIMIT 256)
    } ELSE {
        array::filter(array::map(array::distinct($p.scripts), |$id| fn::mail_jmap_sieve_find($account, $id)), |$row| $row IS NOT NONE)
    };
    LET $found = array::map($rows, |$row| { id: <string> record::id($row.id), name: $row.name, version: $row.version, active: $row.active, size: $row.size });
    RETURN fn::result_ok({
        scripts: $found, missing: array::complement(array::distinct($p.scripts ?? []), $found.id),
        state: fn::mail_jmap_type_state($loaded.account, "sieve").state
    });
} COMMENT "SieveScript/get (RFC 9661 §2.3) : scripts d'un compte ({ account (absent : celui de la session), scripts (1 à 500 clés ; absent : tous) }), sans leur texte : { scripts : [{ id, name, version, active, size (octets) }], missing (clés inconnues ou d'un autre compte), state }. Droit : titulaire du compte, compte de service";

-- ----------------------------------------------------------------------------
-- fn::mail_jmap_sieve_create, _update, _delete
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_jmap_sieve_create($params: object) {
    LET $opened = fn::mail_jmap_sieve_open($params, {
        name: { checks: [|$v: any| fn::mail_sieve_name_check($v)] },
        content: { checks: [|$v: any| fn::validation_max_length($v, 1048576)], required: true },
        summary: { checks: [|$v: any| fn::mail_sieve_summary_check($v)], required: true }
    });
    IF $opened.error IS NOT NONE { RETURN $opened.error; };
    LET $p = $opened.params;
    LET $name = $p.name ?? string::concat("script-", fn::sanitize_lowercase(<string> rand::ulid()));
    LET $taken = (SELECT VALUE id FROM ONLY mail_sieve_script WHERE account = $p.account AND name_key = fn::sanitize_lowercase($name) LIMIT 1);
    IF $taken IS NOT NONE { RETURN fn::error_result("MAIL_SIEVE_SCRIPT_EXISTS", $p.language, { script: <string> record::id($taken) }); };
    LET $put = fn::mail_sieve_script_put({ account: <string> $p.account, name: $name, content: $p.content, summary: $p.summary, language: $p.language });
    IF !$put.ok { RETURN $put; };
    RETURN fn::mail_jmap_sieve_done($p.account, $opened, { script: <string> record::id($put.data.script), name: $name, version: $put.data.version });
} COMMENT "SieveScript/set create (RFC 9661 §2.4) : crée un script inactif compilé par Rust ({ account, if_state (ifInState), name (absent : nom tiré au sort), content, summary }) : { script (clé), name, version, old_state, new_state } ; MAIL_SIEVE_SCRIPT_EXISTS (détail script : clé du script de même nom), MAIL_SIEVE_NAME_INVALID, limites de fn::mail_sieve_script_put, MAIL_STATE_MISMATCH. Droit : titulaire du compte, session système";

DEFINE FUNCTION OVERWRITE fn::mail_jmap_sieve_update($params: object) {
    LET $opened = fn::mail_jmap_sieve_open($params, {
        script: { checks: [|$v: any| fn::validation_required_string($v, 1, 64)], required: true },
        name: { checks: [|$v: any| fn::mail_sieve_name_check($v)] },
        content: { checks: [|$v: any| fn::validation_max_length($v, 1048576)] },
        summary: { checks: [|$v: any| fn::mail_sieve_summary_check($v)] }
    });
    IF $opened.error IS NOT NONE { RETURN $opened.error; };
    LET $p = $opened.params;
    LET $row = $opened.script;
    IF ($p.content IS NONE) != ($p.summary IS NONE) { RETURN fn::error_result("MAIL_INVALID_PARAMETERS", $p.language, { fields: { summary: ["content_with_summary"] } }); };
    IF $row IS NONE { RETURN fn::error_result("MAIL_SIEVE_SCRIPT_NOT_FOUND", $p.language, {}); };
    LET $renamed = IF $p.name IS NONE OR $p.name = $row.name { NONE } ELSE { fn::mail_sieve_script_rename({ script: <string> $row.id, name: $p.name, language: $p.language }) };
    IF $renamed IS NOT NONE AND !$renamed.ok { RETURN $renamed; };
    LET $put = IF $p.content IS NONE { NONE } ELSE {
        fn::mail_sieve_script_put({ account: <string> $p.account, name: $p.name ?? $row.name, content: $p.content, summary: $p.summary, version: $row.version, language: $p.language })
    };
    IF $put IS NOT NONE AND !$put.ok {
        -- Nom déjà écrit : toute la transaction est annulée
        IF $renamed IS NOT NONE { THROW $put.error.code; };
        RETURN $put;
    };
    RETURN fn::mail_jmap_sieve_done($p.account, $opened, { script: $p.script, name: $p.name ?? $row.name, version: $put.data.version ?? $row.version });
} COMMENT "SieveScript/set update : change le nom, le texte ou les deux d'un script ({ account, if_state, script (clé), name, content avec summary }) dans une transaction ; un script actif le reste : { script, name, version, old_state, new_state } ; MAIL_SIEVE_SCRIPT_NOT_FOUND, MAIL_SIEVE_SCRIPT_EXISTS, mêmes limites qu'à la création, MAIL_STATE_MISMATCH. Droit : titulaire du compte, session système";

DEFINE FUNCTION OVERWRITE fn::mail_jmap_sieve_delete($params: object) {
    LET $opened = fn::mail_jmap_sieve_open($params, { script: { checks: [|$v: any| fn::validation_required_string($v, 1, 64)], required: true } });
    IF $opened.error IS NOT NONE { RETURN $opened.error; };
    LET $p = $opened.params;
    IF $opened.script IS NONE { RETURN fn::error_result("MAIL_SIEVE_SCRIPT_NOT_FOUND", $p.language, {}); };
    LET $deleted = fn::mail_sieve_script_delete({ script: <string> $opened.script.id, language: $p.language });
    IF !$deleted.ok { RETURN $deleted; };
    RETURN fn::mail_jmap_sieve_done($p.account, $opened, { destroyed: true });
} COMMENT "SieveScript/set destroy : supprime un script ({ account, if_state, script (clé) }) ; le script actif reste (MAIL_SIEVE_SCRIPT_ACTIVE) : { destroyed, old_state, new_state } ; MAIL_SIEVE_SCRIPT_NOT_FOUND, MAIL_STATE_MISMATCH. Droit : titulaire du compte, session système";

-- ----------------------------------------------------------------------------
-- fn::mail_jmap_sieve_activate
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_jmap_sieve_activate($params: object) {
    LET $opened = fn::mail_jmap_sieve_open($params, {
        script: { checks: [|$v: any| fn::validation_required_string($v, 1, 64)] },
        deactivate: { checks: [|$v: any| fn::validation_boolean($v)], default: false }
    });
    IF $opened.error IS NOT NONE { RETURN $opened.error; };
    LET $p = $opened.params;
    -- Script inconnu : ignoré, comme l'exige la RFC
    IF $opened.script IS NONE AND !$p.deactivate { RETURN fn::mail_jmap_sieve_done($p.account, $opened, { active: NONE, previous: NONE }); };
    LET $switched = fn::mail_sieve_script_activate(IF $opened.script IS NONE { { account: <string> $p.account, language: $p.language } } ELSE { { account: <string> $p.account, script: <string> $opened.script.id, language: $p.language } });
    IF !$switched.ok { RETURN $switched; };
    LET $changed = $switched.data.active != $switched.data.previous;
    RETURN fn::mail_jmap_sieve_done($p.account, $opened, {
        active: IF $changed AND $switched.data.active IS NOT NONE { <string> record::id($switched.data.active) } ELSE { NONE },
        previous: IF $changed AND $switched.data.previous IS NOT NONE { <string> record::id($switched.data.previous) } ELSE { NONE }
    });
} COMMENT "Fin de SieveScript/set (RFC 9661 §2.4) : arrête le script actif (deactivate, onSuccessDeactivateScript, d'abord), puis active un script (script, onSuccessActivateScript ; inconnu : ignoré), dans une transaction ({ account, if_state, deactivate, script (clé) }) : { active (script qui vient d'être activé), previous (script qui vient d'être arrêté), old_state, new_state }, NONE sans changement ; MAIL_SIEVE_SCRIPT_INVALID. Droit : titulaire du compte, session système";
