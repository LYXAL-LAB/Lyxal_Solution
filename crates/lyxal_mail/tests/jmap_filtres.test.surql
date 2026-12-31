-- lyxal-test: assertions
-- Scripts Sieve par JMAP (RFC 9661, sous-lot 12g) : liste, création, modification, suppression et
-- activation avec ifInState, numéro d'état avancé quel que soit l'auteur (ManageSieve compris),
-- même réponse pour un script d'autrui et un script inconnu, isolement, limites communes.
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
-- préparation: résumé de compilation, script de marie
{
    DEFINE FUNCTION OVERWRITE fn::essai_resume() -> object {
        RETURN { requires: [], redirect: false, redirect_dynamic: false, vacation: false, reject: false, editheader: false, include: false };
    };
    DEFINE FUNCTION OVERWRITE fn::essai_etat() -> int { RETURN fn::mail_jmap_states({ account: fn::essai_id("jean") }).data.sieve; };
    fn::essai_garder("de_marie", fn::mail_jmap_sieve_create({ account: fn::essai_id("marie"), content: "keep;", summary: fn::essai_resume() }).data.script);
};

-- test: internes : recherche d'un script du compte seulement, ouverture, réponse, état du type sieve
{
    LET $jean = type::record(fn::essai_id("jean"));
    LET $marie = type::record(fn::essai_id("marie"));
    LET $de_marie = fn::essai_id("de_marie");
    RETURN fn::mail_jmap_sieve_find($marie, $de_marie).account == $marie AND fn::mail_jmap_sieve_find($jean, $de_marie) IS NONE AND fn::mail_jmap_sieve_find($jean, "inconnu") IS NONE
        AND fn::mail_jmap_sieve_open({ account: <string> $marie }, { script: {} }).state == 1 AND fn::mail_jmap_sieve_open({ account: <string> $marie, if_state: 9 }, { script: {} }).error.error.code == "MAIL_STATE_MISMATCH"
        AND fn::mail_jmap_sieve_done($marie, { state: 0 }, { x: 1 }).data == { x: 1, old_state: 0, new_state: 1 }
        AND fn::mail_jmap_type_state({ id: $jean }, "sieve") == { state: 0, floor: 0 };
};

-- test: création par le titulaire : nom donné ou tiré au sort, inactif ; nom pris sans la casse : clé du script qui le porte ; nom refusé ; ifInState
-- en tant que: jean
{
    LET $account = fn::essai_id("jean");
    LET $made = fn::mail_jmap_sieve_create({ account: $account, if_state: 0, name: "Vacation", content: "keep;", summary: fn::essai_resume() }).data;
    LET $unnamed = fn::mail_jmap_sieve_create({ account: $account, content: "stop;", summary: fn::essai_resume() }).data;
    fn::essai_garder("premier", $made.script);
    fn::essai_garder("second", $unnamed.script);
    LET $taken = fn::mail_jmap_sieve_create({ account: $account, name: "VACATION", content: "keep;", summary: fn::essai_resume() }).error;
    LET $listed = fn::mail_jmap_sieve_list({}).data;
    RETURN $made.{ name, version, old_state, new_state } == { name: "Vacation", version: 1, old_state: 0, new_state: 1 } AND string::starts_with($unnamed.name, "script-") AND $unnamed.new_state == 2
        AND $taken.code == "MAIL_SIEVE_SCRIPT_EXISTS" AND $taken.details.script == $made.script
        AND fn::mail_jmap_sieve_create({ account: $account, name: "a\u{2029}b", content: "keep;", summary: fn::essai_resume() }).error.code == "MAIL_SIEVE_NAME_INVALID"
        AND fn::mail_jmap_sieve_create({ account: $account, if_state: 1, content: "keep;", summary: fn::essai_resume() }).error.code == "MAIL_STATE_MISMATCH"
        AND $listed == { scripts: [{ id: $made.script, name: "Vacation", version: 1, active: false, size: 5 }, { id: $unnamed.script, name: $unnamed.name, version: 1, active: false, size: 5 }], missing: [], state: 2 };
};

