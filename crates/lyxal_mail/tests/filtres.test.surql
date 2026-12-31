-- lyxal-test: assertions
-- Filtres Sieve (lot 10, sous-lot 10b) : scripts du titulaire (écriture, version attendue, nom,
-- lecture, liste, place, activation, renommage, suppression), limites de l'organisation par les
-- fonctions et par la garde (écriture directe), script cassé, préparation de la remise,
-- identifiants déjà vus (réservés par une remise) ; remise vers plusieurs dossiers (rôle, chemin créé, dossier absent,
-- dossier nommé deux fois, drapeaux, mots-clés), message écarté, message refusé (raison gardée
-- et rendue au nouvel essai), doublon ; résolution avec le
-- script actif ; redirection et réponse d'absence déposées par le compte de service (redirection
-- extérieure fermée par défaut) ; événements mail.sieve.* sans donnée personnelle ; liste des
-- comptes qui redirigent pour l'administrateur, sans nom ni texte ; purge, suppression du compte
-- et de l'organisation.
--
-- identité admin: { "id": "auth_session:admin", "pv": 1, "permissions": ["mail.domain.manage", "mail.mailbox.access", "auth.member.read", "auth.organization.settings.manage"] }
-- identité jean: { "id": "auth_session:jean", "pv": 1, "permissions": ["mail.mailbox.access"] }
-- identité marie: { "id": "auth_session:marie", "pv": 1, "permissions": ["mail.mailbox.access"] }
-- identité paul: { "id": "auth_session:paul", "pv": 1, "permissions": [] }
-- identité autre: { "id": "auth_session:autre", "pv": 1, "permissions": ["mail.domain.manage", "mail.mailbox.access", "auth.member.read", "auth.organization.settings.manage"] }
-- identité worker: { "id": "auth_session:worker", "pv": 1, "permissions": ["mail.worker", "storage.worker"] }

-- préparation: organisations alpha et beta, identités et sessions lyxal_auth, domaines vérifiés, table de passage
{
    CREATE auth_organization:alpha CONTENT { slug: "alpha", name: "Alpha BTP" };
    CREATE auth_organization:beta CONTENT { slug: "beta", name: "Beta Bois" };
    FOR $person IN [["admin", "alpha"], ["jean", "alpha"], ["marie", "alpha"], ["paul", "alpha"], ["autre", "beta"]] {
        LET $identity = type::record("auth_identity", $person[0]);
        LET $organization = type::record("auth_organization", $person[1]);
        CREATE $identity CONTENT { schema: auth_identity_schema:default_v1, traits: { email: string::concat($person[0], "@lyxal.test") } };
        RELATE $identity->auth_member_of->$organization;
        CREATE type::record("auth_session", $person[0]) CONTENT { identity: $identity, organization: $organization, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d };
    };
    CREATE auth_identity:worker CONTENT { schema: auth_identity_schema:default_v1, traits: { email: "worker@lyxal.test" } };
    CREATE auth_session:worker CONTENT { identity: auth_identity:worker, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d };
    CREATE auth_organization_domain:alpha CONTENT { organization: auth_organization:alpha, domain: "alpha.test", state: "verified", challenge_hash: "af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262" };
    CREATE auth_organization_domain:beta CONTENT { organization: auth_organization:beta, domain: "beta.test", state: "verified", challenge_hash: "af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262" };
    DEFINE TABLE OVERWRITE passe SCHEMALESS PERMISSIONS FULL;
};

-- préparation: domaines, comptes de jean, marie et paul (alpha) et d'autre (beta), alias equipe, buckets chiffrés du courrier
{
    LET $domain = fn::mail_domain_create({ auth_domain: "auth_organization_domain:alpha" }).data.id;
    LET $domain_beta = fn::mail_domain_create({ auth_domain: "auth_organization_domain:beta" }).data.id;
    LET $jean = fn::mail_account_create({ identity: "auth_identity:jean", domain: <string> $domain, local_part: "jean" }).data.account.id;
    LET $marie = fn::mail_account_create({ identity: "auth_identity:marie", domain: <string> $domain, local_part: "marie" }).data.account.id;
    LET $paul = fn::mail_account_create({ identity: "auth_identity:paul", domain: <string> $domain, local_part: "paul" }).data.account.id;
    LET $autre = fn::mail_account_create({ identity: "auth_identity:autre", domain: <string> $domain_beta, local_part: "autre" }).data.account.id;
    fn::mail_address_create({ domain: <string> $domain, local_part: "equipe", kind: "alias", targets: [<string> $jean, <string> $marie] });
    fn::storage_bucket_create({ tenant: "auth_organization:alpha", name: "lyxal-mail", encrypted: true, emit_events: false });
    fn::storage_bucket_create({ tenant: "auth_organization:beta", name: "lyxal-mail", encrypted: true, emit_events: false });
    LET $box = |$account, $role| <string> (SELECT VALUE id FROM ONLY mail_mailbox WHERE account = $account AND role = $role LIMIT 1);
    CREATE passe:ids CONTENT {
        domain: <string> $domain, jean: <string> $jean, marie: <string> $marie, paul: <string> $paul, autre: <string> $autre,
        jean_inbox: $box($jean, "inbox"), jean_junk: $box($jean, "junk"), jean_archive: $box($jean, "archive")
    };
    DEFINE FUNCTION OVERWRITE fn::essai_id($name: string) -> string { RETURN (SELECT * FROM ONLY passe:ids)[$name]; };
    DEFINE FUNCTION OVERWRITE fn::essai_garder($name: string, $value: any) -> any { UPSERT passe:garde MERGE object::from_entries([[$name, $value]]); RETURN $value; };
    DEFINE FUNCTION OVERWRITE fn::essai_garde($name: string) -> any { RETURN (SELECT * FROM ONLY passe:garde)[$name]; };
};

-- préparation: aides d'essai : résumé de compilation, empreinte, fichier écrit, élément de remise, compteurs recalculés, événements
{
    DEFINE FUNCTION OVERWRITE fn::essai_resume($redirect: bool, $dynamic: bool) -> object {
        RETURN { requires: IF $redirect { ["fileinto", "variables"] } ELSE { ["fileinto"] }, redirect: $redirect, redirect_dynamic: $dynamic, vacation: false, reject: false, editheader: false, include: false };
    };
    DEFINE FUNCTION OVERWRITE fn::essai_cle($n: int) -> string { RETURN string::concat(string::repeat("0", 60), <string> (1000 + $n)); };
    DEFINE FUNCTION OVERWRITE fn::essai_fichier($account: string, $key: string, $size: int) -> string {
        LET $tenant = (SELECT VALUE tenant FROM ONLY type::record($account));
        LET $bucket = (SELECT VALUE id FROM ONLY storage_bucket WHERE tenant = $tenant AND name = "lyxal-mail" LIMIT 1);
        LET $object = fn::storage_object_begin({ bucket: <string> $bucket, key: $key, filename: "message.eml", declared_size: $size }).data;
        fn::storage_object_commit({ object: <string> $object.id, size: $size, content_type: "message/rfc822", blake3: "af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262", content_key: "enc:v2:essai-files-1:QUJD" });
        RETURN <string> $object.id;
    };
    DEFINE FUNCTION OVERWRITE fn::essai_element($account: string, $n: int, $extra: object) -> object {
        LET $size = $extra.size ?? 100;
        LET $reserved = fn::mail_delivery_begin({ account: $account, size: $size, delivery_key: fn::essai_cle($n) }).data;
        RETURN object::extend({
            content: <string> $reserved.content, object: fn::essai_fichier($account, $reserved.storage_key, $size), received_at: time::now(), delivery_key: fn::essai_cle($n),
            envelope: { subject: "Facture", from: [{ name: "Expéditeur", address: "exp@ailleurs.test" }] }, structure: { type: "text/plain", size: $size },
            message_id: string::concat("m", <string> $n, "@ailleurs.test"),
            reception: { spf: "pass", dkim: "pass", dmarc: "pass", iprev: "pass", antivirus: "not_scanned", spam: { verdict: "not_scanned" }, tls: true }
        }, object::remove($extra, "size"));
    };
    DEFINE FUNCTION OVERWRITE fn::essai_coherent($account: string) -> bool {
        LET $id = type::record($account);
        LET $boxes = (SELECT id, total, unseen, size, uid_next FROM mail_mailbox WHERE account = $id);
        LET $messages = (SELECT mailbox, seen, size, uid, modseq FROM mail_message WHERE account = $id);
        LET $owner = (SELECT message_count, used_bytes, modseq FROM ONLY $id);
        RETURN $boxes.all(|$b| {
            LET $mine = $messages.filter(|$m| $m.mailbox = $b.id);
            RETURN $b.total == array::len($mine) AND $b.unseen == array::len($mine.filter(|$m| !$m.seen)) AND $b.size == math::sum($mine.map(|$m| $m.size))
                AND $mine.all(|$m| $m.uid < $b.uid_next);
        }) AND $owner.message_count == array::len($messages) AND $owner.used_bytes == math::sum($messages.map(|$m| $m.size));
    };
    DEFINE FUNCTION OVERWRITE fn::essai_evenements($type: string) -> array {
        RETURN (SELECT VALUE payload FROM event_outbox WHERE event_type = $type ORDER BY created_at);
    };
};

