-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- TABLE  : mail_spam_sample
-- MODULE : lyxal_mail
-- RÔLE   : Échantillons d'apprentissage anti-spam : un message jugé sain ou indésirable par un compte
-- ============================================================================
-- Lot 11 (plan du lot 11, §4.5, §8.1, décisions J1, J6, J15, J16). Une fiche par compte et par
-- contenu, d'identifiant mail_spam_sample:⟨<clé du compte>_<clé du contenu>⟩
-- (fn::mail_spam_sample_key) : la dernière étiquette l'emporte (un message mis dans Junk puis
-- ressorti devient sain). Écrite dans la transaction du geste (déplacement, copie, mot-clé,
-- retour : fn::mail_spam_learn) ou de l'inscription (réponse à un message envoyé) ; le worker
-- d'entraînement la réserve sous bail (fn::mail_spam_sample_claim), lit et déchiffre le contenu,
-- range les traits hachés à clé (vecteur creux, jamais un mot en clair) et les identités de
-- réputation qu'il a comptées (fn::mail_spam_sample_record). Le contenu est lié par REFERENCE ON
-- DELETE CASCADE : un message effacé efface son échantillon au retrait de son contenu ; échéance
-- de 180 jours après la dernière étiquette (fn::mail_delivery_purge). Lecture et écriture : le
-- titulaire du compte (geste, sous la garde : étiquette, source, état pending seulement), le
-- compte de service ; suppression : compte de service, administrateur (remise à zéro du
-- modèle). Compteurs du modèle de l'organisation tenus par la garde. Message reçu sur une adresse
-- piège (source trap, décision J18) : fiche sans compte ni contenu, d'identifiant
-- mail_spam_sample:⟨trap_<clé de l'organisation>_<empreinte du message>⟩, écrite par le compte de
-- service avec ses traits (fn::mail_spam_trap_record) : le message lui-même n'est jamais gardé.

DEFINE TABLE OVERWRITE mail_spam_sample
    TYPE NORMAL
    SCHEMAFULL
    PERMISSIONS
        FOR select, create, update WHERE fn::mail_can({ action: "mailbox", tenant: tenant, account: account })
        FOR delete WHERE fn::mail_can({ action: "worker" }) OR fn::mail_can({ action: "manage", tenant: tenant })
    COMMENT "Échantillons d'apprentissage anti-spam : un message jugé sain ou indésirable par un compte";

DEFINE FIELD OVERWRITE tenant ON TABLE mail_spam_sample
    TYPE record<auth_organization>
    REFERENCE ON DELETE CASCADE
    READONLY
    COMMENT "Organisation du compte";

DEFINE FIELD OVERWRITE account ON TABLE mail_spam_sample
    TYPE option<record<mail_account>>
    REFERENCE ON DELETE CASCADE
    READONLY
    COMMENT "Compte qui a jugé le message ; NONE : message reçu sur une adresse piège (source trap)";

DEFINE FIELD OVERWRITE content ON TABLE mail_spam_sample
    TYPE option<record<mail_content>>
    REFERENCE ON DELETE CASCADE
    READONLY
    COMMENT "Contenu du message jugé (même compte) ; son retrait emporte l'échantillon ; NONE pour une adresse piège (message jamais gardé)";

DEFINE FIELD OVERWRITE label ON TABLE mail_spam_sample
    TYPE "ham" | "spam"
    COMMENT "Étiquette : ham (sain), spam (indésirable) ; la dernière l'emporte";

DEFINE FIELD OVERWRITE source ON TABLE mail_spam_sample
    TYPE "move" | "copy" | "keyword" | "feedback" | "reply" | "release" | "trap"
    COMMENT "Geste qui a posé l'étiquette : move (déplacement vers ou hors de Junk), copy (copie vers Junk), keyword ($junk, $notjunk et leurs formes de Thunderbird), feedback (fn::mail_spam_feedback), reply (réponse reçue à un message envoyé, décision J6), release (libération d'une quarantaine), trap (message reçu sur une adresse piège, décision J18)";

DEFINE FIELD OVERWRITE state ON TABLE mail_spam_sample
    TYPE "pending" | "trained"
    DEFAULT "pending"
    COMMENT "pending : à apprendre (nouveau, ou étiquette changée) ; trained : appris par le modèle de l'organisation";

DEFINE FIELD OVERWRITE features ON TABLE mail_spam_sample
    TYPE option<bytes>
    ASSERT $value IS NONE OR bytes::len($value) <= 262144
    COMMENT "Traits hachés à clé du message (vecteur creux, 256 Kio au plus), rangés par le worker : servent aux réentraînements sans relire le contenu ; absent tant que le worker ne l'a pas lu";

DEFINE FIELD OVERWRITE reputation ON TABLE mail_spam_sample
    TYPE array<{ hash: string, kind: "from" | "from_domain" | "from_org" | "dkim" | "spf" | "ip" }>
    DEFAULT []
    ASSERT array::len($value) <= 8 AND array::all($value, |$r| string::len($r.hash) = 32 AND string::is_hexadecimal($r.hash) AND $r.hash == string::lowercase($r.hash))
    COMMENT "Identités de réputation du message (empreintes HMAC tronquées à 128 bits, 32 chiffres hexadécimaux en minuscules, 8 au plus) comptées par le worker sous l'étiquette applied";

DEFINE FIELD OVERWRITE applied ON TABLE mail_spam_sample
    TYPE option<"ham" | "spam">
    COMMENT "Étiquette sous laquelle les identités ont été comptées dans mail_spam_reputation (une étiquette changée déplace le compte, jamais deux fois le même)";

DEFINE FIELD OVERWRITE lease ON TABLE mail_spam_sample
    TYPE option<{ node: string, generation: int, until: datetime }>
    COMMENT "Bail du worker qui lit l'échantillon (nœud, génération, échéance)";

DEFINE FIELD OVERWRITE labeled_at ON TABLE mail_spam_sample
    TYPE datetime
    COMMENT "Dernière étiquette posée";

DEFINE FIELD OVERWRITE expires_at ON TABLE mail_spam_sample
    TYPE datetime
    COMMENT "Échéance : dernière étiquette + conservation de l'installation (180 jours par défaut, décision J15)";

DEFINE FIELD OVERWRITE created_at ON TABLE mail_spam_sample
    TYPE datetime
    DEFAULT time::now()
    READONLY
    COMMENT "Première étiquette";

DEFINE FIELD OVERWRITE updated_at ON TABLE mail_spam_sample
    TYPE datetime
    VALUE time::now()
    COMMENT "Dernière modification";

DEFINE INDEX OVERWRITE mail_spam_sample_state ON TABLE mail_spam_sample FIELDS state, labeled_at;
DEFINE INDEX OVERWRITE mail_spam_sample_expires ON TABLE mail_spam_sample FIELDS expires_at;
DEFINE INDEX OVERWRITE mail_spam_sample_account ON TABLE mail_spam_sample FIELDS account;
DEFINE INDEX OVERWRITE mail_spam_sample_tenant ON TABLE mail_spam_sample FIELDS tenant, label, labeled_at;
