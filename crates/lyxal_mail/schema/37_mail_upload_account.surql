-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- TABLE  : mail_upload_account
-- MODULE : lyxal_mail
-- RÔLE   : Réservations de téléversements d'un compte, une à la fois
-- ============================================================================
-- Une fiche par compte, à la clé du compte, écrite par chaque fn::mail_upload_begin : deux
-- réservations simultanées écrivent la même fiche, une seule est validée et l'autre rejouée. Sans
-- elle, chacune compterait la même place libre. Ce n'est pas la fiche du compte : un téléversement
-- n'entre jamais en conflit avec une remise de courrier.

DEFINE TABLE OVERWRITE mail_upload_account
    TYPE NORMAL
    SCHEMAFULL
    PERMISSIONS
        FOR select, create, update, delete WHERE fn::mail_can({ action: "worker" })
    COMMENT "Réservations de téléversements d'un compte, une à la fois";

DEFINE FIELD OVERWRITE account ON TABLE mail_upload_account
    TYPE record<mail_account>
    REFERENCE ON DELETE CASCADE
    READONLY
    COMMENT "Compte ; la fiche disparaît avec lui";

DEFINE FIELD OVERWRITE last_upload ON TABLE mail_upload_account
    TYPE string
    COMMENT "Clé de la dernière réservation : change à chaque fois, donc toujours écrite";
