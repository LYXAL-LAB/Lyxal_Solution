-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- TABLE  : mail_thread
-- MODULE : lyxal_mail
-- RÔLE   : Fils d'un compte vus par JMAP : messages visibles et non lus par dossier
-- ============================================================================
-- Une fiche par fil (sous-lot 12a, décision J6), d'identifiant
-- mail_thread:⟨<clé du compte>_<fil>⟩ (fn::mail_thread_key), tenue par les événements des
-- messages seuls (fn::mail_thread_shift) : elle donne les compteurs de fils des dossiers
-- (total_threads, unread_threads) et les changements des fils (fn::mail_thread_changes).
-- Un fil sans message visible garde sa fiche, vide : c'est sa pierre tombale (JMAP destroyed). Elle
-- est retirée avec la dernière pierre tombale de ses messages (fn::mail_tombstone_purge), qui
-- avance le plancher du compte. Lecture par la règle allégée de mail_message (décision P1, même
-- texte) ; aucune écriture directe ; suppression par la maintenance.

DEFINE TABLE OVERWRITE mail_thread
    TYPE NORMAL
    SCHEMAFULL
    PERMISSIONS
        FOR select WHERE type::is_record($auth, "auth_session") AND $auth.state = "active" AND $auth.expires_at > time::now() AND $auth.idle_expires_at > time::now()
            AND ((owner IS NOT NONE AND $auth.identity = owner AND $auth.organization = tenant AND $token.permissions CONTAINS "mail.mailbox.access") OR $token.permissions CONTAINS "mail.worker")
            AND ($auth.identity ?? $auth.application).state = "active"
            AND (($auth.identity ?? $auth.application).not_before IS NONE OR $auth.created_at >= ($auth.identity ?? $auth.application).not_before)
            AND type::is_int($token.pv) AND $token.pv >= ($auth.identity ?? $auth.application).permissions_version
        FOR create, update NONE
        FOR delete WHERE fn::mail_can({ action: "worker" })
    COMMENT "Fils d'un compte vus par JMAP : messages visibles et non lus par dossier, tenus par les événements des messages";

DEFINE FIELD OVERWRITE tenant ON TABLE mail_thread
    TYPE record<auth_organization>
    REFERENCE ON DELETE CASCADE
    READONLY
    COMMENT "Organisation du compte";

DEFINE FIELD OVERWRITE account ON TABLE mail_thread
    TYPE record<mail_account>
    REFERENCE ON DELETE CASCADE
    READONLY
    COMMENT "Compte";

DEFINE FIELD OVERWRITE owner ON TABLE mail_thread
    TYPE option<record<auth_identity>>
    READONLY
    COMMENT "Titulaire du compte (identité), recopié du message : clé du contrôle de lecture par fiche (décision P1)";

DEFINE FIELD OVERWRITE thread ON TABLE mail_thread
    TYPE string
    READONLY
    COMMENT "Fil (mail_message.thread, JMAP Thread.id)";

DEFINE FIELD OVERWRITE boxes ON TABLE mail_thread
    TYPE array<{ mailbox: record<mail_mailbox>, total: int, unread: int }>
    COMMENT "Dossiers où le fil a des messages visibles : leur nombre (total) et les non lus (unread : ni $seen, ni $draft) ; vide : fil détruit pour JMAP";

DEFINE FIELD OVERWRITE modseq ON TABLE mail_thread
    TYPE int
    ASSERT $value >= 1
    COMMENT "Numéro de modification de la dernière apparition ou disparition d'un message du fil (jamais un drapeau ni un déplacement)";

DEFINE FIELD OVERWRITE modseq_before ON TABLE mail_thread
    TYPE option<int>
    COMMENT "Numéro qui précédait la dernière disparition : rendu à modseq quand la même écriture remet le message dans un autre dossier (déplacement)";

DEFINE FIELD OVERWRITE create_modseq ON TABLE mail_thread
    TYPE int
    ASSERT $value >= 1
    COMMENT "Numéro de modification depuis lequel le fil a toujours eu un message visible (créé ou modifié depuis un état JMAP)";

DEFINE INDEX OVERWRITE mail_thread_account ON TABLE mail_thread FIELDS account, modseq;
