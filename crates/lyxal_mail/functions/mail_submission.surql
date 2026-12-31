-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- FONCTIONS : envoi — droit d'expéditeur, dépôt (contrat public), lecture, annulation
-- MODULE    : lyxal_mail
-- ============================================================================
-- Chemin d'un dépôt (plan du lot 6, §8.5 et §12, décision E19, solution B) :
-- fn::mail_submission_begin (session de l'appelant : droit, expéditeur, limites ; envoi pending
-- et compteurs d'envoi pris par l'événement de création) → écriture chiffrée du fichier par
-- lyxal_storage (StorageService::put, bucket lyxal-mail de l'organisation, clé rendue) →
-- fn::mail_submission_commit (fichier contrôlé, destinataires mis en file, en une transaction).
-- L'écriture et le contrôle du fichier demandent les droits du stockage : pour un dépôt
-- authentifié, l'hôte les fait sous sa session système ; un module les fait sous la session
-- système de son hôte (ou un compte de service qui a aussi storage.worker). Le droit
-- d'expéditeur (§8.3) est une seule règle (fn::mail_sender_allowed), appelée par
-- fn::mail_sender_check, par fn::mail_submission_begin et par la garde de mail_submission.
-- Contrat public stable pour les autres modules (lyxal_notification, lyxal_calendar) : origine
-- module, fn::mail_submission_begin / _commit / _abort / _get / _cancel, issue par les événements
-- mail.submission.* ; aucune dépendance Cargo.

-- ----------------------------------------------------------------------------
-- Règles internes : droit d'expéditeur, expéditeurs des modules, préfixe réservé, compteurs
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_absent() -> object {
    RETURN fn::validation_optional_string(NONE, NONE, NONE);
} COMMENT "Interne : résultat de lyxal_core d'un champ facultatif absent (valide, valeur NONE), pour fn::validation_checks_report";

DEFINE FUNCTION OVERWRITE fn::mail_sender_allowed($tenant: record<auth_organization>, $account: option<record<mail_account>>, $addresses: array) -> array {
    LET $domains = (SELECT name, subaddress_separator FROM mail_domain WHERE tenant = $tenant AND state = "active");
    RETURN array::map($addresses, |$raw| {
        -- Expéditeur vide (MAIL FROM:<>, accusés de lecture RFC 8098) : permis
        IF $raw IS NONE OR $raw = "" { RETURN true; };
        IF $account IS NONE OR !type::is_string($raw) { RETURN false; };
        LET $address = fn::sanitize_lowercase(fn::sanitize_trim($raw));
        LET $parts = string::split($address, "@");
        IF array::len($parts) != 2 { RETURN false; };
        LET $domain = array::find($domains, |$d| $d.name = $parts[1]);
        IF $domain IS NONE { RETURN false; };
        -- Adresse exacte, sinon sans sa sous-adresse si le domaine en a (moi+liste → moi)
        LET $exact = (SELECT kind, account, senders, state FROM ONLY mail_address WHERE address = $address LIMIT 1);
        LET $plain = IF $exact IS NONE AND $domain.subaddress_separator IS NOT NONE AND string::contains($parts[0], $domain.subaddress_separator) {
            (SELECT kind, account, senders, state FROM ONLY mail_address WHERE address = string::concat(string::split($parts[0], $domain.subaddress_separator)[0], "@", $parts[1]) LIMIT 1)
        } ELSE { NONE };
        LET $row = $exact ?? $plain;
        RETURN $row IS NOT NONE AND $row.state = "active"
            AND (($row.kind = "account" AND $row.account = $account) OR ($row.kind = "alias" AND $row.senders CONTAINS $account));
    });
} COMMENT "Interne : règle unique du droit d'envoyer sous une adresse (§8.3, décision E15), pour chaque adresse de $addresses : vrai pour l'expéditeur vide (\"\") ; sinon adresse d'un domaine de courrier actif de l'organisation $tenant, inscrite et active, du compte $account (adresse du compte) ou d'un alias dont la liste senders nomme ce compte ; une sous-adresse vaut son adresse de base si le domaine a un séparateur. Casse ignorée. Lue sous les droits de l'appelant (domaines et adresses visibles d'un compte qui a mail.send) ou de la base (garde)";

DEFINE FUNCTION OVERWRITE fn::mail_module_sender_tenant($address: string) -> option<record<auth_organization>> {
    LET $parts = string::split(fn::sanitize_lowercase(fn::sanitize_trim($address)), "@");
    IF array::len($parts) != 2 { RETURN NONE; };
    LET $domain = (SELECT tenant, state, module_senders FROM ONLY mail_domain WHERE name = $parts[1] LIMIT 1);
    RETURN IF $domain IS NOT NONE AND $domain.state = "active" AND $domain.module_senders CONTAINS $parts[0] { $domain.tenant } ELSE { NONE };
} COMMENT "Interne : organisation du domaine de courrier actif dont la liste module_senders contient la partie locale de $address (expéditeur d'un module, §12.3) ; NONE sinon";

DEFINE FUNCTION OVERWRITE fn::mail_local_part_refusal($domain: record<mail_domain>, $local_part: string) -> option<string> {
    IF string::starts_with($local_part, "rp=") { RETURN "MAIL_ADDRESS_RESERVED"; };
    LET $row = (SELECT module_senders, dmarc_report_local, tls_report_local FROM ONLY $domain);
    IF $local_part IN [$row.dmarc_report_local, $row.tls_report_local] { RETURN "MAIL_REPORT_ADDRESS_CONFLICT"; };
    RETURN IF $row.module_senders CONTAINS $local_part { "MAIL_MODULE_SENDER_CONFLICT" } ELSE { NONE };
} COMMENT "Interne : refus d'une partie locale d'adresse inscrite sur le domaine : MAIL_ADDRESS_RESERVED (préfixe rp= des adresses de retour, §11), MAIL_REPORT_ADDRESS_CONFLICT (adresse de rapport du domaine, sous-lot 7a), MAIL_MODULE_SENDER_CONFLICT (expéditeur des modules du domaine, §12.3) ; NONE sinon";

DEFINE FUNCTION OVERWRITE fn::mail_send_counters($submission: object, $settings: object) -> array {
    LET $day = time::format($submission.created_at, "%Y%m%d");
    LET $hour = time::format($submission.created_at, "%Y%m%d%H");
    LET $day_end = <datetime> string::concat(time::format($submission.created_at, "%Y-%m-%d"), "T00:00:00Z") + 2d;
    LET $hour_end = <datetime> string::concat(time::format($submission.created_at, "%Y-%m-%dT%H"), ":00:00Z") + 1h + 1d;
    LET $account = IF $submission.account IS NONE { NONE } ELSE { <string> record::id($submission.account) };
    LET $tenant = <string> record::id($submission.tenant);
    LET $counter = |$kind: string, $scope: string, $window: string, $amount: int, $limit: int, $expires: datetime| {
        id: type::record("mail_send_counter", string::concat($kind, "_", $scope, "_", $window)), kind: $kind, amount: $amount, limit: $limit, expires_at: $expires,
        tenant: $submission.tenant, account: IF $kind IN ["account_messages", "account_recipients"] { $submission.account } ELSE { NONE }
    };
    -- Module au nom d'une personne : ses limites, pas celle des modules
    RETURN IF $submission.origin = "submission" OR ($submission.origin = "module" AND $account IS NOT NONE) {
        [
            $counter("account_messages", $account, $day, 1, $settings.send_messages_per_day, $day_end),
            $counter("account_recipients", $account, $day, $submission.recipient_count, $settings.send_recipients_per_day, $day_end)
        ]
    } ELSE IF $submission.origin = "module" {
        [$counter("module_messages", $tenant, $hour, 1, $settings.module_messages_per_hour, $hour_end)]
    } ELSE IF $submission.origin = "forward" OR ($submission.origin = "redirect" AND fn::mail_redirect_external($submission.pending_recipients.domain)) {
        [$counter("forward_messages", $tenant, $day, 1, $settings.forward_messages_per_day, $day_end)]
    } ELSE IF $submission.origin = "vacation" {
        [$counter("account_messages", $account, $day, 1, $settings.send_messages_per_day, $day_end)]
    } ELSE IF $submission.origin = "report" {
        [$counter("report_messages", $tenant, $day, 1, $settings.report_messages_per_day, $day_end)]
    } ELSE { [] };
} COMMENT "Interne : compteurs d'envoi que prend un envoi ($submission : origin, account, tenant, recipient_count, pending_recipients, created_at ; $settings : réglages effectifs de l'organisation) : [{ id, kind, amount, limit, expires_at }] ; dépôt authentifié, ou module au nom d'une personne : messages et destinataires du compte par jour UTC ; module en son nom : messages des modules de l'organisation par heure UTC ; transfert, et redirection d'un script Sieve vers l'extérieur de l'installation : transferts de l'organisation par jour UTC ; réponse d'absence d'un script : messages du compte par jour UTC ; rapport émis (sous-lot 7c) : messages de rapport par jour UTC, limite report_messages_per_day de l'installation, compteur tenu sous l'organisation du domaine expéditeur ([reports] from, un seul pour l'installation) ; avis, redirection entre comptes de l'installation : aucun. Fenêtre gardée un jour de plus, puis purgée";

DEFINE FUNCTION OVERWRITE fn::mail_redirect_external($domains: array) -> bool {
    LET $wanted = array::distinct($domains);
    RETURN array::len(SELECT VALUE id FROM mail_domain WHERE name IN $wanted AND state = "active") < array::len($wanted);
} COMMENT "Interne : vrai si un des domaines de destinataires ($domains, en minuscules) n'est pas un domaine de courrier actif de l'installation (redirection d'un script Sieve vers l'extérieur, décision V7)";

DEFINE FUNCTION OVERWRITE fn::mail_send_counter_take($counters: array) -> option<string> {
    LET $over = array::find($counters, |$c| ((SELECT VALUE count FROM ONLY $c.id) ?? 0) + $c.amount > $c.limit);
    IF $over IS NOT NONE { RETURN $over.kind; };
    FOR $c IN $counters {
        UPSERT $c.id SET tenant = $c.tenant, account = $c.account, kind = $c.kind, count = (count ?? 0) + $c.amount, expires_at = expires_at ?? $c.expires_at;
    };
    RETURN NONE;
} COMMENT "Interne : prend les compteurs d'envoi ($counters, de fn::mail_send_counters) ; sans rien écrire, rend la sorte du premier compteur dont la limite serait dépassée ; NONE quand tous sont pris. Appelée par l'événement de création d'un envoi (droits de la base)";

DEFINE FUNCTION OVERWRITE fn::mail_send_counter_release($counters: array) -> none {
    FOR $c IN $counters {
        IF record::exists($c.id) { UPDATE $c.id SET count = math::max([0, count - $c.amount]); };
    };
    RETURN NONE;
} COMMENT "Interne : rend les compteurs d'envoi pris par un dépôt abandonné ($counters) ; un compteur purgé (fenêtre passée) est ignoré";

DEFINE FUNCTION OVERWRITE fn::mail_submission_recipient_check($recipient: any) -> object {
    RETURN fn::validation_fields_execute($recipient, {
        address: { checks: [|$v: any| fn::validation_email($v, 254)], required: true },
        notify: { checks: [
            |$v: any| fn::validation_array_length($v, 1, 4),
            |$v: any| array::map($v, |$word: any| fn::validation_enum($word, ["never", "success", "failure", "delay"], false)),
            |$v: any| fn::validation_array_unique($v)
        ] },
        orcpt: { checks: [|$v: any| fn::validation_optional_string($v, 1, 500)] }
    }, "reject");
} COMMENT "Interne : contrôle d'un destinataire d'un dépôt par lyxal_core ({ address : adresse e-mail de 254 caractères au plus ; notify : 1 à 4 mots distincts parmi never, success, failure, delay ; orcpt : 500 caractères au plus }), clés inconnues refusées ; rapport de fn::validation_fields_execute";

-- ----------------------------------------------------------------------------
-- fn::mail_sender_check
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_sender_check($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        addresses: { checks: [
            |$v: any| fn::validation_array_length($v, 1, 10),
            |$v: any| array::map($v, |$a: any| IF $a = "" { fn::validation_optional_string($a, 0, 0) } ELSE { fn::validation_email($a, 254) })
        ], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    LET $account = fn::mail_session_account(NONE);
    LET $row = IF $account IS NONE { NONE } ELSE { (SELECT tenant, state FROM ONLY $account) };
    IF $row == NONE OR !fn::mail_can({ action: "send", tenant: $row.tenant }) { RETURN fn::error_result("MAIL_PERMISSION_DENIED", $p.language, {}); };
    LET $allowed = IF $row.state = "active" { fn::mail_sender_allowed($row.tenant, $account, $p.addresses) } ELSE { array::map($p.addresses, |$a| false) };
    LET $refused = array::filter(array::map($allowed, |$ok, $rank| IF $ok { NONE } ELSE { $rank }), |$rank| $rank IS NOT NONE);
    RETURN fn::result_ok({ allowed: array::len($refused) = 0, refused: $refused });
} COMMENT "Droit du compte de la session d'envoyer sous des adresses ({ addresses : 1 à 10 adresses, \"\" pour l'expéditeur vide }) : règle du §8.3 (adresses du compte, sous-adresses, alias qui le nomment dans senders, domaines actifs de son organisation) ; compte désactivé : tout refusé ; { allowed, refused : rangs refusés } (aucune adresse rendue). Appelée à MAIL FROM et sur From, Sender, Resent-From, Resent-Sender. Droit : mail.send (compte de la session)";

-- ----------------------------------------------------------------------------
-- fn::mail_submission_begin
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_submission_begin($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        origin: { checks: [|$v: any| fn::validation_enum($v, ["submission", "module", "forward", "dsn", "redirect", "vacation", "report"], true)], default: "submission" },
        from: { checks: [|$v: any| IF $v = "" { fn::validation_optional_string($v, 0, 0) } ELSE { fn::validation_email($v, 254) }], required: true },
        header_from: { checks: [|$v: any| fn::validation_array_length($v, 1, 10), |$v: any| array::map($v, |$a: any| fn::validation_email($a, 254))], required: true },
        recipients: { checks: [|$v: any| fn::validation_array_length($v, 1, 1000), |$v: any| array::map($v, |$r: any| fn::mail_submission_recipient_check($r))], required: true },
        size: { checks: [|$v: any| fn::validation_integer($v, 1, 5368709120)], required: true },
        smtputf8: { checks: [|$v: any| fn::validation_boolean($v)], default: false },
        eight_bit: { checks: [|$v: any| fn::validation_boolean($v)], default: false },
        dsn: { checks: [|$v: any| fn::validation_fields_execute($v, {
            ret: { checks: [|$r: any| fn::validation_enum($r, ["hdrs", "full"], false)], default: "hdrs" },
            envid: { checks: [|$e: any| fn::validation_optional_string($e, 1, 100)] }
        }, "reject")], default: {} },
        client_reference: { checks: [|$v: any| fn::validation_identifier($v, 1, 128)] },
        return_token: { checks: [|$v: any| fn::validation_regex($v, "^[0-9a-hjkmnp-tv-z]{26}$")] },
        prefix: { checks: [|$v: any| fn::validation_max_length($v, 16384)] },
        forward: { checks: [|$v: any| fn::validation_fields_execute($v, {
            envelope_from: { checks: [|$a: any| fn::validation_email($a, 254)] },
            spf: { checks: [|$s: any| fn::validation_enum($s, ["none", "neutral", "pass", "fail", "softfail", "temperror", "permerror"], true)], required: true },
            envelope_dkim: { checks: [|$b: any| fn::validation_boolean($b)], required: true }
        }, "reject")] },
        tenant: { checks: [|$v: any| fn::validation_record($v, "auth_organization")] },
        account: { checks: [|$v: any| fn::validation_record($v, "mail_account")] },
        identity: { checks: [|$v: any| fn::validation_record($v, "auth_identity")] },
        idempotency_key: { checks: [|$v: any| fn::validation_regex($v, "^[0-9a-f]{64}$")] },
        require_tls: { checks: [|$v: any| fn::validation_boolean($v)], default: false },
        tls_required_no: { checks: [|$v: any| fn::validation_boolean($v)], default: false },
        jmap: { checks: [|$v: any| fn::validation_fields_execute($v, {
            email_id: { checks: [|$e: any| fn::validation_required_string($e, 1, 64)], required: true },
            sender_identity: { checks: [|$i: any| fn::validation_required_string($i, 1, 64)], required: true },
            from: { checks: [|$f: any| fn::validation_array_length($f, 1, 10), |$f: any| array::map($f, |$a: any| fn::validation_email($a, 254))], required: true },
            parameters: { checks: [|$o: any| fn::validation_object($o)] },
            hold: { checks: [|$h: any| fn::validation_fields_execute($h, {
                request: { checks: [|$r: any| fn::validation_required_string($r, 1, 64)], required: true },
                seconds: { checks: [|$s: any| fn::validation_integer($s, 0, NONE)] },
                until: { checks: [|$d: any| fn::validation_datetime($d, NONE, NONE)] }
            }, "reject")] }
        }, "reject")] },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    -- Expéditeur vide : "" (rendu NONE par lyxal_core)
    LET $p = object::extend($report.value, { from: $report.value.from ?? "" });
    LET $invalid = |$field: string, $reason: string| fn::error_result("MAIL_INVALID_PARAMETERS", $p.language, { fields: object::from_entries([[$field, [$reason]]]) });
    -- Champs propres à une origine : jeton et préfixe d'un envoi du compte de service (le worker
    -- prépare les autres envois, §8.5), référence d'un module, réception d'origine d'un transfert ou
    -- d'une redirection, organisation d'un avis, compte d'une redirection ou d'une réponse d'absence
    LET $worker_origin = $p.origin IN ["forward", "dsn", "redirect", "vacation"];
    IF !$worker_origin AND $p.return_token IS NOT NONE { RETURN $invalid("return_token", "worker_only"); };
    IF !$worker_origin AND $p.prefix IS NOT NONE { RETURN $invalid("prefix", "worker_only"); };
    -- Rapport émis (sous-lot 7c) : clé d'idempotence exigée, préparé par le worker (signature DKIM)
    LET $keyed = $worker_origin OR $p.origin = "report";
    IF $p.origin != "module" AND ($p.idempotency_key IS NOT NONE) != $keyed { RETURN $invalid("idempotency_key", IF $keyed { "required" } ELSE { "worker_only" }); };
    IF $p.client_reference IS NOT NONE AND $p.origin != "module" { RETURN $invalid("client_reference", "module_only"); };
    IF ($p.forward IS NOT NONE) != ($p.origin IN ["forward", "redirect"]) { RETURN $invalid("forward", "forward_or_redirect_only"); };
    IF $p.identity IS NOT NONE AND $p.origin != "module" { RETURN $invalid("identity", "module_only"); };
    IF ($p.tenant IS NOT NONE) != ($p.origin = "dsn" OR $p.identity IS NOT NONE) { RETURN $invalid("tenant", "dsn_or_identity_only"); };
    IF ($p.account IS NOT NONE) != ($p.origin IN ["redirect", "vacation"]) { RETURN $invalid("account", IF $p.origin IN ["redirect", "vacation"] { "required" } ELSE { "redirect_or_vacation_only" }); };
    IF ($p.from = "") != ($p.origin IN ["dsn", "vacation"]) AND $p.origin != "submission" { RETURN $invalid("from", IF $p.origin IN ["dsn", "vacation"] { "empty_required" } ELSE { "required" }); };
    IF ($p.origin IN ["forward", "redirect"]) != ($p.return_token IS NOT NONE) AND $worker_origin { RETURN $invalid("return_token", "forward_or_redirect_only"); };
    IF array::any($p.recipients, |$r| $r.notify IS NOT NONE AND $r.notify.map(|$w| fn::sanitize_lowercase($w)) CONTAINS "never" AND array::len($r.notify) > 1) { RETURN $invalid("recipients", "notify_never_alone"); };
    -- REQUIRETLS et TLS-Required: No (RFC 8689, sous-lot 7f) : exclusifs (§4.1 : l'en-tête est
    -- ignoré sous REQUIRETLS) ; l'en-tête n'est honoré que pour un dépôt authentifié (W13) ; un
    -- rapport émis n'exige pas TLS
    IF $p.require_tls AND $p.tls_required_no { RETURN $invalid("tls_required_no", "require_tls_exclusive"); };
    IF $p.tls_required_no AND $p.origin != "submission" { RETURN $invalid("tls_required_no", "submission_only"); };
    IF $p.require_tls AND $p.origin = "report" { RETURN $invalid("require_tls", "not_allowed"); };
    IF $p.jmap IS NOT NONE AND $p.origin != "submission" { RETURN $invalid("jmap", "submission_only"); };
    IF $p.jmap.hold IS NOT NONE AND ($p.jmap.hold.seconds IS NONE) = ($p.jmap.hold.until IS NONE) { RETURN $invalid("jmap", "hold_seconds_or_until"); };
    LET $sender = IF $p.from = "" { NONE } ELSE { fn::sanitize_lowercase(fn::sanitize_trim($p.from)) };
    LET $header_from = array::distinct(array::map($p.header_from, |$a| fn::sanitize_lowercase(fn::sanitize_trim($a))));
    -- Appelant, organisation et compte selon l'origine, puis droit d'expéditeur
    LET $origin = fn::mail_submission_origin($p.origin, $sender, $header_from, $p.tenant, $p.account, $p.identity);
    IF $origin.error IS NOT NONE { RETURN fn::error_result($origin.error, $p.language, $origin.details); };
    LET $settings = fn::mail_settings_effective({ tenant: $origin.tenant });
    LET $max_recipients = IF $p.origin = "submission" { $settings.send_recipients_per_message } ELSE IF $p.origin = "forward" { 10 } ELSE IF $p.origin IN ["redirect", "vacation", "report"] { 1 } ELSE { 100 };
    IF array::len($p.recipients) > $max_recipients { RETURN fn::error_result("MAIL_SUBMISSION_TOO_MANY_RECIPIENTS", $p.language, { max_recipients: $max_recipients }); };
    IF $p.size > $settings.max_message_bytes { RETURN fn::error_result("MAIL_MESSAGE_TOO_LARGE", $p.language, { size: $p.size, max_message_bytes: $settings.max_message_bytes }); };
    -- Déjà déposé sous la même clé, par le même compte de la même organisation (nouvel essai, remise reprise) :
    -- envoi en file rendu tel quel, sans second envoi ni compteur pris ; dépôt resté pending (essai
    -- interrompu) : abandonné (compteurs rendus par l'événement), puis refait
    LET $known = IF $p.idempotency_key IS NONE { [] } ELSE {
        (SELECT id, tenant, account, state, content, envelope_from, recipient_count, queued_at, pending_expires_at FROM mail_submission
            WHERE idempotency_key = $p.idempotency_key AND origin = $p.origin AND aborted_at IS NONE)
            .filter(|$one| $one.tenant = $origin.tenant AND $one.account = $origin.account)
    };
    LET $kept = array::find($known, |$k| $k.state != "pending");
    IF $kept IS NOT NONE {
        RETURN fn::result_ok({
            submission: $kept.id, tenant: $kept.tenant, bucket_name: "lyxal-mail", key: $kept.content.key, max_size: $settings.max_message_bytes,
            return_address: $kept.envelope_from, expires_at: $kept.pending_expires_at,
            queued: { submission: $kept.id, recipients: $kept.recipient_count, queued_at: $kept.queued_at }
        });
    };
    IF array::len($known) > 0 {
        LET $released = (UPDATE $known.id SET aborted_at = time::now() RETURN VALUE id);
        IF array::len($released) != array::len($known) { RETURN fn::error_result("MAIL_WRITE_FORBIDDEN", $p.language, { table: "mail_submission" }); };
    };
    LET $now = time::now();
    -- Envoi JMAP (sous-lot 12f) : Email et identité du compte, départ demandé
    LET $jmap = IF $p.jmap IS NONE { {} } ELSE { fn::mail_submission_jmap($origin.account, $p.jmap, $now) };
    IF $jmap.error IS NOT NONE { RETURN fn::error_result($jmap.error, $p.language, $jmap.details); };
    -- Clé s<UUID v7 en hexadécimal> : ordonnée par le temps, écrite sans échappement dans un identifiant
    LET $key = string::concat("s", string::replace(<string> rand::uuid::v7(), "-", ""));
    LET $row = {
        tenant: $origin.tenant, origin: $p.origin, account: $origin.account, owner: $origin.owner, sender: $sender, header_from: $header_from,
        client_reference: $p.client_reference, content: { key: string::concat("queue/", $key, ".eml"), size: $p.size },
        smtputf8: $p.smtputf8, eight_bit: $p.eight_bit, dsn: { ret: fn::sanitize_lowercase($p.dsn.ret), envid: $p.dsn.envid }, forward: $p.forward,
        require_tls: $p.require_tls, tls_required_no: $p.tls_required_no,
        pending_recipients: array::map($p.recipients, |$r| {
            LET $at = string::split($r.address, "@");
            LET $domain = fn::sanitize_lowercase(array::last($at));
            RETURN { address: string::concat(array::join(array::slice($at, 0, array::len($at) - 1), "@"), "@", $domain), domain: $domain,
                notify: IF $r.notify IS NONE { NONE } ELSE { array::map($r.notify, |$w| fn::sanitize_lowercase($w)) }, orcpt: $r.orcpt };
        }),
        recipient_count: array::len($p.recipients), created_at: $now, pending_expires_at: $now + 1h,
        expires_at: ($jmap.send_at ?? $now) + duration::from_hours($settings.expire_hours)
    };
    -- Redirection d'un script Sieve hors des domaines de l'installation : réglage de l'organisation (V7)
    IF $p.origin = "redirect" AND !$settings.sieve_redirect_external AND fn::mail_redirect_external($row.pending_recipients.domain) {
        RETURN fn::error_result("MAIL_SIEVE_REDIRECT_FORBIDDEN", $p.language, {});
    };
    -- Limites d'envoi lues ici pour une erreur lisible ; prises par l'événement de création
    LET $over = array::find(fn::mail_send_counters($row, $settings), |$c| ((SELECT VALUE count FROM ONLY $c.id) ?? 0) + $c.amount > $c.limit);
    IF $over IS NOT NONE { RETURN fn::error_result("MAIL_SEND_LIMIT_EXCEEDED", $p.language, { kind: $over.kind, limit: $over.limit }); };
    LET $created = (CREATE ONLY type::record("mail_submission", $key) CONTENT object::extend(object::extend($row, $jmap), {
        return_token: $p.return_token, prefix: $p.prefix, idempotency_key: $p.idempotency_key,
        envelope_from: IF $p.return_token IS NONE { NONE } ELSE { string::concat("rp=", $p.return_token, "@", array::last(string::split($sender, "@"))) },
        return_expires_at: IF $p.return_token IS NONE { NONE } ELSE { $row.expires_at + 14d },
        prepared_at: IF $worker_origin AND $p.origin NOTINSIDE ["forward", "redirect"] { $now } ELSE { NONE }
    }));
    IF $created == NONE { RETURN fn::error_result("MAIL_WRITE_FORBIDDEN", $p.language, { table: "mail_submission" }); };
    RETURN fn::result_ok({
        submission: $created.id, tenant: $created.tenant, bucket_name: "lyxal-mail", key: $created.content.key,
        max_size: $settings.max_message_bytes, return_address: $created.envelope_from, expires_at: $created.pending_expires_at
    });
} COMMENT "Ouvre un dépôt dans la file d'envoi ({ origin (submission par défaut ; module ; forward, dsn, redirect, vacation des scripts Sieve et report des rapports émis, sous-lot 7c : compte de service ; un rapport est préparé et signé par le worker comme un dépôt, un destinataire, expéditeur parmi les expéditeurs des modules d'un domaine actif, sinon MAIL_REPORT_SENDER_INVALID, compteur report_messages), from (adresse d'enveloppe annoncée, \"\" : expéditeur vide, exigé d'un avis et d'une réponse d'absence), header_from (1 à 10 adresses des champs From, Sender, Resent-*), recipients (1 à 1 000 × { address, notify, orcpt }), size, smtputf8, eight_bit, dsn ({ ret : hdrs ou full, envid }), client_reference (module : identifiant opaque de 1 à 128 caractères), return_token (exigé d'un transfert et d'une redirection) et prefix (envois du compte de service seulement : le worker prépare les autres envois), forward (transfert, redirection : réception d'origine { envelope_from, spf, envelope_dkim }), tenant (avis : organisation ; module : avec identity), identity (module au nom d'une personne : fn::mail_module_person, compte actif et mail.send de cette personne, ses adresses et ses limites du jour ; mail.worker ou session système), account (redirection, réponse d'absence : compte dont le script agit), jmap (dépôt authentifié fait par JMAP, sous-lot 12f : { email_id, sender_identity (clé de l'identité), from (adresses du champ From seul, dont celle de l'identité), parameters (de l'adresse de retour), hold (départ différé : request (texte RFC 4865), seconds ou until) }, fn::mail_submission_jmap), idempotency_key (64 chiffres hexadécimaux : exigée des envois du compte de service, facultative pour un module ; propre à l'origine, à l'organisation et au compte), require_tls (REQUIRETLS, RFC 8689, sous-lot 7f : faux par défaut ; refusé pour un rapport émis), tls_required_no (en-tête TLS-Required: No : dépôt authentifié seulement, jamais avec require_tls ; sinon MAIL_INVALID_PARAMETERS) }) : droit de l'appelant et d'expéditeur (dépôt authentifié : adresses du compte de la session, §8.3 ; module : expéditeurs des modules d'un domaine, §12.3 ; MAIL_SENDER_FORBIDDEN, rangs refusés), nombre de destinataires (MAIL_SUBMISSION_TOO_MANY_RECIPIENTS : limite de l'organisation, 100 pour un module, 10 pour un transfert, 1 pour une redirection ou une réponse d'absence), redirection vers un domaine hors de l'installation sans sieve_redirect_external (MAIL_SIEVE_REDIRECT_FORBIDDEN), taille (MAIL_MESSAGE_TOO_LARGE), limites d'envoi (MAIL_SEND_LIMIT_EXCEEDED ; compteurs pris dans la transaction, rendus par fn::mail_submission_abort) ; dépôt déjà fait sous la même clé : envoi en file rendu tel quel (queued : { submission, recipients, queued_at }), sans second envoi ni compteur, dépôt resté pending abandonné puis refait ; envoi pending, à clore dans l'heure ; { submission, tenant, bucket_name (lyxal-mail : bucket chiffré de l'organisation, créé par l'hôte s'il manque), key (queue/<clé de l'envoi>.eml), max_size, return_address (transfert seulement ; ailleurs posée par le worker à la préparation), expires_at }. Droit : mail.send (dépôt authentifié), mail.relay ou session système (module), mail.worker (module au nom d'une personne, transfert, avis, redirection, réponse d'absence, rapport émis)";

DEFINE FUNCTION OVERWRITE fn::mail_submission_jmap($account: record<mail_account>, $jmap: object, $now: datetime) -> object {
    -- Email ou identité d'un autre compte : même réponse qu'un inconnu
    LET $email = (SELECT email_id, thread FROM ONLY mail_message WHERE account = $account AND email_id = $jmap.email_id AND visible_modseq IS NOT NONE LIMIT 1);
    IF $email == NONE { RETURN { error: "MAIL_MESSAGE_NOT_FOUND", details: {} }; };
    LET $identity = fn::mail_identity_find($account, $jmap.sender_identity);
    IF $identity IS NONE { RETURN { error: "MAIL_IDENTITY_NOT_FOUND", details: { identity: $jmap.sender_identity } }; };
    -- Le champ From, lui seul, porte l'adresse de l'identité (RFC 8621 §9.6) : rang 1, le premier champ d'en-tête
    IF array::map($jmap.from, |$a| fn::sanitize_lowercase(fn::sanitize_trim($a))) CONTAINSNOT $identity.address { RETURN { error: "MAIL_SENDER_FORBIDDEN", details: { refused: [1] } }; };
    -- Date déjà passée : départ immédiat (RFC 4865 §4.2, point 6)
    IF ($jmap.hold.seconds ?? 0) > 2592000 OR ($jmap.hold.until ?? $now) > $now + 30d { RETURN { error: "MAIL_SEND_AT_INVALID", details: { max_seconds: 2592000 } }; };
    LET $wanted = IF $jmap.hold.seconds IS NOT NONE { $now + duration::from_secs($jmap.hold.seconds) } ELSE { $jmap.hold.until ?? $now };
    LET $send_at = IF $wanted > $now { $wanted } ELSE { $now };
    -- Quota du différé (RFC 4865 §6). Deux dépôts simultanés écrivent le même compteur du jour : l'un des deux est rejoué
    IF $send_at > $now AND array::len(SELECT VALUE id FROM mail_submission WHERE account = $account AND send_at > $now
        AND ((state = "pending" AND aborted_at IS NONE AND pending_expires_at > $now) OR fn::mail_submission_undo($this) = "pending") LIMIT 100) >= 100 {
        RETURN { error: "MAIL_SEND_DELAYED_LIMIT_EXCEEDED", details: { limit: 100 } };
    };
    RETURN {
        email_id: $email.email_id, thread: <string> $email.thread, sender_identity: $jmap.sender_identity, parameters: $jmap.parameters,
        hold: IF $send_at > $now { $jmap.hold.request } ELSE { NONE }, send_at: $send_at
    };
} COMMENT "Interne : champs JMAP d'un dépôt du compte $account ($jmap : { email_id, sender_identity, from (adresses du champ From seul), parameters, hold : { request, seconds ou until } } ; $now) : Email visible et identité vivante de ce compte, adresse de l'identité parmi celles de from, départ dans 30 jours au plus, 100 envois différés en attente au plus : { email_id, thread, sender_identity, parameters, hold, send_at }, ou { error, details } (MAIL_MESSAGE_NOT_FOUND, MAIL_IDENTITY_NOT_FOUND, MAIL_SENDER_FORBIDDEN, MAIL_SEND_AT_INVALID, MAIL_SEND_DELAYED_LIMIT_EXCEEDED)";

DEFINE FUNCTION OVERWRITE fn::mail_submission_undo($row: object) -> string {
    RETURN IF $row.canceled_at IS NOT NONE { "canceled" } ELSE IF $row.state = "queued" AND $row.prepared_at IS NONE { "pending" } ELSE { "final" };
} COMMENT "Interne : règle unique de l'annulation d'un envoi ($row : { state, prepared_at, canceled_at }), rendue par undoStatus et exigée par fn::mail_submission_cancel : pending (en file, pas encore préparé : aucune connexion n'a eu lieu), canceled, sinon final. La préparation et l'annulation écrivent la même fiche : une seule des deux passe";

DEFINE FUNCTION OVERWRITE fn::mail_module_person($tenant: record<auth_organization>, $identity: record<auth_identity>) -> object {
    IF !fn::mail_can({ action: "worker" }) { RETURN { error: "MAIL_PERMISSION_DENIED", details: {} }; };
    LET $row = (SELECT id, tenant, identity, state FROM ONLY mail_account WHERE tenant = $tenant AND identity = $identity LIMIT 1);
    IF $row == NONE { RETURN { error: "MAIL_ACCOUNT_NOT_FOUND", details: {} }; };
    IF $row.state != "active" { RETURN { error: IF $row.state = "deleting" { "MAIL_ACCOUNT_DELETING" } ELSE { "MAIL_ACCOUNT_DISABLED" }, details: {} }; };
    LET $able = fn::auth_members_permitted({ organization: <string> $tenant, permission: "mail.send", identities: [<string> $identity] });
    IF !$able.ok { RETURN { error: $able.error.code, details: {} }; };
    RETURN IF $able.data CONTAINS $identity { $row } ELSE { { error: "MAIL_PERMISSION_DENIED", details: {} } };
} COMMENT "Interne : compte de la personne $identity de l'organisation $tenant, au nom de qui un module envoie ({ id, tenant, identity, state }), ou { error, details } : session sans mail.worker ou personne sans mail.send (MAIL_PERMISSION_DENIED : un relais mail.relay n'emprunte pas une adresse), compte absent, désactivé ou en suppression";

DEFINE FUNCTION OVERWRITE fn::mail_submission_origin($origin: string, $sender: option<string>, $header_from: array, $tenant: option<record<auth_organization>>, $account: option<record<mail_account>>, $identity: option<record<auth_identity>>) -> object {
    LET $denied = { error: "MAIL_PERMISSION_DENIED", details: {} };
    LET $refused = |$allowed: array| {
        error: "MAIL_SENDER_FORBIDDEN",
        details: { refused: array::filter(array::map($allowed, |$ok, $rank| IF $ok { NONE } ELSE { $rank }), |$rank| $rank IS NOT NONE) }
    };
    IF $origin = "submission" {
        LET $account = fn::mail_session_account(NONE);
        LET $row = IF $account IS NONE { NONE } ELSE { (SELECT id, tenant, identity, state FROM ONLY $account) };
        IF $row == NONE OR !fn::mail_can({ action: "send", tenant: $row.tenant }) { RETURN $denied; };
        IF $row.state != "active" { RETURN { error: IF $row.state = "deleting" { "MAIL_ACCOUNT_DELETING" } ELSE { "MAIL_ACCOUNT_DISABLED" }, details: {} }; };
        LET $allowed = fn::mail_sender_allowed($row.tenant, $row.id, array::concat([$sender ?? ""], $header_from));
        IF !array::all($allowed, |$ok| $ok) { RETURN $refused($allowed); };
        RETURN { tenant: $row.tenant, account: $row.id, owner: $row.identity };
    };
    IF $identity IS NOT NONE {
        LET $row = fn::mail_module_person($tenant, $identity);
        IF $row.error IS NOT NONE { RETURN $row; };
        LET $allowed = fn::mail_sender_allowed($row.tenant, $row.id, array::concat([$sender], $header_from));
        IF !array::all($allowed, |$ok| $ok) { RETURN $refused($allowed); };
        RETURN { tenant: $row.tenant, account: $row.id, owner: $row.identity };
    };
    IF $origin = "module" {
        IF !fn::mail_can({ action: "relay" }) { RETURN $denied; };
        LET $found = fn::mail_module_sender_tenant($sender ?? "");
        LET $allowed = array::map(array::concat([$sender ?? ""], $header_from), |$a| {
            LET $owner = fn::mail_module_sender_tenant($a);
            RETURN $owner IS NOT NONE AND ($found IS NONE OR $owner = $found);
        });
        IF !array::all($allowed, |$ok| $ok) { RETURN $refused($allowed); };
        RETURN { tenant: $found, account: NONE, owner: NONE };
    };
    IF !fn::mail_can({ action: "worker" }) { RETURN $denied; };
    IF $origin = "dsn" { RETURN { tenant: $tenant, account: NONE, owner: NONE }; };
    -- Rapport émis (sous-lot 7c) : expéditeur et champs d'en-tête parmi les expéditeurs des
    -- modules d'un même domaine actif ([reports] from de l'hôte)
    IF $origin = "report" {
        LET $found = fn::mail_module_sender_tenant($sender ?? "");
        IF $found IS NONE OR !array::all($header_from, |$a| fn::mail_module_sender_tenant($a) = $found) { RETURN { error: "MAIL_REPORT_SENDER_INVALID", details: {} }; };
        RETURN { tenant: $found, account: NONE, owner: NONE };
    };
    -- Scripts Sieve (lot 10) : redirection sous une adresse du compte (en-tête d'origine gardé),
    -- réponse d'absence d'expéditeur vide sous un From du compte
    IF $origin IN ["redirect", "vacation"] {
        LET $row = (SELECT id, tenant, state FROM ONLY $account);
        IF $row == NONE { RETURN { error: "MAIL_ACCOUNT_NOT_FOUND", details: {} }; };
        IF $row.state != "active" { RETURN { error: IF $row.state = "deleting" { "MAIL_ACCOUNT_DELETING" } ELSE { "MAIL_ACCOUNT_DISABLED" }, details: {} }; };
        LET $allowed = fn::mail_sender_allowed($row.tenant, $row.id, IF $origin = "redirect" { [$sender] } ELSE { array::concat([""], $header_from) });
        IF !array::all($allowed, |$ok| $ok) { RETURN $refused($allowed); };
        RETURN { tenant: $row.tenant, account: $row.id, owner: NONE };
    };
    -- Transfert : depuis une adresse inscrite active d'un domaine actif (l'alias transféré)
    LET $alias = (SELECT tenant, state, domain.state AS domain_state FROM ONLY mail_address WHERE address = $sender LIMIT 1);
    IF $alias == NONE OR $alias.state != "active" OR $alias.domain_state != "active" { RETURN $refused([false]); };
    RETURN { tenant: $alias.tenant, account: NONE, owner: NONE };
} COMMENT "Interne : appelant, organisation et compte d'un dépôt selon son origine ($origin ; $sender : adresse d'enveloppe ou NONE ; $header_from ; $tenant : organisation d'un avis, ou de la personne $identity au nom de qui un module envoie) : submission → compte actif de la session avec mail.send, toutes les adresses permises (fn::mail_sender_allowed) ; module → mail.relay ou session système, expéditeur et champs d'en-tête parmi les expéditeurs des modules d'un même domaine, ou au nom de $identity (fn::mail_module_person) sous ses adresses ; forward → compte de service, expéditeur égal à une adresse inscrite active ; dsn → compte de service ; redirect, vacation ($account : compte du script) → compte de service, compte actif, expéditeur d'enveloppe (redirect) ou champs d'en-tête (vacation) permis pour ce compte ; report (sous-lot 7c) → compte de service, expéditeur et champs d'en-tête parmi les expéditeurs des modules d'un même domaine actif (sinon MAIL_REPORT_SENDER_INVALID). { tenant, account, owner }, ou { error, details } (MAIL_PERMISSION_DENIED, MAIL_ACCOUNT_NOT_FOUND, MAIL_ACCOUNT_DISABLED, MAIL_ACCOUNT_DELETING, MAIL_SENDER_FORBIDDEN avec les rangs refusés : 0 pour l'expéditeur, puis les champs d'en-tête)";

-- ----------------------------------------------------------------------------
-- fn::mail_submission_commit
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_submission_commit($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        submission: { checks: [|$v: any| fn::validation_record($v, "mail_submission")], required: true },
        object: { checks: [|$v: any| fn::validation_record($v, "storage_object")], required: true },
        if_state: { checks: [|$v: any| fn::validation_integer($v, 0, NONE)] },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    LET $row = (SELECT id, tenant, origin, owner, account, state, aborted_at, pending_expires_at, content, pending_recipients, email_id, send_at FROM ONLY $p.submission);
    IF $row == NONE { RETURN fn::error_result("MAIL_SUBMISSION_NOT_FOUND", $p.language, { submission: <string> $p.submission }); };
    -- Mise en file : compte de service, session système, ou mail.relay pour un envoi de module
    IF !fn::mail_can({ action: "worker" }) AND !($row.origin = "module" AND fn::mail_can({ action: "relay" })) { RETURN fn::error_result("MAIL_PERMISSION_DENIED", $p.language, {}); };
    LET $now = time::now();
    IF $row.state != "pending" OR $row.aborted_at IS NOT NONE OR $row.pending_expires_at <= $now {
        RETURN fn::error_result("MAIL_SUBMISSION_STATE_INVALID", $p.language, { state: $row.state, expected: "pending" });
    };
    -- Envoi JMAP : état comparé à ifInState ; premier essai à la date demandée, après le délai d'annulation
    LET $old_state = IF $row.email_id IS NONE { NONE } ELSE { fn::mail_jmap_type_state({ id: $row.account }, "submission").state };
    IF $p.if_state IS NOT NONE AND $p.if_state != $old_state { RETURN fn::error_result("MAIL_STATE_MISMATCH", $p.language, {}); };
    LET $undo = $now + (IF $row.email_id IS NONE { 0s } ELSE { duration::from_secs(fn::mail_settings_effective({ tenant: $row.tenant }).send_undo_seconds) });
    LET $first = IF ($row.send_at ?? $now) > $undo { $row.send_at } ELSE { $undo };
    -- Le fichier, lu par les fonctions publiques de lyxal_storage : disponible, dans le bucket
    -- chiffré lyxal-mail de l'organisation, à la clé de l'envoi, de la taille annoncée
    LET $object = fn::storage_object_get({ object: <string> $p.object, with_bucket: true });
    IF !$object.ok { RETURN fn::error_result("MAIL_CONTENT_UNAVAILABLE", $p.language, { storage: $object.error.code }); };
    LET $bucket = $object.data.bucket_summary;
    IF $object.data.state != "available" OR $object.data.key != $row.content.key OR $object.data.size != $row.content.size
        OR $bucket.name != "lyxal-mail" OR $bucket.tenant != $row.tenant OR !$bucket.encrypted {
        RETURN fn::error_result("MAIL_CONTENT_STATE_INVALID", $p.language, { object: <string> $p.object });
    };
    -- Route locale (§7) : domaine de courrier actif de l'installation, quelle que soit son organisation
    LET $local = (SELECT VALUE name FROM mail_domain WHERE name IN array::distinct($row.pending_recipients.domain) AND state = "active");
    LET $queued = array::filter(array::map($row.pending_recipients, |$r, $rank| (CREATE ONLY fn::mail_queue_recipient_key($row.id, $rank) CONTENT {
        tenant: $row.tenant, submission: $row.id, owner: $row.owner, origin: $row.origin, rank: $rank, address: $r.address, domain: $r.domain,
        local: $local CONTAINS $r.domain, notify: $r.notify, orcpt: $r.orcpt, next_attempt_at: $first
    })), |$created| $created IS NOT NONE);
    IF array::len($queued) = 0 { RETURN fn::error_result("MAIL_WRITE_FORBIDDEN", $p.language, { table: "mail_queue_recipient" }); };
    -- Même droit pour tous les destinataires : un refus partiel annule tout
    IF array::len($queued) != array::len($row.pending_recipients) { THROW "MAIL_WRITE_FORBIDDEN"; };
    LET $updated = (UPDATE ONLY $row.id SET state = "queued", queued_at = $now, content.object = $object.data.id, pending_recipients = []);
    IF $updated == NONE OR $updated.state != "queued" { THROW "MAIL_WRITE_FORBIDDEN"; };
    RETURN fn::result_ok({
        submission: $row.id, recipients: array::len($queued), queued_at: $now, old_state: $old_state,
        new_state: IF $row.email_id IS NONE { NONE } ELSE { fn::mail_jmap_type_state({ id: $row.account }, "submission").state }
    });
} COMMENT "Clôt un dépôt ({ submission, object (fichier écrit par lyxal_storage), if_state (envoi JMAP : ifInState, sinon MAIL_STATE_MISMATCH) }) en une transaction : envoi pending, non abandonné, dans son délai d'une heure (sinon MAIL_SUBMISSION_STATE_INVALID) ; fichier available, dans le bucket chiffré lyxal-mail de l'organisation, à la clé de l'envoi et de la taille annoncée (MAIL_CONTENT_STATE_INVALID ; illisible : MAIL_CONTENT_UNAVAILABLE) ; un destinataire en file par adresse (rang, route locale posée pour un domaine de courrier actif de l'installation, échéance immédiate ; envoi JMAP : date demandée, après le délai send_undo_seconds de l'organisation), envoi queued ; { submission, recipients, queued_at, old_state, new_state (états EmailSubmission d'un envoi JMAP) }. Droit : compte de service ou session système (l'hôte clôt un dépôt authentifié sous sa session système), mail.relay pour un envoi de module";

-- ----------------------------------------------------------------------------
-- fn::mail_submission_abort
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_submission_abort($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        submission: { checks: [|$v: any| fn::validation_record($v, "mail_submission")], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    LET $row = (SELECT id, state, aborted_at FROM ONLY $p.submission);
    IF $row == NONE { RETURN fn::error_result("MAIL_SUBMISSION_NOT_FOUND", $p.language, { submission: <string> $p.submission }); };
    IF $row.state != "pending" OR $row.aborted_at IS NOT NONE { RETURN fn::error_result("MAIL_SUBMISSION_STATE_INVALID", $p.language, { state: $row.state, expected: "pending" }); };
    LET $updated = (UPDATE ONLY $row.id SET aborted_at = time::now());
    IF $updated == NONE OR $updated.aborted_at IS NONE { RETURN fn::error_result("MAIL_WRITE_FORBIDDEN", $p.language, { table: "mail_submission" }); };
    RETURN fn::result_ok({ released: true });
} COMMENT "Abandonne un dépôt non clos ({ submission }) : compteurs d'envoi rendus (événement), envoi et fichier éventuel retirés par la maintenance (fn::mail_queue_purge) ; MAIL_SUBMISSION_STATE_INVALID si l'envoi est clos ou déjà abandonné ; { released }. Droit : l'appelant de fn::mail_submission_begin (titulaire, mail.relay pour un module, compte de service)";

-- ----------------------------------------------------------------------------
-- fn::mail_submission_get
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_submission_get($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        submission: { checks: [|$v: any| fn::validation_record($v, "mail_submission")], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    LET $row = (SELECT id, tenant, origin, account, sender, header_from, envelope_from, client_reference, content.size AS size, smtputf8, eight_bit, dsn, require_tls, tls_required_no,
        IF origin IN ["forward", "redirect"] { forward } ELSE { NONE } AS forward,
        state, recipient_count, open_count, aborted_at, created_at, queued_at, done_at, expires_at, hold FROM ONLY $p.submission);
    IF $row == NONE { RETURN fn::error_result("MAIL_SUBMISSION_NOT_FOUND", $p.language, { submission: <string> $p.submission }); };
    -- Texte des serveurs distants : jamais pour un module (il ne sert que l'issue)
    LET $remote_text = fn::mail_can({ action: "worker" }) OR $row.origin != "module";
    LET $recipients = (SELECT id AS recipient, rank, address, state, attempts, next_attempt_at, last_result, delayed_at, final_at
        FROM type::record("mail_queue_recipient", fn::mail_queue_recipient_key_text($row.id, 0)..fn::mail_queue_recipient_key_text($row.id, 1000)) ORDER BY rank);
    RETURN fn::result_ok(object::extend($row, {
        recipients: IF $remote_text { $recipients } ELSE {
            array::map($recipients, |$r| object::extend($r, { last_result: IF $r.last_result IS NONE { NONE } ELSE { object::remove($r.last_result, "text") } }))
        }
    }));
} COMMENT "Envoi ({ submission }), sans préfixe, jeton ni contenu, avec require_tls et tls_required_no (sous-lot 7f) et hold (départ différé demandé) (transfert, et redirection d'un script Sieve : réception d'origine forward, pour l'avis à son expéditeur), et ses destinataires par rang ({ recipient, rank, address, state, attempts, next_attempt_at, last_result (sans le texte du serveur distant pour un module), delayed_at, final_at }) ; invisible : MAIL_SUBMISSION_NOT_FOUND. Droit : titulaire d'un dépôt authentifié (jamais l'administrateur de l'organisation), mail.relay pour un envoi de module, compte de service";

-- ----------------------------------------------------------------------------
-- fn::mail_submission_cancel
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_submission_cancel($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        submission: { checks: [|$v: any| fn::validation_record($v, "mail_submission")], required: true },
        account: { checks: [|$v: any| fn::validation_record($v, "mail_account")] },
        if_state: { checks: [|$v: any| fn::validation_integer($v, 0, NONE)] },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    LET $row = (SELECT id, account, email_id, state, prepared_at, canceled_at, destroyed_at, recipient_count FROM ONLY $p.submission);
    IF $row == NONE OR ($p.account IS NOT NONE AND ($row.account != $p.account OR $row.email_id IS NONE OR $row.destroyed_at IS NOT NONE)) {
        RETURN fn::error_result("MAIL_SUBMISSION_NOT_FOUND", $p.language, { submission: <string> $p.submission });
    };
    LET $opened = IF $p.account IS NONE { {} } ELSE { fn::mail_jmap_write_open($p.account, $p.if_state, "submission") };
    IF $opened.code IS NOT NONE { RETURN fn::error_result($opened.code, $p.language, {}); };
    LET $undo = fn::mail_submission_undo($row);
    IF $undo = "canceled" { RETURN fn::result_ok({ canceled: 0, old_state: $opened.state, new_state: $opened.state }); };
    IF $undo != "pending" { RETURN fn::error_result("MAIL_SUBMISSION_NOT_CANCELABLE", $p.language, { state: $row.state }); };
    -- Tout ou rien : l'événement passe tous les destinataires à canceled, réservés compris
    LET $updated = (UPDATE ONLY $row.id SET canceled_at = time::now());
    IF $updated == NONE OR $updated.canceled_at IS NONE { RETURN fn::error_result("MAIL_WRITE_FORBIDDEN", $p.language, { table: "mail_submission" }); };
    RETURN fn::result_ok({
        canceled: $row.recipient_count, old_state: $opened.state,
        new_state: IF $p.account IS NONE { NONE } ELSE { fn::mail_jmap_type_state({ id: $p.account }, "submission").state }
    });
} COMMENT "Annule un envoi entier ({ submission ; envoi JMAP : account (compte contrôlé, un envoi d'un autre compte répond comme un inconnu) et if_state (ifInState) }) tant qu'il est en file et pas encore préparé (fn::mail_submission_undo), réservation du worker comprise ; sinon rien n'est écrit : MAIL_SUBMISSION_NOT_CANCELABLE ; { canceled (destinataires annulés ; 0 : déjà annulé), old_state, new_state }. Droit : titulaire d'un dépôt authentifié, mail.relay pour un envoi de module, compte de service";
