-- lyxal-test: assertions
-- Inventaire et DNS inverse : comptes à inventorier, réservation (jeton perdu, garde), lecture
-- des adresses et serveurs (contrôle, écriture par différence, clés opaques), nom inverse voulu
-- (contrat public, propriétaire concurrent, droits), plan (nom à écrire, nom attendu sur le DNS,
-- nom humain en conflit jamais touché, take_over, yield, retrait seulement si le nom est encore
-- celui de Lyxal), journal sent puis done, vérification du DNS inverse, adresse disparue puis
-- revenue, fin de passe sans toucher l'état du compte, sonde (blocage SMTP d'un nœud du
-- courrier), listes, écritures filtrées par les permissions.
--
-- identité worker: { "id": "auth_session:worker", "pv": 1, "permissions": ["infra.worker"] }
-- identité lecteur: { "id": "auth_session:lecteur", "pv": 1, "permissions": ["infra.read"] }
-- identité plateforme: { "id": "auth_session:plateforme", "pv": 1, "permissions": ["infra.read", "infra.manage"] }
-- identité declarant: { "id": "auth_session:declarant", "pv": 1, "permissions": ["infra.records.declare"] }
-- identité membre: { "id": "auth_session:membre", "pv": 1, "permissions": [] }

-- préparation: comptes de service, identités, compte d'hébergeur, zone rattachée
{
    CREATE auth_application:worker CONTENT { client_id: "lyxal-test-inventaire-worker", name: "Worker", type: "machine", redirect_uris: [], state: "active", permissions_version: 1 };
    CREATE auth_session:worker CONTENT { application: auth_application:worker, kind: "service", idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d };
    CREATE auth_application:declarant CONTENT { client_id: "lyxal-test-inventaire-declarant", name: "Courrier", type: "machine", redirect_uris: [], state: "active", permissions_version: 1 };
    CREATE auth_session:declarant CONTENT { application: auth_application:declarant, kind: "service", idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d };
    CREATE auth_identity:lecteur CONTENT { schema: auth_identity_schema:default_v1, traits: { email: "lecteur@lyxal.test" } };
    CREATE auth_session:lecteur CONTENT { identity: auth_identity:lecteur, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d };
    CREATE auth_identity:plateforme CONTENT { schema: auth_identity_schema:default_v1, traits: { email: "plateforme@lyxal.test" } };
    CREATE auth_session:plateforme CONTENT { identity: auth_identity:plateforme, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d };
    CREATE auth_identity:membre CONTENT { schema: auth_identity_schema:default_v1, traits: { email: "membre@lyxal.test" } };
    CREATE auth_session:membre CONTENT { identity: auth_identity:membre, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d };
    fn::secrets_secret_create({ path: "infra/scaleway", kind: "api_key" });
    fn::infra_account_create({ key: "scw", name: "Scaleway", credentials_path: "infra/scaleway", settings: { project_id: u"0b3a6f1e-3c1d-4f2a-9a55-6f3f0a7b2c11" } });
    fn::infra_account_test_result({ account: "infra_account:scw", ok: true, zones: [{ name: "exemple.fr", status: "active" }] });
    LET $zone = fn::infra_zone_attach({ account: "infra_account:scw", name: "exemple.fr" }).data.id;
    UPDATE $zone SET nameservers = ["ns0.dom.scw.cloud", "ns1.dom.scw.cloud"];
    DEFINE TABLE OVERWRITE passe SCHEMALESS PERMISSIONS FULL;
    CREATE passe:ids CONTENT {
        v4: <string> fn::infra__inventory_key("infra_ip", infra_account:scw, "ip-v4"),
        v6: <string> fn::infra__inventory_key("infra_ip", infra_account:scw, "ip-v6"),
        server: <string> fn::infra__inventory_key("infra_server", infra_account:scw, "srv-1")
    };
};

-- test: fn::infra__inventory_key : stable, opaque, propre au compte et à la table
RETURN fn::infra__inventory_key("infra_ip", infra_account:scw, "ip-v4") == fn::infra__inventory_key("infra_ip", infra_account:scw, "ip-v4")
    AND fn::infra__inventory_key("infra_ip", infra_account:scw, "ip-v4") != fn::infra__inventory_key("infra_ip", infra_account:autre, "ip-v4")
    AND record::tb(fn::infra__inventory_key("infra_server", infra_account:scw, "srv-1")) == "infra_server"
    AND string::len(<string> record::id(fn::infra__inventory_key("infra_ip", infra_account:scw, "ip-v4"))) == 32;

-- test: comptes à inventorier : le compte actif ; un lecteur n'appelle aucune fonction du worker
-- en tant que: worker
RETURN fn::infra_inventory_due({}).data.items == [{ account: infra_account:scw }]
    AND fn::infra_inventory_due({ limit: 0 }).error.code == "INFRA_INVALID_PARAMETERS";

-- test: un lecteur n'appelle aucune fonction de l'inventaire
-- en tant que: lecteur
RETURN [
    fn::infra_inventory_due({}),
    fn::infra_inventory_claim({ account: "infra_account:scw" }),
    fn::infra_inventory_observe({ account: "infra_account:scw", claim: <string> rand::uuid::v7(), ips: [], servers: [] }),
    fn::infra_inventory_plan({ account: "infra_account:scw", claim: <string> rand::uuid::v7() }),
    fn::infra_ip_reverse_begin({ account: "infra_account:scw", claim: <string> rand::uuid::v7(), ip: "infra_ip:x" }),
    fn::infra_ip_reverse_result({ account: "infra_account:scw", claim: <string> rand::uuid::v7(), change: "infra_change:x", ok: true }),
    fn::infra_ip_verify_result({ account: "infra_account:scw", claim: <string> rand::uuid::v7(), ip: "infra_ip:x", written_at: time::now(), published: true }),
    fn::infra_inventory_release({ account: "infra_account:scw", claim: <string> rand::uuid::v7(), outcome: "done" })
].all(|$r| $r.error.code == "INFRA_PERMISSION_DENIED");

