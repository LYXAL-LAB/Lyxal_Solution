-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- TABLE  : mail_vacation
-- MODULE : lyxal_mail
-- RÔLE   : Réponse d'absence d'un compte (RFC 8621 §8)
-- ============================================================================
-- Une fiche au plus par compte, à la clé du compte : la résolution d'un destinataire la lit sans
-- index. À part de mail_sieve_script (décision J11) : régler l'absence ne touche jamais aux filtres.
-- Lue par le titulaire et le service de remise, jamais par l'administrateur (décision G-8).
-- episode avance quand l'absence est remise en service : il dit à qui on a déjà répondu.

DEFINE TABLE OVERWRITE mail_vacation
    TYPE NORMAL
    SCHEMAFULL
    PERMISSIONS
        FOR select WHERE fn::mail_can({ action: "mailbox", tenant: tenant, identity: owner })
        FOR create, update WHERE fn::mail_can({ action: "sieve", tenant: tenant, account: account })
        FOR delete WHERE fn::mail_can({ action: "worker" }) AND account.state = "deleting"
    COMMENT "Réponse d'absence d'un compte : dates, sujet et textes";

DEFINE FIELD OVERWRITE account ON TABLE mail_vacation TYPE record<mail_account> REFERENCE ON DELETE CASCADE READONLY COMMENT "Compte ; la fiche disparaît avec lui";
DEFINE FIELD OVERWRITE tenant ON TABLE mail_vacation TYPE record<auth_organization> REFERENCE ON DELETE CASCADE VALUE $before ?? account.tenant COMMENT "Organisation recopiée du compte";
DEFINE FIELD OVERWRITE owner ON TABLE mail_vacation TYPE option<record<auth_identity>> VALUE $before ?? account.identity COMMENT "Titulaire recopié du compte : clé de la lecture par fiche";
DEFINE FIELD OVERWRITE enabled ON TABLE mail_vacation TYPE bool DEFAULT false COMMENT "Absence en service";
DEFINE FIELD OVERWRITE from_date ON TABLE mail_vacation TYPE option<datetime> COMMENT "Début, inclus ; NONE : tout de suite";
DEFINE FIELD OVERWRITE to_date ON TABLE mail_vacation TYPE option<datetime>
    ASSERT $value IS NONE OR $this.from_date IS NONE OR $this.from_date < $value
    COMMENT "Fin, exclue ; NONE : jamais";
DEFINE FIELD OVERWRITE subject ON TABLE mail_vacation TYPE option<string> ASSERT $value IS NONE OR string::len($value) <= 255 COMMENT "Sujet de la réponse ; NONE : tiré du message reçu";
DEFINE FIELD OVERWRITE text_body ON TABLE mail_vacation TYPE option<string> ASSERT $value IS NONE OR bytes::len(<bytes> $value) <= 32768 COMMENT "Texte de la réponse (32 Kio)";
DEFINE FIELD OVERWRITE html_body ON TABLE mail_vacation TYPE option<string> ASSERT $value IS NONE OR bytes::len(<bytes> $value) <= 65536 COMMENT "Texte en HTML (64 Kio), jamais interprété par le serveur";
DEFINE FIELD OVERWRITE episode ON TABLE mail_vacation TYPE int ASSERT $value >= 0 COMMENT "Numéro de l'absence : +1 à chaque remise en service (exigé par la garde)";
DEFINE FIELD OVERWRITE updated_at ON TABLE mail_vacation TYPE datetime VALUE time::now() COMMENT "Dernière écriture";
