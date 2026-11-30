-- ============================================================================
-- TABLES : connect_audit, connect_audit_head
-- MODULE : lyxal_connect
-- RÔLE   : Journal chaîné des actions d'administration, en ajout seul
-- ============================================================================
-- Écrit par fn::connect_audit_write (événements du module, refus de publication) ; aucun
-- utilisateur ne crée, ne modifie ni ne supprime une entrée. Chaque entrée porte l'empreinte de
-- la précédente (fn::security_audit_entry) ; (scope_key, seq) est unique. Jamais de secret, de
-- corps de webhook ni de texte de connecteur ; les appels d'opérations ne sont pas journalisés.

DEFINE TABLE OVERWRITE connect_audit
    TYPE NORMAL
    SCHEMAFULL
    PERMISSIONS
        FOR select WHERE fn::connect_can({ action: "audit", tenant: tenant })
        FOR create, update, delete NONE
    COMMENT "Journal chaîné de lyxal_connect, en ajout seul";

DEFINE FIELD OVERWRITE tenant ON TABLE connect_audit TYPE option<record<auth_organization>> REFERENCE ON DELETE CASCADE READONLY COMMENT "Organisation (NONE : installation)";
DEFINE FIELD OVERWRITE scope_key ON TABLE connect_audit TYPE string READONLY COMMENT "Portée de la chaîne : installation ou clé de l'organisation";
DEFINE FIELD OVERWRITE seq ON TABLE connect_audit TYPE int READONLY ASSERT $value >= 1 COMMENT "Rang dans la chaîne";
DEFINE FIELD OVERWRITE event ON TABLE connect_audit
    TYPE object
    FLEXIBLE
    READONLY
    COMMENT "Entrée : { seq, action, outcome, actor, target, details, at } ; sujet de l'empreinte";
DEFINE FIELD OVERWRITE previous_hash ON TABLE connect_audit TYPE option<string> READONLY COMMENT "Empreinte de l'entrée précédente";
DEFINE FIELD OVERWRITE entry_hash ON TABLE connect_audit TYPE string READONLY COMMENT "Empreinte SHA-256 (fn::security_audit_entry)";
DEFINE FIELD OVERWRITE created_at ON TABLE connect_audit TYPE datetime DEFAULT time::now() READONLY COMMENT "Écriture";

DEFINE INDEX OVERWRITE connect_audit_seq ON TABLE connect_audit FIELDS scope_key, seq UNIQUE;

DEFINE TABLE OVERWRITE connect_audit_head
    TYPE NORMAL
    SCHEMAFULL
    PERMISSIONS
        FOR select WHERE fn::connect_can({ action: "audit", tenant: tenant })
        FOR create, update, delete NONE
    COMMENT "Tête de la chaîne d'une portée : dernier rang et dernière empreinte";

DEFINE FIELD OVERWRITE tenant ON TABLE connect_audit_head TYPE option<record<auth_organization>> REFERENCE ON DELETE CASCADE COMMENT "Organisation (NONE : installation)";
DEFINE FIELD OVERWRITE seq ON TABLE connect_audit_head TYPE int COMMENT "Dernier rang écrit";
DEFINE FIELD OVERWRITE last_hash ON TABLE connect_audit_head TYPE string COMMENT "Empreinte de la dernière entrée";
