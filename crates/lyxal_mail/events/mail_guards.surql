-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- EVENTS : lyxal_mail — gardes des écritures et compteurs
-- MODULE : lyxal_mail
-- RÔLE   : Refuser une écriture qui casse un invariant, puis tenir compteurs, pierres tombales et lecteurs des contenus
-- ============================================================================
-- Exécutés dans la transaction de chaque écriture, quelle qu'en soit l'origine (fonctions
-- publiques, écriture directe, suppression en cascade) : les fonctions publiques rendent une
-- erreur lisible, ces gardes sont le dernier rempart (modèle : storage_object_update_guard).
-- Un refus (THROW du code MAIL_*) annule l'écriture. Rien n'est publié ici
-- (events/mail_events.surql) et aucun autre module n'est modifié.

DEFINE EVENT OVERWRITE mail_account_guard ON TABLE mail_account
WHEN $event IN ["CREATE", "UPDATE", "DELETE"]
THEN {
    LET $refusal = fn::mail_write_refusal("mail_account", $before, $after);
    IF $refusal IS NOT NONE { THROW $refusal; };
    fn::mail_counters_apply("mail_account", $before, $after);
};

DEFINE EVENT OVERWRITE mail_domain_guard ON TABLE mail_domain
WHEN $event IN ["CREATE", "UPDATE", "DELETE"]
THEN {
    LET $refusal = fn::mail_write_refusal("mail_domain", $before, $after);
    IF $refusal IS NOT NONE { THROW $refusal; };
};

DEFINE EVENT OVERWRITE mail_address_guard ON TABLE mail_address
WHEN $event IN ["CREATE", "UPDATE", "DELETE"]
THEN {
    LET $refusal = fn::mail_write_refusal("mail_address", $before, $after);
    IF $refusal IS NOT NONE { THROW $refusal; };
    fn::mail_counters_apply("mail_address", $before, $after);
};

DEFINE EVENT OVERWRITE mail_mailbox_guard ON TABLE mail_mailbox
WHEN $event IN ["CREATE", "UPDATE", "DELETE"]
THEN {
    LET $refusal = fn::mail_write_refusal("mail_mailbox", $before, $after);
    IF $refusal IS NOT NONE { THROW $refusal; };
    fn::mail_counters_apply("mail_mailbox", $before, $after);
};

-- Abonnements IMAP (lot 8) : titulaire recopié du compte et clé tirée du chemin ; la fiche ne se
-- modifie pas (permission), un renommage en inscrit une autre
DEFINE EVENT OVERWRITE mail_subscription_guard ON TABLE mail_subscription
WHEN $event = "CREATE"
THEN {
    LET $refusal = fn::mail_write_refusal("mail_subscription", $before, $after);
    IF $refusal IS NOT NONE { THROW $refusal; };
};

-- Contenus : le document de l'index plein texte (lot 9) est créé avec le contenu
DEFINE EVENT OVERWRITE mail_content_guard ON TABLE mail_content
WHEN $event IN ["CREATE", "UPDATE"]
THEN {
    LET $refusal = fn::mail_write_refusal("mail_content", $before, $after);
    IF $refusal IS NOT NONE { THROW $refusal; };
    fn::mail_counters_apply("mail_content", $before, $after);
};

-- Documents de l'index plein texte (lot 9) : version qui ne recule pas, retrait avec le contenu
-- seulement (aucun compteur : l'état se compte à la demande)
DEFINE EVENT OVERWRITE mail_search_doc_guard ON TABLE mail_search_doc
WHEN $event IN ["CREATE", "UPDATE", "DELETE"]
THEN {
    LET $refusal = fn::mail_write_refusal("mail_search_doc", $before, $after);
    IF $refusal IS NOT NONE { THROW $refusal; };
};

DEFINE EVENT OVERWRITE mail_message_guard ON TABLE mail_message
WHEN $event IN ["CREATE", "UPDATE", "DELETE"]
THEN {
    LET $refusal = fn::mail_write_refusal("mail_message", $before, $after);
    IF $refusal IS NOT NONE { THROW $refusal; };
    fn::mail_counters_apply("mail_message", $before, $after);
};

-- Envoi (lot 6) : gardes des envois et des destinataires en file ; compteurs d'envoi
-- et destinataires ouverts de l'envoi tenus dans la même transaction
DEFINE EVENT OVERWRITE mail_submission_guard ON TABLE mail_submission
WHEN $event IN ["CREATE", "UPDATE", "DELETE"]
THEN {
    LET $refusal = fn::mail_submission_refusal($before, $after);
    IF $refusal IS NOT NONE { THROW $refusal; };
    fn::mail_submission_apply($before, $after);
};

DEFINE EVENT OVERWRITE mail_queue_recipient_guard ON TABLE mail_queue_recipient
WHEN $event IN ["CREATE", "UPDATE", "DELETE"]
THEN {
    LET $refusal = fn::mail_queue_recipient_refusal($before, $after);
    IF $refusal IS NOT NONE { THROW $refusal; };
    fn::mail_queue_recipient_apply($before, $after);
};

-- Filtres Sieve (lot 10) : titulaire recopié, version, limites de l'organisation (une écriture
-- directe ne les contourne pas), un actif au plus (index unique), actif jamais supprimé seul
DEFINE EVENT OVERWRITE mail_sieve_script_guard ON TABLE mail_sieve_script
WHEN $event IN ["CREATE", "UPDATE", "DELETE"]
THEN {
    LET $refusal = fn::mail_sieve_script_refusal($before, $after);
    IF $refusal IS NOT NONE { THROW $refusal; };
};

