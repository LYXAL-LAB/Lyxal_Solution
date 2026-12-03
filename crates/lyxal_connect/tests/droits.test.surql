-- lyxal-test: assertions
-- Droits et réglages : permissions et rôles créés par le seed, rejeu des seeds, fn::connect_can
-- par action et par portée, appelant, rôles et visibilité, aides internes, réglages effectifs,
-- réglages de l'installation et de l'organisation, écriture refusée par la table, journal chaîné.
--
-- identité admin: { "id": "auth_session:admin", "pv": 1, "permissions": ["connect.catalog.read", "connect.connection.read", "connect.connection.create", "connect.connection.use", "connect.connection.manage", "connect.app.manage", "connect.webhook.manage", "connect.audit.read", "connect.settings.manage"] }
-- identité membre: { "id": "auth_session:membre", "pv": 1, "permissions": ["connect.catalog.read", "connect.connection.read", "connect.connection.use"] }
-- identité autre: { "id": "auth_session:autre", "pv": 1, "permissions": ["connect.catalog.read", "connect.settings.manage", "connect.audit.read"] }
-- identité plateforme: { "id": "auth_session:plateforme", "pv": 1, "permissions": ["connect.installation.manage"] }
-- identité robot: { "id": "auth_session:robot", "pv": 1, "permissions": ["connect.worker"] }

-- préparation: organisations, identités, adhésions et rôles, sessions
{
    CREATE auth_organization:alpha CONTENT { slug: "alpha", name: "Alpha BTP" };
    CREATE auth_organization:beta CONTENT { slug: "beta", name: "Beta Bois" };
    FOR $n IN ["admin", "membre"] {
        CREATE type::record("auth_identity", $n) CONTENT { schema: auth_identity_schema:default_v1, traits: { email: $n + "@lyxal.test" } };
        RELATE (type::record("auth_identity", $n))->auth_member_of->auth_organization:alpha;
        CREATE type::record("auth_session", $n) CONTENT { identity: type::record("auth_identity", $n), organization: auth_organization:alpha, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d };
    };
    CREATE auth_identity:autre CONTENT { schema: auth_identity_schema:default_v1, traits: { email: "autre@lyxal.test" } };
    RELATE auth_identity:autre->auth_member_of->auth_organization:beta;
    CREATE auth_session:autre CONTENT { identity: auth_identity:autre, organization: auth_organization:beta, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d };
    FOR $n IN ["plateforme", "robot"] {
        CREATE type::record("auth_identity", $n) CONTENT { schema: auth_identity_schema:default_v1, traits: { email: $n + "@lyxal.test" } };
        CREATE type::record("auth_session", $n) CONTENT { identity: type::record("auth_identity", $n), idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d };
    };
    -- Rôle du membre dans alpha (visibilité par rôles)
    RELATE (SELECT VALUE id FROM ONLY auth_member_of WHERE in = auth_identity:membre LIMIT 1)->auth_has_role->auth_role:organization_member;
};

-- test: permissions créées par le seed ; organization_admin, organization_member et platform_admin ; publish et worker à aucun rôle
RETURN (SELECT VALUE code FROM auth_permission WHERE module = "lyxal_connect" ORDER BY code) == ["connect.app.manage", "connect.audit.read", "connect.catalog.read", "connect.connection.create", "connect.connection.manage", "connect.connection.read", "connect.connection.use", "connect.definition.publish", "connect.installation.manage", "connect.settings.manage", "connect.webhook.manage", "connect.worker"]
    AND array::sort((SELECT VALUE ->auth_role_grants->auth_permission.code FROM ONLY auth_role:organization_admin).filter(|$c| string::starts_with($c, "connect."))) == ["connect.app.manage", "connect.audit.read", "connect.catalog.read", "connect.connection.create", "connect.connection.manage", "connect.connection.read", "connect.connection.use", "connect.settings.manage", "connect.webhook.manage"]
    AND (SELECT VALUE ->auth_role_grants->auth_permission.code FROM ONLY auth_role:organization_member).filter(|$c| string::starts_with($c, "connect.")) == ["connect.catalog.read"]
    AND (SELECT VALUE ->auth_role_grants->auth_permission.code FROM ONLY auth_role:platform_admin).filter(|$c| string::starts_with($c, "connect.")) == ["connect.installation.manage"]
    AND count(SELECT id FROM auth_role_grants WHERE out IN [auth_permission:⟨connect.worker⟩, auth_permission:⟨connect.definition.publish⟩]) == 0;

