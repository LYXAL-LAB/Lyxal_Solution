-- lyxal-test: assertions
-- Réponse d'absence (RFC 8621 §8, sous-lot 12g) : lecture, écriture entière, bornes, dates (début
-- inclus, fin exclue), numéro d'absence, état JMAP, rendue par la résolution d'un
-- destinataire, isolement (autre compte, autre organisation, administrateur), scripts Sieve
-- jamais touchés, compte désactivé et suppression.
--
-- identité admin: { "id": "auth_session:admin", "pv": 1, "permissions": ["mail.domain.manage", "mail.mailbox.access", "mail.send", "auth.member.read", "auth.organization.settings.manage"] }
-- identité jean: { "id": "auth_session:jean", "pv": 1, "permissions": ["mail.mailbox.access", "mail.send"] }
-- identité marie: { "id": "auth_session:marie", "pv": 1, "permissions": ["mail.send"] }
-- identité paul: { "id": "auth_session:paul", "pv": 1, "permissions": ["mail.mailbox.access"] }
-- identité autre: { "id": "auth_session:autre", "pv": 1, "permissions": ["mail.domain.manage", "mail.mailbox.access", "mail.send", "auth.member.read", "auth.organization.settings.manage"] }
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
    FOR $name IN ["worker"] {
        CREATE type::record("auth_identity", $name) CONTENT { schema: auth_identity_schema:default_v1, traits: { email: string::concat($name, "@lyxal.test") } };
        CREATE type::record("auth_session", $name) CONTENT { identity: type::record("auth_identity", $name), idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d };
    };
    CREATE auth_organization_domain:alpha CONTENT { organization: auth_organization:alpha, domain: "alpha.test", state: "verified", challenge_hash: "af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262" };
    CREATE auth_organization_domain:beta CONTENT { organization: auth_organization:beta, domain: "beta.test", state: "verified", challenge_hash: "af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262" };
    DEFINE TABLE OVERWRITE passe SCHEMALESS PERMISSIONS FULL;
};

-- préparation: domaines, comptes de jean, marie et paul (alpha) et d'autre (beta), alias equipe (jean écrit en son nom) et direction, buckets chiffrés du courrier
{
    LET $domain = fn::mail_domain_create({ auth_domain: "auth_organization_domain:alpha" }).data.id;
    LET $domain_beta = fn::mail_domain_create({ auth_domain: "auth_organization_domain:beta" }).data.id;
    LET $jean = fn::mail_account_create({ identity: "auth_identity:jean", domain: <string> $domain, local_part: "jean" }).data.account.id;
    LET $marie = fn::mail_account_create({ identity: "auth_identity:marie", domain: <string> $domain, local_part: "marie" }).data.account.id;
    LET $paul = fn::mail_account_create({ identity: "auth_identity:paul", domain: <string> $domain, local_part: "paul" }).data.account.id;
    LET $autre = fn::mail_account_create({ identity: "auth_identity:autre", domain: <string> $domain_beta, local_part: "autre" }).data.account.id;
    LET $equipe = fn::mail_address_create({ domain: <string> $domain, local_part: "equipe", kind: "alias", targets: [<string> $jean, <string> $marie], senders: [<string> $jean] }).data.id;
    LET $direction = fn::mail_address_create({ domain: <string> $domain, local_part: "direction", kind: "alias", targets: [<string> $marie] }).data.id;
    fn::storage_bucket_create({ tenant: "auth_organization:alpha", name: "lyxal-mail", encrypted: true, emit_events: false });
    fn::storage_bucket_create({ tenant: "auth_organization:beta", name: "lyxal-mail", encrypted: true, emit_events: false });
    CREATE passe:ids CONTENT {
        domain: <string> $domain, domain_beta: <string> $domain_beta, equipe: <string> $equipe, direction: <string> $direction,
        jean: <string> $jean, marie: <string> $marie, paul: <string> $paul, autre: <string> $autre
    };
    DEFINE FUNCTION OVERWRITE fn::essai_id($name: string) -> string { RETURN (SELECT * FROM ONLY passe:ids)[$name]; };
    DEFINE FUNCTION OVERWRITE fn::essai_garder($name: string, $value: any) -> any { UPSERT passe:ids MERGE object::from_entries([[$name, $value]]); RETURN $value; };
};
-- préparation: script actif de jean, aides d'essai
{
    LET $summary = { requires: ["vacation"], redirect: false, redirect_dynamic: false, vacation: true, reject: false, editheader: false, include: false };
    LET $script = fn::mail_sieve_script_put({ account: fn::essai_id("jean"), name: "Filtres", content: "keep;", summary: $summary }).data.script;
    fn::mail_sieve_script_activate({ script: <string> $script });
    DEFINE FUNCTION OVERWRITE fn::essai_absence($name: string, $extra: object) -> object {
        RETURN fn::mail_vacation_set(object::extend({ account: fn::essai_id($name), enabled: true }, $extra));
    };
    DEFINE FUNCTION OVERWRITE fn::essai_vue($name: string) -> any {
        RETURN fn::mail_recipient_resolve({ address: string::concat($name, "@alpha.test") }).data.accounts[0].vacation;
    };
};

