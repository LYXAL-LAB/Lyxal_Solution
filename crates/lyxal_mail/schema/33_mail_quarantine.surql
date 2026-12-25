-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- TABLE  : mail_quarantine
-- MODULE : lyxal_mail
-- RÔLE   : Messages retenus en quarantaine, hors des boîtes, consultables par le titulaire
-- ============================================================================
-- Lot 11 (plan du lot 11, §4.8, décisions J7, J15, J69 à J76). Une fiche par message retenu pour
-- un compte, lectrice d'un contenu chiffré comme un message (refs du contenu et volume du compte
-- tenus par la garde : le contenu reste stocké tant qu'elle le lit, et sa place est comptée dans
-- le quota). Identifiant mail_quarantine:⟨<clé du compte>_<16 chiffres : 10^16 - 1 -
-- date de réception en µs>_<UUID v7 sans tirets>⟩ : une plage lit les fiches d'un compte de la plus récente à la plus
-- ancienne, une page à la fois. Enveloppe minimale (date, expéditeur, sujet) lisible du seul
-- titulaire, comme mail_message.envelope ; l'administrateur ne voit que des nombres, tenus sur le
-- compte (décision M11). Inscrite par le compte de service à la remise, avec les champs de
-- l'inscription (entry) ; libérée une fois (released_at) : le message est alors inscrit dans la
-- boîte de réception dans la même transaction ; échue après 30 jours. Désactivée par défaut (aucun
-- seuil spam_quarantine_score) jusqu'aux écrans du lot 13.

DEFINE TABLE OVERWRITE mail_quarantine
    TYPE NORMAL
    SCHEMAFULL
    PERMISSIONS
        FOR select, update, delete WHERE fn::mail_can({ action: "mailbox", tenant: tenant, account: account })
        FOR create WHERE fn::mail_can({ action: "worker" })
    COMMENT "Messages retenus en quarantaine, hors des boîtes, consultables par le titulaire";

DEFINE FIELD OVERWRITE tenant ON TABLE mail_quarantine
    TYPE record<auth_organization>
    REFERENCE ON DELETE CASCADE
    READONLY
    COMMENT "Organisation du compte";

DEFINE FIELD OVERWRITE account ON TABLE mail_quarantine
    TYPE record<mail_account>
    REFERENCE ON DELETE CASCADE
    READONLY
    COMMENT "Compte destinataire";

DEFINE FIELD OVERWRITE content ON TABLE mail_quarantine
    TYPE record<mail_content>
    REFERENCE ON DELETE CASCADE
    READONLY
    COMMENT "Contenu du message (même compte), lu comme par un message";

DEFINE FIELD OVERWRITE size ON TABLE mail_quarantine
    TYPE int
    READONLY
    COMMENT "Taille du message, en octets, comptée dans le volume du compte jusqu'à la libération ou au retrait";

DEFINE FIELD OVERWRITE score ON TABLE mail_quarantine
    TYPE float
    READONLY
    COMMENT "Score anti-spam du message pour ce compte";

DEFINE FIELD OVERWRITE reason ON TABLE mail_quarantine
    TYPE "score" | "attachment" | "dmarc"
    READONLY
    COMMENT "Raison : score (au-delà du seuil de quarantaine), attachment (pièce jointe dangereuse), dmarc (politique quarantine de l'expéditeur)";

DEFINE FIELD OVERWRITE envelope ON TABLE mail_quarantine
    TYPE { date: option<datetime>, from: option<string>, subject: option<string> }
    READONLY
    ASSERT ($value.from IS NONE OR string::len($value.from) <= 998) AND ($value.subject IS NONE OR string::len($value.subject) <= 16384)
    COMMENT "Enveloppe minimale lisible du seul titulaire : date, expéditeur, sujet";

DEFINE FIELD OVERWRITE entry ON TABLE mail_quarantine
    TYPE option<object>
    FLEXIBLE
    COMMENT "Champs de l'inscription d'une remise (enveloppe et structure complètes, identifiants, clés de tri, résultats de la réception), gardés pour que la libération inscrive le message sans relire son contenu ; retirés à la libération";

DEFINE FIELD OVERWRITE received_at ON TABLE mail_quarantine
    TYPE datetime
    READONLY
    COMMENT "Réception du message";

DEFINE FIELD OVERWRITE expires_at ON TABLE mail_quarantine
    TYPE datetime
    READONLY
    COMMENT "Échéance (mise en quarantaine + conservation de l'installation, 30 jours par défaut)";

DEFINE FIELD OVERWRITE released_at ON TABLE mail_quarantine
    TYPE option<datetime>
    COMMENT "Libération par le titulaire (une fois) ; le message est alors inscrit dans la boîte de réception";

DEFINE FIELD OVERWRITE created_at ON TABLE mail_quarantine
    TYPE datetime
    DEFAULT time::now()
    READONLY
    COMMENT "Inscription";

DEFINE INDEX OVERWRITE mail_quarantine_account ON TABLE mail_quarantine FIELDS account, received_at;
DEFINE INDEX OVERWRITE mail_quarantine_content ON TABLE mail_quarantine FIELDS content UNIQUE;
DEFINE INDEX OVERWRITE mail_quarantine_expires ON TABLE mail_quarantine FIELDS expires_at;
