-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- FONCTIONS : historique JMAP des envois (EmailSubmission, RFC 8621 §7)
-- MODULE    : lyxal_mail
-- ============================================================================
-- Seuls les envois faits par JMAP et clos sont montrés (modseq posé) : un dépôt SMTP n'a ni Email ni
-- identité. Appelées par la session système de l'hôte après un contrôle du titulaire (preuve
-- AccountGrant), ou au nom du titulaire : chaque lecture et chaque écriture filtre par le compte ici.

DEFINE FUNCTION OVERWRITE fn::mail_jmap_submission_find($account: record<mail_account>, $submission: record<mail_submission>) -> option<object> {
    LET $row = (SELECT id, account, email_id, thread, sender_identity, sender, parameters, send_at, recipient_count, state, prepared_at, canceled_at, modseq, destroyed_at FROM ONLY $submission);
    RETURN IF $row != NONE AND $row.account = $account AND $row.modseq IS NOT NONE AND $row.destroyed_at IS NONE { $row } ELSE { NONE };
} COMMENT "Interne : envoi JMAP montré au compte $account ; NONE s'il est inconnu, d'un autre compte, pas encore clos, sans Email, ou retiré de l'historique";

-- ----------------------------------------------------------------------------
-- fn::mail_jmap_submission_list, fn::mail_jmap_submission_recipients
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_jmap_submission_list($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        account: { checks: [|$v: any| fn::validation_record($v, "mail_account")] },
        submissions: { checks: [|$v: any| fn::validation_array_length($v, 1, 500), |$v: any| array::map($v, |$s: any| fn::validation_record($s, "mail_submission"))] },
        limit: { checks: [|$v: any| fn::validation_integer($v, 1, 501)], default: 500 },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    LET $loaded = fn::mail_changes_account($p.account);
    IF $loaded.code IS NOT NONE { RETURN fn::error_result($loaded.code, $p.language, {}); };
    LET $state = fn::mail_jmap_type_state($loaded.account, "submission").state;
    LET $wanted = array::distinct($p.submissions ?? (SELECT VALUE id FROM mail_submission WHERE account = $loaded.account.id AND modseq > 0 AND destroyed_at IS NONE LIMIT $p.limit));
    LET $rows = array::filter(array::map($wanted, |$id| fn::mail_jmap_submission_find($loaded.account.id, $id)), |$row| $row IS NOT NONE);
    RETURN fn::result_ok({
        submissions: array::map($rows, |$r| {
            id: $r.id, email_id: $r.email_id, thread: $r.thread, sender_identity: $r.sender_identity, sender: $r.sender ?? "", parameters: $r.parameters,
            send_at: $r.send_at, undo: fn::mail_submission_undo($r), recipient_count: $r.recipient_count
        }),
        missing: array::complement($wanted, $rows.id), state: $state
    });
} COMMENT "EmailSubmission/get (RFC 8621 §7.1) : envois JMAP d'un compte ({ account (absent : celui de la session), submissions (1 à 500 ; absent : tous, jusqu'à limit), limit (500 ; 501 au plus) }) : { submissions : [{ id, email_id, thread, sender_identity, sender (\"\" : expéditeur vide), parameters, send_at, undo (pending, final, canceled : fn::mail_submission_undo), recipient_count }], missing, state } ; destinataires par fn::mail_jmap_submission_recipients. Droit : titulaire du compte, compte de service";

