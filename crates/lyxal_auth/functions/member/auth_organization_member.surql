-- ============================================================================
-- FONCTIONS : membres d'une organisation (relation auth_member_of)
-- MODULE    : lyxal_auth
-- ============================================================================
-- Une nouvelle adhésion reçoit les rôles d'organisation par défaut (is_default) de
-- l'installation et de l'organisation. Attribuer d'autres rôles exige
-- auth.organization.role.manage. Retirer un droit (adhésion supprimée ou suspendue) incrémente
-- la version des droits de l'identité par un événement de la base (events/auth_events.surql),
-- après l'écriture : ses sessions deviennent obsolètes (AUTH_SESSION_STALE), y compris celle de
-- l'appelant qui se retire lui-même, sans bloquer l'opération.

-- ----------------------------------------------------------------------------
-- fn::auth_organization_member_add
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::auth_organization_member_add($params: object) {
    LET $report = fn::validation_object_execute($params, {
        fields: {
            organization: { pipeline: [{ rule: "record", options: { expected_table: "auth_organization" } }], required: true },
            identity: { pipeline: [{ rule: "record", options: { expected_table: "auth_identity" } }], required: true },
            roles: { pipeline: [{ rule: "array" }, { rule: "each", options: { pipeline: [{ rule: "record", options: { expected_table: "auth_role" } }] } }], default: [] },
            language: { pipeline: [{ rule: "language_code", options: { allow_alpha3: false } }], default: "fr" }
        },
        unknown_keys: "reject"
    }, 40);
    IF !$report.valid {
        RETURN fn::error_result("AUTH_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    LET $platform = fn::auth_has_permission({ permission: "auth.organization.manage" });
    IF !$platform AND !fn::auth_has_permission({ permission: "auth.member.manage", tenant: $p.organization }) {
        RETURN fn::error_result("AUTH_PERMISSION_DENIED", $p.language, { permission: "auth.member.manage" });
    };
    IF array::len($p.roles) > 0 AND !$platform AND !fn::auth_has_permission({ permission: "auth.organization.role.manage", tenant: $p.organization }) {
        RETURN fn::error_result("AUTH_PERMISSION_DENIED", $p.language, { permission: "auth.organization.role.manage" });
    };
    LET $organization = (SELECT state FROM ONLY $p.organization);
    IF $organization == NONE { RETURN fn::error_result("AUTH_ORGANIZATION_NOT_FOUND", $p.language, {}); };
    IF $organization.state != "active" { RETURN fn::error_result("AUTH_ORGANIZATION_INACTIVE", $p.language, { state: $organization.state }); };
    LET $identity = (SELECT state FROM ONLY $p.identity);
    IF $identity == NONE { RETURN fn::error_result("AUTH_IDENTITY_NOT_FOUND", $p.language, {}); };
    IF $identity.state = "deleted" { RETURN fn::error_result("AUTH_IDENTITY_INACTIVE", $p.language, { state: $identity.state }); };
    IF array::len(SELECT VALUE id FROM auth_member_of WHERE in = $p.identity AND out = $p.organization LIMIT 1) > 0 {
        RETURN fn::error_result("AUTH_ALREADY_A_MEMBER", $p.language, {});
    };
    LET $roles = (SELECT id, scope, tenant FROM auth_role WHERE id IN $p.roles);
    IF array::len($roles) != array::len(array::distinct($p.roles)) {
        RETURN fn::error_result("AUTH_ROLE_NOT_FOUND", $p.language, {});
    };
    IF array::any($roles, |$r| $r.scope != "organization" OR ($r.tenant IS NOT NONE AND $r.tenant != $p.organization)) {
        RETURN fn::error_result("AUTH_ROLE_SCOPE_MISMATCH", $p.language, {});
    };
    LET $caller = IF $auth != NONE AND type::is_record($auth, "auth_session") { (SELECT VALUE identity FROM ONLY $auth) } ELSE { NONE };
    LET $joined = fn::auth_membership_create({ identity: $p.identity, organization: $p.organization, roles: $p.roles, by: $caller });
    IF $joined.code IS NOT NONE {
        RETURN fn::error_result($joined.code, $p.language, { table: "auth_member_of" });
    };
    RETURN fn::result_ok({ membership: $joined.membership, roles: $joined.roles });
} COMMENT "Ajoute une identité à une organisation ({ organization, identity, roles }) avec les rôles par défaut et les rôles demandés. Permissions auth.member.manage (+ auth.organization.role.manage pour des rôles) ou auth.organization.manage";

-- ----------------------------------------------------------------------------
-- fn::auth_organization_member_remove
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::auth_organization_member_remove($params: object) {
    LET $report = fn::validation_object_execute($params, {
        fields: {
            organization: { pipeline: [{ rule: "record", options: { expected_table: "auth_organization" } }], required: true },
            identity: { pipeline: [{ rule: "record", options: { expected_table: "auth_identity" } }], required: true },
            language: { pipeline: [{ rule: "language_code", options: { allow_alpha3: false } }], default: "fr" }
        },
        unknown_keys: "reject"
    }, 20);
    IF !$report.valid {
        RETURN fn::error_result("AUTH_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    IF !fn::auth_has_permission({ permission: "auth.organization.manage" }) AND !fn::auth_has_permission({ permission: "auth.member.manage", tenant: $p.organization }) {
        RETURN fn::error_result("AUTH_PERMISSION_DENIED", $p.language, { permission: "auth.member.manage" });
    };
    LET $membership = (SELECT VALUE id FROM ONLY auth_member_of WHERE in = $p.identity AND out = $p.organization LIMIT 1);
    IF $membership IS NONE { RETURN fn::error_result("AUTH_NOT_A_MEMBER", $p.language, {}); };
    IF fn::auth_is_last_admin({ membership: $membership }) {
        RETURN fn::error_result("AUTH_LAST_ADMIN", $p.language, {});
    };
    -- La version des droits de l'identité est incrémentée par l'événement de suppression
    LET $deleted = (DELETE ONLY $membership RETURN BEFORE);
    IF $deleted == NONE { RETURN fn::error_result("AUTH_WRITE_FORBIDDEN", $p.language, { table: "auth_member_of" }); };
    RETURN fn::result_ok({ removed: true, membership: $membership });
} COMMENT "Retire une identité d'une organisation ({ organization, identity }) ; ses rôles d'organisation sont supprimés avec l'adhésion ; refus pour le dernier administrateur. Permission auth.member.manage ou auth.organization.manage";

-- ----------------------------------------------------------------------------
-- fn::auth_organization_member_set_state
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::auth_organization_member_set_state($params: object) {
    LET $report = fn::validation_object_execute($params, {
        fields: {
            organization: { pipeline: [{ rule: "record", options: { expected_table: "auth_organization" } }], required: true },
            identity: { pipeline: [{ rule: "record", options: { expected_table: "auth_identity" } }], required: true },
            state: { pipeline: [{ rule: "enum", options: { allowed: ["active", "suspended"], case_sensitive: true } }], required: true },
            language: { pipeline: [{ rule: "language_code", options: { allow_alpha3: false } }], default: "fr" }
        },
        unknown_keys: "reject"
    }, 20);
    IF !$report.valid {
        RETURN fn::error_result("AUTH_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    IF !fn::auth_has_permission({ permission: "auth.organization.manage" }) AND !fn::auth_has_permission({ permission: "auth.member.manage", tenant: $p.organization }) {
        RETURN fn::error_result("AUTH_PERMISSION_DENIED", $p.language, { permission: "auth.member.manage" });
    };
    LET $membership = (SELECT id, state FROM ONLY auth_member_of WHERE in = $p.identity AND out = $p.organization LIMIT 1);
    IF $membership IS NONE { RETURN fn::error_result("AUTH_NOT_A_MEMBER", $p.language, {}); };
    IF $p.state = "suspended" AND $membership.state = "active" AND fn::auth_is_last_admin({ membership: $membership.id }) {
        RETURN fn::error_result("AUTH_LAST_ADMIN", $p.language, {});
    };
    -- Suspendre incrémente la version des droits de l'identité (événement de la relation)
    LET $updated = (UPDATE ONLY $membership.id SET state = $p.state);
    IF $updated == NONE { RETURN fn::error_result("AUTH_WRITE_FORBIDDEN", $p.language, { table: "auth_member_of" }); };
    RETURN fn::result_ok($updated);
} COMMENT "Suspend ou réactive une adhésion ({ organization, identity, state }) ; suspendre le dernier administrateur est refusé. Permission auth.member.manage ou auth.organization.manage";

-- ----------------------------------------------------------------------------
-- fn::auth_organization_member_list
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::auth_organization_member_list($params: object) {
    LET $report = fn::validation_object_execute($params, {
        fields: {
            organization: { pipeline: [{ rule: "record", options: { expected_table: "auth_organization" } }], required: true },
            limit: { pipeline: [{ rule: "integer", options: { min_value: 1, max_value: 1000 } }], default: 100 },
            start: { pipeline: [{ rule: "integer", options: { min_value: 0 } }], default: 0 },
            language: { pipeline: [{ rule: "language_code", options: { allow_alpha3: false } }], default: "fr" }
        },
        unknown_keys: "reject"
    }, 20);
    IF !$report.valid {
        RETURN fn::error_result("AUTH_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    IF !fn::auth_has_permission({ permission: "auth.organization.manage" }) AND !fn::auth_has_permission({ permission: "auth.member.read", tenant: $p.organization }) {
        RETURN fn::error_result("AUTH_PERMISSION_DENIED", $p.language, { permission: "auth.member.read" });
    };
    -- Départage sur l'identité, unique dans l'organisation, sous son nom renvoyé (identity) :
    -- une clé de tri absente des champs renvoyés peut être ignorée par le moteur
    RETURN fn::result_ok(
        SELECT in AS identity, state, joined_at, ->auth_has_role->auth_role.key AS roles
        FROM auth_member_of WHERE out = $p.organization ORDER BY joined_at, identity LIMIT $p.limit START $p.start
    );
} COMMENT "Liste les membres d'une organisation avec leurs rôles ({ organization, limit, start }), par date d'adhésion puis identité (ordre total). Permission auth.member.read ou auth.organization.manage";

-- ----------------------------------------------------------------------------
-- fn::auth_organization_directory
-- ----------------------------------------------------------------------------
-- Contrat d'annuaire des autres modules (lyxal_contacts : complétion d'une adresse), qui ne lisent
-- jamais une identité. Un parcours des membres de l'organisation, borné par elle.

DEFINE FUNCTION OVERWRITE fn::auth_organization_directory($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        organization: { checks: [|$v: any| fn::validation_record($v, "auth_organization")], required: true },
        search: { checks: [|$v: any| fn::validation_required_string($v, 2, 100)], required: true },
        limit: { checks: [|$v: any| fn::validation_integer($v, 1, 50)], default: 10 },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("AUTH_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    IF !fn::auth_has_permission({ permission: "auth.organization.manage" }) AND !fn::auth_has_permission({ permission: "auth.member.read", tenant: $p.organization }) {
        RETURN fn::error_result("AUTH_PERMISSION_DENIED", $p.language, { permission: "auth.member.read" });
    };
    -- Sans accent ni casse, un tiret devant chaque mot : « elo » commence un mot de « -elodie-martin »
    LET $words = string::split(string::slug($p.search), "-").filter(|$word| $word != "").map(|$word| string::concat("-", $word));
    IF array::is_empty($words) { RETURN fn::result_ok([]); };
    LET $people = (SELECT in AS identity, string::trim(string::concat(in.traits.name.first ?? "", " ", in.traits.name.last ?? "")) AS name, in.traits.email AS email
        FROM auth_member_of WHERE out = $p.organization AND state = "active" AND in.state = "active" AND type::is_string(in.traits.email));
    LET $limit = $p.limit;
    RETURN fn::result_ok(
        SELECT identity, name, email FROM $people WHERE string::concat("-", string::slug(string::concat(name, " ", email))) CONTAINSALL $words
        ORDER BY name COLLATE, email LIMIT $limit
    );
} COMMENT "Cherche des personnes actives d'une organisation par des débuts de mots de leur nom ou de leur adresse électronique, sans accent ni casse ({ organization, search (2 à 100 caractères), limit (1 à 50, 10 par défaut) }) : { identity, name (vide sans nom), email }, par nom. Rien d'autre de ces personnes. Permission auth.member.read ou auth.organization.manage";

DEFINE FUNCTION OVERWRITE fn::auth_member_names($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        organization: { checks: [|$v: any| fn::validation_record($v, "auth_organization")], required: true },
        identities: { checks: [|$v: any| fn::validation_array_of_records($v, "auth_identity", false), |$v: any| fn::validation_array_length($v, 1, 200)], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("AUTH_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    IF !fn::auth_session_valid({}).system { RETURN fn::error_result("AUTH_PERMISSION_DENIED", $p.language, {}); };
    LET $organization = $p.organization;
    RETURN fn::result_ok($p.identities.map(|$identity|
        (SELECT in AS identity, string::trim(string::concat(in.traits.name.first ?? "", " ", in.traits.name.last ?? "")) AS name
            FROM ONLY auth_member_of WHERE in = $identity AND out = $organization AND state = "active" AND in.state = "active" LIMIT 1)
    ).filter(|$one| $one != NONE));
} COMMENT "Noms affichés de membres actifs d'une organisation ({ organization, identities (1 à 200) }) : [{ identity, name (vide sans nom) }], dans l'ordre demandé, rien d'autre d'eux ; une personne inconnue, suspendue ou d'une autre organisation est absente. Session système seulement";

-- ----------------------------------------------------------------------------
-- fn::auth_organization_member_check
-- ----------------------------------------------------------------------------
-- Contrat d'adhésion des autres modules (lyxal_mail : création d'un compte de courrier) : ils ne
-- lisent jamais auth_member_of. Droits vérifiés explicitement, avant la lecture : le résultat ne
-- dépend pas des permissions de la table (la fonction peut être appelée depuis un événement).

DEFINE FUNCTION OVERWRITE fn::auth_organization_member_check($params: object) {
    LET $report = fn::validation_object_execute($params, {
        fields: {
            organization: { pipeline: [{ rule: "record", options: { expected_table: "auth_organization" } }], required: true },
            identity: { pipeline: [{ rule: "record", options: { expected_table: "auth_identity" } }], required: true },
            language: { pipeline: [{ rule: "language_code", options: { allow_alpha3: false } }], default: "fr" }
        },
        unknown_keys: "reject"
    }, 20);
    IF !$report.valid {
        RETURN fn::error_result("AUTH_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    -- Session système, plateforme, lecteur des membres de l'organisation, ou l'identité elle-même
    LET $check = fn::auth_session_valid({});
    LET $own = IF $check.valid AND !$check.system { (SELECT VALUE identity FROM ONLY $auth) = $p.identity } ELSE { false };
    IF !$own AND !fn::auth_has_permission({ permission: "auth.organization.manage" }) AND !fn::auth_has_permission({ permission: "auth.member.read", tenant: $p.organization }) {
        RETURN fn::error_result("AUTH_PERMISSION_DENIED", $p.language, { permission: "auth.member.read" });
    };
    LET $state = (SELECT VALUE state FROM ONLY auth_member_of WHERE in = $p.identity AND out = $p.organization LIMIT 1);
    RETURN fn::result_ok({ member: $state = "active", state: $state });
} COMMENT "Adhésion d'une identité à une organisation ({ organization, identity }) : { member (vrai pour une adhésion active), state (active, suspended ; NONE sans adhésion) }. Droits contrôlés avant la lecture : session système, auth.organization.manage, auth.member.read dans l'organisation, ou l'identité elle-même ; AUTH_PERMISSION_DENIED sinon. Contrat des autres modules, qui ne lisent pas auth_member_of";

-- ----------------------------------------------------------------------------
-- fn::auth_organization_member_roles
-- ----------------------------------------------------------------------------
-- Contrat des rôles d'une adhésion pour les autres modules (lyxal_connect : connexion partagée
-- avec des rôles) : ils ne lisent jamais auth_member_of ni auth_has_role. Mêmes droits que
-- fn::auth_organization_member_check, contrôlés avant la lecture.

DEFINE FUNCTION OVERWRITE fn::auth_organization_member_roles($params: object) {
    -- Appelée à chaque lecture d'un agenda ou d'un carnet partagé : seuls les validateurs nommés sont chargés
    LET $report = fn::validation_fields_execute($params, {
        organization: { checks: [|$v: any| fn::validation_record($v, "auth_organization")], required: true },
        identity: { checks: [|$v: any| fn::validation_record($v, "auth_identity")], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("AUTH_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    -- Session système, plateforme, lecteur des membres de l'organisation, ou l'identité elle-même
    LET $check = fn::auth_session_valid({});
    LET $own = IF $check.valid AND !$check.system { (SELECT VALUE identity FROM ONLY $auth) = $p.identity } ELSE { false };
    IF !$own AND !fn::auth_has_permission({ permission: "auth.organization.manage" }) AND !fn::auth_has_permission({ permission: "auth.member.read", tenant: $p.organization }) {
        RETURN fn::error_result("AUTH_PERMISSION_DENIED", $p.language, { permission: "auth.member.read" });
    };
    LET $membership = (SELECT VALUE id FROM ONLY auth_member_of WHERE in = $p.identity AND out = $p.organization AND state = "active" LIMIT 1);
    IF $membership IS NONE { RETURN fn::result_ok({ member: false, roles: [] }); };
    RETURN fn::result_ok({ member: true, roles: array::sort(array::distinct(SELECT VALUE record::id(out) FROM auth_has_role WHERE in = $membership)) });
} COMMENT "Rôles d'organisation d'une identité ({ organization, identity }) : { member (adhésion active), roles (codes des rôles attribués à l'adhésion active, triés ; [] sans adhésion active) }. Droits contrôlés avant la lecture : session système, auth.organization.manage, auth.member.read dans l'organisation, ou l'identité elle-même ; AUTH_PERMISSION_DENIED sinon. Contrat des autres modules, qui ne lisent ni auth_member_of ni auth_has_role";

-- ----------------------------------------------------------------------------
-- fn::auth_member_addresses, fn::auth_address_members, fn::auth_members_permitted
-- ----------------------------------------------------------------------------
-- Contrat des adresses pour les autres modules (lyxal_calendar : invitations), qui ne lisent jamais
-- auth_address. Une adresse non vérifiée ne désigne personne. Droits contrôlés avant la lecture.

DEFINE FUNCTION OVERWRITE fn::auth_member_addresses($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        organization: { checks: [|$v: any| fn::validation_record($v, "auth_organization")], required: true },
        identity: { checks: [|$v: any| fn::validation_record($v, "auth_identity")], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("AUTH_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    IF !fn::auth_has_permission({ permission: "auth.organization.manage" }) AND !fn::auth_has_permission({ permission: "auth.member.read", tenant: $p.organization }) {
        RETURN fn::error_result("AUTH_PERMISSION_DENIED", $p.language, { permission: "auth.member.read" });
    };
    LET $identity = $p.identity;
    LET $member = (SELECT VALUE id FROM ONLY auth_member_of WHERE in = $identity AND out = $p.organization AND state = "active" AND in.state = "active" LIMIT 1);
    IF $member IS NONE { RETURN fn::result_ok([]); };
    RETURN fn::result_ok(array::sort(array::distinct(SELECT VALUE value FROM auth_address WHERE identity = $identity AND channel = "email" AND usage = "verification" AND verified_at IS NOT NONE)));
} COMMENT "Adresses électroniques vérifiées d'un membre actif d'une organisation ({ organization, identity }), triées ; [] pour toute autre personne. Permission auth.member.read ou auth.organization.manage";

DEFINE FUNCTION OVERWRITE fn::auth_address_members($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        organization: { checks: [|$v: any| fn::validation_record($v, "auth_organization")], required: true },
        addresses: { checks: [|$v: any| fn::validation_array_of_strings($v, false, NONE, NONE), |$v: any| fn::validation_array_length($v, 1, 200)], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("AUTH_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    IF !fn::auth_has_permission({ permission: "auth.organization.manage" }) AND !fn::auth_has_permission({ permission: "auth.member.read", tenant: $p.organization }) {
        RETURN fn::error_result("AUTH_PERMISSION_DENIED", $p.language, { permission: "auth.member.read" });
    };
    LET $organization = $p.organization;
    RETURN fn::result_ok($p.addresses.map(|$given| {
        LET $address = fn::sanitize_lowercase($given);
        LET $identity = (SELECT VALUE identity FROM ONLY auth_address WHERE channel = "email" AND value = $address AND usage = "verification" AND verified_at IS NOT NONE LIMIT 1);
        LET $member = IF $identity IS NONE { NONE } ELSE { (SELECT VALUE id FROM ONLY auth_member_of WHERE in = $identity AND out = $organization AND state = "active" AND in.state = "active" LIMIT 1) };
        RETURN IF $member IS NONE { NONE } ELSE { { address: $given, identity: $identity } };
    }).filter(|$one| $one != NONE));
} COMMENT "Membres actifs d'une organisation à qui sont ces adresses électroniques vérifiées ({ organization, addresses (1 à 200) }) : [{ address (telle que donnée), identity }], sans celles qui ne désignent personne. Permission auth.member.read ou auth.organization.manage";

DEFINE FUNCTION OVERWRITE fn::auth_members_permitted($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        organization: { checks: [|$v: any| fn::validation_record($v, "auth_organization")], required: true },
        permission: { checks: [|$v: any| fn::validation_required_string($v, 1, 128)], required: true },
        identities: { checks: [|$v: any| fn::validation_array_length($v, 0, 200), |$v: any| $v.map(|$one| fn::validation_record($one, "auth_identity"))], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("AUTH_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    IF !fn::auth_has_permission({ permission: "auth.organization.manage" }) AND !fn::auth_has_permission({ permission: "auth.member.read", tenant: $p.organization }) {
        RETURN fn::error_result("AUTH_PERMISSION_DENIED", $p.language, { permission: "auth.member.read" });
    };
    LET $organization = $p.organization;
    LET $permission = type::record("auth_permission", $p.permission);
    -- Rôles qui la donnent, eux-mêmes ou par un rôle inclus (comme fn::auth_identity_permissions)
    LET $granting = array::distinct(array::flatten((SELECT VALUE in FROM auth_role_grants WHERE out = $permission).map(|$role| array::flatten([$role, $role.{..8+collect}(<-auth_role_includes<-auth_role)]))));
    RETURN fn::result_ok($p.identities.filter(|$identity| {
        LET $member = (SELECT VALUE id FROM ONLY auth_member_of WHERE in = $identity AND out = $organization AND state = "active" AND in.state = "active" LIMIT 1);
        RETURN $member IS NOT NONE AND array::concat((SELECT VALUE out FROM auth_has_role WHERE in = $member), (SELECT VALUE out FROM auth_has_role WHERE in = $identity)) CONTAINSANY $granting;
    }));
} COMMENT "Parmi des identités, membres actifs d'une organisation qui y ont une permission, par leurs rôles, rôles inclus et rôles d'installation compris ({ organization, permission, identities (200 au plus) }) : [identité]. Permission auth.member.read ou auth.organization.manage";

-- ----------------------------------------------------------------------------
-- fn::auth_is_last_admin : l'adhésion est-elle la dernière adhésion active administratrice ?
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::auth_is_last_admin($params: object) -> bool {
    IF !type::is_record($params.membership, "auth_member_of") { RETURN false; };
    LET $admin = (SELECT VALUE id FROM ONLY auth_role WHERE scope_key = "installation" AND key = "organization_admin" LIMIT 1);
    IF $admin IS NONE { RETURN false; };
    LET $organization = (SELECT VALUE out FROM ONLY $params.membership);
    IF $params.membership NOTINSIDE (SELECT VALUE in FROM auth_has_role WHERE out = $admin) { RETURN false; };
    LET $admins = (SELECT VALUE in FROM auth_has_role WHERE out = $admin AND record::tb(in) = "auth_member_of" AND in.out = $organization AND in.state = "active");
    RETURN array::len($admins) <= 1;
} COMMENT "Vrai si l'adhésion ({ membership }) est la dernière adhésion active portant le rôle organization_admin de son organisation";

-- ----------------------------------------------------------------------------
-- fn::auth_membership_create : adhésion et rôles (par défaut + demandés), sans contrôle d'accès
-- propre ; les permissions des tables s'appliquent. Utilisée par l'ajout de membre, la création
-- d'une identité dans une organisation et l'acceptation d'une invitation.
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::auth_membership_create($params: object) -> object {
    LET $from = $params.identity;
    LET $to = $params.organization;
    LET $membership = (RELATE ONLY $from->auth_member_of->$to CONTENT { invited_by: $params.by });
    IF $membership == NONE { RETURN { membership: NONE, roles: [], code: "AUTH_WRITE_FORBIDDEN" }; };
    LET $mid = $membership.id;
    LET $defaults = (SELECT VALUE id FROM auth_role WHERE scope = "organization" AND is_default = true AND (tenant IS NONE OR tenant = $to));
    FOR $role IN array::distinct(array::concat($defaults, $params.roles ?? [])) {
        LET $granted = (RELATE ONLY $mid->auth_has_role->$role CONTENT { granted_by: $params.by });
        IF $granted == NONE { THROW "AUTH_WRITE_FORBIDDEN"; };
    };
    RETURN { membership: $mid, roles: (SELECT VALUE out FROM auth_has_role WHERE in = $mid), code: NONE };
} COMMENT "Crée l'adhésion d'une identité ({ identity, organization, roles, by }) avec les rôles par défaut et les rôles demandés ; { membership, roles, code } (permissions des tables appliquées)";