-- test: réservation : jeton UUID v7, de quoi appeler l'hébergeur sans secret ; seconde réservation refusée ; compte réservé non dû
-- en tant que: worker
{
    LET $claim = fn::infra_inventory_claim({ account: "infra_account:scw", ttl_seconds: 600 });
    LET $other = fn::infra_inventory_claim({ account: "infra_account:scw" });
    UPSERT passe:ids SET claim = $claim.data.claim;
    RETURN $claim.ok AND fn::validation_uuid_v7($claim.data.claim, true).valid AND $claim.data.provider == "scaleway"
        AND $claim.data.credentials_path == "infra/scaleway" AND $claim.data.settings.default_zone == "fr-par-1" AND $claim.data.state == "active"
        AND $other.error.code == "INFRA_ZONE_CLAIM_LOST" AND fn::infra_inventory_due({}).data.items == []
        AND fn::infra_inventory_claim({ account: "infra_account:inconnu" }).error.code == "INFRA_ACCOUNT_NOT_FOUND"
        AND fn::infra__inventory_check(infra_account:scw, "autre").code == "INFRA_ZONE_CLAIM_LOST"
        AND fn::infra__inventory_check(infra_account:scw, $claim.data.claim).account.id == infra_account:scw;
};

-- test: garde : une écriture directe ne vole pas une réservation d'inventaire en cours
-- attendu-erreur: INFRA_ZONE_CLAIM_LOST
UPDATE infra_account:scw SET inventory_claim = "autre";

-- test: contrôle des lignes lues : adresse, famille, serveur ; rangs dans les erreurs
RETURN fn::infra__inventory_ip({ provider_id: "a", address: "pas une adresse", version: "v4" }, 3).errors == { "ips[3].address": ["CORE_VALIDATION_FORMAT"] }
    AND fn::infra__inventory_ip({ provider_id: "a", address: "2001:DB8::1", version: "v6" }, 0).value.address == "2001:db8::1"
    AND fn::infra__inventory_ip({ provider_id: "a", address: "192.0.2.1", version: "v5" }, 1).errors == { "ips[1].version": ["CORE_VALIDATION_NOT_ALLOWED"] }
    AND fn::infra__inventory_server({ provider_id: "s", name: "n", state: "running", type: "DEV1-S", smtp_blocked: "oui" }, 2).errors == { "servers[2].smtp_blocked": ["CORE_VALIDATION_TYPE"] }
    AND fn::infra__inventory_server({ provider_id: "s", name: "n", state: "running", type: "DEV1-S", smtp_blocked: true }, 0).value.public_ips == [];

-- test: lecture de l'inventaire : lignes refusées, jeton étranger, puis adresses et serveurs écrits (clés opaques)
-- en tant que: worker
{
    LET $claim = (SELECT VALUE claim FROM ONLY passe:ids);
    LET $bad = fn::infra_inventory_observe({ account: "infra_account:scw", claim: $claim, ips: [{ provider_id: "x", address: "999.1.1.1", version: "v4" }], servers: [] });
    LET $twice = fn::infra_inventory_observe({ account: "infra_account:scw", claim: $claim, ips: [{ provider_id: "x", address: "192.0.2.1", version: "v4" }, { provider_id: "x", address: "192.0.2.2", version: "v4" }], servers: [] });
    LET $stranger = fn::infra_inventory_observe({ account: "infra_account:scw", claim: <string> rand::uuid::v7(), ips: [], servers: [] });
    LET $inventory = {
        account: "infra_account:scw", claim: $claim,
        ips: [
            { provider_id: "ip-v4", address: "192.0.2.25", version: "v4", provider_zone: "fr-par-1", server: "srv-1" },
            { provider_id: "ip-v6", address: "2001:db8::1", version: "v6", region: "fr-par", server: "srv-1", reverse: "mail.autre.net" },
            { provider_id: "ip-libre", address: "192.0.2.99", version: "v4", provider_zone: "fr-par-1" }
        ],
        servers: [{ provider_id: "srv-1", name: "courrier-1", provider_zone: "fr-par-1", state: "running", type: "DEV1-S", public_ips: ["192.0.2.25", "2001:db8::1"], security_groups: ["sg-1"], smtp_blocked: true }]
    };
    LET $first = fn::infra_inventory_observe($inventory);
    LET $second = fn::infra_inventory_observe($inventory);
    LET $v4 = <record> (SELECT VALUE v4 FROM ONLY passe:ids);
    RETURN $bad.error.code == "INFRA_INVALID_PARAMETERS" AND $bad.error.details.fields == { "ips[0].address": ["CORE_VALIDATION_FORMAT"] }
        AND $twice.error.code == "INFRA_INVALID_PARAMETERS" AND $stranger.error.code == "INFRA_ZONE_CLAIM_LOST"
        AND $first.data == { account: infra_account:scw, ips: 3, ips_written: 3, ips_removed: 0, ips_missing: 0, servers: 1, servers_written: 1, servers_removed: 0 }
        AND $second.data.ips_written == 0 AND $second.data.servers_written == 0
        AND (SELECT VALUE state FROM ONLY $v4) == "unmanaged"
        AND (SELECT VALUE server FROM ONLY $v4) == <record> (SELECT VALUE server FROM ONLY passe:ids)
        AND (SELECT VALUE reverse_observed FROM ONLY <record> (SELECT VALUE v6 FROM ONLY passe:ids)) == "mail.autre.net"
        AND !string::contains(<string> (SELECT VALUE id FROM infra_ip), "192.0.2");
};

-- test: contrat public : adresse inconnue, droits, nom voulu noté, déclaration identique sans écriture, autre sujet refusé
-- en tant que: plateforme
{
    LET $declared = fn::infra_ip_reverse_declare({ address: "192.0.2.25", reverse: "SMTP.exemple.fr.", owner: "manual", subject: "ptr-smtp" });
    LET $again = fn::infra_ip_reverse_declare({ address: "192.0.2.25", reverse: "smtp.exemple.fr", owner: "manual", subject: "ptr-smtp" });
    RETURN fn::infra_ip_reverse_declare({ address: "198.51.100.1", reverse: "x.exemple.fr", owner: "manual", subject: "s" }).error.code == "INFRA_IP_NOT_FOUND"
        AND fn::infra_ip_reverse_declare({ address: "192.0.2.25", reverse: "_x.exemple.fr", owner: "manual", subject: "s" }).error.code == "INFRA_INVALID_PARAMETERS"
        AND fn::infra_ip_reverse_declare({ address: "192.0.2.25", reverse: "x.exemple.fr", owner: "lyxal_mail", subject: "s" }).error.code == "INFRA_PERMISSION_DENIED"
        AND $declared.ok AND $declared.data.state == "pending" AND $declared.data.changed AND $declared.data.ip == <record> (SELECT VALUE v4 FROM ONLY passe:ids)
        AND !$again.data.changed
        AND fn::infra_ip_reverse_declare({ address: "192.0.2.25", reverse: "autre.exemple.fr", owner: "manual", subject: "autre" }).error.code == "INFRA_IP_OWNED"
        AND fn::infra_ip_reverse_declare({ address: "2001:db8::1", reverse: "smtp.exemple.fr", owner: "manual", subject: "ptr-smtp6" }).data.state == "pending";
};

