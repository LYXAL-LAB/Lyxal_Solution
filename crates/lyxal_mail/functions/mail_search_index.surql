-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- FONCTIONS : index plein texte — clés de recherche, écriture des jetons, réservation, état
-- MODULE    : lyxal_mail
-- ============================================================================
-- Lot 9 (plan du lot 9, §3.6, décisions R1, R2, R4, R7). Les jetons sont calculés en Rust
-- (sous-lot 9b) avec la clé de recherche du compte : une clé HMAC de 32 octets par compte, scellée
-- (enc:v2) par la clé « fichiers » de l'organisation (lyxal_secrets) et rangée ici sous sa forme
-- scellée (mail_account.search_key), posée une fois (deux nœuds : la première gagne, l'autre
-- reçoit celle-ci). Écritures des jetons : à la remise (après l'inscription, hors de sa
-- transaction), et par le worker d'indexation de chaque nœud, qui réserve les contenus à indexer
-- sous bail (jeton de réservation exigé tant que le bail court). Les éléments des lots du worker
-- sont contrôlés par appels directs des primitives de lyxal_core et
-- fn::validation_checks_report (décision R7 du CTO, .agents/AGENTS.md §5.7.8) ; les autres
-- fonctions gardent fn::validation_fields_execute. Rien n'est publié (décision I29).