-- test: internes : nom (espaces de bord retirés, caractères de contrôle et séparateurs refusés, longueur), erreur de paramètres, résumé, limites par défaut, place, clés, gardes sans objet
{
    LET $jean = type::record(fn::essai_id("jean"));
    LET $limits = fn::mail_sieve_limits(auth_organization:alpha, $jean);
    RETURN fn::mail_sieve_name_check("  Filtre ").value == "Filtre" AND fn::mail_sieve_name_check("vacation").valid AND !fn::mail_sieve_name_check("a\u{2028}b").valid AND !fn::mail_sieve_name_check("a\u{2029}b").valid AND !fn::mail_sieve_name_check("a\tb").valid
        AND !fn::mail_sieve_name_check("").valid AND !fn::mail_sieve_name_check(string::repeat("a", 129)).valid AND !fn::mail_sieve_name_check(12).valid
        AND fn::mail_sieve_params_error({ by_field: { name: ["CORE_VALIDATION_FORMAT"] } }, "fr").error.code == "MAIL_SIEVE_NAME_INVALID"
        AND fn::mail_sieve_params_error({ by_field: { name: ["CORE_VALIDATION_FORMAT"], content: ["CORE_VALIDATION_REQUIRED"] } }, 3).error.code == "MAIL_INVALID_PARAMETERS"
        AND fn::mail_sieve_summary_check(fn::essai_resume(true, false)).valid
        AND !fn::mail_sieve_summary_check(object::extend(fn::essai_resume(false, false), { autre: true })).valid
        AND !fn::mail_sieve_summary_check({ requires: [] }).valid
        AND $limits == { max_scripts: 32, max_script_bytes: 65536, max_total_bytes: 1048576, count: 0, total: 0 }
        AND fn::mail_sieve_space_code($limits, NONE, 100) IS NONE AND fn::mail_sieve_space_code($limits, NONE, 65537) == "MAIL_SIEVE_SCRIPT_TOO_LARGE"
        AND fn::mail_sieve_space_code(object::extend($limits, { count: 32 }), NONE, 10) == "MAIL_SIEVE_SCRIPT_LIMIT"
        AND fn::mail_sieve_space_code(object::extend($limits, { count: 32 }), 5, 10) IS NONE
        AND fn::mail_sieve_space_code(object::extend($limits, { total: 1048570 }), NONE, 10) == "MAIL_SIEVE_SPACE_EXCEEDED"
        AND fn::mail_sieve_space_code(object::extend($limits, { total: 1048570 }), 20, 10) IS NONE
        AND fn::mail_sieve_seen_key($jean, "ab") == type::record("mail_sieve_seen", string::concat(<string> record::id($jean), "_ab"))
        AND fn::mail_sieve_seen_refusal(NONE, NONE) IS NONE
        AND fn::mail_sieve_script_refusal({ tenant: auth_organization:absente, account: $jean, active: true }, NONE) IS NONE
        AND fn::mail_sieve_owner_check($jean, true, false) == { code: NONE, account: { id: $jean, tenant: auth_organization:alpha, identity: auth_identity:jean, state: "active" } }
        AND fn::mail_sieve_owner_check(mail_account:absent, false, true).code == "MAIL_ACCOUNT_NOT_FOUND"
        AND fn::mail_sieve_seen_purge(10) == 0;
};

-- test: écriture par le titulaire : création inactive en version 1, réécriture du même nom sans la casse (version + 1), version attendue, liste et lecture
-- en tant que: jean
{
    LET $first = fn::mail_sieve_script_put({ name: " Principal ", content: "keep;", summary: fn::essai_resume(false, false) });
    LET $second = fn::mail_sieve_script_put({ name: "PRINCIPAL", content: "discard;", summary: fn::essai_resume(false, false) });
    LET $stale = fn::mail_sieve_script_put({ name: "principal", content: "stop;", summary: fn::essai_resume(false, false), version: 1 });
    LET $absent = fn::mail_sieve_script_put({ name: "absent", content: "stop;", summary: fn::essai_resume(false, false), version: 1 });
    LET $third = fn::mail_sieve_script_put({ name: "Principal", content: "keep;", summary: fn::essai_resume(false, false), version: 2 });
    LET $tri = fn::mail_sieve_script_put({ account: fn::essai_id("jean"), name: "Tri", content: "redirect \"marie@alpha.test\";", summary: fn::essai_resume(true, false) });
    fn::essai_garder("principal", <string> $first.data.script);
    fn::essai_garder("tri", <string> $tri.data.script);
    LET $list = fn::mail_sieve_script_list({}).data;
    LET $got = fn::mail_sieve_script_get({ script: <string> $first.data.script }).data;
    RETURN $first.data.created AND $first.data.version == 1 AND string::starts_with(<string> record::id($first.data.script), "s")
        AND $second.data == { script: $first.data.script, created: false, version: 2 }
        AND $stale.error.{ code, details } == { code: "MAIL_SIEVE_VERSION_CONFLICT", details: { version: 2 } }
        AND $absent.error.code == "MAIL_SIEVE_VERSION_CONFLICT"
        AND $third.data.version == 3 AND $tri.data.created
        AND $list.has_more == false AND $list.items.name == ["Principal", "Tri"]
        AND $list.items[0] == { script: $first.data.script, name: "Principal", active: false, size: 5, version: 3, broken: false, updated_at: $list.items[0].updated_at }
        AND fn::mail_sieve_script_list({ limit: 1 }).data.has_more == true
        AND $got == { script: $first.data.script, name: "Principal", content: "keep;", active: false, size: 5, version: 3, summary: fn::essai_resume(false, false), broken: false }
        AND fn::mail_sieve_script_get({ name: "TRI" }).data.content == "redirect \"marie@alpha.test\";"
        AND fn::mail_sieve_script_get({ name: "inconnu" }).error.code == "MAIL_SIEVE_SCRIPT_NOT_FOUND"
        AND fn::mail_sieve_script_get({ script: "mail_sieve_script:absent" }).error.code == "MAIL_SIEVE_SCRIPT_NOT_FOUND";
};

