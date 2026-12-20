-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- FONCTIONS : rapports DMARC et TLS émis (comptes, travaux d'envoi, purge)
-- MODULE    : lyxal_mail
-- ============================================================================
-- Sous-lots 7b et 7c (plan du lot 7, §7.1 à §7.4, §11.2). Les comptes des rapports à émettre sont
-- tenus en mémoire de chaque nœud (TLS : connexions vers les MX, sous-lot 7b ; DMARC : messages
-- reçus au port 25 dont la politique porte rua=, sous-lot 7c) et ajoutés une fois par minute par
-- fn::mail_report_tally_flush (lot de 500 au plus, identifiant de lot inscrit dans la même
-- transaction : un lot rejoué n'est pas compté deux fois), qui ouvre le travail d'envoi du jour
-- (mail_report_job). La tâche mail.report_send lit les travaux dus (fn::mail_report_due), leurs
-- comptes par pages (fn::mail_report_rows_read), écrit et dépose les rapports en Rust, puis les
-- clôt (fn::mail_report_sent). Comptes retirés sept jours après l'envoi, travaux trente jours après
-- (fn::mail_report_emitted_purge, appelée par fn::mail_report_purge). Contrôle des paramètres par
-- lyxal_core : comptes d'un lot (éléments d'un lot du worker) par les primitives appelées
-- directement et fn::validation_checks_report (décision du CTO du 2026-12-07) ; travaux par
-- fn::validation_fields_execute (fonctions appelées à chaque travail). Session système et compte
-- de service seulement.

-- ----------------------------------------------------------------------------
-- fn::mail_report_tally_item_check (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_report_tally_item_check($kind: string, $item: any) -> object {
    -- Élément d'un lot du worker : primitives du Core appelées directement, un appel par champ,
    -- rapport par fn::validation_checks_report (décision du CTO du 2026-12-07). Un champ facultatif
    -- absent (NONE : option vide rendue par Rust) est retiré de l'objet contrôlé et de ses
    -- contrôles ; un contrôle enchaîné ne porte que sur la valeur admise par le précédent ; résultats
    -- rangés dans des variables avant le rapport (un appel de fonction écrit dans les arguments d'un
    -- autre coûte deux fois plus, mesuré sur la base 3.3.4)
    LET $absent = |$object: any, $fields: array<string>| IF type::is_object($object) { array::filter($fields, |$f| $object[$f] IS NONE) } ELSE { [] };
    LET $key = $item.key;
    LET $missing = $absent($item, ["policy"]);
    IF $kind = "tls" {
        LET $key_missing = $absent($key, ["policy_id", "receiving_mx", "receiving_ip", "sending_ip"]);
        LET $policy_id = IF "policy_id" IN $key_missing { NONE } ELSE { fn::validation_alphanumeric($key.policy_id, false) };
        LET $key_checks = {
            policy_type: fn::validation_enum($key.policy_type, ["tlsa", "sts", "no-policy-found"], true),
            policy_id: IF $policy_id IS NONE OR !$policy_id.valid { $policy_id } ELSE { fn::validation_required_string($policy_id.value, 1, 32) },
            result: fn::validation_enum($key.result, ["success", "starttls-not-supported", "certificate-host-mismatch", "certificate-expired", "certificate-not-trusted", "validation-failure", "tlsa-invalid", "dnssec-invalid", "sts-policy-fetch-error", "sts-policy-invalid", "sts-webpki-invalid"], true),
            receiving_mx: IF "receiving_mx" IN $key_missing { NONE } ELSE { fn::validation_dns_name($key.receiving_mx, true, false, NONE) },
            receiving_ip: IF "receiving_ip" IN $key_missing { NONE } ELSE { fn::validation_ip($key.receiving_ip, NONE) },
            sending_ip: IF "sending_ip" IN $key_missing { NONE } ELSE { fn::validation_ip($key.sending_ip, NONE) }
        };
        LET $key_value = IF array::is_empty($key_missing) { $key } ELSE { object::remove($key, $key_missing) };
        LET $key_kept = object::remove($key_checks, $key_missing);
        LET $policy = IF array::is_empty($missing) { fn::validation_array_length($item.policy, 0, 40) } ELSE { NONE };
        LET $checks = {
            day: fn::validation_datetime($item.day, NONE, NONE),
            domain: fn::validation_domain($item.domain, true),
            key: fn::validation_checks_report($key_value, $key_kept),
            count: fn::validation_integer($item.count, 1, 1000000000),
            policy: IF $policy IS NONE OR !$policy.valid { $policy } ELSE { fn::validation_array_of_strings($policy.value, true, 1, 260) }
        };
        LET $item_value = IF array::is_empty($missing) { $item } ELSE { object::remove($item, $missing) };
        LET $kept = object::remove($checks, $missing);
        RETURN fn::validation_checks_report($item_value, $kept);
    };
    -- DMARC : politique exigée (jamais retirée), résultats d'authentification bruts
    LET $key_missing = $absent($key, ["envelope_from", "reason"]);
    LET $results = $key.auth;
    LET $results_missing = $absent($results, ["spf"]);
    LET $signatures = fn::validation_array_length(IF $results.dkim IS NONE { [] } ELSE { $results.dkim }, 0, 5);
    LET $signature_checks = IF $signatures.valid {
        array::map($signatures.value, |$signature: any| {
            LET $signature_missing = $absent($signature, ["selector"]);
            LET $signature_checks = {
                domain: fn::validation_required_string($signature.domain, 1, 253),
                selector: IF array::is_empty($signature_missing) { fn::validation_required_string($signature.selector, 1, 253) } ELSE { NONE },
                result: fn::validation_enum($signature.result, ["none", "pass", "fail", "policy", "neutral", "temperror", "permerror"], true)
            };
            LET $signature_value = IF array::is_empty($signature_missing) { $signature } ELSE { object::remove($signature, $signature_missing) };
            LET $signature_kept = object::remove($signature_checks, $signature_missing);
            RETURN fn::validation_checks_report($signature_value, $signature_kept);
        })
    } ELSE { $signatures };
    LET $spf = $results.spf;
    LET $spf_checks = IF array::is_empty($results_missing) {
        {
            domain: fn::validation_required_string($spf.domain, 1, 253),
            scope: fn::validation_enum($spf.scope, ["mfrom", "helo"], true),
            result: fn::validation_enum($spf.result, ["none", "neutral", "pass", "fail", "softfail", "temperror", "permerror"], true)
        }
    } ELSE { NONE };
    LET $results_checks = { dkim: $signature_checks, spf: IF $spf_checks IS NONE { NONE } ELSE { fn::validation_checks_report($spf, $spf_checks) } };
    LET $results_value = IF array::is_empty($results_missing) { $results } ELSE { object::remove($results, $results_missing) };
    LET $results_kept = object::remove($results_checks, $results_missing);
    LET $key_checks = {
        source_ip: fn::validation_ip($key.source_ip, NONE),
        header_from: fn::validation_required_string($key.header_from, 1, 253),
        envelope_from: IF "envelope_from" IN $key_missing { NONE } ELSE { fn::validation_required_string($key.envelope_from, 1, 253) },
        disposition: fn::validation_enum($key.disposition, ["none", "quarantine", "reject"], true),
        dkim: fn::validation_enum($key.dkim, ["pass", "fail"], true),
        spf: fn::validation_enum($key.spf, ["pass", "fail"], true),
        auth: fn::validation_checks_report($results_value, $results_kept),
        reason: IF "reason" IN $key_missing { NONE } ELSE { fn::validation_required_string($key.reason, 1, 512) }
    };
    LET $key_value = IF array::is_empty($key_missing) { $key } ELSE { object::remove($key, $key_missing) };
    LET $key_kept = object::remove($key_checks, $key_missing);
    LET $policy = $item.policy;
    LET $policy_missing = $absent($policy, ["sp"]);
    LET $rua = fn::validation_array_length($policy.rua, 1, 8);
    LET $policy_checks = {
        p: fn::validation_enum($policy.p, ["none", "quarantine", "reject"], true),
        sp: IF array::is_empty($policy_missing) { fn::validation_enum($policy.sp, ["none", "quarantine", "reject"], true) } ELSE { NONE },
        pct: fn::validation_integer($policy.pct, 0, 100),
        adkim: fn::validation_enum($policy.adkim, ["r", "s"], true),
        aspf: fn::validation_enum($policy.aspf, ["r", "s"], true),
        rua: IF $rua.valid { fn::validation_array_of_strings($rua.value, false, 1, 512) } ELSE { $rua }
    };
    LET $policy_value = IF array::is_empty($policy_missing) { $policy } ELSE { object::remove($policy, $policy_missing) };
    LET $policy_kept = object::remove($policy_checks, $policy_missing);
    LET $checks = {
        day: fn::validation_datetime($item.day, NONE, NONE),
        domain: fn::validation_domain($item.domain, true),
        key: fn::validation_checks_report($key_value, $key_kept),
        count: fn::validation_integer($item.count, 1, 1000000000),
        policy: fn::validation_checks_report($policy_value, $policy_kept)
    };
    RETURN fn::validation_checks_report($item, $checks);
} COMMENT "Interne : contrôle d'un compte d'un lot ($kind : tls ou dmarc ; $item) par appels directs des primitives de lyxal_core et fn::validation_checks_report (élément d'un lot du worker, décision du CTO du 2026-12-07). TLS : { day, domain, key : { policy_type, policy_id, result, receiving_mx, receiving_ip, sending_ip }, count, policy (lignes de la politique, 40 au plus) } ; DMARC : { day, domain (domaine de la politique), key : { source_ip, header_from, envelope_from, disposition (none, quarantine, reject), dkim et spf (résultats DMARC alignés : pass, fail), auth : { dkim : 5 au plus × { domain, selector, result } ([] par défaut), spf : { domain, scope (mfrom, helo), result } }, reason (commentaire de la dérogation ARC local_policy, sous-lot 7d : 512 caractères au plus) }, count, policy : { p, sp, pct, adkim, aspf, rua (1 à 8 adresses) } } ; champs facultatifs absents (NONE) retirés ; clés inconnues refusées ; rapport { valid, value, errors, warnings, by_field } de lyxal_core";

-- ----------------------------------------------------------------------------
-- fn::mail_report_job_key (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_report_job_key($kind: string, $day: datetime, $domain: string) -> string {
    RETURN string::concat($kind, "_", time::format(time::floor($day, 1d), "%Y%m%d"), "_", $domain);
} COMMENT "Interne : clé du travail d'envoi d'une sorte, d'un jour UTC et d'un domaine en minuscules (<sorte>_<AAAAMMJJ>_<domaine>)";

-- ----------------------------------------------------------------------------
-- fn::mail_report_tally_flush
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_report_tally_flush($params: object) {
    -- Primitives du Core appelées directement, rapport par fn::validation_checks_report (lot du
    -- worker, décision du CTO du 2026-12-07) : sans fermeture par contrôle, ni recopie du lot
    LET $kind = fn::validation_enum($params.kind, ["tls", "dmarc"], true);
    LET $item_kind = IF $kind.valid { $kind.value } ELSE { "tls" };
    LET $sized = fn::validation_array_length($params.items, 1, 500);
    LET $checks = {
        batch: fn::validation_hexadecimal($params.batch, 32, 32, false),
        kind: $kind,
        items: IF $sized.valid { array::map($sized.value, |$x: any| fn::mail_report_tally_item_check($item_kind, $x)) } ELSE { $sized },
        language: fn::validation_language_code(IF $params.language IS NONE { "fr" } ELSE { $params.language }, false, NONE)
    };
    LET $report = fn::validation_checks_report($params, $checks);
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    IF !fn::mail_can({ action: "worker" }) { RETURN fn::error_result("MAIL_PERMISSION_DENIED", $p.language, {}); };
    -- Lot déjà ajouté (réponse perdue, nouvel essai du nœud) : rien n'est compté deux fois
    LET $batch = type::record("mail_report_batch", $p.batch);
    IF record::exists($batch) { RETURN fn::result_ok({ applied: 0, duplicate: true, jobs: 0 }); };
    LET $noted = (CREATE ONLY $batch CONTENT { kind: $p.kind, items: array::len($p.items) });
    IF $noted == NONE { RETURN fn::error_result("MAIL_WRITE_FORBIDDEN", $p.language, { table: "mail_report_batch" }); };
    -- Un compte par (sorte, jour, domaine, clé) : identifiant lisible ; la politique TLS reste sur
    -- le compte, la politique DMARC va au travail d'envoi. Une seule écriture pour le lot : création,
    -- ou ajout au compte existant (même identifiant plusieurs fois dans le lot : ajouts successifs)
    LET $kind_value = $p.kind;
    LET $docs = array::map($p.items, |$item| {
        LET $day = time::floor($item.day, 1d);
        LET $domain = fn::sanitize_lowercase($item.domain);
        RETURN {
            id: type::record("mail_report_tally", string::concat($kind_value, "_", time::format($day, "%Y%m%d"), "_",
                fn::security_hash_string(<string> { domain: $domain, key: $item.key }, "blake3"))),
            kind: $kind_value, day: $day, domain: $domain, key: $item.key, count: $item.count,
            policy: IF $kind_value = "tls" { $item.policy } ELSE { NONE },
            job_policy: IF $kind_value = "dmarc" { $item.policy } ELSE { NONE }
        };
    });
    LET $written = (INSERT INTO mail_report_tally array::map($docs, |$d| object::remove($d, "job_policy"))
        ON DUPLICATE KEY UPDATE count += $input.count, policy = $input.policy ?? policy RETURN id);
    IF array::len($written) != array::len($docs) { RETURN fn::error_result("MAIL_WRITE_FORBIDDEN", $p.language, { table: "mail_report_tally" }); };
    -- Travail d'envoi du jour et du domaine : ouvert au premier compte, échu une heure après la
    -- fin du jour ; politique DMARC : la dernière vue du lot (la dernière entrée d'une clé
    -- l'emporte), tant que le travail attend
    LET $policies = object::from_entries(array::map($docs, |$d| [string::concat(time::format($d.day, "%Y%m%d"), "_", $d.domain), $d.job_policy]));
    LET $jobs = array::map(array::distinct(array::map($docs, |$d| { day: $d.day, domain: $d.domain })), |$j| {
        LET $id = type::record("mail_report_job", fn::mail_report_job_key($kind_value, $j.day, $j.domain));
        LET $policy = $policies[string::concat(time::format($j.day, "%Y%m%d"), "_", $j.domain)];
        LET $current = (SELECT state FROM ONLY $id);
        RETURN IF $current == NONE {
            (CREATE ONLY $id CONTENT { kind: $kind_value, day: $j.day, domain: $j.domain, policy: $policy, next_at: $j.day + 1d + 1h })
        } ELSE IF $kind_value = "dmarc" AND $current.state = "pending" {
            (UPDATE ONLY $id SET policy = $policy)
        } ELSE { { id: $id } };
    });
    IF array::any($jobs, |$w| $w == NONE) { RETURN fn::error_result("MAIL_WRITE_FORBIDDEN", $p.language, { table: "mail_report_job" }); };
    RETURN fn::result_ok({ applied: array::len($docs), duplicate: false, jobs: array::len($jobs) });
} COMMENT "Ajoute un lot de comptes d'un nœud aux rapports à émettre ({ batch : identifiant du lot, 32 caractères hexadécimaux tirés par le nœud ; kind : tls (sous-lot 7b) ou dmarc (sous-lot 7c) ; items : 1 à 500 comptes contrôlés par fn::mail_report_tally_item_check ({ day, domain, key, count, policy }) }) dans une seule transaction avec l'inscription du lot et l'ouverture des travaux d'envoi (un par sorte, jour UTC et domaine, échu une heure après la fin du jour ; politique DMARC notée, la dernière vue tant que le travail attend) : un lot déjà ajouté rend { applied : 0, duplicate : vrai, jobs : 0 } sans rien compter. Rend { applied, duplicate, jobs }. Droit : session système, compte de service";

-- ----------------------------------------------------------------------------
-- fn::mail_report_due
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_report_due($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        limit: { checks: [|$v: any| fn::validation_integer($v, 1, 500)], default: 100 },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    IF !fn::mail_can({ action: "worker" }) { RETURN fn::error_result("MAIL_PERMISSION_DENIED", $p.language, {}); };
    LET $due = (SELECT id, kind, domain, day, policy, attempts FROM mail_report_job WHERE state = "pending" AND next_at <= time::now() ORDER BY next_at LIMIT $p.limit);
    RETURN fn::result_ok({ jobs: array::map($due, |$j| { job: <string> record::id($j.id), kind: $j.kind, domain: $j.domain, day: $j.day, policy: $j.policy, attempts: $j.attempts }) });
} COMMENT "Travaux d'envoi dus ({ limit : 100, 1 à 500 }) : état pending et échéance passée (une heure après la fin du jour UTC, puis une heure après un échec), les plus anciens d'abord ; { jobs : [{ job (clé <sorte>_<AAAAMMJJ>_<domaine>), kind, domain, day, policy (DMARC : dernière politique vue ; TLS : NONE), attempts }] }. Droit : session système, compte de service";

-- ----------------------------------------------------------------------------
-- fn::mail_report_rows_read
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_report_rows_read($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        job: { checks: [|$v: any| fn::validation_regex($v, "^(tls|dmarc)_[0-9]{8}_[a-z0-9.-]{1,253}$")], required: true },
        after: { checks: [|$v: any| fn::validation_regex($v, "^(tls|dmarc)_[0-9]{8}_[0-9a-f]{64}$")] },
        limit: { checks: [|$v: any| fn::validation_integer($v, 1, 1000)], default: 1000 },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    IF !fn::mail_can({ action: "worker" }) { RETURN fn::error_result("MAIL_PERMISSION_DENIED", $p.language, {}); };
    LET $job = (SELECT kind, day, domain FROM ONLY type::record("mail_report_job", $p.job));
    IF $job == NONE { RETURN fn::error_result("MAIL_REPORT_NOT_FOUND", $p.language, {}); };
    LET $cursor = IF $p.after IS NONE { NONE } ELSE { type::record("mail_report_tally", $p.after) };
    LET $rows = (SELECT id, key, count, policy FROM mail_report_tally
        WHERE kind = $job.kind AND day = $job.day AND domain = $job.domain AND ($cursor IS NONE OR id > $cursor)
        ORDER BY id LIMIT $p.limit);
    RETURN fn::result_ok({
        rows: array::map($rows, |$r| { key: $r.key, count: $r.count, policy: $r.policy }),
        next: IF array::len($rows) = $p.limit { <string> record::id(array::last($rows).id) } ELSE { NONE }
    });
} COMMENT "Comptes d'un travail d'envoi par pages ({ job : clé du travail ; after : clé du dernier compte de la page précédente ; limit : 1 000 au plus }) dans l'ordre des identifiants : { rows : [{ key, count, policy }], next (clé à passer en after ; NONE : dernière page) } ; travail absent : MAIL_REPORT_NOT_FOUND. Droit : session système, compte de service";

-- ----------------------------------------------------------------------------
-- fn::mail_report_sent
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_report_sent($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        job: { checks: [|$v: any| fn::validation_regex($v, "^(tls|dmarc)_[0-9]{8}_[a-z0-9.-]{1,253}$")], required: true },
        outcome: { checks: [|$v: any| fn::validation_enum($v, ["sent", "skipped", "failed"], true)], required: true },
        destinations: { checks: [|$v: any| fn::validation_integer($v, 0, 2)], default: 0 },
        submissions: { checks: [|$v: any| fn::validation_array_length($v, 0, 2), |$v: any| array::map($v, |$s: any| fn::validation_record($s, "mail_submission"))], default: [] },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    IF !fn::mail_can({ action: "worker" }) { RETURN fn::error_result("MAIL_PERMISSION_DENIED", $p.language, {}); };
    LET $id = type::record("mail_report_job", $p.job);
    LET $job = (SELECT state, attempts FROM ONLY $id);
    -- Travail absent ou déjà clos (autre nœud, nouvel essai) : rien n'est réécrit
    IF $job == NONE OR $job.state != "pending" { RETURN fn::error_result("MAIL_REPORT_NOT_FOUND", $p.language, {}); };
    LET $now = time::now();
    LET $attempts = $job.attempts + 1;
    LET $state = IF $p.outcome != "failed" { $p.outcome } ELSE IF $attempts >= 3 { "failed" } ELSE { "pending" };
    LET $updated = (UPDATE ONLY $id SET state = $state, attempts = $attempts, destinations = $p.destinations,
        submissions = $p.submissions,
        next_at = IF $state = "pending" { $now + 1h } ELSE { next_at },
        finished_at = IF $state = "pending" { NONE } ELSE { $now }
        WHERE state = "pending");
    IF $updated == NONE { RETURN fn::error_result("MAIL_WRITE_FORBIDDEN", $p.language, { table: "mail_report_job" }); };
    RETURN fn::result_ok({ job: $p.job, state: $updated.state, attempts: $updated.attempts });
} COMMENT "Clôt un essai d'envoi d'un rapport ({ job : clé du travail ; outcome : sent (déposé ou remis à une destination au moins), skipped (aucune destination valable), failed (aucune destination servie, panne) ; destinations (servies, 2 au plus) ; submissions (envois de la file déposés, 2 au plus) }) : sent et skipped closent le travail ; failed le reprend une heure plus tard, puis le clôt en failed au troisième essai ; { job, state, attempts } ; travail absent ou déjà clos : MAIL_REPORT_NOT_FOUND. Droit : session système, compte de service";

-- ----------------------------------------------------------------------------
-- fn::mail_report_emitted_purge (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_report_emitted_purge($limit: int) -> object {
    LET $now = time::now();
    -- Comptes des travaux clos depuis 7 jours (décision W11), puis comptes de plus de 30 jours
    -- (travail jamais clos : hôte sans envoi des rapports)
    LET $done = (SELECT id, kind, day, domain FROM mail_report_job WHERE finished_at IS NOT NONE AND finished_at < $now - 7d AND tallies_purged = false ORDER BY finished_at LIMIT 20);
    LET $of_done = array::flatten(array::map($done, |$j| (SELECT VALUE id FROM mail_report_tally WHERE kind = $j.kind AND day = $j.day AND domain = $j.domain LIMIT $limit)));
    LET $stale = (SELECT VALUE id FROM mail_report_tally WHERE day < time::floor($now, 1d) - 30d LIMIT $limit);
    LET $tallies = array::slice(array::distinct(array::concat($of_done, $stale)), 0, $limit);
    LET $tallies_removed = IF array::len($tallies) = 0 { [] } ELSE { (DELETE $tallies RETURN BEFORE) };
    IF array::len($tallies) > 0 AND array::len($tallies_removed) = 0 { RETURN { forbidden: "mail_report_tally" }; };
    -- Travaux dont les comptes sont tous retirés : notés, pour ne plus les relire
    LET $emptied = array::filter($done, |$j| array::len(SELECT VALUE id FROM mail_report_tally WHERE kind = $j.kind AND day = $j.day AND domain = $j.domain LIMIT 1) = 0);
    LET $noted = IF array::len($emptied) = 0 { [] } ELSE { (UPDATE $emptied.id SET tallies_purged = true RETURN VALUE id) };
    IF array::len($emptied) > 0 AND array::len($noted) = 0 { RETURN { forbidden: "mail_report_job" }; };
    -- Lots de plus de 2 jours ; travaux clos depuis 30 jours, ou restés en attente 37 jours
    LET $batches = (SELECT VALUE id FROM mail_report_batch WHERE at < $now - 2d ORDER BY at LIMIT $limit);
    LET $batches_removed = IF array::len($batches) = 0 { [] } ELSE { (DELETE $batches RETURN BEFORE) };
    IF array::len($batches) > 0 AND array::len($batches_removed) = 0 { RETURN { forbidden: "mail_report_batch" }; };
    LET $jobs = array::slice(array::concat(
        (SELECT VALUE id FROM mail_report_job WHERE finished_at IS NOT NONE AND finished_at < $now - 30d ORDER BY finished_at LIMIT $limit),
        (SELECT VALUE id FROM mail_report_job WHERE state = "pending" AND next_at < $now - 36d LIMIT $limit)
    ), 0, $limit);
    LET $jobs_removed = IF array::len($jobs) = 0 { [] } ELSE { (DELETE $jobs RETURN BEFORE) };
    IF array::len($jobs) > 0 AND array::len($jobs_removed) = 0 { RETURN { forbidden: "mail_report_job" }; };
    RETURN { tallies: array::len($tallies_removed), batches: array::len($batches_removed), jobs: array::len($jobs_removed), forbidden: NONE };
} COMMENT "Interne : purge des rapports émis ($limit : au plus par sorte d'enregistrement), appelée par fn::mail_report_purge : comptes des travaux clos depuis 7 jours (20 travaux par appel ; travail noté tallies_purged une fois vide) et comptes de plus de 30 jours, lots de comptes de plus de 2 jours, travaux clos depuis 30 jours ou restés en attente 36 jours après leur échéance ; { tallies, batches, jobs, forbidden (table d'une suppression filtrée par les permissions, NONE sinon) }";
