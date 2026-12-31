-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- ERREURS : droits
-- MODULE  : lyxal_contacts
-- ============================================================================

IF !record::exists(error_definition:CONTACTS_PERMISSION_DENIED) THEN (
    CREATE error_definition:CONTACTS_PERMISSION_DENIED CONTENT {
        code: "CONTACTS_PERMISSION_DENIED",
        module: "contacts",
        domain: "droits",
        category: "authorization",
        severity: "error",
        message: "Permission denied",
        default_language: "fr",
        http_status: 403,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Accès refusé",
                description: "Votre session n'a pas ce droit sur les contacts.",
                resolution: "Demandez l'accès à votre administrateur."
            },
            en: {
                label: "Permission denied",
                description: "Your session does not have this right on address books.",
                resolution: "Ask your administrator for access."
            }
        }
    }
) END;

IF !record::exists(error_definition:CONTACTS_WRITE_FORBIDDEN) THEN (
    CREATE error_definition:CONTACTS_WRITE_FORBIDDEN CONTENT {
        code: "CONTACTS_WRITE_FORBIDDEN",
        module: "contacts",
        domain: "droits",
        category: "authorization",
        severity: "error",
        message: "Write forbidden",
        default_language: "fr",
        http_status: 403,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Écriture refusée",
                description: "L'écriture a été refusée par les droits ou les règles de la base ; rien n'a été modifié.",
                resolution: "Vérifiez vos droits sur ce carnet."
            },
            en: {
                label: "Write forbidden",
                description: "The write was refused by the database rights or rules; nothing changed.",
                resolution: "Check your rights on this address book."
            }
        }
    }
) END;

IF !record::exists(error_definition:CONTACTS_ACCESS_DENIED) THEN (
    CREATE error_definition:CONTACTS_ACCESS_DENIED CONTENT {
        code: "CONTACTS_ACCESS_DENIED",
        module: "contacts",
        domain: "droits",
        category: "authorization",
        severity: "error",
        message: "Access level too low",
        default_language: "fr",
        http_status: 403,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Partage insuffisant",
                description: "Ce carnet est partagé avec vous, mais pas pour cette action.",
                resolution: "Demandez un niveau plus élevé à son propriétaire."
            },
            en: {
                label: "Access level too low",
                description: "This address book is shared with you, but not for this action.",
                resolution: "Ask its owner for a higher level."
            }
        }
    }
) END;

IF !record::exists(error_definition:CONTACTS_GRANTEE_INVALID) THEN (
    CREATE error_definition:CONTACTS_GRANTEE_INVALID CONTENT {
        code: "CONTACTS_GRANTEE_INVALID",
        module: "contacts",
        domain: "droits",
        category: "validation",
        severity: "error",
        message: "Invalid grantee",
        default_language: "fr",
        http_status: 400,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Bénéficiaire refusé",
                description: "Un carnet se partage avec une autre personne, un rôle ou l'ensemble de la même organisation.",
                resolution: "Choisissez un membre, un rôle ou votre organisation."
            },
            en: {
                label: "Invalid grantee",
                description: "An address book is shared with another person, a role or the whole of the same organization.",
                resolution: "Choose a member, a role or your organization."
            }
        }
    }
) END;

IF !record::exists(error_definition:CONTACTS_ACCESS_LIMIT) THEN (
    CREATE error_definition:CONTACTS_ACCESS_LIMIT CONTENT {
        code: "CONTACTS_ACCESS_LIMIT",
        module: "contacts",
        domain: "droits",
        category: "business",
        severity: "error",
        message: "Too many shares",
        default_language: "fr",
        http_status: 409,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Trop de partages",
                description: "Ce carnet a atteint son nombre maximal de partages (200).",
                resolution: "Partagez-le avec un rôle ou l'organisation."
            },
            en: {
                label: "Too many shares",
                description: "This address book has reached its maximum number of shares (200).",
                resolution: "Share it with a role or the organization."
            }
        }
    }
) END;

IF !record::exists(error_definition:CONTACTS_NAMES_UNAVAILABLE) THEN (
    CREATE error_definition:CONTACTS_NAMES_UNAVAILABLE CONTENT {
        code: "CONTACTS_NAMES_UNAVAILABLE",
        module: "contacts",
        domain: "droits",
        category: "dependency",
        severity: "error",
        message: "Owner names unavailable",
        default_language: "fr",
        http_status: 503,
        retryable: true,
        enabled: true,
        translations: {
            fr: {
                label: "Noms indisponibles",
                description: "Les noms des propriétaires de vos carnets n'ont pas pu être lus.",
                resolution: "Réessayez dans un instant."
            },
            en: {
                label: "Names unavailable",
                description: "The names of the owners of your address books could not be read.",
                resolution: "Try again in a moment."
            }
        }
    }
) END;