-- Scripts Sieve : numéro d'état JMAP, quel que soit l'auteur (ManageSieve compris). Un script noté
-- cassé par la remise ne le change pas ; un compte ou une organisation supprimés n'en ont plus.
DEFINE EVENT OVERWRITE mail_sieve_script_state ON TABLE mail_sieve_script
WHEN $event IN ["CREATE", "DELETE"] OR ($event = "UPDATE" AND ($before.name != $after.name OR $before.version != $after.version OR $before.active != $after.active))
THEN {
    LET $row = $after ?? $before;
    IF record::exists($row.tenant) AND (SELECT VALUE state FROM ONLY $row.account) IN ["active", "disabled"] { fn::mail_object_state_next($row.account, "sieve"); };
};

-- Réponse d'absence (sous-lot 12g) : compte actif, numéro d'état JMAP
DEFINE EVENT OVERWRITE mail_vacation_guard ON TABLE mail_vacation
WHEN $event IN ["CREATE", "UPDATE"]
THEN {
    LET $refusal = fn::mail_vacation_refusal($before, $after);
    IF $refusal IS NOT NONE { THROW $refusal; };
    fn::mail_object_state_next($after.account, "vacation");
};

-- Rapports reçus (sous-lot 7a) : écriture réservée, jamais rouverts, lignes immuables
DEFINE EVENT OVERWRITE mail_report_guard ON TABLE mail_report
WHEN $event IN ["CREATE", "UPDATE"]
THEN {
    LET $refusal = fn::mail_write_refusal("mail_report", $before, $after);
    IF $refusal IS NOT NONE { THROW $refusal; };
};

DEFINE EVENT OVERWRITE mail_report_row_guard ON TABLE mail_report_row
WHEN $event IN ["CREATE", "UPDATE"]
THEN {
    LET $refusal = fn::mail_write_refusal("mail_report_row", $before, $after);
    IF $refusal IS NOT NONE { THROW $refusal; };
};

DEFINE EVENT OVERWRITE mail_sieve_seen_guard ON TABLE mail_sieve_seen
WHEN $event IN ["CREATE", "UPDATE"]
THEN {
    LET $refusal = fn::mail_sieve_seen_refusal($before, $after);
    IF $refusal IS NOT NONE { THROW $refusal; };
};

-- Anti-spam (lot 11) : modèle (clé posée une fois, version et génération jamais en recul,
-- remise à zéro), échantillons (compteurs du modèle de l'organisation), réputation, listes
-- d'expéditeurs (limites : une écriture directe ne les contourne pas), quarantaine (lectrice du
-- contenu, libérée une fois)
DEFINE EVENT OVERWRITE mail_spam_model_guard ON TABLE mail_spam_model
WHEN $event IN ["CREATE", "UPDATE"]
THEN {
    LET $refusal = fn::mail_spam_refusal("mail_spam_model", $before, $after);
    IF $refusal IS NOT NONE { THROW $refusal; };
};

DEFINE EVENT OVERWRITE mail_spam_sample_guard ON TABLE mail_spam_sample
WHEN $event IN ["CREATE", "UPDATE", "DELETE"]
THEN {
    LET $refusal = fn::mail_spam_refusal("mail_spam_sample", $before, $after);
    IF $refusal IS NOT NONE { THROW $refusal; };
    fn::mail_spam_counters_apply("mail_spam_sample", $before, $after);
};

DEFINE EVENT OVERWRITE mail_spam_reputation_guard ON TABLE mail_spam_reputation
WHEN $event IN ["CREATE", "UPDATE"]
THEN {
    LET $refusal = fn::mail_spam_refusal("mail_spam_reputation", $before, $after);
    IF $refusal IS NOT NONE { THROW $refusal; };
};

DEFINE EVENT OVERWRITE mail_spam_sender_guard ON TABLE mail_spam_sender
WHEN $event = "CREATE"
THEN {
    LET $refusal = fn::mail_spam_refusal("mail_spam_sender", $before, $after);
    IF $refusal IS NOT NONE { THROW $refusal; };
};

DEFINE EVENT OVERWRITE mail_quarantine_guard ON TABLE mail_quarantine
WHEN $event IN ["CREATE", "UPDATE", "DELETE"]
THEN {
    LET $refusal = fn::mail_spam_refusal("mail_quarantine", $before, $after);
    IF $refusal IS NOT NONE { THROW $refusal; };
    fn::mail_spam_counters_apply("mail_quarantine", $before, $after);
};
