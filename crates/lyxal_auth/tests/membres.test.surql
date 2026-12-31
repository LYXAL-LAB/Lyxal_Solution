-- lyxal-test: assertions
-- Membres : ajout avec rôles par défaut, rôles demandés (permission dédiée), doublons, liste,
-- suspension, retrait (rôles supprimés avec l'adhésion, version des droits), dernier
-- administrateur, prédicats, contrat d'adhésion des autres modules (fn::auth_organization_member_check).
--
-- identité gestion: { "id": "auth_session:gestion", "pv": 1, "permissions": ["auth.member.manage", "auth.member.read"] }
-- identité admin: { "id": "auth_session:admin", "pv": 1, "permissions": ["auth.member.manage", "auth.member.read", "auth.organization.role.manage"] }
-- identité lecteur: { "id": "auth_session:lecteur", "pv": 1, "permissions": ["auth.member.read"] }
-- identité verif: { "id": "auth_session:verif", "pv": 1, "permissions": [] }

-- préparation: organisation, identités, administrateur et sessions
{
    CREATE auth_organization:alpha CONTENT { slug: "alpha", name: "Alpha" };
    CREATE auth_organization:beta CONTENT { slug: "beta", name: "Beta" };
    CREATE auth_identity:admin CONTENT { schema: auth_identity_schema:default_v1, traits: { email: "admin@alpha.test" } };
    CREATE auth_identity:gestion CONTENT { schema: auth_identity_schema:default_v1, traits: { email: "gestion@alpha.test" } };
    CREATE auth_identity:lea CONTENT { schema: auth_identity_schema:default_v1, traits: { email: "lea@alpha.test" } };
    CREATE auth_identity:tom CONTENT { schema: auth_identity_schema:default_v1, traits: { email: "tom@alpha.test" } };
    RELATE auth_identity:admin->auth_member_of->auth_organization:alpha CONTENT { id: auth_member_of:admin };
    RELATE auth_identity:gestion->auth_member_of->auth_organization:alpha CONTENT { id: auth_member_of:gestion };
    RELATE auth_member_of:admin->auth_has_role->auth_role:organization_admin;
    CREATE auth_session:admin CONTENT { identity: auth_identity:admin, organization: auth_organization:alpha, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d };
    CREATE auth_session:gestion CONTENT { identity: auth_identity:gestion, organization: auth_organization:alpha, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d };
    CREATE auth_session:lecteur CONTENT { identity: auth_identity:gestion, organization: auth_organization:alpha, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d };
};

-- test: la plateforme (session système) ajoute Léa : rôle par défaut attribué
RETURN fn::auth_organization_member_add({ organization: "auth_organization:alpha", identity: "auth_identity:lea" }).data.roles == [auth_role:organization_member];

-- test: déjà membre
RETURN fn::auth_organization_member_add({ organization: "auth_organization:alpha", identity: "auth_identity:lea" }).error.code == "AUTH_ALREADY_A_MEMBER";

-- test: rôles demandés sans la permission de gérer les rôles : refusé
-- en tant que: gestion
RETURN fn::auth_organization_member_add({ organization: "auth_organization:alpha", identity: "auth_identity:tom", roles: ["auth_role:organization_admin"] }).error.code == "AUTH_PERMISSION_DENIED";

-- test: un gestionnaire sans visibilité sur l'identité ne l'ajoute pas
-- en tant que: gestion
RETURN fn::auth_organization_member_add({ organization: "auth_organization:alpha", identity: "auth_identity:tom" }).error.code == "AUTH_IDENTITY_NOT_FOUND";

-- test: rôle d'installation refusé sur une adhésion
RETURN fn::auth_organization_member_add({ organization: "auth_organization:alpha", identity: "auth_identity:tom", roles: ["auth_role:platform_admin"] }).error.code == "AUTH_ROLE_SCOPE_MISMATCH";

-- test: ajout de Tom comme second administrateur (session système)
RETURN array::sort(fn::auth_organization_member_add({ organization: "auth_organization:alpha", identity: "auth_identity:tom", roles: ["auth_role:organization_admin"] }).data.roles) == [auth_role:organization_admin, auth_role:organization_member];

-- test: liste des membres avec leurs rôles
-- en tant que: lecteur
RETURN array::len(fn::auth_organization_member_list({ organization: "auth_organization:alpha" }).data) == 4
    AND fn::auth_organization_member_list({ organization: "auth_organization:beta" }).error.code == "AUTH_PERMISSION_DENIED";

-- test: un lecteur n'ajoute ni ne retire de membre
-- en tant que: lecteur
RETURN fn::auth_organization_member_remove({ organization: "auth_organization:alpha", identity: "auth_identity:lea" }).error.code == "AUTH_PERMISSION_DENIED";

-- test: dernier administrateur : faux tant que Tom l'est aussi
RETURN fn::auth_is_last_admin({ membership: auth_member_of:admin }) == false
    AND fn::auth_is_last_admin({ membership: auth_member_of:gestion }) == false;

-- test: suspension de Tom (administrateur) ; version des droits incrémentée
-- en tant que: admin
RETURN fn::auth_organization_member_set_state({ organization: "auth_organization:alpha", identity: "auth_identity:tom", state: "suspended" }).data.state == "suspended"
    AND (SELECT VALUE permissions_version FROM ONLY auth_identity:tom) == 2;

-- test: l'administrateur restant est désormais le dernier actif
RETURN fn::auth_is_last_admin({ membership: auth_member_of:admin });

-- test: le dernier administrateur ne peut être ni suspendu ni retiré
-- en tant que: admin
RETURN fn::auth_organization_member_set_state({ organization: "auth_organization:alpha", identity: "auth_identity:admin", state: "suspended" }).error.code == "AUTH_LAST_ADMIN"
    AND fn::auth_organization_member_remove({ organization: "auth_organization:alpha", identity: "auth_identity:admin" }).error.code == "AUTH_LAST_ADMIN";

-- test: réactivation de Tom
-- en tant que: admin
RETURN fn::auth_organization_member_set_state({ organization: "auth_organization:alpha", identity: "auth_identity:tom", state: "active" }).data.state == "active";

-- test: l'administrateur lit un membre de son organisation et partage l'organisation avec lui
-- en tant que: admin
RETURN fn::auth_shares_organization({ identity: auth_identity:lea, permission: "auth.member.manage" })
    AND !fn::auth_shares_organization({ identity: auth_identity:lea, permission: "auth.organization.role.manage.inconnue" });

-- test: retrait de Léa : rôles supprimés avec l'adhésion, version incrémentée, événement
-- en tant que: gestion
RETURN fn::auth_organization_member_remove({ organization: "auth_organization:alpha", identity: "auth_identity:lea" }).data.removed;

-- test: plus aucune trace de l'adhésion ni de ses rôles
RETURN array::len(SELECT * FROM auth_member_of WHERE in = auth_identity:lea) == 0
    AND array::len(SELECT * FROM auth_has_role WHERE in.in = auth_identity:lea) == 0
    AND (SELECT VALUE permissions_version FROM ONLY auth_identity:lea) == 2
    AND array::len(SELECT * FROM event_outbox WHERE event_type = "auth.member.removed") == 1;

-- test: un administrateur se retire lui-même quand un autre reste : retrait effectué
-- en tant que: admin
RETURN fn::auth_organization_member_remove({ organization: "auth_organization:alpha", identity: "auth_identity:admin" }).data.removed;

-- test: sa session est obsolète, Tom reste administrateur
RETURN (SELECT VALUE permissions_version FROM ONLY auth_identity:admin) == 2
    AND fn::auth_is_last_admin({ membership: (SELECT VALUE id FROM ONLY auth_member_of WHERE in = auth_identity:tom LIMIT 1) });

-- test: un gestionnaire n'ajoute pas d'identifiant à une identité hors de son organisation
-- en tant que: gestion
RETURN array::len(INSERT IGNORE INTO auth_credential_identifier { identity: auth_identity:lea, type: "email", value: "pirate@alpha.test" }) == 0
    AND array::len(SELECT * FROM auth_credential_identifier WHERE value = "pirate@alpha.test") == 0;

-- test: retirer un non-membre
-- en tant que: gestion
RETURN fn::auth_organization_member_remove({ organization: "auth_organization:alpha", identity: "auth_identity:lea" }).error.code == "AUTH_NOT_A_MEMBER";

-- test: paramètres invalides
RETURN fn::auth_organization_member_add({ organization: "pas_une_org:x", identity: "auth_identity:lea" }).error.code == "AUTH_INVALID_PARAMETERS";

-- test: création directe d'une adhésion avec rôles (session système)
RETURN fn::auth_membership_create({ identity: auth_identity:lea, organization: auth_organization:beta, roles: [], by: NONE }).roles == [auth_role:organization_member];

-- préparation: trois adhésions, dont deux à la même date (identifiants d'adhésion en sens inverse des identités)
{
    CREATE auth_organization:tri CONTENT { slug: "tri", name: "Tri" };
    CREATE auth_identity:tri_a CONTENT { schema: auth_identity_schema:default_v1, traits: { email: "tri_a@tri.test" } };
    CREATE auth_identity:tri_b CONTENT { schema: auth_identity_schema:default_v1, traits: { email: "tri_b@tri.test" } };
    CREATE auth_identity:tri_c CONTENT { schema: auth_identity_schema:default_v1, traits: { email: "tri_c@tri.test" } };
    RELATE auth_identity:tri_b->auth_member_of->auth_organization:tri CONTENT { id: auth_member_of:tri_1, joined_at: d"2026-01-02T00:00:00Z" };
    RELATE auth_identity:tri_a->auth_member_of->auth_organization:tri CONTENT { id: auth_member_of:tri_2, joined_at: d"2026-01-02T00:00:00Z" };
    RELATE auth_identity:tri_c->auth_member_of->auth_organization:tri CONTENT { id: auth_member_of:tri_3, joined_at: d"2026-01-01T00:00:00Z" };
};

-- test: deux membres arrivés à la même date gardent le même ordre, page par page, sans doublon ni manque
{
    LET $expected = [auth_identity:tri_c, auth_identity:tri_a, auth_identity:tri_b];
    LET $pages = [
        fn::auth_organization_member_list({ organization: "auth_organization:tri", limit: 1, start: 0 }).data[0].identity,
        fn::auth_organization_member_list({ organization: "auth_organization:tri", limit: 1, start: 1 }).data[0].identity,
        fn::auth_organization_member_list({ organization: "auth_organization:tri", limit: 1, start: 2 }).data[0].identity
    ];
    LET $again = [
        fn::auth_organization_member_list({ organization: "auth_organization:tri", limit: 1, start: 0 }).data[0].identity,
        fn::auth_organization_member_list({ organization: "auth_organization:tri", limit: 1, start: 1 }).data[0].identity,
        fn::auth_organization_member_list({ organization: "auth_organization:tri", limit: 1, start: 2 }).data[0].identity
    ];
    RETURN fn::auth_organization_member_list({ organization: "auth_organization:tri" }).data.identity == $expected AND $pages == $expected AND $again == $expected;
};

-- préparation: contrat d'adhésion : organisation gamma, une adhésion active, une suspendue, une session sans permission
{
    CREATE auth_organization:gamma CONTENT { slug: "gamma", name: "Gamma" };
    CREATE auth_identity:verif_a CONTENT { schema: auth_identity_schema:default_v1, traits: { email: "verif_a@gamma.test" } };
    CREATE auth_identity:verif_b CONTENT { schema: auth_identity_schema:default_v1, traits: { email: "verif_b@gamma.test" } };
    RELATE auth_identity:verif_a->auth_member_of->auth_organization:gamma;
    RELATE auth_identity:verif_b->auth_member_of->auth_organization:gamma CONTENT { state: "suspended" };
    CREATE auth_session:verif CONTENT { identity: auth_identity:verif_a, organization: auth_organization:gamma, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d };
};

-- test: contrat d'adhésion (session système) : adhésion active, suspendue, absente
RETURN fn::auth_organization_member_check({ organization: "auth_organization:gamma", identity: "auth_identity:verif_a" }).data == { member: true, state: "active" }
    AND fn::auth_organization_member_check({ organization: "auth_organization:gamma", identity: "auth_identity:verif_b" }).data == { member: false, state: "suspended" }
    AND fn::auth_organization_member_check({ organization: "auth_organization:gamma", identity: "auth_identity:tom" }).data == { member: false, state: NONE };

-- test: contrat d'adhésion : un lecteur des membres d'Alpha lit Alpha ; un membre de Gamma n'est pas membre d'Alpha
-- en tant que: lecteur
RETURN fn::auth_organization_member_check({ organization: "auth_organization:alpha", identity: "auth_identity:tom" }).data.member
    AND fn::auth_organization_member_check({ organization: "auth_organization:alpha", identity: "auth_identity:verif_a" }).data == { member: false, state: NONE };

-- test: contrat d'adhésion : autre organisation refusée, même pour une identité qui en est membre
-- en tant que: lecteur
RETURN fn::auth_organization_member_check({ organization: "auth_organization:gamma", identity: "auth_identity:verif_a" }).error.code == "AUTH_PERMISSION_DENIED";

-- test: contrat d'adhésion : une identité sans permission lit sa propre adhésion, jamais celle d'une autre
-- en tant que: verif
RETURN fn::auth_organization_member_check({ organization: "auth_organization:gamma", identity: "auth_identity:verif_a" }).data.member
    AND fn::auth_organization_member_check({ organization: "auth_organization:gamma", identity: "auth_identity:verif_b" }).error.code == "AUTH_PERMISSION_DENIED"
    AND fn::auth_organization_member_check({ organization: "auth_organization:alpha", identity: "auth_identity:tom" }).error.code == "AUTH_PERMISSION_DENIED";

-- préparation: rôles d'organisation de l'adhésion active de verif_a (codes) ; rôle de l'adhésion suspendue
{
    CREATE auth_role:veilleur CONTENT { scope_key: "installation", key: "veilleur", name: "Veilleur", scope: "organization", system: false };
    RELATE (SELECT VALUE id FROM ONLY auth_member_of WHERE in = auth_identity:verif_a AND out = auth_organization:gamma LIMIT 1)->auth_has_role->auth_role:veilleur;
    RELATE (SELECT VALUE id FROM ONLY auth_member_of WHERE in = auth_identity:verif_b AND out = auth_organization:gamma LIMIT 1)->auth_has_role->auth_role:veilleur;
};

-- test: rôles d'une adhésion (session système) : codes des rôles d'une adhésion active ; suspendue ou absente : aucun
RETURN fn::auth_organization_member_roles({ organization: "auth_organization:gamma", identity: "auth_identity:verif_a" }).data == { member: true, roles: ["veilleur"] }
    AND fn::auth_organization_member_roles({ organization: "auth_organization:gamma", identity: "auth_identity:verif_b" }).data == { member: false, roles: [] }
    AND fn::auth_organization_member_roles({ organization: "auth_organization:gamma", identity: "auth_identity:tom" }).data == { member: false, roles: [] };

-- test: rôles d'une adhésion : l'identité lit les siens, jamais ceux d'une autre ; lecteur des membres d'une autre organisation refusé
-- en tant que: verif
RETURN fn::auth_organization_member_roles({ organization: "auth_organization:gamma", identity: "auth_identity:verif_a" }).data.roles == ["veilleur"]
    AND fn::auth_organization_member_roles({ organization: "auth_organization:gamma", identity: "auth_identity:verif_b" }).error.code == "AUTH_PERMISSION_DENIED";

-- test: rôles d'une adhésion : un lecteur des membres d'Alpha lit Alpha, pas Gamma ; paramètres contrôlés par lyxal_core
-- en tant que: lecteur
RETURN fn::auth_organization_member_roles({ organization: "auth_organization:alpha", identity: "auth_identity:verif_a" }).data == { member: false, roles: [] }
    AND fn::auth_organization_member_roles({ organization: "auth_organization:gamma", identity: "auth_identity:verif_a" }).error.code == "AUTH_PERMISSION_DENIED"
    AND fn::auth_organization_member_roles({ organization: "auth_organization:alpha" }).error.code == "AUTH_INVALID_PARAMETERS"
    AND fn::auth_organization_member_roles({ organization: "auth_organization:alpha", identity: "auth_identity:tom", extra: 1 }).error.code == "AUTH_INVALID_PARAMETERS";

-- test: contrat d'adhésion : paramètres invalides
RETURN fn::auth_organization_member_check({ organization: "auth_organization:gamma" }).error.code == "AUTH_INVALID_PARAMETERS"
    AND fn::auth_organization_member_check({ organization: "auth_organization:gamma", identity: "auth_identity:verif_a", extra: 1 }).error.code == "AUTH_INVALID_PARAMETERS";

-- test: annuaire : débuts de mots sans accent, personnes actives de l'organisation seulement, nom et adresse
{
    CREATE auth_organization:annuaire CONTENT { slug: "annuaire", name: "Annuaire" };
    CREATE auth_organization:voisine CONTENT { slug: "voisine", name: "Voisine" };
    FOR $one IN [["an_a", "annuaire", "active"], ["an_b", "annuaire", "suspended"], ["an_c", "voisine", "active"]] {
        LET $identity = type::record("auth_identity", $one[0]);
        CREATE $identity CONTENT { schema: auth_identity_schema:default_v1, traits: { email: string::concat($one[0], "@lyxal.test"), name: { first: "Élodie", last: $one[0] } } };
        LET $organization = type::record("auth_organization", $one[1]);
        RELATE $identity->auth_member_of->$organization SET state = $one[2];
    };
    LET $find = |$text: string| fn::auth_organization_directory({ organization: "auth_organization:annuaire", search: $text }).data;
    RETURN $find("elo") == [{ identity: auth_identity:an_a, name: "Élodie an_a", email: "an_a@lyxal.test" }] AND $find("lodie") == [] AND $find("..") == []
        AND fn::auth_organization_directory({ organization: "auth_organization:annuaire", search: "e" }).error.code == "AUTH_INVALID_PARAMETERS";
};

-- test: annuaire refusé sans lecture des membres de cette organisation
-- en tant que: lecteur
fn::auth_organization_directory({ organization: "auth_organization:annuaire", search: "elo" }).error.code == "AUTH_PERMISSION_DENIED";

-- test: noms affichés : membres actifs de l'organisation seulement, sans nom vide, rien d'autre
{
    LET $ask = |$people: array, $where: string| fn::auth_member_names({ organization: $where, identities: $people.map(|$name| type::record("auth_identity", $name)) });
    LET $here = $ask(["an_b", "an_a", "inconnue", "an_c"], "auth_organization:annuaire");
    LET $away = $ask(["an_a"], "auth_organization:voisine");
    LET $none = $ask([], "auth_organization:annuaire");
    RETURN $here.data == [{ identity: auth_identity:an_a, name: "Élodie an_a" }] AND $away.data == [] AND $none.error.code == "AUTH_INVALID_PARAMETERS";
};

-- test: noms affichés réservés à la session système, même avec la lecture des membres
-- en tant que: lecteur
RETURN fn::auth_member_names({ organization: "auth_organization:annuaire", identities: [auth_identity:an_a] }).error.code == "AUTH_PERMISSION_DENIED";

-- test: adresses vérifiées d'un membre, et membres de ces adresses ; suspendu, étranger ou non vérifié : personne
{
    DELETE auth_address WHERE identity IN [auth_identity:an_a, auth_identity:an_b, auth_identity:an_c];
    FOR $one IN [["an_a", "an_a@lyxal.test", true], ["an_a", "alice@perso.test", true], ["an_a", "attente@perso.test", false], ["an_b", "an_b@lyxal.test", true], ["an_c", "an_c@lyxal.test", true]] {
        CREATE auth_address CONTENT { identity: type::record("auth_identity", $one[0]), channel: "email", value: $one[1], usage: "verification", verified_at: IF $one[2] { time::now() } ELSE { NONE } };
    };
    LET $own = |$name: string| fn::auth_member_addresses({ organization: "auth_organization:annuaire", identity: string::concat("auth_identity:", $name) }).data;
    -- Permission : absente, donnée par un rôle, puis par un rôle inclus
    LET $member = (SELECT VALUE id FROM ONLY auth_member_of WHERE in = auth_identity:an_a LIMIT 1);
    LET $can = || fn::auth_members_permitted({ organization: "auth_organization:annuaire", permission: "auth.member.read", identities: ["auth_identity:an_a", "auth_identity:an_b"] }).data;
    LET $none = $can();
    CREATE auth_role:an_lit CONTENT { tenant: auth_organization:annuaire, scope: "organization", key: "an-lit", name: "Lit" };
    CREATE auth_role:an_tout CONTENT { tenant: auth_organization:annuaire, scope: "organization", key: "an-tout", name: "Tout" };
    RELATE auth_role:an_lit->auth_role_grants->auth_permission:⟨auth.member.read⟩;
    RELATE $member->auth_has_role->auth_role:an_lit;
    LET $direct = $can();
    DELETE auth_has_role WHERE in = $member;
    RELATE auth_role:an_tout->auth_role_includes->auth_role:an_lit;
    RELATE $member->auth_has_role->auth_role:an_tout;
    LET $able = [$none, $direct, $can()];
    RETURN $own("an_a") == ["alice@perso.test", "an_a@lyxal.test"] AND $own("an_b") == [] AND $own("an_c") == []
        AND fn::auth_address_members({ organization: "auth_organization:annuaire", addresses: ["Alice@Perso.test", "attente@perso.test", "an_b@lyxal.test", "an_c@lyxal.test", "inconnu"] }).data == [{ address: "Alice@Perso.test", identity: auth_identity:an_a }]
        AND $able == [[], [auth_identity:an_a], [auth_identity:an_a]]
        AND fn::auth_address_members({ organization: "auth_organization:annuaire", addresses: [] }).error.code == "AUTH_INVALID_PARAMETERS";
};

-- test: adresses des membres refusées sans lecture des membres de cette organisation
-- en tant que: lecteur
fn::auth_address_members({ organization: "auth_organization:annuaire", addresses: ["an_a@lyxal.test"] }).error.code == "AUTH_PERMISSION_DENIED"
    AND fn::auth_members_permitted({ organization: "auth_organization:annuaire", permission: "auth.member.read", identities: [] }).error.code == "AUTH_PERMISSION_DENIED"
    AND fn::auth_member_addresses({ organization: "auth_organization:annuaire", identity: "auth_identity:an_a" }).error.code == "AUTH_PERMISSION_DENIED";
