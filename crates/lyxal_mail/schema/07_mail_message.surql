-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- TABLE  : mail_message
-- MODULE : lyxal_mail
-- RÔLE   : Messages d'un compte : dossier, UID, numéros de modification, drapeaux, fil, enveloppe
-- ============================================================================
-- Une fiche par message et par dossier (décision M5), d'identifiant ordonné
-- mail_message:⟨<clé du dossier>_<10000000000 + UID>⟩ (décision P1) : une page ou une plage d'UID
-- se lit par une plage d'identifiants bornée (fn::mail_message_key), qui ne parcourt que les fiches
-- rendues, permissions de la table comprises. Une copie est une nouvelle fiche sur le même
-- contenu ; un déplacement inscrit une nouvelle fiche dans le dossier cible (nouvel UID, donc
-- nouvel identifiant) et retire l'ancienne (pierre tombale à la source), dans la même
-- transaction ; email_id (identifiant JMAP) passe de l'une à l'autre. Les drapeaux système
-- sont des booléens ; les mots-clés sont en minuscules et triés (modèle de Mox) ; \Recent n'est pas
-- stocké (IMAP4rev2). Le fil (thread) est fixé à l'inscription et ne change jamais (décision M7).
-- Restent en clair (décision M8) : l'enveloppe, le sujet de base et la structure MIME, facultatifs
-- (un contenu chiffré pour l'utilisateur pourra s'inscrire sans eux) ; ni corps, ni aperçu, ni
-- texte des pièces jointes. Compteurs des dossiers et du compte, pierres tombales et lecteurs du
-- contenu : tenus par les événements (events/mail_guards.surql), quelle que soit l'origine de
-- l'écriture ; une écriture qui ne fait pas avancer le numéro de modification est refusée.
-- L'origine (origin) dit comment la fiche a été inscrite : delivery (remise SMTP, par le service
-- de remise seulement : garde), append, copy, move, import ; un message reçu porte en plus les
-- résultats de ses contrôles (reception : mots de résultat de la RFC 8601, antivirus, anti-spam, TLS), sans
-- domaine ni adresse. Seule une inscription d'origine delivery publie mail.message.received.

-- Lecture contrôlée fiche par fiche par une règle allégée (décision P1), même texte sur
-- mail_message et mail_tombstone (vérifié par le banc plages) : session active et
-- non expirée, sujet actif, session postérieure à son not_before, version des droits du jeton à
-- jour, puis titulaire de la boîte (owner, recopié du compte) dans son organisation active avec
-- mail.mailbox.access, ou compte de service (mail.worker) ; même portée que
-- fn::mail_can({ action: "mailbox" }), lue par chemins sur la session (environ 13 µs par fiche,
-- contre 360 µs pour fn::mail_can). La règle allégée ne lit pas le niveau d'assurance exigé par
-- la permission (min_aal) : chaque fonction publique qui lit ces tables contrôle fn::mail_can une
-- fois par appel (dossier, compte ou message visé), min_aal compris, avant de rendre quoi que ce
-- soit (MAIL_PERMISSION_DENIED). Les règles de validité de la session sont celles de
-- lyxal_auth, recopiées (décision P6) : toute évolution de fn::auth_session_valid met à jour
-- cette règle dans le même changement.

DEFINE TABLE OVERWRITE mail_message
    TYPE NORMAL
    SCHEMAFULL
    PERMISSIONS
        FOR select WHERE type::is_record($auth, "auth_session") AND $auth.state = "active" AND $auth.expires_at > time::now() AND $auth.idle_expires_at > time::now()
            AND ((owner IS NOT NONE AND $auth.identity = owner AND $auth.organization = tenant AND $token.permissions CONTAINS "mail.mailbox.access") OR $token.permissions CONTAINS "mail.worker")
            AND ($auth.identity ?? $auth.application).state = "active"
            AND (($auth.identity ?? $auth.application).not_before IS NONE OR $auth.created_at >= ($auth.identity ?? $auth.application).not_before)
            AND type::is_int($token.pv) AND $token.pv >= ($auth.identity ?? $auth.application).permissions_version
        FOR create, update, delete WHERE fn::mail_can({ action: "mailbox", tenant: tenant, account: account })
    COMMENT "Messages d'un compte : dossier, UID, numéros de modification, drapeaux, fil, enveloppe";