-- ----------------------------------------------------------------------------
-- fn::mail_search_key_get
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_search_key_get($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        account: { checks: [|$v: any| fn::validation_record($v, "mail_account")], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    LET $account = (SELECT id, tenant, search_key FROM ONLY $p.account);
    IF $account == NONE { RETURN fn::error_result("MAIL_ACCOUNT_NOT_FOUND", $p.language, { account: <string> $p.account }); };
    IF !fn::mail_can({ action: "mailbox", tenant: $account.tenant, account: $account.id }) { RETURN fn::error_result("MAIL_PERMISSION_DENIED", $p.language, {}); };
    IF $account.search_key IS NONE { RETURN fn::error_result("MAIL_SEARCH_KEY_NOT_FOUND", $p.language, { account: <string> $account.id }); };
    RETURN fn::result_ok($account.search_key);
} COMMENT "Clé de recherche scellée d'un compte ({ account }) : { sealed (enveloppe enc:v2, ouverte par lyxal_secrets avec la clé « fichiers » de l'organisation), key_id (clé qui la scelle), created_at } ; MAIL_SEARCH_KEY_NOT_FOUND si le compte n'en a pas encore (le worker la crée : fn::mail_search_key_set). Droit : titulaire du compte, compte de service";

-- ----------------------------------------------------------------------------
-- fn::mail_search_key_set
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_search_key_set($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        account: { checks: [|$v: any| fn::validation_record($v, "mail_account")], required: true },
        sealed: { checks: [|$v: any| fn::validation_required_string($v, 8, 4096), |$v: any| fn::validation_starts_with($v, ["enc:v2:"], true, false)], required: true },
        key_id: { checks: [|$v: any| fn::validation_required_string($v, 1, 128), |$v: any| fn::validation_regex($v, "^[A-Za-z0-9._-]+$")], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    -- La clé qui scelle est celle que nomme l'enveloppe (enc:v2:<key_id>:…)
    IF string::split($p.sealed, ":")[2] != $p.key_id { RETURN fn::error_result("MAIL_INVALID_PARAMETERS", $p.language, { fields: { key_id: ["mismatch"] } }); };
    IF !fn::mail_can({ action: "worker" }) { RETURN fn::error_result("MAIL_PERMISSION_DENIED", $p.language, {}); };
    LET $account = (SELECT id, state, search_key FROM ONLY $p.account);
    IF $account == NONE { RETURN fn::error_result("MAIL_ACCOUNT_NOT_FOUND", $p.language, { account: <string> $p.account }); };
    -- Déjà posée (un autre nœud l'a créée d'abord) : la première gagne, rendue à l'appelant
    IF $account.search_key IS NOT NONE { RETURN fn::result_ok(object::extend($account.search_key, { created: false })); };
    IF $account.state = "deleting" { RETURN fn::error_result("MAIL_ACCOUNT_DELETING", $p.language, {}); };
    LET $key = { sealed: $p.sealed, key_id: $p.key_id, created_at: time::now() };
    LET $updated = (UPDATE ONLY $account.id SET search_key = $key);
    IF $updated == NONE OR $updated.search_key != $key { RETURN fn::error_result("MAIL_WRITE_FORBIDDEN", $p.language, { table: "mail_account" }); };
    RETURN fn::result_ok(object::extend($key, { created: true }));
} COMMENT "Pose la clé de recherche scellée d'un compte ({ account, sealed : enveloppe enc:v2 d'une clé HMAC de 32 octets, key_id : clé « fichiers » qui la scelle, celle que nomme l'enveloppe }) si le compte n'en a pas : { sealed, key_id, created_at, created : vrai } ; déjà posée (deux nœuds en même temps : la première gagne) : la clé existante, created faux ; jamais remplacée par une autre (garde : MAIL_SEARCH_KEY_EXISTS). Droit : compte de service, session système";

-- ----------------------------------------------------------------------------
-- Contrôles des lots du worker (internes)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_search_item_check($kind: string, $item: any) -> object {
    IF $kind = "failed" {
        RETURN fn::validation_checks_report($item, {
            content: fn::validation_record($item.content, "mail_content"),
            reason: fn::validation_regex($item.reason, "^[a-z_]{1,64}$")
        });
    };
    LET $terms = fn::validation_max_length($item.terms, 4194304);
    LET $counts = $item.extracted;
    RETURN fn::validation_checks_report($item, {
        content: fn::validation_record($item.content, "mail_content"),
        version: fn::validation_integer($item.version, 1, 1000000),
        -- Jetons opaques : 16 caractères base32 en minuscules, séparés par une espace (un au moins : tout message porte au moins les noms de ses en-têtes)
        terms: IF $terms.valid { fn::validation_regex($item.terms, "^[a-z2-7]{16}( [a-z2-7]{16})*$") } ELSE { $terms },
        truncated: fn::validation_boolean(IF $item.truncated IS NONE { false } ELSE { $item.truncated }),
        extracted: IF $counts IS NONE { fn::mail_absent() } ELSE { fn::validation_checks_report($counts, {
            read: fn::validation_integer($counts.read, 0, 1000000),
            unread: fn::validation_integer($counts.unread, 0, 1000000),
            unreadable: fn::validation_integer($counts.unreadable, 0, 1000000)
        }) }
    });
} COMMENT "Interne : contrôle d'un élément d'un lot du worker d'indexation par appels directs des primitives de lyxal_core et fn::validation_checks_report (décision R7) : write ({ content, version : 1 à 1 000 000, terms : 1 jeton opaque au moins, de 16 caractères base32 en minuscules, séparés par une espace, 4 Mio au plus, truncated (faux par défaut), extracted { read, unread, unreadable } facultatif }), failed ({ content, reason : mot de 1 à 64 lettres minuscules ou soulignés }) ; clés inconnues refusées. Rapport { valid, value, errors, warnings, by_field } de lyxal_core";

DEFINE FUNCTION OVERWRITE fn::mail_search_batch_report($params: any, $kind: string) -> object {
    LET $sized = fn::validation_array_length($params.items, 1, 32);
    RETURN fn::validation_checks_report($params, {
        items: IF $sized.valid { array::map($sized.value, |$item: any| fn::mail_search_item_check($kind, $item)) } ELSE { $sized },
        claim: IF $params.claim IS NONE { fn::mail_absent() } ELSE { fn::validation_uuid_v7($params.claim, true) },
        language: fn::validation_language_code(IF $params.language IS NONE { "fr" } ELSE { $params.language }, false, NONE)
    });
} COMMENT "Interne : rapport de lyxal_core d'un lot du worker d'indexation ($params : { items : 1 à 32, claim : jeton de réservation facultatif, language } ; $kind : sorte des éléments, fn::mail_search_item_check)";

DEFINE FUNCTION OVERWRITE fn::mail_search_doc_refusal($doc: any, $version: int, $claim: option<string>, $now: datetime) -> option<string> {
    RETURN IF $doc == NONE { "MAIL_CONTENT_NOT_FOUND" }
        ELSE IF $doc.protection != "platform" { "MAIL_CONTENT_STATE_INVALID" }
        ELSE IF $version < $doc.version { "MAIL_SEARCH_VERSION_STALE" }
        ELSE IF $doc.claim IS NOT NONE AND $doc.lease_until IS NOT NONE AND $doc.lease_until > $now AND $doc.claim != $claim { "MAIL_SEARCH_INDEX_BUSY" }
        ELSE { NONE };
} COMMENT "Interne : refus d'une écriture du worker sur un document de l'index ($doc : id, protection, version, claim, lease_until ; NONE : contenu absent) pour des jetons de la version $version, sous la réservation $claim (NONE : écriture à la remise), à l'instant $now : MAIL_CONTENT_NOT_FOUND, MAIL_CONTENT_STATE_INVALID (contenu non platform), MAIL_SEARCH_VERSION_STALE (version plus basse que celle rangée), MAIL_SEARCH_INDEX_BUSY (réservé par un autre, bail en cours) ; NONE si l'écriture est permise";

-- ----------------------------------------------------------------------------
-- fn::mail_search_index_write
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_search_index_write($params: object) {
    LET $report = fn::mail_search_batch_report($params, "write");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    IF !fn::mail_can({ action: "worker" }) { RETURN fn::error_result("MAIL_PERMISSION_DENIED", $p.language, {}); };
    LET $now = time::now();
    LET $claim = IF $p.claim IS NONE { NONE } ELSE { <string> $p.claim };
    LET $outcomes = array::map($p.items, |$item| {
        LET $doc = (SELECT id, protection, version, claim, lease_until FROM ONLY type::record("mail_search_doc", record::id($item.content)));
        LET $refusal = fn::mail_search_doc_refusal($doc, $item.version, $claim, $now);
        IF $refusal IS NOT NONE { RETURN { content: $item.content, code: $refusal }; };
        LET $updated = (UPDATE ONLY $doc.id SET state = "indexed", version = $item.version, terms = $item.terms, truncated = $item.truncated,
            extracted = $item.extracted ?? { read: 0, unread: 0, unreadable: 0 }, attempts = 0, failure = NONE, claim = NONE, lease_until = NONE, indexed_at = $now);
        RETURN { content: $item.content, code: IF $updated == NONE OR $updated.state != "indexed" OR $updated.version != $item.version { "MAIL_WRITE_FORBIDDEN" } ELSE { NONE } };
    });
    IF array::len($outcomes[WHERE code = "MAIL_WRITE_FORBIDDEN"]) > 0 { RETURN fn::error_result("MAIL_WRITE_FORBIDDEN", $p.language, { table: "mail_search_doc" }); };
    RETURN fn::result_ok({ written: array::len($outcomes[WHERE code IS NONE]), skipped: $outcomes[WHERE code IS NOT NONE] });
} COMMENT "Écrit les jetons de contenus dans l'index ({ items : 1 à 32 × { content, version (version du découpage), terms (jetons opaques séparés par une espace, 4 Mio au plus), truncated, extracted { read, unread, unreadable } }, claim : jeton de la réservation de fn::mail_search_pending, absent pour une écriture à la remise }) : document indexed à cette version, réservation levée ; { written, skipped : [{ content, code }] } où code dit pourquoi un élément n'est pas écrit : MAIL_CONTENT_NOT_FOUND (contenu retiré), MAIL_CONTENT_STATE_INVALID (contenu non platform), MAIL_SEARCH_VERSION_STALE (version plus haute déjà rangée), MAIL_SEARCH_INDEX_BUSY (réservé par un autre nœud, bail en cours) ; écriture filtrée : MAIL_WRITE_FORBIDDEN. Droit : compte de service, session système";

-- ----------------------------------------------------------------------------
-- fn::mail_search_pending
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_search_pending($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        version: { checks: [|$v: any| fn::validation_integer($v, 1, 1000000)], required: true },
        limit: { checks: [|$v: any| fn::validation_integer($v, 1, 500)], default: 32 },
        lease_seconds: { checks: [|$v: any| fn::validation_integer($v, 30, 3600)], default: 300 },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    IF !fn::mail_can({ action: "worker" }) { RETURN fn::error_result("MAIL_PERMISSION_DENIED", $p.language, {}); };
    LET $now = time::now();
    -- À indexer par cette version (jamais un document déjà rangé par une version plus haute), libres
    -- (aucun bail en cours, délai après un échec passé), lus par l'index (state, version) ; contenu
    -- stocké seulement (fichier recopié : un dépôt en cours d'écriture attend)
    LET $rows = (SELECT id, attempts FROM mail_search_doc
        WHERE state = "pending" AND version <= $p.version AND file IS NOT NONE AND (lease_until IS NONE OR lease_until <= $now) LIMIT $p.limit * 2);
    -- Trois réservations sans écriture ni échec noté (nœud arrêté pendant l'extraction) : failed
    LET $exhausted = $rows[WHERE attempts >= 3].id;
    IF array::len($exhausted) > 0 {
        UPDATE $exhausted SET state = "failed", claim = NONE, lease_until = NONE, failure = failure ?? "attempts" WHERE state = "pending" AND (lease_until IS NONE OR lease_until <= $now) RETURN NONE;
    };
    LET $picked = array::slice($rows[WHERE attempts < 3], 0, $p.limit);
    IF array::len($picked) = 0 { RETURN fn::result_ok({ claim: NONE, locked_until: NONE, items: [] }); };
    LET $claim = <string> rand::uuid::v7();
    LET $until = $now + duration::from_secs($p.lease_seconds);
    -- Une seule écriture pour le lot, sans fermeture par fiche (banc du sous-lot 9a) ; une fiche
    -- réservée entre-temps par un autre nœud n'est pas rendue
    LET $taken = (UPDATE $picked.id SET claim = $claim, lease_until = $until, attempts += 1
        WHERE state = "pending" AND (lease_until IS NONE OR lease_until <= $now)
        RETURN content, tenant, account, file, size, protection, attempts);
    IF array::len($taken) = 0 { RETURN fn::result_ok({ claim: NONE, locked_until: NONE, items: [] }); };
    RETURN fn::result_ok({ claim: $claim, locked_until: $until, items: $taken });
} COMMENT "Réserve des contenus à indexer ({ version : version du découpage du worker, limit (32 ; 1 à 500), lease_seconds (300 ; 30 à 3 600) }) : documents pending d'une version au plus égale, libres (sans bail en cours ni délai d'échec), dont le contenu est stocké, passés sous un bail et un jeton de réservation tirés ici ; un document réservé trois fois sans écriture ni échec noté passe à failed ; { claim (NONE : rien à faire), locked_until, items : [{ content, tenant, account, file (fiche du fichier dans lyxal_storage, lue et déchiffrée sous la session système), size, protection, attempts }] }. Droit : compte de service, session système";

-- ----------------------------------------------------------------------------
-- fn::mail_search_failed
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_search_failed($params: object) {
    LET $report = fn::mail_search_batch_report($params, "failed");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    IF !fn::mail_can({ action: "worker" }) { RETURN fn::error_result("MAIL_PERMISSION_DENIED", $p.language, {}); };
    LET $now = time::now();
    LET $claim = IF $p.claim IS NONE { NONE } ELSE { <string> $p.claim };
    LET $outcomes = array::map($p.items, |$item| {
        LET $doc = (SELECT id, protection, version, state, attempts, claim, lease_until FROM ONLY type::record("mail_search_doc", record::id($item.content)));
        LET $refusal = fn::mail_search_doc_refusal($doc, $doc.version ?? 0, $claim, $now) ?? (IF $doc.state != "pending" { "MAIL_CONTENT_STATE_INVALID" } ELSE { NONE });
        IF $refusal IS NOT NONE { RETURN { content: $item.content, code: $refusal }; };
        -- Troisième essai : failed ; sinon repris après 5 minutes par essai
        LET $final = $doc.attempts >= 3;
        LET $updated = (UPDATE ONLY $doc.id SET state = IF $final { "failed" } ELSE { "pending" }, failure = $item.reason, claim = NONE,
            lease_until = IF $final { NONE } ELSE { $now + duration::from_mins(5 * math::max([1, $doc.attempts])) });
        RETURN { content: $item.content, code: IF $updated == NONE OR $updated.failure != $item.reason { "MAIL_WRITE_FORBIDDEN" } ELSE { NONE } };
    });
    IF array::len($outcomes[WHERE code = "MAIL_WRITE_FORBIDDEN"]) > 0 { RETURN fn::error_result("MAIL_WRITE_FORBIDDEN", $p.language, { table: "mail_search_doc" }); };
    RETURN fn::result_ok({ marked: array::len($outcomes[WHERE code IS NONE]), skipped: $outcomes[WHERE code IS NOT NONE] });
} COMMENT "Note l'échec de l'indexation de contenus réservés ({ items : 1 à 32 × { content, reason : mot court sans donnée du message (unreadable, timeout, decrypt…) }, claim : jeton de la réservation }) : document failed au troisième essai, sinon pending repris après 5 minutes par essai, réservation levée ; { marked, skipped : [{ content, code }] } (codes de fn::mail_search_index_write ; MAIL_CONTENT_STATE_INVALID pour un document qui n'est plus pending) ; écriture filtrée : MAIL_WRITE_FORBIDDEN. Droit : compte de service, session système";

-- ----------------------------------------------------------------------------
-- fn::mail_search_reindex
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_search_reindex($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        below_version: { checks: [|$v: any| fn::validation_integer($v, 1, 1000000)], required: true },
        account: { checks: [|$v: any| fn::validation_record($v, "mail_account")] },
        limit: { checks: [|$v: any| fn::validation_integer($v, 1, 10000)], default: 1000 },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    IF !fn::mail_can({ action: "worker" }) { RETURN fn::error_result("MAIL_PERMISSION_DENIED", $p.language, {}); };
    IF $p.account IS NOT NONE AND !record::exists($p.account) { RETURN fn::error_result("MAIL_ACCOUNT_NOT_FOUND", $p.language, { account: <string> $p.account }); };
    -- Indexés ou en échec sous une version plus basse (index (state, version), ou (account, state, version))
    LET $v = $p.below_version;
    LET $found = IF $p.account IS NONE {
        (SELECT VALUE id FROM mail_search_doc WHERE state = "indexed" AND version < $v LIMIT $p.limit)
            + (SELECT VALUE id FROM mail_search_doc WHERE state = "failed" AND version < $v LIMIT $p.limit)
    } ELSE {
        (SELECT VALUE id FROM mail_search_doc WHERE account = $p.account AND state = "indexed" AND version < $v LIMIT $p.limit)
            + (SELECT VALUE id FROM mail_search_doc WHERE account = $p.account AND state = "failed" AND version < $v LIMIT $p.limit)
    };
    LET $ids = array::slice($found, 0, $p.limit);
    IF array::len($ids) = 0 { RETURN fn::result_ok({ marked: 0, next: false }); };
    LET $marked = (UPDATE $ids SET state = "pending", attempts = 0, failure = NONE, claim = NONE, lease_until = NONE WHERE state IN ["indexed", "failed"] AND version < $v RETURN id, state);
    IF array::len($marked[WHERE state = "pending"]) < array::len($ids) { RETURN fn::error_result("MAIL_WRITE_FORBIDDEN", $p.language, { table: "mail_search_doc" }); };
    RETURN fn::result_ok({ marked: array::len($marked), next: array::len($found) > array::len($ids) OR array::len($ids) = $p.limit });
} COMMENT "Demande la réindexation des contenus indexés ou en échec sous une version du découpage plus basse ({ below_version, account (facultatif : un compte), limit (1 000 ; 1 à 10 000) }) : documents remis à pending, essais remis à zéro, jetons gardés jusqu'à la nouvelle écriture (la recherche les tient pour pas encore indexés) ; { marked, next (vrai : rappeler) }. Droit : compte de service, session système (hôte qui démarre avec une version plus haute, sous le bail d'installation) ; l'exploitation de l'installation ne lit pas les documents de l'index";

-- ----------------------------------------------------------------------------
-- fn::mail_search_status
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_search_status($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        account: { checks: [|$v: any| fn::validation_record($v, "mail_account")], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    LET $account = (SELECT id, tenant FROM ONLY $p.account);
    IF $account == NONE { RETURN fn::error_result("MAIL_ACCOUNT_NOT_FOUND", $p.language, { account: <string> $p.account }); };
    IF !fn::mail_can({ action: "mailbox", tenant: $account.tenant, account: $account.id }) { RETURN fn::error_result("MAIL_PERMISSION_DENIED", $p.language, {}); };
    -- Comptés à la demande par l'index (account, state, version), au nom de l'appelant : aucun
    -- compteur tenu sur le compte (il se heurterait aux remises, banc du sous-lot 9a)
    RETURN fn::result_ok({
        indexed: count(SELECT id FROM mail_search_doc WHERE account = $account.id AND state = "indexed"),
        pending: count(SELECT id FROM mail_search_doc WHERE account = $account.id AND state = "pending"),
        failed: count(SELECT id FROM mail_search_doc WHERE account = $account.id AND state = "failed"),
        skipped: count(SELECT id FROM mail_search_doc WHERE account = $account.id AND state = "skipped")
    });
} COMMENT "État de l'index plein texte d'un compte ({ account }) : { indexed, pending, failed, skipped }, nombres de ses contenus dans chaque état, comptés à la demande par l'index (account, state, version) (aucun compteur tenu : il se heurterait aux remises). Droit : titulaire du compte, compte de service ; l'administrateur ne lit pas les documents de l'index";
