-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- SEEDS  : permissions lyxal_auth des agendas, clé « fichiers »
-- MODULE : lyxal_calendar
-- ============================================================================
-- Rejouable et non destructif. calendar.access est utilisable par un mot de passe d'application
-- (CalDAV). calendar.worker n'est donnée à aucun rôle : elle est réservée au compte de service.

IF !record::exists(auth_permission:⟨calendar.access⟩) THEN (
    CREATE auth_permission:⟨calendar.access⟩ CONTENT { code: "calendar.access", module: "lyxal_calendar", scope: "organization", app_password: true, description: { fr: "Utiliser ses propres agendas : événements, tâches, réglages d'affichage", en: "Use one's own calendars: events, tasks, display settings" } }
) END;

IF array::len(SELECT VALUE id FROM auth_role_grants WHERE in = auth_role:organization_member AND out = auth_permission:⟨calendar.access⟩) = 0 THEN (
    RELATE auth_role:organization_member->auth_role_grants->auth_permission:⟨calendar.access⟩
) END;

IF array::len(SELECT VALUE id FROM auth_role_grants WHERE in = auth_role:organization_admin AND out = auth_permission:⟨calendar.access⟩) = 0 THEN (
    RELATE auth_role:organization_admin->auth_role_grants->auth_permission:⟨calendar.access⟩
) END;

IF !record::exists(auth_permission:⟨calendar.manage⟩) THEN (
    CREATE auth_permission:⟨calendar.manage⟩ CONTENT { code: "calendar.manage", module: "lyxal_calendar", scope: "organization", description: { fr: "Gérer les limites des agendas de son organisation et reprendre ceux d'une personne partie, jamais lire un contenu", en: "Manage one's organization calendar limits and take over the calendars of a departed person, never read their content" } }
) END;

IF array::len(SELECT VALUE id FROM auth_role_grants WHERE in = auth_role:organization_admin AND out = auth_permission:⟨calendar.manage⟩) = 0 THEN (
    RELATE auth_role:organization_admin->auth_role_grants->auth_permission:⟨calendar.manage⟩
) END;

IF !record::exists(auth_permission:⟨calendar.installation.manage⟩) THEN (
    CREATE auth_permission:⟨calendar.installation.manage⟩ CONTENT { code: "calendar.installation.manage", module: "lyxal_calendar", scope: "installation", description: { fr: "Gérer les limites des agendas de l'installation", en: "Manage the installation calendar limits" } }
) END;

IF array::len(SELECT VALUE id FROM auth_role_grants WHERE in = auth_role:platform_admin AND out = auth_permission:⟨calendar.installation.manage⟩) = 0 THEN (
    RELATE auth_role:platform_admin->auth_role_grants->auth_permission:⟨calendar.installation.manage⟩
) END;

IF !record::exists(auth_permission:⟨calendar.worker⟩) THEN (
    CREATE auth_permission:⟨calendar.worker⟩ CONTENT { code: "calendar.worker", module: "lyxal_calendar", scope: "installation", description: { fr: "Compte de service des agendas : maintenance", en: "Calendar service account: maintenance" } }
) END;

-- Textes des objets scellés par la clé « fichiers » : une clé retirée attend ce module
LET $declared = fn::secrets_key_user_declare({ module: "lyxal_calendar" });
IF !$declared.ok { THROW $declared.error.code; };
