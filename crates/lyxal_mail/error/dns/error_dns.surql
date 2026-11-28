-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- MASTER DATA : définitions d'erreurs de lyxal_mail, thème publication DNS
-- Rejouable : chaque définition est créée seulement si elle n'existe pas.
-- ============================================================================

IF !record::exists(error_definition:MAIL_DNS_REFUSED) THEN (
    CREATE error_definition:MAIL_DNS_REFUSED CONTENT {
        code: "MAIL_DNS_REFUSED",
        module: "mail",
        domain: "dns",
        category: "dependency",
        severity: "warning",
        message: "DNS records of the mail domain refused by lyxal_infra",
        default_language: "fr",
        http_status: 409,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Enregistrements DNS du domaine refusés",
                description: "Le pilotage de l'hébergeur (lyxal_infra) a refusé la déclaration, le retrait ou la lecture des enregistrements DNS d'un domaine de courrier ; le code de son refus est dans le détail (code).",
                resolution: "Lisez le code du refus : droit infra.records.declare du compte de service, zone qui n'accepte pas l'organisation (tenants), SPF ou DMARC déjà déclarés par un autre propriétaire. La déclaration est reprise au passage suivant de mail.dkim_provision."
            },
            en: {
                label: "Mail domain DNS records refused",
                description: "Provider control (lyxal_infra) refused to declare, release or read the DNS records of a mail domain; its refusal code is in the details (code).",
                resolution: "Read the refusal code: infra.records.declare permission of the service account, zone that does not accept the organization (tenants), SPF or DMARC already declared by another owner. The declaration is retried on the next mail.dkim_provision pass."
            }
        }
    }
) END;