DEFINE FIELD OVERWRITE tenant ON TABLE mail_message
    TYPE record<auth_organization>
    REFERENCE ON DELETE CASCADE
    READONLY
    COMMENT "Organisation du compte";

DEFINE FIELD OVERWRITE account ON TABLE mail_message
    TYPE record<mail_account>
    REFERENCE ON DELETE CASCADE
    READONLY
    COMMENT "Compte";

DEFINE FIELD OVERWRITE owner ON TABLE mail_message
    TYPE option<record<auth_identity>>
    READONLY
    COMMENT "Titulaire du compte (identité) à l'inscription, recopié de mail_account.identity (garde) : clé du contrôle de lecture par fiche (décision P1) ; jamais changé (le titulaire d'un compte ne change pas ; identité supprimée : compte en suppression)";

DEFINE FIELD OVERWRITE protection ON TABLE mail_message
    TYPE string
    DEFAULT "platform"
    READONLY
    ASSERT $value IN ["platform", "openpgp", "client"]
    COMMENT "Protection du contenu (décision M15), recopiée de mail_content.protection (garde) : une page la rend sans lire le contenu (une lecture et un contrôle de moins par fiche)";

DEFINE FIELD OVERWRITE mailbox ON TABLE mail_message
    TYPE record<mail_mailbox>
    REFERENCE ON DELETE CASCADE
    COMMENT "Dossier (un seul), partie de l'identifiant, jamais changé (garde) ; un dossier qui contient des messages ne se supprime qu'avec son compte";

DEFINE FIELD OVERWRITE content ON TABLE mail_message
    TYPE record<mail_content>
    REFERENCE ON DELETE CASCADE
    READONLY
    COMMENT "Contenu (partagé par les copies du message dans le compte) ; un contenu n'est supprimé qu'à zéro lecteur, ou avec son compte";

DEFINE FIELD OVERWRITE origin ON TABLE mail_message
    TYPE string
    READONLY
    ASSERT $value IN ["delivery", "append", "copy", "move", "import"]
    COMMENT "Origine de la fiche, posée par la fonction qui inscrit, jamais changée : delivery (remise SMTP, service de remise seulement), append (dépôt par le titulaire), copy, move, import";

-- Type d'objet littéral, sans champs imbriqués définis : un champ imbriqué défini (reception.spf…)
-- ferait poser `reception: {}` par toute mise à jour d'un message reçu autrement que par SMTP
-- (SurrealDB 3.3.4), illisible par le contrat Rust (sous-lot 8c)
DEFINE FIELD OVERWRITE reception ON TABLE mail_message
    TYPE option<{
        spf: "none" | "neutral" | "pass" | "fail" | "softfail" | "temperror" | "permerror",
        dkim: "none" | "pass" | "fail" | "neutral" | "policy" | "temperror" | "permerror",
        dmarc: "none" | "pass" | "fail" | "temperror" | "permerror",
        iprev: "none" | "pass" | "fail" | "temperror" | "permerror",
        antivirus: "clean" | "not_scanned",
        spam: { verdict: "ham" | "junk" | "quarantine" | "not_scanned", score: option<float>, percent: option<int> },
        tls: bool
    }>
    READONLY
    COMMENT "Message reçu (origin delivery) seulement : résultats des contrôles à la réception, sans domaine ni adresse : spf (RFC 7208), dkim (RFC 6376, résultat retenu parmi les signatures), dmarc (RFC 7489), iprev (RFC 8601 §3 ; none : remise sans connexion réseau, route locale ou avis de non-remise), antivirus (clean, ou not_scanned sans antivirus), spam (lot 11 : verdict ham, junk, quarantine — message libéré d'une quarantaine — ou not_scanned, score et pourcentage de 0 à 100 quand le message a été analysé ; les étiquettes ne sont jamais rangées, décision J9), tls";

DEFINE FIELD OVERWRITE uid ON TABLE mail_message
    TYPE int
    ASSERT $value >= 1 AND $value <= 4294967295
    COMMENT "UID dans le dossier : strictement croissant, jamais réutilisé ; partie de l'identifiant, jamais changé (garde : un déplacement inscrit une nouvelle fiche)";