DEFINE FUNCTION OVERWRITE fn::mail_jmap_submission_recipients($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        account: { checks: [|$v: any| fn::validation_record($v, "mail_account")] },
        submissions: { checks: [|$v: any| fn::validation_array_length($v, 1, 500), |$v: any| array::map($v, |$s: any| fn::validation_record($s, "mail_submission"))], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    LET $loaded = fn::mail_changes_account($p.account);
    IF $loaded.code IS NOT NONE { RETURN fn::error_result($loaded.code, $p.language, {}); };
    LET $rows = array::filter(array::map(array::distinct($p.submissions), |$id| fn::mail_jmap_submission_find($loaded.account.id, $id)), |$row| $row IS NOT NONE);
    IF math::sum($rows.recipient_count) > 5000 { RETURN fn::error_result("MAIL_INVALID_PARAMETERS", $p.language, { fields: { submissions: ["too_many_recipients"] } }); };
    RETURN fn::result_ok({ submissions: array::map($rows, |$r| {
        id: $r.id,
        recipients: (SELECT address, notify, orcpt, state, last_result.code AS code, last_result.enhanced AS enhanced, last_result.text AS text
            FROM type::record("mail_queue_recipient", fn::mail_queue_recipient_key_text($r.id, 0)..fn::mail_queue_recipient_key_text($r.id, 1000)))
    }) });
} COMMENT "EmailSubmission/get : destinataires d'envois JMAP ({ account, submissions (1 à 500, 5 000 destinataires au plus en tout) }) dans l'ordre du dépôt : { submissions : [{ id, recipients : [{ address, notify, orcpt, state, code, enhanced, text (dernier résultat) }] }] } ; un envoi inconnu est sauté. Droit : titulaire du compte, compte de service";

-- ----------------------------------------------------------------------------
-- fn::mail_jmap_submission_changes, fn::mail_jmap_submission_query, fn::mail_jmap_submission_delete
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_jmap_submission_changes($params: object) {
    LET $opened = fn::mail_changes_open($params, "submission");
    IF $opened.error IS NOT NONE { RETURN $opened.error; };
    LET $probe = $opened.limit + 1;
    LET $rows = (SELECT record::id(id) AS id, modseq, create_modseq, destroyed_at FROM mail_submission WHERE account = $opened.account AND modseq > $opened.since ORDER BY modseq LIMIT $probe);
    RETURN fn::mail_sending_changes($rows, $opened, $probe);
} COMMENT "EmailSubmission/changes (RFC 8621 §7.2) : envois JMAP d'un compte changés depuis un état (mêmes paramètres et même réponse que fn::mail_email_changes, clés de mail_submission). Droit : titulaire du compte, compte de service";

DEFINE FUNCTION OVERWRITE fn::mail_jmap_submission_query($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        account: { checks: [|$v: any| fn::validation_record($v, "mail_account")] },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    LET $loaded = fn::mail_changes_account($p.account);
    IF $loaded.code IS NOT NONE { RETURN fn::error_result($loaded.code, $p.language, {}); };
    LET $rows = (SELECT record::id(id) AS id, email_id, thread, sender_identity, send_at, fn::mail_submission_undo($this) AS undo, modseq, destroyed_at
        FROM mail_submission WHERE account = $loaded.account.id AND modseq > 0 AND destroyed_at IS NONE LIMIT 10001);
    IF array::len($rows) > 10000 { RETURN fn::error_result("MAIL_SEARCH_LIMIT", $p.language, { limit: 10000 }); };
    RETURN fn::result_ok({
        submissions: array::map($rows, |$r| { id: $r.id, email_id: $r.email_id, thread: $r.thread, sender_identity: $r.sender_identity, send_at: $r.send_at, undo: $r.undo }),
        state: fn::mail_jmap_type_state($loaded.account, "submission").state
    });
} COMMENT "EmailSubmission/query (RFC 8621 §7.3) : critères et clés de tri de tous les envois JMAP d'un compte ({ account }) : { submissions : [{ id (clé), email_id, thread, sender_identity, send_at, undo }], state } ; au-delà de 10 000 envois : MAIL_SEARCH_LIMIT. Droit : titulaire du compte, compte de service";

DEFINE FUNCTION OVERWRITE fn::mail_jmap_submission_delete($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        account: { checks: [|$v: any| fn::validation_record($v, "mail_account")], required: true },
        if_state: { checks: [|$v: any| fn::validation_integer($v, 0, NONE)] },
        submission: { checks: [|$v: any| fn::validation_record($v, "mail_submission")], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    IF !fn::mail_can({ action: "worker" }) { RETURN fn::error_result("MAIL_PERMISSION_DENIED", $p.language, {}); };
    LET $opened = fn::mail_jmap_write_open($p.account, $p.if_state, "submission");
    IF $opened.code IS NOT NONE { RETURN fn::error_result($opened.code, $p.language, {}); };
    IF fn::mail_jmap_submission_find($p.account, $p.submission) IS NONE { RETURN fn::error_result("MAIL_SUBMISSION_NOT_FOUND", $p.language, { submission: <string> $p.submission }); };
    LET $updated = (UPDATE ONLY $p.submission SET destroyed_at = time::now());
    IF $updated == NONE { RETURN fn::error_result("MAIL_WRITE_FORBIDDEN", $p.language, { table: "mail_submission" }); };
    RETURN fn::result_ok({ destroyed: true, old_state: $opened.state, new_state: fn::mail_jmap_type_state({ id: $p.account }, "submission").state });
} COMMENT "EmailSubmission/set destroy : retire un envoi de l'historique JMAP ({ account, if_state (ifInState), submission }) sans rien changer à sa remise (RFC 8621 §7) : { destroyed, old_state, new_state } ; MAIL_SUBMISSION_NOT_FOUND, MAIL_STATE_MISMATCH. Droit : compte de service, session système";
