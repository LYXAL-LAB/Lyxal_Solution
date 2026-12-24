# Couverture du connecteur `rnb`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : API du Référentiel National des Bâtiments, version `alpha` (OpenAPI 3.1.0)
* Empreinte de la spécification : `sha256:ac7298a9293e682f917b1915b930fe9ecfa150cd370555df4c7e6b11a8ef361f`
* Source : https://rnb-api.beta.gouv.fr/api/alpha/schema/ (version alpha, téléchargée le 2026-12-21, non recopiée)
* Licence de la spécification : aucune licence déclarée par la description : non recopiée dans le dépôt, lue pour les noms, chemins et schémas
* Version du connecteur : `0.1.0`
* Opérations : 18 générées, 11 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `buildings` | `building_about_id_get` | `GET /api/alpha/buildings/{rnb_id}/about_id/` | read | — | http_status |
| `buildings` | `building_address_list` | `GET /api/alpha/buildings/address/` | read | next_url | http_status |
| `buildings` | `building_change_stats_get` | `GET /api/alpha/buildings/change_stats/` | read | — | http_status |
| `buildings` | `building_closest_list` | `GET /api/alpha/buildings/closest/` | read | next_url | http_status |
| `buildings` | `building_diff_list` | `GET /api/alpha/buildings/diff/` | read | — | http_status |
| `buildings` | `building_get` | `GET /api/alpha/buildings/{rnb_id}/` | read | — | http_status |
| `buildings` | `building_intersect_list` | `GET /api/alpha/buildings/intersect/` | read | next_url | http_status |
| `buildings` | `building_list` | `GET /api/alpha/buildings/` | read | next_url | http_status |
| `buildings` | `building_plot_list` | `GET /api/alpha/buildings/plot/{plot_id}/` | read | next_url | http_status |
| `buildings` | `contribution_ranking_list` | `GET /api/alpha/contributions/rankings/` | read | — | http_status |
| `buildings` | `contribution_summary_get` | `GET /api/alpha/contributions/summary/` | read | — | http_status |
| `buildings` | `contribution_summary_list` | `GET /api/alpha/contributions/summaries/` | read | — | http_status |
| `ogc` | `ogc_building_collection_get` | `GET /api/alpha/ogc/collections/buildings` | read | — | http_status |
| `ogc` | `ogc_building_get` | `GET /api/alpha/ogc/collections/buildings/items/{featureId}` | read | — | http_status |
| `ogc` | `ogc_building_list` | `GET /api/alpha/ogc/collections/buildings/items` | read | — | http_status |
| `ogc` | `ogc_collection_list` | `GET /api/alpha/ogc/collections` | read | — | http_status |
| `ogc` | `ogc_conformance_get` | `GET /api/alpha/ogc/conformance` | read | — | http_status |
| `ogc` | `ogc_landing_get` | `GET /api/alpha/ogc/` | read | — | http_status |

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `GET /api/alpha/auth/mfa/status/` | état du double facteur d'un compte RNB (jeton du compte) | réglages |
| `PATCH /api/alpha/buildings/{rnb_id}/` | écriture : jeton d'un compte RNB (« Token … » dans Authorization, hors du lot C2, sans compte) | réglages |
| `POST /api/alpha/auth/mfa/backup_codes/` | codes de secours du double facteur d'un compte RNB (session d'une personne) | réglages |
| `POST /api/alpha/auth/mfa/confirm/` | confirmation du double facteur d'un compte RNB (session d'une personne) | réglages |
| `POST /api/alpha/auth/mfa/replace/confirm/` | remplacement du double facteur d'un compte RNB (session d'une personne) | réglages |
| `POST /api/alpha/auth/mfa/replace/setup/` | remplacement du double facteur d'un compte RNB (session d'une personne) | réglages |
| `POST /api/alpha/auth/mfa/setup/` | mise en place du double facteur d'un compte RNB (session d'une personne) | réglages |
| `POST /api/alpha/buildings/` | écriture : jeton d'un compte RNB (« Token … » dans Authorization, hors du lot C2, sans compte) | réglages |
| `POST /api/alpha/buildings/merge/` | écriture : jeton d'un compte RNB (« Token … » dans Authorization, hors du lot C2, sans compte) | réglages |
| `POST /api/alpha/buildings/{rnb_id}/split/` | écriture : jeton d'un compte RNB (« Token … » dans Authorization, hors du lot C2, sans compte) | réglages |
| `POST /api/alpha/login/` | connexion par identifiant et mot de passe d'un compte RNB (session d'une personne, pas un service) | réglages |

## Écarts depuis la génération précédente

Première génération (version `0.1.0`, spécification `alpha`).

## Points à relire

- [x] `auth` : moyens none : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai ogc_landing_get ; « qui suis-je » absent
- [x] `cases` : building_address_list : exemple du paramètre min_score contraire à son schéma, écarté
- [x] `core` : règle manquante du Core (signalée au CTO, non ajoutée) : uuid en texte (la règle uuid du Core n'accepte qu'un UUID natif) : remplacé par regex
- [x] `errors` : building_about_id_get : aucune forme d'erreur reconnue (http_status) ; building_address_list : aucune forme d'erreur reconnue (http_status) ; building_change_stats_get : aucune forme d'erreur reconnue (http_status) ; building_closest_list : aucune forme d'erreur reconnue (http_status) ; building_diff_list : aucune forme d'erreur reconnue (http_status) ; building_get : aucune forme d'erreur reconnue (http_status) ; building_intersect_list : aucune forme d'erreur reconnue (http_status) ; building_list : aucune forme d'erreur reconnue (http_status) ; building_plot_list : aucune forme d'erreur reconnue (http_status) ; contribution_ranking_list : aucune forme d'erreur reconnue (http_status) ; contribution_summary_get : aucune forme d'erreur reconnue (http_status) ; contribution_summary_list : aucune forme d'erreur reconnue (http_status) ; ogc_building_collection_get : aucune forme d'erreur reconnue (http_status) ; ogc_building_get : aucune forme d'erreur reconnue (http_status) ; ogc_building_list : aucune forme d'erreur reconnue (http_status) ; ogc_collection_list : aucune forme d'erreur reconnue (http_status) ; ogc_conformance_get : aucune forme d'erreur reconnue (http_status) ; ogc_landing_get : aucune forme d'erreur reconnue (http_status)
- [x] `i18n` : clés lyxal_i18n connect.rnb.name, connect.rnb.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : building_list.bbox : motif remplacé par les réglages ([inputs.patterns]) ; ogc_building_list.bbox : liste sans explode lue comme un texte à virgules ; ogc_building_list.bbox : motif remplacé par les réglages ([inputs.patterns]) ; paramètre bb non repris (réglages [inputs] query_omitted)
- [x] `license` : licence de la spécification : aucune licence déclarée par la description : non recopiée dans le dépôt, lue pour les noms, chemins et schémas
- [x] `output` : ogc_landing_get : réponse entière (description, title à côté de links)
- [x] `pagination` : contribution_ranking_list : liste sans pagination reconnue (none) ; contribution_summary_list : liste sans pagination reconnue (none) ; ogc_conformance_get : liste sans pagination reconnue (none)
- [x] `rate_limit` : débit non déclaré (documentation du service) et limites des réponses (4 Mio)
