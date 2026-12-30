-- lyxal-test: assertions
-- Publication DNS des domaines de courrier par le contrat public de lyxal_infra (plan de
-- lyxal_infra, §8 ; décisions I13, I14) : domaines à déclarer, déclaration complète (MX, SPF à
-- préfixe unique, DMARC p=none avec rua= vers l'adresse de rapport DMARC, TXT _smtp._tls des
-- rapports TLS (sous-lot 7a), une clé DKIM par sélecteur publié), déclaration identique sans
-- appel, deux domaines (zone gérée, zone non rattachée : unmanaged, comme sans lyxal_infra),
-- zone qui n'accepte pas l'organisation (refus noté), état relu (publié, conflit d'un SPF
-- humain), rotation d'une clé DKIM (retiring encore publiée, retired retirée, hors du résumé et sans
-- état DNS tant que lyxal_infra garde l'enregistrement releasing ou released), désactivation et
-- suppression d'un domaine (retrait), curseurs, droits du compte de service du courrier
-- (infra.records.declare exigé par lyxal_infra), lecture par l'administrateur, écriture directe
-- filtrée, fonctions internes.
--
-- identité admin: { "id": "auth_session:admin", "pv": 1, "permissions": ["mail.domain.manage", "mail.mailbox.access", "mail.send", "auth.member.read", "auth.organization.settings.manage"] }
-- identité worker: { "id": "auth_session:worker", "pv": 1, "permissions": ["mail.worker"] }
-- identité courrier: { "id": "auth_session:courrier", "pv": 1, "permissions": ["mail.worker", "infra.records.declare"] }

-- préparation: organisations, identités et sessions, domaines vérifiés, table de passage
{
    CREATE auth_organization:alpha CONTENT { slug: "alpha", name: "Alpha BTP" };
    CREATE auth_organization:beta CONTENT { slug: "beta", name: "Beta Bois" };
    CREATE auth_identity:admin CONTENT { schema: auth_identity_schema:default_v1, traits: { email: "admin@lyxal.test" } };
    RELATE auth_identity:admin->auth_member_of->auth_organization:alpha;
    CREATE auth_session:admin CONTENT { identity: auth_identity:admin, organization: auth_organization:alpha, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d };
    FOR $name IN ["worker", "courrier"] {
        CREATE type::record("auth_identity", $name) CONTENT { schema: auth_identity_schema:default_v1, traits: { email: string::concat($name, "@lyxal.test") } };
        CREATE type::record("auth_session", $name) CONTENT { identity: type::record("auth_identity", $name), idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d };
    };
    FOR $d IN [["alpha", "alpha", "alpha.test"], ["gamma", "alpha", "gamma.test"], ["beta", "beta", "beta.test"]] {
        CREATE type::record("auth_organization_domain", $d[0]) CONTENT { organization: type::record("auth_organization", $d[1]), domain: $d[2], state: "verified", challenge_hash: "af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262" };
    };
    DEFINE TABLE OVERWRITE passe SCHEMALESS PERMISSIONS FULL;
};

-- préparation: lyxal_infra : compte, zone alpha.test gérée qui accepte alpha, zone gamma.test qui n'accepte personne ; beta.test sans zone
{
    fn::secrets_secret_create({ path: "infra/scaleway", kind: "api_key" });
    fn::infra_account_create({ key: "scw", name: "Scaleway", credentials_path: "infra/scaleway", settings: { project_id: u"0b3a6f1e-3c1d-4f2a-9a55-6f3f0a7b2c11" } });
    fn::infra_account_test_result({ account: "infra_account:scw", ok: true, zones: [{ name: "alpha.test", status: "active" }, { name: "gamma.test", status: "active" }] });
    fn::infra_zone_attach({ account: "infra_account:scw", name: "alpha.test", mode: "managed", tenants: ["auth_organization:alpha"] });
    fn::infra_zone_attach({ account: "infra_account:scw", name: "gamma.test", mode: "managed" });
};

