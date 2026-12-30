-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- TABLE  : mail_account
-- MODULE : lyxal_mail
-- RÔLE   : Compte de courrier d'un membre d'une organisation
-- ============================================================================
-- Un compte par identité et par organisation. Il porte les compteurs du compte, tenus par les
-- événements de lyxal_mail dans la transaction de chaque écriture (events/mail_guards.surql),
-- quelle qu'en soit l'origine : nombre de messages, volume, numéro de modification (un par compte,
-- décision M6, modèle de Mox), prochaine UIDVALIDITY, plancher des changements, nombre de dossiers
-- et d'adresses. Ces compteurs ne s'écrivent pas directement (permission du compte de service).
-- Le titulaire de la boîte ne modifie que la date du premier dépassement de quota (publication de
-- mail.quota.exceeded) ; l'administrateur, l'état, le quota et l'adresse principale. La clé de
-- recherche de l'index plein texte (lot 9) ne s'écrit que par le compte de service. Identité
-- supprimée : le compte passe à deleting (événement), puis la maintenance le purge (M12).

DEFINE TABLE OVERWRITE mail_account
    TYPE NORMAL
    SCHEMAFULL
    PERMISSIONS
        FOR select WHERE fn::mail_can({ action: "mailbox", tenant: tenant, identity: identity }) OR fn::mail_can({ action: "manage", tenant: tenant })
            OR fn::mail_can({ action: "sender", tenant: tenant, identity: identity })
        FOR create WHERE fn::mail_can({ action: "manage", tenant: tenant })
        FOR update WHERE fn::mail_can({ action: "mailbox", tenant: tenant, identity: identity }) OR fn::mail_can({ action: "manage", tenant: tenant })
        FOR delete WHERE fn::mail_can({ action: "worker" })
    COMMENT "Compte de courrier d'un membre d'une organisation";

DEFINE FIELD OVERWRITE tenant ON TABLE mail_account
    TYPE record<auth_organization>
    REFERENCE ON DELETE CASCADE
    READONLY
    COMMENT "Organisation";

DEFINE FIELD OVERWRITE identity ON TABLE mail_account
    TYPE option<record<auth_identity>>
    REFERENCE ON DELETE UNSET
    PERMISSIONS FOR update WHERE fn::mail_can({ action: "manage", tenant: tenant }) OR fn::mail_can({ action: "worker" })
    COMMENT "Identité titulaire ; retirée avec l'identité (le compte passe alors à deleting) ; jamais changée pour une autre (garde)";

DEFINE FIELD OVERWRITE state ON TABLE mail_account
    TYPE string
    DEFAULT "active"
    ASSERT $value IN ["active", "disabled", "deleting"]
    PERMISSIONS FOR update WHERE fn::mail_can({ action: "manage", tenant: tenant }) OR fn::mail_can({ action: "worker" })
    COMMENT "État : active, disabled (aucune écriture, aucune remise), deleting (adresses retirées, purge par la maintenance)";

DEFINE FIELD OVERWRITE primary_address ON TABLE mail_account
    TYPE option<record<mail_address>>
    PERMISSIONS FOR update WHERE fn::mail_can({ action: "manage", tenant: tenant }) OR fn::mail_can({ action: "worker" })
    COMMENT "Adresse principale (ne se retire pas tant que le compte existe)";

DEFINE FIELD OVERWRITE quota_bytes ON TABLE mail_account
    TYPE option<int>
    ASSERT $value IS NONE OR $value >= 0
    PERMISSIONS FOR update WHERE fn::mail_can({ action: "manage", tenant: tenant }) OR fn::mail_can({ action: "worker" })
    COMMENT "Quota du compte, en octets (NONE : celui des réglages de l'organisation)";

DEFINE FIELD OVERWRITE quota_exceeded_at ON TABLE mail_account
    TYPE option<datetime>
    COMMENT "Premier dépôt refusé pour quota depuis le dernier passage sous le quota (publie mail.quota.exceeded) ; effacé quand le volume repasse sous le quota";

DEFINE FIELD OVERWRITE message_count ON TABLE mail_account
    TYPE int
    DEFAULT 0
    PERMISSIONS FOR update WHERE fn::mail_can({ action: "worker" })
    COMMENT "Nombre de messages (ressource MESSAGE), tenu par les événements";

DEFINE FIELD OVERWRITE used_bytes ON TABLE mail_account
    TYPE int
    DEFAULT 0
    PERMISSIONS FOR update WHERE fn::mail_can({ action: "worker" })
    COMMENT "Volume des messages, en octets (ressource STORAGE ; une copie compte à nouveau), messages retenus en quarantaine compris (lot 11), tenu par les événements";

