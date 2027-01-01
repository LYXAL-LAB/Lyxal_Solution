-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- FONCTIONS : identités d'envoi (RFC 8621 §6) et états JMAP des identités et des envois
-- MODULE    : lyxal_mail
-- ============================================================================
-- Appelées au nom du titulaire, ou par la session système de l'hôte après un contrôle du titulaire
-- (preuve AccountGrant) : chaque lecture et chaque écriture filtre donc par le compte ici.

-- ----------------------------------------------------------------------------
-- États (internes)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_object_state_key($account: record<mail_account>) -> record<mail_object_state> {
    RETURN type::record("mail_object_state", record::id($account));
} COMMENT "Interne : fiche des états JMAP du compte $account autres que ceux de ses messages (clé du compte)";

DEFINE FUNCTION OVERWRITE fn::mail_object_state_next($account: record<mail_account>, $kind: string) -> int {
    LET $id = fn::mail_object_state_key($account);
    RETURN IF $kind = "identity" {
        (UPSERT ONLY $id SET account = $account, identity += 1).identity
    } ELSE IF $kind = "submission" {
        (UPSERT ONLY $id SET account = $account, submission += 1).submission
    } ELSE IF $kind = "vacation" {
        (UPSERT ONLY $id SET account = $account, vacation += 1).vacation
    } ELSE {
        (UPSERT ONLY $id SET account = $account, sieve += 1).sieve
    };
} COMMENT "Interne : avance et rend le numéro de modification du type $kind (identity, submission, vacation, sieve) du compte $account, dans la transaction du changement";

DEFINE FUNCTION OVERWRITE fn::mail_jmap_type_state($account: object, $type: string) -> object {
    IF $type NOTINSIDE ["identity", "submission", "vacation", "sieve"] { RETURN { state: $account.states[$type], floor: $account.changes_floor }; };
    LET $row = (SELECT * FROM ONLY fn::mail_object_state_key($account.id));
    RETURN { state: $row[$type] ?? 0, floor: $row[string::concat($type, "_floor")] ?? 0 };
} COMMENT "Interne : { state, floor } du type JMAP $type d'un compte ($account : { id, states, changes_floor }) : mailbox, email et thread sur le compte ; identity, submission, vacation et sieve sur mail_object_state (0 si rien n'a été écrit)";

