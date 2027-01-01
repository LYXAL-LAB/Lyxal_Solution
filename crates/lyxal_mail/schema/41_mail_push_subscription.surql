-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- TABLE  : mail_push_subscription
-- MODULE : lyxal_mail
-- RÔLE   : Abonnement d'un appareil aux notifications, application fermée
-- ============================================================================
-- RFC 8620 §7.2. L'adresse de l'appareil et ses clés sont dans une seule enveloppe scellée : qui a
-- l'adresse peut lui écrire. Lié au mot de passe d'application qui l'a créé, et supprimé avec lui.
-- Rien n'est envoyé avant la preuve (verified_at), sauf le code, une seule fois, à la création.
-- `sent` compare les derniers numéros annoncés à ceux du compte : un arrêt ne perd rien.

DEFINE TABLE OVERWRITE mail_push_subscription
    TYPE NORMAL
    SCHEMAFULL
    PERMISSIONS
        FOR select, create, update, delete WHERE fn::mail_can({ action: "worker" })
    COMMENT "Abonnement d'un appareil aux notifications JMAP, application fermée";

DEFINE FIELD OVERWRITE account ON TABLE mail_push_subscription TYPE record<mail_account> REFERENCE ON DELETE CASCADE READONLY COMMENT "Compte";
DEFINE FIELD OVERWRITE tenant ON TABLE mail_push_subscription TYPE record<auth_organization> REFERENCE ON DELETE CASCADE READONLY COMMENT "Organisation du compte (contexte de l'enveloppe)";
DEFINE FIELD OVERWRITE app_password ON TABLE mail_push_subscription TYPE record<auth_app_password> REFERENCE ON DELETE CASCADE READONLY COMMENT "Mot de passe d'application qui l'a créé, seul à le voir";
DEFINE FIELD OVERWRITE device_client_id ON TABLE mail_push_subscription TYPE string READONLY ASSERT string::len($value) >= 1 AND string::len($value) <= 2048 COMMENT "Identifiant de l'appareil et du logiciel, donné par le logiciel";
DEFINE FIELD OVERWRITE types ON TABLE mail_push_subscription TYPE option<array<string>> COMMENT "Types voulus (NONE : tous)";
DEFINE FIELD OVERWRITE target ON TABLE mail_push_subscription TYPE string READONLY ASSERT string::starts_with($value, "enc:v2:") AND string::len($value) <= 8192 COMMENT "Adresse et clés de l'appareil, scellées par la clé applicative de l'hôte";
DEFINE FIELD OVERWRITE vapid_key ON TABLE mail_push_subscription TYPE string READONLY COMMENT "Clé publique VAPID donnée au logiciel : le service push n'accepte qu'elle";
DEFINE FIELD OVERWRITE vapid_version ON TABLE mail_push_subscription TYPE int READONLY COMMENT "Version de cette clé dans lyxal_secrets";
DEFINE FIELD OVERWRITE code ON TABLE mail_push_subscription TYPE string READONLY ASSERT string::len($value) >= 32 AND string::len($value) <= 128 COMMENT "Code envoyé à l'appareil, que le logiciel renvoie";
DEFINE FIELD OVERWRITE verified_at ON TABLE mail_push_subscription TYPE option<datetime> COMMENT "Code renvoyé ; avant, rien d'autre n'est envoyé";
DEFINE FIELD OVERWRITE expires_at ON TABLE mail_push_subscription TYPE datetime COMMENT "Expiration : 30 jours au plus, jamais après celle du mot de passe";
DEFINE FIELD OVERWRITE kept_until ON TABLE mail_push_subscription TYPE datetime VALUE IF verified_at IS NONE { time::min([expires_at, created_at + 24h]) } ELSE { expires_at } COMMENT "Fin de l'abonnement : 24 h sans preuve, sinon son expiration ; au-delà, il n'existe plus pour personne";
DEFINE FIELD OVERWRITE sent ON TABLE mail_push_subscription TYPE object FLEXIBLE COMMENT "Numéros du compte à la création, puis au dernier envoi accepté (fn::mail_push_numbers)";
DEFINE FIELD OVERWRITE due_at ON TABLE mail_push_subscription TYPE option<datetime> COMMENT "Aucun envoi avant : 10 s après le dernier, ou reprise après un échec (NONE : tout de suite)";
DEFINE FIELD OVERWRITE claimed_until ON TABLE mail_push_subscription TYPE option<datetime> COMMENT "Bail du nœud qui envoie";
DEFINE FIELD OVERWRITE generation ON TABLE mail_push_subscription TYPE int DEFAULT 0 ASSERT $value >= 0 COMMENT "Réservations ; une issue d'une réservation dépassée est refusée";
DEFINE FIELD OVERWRITE attempts ON TABLE mail_push_subscription TYPE int DEFAULT 0 ASSERT $value >= 0 COMMENT "Échecs de toute sorte depuis le dernier envoi accepté : allongent l'attente";
DEFINE FIELD OVERWRITE refusals ON TABLE mail_push_subscription TYPE int DEFAULT 0 ASSERT $value >= 0 COMMENT "Refus du service pour cet abonnement depuis le dernier envoi accepté : 10 le détruisent";
DEFINE FIELD OVERWRITE created_at ON TABLE mail_push_subscription TYPE datetime DEFAULT time::now() READONLY COMMENT "Création";

DEFINE INDEX OVERWRITE mail_push_subscription_app_password ON TABLE mail_push_subscription FIELDS app_password;
DEFINE INDEX OVERWRITE mail_push_subscription_account ON TABLE mail_push_subscription FIELDS account;
DEFINE INDEX OVERWRITE mail_push_subscription_kept_until ON TABLE mail_push_subscription FIELDS kept_until;
