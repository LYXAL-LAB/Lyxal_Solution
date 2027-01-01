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

IF !record::exists(error_definition:MAIL_PUSH_LIMIT_REACHED) THEN (
    CREATE error_definition:MAIL_PUSH_LIMIT_REACHED CONTENT {
        code: "MAIL_PUSH_LIMIT_REACHED",
        module: "mail",
        domain: "jmap",
        category: "business",
        severity: "error",
        message: "Too many push subscriptions",
        default_language: "fr",
        http_status: 409,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Trop d'abonnements aux notifications",
                description: "Ce compte a déjà le nombre maximal d'appareils abonnés.",
                resolution: "Supprimez un abonnement inutilisé, puis recommencez."
            },
            en: {
                label: "Too many push subscriptions",
                description: "This account already has the maximum number of subscribed devices.",
                resolution: "Delete an unused subscription, then try again."
            }
        }
    }
) END;

IF !record::exists(error_definition:MAIL_PUSH_RATE_LIMITED) THEN (
    CREATE error_definition:MAIL_PUSH_RATE_LIMITED CONTENT {
        code: "MAIL_PUSH_RATE_LIMITED",
        module: "mail",
        domain: "jmap",
        category: "rate_limit",
        severity: "error",
        message: "Push subscriptions created too quickly",
        default_language: "fr",
        http_status: 429,
        retryable: true,
        enabled: true,
        translations: {
            fr: {
                label: "Abonnements créés trop vite",
                description: "Trop d'abonnements aux notifications ont été créés pour ce compte en une heure.",
                resolution: "Recommencez dans une heure."
            },
            en: {
                label: "Push subscriptions created too quickly",
                description: "Too many push subscriptions were created for this account within an hour.",
                resolution: "Try again in an hour."
            }
        }
    }
) END;

IF !record::exists(error_definition:MAIL_PUSH_NOT_FOUND) THEN (
    CREATE error_definition:MAIL_PUSH_NOT_FOUND CONTENT {
        code: "MAIL_PUSH_NOT_FOUND",
        module: "mail",
        domain: "jmap",
        category: "not_found",
        severity: "error",
        message: "Push subscription not found",
        default_language: "fr",
        http_status: 404,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Abonnement introuvable",
                description: "Cet abonnement aux notifications n'existe pas, a expiré ou n'est pas à ce logiciel.",
                resolution: "Créez un nouvel abonnement."
            },
            en: {
                label: "Push subscription not found",
                description: "This push subscription does not exist, has expired or does not belong to this client.",
                resolution: "Create a new subscription."
            }
        }
    }
) END;

IF !record::exists(error_definition:MAIL_PUSH_VERIFICATION_INVALID) THEN (
    CREATE error_definition:MAIL_PUSH_VERIFICATION_INVALID CONTENT {
        code: "MAIL_PUSH_VERIFICATION_INVALID",
        module: "mail",
        domain: "jmap",
        category: "validation",
        severity: "error",
        message: "Wrong push verification code",
        default_language: "fr",
        http_status: 400,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Code de vérification faux",
                description: "Le code renvoyé n'est pas celui qui a été envoyé à l'appareil.",
                resolution: "Renvoyez le code reçu, ou créez un nouvel abonnement."
            },
            en: {
                label: "Wrong verification code",
                description: "The returned code is not the one sent to the device.",
                resolution: "Send back the received code, or create a new subscription."
            }
        }
    }
) END;

IF !record::exists(error_definition:MAIL_PUSH_STALE_CLAIM) THEN (
    CREATE error_definition:MAIL_PUSH_STALE_CLAIM CONTENT {
        code: "MAIL_PUSH_STALE_CLAIM",
        module: "mail",
        domain: "jmap",
        category: "conflict",
        severity: "error",
        message: "Push claim superseded",
        default_language: "fr",
        http_status: 409,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Envoi repris par un autre serveur",
                description: "Le délai de cet envoi est dépassé ; un autre serveur l'a repris.",
                resolution: "Aucune action n'est nécessaire."
            },
            en: {
                label: "Send taken over by another server",
                description: "This send took too long; another server has taken it over.",
                resolution: "No action is needed."
            }
        }
    }
) END;