DEFINE FIELD OVERWRITE email_id ON TABLE mail_message
    TYPE string
    READONLY
    ASSERT string::len($value) >= 1 AND string::len($value) <= 64
    COMMENT "Identifiant du message pour JMAP (Email.id, UUID v7) : nouveau à l'inscription et à la copie, gardé par un déplacement ; un seul message par identifiant dans le compte (index unique : un Email a un seul dossier, décision J1), y compris pour une remise dans plusieurs dossiers";

DEFINE FIELD OVERWRITE modseq ON TABLE mail_message
    TYPE int
    ASSERT $value >= 1
    COMMENT "Numéro de modification du dernier changement (MODSEQ), pris dans le compteur du compte";

DEFINE FIELD OVERWRITE create_modseq ON TABLE mail_message
    TYPE int
    READONLY
    ASSERT $value >= 1
    COMMENT "Numéro de modification de l'inscription";

DEFINE FIELD OVERWRITE visible_modseq ON TABLE mail_message
    TYPE option<int>
    VALUE IF deleted { NONE } ELSE { $value ?? modseq }
    COMMENT "Numéro de modification depuis lequel l'Email JMAP est visible sans interruption (sous-lot 12a) : inscription, copie, ou retrait de \\Deleted ; recopié par un déplacement ; NONE pour un message \\Deleted, qui n'existe pas pour JMAP (RFC 8621 §4.1.1)";

DEFINE FIELD OVERWRITE thread ON TABLE mail_message
    TYPE string
    READONLY
    ASSERT string::len($value) >= 1 AND string::len($value) <= 64
    COMMENT "Fil (UUID v7), fixé à l'inscription, jamais changé ni fusionné (JMAP threadId)";

DEFINE FIELD OVERWRITE thread_orphan ON TABLE mail_message
    TYPE bool
    DEFAULT false
    READONLY
    COMMENT "Réponse inscrite sans qu'aucun ancêtre ne soit trouvé dans le compte : fil à part (limite connue)";

DEFINE FIELD OVERWRITE received_at ON TABLE mail_message
    TYPE datetime
    READONLY
    ASSERT $value >= d"1970-01-01T00:00:00Z"
    COMMENT "Date interne (INTERNALDATE IMAP, receivedAt JMAP), postérieure à 1970 (clé des lectures par date : mailbox_order, account_order)";

-- Lectures par date : deux clés calculées, chacune sous un index d'un seul champ (bornes haute et
-- basse suivies), dans l'ordre croissant du plus récent au plus ancien. Portées par le message :
-- une table à part coûtait un DELETE de plus par vue et par message (20 à 30 ms sur RocksDB).
-- Aucune ne change avec un drapeau, sauf \Deleted pour account_order.
DEFINE FIELD OVERWRITE mailbox_order ON TABLE mail_message
    TYPE string
    VALUE fn::mail_message_date_key_text(mailbox, received_at, uid)
    COMMENT "Rang du message dans son dossier par date interne décroissante, puis UID décroissant (fn::mail_message_date_key_text), calculé";

DEFINE FIELD OVERWRITE account_order ON TABLE mail_message
    TYPE option<string>
    VALUE IF deleted { NONE } ELSE { fn::mail_account_date_key_text(account, received_at, email_id) }
    COMMENT "Rang du message visible par JMAP dans tout son compte, par date interne décroissante, puis email_id (fn::mail_account_date_key_text), calculé ; NONE pour un message \\Deleted";

DEFINE FIELD OVERWRITE sent_at ON TABLE mail_message
    TYPE option<datetime>
    READONLY
    COMMENT "Date de l'en-tête Date";

DEFINE FIELD OVERWRITE sent_offset ON TABLE mail_message
    TYPE option<int>
    READONLY
    ASSERT $value IS NONE OR ($value >= -1439 AND $value <= 1439)
    COMMENT "Décalage horaire de l'en-tête Date, en minutes (−1 439 à 1 439 ; sous-lot 9d, question Q6) : jour de SENTBEFORE, SENTON et SENTSINCE et date d'ENVELOPE dans le fuseau de l'en-tête ; absent sans date (ou décalage d'un jour ou plus : date lue en UTC)";

DEFINE FIELD OVERWRITE size ON TABLE mail_message
    TYPE int
    READONLY
    ASSERT $value >= 0
    COMMENT "Taille du message en clair, en octets (celle du contenu)";

