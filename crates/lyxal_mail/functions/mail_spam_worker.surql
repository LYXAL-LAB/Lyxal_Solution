-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- FONCTIONS : anti-spam — fonctions du worker (lot 11)
-- MODULE    : lyxal_mail
-- ============================================================================
-- Session système et compte de service (mail.worker) seulement (plan du lot 11, §4.4, §4.6,
-- §9.2) : préparation du verdict d'un message (réglages, modèle, listes, réputation, réponse
-- reconnue), clé de hachage du modèle, échantillons réservés sous bail et traits rangés,
-- bail et versions du modèle, réputation des destinataires écrits, purges. Les entrées des
-- fonctions appelées par lots sont contrôlées par les primitives du Core et
-- fn::validation_checks_report (décision P4) ou fn::validation_fields_execute.

-- ----------------------------------------------------------------------------
-- Aides internes
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_spam_hash_check($hash: any) -> object {
    RETURN fn::validation_regex($hash, "^[0-9a-f]{32}$");
} COMMENT "Interne : contrôle d'une empreinte d'identité (HMAC tronqué à 128 bits : 32 chiffres hexadécimaux en minuscules, décision J21) par lyxal_core";

DEFINE FUNCTION OVERWRITE fn::mail_spam_hashes_check($hashes: any) -> object {
    -- Une expression pour toute la liste : lue à chaque remise, pour chaque compte
    LET $strings = fn::validation_array_of_strings($hashes, true, 32, 32);
    IF !$strings.valid OR array::len($hashes) = 0 { RETURN $strings; };
    LET $hex = fn::validation_regex(array::join($hashes, " "), "^[0-9a-f]{32}(?: [0-9a-f]{32}){0,7}$");
    RETURN IF $hex.valid { $strings } ELSE { $hex };
} COMMENT "Interne : contrôle des empreintes lues pour un compte (0 à 8, forme de fn::mail_spam_hash_check) par lyxal_core";

DEFINE FUNCTION OVERWRITE fn::mail_spam_reputation_add($tenant: record<auth_organization>, $account: record<mail_account>, $entries: array, $label: string, $delta: int) -> none {
    FOR $entry IN $entries {
        LET $key = fn::mail_spam_reputation_key($account, $entry.hash);
        LET $row = (SELECT ham, spam, last FROM ONLY $key);
        -- Retrait d'une identité jamais comptée : rien
        IF $row == NONE AND $delta <= 0 { CONTINUE; };
        LET $ham = IF $label = "ham" { $delta } ELSE { 0 };
        LET $spam = IF $label = "spam" { $delta } ELSE { 0 };
        -- Deux dernières étiquettes : seule une étiquette ajoutée les fait avancer
        LET $last = IF $delta > 0 { array::slice(array::append($row.last ?? [], $label), -2) } ELSE { $row.last ?? [] };
        LET $done = IF $row == NONE {
            (CREATE ONLY $key CONTENT { tenant: $tenant, account: $account, kind: $entry.kind, ham: $ham, spam: $spam, last: $last } RETURN VALUE id)
        } ELSE {
            (UPDATE ONLY $key SET ham = math::max([0, $row.ham + $ham]), spam = math::max([0, $row.spam + $spam]), last = $last RETURN VALUE id)
        };
        IF $done IS NONE { THROW "MAIL_WRITE_FORBIDDEN"; };
    };
} COMMENT "Interne : compte une étiquette ($label, $delta : +1 ajout, -1 retrait) pour des identités hachées d'un compte ($entries : [{ hash, kind }]) dans mail_spam_reputation (fiche créée au premier ajout ; compteurs jamais négatifs ; deux dernières étiquettes avancées par un ajout) ; écriture filtrée : THROW MAIL_WRITE_FORBIDDEN";

DEFINE FUNCTION OVERWRITE fn::mail_spam_purge($limit: int) -> object {
    LET $now = time::now();
    LET $samples = (SELECT VALUE id FROM mail_spam_sample WHERE expires_at < $now ORDER BY expires_at LIMIT $limit);
    IF array::len($samples) > 0 AND array::len(DELETE $samples RETURN BEFORE) = 0 { THROW "MAIL_WRITE_FORBIDDEN"; };
    -- Réputation sans écriture depuis un an (plan §4.6, décision J15)
    LET $stale = (SELECT VALUE id FROM mail_spam_reputation WHERE updated_at < $now - 365d ORDER BY updated_at LIMIT $limit);
    IF array::len($stale) > 0 AND array::len(DELETE $stale RETURN BEFORE) = 0 { THROW "MAIL_WRITE_FORBIDDEN"; };
    RETURN { samples: array::len($samples), reputation: array::len($stale) };
} COMMENT "Interne : maintenance anti-spam ($limit au plus de chaque) : échantillons échus (conservation de l'installation, 180 jours par défaut) et fiches de réputation sans écriture depuis 365 jours retirés ; { samples, reputation } ; écriture filtrée : THROW MAIL_WRITE_FORBIDDEN (appelée par fn::mail_delivery_purge)";

