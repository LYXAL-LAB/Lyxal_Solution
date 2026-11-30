-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- TABLE  : mail_subscription
-- MODULE : lyxal_mail
-- RÔLE   : Abonnements IMAP d'un compte (SUBSCRIBE, LSUB, LIST (SUBSCRIBED)), lus par JMAP (isSubscribed)
-- ============================================================================
-- Une fiche par chemin abonné (lot 8, décision I10), d'identifiant
-- mail_subscription:⟨<clé du compte>_<empreinte BLAKE3 du chemin>⟩ (fn::mail_subscription_key :
-- clé de largeur fixe, empreinte sans usage de sécurité, unicité seulement). Un abonnement survit
-- à la suppression de son dossier et peut viser un nom qui n'existe pas (RFC 9051 §6.3.7,
-- \NonExistent) ; un renommage déplace les abonnements du chemin et de ses sous-chemins
-- (fn::mail_mailbox_update). Un dossier créé est abonné (événement des dossiers). 2 000 au plus
-- par compte pour un abonnement demandé (MAIL_SUBSCRIPTION_LIMIT) ; l'abonnement d'un dossier
-- créé n'est pas borné par cette limite (un dossier est toujours abonné ; leur nombre suit les
-- créations de dossiers), et la liste se lit page par page (fn::mail_subscription_list : curseur,
-- jamais tronquée). Le chemin ne change jamais :
-- un renommage retire la fiche et en inscrit une autre. Supprimés avec le compte.

-- Lecture contrôlée fiche par fiche par la règle allégée de mail_message (décision P1, même texte) :
-- titulaire de la boîte (owner, recopié du compte, garde) avec mail.mailbox.access, ou compte de
-- service ; sans le niveau d'assurance (min_aal), contrôlé par fn::mail_can une fois par appel
-- dans les fonctions publiques. Écritures : fonctions publiques et événement des dossiers, sous le
-- contrôle complet.

DEFINE TABLE OVERWRITE mail_subscription
    TYPE NORMAL
    SCHEMAFULL
    PERMISSIONS
        FOR select WHERE type::is_record($auth, "auth_session") AND $auth.state = "active" AND $auth.expires_at > time::now() AND $auth.idle_expires_at > time::now()
            AND ((owner IS NOT NONE AND $auth.identity = owner AND $auth.organization = tenant AND $token.permissions CONTAINS "mail.mailbox.access") OR $token.permissions CONTAINS "mail.worker")
            AND ($auth.identity ?? $auth.application).state = "active"
            AND (($auth.identity ?? $auth.application).not_before IS NONE OR $auth.created_at >= ($auth.identity ?? $auth.application).not_before)
            AND type::is_int($token.pv) AND $token.pv >= ($auth.identity ?? $auth.application).permissions_version
        FOR create, delete WHERE fn::mail_can({ action: "mailbox", tenant: tenant, account: account })
        FOR update NONE
    COMMENT "Abonnements IMAP d'un compte";

DEFINE FIELD OVERWRITE tenant ON TABLE mail_subscription
    TYPE record<auth_organization>
    REFERENCE ON DELETE CASCADE
    READONLY
    COMMENT "Organisation du compte";

DEFINE FIELD OVERWRITE account ON TABLE mail_subscription
    TYPE record<mail_account>
    REFERENCE ON DELETE CASCADE
    READONLY
    COMMENT "Compte";

DEFINE FIELD OVERWRITE owner ON TABLE mail_subscription
    TYPE option<record<auth_identity>>
    READONLY
    COMMENT "Titulaire du compte (identité), recopié de mail_account.identity (garde) : clé du contrôle de lecture par fiche (décision P1)";

DEFINE FIELD OVERWRITE path ON TABLE mail_subscription
    TYPE string
    READONLY
    ASSERT string::len($value) >= 1 AND string::len($value) <= 1024
    COMMENT "Chemin abonné, mis en forme comme un chemin de dossier (fn::mail_mailbox_path_parse), segments séparés par « / » (INBOX pour la boîte de réception) ; le dossier peut ne pas exister";

DEFINE FIELD OVERWRITE created_at ON TABLE mail_subscription
    TYPE datetime
    DEFAULT time::now()
    READONLY
    COMMENT "Création";

DEFINE INDEX OVERWRITE mail_subscription_path ON TABLE mail_subscription FIELDS account, path UNIQUE;
