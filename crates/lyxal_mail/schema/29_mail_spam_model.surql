-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- TABLE  : mail_spam_model
-- MODULE : lyxal_mail
-- RÔLE   : Fiche du modèle anti-spam d'une organisation (classifieur, clé de hachage, bail)
-- ============================================================================
-- Lot 11 (plan du lot 11, §4.4, §8.1, décisions J1, J10, J16). Une fiche par organisation,
-- d'identifiant mail_spam_model:⟨<clé de l'organisation>⟩ (fn::mail_spam_model_key) : jamais un
-- modèle commun à plusieurs organisations. Les poids sont dans un fichier chiffré de
-- lyxal_storage (object), jamais en base ; la fiche porte la clé HMAC de hachage des traits,
-- scellée par la clé « fichiers » de l'organisation (lyxal_secrets, posée une fois), la version
-- du modèle (croissante : clé du cache des nœuds), les compteurs d'échantillons sains et
-- indésirables (tenus par la garde de mail_spam_sample, quelle que soit l'origine de
-- l'écriture), les dates d'entraînement et le bail de l'entraîneur (génération croissante, garde
-- des écritures d'un entraîneur qui a perdu son bail). Une remise à zéro (fn::mail_spam_model_reset)
-- retire la clé et le fichier courant (rangé dans retired, supprimé par le worker), sans faire
-- reculer la version. Lecture : administrateur de l'organisation (sans la clé ni le bail :
-- permissions des champs ; le fichier n'est rendu par aucune fonction qui lui soit ouverte), compte de service ; écriture : compte de service, et remise à
-- zéro par l'administrateur (garde).

DEFINE TABLE OVERWRITE mail_spam_model
    TYPE NORMAL
    SCHEMAFULL
    PERMISSIONS
        FOR select, update WHERE fn::mail_can({ action: "worker" }) OR fn::mail_can({ action: "manage", tenant: tenant })
        FOR create, delete WHERE fn::mail_can({ action: "worker" })
    COMMENT "Fiche du modèle anti-spam d'une organisation (classifieur, clé de hachage, bail)";

DEFINE FIELD OVERWRITE tenant ON TABLE mail_spam_model
    TYPE record<auth_organization>
    REFERENCE ON DELETE CASCADE
    READONLY
    COMMENT "Organisation du modèle";

DEFINE FIELD OVERWRITE key ON TABLE mail_spam_model
    TYPE option<{ sealed: string, key_id: string, created_at: datetime }>
    PERMISSIONS FOR select WHERE fn::mail_can({ action: "worker" })
    COMMENT "Clé HMAC-SHA256 de 32 octets qui hache les traits et les identités de réputation (décision J16), scellée en enc:v2 par la clé « fichiers » de l'organisation (FileKeys::seal_hmac_key de lyxal_secrets) ; posée une fois (fn::mail_spam_key_set), retirée seulement par une remise à zéro";

DEFINE FIELD OVERWRITE bits ON TABLE mail_spam_model
    TYPE int
    ASSERT $value >= 16 AND $value <= 22
    COMMENT "Taille de la table des poids, en puissance de deux (réglage spam_model_bits de l'installation à la création ou à la remise à zéro)";

DEFINE FIELD OVERWRITE version ON TABLE mail_spam_model
    TYPE int
    DEFAULT 0
    ASSERT $value >= 0
    COMMENT "Version du modèle entraîné (0 : jamais entraîné) ; croissante de un à chaque fichier écrit (fn::mail_spam_model_commit), jamais en recul";

DEFINE FIELD OVERWRITE object ON TABLE mail_spam_model
    TYPE option<record<storage_object>>
    REFERENCE
    COMMENT "Fichier chiffré des poids et de l'état de l'entraîneur (bucket lyxal-mail de l'organisation), que lyxal_storage refuse de supprimer tant qu'il est courant ; absent avant le premier entraînement et après une remise à zéro";

DEFINE FIELD OVERWRITE retired ON TABLE mail_spam_model
    TYPE array<record<storage_object>>
    DEFAULT []
    ASSERT array::len($value) <= 64
    COMMENT "Fichiers remplacés ou retirés par une remise à zéro, à supprimer par le worker (64 au plus)";

DEFINE FIELD OVERWRITE writing ON TABLE mail_spam_model
    TYPE array<{ key: string, at: datetime }>
    DEFAULT []
    ASSERT array::len($value) <= 64 AND array::all($value, |$w| string::starts_with($w.key, "spam-model/"))
    PERMISSIONS FOR select WHERE fn::mail_can({ action: "worker" })
    COMMENT "Fichiers annoncés avant leur écriture (clé dans le bucket lyxal-mail, date ; 64 au plus) et pas encore validés : retirés par la validation de la version ; un arrêt brutal entre l'écriture et la validation y laisse la clé du fichier, que le bail suivant supprime (décision J50)";

DEFINE FIELD OVERWRITE ham_samples ON TABLE mail_spam_model
    TYPE int
    DEFAULT 0
    ASSERT $value >= 0
    PERMISSIONS FOR update WHERE fn::mail_can({ action: "worker" })
    COMMENT "Échantillons sains de l'organisation, tenus par la garde de mail_spam_sample";

DEFINE FIELD OVERWRITE spam_samples ON TABLE mail_spam_model
    TYPE int
    DEFAULT 0
    ASSERT $value >= 0
    PERMISSIONS FOR update WHERE fn::mail_can({ action: "worker" })
    COMMENT "Échantillons indésirables de l'organisation, tenus par la garde de mail_spam_sample";

DEFINE FIELD OVERWRITE trained_at ON TABLE mail_spam_model
    TYPE option<datetime>
    COMMENT "Dernier entraînement (en ligne ou complet)";

DEFINE FIELD OVERWRITE retrained_at ON TABLE mail_spam_model
    TYPE option<datetime>
    COMMENT "Dernier réentraînement complet (depuis le réservoir des échantillons)";

DEFINE FIELD OVERWRITE trained_kind ON TABLE mail_spam_model
    TYPE option<"online" | "full">
    COMMENT "Sorte du dernier entraînement : online (lot d'échantillons nouveaux), full (réentraînement complet)";

DEFINE FIELD OVERWRITE relabeled_at ON TABLE mail_spam_model
    TYPE option<datetime>
    PERMISSIONS FOR update WHERE fn::mail_can({ action: "worker" })
    COMMENT "Dernière étiquette changée d'un échantillon de l'organisation, tenue par la garde de mail_spam_sample : réentraînement complet dû ; levée par le réentraînement qui l'a prise en compte (fn::mail_spam_model_commit)";

DEFINE FIELD OVERWRITE lease ON TABLE mail_spam_model
    TYPE option<{ node: string, generation: int, until: datetime }>
    PERMISSIONS FOR select WHERE fn::mail_can({ action: "worker" })
    COMMENT "Bail de l'entraîneur : nœud, génération (croissante à chaque prise par un autre nœud ou après échéance), échéance";

DEFINE FIELD OVERWRITE lease_generation ON TABLE mail_spam_model
    TYPE int
    DEFAULT 0
    ASSERT $value >= 0
    COMMENT "Dernière génération de bail donnée (jamais en recul, gardée après la levée du bail)";

DEFINE FIELD OVERWRITE reset_at ON TABLE mail_spam_model
    TYPE option<datetime>
    COMMENT "Dernière remise à zéro par l'administrateur (fn::mail_spam_model_reset)";

DEFINE FIELD OVERWRITE created_at ON TABLE mail_spam_model
    TYPE datetime
    DEFAULT time::now()
    READONLY
    COMMENT "Création";

DEFINE FIELD OVERWRITE updated_at ON TABLE mail_spam_model
    TYPE datetime
    VALUE time::now()
    COMMENT "Dernière modification";
