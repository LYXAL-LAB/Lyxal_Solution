# Couverture du connecteur `geoplateforme`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : 3 descriptions OpenAPI, version `1.0.0` (OpenAPI en 3 fichiers)
* Empreinte de la spécification : `sha256:e8e81a290c36ac2d287fa9b2f94d23daaefe9d2b58f0f56ed8e31391a0e6ea2d`
* Source : https://data.geopf.fr/geocodage/openapi.yaml, https://data.geopf.fr/geocodage/completion/openapi.yaml et https://data.geopf.fr/recherche/v3/api-docs (téléchargées le 2026-12-21, non recopiées)
* Licence de la spécification : Licence Ouverte 2.0 (géocodage, autocomplétion) ; aucune licence déclarée (recherche) : non recopiées dans le dépôt, lues pour les noms, chemins et schémas
* Version du connecteur : `0.1.1`
* Opérations : 11 générées, 12 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `completion` | `address_autocomplete` | `GET /geocodage/completion` | read | — | http_status |
| `completion` | `autocomplete_capabilities_get` | `GET /geocodage/completion/getCapabilities` | read | — | http_status |
| `geocoding` | `address_reverse` | `GET /geocodage/reverse` | read | — | http_status |
| `geocoding` | `address_search` | `GET /geocodage/search` | read | — | http_status |
| `geocoding` | `geocoding_capabilities_get` | `GET /geocodage/getCapabilities` | read | — | http_status |
| `search` | `index_document_get` | `GET /recherche/api/indexes/{index}/documents/{documentId}` | read | — | http_status |
| `search` | `index_list` | `GET /recherche/api/indexes` | read | page_number | http_status |
| `search` | `index_offering_get` | `GET /recherche/api/indexes/{index}/documents/offerings/{offeringId}` | read | — | http_status |
| `search` | `index_search` | `POST /recherche/api/indexes/{index}` | read | page_number | http_status |
| `search` | `index_suggest` | `GET /recherche/api/indexes/{index}/suggest` | read | — | http_status |
| `search` | `index_suggest_autocomplete` | `GET /recherche/api/indexes/{index}/suggest_autocomplete` | read | — | http_status |

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `DELETE /geocodage/async/projects/{projectId}` | géocodage asynchrone : jeton du projet (« Token … » dans Authorization, schéma absent des moyens offerts) | réglages |
| `GET /geocodage/async/projects/{projectId}` | géocodage asynchrone : jeton du projet (« Token … » dans Authorization, schéma absent des moyens offerts) | réglages |
| `GET /geocodage/async/projects/{projectId}/input-file/{token}` | géocodage asynchrone : fichier d'entrée d'un projet (jeton de fichier, projets exclus) | réglages |
| `GET /geocodage/async/projects/{projectId}/output-file/{token}` | géocodage asynchrone : fichier de résultat d'un projet (jeton de fichier, projets exclus) | réglages |
| `POST /geocodage/async/projects` | géocodage asynchrone : jeton Bearer d'un compte Géoplateforme (hors du lot C2, sans compte) | réglages |
| `POST /geocodage/async/projects/{projectId}/abort` | géocodage asynchrone : jeton du projet (« Token … » dans Authorization, schéma absent des moyens offerts) | réglages |
| `POST /geocodage/async/projects/{projectId}/reset` | géocodage asynchrone : jeton du projet (« Token … » dans Authorization, schéma absent des moyens offerts) | réglages |
| `POST /geocodage/async/projects/{projectId}/start` | géocodage asynchrone : jeton du projet (« Token … » dans Authorization, schéma absent des moyens offerts) | réglages |
| `POST /geocodage/reverse/csv` | envoi d'un fichier CSV en multipart/form-data (géocodage inverse par lot : encodeur en fonction propre, ROADMAP) | réglages |
| `POST /geocodage/search/csv` | envoi d'un fichier CSV en multipart/form-data (géocodage par lot : encodeur en fonction propre, ROADMAP) | réglages |
| `PUT /geocodage/async/projects/{projectId}/input-file` | géocodage asynchrone : jeton du projet et fichier binaire envoyé | réglages |
| `PUT /geocodage/async/projects/{projectId}/pipeline` | géocodage asynchrone : jeton du projet (« Token … » dans Authorization, schéma absent des moyens offerts) | réglages |

## Écarts depuis la génération précédente

Version `0.1.1` (spécification `1.0.0`) : ajouts ou modifications compatibles.
* Modifiées : `address_autocomplete`

## Points à relire

- [x] `auth` : moyens none : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai geocoding_capabilities_get ; « qui suis-je » absent
- [x] `cases` : address_autocomplete : entrées du cas fixées par les réglages (bbox, lonlat) ; address_autocomplete : exemple du paramètre type contraire à son schéma, écarté
- [x] `core` : règle manquante du Core (signalée au CTO, non ajoutée) : uuid en texte (la règle uuid du Core n'accepte qu'un UUID natif) : remplacé par regex
- [x] `effects` : POST /recherche/api/indexes/{index} : effet read imposé par les réglages
- [x] `errors` : address_autocomplete : aucune forme d'erreur reconnue (http_status) ; address_reverse : aucune forme d'erreur reconnue (http_status) ; address_search : aucune forme d'erreur reconnue (http_status) ; autocomplete_capabilities_get : aucune forme d'erreur reconnue (http_status) ; geocoding_capabilities_get : aucune forme d'erreur reconnue (http_status) ; index_document_get : aucune forme d'erreur reconnue (http_status) ; index_list : aucune forme d'erreur reconnue (http_status) ; index_offering_get : aucune forme d'erreur reconnue (http_status) ; index_search : aucune forme d'erreur reconnue (http_status) ; index_suggest : aucune forme d'erreur reconnue (http_status) ; index_suggest_autocomplete : aucune forme d'erreur reconnue (http_status)
- [x] `i18n` : clés lyxal_i18n connect.geoplateforme.name, connect.geoplateforme.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : address_autocomplete.bbox : motif remplacé par les réglages ([inputs.patterns]) ; address_autocomplete.citycode : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; address_autocomplete.depcode : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; address_autocomplete.lonlat : motif remplacé par les réglages ([inputs.patterns]) ; address_autocomplete.zipcode : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; address_reverse.category : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; address_reverse.citycode : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; address_reverse.postcode : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; address_search.category : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; address_search.citycode : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; address_search.depcode : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; address_search.postcode : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée)
- [x] `license` : licence de la spécification : Licence Ouverte 2.0 (géocodage, autocomplétion) ; aucune licence déclarée (recherche) : non recopiées dans le dépôt, lues pour les noms, chemins et schémas
- [x] `pagination` : address_autocomplete : liste sans pagination reconnue (none) ; address_reverse : liste sans pagination reconnue (none) ; address_search : liste sans pagination reconnue (none)
- [x] `rate_limit` : débit déclaré : {"level": "installation", "per_second": 50} (documentation du service) et limites des réponses (4 Mio)
