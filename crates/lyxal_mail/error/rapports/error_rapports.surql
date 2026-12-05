-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- MASTER DATA : définitions d'erreurs de lyxal_mail, thème rapports reçus (sous-lot 7a)
-- Rejouable : chaque définition est créée seulement si elle n'existe pas.
-- ============================================================================

IF !record::exists(error_definition:MAIL_REPORT_ADDRESS_CONFLICT) THEN (
    CREATE error_definition:MAIL_REPORT_ADDRESS_CONFLICT CONTENT {
        code: "MAIL_REPORT_ADDRESS_CONFLICT",
        module: "mail",
        domain: "rapports",
        category: "conflict",
        severity: "error",
        message: "Report address conflicts with an address, an alias or a module sender of the domain",
        default_language: "fr",
        http_status: 409,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Adresse de rapport déjà prise",
                description: "Une partie locale réservée aux rapports DMARC ou TLS du domaine est déjà portée par une adresse, un alias ou un expéditeur des modules, ou les deux adresses de rapport sont égales ; inversement, une adresse ne peut pas prendre la partie locale d'une adresse de rapport.",
                resolution: "Choisissez une autre partie locale pour l'adresse, ou changez les adresses de rapport du domaine (dmarc_report_local, tls_report_local) avant de la créer."
            },
            en: {
                label: "Report address already taken",
                description: "A local part reserved for the domain's DMARC or TLS reports is already used by an address, an alias or a module sender, or both report addresses are equal; conversely, an address cannot take the local part of a report address.",
                resolution: "Choose another local part for the address, or change the domain report addresses (dmarc_report_local, tls_report_local) before creating it."
            }
        }
    }
) END;

IF !record::exists(error_definition:MAIL_REPORT_INVALID) THEN (
    CREATE error_definition:MAIL_REPORT_INVALID CONTENT {
        code: "MAIL_REPORT_INVALID",
        module: "mail",
        domain: "rapports",
        category: "validation",
        severity: "warning",
        message: "Received report is inconsistent",
        default_language: "fr",
        http_status: 422,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Rapport reçu incohérent",
                description: "Un rapport reçu est incohérent : période inversée ou hors d'une heure à sept jours, politique sur un rapport TLS, lignes au-delà de celles annoncées ou manquantes à la clôture ; le motif est dans le détail (reason).",
                resolution: "Aucune action : le rapport est écarté et compté par l'hôte ; un rapport ouvert et abandonné est retiré par la maintenance."
            },
            en: {
                label: "Inconsistent received report",
                description: "A received report is inconsistent: inverted period or outside one hour to seven days, policy on a TLS report, rows beyond those announced or missing at close; the reason is in the details (reason).",
                resolution: "No action: the report is discarded and counted by the host; an abandoned open report is removed by maintenance."
            }
        }
    }
) END;

IF !record::exists(error_definition:MAIL_REPORT_NOT_FOUND) THEN (
    CREATE error_definition:MAIL_REPORT_NOT_FOUND CONTENT {
        code: "MAIL_REPORT_NOT_FOUND",
        module: "mail",
        domain: "rapports",
        category: "not_found",
        severity: "error",
        message: "Received report not found",
        default_language: "fr",
        http_status: 404,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Rapport introuvable",
                description: "Le rapport n'existe pas, n'est pas visible de la session, n'est pas encore clos (consultation) ou l'est déjà (écriture de lignes, clôture).",
                resolution: "Relisez la liste des rapports du domaine (fn::mail_report_list) ; un rapport clos ne reçoit plus de ligne."
            },
            en: {
                label: "Report not found",
                description: "The report does not exist, is not visible to the session, is not closed yet (reading) or already is (writing rows, closing).",
                resolution: "Reload the domain report list (fn::mail_report_list); a closed report takes no more rows."
            }
        }
    }
) END;

IF !record::exists(error_definition:MAIL_REPORT_RANGE_INVALID) THEN (
    CREATE error_definition:MAIL_REPORT_RANGE_INVALID CONTENT {
        code: "MAIL_REPORT_RANGE_INVALID",
        module: "mail",
        domain: "rapports",
        category: "validation",
        severity: "error",
        message: "Report reading period is inverted or too long",
        default_language: "fr",
        http_status: 400,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Période de consultation invalide",
                description: "La fin de la période demandée n'est pas après son début, ou la période dépasse 90 jours (résumé) ou 400 jours (liste).",
                resolution: "Demandez une période plus courte, fin après le début."
            },
            en: {
                label: "Invalid reading period",
                description: "The end of the requested period is not after its start, or the period exceeds 90 days (summary) or 400 days (list).",
                resolution: "Request a shorter period, ending after it starts."
            }
        }
    }
) END;
