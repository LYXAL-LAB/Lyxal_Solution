-- lyxal-test: assertions
-- Contrôle par lots des mots de passe d'application (fn::auth_app_password_permitted) : mêmes
-- règles que l'ouverture d'une session, un seul silence pour absent, révoqué, expiré ou refusé,
-- session système seulement, aucune écriture, aucune donnée de la personne.
--
-- identité admin: { "id": "auth_session:admin", "pv": 1, "permissions": ["auth.identity.manage", "auth.self.manage"] }
-- identité p1: { "id": "auth_session:p1", "pv": 1, "permissions": ["mail.mailbox.access"] }

-- préparation: deux organisations, trois personnes, leurs mots de passe et sessions
{
    CREATE auth_organization:alpha CONTENT { slug: "alpha", name: "Alpha" };
    CREATE auth_organization:beta CONTENT { slug: "beta", name: "Beta" };
    fn::auth_permission_register({ code: "mail.mailbox.access", module: "lyxal_mail", scope: "organization", app_password: true });
    fn::auth_permission_register({ code: "calendar.access", module: "lyxal_calendar", scope: "organization", app_password: true });
    fn::auth_permission_register({ code: "mail.admin", module: "lyxal_mail", scope: "organization" });
    CREATE auth_role:lit CONTENT { scope_key: "installation", key: "lit", name: "Lit", scope: "organization" };
    CREATE auth_role:tout CONTENT { scope_key: "installation", key: "tout", name: "Tout", scope: "organization" };
    CREATE auth_role:autre CONTENT { scope_key: "installation", key: "autre", name: "Autre", scope: "organization" };
    RELATE auth_role:lit->auth_role_grants->auth_permission:⟨mail.mailbox.access⟩;
    RELATE auth_role:autre->auth_role_grants->auth_permission:⟨mail.mailbox.access⟩;
    RELATE auth_role:lit->auth_role_grants->auth_permission:⟨mail.admin⟩;
    RELATE auth_role:tout->auth_role_includes->auth_role:lit;
    DEFINE TABLE test_member SCHEMALESS;
    -- p1 : rôle direct ; p2 : par un rôle inclus ; p3 : par un autre rôle ; p4 : aucun rôle ; p5 : rôle dans beta seulement
    FOR $key IN ["p1", "p2", "p3", "p4", "p5", "admin"] {
        LET $person = type::record("auth_identity", $key);
        CREATE $person CONTENT { schema: auth_identity_schema:default_v1, traits: { email: $key + "@exemple.fr" } };
        LET $alpha = (RELATE ONLY $person->auth_member_of->auth_organization:alpha).id;
        LET $beta = (RELATE ONLY $person->auth_member_of->auth_organization:beta).id;
        CREATE type::record("test_member", $key) CONTENT { alpha: $alpha, beta: $beta };
        CREATE type::record("auth_app_password", $key) CONTENT {
            identity: $person, organization: auth_organization:alpha, name: "Téléphone",
            password_hash: string::repeat(string::slice(rand::uuid::v4().to_string(), 0, 8), 8),
            permissions: ["mail.admin", "mail.mailbox.access"], protocols: ["imap", "jmap"], expires_at: time::now() + 1d
        };
        CREATE type::record("auth_session", $key) CONTENT {
            kind: "app_password", app_password: type::record("auth_app_password", $key), identity: $person,
            organization: auth_organization:alpha, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1h
        };
    };
    LET $m1 = test_member:p1.alpha; LET $m2 = test_member:p2.alpha; LET $m5 = test_member:p5.beta;
    RELATE $m1->auth_has_role->auth_role:lit;
    RELATE $m2->auth_has_role->auth_role:tout;
    LET $m3 = test_member:p3.alpha;
    RELATE $m3->auth_has_role->auth_role:autre;
    RELATE $m5->auth_has_role->auth_role:lit;
    -- Contrôle de p1 seul : [mot de passe, session]
    DEFINE FUNCTION fn::test_p1() { LET $r = fn::auth_app_password_permitted({ app_passwords: [auth_app_password:p1], sessions: [auth_session:p1], permission: "mail.mailbox.access", protocol: "jmap" }); RETURN [$r.data.app_passwords.len(), $r.data.sessions.len()]; };
};

