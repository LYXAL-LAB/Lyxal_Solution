-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- FONCTIONS : anti-spam — apprentissage par les gestes, listes d'expéditeurs, modèle (lot 11)
-- MODULE    : lyxal_mail
-- ============================================================================
-- Fonctions du titulaire et de l'administrateur (plan du lot 11, §4.5, §4.7, §9.2) et aides
-- internes de l'apprentissage, appelées par fn::mail_message_move, _copy, _flags_set et
-- fn::mail_delivery_commit. Les fonctions du worker (préparation du verdict, échantillons,
-- modèle, réputation) sont dans mail_spam_worker.surql ; gardes et compteurs dans
-- mail_spam_guard.surql.

-- ----------------------------------------------------------------------------
-- Aides internes
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_spam_scores_check($scores: any) -> object {
    LET $object = fn::validation_object($scores);
    IF !$object.valid { RETURN $object; };
    LET $entries = object::entries($scores);
    LET $count = fn::validation_array_length($entries, 0, 256);
    IF !$count.valid { RETURN $count; };
    LET $failed = array::find(array::map($entries, |$e| {
        LET $name = fn::validation_regex($e[0], "^[A-Z0-9_]{1,64}$");
        RETURN IF $name.valid { fn::validation_number($e[1], -100, 100) } ELSE { $name };
    }), |$r| !$r.valid);
    RETURN $failed ?? { valid: true, value: $scores, code: NONE, details: {} };
} COMMENT "Interne : contrôle des surcharges de scores d'une organisation (spam_scores : objet de 256 entrées au plus, noms de règles ^[A-Z0-9_]{1,64}$, scores de -100 à 100) par les primitives de lyxal_core ; résultat de lyxal_core (le premier refus)";

DEFINE FUNCTION OVERWRITE fn::mail_spam_keyword_label($previous: array, $next: array) -> option<string> {
    LET $added = array::complement($next, $previous);
    LET $spam = array::any($added, |$k| $k IN ["$junk", "junk"]);
    LET $ham = array::any($added, |$k| $k IN ["$notjunk", "nonjunk"]);
    RETURN IF $spam AND !$ham { "spam" } ELSE IF $ham AND !$spam { "ham" } ELSE { NONE };
} COMMENT "Interne : étiquette apprise d'un changement de mots-clés ($previous, $next, en minuscules) : spam si $junk ou junk (Thunderbird) est ajouté, ham si $notjunk ou nonjunk est ajouté, NONE sinon ou si les deux le sont";

DEFINE FUNCTION OVERWRITE fn::mail_spam_learn($account: object, $settings: object, $items: array) -> object {
    -- Organisation sans apprentissage : aucun échantillon (plan §4.5)
    IF !$settings.spam_learning OR array::len($items) = 0 { RETURN { written: 0 }; };
    -- Un échantillon par contenu, la dernière étiquette du lot l'emporte
    LET $contents = array::distinct($items.content);
    LET $wanted = array::map($contents, |$c| array::last(array::filter($items, |$i| $i.content = $c)));
    LET $keys = array::map($wanted, |$i| fn::mail_spam_sample_key($account.id, $i.content));
    LET $known = (SELECT id, label FROM $keys);
    LET $now = time::now();
    LET $expires = $now + duration::from_days($settings.spam_sample_retention_days);
    LET $written = array::map(<array> (0..array::len($wanted)), |$i| {
        LET $item = $wanted[$i];
        LET $row = array::find($known, |$k| $k.id = $keys[$i]);
        -- Même étiquette : rien à apprendre de nouveau
        IF $row IS NOT NONE AND $row.label = $item.label { RETURN "same"; };
        LET $done = IF $row IS NONE {
            (CREATE ONLY $keys[$i] CONTENT { tenant: $account.tenant, account: $account.id, content: $item.content, label: $item.label, source: $item.source, state: "pending", labeled_at: $now, expires_at: $expires } RETURN VALUE id)
        } ELSE {
            (UPDATE ONLY $keys[$i] SET label = $item.label, source = $item.source, state = "pending", lease = NONE, labeled_at = $now, expires_at = $expires RETURN VALUE id)
        };
        RETURN IF $done IS NONE { NONE } ELSE { "written" };
    });
    IF array::any($written, |$w| $w IS NONE) { THROW "MAIL_WRITE_FORBIDDEN"; };
    RETURN { written: array::len(array::filter($written, |$w| $w = "written")) };
} COMMENT "Interne : écrit un lot d'échantillons d'apprentissage d'un compte ($account : { id, tenant } ; $settings : réglages effectifs de l'organisation ; $items : [{ content, label (ham, spam), source }]) : rien si l'organisation n'apprend pas (spam_learning) ; un échantillon par contenu (la dernière étiquette du lot l'emporte), créé, ou réétiqueté (remis à apprendre, bail levé, échéance repoussée) si l'étiquette change, laissé tel quel sinon ; { written } ; écriture filtrée : THROW MAIL_WRITE_FORBIDDEN (la transaction de l'appelant est annulée)";

