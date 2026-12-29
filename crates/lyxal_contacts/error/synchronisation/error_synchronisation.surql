-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- ERREURS : synchronisation
-- MODULE  : lyxal_contacts
-- ============================================================================

IF !record::exists(error_definition:CONTACTS_SYNC_TOKEN_EXPIRED) THEN (
    CREATE error_definition:CONTACTS_SYNC_TOKEN_EXPIRED CONTENT {
        code: "CONTACTS_SYNC_TOKEN_EXPIRED",
        module: "contacts",
        domain: "synchronisation",
        category: "conflict",
        severity: "error",
        message: "Synchronisation token expired",
        default_language: "fr",
        http_status: 403,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Synchronisation à refaire",
                description: "Le point de reprise est trop ancien ou d'une autre époque du carnet.",
                resolution: "Relancez une synchronisation complète."
            },
            en: {
                label: "Full synchronisation needed",
                description: "The resume point is too old or from another epoch of the address book.",
                resolution: "Run a full synchronisation."
            }
        }
    }
) END;
