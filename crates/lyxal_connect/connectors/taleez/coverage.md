# Couverture du connecteur `taleez`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Taleez API, version `0.84.1` (OpenAPI 3.1.0)
* Empreinte de la spécification : `sha256:bb57993e96904915a18a67ba09da837d9250af4526012388cf3e9c46c9c0ce33`
* Source : https://api.taleez.com/openapi.json (version 0.84.1, téléchargée le 2026-12-22, non recopiée)
* Licence de la spécification : aucune licence déclarée par la description : non recopiée dans le dépôt, lue pour les noms, chemins et schémas
* Version du connecteur : `0.1.0`
* Opérations : 38 générées, 3 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `candidate_properties` | `candidate_property_get` | `GET /0/candidate-properties/{id}` | read | — | http_status |
| `candidate_properties` | `candidate_property_list` | `GET /0/candidate-properties` | read | page_number | http_status |
| `candidates` | `candidate_application_list` | `GET /0/candidates/{id}/applications` | read | — | http_status |
| `candidates` | `candidate_create` | `POST /0/candidates` | write | — | http_status |
| `candidates` | `candidate_document_list` | `GET /0/candidates/{id}/documents` | read | — | http_status |
| `candidates` | `candidate_evaluation_list` | `GET /0/candidates/{id}/evaluations` | read | — | http_status |
| `candidates` | `candidate_event_list` | `GET /0/candidates/{id}/events` | read | — | http_status |
| `candidates` | `candidate_get` | `GET /0/candidates/{id}` | read | — | http_status |
| `candidates` | `candidate_job_add` | `POST /0/candidates/{id}/jobs` | write | — | http_status |
| `candidates` | `candidate_list` | `GET /0/candidates` | read | page_number | http_status |
| `candidates` | `candidate_note_create` | `POST /0/candidates/{id}/notes` | write | — | http_status |
| `candidates` | `candidate_note_list` | `GET /0/candidates/{id}/notes` | read | — | http_status |
| `candidates` | `candidate_pool_add` | `POST /0/candidates/{id}/pools` | write | — | http_status |
| `candidates` | `candidate_pool_list` | `GET /0/candidates/{id}/pools` | read | — | http_status |
| `candidates` | `candidate_property_value_list` | `GET /0/candidates/{id}/properties` | read | — | http_status |
| `candidates` | `candidate_property_value_update` | `POST /0/candidates/{id}/properties` | write | — | http_status |
| `candidates` | `candidate_update` | `POST /0/candidates/{id}` | write | — | http_status |
| `events` | `event_list` | `GET /0/events` | read | page_number | http_status |
| `job_properties` | `job_property_get` | `GET /0/job-properties/{id}` | read | — | http_status |
| `job_properties` | `job_property_list` | `GET /0/job-properties` | read | page_number | http_status |
| `job_templates` | `job_template_list` | `GET /0/job-templates` | read | page_number | http_status |
| `jobs` | `job_application_create` | `POST /0/jobs/{id}/applications` | write | — | http_status |
| `jobs` | `job_candidate_add` | `POST /0/jobs/{id}/candidates` | write | — | http_status |
| `jobs` | `job_create` | `POST /0/jobs` | write | — | http_status |
| `jobs` | `job_filter_list` | `GET /0/jobs/filters` | read | — | http_status |
| `jobs` | `job_get` | `GET /0/jobs/{id}` | read | — | http_status |
| `jobs` | `job_list` | `GET /0/jobs` | read | page_number | http_status |
| `jobs` | `job_question_list` | `GET /0/jobs/{id}/questions` | read | — | http_status |
| `jobs` | `job_status_list` | `GET /0/jobs/{id}/statuses` | read | — | http_status |
| `jobs` | `job_step_list` | `GET /0/jobs/{id}/steps` | read | — | http_status |
| `offices` | `office_list` | `GET /0/offices` | read | page_number | http_status |
| `pools` | `pool_candidate_add` | `POST /0/pools/{id}/candidates` | write | — | http_status |
| `pools` | `pool_candidate_list` | `GET /0/pools/{id}/candidates` | read | page_number | http_status |
| `pools` | `pool_list` | `GET /0/pools` | read | page_number | http_status |
| `recruiters` | `recruiter_list` | `GET /0/recruiters` | read | page_number | http_status |
| `spontaneous` | `spontaneous_application_create` | `POST /0/spontaneous/applications` | write | — | http_status |
| `spontaneous` | `spontaneous_question_list` | `GET /0/spontaneous/questions` | read | — | http_status |
| `units` | `unit_list` | `GET /0/units` | read | page_number | http_status |

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `POST /0/candidates/{id}/documents` | corps multipart/form-data : fonction propre ou encodeur à écrire à la main | automatique |
| `POST /0/documents` | dépréciée par la spécification | automatique |
| `POST /0/documents/tmp` | corps multipart/form-data : fonction propre ou encodeur à écrire à la main | automatique |

## Écarts depuis la génération précédente

Version `0.1.1` (spécification `0.84.1`) : ajouts ou modifications compatibles.
* Modifiées : `candidate_job_add`, `candidate_list`, `candidate_pool_add`, `candidate_property_list`, `candidate_property_value_update`, `candidate_update`, `event_list`, `job_candidate_add`, `job_list`, `job_property_list`, `job_template_list`, `office_list`, `pool_candidate_add`, `pool_candidate_list`, `pool_list`, `recruiter_list`, `unit_list`

## Points à relire

- [x] `auth` : moyens api_key_header : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai job_list ; « qui suis-je » absent
- [x] `cases` : textes d'exemple remplacés par des textes fictifs ([cases.replace]) : 3
- [x] `excluded` : exclusions automatiques à confirmer (ou opérations à écrire à la main) : POST /0/candidates/{id}/documents, POST /0/documents, POST /0/documents/tmp
- [x] `i18n` : clés lyxal_i18n connect.taleez.name, connect.taleez.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `license` : licence de la spécification : aucune licence déclarée par la description : non recopiée dans le dépôt, lue pour les noms, chemins et schémas
- [x] `output` : 6 succès dont la description ne dit pas le contenu, rendus tels quels sauf une page HTML (output.format any) : candidate_job_add, candidate_pool_add, candidate_property_value_update, candidate_update, job_candidate_add, pool_candidate_add
- [x] `pagination` : 11 listes sans maximum connu de taille de page, terminées sur une page vide : candidate_list, candidate_property_list, event_list, job_list, job_property_list, job_template_list, office_list, pool_candidate_list, pool_list, recruiter_list, unit_list
- [x] `rate_limit` : débit déclaré : {"burst": 10, "per_second": 1} (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs au nom secret acceptés avec leur raison ([secrets.exceptions]) : apiKey, token
