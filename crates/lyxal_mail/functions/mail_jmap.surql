-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- FONCTIONS : lecture et synchronisation JMAP d'un compte (objets, états et changements)
-- MODULE    : lyxal_mail
-- ============================================================================
-- Sous-lots 12a et 12c (RFC 8620 §5.1, §5.2, RFC 8621 §2, §3, §4). Un état rendu avec des objets est lu
-- dans la même transaction qu'eux. Un état est un numéro de modification du
-- compte. Un appel /changes dont la réponse est coupée rend un point intermédiaire de deux
-- nombres : state (tout est rendu jusqu'à lui) et base (l'état que le client avait vraiment en
-- commençant). « Créé » et « modifié » se jugent toujours sur base : un objet apparu avant la
-- coupure mais modifié après n'a pas été rendu dans la première page, il doit l'être comme créé
-- dans la suivante. Un objet peut donc être rendu deux fois comme créé pendant une même
-- synchronisation, jamais manquer. En cas de doute : MAIL_CHANGES_UNAVAILABLE ou
-- MAIL_CHANGES_TOO_OLD (cannotCalculateChanges).
-- Appelées au nom du titulaire, ou par la session système de l'hôte après un seul contrôle du
-- titulaire (fn::mail_account_scope, preuve AccountGrant en Rust) : la session système contourne
-- les permissions, chaque lecture filtre donc elle-même par compte.

-- ----------------------------------------------------------------------------
-- fn::mail_account_scope
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_account_scope($params: object) {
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
    LET $id = $loaded.account.id;
    LET $settings = fn::mail_settings_effective({ tenant: $loaded.account.tenant });
    RETURN fn::result_ok({
        account: $id, tenant: $loaded.account.tenant,
        name: (SELECT VALUE primary_address.address FROM ONLY $id),
        max_message_bytes: $settings.max_message_bytes,
        may_send: fn::mail_can({ action: "send", tenant: $loaded.account.tenant }),
        read_only: $loaded.account.state != "active",
        default_quota_bytes: $settings.default_quota_bytes,
        sieve: { max_scripts: $settings.sieve_max_scripts, max_script_bytes: $settings.sieve_max_script_bytes, max_redirects: $settings.sieve_max_redirects }
    });
} COMMENT "Contrôle des droits du titulaire sur un compte avant des lectures sous la session système de l'hôte ({ account (absent : celui de la session) }) : le seul contrôle fn::mail_can d'une requête JMAP, fait au nom de l'utilisateur (modèle de fn::mail_mailbox_scope) ; { account, tenant, name (adresse principale), max_message_bytes (réglage effectif), may_send (permission mail.send), read_only (compte désactivé ou en suppression), default_quota_bytes (limite de l'organisation, pour un compte sans limite propre ; NONE : aucune), sieve (limites des scripts : { max_scripts, max_script_bytes, max_redirects }) } pour la session JMAP ; compte invisible : MAIL_ACCOUNT_NOT_FOUND ; autre identité, administrateur compris (décision M11) : MAIL_PERMISSION_DENIED. Droit : titulaire du compte, compte de service";

-- ----------------------------------------------------------------------------
-- fn::mail_jmap_states
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_jmap_states($params: object) {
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
    LET $row = (SELECT * FROM ONLY fn::mail_object_state_key($loaded.account.id));
    RETURN fn::result_ok(object::extend($loaded.account.states, {
        identity: $row.identity ?? 0, submission: $row.submission ?? 0, vacation: $row.vacation ?? 0, sieve: $row.sieve ?? 0
    }));
} COMMENT "États JMAP courants d'un compte ({ account (absent : celui de la session) }) : { mailbox, email, thread, delivery (champ states du compte), identity, submission, vacation, sieve (mail_object_state) } (numéros de modification). Droit : titulaire du compte, compte de service";

