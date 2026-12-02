-- ============================================================================
-- MASTER DATA : définitions d'erreurs de lyxal_connect, thème connexions
-- Rejouable : chaque définition est créée seulement si elle n'existe pas.
-- ============================================================================

IF !record::exists(error_definition:CONNECT_CONNECTION_NOT_FOUND) THEN (
    CREATE error_definition:CONNECT_CONNECTION_NOT_FOUND CONTENT {
        code: "CONNECT_CONNECTION_NOT_FOUND",
        module: "connect",
        domain: "connexions",
        category: "not_found",
        severity: "error",
        message: "Connection not found",
        default_language: "fr",
        http_status: 404,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Connexion introuvable",
                description: "La connexion n'existe pas, n'appartient pas à l'organisation ou n'est pas visible de l'appelant.",
                resolution: "Vérifiez l'identifiant de la connexion."
            },
            en: {
                label: "Connection not found",
                description: "The connection does not exist, does not belong to the organization or is not visible to the caller.",
                resolution: "Check the connection identifier."
            }
        }
    }
) END;

IF !record::exists(error_definition:CONNECT_CONNECTION_STATE_INVALID) THEN (
    CREATE error_definition:CONNECT_CONNECTION_STATE_INVALID CONTENT {
        code: "CONNECT_CONNECTION_STATE_INVALID",
        module: "connect",
        domain: "connexions",
        category: "business",
        severity: "error",
        message: "Connection state does not allow this",
        default_language: "fr",
        http_status: 409,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "État de la connexion incompatible",
                description: "L'état de la connexion ne permet pas cette opération (détail : state).",
                resolution: "Consultez l'état de la connexion ; réautorisez-la ou recréez-la si besoin."
            },
            en: {
                label: "Connection state does not allow this",
                description: "The connection state does not allow this operation (detail: state).",
                resolution: "Check the connection state; reauthorize or recreate it if needed."
            }
        }
    }
) END;

IF !record::exists(error_definition:CONNECT_CONNECTION_EXISTS) THEN (
    CREATE error_definition:CONNECT_CONNECTION_EXISTS CONTENT {
        code: "CONNECT_CONNECTION_EXISTS",
        module: "connect",
        domain: "connexions",
        category: "conflict",
        severity: "error",
        message: "External account already connected",
        default_language: "fr",
        http_status: 409,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Compte déjà connecté",
                description: "Ce compte extérieur est déjà relié à une autre connexion de l'organisation pour ce connecteur.",
                resolution: "Utilisez ou réautorisez la connexion existante."
            },
            en: {
                label: "External account already connected",
                description: "This external account is already linked to another connection of the organization for this connector.",
                resolution: "Use or reauthorize the existing connection."
            }
        }
    }
) END;

IF !record::exists(error_definition:CONNECT_REAUTH_REQUIRED) THEN (
    CREATE error_definition:CONNECT_REAUTH_REQUIRED CONTENT {
        code: "CONNECT_REAUTH_REQUIRED",
        module: "connect",
        domain: "connexions",
        category: "authentication",
        severity: "error",
        message: "Connection must be reauthorized",
        default_language: "fr",
        http_status: 409,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Nouvelle autorisation nécessaire",
                description: "Le fournisseur a refusé le jeton de la connexion : elle doit être autorisée à nouveau.",
                resolution: "Reconnectez le compte (« Se connecter avec… »)."
            },
            en: {
                label: "Connection must be reauthorized",
                description: "The provider refused the connection token: it must be authorized again.",
                resolution: "Reconnect the account (\"Sign in with…\")."
            }
        }
    }
) END;

IF !record::exists(error_definition:CONNECT_SCOPE_MISSING) THEN (
    CREATE error_definition:CONNECT_SCOPE_MISSING CONTENT {
        code: "CONNECT_SCOPE_MISSING",
        module: "connect",
        domain: "connexions",
        category: "authorization",
        severity: "error",
        message: "Missing scope",
        default_language: "fr",
        http_status: 403,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Accès supplémentaire nécessaire",
                description: "L'opération exige des portées que la connexion n'a pas reçues (détail : missing).",
                resolution: "Autorisez l'accès supplémentaire (nouveau parcours avec ces portées)."
            },
            en: {
                label: "Missing scope",
                description: "The operation requires scopes the connection was not granted (detail: missing).",
                resolution: "Authorize the additional access (new flow with those scopes)."
            }
        }
    }
) END;

IF !record::exists(error_definition:CONNECT_ADDRESS_LABEL_INVALID) THEN (
    CREATE error_definition:CONNECT_ADDRESS_LABEL_INVALID CONTENT {
        code: "CONNECT_ADDRESS_LABEL_INVALID",
        module: "connect",
        domain: "connexions",
        category: "validation",
        severity: "error",
        message: "Address label missing or refused",
        default_language: "fr",
        http_status: 400,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Étiquette d'adresse absente ou refusée",
                description: "Une valeur de l'adresse du service (sous-domaine, région, locataire, instance) manque ou ne respecte pas les règles du connecteur, ou ne peut plus changer après la création de la connexion.",
                resolution: "Donnez une valeur permise pour chaque étiquette indiquée dans le détail de l'erreur, à la création de la connexion."
            },
            en: {
                label: "Address label missing or refused",
                description: "A value of the service address (subdomain, region, tenant, instance) is missing or does not follow the connector rules, or can no longer change after the connection is created.",
                resolution: "Give an allowed value for each label named in the error details, when creating the connection."
            }
        }
    }
) END;
