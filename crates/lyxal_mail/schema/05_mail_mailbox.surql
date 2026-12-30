-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- TABLE  : mail_mailbox
-- MODULE : lyxal_mail
-- RÔLE   : Dossiers d'un compte
-- ============================================================================
-- Un message appartient à un seul dossier (décision M5, modèle de Mox). Un dossier porte son
-- chemin complet (délimiteur « / »), son rôle SPECIAL-USE (RFC 6154), son UIDVALIDITY (tirée du
-- compteur du compte : un dossier recréé sous un ancien nom en reçoit une plus grande), et ses
-- compteurs tenus par les événements des messages (total, non lus, \Deleted, volume, prochain UID,
-- plus haut numéro de modification de ses messages) et les mots-clés en usage. UID et UIDVALIDITY
-- tiennent sur 32 bits non signés. Les abonnements IMAP sont à part (mail_subscription) : ils
-- survivent au dossier et peuvent viser un nom qui n'existe pas (RFC 9051 §6.3.7).
-- Lus et écrits par le seul titulaire du compte (et le compte de service) : l'administrateur de
-- l'organisation ne voit pas les dossiers (décision M11). Les six dossiers du compte sont créés
-- par l'événement de création du compte.

-- Lecture contrôlée fiche par fiche par la règle allégée de mail_message (décision P1, même
-- texte ; lot 8b, §7.1 du plan du lot 8 : LIST de 200 dossiers en 317 ms sous un membre avec
-- fn::mail_can par fiche, contre l'objectif de 50 ms) : titulaire recopié du compte (owner,
-- garde) avec mail.mailbox.access, ou compte de service. La règle allégée ne lit pas le niveau
-- d'assurance (min_aal) : chaque fonction publique qui lit un dossier contrôle fn::mail_can une
-- fois par appel, avant de rendre quoi que ce soit (MAIL_PERMISSION_DENIED). Écritures :
-- contrôle complet.

DEFINE TABLE OVERWRITE mail_mailbox
    TYPE NORMAL
    SCHEMAFULL
    PERMISSIONS
        FOR select WHERE type::is_record($auth, "auth_session") AND $auth.state = "active" AND $auth.expires_at > time::now() AND $auth.idle_expires_at > time::now()
            AND ((owner IS NOT NONE AND $auth.identity = owner AND $auth.organization = tenant AND $token.permissions CONTAINS "mail.mailbox.access") OR $token.permissions CONTAINS "mail.worker")
            AND ($auth.identity ?? $auth.application).state = "active"
            AND (($auth.identity ?? $auth.application).not_before IS NONE OR $auth.created_at >= ($auth.identity ?? $auth.application).not_before)
            AND type::is_int($token.pv) AND $token.pv >= ($auth.identity ?? $auth.application).permissions_version
        FOR create, update, delete WHERE fn::mail_can({ action: "mailbox", tenant: tenant, account: account })
    COMMENT "Dossiers d'un compte";

DEFINE FIELD OVERWRITE tenant ON TABLE mail_mailbox
    TYPE record<auth_organization>
    REFERENCE ON DELETE CASCADE
    READONLY
    COMMENT "Organisation du compte";

DEFINE FIELD OVERWRITE account ON TABLE mail_mailbox
    TYPE record<mail_account>
    REFERENCE ON DELETE CASCADE
    READONLY
    COMMENT "Compte";

DEFINE FIELD OVERWRITE owner ON TABLE mail_mailbox
    TYPE option<record<auth_identity>>
    READONLY
    COMMENT "Titulaire du compte (identité) à la création, recopié de mail_account.identity (garde) : clé du contrôle de lecture par fiche (décision P1)";

DEFINE FIELD OVERWRITE parent ON TABLE mail_mailbox
    TYPE option<record<mail_mailbox>>
    COMMENT "Dossier parent (NONE : premier niveau) ; un dossier qui a des sous-dossiers ne se supprime pas";

DEFINE FIELD OVERWRITE name ON TABLE mail_mailbox
    TYPE string
    ASSERT string::len($value) >= 1 AND string::len($value) <= 255 AND !string::contains($value, "/")
    COMMENT "Nom du dossier (segment du chemin, sans « / »)";

