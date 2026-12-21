# Couverture du connecteur `insee_metadonnees`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Metadata API V2, version `3.0.7` (OpenAPI 3.1.0)
* Empreinte de la spécification : `sha256:e389209881f5adce86aaae78a827e23b72041e7cb9f9311074ba5ca5f5e6f74d`
* Source : https://api-apimanager.insee.fr/portal/environments/DEFAULT/apis/5029cf12-e930-4d24-a9cf-12e9307d241d/pages/0281add3-46ef-486d-81ad-d346ef086d12/content (API Métadonnées V2, version 3.0.7, téléchargée le 2026-12-21, non recopiée)
* Licence de la spécification : aucune licence déclarée par la description : non recopiée dans le dépôt, lue pour les noms, chemins et schémas
* Version du connecteur : `0.1.0`
* Opérations : 99 générées, 6 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `classifications` | `classification_item_get` | `GET /codes/{nomenclature}/{niveau}/{code}` | read | — | http_status |
| `concepts` | `concept_definition_list` | `GET /concepts/definitions` | read | — | http_status |
| `geography` | `arrondissement_ascendant_list` | `GET /geo/arrondissement/{code}/ascendants` | read | — | http_status |
| `geography` | `arrondissement_descendant_list` | `GET /geo/arrondissement/{code}/descendants` | read | — | http_status |
| `geography` | `arrondissement_get` | `GET /geo/arrondissement/{code}` | read | — | http_status |
| `geography` | `arrondissement_list` | `GET /geo/arrondissements` | read | — | http_status |
| `geography` | `arrondissement_predecessor_list` | `GET /geo/arrondissement/{code}/precedents` | read | — | http_status |
| `geography` | `arrondissement_projection_list` | `GET /geo/arrondissement/{code}/projetes` | read | — | http_status |
| `geography` | `arrondissement_successor_list` | `GET /geo/arrondissement/{code}/suivants` | read | — | http_status |
| `geography` | `associated_municipality_ascendant_list` | `GET /geo/communeAssociee/{code}/ascendants` | read | — | http_status |
| `geography` | `associated_municipality_get` | `GET /geo/communeAssociee/{code}` | read | — | http_status |
| `geography` | `associated_municipality_list` | `GET /geo/communesAssociees` | read | — | http_status |
| `geography` | `attraction_area_descendant_list` | `GET /geo/aireDAttractionDesVilles2020/{code}/descendants` | read | — | http_status |
| `geography` | `attraction_area_get` | `GET /geo/aireDAttractionDesVilles2020/{code}` | read | — | http_status |
| `geography` | `attraction_area_list` | `GET /geo/airesDAttractionDesVilles2020` | read | — | http_status |
| `geography` | `canton_ascendant_list` | `GET /geo/canton/{code}/ascendants` | read | — | http_status |
| `geography` | `canton_get` | `GET /geo/canton/{code}` | read | — | http_status |
| `geography` | `canton_intersection_list` | `GET /geo/canton/{code}/intersections` | read | — | http_status |
| `geography` | `canton_list` | `GET /geo/cantons` | read | — | http_status |
| `geography` | `canton_or_city_ascendant_list` | `GET /geo/cantonOuVille/{code}/ascendants` | read | — | http_status |
| `geography` | `canton_or_city_descendant_list` | `GET /geo/cantonOuVille/{code}/descendants` | read | — | http_status |
| `geography` | `canton_or_city_get` | `GET /geo/cantonOuVille/{code}` | read | — | http_status |
| `geography` | `canton_or_city_list` | `GET /geo/cantonsEtVilles` | read | — | http_status |
| `geography` | `canton_or_city_predecessor_list` | `GET /geo/cantonOuVille/{code}/precedents` | read | — | http_status |
| `geography` | `canton_or_city_projection_list` | `GET /geo/cantonOuVille/{code}/projetes` | read | — | http_status |
| `geography` | `canton_or_city_successor_list` | `GET /geo/cantonOuVille/{code}/suivants` | read | — | http_status |
| `geography` | `canton_predecessor_list` | `GET /geo/canton/{code}/precedents` | read | — | http_status |
| `geography` | `canton_projection_list` | `GET /geo/canton/{code}/projetes` | read | — | http_status |
| `geography` | `canton_successor_list` | `GET /geo/canton/{code}/suivants` | read | — | http_status |
| `geography` | `country_descendant_list` | `GET /geo/pays/{code}/descendants` | read | — | http_status |
| `geography` | `country_get` | `GET /geo/pays/{code}` | read | — | http_status |
| `geography` | `country_list` | `GET /geo/pays` | read | — | http_status |
| `geography` | `country_predecessor_list` | `GET /geo/pays/{code}/precedents` | read | — | http_status |
| `geography` | `country_successor_list` | `GET /geo/pays/{code}/suivants` | read | — | http_status |
| `geography` | `delegated_municipality_ascendant_list` | `GET /geo/communeDeleguee/{code}/ascendants` | read | — | http_status |
| `geography` | `delegated_municipality_get` | `GET /geo/communeDeleguee/{code}` | read | — | http_status |
| `geography` | `delegated_municipality_list` | `GET /geo/communesDeleguees` | read | — | http_status |
| `geography` | `department_ascendant_list` | `GET /geo/departement/{code}/ascendants` | read | — | http_status |
| `geography` | `department_descendant_list` | `GET /geo/departement/{code}/descendants` | read | — | http_status |
| `geography` | `department_get` | `GET /geo/departement/{code}` | read | — | http_status |
| `geography` | `department_list` | `GET /geo/departements` | read | — | http_status |
| `geography` | `department_predecessor_list` | `GET /geo/departement/{code}/precedents` | read | — | http_status |
| `geography` | `department_projection_list` | `GET /geo/departement/{code}/projetes` | read | — | http_status |
| `geography` | `department_successor_list` | `GET /geo/departement/{code}/suivants` | read | — | http_status |
| `geography` | `district_ascendant_list` | `GET /geo/district/{code}/ascendants` | read | — | http_status |
| `geography` | `district_get` | `GET /geo/district/{code}` | read | — | http_status |
| `geography` | `employment_zone_descendant_list` | `GET /geo/zoneDEmploi2020/{code}/descendants` | read | — | http_status |
| `geography` | `employment_zone_get` | `GET /geo/zoneDEmploi2020/{code}` | read | — | http_status |
| `geography` | `employment_zone_list` | `GET /geo/zonesDEmploi2020` | read | — | http_status |
| `geography` | `intercommunality_descendant_list` | `GET /geo/intercommunalite/{code}/descendants` | read | — | http_status |
| `geography` | `intercommunality_get` | `GET /geo/intercommunalite/{code}` | read | — | http_status |
| `geography` | `intercommunality_list` | `GET /geo/intercommunalites` | read | — | http_status |
| `geography` | `intercommunality_predecessor_list` | `GET /geo/intercommunalite/{code}/precedents` | read | — | http_status |
| `geography` | `intercommunality_projection_list` | `GET /geo/intercommunalite/{code}/projetes` | read | — | http_status |
| `geography` | `intercommunality_successor_list` | `GET /geo/intercommunalite/{code}/suivants` | read | — | http_status |
| `geography` | `iris_ascendant_list` | `GET /geo/iris/{code}/ascendants` | read | — | http_status |
| `geography` | `iris_get` | `GET /geo/iris/{code}` | read | — | http_status |
| `geography` | `iris_list` | `GET /geo/iris` | read | — | http_status |
| `geography` | `living_area_descendant_list` | `GET /geo/bassinDeVie2022/{code}/descendants` | read | — | http_status |
| `geography` | `living_area_get` | `GET /geo/bassinDeVie2022/{code}` | read | — | http_status |
| `geography` | `living_area_list` | `GET /geo/bassinsDeVie2022` | read | — | http_status |
| `geography` | `municipal_arrondissement_ascendant_list` | `GET /geo/arrondissementMunicipal/{code}/ascendants` | read | — | http_status |
| `geography` | `municipal_arrondissement_get` | `GET /geo/arrondissementMunicipal/{code}` | read | — | http_status |
| `geography` | `municipal_arrondissement_list` | `GET /geo/arrondissementsMunicipaux` | read | — | http_status |
| `geography` | `municipal_arrondissement_predecessor_list` | `GET /geo/arrondissementMunicipal/{code}/precedents` | read | — | http_status |
| `geography` | `municipal_arrondissement_projection_list` | `GET /geo/arrondissementMunicipal/{code}/projetes` | read | — | http_status |
| `geography` | `municipal_arrondissement_successor_list` | `GET /geo/arrondissementMunicipal/{code}/suivants` | read | — | http_status |
| `geography` | `municipality_ascendant_list` | `GET /geo/commune/{code}/ascendants` | read | — | http_status |
| `geography` | `municipality_descendant_list` | `GET /geo/commune/{code}/descendants` | read | — | http_status |
| `geography` | `municipality_get` | `GET /geo/commune/{code}` | read | — | http_status |
| `geography` | `municipality_intersection_list` | `GET /geo/commune/{code}/intersections` | read | — | http_status |
| `geography` | `municipality_list` | `GET /geo/communes` | read | — | http_status |
| `geography` | `municipality_predecessor_list` | `GET /geo/commune/{code}/precedents` | read | — | http_status |
| `geography` | `municipality_projection_list` | `GET /geo/commune/{code}/projetes` | read | — | http_status |
| `geography` | `municipality_successor_list` | `GET /geo/commune/{code}/suivants` | read | — | http_status |
| `geography` | `overseas_collectivity_descendant_list` | `GET /geo/collectiviteDOutreMer/{code}/descendants` | read | — | http_status |
| `geography` | `overseas_collectivity_get` | `GET /geo/collectiviteDOutreMer/{code}` | read | — | http_status |
| `geography` | `overseas_collectivity_list` | `GET /geo/collectivitesDOutreMer` | read | — | http_status |
| `geography` | `priority_district_get` | `GET /geo/quartierPrioritaireDeLaPolitiqueDeLaVille2024/{code}` | read | — | http_status |
| `geography` | `priority_district_intersection_list` | `GET /geo/quartierPrioritaireDeLaPolitiqueDeLaVille2024/{code}/intersections` | read | — | http_status |
| `geography` | `priority_district_list` | `GET /geo/quartiersPrioritairesDeLaPolitiqueDeLaVille2024` | read | — | http_status |
| `geography` | `region_descendant_list` | `GET /geo/region/{code}/descendants` | read | — | http_status |
| `geography` | `region_get` | `GET /geo/region/{code}` | read | — | http_status |
| `geography` | `region_list` | `GET /geo/regions` | read | — | http_status |
| `geography` | `region_predecessor_list` | `GET /geo/region/{code}/precedents` | read | — | http_status |
| `geography` | `region_projection_list` | `GET /geo/region/{code}/projetes` | read | — | http_status |
| `geography` | `region_successor_list` | `GET /geo/region/{code}/suivants` | read | — | http_status |
| `geography` | `territorial_constituency_ascendant_list` | `GET /geo/circonscriptionTerritoriale/{code}/ascendants` | read | — | http_status |
| `geography` | `territorial_constituency_get` | `GET /geo/circonscriptionTerritoriale/{code}` | read | — | http_status |
| `geography` | `urban_unit_descendant_list` | `GET /geo/uniteUrbaine2020/{code}/descendants` | read | — | http_status |
| `geography` | `urban_unit_get` | `GET /geo/uniteUrbaine2020/{code}` | read | — | http_status |
| `geography` | `urban_unit_list` | `GET /geo/unitesUrbaines2020` | read | — | http_status |
| `structures` | `code_list_get` | `GET /structures/codelist/{agency}/{id}/{version}` | read | — | http_status |
| `structures` | `code_list_latest_get` | `GET /structures/codelist/{agency}/{id}` | read | — | http_status |
| `structures` | `documentation_item_get` | `GET /structures/item/{agency}/{id}/{version}` | read | — | http_status |
| `structures` | `documentation_item_latest_get` | `GET /structures/item/{agency}/{id}` | read | — | http_status |
| `structures` | `file_structure_get` | `GET /structures/fichier/{agency}/{id}/{version}` | read | — | http_status |
| `structures` | `file_structure_latest_get` | `GET /structures/fichier/{agency}/{id}` | read | — | http_status |
| `structures` | `operation_file_structure_list` | `GET /structures/operation/{id}/fichiers` | read | — | http_status |

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `GET /concepts/definition/{id}` | réponse décrite par des schémas extérieurs à la description, non publiés avec elle (ROADMAP) | réglages |
| `GET /operations/indicateur/{id}` | réponse décrite par des schémas extérieurs à la description, non publiés avec elle (ROADMAP) | réglages |
| `GET /operations/operation/{id}` | réponse décrite par des schémas extérieurs à la description, non publiés avec elle (ROADMAP) | réglages |
| `GET /operations/rapportQualite/{id}` | réponse décrite par des schémas extérieurs à la description, non publiés avec elle (ROADMAP) | réglages |
| `GET /operations/serie/{id}` | réponse décrite par des schémas extérieurs à la description, non publiés avec elle (ROADMAP) | réglages |
| `GET /operations/series` | réponse décrite par des schémas extérieurs à la description, non publiés avec elle (ROADMAP) | réglages |

