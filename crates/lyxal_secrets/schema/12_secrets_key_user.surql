-- ============================================================================
-- TABLE  : secrets_key_user
-- MODULE : lyxal_secrets
-- RÔLE   : Modules utilisateurs de la clé « fichiers » des organisations (FileKeys)
-- ============================================================================
-- Une ligne par module, d'identifiant le nom du module, posée par son seed
-- (fn::secrets_key_user_declare). Une clé « fichiers » retirée n'est détruite que lorsque chaque
-- module de cette table l'a libérée (fn::secrets_tenant_key_release) ; un module absent n'ouvre
-- aucun trousseau (fn::secrets_tenant_key_ring).

DEFINE TABLE OVERWRITE secrets_key_user
    TYPE NORMAL
    SCHEMAFULL
    PERMISSIONS
        FOR select WHERE fn::secrets_can({ action: "worker" })
        FOR create, update, delete NONE
    COMMENT "Modules utilisateurs de la clé « fichiers » : consultés avant la destruction d'une clé retirée ; écrits par la session système seulement";

DEFINE FIELD OVERWRITE declared_at ON TABLE secrets_key_user
    TYPE datetime
    DEFAULT time::now()
    READONLY
    COMMENT "Déclaration";