-- ----------------------------------------------------------------------------
-- fn::mail_identity_sync (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_identity_sync($previous: any, $next: any) -> none {
    -- Comptes qui envoient sous cette adresse, avant et après l'écriture
    LET $holders = |$row: any| IF $row IS NONE OR $row.state != "active" { [] }
        ELSE IF $row.kind = "account" { array::filter([$row.account], |$a| $a IS NOT NONE) }
        ELSE IF $row.kind = "alias" { $row.senders } ELSE { [] };
    LET $had = $holders($previous);
    LET $has = $holders($next);
    IF $had = $has { RETURN NONE; };
    LET $address = ($next ?? $previous).address;
    LET $parts = string::split($address, "@");
    LET $separator = (SELECT VALUE subaddress_separator FROM ONLY ($next ?? $previous).domain);
    -- Droit perdu : toutes les identités de l'adresse et de ses sous-adresses, celles de la personne comprises
    FOR $account IN array::complement($had, $has) {
        LET $lost = array::filter((SELECT id, address FROM mail_identity WHERE account = $account AND modseq > 0 AND destroyed_at IS NONE), |$i| $i.address = $address
            OR ($separator IS NOT NONE AND string::concat(string::split(string::split($i.address, "@")[0], $separator)[0], "@", string::split($i.address, "@")[1]) = $address));
        FOR $identity IN $lost.id { UPDATE $identity SET destroyed_at = time::now(), modseq = fn::mail_object_state_next($account, "identity"); };
    };
    FOR $account IN array::complement($has, $had) {
        LET $holder = (SELECT tenant, identity FROM ONLY $account);
        fn::mail_identity_write($account, $holder, { address: $address, automatic: true });
    };
    RETURN NONE;
} COMMENT "Interne : effet d'une écriture d'adresse ($previous, $next) sur les identités : identité automatique créée pour chaque compte qui gagne le droit d'envoyer sous l'adresse (adresse active du compte, senders d'un alias actif), identités de cette adresse et de ses sous-adresses marquées détruites pour chaque compte qui le perd. Appelée par fn::mail_counters_apply : une lecture d'identités n'écrit jamais";

DEFINE FUNCTION OVERWRITE fn::mail_identity_write($account: record<mail_account>, $holder: object, $fields: object) -> option<object> {
    LET $modseq = fn::mail_object_state_next($account, "identity");
    RETURN (CREATE ONLY type::record("mail_identity", string::concat("i", string::replace(<string> rand::uuid::v7(), "-", ""))) CONTENT object::extend($fields, {
        tenant: $holder.tenant, account: $account, owner: $holder.identity, modseq: $modseq, create_modseq: $modseq
    }));
} COMMENT "Interne : crée une identité du compte $account ($holder : { tenant, identity } du compte ; $fields : adresse, réglages, automatic) au numéro suivant du compte";

DEFINE FUNCTION OVERWRITE fn::mail_identity_find($account: record<mail_account>, $identity: string) -> option<object> {
    LET $row = (SELECT * FROM ONLY type::record("mail_identity", $identity));
    RETURN IF $row != NONE AND $row.account = $account AND $row.destroyed_at IS NONE { $row } ELSE { NONE };
} COMMENT "Interne : identité vivante de clé $identity du compte $account ; NONE si elle est inconnue, d'un autre compte ou détruite";

DEFINE FUNCTION OVERWRITE fn::mail_identity_view($row: object) -> object {
    RETURN {
        id: <string> record::id($row.id), address: $row.address, name: $row.name, reply_to: $row.reply_to, bcc: $row.bcc,
        text_signature: $row.text_signature, html_signature: $row.html_signature, automatic: $row.automatic
    };
} COMMENT "Interne : identité rendue à l'appelant : { id (clé), address, name, reply_to, bcc, text_signature, html_signature, automatic }";

DEFINE FUNCTION OVERWRITE fn::mail_identity_address_check($entry: any) -> object {
    RETURN fn::validation_fields_execute($entry, {
        name: { checks: [|$v: any| fn::validation_optional_string($v, 0, 255)] },
        email: { checks: [|$v: any| fn::validation_email($v, 254)], required: true }
    }, "reject");
} COMMENT "Interne : contrôle d'une adresse proposée par une identité ({ name, email }) par lyxal_core";

-- ----------------------------------------------------------------------------
-- fn::mail_identity_list, fn::mail_identity_changes
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_identity_list($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        account: { checks: [|$v: any| fn::validation_record($v, "mail_account")] },
        identities: { checks: [|$v: any| fn::validation_array_of_strings($v, false, 1, 64), |$v: any| fn::validation_array_length($v, 1, 500)] },
        max_bytes: { checks: [|$v: any| fn::validation_integer($v, 0, NONE)], default: 16777216 },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    LET $loaded = fn::mail_changes_account($p.account);
    IF $loaded.code IS NOT NONE { RETURN fn::error_result($loaded.code, $p.language, {}); };
    LET $state = fn::mail_jmap_type_state($loaded.account, "identity").state;
    LET $rows = IF $p.identities IS NONE {
        (SELECT * FROM mail_identity WHERE account = $loaded.account.id AND modseq > 0 AND destroyed_at IS NONE)
    } ELSE {
        array::filter(array::map(array::distinct($p.identities), |$id| fn::mail_identity_find($loaded.account.id, $id)), |$row| $row IS NOT NONE)
    };
    LET $found = array::map(array::sort($rows.id), |$id| fn::mail_identity_view(array::find($rows, |$row| $row.id = $id)));
    -- Ce que pèse une identité : ses signatures, et une place fixe pour elle et pour chaque adresse
    LET $bytes = math::sum(array::map($found, |$i| 1024 + bytes::len(<bytes> $i.text_signature) + bytes::len(<bytes> $i.html_signature) + 1024 * (array::len($i.reply_to) + array::len($i.bcc))));
    LET $more = $bytes > $p.max_bytes;
    RETURN fn::result_ok({ identities: IF $more { [] } ELSE { $found }, missing: array::complement(array::distinct($p.identities ?? []), $found.id), bytes: $bytes, more: $more, state: $state });
} COMMENT "Identity/get (RFC 8621 §6.1) : identités d'un compte ({ account (absent : celui de la session), identities (1 à 500 clés ; absent : toutes), max_bytes (16 Mio par défaut) }) : { identities : [{ id, address, name, reply_to, bcc, text_signature, html_signature, automatic }] dans l'ordre de leur création, missing (clés inconnues, d'un autre compte ou détruites), bytes (signatures, 1 Kio par identité et par adresse), more (vrai au-delà de max_bytes : aucune identité rendue), state }. Droit : titulaire du compte, compte de service";

DEFINE FUNCTION OVERWRITE fn::mail_identity_changes($params: object) {
    LET $opened = fn::mail_changes_open($params, "identity");
    IF $opened.error IS NOT NONE { RETURN $opened.error; };
    LET $probe = $opened.limit + 1;
    LET $rows = (SELECT record::id(id) AS id, modseq, create_modseq, destroyed_at FROM mail_identity WHERE account = $opened.account AND modseq > $opened.since ORDER BY modseq LIMIT $probe);
    RETURN fn::mail_sending_changes($rows, $opened, $probe);
} COMMENT "Identity/changes (RFC 8621 §6.2) : identités d'un compte changées depuis un état (mêmes paramètres et même réponse que fn::mail_email_changes, clés de mail_identity). Droit : titulaire du compte, compte de service";

DEFINE FUNCTION OVERWRITE fn::mail_sending_changes($rows: array, $opened: object, $probe: int) -> any {
    -- Créé et détruit depuis l'état demandé : le client ne l'a jamais vu
    LET $entries = array::map(array::filter($rows, |$r| $r.destroyed_at IS NONE OR $r.create_modseq <= $opened.base), |$r| {
        { id: $r.id, modseq: $r.modseq, kind: IF $r.destroyed_at IS NOT NONE { "destroyed" } ELSE IF $r.create_modseq > $opened.base { "created" } ELSE { "updated" } }
    });
    LET $bound = IF array::len($rows) < $probe { NONE } ELSE { array::last($rows).modseq };
    LET $page = fn::mail_changes_page($entries, object::extend($opened, { bounds: [$bound] }));
    IF $page == NONE { RETURN fn::error_result("MAIL_CHANGES_UNAVAILABLE", $opened.language, { reason: "limit", limit: $opened.limit }); };
    RETURN fn::result_ok($page);
} COMMENT "Interne : page de changements d'identités ou d'envois ($rows : [{ id, modseq, create_modseq, destroyed_at }] triées par numéro, $probe au plus ; $opened : fn::mail_changes_open)";

-- ----------------------------------------------------------------------------
-- fn::mail_identity_create, fn::mail_identity_update, fn::mail_identity_delete
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_identity_fields() -> object {
    RETURN {
        name: { checks: [|$v: any| fn::validation_max_length($v, 255)] },
        reply_to: { checks: [|$v: any| fn::validation_array_length($v, 0, 50), |$v: any| array::map($v, |$a: any| fn::mail_identity_address_check($a))] },
        bcc: { checks: [|$v: any| fn::validation_array_length($v, 0, 50), |$v: any| array::map($v, |$a: any| fn::mail_identity_address_check($a))] },
        text_signature: { checks: [|$v: any| fn::validation_max_length($v, 65536)] },
        html_signature: { checks: [|$v: any| fn::validation_max_length($v, 65536)] }
    };
} COMMENT "Interne : règles des réglages d'une identité, communes à sa création et à sa modification";

DEFINE FUNCTION OVERWRITE fn::mail_identity_create($params: object) {
    LET $report = fn::validation_fields_execute($params, object::extend(fn::mail_identity_fields(), {
        account: { checks: [|$v: any| fn::validation_record($v, "mail_account")], required: true },
        if_state: { checks: [|$v: any| fn::validation_integer($v, 0, NONE)] },
        address: { checks: [|$v: any| fn::validation_email($v, 254)], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }), "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    IF !fn::mail_can({ action: "worker" }) { RETURN fn::error_result("MAIL_PERMISSION_DENIED", $p.language, {}); };
    LET $opened = fn::mail_jmap_write_open($p.account, $p.if_state, "identity");
    IF $opened.code IS NOT NONE { RETURN fn::error_result($opened.code, $p.language, {}); };
    LET $holder = (SELECT tenant, identity FROM ONLY $p.account);
    LET $address = fn::sanitize_lowercase(fn::sanitize_trim($p.address));
    IF !fn::mail_sender_allowed($holder.tenant, $p.account, [$address])[0] { RETURN fn::error_result("MAIL_SENDER_FORBIDDEN", $p.language, { refused: [0] }); };
    IF array::len(SELECT VALUE id FROM mail_identity WHERE account = $p.account AND modseq > 0 AND destroyed_at IS NONE AND !automatic LIMIT 50) >= 50 {
        RETURN fn::error_result("MAIL_IDENTITY_LIMIT_REACHED", $p.language, { limit: 50 });
    };
    LET $created = fn::mail_identity_write($p.account, $holder, {
        address: $address, name: $p.name ?? "", reply_to: $p.reply_to ?? [], bcc: $p.bcc ?? [], text_signature: $p.text_signature ?? "", html_signature: $p.html_signature ?? ""
    });
    IF $created == NONE { RETURN fn::error_result("MAIL_WRITE_FORBIDDEN", $p.language, { table: "mail_identity" }); };
    RETURN fn::result_ok({ identity: fn::mail_identity_view($created), old_state: $opened.state, new_state: $created.modseq });
} COMMENT "Identity/set create : ajoute une identité ({ account, if_state (ifInState), address (une adresse permise du compte, sous-adresse comprise), name (255), reply_to, bcc (0 à 50 × { name, email }), text_signature, html_signature (65 536 caractères) }) : { identity, old_state, new_state } ; MAIL_SENDER_FORBIDDEN, MAIL_IDENTITY_LIMIT_REACHED (50 identités ajoutées par compte), MAIL_STATE_MISMATCH. Droit : compte de service, session système";

DEFINE FUNCTION OVERWRITE fn::mail_identity_update($params: object) {
    LET $report = fn::validation_fields_execute($params, object::extend(fn::mail_identity_fields(), {
        account: { checks: [|$v: any| fn::validation_record($v, "mail_account")], required: true },
        if_state: { checks: [|$v: any| fn::validation_integer($v, 0, NONE)] },
        identity: { checks: [|$v: any| fn::validation_required_string($v, 1, 64)], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }), "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    IF !fn::mail_can({ action: "worker" }) { RETURN fn::error_result("MAIL_PERMISSION_DENIED", $p.language, {}); };
    LET $opened = fn::mail_jmap_write_open($p.account, $p.if_state, "identity");
    IF $opened.code IS NOT NONE { RETURN fn::error_result($opened.code, $p.language, {}); };
    LET $row = fn::mail_identity_find($p.account, $p.identity);
    IF $row IS NONE { RETURN fn::error_result("MAIL_IDENTITY_NOT_FOUND", $p.language, { identity: $p.identity }); };
    LET $modseq = fn::mail_object_state_next($p.account, "identity");
    LET $updated = (UPDATE ONLY $row.id SET modseq = $modseq, name = $p.name ?? name, reply_to = $p.reply_to ?? reply_to, bcc = $p.bcc ?? bcc,
        text_signature = $p.text_signature ?? text_signature, html_signature = $p.html_signature ?? html_signature);
    IF $updated == NONE { THROW "MAIL_WRITE_FORBIDDEN"; };
    RETURN fn::result_ok({ identity: fn::mail_identity_view($updated), old_state: $opened.state, new_state: $modseq });
} COMMENT "Identity/set update : change les réglages donnés d'une identité ({ account, if_state, identity (clé), name, reply_to, bcc ([] : aucune), text_signature, html_signature }) ; un champ absent est gardé, l'adresse est fixe : { identity, old_state, new_state } ; MAIL_IDENTITY_NOT_FOUND, MAIL_STATE_MISMATCH. Droit : compte de service, session système";

DEFINE FUNCTION OVERWRITE fn::mail_identity_delete($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        account: { checks: [|$v: any| fn::validation_record($v, "mail_account")], required: true },
        if_state: { checks: [|$v: any| fn::validation_integer($v, 0, NONE)] },
        identity: { checks: [|$v: any| fn::validation_required_string($v, 1, 64)], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    IF !fn::mail_can({ action: "worker" }) { RETURN fn::error_result("MAIL_PERMISSION_DENIED", $p.language, {}); };
    LET $opened = fn::mail_jmap_write_open($p.account, $p.if_state, "identity");
    IF $opened.code IS NOT NONE { RETURN fn::error_result($opened.code, $p.language, {}); };
    LET $row = fn::mail_identity_find($p.account, $p.identity);
    IF $row IS NONE { RETURN fn::error_result("MAIL_IDENTITY_NOT_FOUND", $p.language, { identity: $p.identity }); };
    IF $row.automatic { RETURN fn::error_result("MAIL_IDENTITY_PROTECTED", $p.language, { identity: $p.identity }); };
    LET $modseq = fn::mail_object_state_next($p.account, "identity");
    LET $updated = (UPDATE ONLY $row.id SET modseq = $modseq, destroyed_at = time::now());
    IF $updated == NONE { THROW "MAIL_WRITE_FORBIDDEN"; };
    RETURN fn::result_ok({ destroyed: true, old_state: $opened.state, new_state: $modseq });
} COMMENT "Identity/set destroy : retire une identité ajoutée par la personne ({ account, if_state, identity (clé) }) ; une identité automatique reste (MAIL_IDENTITY_PROTECTED) ; un envoi différé sous une identité retirée est refusé à son départ : { destroyed, old_state, new_state } ; MAIL_IDENTITY_NOT_FOUND, MAIL_STATE_MISMATCH. Droit : compte de service, session système";
