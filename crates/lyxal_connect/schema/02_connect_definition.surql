-- ============================================================================
-- TABLES : connect_definition, connect_publication
-- MODULE : lyxal_connect
-- RÔLE   : Versions installées des connecteurs ; jetons de publication
-- ============================================================================
-- Une ligne connect_definition:[connecteur, version] par version installée (à l'activation ou
-- par publication à chaud), écrite par fn::connect_definition_register à la fin de la
-- transaction qui installe le paquet (DefinitionInstaller, Rust : fonctions propres, opérations
-- par fn::connect_operation_register, puis l'en-tête) ; jamais modifiée ensuite, sauf son état.
-- Une seule version en service par connecteur et par version majeure : service_key
-- ("<connecteur>@<majeure>") n'est renseignée que sur la ligne en service, sous un index unique
-- (plusieurs NONE permis en 3.3.4). La liasse du paquet n'est lisible qu'avec
-- connect.installation.manage. Les opérations sont dans connect_operation (une ligne par
-- opération et par version). L'accès sans droits des fonctions de connecteurs
-- (lyxal_connect_runner, ConnectorRunner) lit la ligne en service pour noter, dans l'instruction
-- qui appelle la fonction, l'empreinte qui l'a produite.

DEFINE TABLE OVERWRITE connect_definition
    TYPE NORMAL
    SCHEMAFULL
    PERMISSIONS
        FOR select WHERE fn::connect_can({ action: "catalog_read" }) OR fn::connect_can({ action: "installation" }) OR fn::connect_can({ action: "publish" }) OR fn::connect_can({ action: "worker" })
            OR $session.ac = "lyxal_connect_runner"
        FOR create, update, delete NONE
    COMMENT "Versions installées des connecteurs (paquets connectors/<id>/ : en-tête, opérations déclarées, fonctions propres)";

DEFINE FIELD OVERWRITE connector ON TABLE connect_definition
    TYPE string
    READONLY
    COMMENT "Identifiant du connecteur (snake_case)";

DEFINE FIELD OVERWRITE version ON TABLE connect_definition
    TYPE string
    READONLY
    COMMENT "Version MAJEURE.MINEURE.CORRECTIF";

DEFINE FIELD OVERWRITE major ON TABLE connect_definition
    TYPE int
    READONLY
    COMMENT "Version majeure (préfixe des fonctions propres : fn::connect_op_<id>_v<majeure>_…)";

DEFINE FIELD OVERWRITE fingerprint ON TABLE connect_definition
    TYPE string
    READONLY
    ASSERT string::len($value) = 64
    COMMENT "Empreinte SHA-256 (hexadécimal) du paquet (liste triée « chemin:empreinte » de ses fichiers)";

DEFINE FIELD OVERWRITE bundle ON TABLE connect_definition
    TYPE string
    READONLY
    PERMISSIONS FOR select WHERE fn::connect_can({ action: "installation" })
    COMMENT "Liasse du paquet (fichiers compressés, Base64 ; lisible par connect.installation.manage seulement)";

DEFINE FIELD OVERWRITE functions ON TABLE connect_definition
    TYPE array<string>
    READONLY
    COMMENT "Fonctions propres définies par le paquet (noms sans fn::), relevées par le contrôle du paquet";

DEFINE FIELD OVERWRITE data ON TABLE connect_definition
    TYPE object
    FLEXIBLE
    READONLY
    COMMENT "En-tête du paquet (connector.json, normalisé par le moteur de lyxal_core)";

DEFINE FIELD OVERWRITE services ON TABLE connect_definition
    TYPE array<object>
    FLEXIBLE
    READONLY
    COMMENT "Services de la version ({ id, labels: { fr, en }, operations : nombre })";

DEFINE FIELD OVERWRITE operation_count ON TABLE connect_definition
    TYPE int
    READONLY
    COMMENT "Nombre d'opérations de la version (lignes connect_operation)";

DEFINE FIELD OVERWRITE scopes ON TABLE connect_definition
    TYPE array<string>
    READONLY
    COMMENT "Portées de toutes les opérations (portées qu'une autorisation OAuth peut demander, avec les portées par défaut)";

DEFINE FIELD OVERWRITE origin ON TABLE connect_definition
    TYPE string
    READONLY
    ASSERT $value IN ["release", "publication"]
    COMMENT "Origine : release (paquet embarqué, enregistré à la release et installé à l'activation) ou publication (à chaud)";

DEFINE FIELD OVERWRITE author ON TABLE connect_definition
    TYPE string
    READONLY
    COMMENT "Auteur : system (release) ou identité qui a publié";

DEFINE FIELD OVERWRITE state ON TABLE connect_definition
    TYPE string
    ASSERT $value IN ["in_service", "superseded"]
    COMMENT "in_service (fonctions et opérations en place) ou superseded (remplacée par une version plus récente)";

DEFINE FIELD OVERWRITE service_key ON TABLE connect_definition
    TYPE option<string>
    COMMENT "<connecteur>@<majeure> sur la seule ligne en service (index unique), NONE sinon";

DEFINE FIELD OVERWRITE created_at ON TABLE connect_definition
    TYPE datetime
    DEFAULT time::now()
    READONLY
    COMMENT "Publication";

DEFINE FIELD OVERWRITE superseded_at ON TABLE connect_definition
    TYPE option<datetime>
    COMMENT "Remplacement par une version plus récente";

DEFINE FIELD OVERWRITE search_fr ON TABLE connect_definition
    TYPE string
    READONLY
    DEFAULT ""
    COMMENT "Texte de recherche en français : identifiant, libellés traduits (lyxal_i18n) du connecteur et de ses catégories, identifiants et libellés de ses services ; écrit à l'enregistrement de la version (les opérations se cherchent dans connect_operation)";

DEFINE FIELD OVERWRITE search_en ON TABLE connect_definition
    TYPE string
    READONLY
    DEFAULT ""
    COMMENT "Texte de recherche en anglais (mêmes éléments que search_fr)";

-- Recherche plein texte du catalogue : un analyseur par langue (racines snowball), index BM25
-- sur chaque texte ; fn::connect_definition_list({ query }) cherche dans les deux. Les mêmes
-- analyseurs servent aux paquets et aux opérations (schema/10_connect_package.surql)
DEFINE ANALYZER OVERWRITE connect_search_fr TOKENIZERS blank, class, punct FILTERS lowercase, ascii, snowball(french);
DEFINE ANALYZER OVERWRITE connect_search_en TOKENIZERS blank, class, punct FILTERS lowercase, ascii, snowball(english);

DEFINE INDEX OVERWRITE connect_definition_service ON TABLE connect_definition FIELDS service_key UNIQUE;
DEFINE INDEX OVERWRITE connect_definition_search_fr ON TABLE connect_definition FIELDS search_fr FULLTEXT ANALYZER connect_search_fr BM25;
DEFINE INDEX OVERWRITE connect_definition_search_en ON TABLE connect_definition FIELDS search_en FULLTEXT ANALYZER connect_search_en BM25;
DEFINE INDEX OVERWRITE connect_definition_connector ON TABLE connect_definition FIELDS connector, major;

-- ----------------------------------------------------------------------------
-- connect_publication : jeton d'une installation ou d'une publication (60 s, usage unique)
-- ----------------------------------------------------------------------------
-- Ouvert par fn::connect_definition_publish_begin (session de l'appelant pour une publication,
-- session système pour une release), consommé par fn::connect_definition_register ou
-- fn::connect_definition_publish_fail (session système). Purgé par fn::connect_purge_due.

DEFINE TABLE OVERWRITE connect_publication
    TYPE NORMAL
    SCHEMAFULL
    PERMISSIONS
        FOR select WHERE fn::connect_can({ action: "publish" }) OR fn::connect_can({ action: "worker" })
        FOR create WHERE fn::connect_can({ action: "publish" })
        FOR update NONE
        FOR delete WHERE fn::connect_can({ action: "worker" })
    COMMENT "Jetons de publication d'un connecteur (60 s, usage unique)";

-- Garde : un jeton créé directement suit fn::connect_definition_publish_begin
-- (fn::connect_publication_write_allowed)
DEFINE EVENT OVERWRITE connect_publication_guard ON TABLE connect_publication
WHEN $event = "CREATE" AND !fn::connect_caller().system
THEN {
    IF !fn::connect_publication_write_allowed($after) {
        THROW "CONNECT_WRITE_FORBIDDEN";
    };
};

DEFINE FIELD OVERWRITE connector ON TABLE connect_publication TYPE string READONLY COMMENT "Connecteur";
DEFINE FIELD OVERWRITE version ON TABLE connect_publication TYPE string READONLY COMMENT "Version annoncée";
DEFINE FIELD OVERWRITE fingerprint ON TABLE connect_publication TYPE string READONLY COMMENT "Empreinte annoncée du texte";
DEFINE FIELD OVERWRITE origin ON TABLE connect_publication
    TYPE string
    READONLY
    ASSERT $value IN ["release", "publication"]
    COMMENT "release ou publication";
DEFINE FIELD OVERWRITE actor ON TABLE connect_publication TYPE string READONLY COMMENT "Auteur (system ou identité)";
DEFINE FIELD OVERWRITE expires_at ON TABLE connect_publication TYPE datetime READONLY COMMENT "Échéance du jeton";
DEFINE FIELD OVERWRITE consumed_at ON TABLE connect_publication TYPE option<datetime> COMMENT "Consommation (enregistrement ou échec)";
DEFINE FIELD OVERWRITE created_at ON TABLE connect_publication TYPE datetime DEFAULT time::now() READONLY COMMENT "Ouverture";