-- test: internes : clé, vue sans fiche, dates (deux bornes exactes, une seule borne, aucune, hors service), taille en octets, adresses, garde
{
    LET $jean = type::record(fn::essai_id("jean"));
    LET $row = { enabled: true, from_date: d"2026-08-01T00:00:00Z", to_date: d"2026-08-15T00:00:00Z" };
    RETURN fn::mail_vacation_key($jean) == type::record("mail_vacation", record::id($jean))
        AND fn::mail_vacation_view(NONE) == { enabled: false, from_date: NONE, to_date: NONE, subject: NONE, text_body: NONE, html_body: NONE }
        AND !fn::mail_vacation_due($row, d"2026-07-31T23:59:59.999999999Z") AND fn::mail_vacation_due($row, d"2026-08-01T00:00:00Z")
        AND fn::mail_vacation_due($row, d"2026-08-14T23:59:59.999999999Z") AND !fn::mail_vacation_due($row, d"2026-08-15T00:00:00Z")
        AND fn::mail_vacation_due($row, d"2026-08-01T02:00:00+02:00") AND !fn::mail_vacation_due($row, d"2026-08-01T00:00:00+02:00")
        AND fn::mail_vacation_due({ enabled: true, from_date: d"2026-08-01T00:00:00Z" }, d"2030-01-01T00:00:00Z")
        AND !fn::mail_vacation_due({ enabled: true, to_date: d"2026-08-15T00:00:00Z" }, d"2030-01-01T00:00:00Z")
        AND fn::mail_vacation_due({ enabled: true }, time::now()) AND !fn::mail_vacation_due({ enabled: false }, time::now()) AND !fn::mail_vacation_due(NONE, time::now())
        AND !fn::mail_vacation_current($jean)
        AND fn::mail_text_size_check("été", 5) == { valid: true, value: "été", code: NONE, details: {} } AND !fn::mail_text_size_check("été", 4).valid AND !fn::mail_text_size_check(3, 4).valid
        AND fn::mail_account_addresses($jean) == { addresses: ["jean@alpha.test", "equipe@alpha.test"], separator: "+" }
        AND fn::mail_vacation_episode(NONE, false) == 0 AND fn::mail_vacation_episode({ enabled: true, episode: 3 }, true) == 3 AND fn::mail_vacation_episode({ enabled: false, episode: 3 }, true) == 4
        AND fn::mail_vacation_refusal(NONE, { id: mail_vacation:autre, account: $jean, enabled: true, episode: 1 }) == "MAIL_WRITE_FORBIDDEN"
        AND fn::mail_vacation_refusal(NONE, { id: fn::mail_vacation_key($jean), account: $jean, enabled: true, episode: 2 }) == "MAIL_WRITE_FORBIDDEN"
        AND fn::mail_vacation_refusal(NONE, { id: fn::mail_vacation_key($jean), account: $jean, enabled: true, episode: 1 }) IS NONE;
};

-- test: sans réglage : hors service, état 0 ; première écriture par le titulaire, relue ; ifInState périmé refusé sans rien écrire
-- en tant que: jean
{
    LET $account = fn::essai_id("jean");
    LET $empty = fn::mail_vacation_get({}).data;
    LET $first = fn::mail_vacation_set({ account: $account, if_state: 0, enabled: true, from_date: d"2026-01-01T00:00:00Z", subject: "Absent", text_body: "De retour\nlundi." }).data;
    LET $stale = fn::mail_vacation_set({ account: $account, if_state: 0, enabled: false });
    LET $read = fn::mail_vacation_get({ account: $account }).data;
    RETURN $empty == { vacation: fn::mail_vacation_view(NONE), state: 0 } AND $first == { old_state: 0, new_state: 1 } AND $stale.error.code == "MAIL_STATE_MISMATCH"
        AND $read == { vacation: { enabled: true, from_date: d"2026-01-01T00:00:00Z", to_date: NONE, subject: "Absent", text_body: "De retour\nlundi.", html_body: NONE }, state: 1 }
        AND fn::mail_jmap_states({}).data.vacation == 1 AND (SELECT VALUE [account, episode] FROM mail_vacation) == [[type::record($account), 1]];
};

