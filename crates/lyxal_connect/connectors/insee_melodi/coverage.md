# Couverture du connecteur `insee_melodi`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Melodi, version `1.13.1` (OpenAPI 3.0.1)
* Empreinte de la spécification : `sha256:fd10bf11419f85e09b706bfd32ad8b2d7b99af5bbd4074f0d9bee11a43eea270`
* Source : https://api-apimanager.insee.fr/portal/environments/DEFAULT/apis/a890b735-159c-4c91-90b7-35159c7c9126/pages/ee625968-272a-4637-a259-68272aa63766/content (Melodi 1.13.1, lue le 2026-12-21)
* Licence de la spécification : Licence Ouverte 2.0 (déclarée par la description), recopiée avec le texte de la licence dans crates/lyxal_connect/specs/insee_melodi/LICENSE
* Version du connecteur : `0.1.0`
* Opérations : 13 générées, 2 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `catalog` | `catalog_dcat_get` | `GET /catalog/dcat` | read | — | http_status |
| `catalog` | `dataset_get` | `GET /catalog/{id}` | read | — | http_status |
| `catalog` | `dataset_id_list` | `GET /catalog/ids` | read | — | http_status |
| `catalog` | `dataset_list` | `GET /catalog/all` | read | — | http_status |
| `data` | `data_list` | `GET /data/{id}` | read | next_url | http_status |
| `data` | `dimension_list` | `GET /range/{id}` | read | — | http_status |
| `data` | `series_get` | `GET /data/series/{idbanks}` | read | — | http_status |
| `references` | `code_list_get` | `GET /rmes/listeCode/{id}` | read | — | http_status |
| `references` | `code_list_list` | `GET /rmes/listesCodes` | read | — | http_status |
| `references` | `confidentiality_status_list` | `GET /referentiel/statut_diffusion` | read | — | http_status |
| `references` | `frequency_list` | `GET /referentiel/frequences` | read | — | http_status |
| `references` | `geo_object_type_list` | `GET /referentiel/geo_object` | read | — | http_status |
| `references` | `observation_status_list` | `GET /referentiel/obs_status_fr` | read | — | http_status |

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `GET /data/{id}/to-csv` | données en CSV sans pagination (jusqu'à 100 000 observations dans un fichier) ; lecture par pages : data_list | réglages |
| `GET /file/{idDataset}/{idFichier}` | fichier entier d'un jeu de données (ZIP, XLSX : au-delà de la taille de réponse permise) | réglages |

## Écarts depuis la génération précédente

Première génération (version `0.1.0`, spécification `1.13.1`).

## Points à relire

- [x] `auth` : moyens none : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai frequency_list ; « qui suis-je » absent
- [x] `errors` : catalog_dcat_get : aucune forme d'erreur reconnue (http_status) ; code_list_get : aucune forme d'erreur reconnue (http_status) ; code_list_list : aucune forme d'erreur reconnue (http_status) ; confidentiality_status_list : aucune forme d'erreur reconnue (http_status) ; data_list : aucune forme d'erreur reconnue (http_status) ; dataset_get : aucune forme d'erreur reconnue (http_status) ; dataset_id_list : aucune forme d'erreur reconnue (http_status) ; dataset_list : aucune forme d'erreur reconnue (http_status) ; dimension_list : aucune forme d'erreur reconnue (http_status) ; frequency_list : aucune forme d'erreur reconnue (http_status) ; geo_object_type_list : aucune forme d'erreur reconnue (http_status) ; observation_status_list : aucune forme d'erreur reconnue (http_status) ; series_get : aucune forme d'erreur reconnue (http_status)
- [x] `i18n` : clés lyxal_i18n connect.insee_melodi.name, connect.insee_melodi.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : data_list : objet filter éclaté en paramètres de requête (réglages [inputs] form_objects) ; data_list : objet params éclaté en paramètres de requête (réglages [inputs] form_objects)
- [x] `license` : licence de la spécification : Licence Ouverte 2.0 (déclarée par la description), recopiée avec le texte de la licence dans crates/lyxal_connect/specs/insee_melodi/LICENSE
- [x] `output` : catalog_dcat_get : réponse entière (@context à côté de @graph)
- [x] `rate_limit` : débit déclaré : {"level": "installation", "per_second": 20} (documentation du service) et limites des réponses (4 Mio)