-- test: rejeu des seeds sans doublon ni erreur
{
    IF !record::exists(auth_permission:⟨connect.worker⟩) THEN (
        CREATE auth_permission:⟨connect.worker⟩ CONTENT { code: "connect.worker", module: "lyxal_connect", scope: "installation", description: { fr: "x", en: "x" } }
    ) END;
    IF array::len(SELECT VALUE id FROM auth_role_grants WHERE in = auth_role:platform_admin AND out = auth_permission:⟨connect.installation.manage⟩) = 0 THEN (
        RELATE auth_role:platform_admin->auth_role_grants->auth_permission:⟨connect.installation.manage⟩
    ) END;
    IF !record::exists(error_definition:CONNECT_PERMISSION_DENIED) THEN (
        CREATE error_definition:CONNECT_PERMISSION_DENIED CONTENT { code: "CONNECT_PERMISSION_DENIED" }
    ) END;
    RETURN count(SELECT id FROM auth_permission WHERE module = "lyxal_connect") = 12
        AND count(SELECT id FROM auth_role_grants WHERE out = auth_permission:⟨connect.installation.manage⟩) = 1
        AND (SELECT VALUE translations.en.label FROM ONLY error_definition:CONNECT_PERMISSION_DENIED) = "Permission denied"
        AND (SELECT VALUE text FROM ONLY i18n_translation:["connect.category.payment", "en", "installation"]) = "Payment";
};

-- test: session système : tout ; appelant système ; aides internes
RETURN ["installation", "publish", "worker", "catalog_read", "connection_manage", "settings", "audit"].all(|$a| fn::connect_can({ action: $a, tenant: auth_organization:alpha }) AND fn::connect_can({ action: $a }))
    AND fn::connect_caller().system AND fn::connect_caller().actor = "system"
    AND fn::connect_tenant_text(NONE) IS NONE AND fn::connect_tenant_text(auth_organization:alpha) = "auth_organization:alpha"
    AND fn::connect_language({ language: "en" }) = "en" AND fn::connect_language({ language: "zz-zz-zz" }) IS NONE AND fn::connect_language("x") IS NONE
    AND fn::connect_invalid({ language: "en" }, { tenant: ["CORE_VALIDATION_TYPE"] }).error.code = "CONNECT_INVALID_PARAMETERS"
    AND fn::connect_invalid({}, NONE).error.details.fields == {}
    AND fn::connect_clean({ a: NONE, b: [auth_organization:alpha, NONE], c: { d: 1 } }) == { a: NULL, b: ["auth_organization:alpha", NULL], c: { d: 1 } }
    AND string::starts_with(fn::connect_new_key(), "k") AND string::len(fn::connect_new_key()) = 33 AND fn::connect_new_key() != fn::connect_new_key();

-- test: frontière des modules : aucune fonction de lyxal_connect ne lit les tables ni la session de lyxal_auth (contrats publics fn::auth_* seulement)
RETURN array::len(array::filter(object::entries((INFO FOR DB).functions), |$f| string::starts_with($f[0], "connect_")
    AND (string::contains($f[1], "auth_member_of") OR string::contains($f[1], "auth_has_role") OR string::matches($f[1], "\\$auth\\b")))) = 0
    AND array::len(array::filter(object::keys((INFO FOR DB).functions), |$n| string::starts_with($n, "connect_"))) > 50;

