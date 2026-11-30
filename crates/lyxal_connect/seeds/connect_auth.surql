-- ============================================================================
-- SEEDS : permissions lyxal_auth des connecteurs
-- MODULE : lyxal_connect
-- ============================================================================
-- Rejouable et non destructif : permissions et attributions créées seulement si elles n'existent
-- pas. organization_admin reçoit les permissions d'organisation ; organization_member la lecture
-- du catalogue ; platform_admin connect.installation.manage. connect.definition.publish et
-- connect.worker ne sont attribuées à aucun rôle (décisions L17, L28) : l'administrateur de
-- l'installation donne connect.definition.publish nommément à qui écrit les connecteurs.

IF !record::exists(auth_permission:⟨connect.catalog.read⟩) THEN (
    CREATE auth_permission:⟨connect.catalog.read⟩ CONTENT { code: "connect.catalog.read", module: "lyxal_connect", scope: "organization", description: { fr: "Voir les connecteurs permis à son organisation", en: "See the connectors allowed to one's organization" } }
) END;

IF array::len(SELECT VALUE id FROM auth_role_grants WHERE in = auth_role:organization_member AND out = auth_permission:⟨connect.catalog.read⟩) = 0 THEN (
    RELATE auth_role:organization_member->auth_role_grants->auth_permission:⟨connect.catalog.read⟩
) END;

IF array::len(SELECT VALUE id FROM auth_role_grants WHERE in = auth_role:organization_admin AND out = auth_permission:⟨connect.catalog.read⟩) = 0 THEN (
    RELATE auth_role:organization_admin->auth_role_grants->auth_permission:⟨connect.catalog.read⟩
) END;

IF !record::exists(auth_permission:⟨connect.connection.read⟩) THEN (
    CREATE auth_permission:⟨connect.connection.read⟩ CONTENT { code: "connect.connection.read", module: "lyxal_connect", scope: "organization", description: { fr: "Voir les connexions visibles de son organisation, sans secret", en: "See the visible connections of one's organization, without secrets" } }
) END;

IF array::len(SELECT VALUE id FROM auth_role_grants WHERE in = auth_role:organization_admin AND out = auth_permission:⟨connect.connection.read⟩) = 0 THEN (
    RELATE auth_role:organization_admin->auth_role_grants->auth_permission:⟨connect.connection.read⟩
) END;

IF !record::exists(auth_permission:⟨connect.connection.create⟩) THEN (
    CREATE auth_permission:⟨connect.connection.create⟩ CONTENT { code: "connect.connection.create", module: "lyxal_connect", scope: "organization", description: { fr: "Créer une connexion à un compte extérieur (la sienne)", en: "Create a connection to an external account (one's own)" } }
) END;

IF array::len(SELECT VALUE id FROM auth_role_grants WHERE in = auth_role:organization_admin AND out = auth_permission:⟨connect.connection.create⟩) = 0 THEN (
    RELATE auth_role:organization_admin->auth_role_grants->auth_permission:⟨connect.connection.create⟩
) END;

IF !record::exists(auth_permission:⟨connect.connection.use⟩) THEN (
    CREATE auth_permission:⟨connect.connection.use⟩ CONTENT { code: "connect.connection.use", module: "lyxal_connect", scope: "organization", description: { fr: "Faire exécuter une opération avec une connexion visible", en: "Run an operation with a visible connection" } }
) END;

IF array::len(SELECT VALUE id FROM auth_role_grants WHERE in = auth_role:organization_admin AND out = auth_permission:⟨connect.connection.use⟩) = 0 THEN (
    RELATE auth_role:organization_admin->auth_role_grants->auth_permission:⟨connect.connection.use⟩
) END;

IF !record::exists(auth_permission:⟨connect.connection.manage⟩) THEN (
    CREATE auth_permission:⟨connect.connection.manage⟩ CONTENT { code: "connect.connection.manage", module: "lyxal_connect", scope: "organization", description: { fr: "Voir, réautoriser, partager, révoquer et supprimer toutes les connexions de son organisation", en: "See, reauthorize, share, revoke and delete all connections of one's organization" } }
) END;

IF array::len(SELECT VALUE id FROM auth_role_grants WHERE in = auth_role:organization_admin AND out = auth_permission:⟨connect.connection.manage⟩) = 0 THEN (
    RELATE auth_role:organization_admin->auth_role_grants->auth_permission:⟨connect.connection.manage⟩
) END;