DEFINE FIELD OVERWRITE path ON TABLE mail_mailbox
    TYPE string
    ASSERT string::len($value) >= 1 AND string::len($value) <= 1024
    COMMENT "Chemin complet, segments séparés par « / » (INBOX pour la boîte de réception)";

DEFINE FIELD OVERWRITE role ON TABLE mail_mailbox
    TYPE option<string>
    ASSERT $value IS NONE OR $value IN ["inbox", "drafts", "sent", "junk", "trash", "archive"]
    COMMENT "Rôle SPECIAL-USE (RFC 6154) et rôle JMAP : un dossier par rôle et par compte";

DEFINE FIELD OVERWRITE sort_order ON TABLE mail_mailbox
    TYPE int
    DEFAULT 0
    ASSERT $value >= 0 AND $value <= 2147483647
    COMMENT "Ordre d'affichage (JMAP sortOrder)";

DEFINE FIELD OVERWRITE uid_validity ON TABLE mail_mailbox
    TYPE int
    READONLY
    ASSERT $value >= 1 AND $value <= 4294967295
    COMMENT "UIDVALIDITY, tirée du compteur du compte à la création ; gardée au renommage";

DEFINE FIELD OVERWRITE uid_next ON TABLE mail_mailbox
    TYPE int
    DEFAULT 1
    ASSERT $value >= 1 AND $value <= 4294967296
    PERMISSIONS FOR update WHERE fn::mail_can({ action: "worker" })
    COMMENT "Prochain UID ; ne diminue jamais (UID jamais réutilisés tant que l'UIDVALIDITY reste)";

DEFINE FIELD OVERWRITE modseq ON TABLE mail_mailbox
    TYPE int
    ASSERT $value >= 1
    COMMENT "Numéro de modification du dernier changement du dossier lui-même (création, nom, parent, rôle, ordre)";

DEFINE FIELD OVERWRITE create_modseq ON TABLE mail_mailbox
    TYPE int
    DEFAULT modseq
    READONLY
    ASSERT $value >= 1
    COMMENT "Numéro de modification de la création du dossier (créé ou modifié depuis un état JMAP, fn::mail_mailbox_changes)";

DEFINE FIELD OVERWRITE counters_modseq ON TABLE mail_mailbox
    TYPE int
    DEFAULT modseq
    ASSERT $value >= 1
    PERMISSIONS FOR update WHERE fn::mail_can({ action: "worker" })
    COMMENT "Numéro de modification du dernier changement des compteurs JMAP du dossier (visible_total, unread, total_threads, unread_threads) ; à part de highest_modseq : un message d'un autre dossier peut changer unread_threads, sans que le HIGHESTMODSEQ d'IMAP bouge";

DEFINE FIELD OVERWRITE highest_modseq ON TABLE mail_mailbox
    TYPE int
    ASSERT $value >= 0
    PERMISSIONS FOR update WHERE fn::mail_can({ action: "worker" })
    COMMENT "Plus haut numéro de modification des messages du dossier, effacements compris (HIGHESTMODSEQ)";

DEFINE FIELD OVERWRITE received_min ON TABLE mail_mailbox
    TYPE option<datetime>
    PERMISSIONS FOR update WHERE fn::mail_can({ action: "worker" })
    COMMENT "Plus ancienne date interne inscrite dans le dossier (jamais avancée par un effacement), tenue par les événements : borne de la lecture par date (fn::mail_message_date_page)";

DEFINE FIELD OVERWRITE received_max ON TABLE mail_mailbox
    TYPE option<datetime>
    PERMISSIONS FOR update WHERE fn::mail_can({ action: "worker" })
    COMMENT "Plus récente date interne inscrite dans le dossier (jamais reculée par un effacement), tenue par les événements";

DEFINE FIELD OVERWRITE total ON TABLE mail_mailbox
    TYPE int
    DEFAULT 0
    PERMISSIONS FOR update WHERE fn::mail_can({ action: "worker" })
    COMMENT "Nombre de messages, tenu par les événements";

