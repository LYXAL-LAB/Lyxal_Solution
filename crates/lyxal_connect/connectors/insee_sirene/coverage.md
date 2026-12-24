# Couverture du connecteur `insee_sirene`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Sirene API, version `3.11` (OpenAPI 3.1.0)
* Empreinte de la spécification : `sha256:73bf1bdd773bdb2499b4655c09f2421ea61b37bcc2d8c331dfeeac290aec6254`
* Source : https://api-apimanager.insee.fr/portal/environments/DEFAULT/apis/2ba0e549-5587-3ef1-9082-99cd865de66f/pages/6548510e-c3e1-3099-be96-6edf02870699/content (téléchargée le 2026-12-21, non recopiée)
* Licence de la spécification : aucune licence déclarée par la description (Licence Ouverte 2.0 pour les données Sirene, conditions générales d'utilisation de l'API) : non recopiée dans le dépôt, lue pour les noms, chemins et schémas
* Version du connecteur : `0.1.1`
* Opérations : 8 générées, 0 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `establishments` | `establishment_get` | `GET /siret/{siret}` | read | — | http_status |
| `establishments` | `establishment_search` | `GET /siret` | read | — | http_status |
| `establishments` | `establishment_search_post` | `POST /siret` | read | — | http_status |
| `establishments` | `succession_link_search` | `GET /siret/liensSuccession` | read | — | http_status |
| `legal_units` | `legal_unit_get` | `GET /siren/{siren}` | read | — | http_status |
| `legal_units` | `legal_unit_search` | `GET /siren` | read | — | http_status |
| `legal_units` | `legal_unit_search_post` | `POST /siren` | read | — | http_status |
| `service` | `service_information_get` | `GET /informations` | read | — | http_status |

## Opérations exclues

Aucune.

## Écarts depuis la génération précédente

Version `0.1.1` (spécification `3.11`) : ajouts ou modifications compatibles.
* Modifiées : `establishment_search`, `succession_link_search`

## Points à relire

- [x] `auth` : moyens api_key_header : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai service_information_get ; « qui suis-je » absent
- [x] `effects` : POST /siren : effet read imposé par les réglages ; POST /siret : effet read imposé par les réglages
- [x] `errors` : establishment_get : aucune forme d'erreur reconnue (http_status) ; establishment_search : aucune forme d'erreur reconnue (http_status) ; establishment_search_post : aucune forme d'erreur reconnue (http_status) ; legal_unit_get : aucune forme d'erreur reconnue (http_status) ; legal_unit_search : aucune forme d'erreur reconnue (http_status) ; legal_unit_search_post : aucune forme d'erreur reconnue (http_status) ; service_information_get : aucune forme d'erreur reconnue (http_status) ; succession_link_search : aucune forme d'erreur reconnue (http_status)
- [x] `i18n` : clés lyxal_i18n connect.insee_sirene.name, connect.insee_sirene.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : establishment_get.siret : règle luhn déduite du nom ; establishment_search.debut : texte de la spécification lu comme un entier (réglages [inputs] integers) ; establishment_search.nombre : texte de la spécification lu comme un entier (réglages [inputs] integers) ; legal_unit_get.siren : règle siren déduite du nom ; succession_link_search.debut : texte de la spécification lu comme un entier (réglages [inputs] integers) ; succession_link_search.nombre : texte de la spécification lu comme un entier (réglages [inputs] integers)
- [x] `license` : licence de la spécification : aucune licence déclarée par la description (Licence Ouverte 2.0 pour les données Sirene, conditions générales d'utilisation de l'API) : non recopiée dans le dépôt, lue pour les noms, chemins et schémas
- [x] `output` : succession_link_search : réponse entière (header à côté de liensSuccession)
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 1} (documentation du service) et limites des réponses (4 Mio)
