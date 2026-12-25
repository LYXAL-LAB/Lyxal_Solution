-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- FONCTIONS : quarantaine (messages retenus hors des boîtes, lot 11)
-- MODULE    : lyxal_mail
-- ============================================================================
-- Plan du lot 11, §4.8. La remise retient un message (fn::mail_quarantine_put, appelée par
-- fn::mail_delivery_commit sous le compte de service) ; son titulaire le liste, le libère
-- (inscription dans la boîte de réception, par le chemin d'une remise) ou le retire ;
-- l'administrateur ne lit que des nombres. Gardes et compteurs dans mail_spam_guard.surql, purge
-- des fiches échues dans mail_spam_worker.surql.

-- ----------------------------------------------------------------------------
-- Aides internes
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_quarantine_key_text($account: record<mail_account>, $received_at: datetime) -> string {
    RETURN string::concat(<string> record::id($account), "_", <string> (9999999999999999 - time::micros($received_at)), "_");
} COMMENT "Interne : début de l'identifiant d'une fiche de quarantaine (<clé du compte>_<16 chiffres, plus petits pour un message plus récent>_), suivi d'un UUID v7 sans tirets (identifiant écrit sans guillemets, tel que fn::validation_record le lit) : une plage d'identifiants lit les fiches d'un compte de la plus récente à la plus ancienne et s'arrête à la limite, sans tri";

DEFINE FUNCTION OVERWRITE fn::mail_quarantine_held($message: object) -> bool {
    LET $row = (SELECT account, received_at, released_at, expires_at, entry FROM ONLY mail_quarantine WHERE content = $message.content LIMIT 1);
    RETURN $row IS NOT NONE AND $row.account = $message.account AND $row.released_at IS NONE AND $row.expires_at > time::now()
        AND $row.received_at = $message.received_at AND $row.entry.reception = $message.reception AND $row.entry.message_id = $message.message_id
        AND $row.entry.envelope = $message.envelope
        AND array::len((SELECT VALUE messages FROM ONLY type::record("mail_search_doc", record::id($message.content))) ?? []) = 0;
} COMMENT "Interne : vrai si le message à inscrire ($message) est celui que retient une fiche de quarantaine de son compte (même contenu, non libérée, non échue, mêmes date, enveloppe et résultats de réception) et si aucun message ne lit déjà ce contenu : seule inscription d'origine delivery permise à un titulaire (garde de mail_message)";

DEFINE FUNCTION OVERWRITE fn::mail_quarantine_put($account: record<mail_account>, $tenant: record<auth_organization>, $content: object, $item: object, $reason: string, $retention_days: int) -> record<mail_quarantine> {
    LET $from = $item.envelope.from[0];
    LET $sender = IF $from.name IS NONE OR $from.address IS NONE { $from.address ?? $from.name } ELSE { string::concat($from.name, " <", $from.address, ">") };
    LET $subject = $item.envelope.subject;
    LET $created = (CREATE ONLY type::record("mail_quarantine", string::concat(fn::mail_quarantine_key_text($account, $item.received_at), string::replace(<string> rand::uuid::v7(), "-", ""))) CONTENT {
        tenant: $tenant, account: $account, content: $content.id, size: $content.size, score: <float> $item.reception.spam.score, reason: $reason,
        envelope: { date: $item.envelope.date, from: IF $sender IS NONE { NONE } ELSE { string::slice($sender, 0, 998) }, subject: IF $subject IS NONE { NONE } ELSE { string::slice($subject, 0, 16384) } },
        -- Ce que l'inscription d'une remise écrit, gardé tel quel : rien n'est relu ni recalculé à la libération
        entry: object::remove($item, ["content", "object", "targets", "sieve", "learn", "delivery_key", "received_at"]),
        received_at: $item.received_at, expires_at: time::max([$item.received_at, time::now()]) + duration::from_days($retention_days)
    });
    IF $created == NONE { THROW "MAIL_WRITE_FORBIDDEN"; };
    RETURN $created.id;
} COMMENT "Interne : retient un message remis à un compte ($content : contenu stocké { id, size } ; $item : élément validé de fn::mail_delivery_commit ; $reason : score, attachment ou dmarc ; $retention_days) hors de ses dossiers ; identifiant de la fiche ; écriture filtrée : THROW MAIL_WRITE_FORBIDDEN (tout le lot est annulé)";

DEFINE FUNCTION OVERWRITE fn::mail_quarantine_load($id: record<mail_quarantine>) -> object {
    LET $row = (SELECT id, tenant, account, content, size, entry, received_at, expires_at, released_at FROM ONLY $id);
    -- Absente, échue ou d'un autre : même réponse, rien n'est révélé
    IF $row == NONE OR $row.expires_at <= time::now() OR !fn::mail_can({ action: "mailbox", tenant: $row.tenant, account: $row.account }) { RETURN { code: "MAIL_QUARANTINE_NOT_FOUND" }; };
    IF $row.released_at IS NOT NONE { RETURN { code: "MAIL_QUARANTINE_RELEASED" }; };
    LET $owner = (SELECT tenant, identity, state FROM ONLY $row.account);
    IF $owner.state != "active" { RETURN { code: IF $owner.state = "deleting" { "MAIL_ACCOUNT_DELETING" } ELSE { "MAIL_ACCOUNT_DISABLED" } }; };
    RETURN { code: NONE, row: $row, owner: $owner };
} COMMENT "Interne : fiche de quarantaine que l'appelant peut libérer ou retirer : { code: NONE, row, owner : { tenant, identity, state } } ; sinon { code } : MAIL_QUARANTINE_NOT_FOUND (absente, échue, ou d'un autre compte), MAIL_QUARANTINE_RELEASED, MAIL_ACCOUNT_DISABLED, MAIL_ACCOUNT_DELETING";

-- ----------------------------------------------------------------------------
-- fn::mail_quarantine_list
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_quarantine_list($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        account: { checks: [|$v: any| fn::validation_record($v, "mail_account")] },
        cursor: { checks: [|$v: any| fn::validation_record($v, "mail_quarantine")] },
        limit: { checks: [|$v: any| fn::validation_integer($v, 1, 100)], default: 50 },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    LET $scope = fn::mail_spam_sender_scope($p.account, NONE);
    IF $scope.code IS NOT NONE { RETURN fn::error_result($scope.code, $p.language, $scope.details ?? {}); };
    LET $prefix = string::concat(<string> record::id($scope.account), "_");
    -- Un curseur est une fiche du même compte : la plage ne sort jamais de ce compte
    LET $start = IF $p.cursor IS NONE { $prefix } ELSE { <string> record::id($p.cursor) };
    IF !fn::validation_starts_with($start, [$prefix], true, false).valid { RETURN fn::error_result("MAIL_INVALID_PARAMETERS", $p.language, { fields: { cursor: ["account"] } }); };
    LET $now = time::now();
    LET $rows = (SELECT id, received_at, expires_at, score, reason, size, envelope FROM type::record("mail_quarantine", $start>..=string::concat($prefix, "~"))
        WHERE released_at IS NONE AND expires_at > $now LIMIT $p.limit + 1);
    LET $items = array::slice($rows, 0, $p.limit);
    RETURN fn::result_ok({
        items: array::map($items, |$r| { quarantine: $r.id, received_at: $r.received_at, expires_at: $r.expires_at, score: $r.score, reason: $r.reason, size: $r.size, envelope: $r.envelope }),
        cursor: IF array::len($rows) > $p.limit { array::last($items).id } ELSE { NONE }
    });
} COMMENT "Messages retenus en quarantaine d'un compte ({ account (absent : compte de la session), cursor (dernière fiche de la page précédente), limit (50 ; 100 au plus) }), ni libérés ni échus, du plus récent au plus ancien : { items : [{ quarantine, received_at, expires_at, score, reason (score, attachment, dmarc), size, envelope : { date, from, subject } }], cursor (NONE à la fin) }. Droit : titulaire du compte seul (l'administrateur ne voit que fn::mail_quarantine_summary)";

-- ----------------------------------------------------------------------------
-- fn::mail_quarantine_release
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_quarantine_release($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        quarantine: { checks: [|$v: any| fn::validation_record($v, "mail_quarantine")], required: true },
        learn: { checks: [|$v: any| fn::validation_boolean($v)], default: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    LET $loaded = fn::mail_quarantine_load($p.quarantine);
    IF $loaded.code IS NOT NONE { RETURN fn::error_result($loaded.code, $p.language, {}); };
    LET $row = $loaded.row;
    LET $content = (SELECT id, protection, size, state FROM ONLY $row.content);
    IF $content.state != "stored" { RETURN fn::error_result("MAIL_CONTENT_UNAVAILABLE", $p.language, {}); };
    LET $inbox = (SELECT id, uid_next FROM ONLY mail_mailbox WHERE account = $row.account AND role = "inbox" LIMIT 1);
    IF $inbox == NONE { RETURN fn::error_result("MAIL_MAILBOX_NOT_FOUND", $p.language, {}); };
    IF $inbox.uid_next > 4294967295 { RETURN fn::error_result("MAIL_MAILBOX_UID_EXHAUSTED", $p.language, {}); };
    -- Même inscription qu'une remise, puis fiche close : une transaction, un seul message même si
    -- deux libérations se croisent (elles écrivent la même fiche). Quota : la place est déjà comptée
    LET $item = object::extend($row.entry, { received_at: $row.received_at });
    LET $thread = fn::mail_thread_assign({ account: $row.account, message_id: $item.message_id, in_reply_to: $item.in_reply_to, references: $item.references, base_subject: $item.base_subject, is_report: $item.is_report });
    LET $made = fn::mail_delivery_inscribe($row.account, $loaded.owner, $content, $item,
        { mailbox: $inbox.id, seen: false, answered: false, flagged: false, deleted: false, draft: false, keywords: [] }, $thread, <string> rand::uuid::v7());
    LET $closed = (UPDATE ONLY $row.id SET released_at = time::now(), entry = NONE RETURN VALUE id);
    IF $closed IS NONE { THROW "MAIL_WRITE_FORBIDDEN"; };
    IF $p.learn {
        fn::mail_spam_learn({ id: $row.account, tenant: $row.tenant }, fn::mail_settings_effective({ tenant: $row.tenant }), [{ content: $row.content, label: "ham", source: "release" }]);
    };
    RETURN fn::result_ok({ message: $made.message, uid: $made.uid, mailbox: $made.mailbox });
} COMMENT "Libère un message retenu ({ quarantine, learn (true : échantillon sain, si l'organisation apprend) }) : inscrit dans la boîte de réception comme une remise (non lu, date de réception d'origine, événement mail.message.received), une seule fois, sans nouveau contrôle de quota (sa place est déjà comptée) ; { message, uid, mailbox } ; MAIL_QUARANTINE_NOT_FOUND (absente, échue ou d'un autre compte), MAIL_QUARANTINE_RELEASED (déjà libérée), MAIL_ACCOUNT_DISABLED ou _DELETING. Droit : titulaire du compte";

-- ----------------------------------------------------------------------------
-- fn::mail_quarantine_delete
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_quarantine_delete($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        quarantine: { checks: [|$v: any| fn::validation_record($v, "mail_quarantine")], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    LET $loaded = fn::mail_quarantine_load($p.quarantine);
    IF $loaded.code IS NOT NONE { RETURN fn::error_result($loaded.code, $p.language, {}); };
    LET $removed = (DELETE ONLY $loaded.row.id RETURN BEFORE);
    IF $removed == NONE { RETURN fn::error_result("MAIL_WRITE_FORBIDDEN", $p.language, { table: "mail_quarantine" }); };
    RETURN fn::result_ok({ quarantine: $removed.id });
} COMMENT "Retire un message retenu ({ quarantine }) sans le lire : contenu libéré, puis purgé par la maintenance ; { quarantine } ; MAIL_QUARANTINE_NOT_FOUND, MAIL_QUARANTINE_RELEASED (le message est dans la boîte : il s'y efface), MAIL_ACCOUNT_DISABLED ou _DELETING. Droit : titulaire du compte";

-- ----------------------------------------------------------------------------
-- fn::mail_quarantine_summary
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_quarantine_summary($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        tenant: { checks: [|$v: any| fn::validation_record($v, "auth_organization")] },
        cursor: { checks: [|$v: any| fn::validation_record($v, "mail_account")] },
        limit: { checks: [|$v: any| fn::validation_integer($v, 1, 500)], default: 100 },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    LET $tenant = fn::mail_spam_tenant($p.tenant);
    IF $tenant IS NONE OR !fn::mail_can({ action: "manage", tenant: $tenant }) { RETURN fn::error_result("MAIL_PERMISSION_DENIED", $p.language, {}); };
    LET $rows = (SELECT id, quarantine_count, quarantine_oldest FROM mail_account WHERE tenant = $tenant AND quarantine_count > 0 AND ($p.cursor IS NONE OR id > $p.cursor) ORDER BY id LIMIT $p.limit + 1);
    LET $accounts = array::slice($rows, 0, $p.limit);
    RETURN fn::result_ok({
        accounts: array::map($accounts, |$a| { account: $a.id, count: $a.quarantine_count, oldest: $a.quarantine_oldest }),
        cursor: IF array::len($rows) > $p.limit { array::last($accounts).id } ELSE { NONE }
    });
} COMMENT "Nombre de messages retenus par compte d'une organisation ({ tenant (absent : organisation de la session), cursor, limit (100 ; 500 au plus) }), comptes sans message retenu omis : { accounts : [{ account, count (fiches échues comprises jusqu'à leur purge), oldest (réception du plus ancien) }], cursor (NONE à la fin) } ; jamais d'expéditeur, de sujet ni de score (décision M11). Droit : mail.domain.manage";