-- test: entrées refusées : nom à caractère de contrôle ou séparateur, vide, trop long (MAIL_SIEVE_NAME_INVALID) ; résumé absent ou faux, clé inconnue, texte qui n'est pas une chaîne, script et nom ensemble (MAIL_INVALID_PARAMETERS)
-- en tant que: jean
{
    LET $base = { name: "Essai", content: "keep;", summary: fn::essai_resume(false, false) };
    RETURN ["a\tb", "a\u{2028}b", "", "   ", string::repeat("a", 129)].all(|$n| fn::mail_sieve_script_put(object::extend($base, { name: $n })).error.code == "MAIL_SIEVE_NAME_INVALID")
        AND [{ summary: NONE }, { summary: { redirect: true } }, { autre: 1 }, { content: 3 }, { version: 0 }, { name: 3 }].all(|$e| fn::mail_sieve_script_put(object::extend($base, $e)).error.code == "MAIL_INVALID_PARAMETERS")
        AND fn::mail_sieve_script_get({ script: fn::essai_garde("principal"), name: "Principal" }).error.code == "MAIL_INVALID_PARAMETERS"
        AND fn::mail_sieve_script_get({}).error.code == "MAIL_INVALID_PARAMETERS"
        AND fn::mail_sieve_script_list({ limit: 257 }).error.code == "MAIL_INVALID_PARAMETERS"
        AND fn::mail_sieve_script_space({ name: "x" }).error.code == "MAIL_INVALID_PARAMETERS"
        AND fn::mail_sieve_script_rename({ script: fn::essai_garde("tri") }).error.code == "MAIL_INVALID_PARAMETERS"
        AND fn::mail_sieve_script_delete({}).error.code == "MAIL_INVALID_PARAMETERS"
        AND fn::mail_sieve_script_activate({ script: "mail_account:x" }).error.code == "MAIL_INVALID_PARAMETERS"
        AND fn::mail_sieve_script_activate({ script: fn::essai_garde("principal"), name: "Principal" }).error.code == "MAIL_INVALID_PARAMETERS"
        AND fn::mail_sieve_script_activate({ name: "" }).error.code == "MAIL_INVALID_PARAMETERS";
};

-- test: un autre membre ne voit ni ne change les scripts de jean (ni lecture, ni liste, ni écriture, ni activation)
-- en tant que: marie
{
    LET $principal = fn::essai_garde("principal");
    RETURN fn::mail_sieve_script_get({ script: $principal }).error.code == "MAIL_SIEVE_SCRIPT_NOT_FOUND"
        AND fn::mail_sieve_script_get({ account: fn::essai_id("jean"), name: "Principal" }).error.code IN ["MAIL_ACCOUNT_NOT_FOUND", "MAIL_PERMISSION_DENIED"]
        AND fn::mail_sieve_script_list({ account: fn::essai_id("jean") }).error.code IN ["MAIL_ACCOUNT_NOT_FOUND", "MAIL_PERMISSION_DENIED"]
        AND fn::mail_sieve_script_put({ account: fn::essai_id("jean"), name: "Pirate", content: "keep;", summary: fn::essai_resume(false, false) }).error.code IN ["MAIL_ACCOUNT_NOT_FOUND", "MAIL_PERMISSION_DENIED"]
        AND fn::mail_sieve_script_activate({ script: $principal }).error.code == "MAIL_SIEVE_SCRIPT_NOT_FOUND"
        AND fn::mail_sieve_script_activate({ account: fn::essai_id("jean"), name: "Principal" }).error.code IN ["MAIL_ACCOUNT_NOT_FOUND", "MAIL_PERMISSION_DENIED"]
        AND fn::mail_sieve_script_activate({ name: "Principal" }).error.code IN ["MAIL_ACCOUNT_NOT_FOUND", "MAIL_SIEVE_SCRIPT_NOT_FOUND"]
        AND fn::mail_sieve_script_rename({ script: $principal, name: "Autre" }).error.code == "MAIL_SIEVE_SCRIPT_NOT_FOUND"
        AND fn::mail_sieve_script_delete({ script: $principal }).error.code == "MAIL_SIEVE_SCRIPT_NOT_FOUND"
        AND array::len(SELECT * FROM mail_sieve_script) == 0
        AND fn::mail_sieve_script_list({}).data == { items: [], has_more: false };
};

-- test: titulaire sans mail.mailbox.access : son compte ne lui est pas rendu par la session
-- en tant que: paul
RETURN fn::mail_sieve_script_list({}).error.code == "MAIL_ACCOUNT_NOT_FOUND"
    AND fn::mail_sieve_script_put({ name: "Essai", content: "keep;", summary: fn::essai_resume(false, false) }).error.code == "MAIL_ACCOUNT_NOT_FOUND"
    AND fn::mail_sieve_script_space({ account: fn::essai_id("paul"), name: "Essai", size: 10 }).error.code IN ["MAIL_ACCOUNT_NOT_FOUND", "MAIL_PERMISSION_DENIED"];

-- test: l'administrateur de l'organisation ne lit pas les scripts (décision M11) ; le compte de service si (préparation de la remise)
-- en tant que: admin
RETURN fn::mail_sieve_script_get({ script: fn::essai_garde("principal") }).error.code == "MAIL_SIEVE_SCRIPT_NOT_FOUND"
    AND fn::mail_sieve_script_list({ account: fn::essai_id("jean") }).error.code IN ["MAIL_ACCOUNT_NOT_FOUND", "MAIL_PERMISSION_DENIED"]
    AND array::len(SELECT * FROM mail_sieve_script) == 0;

-- test: le compte de service lit un script avec son texte ; il ne l'écrit pas
-- en tant que: worker
RETURN fn::mail_sieve_script_get({ script: fn::essai_garde("principal") }).data.content == "keep;"
    AND fn::mail_sieve_script_put({ account: fn::essai_id("jean"), name: "Essai", content: "keep;", summary: fn::essai_resume(false, false) }).error.code == "MAIL_PERMISSION_DENIED";

-- test: place (HAVESPACE) : nouveau script, script remplacé, trop grand
-- en tant que: jean
RETURN fn::mail_sieve_script_space({ name: "Neuf", size: 100 }).data == { allowed: true, code: NONE }
    AND fn::mail_sieve_script_space({ name: "Neuf", size: 65537 }).data == { allowed: false, code: "MAIL_SIEVE_SCRIPT_TOO_LARGE" };

-- test: limites de l'organisation : trois scripts, 64 Kio en tout
-- en tant que: admin
RETURN fn::mail_settings_set({ tenant: "auth_organization:alpha", sieve_max_scripts: 3, sieve_max_total_bytes: 65536 }).ok;

-- test: limites appliquées par les fonctions : nombre, taille, volume ; remplacement d'un script du même nom compté une fois
-- en tant que: jean
{
    LET $third = fn::mail_sieve_script_put({ name: "Gros", content: "keep;", summary: fn::essai_resume(false, false) });
    LET $fourth = fn::mail_sieve_script_put({ name: "Quatre", content: "keep;", summary: fn::essai_resume(false, false) });
    LET $large = fn::mail_sieve_script_put({ name: "Gros", content: string::repeat("a", 65537), summary: fn::essai_resume(false, false) });
    LET $space = fn::mail_sieve_script_put({ name: "Gros", content: string::repeat("a", 65530), summary: fn::essai_resume(false, false) });
    LET $fits = fn::mail_sieve_script_put({ name: "Gros", content: string::repeat("a", 60000), summary: fn::essai_resume(false, false) });
    fn::essai_garder("gros", <string> $third.data.script);
    RETURN $third.ok AND $fourth.error.code == "MAIL_SIEVE_SCRIPT_LIMIT" AND $large.error.code == "MAIL_SIEVE_SCRIPT_TOO_LARGE"
        AND $space.error.code == "MAIL_SIEVE_SPACE_EXCEEDED" AND $space.error.details.max_total_bytes == 65536 AND $fits.data.version == 2
        AND fn::mail_sieve_script_space({ name: "Quatre", size: 10 }).data.code == "MAIL_SIEVE_SCRIPT_LIMIT"
        AND fn::mail_sieve_script_space({ name: "gros", size: 65530 }).data.code == "MAIL_SIEVE_SPACE_EXCEEDED"
        AND fn::mail_sieve_script_space({ name: "gros", size: 60000 }).data.allowed;
};

-- test: limites appliquées par la garde : création directe au-delà du nombre
-- en tant que: jean
-- attendu-erreur: MAIL_SIEVE_SCRIPT_LIMIT
CREATE mail_sieve_script:direct CONTENT { tenant: auth_organization:alpha, account: type::record(fn::essai_id("jean")), owner: auth_identity:jean, name: "Direct", content: "keep;", summary: fn::essai_resume(false, false) };

