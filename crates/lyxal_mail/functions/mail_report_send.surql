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
-- lyxal_core : fn::validation_fields_execute (fonctions appelées à chaque lot ou à chaque travail).
-- Session système et compte de service seulement.

-- ----------------------------------------------------------------------------
-- fn::mail_report_tally_item_check (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_report_tally_item_check($kind: string, $item: any) -> object {
    IF $kind = "tls" {
        RETURN fn::validation_fields_execute($item, {
            day: { checks: [|$w: any| fn::validation_datetime($w, NONE, NONE)], required: true },
            domain: { checks: [|$w: any| fn::validation_domain($w, true)], required: true },
            key: { checks: [|$w: any| fn::validation_fields_execute($w, {
                policy_type: { checks: [|$k: any| fn::validation_enum($k, ["tlsa", "sts", "no-policy-found"], true)], required: true },
                policy_id: { checks: [|$k: any| fn::validation_alphanumeric($k, false), |$k: any| fn::validation_required_string($k, 1, 32)] },
                result: { checks: [|$k: any| fn::validation_enum($k, ["success", "starttls-not-supported", "certificate-host-mismatch", "certificate-expired", "certificate-not-trusted", "validation-failure", "tlsa-invalid", "dnssec-invalid", "sts-policy-fetch-error", "sts-policy-invalid", "sts-webpki-invalid"], true)], required: true },
                receiving_mx: { checks: [|$k: any| fn::validation_dns_name($k, true, false, NONE)] },
                receiving_ip: { checks: [|$k: any| fn::validation_ip($k, NONE)] },
                sending_ip: { checks: [|$k: any| fn::validation_ip($k, NONE)] }
            }, "reject")], required: true },
            count: { checks: [|$w: any| fn::validation_integer($w, 1, 1000000000)], required: true },
            policy: { checks: [|$w: any| fn::validation_array_length($w, 0, 40), |$w: any| fn::validation_array_of_strings($w, true, 1, 260)] }
        }, "reject");
    };
    RETURN fn::validation_fields_execute($item, {
        day: { checks: [|$w: any| fn::validation_datetime($w, NONE, NONE)], required: true },
        domain: { checks: [|$w: any| fn::validation_domain($w, true)], required: true },
        key: { checks: [|$w: any| fn::validation_fields_execute($w, {
            source_ip: { checks: [|$k: any| fn::validation_ip($k, NONE)], required: true },
            header_from: { checks: [|$k: any| fn::validation_required_string($k, 1, 253)], required: true },
            envelope_from: { checks: [|$k: any| fn::validation_required_string($k, 1, 253)] },
            disposition: { checks: [|$k: any| fn::validation_enum($k, ["none", "quarantine", "reject"], true)], required: true },
            dkim: { checks: [|$k: any| fn::validation_enum($k, ["pass", "fail"], true)], required: true },
            spf: { checks: [|$k: any| fn::validation_enum($k, ["pass", "fail"], true)], required: true },
            auth: { checks: [|$k: any| fn::validation_fields_execute($k, {
                dkim: { checks: [
                    |$d: any| fn::validation_array_length($d, 0, 5),
                    |$d: any| array::map($d, |$s: any| fn::validation_fields_execute($s, {
                        domain: { checks: [|$x: any| fn::validation_required_string($x, 1, 253)], required: true },
                        selector: { checks: [|$x: any| fn::validation_required_string($x, 1, 253)] },
                        result: { checks: [|$x: any| fn::validation_enum($x, ["none", "pass", "fail", "policy", "neutral", "temperror", "permerror"], true)], required: true }
                    }, "reject"))
                ], default: [] },
                spf: { checks: [|$s: any| fn::validation_fields_execute($s, {
                    domain: { checks: [|$x: any| fn::validation_required_string($x, 1, 253)], required: true },
                    scope: { checks: [|$x: any| fn::validation_enum($x, ["mfrom", "helo"], true)], required: true },
                    result: { checks: [|$x: any| fn::validation_enum($x, ["none", "neutral", "pass", "fail", "softfail", "temperror", "permerror"], true)], required: true }
                }, "reject")] }
            }, "reject")], required: true },
            reason: { checks: [|$k: any| fn::validation_required_string($k, 1, 512)] }
        }, "reject")], required: true },
        count: { checks: [|$w: any| fn::validation_integer($w, 1, 1000000000)], required: true },
        policy: { checks: [|$w: any| fn::validation_fields_execute($w, {
            p: { checks: [|$x: any| fn::validation_enum($x, ["none", "quarantine", "reject"], true)], required: true },
            sp: { checks: [|$x: any| fn::validation_enum($x, ["none", "quarantine", "reject"], true)] },
            pct: { checks: [|$x: any| fn::validation_integer($x, 0, 100)], required: true },
            adkim: { checks: [|$x: any| fn::validation_enum($x, ["r", "s"], true)], required: true },
            aspf: { checks: [|$x: any| fn::validation_enum($x, ["r", "s"], true)], required: true },
            rua: { checks: [|$x: any| fn::validation_array_length($x, 1, 8), |$x: any| fn::validation_array_of_strings($x, false, 1, 512)], required: true }
        }, "reject")], required: true }
    }, "reject");
} COMMENT "Interne : contrôle par lyxal_core d'un compte d'un lot ($kind : tls ou dmarc ; $item). TLS : { day, domain, key : { policy_type, policy_id, result, receiving_mx, receiving_ip, sending_ip }, count, policy (lignes de la politique, 40 au plus) } ; DMARC : { day, domain (domaine de la politique), key : { source_ip, header_from, envelope_from, disposition (none, quarantine, reject), dkim et spf (résultats DMARC alignés : pass, fail), auth : { dkim : 5 au plus × { domain, selector, result }, spf : { domain, scope (mfrom, helo), result } }, reason (commentaire de la dérogation ARC local_policy, sous-lot 7d : 512 caractères au plus) }, count, policy : { p, sp, pct, adkim, aspf, rua (1 à 8 adresses) } } ; clés inconnues refusées ; rapport de fn::validation_fields_execute";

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
    LET $report = fn::validation_fields_execute($params, {
        batch: { checks: [|$v: any| fn::validation_hexadecimal($v, 32, 32, false)], required: true },
        kind: { checks: [|$v: any| fn::validation_enum($v, ["tls", "dmarc"], true)], required: true },
        items: { checks: [
            |$v: any| fn::validation_array_length($v, 1, 500),
            |$v: any| array::map($v, |$x: any| fn::mail_report_tally_item_check(IF type::is_string($params.kind) { $params.kind } ELSE { "tls" }, $x))
        ], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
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
    LET $items = array::map($p.items, |$item| object::extend($item, { day: time::floor($item.day, 1d), domain: fn::sanitize_lowercase($item.domain) }));
    -- Un compte par (sorte, jour, domaine, clé) : identifiant lisible, ajout ou création ; la
    -- politique TLS reste sur le compte, la politique DMARC va au travail d'envoi
    LET $written = array::map($items, |$item| {
        LET $id = type::record("mail_report_tally", string::concat($p.kind, "_", time::format($item.day, "%Y%m%d"), "_",
            fn::security_hash_string(<string> { domain: $item.domain, key: $item.key }, "blake3")));
        LET $policy = IF $p.kind = "tls" { $item.policy } ELSE { NONE };
        RETURN IF record::exists($id) {
            (UPDATE ONLY $id SET count += $item.count, policy = $policy ?? policy)
        } ELSE {
            (CREATE ONLY $id CONTENT { kind: $p.kind, day: $item.day, domain: $item.domain, key: $item.key, count: $item.count, policy: $policy })
        };
    });
    IF array::any($written, |$w| $w == NONE) { RETURN fn::error_result("MAIL_WRITE_FORBIDDEN", $p.language, { table: "mail_report_tally" }); };
    -- Travail d'envoi du jour et du domaine : ouvert au premier compte, échu une heure après la
    -- fin du jour ; politique DMARC : la dernière vue, tant que le travail attend
    LET $jobs = array::map(array::distinct(array::map($items, |$i| { day: $i.day, domain: $i.domain })), |$j| {
        LET $id = type::record("mail_report_job", fn::mail_report_job_key($p.kind, $j.day, $j.domain));
        LET $policy = array::last(array::filter($items, |$i| $i.day = $j.day AND $i.domain = $j.domain)).policy;
        LET $current = (SELECT state FROM ONLY $id);
        RETURN IF $current == NONE {
            (CREATE ONLY $id CONTENT { kind: $p.kind, day: $j.day, domain: $j.domain, policy: IF $p.kind = "dmarc" { $policy } ELSE { NONE }, next_at: $j.day + 1d + 1h })
        } ELSE IF $p.kind = "dmarc" AND $current.state = "pending" {
            (UPDATE ONLY $id SET policy = $policy)
        } ELSE { { id: $id } };
    });
    IF array::any($jobs, |$w| $w == NONE) { RETURN fn::error_result("MAIL_WRITE_FORBIDDEN", $p.language, { table: "mail_report_job" }); };
    RETURN fn::result_ok({ applied: array::len($written), duplicate: false, jobs: array::len($jobs) });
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
