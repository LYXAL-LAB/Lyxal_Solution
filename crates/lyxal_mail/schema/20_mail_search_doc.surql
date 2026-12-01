-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- TABLE  : mail_search_doc
-- MODULE : lyxal_mail
-- RÔLE   : Document de l'index plein texte d'un contenu : jetons opaques du compte
-- ============================================================================
-- Lot 9 (plan du lot 9, §3.6, décisions R1, R2, R4). Une fiche par contenu (fichier .eml d'un
-- compte), d'identifiant mail_search_doc:⟨<clé du contenu>⟩, créée par l'événement du contenu
-- dans la transaction qui le crée (fn::mail_counters_apply), retirée avec lui (REFERENCE ON
-- DELETE CASCADE) ; une copie ou un déplacement ne crée aucune fiche. Elle porte :
--
-- * messages : identifiants des messages qui lisent le contenu (mail_message:⟨<clé du dossier>_
--   <10^10 + UID>⟩), tenus par l'événement des messages ; un jeton trouvé devient un UID du
--   dossier par cette liste (préfixe du dossier, UID lu dans la clé), sans IN (mesure du plan,
--   §3.2). Vérifié au sous-lot 9a : une mise à jour de messages seul ne fait pas recalculer
--   l'index de terms (banc scripts/bench/mailbox, --fulltext-body), la liste reste donc ici ;
-- * terms : jetons opaques du compte séparés par des espaces, calculés en Rust (sous-lot 9b :
--   HMAC-SHA256 de champ ‖ 0x00 ‖ terme sous la clé de recherche du compte, tronqué à 80 bits,
--   base32 en minuscules, 16 caractères) ; aucun mot lisible n'est rangé ;
-- * state : pending (à indexer, ou réindexation demandée), indexed (jetons de la version
--   version), failed (trois essais en échec), skipped (contenu protégé autrement que par la
--   plateforme : jamais indexé, plan §3.7) ; états comptés à la demande par fn::mail_search_status, sans compteur tenu.
--
-- Lecture par la règle allégée commune aux tables des messages (même texte que mail_message :
-- titulaire dans son organisation avec mail.mailbox.access, ou compte de service) : la recherche
-- lit les fiches du compte au nom de l'utilisateur. Aucune création ni suppression directe (fiche
-- tenue par les événements ; la session système passe outre) ; mise à jour par le compte de
-- service (mail.worker : écriture des jetons, réservation, réindexation), sous la garde de la
-- table, contrôlée fiche par fiche par la même règle allégée réduite au compte de service (les
-- fonctions publiques contrôlent fn::mail_can une fois par appel ; banc du sous-lot 9a :
-- fn::mail_can évalué sur chaque fiche d'une réservation de 500 coûtait 1,6 ms par fiche). Le
-- fichier et la taille du contenu sont recopiés sur la fiche : la réservation ne lit pas les
-- fiches des contenus (leur permission évalue fn::mail_can, 2,7 ms par fiche). L'exploitation de l'installation (mail.installation.manage) ne lit ni n'écrit ces fiches :
-- la réindexation passe par le compte de service ou la session système de l'hôte.

DEFINE ANALYZER OVERWRITE mail_search_opaque
    TOKENIZERS blank
    COMMENT "Jetons opaques de l'index plein texte du courrier : découpés aux espaces, sans filtre (découpage, normalisation et racines faits en Rust avant le calcul des jetons)";

DEFINE TABLE OVERWRITE mail_search_doc
    TYPE NORMAL
    SCHEMAFULL
    PERMISSIONS
        FOR select WHERE type::is_record($auth, "auth_session") AND $auth.state = "active" AND $auth.expires_at > time::now() AND $auth.idle_expires_at > time::now()
            AND ((owner IS NOT NONE AND $auth.identity = owner AND $auth.organization = tenant AND $token.permissions CONTAINS "mail.mailbox.access") OR $token.permissions CONTAINS "mail.worker")
            AND ($auth.identity ?? $auth.application).state = "active"
            AND (($auth.identity ?? $auth.application).not_before IS NONE OR $auth.created_at >= ($auth.identity ?? $auth.application).not_before)
            AND type::is_int($token.pv) AND $token.pv >= ($auth.identity ?? $auth.application).permissions_version
        FOR create, delete NONE
        FOR update WHERE type::is_record($auth, "auth_session") AND $auth.state = "active" AND $auth.expires_at > time::now() AND $auth.idle_expires_at > time::now()
            AND $token.permissions CONTAINS "mail.worker"
            AND ($auth.identity ?? $auth.application).state = "active"
            AND (($auth.identity ?? $auth.application).not_before IS NONE OR $auth.created_at >= ($auth.identity ?? $auth.application).not_before)
            AND type::is_int($token.pv) AND $token.pv >= ($auth.identity ?? $auth.application).permissions_version
    COMMENT "Document de l'index plein texte d'un contenu : jetons opaques du compte, messages qui le lisent, état de l'indexation";

DEFINE FIELD OVERWRITE tenant ON TABLE mail_search_doc
    TYPE record<auth_organization>
    REFERENCE ON DELETE CASCADE
    READONLY
    COMMENT "Organisation du compte";

DEFINE FIELD OVERWRITE account ON TABLE mail_search_doc
    TYPE record<mail_account>
    REFERENCE ON DELETE CASCADE
    READONLY
    COMMENT "Compte (les jetons sont propres à sa clé de recherche)";

DEFINE FIELD OVERWRITE owner ON TABLE mail_search_doc
    TYPE option<record<auth_identity>>
    READONLY
    COMMENT "Titulaire du compte à la création, recopié de mail_account.identity (garde) : clé de la règle de lecture par fiche";

DEFINE FIELD OVERWRITE content ON TABLE mail_search_doc
    TYPE record<mail_content>
    REFERENCE ON DELETE CASCADE
    READONLY
    COMMENT "Contenu indexé ; la fiche part avec lui";

DEFINE FIELD OVERWRITE protection ON TABLE mail_search_doc
    TYPE string
    READONLY
    ASSERT $value IN ["platform", "openpgp", "client"]
    COMMENT "Protection du contenu, recopiée (garde) : seul un contenu platform est indexé, les autres restent skipped";

DEFINE FIELD OVERWRITE file ON TABLE mail_search_doc
    TYPE option<record<storage_object>>
    COMMENT "Fichier du contenu tant qu'il est stocké (recopié par l'événement du contenu, NONE avant l'écriture et après la libération) : le worker réserve et lit sans passer par la fiche du contenu";

DEFINE FIELD OVERWRITE size ON TABLE mail_search_doc
    TYPE int
    READONLY
    ASSERT $value >= 0
    COMMENT "Taille du message en clair, recopiée du contenu (garde)";

DEFINE FIELD OVERWRITE messages ON TABLE mail_search_doc
    TYPE array<record<mail_message>>
    DEFAULT []
    COMMENT "Messages qui lisent le contenu (copies dans le compte), tenus par l'événement des messages ; UID et dossier lus dans leur clé";

DEFINE FIELD OVERWRITE state ON TABLE mail_search_doc
    TYPE string
    DEFAULT "pending"
    ASSERT $value IN ["pending", "indexed", "failed", "skipped"]
    COMMENT "État : pending (à indexer), indexed (jetons de la version version), failed (trois essais en échec), skipped (contenu non platform)";

DEFINE FIELD OVERWRITE version ON TABLE mail_search_doc
    TYPE int
    DEFAULT 0
    ASSERT $value >= 0
    COMMENT "Version du découpage des jetons rangés (0 : jamais indexé) ; ne recule jamais (garde)";

DEFINE FIELD OVERWRITE terms ON TABLE mail_search_doc
    TYPE string
    DEFAULT ""
    ASSERT string::len($value) <= 4194304
    COMMENT "Jetons opaques du compte (16 caractères base32 en minuscules), séparés par une espace ; vide tant que le contenu n'est pas indexé ; 4 Mio au plus";

DEFINE FIELD OVERWRITE truncated ON TABLE mail_search_doc
    TYPE bool
    DEFAULT false
    COMMENT "Texte indexé tronqué (1 Mio de texte par message au plus, plan §3.6.2)";

DEFINE FIELD OVERWRITE extracted ON TABLE mail_search_doc
    TYPE { read: int, unread: int, unreadable: int }
    DEFAULT { read: 0, unread: 0, unreadable: 0 }
    COMMENT "Pièces jointes : lues, non lues (bornes), illisibles (format inconnu, chiffré, en échec)";

DEFINE FIELD OVERWRITE attempts ON TABLE mail_search_doc
    TYPE int
    DEFAULT 0
    ASSERT $value >= 0
    COMMENT "Réservations par le worker depuis la dernière indexation réussie (failed à la troisième en échec)";

DEFINE FIELD OVERWRITE failure ON TABLE mail_search_doc
    TYPE option<string>
    ASSERT $value IS NONE OR string::len($value) <= 64
    COMMENT "Raison du dernier échec, mot court sans donnée du message (unreadable, timeout, decrypt…)";

DEFINE FIELD OVERWRITE claim ON TABLE mail_search_doc
    TYPE option<string>
    COMMENT "Jeton de la réservation en cours (UUID v7), tiré par fn::mail_search_pending ; exigé pour écrire tant que le bail court";

DEFINE FIELD OVERWRITE lease_until ON TABLE mail_search_doc
    TYPE option<datetime>
    COMMENT "Fin du bail de la réservation, ou date avant laquelle un contenu en échec n'est pas repris";

DEFINE FIELD OVERWRITE indexed_at ON TABLE mail_search_doc
    TYPE option<datetime>
    COMMENT "Dernière écriture des jetons";

DEFINE FIELD OVERWRITE created_at ON TABLE mail_search_doc
    TYPE datetime
    DEFAULT time::now()
    READONLY
    COMMENT "Création";

DEFINE FIELD OVERWRITE updated_at ON TABLE mail_search_doc
    TYPE datetime
    VALUE time::now()
    COMMENT "Dernière modification";

-- Table créée vide (une installation neuve) : l'index se construit au fil des écritures
DEFINE INDEX OVERWRITE mail_search_terms ON TABLE mail_search_doc FIELDS terms FULLTEXT ANALYZER mail_search_opaque BM25;
DEFINE INDEX OVERWRITE mail_search_doc_state ON TABLE mail_search_doc FIELDS state, version;
DEFINE INDEX OVERWRITE mail_search_doc_account ON TABLE mail_search_doc FIELDS account, state, version;