-- test: le script actif de la personne et son état ne bougent pas quand l'absence change, ni l'inverse
{
    LET $jean = fn::essai_id("jean");
    LET $scripts = (SELECT * FROM mail_sieve_script);
    LET $states = fn::mail_jmap_states({ account: $jean }).data;
    fn::essai_absence("jean", { text_body: "Autre" });
    fn::essai_absence("jean", { enabled: false });
    fn::essai_absence("jean", { text_body: "Encore" });
    LET $absence = (SELECT * FROM mail_vacation);
    LET $middle = fn::mail_jmap_states({ account: $jean }).data;
    LET $unchanged = (SELECT * FROM mail_sieve_script) == $scripts;
    fn::mail_sieve_script_put({ account: $jean, name: "Filtres", content: "stop;", summary: $scripts[0].summary });
    RETURN $unchanged AND $middle.sieve == $states.sieve AND $middle.vacation == $states.vacation + 3
        AND (SELECT * FROM mail_vacation) == $absence AND $absence[0].episode == 2
        AND fn::mail_jmap_states({ account: $jean }).data.{ sieve, vacation } == { sieve: $states.sieve + 1, vacation: $middle.vacation };
};

-- test: l'absence en cours est rendue par la résolution, à côté du script, pour une adresse comme pour un alias ; hors de ses dates ou hors service, rien
{
    LET $now = time::now();
    LET $seen = |$fields: object| { fn::essai_absence("jean", $fields); RETURN fn::essai_vue("jean"); };
    LET $on = $seen({});
    LET $row = fn::mail_recipient_resolve({ address: "jean@alpha.test" }).data.accounts[0];
    LET $alias = fn::mail_recipient_resolve({ address: "equipe@alpha.test" }).data.accounts;
    RETURN $on AND $row.sieve IS NOT NONE AND array::sort($alias.vacation) == [false, true]
        AND $seen({ from_date: $now - 1d, to_date: $now + 1d }) AND !$seen({ from_date: $now + 1h }) AND !$seen({ to_date: $now - 1s })
        AND !$seen({ enabled: false }) AND !fn::essai_vue("marie");
};

-- test: préparation de la remise : textes, adresses, dossiers « Junk » et « Corbeille » du seul compte ; rien hors service
{
    LET $jean = fn::essai_id("jean");
    fn::essai_absence("jean", { subject: "Absent", html_body: "<p>Absent</p>" });
    LET $ready = fn::mail_vacation_prepare({ account: $jean }).data;
    LET $row = (SELECT episode FROM ONLY mail_vacation LIMIT 1);
    fn::essai_absence("jean", { enabled: false });
    RETURN $ready.vacation == { episode: $row.episode, subject: "Absent", text_body: NONE, html_body: "<p>Absent</p>" }
        AND $ready.addresses == ["jean@alpha.test", "equipe@alpha.test"] AND $ready.separator == "+"
        AND array::sort($ready.quiet.role) == ["junk", "trash"] AND array::all($ready.quiet.id, |$id| $id.account = type::record($jean))
        AND fn::mail_vacation_prepare({ account: $jean }).data == { vacation: NONE, addresses: [], separator: NONE, quiet: [] };
};

-- test: bornes : fin qui ne suit pas le début, sujet sur deux lignes ou trop long, textes au-delà de 32 et 64 Kio en octets, champ inconnu ; bornes exactes acceptées
{
    LET $now = time::now();
    RETURN fn::essai_absence("marie", { from_date: $now, to_date: $now }).error.details.fields == { to_date: ["from_before_to"] }
        AND array::all([{ subject: "a\r\nBcc: x@y.test" }, { subject: "a\u{2028}b" }, { subject: string::repeat("s", 256) }, { text_body: string::repeat("é", 16385) },
            { html_body: string::repeat("é", 32769) }, { from_date: "2026-01-01" }, { autre: 1 }, { enabled: "oui" }], |$f| fn::essai_absence("marie", $f).error.code = "MAIL_INVALID_PARAMETERS")
        AND !record::exists(fn::mail_vacation_key(type::record(fn::essai_id("marie"))))
        AND fn::essai_absence("marie", { subject: string::repeat("s", 255), text_body: string::repeat("é", 16384), html_body: string::repeat("é", 32768) }).ok;
};