-- test: gardes des tables : champs changés ; écritures directes permises (session système comme appelant)
RETURN fn::connect_changed_fields({ a: 1, b: [1], updated_at: 1 }, { a: 1, b: [2], c: 3, updated_at: 2 }) == ["b", "c"]
    AND fn::connect_changed_fields(NONE, { a: 1 }) == ["a"]
    AND fn::connect_connection_write_allowed(NONE, { id: connect_connection:k1, created_by: "system", secret_path: "connect/connections/k1/credentials", scopes: [], state: "pending", refresh_attempts: 0, refresh_exhausted: false, claim_generation: 0 })
    AND !fn::connect_connection_write_allowed(NONE, { id: connect_connection:k1, created_by: "system", secret_path: "connect/connections/k2/credentials", scopes: [], state: "pending", refresh_attempts: 0, refresh_exhausted: false, claim_generation: 0 })
    AND !fn::connect_connection_write_allowed(NONE, { id: connect_connection:k1, created_by: "system", secret_path: "connect/connections/k1/credentials", scopes: [], state: "pending", refresh_attempts: 0, refresh_exhausted: false, claim_generation: 0, app_dedicated: true })
    AND fn::connect_connection_write_allowed({ state: "active", label: "A" }, { state: "active", label: "B" })
    AND fn::connect_connection_write_allowed({ state: "active", claim_node: "w1" }, { state: "revoked", revoked_at: time::now() })
    AND !fn::connect_connection_write_allowed({ state: "revoked" }, { state: "active" })
    AND !fn::connect_connection_write_allowed({ state: "active", scopes: [] }, { state: "active", scopes: ["x"] })
    AND fn::connect_connection_write_allowed({ state: "deleted", app: connect_app:a }, { state: "deleted" })
    AND fn::connect_webhook_write_allowed({ state: "active" }, { state: "deleted" })
    AND !fn::connect_webhook_write_allowed({ state: "deleted" }, { state: "active" })
    AND !fn::connect_webhook_write_allowed({ state: "active" }, { state: "active", expires_at: time::now() })
    AND fn::connect_inbox_write_allowed({ state: "received" }, { state: "dispatched", acknowledged_at: time::now() })
    AND !fn::connect_inbox_write_allowed({ state: "dispatched", acknowledged_at: time::now() }, { state: "received" })
    AND fn::connect_app_write_allowed({ id: connect_app:k1, connector: "test_echo", created_by: "system", secret_path: "connect/apps/k1/client_secret", dedicated: false })
    AND !fn::connect_app_write_allowed({ id: connect_app:k1, connector: "test_echo", created_by: "system", secret_path: "connect/apps/k2/client_secret", dedicated: false })
    AND !fn::connect_app_write_allowed({ id: connect_app:k1, connector: "test_echo", created_by: "system", secret_path: "connect/apps/k1/client_secret", dedicated: true })
    AND !fn::connect_user_chosen(NONE) AND !fn::connect_user_chosen("absent")
    AND !fn::connect_publication_write_allowed({ origin: "release", actor: "system", expires_at: time::now() });

-- test: administrateur : permissions de son organisation, rien ailleurs ni à l'installation
-- en tant que: admin
RETURN ["catalog_read", "connection_read", "connection_create", "connection_use", "connection_manage", "app_manage", "webhook_manage", "audit", "settings"].all(|$a| fn::connect_can({ action: $a, tenant: auth_organization:alpha }))
    AND !["catalog_read", "connection_read", "settings"].any(|$a| fn::connect_can({ action: $a, tenant: auth_organization:beta }))
    AND !["installation", "publish", "worker", "settings", "app_manage", "audit", "webhook_manage", "connection_read"].any(|$a| fn::connect_can({ action: $a }))
    AND fn::connect_can({ action: "catalog_read" })
    AND !fn::connect_can({ action: "inconnue", tenant: auth_organization:alpha }) AND !fn::connect_can({ action: 3 })
    AND fn::connect_caller().identity = auth_identity:admin AND fn::connect_caller().actor = "auth_identity:admin"
    AND fn::connect_caller().organization = auth_organization:alpha;

-- test: plateforme : l'installation ; compte de service du worker
-- en tant que: plateforme
RETURN ["installation", "settings", "app_manage", "audit", "webhook_manage"].all(|$a| fn::connect_can({ action: $a }))
    AND !fn::connect_can({ action: "catalog_read" }) AND !fn::connect_can({ action: "publish" }) AND !fn::connect_can({ action: "worker" });

-- test: compte de service connect.worker
-- en tant que: robot
RETURN fn::connect_can({ action: "worker" }) AND !fn::connect_can({ action: "installation" });

-- test: rôles et visibilité : propriétaire, organisation, rôles
RETURN fn::connect_roles(auth_identity:membre, auth_organization:alpha) == ["organization_member"]
    AND fn::connect_roles(auth_identity:admin, auth_organization:alpha) == []
    AND fn::connect_roles(auth_identity:membre, auth_organization:beta) == [] AND fn::connect_roles(NONE, NONE) == []
    AND fn::connect_visible({ owner: auth_identity:admin, visibility: "private", roles: [], tenant: auth_organization:alpha, identity: auth_identity:admin })
    AND !fn::connect_visible({ owner: auth_identity:admin, visibility: "private", roles: [], tenant: auth_organization:alpha, identity: auth_identity:membre })
    AND fn::connect_visible({ owner: auth_identity:admin, visibility: "organization", roles: [], tenant: auth_organization:alpha, identity: auth_identity:membre })
    AND fn::connect_visible({ owner: auth_identity:admin, visibility: "roles", roles: ["organization_member"], tenant: auth_organization:alpha, identity: auth_identity:membre })
    AND !fn::connect_visible({ owner: auth_identity:admin, visibility: "roles", roles: ["comptable"], tenant: auth_organization:alpha, identity: auth_identity:membre })
    AND !fn::connect_visible({ owner: auth_identity:admin, visibility: "organization", roles: [], tenant: auth_organization:alpha });