-- test: un script d'autrui et un script inconnu ont la même réponse, dans chaque fonction ; rien n'est changé
-- en tant que: jean
{
    LET $account = fn::essai_id("jean");
    LET $answers = array::map([fn::essai_id("de_marie"), "s0"], |$script: string| [
        fn::mail_jmap_sieve_update({ account: $account, script: $script, name: "Volé" }).error.{ code, details },
        fn::mail_jmap_sieve_delete({ account: $account, script: $script }).error.{ code, details },
        fn::mail_jmap_sieve_activate({ account: $account, script: $script }).data
    ]);
    LET $list = fn::mail_jmap_sieve_list({ scripts: [fn::essai_id("de_marie"), "s0", fn::essai_id("premier")] }).data;
    RETURN $answers[0] == $answers[1] AND $answers[0][0].code == "MAIL_SIEVE_SCRIPT_NOT_FOUND" AND $answers[0][2] == { active: NONE, previous: NONE, old_state: 2, new_state: 2 }
        AND $list.scripts.id == [fn::essai_id("premier")] AND array::len($list.missing) == 2;
};

-- test: modification : nom seul, texte seul, les deux ; texte sans résumé ; un script actif le reste ; nom pris
-- en tant que: jean
{
    LET $account = fn::essai_id("jean");
    LET $script = fn::essai_id("premier");
    LET $active = fn::mail_jmap_sieve_activate({ account: $account, script: $script }).data;
    LET $named = fn::mail_jmap_sieve_update({ account: $account, if_state: 3, script: $script, name: "Un" }).data;
    LET $written = fn::mail_jmap_sieve_update({ account: $account, script: $script, content: "discard;", summary: fn::essai_resume() }).data;
    LET $both = fn::mail_jmap_sieve_update({ account: $account, script: $script, name: "Deux", content: "stop;", summary: fn::essai_resume() }).data;
    LET $same = fn::mail_jmap_sieve_update({ account: $account, script: $script, name: "Deux" }).data;
    LET $row = fn::mail_sieve_script_get({ name: "deux" }).data;
    RETURN $active == { active: $script, previous: NONE, old_state: 2, new_state: 3 }
        AND $named == { script: $script, name: "Un", version: 1, old_state: 3, new_state: 4 } AND $written.{ name, version, new_state } == { name: "Un", version: 2, new_state: 5 }
        AND $both.{ name, version, new_state } == { name: "Deux", version: 3, new_state: 7 } AND $same.{ old_state, new_state } == { old_state: 7, new_state: 7 }
        AND $row.active AND $row.content == "stop;"
        AND fn::mail_jmap_sieve_update({ account: $account, script: $script, content: "stop;" }).error.code == "MAIL_INVALID_PARAMETERS"
        AND fn::mail_jmap_sieve_update({ account: $account, script: fn::essai_id("second"), name: "DEUX" }).error.details.script == $script;
};

-- test: nom et texte ensemble, texte trop long : rien n'est écrit, nom compris
-- en tant que: jean
-- attendu-erreur: MAIL_SIEVE_SCRIPT_TOO_LARGE
fn::mail_jmap_sieve_update({ account: fn::essai_id("jean"), script: fn::essai_id("second"), name: "Perdu", content: string::repeat("#", 70000), summary: fn::essai_resume() });