-- test: rôle direct et rôle inclus permis ; sans rôle, ou rôle dans une autre organisation, non ; absent confondu ; expiration rendue, rien d'autre
{
    LET $keys = ["p1", "p2", "p3", "p4", "p5", "inconnu"];
    LET $r = fn::auth_app_password_permitted({
        app_passwords: $keys.map(|$k| type::record("auth_app_password", $k)), sessions: $keys.map(|$k| type::record("auth_session", $k)),
        permission: "mail.mailbox.access", protocol: "jmap"
    });
    RETURN $r.ok AND array::sort($r.data.app_passwords.app_password) == [auth_app_password:p1, auth_app_password:p2, auth_app_password:p3]
        AND array::sort($r.data.sessions) == [auth_session:p1, auth_session:p2, auth_session:p3]
        AND object::keys($r.data) == ["app_passwords", "sessions"]
        AND $r.data.app_passwords.all(|$one| object::keys($one) == ["app_password", "expires_at"] AND $one.expires_at = $one.app_password.expires_at);
};

-- test: une liste seule : l'autre reste vide ; aucune liste : rien
{
    LET $rest = { permission: "mail.mailbox.access", protocol: "imap" };
    LET $sessions = fn::auth_app_password_permitted(object::extend($rest, { sessions: [auth_session:p1] })).data;
    LET $passwords = fn::auth_app_password_permitted(object::extend($rest, { app_passwords: [auth_app_password:p1] })).data;
    RETURN $sessions == { app_passwords: [], sessions: [auth_session:p1] } AND $passwords.sessions == [] AND $passwords.app_passwords.len() == 1
        AND fn::auth_app_password_permitted($rest).data == { app_passwords: [], sessions: [] };
};

-- test: protocole non choisi, permission non choisie, non déclarée utilisable ou inconnue : rien
{
    LET $ask = |$permission: string, $protocol: string| fn::auth_app_password_permitted({ app_passwords: [auth_app_password:p1], sessions: [auth_session:p1], permission: $permission, protocol: $protocol }).data == { app_passwords: [], sessions: [] };
    RETURN $ask("mail.mailbox.access", "dav") AND $ask("calendar.access", "jmap") AND $ask("mail.admin", "jmap") AND $ask("mail.inconnue", "jmap");
};

-- test: session révoquée, expirée ou inactive, ou d'avant not_before : refusée, son mot de passe reste permis
{
    LET $try = |$change: object| {
        LET $kept = (SELECT * FROM ONLY auth_session:p1);
        UPDATE auth_session:p1 MERGE $change;
        LET $seen = fn::test_p1();
        UPDATE auth_session:p1 MERGE { state: $kept.state, expires_at: $kept.expires_at, idle_expires_at: $kept.idle_expires_at };
        RETURN $seen;
    };
    LET $revoked = $try({ state: "revoked" });
    LET $expired = $try({ expires_at: time::now() - 1s });
    LET $idle = $try({ idle_expires_at: time::now() - 1s });
    UPDATE auth_identity:p1 SET not_before = time::now() + 1m;
    LET $before = fn::test_p1();
    UPDATE auth_identity:p1 SET not_before = NONE;
    RETURN [$revoked, $expired, $idle, $before, fn::test_p1()] == [[1, 0], [1, 0], [1, 0], [1, 0], [1, 1]];
};

-- test: une session interactive de la même personne n'est jamais rendue
{
    CREATE auth_session:console CONTENT { identity: auth_identity:p1, organization: auth_organization:alpha, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1h };
    RETURN fn::auth_app_password_permitted({ sessions: [auth_session:console], permission: "mail.mailbox.access", protocol: "jmap" }).data.sessions == [];
};

