-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- FONCTIONS : publication DNS des domaines de courrier par lyxal_infra
-- MODULE    : lyxal_mail
-- ============================================================================
-- Plan de lyxal_infra, §8 (décisions I13, I14). Le courrier déclare lui-même les enregistrements
-- de chaque domaine actif par le contrat public SurrealQL de lyxal_infra (module permissif sous
-- le courrier : sens permis des dépendances) : propriétaire lyxal_mail, sujet = identifiant du
-- domaine (clé opaque, sans nom), organisation du domaine. Enregistrements : MX à l'apex
-- (exclusif) ; SPF à l'apex (partagé, préfixe unique v=spf1) ; DMARC sur _dmarc (partagé,
-- préfixe unique v=DMARC1, p=none au départ, rua= vers l'adresse de rapport DMARC du domaine) ;
-- rapports TLS sur _smtp._tls (exclusif, v=TLSRPTv1, rua= vers l'adresse de rapport TLS du
-- domaine, sous-lot 7a) ; une clé DKIM par sélecteur pending, active ou retiring
-- (<sélecteur>._domainkey, exclusif) ; SRV et TXT de découverte des agendas et des contacts
-- (_caldavs._tcp, _carddavs._tcp, exclusifs) et de JMAP (_jmap._tcp) quand l'hôte les sert. Les valeurs du MX, du SPF, du DMARC et la durée
-- de vie viennent de l'hôte (config, section [dns.publish] de lyxal-groupware). Appelées par la
-- tâche mail.dkim_provision (compte de service, session système). Un domaine dont aucune zone
-- rattachée à lyxal_infra ne couvre le nom reste unmanaged : ses enregistrements se publient à
-- la main (fn::mail_dkim_key_list) et la clé DKIM est activée quand le résolveur du nœud la voit.
-- Aucun nom de domaine ni aucune valeur dans un événement ou un journal.

