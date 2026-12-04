-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- TABLE  : mail_sieve_seen
-- MODULE : lyxal_mail
-- RÔLE   : Identifiants déjà vus des scripts Sieve d'un compte (duplicate, vacation)
-- ============================================================================
-- Lot 10 (plan du lot 10, §8.1). Une fiche par identifiant déjà vu d'un compte, d'identifiant
-- mail_sieve_seen:⟨<clé du compte>_<empreinte>⟩ : l'empreinte (BLAKE3 tronqué à 128 bits, 32
-- chiffres hexadécimaux, calculée en Rust par lyxal_crypto) couvre l'identifiant du test
-- duplicate (RFC 7352) ou le correspondant et l'identifiant de la réponse d'absence (RFC 5230) ;
-- ni adresse ni sujet ne sont rangés. Lue et réservée pour une remise par son identifiant
-- (fn::mail_sieve_seen_claim, une transaction : de deux remises simultanées, une seule voit
-- l'identifiant non vu), sans index, pour 15 minutes au plus ; échéance de la période posée par
-- l'inscription de la remise (fn::mail_delivery_commit), dans sa transaction ; retirée à son échéance par la maintenance
-- (fn::mail_delivery_purge, index expires_at) et avec le compte (fn::mail_account_purge_step,
-- par lots, index account). Fermée hors session système et compte de service ; garde : organisation et compte
-- immuables, identifiant tiré du compte et de l'empreinte.

DEFINE TABLE OVERWRITE mail_sieve_seen
    TYPE NORMAL
    SCHEMAFULL
    PERMISSIONS
        FOR select, create, update, delete WHERE fn::mail_can({ action: "worker" })
    COMMENT "Identifiants déjà vus des scripts Sieve d'un compte (duplicate, vacation), jusqu'à leur échéance";

DEFINE FIELD OVERWRITE tenant ON TABLE mail_sieve_seen
    TYPE record<auth_organization>
    REFERENCE ON DELETE CASCADE
    READONLY
    COMMENT "Organisation du compte";

DEFINE FIELD OVERWRITE account ON TABLE mail_sieve_seen
    TYPE record<mail_account>
    REFERENCE ON DELETE CASCADE
    READONLY
    COMMENT "Compte dont le script a vu l'identifiant";

DEFINE FIELD OVERWRITE expires_at ON TABLE mail_sieve_seen
    TYPE datetime
    COMMENT "Échéance : au-delà, l'identifiant n'est plus « déjà vu » (période de duplicate ou de vacation)";

DEFINE FIELD OVERWRITE delivery ON TABLE mail_sieve_seen
    TYPE option<string>
    ASSERT $value IS NONE OR (string::len($value) = 64 AND string::is_hexadecimal($value))
    COMMENT "Remise qui a réservé l'identifiant (empreinte de remise, fn::mail_sieve_seen_claim) : vu par toute autre remise jusqu'à l'échéance, non vu par un nouvel essai de la même remise";

DEFINE FIELD OVERWRITE created_at ON TABLE mail_sieve_seen
    TYPE datetime
    DEFAULT time::now()
    READONLY
    COMMENT "Première écriture";

DEFINE FIELD OVERWRITE updated_at ON TABLE mail_sieve_seen
    TYPE datetime
    VALUE time::now()
    COMMENT "Dernière écriture (échéance reportée)";

DEFINE INDEX OVERWRITE mail_sieve_seen_expires ON TABLE mail_sieve_seen FIELDS expires_at;
DEFINE INDEX OVERWRITE mail_sieve_seen_account ON TABLE mail_sieve_seen FIELDS account;
