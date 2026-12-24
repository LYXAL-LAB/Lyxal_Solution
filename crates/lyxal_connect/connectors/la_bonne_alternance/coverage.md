# Couverture du connecteur `la_bonne_alternance`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Technical documentation, version `2f70245` (OpenAPI 3.1.0)
* Empreinte de la spécification : `sha256:251f0bb096a28a2a9d4df42488cd68a49d0e9ed0dbb212668d3902546b769992`
* Source : https://api.apprentissage.beta.gouv.fr/api/swagger.json (version 2f70245, lue le 2026-12-21)
* Licence de la spécification : Licence Ouverte 2.0 (Etalab-2.0, déclarée par la description), recopiée avec le texte de la licence dans crates/lyxal_connect/specs/la_bonne_alternance/LICENSE
* Version du connecteur : `0.1.0`
* Opérations : 18 générées, 0 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `certifications` | `certification_list` | `GET /certification/v1` | read | — | http_status |
| `geography` | `commune_search` | `GET /geographie/v1/commune/search` | read | — | http_status |
| `geography` | `departement_list` | `GET /geographie/v1/departement` | read | — | http_status |
| `geography` | `mission_locale_list` | `GET /geographie/v1/mission-locale` | read | — | http_status |
| `jobs` | `job_application_create` | `POST /job/v1/apply` | write | — | http_status |
| `jobs` | `job_export_get` | `GET /job/v1/export` | read | — | http_status |
| `jobs` | `job_offer_create` | `POST /job/v1/offer` | write | — | http_status |
| `jobs` | `job_offer_get` | `GET /job/v1/offer/{id}` | read | — | http_status |
| `jobs` | `job_offer_publishing_get` | `GET /job/v1/offer/{id}/publishing-informations` | read | — | http_status |
| `jobs` | `job_offer_update` | `PUT /job/v1/offer/{id}` | write | — | http_status |
| `jobs` | `job_search` | `GET /job/v1/search` | read | — | http_status |
| `organisms` | `organisme_list` | `GET /organisme/v1/export` | read | page_number | http_status |
| `organisms` | `organisme_search` | `GET /organisme/v1/recherche` | read | — | http_status |
| `service` | `healthcheck_get` | `GET /healthcheck` | read | — | http_status |
| `trainings` | `formation_appointment_link_create` | `POST /formation/v1/appointment/generate-link` | write | — | http_status |
| `trainings` | `formation_appointment_link_list` | `GET /formation/v1/appointment/links` | read | — | http_status |
| `trainings` | `formation_get` | `GET /formation/v1/{id}` | read | — | http_status |
| `trainings` | `formation_search` | `GET /formation/v1/search` | read | page_number | http_status |

## Opérations exclues

Aucune.

## Écarts depuis la génération précédente

Première génération (version `0.1.0`, spécification `2f70245`).

## Points à relire

- [x] `auth` : moyens bearer : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai healthcheck_get ; « qui suis-je » absent
- [x] `cases` : job_application_create : entrées du cas fixées par les réglages (applicant_attachment_name) ; job_search : exemple du paramètre departements contraire à son schéma, écarté ; job_search : exemple du paramètre partners_to_exclude contraire à son schéma, écarté ; textes d'exemple remplacés par des textes fictifs ([cases.replace]) : 1
- [x] `errors` : certification_list : aucune forme d'erreur reconnue (http_status) ; commune_search : aucune forme d'erreur reconnue (http_status) ; departement_list : aucune forme d'erreur reconnue (http_status) ; formation_appointment_link_create : aucune forme d'erreur reconnue (http_status) ; formation_appointment_link_list : aucune forme d'erreur reconnue (http_status) ; formation_get : aucune forme d'erreur reconnue (http_status) ; formation_search : aucune forme d'erreur reconnue (http_status) ; healthcheck_get : aucune forme d'erreur reconnue (http_status) ; job_application_create : aucune forme d'erreur reconnue (http_status) ; job_export_get : aucune forme d'erreur reconnue (http_status) ; job_offer_create : aucune forme d'erreur reconnue (http_status) ; job_offer_get : aucune forme d'erreur reconnue (http_status) ; job_offer_publishing_get : aucune forme d'erreur reconnue (http_status) ; job_offer_update : aucune forme d'erreur reconnue (http_status) ; job_search : aucune forme d'erreur reconnue (http_status) ; mission_locale_list : aucune forme d'erreur reconnue (http_status) ; organisme_list : aucune forme d'erreur reconnue (http_status) ; organisme_search : aucune forme d'erreur reconnue (http_status)
- [x] `i18n` : clés lyxal_i18n connect.la_bonne_alternance.name, connect.la_bonne_alternance.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : job_application_create.applicant_phone : règle phone déduite du nom ; job_offer_create.workplace.siret : règle luhn déduite du nom ; job_offer_update.workplace.siret : règle luhn déduite du nom ; organisme_search.siret : règle luhn déduite du nom
- [x] `license` : licence de la spécification : Licence Ouverte 2.0 (Etalab-2.0, déclarée par la description), recopiée avec le texte de la licence dans crates/lyxal_connect/specs/la_bonne_alternance/LICENSE
- [x] `output` : organisme_search : réponse entière (metadata, resultat à côté de candidats)
- [x] `pagination` : formation_appointment_link_list : liste sans pagination reconnue (none)
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 1} (documentation du service) et limites des réponses (4 Mio)
