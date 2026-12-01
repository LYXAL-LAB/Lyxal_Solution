-- ============================================================================
-- TABLES : connect_package, connect_operation
-- MODULE : lyxal_connect
-- RÔLE   : Catalogue publié (paquets enregistrés) ; opérations cherchables et déclarées
-- ============================================================================
-- Catalogue publié, installation à l'activation (décision L36) : la release enregistre chaque
-- paquet embarqué (fn::connect_package_register, session système) sans rien définir ; un
-- connecteur n'est contrôlé et installé (DefinitionInstaller) qu'au premier usage dans la base,
-- une fois par empreinte. Une ligne connect_package:[connecteur, majeure] : le dernier paquet
-- enregistré de cette majeure (une version plus récente publiée à chaud est gardée).
--
-- Recherche par opération (décision L38) : une ligne connect_operation:[connecteur, version,
-- opération] par opération d'un paquet enregistré (affichage : service, effet, portées, libellés
-- fr et en du paquet, textes de recherche ; listed : version du paquet courant) ; l'installation
-- de la version y ajoute la déclaration et le schéma d'entrée (fn::connect_operation_register),
-- lus par fn::connect_operation_prepare. Les lignes d'une version jamais installée sont retirées
-- quand un paquet plus récent est enregistré ; celles d'une version installée restent (la
-- version en service s'exécute jusqu'à son remplacement). Aucune écriture d'un utilisateur.

DEFINE TABLE OVERWRITE connect_package
    TYPE NORMAL
    SCHEMAFULL
    PERMISSIONS
        FOR select WHERE fn::connect_can({ action: "catalog_read" }) OR fn::connect_can({ action: "installation" }) OR fn::connect_can({ action: "publish" }) OR fn::connect_can({ action: "worker" })
        FOR create, update, delete NONE
    COMMENT "Paquets de connecteurs enregistrés (catalogue publié, installés à l'activation)";

DEFINE FIELD OVERWRITE connector ON TABLE connect_package TYPE string READONLY COMMENT "Connecteur (snake_case)";
DEFINE FIELD OVERWRITE major ON TABLE connect_package TYPE int READONLY COMMENT "Version majeure";
DEFINE FIELD OVERWRITE version ON TABLE connect_package TYPE string COMMENT "Version du paquet enregistré (MAJEURE.MINEURE.CORRECTIF)";
DEFINE FIELD OVERWRITE fingerprint ON TABLE connect_package
    TYPE string
    ASSERT string::len($value) = 64
    COMMENT "Empreinte SHA-256 du paquet";
DEFINE FIELD OVERWRITE header ON TABLE connect_package TYPE object FLEXIBLE COMMENT "En-tête du paquet (connector.json), contrôlé par Rust";
DEFINE FIELD OVERWRITE services ON TABLE connect_package TYPE array<object> FLEXIBLE COMMENT "Services ({ id, labels: { fr, en }, operations : nombre })";
DEFINE FIELD OVERWRITE operations ON TABLE connect_package TYPE array<string> COMMENT "Identifiants des opérations du paquet";
DEFINE FIELD OVERWRITE bundle ON TABLE connect_package
    TYPE string
    PERMISSIONS FOR select WHERE fn::connect_can({ action: "installation" })
    COMMENT "Liasse du paquet (fichiers compressés, Base64) ; lisible par connect.installation.manage seulement (et la session système qui installe)";
DEFINE FIELD OVERWRITE origin ON TABLE connect_package
    TYPE string
    ASSERT $value IN ["release", "publication"]
    COMMENT "release (paquet embarqué) ou publication (à chaud)";
DEFINE FIELD OVERWRITE author ON TABLE connect_package TYPE string COMMENT "system (release) ou identité qui a publié";
DEFINE FIELD OVERWRITE search_fr ON TABLE connect_package TYPE string DEFAULT "" COMMENT "Texte de recherche en français : identifiant, libellés traduits du connecteur et de ses catégories, libellés des services";
DEFINE FIELD OVERWRITE search_en ON TABLE connect_package TYPE string DEFAULT "" COMMENT "Texte de recherche en anglais (mêmes éléments)";
DEFINE FIELD OVERWRITE registered_at ON TABLE connect_package TYPE datetime COMMENT "Enregistrement de la version";