-- test: compte de service déclarant : son propre propriétaire seulement ; membre : aucun droit
-- en tant que: declarant
RETURN fn::infra_ip_reverse_declare({ address: "192.0.2.25", reverse: "x.exemple.fr", owner: "manual", subject: "ptr-smtp" }).error.code == "INFRA_PERMISSION_DENIED"
    AND fn::infra_ip_reverse_declare({ address: "192.0.2.25", reverse: "x.exemple.fr", owner: "lyxal_mail", subject: "d1" }).error.code == "INFRA_IP_OWNED"
    AND fn::infra_ip_reverse_declare({ address: "192.0.2.99", owner: "lyxal_mail", subject: "d1" }).data.changed == false;

-- préparation: adresse au nom inverse humain, sans propriétaire
{
    CREATE infra_ip:humaine CONTENT { account: infra_account:scw, provider_id: "humaine", address: "192.0.2.80", version: "v4", reverse_observed: "humain.exemple.fr", state: "unmanaged" };
};

-- test: garde : un déclarant ne fait pas passer un nom humain pour celui de Lyxal par une écriture directe
-- en tant que: declarant
-- attendu-erreur: INFRA_WRITE_FORBIDDEN
UPDATE infra_ip:humaine SET reverse_applied = reverse_observed, reverse = "lyxal.exemple.fr", owner = "lyxal_mail", subject = "f1", state = "pending";

-- test: garde : un déclarant ne pose pas un état du worker par une écriture directe
-- en tant que: declarant
-- attendu-erreur: INFRA_WRITE_FORBIDDEN
UPDATE infra_ip:humaine SET reverse = "lyxal.exemple.fr", owner = "lyxal_mail", subject = "f1", state = "written", written_at = time::now();

-- test: garde : un déclarant ne prend pas le nom inverse d'un autre propriétaire par une écriture directe
-- en tant que: declarant
-- attendu-erreur: INFRA_WRITE_FORBIDDEN
UPDATE <record> (SELECT VALUE v4 FROM ONLY passe:ids) SET owner = "lyxal_mail", subject = "d1";

-- test: garde : le contrat public reste ouvert au déclarant (nom voulu, puis retrait), preuves inchangées
-- en tant que: declarant
{
    LET $declared = fn::infra_ip_reverse_declare({ address: "192.0.2.80", reverse: "lyxal.exemple.fr", owner: "lyxal_mail", subject: "f1" });
    LET $withdrawn = fn::infra_ip_reverse_declare({ address: "192.0.2.80", owner: "lyxal_mail", subject: "f1" });
    LET $row = (SELECT * FROM ONLY infra_ip:humaine);
    RETURN $declared.data.state == "pending" AND $declared.data.changed AND $withdrawn.data.state == "unmanaged" AND $withdrawn.data.changed
        AND $row.owner IS NONE AND $row.reverse_applied IS NONE AND $row.reverse_observed == "humain.exemple.fr";
};

-- test: garde : le worker garde ses écritures directes
-- en tant que: worker
{
    UPDATE infra_ip:humaine SET state = "written", written_at = time::now(), reverse_applied = "humain.exemple.fr";
    RETURN (SELECT VALUE state FROM ONLY infra_ip:humaine) == "written";
};

-- préparation: adresse au nom inverse humain retirée
{
    DELETE infra_ip:humaine;
};

-- test: membre : aucun droit sur le contrat ni l'administration
-- en tant que: membre
RETURN fn::infra_ip_reverse_declare({ address: "192.0.2.25", reverse: "x.exemple.fr", owner: "lyxal_mail", subject: "d1" }).error.code == "INFRA_PERMISSION_DENIED"
    AND fn::infra_ip_list({}).error.code == "INFRA_PERMISSION_DENIED" AND fn::infra_server_list({}).error.code == "INFRA_PERMISSION_DENIED"
    AND count(SELECT id FROM infra_ip) == 0 AND count(SELECT id FROM infra_server) == 0;

-- test: décisions du plan : retrait, nom satisfait (repris par une écriture sent), nom par défaut ou de Lyxal, take_over, nom humain
{
    LET $id = infra_ip:x;
    RETURN fn::infra__ip_plan({ id: $id, reverse: NONE, reverse_observed: NONE, reverse_applied: NONE }, []).forget
        AND fn::infra__ip_plan({ id: $id, reverse: NONE, reverse_observed: "a.exemple.fr", reverse_applied: "a.exemple.fr" }, []).action == "restore"
        AND fn::infra__ip_plan({ id: $id, reverse: NONE, reverse_observed: "humain.exemple.fr", reverse_applied: "a.exemple.fr" }, []).forget
        AND fn::infra__ip_plan({ id: $id, reverse: NONE, reverse_observed: "a.exemple.fr" }, [{ ip: $id, after: { reverse: "a.exemple.fr" } }]) == { action: "restore", conflict: NONE, satisfied: false, forget: false, adopt: true }
        AND fn::infra__ip_plan({ id: $id, reverse: NONE, reverse_observed: "humain.exemple.fr" }, [{ ip: $id, after: { reverse: "a.exemple.fr" } }]).forget
        AND fn::infra__ip_plan({ id: $id, reverse: NONE, reverse_observed: NONE }, [{ ip: $id, after: { reverse: "a.exemple.fr" } }]).forget
        AND fn::infra__ip_plan({ id: $id, reverse: NONE, reverse_observed: "a.exemple.fr" }, [{ ip: infra_ip:autre, after: { reverse: "a.exemple.fr" } }]).forget
        AND fn::infra__ip_sent_close([], NONE)
        AND fn::infra__ip_plan({ id: $id, reverse: "a.exemple.fr", reverse_observed: "a.exemple.fr" }, []).satisfied
        AND !fn::infra__ip_plan({ id: $id, reverse: "a.exemple.fr", reverse_observed: "a.exemple.fr" }, []).adopt
        AND fn::infra__ip_plan({ id: $id, reverse: "a.exemple.fr", reverse_observed: "a.exemple.fr" }, [{ ip: $id, after: { reverse: "a.exemple.fr" } }]).adopt
        AND fn::infra__ip_plan({ id: $id, reverse: "a.exemple.fr", reverse_observed: NONE }, []).action == "set"
        AND fn::infra__ip_plan({ id: $id, reverse: "a.exemple.fr", reverse_observed: "b.exemple.fr", reverse_applied: "b.exemple.fr" }, []).action == "set"
        AND fn::infra__ip_plan({ id: $id, reverse: "a.exemple.fr", reverse_observed: "h.exemple.fr", resolution: { action: "take_over" } }, []).action == "set"
        AND fn::infra__ip_plan({ id: $id, reverse: "a.exemple.fr", reverse_observed: "h.exemple.fr" }, []).conflict == { reason: "foreign_value", observed: "h.exemple.fr" }
        AND fn::infra__ip_plan({ id: $id, reverse: "a.exemple.fr", reverse_observed: "h.exemple.fr", reverse_applied: "b.exemple.fr" }, []).conflict.reason == "drift_modified";
};

