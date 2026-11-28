-- ============================================================================
-- TABLE  : infra_server
-- MODULE : lyxal_infra
-- RÔLE   : Serveurs du compte chez l'hébergeur (inventaire en lecture seule)
-- ============================================================================
-- Écrite par la tâche infra.inventory seulement (décision I20 : aucun serveur n'est créé, modifié
-- ni supprimé chez l'hébergeur). Clé opaque infra_server:⟨<32 premiers chiffres hexadécimaux du
-- BLAKE3 du compte et de l'identifiant du fournisseur>⟩, jamais le nom. smtp_blocked : le groupe
-- de sécurité du serveur bloque le courrier sortant (Scaleway : enable_default_security) ; le port
-- 25 ne s'ouvre que par la console de l'hébergeur, jamais par Lyxal.

DEFINE TABLE OVERWRITE infra_server
    TYPE NORMAL
    SCHEMAFULL
    PERMISSIONS
        FOR select WHERE fn::infra_can({ action: "read" }) OR fn::infra_can({ action: "worker" })
        FOR create, update WHERE fn::infra_can({ action: "worker" })
        FOR delete WHERE fn::infra_can({ action: "worker" }) OR fn::infra_can({ action: "manage" })
    COMMENT "Serveurs lus chez l'hébergeur (lecture seule) : état, type, adresses publiques, groupes de sécurité, blocage SMTP";

DEFINE FIELD OVERWRITE account ON TABLE infra_server
    TYPE record<infra_account>
    REFERENCE ON DELETE CASCADE
    READONLY
    COMMENT "Compte d'hébergeur qui porte le serveur";

DEFINE FIELD OVERWRITE provider_id ON TABLE infra_server
    TYPE string
    READONLY
    ASSERT string::len($value) >= 1 AND string::len($value) <= 128
    COMMENT "Identifiant du serveur chez le fournisseur";

DEFINE FIELD OVERWRITE name ON TABLE infra_server
    TYPE string
    ASSERT string::len($value) <= 255
    COMMENT "Nom du serveur chez le fournisseur, lu sous les permissions de la table, jamais publié dans un événement ni un journal";

DEFINE FIELD OVERWRITE provider_zone ON TABLE infra_server
    TYPE option<string>
    ASSERT $value IS NONE OR string::len($value) <= 32
    COMMENT "Scaleway : zone de disponibilité";

DEFINE FIELD OVERWRITE state ON TABLE infra_server
    TYPE string
    ASSERT string::len($value) >= 1 AND string::len($value) <= 32
    COMMENT "État rendu par le fournisseur (running, stopped…)";

DEFINE FIELD OVERWRITE type ON TABLE infra_server
    TYPE string
    ASSERT string::len($value) <= 64
    COMMENT "Type commercial (gamme et taille)";

DEFINE FIELD OVERWRITE public_ips ON TABLE infra_server
    TYPE array<string>
    DEFAULT []
    ASSERT array::len($value) <= 64
    COMMENT "Adresses publiques (forme canonique)";

DEFINE FIELD OVERWRITE security_groups ON TABLE infra_server
    TYPE array<string>
    DEFAULT []
    ASSERT array::len($value) <= 16
    COMMENT "Identifiants des groupes de sécurité chez le fournisseur";

DEFINE FIELD OVERWRITE smtp_blocked ON TABLE infra_server
    TYPE bool
    DEFAULT false
    COMMENT "Le groupe de sécurité bloque le courrier sortant (ports 25, 465, 587) ; ouverture par la console de l'hébergeur seulement";

DEFINE FIELD OVERWRITE seen_at ON TABLE infra_server
    TYPE datetime
    DEFAULT time::now()
    COMMENT "Dernière écriture de la ligne (première observation ou dernier changement)";

DEFINE FIELD OVERWRITE updated_at ON TABLE infra_server
    TYPE datetime
    VALUE time::now()
    COMMENT "Dernière modification";

DEFINE INDEX OVERWRITE infra_server_provider ON TABLE infra_server FIELDS account, provider_id UNIQUE;
