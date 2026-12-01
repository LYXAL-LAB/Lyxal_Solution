-- ============================================================================
-- CONNECTEUR : webhook, version 0.1.0
-- MODULE     : lyxal_connect
-- ============================================================================
-- Webhook entrant générique : recevoir les messages d'un service qui sait appeler une adresse
-- (outil maison, automate, service sans connecteur dédié). Connecteur de réception seule
-- (destination none) : il n'appelle aucun service, n'a ni opération ni connexion ; un point
-- d'arrivée est créé pour une organisation (fn::connect_webhook_create avec connector), Lyxal
-- tire l'adresse et le secret, rendus une seule fois, que la personne colle chez l'expéditeur.
--
-- Deux déclencheurs :
-- * received : signature HMAC-SHA256 du message, en hexadécimal dans l'en-tête
--   X-Lyxal-Signature (préfixe sha256=), calculée sur « <horodatage>.<corps> » avec
--   l'horodatage Unix (secondes) de l'en-tête X-Lyxal-Timestamp, accepté à 5 minutes près ;
-- * received_token : jeton partagé dans l'en-tête X-Lyxal-Token (comparé en temps constant ;
--   pour un expéditeur qui ne sait pas signer, à réserver à un réseau de confiance).
-- Identifiant de l'événement (déduplication) : en-tête X-Lyxal-Event-Id, sinon l'empreinte
-- SHA-256 du corps ; type : en-tête X-Lyxal-Event-Type. Corps : un objet JSON.
--
-- Documentation : CONNECTORS.md (« Déclarer un webhook »).
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- Données du connecteur
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_webhook_v0_definition() -> object {
    LET $ids = {
        event_id_headers: ["x-lyxal-event-id"],
        event_type_header: "x-lyxal-event-type"
    };
    RETURN {
        id: "webhook",
        version: "0.1.0",
        labels: { name: "connect.webhook.name", description: "connect.webhook.description" },
        categories: ["generic", "developer"],
        stability: "beta",
        maintainers: ["équipe noyau"],
        destination: "none",
        auth: [{ kind: "none", apply: "none" }],
        operations: [],
        triggers: [
            object::extend({
                id: "received",
                kind: "webhook_manual",
                verification: "hmac_sha256_hex",
                signature: { header: "x-lyxal-signature", prefix: "sha256=", timestamp_header: "x-lyxal-timestamp" },
                labels: { name: "connect.webhook.received" }
            }, $ids),
            object::extend({
                id: "received_token",
                kind: "webhook_manual",
                verification: "shared_token",
                signature: { header: "x-lyxal-token" },
                labels: { name: "connect.webhook.received_token" }
            }, $ids)
        ]
    };
} COMMENT "Webhook entrant générique 0.1.0 : données du connecteur (réception seule : signature HMAC-SHA256 horodatée, ou jeton partagé)" PERMISSIONS FULL;