DEFINE FUNCTION OVERWRITE fn::mail_spam_gesture($account: object, $rows: array, $target_role: option<string>, $gesture: string) -> object {
    -- Copie hors de Junk, ou déplacement sans Junk de part ni d'autre : rien à lire
    IF $gesture = "copy" AND $target_role != "junk" { RETURN { written: 0 }; };
    LET $junk = (SELECT VALUE id FROM array::distinct($rows.mailbox) WHERE role = "junk");
    IF $target_role != "junk" AND array::len($junk) = 0 { RETURN { written: 0 }; };
    LET $items = array::filter(array::map($rows, |$m| {
        LET $label = IF $target_role = "junk" {
            IF $m.mailbox IN $junk { NONE } ELSE { "spam" }
        } ELSE IF $m.mailbox IN $junk AND $target_role != "trash" { "ham" } ELSE { NONE };
        RETURN IF $label IS NONE { NONE } ELSE { { content: $m.content, label: $label, source: $gesture } };
    }), |$i| $i IS NOT NONE);
    IF array::len($items) = 0 { RETURN { written: 0 }; };
    RETURN fn::mail_spam_learn($account, fn::mail_settings_effective({ tenant: $account.tenant }), $items);
} COMMENT "Interne : apprentissage d'un déplacement ou d'une copie ($account : { id, tenant } ; $rows : messages sources [{ mailbox, content }] ; $target_role : rôle du dossier cible ; $gesture : move ou copy), plan §4.5 : vers un dossier de rôle junk, indésirable (sauf message déjà dans Junk) ; déplacé hors de Junk vers un dossier qui n'est ni junk ni trash, sain ; fn::mail_spam_learn ; { written }";

DEFINE FUNCTION OVERWRITE fn::mail_spam_tenant($tenant: any) -> option<record<auth_organization>> {
    IF $tenant IS NOT NONE { RETURN $tenant; };
    LET $context = fn::auth_context({});
    RETURN IF $context.ok { $context.data.organization } ELSE { NONE };
} COMMENT "Interne : organisation visée ($tenant), ou, absente, organisation de la session ; NONE sans session d'organisation";

DEFINE FUNCTION OVERWRITE fn::mail_spam_sender_scope($account: any, $tenant: any) -> object {
    -- Liste d'un compte (titulaire) ou de l'organisation (gestion) ; compte de la session par défaut
    IF $tenant IS NOT NONE AND $account IS NONE {
        RETURN IF fn::mail_can({ action: "manage", tenant: $tenant }) { { code: NONE, tenant: $tenant, account: NONE, scope_key: "organization" } } ELSE { { code: "MAIL_PERMISSION_DENIED" } };
    };
    IF $tenant IS NOT NONE { RETURN { code: "MAIL_INVALID_PARAMETERS", details: { fields: { tenant: ["account_or_tenant"] } } }; };
    LET $target = fn::mail_session_account($account);
    LET $row = IF $target IS NONE { NONE } ELSE { (SELECT id, tenant, state FROM ONLY $target) };
    IF $row == NONE { RETURN { code: "MAIL_ACCOUNT_NOT_FOUND", details: {} }; };
    IF !fn::mail_can({ action: "mailbox", tenant: $row.tenant, account: $row.id }) { RETURN { code: "MAIL_ACCOUNT_NOT_FOUND", details: {} }; };
    RETURN { code: NONE, tenant: $row.tenant, account: $row.id, scope_key: <string> record::id($row.id) };
} COMMENT "Interne : portée d'une liste d'expéditeurs ($account, $tenant contrôlés) : organisation (tenant seul : mail.domain.manage, sinon MAIL_PERMISSION_DENIED), ou compte (account, ou compte de la session : titulaire, sinon MAIL_ACCOUNT_NOT_FOUND) ; les deux : MAIL_INVALID_PARAMETERS ; { code: NONE, tenant, account, scope_key }, ou { code, details }";

