-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- MASTER DATA : définitions d'erreurs de lyxal_mail, thème jmap
-- Rejouable : chaque définition est créée seulement si elle n'existe pas.
-- ============================================================================

IF !record::exists(error_definition:MAIL_QUERY_CHANGES_UNSUPPORTED) THEN (
    CREATE error_definition:MAIL_QUERY_CHANGES_UNSUPPORTED CONTENT {
        code: "MAIL_QUERY_CHANGES_UNSUPPORTED",
        module: "mail",
        domain: "jmap",
        category: "business",
        severity: "error",
        message: "Query changes cannot be computed",
        default_language: "fr",
        http_status: 409,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Mise à jour de la recherche impossible",
                description: "Trop de messages ont changé depuis cet état, ou le dossier n'existe plus.",
                resolution: "Relancez la recherche."
            },
            en: {
                label: "Query changes unavailable",
                description: "Too many messages have changed since this state, or the mailbox no longer exists.",
                resolution: "Run the query again."
            }
        }
    }
) END;

IF !record::exists(error_definition:MAIL_QUERY_CHANGES_TOO_MANY) THEN (
    CREATE error_definition:MAIL_QUERY_CHANGES_TOO_MANY CONTENT {
        code: "MAIL_QUERY_CHANGES_TOO_MANY",
        module: "mail",
        domain: "jmap",
        category: "business",
        severity: "error",
        message: "More changes than requested",
        default_language: "fr",
        http_status: 409,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Trop de changements",
                description: "Cette recherche a plus de changements que le nombre demandé.",
                resolution: "Relancez la recherche, ou demandez plus de changements."
            },
            en: {
                label: "Too many changes",
                description: "This query has more changes than the requested maximum.",
                resolution: "Run the query again, or ask for more changes."
            }
        }
    }
) END;

IF !record::exists(error_definition:MAIL_QUERY_CURSOR_INVALID) THEN (
    CREATE error_definition:MAIL_QUERY_CURSOR_INVALID CONTENT {
        code: "MAIL_QUERY_CURSOR_INVALID",
        module: "mail",
        domain: "jmap",
        category: "validation",
        severity: "error",
        message: "Invalid query cursor",
        default_language: "fr",
        http_status: 400,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Suite de recherche invalide",
                description: "Ce point de reprise n'appartient pas à cette recherche.",
                resolution: "Relancez la recherche depuis le début."
            },
            en: {
                label: "Invalid query cursor",
                description: "This resume point does not belong to this query.",
                resolution: "Run the query again from the start."
            }
        }
    }
) END;

IF !record::exists(error_definition:MAIL_STATE_MISMATCH) THEN (
    CREATE error_definition:MAIL_STATE_MISMATCH CONTENT {
        code: "MAIL_STATE_MISMATCH",
        module: "mail",
        domain: "jmap",
        category: "conflict",
        severity: "error",
        message: "Account state has changed",
        default_language: "fr",
        http_status: 409,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "État dépassé",
                description: "Le compte a changé depuis l'état connu de votre logiciel ; rien n'a été écrit.",
                resolution: "Synchronisez le compte, puis recommencez."
            },
            en: {
                label: "Stale state",
                description: "The account has changed since the state known by your client; nothing was written.",
                resolution: "Synchronise the account, then try again."
            }
        }
    }
) END;