-- ----------------------------------------------------------------------------
-- fn::mail_change_states
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_change_states($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        accounts: { checks: [|$v: any| fn::validation_array_length($v, 1, 500), |$v: any| fn::validation_array_of_records($v, "mail_account", false)], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    IF !fn::mail_can({ action: "worker" }) { RETURN fn::error_result("MAIL_PERMISSION_DENIED", $p.language, {}); };
    -- Par identifiant : le coût suit les comptes demandés, jamais la table
    LET $ids = $p.accounts;
    LET $objects = $ids.map(|$id| fn::mail_object_state_key($id));
    LET $accounts = (SELECT id, tenant, modseq, states, used_bytes, quota_bytes FROM $ids);
    RETURN fn::result_ok({
        accounts: $accounts,
        objects: (SELECT id, identity, submission, vacation, sieve FROM $objects),
        limits: array::distinct($accounts.tenant).map(|$one| { tenant: $one, quota_bytes: fn::mail_settings_effective({ tenant: $one }).default_quota_bytes })
    });
} COMMENT "États de comptes relus par le worker des notifications ({ accounts : 1 à 500 }) : { accounts : [{ id, tenant, modseq, states, used_bytes, quota_bytes (limite propre) }], objects : [{ id (clé du compte), identity, submission, vacation, sieve }], limits : [{ tenant, quota_bytes (limite de l'organisation pour un compte sans limite propre ; NONE : aucune) }] }, les numéros de ses requêtes LIVE et les limites que rien n'annonce ; un compte absent n'est pas rendu, un compte sans fiche d'états n'a pas d'objects. Droit : session système, compte de service";

-- ----------------------------------------------------------------------------
-- fn::mail_jmap_mailboxes
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_jmap_mailboxes($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        account: { checks: [|$v: any| fn::validation_record($v, "mail_account")] },
        limit: { checks: [|$v: any| fn::validation_integer($v, 1, 10000)], default: 10000 },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    LET $loaded = fn::mail_changes_account($p.account);
    IF $loaded.code IS NOT NONE { RETURN fn::error_result($loaded.code, $p.language, {}); };
    LET $account = $loaded.account.id;
    LET $state = $loaded.account.states.mailbox;
    LET $total = (SELECT count() FROM mail_mailbox WHERE account = $account GROUP ALL)[0].count ?? 0;
    IF $total > $p.limit { RETURN fn::result_ok({ mailboxes: [], total: $total, more: true, state: $state }); };
    LET $subscribed = (SELECT VALUE path FROM mail_subscription WHERE account = $account);
    LET $boxes = (SELECT id, name, path, parent, role, sort_order, visible_total, unread, total_threads, unread_threads, path IN $subscribed AS subscribed FROM mail_mailbox WHERE account = $account ORDER BY path, id);
    RETURN fn::result_ok({ mailboxes: array::map($boxes, |$b| object::remove($b, "path")), total: $total, more: false, state: $state });
} COMMENT "Mailbox/get (RFC 8621 §2) : dossiers d'un compte ({ account (absent : celui de la session), limit (1 à 10 000, 10 000 par défaut) }), par chemin : { mailboxes : [{ id, name, parent, role, sort_order, visible_total, unread, total_threads, unread_threads (messages \\Deleted exclus), subscribed }], total, more (vrai au-delà de limit : aucun dossier rendu), state (à passer à fn::mail_mailbox_changes) }. Droit : titulaire du compte, compte de service";

-- ----------------------------------------------------------------------------
-- fn::mail_email_get
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_email_get($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        account: { checks: [|$v: any| fn::validation_record($v, "mail_account")] },
        ids: { checks: [|$v: any| fn::validation_array_of_strings($v, true, 1, 255), |$v: any| fn::validation_array_length($v, 0, 500), |$v: any| fn::validation_array_unique($v)] },
        parts: { checks: [|$v: any| fn::validation_array_length($v, 0, 3), |$v: any| array::map($v, |$x: any| fn::validation_enum($x, ["envelope", "structure", "content"], true))], default: [] },
        max_bytes: { checks: [|$v: any| fn::validation_integer($v, 0, NONE)], default: 1048576 },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    LET $loaded = fn::mail_changes_account($p.account);
    IF $loaded.code IS NOT NONE { RETURN fn::error_result($loaded.code, $p.language, {}); };
    LET $account = $loaded.account.id;
    LET $state = $loaded.account.states.email;
    LET $ids = $p.ids ?? (SELECT VALUE email_id FROM mail_message WHERE account = $account AND visible_modseq IS NOT NONE LIMIT 501);
    IF array::len($ids) > 500 { RETURN fn::result_ok({ emails: [], missing: [], bytes: 0, unread: [], unread_bytes: 0, next_bytes: 0, more: true, state: $state }); };
    LET $emails = fn::mail_emails_read($account, $ids, $p.parts);
    LET $sizes = array::map($emails, |$m| bytes::len(<bytes> <string> [$m.envelope, $m.structure, $m.keywords]));
    LET $max = $p.max_bytes;
    LET $kept = array::fold($sizes, { count: 0, bytes: 0 }, |$a, $b| IF $a.bytes + $b <= $max { { count: $a.count + 1, bytes: $a.bytes + $b } } ELSE { { count: $a.count, bytes: $max + 1 } }).count;
    LET $left = array::slice($sizes, $kept);
    RETURN fn::result_ok({
        emails: array::slice($emails, 0, $kept), missing: array::complement($ids, $emails.email_id),
        bytes: math::sum(array::slice($sizes, 0, $kept)), unread: array::slice($emails, $kept).email_id, unread_bytes: math::sum($left), next_bytes: $left[0] ?? 0,
        more: false, state: $state
    });
} COMMENT "Email/get (RFC 8621 §4.2) : messages d'un compte ({ account (absent : celui de la session), ids (email_id, 500 au plus, sans doublon ; absent : tous ceux du compte), parts (envelope, structure, content : ce qui est lu en plus des propriétés courtes), max_bytes (texte des enveloppes, structures et mots-clés rendus au plus, en octets : 1 Mio par défaut) }) : { emails (fn::mail_emails_read : les premiers, tant que leur texte tient dans max_bytes), missing (inconnus, \\Deleted ou d'un autre compte, sans distinction), bytes (le texte de ceux qui sont rendus), unread (email_id des suivants, à redemander), unread_bytes (leur texte), next_bytes (celui du premier d'entre eux), more (vrai, sans aucun message : le compte en a plus de 500 et ids est absent), state (à passer à fn::mail_email_changes) }. Droit : titulaire du compte, compte de service";

DEFINE FUNCTION OVERWRITE fn::mail_emails_read($account: record<mail_account>, $ids: array<string>, $parts: array<string>) -> array {
    -- Une recherche dans l'index unique (account, email_id) par identifiant : IN en coûte cent fois plus
    LET $envelope = "envelope" IN $parts;
    LET $structure = "structure" IN $parts;
    LET $content = "content" IN $parts;
    RETURN array::flatten(array::map($ids, |$id| (SELECT
            email_id, thread, mailbox, content, size, received_at, sent_at, sent_offset, has_attachment, seen, flagged, answered, draft, keywords,
            IF $envelope { envelope } ELSE { NONE } AS envelope,
            IF $structure { structure } ELSE { NONE } AS structure,
            IF $content AND content.state = "stored" { content.{ object, size, protection, key_fingerprint } } ELSE { NONE } AS file
        FROM mail_message WHERE account = $account AND email_id = $id AND visible_modseq IS NOT NONE LIMIT 1)));
} COMMENT "Interne : messages visibles par JMAP du compte $account, dans l'ordre de $ids (email_id ; un inconnu est sauté) : { email_id, thread, mailbox, content, size, received_at, sent_at, sent_offset, has_attachment, seen, flagged, answered, draft, keywords }, et selon $parts : envelope, structure, file (content : fichier chiffré à lire, comme fn::mail_content_open ; NONE s'il n'est pas stocké)";

-- ----------------------------------------------------------------------------
-- fn::mail_email_changes
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_email_changes($params: object) {
    LET $opened = fn::mail_changes_open($params, "email");
    IF $opened.error IS NOT NONE { RETURN $opened.error; };
    LET $account = $opened.account;
    LET $since = $opened.since;
    LET $base = $opened.base;
    LET $probe = $opened.limit + 1;
    IF $since = $opened.top { RETURN fn::result_ok(fn::mail_changes_page([], $opened)); };
    LET $rows = (SELECT email_id, modseq, visible_modseq FROM mail_message WHERE account = $account AND modseq > $since ORDER BY modseq LIMIT $probe);
    LET $gone = (SELECT email_id, modseq FROM mail_tombstone WHERE account = $account AND modseq > $since AND kind = "message" ORDER BY modseq LIMIT $probe);
    LET $present = $rows.email_id;
    -- Une pierre tombale dont l'email_id a encore une fiche est un déplacement : la fiche, plus
    -- récente ou du même numéro, porte le changement (dans cette page ou une suivante)
    LET $left = array::filter($gone, |$t| !($t.email_id IN $present));
    LET $dead = array::filter($left, |$t| {
        LET $email_id = $t.email_id;
        RETURN array::len(SELECT VALUE id FROM mail_message WHERE account = $account AND email_id = $email_id LIMIT 1) = 0;
    });
    LET $entries = array::concat(
        array::map($rows, |$m| { id: $m.email_id, modseq: $m.modseq, kind: IF $m.visible_modseq IS NONE { "destroyed" } ELSE IF $m.visible_modseq > $base { "created" } ELSE { "updated" } }),
        array::map($dead, |$t| { id: $t.email_id, modseq: $t.modseq, kind: "destroyed" })
    );
    LET $page = fn::mail_changes_page($entries, object::extend($opened, { bounds: [
        IF array::len($rows) = $probe { array::last($rows).modseq } ELSE { NONE },
        IF array::len($gone) = $probe { array::last($gone).modseq } ELSE { NONE }
    ] }));
    IF $page == NONE { RETURN fn::error_result("MAIL_CHANGES_UNAVAILABLE", $opened.language, { reason: "limit", limit: $opened.limit }); };
    RETURN fn::result_ok($page);
} COMMENT "Email/changes (RFC 8621 §4.3) : messages d'un compte changés depuis un état ({ account (absent : celui de la session), since, base (état de départ d'une synchronisation en plusieurs pages ; absent : since), limit (500, 5 000 au plus) }) : { created, updated, destroyed (email_id), state, base (à renvoyer comme since et base), more } ; créé : visible depuis un numéro plus grand que base (inscription, copie, \\Deleted retiré) ; détruit : effacé ou \\Deleted ; un déplacement est une modification ; un numéro n'est jamais coupé entre deux pages ; MAIL_CHANGES_TOO_OLD sous le plancher du compte ; MAIL_CHANGES_UNAVAILABLE : état inconnu, ou un seul numéro porte plus de limit changements. Droit : titulaire du compte, compte de service";

-- ----------------------------------------------------------------------------
-- fn::mail_thread_changes
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_thread_changes($params: object) {
    LET $opened = fn::mail_changes_open($params, "thread");
    IF $opened.error IS NOT NONE { RETURN $opened.error; };
    LET $account = $opened.account;
    LET $since = $opened.since;
    LET $base = $opened.base;
    LET $probe = $opened.limit + 1;
    LET $rows = (SELECT thread, modseq, create_modseq, array::len(boxes) AS boxes FROM mail_thread WHERE account = $account AND modseq > $since ORDER BY modseq LIMIT $probe);
    LET $entries = array::map($rows, |$t| { id: $t.thread, modseq: $t.modseq, kind: IF $t.boxes = 0 { "destroyed" } ELSE IF $t.create_modseq > $base { "created" } ELSE { "updated" } });
    LET $page = fn::mail_changes_page($entries, object::extend($opened, { bounds: [IF array::len($rows) = $probe { array::last($rows).modseq } ELSE { NONE }] }));
    IF $page == NONE { RETURN fn::error_result("MAIL_CHANGES_UNAVAILABLE", $opened.language, { reason: "limit", limit: $opened.limit }); };
    RETURN fn::result_ok($page);
} COMMENT "Thread/changes (RFC 8621 §3.2) : fils d'un compte changés depuis un état (mêmes paramètres et même réponse que fn::mail_email_changes, identifiants de fils) : créé : le fil n'a de message visible sans interruption que depuis un numéro plus grand que base ; détruit : plus aucun message visible ; modifié : un message y est apparu ou en a disparu (jamais un drapeau ni un déplacement). Droit : titulaire du compte, compte de service";

-- ----------------------------------------------------------------------------
-- fn::mail_mailbox_changes
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_mailbox_changes($params: object) {
    LET $opened = fn::mail_changes_open($params, "mailbox");
    IF $opened.error IS NOT NONE { RETURN $opened.error; };
    LET $account = $opened.account;
    LET $since = $opened.since;
    LET $base = $opened.base;
    LET $probe = $opened.limit + 1;
    IF $since = $opened.top { RETURN fn::result_ok(object::extend(fn::mail_changes_page([], $opened), { counters_only: false })); };
    LET $rows = (SELECT id, modseq, create_modseq, math::max([modseq, counters_modseq]) AS last FROM mail_mailbox WHERE account = $account AND (modseq > $since OR counters_modseq > $since));
    LET $gone = (SELECT mailbox, modseq FROM mail_tombstone WHERE account = $account AND modseq > $since AND kind = "mailbox" ORDER BY modseq LIMIT $probe);
    LET $entries = array::concat(
        array::map($rows, |$b| { id: <string> record::id($b.id), modseq: $b.last, kind: IF $b.create_modseq > $base { "created" } ELSE { "updated" }, own: $b.modseq > $base }),
        array::map($gone, |$t| { id: <string> record::id(type::record($t.mailbox)), modseq: $t.modseq, kind: "destroyed" })
    );
    LET $page = fn::mail_changes_page($entries, object::extend($opened, { bounds: [IF array::len($gone) = $probe { array::last($gone).modseq } ELSE { NONE }] }));
    IF $page == NONE { RETURN fn::error_result("MAIL_CHANGES_UNAVAILABLE", $opened.language, { reason: "limit", limit: $opened.limit }); };
    LET $updated = array::filter($entries, |$e| $e.kind = "updated" AND $e.modseq <= $page.state);
    RETURN fn::result_ok(object::extend($page, { counters_only: array::len($updated) > 0 AND array::all($updated, |$e| !$e.own) }));
} COMMENT "Mailbox/changes (RFC 8621 §2.2) : dossiers d'un compte changés depuis un état (mêmes paramètres et même réponse que fn::mail_email_changes, clés de mail_mailbox), et counters_only : vrai si seuls les compteurs (totalEmails, unreadEmails, totalThreads, unreadThreads) des dossiers modifiés ont changé depuis base (updatedProperties). Un dossier change par ses propriétés (création, nom, parent, rôle, ordre, abonnement) ou par ses compteurs. Droit : titulaire du compte, compte de service";

-- ----------------------------------------------------------------------------
-- Lecture d'un appel /changes (internes)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_changes_account($account: option<record<mail_account>>) -> object {
    LET $target = fn::mail_session_account($account);
    LET $found = IF $target IS NONE { NONE } ELSE { (SELECT id, tenant, state, states, changes_floor FROM ONLY $target) };
    IF $found == NONE { RETURN { code: "MAIL_ACCOUNT_NOT_FOUND" }; };
    -- Contrôle complet une fois par appel (min_aal compris) : les lectures ne passent ensuite que
    -- la règle allégée, ou aucune sous la session système
    IF !fn::mail_can({ action: "mailbox", tenant: $found.tenant, account: $found.id }) { RETURN { code: "MAIL_PERMISSION_DENIED" }; };
    RETURN { code: NONE, account: $found };
} COMMENT "Interne : compte visé par une lecture JMAP ($account, NONE : celui de la session), droits du titulaire contrôlés : { code: NONE, account: { id, tenant, state, states, changes_floor } }, ou { code } (MAIL_ACCOUNT_NOT_FOUND, MAIL_PERMISSION_DENIED)";