IF !record::exists(auth_permission:⟨connect.app.manage⟩) THEN (
    CREATE auth_permission:⟨connect.app.manage⟩ CONTENT { code: "connect.app.manage", module: "lyxal_connect", scope: "organization", description: { fr: "Gérer les applications OAuth propres à son organisation", en: "Manage the organization's own OAuth applications" } }
) END;

IF array::len(SELECT VALUE id FROM auth_role_grants WHERE in = auth_role:organization_admin AND out = auth_permission:⟨connect.app.manage⟩) = 0 THEN (
    RELATE auth_role:organization_admin->auth_role_grants->auth_permission:⟨connect.app.manage⟩
) END;

IF !record::exists(auth_permission:⟨connect.webhook.manage⟩) THEN (
    CREATE auth_permission:⟨connect.webhook.manage⟩ CONTENT { code: "connect.webhook.manage", module: "lyxal_connect", scope: "organization", description: { fr: "Gérer les points d'arrivée des webhooks et la boîte d'arrivée", en: "Manage webhook endpoints and the inbox" } }
) END;

IF array::len(SELECT VALUE id FROM auth_role_grants WHERE in = auth_role:organization_admin AND out = auth_permission:⟨connect.webhook.manage⟩) = 0 THEN (
    RELATE auth_role:organization_admin->auth_role_grants->auth_permission:⟨connect.webhook.manage⟩
) END;

IF !record::exists(auth_permission:⟨connect.audit.read⟩) THEN (
    CREATE auth_permission:⟨connect.audit.read⟩ CONTENT { code: "connect.audit.read", module: "lyxal_connect", scope: "organization", description: { fr: "Lire le journal des connecteurs de son organisation", en: "Read the organization's connector log" } }
) END;

IF array::len(SELECT VALUE id FROM auth_role_grants WHERE in = auth_role:organization_admin AND out = auth_permission:⟨connect.audit.read⟩) = 0 THEN (
    RELATE auth_role:organization_admin->auth_role_grants->auth_permission:⟨connect.audit.read⟩
) END;

IF !record::exists(auth_permission:⟨connect.settings.manage⟩) THEN (
    CREATE auth_permission:⟨connect.settings.manage⟩ CONTENT { code: "connect.settings.manage", module: "lyxal_connect", scope: "organization", description: { fr: "Gérer les réglages des connecteurs de son organisation", en: "Manage the organization's connector settings" } }
) END;

IF array::len(SELECT VALUE id FROM auth_role_grants WHERE in = auth_role:organization_admin AND out = auth_permission:⟨connect.settings.manage⟩) = 0 THEN (
    RELATE auth_role:organization_admin->auth_role_grants->auth_permission:⟨connect.settings.manage⟩
) END;

IF !record::exists(auth_permission:⟨connect.installation.manage⟩) THEN (
    CREATE auth_permission:⟨connect.installation.manage⟩ CONTENT { code: "connect.installation.manage", module: "lyxal_connect", scope: "installation", description: { fr: "Gérer les applications OAuth, les connecteurs permis et les réglages de l'installation ; lire le texte des versions publiées", en: "Manage installation OAuth applications, allowed connectors and settings; read published version texts" } }
) END;

IF array::len(SELECT VALUE id FROM auth_role_grants WHERE in = auth_role:platform_admin AND out = auth_permission:⟨connect.installation.manage⟩) = 0 THEN (
    RELATE auth_role:platform_admin->auth_role_grants->auth_permission:⟨connect.installation.manage⟩
) END;

IF !record::exists(auth_permission:⟨connect.definition.publish⟩) THEN (
    CREATE auth_permission:⟨connect.definition.publish⟩ CONTENT { code: "connect.definition.publish", module: "lyxal_connect", scope: "installation", description: { fr: "Publier ou remplacer un connecteur à chaud (avec l'assurance la plus haute et récente)", en: "Publish or replace a connector at runtime (with the highest, recent assurance)" } }
) END;

IF !record::exists(auth_permission:⟨connect.worker⟩) THEN (
    CREATE auth_permission:⟨connect.worker⟩ CONTENT { code: "connect.worker", module: "lyxal_connect", scope: "installation", description: { fr: "Compte de service des connecteurs : renouvellement, abonnements, purge", en: "Connector service account: renewal, subscriptions, purge" } }
) END;