-- test: visibilité lue pour l'appelant lui-même
-- en tant que: membre
RETURN fn::connect_visible({ owner: auth_identity:admin, visibility: "roles", roles: ["organization_member"], tenant: auth_organization:alpha })
    AND !fn::connect_visible({ owner: auth_identity:admin, visibility: "private", roles: [], tenant: auth_organization:alpha });

-- test: réglages effectifs par défaut ; règle d'hôtes ; connecteur permis
RETURN fn::connect_settings_effective({}) == {
        allowed_connectors: NONE, disabled_connectors: [], http_allowed_hosts: { exact: [], suffixes: [] }, http_denied_hosts: { exact: [], suffixes: [] },
        webhook_max_bytes: 262144, inbox_retention_days: 7, refresh_margin_seconds: 300, refresh_failure_days: 4, connection_creation: "members", usage_retention_days: 400
    }
    AND fn::validation_object_execute({ h: { exact: ["api.example.com"] } }, { fields: { h: fn::connect_hosts_rule() }, unknown_keys: "reject" }, 20).value.h == { exact: ["api.example.com"], suffixes: [] }
    AND !fn::validation_object_execute({ h: { exact: ["exa mple"] } }, { fields: { h: fn::connect_hosts_rule() }, unknown_keys: "reject" }, 20).valid
    AND fn::connect_enabled({ allowed_connectors: NONE, disabled_connectors: [] }, "slack")
    AND !fn::connect_enabled({ allowed_connectors: ["google"], disabled_connectors: [] }, "slack")
    AND !fn::connect_enabled({ allowed_connectors: NONE, disabled_connectors: ["slack"] }, "slack");

-- test: désactivation et réactivation par la fonction interne ; publication d'un événement du module
{
    LET $off = fn::connect_definition_toggle({ connector: "slack" }, false);
    LET $state = fn::connect_settings_effective({}).disabled_connectors;
    LET $on = fn::connect_definition_toggle({ connector: "slack" }, true);
    LET $emitted = fn::connect_emit("connect.essai.emis", NONE, { n: 1 });
    RETURN $off.data == { connector: "slack", enabled: false } AND $state == ["slack"] AND $on.data.enabled
        AND fn::connect_definition_toggle({ connector: "Slack!" }, true).error.code = "CONNECT_INVALID_PARAMETERS"
        AND $emitted AND (SELECT VALUE payload FROM event_outbox WHERE event_type = "connect.essai.emis") == [{ n: 1 }];
};

-- test: réglages de l'installation par la plateforme
-- en tant que: plateforme
{
    LET $saved = fn::connect_settings_set({ allowed_connectors: ["slack", "google"], http_allowed_hosts: { exact: ["api.exemple.fr"], suffixes: ["partenaire.fr"] }, refresh_margin_seconds: 600, webhook_max_bytes: 524288 });
    LET $read = fn::connect_settings_get({});
    RETURN $saved.ok AND $saved.data.effective.allowed_connectors == ["slack", "google"] AND $saved.data.effective.refresh_margin_seconds = 600
        AND $read.data.own.webhook_max_bytes = 524288 AND $read.data.effective.http_allowed_hosts.suffixes == ["partenaire.fr"];
};