DEFINE FIELD OVERWRITE seen ON TABLE mail_message TYPE bool DEFAULT false COMMENT "\\Seen ($seen)";
DEFINE FIELD OVERWRITE answered ON TABLE mail_message TYPE bool DEFAULT false COMMENT "\\Answered ($answered)";
DEFINE FIELD OVERWRITE flagged ON TABLE mail_message TYPE bool DEFAULT false COMMENT "\\Flagged ($flagged)";
DEFINE FIELD OVERWRITE deleted ON TABLE mail_message TYPE bool DEFAULT false COMMENT "\\Deleted (à effacer)";
DEFINE FIELD OVERWRITE draft ON TABLE mail_message TYPE bool DEFAULT false COMMENT "\\Draft ($draft)";

DEFINE FIELD OVERWRITE keywords ON TABLE mail_message
    TYPE array<string>
    DEFAULT []
    ASSERT array::len($value) <= 1000
    COMMENT "Mots-clés (IMAP, JMAP), en minuscules, triés et sans doublon ; libellés compris";

DEFINE FIELD OVERWRITE message_id ON TABLE mail_message
    TYPE option<string>
    READONLY
    ASSERT $value IS NONE OR string::len($value) <= 2048
    COMMENT "Message-ID sans chevrons (rattachement des fils)";

DEFINE FIELD OVERWRITE base_subject ON TABLE mail_message
    TYPE option<string>
    READONLY
    ASSERT $value IS NONE OR string::len($value) <= 16384
    COMMENT "Sujet de base (RFC 5256 §2.1)";