-- test: isolement : un autre membre, l'administrateur et une autre organisation ne lisent ni n'écrivent l'absence de jean
-- en tant que: paul
RETURN fn::mail_vacation_get({ account: fn::essai_id("jean") }).error.code == "MAIL_ACCOUNT_NOT_FOUND" AND fn::mail_vacation_set({ account: fn::essai_id("jean"), enabled: true }).error.code == "MAIL_ACCOUNT_NOT_FOUND"
    AND (SELECT * FROM mail_vacation) == [] AND (UPDATE mail_vacation SET enabled = true) == [] AND fn::mail_vacation_prepare({ account: fn::essai_id("jean") }).error.code == "MAIL_PERMISSION_DENIED";

-- test: isolement : l'administrateur voit le compte, jamais son absence
-- en tant que: admin
RETURN fn::mail_vacation_get({ account: fn::essai_id("jean") }).error.code == "MAIL_PERMISSION_DENIED" AND fn::mail_vacation_set({ account: fn::essai_id("jean"), enabled: true }).error.code == "MAIL_PERMISSION_DENIED"
    AND (SELECT * FROM mail_vacation) == [] AND (DELETE mail_vacation RETURN BEFORE) == [];

-- test: isolement : une autre organisation
-- en tant que: autre
RETURN fn::mail_vacation_get({ account: fn::essai_id("jean") }).error.code == "MAIL_ACCOUNT_NOT_FOUND" AND (SELECT * FROM mail_vacation) == [] AND fn::mail_vacation_get({}).data.state == 0;

-- test: le compte de service lit l'absence et ne l'écrit pas
-- en tant que: worker
RETURN fn::mail_vacation_get({ account: fn::essai_id("jean") }).ok AND fn::mail_vacation_prepare({ account: fn::essai_id("jean") }).ok
    AND fn::mail_vacation_set({ account: fn::essai_id("jean"), enabled: true }).error.code == "MAIL_WRITE_FORBIDDEN";

-- test: garde : fiche à une autre clé que celle du compte
-- attendu-erreur: MAIL_WRITE_FORBIDDEN
CREATE mail_vacation:ailleurs SET account = type::record(fn::essai_id("jean")), enabled = true, episode = 1;

-- test: compte désactivé : le destinataire est refusé, l'absence ne s'écrit plus ; rendu actif, elle est rendue de nouveau
{
    LET $jean = fn::essai_id("jean");
    fn::essai_absence("jean", {});
    fn::mail_account_update({ account: $jean, state: "disabled" });
    LET $resolved = fn::mail_recipient_resolve({ address: "jean@alpha.test" });
    LET $written = fn::essai_absence("jean", {});
    fn::mail_account_update({ account: $jean, state: "active" });
    RETURN $resolved.error.code == "MAIL_RECIPIENT_DISABLED" AND $written.error.code == "MAIL_ACCOUNT_DISABLED" AND fn::essai_vue("jean");
};

-- test: compte supprimé : absence, scripts et états partis avec lui, sans état recréé
{
    LET $jean = type::record(fn::essai_id("jean"));
    fn::mail_account_delete({ account: <string> $jean });
    FOR $n IN 1..=20 { fn::mail_account_purge_step({ limit: 100 }); };
    RETURN !record::exists($jean) AND !record::exists(fn::mail_vacation_key($jean)) AND (SELECT VALUE id FROM mail_sieve_script WHERE account = $jean) == []
        AND !record::exists(fn::mail_object_state_key($jean)) AND record::exists(fn::mail_vacation_key(type::record(fn::essai_id("marie"))));
};

-- test: organisation supprimée : toutes les absences et tous les états partis
{
    DELETE auth_organization:alpha;
    RETURN (SELECT * FROM mail_vacation) == [] AND (SELECT * FROM mail_sieve_script) == [] AND (SELECT VALUE id FROM mail_object_state WHERE tenant = auth_organization:alpha) == [];
};
