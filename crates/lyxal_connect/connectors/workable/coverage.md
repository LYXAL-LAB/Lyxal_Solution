# Couverture du connecteur `workable`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : root, version `3.16.2` (OpenAPI 3.1.0)
* Empreinte de la spécification : `sha256:6b2956899b856c16d3f6edcae8d393f7bf91df36dcbfacf4256dbfd0c5af708d`
* Source : https://workable.readme.io/llms.txt
* Licence de la spécification : aucune : non recopiée dans le dépôt (empreinte dans coverage.md, pages lues le 2026-12-30), lue pour les noms, chemins et schémas
* Version du connecteur : `0.1.0`
* Opérations : 101 générées, 5 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `account` | `account_get` | `GET /accounts/{subdomain}` | read | — | json_pointer |
| `account` | `account_list` | `GET /accounts` | read | — | json_pointer |
| `account` | `collaboration_permission_list` | `GET /collaboration_permissions` | read | — | json_pointer |
| `account` | `department_create` | `POST /departments` | write | — | json_pointer |
| `account` | `department_delete` | `DELETE /departments/{id}` | write | — | json_pointer |
| `account` | `department_list` | `GET /departments` | read | — | json_pointer |
| `account` | `department_merge` | `POST /departments/{id}/merge` | write | — | json_pointer |
| `account` | `department_update` | `PUT /departments` | write | — | json_pointer |
| `account` | `legal_entity_list` | `GET /legal_entities` | read | — | json_pointer |
| `account` | `member_delete` | `DELETE /members/{id}` | write | — | json_pointer |
| `account` | `member_enable` | `POST /members/{id}/enable` | write | — | json_pointer |
| `account` | `member_invite` | `POST /members/invite` | write | — | json_pointer |
| `account` | `member_list` | `GET /members` | read | next_url | json_pointer |
| `account` | `member_update` | `PUT /members` | write | — | json_pointer |
| `account` | `permission_set_list` | `GET /permission_sets` | read | — | json_pointer |
| `candidates` | `activity_get` | `GET /activities/{id}` | read | — | json_pointer |
| `candidates` | `candidate_activity_list` | `GET /candidates/{id}/activities` | read | next_url | json_pointer |
| `candidates` | `candidate_comment_create` | `POST /candidates/{id}/comments` | write | — | json_pointer |
| `candidates` | `candidate_copy` | `POST /candidates/{id}/copy` | write | — | json_pointer |
| `candidates` | `candidate_custom_attribute_update` | `PATCH /candidates/{id}/update_custom_attribute_value` | write | — | json_pointer |
| `candidates` | `candidate_disqualify` | `POST /candidates/{id}/disqualify` | write | — | json_pointer |
| `candidates` | `candidate_file_list` | `GET /candidates/{id}/files` | read | — | json_pointer |
| `candidates` | `candidate_get` | `GET /candidates/{id}` | read | — | json_pointer |
| `candidates` | `candidate_list` | `GET /candidates` | read | next_url | json_pointer |
| `candidates` | `candidate_move` | `POST /candidates/{id}/move` | write | — | json_pointer |
| `candidates` | `candidate_offer_get` | `GET /candidates/{id}/offer` | read | — | json_pointer |
| `candidates` | `candidate_rating_create` | `POST /candidates/{id}/ratings` | write | — | json_pointer |
| `candidates` | `candidate_rating_update` | `PUT /candidates/{id}/ratings` | write | — | json_pointer |
| `candidates` | `candidate_relocate` | `POST /candidates/{id}/relocate` | write | — | json_pointer |
| `candidates` | `candidate_revert` | `POST /candidates/{id}/revert` | write | — | json_pointer |
| `candidates` | `candidate_tags_replace` | `PUT /candidates/{id}/tags` | write | — | json_pointer |
| `candidates` | `candidate_update` | `PATCH /candidates/{id}` | write | — | json_pointer |
| `candidates` | `talent_pool_candidate_create` | `POST /talent_pool/{stage}/candidates` | write | — | json_pointer |
| `employees` | `employee_create` | `POST /employees` | write | — | json_pointer |
| `employees` | `employee_document_list` | `GET /employees/{id}/documents` | read | offset_limit | json_pointer |
| `employees` | `employee_field_list` | `GET /employee_fields` | read | — | json_pointer |
| `employees` | `employee_get` | `GET /employees/{id}` | read | — | json_pointer |
| `employees` | `employee_list` | `GET /employees` | read | offset_limit | json_pointer |
| `employees` | `employee_orgchart_get` | `GET /employees/orgchart` | read | — | json_pointer |
| `employees` | `employee_update` | `PATCH /employees/{id}` | write | — | json_pointer |
| `employees` | `work_schedule_list` | `GET /work_schedules` | read | — | json_pointer |
| `events` | `event_get` | `GET /events/{id}` | read | — | json_pointer |
| `events` | `event_list` | `GET /events` | read | next_url | json_pointer |
| `jobs` | `custom_attribute_list` | `GET /custom_attributes` | read | — | json_pointer |
| `jobs` | `disqualification_reason_list` | `GET /disqualification_reasons` | read | — | json_pointer |
| `jobs` | `job_activity_list` | `GET /jobs/{shortcode}/activities` | read | next_url | json_pointer |
| `jobs` | `job_application_form_get` | `GET /jobs/{shortcode}/application_form` | read | — | json_pointer |
| `jobs` | `job_candidate_create` | `POST /jobs/{shortcode}/candidates` | write | — | json_pointer |
| `jobs` | `job_custom_attribute_list` | `GET /jobs/{shortcode}/custom_attributes` | read | — | json_pointer |
| `jobs` | `job_get` | `GET /jobs/{shortcode}` | read | — | json_pointer |
| `jobs` | `job_interview_kit_list` | `GET /jobs/{shortcode}/interview_kits` | read | — | json_pointer |
| `jobs` | `job_list` | `GET /jobs` | read | next_url | json_pointer |
| `jobs` | `job_member_list` | `GET /jobs/{shortcode}/members` | read | — | json_pointer |
| `jobs` | `job_question_list` | `GET /jobs/{shortcode}/questions` | read | — | json_pointer |
| `jobs` | `job_recruiter_list` | `GET /jobs/{shortcode}/recruiters` | read | — | json_pointer |
| `jobs` | `job_stage_list` | `GET /jobs/{shortcode}/stages` | read | — | json_pointer |
| `jobs` | `recruiter_list` | `GET /recruiters` | read | — | json_pointer |
| `jobs` | `stage_list` | `GET /stages` | read | — | json_pointer |
| `requisitions` | `offer_approve` | `PATCH /offers/{id}/approve` | write | — | json_pointer |
| `requisitions` | `offer_get` | `GET /offers/{id}` | read | — | json_pointer |
| `requisitions` | `offer_reject` | `PATCH /offers/{id}/reject` | write | — | json_pointer |
| `requisitions` | `requisition_approve` | `PATCH /requisitions/{code}/approve` | write | — | json_pointer |
| `requisitions` | `requisition_create` | `POST /requisitions` | write | — | json_pointer |
| `requisitions` | `requisition_custom_attribute_choice_list` | `GET /requisitions/custom_attributes/{id}/choices` | read | offset_limit | json_pointer |
| `requisitions` | `requisition_custom_attribute_list` | `GET /requisitions/custom_attributes` | read | — | json_pointer |
| `requisitions` | `requisition_get` | `GET /requisitions/{code}` | read | — | json_pointer |
| `requisitions` | `requisition_list` | `GET /requisitions` | read | next_url | json_pointer |
| `requisitions` | `requisition_reject` | `PATCH /requisitions/{code}/reject` | write | — | json_pointer |
| `requisitions` | `requisition_update` | `PATCH /requisitions/{id}` | write | — | json_pointer |
| `reviews` | `review_cycle_answer_list` | `GET /review-cycles/{reviewCycleId}/answers` | read | offset_limit | json_pointer |
| `reviews` | `review_cycle_employee_get` | `GET /review-cycles/{reviewCycleId}/employees/{employeeId}` | read | — | json_pointer |
| `reviews` | `review_cycle_get` | `GET /review-cycles/{id}` | read | — | json_pointer |
| `reviews` | `review_cycle_list` | `GET /review-cycles` | read | offset_limit | json_pointer |
| `reviews` | `review_cycle_review_get` | `GET /review-cycles/{reviewCycleId}/reviews/{id}` | read | — | json_pointer |
| `reviews` | `review_cycle_review_update` | `PUT /review-cycles/{reviewCycleId}/reviews/{id}` | write | — | json_pointer |
| `reviews` | `review_cycle_task_form_get` | `GET /review-cycles/{reviewCycleId}/tasks/{id}/forms/{reviewType}` | read | — | json_pointer |
| `reviews` | `review_cycle_task_form_update` | `PUT /review-cycles/{reviewCycleId}/tasks/{id}/forms/{reviewType}` | write | — | json_pointer |
| `reviews` | `review_cycle_task_list` | `GET /review-cycles/{reviewCycleId}/tasks` | read | — | json_pointer |
| `reviews` | `review_cycle_task_share` | `PUT /review-cycles/{reviewCycleId}/tasks/{id}/share` | write | — | json_pointer |
| `reviews` | `review_cycle_task_sign` | `PUT /review-cycles/{reviewCycleId}/tasks/{id}/sign` | write | — | json_pointer |
| `reviews` | `review_cycle_task_update` | `PUT /review-cycles/{reviewCycleId}/tasks/{id}` | write | — | json_pointer |
| `reviews` | `review_cycle_template_create` | `POST /review-cycles/templates` | write | — | json_pointer |
| `reviews` | `review_cycle_template_get` | `GET /review-cycles/templates/{id}` | read | — | json_pointer |
| `reviews` | `review_cycle_template_list` | `GET /review-cycles/templates` | read | offset_limit | json_pointer |
| `reviews` | `survey_answer_list` | `GET /surveys/{id}/answers` | read | offset_limit | json_pointer |
| `reviews` | `survey_get` | `GET /surveys/{id}` | read | — | json_pointer |
| `reviews` | `survey_list` | `GET /surveys` | read | offset_limit | json_pointer |
| `reviews` | `survey_outcome_list` | `GET /surveys/{id}/outcomes` | read | — | json_pointer |
| `reviews` | `survey_template_create` | `POST /surveys/templates` | write | — | json_pointer |
| `reviews` | `survey_template_get` | `GET /surveys/templates/{id}` | read | — | json_pointer |
| `reviews` | `survey_template_list` | `GET /surveys/templates` | read | offset_limit | json_pointer |
| `time` | `time_entry_archive` | `DELETE /time-tracking/employees/{key}/time-entries/{uuid}` | write | — | json_pointer |
| `time` | `time_entry_bulk_create` | `POST /time-tracking/time-entries` | write | — | json_pointer |
| `time` | `time_entry_create` | `POST /time-tracking/employees/{key}/time-entries` | write | — | json_pointer |
| `time` | `time_entry_list` | `GET /time-tracking/time-entries` | read | offset_limit | json_pointer |
| `time` | `time_entry_update` | `PATCH /time-tracking/employees/{key}/time-entries/{uuid}` | write | — | json_pointer |
| `time` | `timeoff_approval_decide` | `PATCH /timeoff/approvals/{key}` | write | — | json_pointer |
| `time` | `timeoff_balance_list` | `GET /timeoff/balances` | read | — | json_pointer |
| `time` | `timeoff_category_list` | `GET /timeoff/categories` | read | — | json_pointer |
| `time` | `timeoff_request_create` | `POST /timeoff/requests` | write | — | json_pointer |
| `time` | `timeoff_request_list` | `GET /timeoff/requests` | read | offset_limit | json_pointer |

