-- ============================================================================
-- MASTER DATA : définitions d'erreurs de lyxal_connect, thème webhooks
-- Rejouable : chaque définition est créée seulement si elle n'existe pas.
-- ============================================================================

IF !record::exists(error_definition:CONNECT_WEBHOOK_NOT_FOUND) THEN (
    CREATE error_definition:CONNECT_WEBHOOK_NOT_FOUND CONTENT {
        code: "CONNECT_WEBHOOK_NOT_FOUND",
        module: "connect",
        domain: "webhooks",
        category: "not_found",
        severity: "error",
        message: "Webhook endpoint not found",
        default_language: "fr",
        http_status: 404,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Point d'arrivée introuvable",
                description: "Le point d'arrivée ou le message n'existe pas, a été retiré, a expiré, ou n'est pas visible de l'appelant.",
                resolution: "Vérifiez l'identifiant ; recréez le point d'arrivée si besoin."
            },
            en: {
                label: "Webhook endpoint not found",
                description: "The endpoint or message does not exist, was removed, expired, or is not visible to the caller.",
                resolution: "Check the identifier; recreate the endpoint if needed."
            }
        }
    }
) END;
