-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- TABLE  : mail_identity
-- MODULE : lyxal_mail
-- RÔLE   : Identités d'envoi d'un compte (RFC 8621 §6)
-- ============================================================================
-- mail_identity:i<UUID v7 en hexadécimal> : la clé est l'identifiant JMAP. Une identité automatique
-- existe pour l'adresse du compte et pour chaque alias qui le nomme dans senders ; la garde de
-- mail_address la crée et la retire (fn::mail_identity_sync). La personne peut en ajouter, plusieurs
-- pour une même adresse comprises. Une identité retirée est marquée (destroyed_at), rendue dans
-- destroyed par Identity/changes, puis supprimée 30 jours après par fn::mail_queue_purge.

DEFINE TABLE OVERWRITE mail_identity
    TYPE NORMAL
    SCHEMAFULL
    PERMISSIONS
        FOR select WHERE fn::mail_can({ action: "mailbox", tenant: tenant, identity: owner })
        FOR create, update, delete WHERE fn::mail_can({ action: "worker" })
    COMMENT "Identités d'envoi d'un compte : nom, adresses de réponse et signatures";

DEFINE FIELD OVERWRITE tenant ON TABLE mail_identity TYPE record<auth_organization> REFERENCE ON DELETE CASCADE READONLY COMMENT "Organisation du compte";
DEFINE FIELD OVERWRITE account ON TABLE mail_identity TYPE record<mail_account> REFERENCE ON DELETE CASCADE READONLY COMMENT "Compte ; ses identités disparaissent avec lui";
DEFINE FIELD OVERWRITE owner ON TABLE mail_identity TYPE option<record<auth_identity>> READONLY COMMENT "Titulaire recopié du compte : clé de la lecture par fiche";
DEFINE FIELD OVERWRITE address ON TABLE mail_identity
    TYPE string
    READONLY
    ASSERT string::len($value) >= 3 AND string::len($value) <= 254 AND $value == string::lowercase($value)
    COMMENT "Adresse d'envoi (email), en minuscules, fixe (RFC 8621 §6)";
DEFINE FIELD OVERWRITE name ON TABLE mail_identity TYPE string DEFAULT "" ASSERT string::len($value) <= 255 COMMENT "Nom affiché de l'expéditeur";
DEFINE FIELD OVERWRITE reply_to ON TABLE mail_identity TYPE array<object> DEFAULT [] ASSERT array::len($value) <= 50 COMMENT "Adresses de réponse proposées ({ name, email }) ; vide : aucune";
DEFINE FIELD OVERWRITE reply_to[*] ON TABLE mail_identity TYPE object COMMENT "Adresse de réponse";
DEFINE FIELD OVERWRITE reply_to[*].name ON TABLE mail_identity TYPE option<string> ASSERT $value IS NONE OR string::len($value) <= 255 COMMENT "Nom affiché";
DEFINE FIELD OVERWRITE reply_to[*].email ON TABLE mail_identity TYPE string ASSERT string::len($value) <= 254 COMMENT "Adresse";
DEFINE FIELD OVERWRITE bcc ON TABLE mail_identity TYPE array<object> DEFAULT [] ASSERT array::len($value) <= 50 COMMENT "Copies cachées proposées ({ name, email }) ; vide : aucune";
DEFINE FIELD OVERWRITE bcc[*] ON TABLE mail_identity TYPE object COMMENT "Copie cachée";
DEFINE FIELD OVERWRITE bcc[*].name ON TABLE mail_identity TYPE option<string> ASSERT $value IS NONE OR string::len($value) <= 255 COMMENT "Nom affiché";
DEFINE FIELD OVERWRITE bcc[*].email ON TABLE mail_identity TYPE string ASSERT string::len($value) <= 254 COMMENT "Adresse";
DEFINE FIELD OVERWRITE text_signature ON TABLE mail_identity TYPE string DEFAULT "" ASSERT string::len($value) <= 65536 COMMENT "Signature en texte";
DEFINE FIELD OVERWRITE html_signature ON TABLE mail_identity TYPE string DEFAULT "" ASSERT string::len($value) <= 65536 COMMENT "Signature en HTML, jamais interprétée par le serveur";
DEFINE FIELD OVERWRITE automatic ON TABLE mail_identity TYPE bool DEFAULT false READONLY COMMENT "Tenue par la garde des adresses : la personne ne peut pas la retirer (mayDelete faux)";
DEFINE FIELD OVERWRITE modseq ON TABLE mail_identity TYPE int ASSERT $value >= 1 COMMENT "Numéro du dernier changement (compteur identity de mail_submission_state)";
DEFINE FIELD OVERWRITE create_modseq ON TABLE mail_identity TYPE int READONLY COMMENT "Numéro de la création";
DEFINE FIELD OVERWRITE destroyed_at ON TABLE mail_identity TYPE option<datetime> COMMENT "Retrait : l'identité n'est plus lue ni utilisée, supprimée 30 jours après";
DEFINE FIELD OVERWRITE created_at ON TABLE mail_identity TYPE datetime DEFAULT time::now() READONLY COMMENT "Création";

DEFINE INDEX OVERWRITE mail_identity_changes ON TABLE mail_identity FIELDS account, modseq;
DEFINE INDEX OVERWRITE mail_identity_destroyed ON TABLE mail_identity FIELDS destroyed_at;
