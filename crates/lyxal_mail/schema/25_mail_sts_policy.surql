-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- TABLE  : mail_sts_policy
-- MODULE : lyxal_mail
-- RÔLE   : Cache des politiques MTA-STS des domaines destinataires, partagé par les nœuds
-- ============================================================================
-- Sous-lot 7b (plan du lot 7, §5.1, §12.1 ; décision W16). Une fiche par domaine destinataire
-- extérieur, d'identifiant mail_sts_policy:⟨<domaine en minuscules>⟩ : identifiant id= de
-- l'enregistrement TXT _mta-sts lu avec la politique, mode, motifs mx (32 au plus), max_age,
-- dates de lecture et d'expiration, dernier échec de lecture (la politique en cache reste
-- appliquée tant qu'elle n'a pas expiré, RFC 8461 §5.1). Écrite par fn::mail_sts_policy_store
-- (worker d'envoi des nœuds, tâche mail.sts_refresh), relue par fn::mail_sts_due et retirée sept
-- jours après son expiration. Cache de l'installation, sans organisation : session système et
-- compte de service seulement.

DEFINE TABLE OVERWRITE mail_sts_policy
    TYPE NORMAL
    SCHEMAFULL
    PERMISSIONS
        FOR select, create, update, delete WHERE fn::mail_can({ action: "worker" })
    COMMENT "Cache des politiques MTA-STS des domaines destinataires (RFC 8461), partagé par les nœuds de l'installation";

DEFINE FIELD OVERWRITE txt_id ON TABLE mail_sts_policy
    TYPE string
    ASSERT string::len($value) >= 1 AND string::len($value) <= 32 AND string::is_alphanum($value)
    COMMENT "Identifiant id= de l'enregistrement TXT _mta-sts lu avec la politique";

DEFINE FIELD OVERWRITE mode ON TABLE mail_sts_policy
    TYPE string
    ASSERT $value IN ["enforce", "testing", "none"]
    COMMENT "Mode de la politique";

DEFINE FIELD OVERWRITE mx ON TABLE mail_sts_policy
    TYPE array<string>
    ASSERT array::len($value) <= 32
    COMMENT "Motifs mx de la politique (nom exact ou joker *. d'une étiquette), en minuscules";

DEFINE FIELD OVERWRITE max_age ON TABLE mail_sts_policy
    TYPE int
    ASSERT $value >= 0 AND $value <= 31557600
    COMMENT "Durée de vie annoncée, en secondes (RFC 8461 §3.2 : un an au plus)";

DEFINE FIELD OVERWRITE fetched_at ON TABLE mail_sts_policy
    TYPE datetime
    COMMENT "Dernière lecture réussie de la politique";

DEFINE FIELD OVERWRITE expires_at ON TABLE mail_sts_policy
    TYPE datetime
    COMMENT "Fin de validité de la politique en cache (lecture + max_age)";

DEFINE FIELD OVERWRITE last_error ON TABLE mail_sts_policy
    TYPE option<object>
    COMMENT "Dernier échec de lecture de la politique, effacé à la lecture réussie suivante";
DEFINE FIELD OVERWRITE last_error.kind ON TABLE mail_sts_policy TYPE string ASSERT $value IN ["sts-policy-fetch-error", "sts-policy-invalid", "sts-webpki-invalid"];
DEFINE FIELD OVERWRITE last_error.at ON TABLE mail_sts_policy TYPE datetime;

DEFINE FIELD OVERWRITE failures ON TABLE mail_sts_policy
    TYPE int
    DEFAULT 0
    ASSERT $value >= 0
    COMMENT "Échecs de lecture depuis la dernière lecture réussie";

DEFINE INDEX OVERWRITE mail_sts_policy_expires ON TABLE mail_sts_policy FIELDS expires_at
    COMMENT "Politiques à relire (fn::mail_sts_due) et expirées à retirer";