-- test: identité inactive, organisation suspendue, adhésion suspendue, politique : refusés, puis rendus dès le retour
{
    UPDATE auth_identity:p1 SET state = "inactive";
    LET $identity = fn::test_p1();
    UPDATE auth_identity:p1 SET state = "active";
    UPDATE auth_organization:alpha SET state = "suspended";
    LET $organization = fn::test_p1();
    UPDATE auth_organization:alpha SET state = "active";
    LET $member = test_member:p1.alpha;
    UPDATE $member SET state = "suspended";
    LET $membership = fn::test_p1();
    UPDATE $member SET state = "active";
    LET $back = fn::test_p1();
    fn::auth_policy_save({ organization: "auth_organization:alpha", app_password: { enabled: false } });
    LET $policy = fn::test_p1();
    fn::auth_policy_save({ organization: "auth_organization:alpha", app_password: { enabled: true } });
    RETURN [$identity, $organization, $membership, $policy] == [[0, 0], [0, 0], [0, 0], [0, 0]] AND $back[0] == 1 AND fn::test_p1()[0] == 1;
};

-- test: permission retirée au rôle, puis rendue
{
    DELETE auth_role_grants WHERE in = auth_role:lit AND out = auth_permission:⟨mail.mailbox.access⟩;
    LET $r = fn::auth_app_password_permitted({ app_passwords: [auth_app_password:p1, auth_app_password:p2, auth_app_password:p3], permission: "mail.mailbox.access", protocol: "jmap" });
    RELATE auth_role:lit->auth_role_grants->auth_permission:⟨mail.mailbox.access⟩;
    RETURN $r.data.app_passwords.app_password == [auth_app_password:p3] AND fn::test_p1()[0] == 1;
};

-- test: mot de passe expiré, puis révoqué : comme absent
{
    LET $given = { identity: auth_identity:p1, organization: auth_organization:alpha, name: "Ancien", permissions: ["mail.mailbox.access"], protocols: ["jmap"] };
    CREATE auth_app_password:expired CONTENT object::extend($given, { password_hash: string::repeat("ab", 32), expires_at: time::now() - 1s });
    CREATE auth_app_password:revoked CONTENT object::extend($given, { password_hash: string::repeat("cd", 32), revoked_at: time::now(), revoked_reason: "owner" });
    LET $ask = |$key: string| fn::auth_app_password_permitted({ app_passwords: [type::record("auth_app_password", $key)], permission: "mail.mailbox.access", protocol: "jmap" });
    LET $absent = $ask("absent");
    RETURN $absent.ok AND [$ask("expired"), $ask("revoked")] == [$absent, $absent];
};

-- test: aucune écriture : dernier usage et dernière activité inchangés
{
    LET $read = || [(SELECT * FROM auth_app_password), (SELECT * FROM auth_session), count(SELECT id FROM auth_app_password_use)];
    LET $kept = $read();
    fn::test_p1();
    RETURN $read() == $kept;
};

-- test: paramètres refusés : plus de 500, autre table, protocole inconnu, permission absente, clé inconnue
{
    LET $code = |$given: object| fn::auth_app_password_permitted(object::extend({ permission: "mail.mailbox.access", protocol: "jmap" }, $given)).error.code;
    RETURN [
        $code({ app_passwords: (<array> 1..502).map(|$n| type::record("auth_app_password", "n" + <string> $n)) }),
        $code({ sessions: (<array> 1..502).map(|$n| type::record("auth_session", "n" + <string> $n)) }),
        $code({ app_passwords: [auth_session:p1] }), $code({ sessions: [auth_app_password:p1] }),
        $code({ protocol: "http" }), $code({ permission: NONE }), $code({ autre: 1 })
    ].all(|$one| $one == "AUTH_INVALID_PARAMETERS");
};

-- test: refusé au titulaire
-- en tant que: p1
RETURN fn::auth_app_password_permitted({ app_passwords: [auth_app_password:p1], permission: "mail.mailbox.access", protocol: "jmap" }).error.code == "AUTH_PERMISSION_DENIED";

-- test: refusé à un administrateur
-- en tant que: admin
RETURN fn::auth_app_password_permitted({ app_passwords: [auth_app_password:p1], permission: "mail.mailbox.access", protocol: "jmap" }).error.code == "AUTH_PERMISSION_DENIED";
