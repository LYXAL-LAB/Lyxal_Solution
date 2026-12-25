# Couverture du connecteur `bamboohr`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : BambooHR API, version `1.0` (OpenAPI 3.1.0)
* Empreinte de la spécification : `sha256:471357b1d7d65dff7ac38df17ee673bd743b11f52dc66075ace25923f046d7bd`
* Source : non notée
* Licence de la spécification : aucune licence déclarée par la description : non recopiée dans le dépôt, lue pour les noms, chemins et schémas
* Version du connecteur : `0.1.0`
* Opérations : 76 générées, 320 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `goals` | `goal_close` | `POST /api/v1/performance/employees/{employeeId}/goals/{goalId}/close` | write | — | http_status |
| `goals` | `goal_comment_create` | `POST /api/v1/performance/employees/{employeeId}/goals/{goalId}/comments` | write | — | http_status |
| `goals` | `goal_comment_list` | `GET /api/v1/performance/employees/{employeeId}/goals/{goalId}/comments` | read | — | http_status |
| `goals` | `goal_create` | `POST /api/v1/performance/employees/{employeeId}/goals` | write | — | http_status |
| `goals` | `goal_delete` | `DELETE /api/v1/performance/employees/{employeeId}/goals/{goalId}` | write | — | http_status |
| `goals` | `goal_list` | `GET /api/v1/performance/employees/{employeeId}/goals` | read | — | http_status |
| `goals` | `goal_progress_update` | `PUT /api/v1/performance/employees/{employeeId}/goals/{goalId}/progress` | write | — | http_status |
| `goals` | `goal_reopen` | `POST /api/v1/performance/employees/{employeeId}/goals/{goalId}/reopen` | write | — | http_status |
| `goals` | `training_category_list` | `GET /api/v1/training/category` | read | — | http_status |
| `goals` | `training_record_create` | `POST /api/v1/training/record/employee/{employeeId}` | write | — | http_status |
| `goals` | `training_record_delete` | `DELETE /api/v1/training/record/{employeeTrainingRecordId}` | write | — | http_status |
| `goals` | `training_record_list` | `GET /api/v1/training/record/employee/{employeeId}` | read | — | http_status |
| `goals` | `training_record_update` | `PUT /api/v1/training/record/{employeeTrainingRecordId}` | write | — | http_status |
| `goals` | `training_type_create` | `POST /api/v1/training/type` | write | — | http_status |
| `goals` | `training_type_delete` | `DELETE /api/v1/training/type/{trainingTypeId}` | write | — | http_status |
| `goals` | `training_type_list` | `GET /api/v1/training/type` | read | — | http_status |
| `goals` | `training_type_update` | `PUT /api/v1/training/type/{trainingTypeId}` | write | — | http_status |
| `people` | `company_get` | `GET /api/v1/company_information` | read | — | http_status |
| `people` | `employee_changed_list` | `GET /api/v1/employees/changed` | read | — | http_status |
| `people` | `employee_create` | `POST /api/v1/employees` | write | — | http_status |
| `people` | `employee_directory_get` | `GET /api/v1/employees/directory` | read | — | http_status |
| `people` | `employee_update` | `POST /api/v1/employees/{id}` | write | — | http_status |
| `recruiting` | `application_comment_create` | `POST /api/v1/applicant_tracking/applications/{applicationId}/comments` | write | — | http_status |
| `recruiting` | `application_get` | `GET /api/v1/applicant_tracking/applications/{applicationId}` | read | — | http_status |
| `recruiting` | `application_list` | `GET /api/v1/applicant_tracking/applications` | read | page_number | http_status |
| `recruiting` | `application_status_list` | `GET /api/v1/applicant_tracking/statuses` | read | — | http_status |
| `recruiting` | `application_status_update` | `POST /api/v1/applicant_tracking/applications/{applicationId}/status` | write | — | http_status |
| `recruiting` | `job_list` | `GET /api/v1/applicant_tracking/jobs` | read | — | http_status |
| `settings` | `calendar_event_list` | `GET /api/v1/calendar-events` | read | page_number | http_status |
| `settings` | `country_list` | `GET /api/v1/meta/countries/options` | read | — | http_status |
| `settings` | `field_list` | `GET /api/v1/meta/fields` | read | — | http_status |
| `settings` | `holiday_get` | `GET /api/v1/holidays/{id}` | read | — | http_status |
| `settings` | `holiday_list` | `GET /api/v1/holidays` | read | page_number | http_status |
| `settings` | `list_field_list` | `GET /api/v1/meta/lists` | read | — | http_status |
| `settings` | `province_list` | `GET /api/v1/meta/provinces/{countryId}` | read | — | http_status |
| `settings` | `table_list` | `GET /api/v1/meta/tables` | read | — | http_status |
| `settings` | `user_list` | `GET /api/v1/meta/users` | read | — | http_status |
| `time_off` | `employee_time_off_policy_list` | `GET /api/v1/employees/{employeeId}/time-off/policies` | read | page_number | http_status |
| `time_off` | `time_off_balance_list` | `GET /api/v1/employees/{employeeId}/time_off/calculator` | read | — | http_status |
| `time_off` | `time_off_policy_get` | `GET /api/v1/time-off/policies/{id}` | read | — | http_status |
| `time_off` | `time_off_policy_list` | `GET /api/v1/time-off/policies` | read | page_number | http_status |
| `time_off` | `time_off_request_approve` | `POST /api/v1/time-off/requests/{id}/approvals` | write | — | http_status |
| `time_off` | `time_off_request_cancel` | `POST /api/v1/time-off/requests/{id}/cancellations` | write | — | http_status |
| `time_off` | `time_off_request_comment_create` | `POST /api/v1/time-off/requests/{id}/comments` | write | — | http_status |
| `time_off` | `time_off_request_comment_list` | `GET /api/v1/time-off/requests/{id}/comments` | read | — | http_status |
| `time_off` | `time_off_request_create` | `POST /api/v1/time-off/requests` | write | — | http_status |
| `time_off` | `time_off_request_deny` | `POST /api/v1/time-off/requests/{id}/denials` | write | — | http_status |
| `time_off` | `time_off_request_get` | `GET /api/v1/time-off/requests/{id}` | read | — | http_status |
| `time_off` | `time_off_request_list` | `GET /api/v1/time-off/requests` | read | page_number | http_status |
| `time_off` | `time_off_request_update` | `PATCH /api/v1/time-off/requests/{id}` | write | — | http_status |
| `time_off` | `time_off_type_list` | `GET /api/v1/meta/time_off/types` | read | — | http_status |
| `time_off` | `whos_out_list` | `GET /api/v1/whos-out` | read | page_number | http_status |
| `time_tracking` | `clock_entry_create` | `POST /api/v1/time-tracking/clock-entries` | write | — | http_status |
| `time_tracking` | `clock_entry_delete` | `DELETE /api/v1/time-tracking/clock-entries/{id}` | write | — | http_status |
| `time_tracking` | `clock_entry_get` | `GET /api/v1/time-tracking/clock-entries/{id}` | read | — | http_status |
| `time_tracking` | `clock_entry_list` | `GET /api/v1/time-tracking/clock-entries` | read | page_number | http_status |
| `time_tracking` | `clock_entry_update` | `PATCH /api/v1/time-tracking/clock-entries/{id}` | write | — | http_status |
| `time_tracking` | `clock_in` | `POST /api/v1/time-tracking/clock-ins` | write | — | http_status |
| `time_tracking` | `clock_out` | `POST /api/v1/time-tracking/clock-outs` | write | — | http_status |
| `time_tracking` | `hour_entry_create` | `POST /api/v1/time-tracking/hour-entries` | write | — | http_status |
| `time_tracking` | `hour_entry_delete` | `DELETE /api/v1/time-tracking/hour-entries/{id}` | write | — | http_status |
| `time_tracking` | `hour_entry_get` | `GET /api/v1/time-tracking/hour-entries/{id}` | read | — | http_status |
| `time_tracking` | `hour_entry_list` | `GET /api/v1/time-tracking/hour-entries` | read | page_number | http_status |
| `time_tracking` | `hour_entry_update` | `PATCH /api/v1/time-tracking/hour-entries/{id}` | write | — | http_status |
| `time_tracking` | `project_delete` | `DELETE /api/v1/time-tracking/projects/{id}` | write | — | http_status |
| `time_tracking` | `project_get` | `GET /api/v1/time-tracking/projects/{id}` | read | — | http_status |
| `time_tracking` | `project_list` | `GET /api/v1/time-tracking/projects` | read | page_number | http_status |
| `time_tracking` | `project_update` | `PATCH /api/v1/time-tracking/projects/{id}` | write | — | http_status |
| `time_tracking` | `task_create` | `POST /api/v1/time-tracking/projects/{projectId}/tasks` | write | — | http_status |
| `time_tracking` | `task_delete` | `DELETE /api/v1/time-tracking/tasks/{id}` | write | — | http_status |
| `time_tracking` | `task_get` | `GET /api/v1/time-tracking/tasks/{id}` | read | — | http_status |
| `time_tracking` | `task_list` | `GET /api/v1/time-tracking/projects/{projectId}/tasks` | read | page_number | http_status |
| `time_tracking` | `task_update` | `PATCH /api/v1/time-tracking/tasks/{id}` | write | — | http_status |
| `time_tracking` | `time_tracking_employee_list` | `GET /api/v1/time-tracking/employees` | read | page_number | http_status |
| `time_tracking` | `timesheet_get` | `GET /api/v1/time-tracking/timesheets/{id}` | read | — | http_status |
| `time_tracking` | `timesheet_list` | `GET /api/v1/time-tracking/timesheets` | read | page_number | http_status |