## Écarts depuis la génération précédente

Première génération (version `0.1.0`, spécification `3.0.7`).

## Points à relire

- [x] `auth` : moyens none : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai region_list ; « qui suis-je » absent
- [x] `cases` : intercommunality_descendant_list : exemple du paramètre type contraire à son schéma, écarté ; municipality_descendant_list : exemple du paramètre type contraire à son schéma, écarté
- [x] `core` : règle manquante du Core (signalée au CTO, non ajoutée) : uuid en texte (la règle uuid du Core n'accepte qu'un UUID natif) : remplacé par regex
- [x] `errors` : arrondissement_ascendant_list : aucune forme d'erreur reconnue (http_status) ; arrondissement_descendant_list : aucune forme d'erreur reconnue (http_status) ; arrondissement_get : aucune forme d'erreur reconnue (http_status) ; arrondissement_list : aucune forme d'erreur reconnue (http_status) ; arrondissement_predecessor_list : aucune forme d'erreur reconnue (http_status) ; arrondissement_projection_list : aucune forme d'erreur reconnue (http_status) ; arrondissement_successor_list : aucune forme d'erreur reconnue (http_status) ; associated_municipality_ascendant_list : aucune forme d'erreur reconnue (http_status) ; associated_municipality_get : aucune forme d'erreur reconnue (http_status) ; associated_municipality_list : aucune forme d'erreur reconnue (http_status) ; attraction_area_descendant_list : aucune forme d'erreur reconnue (http_status) ; attraction_area_get : aucune forme d'erreur reconnue (http_status) ; attraction_area_list : aucune forme d'erreur reconnue (http_status) ; canton_ascendant_list : aucune forme d'erreur reconnue (http_status) ; canton_get : aucune forme d'erreur reconnue (http_status) ; canton_intersection_list : aucune forme d'erreur reconnue (http_status) ; canton_list : aucune forme d'erreur reconnue (http_status) ; canton_or_city_ascendant_list : aucune forme d'erreur reconnue (http_status) ; canton_or_city_descendant_list : aucune forme d'erreur reconnue (http_status) ; canton_or_city_get : aucune forme d'erreur reconnue (http_status) ; canton_or_city_list : aucune forme d'erreur reconnue (http_status) ; canton_or_city_predecessor_list : aucune forme d'erreur reconnue (http_status) ; canton_or_city_projection_list : aucune forme d'erreur reconnue (http_status) ; canton_or_city_successor_list : aucune forme d'erreur reconnue (http_status) ; canton_predecessor_list : aucune forme d'erreur reconnue (http_status) ; canton_projection_list : aucune forme d'erreur reconnue (http_status) ; canton_successor_list : aucune forme d'erreur reconnue (http_status) ; classification_item_get : aucune forme d'erreur reconnue (http_status) ; code_list_get : aucune forme d'erreur reconnue (http_status) ; code_list_latest_get : aucune forme d'erreur reconnue (http_status) ; concept_definition_list : aucune forme d'erreur reconnue (http_status) ; country_descendant_list : aucune forme d'erreur reconnue (http_status) ; country_get : aucune forme d'erreur reconnue (http_status) ; country_list : aucune forme d'erreur reconnue (http_status) ; country_predecessor_list : aucune forme d'erreur reconnue (http_status) ; country_successor_list : aucune forme d'erreur reconnue (http_status) ; delegated_municipality_ascendant_list : aucune forme d'erreur reconnue (http_status) ; delegated_municipality_get : aucune forme d'erreur reconnue (http_status) ; delegated_municipality_list : aucune forme d'erreur reconnue (http_status) ; department_ascendant_list : aucune forme d'erreur reconnue (http_status) ; department_descendant_list : aucune forme d'erreur reconnue (http_status) ; department_get : aucune forme d'erreur reconnue (http_status) ; department_list : aucune forme d'erreur reconnue (http_status) ; department_predecessor_list : aucune forme d'erreur reconnue (http_status) ; department_projection_list : aucune forme d'erreur reconnue (http_status) ; department_successor_list : aucune forme d'erreur reconnue (http_status) ; district_ascendant_list : aucune forme d'erreur reconnue (http_status) ; district_get : aucune forme d'erreur reconnue (http_status) ; documentation_item_get : aucune forme d'erreur reconnue (http_status) ; documentation_item_latest_get : aucune forme d'erreur reconnue (http_status) ; employment_zone_descendant_list : aucune forme d'erreur reconnue (http_status) ; employment_zone_get : aucune forme d'erreur reconnue (http_status) ; employment_zone_list : aucune forme d'erreur reconnue (http_status) ; file_structure_get : aucune forme d'erreur reconnue (http_status) ; file_structure_latest_get : aucune forme d'erreur reconnue (http_status) ; intercommunality_descendant_list : aucune forme d'erreur reconnue (http_status) ; intercommunality_get : aucune forme d'erreur reconnue (http_status) ; intercommunality_list : aucune forme d'erreur reconnue (http_status) ; intercommunality_predecessor_list : aucune forme d'erreur reconnue (http_status) ; intercommunality_projection_list : aucune forme d'erreur reconnue (http_status) ; intercommunality_successor_list : aucune forme d'erreur reconnue (http_status) ; iris_ascendant_list : aucune forme d'erreur reconnue (http_status) ; iris_get : aucune forme d'erreur reconnue (http_status) ; iris_list : aucune forme d'erreur reconnue (http_status) ; living_area_descendant_list : aucune forme d'erreur reconnue (http_status) ; living_area_get : aucune forme d'erreur reconnue (http_status) ; living_area_list : aucune forme d'erreur reconnue (http_status) ; municipal_arrondissement_ascendant_list : aucune forme d'erreur reconnue (http_status) ; municipal_arrondissement_get : aucune forme d'erreur reconnue (http_status) ; municipal_arrondissement_list : aucune forme d'erreur reconnue (http_status) ; municipal_arrondissement_predecessor_list : aucune forme d'erreur reconnue (http_status) ; municipal_arrondissement_projection_list : aucune forme d'erreur reconnue (http_status) ; municipal_arrondissement_successor_list : aucune forme d'erreur reconnue (http_status) ; municipality_ascendant_list : aucune forme d'erreur reconnue (http_status) ; municipality_descendant_list : aucune forme d'erreur reconnue (http_status) ; municipality_get : aucune forme d'erreur reconnue (http_status) ; municipality_intersection_list : aucune forme d'erreur reconnue (http_status) ; municipality_list : aucune forme d'erreur reconnue (http_status) ; municipality_predecessor_list : aucune forme d'erreur reconnue (http_status) ; municipality_projection_list : aucune forme d'erreur reconnue (http_status) ; municipality_successor_list : aucune forme d'erreur reconnue (http_status) ; operation_file_structure_list : aucune forme d'erreur reconnue (http_status) ; overseas_collectivity_descendant_list : aucune forme d'erreur reconnue (http_status) ; overseas_collectivity_get : aucune forme d'erreur reconnue (http_status) ; overseas_collectivity_list : aucune forme d'erreur reconnue (http_status) ; priority_district_get : aucune forme d'erreur reconnue (http_status) ; priority_district_intersection_list : aucune forme d'erreur reconnue (http_status) ; priority_district_list : aucune forme d'erreur reconnue (http_status) ; region_descendant_list : aucune forme d'erreur reconnue (http_status) ; region_get : aucune forme d'erreur reconnue (http_status) ; region_list : aucune forme d'erreur reconnue (http_status) ; region_predecessor_list : aucune forme d'erreur reconnue (http_status) ; region_projection_list : aucune forme d'erreur reconnue (http_status) ; region_successor_list : aucune forme d'erreur reconnue (http_status) ; territorial_constituency_ascendant_list : aucune forme d'erreur reconnue (http_status) ; territorial_constituency_get : aucune forme d'erreur reconnue (http_status) ; urban_unit_descendant_list : aucune forme d'erreur reconnue (http_status) ; urban_unit_get : aucune forme d'erreur reconnue (http_status) ; urban_unit_list : aucune forme d'erreur reconnue (http_status)
- [x] `i18n` : clés lyxal_i18n connect.insee_metadonnees.name, connect.insee_metadonnees.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : arrondissement_projection_list.date_projection : type date de la spécification lu comme un texte au format date ; arrondissement_successor_list.date : type date de la spécification lu comme un texte au format date ; canton_or_city_projection_list.date_projection : type date de la spécification lu comme un texte au format date ; canton_or_city_successor_list.date : type date de la spécification lu comme un texte au format date ; canton_projection_list.date_projection : type date de la spécification lu comme un texte au format date ; canton_successor_list.date : type date de la spécification lu comme un texte au format date ; country_predecessor_list.date : type date de la spécification lu comme un texte au format date ; country_successor_list.date : type date de la spécification lu comme un texte au format date ; department_projection_list.date_projection : type date de la spécification lu comme un texte au format date ; department_successor_list.date : type date de la spécification lu comme un texte au format date ; intercommunality_projection_list.date_projection : type date de la spécification lu comme un texte au format date ; intercommunality_successor_list.date : type date de la spécification lu comme un texte au format date ; municipal_arrondissement_projection_list.date : type date de la spécification lu comme un texte au format date ; municipal_arrondissement_projection_list.date_projection : type date de la spécification lu comme un texte au format date ; municipal_arrondissement_successor_list.date : type date de la spécification lu comme un texte au format date ; municipality_projection_list.date_projection : type date de la spécification lu comme un texte au format date ; municipality_successor_list.date : type date de la spécification lu comme un texte au format date ; region_projection_list.date_projection : type date de la spécification lu comme un texte au format date ; region_successor_list.date : type date de la spécification lu comme un texte au format date
- [x] `license` : licence de la spécification : aucune licence déclarée par la description : non recopiée dans le dépôt, lue pour les noms, chemins et schémas
- [x] `rate_limit` : débit déclaré : {"level": "installation", "per_second": 100} (documentation du service) et limites des réponses (4 Mio)