-- ----------------------------------------------------------------------------
-- fn::mail__dkim_value (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail__dkim_value($algorithm: string, $public_key: string) -> string {
    RETURN string::concat("v=DKIM1; k=", IF $algorithm = "rsa-sha256" { "rsa" } ELSE { "ed25519" }, "; p=", $public_key);
} COMMENT "Interne : valeur de l'enregistrement TXT d'une clé DKIM (v=DKIM1; k=rsa|ed25519; p=<clé publique>)";

-- ----------------------------------------------------------------------------
-- fn::mail__dns_config (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail__dns_config($config: any) -> object {
    RETURN fn::validation_fields_execute($config, {
        mx_hosts: { checks: [
            |$v: any| fn::validation_array_objects($v, false),
            |$v: any| fn::validation_array_length($v, 1, 5),
            |$v: any| array::map($v, |$h: any| fn::validation_fields_execute($h, {
                priority: { checks: [|$x: any| fn::validation_integer($x, 0, 65535)], required: true },
                host: { checks: [|$x: any| fn::validation_domain($x, true)], required: true }
            }, "reject"))
        ], required: true },
        spf: { checks: [|$v: any| fn::validation_required_string($v, 6, 255), |$v: any| fn::validation_ascii($v, false, false), |$v: any| fn::validation_regex($v, "^v=spf1( |$)")], required: true },
        dmarc: { checks: [|$v: any| fn::validation_required_string($v, 9, 255), |$v: any| fn::validation_ascii($v, false, false), |$v: any| fn::validation_regex($v, "^v=DMARC1;")], required: true },
        ttl: { checks: [|$v: any| fn::validation_integer($v, 60, 86400)], default: 3600 },
        mta_sts: { checks: [|$v: any| fn::validation_fields_execute($v, {
            host: { checks: [|$x: any| fn::validation_dns_name($x, false, false, NONE)], required: true },
            certificates: { checks: [
                |$x: any| fn::validation_array_length($x, 0, 1000),
                |$x: any| array::map($x, |$c: any| fn::validation_dns_name($c, false, true, NONE))
            ], default: [] }
        }, "reject")] },
        dav: { checks: [|$v: any| fn::validation_fields_execute($v, {
            host: { checks: [|$x: any| fn::validation_dns_name($x, false, false, NONE)], required: true },
            services: { checks: [
                |$x: any| fn::validation_array_length($x, 1, 2),
                |$x: any| fn::validation_array_unique($x),
                |$x: any| array::map($x, |$s: any| fn::validation_enum($s, ["caldavs", "carddavs"], false))
            ], required: true }
        }, "reject")] },
        jmap: { checks: [|$v: any| fn::validation_fields_execute($v, {
            host: { checks: [|$x: any| fn::validation_dns_name($x, false, false, NONE)], required: true }
        }, "reject")] }
    }, "reject");
} COMMENT "Interne : rapport de lyxal_core sur les valeurs de l'hôte ($config : { mx_hosts : 1 à 5 × { priority 0-65535, host }, spf (commence par v=spf1), dmarc (commence par v=DMARC1;), ttl : 60 à 86 400, 3 600 par défaut, mta_sts (sous-lot 7b, absent sans écoute [mta_sts] de l'hôte) : { host : nom public de l'écoute, cible des CNAME mta-sts.<domaine> ; certificates : 0 à 1 000 noms des certificats de l'hôte, joker *. permis }, dav (sous-lot 15d de lyxal_dav, absent sans service DAV servi) : { host : nom public des agendas et des contacts ; services : caldavs, carddavs, sans doublon }, jmap (sous-lot 12c, absent sans écoute [jmap]) : { host : nom public de JMAP } }), clés inconnues refusées";

-- ----------------------------------------------------------------------------
-- fn::mail__dns_report_records (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail__dns_report_records($domain: object, $config: object) -> array {
    -- Valeur DMARC de l'hôte (sans rua= ni ruf= : contrôlé par l'hôte), point-virgule final retiré
    LET $dmarc = fn::sanitize_trim($config.dmarc);
    LET $base = IF string::ends_with($dmarc, ";") { fn::sanitize_trim(string::slice($dmarc, 0, string::len($dmarc) - 1)) } ELSE { $dmarc };
    RETURN [
        { fqdn: string::concat("_dmarc.", $domain.name), type: "TXT",
            values: [string::concat($base, "; rua=mailto:", $domain.dmarc_report_local, "@", $domain.name)],
            ttl: $config.ttl, mode: "shared", singleton_prefix: "v=DMARC1" },
        { fqdn: string::concat("_smtp._tls.", $domain.name), type: "TXT",
            values: [string::concat("v=TLSRPTv1; rua=mailto:", $domain.tls_report_local, "@", $domain.name)],
            ttl: $config.ttl, mode: "exclusive" }
    ];
} COMMENT "Interne : enregistrements des rapports d'un domaine ($domain : { name, dmarc_report_local, tls_report_local }, sous-lot 7a, §6.1) : DMARC sur _dmarc (partagé, préfixe unique v=DMARC1 ; valeur de l'hôte suivie de rua=mailto:<adresse de rapport DMARC>), rapports TLS sur _smtp._tls (exclusif, v=TLSRPTv1; rua=mailto:<adresse de rapport TLS>) ; adresses sur le domaine lui-même (aucune autorisation de destination extérieure, RFC 7489 §7.1)";

-- ----------------------------------------------------------------------------
-- fn::mail__dns_dav_records (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail__dns_dav_records($domain: object, $config: object) -> array {
    IF $config.dav IS NONE { RETURN []; };
    LET $target = string::concat("0 1 443 ", fn::sanitize_lowercase($config.dav.host));
    RETURN array::flatten(array::map($config.dav.services, |$s| {
        LET $fqdn = string::concat("_", $s, "._tcp.", $domain.name);
        RETURN [
            { fqdn: $fqdn, type: "SRV", values: [$target], ttl: $config.ttl, mode: "exclusive" },
            { fqdn: $fqdn, type: "TXT", values: ["path=/dav/"], ttl: $config.ttl, mode: "exclusive" }
        ];
    }));
} COMMENT "Interne : découverte des agendas et des contacts d'un domaine ($domain : { name }) par un logiciel qui ne connaît que l'adresse électronique (RFC 6764, sous-lot 15d de lyxal_dav) : pour chaque service servi par l'hôte ($config.dav.services : caldavs, carddavs), SRV _<service>._tcp vers le nom public de l'hôte (port 443) et TXT path=/dav/, exclusifs ; aucun sans $config.dav";

-- ----------------------------------------------------------------------------
-- fn::mail__dns_jmap_records (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail__dns_jmap_records($domain: object, $config: object) -> array {
    IF $config.jmap IS NONE { RETURN []; };
    RETURN [{
        fqdn: string::concat("_jmap._tcp.", $domain.name), type: "SRV",
        values: [string::concat("0 1 443 ", fn::sanitize_lowercase($config.jmap.host))], ttl: $config.ttl, mode: "exclusive"
    }];
} COMMENT "Interne : découverte de JMAP d'un domaine ($domain : { name }) par un logiciel qui ne connaît que l'adresse électronique (RFC 8620 §2.2, sous-lot 12c) : SRV _jmap._tcp vers le nom public de l'hôte (port 443), exclusif ; aucun sans $config.jmap";

-- ----------------------------------------------------------------------------
-- fn::mail__dns_records (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail__dns_records($domain: object, $keys: array, $config: object) -> array {
    LET $mx = array::map($config.mx_hosts, |$h| string::concat(<string> $h.priority, " ", fn::sanitize_lowercase($h.host)));
    LET $dkim = array::map($keys, |$k| {
        fqdn: string::concat($k.selector, "._domainkey.", $domain.name), type: "TXT",
        values: [fn::mail__dkim_value($k.algorithm, $k.public_key)], ttl: $config.ttl, mode: "exclusive"
    });
    RETURN array::concat([
        { fqdn: $domain.name, type: "MX", values: $mx, ttl: $config.ttl, mode: "exclusive" },
        { fqdn: $domain.name, type: "TXT", values: [$config.spf], ttl: $config.ttl, mode: "shared", singleton_prefix: "v=spf1" }
    ], fn::mail__dns_report_records($domain, $config), fn::mail__dns_sts_records($domain, $config), fn::mail__dns_dav_records($domain, $config), fn::mail__dns_jmap_records($domain, $config), $dkim);
} COMMENT "Interne : enregistrements voulus d'un domaine ($domain : { name, dmarc_report_local, tls_report_local, mta_sts }) pour fn::infra_records_declare : MX à l'apex (exclusif), SPF à l'apex (partagé, préfixe unique v=spf1), DMARC avec rua= et TXT _smtp._tls des rapports (fn::mail__dns_report_records), TXT _mta-sts et CNAME mta-sts si la politique du domaine est publiée (fn::mail__dns_sts_records, sous-lot 7b), SRV et TXT de découverte des agendas et des contacts servis par l'hôte (fn::mail__dns_dav_records), SRV de JMAP (fn::mail__dns_jmap_records), une clé DKIM par élément de $keys ({ selector, algorithm, public_key } : <sélecteur>._domainkey, exclusif) ; valeurs et durée de vie de $config (contrôlé par fn::mail__dns_config)";

-- ----------------------------------------------------------------------------
-- fn::mail__dns_hash (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail__dns_hash($tenant: record<auth_organization>, $records: array) -> string {
    RETURN fn::security_hash_string(<string> { tenant: $tenant, records: $records }, "blake3");
} COMMENT "Interne : empreinte BLAKE3 d'une déclaration (organisation et enregistrements) ; égale à celle de la dernière déclaration acceptée, rien n'est renvoyé à lyxal_infra";

-- ----------------------------------------------------------------------------
-- fn::mail__dns_keys (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail__dns_keys($domains: array) -> array {
    RETURN (SELECT id, domain, selector, algorithm, public_key FROM mail_dkim_key
        WHERE domain IN $domains AND state IN ["pending", "active", "retiring"] ORDER BY selector);
} COMMENT "Interne : clés DKIM publiées des domaines $domains (pending : en attente de publication ; active ; retiring : rotation du lot 13, encore publiée pour les messages en route), par sélecteur";

-- ----------------------------------------------------------------------------
-- fn::mail__dns_summary (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail__dns_summary($items: array) -> string {
    LET $managed = array::filter($items, |$i| $i.managed);
    IF array::len($items) > 0 AND array::len($managed) = 0 { RETURN "unmanaged"; };
    IF array::any($managed, |$i| $i.state IN ["conflict", "yielded"]) { RETURN "conflict"; };
    IF array::any($managed, |$i| $i.state = "failed") { RETURN "failed"; };
    IF array::len($managed) > 0 AND array::len($managed) = array::len($items) AND array::all($managed, |$i| $i.state = "published") { RETURN "published"; };
    RETURN "pending";
} COMMENT "Interne : état résumé d'un domaine d'après les éléments de fn::infra_records_status ou de fn::infra_records_declare ($items : { state, managed }) : unmanaged (aucun n'est dans une zone rattachée), conflict (conflit ou valeur cédée à un humain), failed, published (tous gérés et publiés), sinon pending (un nom hors zone rattachée laisse le domaine pending)";

-- ----------------------------------------------------------------------------
-- fn::mail__dns_note (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail__dns_note($domain: object, $items: array, $declared: option<object>) -> bool {
    LET $id = type::record("mail_domain_dns", record::id($domain.id));
    LET $state = fn::mail__dns_summary($items);
    LET $now = time::now();
    LET $saved = IF record::exists($id) {
        IF $declared IS NONE {
            (UPDATE ONLY $id SET state = $state, code = NONE, checked_at = $now)
        } ELSE {
            (UPDATE ONLY $id SET state = $state, code = NONE, checked_at = $now, declared_hash = $declared.hash, records = $declared.records, declared_at = $now)
        }
    } ELSE {
        (CREATE ONLY $id CONTENT { tenant: $domain.tenant, domain: $domain.id, state: $state, checked_at: $now,
            declared_hash: $declared.hash, records: $declared.records ?? 0, declared_at: IF $declared IS NONE { NONE } ELSE { $now } })
    };
    -- État de l'enregistrement TXT de chaque clé du domaine (NONE : non déclaré)
    FOR $key IN (SELECT id, selector FROM mail_dkim_key WHERE domain = $domain.id) {
        LET $name = string::concat($key.selector, "._domainkey.", $domain.name);
        UPDATE $key.id SET dns_state = array::find($items, |$i| $i.type = "TXT" AND $i.fqdn = $name).state;
    };
    RETURN $saved != NONE;
} COMMENT "Interne : note la publication d'un domaine ($domain : { id, tenant, name }) d'après les éléments de lyxal_infra ($items) : état résumé de mail_domain_dns, empreinte et nombre d'enregistrements d'une déclaration acceptée ($declared : { hash, records }, NONE pour une simple lecture), état de l'enregistrement de chaque clé DKIM (dns_state). Faux si l'écriture est filtrée par les permissions";

-- ----------------------------------------------------------------------------
-- fn::mail__dns_refused (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail__dns_refused($domain: object, $error: object) -> bool {
    LET $id = type::record("mail_domain_dns", record::id($domain.id));
    LET $saved = IF record::exists($id) {
        (UPDATE ONLY $id SET state = "refused", code = $error.code, declared_hash = NONE, checked_at = time::now())
    } ELSE {
        (CREATE ONLY $id CONTENT { tenant: $domain.tenant, domain: $domain.id, state: "refused", code: $error.code, checked_at: time::now() })
    };
    RETURN $saved != NONE;
} COMMENT "Interne : note le refus de lyxal_infra pour un domaine ($domain : { id, tenant } ; $error : erreur de lyxal_infra) : état refused, code, empreinte effacée (déclaration reprise au passage suivant)";

-- ----------------------------------------------------------------------------
-- fn::mail_dns_declare
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_dns_declare($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        domain: { checks: [|$v: any| fn::validation_record($v, "mail_domain")], required: true },
        config: { checks: [|$v: any| fn::mail__dns_config($v)], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    IF !fn::mail_can({ action: "worker" }) { RETURN fn::error_result("MAIL_PERMISSION_DENIED", $p.language, {}); };
    LET $domain = (SELECT id, tenant, name, state, dmarc_report_local, tls_report_local, mta_sts FROM ONLY $p.domain);
    IF $domain == NONE { RETURN fn::error_result("MAIL_DOMAIN_NOT_FOUND", $p.language, { domain: <string> $p.domain }); };
    IF $domain.state != "active" { RETURN fn::error_result("MAIL_DOMAIN_DISABLED", $p.language, { domain: <string> $domain.id }); };
    LET $records = fn::mail__dns_records($domain, fn::mail__dns_keys([$domain.id]), $p.config);
    LET $hash = fn::mail__dns_hash($domain.tenant, $records);
    LET $row = (SELECT state, declared_hash, records FROM ONLY type::record("mail_domain_dns", record::id($domain.id)));
    IF $row.declared_hash = $hash { RETURN fn::result_ok({ declared: false, changed: false, state: $row.state, records: $row.records }); };
    LET $declared = fn::infra_records_declare({ owner: "lyxal_mail", subject: <string> $domain.id, tenant: <string> $domain.tenant, records: $records, language: $p.language });
    IF !$declared.ok {
        IF !fn::mail__dns_refused($domain, $declared.error) { RETURN fn::error_result("MAIL_WRITE_FORBIDDEN", $p.language, { table: "mail_domain_dns" }); };
        RETURN fn::error_result("MAIL_DNS_REFUSED", $p.language, { domain: <string> $domain.id, code: $declared.error.code, details: $declared.error.details });
    };
    IF !fn::mail__dns_note($domain, $declared.data.items, { hash: $hash, records: array::len($records) }) {
        RETURN fn::error_result("MAIL_WRITE_FORBIDDEN", $p.language, { table: "mail_domain_dns" });
    };
    RETURN fn::result_ok({ declared: true, changed: $declared.data.changed, state: fn::mail__dns_summary($declared.data.items), records: array::len($records) });
} COMMENT "Déclare à lyxal_infra (fn::infra_records_declare ; propriétaire lyxal_mail, sujet : identifiant du domaine, organisation du domaine) les enregistrements d'un domaine actif ({ domain, config : { mx_hosts : 1 à 5 × { priority, host }, spf, dmarc, ttl }, language }) : MX, SPF (préfixe unique v=spf1), DMARC (v=DMARC1, rua= vers l'adresse de rapport DMARC du domaine), TXT _smtp._tls des rapports TLS (sous-lot 7a), TXT _mta-sts et CNAME mta-sts quand la politique MTA-STS du domaine n'est pas none et que l'hôte a un certificat pour mta-sts.<domaine> (sous-lot 7b), SRV et TXT _caldavs._tcp et _carddavs._tcp des services DAV de l'hôte et une clé DKIM par sélecteur pending, active ou retiring. Empreinte égale à celle de la dernière déclaration acceptée : rien n'est envoyé (declared faux). Refus de lyxal_infra : noté sur mail_domain_dns (refused, code) et rendu (MAIL_DNS_REFUSED, détail { domain, code, details }) ; MAIL_DOMAIN_NOT_FOUND, MAIL_DOMAIN_DISABLED. Rend { declared, changed, state, records }. Droit : compte de service (mail.worker, et infra.records.declare pour lyxal_infra), session système";

-- ----------------------------------------------------------------------------
-- fn::mail__dns_refresh (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail__dns_refresh($page: array, $config: object, $language: string) -> object {
    LET $ids = $page.id;
    LET $rows = (SELECT domain, state, declared_hash FROM mail_domain_dns WHERE domain IN $ids);
    LET $keys = fn::mail__dns_keys($ids);
    -- Enregistrements actuellement voulus de chaque domaine (valeurs de l'hôte, clés publiées)
    LET $wanted = array::map($page, |$d| { domain: $d, records: fn::mail__dns_records($d, array::filter($keys, |$k| $k.domain = $d.id), $config) });
    -- À déclarer : domaine actif dont l'empreinte voulue diffère de la dernière acceptée
    LET $due = array::filter($wanted, |$w| $w.domain.state = "active"
        AND fn::mail__dns_hash($w.domain.tenant, $w.records) != array::find($rows, |$r| $r.domain = $w.domain.id).declared_hash).domain.id;
    -- État relu pour les domaines dont une déclaration a été acceptée
    LET $declared = array::filter($rows, |$r| $r.declared_hash IS NOT NONE);
    IF array::len($declared) = 0 { RETURN { due: $due, refreshed: 0, error: NONE }; };
    LET $status = fn::infra_records_status({ owner: "lyxal_mail", subjects: array::map($declared, |$r| <string> $r.domain), language: $language });
    IF !$status.ok { RETURN { due: $due, refreshed: 0, error: $status.error }; };
    -- Seuls les enregistrements voulus comptent : un enregistrement retiré (clé DKIM retirée),
    -- rendu releasing puis released par lyxal_infra jusqu'à la purge, n'entre ni dans le résumé
    -- ni dans l'état d'une clé
    LET $noted = array::map($declared, |$r| {
        LET $w = array::find($wanted, |$x| $x.domain.id = $r.domain);
        RETURN fn::mail__dns_note(
            $w.domain,
            array::filter($status.data.items, |$i| $i.subject = <string> $r.domain
                AND array::any($w.records, |$x| $x.fqdn = $i.fqdn AND $x.type = $i.type)),
            NONE
        );
    });
    RETURN { due: $due, refreshed: array::len(array::filter($noted, |$n| $n)), error: IF array::all($noted, |$n| $n) { NONE } ELSE { { code: "MAIL_WRITE_FORBIDDEN" } } };
} COMMENT "Interne : pour une page de domaines ($page : { id, tenant, name, state, dmarc_report_local, tls_report_local, mta_sts }) : domaines actifs à déclarer (empreinte voulue, d'après $config et les clés publiées, différente de la dernière acceptée, ou aucune) ; état relu dans lyxal_infra (fn::infra_records_status) et noté pour ceux dont une déclaration a été acceptée, restreint aux enregistrements actuellement voulus du domaine (un enregistrement retiré, releasing ou released jusqu'à la purge, n'entre ni dans le résumé ni dans l'état d'une clé). Rend { due, refreshed, error (erreur de lyxal_infra ou MAIL_WRITE_FORBIDDEN) }";

-- ----------------------------------------------------------------------------
-- fn::mail__dns_release (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail__dns_release($subjects: array, $language: string) -> object {
    -- Sujets dont le domaine a disparu ou n'est plus actif (fiche déjà notée released : rien)
    LET $gone = array::filter($subjects, |$s| {
        LET $checked = fn::validation_record($s, "mail_domain");
        IF !$checked.valid { RETURN true; };
        LET $domain = (SELECT id, state FROM ONLY $checked.value);
        IF $domain IS NONE { RETURN true; };
        IF $domain.state = "active" { RETURN false; };
        RETURN (SELECT VALUE state FROM ONLY type::record("mail_domain_dns", record::id($domain.id))) != "released";
    });
    LET $outcomes = array::map($gone, |$s| {
        LET $released = fn::infra_records_release({ owner: "lyxal_mail", subject: $s, language: $language });
        IF !$released.ok { RETURN { ok: false, error: $released.error }; };
        LET $checked = fn::validation_record($s, "mail_domain");
        IF $checked.valid {
            UPDATE type::record("mail_domain_dns", record::id($checked.value)) SET state = "released", code = NONE, declared_hash = NONE, records = 0, checked_at = time::now();
            UPDATE mail_dkim_key SET dns_state = NONE WHERE domain = $checked.value;
        };
        RETURN { ok: true, error: NONE };
    });
    LET $failed = array::find($outcomes, |$o| !$o.ok);
    RETURN { released: array::len(array::filter($outcomes, |$o| $o.ok)), error: $failed.error };
} COMMENT "Interne : retire de lyxal_infra (fn::infra_records_release : les valeurs écrites par Lyxal sont supprimées chez l'hébergeur à la passe suivante) les sujets de $subjects dont le domaine a été supprimé ou désactivé ; la fiche mail_domain_dns d'un domaine désactivé passe released et ses clés perdent leur état DNS. Rend { released, error (première erreur de lyxal_infra) }";

-- ----------------------------------------------------------------------------
-- fn::mail_dns_sync
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_dns_sync($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        config: { checks: [|$v: any| fn::mail__dns_config($v)], required: true },
        domains: { checks: [|$v: any| fn::validation_boolean($v)], default: true },
        after: { checks: [|$v: any| fn::validation_record($v, "mail_domain")] },
        subjects: { checks: [|$v: any| fn::validation_boolean($v)], default: true },
        subjects_after: { checks: [|$v: any| fn::validation_required_string($v, 1, 128)] },
        limit: { checks: [|$v: any| fn::validation_integer($v, 1, 500)], default: 100 },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    IF !fn::mail_can({ action: "worker" }) { RETURN fn::error_result("MAIL_PERMISSION_DENIED", $p.language, {}); };
    -- Domaines, par identifiant après le curseur after
    LET $domains = IF $p.domains { (SELECT id, tenant, name, state, dmarc_report_local, tls_report_local, mta_sts FROM mail_domain WHERE $p.after IS NONE OR id > $p.after ORDER BY id LIMIT $p.limit + 1) } ELSE { [] };
    LET $page = array::slice($domains, 0, $p.limit);
    LET $refreshed = fn::mail__dns_refresh($page, $p.config, $p.language);
    IF $refreshed.error.code = "MAIL_WRITE_FORBIDDEN" { RETURN fn::error_result("MAIL_WRITE_FORBIDDEN", $p.language, { table: "mail_domain_dns" }); };
    IF $refreshed.error IS NOT NONE { RETURN fn::error_result("MAIL_DNS_REFUSED", $p.language, { code: $refreshed.error.code, details: $refreshed.error.details }); };
    -- Sujets connus de lyxal_infra, après le curseur subjects_after : domaines supprimés ou désactivés retirés
    LET $listed = IF $p.subjects { fn::infra_records_subjects({ owner: "lyxal_mail", after: $p.subjects_after, limit: $p.limit, language: $p.language }) } ELSE { NONE };
    IF $listed IS NOT NONE AND !$listed.ok { RETURN fn::error_result("MAIL_DNS_REFUSED", $p.language, { code: $listed.error.code, details: $listed.error.details }); };
    LET $released = fn::mail__dns_release($listed.data.subjects ?? [], $p.language);
    IF $released.error IS NOT NONE { RETURN fn::error_result("MAIL_DNS_REFUSED", $p.language, { code: $released.error.code, details: $released.error.details }); };
    -- Domaines actifs dont la politique MTA-STS n'est pas none mais que l'hôte ne peut pas servir
    -- (aucun certificat pour mta-sts.<domaine>) : sonde « dégradé » de l'hôte (§5.4, §14.3)
    LET $sts_uncovered = array::len(array::filter($page, |$d| $d.state = "active"
        AND ($d.mta_sts.mode ?? "none") != "none" AND !fn::mail__dns_sts_covered($d.name, $p.config)));
    RETURN fn::result_ok({
        due: $refreshed.due,
        refreshed: $refreshed.refreshed,
        released: $released.released,
        sts_uncovered: $sts_uncovered,
        next: IF array::len($domains) > $p.limit { <string> array::last($page).id } ELSE { NONE },
        subjects_next: $listed.data.next
    });
} COMMENT "Passage de la publication DNS du courrier ({ config : valeurs de l'hôte, comme fn::mail_dns_declare ; domains : vrai par défaut, after : curseur des domaines (identifiant) ; subjects : vrai par défaut, subjects_after : curseur des sujets ; limit : 1 à 500, 100 par défaut ; language }) : sur une page de domaines, rend ceux à déclarer (due : actifs dont l'empreinte voulue a changé, à passer à fn::mail_dns_declare) et relit dans lyxal_infra l'état des autres (fn::infra_records_status : mail_domain_dns.state, mail_dkim_key.dns_state) ; sur une page des sujets de lyxal_infra (fn::infra_records_subjects), retire ceux dont le domaine a été supprimé ou désactivé (fn::infra_records_release). Rend { due, refreshed, released, sts_uncovered (domaines actifs de la page dont la politique MTA-STS n'est pas none et que l'hôte ne peut pas servir faute de certificat pour mta-sts.<domaine>, sous-lot 7b), next, subjects_next } (curseurs NONE à la fin) ; refus de lyxal_infra : MAIL_DNS_REFUSED { code, details }. Droit : compte de service (mail.worker, et infra.records.declare pour lyxal_infra), session système";