DEFINE FUNCTION OVERWRITE fn::mail_spam_account_purge($account: record<mail_account>, $limit: int) -> int {
    -- Quarantaine (lectrice des contenus), échantillons, réputation, listes du compte, par lots
    LET $tables = ["mail_quarantine", "mail_spam_sample", "mail_spam_reputation", "mail_spam_sender"];
    FOR $table IN $tables {
        LET $rows = (SELECT VALUE id FROM type::table($table) WHERE account = $account LIMIT $limit);
        IF array::len($rows) > 0 {
            IF array::len(DELETE $rows RETURN BEFORE) = 0 { THROW "MAIL_WRITE_FORBIDDEN"; };
            RETURN array::len($rows);
        };
    };
    RETURN 0;
} COMMENT "Interne : étape anti-spam de la purge d'un compte en suppression ($limit au plus) : quarantaine, puis échantillons, puis réputation, puis listes d'expéditeurs du compte, une table par appel ; nombre de fiches retirées (0 : plus rien) ; écriture filtrée : THROW MAIL_WRITE_FORBIDDEN (appelée par fn::mail_account_purge_step)";

DEFINE FUNCTION OVERWRITE fn::mail_spam_prepare_account($account: record<mail_account>, $hashes: array, $replies: array, $listed: array, $authenticated: bool) -> object {
    LET $mine = array::filter($listed, |$l| $l.account IS NONE OR $l.account = $account);
    LET $known = IF array::len($hashes) = 0 { [] } ELSE { (SELECT id, ham, spam, last FROM array::map($hashes, |$h| fn::mail_spam_reputation_key($account, $h))) };
    -- Réponse reconnue : un Message-ID cité figure dans le dossier de rôle sent du compte (décision J23)
    LET $sent = IF array::len($replies) = 0 { NONE } ELSE { (SELECT VALUE id FROM ONLY mail_mailbox WHERE account = $account AND role = "sent" LIMIT 1) };
    RETURN {
        account: $account,
        allow: $authenticated AND array::any($mine, |$l| $l.kind = "allow"),
        block: array::any($mine, |$l| $l.kind = "block"),
        -- L'empreinte est la fin de l'identifiant de la fiche (fn::mail_spam_reputation_key)
        reputation: array::map($known, |$k| { hash: array::last(string::split(<string> record::id($k.id), "_")), ham: $k.ham, spam: $k.spam, last: $k.last }),
        replied: $sent IS NOT NONE AND array::len(SELECT VALUE id FROM mail_message WHERE account = $account AND message_id IN $replies AND mailbox = $sent LIMIT 1) > 0
    };
} COMMENT "Interne : données du verdict d'un compte pour fn::mail_spam_prepare : listes retenues ($listed), fiches de réputation connues, réponse à un message envoyé ; fonction à part, car une fermeture recopie toutes les variables visibles, dont le lot des comptes";

