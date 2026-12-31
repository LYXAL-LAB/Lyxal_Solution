-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- FONCTIONS : réception (résolution des destinataires, remise groupée et idempotente)
-- MODULE    : lyxal_mail
-- ============================================================================
-- Chemin d'une remise SMTP (plan du lot 5, §3, §9, §10.3), sous la session système de l'hôte ou
-- un compte de service (mail.worker) : fn::mail_recipient_resolve à chaque RCPT TO ; puis, par
-- compte destinataire, fn::mail_delivery_begin (compte, taille, quota, idempotence : un appel),
-- écriture chiffrée du fichier par lyxal_storage, et fn::mail_delivery_commit (lien du fichier,
-- inscription dans un ou plusieurs dossiers (filtres Sieve, lot 10), identifiants vus, fiche
-- d'idempotence et compteurs de 1 à 32 messages du compte : une transaction).
-- Le service de remise ordonne les remises d'un même compte dans le nœud (décision S11) : le
-- compteur de modifications reste par compte (décision M6), sans conflit entre remises d'un nœud.
-- Contrôle des paramètres (décision S12) : lyxal_core (fn::validation_fields_execute, contrôles par
-- fermetures : ces fonctions sont appelées à chaque remise ; pour les éléments d'un lot de
-- fn::mail_delivery_commit, primitives appelées directement et fn::validation_checks_report,
-- décision P4) valide les champs scalaires,
-- la forme des listes et la taille sérialisée de l'enveloppe et de la structure ; leur forme
-- détaillée est garantie par le schéma de mail_message. fn::mail_message_create, appelable par un
-- titulaire, garde la validation complète.

-- ----------------------------------------------------------------------------
-- fn::mail_recipient_accounts (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_recipient_accounts($targets: array<record<mail_account>>, $default_quota: option<int>) -> array {
    LET $rows = (SELECT id AS account, state,
        (quota_bytes ?? $default_quota) IS NOT NONE AND used_bytes >= (quota_bytes ?? $default_quota) AS quota_full
        FROM $targets ORDER BY account);
    -- Script Sieve actif (lot 10) : lu par l'index unique active_account, un par compte ; un script
    -- cassé pour sa version n'est pas rendu (garde implicite, RFC 5228 §2.10.6)
    RETURN array::map($rows, |$row| {
        LET $active = (SELECT id, version, broken FROM ONLY mail_sieve_script WHERE active_account = $row.account LIMIT 1);
        RETURN object::extend($row, {
            sieve: IF $active IS NONE OR $active.broken IS NOT NONE { NONE } ELSE { { script: $active.id, version: $active.version } },
            vacation: fn::mail_vacation_current($row.account)
        });
    });
} COMMENT "Interne : comptes d'une adresse résolue ($targets : le compte d'une adresse, ou les comptes d'un alias ; $default_quota : quota par défaut de l'organisation), triés par identifiant : [{ account, state, quota_full (quota du compte, sinon de l'organisation, atteint), sieve (script actif qui compile : { script, version }, sinon NONE), vacation (réponse d'absence en cours) }] ; un compte absent n'est pas rendu";

-- ----------------------------------------------------------------------------
-- fn::mail_recipient_resolve
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_recipient_resolve($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        address: { checks: [|$v: any| fn::validation_required_string($v, 3, 254), |$v: any| fn::validation_ascii($v, true, false)], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = fn::sanitize_object_execute($report.value, { fields: { address: { pipeline: [{ rule: "trim" }, { rule: "lowercase" }] } }, unknown_keys: "keep" }, 20);
    IF !fn::mail_can({ action: "worker" }) { RETURN fn::error_result("MAIL_PERMISSION_DENIED", $p.language, {}); };
    -- <postmaster> sans domaine (RFC 5321 §4.5.1) : adresse inscrite du réglage de l'installation
    LET $bare = $p.address = "postmaster";
    LET $address = IF $bare { (SELECT VALUE postmaster FROM ONLY mail_settings WHERE scope_key = "installation" LIMIT 1) } ELSE { $p.address };
    LET $parts = string::split($address ?? "", "@");
    IF array::len($parts) < 2 { RETURN fn::error_result("MAIL_RECIPIENT_UNKNOWN", $p.language, {}); };
    LET $local = array::join(array::slice($parts, 0, array::len($parts) - 1), "@");
    -- Aucun relais : seul un domaine de courrier actif de l'installation reçoit (adresse littérale comprise)
    LET $domain = (SELECT id, tenant, name, state, subaddress_separator, catch_all, postmaster, backscatter_protection, dmarc_report_local, tls_report_local FROM ONLY mail_domain WHERE name = array::last($parts) LIMIT 1);
    IF $domain == NONE OR $domain.state != "active" { RETURN fn::error_result(IF $bare { "MAIL_RECIPIENT_UNKNOWN" } ELSE { "MAIL_RELAY_DENIED" }, $p.language, {}); };
    IF !fn::validation_email($address, 254).valid { RETURN fn::error_result("MAIL_RECIPIENT_UNKNOWN", $p.language, {}); };
    -- Adresse de retour (lot 6, §11) : rp=<jeton> d'un envoi, sur le domaine de son adresse
    -- d'enveloppe, jusqu'à 14 jours après sa fin ; jeton inconnu ou échu : adresse inconnue
    IF string::starts_with($local, "rp=") {
        LET $sent = (SELECT id, tenant, origin, account, envelope_from, return_expires_at FROM ONLY mail_submission WHERE return_token = string::slice($local, 3) LIMIT 1);
        IF $sent == NONE OR $sent.envelope_from != $address OR $sent.return_expires_at IS NONE OR $sent.return_expires_at <= time::now() {
            RETURN fn::error_result("MAIL_RECIPIENT_UNKNOWN", $p.language, {});
        };
        -- Avis remis au compte expéditeur d'un dépôt authentifié : son script actif le filtre
        -- (question Q12, décision du 10c) ; compte inactif : aucun script (l'avis est écarté)
        LET $holder = IF $sent.origin = "submission" AND $sent.account IS NOT NONE { fn::mail_recipient_accounts([$sent.account], NONE)[0] } ELSE { NONE };
        RETURN fn::result_ok({
            kind: "return", address: $address, domain: $domain.name, tenant: $sent.tenant,
            max_message_bytes: fn::mail_settings_effective({ tenant: $sent.tenant }).max_message_bytes, accounts: [],
            submission: $sent.id, origin: $sent.origin, account: $sent.account,
            sieve: IF $holder IS NONE OR $holder.state != "active" { NONE } ELSE { $holder.sieve },
            forward_to: [], backscatter_protection: $domain.backscatter_protection
        });
    };
    -- Adresse de rapport (sous-lot 7a, §6.1) : rapports DMARC ou TLS du domaine, rangés sans
    -- dépôt en boîte (aucune adresse inscrite ne peut porter ces parties locales)
    IF $local IN [$domain.dmarc_report_local, $domain.tls_report_local] {
        RETURN fn::result_ok({
            kind: "report", report_kind: IF $local = $domain.dmarc_report_local { "dmarc" } ELSE { "tls" },
            address: $address, domain: $domain.name, domain_id: $domain.id, tenant: $domain.tenant,
            max_message_bytes: fn::mail_settings_effective({ tenant: $domain.tenant }).max_message_bytes, accounts: [],
            forward_to: [], backscatter_protection: $domain.backscatter_protection
        });
    };
    -- Adresse exacte, sinon sans sa sous-adresse (jean+factures → jean)
    LET $exact = (SELECT address, kind, account, targets, forward_to, state FROM ONLY mail_address WHERE address = $address LIMIT 1);
    LET $plain = IF $domain.subaddress_separator IS NOT NONE AND string::contains($local, $domain.subaddress_separator) { string::split($local, $domain.subaddress_separator)[0] } ELSE { $local };
    LET $row = $exact ?? (IF $plain = $local { NONE } ELSE { (SELECT address, kind, account, targets, forward_to, state FROM ONLY mail_address WHERE address = string::concat($plain, "@", $domain.name) LIMIT 1) });
    -- Une adresse inscrite mais désactivée n'est jamais rattrapée par l'attrape-tout
    IF $row IS NOT NONE AND $row.state != "active" { RETURN fn::error_result("MAIL_RECIPIENT_UNKNOWN", $p.language, {}); };
    -- Adresse piège (lot 11, décision J18) : acceptée comme une autre, remise nulle part
    IF $row.kind = "trap" {
        RETURN fn::result_ok({
            kind: "trap", address: $row.address, domain: $domain.name, tenant: $domain.tenant,
            max_message_bytes: fn::mail_settings_effective({ tenant: $domain.tenant }).max_message_bytes, accounts: [],
            forward_to: [], backscatter_protection: $domain.backscatter_protection
        });
    };
    -- Sans adresse inscrite : compte postmaster du domaine, sinon attrape-tout (aucun par défaut)
    LET $fallback = IF $row IS NOT NONE { NONE } ELSE IF $plain = "postmaster" AND $domain.postmaster IS NOT NONE { $domain.postmaster } ELSE { $domain.catch_all };
    IF $row IS NONE AND $fallback IS NONE { RETURN fn::error_result("MAIL_RECIPIENT_UNKNOWN", $p.language, {}); };
    LET $wanted = IF $row IS NONE { [$fallback] } ELSE IF $row.kind = "account" { [$row.account] } ELSE { $row.targets };
    LET $settings = fn::mail_settings_effective({ tenant: $domain.tenant });
    -- Comptes actifs seulement (alias développé) ; aucun : désactivés ou en suppression
    LET $found = fn::mail_recipient_accounts($wanted, $settings.default_quota_bytes);
    LET $accounts = array::filter($found, |$a| $a.state = "active");
    IF array::len($accounts) = 0 { RETURN fn::error_result(IF array::len($found) = 0 { "MAIL_RECIPIENT_UNKNOWN" } ELSE { "MAIL_RECIPIENT_DISABLED" }, $p.language, {}); };
    RETURN fn::result_ok({
        kind: "mailbox",
        address: IF $row IS NONE { $address } ELSE { $row.address },
        domain: $domain.name, tenant: $domain.tenant, max_message_bytes: $settings.max_message_bytes,
        accounts: array::map($accounts, |$a| { account: $a.account, quota_full: $a.quota_full, sieve: $a.sieve, vacation: $a.vacation }),
        forward_to: IF $row IS NONE { [] } ELSE { $row.forward_to ?? [] },
        backscatter_protection: $domain.backscatter_protection
    });
} COMMENT "Résout un destinataire ({ address : ASCII, domaine en forme ASCII }) : casse ignorée ; domaine de courrier actif de l'installation, sinon MAIL_RELAY_DENIED (aucun relais) ; adresse exacte, sinon sans sa sous-adresse (jean+factures → jean) si le domaine en a ; sans adresse inscrite : compte postmaster du domaine pour postmaster@<domaine>, sinon compte attrape-tout du domaine (aucun par défaut) ; postmaster sans domaine : adresse du réglage de l'installation ; alias développé, comptes actifs seulement ; adresse piège : { kind: trap }, sans compte ; { kind: mailbox, address (adresse inscrite qui a servi, ou adresse demandée pour un attrape-tout), domain, tenant, max_message_bytes (taille maximale de l'organisation), accounts : [{ account, quota_full, sieve (script Sieve actif du compte : { script, version }, clé du cache des nœuds ; NONE : aucun, ou cassé), vacation (réponse d'absence en service et dans ses dates) }], forward_to (alias : adresses extérieures qui reçoivent aussi le message, §13), backscatter_protection (réglage du domaine, §11) } ; adresse de retour rp=<jeton> d'un envoi (lot 6, §11) : { kind: return, address, domain, tenant, max_message_bytes, accounts: [], submission, origin, account, sieve (script actif du compte expéditeur actif d'un dépôt authentifié, qui filtre l'avis remis dans sa boîte ; NONE sinon), forward_to: [], backscatter_protection }, jeton inconnu ou échu : MAIL_RECIPIENT_UNKNOWN ; adresse de rapport du domaine (dmarc_report_local, tls_report_local, sous-lot 7a) : { kind: report, report_kind (dmarc, tls), address, domain, domain_id (identifiant du domaine), tenant, max_message_bytes, accounts: [], forward_to: [], backscatter_protection } ; MAIL_RECIPIENT_UNKNOWN (adresse absente ou désactivée), MAIL_RECIPIENT_DISABLED (comptes désactivés ou en suppression), sans écho de l'adresse. Droit : session système, compte de service";

-- ----------------------------------------------------------------------------
-- fn::mail_delivery_begin
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_delivery_begin($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        account: { checks: [|$v: any| fn::validation_record($v, "mail_account")], required: true },
        size: { checks: [|$v: any| fn::validation_integer($v, 1, 5368709120)], required: true },
        delivery_key: { checks: [|$v: any| fn::validation_hexadecimal($v, 64, 64, false)], required: true },
        notice: { checks: [|$v: any| fn::validation_boolean($v)], default: false },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    IF !fn::mail_can({ action: "worker" }) { RETURN fn::error_result("MAIL_PERMISSION_DENIED", $p.language, {}); };
    LET $account = (SELECT id, tenant, state, used_bytes, quota_bytes, quota_exceeded_at FROM ONLY $p.account);
    IF $account == NONE { RETURN fn::error_result("MAIL_ACCOUNT_NOT_FOUND", $p.language, { account: <string> $p.account }); };
    -- Idempotence (décision S8) : message déjà remis à ce compte, rien à réserver
    LET $known = (SELECT messages, rejected, expires_at FROM ONLY fn::mail_delivery_key($account.id, $p.delivery_key));
    IF $known IS NOT NONE AND $known.expires_at > time::now() { RETURN fn::result_ok({ duplicate: true, messages: $known.messages, rejected: $known.rejected }); };
    IF $account.state != "active" AND !($p.notice AND $account.state = "disabled") {
        RETURN fn::error_result(IF $account.state = "deleting" { "MAIL_ACCOUNT_DELETING" } ELSE { "MAIL_ACCOUNT_DISABLED" }, $p.language, {});
    };
    LET $settings = fn::mail_settings_effective({ tenant: $account.tenant });
    IF $p.size > $settings.max_message_bytes { RETURN fn::error_result("MAIL_MESSAGE_TOO_LARGE", $p.language, { size: $p.size, max_message_bytes: $settings.max_message_bytes }); };
    LET $quota = $account.quota_bytes ?? $settings.default_quota_bytes;
    IF $quota IS NOT NONE AND $account.used_bytes + $p.size > $quota {
        -- Premier refus depuis le dernier passage sous le quota : publie mail.quota.exceeded
        IF $account.quota_exceeded_at IS NONE { UPDATE $account.id SET quota_exceeded_at = time::now(); };
        RETURN fn::error_result("MAIL_QUOTA_EXCEEDED", $p.language, { quota_bytes: $quota, used_bytes: $account.used_bytes });
    };
    LET $created = (CREATE ONLY mail_content CONTENT {
        tenant: $account.tenant, account: $account.id, key: string::concat(<string> record::id($account.id), "/", <string> rand::uuid::v7(), ".eml"),
        state: "pending", size: $p.size, protection: "platform", expires_at: time::now() + 1h
    });
    IF $created == NONE { RETURN fn::error_result("MAIL_WRITE_FORBIDDEN", $p.language, { table: "mail_content" }); };
    RETURN fn::result_ok({ duplicate: false, content: $created.id, storage_key: $created.key });
} COMMENT "Ouvre la remise d'un message à un compte ({ account, size (octets en clair), delivery_key (empreinte BLAKE3 en hexadécimal, 64 caractères : adresse inscrite du destinataire, expéditeur de l'enveloppe, octets reçus), notice (avis écrit par le serveur pour cette personne : admis aussi dans un compte désactivé, lisible à sa réactivation) }) : message déjà remis à ce compte dans les 7 jours : { duplicate: true, messages (fiches inscrites par la première remise, une par dossier ; [] : message écarté ou refusé par un filtre, ou retenu en quarantaine), rejected (raison du refus d'un filtre Sieve à la première remise, NONE sinon : l'appelant rend le même refus) } (rien n'est réservé) ; sinon compte actif, taille (MAIL_MESSAGE_TOO_LARGE) et quota (MAIL_QUOTA_EXCEEDED, mail.quota.exceeded au premier refus) contrôlés, contenu pending de protection platform réservé pour 1 h : { duplicate: false, content, storage_key (clé du fichier à écrire dans le bucket chiffré lyxal-mail de l'organisation) }. Droit : session système, compte de service";

-- ----------------------------------------------------------------------------
-- fn::mail_delivery_commit
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_delivery_commit($params: object) {
    -- Primitives du Core appelées directement, rapport par fn::validation_checks_report (décision P4) :
    -- sans fermeture par contrôle, le coût d'un élément ne monte ni avec le lot ni avec son enveloppe
    LET $sized = fn::validation_array_length($params.items, 1, 32);
    LET $report = fn::validation_checks_report($params, {
        account: fn::validation_record($params.account, "mail_account"),
        items: IF $sized.valid { array::map($sized.value, |$item: any| fn::mail_delivery_item_check($item)) } ELSE { $sized },
        notice: fn::validation_boolean(IF $params.notice IS NONE { false } ELSE { $params.notice }),
        language: fn::validation_language_code(IF $params.language IS NONE { "fr" } ELSE { $params.language }, false, NONE)
    });
    IF !$report.valid {
        LET $language = IF type::is_string($params.language) { $params.language } ELSE { NONE };
        RETURN IF ($report.by_field.items ?? []) CONTAINS "CORE_VALIDATION_TOO_LONG" {
            fn::error_result("MAIL_DELIVERY_BATCH_TOO_LARGE", $language, { max_items: 32 })
        } ELSE {
            fn::error_result("MAIL_INVALID_PARAMETERS", $language, { fields: $report.by_field })
        };
    };
    LET $p = $report.value;
    IF !fn::mail_can({ action: "worker" }) { RETURN fn::error_result("MAIL_PERMISSION_DENIED", $p.language, {}); };
    LET $account = (SELECT id, tenant, state FROM ONLY $p.account);
    IF $account == NONE { RETURN fn::error_result("MAIL_ACCOUNT_NOT_FOUND", $p.language, { account: <string> $p.account }); };
    IF $account.state != "active" AND !($p.notice AND $account.state = "disabled") {
        RETURN fn::error_result(IF $account.state = "deleting" { "MAIL_ACCOUNT_DELETING" } ELSE { "MAIL_ACCOUNT_DISABLED" }, $p.language, {});
    };
    LET $settings = fn::mail_settings_effective({ tenant: $account.tenant });
    -- Dans l'ordre du lot, chaque élément lit le compte et le dossier tels que le précédent les a laissés
    RETURN fn::result_ok({ items: array::map($p.items, |$item| fn::mail_delivery_item($account.id, $item, $settings, $p.language)) });
} COMMENT "Inscrit un lot de messages remis à un compte ({ account, notice (comme fn::mail_delivery_begin), items : 1 à 32 × { content (réservé par fn::mail_delivery_begin), object (fichier écrit par lyxal_storage ; facultatif sans cible), targets (0 à 8 dossiers, lot 10 : { mailbox (identifiant), special_use (rôle), path (chemin), create (dossiers du chemin créés, parents compris), seen, answered, flagged, deleted, draft, keywords } ; [{ special_use: inbox }] par défaut ; dossier absent sans create, ou limite de dossiers atteinte : boîte de réception ; même dossier nommé deux fois : une inscription, drapeaux réunis ; mots-clés au-delà des limites écartés ; aucune cible : message écarté, contenu et fichier libérés), sieve ({ seen : identifiants déjà vus à écrire, [{ hash, expires_at }], 16 au plus, même pour un message écarté }), received_at, delivery_key, message_id, in_reply_to, references, base_subject, subject_reply, sort_from, sort_to, sort_cc, sort_display_from, sort_display_to (clés de tri, 64 caractères au plus), sent_offset (décalage horaire de Date, gardé avec la date de l'enveloppe), is_report, envelope, structure, has_attachment, reception ({ spf, dkim, dmarc, iprev, antivirus, spam : { verdict (ham, junk, not_scanned), score, percent }, tls }), learn ({ label, source : reply } : échantillon d'apprentissage d'une réponse reconnue, écrit si l'organisation apprend des réponses ; facultatif) } }) en une transaction : pour chaque élément, lien du contenu à son fichier (bucket chiffré lyxal-mail de l'organisation, clé et taille du contenu), une inscription d'origine delivery par dossier (UID suivant du dossier, numéro de modification suivant du compte, fil et email_id communs, compteurs ; quota compté pour chaque dossier), mot-clé $junk dans le dossier de rôle junk pour un verdict junk, identifiants vus, échantillon d'apprentissage, fiche d'idempotence de 7 jours ; publie mail.message.received par message inscrit ; { items : dans l'ordre du lot, { messages : [{ message, uid, mailbox }], duplicate (message déjà remis, rien n'est inscrit), discarded (aucune cible) }, ou { error } (erreur de l'élément, qui n'annule pas les autres : MAIL_CONTENT_NOT_FOUND, MAIL_CONTENT_STATE_INVALID, MAIL_CONTENT_UNAVAILABLE, MAIL_MESSAGE_TOO_LARGE, MAIL_QUOTA_EXCEEDED, MAIL_MAILBOX_NOT_FOUND, MAIL_MAILBOX_UID_EXHAUSTED, MAIL_WRITE_FORBIDDEN) } ; plus de 32 éléments : MAIL_DELIVERY_BATCH_TOO_LARGE ; champs scalaires et tailles contrôlés par lyxal_core, forme de l'enveloppe et de la structure par le schéma de mail_message (une valeur hors schéma annule le lot). Droit : session système, ou compte de service qui lit les fichiers";

-- ----------------------------------------------------------------------------
-- fn::mail_delivery_purge
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_delivery_purge($params: object) {
    LET $report = fn::validation_object_execute($params, {
        fields: {
            limit: { pipeline: [{ rule: "integer", options: { min_value: 1, max_value: 10000 } }], default: 1000 },
            language: { pipeline: [{ rule: "language_code", options: { allow_alpha3: false } }], default: "fr" }
        },
        unknown_keys: "reject"
    }, 20);
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    IF !fn::mail_can({ action: "worker" }) { RETURN fn::error_result("MAIL_PERMISSION_DENIED", $p.language, {}); };
    LET $due = (SELECT VALUE id FROM mail_delivery WHERE expires_at < time::now() ORDER BY expires_at LIMIT $p.limit);
    LET $removed = IF array::len($due) = 0 { [] } ELSE { (DELETE $due RETURN BEFORE) };
    IF array::len($due) > 0 AND array::len($removed) = 0 { RETURN fn::error_result("MAIL_WRITE_FORBIDDEN", $p.language, { table: "mail_delivery" }); };
    -- Identifiants déjà vus des scripts Sieve échus (lot 10), dans la même limite
    LET $seen_removed = fn::mail_sieve_seen_purge($p.limit);
    -- Anti-spam (lot 11) : quarantaine et échantillons échus, réputation sans écriture depuis un an
    LET $spam = fn::mail_spam_purge($p.limit);
    RETURN fn::result_ok({ removed: array::len($removed), seen_removed: $seen_removed, spam_samples_removed: $spam.samples, spam_reputation_removed: $spam.reputation, quarantine_removed: $spam.quarantine });
} COMMENT "Maintenance ({ limit : 1 000 }) : fiches d'idempotence des remises échues (7 jours) et identifiants déjà vus des scripts Sieve échus, échantillons anti-spam échus et fiches de réputation sans écriture depuis 365 jours, messages retenus en quarantaine au-delà de leur conservation retirés, limit au plus de chaque ; { removed, seen_removed, spam_samples_removed, spam_reputation_removed, quarantine_removed }. Droit : session système, compte de service";


-- ----------------------------------------------------------------------------
-- Remise d'un élément, cibles, clé d'idempotence, contrôle d'un élément (internes)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_delivery_key($account: record<mail_account>, $delivery_key: string) -> record<mail_delivery> {
    RETURN type::record("mail_delivery", string::concat(<string> record::id($account), "_", $delivery_key));
} COMMENT "Interne : identifiant de la fiche d'idempotence d'une remise (mail_delivery:⟨<clé du compte>_<empreinte>⟩)";

DEFINE FUNCTION OVERWRITE fn::mail_delivery_target_check($target: any) -> object {
    LET $flag = |$v: any| fn::validation_boolean(IF $v IS NONE { false } ELSE { $v });
    LET $keywords = fn::validation_array_length(IF $target.keywords IS NONE { [] } ELSE { $target.keywords }, NONE, 100);
    -- Désignation du dossier : identifiant, rôle SPECIAL-USE ou chemin, chacun facultatif ; ou
    -- quarantaine (lot 11), qui n'en admet aucune (clé inconnue du rapport)
    LET $named = IF $target.quarantine IS NOT NONE { { quarantine: fn::validation_enum($target.quarantine, ["score", "attachment", "dmarc"], true) } } ELSE { object::extend(object::extend(
        IF $target.mailbox IS NONE { {} } ELSE { { mailbox: fn::validation_record($target.mailbox, "mail_mailbox") } },
        IF $target.special_use IS NONE { {} } ELSE { { special_use: fn::validation_enum($target.special_use, ["inbox", "drafts", "sent", "junk", "trash", "archive"], true) } }),
        IF $target.path IS NONE { {} } ELSE { { path: fn::validation_required_string($target.path, 1, 1024) } }) };
    -- Désignations absentes (NONE : option vide rendue par Rust) retirées de l'objet contrôlé
    LET $absent = IF type::is_object($target) { array::filter(["mailbox", "special_use", "path", "quarantine"], |$f| $target[$f] IS NONE) } ELSE { [] };
    RETURN fn::validation_checks_report(IF array::len($absent) = 0 { $target } ELSE { object::remove($target, $absent) }, object::extend({
        create: $flag($target.create), seen: $flag($target.seen), answered: $flag($target.answered), flagged: $flag($target.flagged),
        deleted: $flag($target.deleted), draft: $flag($target.draft),
        keywords: IF $keywords.valid {
            array::map($keywords.value, |$k: any| { LET $text = fn::validation_required_string($k, 1, 255); RETURN IF $text.valid { fn::validation_regex($text.value, fn::mail_keyword_pattern()) } ELSE { $text }; })
        } ELSE { $keywords }
    }, $named));
} COMMENT "Interne : contrôle d'une cible d'un élément de fn::mail_delivery_commit par les primitives de lyxal_core ({ mailbox (identifiant), special_use (inbox, drafts, sent, junk, trash, archive), path (chemin, 1 024 caractères), ou quarantine (score, attachment, dmarc : message retenu, sans désignation de dossier, drapeaux ni mots-clés écrits), create, seen, answered, flagged, deleted, draft (faux par défaut), keywords (100 atomes IMAP de 255 caractères au plus, [] par défaut) } ; clés inconnues refusées) ; rapport de lyxal_core";

DEFINE FUNCTION OVERWRITE fn::mail_delivery_seen_check($seen: any) -> object {
    LET $now = time::now();
    RETURN fn::validation_checks_report($seen, {
        hash: fn::validation_hexadecimal($seen.hash, 32, 32, false),
        expires_at: fn::validation_datetime($seen.expires_at, $now, $now + 31d)
    });
} COMMENT "Interne : contrôle d'un identifiant déjà vu d'un élément de fn::mail_delivery_commit ({ hash : empreinte de 32 chiffres hexadécimaux, expires_at : échéance d'ici 31 jours }) par les primitives de lyxal_core ; rapport de lyxal_core";

DEFINE FUNCTION OVERWRITE fn::mail_delivery_spam_check($spam: any, $held: bool) -> object {
    -- Score et pourcentage présents si et seulement si le message a été analysé (décision J22) ; verdict
    -- quarantine pour un message retenu, et pour lui seul
    LET $verdict = fn::validation_enum($spam.verdict, IF $held { ["quarantine"] } ELSE { ["ham", "junk", "not_scanned"] }, true);
    LET $scanned = $verdict.valid AND $verdict.value != "not_scanned";
    LET $absent = IF type::is_object($spam) { array::filter(["score", "percent"], |$f| $spam[$f] IS NONE) } ELSE { [] };
    LET $measured = IF $scanned {
        { score: fn::validation_number($spam.score, -10000, 10000), percent: fn::validation_integer($spam.percent, 0, 100) }
    } ELSE {
        -- Non analysé : un score donné est refusé (clé inconnue du rapport)
        {}
    };
    RETURN fn::validation_checks_report(IF array::len($absent) = 0 OR !type::is_object($spam) { $spam } ELSE { object::remove($spam, $absent) }, object::extend({ verdict: $verdict }, $measured));
} COMMENT "Interne : contrôle du résultat anti-spam d'un élément de fn::mail_delivery_commit par les primitives de lyxal_core ({ verdict : ham, junk ou not_scanned, quarantine pour un message retenu ($held) ; score (-10 000 à 10 000) et percent (0 à 100) exigés pour un message analysé, refusés pour not_scanned }) ; rapport de lyxal_core";

DEFINE FUNCTION OVERWRITE fn::mail_delivery_item_check($item: any) -> object {
    -- Champ facultatif à sa valeur par défaut s'il est absent (NULL reste refusé) ; contrôles
    -- enchaînés : le second ne porte que sur la valeur admise par le premier
    LET $in_reply_to = fn::validation_array_of_strings(IF $item.in_reply_to IS NONE { [] } ELSE { $item.in_reply_to }, true, NONE, 2048);
    LET $references = fn::validation_array_of_strings(IF $item.references IS NONE { [] } ELSE { $item.references }, true, NONE, 2048);
    LET $envelope = fn::validation_object($item.envelope);
    LET $structure = fn::validation_object($item.structure);
    LET $reception = $item.reception;
    -- Cibles (lot 10) : boîte de réception par défaut ; 0 à 8 (aucune : message écarté par un filtre)
    LET $given = fn::validation_array_length(IF $item.targets IS NONE { [{ special_use: "inbox" }] } ELSE { $item.targets }, 0, 8);
    -- Quarantaine (lot 11) : seule cible de l'élément
    LET $held = $given.valid AND array::any($given.value.quarantine);
    LET $targets = IF $held { fn::validation_array_length($given.value, 1, 1) } ELSE { $given };
    -- Champs facultatifs sans valeur par défaut : contrôlés quand ils sont donnés, sinon retirés
    -- de l'objet contrôlé (décalage horaire de Date, fichier d'un message écarté, identifiants vus)
    LET $absent = IF type::is_object($item) { array::filter(["sent_offset", "object", "sieve", "learn"], |$f| $item[$f] IS NONE) } ELSE { [] };
    LET $seen = IF $item.sieve IS NONE { NONE } ELSE { fn::validation_array_length($item.sieve.seen, 0, 16) };
    LET $optional = object::extend(object::extend(object::extend(
        IF "sent_offset" IN $absent { {} } ELSE { { sent_offset: fn::validation_integer($item.sent_offset, -1439, 1439) } },
        -- Apprentissage à la remise (lot 11) : réponse reconnue à un message envoyé par le compte
        IF "learn" IN $absent { {} } ELSE { { learn: fn::validation_checks_report($item.learn, {
            label: fn::validation_enum($item.learn.label, ["ham", "spam"], true),
            source: fn::validation_enum($item.learn.source, ["reply"], true)
        }) } }),
        IF "object" IN $absent { {} } ELSE { { object: fn::validation_record($item.object, "storage_object") } }),
        IF "sieve" IN $absent { {} } ELSE { { sieve: fn::validation_checks_report($item.sieve, {
            seen: IF $seen.valid { array::map($seen.value, |$h: any| fn::mail_delivery_seen_check($h)) } ELSE { $seen },
            rejected: fn::validation_optional_string($item.sieve.rejected, 1, 200)
        }) } });
    RETURN fn::validation_checks_report(IF array::len($absent) = 0 { $item } ELSE { object::remove($item, $absent) }, object::extend({
        content: fn::validation_record($item.content, "mail_content"),
        targets: IF $targets.valid { array::map($targets.value, |$t: any| fn::mail_delivery_target_check($t)) } ELSE { $targets },
        received_at: fn::validation_datetime($item.received_at, d"1970-01-01T00:00:00Z", NONE),
        delivery_key: fn::validation_hexadecimal($item.delivery_key, 64, 64, false),
        message_id: fn::validation_optional_string($item.message_id, NONE, 2048),
        in_reply_to: IF $in_reply_to.valid { fn::validation_array_length($in_reply_to.value, NONE, 100) } ELSE { $in_reply_to },
        references: IF $references.valid { fn::validation_array_length($references.value, NONE, 1000) } ELSE { $references },
        base_subject: fn::validation_optional_string($item.base_subject, NONE, 16384),
        subject_reply: fn::validation_boolean(IF $item.subject_reply IS NONE { false } ELSE { $item.subject_reply }),
        sort_from: fn::validation_optional_string($item.sort_from, NONE, 64),
        sort_to: fn::validation_optional_string($item.sort_to, NONE, 64),
        sort_cc: fn::validation_optional_string($item.sort_cc, NONE, 64),
        sort_display_from: fn::validation_optional_string($item.sort_display_from, NONE, 64),
        sort_display_to: fn::validation_optional_string($item.sort_display_to, NONE, 64),
        is_report: fn::validation_boolean(IF $item.is_report IS NONE { false } ELSE { $item.is_report }),
        envelope: IF $envelope.valid { fn::validation_max_serialized_length($envelope.value, 262144) } ELSE { $envelope },
        structure: IF $structure.valid { fn::validation_max_serialized_length($structure.value, 1048576) } ELSE { $structure },
        has_attachment: fn::validation_boolean(IF $item.has_attachment IS NONE { false } ELSE { $item.has_attachment }),
        -- Résultats de la réception : mots de la RFC 8601, tous exigés
        reception: fn::validation_checks_report($reception, {
            spf: fn::validation_enum($reception.spf, ["none", "neutral", "pass", "fail", "softfail", "temperror", "permerror"], true),
            dkim: fn::validation_enum($reception.dkim, ["none", "pass", "fail", "neutral", "policy", "temperror", "permerror"], true),
            dmarc: fn::validation_enum($reception.dmarc, ["none", "pass", "fail", "temperror", "permerror"], true),
            iprev: fn::validation_enum($reception.iprev, ["none", "pass", "fail", "temperror", "permerror"], true),
            antivirus: fn::validation_enum($reception.antivirus, ["clean", "not_scanned"], true),
            spam: fn::mail_delivery_spam_check($reception.spam, $held),
            tls: fn::validation_boolean($reception.tls)
        })
    }, $optional));
} COMMENT "Interne : contrôle d'un élément de fn::mail_delivery_commit par appels directs des primitives de lyxal_core et fn::validation_checks_report (décision P4) : content, received_at, delivery_key, envelope, structure (objets, 256 Kio et 1 Mio sérialisés au plus) et reception ({ spf, dkim, dmarc, iprev : mots de la RFC 8601, iprev none pour une remise sans réseau ; antivirus : clean ou not_scanned ; spam : fn::mail_delivery_spam_check (lot 11) ; tls }, tous exigés) exigés ; object (fichier écrit, exigé dès qu'il y a une cible), targets (0 à 8 cibles, fn::mail_delivery_target_check ; [{ special_use: inbox }] par défaut), sieve ({ seen : 16 identifiants vus au plus, fn::mail_delivery_seen_check ; rejected : raison du refus d'un filtre, 1 à 200 caractères, gardée pour un message sans cible }), message_id (2 048 caractères), in_reply_to (100) et references (1 000 identifiants de 2 048 caractères, [] par défaut), base_subject (16 384), clés de tri (64), sent_offset (entier de −1 439 à 1 439, facultatif), learn ({ label : ham ou spam, source : reply }, facultatif, lot 11), subject_reply, is_report et has_attachment (false par défaut) ; clés inconnues refusées. Rapport { valid, value, errors, warnings, by_field } de lyxal_core";

DEFINE FUNCTION OVERWRITE fn::mail_delivery_merge($rows: array<object>) -> array<object> {
    LET $keys = array::distinct($rows.key);
    RETURN array::map($keys, |$k| {
        LET $same = array::filter($rows, |$r| $r.key = $k);
        RETURN {
            key: $k, mailbox: $same[0].mailbox, segments: $same[0].segments,
            seen: array::any($same.seen), answered: array::any($same.answered), flagged: array::any($same.flagged),
            deleted: array::any($same.deleted), draft: array::any($same.draft),
            keywords: array::sort::asc(array::distinct(array::flatten($same.keywords)))
        };
    });
} COMMENT "Interne : cibles résolues réunies par dossier ($rows : [{ key, mailbox, segments, seen, answered, flagged, deleted, draft, keywords }]) : un dossier nommé plusieurs fois reçoit une seule inscription, drapeaux réunis (ou), mots-clés réunis sans doublon";

DEFINE FUNCTION OVERWRITE fn::mail_delivery_targets($account: record<mail_account>, $inbox: record<mail_mailbox>, $targets: array<object>, $max_mailboxes: int) -> array<object> {
    LET $rows = array::map($targets, |$t| {
        LET $flags = fn::mail_flags_apply({ seen: $t.seen, answered: $t.answered, flagged: $t.flagged, deleted: $t.deleted, draft: $t.draft, keywords: [] }, $t.keywords ?? [], [], NONE);
        LET $parsed = IF $t.mailbox IS NONE AND $t.special_use IS NONE AND $t.path IS NOT NONE { fn::mail_mailbox_path_parse($t.path) } ELSE { { valid: false } };
        LET $found = IF $t.mailbox IS NOT NONE {
            (SELECT VALUE id FROM ONLY $t.mailbox WHERE account = $account)
        } ELSE IF $t.special_use IS NOT NONE {
            (SELECT VALUE id FROM ONLY mail_mailbox WHERE account = $account AND role = $t.special_use LIMIT 1)
        } ELSE IF $parsed.valid {
            (SELECT VALUE id FROM ONLY mail_mailbox WHERE account = $account AND path = $parsed.path LIMIT 1)
        } ELSE { NONE };
        -- Dossier absent : créé (chemin, create) ou boîte de réception (RFC 5228 §4.1, garde implicite)
        LET $create = $found IS NONE AND $t.create AND $parsed.valid;
        LET $box = IF $found IS NOT NONE { $found } ELSE IF $create { NONE } ELSE { $inbox };
        RETURN object::extend($flags, {
            key: IF $box IS NONE { string::concat("path:", $parsed.path) } ELSE { <string> $box },
            mailbox: $box, segments: IF $create { $parsed.segments } ELSE { NONE }
        });
    });
    -- Limite de dossiers résolue avant le quota, dans l'ordre des cibles et comme
    -- fn::mail_mailbox_ensure la comptera à l'écriture : un chemin qui ne tient plus retombe sur la
    -- boîte de réception, et y est réuni avec elle
    LET $prefixes = |$segments: array| array::map(<array> (0..array::len($segments)), |$rank| array::join(array::slice($segments, 0, $rank + 1), "/"));
    LET $wanted = array::distinct(array::flatten(array::map(array::filter($rows, |$r| $r.mailbox IS NONE), |$r| $prefixes($r.segments))));
    LET $existing = IF array::len($wanted) = 0 { [] } ELSE { (SELECT VALUE path FROM mail_mailbox WHERE account = $account AND path IN $wanted) };
    LET $count = (SELECT VALUE mailbox_count FROM ONLY $account);
    LET $plan = array::fold($rows, { rows: [], made: [] }, |$acc, $r| {
        IF $r.mailbox IS NOT NONE { RETURN { rows: array::append($acc.rows, $r), made: $acc.made }; };
        LET $new = array::filter($prefixes($r.segments), |$path| !($path IN $existing) AND !($path IN $acc.made));
        RETURN IF $count + array::len($acc.made) + array::len($new) > $max_mailboxes {
            { rows: array::append($acc.rows, object::extend($r, { key: <string> $inbox, mailbox: $inbox, segments: NONE })), made: $acc.made }
        } ELSE {
            { rows: array::append($acc.rows, $r), made: array::concat($acc.made, $new) }
        };
    });
    RETURN fn::mail_delivery_merge($plan.rows);
} COMMENT "Interne : cibles d'un élément ($targets, contrôlées) d'un compte ($account, boîte de réception $inbox, $max_mailboxes : limite de dossiers de l'organisation) vers ses dossiers, sans écriture : dossier par identifiant (du compte), par rôle SPECIAL-USE ou par chemin (fn::mail_mailbox_path_parse) ; dossier absent : à créer (chemin et create : segments rendus) si ses dossiers manquants tiennent sous la limite, comptés dans l'ordre des cibles avec ceux des chemins précédents, sinon boîte de réception ; drapeaux et mots-clés mis en forme (fn::mail_flags_apply) ; réunies par dossier (fn::mail_delivery_merge) : [{ key, mailbox (NONE : à créer), segments, seen, answered, flagged, deleted, draft, keywords }], une inscription par entrée";

DEFINE FUNCTION OVERWRITE fn::mail_delivery_seen_write($account: record<mail_account>, $tenant: record<auth_organization>, $seen: array<object>) -> none {
    FOR $entry IN $seen {
        LET $written = (UPSERT ONLY fn::mail_sieve_seen_key($account, fn::sanitize_lowercase($entry.hash)) SET tenant = $tenant, account = $account, expires_at = $entry.expires_at);
        IF $written == NONE { THROW "MAIL_WRITE_FORBIDDEN"; };
    };
} COMMENT "Interne : identifiants déjà vus d'un élément écrits pour le compte ($seen : [{ hash, expires_at }]), échéance reportée s'ils existent ; écriture filtrée : THROW MAIL_WRITE_FORBIDDEN (tout le lot est annulé)";

DEFINE FUNCTION OVERWRITE fn::mail_delivery_item($account: record<mail_account>, $item: object, $settings: object, $language: string) -> object {
    LET $fail = |$code, $details| { error: fn::error_result($code, $language, $details).error };
    -- Idempotence : déjà remis (nouvel essai de l'expéditeur, ou même message deux fois dans le lot)
    LET $delivery = fn::mail_delivery_key($account, $item.delivery_key);
    LET $known = (SELECT messages, rejected, expires_at FROM ONLY $delivery);
    IF $known IS NOT NONE AND $known.expires_at > time::now() {
        LET $kept = (SELECT id, uid, mailbox FROM $known.messages);
        RETURN {
            messages: array::map($known.messages, |$m| { LET $row = array::find($kept, |$k| $k.id = $m); RETURN { message: $m, uid: $row.uid, mailbox: $row.mailbox }; }),
            duplicate: true, discarded: array::len($known.messages) = 0, rejected: $known.rejected
        };
    };
    IF $known IS NOT NONE { DELETE $delivery; };
    LET $content = (SELECT id, tenant, account, key, size, state, protection, expires_at FROM ONLY $item.content);
    IF $content == NONE OR $content.account != $account { RETURN $fail("MAIL_CONTENT_NOT_FOUND", { content: <string> $item.content }); };
    IF $content.state != "pending" OR $content.expires_at <= time::now() { RETURN $fail("MAIL_CONTENT_STATE_INVALID", { state: $content.state, expected: "pending" }); };
    LET $owner = (SELECT tenant, identity, used_bytes, quota_bytes, quota_exceeded_at FROM ONLY $account);
    -- Sans cible (message écarté ou refusé par un filtre) : contenu réservé et fichier libérés,
    -- fiche d'idempotence posée avec la raison d'un refus (un nouvel essai est reconnu et reçoit
    -- le même refus), identifiants vus écrits
    IF array::len($item.targets) = 0 {
        fn::mail_content_remove({ id: $content.id, tenant: $content.tenant, key: $content.key, object: $item.object });
        fn::mail_delivery_seen_write($account, $owner.tenant, $item.sieve.seen ?? []);
        LET $dropped = (CREATE ONLY $delivery CONTENT { tenant: $owner.tenant, account: $account, messages: [], rejected: $item.sieve.rejected, expires_at: time::now() + 7d });
        IF $dropped == NONE { THROW "MAIL_WRITE_FORBIDDEN"; };
        RETURN { messages: [], duplicate: false, discarded: true };
    };
    -- Fichier écrit : disponible, dans le bucket chiffré lyxal-mail de l'organisation, à la clé du
    -- contenu, de même taille en clair (comme fn::mail_content_attach)
    IF $item.object IS NONE { RETURN $fail("MAIL_CONTENT_STATE_INVALID", { object: NONE }); };
    LET $object = fn::storage_object_get({ object: <string> $item.object, with_bucket: true });
    IF !$object.ok { RETURN $fail("MAIL_CONTENT_UNAVAILABLE", { storage: $object.error.code }); };
    LET $bucket = $object.data.bucket_summary;
    IF $object.data.state != "available" OR $object.data.key != $content.key OR $object.data.size != $content.size
        OR $bucket.name != "lyxal-mail" OR $bucket.tenant != $content.tenant OR !$bucket.encrypted {
        RETURN $fail("MAIL_CONTENT_STATE_INVALID", { object: <string> $item.object });
    };
    LET $inbox = (SELECT VALUE id FROM ONLY mail_mailbox WHERE account = $account AND role = "inbox" LIMIT 1);
    IF $inbox == NONE { RETURN $fail("MAIL_MAILBOX_NOT_FOUND", {}); };
    -- Quarantaine : aucun dossier, une seule lecture du contenu
    LET $held = $item.targets[0].quarantine;
    LET $targets = IF $held IS NOT NONE { [] } ELSE { fn::mail_delivery_targets($account, $inbox, $item.targets, $settings.max_mailboxes_per_account) };
    -- Tous les contrôles précèdent les écritures : taille, quota (une inscription par dossier), UID
    IF $content.size > $settings.max_message_bytes { RETURN $fail("MAIL_MESSAGE_TOO_LARGE", { size: $content.size, max_message_bytes: $settings.max_message_bytes }); };
    LET $quota = $owner.quota_bytes ?? $settings.default_quota_bytes;
    IF $quota IS NOT NONE AND $owner.used_bytes + $content.size * math::max([1, array::len($targets)]) > $quota {
        IF $owner.quota_exceeded_at IS NONE { UPDATE $account SET quota_exceeded_at = time::now(); };
        RETURN $fail("MAIL_QUOTA_EXCEEDED", { quota_bytes: $quota, used_bytes: $owner.used_bytes });
    };
    LET $known_boxes = array::filter($targets.mailbox, |$m| $m IS NOT NONE);
    IF array::any((SELECT VALUE uid_next FROM $known_boxes), |$n| $n > 4294967295) { RETURN $fail("MAIL_MAILBOX_UID_EXHAUSTED", {}); };
    LET $stored = (UPDATE ONLY $content.id SET state = "stored", object = $object.data.id);
    IF $stored == NONE { RETURN $fail("MAIL_WRITE_FORBIDDEN", { table: "mail_content" }); };
    -- Message retenu hors des boîtes (lot 11) : fiche de quarantaine et fiche d'idempotence dans la
    -- même transaction que le lien du fichier ; ni fil, ni échantillon avant sa libération
    IF $held IS NOT NONE {
        LET $kept = fn::mail_quarantine_put($account, $owner.tenant, $content, $item, $held, $settings.spam_quarantine_retention_days);
        LET $noted = (CREATE ONLY $delivery CONTENT { tenant: $owner.tenant, account: $account, messages: [], expires_at: time::now() + 7d });
        IF $noted == NONE { THROW "MAIL_WRITE_FORBIDDEN"; };
        RETURN { messages: [], duplicate: false, discarded: false, quarantine: $kept };
    };
    -- Dossiers à créer (chemin et create), parents compris, tous sous la limite (replis déjà résolus
    -- par fn::mail_delivery_targets) : un refus annule le lot
    LET $placed = array::map($targets, |$t| {
        IF $t.mailbox IS NOT NONE { RETURN $t; };
        LET $made = fn::mail_mailbox_ensure({ id: $account, tenant: $owner.tenant, identity: $owner.identity }, $t.segments, 0);
        IF $made.code IS NOT NONE { THROW $made.code; };
        RETURN object::extend($t, { key: <string> $made.parent, mailbox: $made.parent });
    });
    -- Mots-clés au-delà des limites du message ou du dossier : écartés, le message est remis
    LET $thread = fn::mail_thread_assign({ account: $account, message_id: $item.message_id, in_reply_to: $item.in_reply_to, references: $item.references, base_subject: $item.base_subject, is_report: $item.is_report });
    -- Verdict junk (lot 11, décision J22) : mot-clé $junk posé dans le dossier de rôle junk du compte
    LET $junk = IF $item.reception.spam.verdict = "junk" { (SELECT VALUE id FROM ONLY mail_mailbox WHERE account = $account AND role = "junk" LIMIT 1) } ELSE { NONE };
    LET $made = array::map($placed, |$t| {
        LET $marked = IF $junk IS NOT NONE AND $t.mailbox = $junk AND !("$junk" IN $t.keywords) { array::concat(["$junk"], $t.keywords) } ELSE { $t.keywords };
        LET $kept = array::slice($marked, 0, $settings.max_keywords_per_message);
        LET $keywords = IF fn::mail_keywords_room([{ mailbox: $t.mailbox, keywords: $kept }], $settings.max_keywords_per_mailbox) { $kept } ELSE { [] };
        RETURN fn::mail_delivery_inscribe($account, $owner, $content, $item, object::extend($t, { keywords: $keywords }), $thread);
    });
    fn::mail_delivery_seen_write($account, $owner.tenant, $item.sieve.seen ?? []);
    -- Réponse reconnue à un message envoyé par le compte (lot 11, décision J6) : échantillon sain,
    -- si l'organisation apprend des réponses
    IF $item.learn IS NOT NONE AND $settings.spam_learn_replies {
        fn::mail_spam_learn({ id: $account, tenant: $owner.tenant }, $settings, [{ content: $content.id, label: $item.learn.label, source: $item.learn.source }]);
    };
    -- Sans fiche d'idempotence, un nouvel essai ferait un doublon : tout le lot est annulé
    LET $recorded = (CREATE ONLY $delivery CONTENT { tenant: $owner.tenant, account: $account, messages: $made.message, expires_at: time::now() + 7d });
    IF $recorded == NONE { THROW "MAIL_WRITE_FORBIDDEN"; };
    RETURN { messages: $made, duplicate: false, discarded: false };
} COMMENT "Interne : un élément de fn::mail_delivery_commit ($account : compte actif ; $item : élément validé ; $settings : réglages effectifs de l'organisation). Message déjà remis : { messages : [{ message, uid, mailbox (NONE si le message n'existe plus) }], duplicate: true, discarded (aucune cible à la première remise), rejected (raison du refus d'un filtre à la première remise, NONE sinon) } ; sans cible : contenu et fichier libérés, identifiants vus et fiche d'idempotence écrits (raison du refus sieve.rejected comprise), { messages: [], duplicate: false, discarded: true } ; sinon contrôles d'abord (contenu, fichier, taille, quota pour une inscription par dossier, UID) : une erreur d'élément est rendue ({ error }) sans rien écrire ni annuler les autres ; puis contenu lié à son fichier ; cible quarantine : message retenu (fn::mail_quarantine_put) et fiche d'idempotence, { messages: [], duplicate: false, discarded: false, quarantine } ; autres cibles : dossiers à créer créés (limite atteinte : boîte de réception), un message par dossier (origine delivery, même fil, un email_id par dossier : un Email JMAP n'a qu'un dossier ; mot-clé $junk posé dans le dossier de rôle junk pour un verdict junk ; mots-clés au-delà des limites écartés), identifiants vus, échantillon d'apprentissage (learn, si l'organisation apprend des réponses) et fiche d'idempotence : { messages, duplicate: false, discarded: false }";

DEFINE FUNCTION OVERWRITE fn::mail_delivery_inscribe($account: record<mail_account>, $owner: object, $content: object, $item: object, $target: object, $thread: object) -> object {
    LET $box = (SELECT uid_next FROM ONLY $target.mailbox);
    LET $modseq = fn::mail_modseq_next($account);
    LET $created = (CREATE ONLY fn::mail_message_key($target.mailbox, $box.uid_next) CONTENT {
        tenant: $owner.tenant, account: $account, owner: $owner.identity, mailbox: $target.mailbox, content: $content.id, protection: $content.protection,
        origin: "delivery", reception: $item.reception, email_id: <string> rand::uuid::v7(),
        uid: $box.uid_next, modseq: $modseq, create_modseq: $modseq, thread: $thread.thread, thread_orphan: $thread.orphan,
        received_at: $item.received_at, sent_at: $item.envelope.date, sent_offset: IF $item.envelope.date IS NONE { NONE } ELSE { $item.sent_offset }, size: $content.size,
        seen: $target.seen, answered: $target.answered, flagged: $target.flagged, deleted: $target.deleted, draft: $target.draft, keywords: $target.keywords,
        message_id: $item.message_id, base_subject: $item.base_subject, subject_reply: $item.subject_reply, has_attachment: $item.has_attachment, envelope: $item.envelope, structure: $item.structure,
        sort_from: $item.sort_from, sort_to: $item.sort_to, sort_cc: $item.sort_cc, sort_display_from: $item.sort_display_from, sort_display_to: $item.sort_display_to
    });
    -- Inscription filtrée après le lien du contenu : tout le lot est annulé
    IF $created == NONE { THROW "MAIL_WRITE_FORBIDDEN"; };
    RETURN { message: $created.id, uid: $created.uid, mailbox: $target.mailbox };
} COMMENT "Interne : inscription d'un message remis dans un dossier ($target : mailbox, drapeaux et mots-clés) d'origine delivery (UID suivant du dossier, numéro de modification suivant du compte, fil commun aux dossiers de l'élément, email_id propre à chaque inscription) ; { message, uid, mailbox } ; écriture filtrée : THROW MAIL_WRITE_FORBIDDEN";