-- test: garde : texte changé sans nouvelle version
-- en tant que: jean
-- attendu-erreur: MAIL_WRITE_FORBIDDEN
UPDATE type::record(fn::essai_garde("principal")) SET content = "discard;";

-- test: garde : texte agrandi au-delà du volume par une écriture directe
-- en tant que: jean
-- attendu-erreur: MAIL_SIEVE_SPACE_EXCEEDED
UPDATE type::record(fn::essai_garde("principal")) SET content = string::repeat("b", 6000), version = version + 1;

-- test: garde : le compte de service ne change pas le nom d'un script
-- en tant que: worker
-- attendu-erreur: MAIL_WRITE_FORBIDDEN
UPDATE type::record(fn::essai_garde("principal")) SET name = "Autre";

-- test: suppression (script inactif), renommage : nom pris sans la casse (clé du script qui le porte), nom refusé, texte et version inchangés
-- en tant que: jean
{
    LET $deleted = fn::mail_sieve_script_delete({ script: fn::essai_garde("gros") });
    LET $taken = fn::mail_sieve_script_rename({ script: fn::essai_garde("tri"), name: "principal" });
    LET $reserved = fn::mail_sieve_script_rename({ script: fn::essai_garde("tri"), name: "a\u{2028}b" });
    LET $renamed = fn::mail_sieve_script_rename({ script: fn::essai_garde("tri"), name: "Redirection" });
    RETURN $deleted.data.script == type::record(fn::essai_garde("gros")) AND !record::exists(type::record(fn::essai_garde("gros")))
        AND fn::mail_sieve_script_delete({ script: fn::essai_garde("gros") }).error.code == "MAIL_SIEVE_SCRIPT_NOT_FOUND"
        AND $taken.error.code == "MAIL_SIEVE_SCRIPT_EXISTS" AND $taken.error.details.script == <string> record::id(type::record(fn::essai_garde("principal"))) AND $reserved.error.code == "MAIL_SIEVE_NAME_INVALID"
        AND $renamed.data.name == "Redirection" AND fn::mail_sieve_script_get({ name: "redirection" }).data.{ version, size } == { version: 1, size: 28 };
};

-- test: activation par script ou par nom sans la casse (SETACTIVE) : un seul actif, l'ancien désactivé d'abord ; même script : rien ; nom absent ; script actif jamais supprimé par la fonction
-- en tant que: jean
{
    LET $principal = type::record(fn::essai_garde("principal"));
    LET $tri = type::record(fn::essai_garde("tri"));
    LET $first = fn::mail_sieve_script_activate({ script: <string> $tri }).data;
    LET $second = fn::mail_sieve_script_activate({ name: "PRINCIPAL" }).data;
    LET $same = fn::mail_sieve_script_activate({ script: <string> $principal, account: fn::essai_id("jean") }).data;
    LET $same_name = fn::mail_sieve_script_activate({ name: "principal", account: fn::essai_id("jean") }).data;
    RETURN $first == { active: $tri, previous: NONE } AND $second == { active: $principal, previous: $tri } AND $same == { active: $principal, previous: $principal }
        AND $same_name == { active: $principal, previous: $principal }
        AND fn::mail_sieve_script_activate({ name: "Absent" }).error.code == "MAIL_SIEVE_SCRIPT_NOT_FOUND"
        AND fn::mail_sieve_script_list({}).data.items.filter(|$i| $i.active).script == [$principal]
        AND fn::mail_sieve_script_delete({ script: <string> $principal }).error.code == "MAIL_SIEVE_SCRIPT_ACTIVE"
        AND fn::mail_sieve_script_activate({ script: <string> $principal, account: fn::essai_id("marie") }).error.code == "MAIL_SIEVE_SCRIPT_NOT_FOUND";
};

-- test: garde : le script actif ne se supprime pas seul
-- en tant que: jean
-- attendu-erreur: MAIL_SIEVE_SCRIPT_ACTIVE
DELETE type::record(fn::essai_garde("principal"));

