-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- FONCTIONS : réponse d'absence d'un compte (RFC 8621 §8)
-- MODULE    : lyxal_mail
-- ============================================================================
-- Aucune de ces fonctions ne lit ni n'écrit mail_sieve_script. Appelées au nom du titulaire, ou par
-- la session système de l'hôte après un contrôle du titulaire (preuve AccountGrant).

-- ----------------------------------------------------------------------------
-- Internes
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_vacation_key($account: record<mail_account>) -> record<mail_vacation> {
    RETURN type::record("mail_vacation", record::id($account));
} COMMENT "Interne : fiche de la réponse d'absence du compte $account (clé du compte)";

DEFINE FUNCTION OVERWRITE fn::mail_vacation_view($row: any) -> object {
    RETURN {
        enabled: $row.enabled ?? false, from_date: $row.from_date, to_date: $row.to_date,
        subject: $row.subject, text_body: $row.text_body, html_body: $row.html_body
    };
} COMMENT "Interne : réponse d'absence rendue à l'appelant ($row : fiche, NONE si rien n'a été réglé) : { enabled, from_date, to_date, subject, text_body, html_body }";

DEFINE FUNCTION OVERWRITE fn::mail_vacation_due($row: any, $now: datetime) -> bool {
    RETURN $row IS NOT NONE AND $row.enabled = true AND ($row.from_date IS NONE OR $row.from_date <= $now) AND ($row.to_date IS NONE OR $now < $row.to_date);
} COMMENT "Interne : vrai si l'absence $row est en service à l'instant $now : début inclus, fin exclue, une borne absente ne limite rien. La seule écriture de cette condition";

DEFINE FUNCTION OVERWRITE fn::mail_vacation_current($account: record<mail_account>) -> bool {
    RETURN fn::mail_vacation_due((SELECT enabled, from_date, to_date FROM ONLY fn::mail_vacation_key($account)), time::now());
} COMMENT "Interne : vrai si l'absence du compte $account est en cours à l'heure du serveur (UTC)";

DEFINE FUNCTION OVERWRITE fn::mail_vacation_episode($previous: any, $enabled: bool) -> int {
    RETURN ($previous.episode ?? 0) + (IF $enabled AND $previous.enabled != true { 1 } ELSE { 0 });
} COMMENT "Interne : numéro de l'absence après une écriture ($previous : fiche d'avant, NONE sans ; $enabled : mise en service) : +1 à chaque remise en service";

DEFINE FUNCTION OVERWRITE fn::mail_vacation_refusal($previous: any, $next: any) -> option<string> {
    LET $holder = (SELECT state FROM ONLY $next.account);
    RETURN IF $holder == NONE OR $next.id != fn::mail_vacation_key($next.account)
        OR $next.episode != fn::mail_vacation_episode($previous, $next.enabled) { "MAIL_WRITE_FORBIDDEN" }
        ELSE IF $holder.state = "active" { NONE }
        ELSE IF $holder.state = "deleting" { "MAIL_ACCOUNT_DELETING" } ELSE { "MAIL_ACCOUNT_DISABLED" };
} COMMENT "Interne : garde de mail_vacation ($previous, $next) : fiche à la clé de son compte, numéro de l'absence exact (sinon MAIL_WRITE_FORBIDDEN), compte actif (MAIL_ACCOUNT_DISABLED, MAIL_ACCOUNT_DELETING) ; NONE si l'écriture est permise";

DEFINE FUNCTION OVERWRITE fn::mail_text_size_check($text: any, $max: int) -> object {
    LET $string = fn::validation_max_length($text, $max);
    RETURN IF !$string.valid { $string } ELSE { object::extend(fn::validation_bytes(<bytes> $text, 0, $max), { value: $text }) };
} COMMENT "Interne : contrôle par lyxal_core d'un texte de $max octets au plus en UTF-8 ; la valeur rendue est le texte";

-- ----------------------------------------------------------------------------
-- fn::mail_vacation_get, fn::mail_vacation_set
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_vacation_get($params: object) {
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
    RETURN fn::result_ok({
        vacation: fn::mail_vacation_view((SELECT * FROM ONLY fn::mail_vacation_key($loaded.account.id))),
        state: fn::mail_jmap_type_state($loaded.account, "vacation").state
    });
} COMMENT "VacationResponse/get (RFC 8621 §8.1) : réponse d'absence d'un compte ({ account (absent : celui de la session) }) : { vacation : { enabled, from_date, to_date, subject, text_body, html_body } (hors service et vide si rien n'a été réglé), state }. Droit : titulaire du compte, compte de service ; jamais l'administrateur";