-- préparation: domaines de courrier, clés DKIM d'alpha.test (RSA et Ed25519), valeurs de l'hôte
{
    LET $alpha = fn::mail_domain_create({ auth_domain: "auth_organization_domain:alpha" }).data.id;
    LET $gamma = fn::mail_domain_create({ auth_domain: "auth_organization_domain:gamma" }).data.id;
    LET $beta = fn::mail_domain_create({ auth_domain: "auth_organization_domain:beta" }).data.id;
    LET $rsa = fn::mail_dkim_key_create({ domain: <string> $alpha, selector: "lyx202611r", algorithm: "rsa-sha256", bits: 2048, public_key: "TUlJQklqQU5CZ2txaGtpRzl3MEJBUUVGQUFPQ0FROEFNSUlCQ2dLQ0FRRUE=", secret_path: "mail/dkim/alpha.test/lyx202611r" }).data.id;
    LET $ed = fn::mail_dkim_key_create({ domain: <string> $alpha, selector: "lyx202611e", algorithm: "ed25519-sha256", public_key: "MCowBQYDK2VwAyEA11qYAYKxCrfVS/7TyWQHOg7hcvPapiMlrwIaaPcHURo=", secret_path: "mail/dkim/alpha.test/lyx202611e" }).data.id;
    CREATE passe:ids CONTENT { alpha: <string> $alpha, gamma: <string> $gamma, beta: <string> $beta, rsa: <string> $rsa, ed: <string> $ed };
    DEFINE FUNCTION OVERWRITE fn::essai_id($name: string) -> string { RETURN (SELECT * FROM ONLY passe:ids)[$name]; };
    DEFINE FUNCTION OVERWRITE fn::essai_config() -> object {
        RETURN { mx_hosts: [{ priority: 10, host: "MX.Lyxal.test" }], spf: "v=spf1 a:mx.lyxal.test -all", dmarc: "v=DMARC1; p=none" };
    };
    -- Enregistrements voulus d'un domaine dans lyxal_infra (propriétaire lyxal_mail), par nom puis type
    DEFINE FUNCTION OVERWRITE fn::essai_records($name: string) -> array {
        RETURN (SELECT fqdn, type, values, mode, singleton_prefix, state, tenant, ttl FROM infra_record WHERE owner = "lyxal_mail" AND subject = fn::essai_id($name) ORDER BY fqdn, type);
    };
    DEFINE FUNCTION OVERWRITE fn::essai_dns($name: string) -> option<object> {
        RETURN (SELECT * FROM ONLY type::record("mail_domain_dns", record::id(type::record(fn::essai_id($name)))));
    };
};

-- test: premier passage : les trois domaines actifs sont à déclarer ; rien à relire ni à retirer ; un seul tour
-- en tant que: courrier
{
    LET $sync = fn::mail_dns_sync({ config: fn::essai_config() });
    RETURN $sync.ok AND array::sort(<array<string>> $sync.data.due) == array::sort([fn::essai_id("alpha"), fn::essai_id("gamma"), fn::essai_id("beta")])
        AND $sync.data.refreshed == 0 AND $sync.data.released == 0 AND $sync.data.next IS NONE AND $sync.data.subjects_next IS NONE;
};

-- test: déclaration d'alpha.test dans sa zone gérée : MX exclusif, SPF et DMARC partagés à préfixe unique, une clé DKIM par sélecteur, organisation du domaine ; état pending
-- en tant que: courrier
{
    LET $declared = fn::mail_dns_declare({ domain: fn::essai_id("alpha"), config: fn::essai_config() });
    LET $records = fn::essai_records("alpha");
    RETURN $declared.ok AND $declared.data == { declared: true, changed: true, state: "pending", records: 6 }
        AND $records.map(|$r| [$r.fqdn, $r.type, $r.values, $r.mode, $r.singleton_prefix]) == [
            ["_dmarc.alpha.test", "TXT", ["v=DMARC1; p=none; rua=mailto:dmarc-reports@alpha.test"], "shared", "v=DMARC1"],
            ["_smtp._tls.alpha.test", "TXT", ["v=TLSRPTv1; rua=mailto:tls-reports@alpha.test"], "exclusive", NONE],
            ["alpha.test", "MX", ["10 mx.lyxal.test"], "exclusive", NONE],
            ["alpha.test", "TXT", ["v=spf1 a:mx.lyxal.test -all"], "shared", "v=spf1"],
            ["lyx202611e._domainkey.alpha.test", "TXT", ["v=DKIM1; k=ed25519; p=MCowBQYDK2VwAyEA11qYAYKxCrfVS/7TyWQHOg7hcvPapiMlrwIaaPcHURo="], "exclusive", NONE],
            ["lyx202611r._domainkey.alpha.test", "TXT", ["v=DKIM1; k=rsa; p=TUlJQklqQU5CZ2txaGtpRzl3MEJBUUVGQUFPQ0FROEFNSUlCQ2dLQ0FRRUE="], "exclusive", NONE]
        ]
        AND $records.all(|$r| $r.state == "pending" AND $r.tenant == auth_organization:alpha AND $r.ttl == 3600)
        AND fn::essai_dns("alpha").state == "pending" AND fn::essai_dns("alpha").records == 6 AND fn::essai_dns("alpha").declared_hash IS NOT NONE
        AND (SELECT VALUE dns_state FROM mail_dkim_key WHERE domain = type::record(fn::essai_id("alpha"))) == ["pending", "pending"];
};