Écrites à la main et gardées : `candidate_changes`.

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `DELETE /subscriptions/{id}` | abonnement à une adresse de rappel non signée | réglages |
| `GET /subscriptions` | rend les adresses de rappel, qui peuvent porter des identifiants | réglages |
| `POST /employees/{id}/documents` | documents donnés par une adresse de téléchargement, qui peut être signée | réglages |
| `POST /subscriptions` | abonnement à une adresse de rappel non signée | réglages |
| `POST /subscriptions/{id}/refresh` | abonnement à une adresse de rappel non signée | réglages |

## Écarts depuis la génération précédente

Version `0.1.1` (spécification `3.16.2`) : ajouts ou modifications compatibles.
* Modifiées : `activity_get`, `candidate_activity_list`, `candidate_comment_create`, `candidate_copy`, `candidate_custom_attribute_update`, `candidate_disqualify`, `candidate_file_list`, `candidate_get`, `candidate_list`, `candidate_move`, `candidate_offer_get`, `candidate_rating_create`, `candidate_rating_update`, `candidate_relocate`, `candidate_revert`, `candidate_tags_replace`, `candidate_update`, `collaboration_permission_list`, `custom_attribute_list`, `department_create`, `department_delete`, `department_list`, `department_merge`, `department_update`, `disqualification_reason_list`, `employee_create`, `employee_document_list`, `employee_field_list`, `employee_get`, `employee_list`, `employee_orgchart_get`, `employee_update`, `event_get`, `event_list`, `job_activity_list`, `job_application_form_get`, `job_candidate_create`, `job_custom_attribute_list`, `job_get`, `job_interview_kit_list`, `job_list`, `job_member_list`, `job_question_list`, `job_recruiter_list`, `job_stage_list`, `legal_entity_list`, `member_delete`, `member_enable`, `member_invite`, `member_list`, `member_update`, `offer_approve`, `offer_get`, `offer_reject`, `permission_set_list`, `recruiter_list`, `requisition_approve`, `requisition_create`, `requisition_custom_attribute_choice_list`, `requisition_custom_attribute_list`, `requisition_get`, `requisition_list`, `requisition_reject`, `requisition_update`, `review_cycle_answer_list`, `review_cycle_employee_get`, `review_cycle_get`, `review_cycle_list`, `review_cycle_review_get`, `review_cycle_review_update`, `review_cycle_task_form_get`, `review_cycle_task_form_update`, `review_cycle_task_list`, `review_cycle_task_share`, `review_cycle_task_sign`, `review_cycle_task_update`, `review_cycle_template_create`, `review_cycle_template_get`, `review_cycle_template_list`, `stage_list`, `survey_answer_list`, `survey_get`, `survey_list`, `survey_outcome_list`, `survey_template_create`, `survey_template_get`, `survey_template_list`, `talent_pool_candidate_create`, `time_entry_archive`, `time_entry_bulk_create`, `time_entry_create`, `time_entry_list`, `time_entry_update`, `timeoff_approval_decide`, `timeoff_balance_list`, `timeoff_category_list`, `timeoff_request_create`, `timeoff_request_list`, `work_schedule_list`

