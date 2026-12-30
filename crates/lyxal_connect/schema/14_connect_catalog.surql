-- ============================================================================
-- TABLES : connect_catalog, connect_catalog_entry
-- MODULE : lyxal_connect
-- RÔLE   : Annonce du catalogue de la release et avancement de son enregistrement
-- ============================================================================
-- Le hook install n'enregistre plus les paquets : il annonce ceux de la release
-- (fn::connect_catalog_announce), que la tâche connect.catalog_install enregistre ensuite un par
-- un (plan §17.52). Une ligne connect_catalog:current ; une ligne connect_catalog_entry:<connecteur>
-- par paquet attendu, écrite dans la transaction de son enregistrement : la tâche et une activation
-- simultanées de deux connecteurs différents n'écrivent jamais la même ligne. L'avancement est
-- calculé (total, moins les lignes pending et refused), jamais tenu à la main.

DEFINE TABLE OVERWRITE connect_catalog
    TYPE NORMAL
    SCHEMAFULL
    PERMISSIONS
        FOR select WHERE fn::connect_can({ action: "catalog_read" }) OR fn::connect_can({ action: "installation" }) OR fn::connect_can({ action: "publish" }) OR fn::connect_can({ action: "worker" })
        FOR create, update, delete NONE
    COMMENT "Annonce du catalogue de la release (une ligne : connect_catalog:current)";

DEFINE FIELD OVERWRITE total ON TABLE connect_catalog TYPE int ASSERT $value >= 0 COMMENT "Paquets de la release";
DEFINE FIELD OVERWRITE reduced ON TABLE connect_catalog TYPE bool COMMENT "Catalogue réduit par le réglage connect.packages de l'hôte (essais seulement)";
DEFINE FIELD OVERWRITE announced_at ON TABLE connect_catalog TYPE datetime COMMENT "Annonce (hook install)";

DEFINE TABLE OVERWRITE connect_catalog_entry
    TYPE NORMAL
    SCHEMAFULL
    PERMISSIONS
        FOR select WHERE fn::connect_can({ action: "catalog_read" }) OR fn::connect_can({ action: "installation" }) OR fn::connect_can({ action: "publish" }) OR fn::connect_can({ action: "worker" })
        FOR create, update, delete NONE
    COMMENT "Paquets annoncés par la release et état de leur enregistrement";

DEFINE FIELD OVERWRITE connector ON TABLE connect_catalog_entry TYPE string READONLY COMMENT "Connecteur (identifiant de la ligne)";
DEFINE FIELD OVERWRITE digest ON TABLE connect_catalog_entry
    TYPE string
    ASSERT string::len($value) = 64
    COMMENT "Empreinte SHA-256 de la liasse embarquée (octets compressés, sans décompression)";
DEFINE FIELD OVERWRITE state ON TABLE connect_catalog_entry
    TYPE string
    ASSERT $value IN ["pending", "registered", "refused"]
    COMMENT "pending (à enregistrer), registered (au catalogue, ou paquet plus récent gardé), refused";
DEFINE FIELD OVERWRITE code ON TABLE connect_catalog_entry TYPE option<string> COMMENT "Code du refus";
DEFINE FIELD OVERWRITE settled_at ON TABLE connect_catalog_entry TYPE option<datetime> COMMENT "Enregistrement ou refus";

DEFINE INDEX OVERWRITE connect_catalog_entry_state ON TABLE connect_catalog_entry FIELDS state;