-- test: déclaration identique : rien n'est envoyé à lyxal_infra
-- en tant que: courrier
{
    LET $declared_at = (SELECT VALUE declared_at FROM infra_record WHERE owner = "lyxal_mail" AND subject = fn::essai_id("alpha"));
    LET $again = fn::mail_dns_declare({ domain: fn::essai_id("alpha"), config: fn::essai_config() });
    RETURN $again.data == { declared: false, changed: false, state: "pending", records: 6 }
        AND (SELECT VALUE declared_at FROM infra_record WHERE owner = "lyxal_mail" AND subject = fn::essai_id("alpha")) == $declared_at;
};

-- test: second domaine sans zone rattachée (comme sans lyxal_infra) : déclaré, unmanaged ; publication à la main
-- en tant que: courrier
{
    LET $declared = fn::mail_dns_declare({ domain: fn::essai_id("beta"), config: fn::essai_config() });
    RETURN $declared.data == { declared: true, changed: true, state: "unmanaged", records: 4 }
        AND fn::essai_records("beta").all(|$r| $r.state == "unmanaged" AND $r.tenant == auth_organization:beta)
        AND fn::essai_dns("beta").state == "unmanaged";
};

-- test: zone qui n'accepte pas l'organisation : refus de lyxal_infra noté (refused, code), empreinte absente (repris au passage suivant)
-- en tant que: courrier
{
    LET $refused = fn::mail_dns_declare({ domain: fn::essai_id("gamma"), config: fn::essai_config() });
    RETURN $refused.error.code == "MAIL_DNS_REFUSED" AND $refused.error.details.code == "INFRA_RECORD_TENANT_REFUSED" AND $refused.error.details.domain == fn::essai_id("gamma")
        AND fn::essai_dns("gamma").state == "refused" AND fn::essai_dns("gamma").code == "INFRA_RECORD_TENANT_REFUSED" AND fn::essai_dns("gamma").declared_hash IS NONE
        AND fn::essai_records("gamma") == [];
};

-- test: compte de service du courrier sans infra.records.declare : refus de lyxal_infra rendu (déclaration et relecture), jamais un succès
-- en tant que: worker
{
    LET $declared = fn::mail_dns_declare({ domain: fn::essai_id("gamma"), config: fn::essai_config() });
    LET $sync = fn::mail_dns_sync({ config: fn::essai_config() });
    RETURN $declared.error.code == "MAIL_DNS_REFUSED" AND $declared.error.details.code == "INFRA_PERMISSION_DENIED"
        AND $sync.error.code == "MAIL_DNS_REFUSED" AND $sync.error.details.code == "INFRA_PERMISSION_DENIED"
        AND fn::essai_dns("gamma").code == "INFRA_PERMISSION_DENIED";
};

-- préparation: lyxal_infra publie les enregistrements d'alpha.test (vérification sur les serveurs faisant autorité)
UPDATE infra_record SET state = "published", published_at = time::now() WHERE owner = "lyxal_mail" AND subject = fn::essai_id("alpha");

-- test: relecture : alpha.test publié et ses clés publiées (activables sans question DNS) ; gamma.test (refusé) à reprendre ; rien d'autre à déclarer
-- en tant que: courrier
{
    LET $sync = fn::mail_dns_sync({ config: fn::essai_config() });
    LET $pending = fn::mail_dkim_pending({}).data.pending;
    RETURN $sync.ok AND <array<string>> $sync.data.due == [fn::essai_id("gamma")] AND $sync.data.refreshed == 2
        AND fn::essai_dns("alpha").state == "published" AND fn::essai_dns("beta").state == "unmanaged"
        AND $pending.filter(|$k| $k.name == "alpha.test").all(|$k| $k.dns_state == "published") AND array::len($pending) == 2;
};

-- test: l'administrateur d'alpha lit l'état de chaque clé et le résumé du domaine, mais n'écrit pas la fiche ; il ne peut ni déclarer ni relire
-- en tant que: admin
{
    LET $list = fn::mail_dkim_key_list({ domain: fn::essai_id("alpha") }).data;
    LET $touched = (UPDATE mail_domain_dns SET state = "published");
    RETURN $list.items.map(|$k| [$k.selector, $k.dns_state]) == [["lyx202611e", "published"], ["lyx202611r", "published"]]
        AND $list.dns.state == "published" AND $list.dns.checked_at IS NOT NONE
        AND $touched == [] AND fn::essai_dns("beta") == NONE
        AND fn::mail_dns_declare({ domain: fn::essai_id("alpha"), config: fn::essai_config() }).error.code == "MAIL_PERMISSION_DENIED"
        AND fn::mail_dns_sync({ config: fn::essai_config() }).error.code == "MAIL_PERMISSION_DENIED";
};

