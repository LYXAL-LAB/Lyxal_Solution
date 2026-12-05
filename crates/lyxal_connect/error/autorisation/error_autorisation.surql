-- ============================================================================
-- MASTER DATA : définitions d'erreurs de lyxal_connect, thème autorisation
-- Rejouable : chaque définition est créée seulement si elle n'existe pas.
-- ============================================================================

IF !record::exists(error_definition:CONNECT_OAUTH_STATE_INVALID) THEN (
    CREATE error_definition:CONNECT_OAUTH_STATE_INVALID CONTENT {
        code: "CONNECT_OAUTH_STATE_INVALID",
        module: "connect",
        domain: "autorisation",
        category: "authentication",
        severity: "error",
        message: "Authorization flow invalid",
        default_language: "fr",
        http_status: 400,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Parcours d'autorisation invalide",
                description: "Le parcours d'autorisation est inconnu, déjà utilisé, ou ne vient pas de ce navigateur.",
                resolution: "Recommencez la connexion depuis la console."
            },
            en: {
                label: "Authorization flow invalid",
                description: "The authorization flow is unknown, already used, or does not come from this browser.",
                resolution: "Start the connection again from the console."
            }
        }
    }
) END;

IF !record::exists(error_definition:CONNECT_OAUTH_STATE_EXPIRED) THEN (
    CREATE error_definition:CONNECT_OAUTH_STATE_EXPIRED CONTENT {
        code: "CONNECT_OAUTH_STATE_EXPIRED",
        module: "connect",
        domain: "autorisation",
        category: "authentication",
        severity: "error",
        message: "Authorization flow expired",
        default_language: "fr",
        http_status: 400,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Parcours d'autorisation échu",
                description: "Le parcours d'autorisation a dépassé 10 minutes.",
                resolution: "Recommencez la connexion depuis la console."
            },
            en: {
                label: "Authorization flow expired",
                description: "The authorization flow took more than 10 minutes.",
                resolution: "Start the connection again from the console."
            }
        }
    }
) END;

IF !record::exists(error_definition:CONNECT_OAUTH_DENIED) THEN (
    CREATE error_definition:CONNECT_OAUTH_DENIED CONTENT {
        code: "CONNECT_OAUTH_DENIED",
        module: "connect",
        domain: "autorisation",
        category: "authorization",
        severity: "error",
        message: "Authorization refused at the provider",
        default_language: "fr",
        http_status: 403,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Autorisation refusée",
                description: "L'accès a été refusé chez le fournisseur.",
                resolution: "Recommencez et acceptez l'accès demandé si vous le souhaitez."
            },
            en: {
                label: "Authorization refused",
                description: "Access was refused at the provider.",
                resolution: "Start again and accept the requested access if you wish."
            }
        }
    }
) END;

IF !record::exists(error_definition:CONNECT_OAUTH_ACCOUNT_MISMATCH) THEN (
    CREATE error_definition:CONNECT_OAUTH_ACCOUNT_MISMATCH CONTENT {
        code: "CONNECT_OAUTH_ACCOUNT_MISMATCH",
        module: "connect",
        domain: "autorisation",
        category: "conflict",
        severity: "error",
        message: "Another account was authorized",
        default_language: "fr",
        http_status: 409,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Autre compte autorisé",
                description: "Une réautorisation doit revenir avec le même compte extérieur que la connexion.",
                resolution: "Recommencez avec le compte d'origine, ou créez une nouvelle connexion."
            },
            en: {
                label: "Another account was authorized",
                description: "A reauthorization must come back with the same external account as the connection.",
                resolution: "Start again with the original account, or create a new connection."
            }
        }
    }
) END;

IF !record::exists(error_definition:CONNECT_OAUTH_EXCHANGE_FAILED) THEN (
    CREATE error_definition:CONNECT_OAUTH_EXCHANGE_FAILED CONTENT {
        code: "CONNECT_OAUTH_EXCHANGE_FAILED",
        module: "connect",
        domain: "autorisation",
        category: "dependency",
        severity: "error",
        message: "Authorization code exchange failed",
        default_language: "fr",
        http_status: 502,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Échange du code d'autorisation en échec",
                description: "Le fournisseur a refusé l'échange du code d'autorisation, ou sa réponse ne permet pas de connaître le compte extérieur.",
                resolution: "Recommencez l'autorisation ; vérifiez l'application OAuth (identifiant, secret, adresse de retour)."
            },
            en: {
                label: "Authorization code exchange failed",
                description: "The provider refused to exchange the authorization code, or its answer does not tell the external account.",
                resolution: "Start the authorization again; check the OAuth application (identifier, secret, redirect address)."
            }
        }
    }
) END;

IF !record::exists(error_definition:CONNECT_SERVICE_ACCOUNT_INVALID) THEN (
    CREATE error_definition:CONNECT_SERVICE_ACCOUNT_INVALID CONTENT {
        code: "CONNECT_SERVICE_ACCOUNT_INVALID",
        module: "connect",
        domain: "autorisation",
        category: "validation",
        severity: "error",
        message: "Service account key invalid",
        default_language: "fr",
        http_status: 400,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Clé de compte de service invalide",
                description: "La clé du compte de service est mal formée : JSON illisible, type autre que service_account, adresse du compte ou identifiant de clé refusé, ou clé privée RSA illisible.",
                resolution: "Téléchargez une nouvelle clé JSON du compte de service chez le fournisseur et recommencez la connexion."
            },
            en: {
                label: "Service account key invalid",
                description: "The service account key is malformed: unreadable JSON, type other than service_account, refused account address or key identifier, or unreadable RSA private key.",
                resolution: "Download a new JSON key of the service account from the provider and create the connection again."
            }
        }
    }
) END;

IF !record::exists(error_definition:CONNECT_APP_KEY_INVALID) THEN (
    CREATE error_definition:CONNECT_APP_KEY_INVALID CONTENT {
        code: "CONNECT_APP_KEY_INVALID",
        module: "connect",
        domain: "autorisation",
        category: "validation",
        severity: "error",
        message: "Application key invalid",
        default_language: "fr",
        http_status: 400,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Clé de l'application invalide",
                description: "La clé privée ou l'identifiant de l'application est refusé : clé RSA illisible, trop longue ou hors de 2048 à 4096 bits (seuls les formats PKCS#8 BEGIN PRIVATE KEY et PKCS#1 BEGIN RSA PRIVATE KEY sont lus), ou identifiant d'application mal formé.",
                resolution: "Collez la clé privée téléchargée chez le fournisseur telle quelle, non chiffrée (PEM PKCS#8 ou PKCS#1), vérifiez l'identifiant de l'application et recommencez la connexion."
            },
            en: {
                label: "Application key invalid",
                description: "The private key or the application identifier is refused: unreadable RSA key, key too long or outside 2048 to 4096 bits (only the PKCS#8 BEGIN PRIVATE KEY and PKCS#1 BEGIN RSA PRIVATE KEY formats are read), or malformed application identifier.",
                resolution: "Paste the private key downloaded from the provider as is, unencrypted (PEM PKCS#8 or PKCS#1), check the application identifier and create the connection again."
            }
        }
    }
) END;