DEFINE FUNCTION OVERWRITE fn::mail_changes_open($params: object, $type: string) -> object {
    LET $report = fn::validation_fields_execute($params, {
        account: { checks: [|$v: any| fn::validation_record($v, "mail_account")] },
        since: { checks: [|$v: any| fn::validation_integer($v, 0, NONE)], required: true },
        base: { checks: [|$v: any| fn::validation_integer($v, 0, NONE)] },
        limit: { checks: [|$v: any| fn::validation_integer($v, 1, 5000)], default: 500 },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid OR $report.value.base > $report.value.since {
        RETURN { error: fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: IF $report.valid { { base: ["base_after_since"] } } ELSE { $report.by_field } }) };
    };
    LET $p = $report.value;
    LET $loaded = fn::mail_changes_account($p.account);
    IF $loaded.code IS NOT NONE { RETURN { error: fn::error_result($loaded.code, $p.language, {}) }; };
    LET $current = fn::mail_jmap_type_state($loaded.account, $type);
    LET $top = $current.state;
    -- État que ce compte n'a jamais rendu : aucun calcul possible
    IF $p.since > $top { RETURN { error: fn::error_result("MAIL_CHANGES_UNAVAILABLE", $p.language, { reason: "unknown_state" }) }; };
    -- Effacements plus anciens purgés
    LET $floor = $current.floor;
    IF $p.since < $floor AND $p.since < $top { RETURN { error: fn::error_result("MAIL_CHANGES_TOO_OLD", $p.language, { since: $p.since, floor: $floor }) }; };
    RETURN { account: $loaded.account.id, since: $p.since, base: $p.base ?? $p.since, limit: $p.limit, top: $top, bounds: [], language: $p.language };
} COMMENT "Interne : paramètres d'un appel /changes ($params : { account, since, base, limit }) contrôlés par lyxal_core, droits du titulaire, état demandé comparé à l'état courant du type $type (mailbox, email, thread, identity, submission) et à son plancher : { account, since, base, limit, top (état courant), bounds: [], language }, ou { error } (réponse d'erreur complète)";