-- ----------------------------------------------------------------------------
-- fn::mail_spam_prepare
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_spam_prepare($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        tenant: { checks: [|$v: any| fn::validation_record($v, "auth_organization")], required: true },
        accounts: { checks: [|$v: any| fn::validation_array_length($v, 0, 64), |$v: any| array::map($v, |$a: any| fn::validation_checks_report($a, {
            account: fn::validation_record($a.account, "mail_account"),
            reputation: fn::mail_spam_hashes_check($a.reputation),
            replies: IF fn::validation_array_length($a.replies, 0, 16).valid { fn::validation_array_of_strings($a.replies, true, 1, 2048) } ELSE { fn::validation_array_length($a.replies, 0, 16) }
        }))], required: true },
        sender: { checks: [|$v: any| fn::validation_checks_report($v, {
            address: fn::validation_optional_string($v.address, 3, 254),
            domain: fn::validation_optional_string($v.domain, 1, 253),
            org_domain: fn::validation_optional_string($v.org_domain, 1, 253),
            authenticated: fn::validation_boolean($v.authenticated)
        })] },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    IF !fn::mail_can({ action: "worker" }) { RETURN fn::error_result("MAIL_PERMISSION_DENIED", $p.language, {}); };
    LET $ids = $p.accounts.account;
    IF array::len(array::distinct($ids)) != array::len($ids) { RETURN fn::error_result("MAIL_INVALID_PARAMETERS", $p.language, { fields: { accounts: ["unique"] } }); };
    -- Comptes de l'organisation seulement (aucune donnée d'une autre organisation)
    LET $found = (SELECT VALUE id FROM $ids WHERE tenant = $p.tenant);
    IF array::len($found) != array::len($ids) { RETURN fn::error_result("MAIL_ACCOUNT_NOT_FOUND", $p.language, { accounts: array::map(array::complement($ids, $found), |$a| <string> $a) }); };
    LET $settings = fn::mail_settings_effective({ tenant: $p.tenant });
    LET $model = (SELECT version, bits, object, ham_samples, spam_samples, reset_at FROM ONLY fn::mail_spam_model_key($p.tenant));
    -- Listes d'expéditeurs : adresse, domaine, domaine d'organisation (index (tenant, value))
    LET $candidates = array::filter([
        IF $p.sender.address IS NONE { NONE } ELSE { fn::sanitize_lowercase($p.sender.address) },
        IF $p.sender.domain IS NONE { NONE } ELSE { string::concat("@", fn::sanitize_lowercase($p.sender.domain)) },
        IF $p.sender.org_domain IS NONE { NONE } ELSE { string::concat("@", fn::sanitize_lowercase($p.sender.org_domain)) }
    ], |$c| $c IS NOT NONE);
    LET $listed = IF array::len($candidates) = 0 { [] } ELSE {
        (SELECT account, kind FROM mail_spam_sender WHERE tenant = $p.tenant AND value IN $candidates AND (account IS NONE OR account IN $ids))
    };
    -- Une approbation ne vaut que pour un expéditeur authentifié (décision J13, règle de Mox)
    LET $authenticated = $p.sender.authenticated ?? false;
    LET $accounts = array::map($p.accounts, |$a| fn::mail_spam_prepare_account($a.account, $a.reputation ?? [], $a.replies ?? [], $listed, $authenticated));
    RETURN fn::result_ok({
        settings: {
            enabled: $settings.spam_enabled, junk_score: $settings.spam_junk_score, quarantine_score: $settings.spam_quarantine_score, reject_score: $settings.spam_reject_score,
            scores: $settings.spam_scores, learning: $settings.spam_learning, learn_replies: $settings.spam_learn_replies, traps: $settings.spam_traps,
            dnsbl: $settings.spam_dnsbl, dnsbl_key: $settings.spam_dnsbl_key, min_samples: $settings.spam_min_samples
        },
        model: IF $model == NONE { NONE } ELSE { { version: $model.version, bits: $model.bits, active: fn::mail_spam_model_active($model, $settings.spam_min_samples), reset_at: $model.reset_at } },
        organization: { allow: $authenticated AND array::any($listed, |$l| $l.account IS NONE AND $l.kind = "allow"), block: array::any($listed, |$l| $l.account IS NONE AND $l.kind = "block") },
        accounts: $accounts
    });
} COMMENT "Préparation du verdict d'un message pour les comptes destinataires d'une organisation ({ tenant, accounts : 0 à 64 × { account, reputation : empreintes d'identités (8 au plus, 32 chiffres hexadécimaux), replies : Message-ID cités par In-Reply-To et References (16 au plus) }, sender : { address, domain, org_domain, authenticated } (facultatif) }) : { settings : { enabled, junk_score, quarantine_score, reject_score, scores, learning, learn_replies, traps (un piège touché pèse au verdict), dnsbl, dnsbl_key, min_samples }, model : { version, bits, active, reset_at } ou NONE, organization : { allow, block } (liste de l'organisation seule : transferts de ses alias), accounts : [{ account, allow (approuvé par sa liste ou celle de l'organisation, expéditeur authentifié seulement), block, reputation : [{ hash, ham, spam, last }] (fiches existantes), replied (un Message-ID cité est dans son dossier sent) }] } ; MAIL_ACCOUNT_NOT_FOUND (compte absent ou d'une autre organisation). Droit : session système, compte de service";

-- ----------------------------------------------------------------------------
-- fn::mail_spam_key_set
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_spam_key_set($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        tenant: { checks: [|$v: any| fn::validation_record($v, "auth_organization")], required: true },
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
    LET $id = fn::mail_spam_model_key($p.tenant);
    LET $model = (SELECT id, key FROM ONLY $id);
    -- Déjà posée (un autre nœud l'a créée d'abord) : la première gagne, rendue à l'appelant
    IF $model.key IS NOT NONE { RETURN fn::result_ok(object::extend($model.key, { created: false })); };
    LET $key = { sealed: $p.sealed, key_id: $p.key_id, created_at: time::now() };
    LET $written = IF $model == NONE {
        (CREATE ONLY $id CONTENT { tenant: $p.tenant, bits: fn::mail_settings_effective({ tenant: $p.tenant }).spam_model_bits, key: $key } RETURN VALUE key)
    } ELSE {
        (UPDATE ONLY $id SET key = $key RETURN VALUE key)
    };
    IF $written != $key { RETURN fn::error_result("MAIL_WRITE_FORBIDDEN", $p.language, { table: "mail_spam_model" }); };
    RETURN fn::result_ok(object::extend($key, { created: true }));
} COMMENT "Pose la clé de hachage scellée du modèle d'une organisation ({ tenant, sealed : enveloppe enc:v2 d'une clé HMAC de 32 octets (FileKeys::seal_hmac_key), key_id : clé « fichiers » qui la scelle, celle que nomme l'enveloppe }) si le modèle n'en a pas (fiche créée au besoin, taille de la table de l'installation) : { sealed, key_id, created_at, created : vrai } ; déjà posée (deux nœuds en même temps : la première gagne) : la clé existante, created faux ; jamais remplacée par une autre (garde) ; une remise à zéro la retire. Droit : session système, compte de service";

