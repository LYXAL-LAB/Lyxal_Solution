# Couverture du connecteur `api_carto`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : 6 descriptions OpenAPI, version `2.10.7` (OpenAPI en 6 fichiers)
* Empreinte de la spécification : `sha256:4542694bd337b1f5131899c7a3dbc2f6ac541eefd591bf2a7a8b5a4087dd6d38`
* Source : https://apicarto.ign.fr/api/doc/<module>.yml (six modules, téléchargés le 2026-12-21, non recopiés)
* Licence de la spécification : aucune licence déclarée : descriptions non recopiées dans le dépôt, lues pour les noms, chemins et schémas
* Version du connecteur : `0.1.1`
* Opérations : 37 générées, 0 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `admin_boundaries` | `boundary_commune_list` | `GET /api/limites-administratives/commune` | read | — | http_status |
| `admin_boundaries` | `boundary_departement_list` | `GET /api/limites-administratives/departement` | read | — | http_status |
| `admin_boundaries` | `boundary_region_list` | `GET /api/limites-administratives/region` | read | — | http_status |
| `agricultural_parcels` | `rpg_v1_list` | `GET /api/rpg/v1` | read | — | http_status |
| `agricultural_parcels` | `rpg_v2_list` | `GET /api/rpg/v2` | read | — | http_status |
| `cadastre` | `cadastre_commune_list` | `GET /api/cadastre/commune` | read | — | http_status |
| `cadastre` | `cadastre_division_list` | `GET /api/cadastre/division` | read | — | http_status |
| `cadastre` | `cadastre_locator_list` | `GET /api/cadastre/localisant` | read | — | http_status |
| `cadastre` | `cadastre_parcel_list` | `GET /api/cadastre/parcelle` | read | — | http_status |
| `cadastre` | `cadastre_sheet_list` | `GET /api/cadastre/feuille` | read | — | http_status |
| `nature` | `corsica_reserve_list` | `GET /api/nature/rnc` | read | — | http_status |
| `nature` | `hunting_reserve_list` | `GET /api/nature/rncf` | read | — | http_status |
| `nature` | `national_park_list` | `GET /api/nature/pn` | read | — | http_status |
| `nature` | `national_reserve_list` | `GET /api/nature/rnn` | read | — | http_status |
| `nature` | `natura2000_bird_list` | `GET /api/nature/natura-oiseaux` | read | — | http_status |
| `nature` | `natura2000_habitat_list` | `GET /api/nature/natura-habitat` | read | — | http_status |
| `nature` | `regional_park_list` | `GET /api/nature/pnr` | read | — | http_status |
| `nature` | `znieff1_list` | `GET /api/nature/znieff1` | read | — | http_status |
| `nature` | `znieff2_list` | `GET /api/nature/znieff2` | read | — | http_status |
| `postal_codes` | `postal_code_commune_list` | `GET /api/codes-postaux/communes/{codePostal}` | read | — | http_status |
| `urban_planning` | `easement_act_list` | `GET /api/gpu/acte-sup` | read | — | http_status |
| `urban_planning` | `easement_area_line_list` | `GET /api/gpu/assiette-sup-l` | read | — | http_status |
| `urban_planning` | `easement_area_point_list` | `GET /api/gpu/assiette-sup-p` | read | — | http_status |
| `urban_planning` | `easement_area_surface_list` | `GET /api/gpu/assiette-sup-s` | read | — | http_status |
| `urban_planning` | `easement_generator_line_list` | `GET /api/gpu/generateur-sup-l` | read | — | http_status |
| `urban_planning` | `easement_generator_point_list` | `GET /api/gpu/generateur-sup-p` | read | — | http_status |
| `urban_planning` | `easement_generator_surface_list` | `GET /api/gpu/generateur-sup-s` | read | — | http_status |
| `urban_planning` | `urban_document_list` | `GET /api/gpu/document` | read | — | http_status |
| `urban_planning` | `urban_info_line_list` | `GET /api/gpu/info-lin` | read | — | http_status |
| `urban_planning` | `urban_info_point_list` | `GET /api/gpu/info-pct` | read | — | http_status |
| `urban_planning` | `urban_info_surface_list` | `GET /api/gpu/info-surf` | read | — | http_status |
| `urban_planning` | `urban_municipality_list` | `GET /api/gpu/municipality` | read | — | http_status |
| `urban_planning` | `urban_prescription_line_list` | `GET /api/gpu/prescription-lin` | read | — | http_status |
| `urban_planning` | `urban_prescription_point_list` | `GET /api/gpu/prescription-pct` | read | — | http_status |
| `urban_planning` | `urban_prescription_surface_list` | `GET /api/gpu/prescription-surf` | read | — | http_status |
| `urban_planning` | `urban_sector_list` | `GET /api/gpu/secteur-cc` | read | — | http_status |
| `urban_planning` | `urban_zone_list` | `GET /api/gpu/zone-urba` | read | — | http_status |