-- test: réglages de l'organisation : refus des réglages propres à l'installation, ajout aux refus
-- en tant que: admin
{
    LET $refused = fn::connect_settings_set({ tenant: "auth_organization:alpha", allowed_connectors: ["slack"], refresh_margin_seconds: 60 });
    LET $saved = fn::connect_settings_set({ tenant: "auth_organization:alpha", http_denied_hosts: { exact: ["interdit.fr"] }, inbox_retention_days: 3, connection_creation: "admins" });
    LET $effective = fn::connect_settings_effective({ tenant: auth_organization:alpha });
    RETURN $refused.error.code = "CONNECT_INVALID_PARAMETERS" AND $refused.error.details.fields.allowed_connectors == ["CONNECT_INSTALLATION_ONLY"]
        AND $saved.ok AND $effective.inbox_retention_days = 3 AND $effective.connection_creation = "admins" AND $effective.webhook_max_bytes = 524288
        AND $effective.http_denied_hosts.exact == ["interdit.fr"] AND $effective.allowed_connectors == ["slack", "google"]
        AND fn::connect_settings_get({ tenant: "auth_organization:alpha" }).data.own.inbox_retention_days = 3
        AND fn::connect_settings_set({ inbox_retention_days: 2 }).error.code = "CONNECT_PERMISSION_DENIED"
        AND fn::connect_settings_set({ tenant: "auth_organization:alpha", inbox_retention_days: 90 }).error.code = "CONNECT_INVALID_PARAMETERS";
};

-- test: réglages lus par un membre (catalogue), modification refusée ; autre organisation fermée
-- en tant que: membre
RETURN fn::connect_settings_get({ tenant: "auth_organization:alpha" }).ok
    AND fn::connect_settings_set({ tenant: "auth_organization:alpha", inbox_retention_days: 2 }).error.code = "CONNECT_PERMISSION_DENIED"
    AND fn::connect_settings_get({ tenant: "auth_organization:beta" }).error.code = "CONNECT_PERMISSION_DENIED"
    AND fn::connect_settings_get({}).error.code = "CONNECT_PERMISSION_DENIED";

-- test: journal de l'organisation : entrée chaînée écrite par la session système, lue et vérifiée
{
    LET $first = fn::connect_audit_write({ tenant: auth_organization:alpha, action: "essai.un", target: "x", details: { n: 1 } });
    LET $second = fn::connect_audit_write({ tenant: auth_organization:alpha, action: "essai.deux", outcome: "failure", actor: "auth_identity:admin" });
    LET $list = fn::connect_audit_list({ tenant: "auth_organization:alpha" });
    LET $verify = fn::connect_audit_verify({ tenant: "auth_organization:alpha" });
    RETURN $first.seq + 1 = $second.seq AND $second.actor = "auth_identity:admin" AND $first.actor = "system"
        AND $list.ok AND $list.data.items[0].event.action = "essai.deux" AND $list.data.total = 2
        AND fn::connect_audit_list({ tenant: "auth_organization:alpha", action: "essai.un" }).data.total = 1
        AND $verify.data.valid AND $verify.data.checked = 2 AND $verify.data.head_matches
        AND fn::connect_audit_verify({ tenant: "auth_organization:alpha", from_seq: 2 }).data.valid;
};

-- test: journal lu par l'administrateur de l'organisation, fermé à une autre organisation
-- en tant que: admin
RETURN fn::connect_audit_list({ tenant: "auth_organization:alpha" }).data.total = 2
    AND fn::connect_audit_list({}).error.code = "CONNECT_PERMISSION_DENIED"
    AND fn::connect_audit_verify({ tenant: "auth_organization:beta" }).error.code = "CONNECT_PERMISSION_DENIED"
    AND fn::connect_audit_list({ tenant: "auth_organization:alpha", limit: 0 }).error.code = "CONNECT_INVALID_PARAMETERS";

-- test: entrée retirée par une session système : chaîne rompue
{
    DELETE connect_audit WHERE scope_key = "alpha" AND seq = 1;
    LET $verify = fn::connect_audit_verify({ tenant: "auth_organization:alpha" });
    RETURN !$verify.data.valid AND $verify.data.broken_at = 2;
};

-- test: une autre organisation ne lit pas le journal d'alpha
-- en tant que: autre
RETURN array::len(SELECT * FROM connect_audit) = 0 AND fn::connect_audit_list({ tenant: "auth_organization:beta" }).data.total = 0;

-- préparation: écriture des réglages refusée par la table
{
    DEFINE TABLE OVERWRITE connect_settings TYPE NORMAL SCHEMAFULL PERMISSIONS FOR select FULL FOR create, update, delete NONE;
};

-- test: réglages : écriture refusée par la table, erreur explicite
-- en tant que: admin
RETURN fn::connect_settings_set({ tenant: "auth_organization:alpha", inbox_retention_days: 5 }).error.code == "CONNECT_WRITE_FORBIDDEN"
    AND fn::connect_definition_disable({ tenant: "auth_organization:alpha", connector: "slack" }).error.code == "CONNECT_WRITE_FORBIDDEN";
