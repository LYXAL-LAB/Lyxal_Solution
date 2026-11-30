-- ============================================================================
-- MASTER DATA : définitions d'erreurs de lyxal_connect, thème permissions
-- Rejouable : chaque définition est créée seulement si elle n'existe pas.
-- ============================================================================

IF !record::exists(error_definition:CONNECT_PERMISSION_DENIED) THEN (
    CREATE error_definition:CONNECT_PERMISSION_DENIED CONTENT {
        code: "CONNECT_PERMISSION_DENIED",
        module: "connect",
        domain: "permissions",
        category: "authorization",
        severity: "error",
        message: "Permission denied",
        default_language: "fr",
        http_status: 403,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Droit manquant",
                description: "L'appelant n'a pas la permission connect.* requise pour cette opération.",
                resolution: "Demandez la permission à l'administrateur de l'organisation ou de la plateforme."
            },
            en: {
                label: "Permission denied",
                description: "The caller lacks the connect.* permission required for this operation.",
                resolution: "Ask the organization or platform administrator for the permission."
            }
        }
    }
) END;

IF !record::exists(error_definition:CONNECT_WRITE_FORBIDDEN) THEN (
    CREATE error_definition:CONNECT_WRITE_FORBIDDEN CONTENT {
        code: "CONNECT_WRITE_FORBIDDEN",
        module: "connect",
        domain: "permissions",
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
                description: "L'écriture a été refusée par les permissions de la table (détail : table).",
                resolution: "Vérifiez les droits de l'appelant sur la ressource."
            },
            en: {
                label: "Write forbidden",
                description: "The write was refused by the table permissions (detail: table).",
                resolution: "Check the caller's rights on the resource."
            }
        }
    }
) END;

IF !record::exists(error_definition:CONNECT_CONNECTION_NOT_USABLE) THEN (
    CREATE error_definition:CONNECT_CONNECTION_NOT_USABLE CONTENT {
        code: "CONNECT_CONNECTION_NOT_USABLE",
        module: "connect",
        domain: "permissions",
        category: "authorization",
        severity: "error",
        message: "Connection not usable",
        default_language: "fr",
        http_status: 403,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Connexion non utilisable",
                description: "L'acteur n'a pas le droit d'utiliser cette connexion (permission connect.connection.use, ou connexion non partagée avec lui).",
                resolution: "Demandez au propriétaire de partager la connexion, ou utilisez la vôtre."
            },
            en: {
                label: "Connection not usable",
                description: "The actor may not use this connection (connect.connection.use permission, or connection not shared with them).",
                resolution: "Ask the owner to share the connection, or use your own."
            }
        }
    }
) END;