Écrites à la main et gardées : `employee_get`, `employee_list`, `employee_table_changed_list`, `employee_table_row_list`, `user_whoami`.

## Opérations exclues

Hors du périmètre retenu (`[scope]` des réglages), par raison :

| Raison | Opérations |
| :--- | ---: |
| hors du périmètre retenu au lot C11 b (paie, avantages, papiers, fichiers, rapports libres, réglages et administration : ROADMAP) | 305 |
| ouverte aux seuls jetons OAuth, moyen non offert | 5 |
| écrit dans toute table d'une personne, dont la paie, les papiers d'identité et les cartes | 3 |
| rend la clé privée du webhook ; signature du corps suivi de l'horodatage, que les points d'arrivée ne vérifient pas | 2 |
| rend une adresse de téléchargement | 1 |
| écrite à la main (employee_get) : champs professionnels seulement | 1 |
| écrite à la main (employee_list) : champs professionnels seulement | 1 |
| écrite à la main (employee_table_changed_list) : tables du poste et du statut seulement | 1 |
| écrite à la main (employee_table_row_list) : tables du poste et du statut seulement | 1 |

## Écarts depuis la génération précédente

Version `0.1.1` (spécification `1.0`) : ajouts ou modifications compatibles.
* Modifiées : `timesheet_list`, `training_record_delete`, `training_type_delete`

