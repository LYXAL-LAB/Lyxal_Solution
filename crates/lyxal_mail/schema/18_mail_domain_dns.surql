-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- TABLE  : mail_domain_dns
-- MODULE : lyxal_mail
-- RÔLE   : Publication DNS d'un domaine de courrier par lyxal_infra (plan de lyxal_infra, §8)
-- ============================================================================
-- mail_domain_dns:⟨<clé du domaine>⟩. Le courrier déclare lui-même, par le contrat public de
-- lyxal_infra (fn::infra_records_declare ; propriétaire lyxal_mail, sujet : identifiant du
-- domaine), le MX, le SPF, le DMARC et une clé DKIM par sélecteur publié de chaque domaine actif
-- (décisions I13, I14). Cette fiche garde le résumé de cette publication : empreinte de la
-- dernière déclaration acceptée (une déclaration identique n'est pas renvoyée), état lu par
-- fn::infra_records_status, code du dernier refus. Tenue par le compte de service
-- (fn::mail_dns_declare, fn::mail_dns_sync) ; lue par l'administrateur de l'organisation.
-- Supprimée avec son domaine : ses enregistrements sont alors retirés par fn::mail_dns_sync, qui
-- part des sujets connus de lyxal_infra (fn::infra_records_subjects).

DEFINE TABLE OVERWRITE mail_domain_dns
    TYPE NORMAL
    SCHEMAFULL
    PERMISSIONS
        FOR select WHERE fn::mail_can({ action: "manage", tenant: tenant }) OR fn::mail_can({ action: "worker" })
        FOR create, update, delete WHERE fn::mail_can({ action: "worker" })
    COMMENT "Publication DNS d'un domaine de courrier par lyxal_infra : résumé";

DEFINE FIELD OVERWRITE tenant ON TABLE mail_domain_dns TYPE record<auth_organization> REFERENCE ON DELETE CASCADE READONLY COMMENT "Organisation du domaine";
DEFINE FIELD OVERWRITE domain ON TABLE mail_domain_dns TYPE record<mail_domain> REFERENCE ON DELETE CASCADE READONLY COMMENT "Domaine de courrier (la fiche part avec lui)";
DEFINE FIELD OVERWRITE state ON TABLE mail_domain_dns
    TYPE string
    ASSERT $value IN ["unmanaged", "pending", "published", "conflict", "failed", "refused", "released"]
    COMMENT "unmanaged (aucune zone rattachée à lyxal_infra ne couvre le domaine : publication à la main, fn::mail_dkim_key_list), pending (en cours d'écriture ou de vérification), published (tout est servi par les serveurs faisant autorité), conflict (valeur humaine qui gêne, ou cédée), failed, refused (déclaration refusée par lyxal_infra : code), released (domaine désactivé ou supprimé : enregistrements retirés)";
DEFINE FIELD OVERWRITE code ON TABLE mail_domain_dns TYPE option<string> COMMENT "Code du dernier refus de lyxal_infra (INFRA_*)";
DEFINE FIELD OVERWRITE declared_hash ON TABLE mail_domain_dns TYPE option<string> COMMENT "Empreinte BLAKE3 de la dernière déclaration acceptée (organisation et enregistrements) ; NONE après un refus ou un retrait";
DEFINE FIELD OVERWRITE records ON TABLE mail_domain_dns TYPE int DEFAULT 0 COMMENT "Enregistrements de la dernière déclaration acceptée";
DEFINE FIELD OVERWRITE declared_at ON TABLE mail_domain_dns TYPE option<datetime> COMMENT "Dernière déclaration acceptée";
DEFINE FIELD OVERWRITE checked_at ON TABLE mail_domain_dns TYPE datetime COMMENT "Dernière lecture de l'état (ou dernier refus)";
DEFINE FIELD OVERWRITE updated_at ON TABLE mail_domain_dns TYPE datetime VALUE time::now() COMMENT "Dernière modification";

DEFINE INDEX OVERWRITE mail_domain_dns_domain ON TABLE mail_domain_dns FIELDS domain UNIQUE;