DEFINE INDEX OVERWRITE connect_package_connector ON TABLE connect_package FIELDS connector;
DEFINE INDEX OVERWRITE connect_package_search_fr ON TABLE connect_package FIELDS search_fr FULLTEXT ANALYZER connect_search_fr BM25;
DEFINE INDEX OVERWRITE connect_package_search_en ON TABLE connect_package FIELDS search_en FULLTEXT ANALYZER connect_search_en BM25;

-- ----------------------------------------------------------------------------
-- connect_operation : une ligne par opération et par version
-- ----------------------------------------------------------------------------

DEFINE TABLE OVERWRITE connect_operation
    TYPE NORMAL
    SCHEMAFULL
    PERMISSIONS
        FOR select WHERE fn::connect_can({ action: "catalog_read" }) OR fn::connect_can({ action: "installation" }) OR fn::connect_can({ action: "worker" })
        FOR create, update, delete NONE
    COMMENT "Opérations des paquets : affichage et recherche (enregistrement), déclaration et schéma d'entrée (installation)";

DEFINE FIELD OVERWRITE connector ON TABLE connect_operation TYPE string READONLY COMMENT "Connecteur";
DEFINE FIELD OVERWRITE major ON TABLE connect_operation TYPE int READONLY COMMENT "Version majeure";
DEFINE FIELD OVERWRITE version ON TABLE connect_operation TYPE string READONLY COMMENT "Version du paquet";
DEFINE FIELD OVERWRITE operation ON TABLE connect_operation TYPE string READONLY COMMENT "Identifiant de l'opération";
DEFINE FIELD OVERWRITE service ON TABLE connect_operation TYPE string COMMENT "Service (fichier services/<service>.json)";
DEFINE FIELD OVERWRITE effect ON TABLE connect_operation
    TYPE string
    ASSERT $value IN ["read", "write"]
    COMMENT "read ou write (gouverne les reprises)";
DEFINE FIELD OVERWRITE scopes ON TABLE connect_operation TYPE array<string> COMMENT "Portées exigées";
DEFINE FIELD OVERWRITE labels ON TABLE connect_operation TYPE object FLEXIBLE COMMENT "Libellés du paquet ({ fr, en }, décision L39)";
DEFINE FIELD OVERWRITE listed ON TABLE connect_operation TYPE bool COMMENT "Vrai pour les opérations du paquet courant (montrées par la recherche)";
DEFINE FIELD OVERWRITE search_fr ON TABLE connect_operation TYPE string DEFAULT "" COMMENT "Texte de recherche en français : libellé, identifiant, connecteur, service";
DEFINE FIELD OVERWRITE search_en ON TABLE connect_operation TYPE string DEFAULT "" COMMENT "Texte de recherche en anglais";
DEFINE FIELD OVERWRITE input ON TABLE connect_operation TYPE option<object> FLEXIBLE COMMENT "Schéma d'entrée (format de règles de lyxal_core), vérifié par le moteur du Core à l'installation";
DEFINE FIELD OVERWRITE declaration ON TABLE connect_operation TYPE option<object> FLEXIBLE COMMENT "Déclaration (http, pagination, output, errors, functions, idempotency_header, max_pages), écrite à l'installation de la version ; NONE tant qu'elle n'est pas installée";
DEFINE FIELD OVERWRITE installed_at ON TABLE connect_operation TYPE option<datetime> COMMENT "Installation de la version";

DEFINE INDEX OVERWRITE connect_operation_listed ON TABLE connect_operation FIELDS connector, major, listed;
DEFINE INDEX OVERWRITE connect_operation_version ON TABLE connect_operation FIELDS connector, version;
DEFINE INDEX OVERWRITE connect_operation_search_fr ON TABLE connect_operation FIELDS search_fr FULLTEXT ANALYZER connect_search_fr BM25;
DEFINE INDEX OVERWRITE connect_operation_search_en ON TABLE connect_operation FIELDS search_en FULLTEXT ANALYZER connect_search_en BM25;