DEFINE FUNCTION OVERWRITE fn::mail_changes_page($entries: array<object>, $opened: object) -> option<object> {
    -- Première coupure : le dernier numéro de chaque lecture arrêtée par sa limite est peut-être incomplet
    LET $bounds = array::filter($opened.bounds, |$b| $b IS NOT NONE);
    LET $edge = IF array::len($bounds) = 0 { NONE } ELSE { math::min($bounds) };
    LET $whole = IF $edge IS NONE { $entries } ELSE { array::filter($entries, |$e| $e.modseq < $edge) };
    -- Seconde coupure : limit changements au plus, sans couper un numéro
    LET $cut = IF array::len($whole) <= $opened.limit { $edge } ELSE { (array::sort::asc($whole.modseq))[$opened.limit] };
    LET $state = IF $cut IS NONE { $opened.top } ELSE { $cut - 1 };
    LET $kept = IF $cut IS NONE OR $cut = $edge { $whole } ELSE { array::filter($whole, |$e| $e.modseq < $cut) };
    -- Le premier numéro dépasse déjà la limite : rien à rendre sans le couper. Une page vide qui
    -- avance reste juste (déplacements seuls : leurs fiches viennent plus loin)
    IF $cut IS NOT NONE AND array::len($kept) = 0 AND (array::len($whole) > 0 OR $state <= $opened.since) { RETURN NONE; };
    LET $named = |$kind: string| array::distinct(array::filter($kept, |$e| $e.kind = $kind).id);
    RETURN {
        created: $named("created"), updated: $named("updated"), destroyed: $named("destroyed"),
        state: $state, base: IF $cut IS NONE { $state } ELSE { $opened.base }, more: $cut IS NOT NONE
    };
} COMMENT "Interne : page d'un appel /changes ($entries : [{ id, modseq, kind (created, updated, destroyed) }], au plus une entrée par objet présent ; $opened : fn::mail_changes_open, bounds : dernier numéro de chaque lecture arrêtée par sa limite, NONE sinon) : { created, updated, destroyed, state (tout est rendu jusqu'à lui), base, more } ; coupée entre deux numéros de modification ; NONE si le premier numéro porte à lui seul plus de limit changements";