DEFINE FIELD OVERWRITE quarantine_count ON TABLE mail_account
    TYPE int
    DEFAULT 0
    PERMISSIONS FOR update WHERE fn::mail_can({ action: "worker" })
    COMMENT "Nombre de messages retenus en quarantaine et non libérés (lot 11), tenu par les événements : seul nombre que voit l'administrateur (décision M11)";

DEFINE FIELD OVERWRITE quarantine_oldest ON TABLE mail_account
    TYPE option<datetime>
    PERMISSIONS FOR update WHERE fn::mail_can({ action: "worker" })
    COMMENT "Réception du plus ancien message retenu et non libéré (NONE : aucun), tenue par les événements";

DEFINE FIELD OVERWRITE modseq ON TABLE mail_account
    TYPE int
    DEFAULT 0
    PERMISSIONS FOR update WHERE fn::mail_can({ action: "worker" })
    COMMENT "Dernier numéro de modification du compte (MODSEQ IMAP, état JMAP), avancé par les événements";

DEFINE FIELD OVERWRITE uid_validity_next ON TABLE mail_account
    TYPE int
    DEFAULT 1
    PERMISSIONS FOR update WHERE fn::mail_can({ action: "worker" })
    COMMENT "UIDVALIDITY du prochain dossier créé (un dossier recréé sous un ancien nom en reçoit une plus grande)";

DEFINE FIELD OVERWRITE changes_floor ON TABLE mail_account
    TYPE int
    DEFAULT 0
    PERMISSIONS FOR update WHERE fn::mail_can({ action: "worker" })
    COMMENT "Plus haut numéro de modification des effacements purgés : une synchronisation plus ancienne est refusée (MAIL_CHANGES_TOO_OLD)";

DEFINE FIELD OVERWRITE mailbox_count ON TABLE mail_account
    TYPE int
    DEFAULT 0
    PERMISSIONS FOR update WHERE fn::mail_can({ action: "worker" })
    COMMENT "Nombre de dossiers, tenu par les événements";

DEFINE FIELD OVERWRITE address_count ON TABLE mail_account
    TYPE int
    DEFAULT 0
    PERMISSIONS FOR update WHERE fn::mail_can({ action: "worker" })
    COMMENT "Nombre d'adresses du compte (hors alias), tenu par les événements";

-- États JMAP (sous-lot 12a) : type d'objet littéral, écrit dans la même mise à jour que modseq
DEFINE FIELD OVERWRITE states ON TABLE mail_account
    TYPE { mailbox: int, email: int, thread: int, delivery: int }
    DEFAULT { mailbox: 0, email: 0, thread: 0, delivery: 0 }
    PERMISSIONS FOR update WHERE fn::mail_can({ action: "worker" })
    COMMENT "États JMAP du compte (RFC 8620 §5.1, sous-lot 12a) : dernier numéro de modification (modseq) qui a changé chaque type, tenus par les événements dans l'écriture qui avance modseq : mailbox (dossiers et leurs compteurs), email (messages), thread (fils : apparition ou disparition d'un message ; un déplacement l'avance sans changer aucun fil), delivery (message remis, RFC 8621 §1.5)";

-- Index plein texte (lot 9) : clé de recherche du compte. Aucun compteur des documents de l'index
-- sur le compte : les réservations de contenus (remise en parallèle) et les écritures des jetons
-- se heurteraient aux remises sur cette fiche (banc du sous-lot 9a) ; l'état se compte à la
-- demande (fn::mail_search_status). Type d'objet littéral, sans champs imbriqués définis (un
-- champ imbriqué défini ferait poser un objet vide par toute mise à jour du compte)
DEFINE FIELD OVERWRITE search_key ON TABLE mail_account
    TYPE option<{ sealed: string, key_id: string, created_at: datetime }>
    PERMISSIONS FOR update WHERE fn::mail_can({ action: "worker" })
    COMMENT "Clé de recherche du compte (HMAC de 32 octets) scellée en enc:v2 par la clé « fichiers » de l'organisation (lyxal_secrets), clé qui la scelle (key_id, pour le rescellement), création ; posée une fois par fn::mail_search_key_set, jamais retirée ni remplacée par une autre (garde : seul un rescellement change sealed et key_id) ; lisible par le titulaire, inutilisable sans la clé maîtresse de l'hôte";

DEFINE FIELD OVERWRITE created_at ON TABLE mail_account
    TYPE datetime
    DEFAULT time::now()
    READONLY
    COMMENT "Création";

DEFINE FIELD OVERWRITE updated_at ON TABLE mail_account
    TYPE datetime
    VALUE time::now()
    COMMENT "Dernière modification";

DEFINE INDEX OVERWRITE mail_account_identity ON TABLE mail_account FIELDS tenant, identity UNIQUE;
DEFINE INDEX OVERWRITE mail_account_state ON TABLE mail_account FIELDS state;
