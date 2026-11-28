-- ============================================================================
-- MASTER DATA : définitions d'erreurs de lyxal_infra, thème adresses IP (DNS inverse)
-- Rejouable : chaque définition est créée seulement si elle n'existe pas.
-- ============================================================================

IF !record::exists(error_definition:INFRA_IP_NOT_FOUND) THEN (
    CREATE error_definition:INFRA_IP_NOT_FOUND CONTENT {
        code: "INFRA_IP_NOT_FOUND",
        module: "infra",
        domain: "adresses",
        category: "not_found",
        severity: "error",
        message: "IP address not found in the inventory",
        default_language: "fr",
        http_status: 404,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Adresse IP introuvable",
                description: "Cette adresse IP n'est pas dans l'inventaire du compte d'hébergeur (pas encore lue, disparue chez l'hébergeur, ou écrite sous une autre forme).",
                resolution: "Attendez le prochain inventaire (toutes les 15 minutes) ; donnez l'adresse en forme canonique (IPv6 compressée, en minuscules)."
            },
            en: {
                label: "IP address not found",
                description: "This IP address is not in the provider account inventory (not read yet, gone at the provider, or written in another form).",
                resolution: "Wait for the next inventory (every 15 minutes); give the address in canonical form (compressed lowercase IPv6)."
            }
        }
    }
) END;

IF !record::exists(error_definition:INFRA_IP_FORWARD_MISSING) THEN (
    CREATE error_definition:INFRA_IP_FORWARD_MISSING CONTENT {
        code: "INFRA_IP_FORWARD_MISSING",
        module: "infra",
        domain: "adresses",
        category: "conflict",
        severity: "warning",
        message: "Reverse name does not resolve to the address yet",
        default_language: "fr",
        http_status: 409,
        retryable: true,
        enabled: true,
        translations: {
            fr: {
                label: "Nom pas encore publié",
                description: "Le nom inverse voulu ne résout pas encore vers l'adresse (enregistrement A ou AAAA absent ou différent) : l'hébergeur refuserait le nom inverse.",
                resolution: "Publiez l'enregistrement A ou AAAA du nom ; Lyxal réessaie à chaque inventaire."
            },
            en: {
                label: "Name not published yet",
                description: "The wanted reverse name does not resolve to the address yet (A or AAAA record missing or different): the provider would refuse the reverse name.",
                resolution: "Publish the A or AAAA record of the name; Lyxal retries at each inventory."
            }
        }
    }
) END;

IF !record::exists(error_definition:INFRA_IP_OWNED) THEN (
    CREATE error_definition:INFRA_IP_OWNED CONTENT {
        code: "INFRA_IP_OWNED",
        module: "infra",
        domain: "adresses",
        category: "conflict",
        severity: "error",
        message: "Reverse name owned by another declarer",
        default_language: "fr",
        http_status: 409,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Nom inverse déjà pris",
                description: "Le nom inverse de cette adresse est déjà déclaré par un autre propriétaire ou un autre sujet.",
                resolution: "Retirez l'autre déclaration d'abord."
            },
            en: {
                label: "Reverse name already owned",
                description: "The reverse name of this address is already declared by another owner or subject.",
                resolution: "Release the other declaration first."
            }
        }
    }
) END;