-- ----------------------------------------------------------------------------
-- fn::mail_spam_feedback
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_spam_feedback($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        messages: { checks: [|$v: any| fn::validation_array_length($v, 1, 256), |$v: any| fn::validation_array_unique($v), |$v: any| array::map($v, |$m: any| fn::validation_record($m, "mail_message"))], required: true },
        label: { checks: [|$v: any| fn::validation_enum($v, ["ham", "spam"], true)], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    LET $loaded = fn::mail_messages_load($p.messages, NONE);
    IF $loaded.code IS NOT NONE { RETURN fn::error_result($loaded.code, $p.language, $loaded.details); };
    LET $settings = fn::mail_settings_effective({ tenant: $loaded.account.tenant });
    IF !$settings.spam_learning { RETURN fn::error_result("MAIL_SPAM_LEARNING_DISABLED", $p.language, {}); };
    LET $learned = fn::mail_spam_learn($loaded.account, $settings, array::map($loaded.rows, |$m| { content: $m.content, label: $p.label, source: "feedback" }));
    RETURN fn::result_ok({ recorded: $learned.written });
} COMMENT "Retour du titulaire sur des messages d'un même compte ({ messages : 1 à 256 identifiants, label : ham ou spam }) : un échantillon par contenu, créé ou réétiqueté (fn::mail_spam_learn) ; { recorded : échantillons écrits (une étiquette inchangée n'est pas réécrite) } ; MAIL_SPAM_LEARNING_DISABLED si l'organisation n'apprend pas ; MAIL_MESSAGE_NOT_FOUND, MAIL_ACCOUNT_DISABLED, MAIL_ACCOUNT_DELETING. Droit : titulaire du compte";

-- ----------------------------------------------------------------------------
-- fn::mail_spam_sender_list
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_spam_sender_list($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        account: { checks: [|$v: any| fn::validation_record($v, "mail_account")] },
        tenant: { checks: [|$v: any| fn::validation_record($v, "auth_organization")] },
        kind: { checks: [|$v: any| fn::validation_enum($v, ["allow", "block"], true)] },
        cursor: { checks: [|$v: any| fn::validation_record($v, "mail_spam_sender")] },
        limit: { checks: [|$v: any| fn::validation_integer($v, 1, 500)], default: 100 },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    LET $scope = fn::mail_spam_sender_scope($p.account, $p.tenant);
    IF $scope.code IS NOT NONE { RETURN fn::error_result($scope.code, $p.language, $scope.details ?? {}); };
    LET $rows = (SELECT id, kind, value, created_at FROM mail_spam_sender
        WHERE tenant = $scope.tenant AND scope_key = $scope.scope_key AND ($p.kind IS NONE OR kind = $p.kind) AND ($p.cursor IS NONE OR id > $p.cursor)
        ORDER BY id LIMIT $p.limit + 1);
    LET $items = array::slice($rows, 0, $p.limit);
    RETURN fn::result_ok({
        items: array::map($items, |$r| { entry: $r.id, kind: $r.kind, value: $r.value, created_at: $r.created_at }),
        cursor: IF array::len($rows) > $p.limit { array::last($items).id } ELSE { NONE }
    });
} COMMENT "Expéditeurs approuvés et bloqués d'un compte ({ account (absent : compte de la session) }) ou de l'organisation ({ tenant }) ; kind (allow, block : filtre), cursor (dernière entrée de la page précédente), limit (100 ; 500 au plus) ; triés par identifiant (ordre de création) ; { items : [{ entry, kind, value, created_at }], cursor (NONE à la fin) }. Droit : titulaire du compte ; mail.domain.manage pour la liste de l'organisation";

-- ----------------------------------------------------------------------------
-- fn::mail_spam_sender_add
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_spam_sender_add($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        account: { checks: [|$v: any| fn::validation_record($v, "mail_account")] },
        tenant: { checks: [|$v: any| fn::validation_record($v, "auth_organization")] },
        kind: { checks: [|$v: any| fn::validation_enum($v, ["allow", "block"], true)], required: true },
        value: { checks: [|$v: any| fn::validation_required_string($v, 3, 254)], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    -- Adresse (local@domaine) ou domaine (@domaine), contrôlés par le Core puis mis en minuscules ; le
    -- domaine est un nom DNS en ASCII, seule forme comparée à la réception
    LET $text = fn::sanitize_trim($p.value);
    LET $address = IF string::starts_with($text, "@") { { valid: true, value: $text } } ELSE { fn::validation_email($text, 254) };
    LET $domain = IF $address.valid { array::last(string::split($address.value, "@")) } ELSE { NONE };
    LET $checked = IF $address.valid { fn::validation_dns_name($domain, false, false, NONE) } ELSE { $address };
    IF !$checked.valid { RETURN fn::error_result("MAIL_SPAM_SENDER_INVALID", $p.language, { code: $checked.code }); };
    LET $normalized = fn::sanitize_lowercase(string::concat(string::slice($address.value, 0, string::len($address.value) - string::len($domain)), $checked.value));
    LET $scope = fn::mail_spam_sender_scope($p.account, $p.tenant);
    IF $scope.code IS NOT NONE { RETURN fn::error_result($scope.code, $p.language, $scope.details ?? {}); };
    IF array::len(SELECT VALUE id FROM mail_spam_sender WHERE tenant = $scope.tenant AND scope_key = $scope.scope_key AND value = $normalized LIMIT 1) > 0 {
        RETURN fn::error_result("MAIL_SPAM_SENDER_EXISTS", $p.language, {});
    };
    LET $limit = IF $scope.account IS NONE { 5000 } ELSE { 500 };
    IF count(SELECT VALUE id FROM mail_spam_sender WHERE tenant = $scope.tenant AND scope_key = $scope.scope_key) >= $limit {
        RETURN fn::error_result("MAIL_SPAM_SENDER_LIMIT", $p.language, { limit: $limit });
    };
    LET $created = (CREATE ONLY type::record("mail_spam_sender", string::concat("s", string::replace(<string> rand::uuid::v7(), "-", ""))) CONTENT {
        tenant: $scope.tenant, account: $scope.account, kind: $p.kind, value: $normalized
    } RETURN id, kind, value, created_at);
    IF $created == NONE { RETURN fn::error_result("MAIL_WRITE_FORBIDDEN", $p.language, { table: "mail_spam_sender" }); };
    RETURN fn::result_ok({ entry: $created.id, kind: $created.kind, value: $created.value, created_at: $created.created_at });
} COMMENT "Ajoute un expéditeur à la liste d'un compte ({ account (absent : compte de la session) }) ou de l'organisation ({ tenant }) : kind (allow : approuvé, ne vaut que pour un expéditeur authentifié ; block : bloqué), value (adresse nom@domaine ou domaine @domaine, contrôlés par lyxal_core, rangés en minuscules ; domaine accentué refusé, à écrire sous sa forme ASCII xn--…) ; { entry, kind, value, created_at } ; MAIL_SPAM_SENDER_INVALID, MAIL_SPAM_SENDER_EXISTS (même valeur dans la liste, approuvée ou bloquée), MAIL_SPAM_SENDER_LIMIT (500 par compte, 5 000 pour l'organisation, décision J13). Droit : titulaire du compte ; mail.domain.manage pour la liste de l'organisation";

-- ----------------------------------------------------------------------------
-- fn::mail_spam_sender_remove
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_spam_sender_remove($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        entry: { checks: [|$v: any| fn::validation_record($v, "mail_spam_sender")], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    -- Lecture sous les droits de la table : une entrée d'une autre liste est invisible
    LET $row = (SELECT id, tenant, account FROM ONLY $p.entry);
    IF $row == NONE { RETURN fn::error_result("MAIL_SPAM_SENDER_NOT_FOUND", $p.language, {}); };
    LET $deleted = (DELETE ONLY $row.id RETURN BEFORE);
    IF $deleted == NONE { RETURN fn::error_result("MAIL_WRITE_FORBIDDEN", $p.language, { table: "mail_spam_sender" }); };
    RETURN fn::result_ok({ entry: $deleted.id });
} COMMENT "Retire une entrée d'une liste d'expéditeurs ({ entry }) ; { entry } ; MAIL_SPAM_SENDER_NOT_FOUND (absente ou d'une liste que l'appelant ne voit pas). Droit : titulaire du compte ; mail.domain.manage pour la liste de l'organisation";

-- ----------------------------------------------------------------------------
-- fn::mail_spam_model_status
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_spam_model_status($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        tenant: { checks: [|$v: any| fn::validation_record($v, "auth_organization")] },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    LET $tenant = fn::mail_spam_tenant($p.tenant);
    IF $tenant IS NONE OR !fn::mail_can({ action: "manage", tenant: $tenant }) { RETURN fn::error_result("MAIL_PERMISSION_DENIED", $p.language, {}); };
    LET $model = (SELECT version, object, ham_samples, spam_samples, trained_at, retrained_at, reset_at FROM ONLY fn::mail_spam_model_key($tenant));
    IF $model == NONE { RETURN fn::error_result("MAIL_SPAM_MODEL_NOT_FOUND", $p.language, {}); };
    LET $min = fn::mail_settings_effective({ tenant: $tenant }).spam_min_samples;
    RETURN fn::result_ok(object::extend(object::remove($model, "object"), { active: fn::mail_spam_model_active($model, $min) }));
} COMMENT "État du modèle anti-spam d'une organisation ({ tenant (absent : organisation de la session) }) : { active, version, ham_samples, spam_samples, trained_at, retrained_at, reset_at } (jamais la clé, le fichier ni le bail) ; MAIL_SPAM_MODEL_NOT_FOUND tant qu'aucun échantillon ni clé n'a été écrit. Droit : mail.domain.manage";

DEFINE FUNCTION OVERWRITE fn::mail_spam_model_active($model: object, $min_samples: int) -> bool {
    RETURN $model.version > 0 AND $model.object IS NOT NONE AND $model.ham_samples >= $min_samples AND $model.spam_samples >= $min_samples;
} COMMENT "Interne : vrai si le classifieur d'une organisation est employé : modèle entraîné depuis la dernière remise à zéro (version positive et fichier courant présent ; une remise à zéro retire le fichier et garde la version) et au moins spam_min_samples échantillons sains et autant d'indésirables";

-- ----------------------------------------------------------------------------
-- fn::mail_spam_model_reset
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_spam_model_reset($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        tenant: { checks: [|$v: any| fn::validation_record($v, "auth_organization")] },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    LET $tenant = fn::mail_spam_tenant($p.tenant);
    IF $tenant IS NONE OR !fn::mail_can({ action: "manage", tenant: $tenant }) { RETURN fn::error_result("MAIL_PERMISSION_DENIED", $p.language, {}); };
    LET $key = fn::mail_spam_model_key($tenant);
    LET $model = (SELECT id, object, retired, ham_samples, spam_samples FROM ONLY $key);
    IF $model == NONE { RETURN fn::error_result("MAIL_SPAM_MODEL_NOT_FOUND", $p.language, {}); };
    -- Échantillons et réputation de l'organisation effacés (compteurs du modèle remis à zéro par
    -- la garde ; l'administrateur ne les lit pas, M11 : leur nombre est celui des compteurs), puis
    -- clé, fichier et bail retirés ; la version ne recule pas (cache des nœuds)
    DELETE mail_spam_sample WHERE tenant = $tenant;
    DELETE mail_spam_reputation WHERE tenant = $tenant;
    LET $retired = array::concat($model.retired, IF $model.object IS NONE { [] } ELSE { [$model.object] });
    LET $reset = (UPDATE ONLY $key SET key = NONE, object = NONE, retired = $retired, lease = NONE, trained_at = NONE, retrained_at = NONE, trained_kind = NONE,
        bits = fn::mail_settings_effective({ tenant: $tenant }).spam_model_bits, reset_at = time::now() RETURN VALUE reset_at);
    IF $reset IS NONE { RETURN fn::error_result("MAIL_WRITE_FORBIDDEN", $p.language, { table: "mail_spam_model" }); };
    RETURN fn::result_ok({ reset: true, samples: $model.ham_samples + $model.spam_samples, reset_at: $reset });
} COMMENT "Remise à zéro du modèle anti-spam d'une organisation ({ tenant (absent : organisation de la session) }) : échantillons et réputation de l'organisation effacés, clé de hachage, fichier courant (rangé parmi les fichiers à supprimer par le worker) et bail retirés, taille de la table reprise du réglage de l'installation ; la version ne recule pas ; une nouvelle clé est posée au prochain entraînement ; événement mail.spam.model_reset ; { reset, samples (échantillons effacés), reset_at } ; MAIL_SPAM_MODEL_NOT_FOUND. Droit : mail.domain.manage";
