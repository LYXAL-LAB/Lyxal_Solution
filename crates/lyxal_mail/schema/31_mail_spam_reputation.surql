-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- TABLE  : mail_spam_reputation
-- MODULE : lyxal_mail
-- RÔLE   : Réputation des correspondants d'un compte (identités hachées, compteurs sain et indésirable)
-- ============================================================================
-- Lot 11 (plan du lot 11, §4.6, d'après Mox smtpserver/reputation.go, décisions J14, J15, J16).
-- Une fiche par compte et par identité, d'identifiant mail_spam_reputation:⟨<clé du compte>_<empreinte>⟩
-- (fn::mail_spam_reputation_key) : l'empreinte (HMAC de la clé de l'organisation sur compte, sorte
-- et valeur, tronqué à 128 bits) ne permet pas de retrouver une adresse, un domaine ni une IP.
-- Sortes : from (adresse de From, empreinte distincte selon que DMARC est pass ou non), from_domain,
-- from_org, dkim, spf, ip (réseau /24 ou /48) — tenues par les échantillons appris
-- (fn::mail_spam_sample_record) ; sent_to (adresse à laquelle le compte a écrit, ham compte les
-- messages envoyés, fn::mail_spam_sent_record). Lue par fn::mail_spam_prepare (8 identifiants par
-- compte au plus, sans index). Retirée un an après sa dernière mise à jour (fn::mail_delivery_purge).
-- Fermée hors session système et compte de service ; suppression aussi par l'administrateur
-- (remise à zéro du modèle).

DEFINE TABLE OVERWRITE mail_spam_reputation
    TYPE NORMAL
    SCHEMAFULL
    PERMISSIONS
        FOR select, create, update WHERE fn::mail_can({ action: "worker" })
        FOR delete WHERE fn::mail_can({ action: "worker" }) OR fn::mail_can({ action: "manage", tenant: tenant })
    COMMENT "Réputation des correspondants d'un compte (identités hachées, compteurs sain et indésirable)";

DEFINE FIELD OVERWRITE tenant ON TABLE mail_spam_reputation
    TYPE record<auth_organization>
    REFERENCE ON DELETE CASCADE
    READONLY
    COMMENT "Organisation du compte";

DEFINE FIELD OVERWRITE account ON TABLE mail_spam_reputation
    TYPE record<mail_account>
    REFERENCE ON DELETE CASCADE
    READONLY
    COMMENT "Compte";

DEFINE FIELD OVERWRITE kind ON TABLE mail_spam_reputation
    TYPE "from" | "from_domain" | "from_org" | "dkim" | "spf" | "ip" | "sent_to"
    READONLY
    COMMENT "Sorte de l'identité";

DEFINE FIELD OVERWRITE ham ON TABLE mail_spam_reputation
    TYPE int
    DEFAULT 0
    ASSERT $value >= 0
    COMMENT "Messages de cette identité jugés sains par le compte (sent_to : messages envoyés à cette adresse)";

DEFINE FIELD OVERWRITE spam ON TABLE mail_spam_reputation
    TYPE int
    DEFAULT 0
    ASSERT $value >= 0
    COMMENT "Messages de cette identité jugés indésirables par le compte";

DEFINE FIELD OVERWRITE last ON TABLE mail_spam_reputation
    TYPE array<"ham" | "spam">
    DEFAULT []
    ASSERT array::len($value) <= 2
    COMMENT "Deux dernières étiquettes, la plus récente en premier (règles de Mox)";

DEFINE FIELD OVERWRITE created_at ON TABLE mail_spam_reputation
    TYPE datetime
    DEFAULT time::now()
    READONLY
    COMMENT "Création";

DEFINE FIELD OVERWRITE updated_at ON TABLE mail_spam_reputation
    TYPE datetime
    VALUE time::now()
    COMMENT "Dernière mise à jour (purge un an après, décision J15)";

DEFINE INDEX OVERWRITE mail_spam_reputation_updated ON TABLE mail_spam_reputation FIELDS updated_at;
DEFINE INDEX OVERWRITE mail_spam_reputation_account ON TABLE mail_spam_reputation FIELDS account;
DEFINE INDEX OVERWRITE mail_spam_reputation_tenant ON TABLE mail_spam_reputation FIELDS tenant;
