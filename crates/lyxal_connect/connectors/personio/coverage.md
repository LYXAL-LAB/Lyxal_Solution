# Couverture du connecteur `personio`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Absence Period API, version `2.0.0` (OpenAPI 3.0.3)
* Empreinte de la spécification : `sha256:11a97857e1a2dd42fbf0fc2e7e2a6412e53d75c118de514cfc8f2376dab30a85`
* Source : https://developer.personio.de/llms.txt
* Licence de la spécification : aucune : non recopiée dans le dépôt (empreinte dans coverage.md, pages lues le 2026-12-30), lue pour les noms, chemins et schémas
* Version du connecteur : `0.1.0`
* Opérations : 69 générées, 6 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `absences` | `absence_period_breakdown_list` | `GET /v2/absence-periods/{id}/breakdowns` | read | next_url | json_pointer |
| `absences` | `absence_period_create` | `POST /v2/absence-periods` | write | — | json_pointer |
| `absences` | `absence_period_delete` | `DELETE /v2/absence-periods/{id}` | write | — | json_pointer |
| `absences` | `absence_period_get` | `GET /v2/absence-periods/{id}` | read | — | json_pointer |
| `absences` | `absence_period_list` | `GET /v2/absence-periods` | read | next_url | json_pointer |
| `absences` | `absence_period_update` | `PATCH /v2/absence-periods/{id}` | write | — | json_pointer |
| `absences` | `absence_type_get` | `GET /v2/absence-types/{id}` | read | — | json_pointer |
| `absences` | `absence_type_list` | `GET /v2/absence-types` | read | next_url | json_pointer |
| `absences` | `holiday_list` | `GET /v2/holidays` | read | next_url | json_pointer |
| `attendances` | `attendance_period_create` | `POST /v2/attendance-periods` | write | — | json_pointer |
| `attendances` | `attendance_period_delete` | `DELETE /v2/attendance-periods/{id}` | write | — | json_pointer |
| `attendances` | `attendance_period_get` | `GET /v2/attendance-periods/{id}` | read | — | json_pointer |
| `attendances` | `attendance_period_list` | `GET /v2/attendance-periods` | read | next_url | json_pointer |
| `attendances` | `attendance_period_update` | `PATCH /v2/attendance-periods/{id}` | write | — | json_pointer |
| `compensations` | `compensation_create` | `POST /v2/compensations` | write | — | json_pointer |
| `compensations` | `compensation_list` | `GET /v2/compensations` | read | next_url | json_pointer |
| `compensations` | `compensation_type_create` | `POST /v2/compensations/types` | write | — | json_pointer |
| `compensations` | `compensation_type_list` | `GET /v2/compensations/types` | read | next_url | json_pointer |
| `compensations` | `salary_band_get` | `GET /v2/salary-bands/{id}` | read | — | json_pointer |
| `compensations` | `salary_band_list` | `GET /v2/salary-bands` | read | next_url | json_pointer |
| `documents` | `document_delete` | `DELETE /v2/document-management/documents/{document_id}` | write | — | json_pointer |
| `documents` | `document_download` | `GET /v2/document-management/documents/{document_id}/download` | read | — | json_pointer |
| `documents` | `document_list` | `GET /v2/document-management/documents` | read | next_url | json_pointer |
| `documents` | `document_update` | `PATCH /v2/document-management/documents/{document_id}` | write | — | json_pointer |
| `organization` | `cost_center_list` | `GET /v2/cost-centers` | read | next_url | json_pointer |
| `organization` | `job_get` | `GET /v2/jobs/{id}` | read | — | json_pointer |
| `organization` | `job_list` | `GET /v2/jobs` | read | next_url | json_pointer |
| `organization` | `legal_entity_get` | `GET /v2/legal-entities/{id}` | read | — | json_pointer |
| `organization` | `legal_entity_list` | `GET /v2/legal-entities` | read | next_url | json_pointer |
| `organization` | `org_unit_get` | `GET /v2/org-units/{id}` | read | — | json_pointer |
| `organization` | `org_unit_list` | `GET /v2/org-units` | read | next_url | json_pointer |
| `organization` | `workplace_list` | `GET /v2/workplaces` | read | next_url | json_pointer |
| `people` | `employment_get` | `GET /v2/persons/{person_id}/employments/{id}` | read | — | json_pointer |
| `people` | `employment_list` | `GET /v2/persons/{person_id}/employments` | read | next_url | json_pointer |
| `people` | `employment_update` | `PATCH /v2/persons/{person_id}/employments/{employment_id}` | write | — | json_pointer |
| `people` | `person_create` | `POST /v2/persons` | write | — | json_pointer |
| `people` | `person_delete` | `DELETE /v2/persons/{person_id}` | write | — | json_pointer |
| `people` | `person_get` | `GET /v2/persons/{id}` | read | — | json_pointer |
| `people` | `person_list` | `GET /v2/persons` | read | next_url | json_pointer |
| `people` | `person_update` | `PATCH /v2/persons/{person_id}` | write | — | json_pointer |
| `projects` | `project_create` | `POST /v2/projects` | write | — | json_pointer |
| `projects` | `project_delete` | `DELETE /v2/projects/{id}` | write | — | json_pointer |
| `projects` | `project_get` | `GET /v2/projects/{id}` | read | — | json_pointer |
| `projects` | `project_list` | `GET /v2/projects` | read | next_url | json_pointer |
| `projects` | `project_member_add` | `POST /v2/projects/{id}/members` | write | — | json_pointer |
| `projects` | `project_member_list` | `GET /v2/projects/{id}/members` | read | next_url | json_pointer |
| `projects` | `project_member_remove` | `DELETE /v2/projects/{id}/members` | write | — | json_pointer |
| `projects` | `project_update` | `PATCH /v2/projects/{id}` | write | — | json_pointer |
| `recruiting` | `application_create` | `POST /v2/recruiting/applications` | write | — | json_pointer |
| `recruiting` | `application_get` | `GET /v2/recruiting/applications/{id}` | read | — | json_pointer |
| `recruiting` | `application_list` | `GET /v2/recruiting/applications` | read | next_url | json_pointer |
| `recruiting` | `application_stage_transition_list` | `GET /v2/recruiting/applications/{id}/stage-transitions` | read | next_url | json_pointer |
| `recruiting` | `candidate_get` | `GET /v2/recruiting/candidates/{id}` | read | — | json_pointer |
| `recruiting` | `candidate_list` | `GET /v2/recruiting/candidates` | read | next_url | json_pointer |
| `recruiting` | `recruiting_category_get` | `GET /v2/recruiting/categories/{id}` | read | — | json_pointer |
| `recruiting` | `recruiting_category_list` | `GET /v2/recruiting/categories` | read | next_url | json_pointer |
| `recruiting` | `recruiting_job_get` | `GET /v2/recruiting/jobs/{id}` | read | — | json_pointer |
| `recruiting` | `recruiting_job_list` | `GET /v2/recruiting/jobs` | read | next_url | json_pointer |
| `reports` | `report_attribute_list` | `GET /v2/reports/attributes` | read | next_url | json_pointer |
| `reports` | `report_get` | `GET /v2/reports/{id}` | read | — | json_pointer |
| `reports` | `report_list` | `GET /v2/reports` | read | next_url | json_pointer |
| `webhooks` | `webhook_activity_list` | `GET /v2/webhooks/{id}/activity` | read | next_url | json_pointer |
| `webhooks` | `webhook_delete` | `DELETE /v2/webhooks/{id}` | write | — | json_pointer |
| `webhooks` | `webhook_event_list` | `GET /v2/webhooks/{id}/events` | read | next_url | json_pointer |
| `webhooks` | `webhook_get` | `GET /v2/webhooks/{id}` | read | — | json_pointer |
| `webhooks` | `webhook_list` | `GET /v2/webhooks` | read | next_url | json_pointer |
| `webhooks` | `webhook_ping_send` | `POST /v2/webhooks/{id}/ping` | write | — | json_pointer |
| `webhooks` | `webhook_redeliver` | `POST /v2/webhooks/{id}/redelivery` | write | — | json_pointer |
| `webhooks` | `webhook_test_event_send` | `POST /v2/webhooks/{id}/test-event` | write | — | json_pointer |

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `PATCH /v2/webhooks/{id}` | reçoit le jeton et les en-têtes d'authentification de l'abonnement (token, custom_headers) : abonnement modifié hors du connecteur | réglages |
| `POST /v2/auth/revoke` | reçoit un jeton : un secret ne passe jamais par une opération déclarée | réglages |
| `POST /v2/auth/token` | demande de jeton : faite par la connexion | réglages |
| `POST /v2/recruiting/applications/documents` | envoi multipart d'un fichier : non repris | réglages |
| `POST /v2/webhooks` | reçoit le jeton et les en-têtes d'authentification de l'abonnement (token, custom_headers) et peut rendre son secret de signature : abonnement créé hors du connecteur | réglages |
| `POST /v2/webhooks/{id}/signing-secret` | rend le secret de signature d'un webhook : un secret ne passe jamais par une opération déclarée | réglages |