DEFINE FIELD OVERWRITE unseen ON TABLE mail_mailbox
    TYPE int
    DEFAULT 0
    PERMISSIONS FOR update WHERE fn::mail_can({ action: "worker" })
    COMMENT "Nombre de messages non lus, tenu par les événements";

-- Compteurs JMAP (RFC 8621 §2, sous-lot 12a) : un message \Deleted n'existe pas pour JMAP (§4.1.1)
DEFINE FIELD OVERWRITE visible_total ON TABLE mail_mailbox
    TYPE int
    DEFAULT 0
    PERMISSIONS FOR update WHERE fn::mail_can({ action: "worker" })
    COMMENT "Nombre de messages visibles par JMAP (totalEmails : ceux qui ne sont pas \\Deleted), tenu par les événements";

DEFINE FIELD OVERWRITE unread ON TABLE mail_mailbox
    TYPE int
    DEFAULT 0
    PERMISSIONS FOR update WHERE fn::mail_can({ action: "worker" })
    COMMENT "Nombre de messages visibles non lus (unreadEmails : ni $seen, ni $draft, ni \\Deleted), tenu par les événements ; unseen reste le compteur d'IMAP";

DEFINE FIELD OVERWRITE total_threads ON TABLE mail_mailbox
    TYPE int
    DEFAULT 0
    PERMISSIONS FOR update WHERE fn::mail_can({ action: "worker" })
    COMMENT "Nombre de fils qui ont un message visible dans le dossier (totalThreads), tenu par les événements d'après mail_thread";

DEFINE FIELD OVERWRITE unread_threads ON TABLE mail_mailbox
    TYPE int
    DEFAULT 0
    PERMISSIONS FOR update WHERE fn::mail_can({ action: "worker" })
    COMMENT "Nombre de fils du dossier montrés non lus (unreadThreads, RFC 8621 §2) : un message non lu du fil dans n'importe quel dossier hors corbeille ; pour la corbeille, un message non lu dans la corbeille ; tenu par les événements d'après mail_thread";

DEFINE FIELD OVERWRITE size ON TABLE mail_mailbox
    TYPE int
    DEFAULT 0
    PERMISSIONS FOR update WHERE fn::mail_can({ action: "worker" })
    COMMENT "Volume des messages, en octets, tenu par les événements";

DEFINE FIELD OVERWRITE deleted_count ON TABLE mail_mailbox
    TYPE int
    DEFAULT 0
    PERMISSIONS FOR update WHERE fn::mail_can({ action: "worker" })
    COMMENT "Nombre de messages \\Deleted (STATUS DELETED d'IMAP4rev2), tenu par les événements";

DEFINE FIELD OVERWRITE keywords ON TABLE mail_mailbox
    TYPE array<string>
    DEFAULT []
    ASSERT array::len($value) <= 10000
    PERMISSIONS FOR update WHERE fn::mail_can({ action: "worker" })
    COMMENT "Mots-clés posés au moins une fois sur un message du dossier (FLAGS et PERMANENTFLAGS d'IMAP), en minuscules, triés, tenus par les événements : jamais réduits, sauf quand le dossier se vide (RFC 9051 permet de garder un mot-clé sans message) ; au plus max_keywords_per_mailbox (MAIL_KEYWORD_LIMIT)";

DEFINE FIELD OVERWRITE created_at ON TABLE mail_mailbox
    TYPE datetime
    DEFAULT time::now()
    READONLY
    COMMENT "Création";

DEFINE FIELD OVERWRITE updated_at ON TABLE mail_mailbox
    TYPE datetime
    VALUE time::now()
    COMMENT "Dernière modification";

DEFINE INDEX OVERWRITE mail_mailbox_path ON TABLE mail_mailbox FIELDS account, path UNIQUE;
DEFINE INDEX OVERWRITE mail_mailbox_role ON TABLE mail_mailbox FIELDS account, role UNIQUE;
DEFINE INDEX OVERWRITE mail_mailbox_parent ON TABLE mail_mailbox FIELDS account, parent;