-- préparation: un humain a publié son propre SPF à l'apex : conflit (foreign_singleton) noté par lyxal_infra
UPDATE infra_record SET state = "conflict", conflict = { reason: "foreign_singleton", observed: ["v=spf1 include:ailleurs.test -all"], at: time::now() } WHERE owner = "lyxal_mail" AND subject = fn::essai_id("alpha") AND fqdn = "alpha.test" AND type = "TXT";

-- test: conflit d'un SPF humain remonté au domaine ; les clés restent publiées
-- en tant que: courrier
{
    fn::mail_dns_sync({ config: fn::essai_config() });
    RETURN fn::essai_dns("alpha").state == "conflict"
        AND (SELECT VALUE dns_state FROM mail_dkim_key WHERE domain = type::record(fn::essai_id("alpha")) ORDER BY selector) == ["published", "published"];
};

-- préparation: rotation (lot 13) : l'ancienne clé RSA passe retiring, une nouvelle clé RSA est créée
{
    UPDATE type::record(fn::essai_id("rsa")) SET state = "retiring";
    LET $new = fn::mail_dkim_key_create({ domain: fn::essai_id("alpha"), selector: "lyx202612r", algorithm: "rsa-sha256", bits: 2048, public_key: "TlVPVkVMTEUgQ0xFIFJTQQ==", secret_path: "mail/dkim/alpha.test/lyx202612r" }).data.id;
    UPDATE passe:ids SET rsa_new = <string> $new;
};

-- test: rotation : alpha.test à redéclarer ; l'ancienne clé (retiring) reste publiée à côté de la nouvelle, seule la nouvelle est en attente
-- en tant que: courrier
{
    LET $sync = fn::mail_dns_sync({ config: fn::essai_config() });
    LET $declared = fn::mail_dns_declare({ domain: fn::essai_id("alpha"), config: fn::essai_config() });
    LET $dkim = fn::essai_records("alpha").filter(|$r| string::ends_with($r.fqdn, "._domainkey.alpha.test"));
    RETURN fn::essai_id("alpha") IN <array<string>> $sync.data.due AND $declared.data.records == 7
        AND $dkim.map(|$r| [$r.fqdn, $r.state]) == [["lyx202611e._domainkey.alpha.test", "published"], ["lyx202611r._domainkey.alpha.test", "published"], ["lyx202612r._domainkey.alpha.test", "pending"]]
        AND (SELECT VALUE dns_state FROM ONLY type::record(fn::essai_id("rsa_new"))) == "pending";
};

-- préparation: fin de la rotation : l'ancienne clé RSA est retirée
UPDATE type::record(fn::essai_id("rsa")) SET state = "retired";

-- test: fin de rotation : l'enregistrement de l'ancienne clé est retiré de lyxal_infra, l'état DNS de la clé effacé
-- en tant que: courrier
{
    LET $declared = fn::mail_dns_declare({ domain: fn::essai_id("alpha"), config: fn::essai_config() });
    LET $old = (SELECT VALUE state FROM infra_record WHERE owner = "lyxal_mail" AND subject = fn::essai_id("alpha") AND fqdn = "lyx202611r._domainkey.alpha.test");
    RETURN $declared.data.records == 6 AND $old == ["released"]
        AND (SELECT VALUE dns_state FROM ONLY type::record(fn::essai_id("rsa"))) IS NONE;
};

-- préparation: l'humain retire son SPF (conflit levé) ; lyxal_infra publie les enregistrements voulus d'alpha.test ; l'enregistrement de l'ancienne clé, écrit par Lyxal, est en cours de suppression chez l'hébergeur (releasing)
{
    UPDATE infra_record SET state = "published", conflict = NONE, published_at = time::now() WHERE owner = "lyxal_mail" AND subject = fn::essai_id("alpha") AND fqdn != "lyx202611r._domainkey.alpha.test";
    UPDATE infra_record SET state = "releasing" WHERE owner = "lyxal_mail" AND subject = fn::essai_id("alpha") AND fqdn = "lyx202611r._domainkey.alpha.test";
};

-- test: relecture après la rotation : l'enregistrement retiré (releasing) n'entre pas dans le résumé, le domaine reste publié ; la clé retirée ne reprend pas d'état DNS
-- en tant que: courrier
{
    LET $sync = fn::mail_dns_sync({ config: fn::essai_config() });
    RETURN $sync.ok AND !(fn::essai_id("alpha") IN <array<string>> $sync.data.due)
        AND fn::essai_dns("alpha").state == "published"
        AND (SELECT VALUE dns_state FROM ONLY type::record(fn::essai_id("rsa"))) IS NONE
        AND (SELECT VALUE dns_state FROM ONLY type::record(fn::essai_id("rsa_new"))) == "published"
        AND (SELECT VALUE dns_state FROM ONLY type::record(fn::essai_id("ed"))) == "published";
};

