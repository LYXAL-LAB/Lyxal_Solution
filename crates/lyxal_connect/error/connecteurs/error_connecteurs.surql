-- ============================================================================
-- MASTER DATA : définitions d'erreurs de lyxal_connect, thème connecteurs
-- Rejouable : chaque définition est créée seulement si elle n'existe pas.
-- ============================================================================

IF !record::exists(error_definition:CONNECT_REQUEST_INVALID) THEN (
    CREATE error_definition:CONNECT_REQUEST_INVALID CONTENT {
        code: "CONNECT_REQUEST_INVALID",
        module: "connect",
        domain: "connecteurs",
        category: "validation",
        severity: "error",
        message: "Connector request description refused",
        default_language: "fr",
        http_status: 502,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Requête du connecteur refusée",
                description: "La description de requête rendue par la fonction du connecteur est hors contrat (forme, méthode, chemin, en-tête réservé, taille) ; rien n'a été envoyé.",
                resolution: "Corrigez la fonction de requête du connecteur."
            },
            en: {
                label: "Connector request description refused",
                description: "The request description returned by the connector function breaks the contract (shape, method, path, reserved header, size); nothing was sent.",
                resolution: "Fix the connector request function."
            }
        }
    }
) END;

IF !record::exists(error_definition:CONNECT_CONNECTOR_FAILED) THEN (
    CREATE error_definition:CONNECT_CONNECTOR_FAILED CONTENT {
        code: "CONNECT_CONNECTOR_FAILED",
        module: "connect",
        domain: "connecteurs",
        category: "internal",
        severity: "error",
        message: "Connector function failed",
        default_language: "fr",
        http_status: 502,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Fonction du connecteur en échec",
                description: "Une fonction du connecteur a levé une erreur, dépassé son délai ou rendu un résultat hors contrat (détail : connecteur, version, empreinte).",
                resolution: "Corrigez le connecteur et publiez une nouvelle version."
            },
            en: {
                label: "Connector function failed",
                description: "A connector function raised an error, timed out or returned a result outside the contract (detail: connector, version, fingerprint).",
                resolution: "Fix the connector and publish a new version."
            }
        }
    }
) END;