DEFINE FUNCTION OVERWRITE fn::mail_vacation_set($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        account: { checks: [|$v: any| fn::validation_record($v, "mail_account")], required: true },
        if_state: { checks: [|$v: any| fn::validation_integer($v, 0, NONE)] },
        enabled: { checks: [|$v: any| fn::validation_boolean($v)], required: true },
        from_date: { checks: [|$v: any| fn::validation_datetime($v, NONE, NONE)] },
        to_date: { checks: [|$v: any| fn::validation_datetime($v, NONE, NONE)] },
        subject: { checks: [|$v: any| fn::validation_max_length($v, 255), |$v: any| fn::validation_regex($v, "^[^\\p{Cc}\\x{2028}\\x{2029}]*$")] },
        text_body: { checks: [|$v: any| fn::mail_text_size_check($v, 32768)] },
        html_body: { checks: [|$v: any| fn::mail_text_size_check($v, 65536)] },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    IF $p.from_date IS NOT NONE AND $p.to_date IS NOT NONE AND $p.from_date >= $p.to_date {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", $p.language, { fields: { to_date: ["from_before_to"] } });
    };
    LET $opened = fn::mail_jmap_write_open($p.account, $p.if_state, "vacation");
    IF $opened.code IS NOT NONE { RETURN fn::error_result($opened.code, $p.language, {}); };
    LET $episode = fn::mail_vacation_episode((SELECT enabled, episode FROM ONLY fn::mail_vacation_key($p.account)), $p.enabled);
    LET $written = (UPSERT ONLY fn::mail_vacation_key($p.account) SET account = $p.account, enabled = $p.enabled, from_date = $p.from_date, to_date = $p.to_date,
        subject = $p.subject, text_body = $p.text_body, html_body = $p.html_body,
        episode = $episode);
    IF $written == NONE { RETURN fn::error_result("MAIL_WRITE_FORBIDDEN", $p.language, { table: "mail_vacation" }); };
    RETURN fn::result_ok({ old_state: $opened.state, new_state: fn::mail_jmap_type_state({ id: $p.account }, "vacation").state });
} COMMENT "VacationResponse/set (RFC 8621 §8.2) : écrit la réponse d'absence entière d'un compte ({ account, if_state (ifInState), enabled, from_date (début inclus), to_date (fin exclue, après le début), subject (255 caractères, une ligne), text_body (32 Kio), html_body (64 Kio) }) ; un champ absent est vidé : { old_state, new_state } ; MAIL_STATE_MISMATCH, MAIL_ACCOUNT_DISABLED. Ne lit ni n'écrit aucun script Sieve. Droit : titulaire du compte, session système";

-- ----------------------------------------------------------------------------
-- fn::mail_vacation_prepare
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_vacation_prepare($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        account: { checks: [|$v: any| fn::validation_record($v, "mail_account")], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    IF !fn::mail_can({ action: "worker" }) { RETURN fn::error_result("MAIL_PERMISSION_DENIED", $p.language, {}); };
    LET $row = (SELECT enabled, from_date, to_date, episode, subject, text_body, html_body FROM ONLY fn::mail_vacation_key($p.account));
    IF !fn::mail_vacation_due($row, time::now()) { RETURN fn::result_ok({ vacation: NONE, addresses: [], separator: NONE, quiet: [] }); };
    RETURN fn::result_ok(object::extend(fn::mail_account_addresses($p.account), {
        vacation: $row.{ episode, subject, text_body, html_body },
        quiet: (SELECT id, path, role FROM mail_mailbox WHERE account = $p.account AND role IN ["junk", "trash"])
    }));
} COMMENT "Réponse d'absence à exécuter par la remise ({ account }) : { vacation : { episode, subject, text_body, html_body } (NONE : hors service ou hors de ses dates depuis la résolution), addresses (adresse principale, autres adresses actives, puis alias actifs du compte), separator (séparateur de sous-adresse), quiet : [{ id, path, role }] (dossiers « Junk » et « Corbeille » : aucun message rangé là ne reçoit de réponse) }. Droit : session système, compte de service";