-- test: événements mail.sieve.activated (activation, texte réécrit d'un script actif) et mail.sieve.deactivated, sans nom ni texte
{
    LET $count = array::len(fn::essai_evenements("mail.sieve.activated"));
    fn::mail_sieve_script_put({ account: fn::essai_id("jean"), name: "Principal", content: "keep; ", summary: fn::essai_resume(false, false) });
    LET $activated = fn::essai_evenements("mail.sieve.activated");
    LET $deactivated = fn::essai_evenements("mail.sieve.deactivated");
    RETURN $count == 2 AND array::len($activated) == 3 AND array::len($deactivated) == 1
        AND $activated[0].keys().sort() == ["account", "at", "redirect", "redirect_dynamic", "reject", "script", "tenant", "vacation"]
        AND $activated[0].{ tenant, account, script, redirect } == { tenant: "auth_organization:alpha", account: fn::essai_id("jean"), script: fn::essai_garde("tri"), redirect: true }
        AND $activated[2].{ script, redirect } == { script: fn::essai_garde("principal"), redirect: false }
        AND $deactivated[0].keys().sort() == ["account", "at", "script", "tenant"] AND $deactivated[0].script == fn::essai_garde("tri");
};

-- test: résolution : script actif et sa version pour le compte ; aucun pour les autres
-- en tant que: worker
{
    LET $accounts = fn::mail_recipient_resolve({ address: "equipe@alpha.test" }).data.accounts;
    LET $jean = array::find($accounts, |$a| $a.account = type::record(fn::essai_id("jean")));
    RETURN $jean.sieve == { script: type::record(fn::essai_garde("principal")), version: 4 }
        AND array::find($accounts, |$a| $a.account = type::record(fn::essai_id("marie"))).sieve == NONE;
};

-- test: script cassé : noté pour sa version seulement, plus rendu par la résolution, jamais activé ; effacé à la réécriture
-- en tant que: worker
{
    LET $principal = fn::essai_garde("principal");
    LET $old = fn::mail_sieve_script_broken({ script: $principal, version: 3 });
    LET $marked = fn::mail_sieve_script_broken({ script: $principal, version: 4 });
    LET $again = fn::mail_sieve_script_broken({ script: $principal, version: 4 });
    LET $tri = fn::mail_sieve_script_broken({ script: fn::essai_garde("tri"), version: 1 });
    RETURN $old.data == { marked: false } AND $marked.data == { marked: true } AND $again.data == { marked: false } AND $tri.data.marked
        AND fn::mail_recipient_resolve({ address: "jean@alpha.test" }).data.accounts[0].sieve == NONE
        AND fn::mail_sieve_script_broken({ script: "mail_sieve_script:absent", version: 1 }).error.code == "MAIL_SIEVE_SCRIPT_NOT_FOUND";
};

-- test: le titulaire ne note pas un script cassé ; il voit l'état ; un script cassé ne s'active pas
-- en tant que: jean
RETURN fn::mail_sieve_script_broken({ script: fn::essai_garde("tri"), version: 1 }).error.code == "MAIL_PERMISSION_DENIED"
    AND fn::mail_sieve_script_list({}).data.items.map(|$i| $i.broken) == [true, true]
    AND fn::mail_sieve_script_activate({ script: fn::essai_garde("tri") }).error.{ code, details } == { code: "MAIL_SIEVE_SCRIPT_INVALID", details: { version: 1 } };

-- test: garde : activation directe d'un script cassé
-- en tant que: jean
-- attendu-erreur: MAIL_SIEVE_SCRIPT_INVALID
{
    UPDATE type::record(fn::essai_garde("principal")) SET active = false, activated_at = NONE;
    UPDATE type::record(fn::essai_garde("tri")) SET active = true, activated_at = time::now();
};

-- test: réécriture : script cassé effacé, rendu de nouveau par la résolution ; redirection du script actif
-- en tant que: jean
{
    LET $put = fn::mail_sieve_script_put({ name: "Principal", content: "redirect \"x@alpha.test\";", summary: fn::essai_resume(true, false) });
    RETURN $put.data.version == 5 AND fn::mail_sieve_script_get({ name: "principal" }).data.{ broken, active } == { broken: false, active: true };
};

-- test: préparation de la remise : texte omis quand le nœud a la version, rendu sinon ; adresses du compte puis alias ; séparateur ; dossiers ; script d'un autre compte
-- en tant que: worker
{
    LET $jean = fn::essai_id("jean");
    LET $principal = fn::essai_garde("principal");
    LET $cached = fn::mail_sieve_prepare({ account: $jean, script: $principal, version: 5, content: false, mailboxes: true }).data;
    LET $stale = fn::mail_sieve_prepare({ account: $jean, script: $principal, version: 4, content: false }).data;
    RETURN $cached.{ script, version, broken, content, addresses, separator } == { script: type::record($principal), version: 5, broken: false, content: NONE, addresses: ["jean@alpha.test", "equipe@alpha.test"], separator: "+" }
        AND $cached.mailboxes.find(|$m| $m.role = "inbox").path == "INBOX"
        AND $stale.content == "redirect \"x@alpha.test\";" AND $stale.mailboxes == NONE
        AND fn::mail_sieve_prepare({ account: fn::essai_id("marie"), script: $principal, version: 5 }).error.code == "MAIL_SIEVE_SCRIPT_NOT_FOUND"
        AND fn::mail_sieve_prepare({ account: $jean, script: $principal }).error.code == "MAIL_INVALID_PARAMETERS";
};

-- test: préparation et identifiants vus : réservés au compte de service
-- en tant que: jean
RETURN fn::mail_sieve_prepare({ account: fn::essai_id("jean"), script: fn::essai_garde("principal"), version: 5 }).error.code == "MAIL_PERMISSION_DENIED"
    AND fn::mail_sieve_seen_claim({ account: fn::essai_id("jean"), delivery_key: string::repeat("a", 64), hash: string::repeat("a", 32), expires_at: time::now() + 1d }).error.code == "MAIL_PERMISSION_DENIED";

-- test: internes de la remise : cible contrôlée, identifiant vu contrôlé, cibles résolues (rôle, chemin absent : à créer ou boîte de réception) et réunies par dossier
{
    LET $jean = type::record(fn::essai_id("jean"));
    LET $inbox = type::record(fn::essai_id("jean_inbox"));
    LET $targets = fn::mail_delivery_targets($jean, $inbox, [
        { special_use: "inbox", seen: true, answered: false, flagged: false, deleted: false, draft: false, keywords: ["$a"] },
        { path: "Absent", create: false, seen: false, answered: false, flagged: true, deleted: false, draft: false, keywords: ["$b", "$a"] },
        { path: "Factures/2026", create: true, seen: false, answered: false, flagged: false, deleted: false, draft: false, keywords: [] },
        { special_use: "archive", seen: false, answered: false, flagged: false, deleted: false, draft: false, keywords: [] }
    ], 1000);
    -- Limite atteinte : le chemin à créer retombe sur la boîte de réception, réuni avec elle
    LET $full = fn::mail_delivery_targets($jean, $inbox, [
        { special_use: "inbox", seen: false, answered: false, flagged: false, deleted: false, draft: false, keywords: [] },
        { path: "Factures/2026", create: true, seen: false, answered: false, flagged: true, deleted: false, draft: false, keywords: [] }
    ], 6);
    -- Place pour un dossier : le premier chemin est créé, le second (deux dossiers) retombe ; un
    -- chemin sous un dossier prévu n'en compte qu'un
    LET $room = fn::mail_delivery_targets($jean, $inbox, [
        { path: "A", create: true, seen: false, answered: false, flagged: false, deleted: false, draft: false, keywords: [] },
        { path: "B/C", create: true, seen: false, answered: false, flagged: false, deleted: false, draft: false, keywords: [] },
        { path: "A/D", create: true, seen: false, answered: false, flagged: false, deleted: false, draft: false, keywords: [] }
    ], 8);
    LET $merged = fn::mail_delivery_merge([{ key: "a", mailbox: NONE, segments: NONE, seen: false, answered: true, flagged: false, deleted: false, draft: false, keywords: ["$x"] },
        { key: "a", mailbox: NONE, segments: NONE, seen: true, answered: false, flagged: false, deleted: false, draft: false, keywords: ["$x", "$w"] }]);
    RETURN fn::mail_delivery_target_check({ path: "A", keywords: ["$devis"] }).value == { path: "A", create: false, seen: false, answered: false, flagged: false, deleted: false, draft: false, keywords: ["$devis"] }
        AND fn::mail_delivery_target_check({ mailbox: NONE, special_use: "junk", path: NONE }).value.special_use == "junk"
        AND !fn::mail_delivery_target_check({ special_use: "corbeille" }).valid AND !fn::mail_delivery_target_check({ path: "A", keywords: ["(x)"] }).valid
        AND fn::mail_delivery_seen_check({ hash: string::repeat("A", 32), expires_at: time::now() + 1d }).valid
        AND !fn::mail_delivery_seen_check({ hash: string::repeat("a", 31), expires_at: time::now() + 1d }).valid
        AND !fn::mail_delivery_seen_check({ hash: string::repeat("a", 32), expires_at: time::now() + 32d }).valid
        AND array::len($targets) == 3
        AND $targets.find(|$t| $t.mailbox = $inbox).{ seen, flagged, keywords } == { seen: true, flagged: true, keywords: ["$a", "$b"] }
        AND $targets.find(|$t| $t.mailbox IS NONE).{ key, segments } == { key: "path:Factures/2026", segments: ["Factures", "2026"] }
        AND $targets.find(|$t| $t.mailbox = type::record(fn::essai_id("jean_archive"))) IS NOT NONE
        AND $full.map(|$t| $t.{ mailbox, segments, flagged }) == [{ mailbox: $inbox, segments: NONE, flagged: true }]
        AND $room.map(|$t| $t.key) == ["path:A", <string> $inbox, "path:A/D"]
        AND $merged == [{ key: "a", mailbox: NONE, segments: NONE, seen: true, answered: true, flagged: false, deleted: false, draft: false, keywords: ["$w", "$x"] }];
};

-- test: remise vers plusieurs dossiers : un message par dossier (un email_id par dossier, même fil), dossier créé, dossier absent vers la boîte de réception, drapeaux et mots-clés ; identifiants vus écrits
-- en tant que: worker
{
    LET $jean = fn::essai_id("jean");
    LET $item = fn::essai_element($jean, 1, {
        targets: [{ special_use: "inbox", seen: true }, { path: "Absent", flagged: true }, { path: "Factures/2026", create: true, keywords: ["$devis"] }, { special_use: "archive" }],
        sieve: { seen: [{ hash: string::repeat("AB", 16), expires_at: time::now() + 1d }] }
    });
    UPSERT passe:remise SET item = $item;
    LET $done = fn::mail_delivery_commit({ account: $jean, items: [$item] }).data.items[0];
    LET $rows = (SELECT mailbox, email_id, thread, seen, flagged, keywords, content FROM $done.messages.message);
    LET $factures = (SELECT VALUE id FROM ONLY mail_mailbox WHERE account = type::record($jean) AND path = "Factures/2026" LIMIT 1);
    RETURN $done.duplicate == false AND $done.discarded == false AND array::len($done.messages) == 3
        AND array::len(array::distinct($rows.email_id)) == 3 AND array::len(array::distinct($rows.thread)) == 1 AND array::len(array::distinct($rows.content)) == 1
        AND $rows.find(|$r| $r.mailbox = type::record(fn::essai_id("jean_inbox"))).{ seen, flagged } == { seen: true, flagged: true }
        AND $rows.find(|$r| $r.mailbox = $factures).keywords == ["$devis"]
        AND $done.messages.map(|$m| $m.uid) == [1, 1, 1] AND fn::essai_garder("thread", $rows[0].thread) IS NOT NONE
        AND fn::mail_sieve_seen_claim({ account: $jean, delivery_key: string::repeat("1", 64), hash: string::repeat("ab", 16), expires_at: time::now() + 1d }).data == { seen: true }
        AND fn::essai_coherent($jean);
};

-- test: réservation d'un identifiant vu : non vu pour la remise qui le réserve (et son nouvel essai), vu pour toute autre ; réservation courte ; paramètres contrôlés
-- en tant que: worker
{
    LET $jean = fn::essai_id("jean");
    LET $claim = |$delivery: string, $hash: string| fn::mail_sieve_seen_claim({ account: $jean, delivery_key: string::repeat($delivery, 64), hash: $hash, expires_at: time::now() + 7d });
    LET $first = $claim("1", string::repeat("CD", 16));
    LET $again = $claim("1", string::repeat("cd", 16));
    LET $other = $claim("2", string::repeat("cd", 16));
    LET $malformed = $claim("1", "xyz");
    LET $row = (SELECT expires_at, delivery FROM ONLY fn::mail_sieve_seen_key(type::record($jean), string::repeat("cd", 16)));
    RETURN $first.data == { seen: false } AND $again.data == { seen: false } AND $other.data == { seen: true }
        AND $row.delivery == string::repeat("1", 64) AND $row.expires_at <= time::now() + 15m
        AND $malformed.error.code == "MAIL_INVALID_PARAMETERS"
        AND fn::mail_sieve_seen_claim({ account: $jean, delivery_key: "abc", hash: string::repeat("a", 32), expires_at: time::now() + 1d }).error.code == "MAIL_INVALID_PARAMETERS"
        AND fn::mail_sieve_seen_claim({ account: $jean, delivery_key: string::repeat("1", 64), hash: string::repeat("a", 32), expires_at: time::now() + 32d }).error.code == "MAIL_INVALID_PARAMETERS"
        AND fn::mail_sieve_seen_claim({ account: "mail_account:absent", delivery_key: string::repeat("1", 64), hash: string::repeat("a", 32), expires_at: time::now() + 1d }).error.code == "MAIL_ACCOUNT_NOT_FOUND";
};

-- test: réservation échue : reprise par une autre remise
-- en tant que: worker
{
    LET $jean = fn::essai_id("jean");
    UPDATE fn::mail_sieve_seen_key(type::record($jean), string::repeat("cd", 16)) SET expires_at = time::now() - 1s;
    LET $taken = fn::mail_sieve_seen_claim({ account: $jean, delivery_key: string::repeat("2", 64), hash: string::repeat("cd", 16), expires_at: time::now() + 1d });
    LET $row = (SELECT expires_at, delivery FROM ONLY fn::mail_sieve_seen_key(type::record($jean), string::repeat("cd", 16)));
    RETURN $taken.data == { seen: false } AND $row.delivery == string::repeat("2", 64) AND $row.expires_at > time::now();
};

-- test: un événement mail.message.received par message inscrit, chacun son email_id
{
    LET $thread = fn::essai_garde("thread");
    LET $made = (SELECT VALUE email_id FROM mail_message WHERE thread = $thread);
    RETURN array::len($made) == 3
        AND fn::essai_evenements("mail.message.received").filter(|$e| $e.email_id IN $made).map(|$e| $e.account) == array::repeat(fn::essai_id("jean"), 3);
};

-- test: même élément remis de nouveau : doublon, mêmes messages, rien d'écrit
-- en tant que: worker
{
    LET $item = (SELECT VALUE item FROM ONLY passe:remise);
    LET $count = array::len(SELECT * FROM mail_message);
    LET $again = fn::mail_delivery_commit({ account: fn::essai_id("jean"), items: [$item] }).data.items[0];
    RETURN $again.duplicate AND !$again.discarded AND array::len($again.messages) == 3 AND array::len(SELECT * FROM mail_message) == $count;
};

-- test: message écarté (aucune cible) : contenu libéré, fiche d'idempotence vide, identifiants vus écrits ; nouvel essai reconnu
-- en tant que: worker
{
    LET $jean = fn::essai_id("jean");
    LET $item = fn::essai_element($jean, 2, { targets: [], sieve: { seen: [{ hash: string::repeat("ef", 16), expires_at: time::now() + 2d }] } });
    LET $count = array::len(SELECT * FROM mail_message);
    LET $done = fn::mail_delivery_commit({ account: $jean, items: [$item] }).data.items[0];
    LET $again = fn::mail_delivery_commit({ account: $jean, items: [$item] }).data.items[0];
    LET $begun = fn::mail_delivery_begin({ account: $jean, size: 100, delivery_key: fn::essai_cle(2) }).data;
    RETURN $done == { messages: [], duplicate: false, discarded: true }
        AND $again.{ messages, duplicate, discarded } == { messages: [], duplicate: true, discarded: true } AND $again.rejected IS NONE
        AND !record::exists(type::record($item.content)) AND array::len(SELECT * FROM mail_message) == $count
        AND fn::mail_sieve_seen_claim({ account: $jean, delivery_key: string::repeat("3", 64), hash: string::repeat("EF", 16), expires_at: time::now() + 1d }).data == { seen: true }
        AND $begun.{ duplicate, messages } == { duplicate: true, messages: [] } AND $begun.rejected IS NONE;
};

-- test: message refusé par un filtre (aucune cible) : raison gardée avec la fiche d'idempotence, rendue au nouvel essai (commit et begin) ; raison trop longue refusée
-- en tant que: worker
{
    LET $jean = fn::essai_id("jean");
    LET $item = fn::essai_element($jean, 3, { targets: [], sieve: { seen: [], rejected: "Pas de demarchage" } });
    LET $done = fn::mail_delivery_commit({ account: $jean, items: [$item] }).data.items[0];
    LET $again = fn::mail_delivery_commit({ account: $jean, items: [$item] }).data.items[0];
    LET $begun = fn::mail_delivery_begin({ account: $jean, size: 100, delivery_key: fn::essai_cle(3) }).data;
    LET $long = fn::essai_element($jean, 4, { targets: [], sieve: { seen: [], rejected: string::repeat("x", 201) } });
    RETURN $done == { messages: [], duplicate: false, discarded: true }
        AND $again == { messages: [], duplicate: true, discarded: true, rejected: "Pas de demarchage" }
        AND $begun == { duplicate: true, messages: [], rejected: "Pas de demarchage" }
        AND (SELECT VALUE rejected FROM ONLY fn::mail_delivery_key(type::record($jean), fn::essai_cle(3))) == "Pas de demarchage"
        AND fn::mail_delivery_commit({ account: $jean, items: [$long] }).error.code == "MAIL_INVALID_PARAMETERS";
};

-- test: internes : identifiants vus écrits (échéance reportée), inscription d'un message dans un dossier de plus (email_id propre, même fil)
{
    LET $jean = type::record(fn::essai_id("jean"));
    fn::mail_delivery_seen_write($jean, auth_organization:alpha, [{ hash: string::repeat("EF", 16), expires_at: time::now() + 3d }]);
    LET $seen = (SELECT VALUE expires_at FROM ONLY fn::mail_sieve_seen_key($jean, string::repeat("ef", 16)));
    LET $message = (SELECT * FROM ONLY mail_message WHERE account = $jean AND mailbox = type::record(fn::essai_id("jean_inbox")) LIMIT 1);
    LET $content = (SELECT id, size, protection FROM ONLY $message.content);
    LET $owner = (SELECT tenant, identity FROM ONLY $jean);
    LET $made = fn::mail_delivery_inscribe($jean, $owner, $content,
        { reception: $message.reception, received_at: time::now(), envelope: $message.envelope, structure: $message.structure, subject_reply: false, has_attachment: false },
        { mailbox: type::record(fn::essai_id("jean_junk")), seen: false, answered: false, flagged: false, deleted: false, draft: false, keywords: [] },
        { thread: $message.thread, orphan: false });
    RETURN $seen > time::now() + 2d AND $made.uid == 1 AND $made.mailbox == type::record(fn::essai_id("jean_junk"))
        AND (SELECT VALUE email_id FROM ONLY $made.message) != $message.email_id AND (SELECT VALUE thread FROM ONLY $made.message) == $message.thread AND fn::essai_coherent(<string> $jean);
};

-- test: garde des identifiants vus : identifiant d'un autre compte
-- attendu-erreur: MAIL_WRITE_FORBIDDEN
CREATE mail_sieve_seen:autre_cle CONTENT { tenant: auth_organization:alpha, account: type::record(fn::essai_id("jean")), expires_at: time::now() + 1d };

-- test: garde des identifiants vus : échéance au-delà de 31 jours
-- attendu-erreur: MAIL_WRITE_FORBIDDEN
CREATE fn::mail_sieve_seen_key(type::record(fn::essai_id("jean")), "loin") CONTENT { tenant: auth_organization:alpha, account: type::record(fn::essai_id("jean")), expires_at: time::now() + 40d };

-- test: purge : identifiants vus échus retirés avec les fiches d'idempotence
-- en tant que: worker
{
    LET $jean = type::record(fn::essai_id("jean"));
    UPDATE fn::mail_sieve_seen_key($jean, string::repeat("ab", 16)) SET expires_at = time::now() - 1s;
    LET $purged = fn::mail_delivery_purge({}).data;
    RETURN $purged.seen_removed == 1 AND !record::exists(fn::mail_sieve_seen_key($jean, string::repeat("ab", 16)))
        AND record::exists(fn::mail_sieve_seen_key($jean, string::repeat("ef", 16)));
};

-- test: redirection et réponse d'absence : contrôles propres à l'origine
-- en tant que: worker
{
    LET $jean = fn::essai_id("jean");
    LET $redirect = { origin: "redirect", from: "jean@alpha.test", header_from: ["origine@ailleurs.test"], recipients: [{ address: "marie@alpha.test" }], size: 200,
        account: $jean, return_token: "5123456789abcdefghjkmnpqrs", forward: { envelope_from: "origine@ailleurs.test", spf: "pass", envelope_dkim: true }, idempotency_key: string::repeat("1", 64) };
    LET $vacation = { origin: "vacation", from: "", header_from: ["jean@alpha.test"], recipients: [{ address: "exp@ailleurs.test" }], size: 200, account: $jean, idempotency_key: string::repeat("2", 64) };
    LET $internal = fn::mail_submission_begin($redirect);
    LET $absence = fn::mail_submission_begin($vacation);
    fn::essai_garder("redirection", <string> $internal.data.submission);
    RETURN $internal.ok AND $absence.ok AND $internal.data.return_address == "rp=5123456789abcdefghjkmnpqrs@alpha.test" AND $absence.data.return_address == NONE
        AND (SELECT * FROM ONLY $internal.data.submission).{ origin, account, owner } == { origin: "redirect", account: type::record($jean), owner: NONE }
        AND fn::mail_submission_begin(object::extend($redirect, { recipients: [{ address: "externe@ailleurs.test" }], idempotency_key: string::repeat("3", 64) })).error.code == "MAIL_SIEVE_REDIRECT_FORBIDDEN"
        AND fn::mail_submission_begin(object::extend($redirect, { recipients: [{ address: "a@alpha.test" }, { address: "b@alpha.test" }], idempotency_key: string::repeat("4", 64) })).error.code == "MAIL_SUBMISSION_TOO_MANY_RECIPIENTS"
        AND fn::mail_submission_begin(object::extend($redirect, { from: "marie@alpha.test", idempotency_key: string::repeat("5", 64) })).error.code == "MAIL_SENDER_FORBIDDEN"
        AND fn::mail_submission_begin(object::remove($redirect, "account")).error.{ code, details } == { code: "MAIL_INVALID_PARAMETERS", details: { fields: { account: ["required"] } } }
        AND fn::mail_submission_begin(object::remove($redirect, "return_token")).error.code == "MAIL_INVALID_PARAMETERS"
        AND fn::mail_submission_begin(object::extend($redirect, { account: "mail_account:absent" })).error.code == "MAIL_ACCOUNT_NOT_FOUND"
        AND fn::mail_submission_begin(object::extend($vacation, { from: "jean@alpha.test", idempotency_key: string::repeat("6", 64) })).error.details == { fields: { from: ["empty_required"] } }
        AND fn::mail_submission_begin(object::extend($vacation, { header_from: ["marie@alpha.test"], idempotency_key: string::repeat("7", 64) })).error.code == "MAIL_SENDER_FORBIDDEN"
        AND fn::mail_submission_begin(object::extend($vacation, { forward: { spf: "pass", envelope_dkim: false }, idempotency_key: string::repeat("8", 64) })).error.details == { fields: { forward: ["forward_or_redirect_only"] } }
        AND fn::mail_submission_begin(object::extend($vacation, { account: NONE, origin: "dsn", tenant: "auth_organization:alpha", idempotency_key: string::repeat("9", 64) })).ok;
};

-- test: compteurs : redirection entre comptes de l'installation sans compteur, vers l'extérieur comptée comme un transfert ; réponse d'absence comptée pour le compte
{
    LET $row = (SELECT * FROM ONLY type::record(fn::essai_garde("redirection")));
    LET $settings = fn::mail_settings_effective({ tenant: auth_organization:alpha });
    RETURN fn::mail_redirect_external(["alpha.test"]) == false AND fn::mail_redirect_external(["alpha.test", "ailleurs.test"]) == true
        AND fn::mail_send_counters($row, $settings) == []
        AND fn::mail_send_counters(object::extend($row, { pending_recipients: [{ address: "x@ailleurs.test", domain: "ailleurs.test" }] }), $settings).kind == ["forward_messages"]
        AND fn::mail_send_counters(object::extend($row, { origin: "vacation" }), $settings).kind == ["account_messages"];
};

-- test: lecture d'une redirection par le compte de service : réception d'origine rendue, pour l'avis à son expéditeur d'origine
-- en tant que: worker
RETURN fn::mail_submission_get({ submission: fn::essai_garde("redirection") }).data.forward == { envelope_from: "origine@ailleurs.test", spf: "pass", envelope_dkim: true };

-- test: redirection extérieure ouverte par l'organisation
-- en tant que: admin
RETURN fn::mail_settings_set({ tenant: "auth_organization:alpha", sieve_redirect_external: true }).ok;

-- test: redirection vers l'extérieur acceptée une fois le réglage ouvert ; refusée hors compte de service
-- en tant que: worker
RETURN fn::mail_submission_begin({ origin: "redirect", from: "jean@alpha.test", header_from: ["origine@ailleurs.test"], recipients: [{ address: "externe@ailleurs.test" }], size: 200,
    account: fn::essai_id("jean"), return_token: "6123456789abcdefghjkmnpqrs", forward: { spf: "pass", envelope_dkim: false }, idempotency_key: string::repeat("a", 64) }).ok;

-- test: le titulaire ne dépose pas de redirection
-- en tant que: jean
RETURN fn::mail_submission_begin({ origin: "redirect", from: "jean@alpha.test", header_from: ["origine@ailleurs.test"], recipients: [{ address: "marie@alpha.test" }], size: 200,
    account: fn::essai_id("jean"), return_token: "7123456789abcdefghjkmnpqrs", forward: { spf: "pass", envelope_dkim: false }, idempotency_key: string::repeat("b", 64) }).error.code == "MAIL_PERMISSION_DENIED";

-- préparation: marie : script actif à cible tirée d'une variable
{
    LET $put = fn::mail_sieve_script_put({ account: fn::essai_id("marie"), name: "Renvoi", content: "redirect \"${to}\";", summary: fn::essai_resume(true, true) });
    fn::essai_garder("renvoi", <string> $put.data.script);
};

-- test: activation par marie de son script
-- en tant que: marie
RETURN fn::mail_sieve_script_activate({ script: fn::essai_garde("renvoi") }).data.previous == NONE;

-- test: liste des comptes qui redirigent pour l'administrateur : compte, script, date, cible dynamique ; pages ; ni nom, ni texte
-- en tant que: admin
{
    LET $all = fn::mail_sieve_redirect_list({ tenant: "auth_organization:alpha" }).data;
    LET $page = fn::mail_sieve_redirect_list({ tenant: "auth_organization:alpha", limit: 1 }).data;
    LET $next = fn::mail_sieve_redirect_list({ tenant: "auth_organization:alpha", limit: 1, after: <string> $page.next }).data;
    LET $rows = (SELECT name, name_key, content, account FROM mail_sieve_script);
    RETURN array::len($all.items) == 2 AND $all.next == NONE AND $all.items[0].keys().sort() == ["account", "activated_at", "redirect_dynamic", "script"]
        AND $all.items.map(|$i| $i.redirect_dynamic).sort() == [false, true]
        AND array::len($page.items) == 1 AND $page.next == $page.items[0].script AND array::len($next.items) == 1 AND $next.next == NONE
        AND $next.items[0].script != $page.items[0].script
        AND array::len($rows) == 2 AND $rows.all(|$r| $r.name IS NONE AND $r.content IS NONE AND $r.name_key IS NONE)
        AND fn::mail_sieve_redirect_list({ tenant: "auth_organization:alpha", limit: 501 }).error.code == "MAIL_INVALID_PARAMETERS";
};

-- test: liste des redirections refusée à un membre et à l'administrateur d'une autre organisation
-- en tant que: autre
RETURN fn::mail_sieve_redirect_list({ tenant: "auth_organization:alpha" }).error.code == "MAIL_PERMISSION_DENIED"
    AND fn::mail_sieve_redirect_list({ tenant: "auth_organization:beta" }).data == { items: [], next: NONE };

-- test: liste des redirections refusée à un membre
-- en tant que: jean
RETURN fn::mail_sieve_redirect_list({ tenant: "auth_organization:alpha" }).error.code == "MAIL_PERMISSION_DENIED";

-- test: compte désactivé : ni écriture ni activation ; lecture permise
-- en tant que: admin
RETURN fn::mail_account_update({ account: fn::essai_id("marie"), state: "disabled" }).ok;

-- test: compte désactivé : refus des écritures du titulaire
-- en tant que: marie
RETURN fn::mail_sieve_script_put({ name: "Autre", content: "keep;", summary: fn::essai_resume(false, false) }).error.code == "MAIL_ACCOUNT_DISABLED"
    AND fn::mail_sieve_script_activate({}).error.code == "MAIL_ACCOUNT_DISABLED"
    AND fn::mail_sieve_script_list({}).data.items.name == ["Renvoi"];

-- test: le compte de service ne supprime pas les scripts d'un compte actif
-- en tant que: worker
{
    LET $jean = type::record(fn::essai_id("jean"));
    RETURN array::len(DELETE mail_sieve_script WHERE account = $jean RETURN BEFORE) == 0
        AND array::len(SELECT * FROM mail_sieve_script WHERE account = $jean) == 2;
};

-- préparation: marie : un identifiant vu, puis compte supprimé (deleting)
{
    LET $marie = type::record(fn::essai_id("marie"));
    fn::mail_delivery_seen_write($marie, auth_organization:alpha, [{ hash: string::repeat("12", 16), expires_at: time::now() + 1d }]);
    fn::mail_account_delete({ account: <string> $marie });
};

-- test: suppression du compte : purge par le compte de service de ses scripts (l'actif compris) et de ses identifiants vus
-- en tant que: worker
{
    LET $marie = type::record(fn::essai_id("marie"));
    LET $steps = array::map(<array> (0..6), |$i| fn::mail_account_purge_step({}));
    IF array::any($steps, |$s| !$s.ok) { RETURN $steps; };
    RETURN !record::exists($marie) AND array::len(SELECT * FROM mail_sieve_script WHERE account = $marie) == 0
        AND array::len(SELECT * FROM mail_sieve_seen WHERE account = $marie) == 0
        AND array::len(SELECT * FROM mail_sieve_script WHERE account = type::record(fn::essai_id("jean"))) == 2;
};

-- test: autre (beta) : limite de dossiers atteinte (six dossiers) et quota de 250 octets
-- en tant que: autre
RETURN fn::mail_settings_set({ tenant: "auth_organization:beta", max_mailboxes_per_account: 6 }).ok
    AND fn::mail_account_update({ account: fn::essai_id("autre"), quota_bytes: 250 }).ok;

-- test: limite de dossiers atteinte : INBOX et un chemin à créer font une seule copie, remise dans le quota
-- en tant que: worker
{
    LET $autre = fn::essai_id("autre");
    LET $inbox = (SELECT VALUE id FROM ONLY mail_mailbox WHERE account = type::record($autre) AND role = "inbox" LIMIT 1);
    LET $item = fn::essai_element($autre, 40, { size: 150, targets: [{ special_use: "inbox" }, { path: "Projets", create: true, flagged: true }] });
    LET $done = fn::mail_delivery_commit({ account: $autre, items: [$item] }).data.items[0];
    RETURN $done.error IS NONE AND array::len($done.messages) == 1 AND $done.messages[0].mailbox == $inbox
        AND (SELECT VALUE flagged FROM ONLY $done.messages[0].message) == true
        AND array::len(SELECT * FROM mail_mailbox WHERE account = type::record($autre) AND path = "Projets") == 0
        AND (SELECT VALUE used_bytes FROM ONLY type::record($autre)) == 150 AND fn::essai_coherent($autre);
};

-- test: limite relevée à sept dossiers
-- en tant que: autre
RETURN fn::mail_settings_set({ tenant: "auth_organization:beta", max_mailboxes_per_account: 7 }).ok;

-- test: quota insuffisant pour deux copies : MAIL_QUOTA_EXCEEDED sans rien écrire (ni dossier, ni message)
-- en tant que: worker
{
    LET $autre = fn::essai_id("autre");
    LET $count = array::len(SELECT * FROM mail_message WHERE account = type::record($autre));
    LET $item = fn::essai_element($autre, 41, { size: 60, targets: [{ special_use: "inbox" }, { path: "Projets", create: true }] });
    LET $done = fn::mail_delivery_commit({ account: $autre, items: [$item] }).data.items[0];
    RETURN $done.error.code == "MAIL_QUOTA_EXCEEDED"
        AND array::len(SELECT * FROM mail_mailbox WHERE account = type::record($autre) AND path = "Projets") == 0
        AND array::len(SELECT * FROM mail_message WHERE account = type::record($autre)) == $count
        AND (SELECT VALUE state FROM ONLY type::record($item.content)) == "pending" AND fn::essai_coherent($autre);
};

-- préparation: autre (beta) : un script actif et un identifiant vu
{
    LET $autre = fn::essai_id("autre");
    LET $put = fn::mail_sieve_script_put({ account: $autre, name: "Beta", content: "keep;", summary: fn::essai_resume(false, false) });
    fn::essai_garder("beta", <string> $put.data.script);
    fn::mail_delivery_seen_write(type::record($autre), auth_organization:beta, [{ hash: string::repeat("34", 16), expires_at: time::now() + 1d }]);
};

-- test: activation par autre de son script
-- en tant que: autre
RETURN fn::mail_sieve_script_activate({ script: fn::essai_garde("beta") }).data.active == type::record(fn::essai_garde("beta"));

-- test: suppression de l'organisation beta : scripts (l'actif compris) et identifiants vus emportés ; alpha intacte
{
    DELETE auth_organization:beta;
    RETURN array::len(SELECT * FROM mail_sieve_script WHERE tenant = auth_organization:beta) == 0
        AND array::len(SELECT * FROM mail_sieve_seen WHERE tenant = auth_organization:beta) == 0
        AND array::len(SELECT * FROM mail_sieve_script WHERE tenant = auth_organization:alpha) == 2;
};