## Écarts depuis la génération précédente

Version `0.2.0` (spécification `2.0.0`) : rupture (opération retirée ou entrée obligatoire ajoutée).
* Ajoutées : `application_create`, `application_get`, `application_list`, `application_stage_transition_list`, `candidate_get`, `candidate_list`, `document_delete`, `document_download`, `document_list`, `document_update`, `employment_get`, `employment_list`, `employment_update`, `project_member_add`, `project_member_remove`, `webhook_activity_list`, `webhook_ping_send`, `webhook_redeliver`, `webhook_test_event_send`
* Retirées : `document_management_document_delete`, `document_management_document_download_get`, `document_management_document_list`, `document_management_document_update`, `person_employment_get`, `person_employment_list`, `person_employment_update`, `project_member_delete`, `project_members`, `recruiting_application_create`, `recruiting_application_get`, `recruiting_application_list`, `recruiting_application_stage_transition_list`, `recruiting_candidate_get`, `recruiting_candidate_list`, `webhook_activity_get`, `webhook_ping`, `webhook_redelivery`, `webhook_test_event`
* Modifiées : `absence_period_breakdown_list`, `absence_period_create`, `absence_period_delete`, `absence_period_get`, `absence_period_list`, `absence_period_update`, `absence_type_get`, `absence_type_list`, `attendance_period_create`, `attendance_period_delete`, `attendance_period_get`, `attendance_period_list`, `attendance_period_update`, `compensation_create`, `compensation_list`, `compensation_type_create`, `compensation_type_list`, `cost_center_list`, `holiday_list`, `job_get`, `job_list`, `legal_entity_get`, `legal_entity_list`, `org_unit_get`, `org_unit_list`, `person_create`, `person_delete`, `person_get`, `person_list`, `person_update`, `project_create`, `project_delete`, `project_get`, `project_list`, `project_member_list`, `project_update`, `recruiting_category_get`, `recruiting_category_list`, `recruiting_job_get`, `recruiting_job_list`, `report_attribute_list`, `report_get`, `report_list`, `salary_band_get`, `salary_band_list`, `webhook_delete`, `webhook_event_list`, `webhook_get`, `webhook_list`, `workplace_list`
* En-tête modifié (`connector.json`).