-- test: activation : ancien arrêté et nouveau activé ensemble ; déjà actif : rien ; script actif jamais supprimé ; arrêt ; arrêt et activation dans le même appel
-- en tant que: jean
{
    LET $account = fn::essai_id("jean");
    LET $one = fn::essai_id("premier");
    LET $two = fn::essai_id("second");
    LET $names = fn::mail_jmap_sieve_list({}).data.scripts.name;
    LET $switched = fn::mail_jmap_sieve_activate({ account: $account, script: $two }).data;
    LET $again = fn::mail_jmap_sieve_activate({ account: $account, script: $two }).data;
    LET $kept = fn::mail_jmap_sieve_delete({ account: $account, script: $two }).error.code;
    LET $both = fn::mail_jmap_sieve_activate({ account: $account, deactivate: true, script: $one }).data;
    LET $off = fn::mail_jmap_sieve_activate({ account: $account, deactivate: true }).data;
    LET $nothing = fn::mail_jmap_sieve_activate({ account: $account, deactivate: true, script: "inconnu" }).data;
    LET $gone = fn::mail_jmap_sieve_delete({ account: $account, script: $two }).data;
    RETURN !($names CONTAINS "Perdu") AND $switched.{ active, previous } == { active: $two, previous: $one } AND $again == { active: NONE, previous: NONE, old_state: 9, new_state: 9 }
        AND $kept == "MAIL_SIEVE_SCRIPT_ACTIVE" AND $both.{ active, previous } == { active: $one, previous: $two } AND $off == { active: NONE, previous: $one, old_state: 11, new_state: 12 }
        AND $nothing.{ active, previous } == { active: NONE, previous: NONE } AND $gone == { destroyed: true, old_state: 12, new_state: 13 };
};

-- test: une écriture par ManageSieve avance le même état ; un script noté cassé ne l'avance pas, et ne s'active plus
{
    LET $account = fn::essai_id("jean");
    LET $start = fn::essai_etat();
    LET $script = fn::mail_sieve_script_put({ account: $account, name: "ManageSieve", content: "keep;", summary: fn::essai_resume() }).data.script;
    LET $named = <string> $script;
    fn::mail_sieve_script_rename({ script: $named, name: "Autre" });
    fn::mail_sieve_script_activate({ script: $named });
    fn::mail_sieve_script_activate({ account: $account });
    LET $middle = fn::essai_etat();
    fn::mail_sieve_script_broken({ script: $named, version: 1 });
    LET $broken = fn::mail_jmap_sieve_activate({ account: $account, script: <string> record::id($script) }).error.code;
    LET $end = fn::essai_etat();
    fn::mail_sieve_script_delete({ script: $named });
    RETURN $middle == $start + 4 AND $end == $middle AND $broken == "MAIL_SIEVE_SCRIPT_INVALID" AND fn::essai_etat() == $end + 1;
};

-- test: isolement : ni l'administrateur, ni un autre membre, ni le compte de service n'écrivent les scripts de jean ; compte de l'appelant exigé
-- en tant que: admin
RETURN fn::mail_jmap_sieve_list({ account: fn::essai_id("jean") }).error.code == "MAIL_PERMISSION_DENIED"
    AND fn::mail_jmap_sieve_create({ account: fn::essai_id("jean"), content: "keep;", summary: fn::essai_resume() }).error.code == "MAIL_PERMISSION_DENIED"
    AND fn::mail_jmap_sieve_activate({ account: fn::essai_id("jean"), deactivate: true }).error.code == "MAIL_PERMISSION_DENIED";

-- test: isolement : une autre organisation
-- en tant que: autre
RETURN fn::mail_jmap_sieve_list({ account: fn::essai_id("jean") }).error.code == "MAIL_ACCOUNT_NOT_FOUND" AND fn::mail_jmap_sieve_list({}).error.code IS NONE
    AND fn::mail_jmap_sieve_delete({ account: fn::essai_id("jean"), script: fn::essai_id("premier") }).error.code == "MAIL_ACCOUNT_NOT_FOUND";

-- test: isolement : le compte de service lit la liste et n'écrit pas
-- en tant que: worker
RETURN fn::mail_jmap_sieve_list({ account: fn::essai_id("jean") }).ok AND fn::mail_jmap_sieve_delete({ account: fn::essai_id("jean"), script: fn::essai_id("premier") }).error.code == "MAIL_PERMISSION_DENIED";

-- test: compte désactivé : lecture permise, écriture refusée
{
    LET $jean = fn::essai_id("jean");
    fn::mail_account_update({ account: $jean, state: "disabled" });
    RETURN fn::mail_jmap_sieve_list({ account: $jean }).ok AND fn::mail_jmap_sieve_create({ account: $jean, content: "keep;", summary: fn::essai_resume() }).error.code == "MAIL_ACCOUNT_DISABLED";
};