Écrites à la main et gardées : `service_check`.

## Opérations exclues

Aucune.

## Écarts depuis la génération précédente

Version `0.1.1` (spécification `2.10.7`) : ajouts ou modifications compatibles.
* Modifiées : `cadastre_commune_list`, `cadastre_division_list`, `cadastre_locator_list`, `cadastre_parcel_list`, `cadastre_sheet_list`

## Points à relire

- [x] `auth` : moyens none : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai service_check ; « qui suis-je » absent
- [x] `cases` : cadastre_commune_list : entrées du cas fixées par les réglages (code_insee) ; cadastre_division_list : entrées du cas fixées par les réglages (code_com, code_dep)
- [x] `errors` : boundary_commune_list : aucune forme d'erreur reconnue (http_status) ; boundary_departement_list : aucune forme d'erreur reconnue (http_status) ; boundary_region_list : aucune forme d'erreur reconnue (http_status) ; cadastre_commune_list : aucune forme d'erreur reconnue (http_status) ; cadastre_division_list : aucune forme d'erreur reconnue (http_status) ; cadastre_locator_list : aucune forme d'erreur reconnue (http_status) ; cadastre_parcel_list : aucune forme d'erreur reconnue (http_status) ; cadastre_sheet_list : aucune forme d'erreur reconnue (http_status) ; corsica_reserve_list : aucune forme d'erreur reconnue (http_status) ; easement_act_list : aucune forme d'erreur reconnue (http_status) ; easement_area_line_list : aucune forme d'erreur reconnue (http_status) ; easement_area_point_list : aucune forme d'erreur reconnue (http_status) ; easement_area_surface_list : aucune forme d'erreur reconnue (http_status) ; easement_generator_line_list : aucune forme d'erreur reconnue (http_status) ; easement_generator_point_list : aucune forme d'erreur reconnue (http_status) ; easement_generator_surface_list : aucune forme d'erreur reconnue (http_status) ; hunting_reserve_list : aucune forme d'erreur reconnue (http_status) ; national_park_list : aucune forme d'erreur reconnue (http_status) ; national_reserve_list : aucune forme d'erreur reconnue (http_status) ; natura2000_bird_list : aucune forme d'erreur reconnue (http_status) ; natura2000_habitat_list : aucune forme d'erreur reconnue (http_status) ; postal_code_commune_list : aucune forme d'erreur reconnue (http_status) ; regional_park_list : aucune forme d'erreur reconnue (http_status) ; rpg_v1_list : aucune forme d'erreur reconnue (http_status) ; rpg_v2_list : aucune forme d'erreur reconnue (http_status) ; urban_document_list : aucune forme d'erreur reconnue (http_status) ; urban_info_line_list : aucune forme d'erreur reconnue (http_status) ; urban_info_point_list : aucune forme d'erreur reconnue (http_status) ; urban_info_surface_list : aucune forme d'erreur reconnue (http_status) ; urban_municipality_list : aucune forme d'erreur reconnue (http_status) ; urban_prescription_line_list : aucune forme d'erreur reconnue (http_status) ; urban_prescription_point_list : aucune forme d'erreur reconnue (http_status) ; urban_prescription_surface_list : aucune forme d'erreur reconnue (http_status) ; urban_sector_list : aucune forme d'erreur reconnue (http_status) ; urban_zone_list : aucune forme d'erreur reconnue (http_status) ; znieff1_list : aucune forme d'erreur reconnue (http_status) ; znieff2_list : aucune forme d'erreur reconnue (http_status)
- [x] `i18n` : clés lyxal_i18n connect.api_carto.name, connect.api_carto.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : cadastre_commune_list.code_dep : motif remplacé par les réglages ([inputs.patterns]) ; cadastre_commune_list.code_insee : motif remplacé par les réglages ([inputs.patterns]) ; cadastre_division_list.code_dep : motif remplacé par les réglages ([inputs.patterns]) ; cadastre_division_list.code_insee : motif remplacé par les réglages ([inputs.patterns]) ; cadastre_locator_list.code_insee : motif remplacé par les réglages ([inputs.patterns]) ; cadastre_parcel_list.code_insee : motif remplacé par les réglages ([inputs.patterns]) ; cadastre_sheet_list.code_dep : motif remplacé par les réglages ([inputs.patterns]) ; cadastre_sheet_list.code_insee : motif remplacé par les réglages ([inputs.patterns])
- [x] `license` : licence de la spécification : aucune licence déclarée : descriptions non recopiées dans le dépôt, lues pour les noms, chemins et schémas
- [x] `pagination` : boundary_commune_list : liste sans pagination reconnue (none) ; boundary_departement_list : liste sans pagination reconnue (none) ; boundary_region_list : liste sans pagination reconnue (none) ; cadastre_commune_list : liste sans pagination reconnue (none) ; cadastre_division_list : liste sans pagination reconnue (none) ; cadastre_locator_list : liste sans pagination reconnue (none) ; cadastre_parcel_list : liste sans pagination reconnue (none) ; cadastre_sheet_list : liste sans pagination reconnue (none) ; corsica_reserve_list : liste sans pagination reconnue (none) ; easement_act_list : liste sans pagination reconnue (none) ; easement_area_line_list : liste sans pagination reconnue (none) ; easement_area_point_list : liste sans pagination reconnue (none) ; easement_area_surface_list : liste sans pagination reconnue (none) ; easement_generator_line_list : liste sans pagination reconnue (none) ; easement_generator_point_list : liste sans pagination reconnue (none) ; easement_generator_surface_list : liste sans pagination reconnue (none) ; hunting_reserve_list : liste sans pagination reconnue (none) ; national_park_list : liste sans pagination reconnue (none) ; national_reserve_list : liste sans pagination reconnue (none) ; natura2000_bird_list : liste sans pagination reconnue (none) ; natura2000_habitat_list : liste sans pagination reconnue (none) ; regional_park_list : liste sans pagination reconnue (none) ; rpg_v1_list : liste sans pagination reconnue (none) ; rpg_v2_list : liste sans pagination reconnue (none) ; urban_document_list : liste sans pagination reconnue (none) ; urban_info_line_list : liste sans pagination reconnue (none) ; urban_info_point_list : liste sans pagination reconnue (none) ; urban_info_surface_list : liste sans pagination reconnue (none) ; urban_municipality_list : liste sans pagination reconnue (none) ; urban_prescription_line_list : liste sans pagination reconnue (none) ; urban_prescription_point_list : liste sans pagination reconnue (none) ; urban_prescription_surface_list : liste sans pagination reconnue (none) ; urban_sector_list : liste sans pagination reconnue (none) ; urban_zone_list : liste sans pagination reconnue (none) ; znieff1_list : liste sans pagination reconnue (none) ; znieff2_list : liste sans pagination reconnue (none)
- [x] `rate_limit` : débit non déclaré (documentation du service) et limites des réponses (4 Mio)
