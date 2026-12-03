-- ============================================================================
-- TABLE  : connect_usage
-- MODULE : lyxal_connect
-- RÔLE   : Compteurs d'utilisation des connecteurs par jour, organisation, connexion et service
-- ============================================================================
-- Plan §5.6 (PR A6). Les appels d'opérations sont cumulés en mémoire par chaque nœud
-- (UsageLedger) et écrits une fois par minute par fn::connect_usage_flush (session système, par
-- lots, jamais une écriture par appel) : une ligne par jour (UTC), organisation, connexion et
-- service, clé composée [tenant, day, connection, service] incrémentée par UPSERT. La clé commence
-- par l'organisation et le jour : la lecture d'une période (fn::connect_usage_list) parcourt une
-- plage d'identifiants, sans index. Conservation : usage_retention_days des réglages de
-- l'installation (400 jours par défaut), purge par la tâche connect.purge (fn::connect_purge_due,
-- index connect_usage_day). Aucune donnée personnelle ni secret : ni acteur, ni entrée, ni
-- adresse, ni contenu ; seulement des nombres d'appels et d'octets. Lisible par
-- connect.audit.read de l'organisation, écrite par la session système seulement.

DEFINE TABLE OVERWRITE connect_usage
    TYPE NORMAL
    SCHEMAFULL
    PERMISSIONS
        FOR select WHERE fn::connect_can({ action: "audit", tenant: tenant })
        FOR create, update, delete NONE
    COMMENT "Compteurs d'utilisation des connecteurs par jour, organisation, connexion et service (sans donnée personnelle)";

DEFINE FIELD OVERWRITE tenant ON TABLE connect_usage TYPE record<auth_organization> REFERENCE ON DELETE CASCADE READONLY COMMENT "Organisation";
DEFINE FIELD OVERWRITE day ON TABLE connect_usage TYPE datetime READONLY ASSERT $value == time::floor($value, 1d) COMMENT "Jour (minuit UTC)";
DEFINE FIELD OVERWRITE connection ON TABLE connect_usage TYPE record<connect_connection> READONLY COMMENT "Connexion (gardée après sa suppression : compteurs du passé)";
DEFINE FIELD OVERWRITE connector ON TABLE connect_usage TYPE string READONLY COMMENT "Connecteur de la connexion";
DEFINE FIELD OVERWRITE service ON TABLE connect_usage TYPE string READONLY COMMENT "Service du paquet (services/<service>.json) ; texte vide : appel refusé avant la préparation (service inconnu)";
DEFINE FIELD OVERWRITE succeeded ON TABLE connect_usage TYPE int DEFAULT 0 ASSERT $value >= 0 COMMENT "Appels réussis";
DEFINE FIELD OVERWRITE refused ON TABLE connect_usage TYPE int DEFAULT 0 ASSERT $value >= 0 COMMENT "Appels refusés par Lyxal avant l'envoi (droits, état, portées, entrées, destination)";
DEFINE FIELD OVERWRITE failed ON TABLE connect_usage TYPE int DEFAULT 0 ASSERT $value >= 0 COMMENT "Appels en échec après l'envoi ou chez le service (refus, indisponibilité, issue inconnue)";
DEFINE FIELD OVERWRITE bytes_sent ON TABLE connect_usage TYPE int DEFAULT 0 ASSERT $value >= 0 COMMENT "Octets des corps de requête envoyés (une fois par requête, reprises non comptées)";
DEFINE FIELD OVERWRITE bytes_received ON TABLE connect_usage TYPE int DEFAULT 0 ASSERT $value >= 0 COMMENT "Octets des corps de réponse reçus";
DEFINE FIELD OVERWRITE updated_at ON TABLE connect_usage TYPE datetime VALUE time::now() COMMENT "Dernière écriture";

-- Purge par date (fn::connect_purge_due : IndexScan sur day < échéance)
DEFINE INDEX OVERWRITE connect_usage_day ON TABLE connect_usage FIELDS day;