## Points à relire

- [x] `auth` : moyens bearer : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai account_list ; « qui suis-je » absent
- [x] `cases` : candidate_file_list : exemple de réponse sans /files : liste vide ajoutée au cas ; member_invite : entrées du cas fixées par les réglages (roles) ; member_update : entrées du cas fixées par les réglages (roles) ; survey_template_create : entrées du cas fixées par les réglages (questionnaire, title) ; textes d'exemple remplacés par des textes fictifs ([cases.replace]) : 26
- [x] `core` : règle manquante du Core (signalée au CTO, non ajoutée) : uuid en texte (la règle uuid du Core n'accepte qu'un UUID natif) : remplacé par regex
- [x] `i18n` : clés lyxal_i18n connect.workable.name, connect.workable.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : PATCH /candidates/{id} : candidate (réglages [inputs.added]) ; PATCH /employees/{id} : employee (réglages [inputs.added]) ; POST /employees : employee, state (réglages [inputs.added]) ; POST /jobs/{shortcode}/candidates : candidate (réglages [inputs.added]) ; POST /talent_pool/{stage}/candidates : candidate (réglages [inputs.added]) ; candidate_rating_create.score_card.sections[].traits[] : objet de plus de 4 niveaux, taille sérialisée bornée ; candidate_rating_update.score_card.sections[].traits[] : objet de plus de 4 niveaux, taille sérialisée bornée ; candidate_update.candidate.phone : règle phone déduite du nom ; employee_create.employee : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; employee_update.employee : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; job_candidate_create.candidate.phone : règle phone déduite du nom ; member_invite.collaboration_rules[].locations[].country_code : règle country_code_iso2 déduite du nom ; member_update.collaboration_rules[].locations[].country_code : règle country_code_iso2 déduite du nom ; requisition_create.country_code : règle country_code_iso2 déduite du nom ; requisition_create.salary_currency : règle currency_code déduite du nom ; requisition_update.country_code : règle country_code_iso2 déduite du nom ; requisition_update.salary_currency : règle currency_code déduite du nom ; review_cycle_task_form_update.questionnaire.sections[].questions[] : objet de plus de 4 niveaux, taille sérialisée bornée ; review_cycle_template_create.questionnaire.sections[].questions[] : objet de plus de 4 niveaux, taille sérialisée bornée ; survey_template_create.questionnaire.sections[].questions[] : objet de plus de 4 niveaux, taille sérialisée bornée ; talent_pool_candidate_create.candidate.phone : règle phone déduite du nom
- [x] `license` : licence de la spécification : aucune : non recopiée dans le dépôt (empreinte dans coverage.md, pages lues le 2026-12-30), lue pour les noms, chemins et schémas
- [x] `output` : candidate_comment_create : réponse en texte (output.format) ; candidate_disqualify : réponse en texte (output.format) ; candidate_move : réponse en texte (output.format) ; candidate_revert : réponse en texte (output.format) ; survey_outcome_list : réponse entière (overview à côté de outcomes)
- [x] `pagination` : account_list : liste sans pagination reconnue (none) ; candidate_file_list : liste sans pagination reconnue (none) ; custom_attribute_list : liste sans pagination reconnue (none) ; job_custom_attribute_list : liste sans pagination reconnue (none) ; job_interview_kit_list : liste sans pagination reconnue (none) ; job_member_list : liste sans pagination reconnue (none) ; job_question_list : liste sans pagination reconnue (none) ; job_recruiter_list : liste sans pagination reconnue (none) ; job_stage_list : liste sans pagination reconnue (none) ; recruiter_list : liste sans pagination reconnue (none) ; requisition_custom_attribute_list : liste sans pagination reconnue (none) ; stage_list : liste sans pagination reconnue (none) ; timeoff_balance_list : liste sans pagination reconnue (none) ; timeoff_category_list : liste sans pagination reconnue (none)
- [x] `polling` : déclencheurs polling proposés (opération de liste à réponse propre { items, cursor }, CONNECTORS.md §15) : candidate_list (created_after, updated_after); candidate_activity_list (updated_after); job_list (created_after, updated_after); requisition_list (created_after, updated_after)
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 1} (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs secrets retirés des réponses (output.redact) : avatar (4), avatar_url (1), filepath (1), image_url (3), preview_url (5), resume_url (5)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : candidate_disqualify, department_delete, department_merge, employee_create, employee_update, member_delete, member_invite, member_update, offer_approve, offer_reject, requisition_approve, requisition_reject, review_cycle_task_share, review_cycle_task_sign, time_entry_archive, timeoff_approval_decide
