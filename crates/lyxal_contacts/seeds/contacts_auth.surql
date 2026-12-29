-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- SEEDS  : permissions lyxal_auth des carnets, clé « fichiers »
-- MODULE : lyxal_contacts
-- ============================================================================
-- Rejouable et non destructif. contacts.access est utilisable par un mot de passe d'application
-- (CardDAV). contacts.worker n'est donnée à aucun rôle : elle est réservée au compte de service.

IF !record::exists(auth_permission:⟨contacts.access⟩) THEN (
    CREATE auth_permission:⟨contacts.access⟩ CONTENT { code: "contacts.access", module: "lyxal_contacts", scope: "organization", app_password: true, description: { fr: "Utiliser ses propres carnets : fiches et groupes", en: "Use one's own books: cards and groups" } }
) END;

IF array::len(SELECT VALUE id FROM auth_role_grants WHERE in = auth_role:organization_member AND out = auth_permission:⟨contacts.access⟩) = 0 THEN (
    RELATE auth_role:organization_member->auth_role_grants->auth_permission:⟨contacts.access⟩
) END;

IF array::len(SELECT VALUE id FROM auth_role_grants WHERE in = auth_role:organization_admin AND out = auth_permission:⟨contacts.access⟩) = 0 THEN (
    RELATE auth_role:organization_admin->auth_role_grants->auth_permission:⟨contacts.access⟩
) END;

IF !record::exists(auth_permission:⟨contacts.manage⟩) THEN (
    CREATE auth_permission:⟨contacts.manage⟩ CONTENT { code: "contacts.manage", module: "lyxal_contacts", scope: "organization", description: { fr: "Gérer les limites des carnets de son organisation et reprendre ceux d'une personne partie, jamais lire un contenu", en: "Manage one's organization book limits and take over the books of a departed person, never read their content" } }
) END;

IF array::len(SELECT VALUE id FROM auth_role_grants WHERE in = auth_role:organization_admin AND out = auth_permission:⟨contacts.manage⟩) = 0 THEN (
    RELATE auth_role:organization_admin->auth_role_grants->auth_permission:⟨contacts.manage⟩
) END;

IF !record::exists(auth_permission:⟨contacts.installation.manage⟩) THEN (
    CREATE auth_permission:⟨contacts.installation.manage⟩ CONTENT { code: "contacts.installation.manage", module: "lyxal_contacts", scope: "installation", description: { fr: "Gérer les limites des carnets de l'installation", en: "Manage the installation book limits" } }
) END;

IF array::len(SELECT VALUE id FROM auth_role_grants WHERE in = auth_role:platform_admin AND out = auth_permission:⟨contacts.installation.manage⟩) = 0 THEN (
    RELATE auth_role:platform_admin->auth_role_grants->auth_permission:⟨contacts.installation.manage⟩
) END;

IF !record::exists(auth_permission:⟨contacts.worker⟩) THEN (
    CREATE auth_permission:⟨contacts.worker⟩ CONTENT { code: "contacts.worker", module: "lyxal_contacts", scope: "installation", description: { fr: "Compte de service des carnets : maintenance", en: "Address book service account: maintenance" } }
) END;

-- Textes des contacts scellés par la clé « fichiers » : une clé retirée attend ce module
LET $declared = fn::secrets_key_user_declare({ module: "lyxal_contacts" });
IF !$declared.ok { THROW $declared.error.code; };