-- Clés de tri (SORT d'IMAP, RFC 5256 §3 et RFC 5957 ; plan du lot 9, §5.2, décision R6) : calculées
-- par lyxal_mail_proto à la lecture du message, recopiées par la copie et le déplacement, jamais
-- changées ; 64 caractères au plus (64 octets, coupés à une limite de caractère, en Rust) ; une
-- clé absente se trie comme la chaîne vide. Le sujet trie sur base_subject ; la date sur sent_at,
-- et la date interne à défaut.
DEFINE FIELD OVERWRITE sort_from ON TABLE mail_message
    TYPE option<string>
    READONLY
    ASSERT $value IS NONE OR (string::len($value) >= 1 AND string::len($value) <= 64)
    COMMENT "SORT FROM : partie locale de la première adresse de From, en minuscules ASCII";

DEFINE FIELD OVERWRITE sort_to ON TABLE mail_message
    TYPE option<string>
    READONLY
    ASSERT $value IS NONE OR (string::len($value) >= 1 AND string::len($value) <= 64)
    COMMENT "SORT TO : partie locale de la première adresse de To, en minuscules ASCII";

DEFINE FIELD OVERWRITE sort_cc ON TABLE mail_message
    TYPE option<string>
    READONLY
    ASSERT $value IS NONE OR (string::len($value) >= 1 AND string::len($value) <= 64)
    COMMENT "SORT CC : partie locale de la première adresse de Cc, en minuscules ASCII";

DEFINE FIELD OVERWRITE sort_display_from ON TABLE mail_message
    TYPE option<string>
    READONLY
    ASSERT $value IS NONE OR (string::len($value) >= 1 AND string::len($value) <= 64)
    COMMENT "SORT DISPLAYFROM (RFC 5957) : nom affiché de la première adresse de From, sinon l'adresse, en minuscules";

DEFINE FIELD OVERWRITE sort_display_to ON TABLE mail_message
    TYPE option<string>
    READONLY
    ASSERT $value IS NONE OR (string::len($value) >= 1 AND string::len($value) <= 64)
    COMMENT "SORT DISPLAYTO (RFC 5957) : nom affiché de la première adresse de To, sinon l'adresse, en minuscules";

DEFINE FIELD OVERWRITE subject_reply ON TABLE mail_message
    TYPE bool
    DEFAULT false
    READONLY
    COMMENT "Le sujet portait une marque de réponse ou de transfert (Re:, Fwd:, (fwd), [fwd: …] ; RFC 5256 §2.1) : réunion des fils par le sujet de THREAD=REFERENCES (étape 6)";

DEFINE FIELD OVERWRITE has_attachment ON TABLE mail_message
    TYPE bool
    DEFAULT false
    READONLY
    COMMENT "Le message porte au moins une pièce jointe";

DEFINE FIELD OVERWRITE envelope ON TABLE mail_message
    TYPE option<object>
    READONLY
    COMMENT "Enveloppe (IMAP ENVELOPE, JMAP) : date, sujet, adresses, Message-ID, In-Reply-To, References ; facultative";

DEFINE FIELD OVERWRITE envelope.date ON TABLE mail_message TYPE option<datetime> COMMENT "En-tête Date";
DEFINE FIELD OVERWRITE envelope.subject ON TABLE mail_message TYPE option<string> ASSERT $value IS NONE OR string::len($value) <= 16384 COMMENT "Sujet décodé";
DEFINE FIELD OVERWRITE envelope.message_id ON TABLE mail_message TYPE option<string> ASSERT $value IS NONE OR string::len($value) <= 2048 COMMENT "Message-ID sans chevrons";
DEFINE FIELD OVERWRITE envelope.in_reply_to ON TABLE mail_message TYPE option<array<string>> ASSERT $value IS NONE OR array::len($value) <= 100 COMMENT "In-Reply-To, sans chevrons";
DEFINE FIELD OVERWRITE envelope.in_reply_to[*] ON TABLE mail_message TYPE string ASSERT string::len($value) <= 2048;
DEFINE FIELD OVERWRITE envelope.references ON TABLE mail_message TYPE option<array<string>> ASSERT $value IS NONE OR array::len($value) <= 1000 COMMENT "References, sans chevrons, du plus ancien au plus récent";
DEFINE FIELD OVERWRITE envelope.references[*] ON TABLE mail_message TYPE string ASSERT string::len($value) <= 2048;

DEFINE FIELD OVERWRITE envelope.from ON TABLE mail_message TYPE option<array<object>> ASSERT $value IS NONE OR array::len($value) <= 1000 COMMENT "Adresses de From (1 000 au plus)";
DEFINE FIELD OVERWRITE envelope.from[*] ON TABLE mail_message TYPE object;
DEFINE FIELD OVERWRITE envelope.from[*].name ON TABLE mail_message TYPE option<string> ASSERT $value IS NONE OR string::len($value) <= 2048;
DEFINE FIELD OVERWRITE envelope.from[*].address ON TABLE mail_message TYPE option<string> ASSERT $value IS NONE OR string::len($value) <= 2048;
DEFINE FIELD OVERWRITE envelope.from[*].group ON TABLE mail_message TYPE option<string> ASSERT $value IS NONE OR string::len($value) <= 2048;

DEFINE FIELD OVERWRITE envelope.sender ON TABLE mail_message TYPE option<array<object>> ASSERT $value IS NONE OR array::len($value) <= 1000 COMMENT "Adresses de Sender (1 000 au plus)";
DEFINE FIELD OVERWRITE envelope.sender[*] ON TABLE mail_message TYPE object;
DEFINE FIELD OVERWRITE envelope.sender[*].name ON TABLE mail_message TYPE option<string> ASSERT $value IS NONE OR string::len($value) <= 2048;
DEFINE FIELD OVERWRITE envelope.sender[*].address ON TABLE mail_message TYPE option<string> ASSERT $value IS NONE OR string::len($value) <= 2048;
DEFINE FIELD OVERWRITE envelope.sender[*].group ON TABLE mail_message TYPE option<string> ASSERT $value IS NONE OR string::len($value) <= 2048;

DEFINE FIELD OVERWRITE envelope.reply_to ON TABLE mail_message TYPE option<array<object>> ASSERT $value IS NONE OR array::len($value) <= 1000 COMMENT "Adresses de Reply-To (1 000 au plus)";
DEFINE FIELD OVERWRITE envelope.reply_to[*] ON TABLE mail_message TYPE object;
DEFINE FIELD OVERWRITE envelope.reply_to[*].name ON TABLE mail_message TYPE option<string> ASSERT $value IS NONE OR string::len($value) <= 2048;
DEFINE FIELD OVERWRITE envelope.reply_to[*].address ON TABLE mail_message TYPE option<string> ASSERT $value IS NONE OR string::len($value) <= 2048;
DEFINE FIELD OVERWRITE envelope.reply_to[*].group ON TABLE mail_message TYPE option<string> ASSERT $value IS NONE OR string::len($value) <= 2048;

DEFINE FIELD OVERWRITE envelope.to ON TABLE mail_message TYPE option<array<object>> ASSERT $value IS NONE OR array::len($value) <= 1000 COMMENT "Adresses de To (1 000 au plus)";
DEFINE FIELD OVERWRITE envelope.to[*] ON TABLE mail_message TYPE object;
DEFINE FIELD OVERWRITE envelope.to[*].name ON TABLE mail_message TYPE option<string> ASSERT $value IS NONE OR string::len($value) <= 2048;
DEFINE FIELD OVERWRITE envelope.to[*].address ON TABLE mail_message TYPE option<string> ASSERT $value IS NONE OR string::len($value) <= 2048;
DEFINE FIELD OVERWRITE envelope.to[*].group ON TABLE mail_message TYPE option<string> ASSERT $value IS NONE OR string::len($value) <= 2048;

DEFINE FIELD OVERWRITE envelope.cc ON TABLE mail_message TYPE option<array<object>> ASSERT $value IS NONE OR array::len($value) <= 1000 COMMENT "Adresses de Cc (1 000 au plus)";
DEFINE FIELD OVERWRITE envelope.cc[*] ON TABLE mail_message TYPE object;
DEFINE FIELD OVERWRITE envelope.cc[*].name ON TABLE mail_message TYPE option<string> ASSERT $value IS NONE OR string::len($value) <= 2048;
DEFINE FIELD OVERWRITE envelope.cc[*].address ON TABLE mail_message TYPE option<string> ASSERT $value IS NONE OR string::len($value) <= 2048;
DEFINE FIELD OVERWRITE envelope.cc[*].group ON TABLE mail_message TYPE option<string> ASSERT $value IS NONE OR string::len($value) <= 2048;

DEFINE FIELD OVERWRITE envelope.bcc ON TABLE mail_message TYPE option<array<object>> ASSERT $value IS NONE OR array::len($value) <= 1000 COMMENT "Adresses de Bcc (1 000 au plus)";
DEFINE FIELD OVERWRITE envelope.bcc[*] ON TABLE mail_message TYPE object;
DEFINE FIELD OVERWRITE envelope.bcc[*].name ON TABLE mail_message TYPE option<string> ASSERT $value IS NONE OR string::len($value) <= 2048;
DEFINE FIELD OVERWRITE envelope.bcc[*].address ON TABLE mail_message TYPE option<string> ASSERT $value IS NONE OR string::len($value) <= 2048;
DEFINE FIELD OVERWRITE envelope.bcc[*].group ON TABLE mail_message TYPE option<string> ASSERT $value IS NONE OR string::len($value) <= 2048;

DEFINE FIELD OVERWRITE structure ON TABLE mail_message
    TYPE option<object> FLEXIBLE
    READONLY
    COMMENT "Structure MIME (types, paramètres, noms de fichiers, tailles, lignes, positions dans le fichier) produite par lyxal_mail_proto, profondeur et nombre de parties bornés ; facultative";

DEFINE FIELD OVERWRITE created_at ON TABLE mail_message
    TYPE datetime
    DEFAULT time::now()
    READONLY
    COMMENT "Création";

DEFINE FIELD OVERWRITE updated_at ON TABLE mail_message
    TYPE datetime
    VALUE time::now()
    COMMENT "Dernière modification";

DEFINE INDEX OVERWRITE mail_message_uid ON TABLE mail_message FIELDS mailbox, uid UNIQUE;
DEFINE INDEX OVERWRITE mail_message_deleted ON TABLE mail_message FIELDS mailbox, deleted;
DEFINE INDEX OVERWRITE mail_message_mailbox_modseq ON TABLE mail_message FIELDS mailbox, modseq;
DEFINE INDEX OVERWRITE mail_message_seen ON TABLE mail_message FIELDS mailbox, seen;
DEFINE INDEX OVERWRITE mail_message_account_modseq ON TABLE mail_message FIELDS account, modseq;
DEFINE INDEX OVERWRITE mail_message_email ON TABLE mail_message FIELDS account, email_id UNIQUE;
DEFINE INDEX OVERWRITE mail_message_thread ON TABLE mail_message FIELDS account, thread;
DEFINE INDEX OVERWRITE mail_message_message_id ON TABLE mail_message FIELDS account, message_id;
DEFINE INDEX OVERWRITE mail_message_mailbox_order ON TABLE mail_message FIELDS mailbox_order;
DEFINE INDEX OVERWRITE mail_message_account_order ON TABLE mail_message FIELDS account_order;
DEFINE INDEX OVERWRITE mail_message_content ON TABLE mail_message FIELDS content;