-- ----------------------------------------------------------------------------
-- fn::mail_spam_key_open
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_spam_key_open($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        tenant: { checks: [|$v: any| fn::validation_record($v, "auth_organization")], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    IF !fn::mail_can({ action: "worker" }) { RETURN fn::error_result("MAIL_PERMISSION_DENIED", $p.language, {}); };
    LET $model = (SELECT key, reset_at FROM ONLY fn::mail_spam_model_key($p.tenant));
    RETURN fn::result_ok({ key: $model.key, reset_at: $model.reset_at, learning: fn::mail_settings_effective({ tenant: $p.tenant }).spam_learning });
} COMMENT "Clé de hachage scellée d'une organisation ({ tenant }) pour les empreintes de réputation d'un message reçu ou envoyé : { key : { sealed, key_id, created_at } (NONE : rien d'appris encore), reset_at : dernière remise à zéro (la clé change avec elle), learning : apprentissage de l'organisation }. Droit : session système, compte de service";

-- ----------------------------------------------------------------------------
-- fn::mail_spam_trap_record
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_spam_trap_record($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        tenant: { checks: [|$v: any| fn::validation_record($v, "auth_organization")], required: true },
        digest: { checks: [|$v: any| fn::validation_hexadecimal($v, 64, 64, false)], required: true },
        features: { checks: [|$v: any| fn::validation_bytes($v, 0, 262144)], required: true },
        reset_at: { checks: [|$v: any| fn::validation_datetime($v, NONE, NONE)] },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    IF !fn::mail_can({ action: "worker" }) { RETURN fn::error_result("MAIL_PERMISSION_DENIED", $p.language, {}); };
    LET $settings = fn::mail_settings_effective({ tenant: $p.tenant });
    IF !$settings.spam_learning OR !$settings.spam_traps { RETURN fn::result_ok({ result: "disabled" }); };
    -- Traits hachés sous la clé d'avant une remise à zéro : ils ne disent plus rien
    IF (SELECT VALUE reset_at FROM ONLY fn::mail_spam_model_key($p.tenant)) != $p.reset_at { RETURN fn::result_ok({ result: "stale" }); };
    -- Même message déjà appris (autre piège, nouvelle remise) : rien de plus
    LET $id = fn::mail_spam_trap_key($p.tenant, fn::sanitize_lowercase($p.digest));
    IF record::exists($id) { RETURN fn::result_ok({ result: "known" }); };
    -- 200 messages de piège par 24 heures : une rafale ne remplace pas les gestes des membres
    LET $now = time::now();
    LET $recent = (SELECT VALUE id FROM mail_spam_sample WHERE tenant = $p.tenant AND label = "spam" AND labeled_at > $now - 1d AND source = "trap" LIMIT 200);
    IF array::len($recent) >= 200 { RETURN fn::result_ok({ result: "limit" }); };
    LET $created = (CREATE ONLY $id CONTENT {
        tenant: $p.tenant, label: "spam", source: "trap", state: "pending", features: $p.features,
        labeled_at: $now, expires_at: $now + duration::from_days($settings.spam_sample_retention_days)
    } RETURN VALUE id);
    IF $created IS NONE { RETURN fn::error_result("MAIL_WRITE_FORBIDDEN", $p.language, { table: "mail_spam_sample" }); };
    RETURN fn::result_ok({ result: "recorded" });
} COMMENT "Apprend un message reçu sur une adresse piège d'une organisation ({ tenant, digest : BLAKE3 des octets reçus (64 chiffres hexadécimaux), features : traits hachés sous la clé de l'organisation (256 Kio au plus), reset_at : dernière remise à zéro connue de l'appelant (fn::mail_spam_key_open) }) : échantillon indésirable de source trap, sans compte ni contenu ; { result : recorded, known (même message déjà appris), limit (200 par 24 heures et par organisation), disabled (spam_learning ou spam_traps coupé), stale (clé d'avant une remise à zéro) }. Droit : session système, compte de service";

-- ----------------------------------------------------------------------------
-- fn::mail_spam_sample_claim
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_spam_sample_claim($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        node: { checks: [|$v: any| fn::validation_required_string($v, 1, 128)], required: true },
        generation: { checks: [|$v: any| fn::validation_integer($v, 1, NONE)], required: true },
        limit: { checks: [|$v: any| fn::validation_integer($v, 1, 2000)], default: 200 },
        lease_seconds: { checks: [|$v: any| fn::validation_integer($v, 30, 3600)], default: 300 },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    IF !fn::mail_can({ action: "worker" }) { RETURN fn::error_result("MAIL_PERMISSION_DENIED", $p.language, {}); };
    LET $now = time::now();
    -- À apprendre, libres (sans bail ou bail échu), les plus anciens d'abord (index (state, labeled_at))
    LET $free = (SELECT VALUE id FROM mail_spam_sample WHERE state = "pending" AND (lease IS NONE OR lease.until <= $now) ORDER BY labeled_at, id LIMIT $p.limit);
    IF array::len($free) = 0 { RETURN fn::result_ok({ samples: [], until: NONE }); };
    LET $until = $now + duration::from_secs($p.lease_seconds);
    LET $lease = { node: $p.node, generation: $p.generation, until: $until };
    -- Une seule écriture pour le lot ; une fiche réservée entre-temps n'est pas rendue
    LET $taken = (UPDATE $free SET lease = $lease WHERE state = "pending" AND (lease IS NONE OR lease.until <= $now)
        RETURN id, tenant, account, content, label, features);
    -- Contenu à relire (traits pas encore rangés) : fichier, taille, domaine du compte (domaine local de l'analyse)
    LET $unread = $taken[WHERE features IS NONE];
    LET $files = IF array::len($unread) = 0 { [] } ELSE { (SELECT id, object, size, state, account.primary_address.domain.name AS domain FROM $unread.content) };
    RETURN fn::result_ok({
        samples: array::map($taken, |$s| {
            LET $file = IF $s.features IS NONE { array::find($files, |$f| $f.id = $s.content) } ELSE { NONE };
            RETURN {
                sample: $s.id, tenant: $s.tenant, account: $s.account, label: $s.label, features: $s.features,
                object: IF $file.state = "stored" { $file.object } ELSE { NONE }, size: $file.size, domain: $file.domain
            };
        }),
        until: $until
    });
} COMMENT "Réserve des échantillons à apprendre ({ node, generation : jeton de réservation du nœud, limit (200 ; 2 000 au plus), lease_seconds (300 ; 30 à 3 600) }) : échantillons pending libres, les plus anciennement étiquetés d'abord, passés sous le bail { node, generation, until } ; { samples : [{ sample, tenant, account (NONE : adresse piège), label, features (traits déjà rangés : réétiquetage, aucun contenu à relire), object, size, domain (traits absents : fichier et taille du contenu, domaine de l'adresse principale du compte ; object absent si le contenu n'est plus lisible) }], until } ; un réétiquetage par le titulaire lève le bail (la fiche est perdue pour ce lot). Droit : session système, compte de service";

-- ----------------------------------------------------------------------------
-- fn::mail_spam_sample_record
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_spam_sample_record($params: object) {
    LET $sized = fn::validation_array_length($params.items, 1, 2000);
    LET $report = fn::validation_checks_report($params, {
        node: fn::validation_required_string($params.node, 1, 128),
        generation: fn::validation_integer($params.generation, 1, NONE),
        items: IF $sized.valid { array::map($sized.value, |$item: any| fn::mail_spam_sample_item_check($item)) } ELSE { $sized },
        language: fn::validation_language_code(IF $params.language IS NONE { "fr" } ELSE { $params.language }, false, NONE)
    });
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    -- Un échantillon une seule fois par lot : chaque élément lit la même photographie des fiches,
    -- un doublon compterait deux fois sa réputation
    LET $unique = fn::validation_array_unique($p.items.sample);
    IF !$unique.valid { RETURN fn::error_result("MAIL_INVALID_PARAMETERS", $p.language, { fields: { items: [$unique.code] } }); };
    IF !fn::mail_can({ action: "worker" }) { RETURN fn::error_result("MAIL_PERMISSION_DENIED", $p.language, {}); };
    LET $now = time::now();
    LET $rows = (SELECT id, tenant, account, label, features, reputation, applied, lease FROM $p.items.sample);
    LET $results = array::map($p.items, |$item| {
        LET $row = array::find($rows, |$r| $r.id = $item.sample);
        IF $row IS NONE { RETURN "missing"; };
        -- Bail de ce nœud et de cette réservation, pas échu (réétiquetage : bail levé)
        IF $row.lease IS NONE OR $row.lease.node != $p.node OR $row.lease.generation != $p.generation OR $row.lease.until <= $now { RETURN "lost"; };
        LET $identities = $item.reputation ?? $row.reputation;
        -- Réputation comptée une fois par étiquette : l'ancienne retirée, la nouvelle ajoutée (décision J21)
        -- Échantillon d'une adresse piège : aucun compte, aucune réputation
        IF $row.account IS NOT NONE AND $row.applied IS NOT NONE AND ($row.applied != $row.label OR $identities != $row.reputation) {
            fn::mail_spam_reputation_add($row.tenant, $row.account, $row.reputation, $row.applied, -1);
        };
        IF $row.account IS NOT NONE AND ($row.applied != $row.label OR $identities != $row.reputation) {
            fn::mail_spam_reputation_add($row.tenant, $row.account, $identities, $row.label, 1);
        };
        LET $done = (UPDATE ONLY $row.id SET features = $item.features ?? features, reputation = $identities, applied = $row.label, state = "trained", lease = NONE RETURN VALUE id);
        IF $done IS NONE { THROW "MAIL_WRITE_FORBIDDEN"; };
        RETURN "recorded";
    });
    LET $pick = |$state| array::filter(array::map(<array> (0..array::len($p.items)), |$i| IF $results[$i] = $state { $p.items[$i].sample } ELSE { NONE }), |$s| $s IS NOT NONE);
    RETURN fn::result_ok({ recorded: array::len($pick("recorded")), lost: $pick("lost"), missing: $pick("missing") });
} COMMENT "Range les traits et les identités de réputation d'échantillons réservés ({ node, generation (bail de fn::mail_spam_sample_claim), items : 1 à 2 000 échantillons distincts (doublon refusé en MAIL_INVALID_PARAMETERS) × { sample, features (octets, 256 Kio au plus ; absent : traits déjà rangés gardés), reputation : [{ hash, kind (from, from_domain, from_org, dkim, spf, ip) }] (8 au plus ; absent : identités gardées) } }) : échantillon appris (trained, bail levé), réputation du compte comptée une fois sous son étiquette (une étiquette ou des identités changées retirent l'ancien compte) ; { recorded, lost : échantillons dont le bail n'est plus le sien (réétiquetés, échus, repris), missing : échantillons effacés } ; rien n'est écrit pour une fiche perdue. Droit : session système, compte de service";

DEFINE FUNCTION OVERWRITE fn::mail_spam_sample_item_check($item: any) -> object {
    LET $absent = IF type::is_object($item) { array::filter(["features", "reputation"], |$f| $item[$f] IS NONE) } ELSE { [] };
    LET $identities = IF "reputation" IN $absent { NONE } ELSE { fn::validation_array_length($item.reputation, 0, 8) };
    RETURN fn::validation_checks_report(IF array::len($absent) = 0 { $item } ELSE { object::remove($item, $absent) }, object::extend({
        sample: fn::validation_record($item.sample, "mail_spam_sample")
    }, object::extend(
        IF "features" IN $absent { {} } ELSE { { features: fn::validation_bytes($item.features, 0, 262144) } },
        IF "reputation" IN $absent { {} } ELSE { { reputation: IF $identities.valid { array::map($identities.value, |$r: any| fn::validation_checks_report($r, {
            hash: fn::mail_spam_hash_check($r.hash),
            kind: fn::validation_enum($r.kind, ["from", "from_domain", "from_org", "dkim", "spf", "ip"], true)
        })) } ELSE { $identities } } }
    )));
} COMMENT "Interne : contrôle d'un élément de fn::mail_spam_sample_record par les primitives de lyxal_core et fn::validation_checks_report (décision P4) : sample, features (octets, 256 Kio au plus) et reputation (8 identités { hash, kind } au plus) facultatifs ; clés inconnues refusées ; rapport de lyxal_core";

-- ----------------------------------------------------------------------------
-- fn::mail_spam_model_claim
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_spam_model_claim($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        tenant: { checks: [|$v: any| fn::validation_record($v, "auth_organization")], required: true },
        node: { checks: [|$v: any| fn::validation_required_string($v, 1, 128)], required: true },
        lease_seconds: { checks: [|$v: any| fn::validation_integer($v, 30, 3600)], default: 300 },
        writing: { checks: [|$v: any| fn::validation_starts_with($v, ["spam-model/"], true, false), |$v: any| fn::validation_lyxal_storage_path($v, NONE, true, 512)] },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    IF !fn::mail_can({ action: "worker" }) { RETURN fn::error_result("MAIL_PERMISSION_DENIED", $p.language, {}); };
    LET $id = fn::mail_spam_model_key($p.tenant);
    LET $now = time::now();
    LET $model = (SELECT lease, lease_generation, writing FROM ONLY $id);
    IF $model == NONE { RETURN fn::error_result("MAIL_SPAM_MODEL_NOT_FOUND", $p.language, {}); };
    -- Tenu par un autre nœud : rien
    IF $model.lease IS NOT NONE AND $model.lease.until > $now AND $model.lease.node != $p.node { RETURN fn::result_ok({ acquired: false }); };
    -- Même nœud, bail en cours : renouvelé sous la même génération ; sinon génération suivante (jeton de garde)
    LET $generation = IF $model.lease IS NOT NONE AND $model.lease.until > $now AND $model.lease.node = $p.node { $model.lease.generation } ELSE { $model.lease_generation + 1 };
    LET $lease = { node: $p.node, generation: $generation, until: $now + duration::from_secs($p.lease_seconds) };
    -- Fichier annoncé avant d'être écrit : retrouvé par le bail suivant si le nœud s'arrête avant de le valider
    IF $p.writing IS NOT NONE AND array::len($model.writing) >= 64 { RETURN fn::error_result("MAIL_INVALID_PARAMETERS", $p.language, { fields: { writing: ["writing_full"] } }); };
    LET $announced = IF $p.writing IS NONE { [] } ELSE { [{ key: $p.writing, at: $now }] };
    LET $taken = (UPDATE ONLY $id SET lease = $lease, lease_generation = $generation, writing = array::concat(writing, $announced)
        WHERE lease_generation = $model.lease_generation AND (lease IS NONE OR lease.until <= $now OR lease.node = $p.node)
        RETURN key, bits, version, object, retired, writing, ham_samples, spam_samples, trained_at, retrained_at, relabeled_at, reset_at);
    IF $taken == NONE { RETURN fn::result_ok({ acquired: false }); };
    RETURN fn::result_ok(object::extend($taken, { acquired: true, generation: $generation, until: $lease.until }));
} COMMENT "Bail de l'entraîneur sur le modèle d'une organisation ({ tenant, node, lease_seconds (300 ; 30 à 3 600), writing : clé d'un fichier spam-model/… sur le point d'être écrit (64 non soldées au plus) }) : libre ou échu, génération suivante ; déjà tenu par ce nœud, renouvelé sous la même génération ; tenu par un autre nœud : { acquired: false } ; sinon { acquired: true, generation, until, key, bits, version, object, retired, writing : [{ key, at }] (fichiers annoncés et jamais validés, celui de l'appel compris), ham_samples, spam_samples, trained_at, retrained_at, relabeled_at (étiquette changée : réentraînement complet dû), reset_at } ; MAIL_SPAM_MODEL_NOT_FOUND. Droit : session système, compte de service";

-- ----------------------------------------------------------------------------
-- fn::mail_spam_model_commit
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_spam_model_commit($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        tenant: { checks: [|$v: any| fn::validation_record($v, "auth_organization")], required: true },
        node: { checks: [|$v: any| fn::validation_required_string($v, 1, 128)], required: true },
        generation: { checks: [|$v: any| fn::validation_integer($v, 1, NONE)], required: true },
        version: { checks: [|$v: any| fn::validation_integer($v, 0, NONE)], required: true },
        object: { checks: [|$v: any| fn::validation_record($v, "storage_object")] },
        kind: { checks: [|$v: any| fn::validation_enum($v, ["online", "full"], true)] },
        relabeled_at: { checks: [|$v: any| fn::validation_datetime($v, NONE, NONE)] },
        cleared: { checks: [|$v: any| fn::validation_array_length($v, 0, 64), |$v: any| array::map($v, |$o: any| fn::validation_record($o, "storage_object"))], default: [] },
        abandoned: { checks: [|$v: any| fn::validation_array_of_strings($v, true, 1, 512), |$v: any| fn::validation_array_length($v, 0, 64)], default: [] },
        release: { checks: [|$v: any| fn::validation_boolean($v)], default: false },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid OR ($report.value.object IS NONE) != ($report.value.kind IS NONE) {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: IF $report.valid { { kind: ["object_and_kind"] } } ELSE { $report.by_field } });
    };
    LET $p = $report.value;
    IF !fn::mail_can({ action: "worker" }) { RETURN fn::error_result("MAIL_PERMISSION_DENIED", $p.language, {}); };
    LET $id = fn::mail_spam_model_key($p.tenant);
    LET $now = time::now();
    LET $model = (SELECT version, object, retired, writing, lease FROM ONLY $id);
    IF $model == NONE { RETURN fn::error_result("MAIL_SPAM_MODEL_NOT_FOUND", $p.language, {}); };
    IF $model.lease IS NONE OR $model.lease.node != $p.node OR $model.lease.generation != $p.generation OR $model.lease.until <= $now {
        RETURN fn::error_result("MAIL_SPAM_LEASE_LOST", $p.language, {});
    };
    -- Nouveau fichier : version suivante ; sans fichier (fichiers retirés supprimés, bail rendu) : version inchangée
    LET $next = IF $p.object IS NONE { $model.version } ELSE { $model.version + 1 };
    IF $p.version != $next { RETURN fn::error_result("MAIL_INVALID_PARAMETERS", $p.language, { fields: { version: ["expected"] }, expected: $next }); };
    -- Fichier chiffré du bucket lyxal-mail de l'organisation, disponible
    LET $stored = IF $p.object IS NONE { NONE } ELSE { fn::storage_object_get({ object: <string> $p.object, with_bucket: true }) };
    IF $stored IS NOT NONE {
        IF !$stored.ok OR $stored.data.state != "available" OR $stored.data.bucket_summary.name != "lyxal-mail" OR $stored.data.bucket_summary.tenant != $p.tenant OR !$stored.data.bucket_summary.encrypted {
            RETURN fn::error_result("MAIL_INVALID_PARAMETERS", $p.language, { fields: { object: ["unavailable"] } });
        };
    };
    LET $replaced = IF $p.object IS NONE OR $model.object IS NONE { [] } ELSE { [$model.object] };
    LET $retired = array::complement(array::concat($model.retired, $replaced), $p.cleared);
    -- Validé, ou retrouvé et supprimé par le worker : le fichier n'est plus « en cours d'écriture »
    LET $writing = array::filter($model.writing, |$w| $w.key NOTINSIDE $p.abandoned AND $w.key != $stored.data.key);
    IF array::len($retired) > 64 { RETURN fn::error_result("MAIL_INVALID_PARAMETERS", $p.language, { fields: { cleared: ["retired_full"] } }); };
    LET $written = IF $p.object IS NONE {
        (UPDATE ONLY $id SET retired = $retired, writing = $writing, lease = IF $p.release { NONE } ELSE { lease } WHERE lease.generation = $p.generation RETURN VALUE version)
    } ELSE {
        (UPDATE ONLY $id SET version = $next, object = $p.object, retired = $retired, writing = $writing, trained_at = $now, trained_kind = $p.kind,
            retrained_at = IF $p.kind = "full" { $now } ELSE { retrained_at },
            -- Réentraînement complet : l'étiquette changée qu'il a prise en compte est soldée, une plus récente reste due
            relabeled_at = IF $p.kind = "full" AND relabeled_at = $p.relabeled_at { NONE } ELSE { relabeled_at }, lease = IF $p.release { NONE } ELSE { lease }
            WHERE lease.generation = $p.generation RETURN VALUE version)
    };
    IF $written IS NONE { RETURN fn::error_result("MAIL_SPAM_LEASE_LOST", $p.language, {}); };
    RETURN fn::result_ok({ version: $written, retired: $retired });
} COMMENT "Écrit une version du modèle d'une organisation sous le bail de l'entraîneur ({ tenant, node, generation (fn::mail_spam_model_claim), version : version actuelle + 1 avec object (fichier chiffré du bucket lyxal-mail de l'organisation) et kind (online, full), ou version actuelle sans fichier ; relabeled_at : valeur rendue par le bail, soldée par un réentraînement complet si elle n'a pas changé entre-temps ; cleared : fichiers retirés que le worker a supprimés (64 au plus), abandoned : clés annoncées et jamais validées, dont le fichier est supprimé ou n'a jamais existé (64 au plus), release : bail rendu }) : fichier courant remplacé (l'ancien rangé parmi les fichiers à supprimer), dates d'entraînement, événement mail.spam.model_trained ; compteurs d'échantillons tenus par la garde, jamais écrits ici ; { version, retired } ; MAIL_SPAM_LEASE_LOST (bail échu, repris ou d'une autre génération), MAIL_SPAM_MODEL_NOT_FOUND. Droit : session système, compte de service";