-- préparation: lyxal_infra a supprimé l'ancienne clé chez l'hébergeur (released, gardé jusqu'à la purge)
UPDATE infra_record SET state = "released" WHERE owner = "lyxal_mail" AND subject = fn::essai_id("alpha") AND fqdn = "lyx202611r._domainkey.alpha.test";

-- test: relecture avant la purge : l'enregistrement released n'entre pas non plus dans le résumé
-- en tant que: courrier
{
    LET $sync = fn::mail_dns_sync({ config: fn::essai_config() });
    RETURN $sync.ok AND fn::essai_dns("alpha").state == "published"
        AND (SELECT VALUE dns_state FROM ONLY type::record(fn::essai_id("rsa"))) IS NONE;
};

-- test: valeurs de l'hôte changées (MX) : redéclaration de tous les domaines déclarés
-- en tant que: courrier
{
    LET $config = object::extend(fn::essai_config(), { mx_hosts: [{ priority: 10, host: "mx1.lyxal.test" }, { priority: 20, host: "mx2.lyxal.test" }], ttl: 600 });
    LET $due = <array<string>> fn::mail_dns_sync({ config: $config }).data.due;
    LET $declared = fn::mail_dns_declare({ domain: fn::essai_id("beta"), config: $config });
    RETURN array::sort($due) == array::sort([fn::essai_id("alpha"), fn::essai_id("gamma"), fn::essai_id("beta")])
        AND $declared.data.declared
        AND fn::essai_records("beta").filter(|$r| $r.type == "MX")[0].values == ["10 mx1.lyxal.test", "20 mx2.lyxal.test"]
        AND fn::essai_records("beta").all(|$r| $r.ttl == 600);
};

-- préparation: l'administrateur désactive alpha.test ; beta.test est supprimé
{
    fn::mail_domain_update({ domain: fn::essai_id("alpha"), state: "disabled" });
    fn::mail_domain_delete({ domain: fn::essai_id("beta") });
};

-- test: domaine désactivé et domaine supprimé : leurs enregistrements sont retirés de lyxal_infra (sujets connus de lyxal_infra), la fiche du domaine désactivé passe released
-- en tant que: courrier
{
    LET $sync = fn::mail_dns_sync({ config: fn::essai_config() });
    LET $again = fn::mail_dns_sync({ config: fn::essai_config() });
    RETURN $sync.ok AND $sync.data.released == 2 AND <array<string>> $sync.data.due == [fn::essai_id("gamma")]
        AND fn::essai_records("alpha").all(|$r| $r.state == "released") AND (SELECT VALUE state FROM infra_record WHERE owner = "lyxal_mail" AND subject = fn::essai_id("beta")).all(|$s| $s == "released")
        AND fn::essai_dns("alpha").state == "released" AND fn::essai_dns("alpha").declared_hash IS NONE
        AND (SELECT VALUE dns_state FROM mail_dkim_key WHERE domain = type::record(fn::essai_id("alpha"))).all(|$s| $s IS NONE)
        AND $again.data.released == 0
        AND fn::mail_dns_declare({ domain: fn::essai_id("alpha"), config: fn::essai_config() }).error.code == "MAIL_DOMAIN_DISABLED";
};

-- préparation: alpha.test réactivé
fn::mail_domain_update({ domain: fn::essai_id("alpha"), state: "active" });

-- test: domaine réactivé : de nouveau à déclarer, puis déclaré
-- en tant que: courrier
{
    LET $due = <array<string>> fn::mail_dns_sync({ config: fn::essai_config() }).data.due;
    LET $declared = fn::mail_dns_declare({ domain: fn::essai_id("alpha"), config: fn::essai_config() });
    RETURN fn::essai_id("alpha") IN $due AND $declared.data.declared AND $declared.data.records == 6
        AND array::len(fn::essai_records("alpha").filter(|$r| $r.state != "released")) == 6;
};

-- test: curseurs : une page d'un domaine, puis la suivante ; parties désactivées une à une
-- en tant que: courrier
{
    LET $first = fn::mail_dns_sync({ config: fn::essai_config(), limit: 1, subjects: false });
    LET $second = fn::mail_dns_sync({ config: fn::essai_config(), limit: 1, after: $first.data.next, subjects: false });
    LET $subjects = fn::mail_dns_sync({ config: fn::essai_config(), limit: 1, domains: false });
    RETURN $first.data.next IS NOT NONE AND $first.data.subjects_next IS NONE AND $second.data.next IS NONE
        AND array::len(array::concat($first.data.due, $second.data.due)) == 1
        AND $subjects.data.due == [] AND $subjects.data.next IS NONE AND $subjects.data.subjects_next IS NONE;
};

-- test: entrées refusées par lyxal_core : SPF sans v=spf1, DMARC sans v=DMARC1;, aucun MX, priorité hors bornes, durée de vie trop courte, clé inconnue ; domaine inconnu
-- en tant que: courrier
{
    LET $c = fn::essai_config();
    LET $d = fn::essai_id("alpha");
    RETURN fn::mail_dns_declare({ domain: $d, config: object::extend($c, { spf: "spf1 -all" }) }).error.details == { fields: { "config.spf": ["CORE_VALIDATION_FORMAT"] } }
        AND fn::mail_dns_declare({ domain: $d, config: object::extend($c, { dmarc: "v=DMARC1 p=none" }) }).error.code == "MAIL_INVALID_PARAMETERS"
        AND fn::mail_dns_declare({ domain: $d, config: object::extend($c, { mx_hosts: [] }) }).error.code == "MAIL_INVALID_PARAMETERS"
        AND fn::mail_dns_declare({ domain: $d, config: object::extend($c, { mx_hosts: [{ priority: 70000, host: "mx.lyxal.test" }] }) }).error.details.fields["config.mx_hosts[0].priority"] != NONE
        AND fn::mail_dns_declare({ domain: $d, config: object::extend($c, { ttl: 10 }) }).error.code == "MAIL_INVALID_PARAMETERS"
        AND fn::mail_dns_declare({ domain: $d, config: object::extend($c, { autre: 1 }) }).error.code == "MAIL_INVALID_PARAMETERS"
        AND fn::mail_dns_sync({ config: $c, limit: 0 }).error.code == "MAIL_INVALID_PARAMETERS"
        AND fn::mail_dns_declare({ domain: "mail_domain:absent", config: $c }).error.code == "MAIL_DOMAIN_NOT_FOUND";
};

-- test: aucun nom de domaine ni aucune valeur dans les événements des enregistrements du courrier
{
    LET $payloads = (SELECT VALUE <string> payload FROM event_outbox WHERE string::starts_with(event_type, "infra."));
    RETURN $payloads.all(|$p| !string::contains($p, "alpha.test") AND !string::contains($p, "v=spf1") AND !string::contains($p, "DKIM1"));
};

-- test: fonctions internes : valeur DKIM, contrôle des valeurs de l'hôte, enregistrements (rapports compris), empreinte, clés publiées, résumé
{
    LET $config = fn::mail__dns_config(fn::essai_config());
    LET $records = fn::mail__dns_records({ name: "x.test", dmarc_report_local: "rua", tls_report_local: "tls-rua" }, [{ selector: "s1", algorithm: "ed25519-sha256", public_key: "QUJD" }], $config.value);
    LET $reports = fn::mail__dns_report_records({ name: "x.test", dmarc_report_local: "rua", tls_report_local: "tls-rua" }, object::extend($config.value, { dmarc: " v=DMARC1; p=reject; " }));
    RETURN fn::mail__dkim_value("rsa-sha256", "QUJD") == "v=DKIM1; k=rsa; p=QUJD" AND fn::mail__dkim_value("ed25519-sha256", "QUJD") == "v=DKIM1; k=ed25519; p=QUJD"
        AND $config.valid AND $config.value.ttl == 3600 AND !fn::mail__dns_config({ spf: "v=spf1 -all" }).valid
        AND $records.map(|$r| [$r.fqdn, $r.type]) == [["x.test", "MX"], ["x.test", "TXT"], ["_dmarc.x.test", "TXT"], ["_smtp._tls.x.test", "TXT"], ["s1._domainkey.x.test", "TXT"]]
        AND $records[2].values == ["v=DMARC1; p=none; rua=mailto:rua@x.test"] AND $records[3].values == ["v=TLSRPTv1; rua=mailto:tls-rua@x.test"]
        AND $reports.map(|$r| [$r.fqdn, $r.values, $r.mode]) == [["_dmarc.x.test", ["v=DMARC1; p=reject; rua=mailto:rua@x.test"], "shared"], ["_smtp._tls.x.test", ["v=TLSRPTv1; rua=mailto:tls-rua@x.test"], "exclusive"]]
        AND $records[0].values == ["10 mx.lyxal.test"]
        AND fn::mail__dns_hash(auth_organization:alpha, $records) == fn::mail__dns_hash(auth_organization:alpha, $records)
        AND fn::mail__dns_hash(auth_organization:alpha, $records) != fn::mail__dns_hash(auth_organization:beta, $records)
        AND fn::mail__dns_keys([type::record(fn::essai_id("alpha"))]).selector == ["lyx202611e", "lyx202612r"]
        AND fn::mail__dns_summary([]) == "pending"
        AND fn::mail__dns_summary([{ state: "unmanaged", managed: false }]) == "unmanaged"
        AND fn::mail__dns_summary([{ state: "published", managed: true }, { state: "yielded", managed: true }]) == "conflict"
        AND fn::mail__dns_summary([{ state: "published", managed: true }, { state: "failed", managed: true }]) == "failed"
        AND fn::mail__dns_summary([{ state: "published", managed: true }, { state: "unmanaged", managed: false }]) == "pending"
        AND fn::mail__dns_summary([{ state: "published", managed: true }]) == "published";
};

-- test: fonctions internes : note, refus, relecture et retrait sur un domaine
{
    LET $gamma = (SELECT id, tenant, name, state, dmarc_report_local, tls_report_local FROM ONLY type::record(fn::essai_id("gamma")));
    LET $noted = fn::mail__dns_note($gamma, [{ type: "MX", fqdn: "gamma.test", state: "published", managed: true }], { hash: "h", records: 1 });
    LET $after_note = fn::essai_dns("gamma");
    LET $refused = fn::mail__dns_refused($gamma, { code: "INFRA_RECORD_OWNED" });
    LET $refresh = fn::mail__dns_refresh([$gamma], fn::mail__dns_config(fn::essai_config()).value, "fr");
    LET $release = fn::mail__dns_release(["mail_domain:disparu", "pas un identifiant"], "fr");
    RETURN $noted AND $after_note.state == "published" AND $after_note.declared_hash == "h" AND $after_note.records == 1
        AND $refused AND fn::essai_dns("gamma").state == "refused" AND fn::essai_dns("gamma").code == "INFRA_RECORD_OWNED" AND fn::essai_dns("gamma").declared_hash IS NONE
        AND $refresh == { due: [$gamma.id], refreshed: 0, error: NONE }
        AND $release == { released: 2, error: NONE };
};

-- préparation: MTA-STS (sous-lot 7b) : l'administrateur passe alpha.test en testing
-- en tant que: admin
fn::mail_domain_update({ domain: fn::essai_id("alpha"), mta_sts: { mode: "testing", max_age: 86400 } });

-- test: MTA-STS : sans certificat de l'hôte pour mta-sts.alpha.test, rien n'est publié et le domaine est compté sts_uncovered
-- en tant que: courrier
{
    LET $sync = fn::mail_dns_sync({ config: fn::essai_config() });
    LET $other = fn::mail_dns_sync({ config: object::extend(fn::essai_config(), { mta_sts: { host: "sts.lyxal.test", certificates: ["mta-sts.gamma.test", "*.lyxal.test"] } }) });
    RETURN $sync.ok AND $sync.data.sts_uncovered == 1 AND $other.data.sts_uncovered == 1
        AND fn::mail__dns_sts_records({ name: "alpha.test", mta_sts: { mode: "testing", max_age: 86400 } }, fn::mail__dns_config(fn::essai_config()).value) == [];
};

-- test: MTA-STS : avec un certificat (nom exact ou joker), TXT _mta-sts (id = empreinte de la politique servie) et CNAME mta-sts vers l'écoute de l'hôte, exclusifs
-- en tant que: courrier
{
    LET $config = object::extend(fn::essai_config(), { mta_sts: { host: "STS.Lyxal.test", certificates: ["mta-sts.alpha.test"] } });
    LET $sync = fn::mail_dns_sync({ config: $config });
    LET $declared = fn::mail_dns_declare({ domain: fn::essai_id("alpha"), config: $config });
    LET $text = fn::mail_sts_policy_text("testing", 86400, ["mx.lyxal.test"]);
    LET $records = fn::essai_records("alpha").filter(|$r| $r.state != "released" AND string::contains($r.fqdn, "mta-sts"));
    LET $wildcard = fn::mail__dns_sts_records({ name: "alpha.test", mta_sts: { mode: "enforce", max_age: 86400 } },
        fn::mail__dns_config(object::extend(fn::essai_config(), { mta_sts: { host: "sts.lyxal.test", certificates: ["*.alpha.test"] } })).value);
    RETURN $sync.data.sts_uncovered == 0 AND fn::essai_id("alpha") IN <array<string>> $sync.data.due AND $declared.data.declared
        AND $text == "version: STSv1\r\nmode: testing\r\nmx: mx.lyxal.test\r\nmax_age: 86400\r\n"
        AND $records.map(|$r| [$r.fqdn, $r.type, $r.values, $r.mode]) == [
            ["_mta-sts.alpha.test", "TXT", [string::concat("v=STSv1; id=", string::slice(crypto::blake3($text), 0, 20))], "exclusive"],
            ["mta-sts.alpha.test", "CNAME", ["sts.lyxal.test"], "exclusive"]
        ]
        AND array::len($wildcard) == 2 AND $wildcard[0].values != $records[0].values
        AND fn::mail__dns_config(object::extend(fn::essai_config(), { mta_sts: { host: "x" } })).valid == false
        AND fn::mail__dns_config(object::extend(fn::essai_config(), { mta_sts: { host: "sts.lyxal.test", certificates: ["a b"] } })).valid == false;
};

-- test: découverte de JMAP : SRV vers le nom public de l'hôte, sans TXT ; retiré quand l'hôte ne le sert plus
-- en tant que: courrier
{
    LET $config = object::extend(fn::essai_config(), { jmap: { host: "JMAP.Lyxal.test" } });
    LET $declared = fn::mail_dns_declare({ domain: fn::essai_id("alpha"), config: $config });
    LET $found = fn::essai_records("alpha").filter(|$r| $r.state != "released" AND string::contains($r.fqdn, "_jmap."));
    LET $none = fn::mail_dns_declare({ domain: fn::essai_id("alpha"), config: fn::essai_config() });
    LET $left = fn::essai_records("alpha").filter(|$r| $r.state NOT IN ["releasing", "released"] AND string::contains($r.fqdn, "_jmap."));
    RETURN $declared.data.declared AND $none.data.declared AND $left == []
        AND $found.map(|$r| [$r.fqdn, $r.type, $r.values, $r.mode]) == [["_jmap._tcp.alpha.test", "SRV", ["0 1 443 jmap.lyxal.test"], "exclusive"]]
        AND fn::mail__dns_jmap_records({ name: "x.test" }, fn::mail__dns_config($config).value).fqdn == ["_jmap._tcp.x.test"]
        AND !fn::mail__dns_config(object::extend(fn::essai_config(), { jmap: { host: "x" } })).valid
        AND !fn::mail__dns_config(object::extend(fn::essai_config(), { jmap: {} })).valid;
};

-- test: découverte des agendas et des contacts : SRV et TXT des seuls services servis par l'hôte ; service retiré : ses enregistrements sont retirés de lyxal_infra
-- en tant que: courrier
{
    LET $with = |$services: any| object::extend(fn::essai_config(), { dav: { host: "DAV.Lyxal.test", services: $services } });
    LET $declared = fn::mail_dns_declare({ domain: fn::essai_id("alpha"), config: $with(["caldavs", "carddavs"]) });
    LET $both = fn::essai_records("alpha").filter(|$r| $r.state != "released" AND string::contains($r.fqdn, "davs."));
    LET $again = fn::mail_dns_declare({ domain: fn::essai_id("alpha"), config: $with(["caldavs"]) });
    LET $one = fn::essai_records("alpha").filter(|$r| $r.state NOT IN ["releasing", "released"] AND string::contains($r.fqdn, "davs."));
    LET $none = fn::mail_dns_declare({ domain: fn::essai_id("alpha"), config: fn::essai_config() });
    LET $left = fn::essai_records("alpha").filter(|$r| $r.state NOT IN ["releasing", "released"] AND string::contains($r.fqdn, "davs."));
    LET $contacts = fn::mail__dns_config($with(["carddavs"])).value;
    RETURN $declared.data.declared AND $again.data.declared AND $none.data.declared
        AND $both.map(|$r| [$r.fqdn, $r.type, $r.values, $r.mode]) == [
            ["_caldavs._tcp.alpha.test", "SRV", ["0 1 443 dav.lyxal.test"], "exclusive"],
            ["_caldavs._tcp.alpha.test", "TXT", ["path=/dav/"], "exclusive"],
            ["_carddavs._tcp.alpha.test", "SRV", ["0 1 443 dav.lyxal.test"], "exclusive"],
            ["_carddavs._tcp.alpha.test", "TXT", ["path=/dav/"], "exclusive"]
        ]
        AND $one.fqdn == ["_caldavs._tcp.alpha.test", "_caldavs._tcp.alpha.test"] AND $left == []
        AND fn::mail__dns_dav_records({ name: "x.test" }, $contacts).fqdn == ["_carddavs._tcp.x.test", "_carddavs._tcp.x.test"]
        AND !fn::mail__dns_config($with([])).valid AND !fn::mail__dns_config($with(["imaps"])).valid
        AND !fn::mail__dns_config($with(["caldavs", "caldavs"])).valid;
};