## Points à relire

- [x] `auth` : moyens oauth2_client_credentials : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai legal_entity_list ; « qui suis-je » absent
- [x] `cases` : absence_period_list : exemple de réponse d'une autre forme que le schéma : réponse synthétisée ; absence_type_list : exemple de réponse d'une autre forme que le schéma : réponse synthétisée ; attendance_period_list : exemple du paramètre id contraire à son schéma, écarté ; attendance_period_list : exemple du paramètre person.id contraire à son schéma, écarté ; attendance_period_list : exemple du paramètre project.id contraire à son schéma, écarté ; aucun moyen rejouable par les cas enregistrés (bearer, clé, OAuth, session) : cas à écrire à la main ; document_delete : exemple du paramètre document_id contraire à son schéma, écarté ; document_download : exemple du paramètre document_id contraire à son schéma, écarté ; document_list : exemple du paramètre category_id contraire à son schéma, écarté ; document_list : exemple du paramètre owner_id contraire à son schéma, écarté ; document_update : entrées du cas fixées par les réglages (category) ; document_update : exemple du paramètre document_id contraire à son schéma, écarté ; employment_list : exemple de réponse d'une autre forme que le schéma : réponse synthétisée ; legal_entity_list : exemple de réponse d'une autre forme que le schéma : réponse synthétisée ; legal_entity_list : exemple du paramètre country contraire à son schéma, écarté ; legal_entity_list : exemple du paramètre id contraire à son schéma, écarté ; org_unit_list : exemple de réponse d'une autre forme que le schéma : réponse synthétisée ; person_list : exemple de réponse d'une autre forme que le schéma : réponse synthétisée ; project_list : exemple de réponse d'une autre forme que le schéma : réponse synthétisée ; recruiting_job_list : exemple de réponse d'une autre forme que le schéma : réponse synthétisée ; report_get : exemple du paramètre cursor contraire à son schéma, écarté ; textes d'exemple remplacés par des textes fictifs ([cases.replace]) : 4 ; webhook_list : exemple de réponse d'une autre forme que le schéma : réponse synthétisée
- [x] `core` : règle manquante du Core (signalée au CTO, non ajoutée) : uuid en texte (la règle uuid du Core n'accepte qu'un UUID natif) : remplacé par regex
- [x] `i18n` : clés lyxal_i18n connect.personio.name, connect.personio.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : application_create.phase : oneOf : forme la plus large (taille sérialisée bornée) ; legal_entity_list.country[] : règle country_code_iso2 déduite du nom ; person_create.custom_attributes[].value : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; person_update.custom_attributes[].value : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; project_get.include : liste sans explode lue comme un texte à virgules ; project_list.include : liste sans explode lue comme un texte à virgules
- [x] `license` : licence de la spécification : aucune : non recopiée dans le dépôt (empreinte dans coverage.md, pages lues le 2026-12-30), lue pour les noms, chemins et schémas
- [x] `output` : 1 succès dont la description ne dit pas le contenu, rendus tels quels sauf une page HTML (output.format any) : application_create
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 5} (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs secrets retirés des réponses (output.redact) : custom_headers (2), token (2), url (2)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : absence_period_delete, attendance_period_delete, compensation_create, document_delete, employment_update, person_create, person_delete, person_update, project_delete, project_member_remove, webhook_delete, webhook_redeliver