## Points à relire

- [x] `auth` : moyens basic : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai user_whoami ; « qui suis-je » user_whoami
- [x] `cases` : calendar_event_list : entrées du cas fixées par les réglages (page_size) ; clock_entry_list : entrées du cas fixées par les réglages (page_size) ; employee_time_off_policy_list : entrées du cas fixées par les réglages (page_size) ; hour_entry_list : entrées du cas fixées par les réglages (page_size) ; time_off_policy_list : entrées du cas fixées par les réglages (page_size) ; time_tracking_employee_list : entrées du cas fixées par les réglages (page_size) ; training_record_create : entrées du cas fixées par les réglages (credits, hours, type) ; training_record_update : entrées du cas fixées par les réglages (credits, hours) ; training_type_create : entrées du cas fixées par les réglages (category, due_from_hire_date, frequency, renewable, required) ; training_type_update : entrées du cas fixées par les réglages (category, due_from_hire_date, frequency, renewable, required) ; whos_out_list : entrées du cas fixées par les réglages (page_size)
- [x] `i18n` : clés lyxal_i18n connect.bamboohr.name, connect.bamboohr.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : POST /api/v1/employees/{id} : propriétés du corps non reprises (réglages [inputs.body_omitted]) : payRate, payType ; calendar_event_list.page_size : valeur par défaut 100 (réglages [inputs.defaults]) ; clock_entry_list.page_size : valeur par défaut 50 (réglages [inputs.defaults]) ; employee_time_off_policy_list.page_size : valeur par défaut 100 (réglages [inputs.defaults]) ; en-tête AcceptHeaderParameter non repris (réglages [inputs] headers_omitted) ; holiday_list.page_size : valeur par défaut 100 (réglages [inputs.defaults]) ; hour_entry_list.page_size : valeur par défaut 50 (réglages [inputs.defaults]) ; paramètre includePersons non repris (réglages [inputs] query_omitted) ; paramètre returnActions non repris (réglages [inputs] query_omitted) ; project_list.page_size : valeur par défaut 100 (réglages [inputs.defaults]) ; task_list.page_size : valeur par défaut 100 (réglages [inputs.defaults]) ; time_off_policy_list.page_size : valeur par défaut 100 (réglages [inputs.defaults]) ; time_off_request_list.page_size : valeur par défaut 100 (réglages [inputs.defaults]) ; time_tracking_employee_list.page_size : valeur par défaut 100 (réglages [inputs.defaults]) ; timesheet_list.page_size : 200 au plus (réglages [inputs.maximums]) ; timesheet_list.page_size : valeur par défaut 50 (réglages [inputs.defaults]) ; training_record_create.cost.currency : règle currency_code déduite du nom ; training_record_update.cost.currency : règle currency_code déduite du nom ; whos_out_list.page_size : valeur par défaut 100 (réglages [inputs.defaults])
- [x] `license` : licence de la spécification : aucune licence déclarée par la description : non recopiée dans le dépôt, lue pour les noms, chemins et schémas
- [x] `output` : 2 succès dont la description ne dit pas le contenu, rendus tels quels sauf une page HTML (output.format any) : training_record_delete, training_type_delete
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 2} (documentation du service) et limites des réponses (4 Mio)
- [x] `scopes` : DELETE /api/v1/performance/employees/{employeeId}/goals/{goalId} : 2 exigences alternatives, portées communes seules exigées ; GET /api/v1/applicant_tracking/applications : 3 exigences alternatives, portées communes seules exigées ; GET /api/v1/applicant_tracking/applications/{applicationId} : 3 exigences alternatives, portées communes seules exigées ; GET /api/v1/applicant_tracking/jobs : 3 exigences alternatives, portées communes seules exigées ; GET /api/v1/applicant_tracking/statuses : 3 exigences alternatives, portées communes seules exigées ; GET /api/v1/employees/changed : 2 exigences alternatives, portées communes seules exigées ; GET /api/v1/employees/directory : 2 exigences alternatives, portées communes seules exigées ; GET /api/v1/employees/{employeeId}/time_off/calculator : 2 exigences alternatives, portées communes seules exigées ; GET /api/v1/meta/countries/options : 2 exigences alternatives, portées communes seules exigées ; GET /api/v1/meta/fields : 3 exigences alternatives, portées communes seules exigées ; GET /api/v1/meta/tables : 2 exigences alternatives, portées communes seules exigées ; GET /api/v1/meta/time_off/types : 2 exigences alternatives, portées communes seules exigées ; GET /api/v1/meta/users : 2 exigences alternatives, portées communes seules exigées ; GET /api/v1/performance/employees/{employeeId}/goals : 2 exigences alternatives, portées communes seules exigées ; GET /api/v1/performance/employees/{employeeId}/goals/{goalId}/comments : 2 exigences alternatives, portées communes seules exigées ; POST /api/v1/applicant_tracking/applications/{applicationId}/comments : 3 exigences alternatives, portées communes seules exigées ; POST /api/v1/employees : 23 exigences alternatives, portées communes seules exigées ; POST /api/v1/employees/{id} : 28 exigences alternatives, portées communes seules exigées ; POST /api/v1/performance/employees/{employeeId}/goals : 2 exigences alternatives, portées communes seules exigées ; POST /api/v1/performance/employees/{employeeId}/goals/{goalId}/close : 2 exigences alternatives, portées communes seules exigées ; POST /api/v1/performance/employees/{employeeId}/goals/{goalId}/comments : 2 exigences alternatives, portées communes seules exigées ; POST /api/v1/performance/employees/{employeeId}/goals/{goalId}/reopen : 2 exigences alternatives, portées communes seules exigées ; PUT /api/v1/performance/employees/{employeeId}/goals/{goalId}/progress : 2 exigences alternatives, portées communes seules exigées
- [x] `secrets` : champs secrets retirés des réponses (output.redact) : avatar (3), desiredSalary (1), fileUrl (1), payPeriod (2), payRate (2), payType (2), photoUrl (5)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : application_status_update, clock_entry_delete, employee_create, employee_update, goal_delete, hour_entry_delete, project_delete, task_delete, time_off_request_approve, time_off_request_cancel, time_off_request_deny, training_record_delete, training_type_delete
- [x] `webhooks` : webhooks lus (vérification, poignée de main et cycle de vie à écrire à la main, CONNECTORS.md §14) : company-integrations.updated, company.deleted, company.updated, employee.created, employee.deleted, employee.updated