-- test: plan : nom à écrire (serveurs de la zone qui couvre le nom), nom humain de l'IPv6 en conflit, noté une fois au journal
-- en tant que: worker
{
    LET $claim = (SELECT VALUE claim FROM ONLY passe:ids);
    LET $plan = fn::infra_inventory_plan({ account: "infra_account:scw", claim: $claim });
    LET $again = fn::infra_inventory_plan({ account: "infra_account:scw", claim: $claim });
    LET $v4 = <record> (SELECT VALUE v4 FROM ONLY passe:ids);
    LET $v6 = <record> (SELECT VALUE v6 FROM ONLY passe:ids);
    RETURN $plan.ok AND $plan.data.items == [{ ip: $v4, action: "set", reverse: "smtp.exemple.fr", address: "192.0.2.25", version: "v4", provider_id: "ip-v4", provider_zone: "fr-par-1", region: NONE, nameservers: ["ns0.dom.scw.cloud", "ns1.dom.scw.cloud"] }]
        AND $plan.data.conflicts == 1 AND $plan.data.verify == []
        AND (SELECT VALUE state FROM ONLY $v6) == "conflict" AND (SELECT VALUE conflict.reason FROM ONLY $v6) == "foreign_value"
        AND count(SELECT id FROM infra_change WHERE ip = $v6 AND action = "conflict") == 1 AND $again.data.items.len() == 1
        AND fn::infra_inventory_plan({ account: "infra_account:scw", claim: <string> rand::uuid::v7() }).error.code == "INFRA_ZONE_CLAIM_LOST";
};

-- test: application d'une décision : conflit gardé, propriétaire oublié, nom satisfait, écriture à faire
{
    CREATE infra_ip:essai CONTENT { account: infra_account:scw, provider_id: "essai", address: "192.0.2.77", version: "v4", reverse: "e.exemple.fr", owner: "manual", subject: "e", reverse_applied: "old.exemple.fr", state: "published" };
    LET $row = (SELECT * FROM ONLY infra_ip:essai);
    LET $write = fn::infra__ip_apply_plan($row, { action: "set", conflict: NONE, satisfied: false, forget: false, adopt: false }, []);
    LET $satisfied = fn::infra__ip_apply_plan((SELECT * FROM ONLY infra_ip:essai), { action: NONE, conflict: NONE, satisfied: true, forget: false, adopt: true }, []);
    LET $forgotten = fn::infra__ip_apply_plan((SELECT * FROM ONLY infra_ip:essai), { action: NONE, conflict: NONE, satisfied: false, forget: true, adopt: false }, []);
    LET $final = (SELECT * FROM ONLY infra_ip:essai);
    DELETE infra_ip:essai;
    RETURN $write == { kind: "write", written: true } AND $satisfied.kind == "satisfied" AND $forgotten.kind == "forgotten"
        AND $final.state == "unmanaged" AND $final.owner IS NONE AND $final.reverse_applied IS NONE;
};

-- test: nom changé depuis le plan (autre nom contrôlé, ou remise par défaut prévue) : rien n'est envoyé ni noté (stale)
-- en tant que: worker
{
    LET $claim = (SELECT VALUE claim FROM ONLY passe:ids);
    LET $v4 = (SELECT VALUE v4 FROM ONLY passe:ids);
    LET $entries = count(SELECT id FROM infra_change WHERE ip = <record> $v4);
    LET $other = fn::infra_ip_reverse_begin({ account: "infra_account:scw", claim: $claim, ip: $v4, reverse: "autre.exemple.fr" });
    LET $restore = fn::infra_ip_reverse_begin({ account: "infra_account:scw", claim: $claim, ip: $v4 });
    RETURN [$other, $restore].all(|$b| $b.ok AND !$b.data.send AND $b.data.stale AND $b.data.change IS NONE AND $b.data.state == "pending")
        AND count(SELECT id FROM infra_change WHERE ip = <record> $v4) == $entries
        AND (SELECT VALUE state FROM ONLY <record> $v4) == "pending";
};