-- ----------------------------------------------------------------------------
-- fn::mail_spam_sent_record
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_spam_sent_record($params: object) {
    LET $sized = fn::validation_array_length($params.items, 1, 500);
    LET $report = fn::validation_checks_report($params, {
        items: IF $sized.valid { array::map($sized.value, |$item: any| fn::validation_checks_report($item, {
            account: fn::validation_record($item.account, "mail_account"),
            hash: fn::mail_spam_hash_check($item.hash)
        })) } ELSE { $sized },
        language: fn::validation_language_code(IF $params.language IS NONE { "fr" } ELSE { $params.language }, false, NONE)
    });
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    IF !fn::mail_can({ action: "worker" }) { RETURN fn::error_result("MAIL_PERMISSION_DENIED", $p.language, {}); };
    LET $accounts = (SELECT id, tenant FROM array::distinct($p.items.account));
    LET $settings = array::map($accounts, |$a| { account: $a.id, tenant: $a.tenant, learning: fn::mail_settings_effective({ tenant: $a.tenant }).spam_learning });
    LET $kept = array::filter($p.items, |$i| (array::find($settings, |$s| $s.account = $i.account)).learning == true);
    FOR $item IN $kept {
        LET $owner = array::find($settings, |$s| $s.account = $item.account);
        fn::mail_spam_reputation_add($owner.tenant, $item.account, [{ hash: $item.hash, kind: "sent_to" }], "ham", 1);
    };
    RETURN fn::result_ok({ recorded: array::len($kept) });
} COMMENT "Destinataires écrits par des comptes, comptés sains dans leur réputation (sorte sent_to, décisions J14, J21 ; { items : 1 à 500 × { account, hash : empreinte de l'adresse du destinataire } }) : écrit par le worker d'envoi au dépôt authentifié ; comptes absents et organisations sans apprentissage ignorés ; { recorded }. Droit : session système, compte de service";
