-- ============================================================================
-- MASTER DATA : définitions d'erreurs de lyxal_connect, thème applications
-- Rejouable : chaque définition est créée seulement si elle n'existe pas.
-- ============================================================================

IF !record::exists(error_definition:CONNECT_APP_NOT_FOUND) THEN (
    CREATE error_definition:CONNECT_APP_NOT_FOUND CONTENT {
        code: "CONNECT_APP_NOT_FOUND",
        module: "connect",
        domain: "applications",
        category: "not_found",
        severity: "error",
        message: "OAuth application not found",
        default_language: "fr",
        http_status: 404,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Application introuvable",
                description: "L'application OAuth n'existe pas ou n'est pas visible de l'appelant.",
                resolution: "Vérifiez l'identifiant de l'application."
            },
            en: {
                label: "OAuth application not found",
                description: "The OAuth application does not exist or is not visible to the caller.",
                resolution: "Check the application identifier."
            }
        }
    }
) END;

IF !record::exists(error_definition:CONNECT_APP_NOT_CONFIGURED) THEN (
    CREATE error_definition:CONNECT_APP_NOT_CONFIGURED CONTENT {
        code: "CONNECT_APP_NOT_CONFIGURED",
        module: "connect",
        domain: "applications",
        category: "business",
        severity: "error",
        message: "No OAuth application configured",
        default_language: "fr",
        http_status: 409,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Aucune application configurée",
                description: "Aucune application OAuth n'est inscrite pour ce connecteur, ni pour l'organisation ni pour l'installation.",
                resolution: "Inscrivez Lyxal chez le fournisseur et créez l'application (fn::connect_app_create)."
            },
            en: {
                label: "No OAuth application configured",
                description: "No OAuth application is registered for this connector, neither for the organization nor for the installation.",
                resolution: "Register Lyxal with the provider and create the application (fn::connect_app_create)."
            }
        }
    }
) END;

IF !record::exists(error_definition:CONNECT_APP_DISABLED) THEN (
    CREATE error_definition:CONNECT_APP_DISABLED CONTENT {
        code: "CONNECT_APP_DISABLED",
        module: "connect",
        domain: "applications",
        category: "business",
        severity: "error",
        message: "OAuth application disabled",
        default_language: "fr",
        http_status: 409,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Application désactivée",
                description: "L'application OAuth de ce connecteur est désactivée.",
                resolution: "Réactivez l'application ou créez-en une autre."
            },
            en: {
                label: "OAuth application disabled",
                description: "The OAuth application of this connector is disabled.",
                resolution: "Enable the application again or create another one."
            }
        }
    }
) END;

IF !record::exists(error_definition:CONNECT_APP_IN_USE) THEN (
    CREATE error_definition:CONNECT_APP_IN_USE CONTENT {
        code: "CONNECT_APP_IN_USE",
        module: "connect",
        domain: "applications",
        category: "conflict",
        severity: "error",
        message: "OAuth application in use",
        default_language: "fr",
        http_status: 409,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Application utilisée",
                description: "L'application sert encore au moins une connexion non supprimée.",
                resolution: "Supprimez ou réautorisez ces connexions, ou désactivez l'application."
            },
            en: {
                label: "OAuth application in use",
                description: "The application still serves at least one connection that is not deleted.",
                resolution: "Delete or reauthorize those connections, or disable the application."
            }
        }
    }
) END;

IF !record::exists(error_definition:CONNECT_TENANT_REQUIRED) THEN (
    CREATE error_definition:CONNECT_TENANT_REQUIRED CONTENT {
        code: "CONNECT_TENANT_REQUIRED",
        module: "connect",
        domain: "applications",
        category: "validation",
        severity: "error",
        message: "Tenant missing from the OAuth application settings",
        default_language: "fr",
        http_status: 400,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Locataire manquant",
                description: "Le point de jeton du connecteur est propre au locataire, et les réglages de l'application OAuth ne le donnent pas.",
                resolution: "Renseignez le locataire (identifiant ou nom de domaine vérifié) dans les réglages de l'application OAuth."
            },
            en: {
                label: "Tenant missing",
                description: "The connector token endpoint is tenant specific, and the OAuth application settings do not give the tenant.",
                resolution: "Fill in the tenant (identifier or verified domain name) in the OAuth application settings."
            }
        }
    }
) END;

IF !record::exists(error_definition:CONNECT_SIGNING_KEY_INVALID) THEN (
    CREATE error_definition:CONNECT_SIGNING_KEY_INVALID CONTENT {
        code: "CONNECT_SIGNING_KEY_INVALID",
        module: "connect",
        domain: "applications",
        category: "validation",
        severity: "error",
        message: "Request signing key of the application invalid or missing",
        default_language: "fr",
        http_status: 400,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Clé de signature de l'application invalide ou absente",
                description: "Le connecteur signe chaque requête avec la clé privée de l'application. La clé remise est refusée (clé RSA illisible, trop longue ou hors de 2048 à 4096 bits ; seuls les formats PKCS#8 BEGIN PRIVATE KEY et PKCS#1 BEGIN RSA PRIVATE KEY sont lus), ou aucune clé n'est rangée pour cette application.",
                resolution: "Remettez la clé privée de l'application téléchargée chez le fournisseur telle quelle, non chiffrée (PEM PKCS#8 ou PKCS#1), dans les réglages de l'application."
            },
            en: {
                label: "Application signing key invalid or missing",
                description: "The connector signs every request with the private key of the application. The given key is refused (unreadable RSA key, key too long or outside 2048 to 4096 bits; only the PKCS#8 BEGIN PRIVATE KEY and PKCS#1 BEGIN RSA PRIVATE KEY formats are read), or no key is stored for this application.",
                resolution: "Provide the private key of the application downloaded from the provider as is, unencrypted (PEM PKCS#8 or PKCS#1), in the application settings."
            }
        }
    }
) END;