-- test: nom pas encore publié : waiting_forward, rien n'est envoyé ; puis intention sent et écriture faite : written, écrit par Lyxal
-- en tant que: worker
{
    LET $claim = (SELECT VALUE claim FROM ONLY passe:ids);
    LET $v4 = (SELECT VALUE v4 FROM ONLY passe:ids);
    LET $waiting = fn::infra_ip_reverse_begin({ account: "infra_account:scw", claim: $claim, ip: $v4, reverse: "smtp.exemple.fr", forward: "missing" });
    LET $state_waiting = (SELECT VALUE state FROM ONLY <record> $v4);
    LET $begun = fn::infra_ip_reverse_begin({ account: "infra_account:scw", claim: $claim, ip: $v4, reverse: "smtp.exemple.fr" });
    LET $sent = (SELECT VALUE state FROM ONLY $begun.data.change);
    LET $result = fn::infra_ip_reverse_result({ account: "infra_account:scw", claim: $claim, change: <string> $begun.data.change, ok: true, provider_status: 200 });
    LET $twice = fn::infra_ip_reverse_result({ account: "infra_account:scw", claim: $claim, change: <string> $begun.data.change, ok: true });
    LET $row = (SELECT * FROM ONLY <record> $v4);
    RETURN !$waiting.data.send AND $state_waiting == "waiting_forward" AND $begun.data.send AND $begun.data.reverse == "smtp.exemple.fr" AND $sent == "sent"
        AND $result.data.state == "written" AND $row.reverse_applied == "smtp.exemple.fr" AND $row.reverse_observed == "smtp.exemple.fr" AND $row.error IS NONE
        AND (SELECT VALUE state FROM ONLY $begun.data.change) == "done" AND $twice.error.code == "INFRA_INVALID_PARAMETERS"
        AND fn::infra_ip_reverse_result({ account: "infra_account:scw", claim: $claim, change: <string> $begun.data.change, ok: false }).error.code == "INFRA_INVALID_PARAMETERS"
        AND fn::infra_ip_reverse_begin({ account: "infra_account:scw", claim: $claim, ip: "infra_ip:inconnue" }).error.code == "INFRA_IP_NOT_FOUND";
};

-- test: vérification du DNS inverse : pas encore servi, réponse d'une écriture ancienne ignorée, puis publié ; plan suivant sans écriture
-- en tant que: worker
{
    LET $claim = (SELECT VALUE claim FROM ONLY passe:ids);
    LET $v4 = (SELECT VALUE v4 FROM ONLY passe:ids);
    LET $written_at = (SELECT VALUE written_at FROM ONLY <record> $v4);
    LET $plan = fn::infra_inventory_plan({ account: "infra_account:scw", claim: $claim });
    LET $not_yet = fn::infra_ip_verify_result({ account: "infra_account:scw", claim: $claim, ip: $v4, written_at: $written_at, published: false, code: "INFRA_DNS_UNAVAILABLE" });
    LET $noted = (SELECT VALUE error.code FROM ONLY <record> $v4);
    LET $old = fn::infra_ip_verify_result({ account: "infra_account:scw", claim: $claim, ip: $v4, written_at: $written_at - 1h, published: true });
    LET $published = fn::infra_ip_verify_result({ account: "infra_account:scw", claim: $claim, ip: $v4, written_at: $written_at, published: true });
    LET $next = fn::infra_inventory_plan({ account: "infra_account:scw", claim: $claim });
    RETURN $plan.data.items == [] AND $plan.data.verify == [{ ip: <record> $v4, address: "192.0.2.25", reverse: "smtp.exemple.fr", written_at: $written_at }]
        AND $not_yet.data == { ip: <record> $v4, state: "written", skipped: false } AND $noted == "INFRA_DNS_UNAVAILABLE"
        AND $old.data.skipped AND $published.data.state == "published"
        AND $next.data.items == [] AND $next.data.verify == [] AND $next.data.satisfied == 1;
};

-- test: une personne change le nom écrit par Lyxal : conflit (drift_modified), jamais réécrit ; take_over puis nouvelle écriture
-- en tant que: worker
{
    LET $claim = (SELECT VALUE claim FROM ONLY passe:ids);
    LET $v4 = (SELECT VALUE v4 FROM ONLY passe:ids);
    UPDATE <record> $v4 SET reverse_observed = "humain.exemple.fr";
    LET $plan = fn::infra_inventory_plan({ account: "infra_account:scw", claim: $claim });
    RETURN $plan.data.items.filter(|$i| $i.ip = <record> $v4) == [] AND (SELECT VALUE state FROM ONLY <record> $v4) == "conflict"
        AND (SELECT VALUE conflict FROM ONLY <record> $v4).{ reason, observed } == { reason: "drift_modified", observed: "humain.exemple.fr" };
};

-- test: take_over par l'administrateur ; yield sur le nom humain de l'IPv6 ; hors conflit : INFRA_IP_NOT_FOUND
-- en tant que: plateforme
{
    LET $taken = fn::infra_ip_conflict_resolve({ ip: (SELECT VALUE v4 FROM ONLY passe:ids), action: "take_over" });
    LET $yielded = fn::infra_ip_conflict_resolve({ ip: (SELECT VALUE v6 FROM ONLY passe:ids), action: "yield" });
    RETURN $taken.data.state == "pending" AND $taken.data.resolution.action == "take_over" AND $yielded.data.state == "yielded"
        AND fn::infra_ip_conflict_resolve({ ip: (SELECT VALUE v6 FROM ONLY passe:ids), action: "yield" }).error.code == "INFRA_IP_NOT_FOUND"
        AND fn::infra_ip_conflict_resolve({ ip: "infra_ip:x", action: "garder" }).error.code == "INFRA_INVALID_PARAMETERS"
        AND count(SELECT id FROM infra_change WHERE action = "resolve" AND ip IS NOT NONE) == 2;
};

-- test: après take_over : nom humain remplacé une fois (take_over consommé) ; nom humain laissé (yield) jamais touché
-- en tant que: worker
{
    LET $claim = (SELECT VALUE claim FROM ONLY passe:ids);
    LET $v4 = (SELECT VALUE v4 FROM ONLY passe:ids);
    LET $plan = fn::infra_inventory_plan({ account: "infra_account:scw", claim: $claim });
    LET $begun = fn::infra_ip_reverse_begin({ account: "infra_account:scw", claim: $claim, ip: $v4, reverse: "smtp.exemple.fr" });
    LET $result = fn::infra_ip_reverse_result({ account: "infra_account:scw", claim: $claim, change: <string> $begun.data.change, ok: true });
    LET $row = (SELECT * FROM ONLY <record> $v4);
    RETURN $plan.data.items.map(|$i| $i.ip) == [<record> $v4] AND $result.data.state == "written" AND $row.resolution.applied_at IS NOT NONE
        AND (SELECT VALUE before.reverse FROM ONLY $begun.data.change) == "humain.exemple.fr"
        AND (SELECT VALUE state FROM ONLY <record> (SELECT VALUE v6 FROM ONLY passe:ids)) == "yielded";
};

-- test: écriture refusée : échec passager (état gardé, erreur notée), puis définitif (failed, plus retenté jusqu'à une nouvelle déclaration)
-- en tant que: worker
{
    LET $claim = (SELECT VALUE claim FROM ONLY passe:ids);
    LET $v4 = (SELECT VALUE v4 FROM ONLY passe:ids);
    UPDATE <record> $v4 SET reverse_observed = NONE, state = "pending";
    LET $first = fn::infra_ip_reverse_begin({ account: "infra_account:scw", claim: $claim, ip: $v4, reverse: "smtp.exemple.fr" });
    LET $transient = fn::infra_ip_reverse_result({ account: "infra_account:scw", claim: $claim, change: <string> $first.data.change, ok: false, code: "INFRA_PROVIDER_RATE_LIMITED", provider_status: 429, retryable: true });
    LET $second = fn::infra_ip_reverse_begin({ account: "infra_account:scw", claim: $claim, ip: $v4, reverse: "smtp.exemple.fr" });
    LET $permanent = fn::infra_ip_reverse_result({ account: "infra_account:scw", claim: $claim, change: <string> $second.data.change, ok: false, code: "INFRA_PROVIDER_REJECTED", provider_status: 400 });
    LET $plan = fn::infra_inventory_plan({ account: "infra_account:scw", claim: $claim });
    RETURN $transient.data.state == "pending" AND $permanent.data.state == "failed"
        AND (SELECT VALUE error.code FROM ONLY <record> $v4) == "INFRA_PROVIDER_REJECTED"
        AND (SELECT VALUE code FROM ONLY $second.data.change) == "INFRA_PROVIDER_REJECTED" AND $plan.data.items == [];
};

-- test: nouvelle déclaration après un échec : souhait repris ; retrait d'un nom écrit par Lyxal : remis par défaut au prochain inventaire
-- en tant que: plateforme
{
    LET $declared = fn::infra_ip_reverse_declare({ address: "192.0.2.25", reverse: "mx.exemple.fr", owner: "manual", subject: "ptr-smtp" });
    LET $withdrawn = fn::infra_ip_reverse_declare({ address: "192.0.2.25", owner: "manual", subject: "ptr-smtp" });
    LET $again = fn::infra_ip_reverse_declare({ address: "192.0.2.25", owner: "manual", subject: "ptr-smtp" });
    LET $row = (SELECT * FROM ONLY <record> (SELECT VALUE v4 FROM ONLY passe:ids));
    RETURN $declared.data.state == "pending" AND $withdrawn.data.state == "pending" AND $withdrawn.data.changed AND !$again.data.changed
        AND $row.reverse IS NONE AND $row.owner == "manual" AND $row.reverse_applied == "smtp.exemple.fr";
};

-- test: retrait : remis par défaut (intention sent, nom vide), propriétaire oublié
-- en tant que: worker
{
    LET $claim = (SELECT VALUE claim FROM ONLY passe:ids);
    LET $v4 = (SELECT VALUE v4 FROM ONLY passe:ids);
    UPDATE <record> $v4 SET reverse_observed = "smtp.exemple.fr";
    LET $plan = fn::infra_inventory_plan({ account: "infra_account:scw", claim: $claim });
    LET $begun = fn::infra_ip_reverse_begin({ account: "infra_account:scw", claim: $claim, ip: $v4 });
    LET $result = fn::infra_ip_reverse_result({ account: "infra_account:scw", claim: $claim, change: <string> $begun.data.change, ok: true });
    LET $row = (SELECT * FROM ONLY <record> $v4);
    RETURN $plan.data.items == [{ ip: <record> $v4, action: "restore", reverse: NONE, address: "192.0.2.25", version: "v4", provider_id: "ip-v4", provider_zone: "fr-par-1", region: NONE, nameservers: [] }]
        AND $begun.data.reverse IS NONE AND (SELECT VALUE after FROM ONLY $begun.data.change) == { reverse: NULL }
        AND $result.data.state == "unmanaged" AND $row.owner IS NONE AND $row.subject IS NONE AND $row.reverse_applied IS NONE AND $row.reverse_observed IS NONE
        AND fn::infra_ip_reverse_begin({ account: "infra_account:scw", claim: $claim, ip: $v4 }).error.code == "INFRA_IP_NOT_FOUND";
};

-- préparation: nom voulu d'une adresse libre, écriture envoyée dont la réponse est perdue (intention restée sent), nom servi par l'hébergeur
{
    UPSERT passe:ids SET libre = <string> fn::infra__inventory_key("infra_ip", infra_account:scw, "ip-libre");
    fn::infra_ip_reverse_declare({ address: "192.0.2.99", reverse: "libre.exemple.fr", owner: "manual", subject: "libre" });
    LET $claim = (SELECT VALUE claim FROM ONLY passe:ids);
    LET $begun = fn::infra_ip_reverse_begin({ account: "infra_account:scw", claim: $claim, ip: (SELECT VALUE libre FROM ONLY passe:ids), reverse: "libre.exemple.fr" });
    UPSERT passe:ids SET lost = <string> $begun.data.change;
    UPDATE <record> (SELECT VALUE libre FROM ONLY passe:ids) SET reverse_observed = "libre.exemple.fr";
};

-- test: réponse perdue puis retrait : le propriétaire est gardé (remise par défaut à décider par l'inventaire)
-- en tant que: plateforme
{
    LET $withdrawn = fn::infra_ip_reverse_declare({ address: "192.0.2.99", owner: "manual", subject: "libre" });
    LET $row = (SELECT * FROM ONLY <record> (SELECT VALUE libre FROM ONLY passe:ids));
    RETURN $withdrawn.data.state == "pending" AND $row.owner == "manual" AND $row.reverse_sent AND $row.reverse_applied IS NONE;
};

-- test: réponse perdue puis retrait : le nom visé par l'écriture de Lyxal est servi, repris et remis par défaut ; l'intention perdue est close
-- en tant que: worker
{
    LET $claim = (SELECT VALUE claim FROM ONLY passe:ids);
    LET $libre = <record> (SELECT VALUE libre FROM ONLY passe:ids);
    LET $plan = fn::infra_inventory_plan({ account: "infra_account:scw", claim: $claim });
    LET $adopted = (SELECT * FROM ONLY $libre);
    LET $begun = fn::infra_ip_reverse_begin({ account: "infra_account:scw", claim: $claim, ip: <string> $libre });
    LET $result = fn::infra_ip_reverse_result({ account: "infra_account:scw", claim: $claim, change: <string> $begun.data.change, ok: true });
    LET $row = (SELECT * FROM ONLY $libre);
    RETURN $plan.data.items.map(|$i| [$i.ip, $i.action]) == [[$libre, "restore"]]
        AND $adopted.reverse_applied == "libre.exemple.fr" AND !$adopted.reverse_sent
        AND (SELECT VALUE state FROM ONLY <record> (SELECT VALUE lost FROM ONLY passe:ids)) == "done"
        AND $begun.data.send AND $result.data.state == "unmanaged" AND $row.owner IS NONE AND $row.reverse_applied IS NONE AND !$row.reverse_sent;
};

-- préparation: nouvelle écriture dont la réponse est perdue, nom jamais servi, puis retrait
{
    fn::infra_ip_reverse_declare({ address: "192.0.2.99", reverse: "libre2.exemple.fr", owner: "manual", subject: "libre" });
    LET $claim = (SELECT VALUE claim FROM ONLY passe:ids);
    LET $begun = fn::infra_ip_reverse_begin({ account: "infra_account:scw", claim: $claim, ip: (SELECT VALUE libre FROM ONLY passe:ids), reverse: "libre2.exemple.fr" });
    UPSERT passe:ids SET lost = <string> $begun.data.change;
    fn::infra_ip_reverse_declare({ address: "192.0.2.99", owner: "manual", subject: "libre" });
};

-- test: réponse perdue, nom jamais servi, retrait : propriétaire oublié au prochain inventaire, rien n'est écrit, l'intention perdue est close (failed)
-- en tant que: worker
{
    LET $claim = (SELECT VALUE claim FROM ONLY passe:ids);
    LET $libre = <record> (SELECT VALUE libre FROM ONLY passe:ids);
    LET $kept = (SELECT VALUE state FROM ONLY $libre);
    LET $plan = fn::infra_inventory_plan({ account: "infra_account:scw", claim: $claim });
    LET $row = (SELECT * FROM ONLY $libre);
    RETURN $kept == "pending" AND $plan.data.items == [] AND $row.state == "unmanaged" AND $row.owner IS NONE AND !$row.reverse_sent
        AND (SELECT VALUE state FROM ONLY <record> (SELECT VALUE lost FROM ONLY passe:ids)) == "failed"
        AND count(SELECT id FROM infra_change WHERE ip = $libre AND state = "sent") == 0;
};

-- test: adresse disparue : oubliée sans souhait, gardée en échec avec un souhait (INFRA_IP_NOT_FOUND) ; serveur disparu supprimé ; adresse revenue reprise
-- en tant que: worker
{
    LET $claim = (SELECT VALUE claim FROM ONLY passe:ids);
    LET $v6 = <record> (SELECT VALUE v6 FROM ONLY passe:ids);
    LET $gone = fn::infra_inventory_observe({ account: "infra_account:scw", claim: $claim,
        ips: [{ provider_id: "ip-v4", address: "192.0.2.25", version: "v4", provider_zone: "fr-par-1" }], servers: [] });
    LET $row = (SELECT * FROM ONLY $v6);
    LET $declared = fn::infra_ip_reverse_declare({ address: "2001:db8::1", reverse: "smtp.exemple.fr", owner: "manual", subject: "ptr-smtp6" });
    LET $back = fn::infra_inventory_observe({ account: "infra_account:scw", claim: $claim,
        ips: [{ provider_id: "ip-v4", address: "192.0.2.25", version: "v4", provider_zone: "fr-par-1" }, { provider_id: "ip-v6", address: "2001:db8::1", version: "v6", region: "fr-par", reverse: "mail.autre.net" }], servers: [] });
    RETURN $gone.data.ips_removed == 1 AND $gone.data.ips_missing == 1 AND $gone.data.servers_removed == 1
        AND $row.missing AND $row.state == "failed" AND $row.error.code == "INFRA_IP_NOT_FOUND"
        AND $declared.error.code == "INFRA_PERMISSION_DENIED"
        AND $back.data.ips_missing == 0 AND (SELECT VALUE state FROM ONLY $v6) == "pending" AND (SELECT VALUE error FROM ONLY $v6) IS NONE
        AND count(SELECT id FROM infra_ip WHERE address = "192.0.2.99") == 0;
};

-- test: sonde : nœud du courrier derrière un groupe de sécurité qui bloque SMTP (nombres, jamais d'adresse)
-- en tant que: worker
{
    LET $claim = (SELECT VALUE claim FROM ONLY passe:ids);
    fn::infra_inventory_observe({ account: "infra_account:scw", claim: $claim,
        ips: [
            { provider_id: "ip-v4", address: "192.0.2.25", version: "v4", provider_zone: "fr-par-1", server: "srv-1" },
            { provider_id: "ip-v6", address: "2001:db8::1", version: "v6", region: "fr-par", reverse: "mail.autre.net" }
        ],
        servers: [{ provider_id: "srv-1", name: "courrier-1", provider_zone: "fr-par-1", state: "running", type: "DEV1-S", public_ips: ["192.0.2.25"], security_groups: ["sg-1"], smtp_blocked: true }] });
    UPDATE <record> (SELECT VALUE v4 FROM ONLY passe:ids) SET mail_host = true;
    LET $health = fn::infra_health({});
    RETURN $health.data.status == "degraded" AND $health.data.ips_smtp_blocked == 1 AND $health.data.ips >= 1
        AND !string::contains(<string> $health.data, "192.0.2") AND !string::contains(<string> $health.data, "courrier-1");
};

-- test: fin de passe : jeton exigé ; échec noté dans inventory_error, état du compte inchangé ; arrêt : réservation levée seulement
-- en tant que: worker
{
    LET $claim = (SELECT VALUE claim FROM ONLY passe:ids);
    LET $missing_code = fn::infra_inventory_release({ account: "infra_account:scw", claim: $claim, outcome: "failed" });
    LET $failed = fn::infra_inventory_release({ account: "infra_account:scw", claim: $claim, outcome: "failed", code: "INFRA_PROVIDER_AUTH" });
    LET $lost = fn::infra_inventory_release({ account: "infra_account:scw", claim: $claim, outcome: "done" });
    LET $second = fn::infra_inventory_claim({ account: "infra_account:scw" }).data.claim;
    LET $cancelled = fn::infra_inventory_release({ account: "infra_account:scw", claim: $second, outcome: "failed", code: "INFRA_PASS_CANCELLED" });
    LET $third = fn::infra_inventory_claim({ account: "infra_account:scw" }).data.claim;
    LET $done = fn::infra_inventory_release({ account: "infra_account:scw", claim: $third, outcome: "done" });
    RETURN $missing_code.error.code == "INFRA_INVALID_PARAMETERS" AND $failed.data.error_code == "INFRA_PROVIDER_AUTH" AND $failed.data.inventoried_at IS NONE
        AND $lost.error.code == "INFRA_ZONE_CLAIM_LOST" AND $cancelled.data.error_code == "INFRA_PROVIDER_AUTH"
        AND $done.data.error_code IS NONE AND $done.data.inventoried_at IS NOT NONE
        AND (SELECT VALUE state FROM ONLY infra_account:scw) == "active";
};

-- test: listes : adresses (filtres) et serveurs en lecture ; compte : nombre d'adresses et de serveurs, dernier inventaire
-- en tant que: lecteur
{
    LET $ips = fn::infra_ip_list({ account: "infra_account:scw" });
    LET $servers = fn::infra_server_list({ smtp_blocked: true });
    LET $account = fn::infra_account_get({ account: "infra_account:scw" });
    RETURN $ips.data.total == 2 AND $ips.data.items[0].address == "192.0.2.25" AND $ips.data.items[0].mail_host
        AND fn::infra_ip_list({ state: "pending" }).data.items.map(|$i| $i.version) == ["v6"]
        AND fn::infra_ip_list({ mail_host: true }).data.total == 1 AND fn::infra_ip_list({ state: "rien" }).error.code == "INFRA_INVALID_PARAMETERS"
        AND $servers.data.total == 1 AND $servers.data.items[0].name == "courrier-1" AND $servers.data.items[0].smtp_blocked
        AND fn::infra_server_list({ smtp_blocked: false }).data.total == 0
        AND $account.data.ips == 2 AND $account.data.servers == 1 AND $account.data.inventoried_at IS NOT NONE
        AND fn::infra__ip_view((SELECT * FROM ONLY <record> (SELECT VALUE v4 FROM ONLY passe:ids))).address == "192.0.2.25"
        AND fn::infra_ip_update({ ip: (SELECT VALUE v4 FROM ONLY passe:ids), mail_host: false }).error.code == "INFRA_PERMISSION_DENIED"
        AND fn::infra_change_list({ ip: (SELECT VALUE v4 FROM ONLY passe:ids), action: "reverse_set" }).data.total == 5;
};

-- test: nœud du courrier déclaré par l'administrateur ; adresse inconnue
-- en tant que: plateforme
RETURN fn::infra_ip_update({ ip: (SELECT VALUE v4 FROM ONLY passe:ids), mail_host: false }).data.mail_host == false
    AND fn::infra_ip_update({ ip: "infra_ip:inconnue", mail_host: true }).error.code == "INFRA_IP_NOT_FOUND"
    AND fn::infra_ip_update({ ip: (SELECT VALUE v4 FROM ONLY passe:ids) }).error.code == "INFRA_INVALID_PARAMETERS";

-- test: mise en file de l'inventaire : la session système le lance, unique pendant une minute
RETURN fn::infra__inventory_enqueue().queued == 1 AND fn::infra__inventory_enqueue().queued == 1
    AND count(SELECT id FROM scheduler_run WHERE task = scheduler_task:⟨infra.inventory⟩) == 1;

-- test: écriture par différence (fonctions internes) : inventaire inchangé, rien n'est écrit
{
    LET $servers = fn::infra__inventory_servers(infra_account:scw, [{ provider_id: "srv-1", name: "courrier-1", provider_zone: "fr-par-1", state: "running", type: "DEV1-S", public_ips: ["192.0.2.25"], security_groups: ["sg-1"], smtp_blocked: true }]);
    LET $ips = fn::infra__inventory_ips(infra_account:scw, [
        { provider_id: "ip-v4", address: "192.0.2.25", version: "v4", provider_zone: "fr-par-1", server: "srv-1" },
        { provider_id: "ip-v6", address: "2001:db8::1", version: "v6", region: "fr-par", reverse: "mail.autre.net" }
    ], $servers.by_provider);
    RETURN $servers.total == 1 AND $servers.written == 0 AND $servers.removed == 0 AND $servers.by_provider["srv-1"].id == <record> (SELECT VALUE server FROM ONLY passe:ids)
        AND $ips == { total: 2, written: 0, removed: 0, missing: 0 };
};

-- test: la chaîne du journal reste intacte avec les entrées des adresses IP
-- en tant que: lecteur
RETURN fn::infra_change_verify({}).data.valid;

-- préparation: écritures des adresses IP refusées par la table
{
    DEFINE TABLE OVERWRITE infra_ip TYPE NORMAL SCHEMAFULL PERMISSIONS FOR select FULL FOR create, update, delete NONE;
};

-- test: adresses IP : déclaration, nœud du courrier et conflit refusés par la table, erreur explicite
-- en tant que: plateforme
RETURN fn::infra_ip_reverse_declare({ address: "2001:db8::1", reverse: "autre.exemple.fr", owner: "manual", subject: "ptr-smtp6" }).error.code == "INFRA_WRITE_FORBIDDEN"
    AND fn::infra_ip_update({ ip: (SELECT VALUE v4 FROM ONLY passe:ids), mail_host: true }).error.code == "INFRA_WRITE_FORBIDDEN";

-- test: worker : une écriture d'inventaire filtrée par la table fait échouer l'appel
-- en tant que: worker
-- attendu-erreur: INFRA_WRITE_FORBIDDEN
{
    LET $claim = fn::infra_inventory_claim({ account: "infra_account:scw" }).data.claim;
    RETURN fn::infra_inventory_observe({ account: "infra_account:scw", claim: $claim, ips: [{ provider_id: "ip-neuve", address: "192.0.2.50", version: "v4" }], servers: [] });
};
