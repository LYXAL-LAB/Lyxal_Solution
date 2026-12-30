# Couverture du connecteur `hibob`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Attendance API, version `1.0.0` (OpenAPI 3.1.1)
* Empreinte de la spécification : `sha256:75193c439b4372632f3e7d317b49751aedb0530819914d0cb2edc0492c767c38`
* Source : https://apidocs.hibob.com/reference/llms.txt
* Licence de la spécification : aucune : non recopiée dans le dépôt (empreinte dans coverage.md, pages lues le 2026-12-30), lue pour les noms, chemins et schémas
* Version du connecteur : `0.1.0`
* Opérations : 201 générées, 32 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `attendance` | `attendance_clock_in` | `POST /attendance/employees/{employeeId}/entries/clock-in` | write | — | json_pointer |
| `attendance` | `attendance_clock_out` | `PATCH /attendance/employees/{employeeId}/entries/clock-out` | write | — | json_pointer |
| `attendance` | `attendance_daily_breakdown_search` | `POST /attendance/daily-breakdown/search` | read | body_cursor | json_pointer |
| `attendance` | `attendance_entry_create` | `POST /attendance/entries` | write | — | json_pointer |
| `attendance` | `attendance_entry_delete` | `DELETE /attendance/entries/{entryId}` | write | — | json_pointer |
| `attendance` | `attendance_entry_search` | `POST /attendance/entries/search` | read | body_cursor | json_pointer |
| `attendance` | `attendance_entry_update` | `PATCH /attendance/employees/{employeeId}/entries` | write | — | json_pointer |
| `attendance` | `attendance_import` | `POST /attendance/import/{importMethod}` | write | — | json_pointer |
| `attendance` | `attendance_summary_search` | `POST /attendance/summaries/search` | read | body_cursor | json_pointer |
| `attendance` | `project_archive` | `PATCH /attendance/projects/{projectId}/archive` | write | — | json_pointer |
| `attendance` | `project_client_metadata_list` | `GET /attendance/project-clients/metadata` | read | — | json_pointer |
| `attendance` | `project_client_search` | `POST /attendance/project-clients/search` | read | body_cursor | json_pointer |
| `attendance` | `project_create` | `POST /attendance/projects` | write | — | json_pointer |
| `attendance` | `project_metadata_list` | `GET /attendance/projects/metadata` | read | — | json_pointer |
| `attendance` | `project_restore` | `PATCH /attendance/projects/{projectId}/restore` | write | — | json_pointer |
| `attendance` | `project_search` | `POST /attendance/projects/search` | read | body_cursor | json_pointer |
| `attendance` | `project_task_archive` | `PATCH /attendance/project-tasks/{taskId}/archive` | write | — | json_pointer |
| `attendance` | `project_task_create` | `POST /attendance/project-tasks` | write | — | json_pointer |
| `attendance` | `project_task_metadata_list` | `GET /attendance/project-tasks/metadata` | read | — | json_pointer |
| `attendance` | `project_task_restore` | `PATCH /attendance/project-tasks/{taskId}/restore` | write | — | json_pointer |
| `attendance` | `project_task_search` | `POST /attendance/project-tasks/search` | read | body_cursor | json_pointer |
| `attendance` | `project_task_update` | `PUT /attendance/project-tasks/{taskId}` | write | — | json_pointer |
| `attendance` | `project_update` | `PATCH /attendance/projects/{projectId}` | write | — | json_pointer |
| `documents` | `document_confidential_add` | `POST /docs/people/{id}/confidential` | write | — | json_pointer |
| `documents` | `document_confidential_delete` | `DELETE /docs/people/{id}/confidential/{docId}` | write | — | json_pointer |
| `documents` | `document_folder_document_add` | `POST /docs/people/{id}/custom/{folderId}` | write | — | json_pointer |
| `documents` | `document_folder_document_delete` | `DELETE /docs/people/{id}/folders/{folderId}/{docId}` | write | — | json_pointer |
| `documents` | `document_folder_list` | `GET /docs/folders/metadata` | read | — | json_pointer |
| `documents` | `document_list` | `GET /docs/people/{id}` | read | — | json_pointer |
| `documents` | `document_shared_add` | `POST /docs/people/{id}/shared` | write | — | json_pointer |
| `documents` | `document_shared_delete` | `DELETE /docs/people/{id}/shared/{docId}` | write | — | json_pointer |
| `documents` | `employee_task_list` | `GET /tasks/people/{id}` | read | — | json_pointer |
| `documents` | `report_download` | `GET /company/reports/{reportId}/download` | read | — | json_pointer |
| `documents` | `report_list` | `GET /company/reports` | read | — | json_pointer |
| `documents` | `task_complete` | `POST /tasks/{taskId}/complete` | write | — | json_pointer |
| `documents` | `task_list` | `GET /tasks` | read | — | json_pointer |
| `goals` | `goal_create` | `POST /goals/goals` | write | — | json_pointer |
| `goals` | `goal_cycle_metadata_list` | `GET /goals/goal-cycles/metadata` | read | — | json_pointer |
| `goals` | `goal_cycle_search` | `POST /goals/goal-cycles/search` | read | body_cursor | json_pointer |
| `goals` | `goal_delete` | `DELETE /goals/goals/{goalId}` | write | — | json_pointer |
| `goals` | `goal_metadata_list` | `GET /goals/goals/metadata` | read | — | json_pointer |
| `goals` | `goal_search` | `POST /goals/goals/search` | read | body_cursor | json_pointer |
| `goals` | `goal_status_update` | `PATCH /goals/goals/{goalId}/status` | write | — | json_pointer |
| `goals` | `goal_type_metadata_list` | `GET /goals/goal-types/metadata` | read | — | json_pointer |
| `goals` | `goal_type_search` | `POST /goals/goal-types/search` | read | body_cursor | json_pointer |
| `goals` | `goal_update` | `PATCH /goals/goals/{goalId}` | write | — | json_pointer |
| `goals` | `key_result_create` | `POST /goals/goals/{goalId}/key-results` | write | — | json_pointer |
| `goals` | `key_result_delete` | `DELETE /goals/goals/{goalId}/key-results/{keyResultId}` | write | — | json_pointer |
| `goals` | `key_result_metadata_list` | `GET /goals/goals/key-results/metadata` | read | — | json_pointer |
| `goals` | `key_result_progress_update` | `PATCH /goals/goals/{goalId}/key-results/progress` | write | — | json_pointer |
| `goals` | `key_result_search` | `POST /goals/goals/key-results/search` | read | — | json_pointer |
| `goals` | `key_result_update` | `PATCH /goals/goals/{goalId}/key-results` | write | — | json_pointer |
| `goals` | `skill_archive` | `PATCH /skills/archive` | write | — | json_pointer |
| `goals` | `skill_create` | `POST /skills` | write | — | json_pointer |
| `goals` | `skill_proficiency_level_list` | `GET /skills/proficiency-levels` | read | — | json_pointer |
| `goals` | `skill_search` | `POST /skills/search` | read | body_cursor | json_pointer |
| `goals` | `skill_update` | `PATCH /skills` | write | — | json_pointer |
| `hiring` | `applicant_create` | `POST /external-hires/applicants` | write | — | json_pointer |
| `hiring` | `application_form_answer_search` | `POST /hiring/application-form-answers/search` | read | body_cursor | json_pointer |
| `hiring` | `application_search` | `POST /hiring/applications/search` | read | body_cursor | json_pointer |
| `hiring` | `candidate_education_search` | `POST /hiring/candidate-educations/search` | read | body_cursor | json_pointer |
| `hiring` | `candidate_experience_search` | `POST /hiring/candidate-experiences/search` | read | body_cursor | json_pointer |
| `hiring` | `candidate_language_search` | `POST /hiring/candidate-languages/search` | read | body_cursor | json_pointer |
| `hiring` | `candidate_membership_search` | `POST /hiring/candidate-professional-associations-memberships/search` | read | body_cursor | json_pointer |
| `hiring` | `candidate_qualification_search` | `POST /hiring/candidate-qualifications-licenses/search` | read | body_cursor | json_pointer |
| `hiring` | `candidate_search` | `POST /hiring/candidates/search` | read | body_cursor | json_pointer |
| `hiring` | `candidate_skill_search` | `POST /hiring/candidate-skills/search` | read | body_cursor | json_pointer |
| `hiring` | `candidate_volunteering_search` | `POST /hiring/candidate-volunteer-experiences/search` | read | body_cursor | json_pointer |
| `hiring` | `evaluation_search` | `POST /hiring/evaluations/search` | read | body_cursor | json_pointer |
| `hiring` | `interview_search` | `POST /hiring/interviews/search` | read | body_cursor | json_pointer |
| `hiring` | `job_ad_get` | `GET /hiring/job-ads/{id}` | read | — | json_pointer |
| `hiring` | `job_ad_search` | `POST /hiring/job-ads/search` | read | — | json_pointer |
| `hiring` | `job_opening_search` | `POST /hiring/job-openings/search` | read | body_cursor | json_pointer |
| `hiring` | `offer_search` | `POST /hiring/offers/search` | read | body_cursor | json_pointer |
| `hiring` | `scorecard_template_search` | `POST /hiring/evaluation-scorecard-templates/search` | read | body_cursor | json_pointer |
| `organization` | `employer_metadata_search` | `POST /employers/metadata/search` | read | — | json_pointer |
| `organization` | `employer_search` | `POST /employers/search` | read | body_cursor | json_pointer |
| `organization` | `work_location_metadata_search` | `POST /employers/work-locations/metadata/search` | read | — | json_pointer |
| `organization` | `work_location_search` | `POST /employers/{employerId}/work-locations/search` | read | body_cursor | json_pointer |
| `people` | `custom_table_entry_bulk_list` | `GET /bulk/people/custom-tables/{custom_table_id}` | read | cursor_param | json_pointer |
| `people` | `custom_table_entry_create` | `POST /people/custom-tables/{employee_id}/{custom_table_id}` | write | — | json_pointer |
| `people` | `custom_table_entry_delete` | `DELETE /people/custom-tables/{employee_id}/{custom_table_id}/{entry_id}` | write | — | json_pointer |
| `people` | `custom_table_entry_list` | `GET /people/custom-tables/{employee_id}/{custom_table_id}` | read | — | json_pointer |
| `people` | `custom_table_entry_update` | `PUT /people/custom-tables/{employee_id}/{custom_table_id}/{entry_id}` | write | — | json_pointer |
| `people` | `custom_table_metadata_get` | `GET /people/custom-tables/metadata/{custom_table_id}` | read | — | json_pointer |
| `people` | `custom_table_metadata_list` | `GET /people/custom-tables/metadata` | read | — | json_pointer |
| `people` | `employee_access_revoke` | `POST /employees/{identifier}/uninvite` | write | — | json_pointer |
| `people` | `employee_avatar_by_email_get` | `GET /avatars` | read | — | json_pointer |
| `people` | `employee_avatar_get` | `GET /avatars/{employeeId}` | read | — | json_pointer |
| `people` | `employee_avatar_set` | `PUT /avatars/{employeeId}` | write | — | json_pointer |
| `people` | `employee_create` | `POST /people` | write | — | json_pointer |
| `people` | `employee_email_update` | `PUT /people/{id}/email` | write | — | json_pointer |
| `people` | `employee_field_create` | `POST /company/people/fields` | write | — | json_pointer |
| `people` | `employee_field_delete` | `DELETE /company/people/fields/{fieldId}` | write | — | json_pointer |
| `people` | `employee_field_list` | `GET /company/people/fields` | read | — | json_pointer |
| `people` | `employee_field_update` | `PUT /company/people/fields/{fieldId}` | write | — | json_pointer |
| `people` | `employee_get` | `POST /people/{identifier}` | read | — | json_pointer |
| `people` | `employee_invite` | `POST /employees/{employeeId}/invitations` | write | — | json_pointer |
| `people` | `employee_profile_list` | `GET /profiles` | read | — | json_pointer |
| `people` | `employee_search` | `POST /people/search` | read | — | json_pointer |
| `people` | `employee_start_date_set` | `POST /employees/{employeeId}/start-date` | write | — | json_pointer |
| `people` | `employee_table_metadata_get` | `GET /company/people/employee-tables/metadata/{table_id}` | read | — | json_pointer |
| `people` | `employee_table_metadata_list` | `GET /company/people/employee-tables/metadata` | read | — | json_pointer |
| `people` | `employee_terminate` | `POST /employees/{identifier}/terminate` | write | — | json_pointer |
| `people` | `employee_update` | `PUT /people/{identifier}` | write | — | json_pointer |
| `people` | `named_list_get` | `GET /company/named-lists/{listName}` | read | — | json_pointer |
| `people` | `named_list_item_create` | `POST /company/named-lists/{listName}` | write | — | json_pointer |
| `people` | `named_list_item_delete` | `DELETE /company/named-lists/{listName}/{itemId}` | write | — | json_pointer |
| `people` | `named_list_item_update` | `PUT /company/named-lists/{listName}/{itemId}` | write | — | json_pointer |
| `people` | `named_list_list` | `GET /company/named-lists` | read | — | json_pointer |
| `people` | `onboarding_wizard_list` | `GET /onboarding/wizards` | read | — | json_pointer |
| `planning` | `job_family_group_list` | `GET /job-catalog/job-family-groups` | read | cursor_param | json_pointer |
| `planning` | `job_family_group_metadata_list` | `GET /job-catalog/job-family-groups/metadata` | read | — | json_pointer |
| `planning` | `job_family_list` | `GET /job-catalog/job-families` | read | cursor_param | json_pointer |
| `planning` | `job_family_metadata_list` | `GET /job-catalog/job-families/metadata` | read | — | json_pointer |
| `planning` | `job_profile_metadata_list` | `GET /job-catalog/job-profiles/metadata` | read | — | json_pointer |
| `planning` | `job_profile_search` | `POST /job-catalog/job-profiles/search` | read | — | json_pointer |
| `planning` | `job_role_list` | `GET /job-catalog/job-roles` | read | cursor_param | json_pointer |
| `planning` | `job_role_metadata_list` | `GET /job-catalog/job-roles/metadata` | read | — | json_pointer |
| `planning` | `position_budget_create` | `POST /workforce-planning/positions/{positionId}/position-budget` | write | — | json_pointer |
| `planning` | `position_budget_metadata_list` | `GET /positions/position-budget/metadata` | read | — | json_pointer |
| `planning` | `position_budget_search` | `POST /positions/position-budget/search` | read | — | json_pointer |
| `planning` | `position_budget_update` | `PATCH /workforce-planning/positions/{positionId}/position-budget/{positionBudgetId}` | write | — | json_pointer |
| `planning` | `position_cancel` | `PATCH /workforce-planning/positions/{positionId}/cancel` | write | — | json_pointer |
| `planning` | `position_cancellation_schedule` | `POST /workforce-planning/positions/schedule-cancellation` | write | — | json_pointer |
| `planning` | `position_create` | `POST /workforce-planning/positions` | write | — | json_pointer |
| `planning` | `position_metadata_list` | `GET /metadata/objects/position` | read | — | json_pointer |
| `planning` | `position_opening_create` | `POST /workforce-planning/positions/{positionId}/position-openings` | write | — | json_pointer |
| `planning` | `position_opening_delete` | `DELETE /workforce-planning/positions/{positionId}/position-openings/{positionOpeningId}` | write | — | json_pointer |
| `planning` | `position_opening_metadata_list` | `GET /positions/position-openings/metadata` | read | — | json_pointer |
| `planning` | `position_opening_search` | `POST /positions/position-openings/search` | read | — | json_pointer |
| `planning` | `position_opening_update` | `PATCH /workforce-planning/positions/{positionId}/position-openings/{positionOpeningId}` | write | — | json_pointer |
| `planning` | `position_search` | `POST /objects/position/search` | read | — | json_pointer |
| `planning` | `position_update` | `PATCH /workforce-planning/positions/{positionId}` | write | — | json_pointer |
| `tables` | `actual_payment_search` | `POST /people/actual-payments/search` | read | — | json_pointer |
| `tables` | `bank_account_create` | `POST /people/{id}/bank-accounts` | write | — | json_pointer |
| `tables` | `bank_account_delete` | `DELETE /people/{id}/bank-accounts/{entry_id}` | write | — | json_pointer |
| `tables` | `bank_account_list` | `GET /people/{id}/bank-accounts` | read | — | json_pointer |
| `tables` | `bank_account_update` | `PUT /people/{id}/bank-accounts/{entry_id}` | write | — | json_pointer |
| `tables` | `deduction_bulk_list` | `GET /bulk/people/deduction` | read | cursor_param | json_pointer |
| `tables` | `deduction_create` | `POST /people/{id}/deduction` | write | — | json_pointer |
| `tables` | `deduction_delete` | `DELETE /people/{id}/deduction/{entry_id}` | write | — | json_pointer |
| `tables` | `deduction_update` | `PUT /people/{id}/deduction/{entry_id}` | write | — | json_pointer |
| `tables` | `dependent_bulk_list` | `GET /bulk/people/dependents` | read | cursor_param | json_pointer |
| `tables` | `dependent_create` | `POST /people/{id}/dependents` | write | — | json_pointer |
| `tables` | `dependent_delete` | `DELETE /people/{id}/dependents/{entry_id}` | write | — | json_pointer |
| `tables` | `dependent_update` | `PUT /people/{id}/dependents/{entry_id}` | write | — | json_pointer |
| `tables` | `employment_bulk_list` | `GET /bulk/people/employment` | read | cursor_param | json_pointer |
| `tables` | `employment_create` | `POST /people/{id}/employment` | write | — | json_pointer |
| `tables` | `employment_delete` | `DELETE /people/{id}/employment/{entry_id}` | write | — | json_pointer |
| `tables` | `employment_list` | `GET /people/{id}/employment` | read | — | json_pointer |
| `tables` | `employment_update` | `PUT /people/{id}/employment/{entry_id}` | write | — | json_pointer |
| `tables` | `entitlement_bulk_list` | `GET /bulk/people/entitlement` | read | cursor_param | json_pointer |
| `tables` | `entitlement_create` | `POST /people/{id}/entitlement` | write | — | json_pointer |
| `tables` | `entitlement_delete` | `DELETE /people/{id}/entitlement/{entry_id}` | write | — | json_pointer |
| `tables` | `entitlement_update` | `PUT /people/{id}/entitlement/{entry_id}` | write | — | json_pointer |
| `tables` | `equity_grant_bulk_list` | `GET /bulk/people/equities` | read | cursor_param | json_pointer |
| `tables` | `equity_grant_create` | `POST /people/{id}/equities` | write | — | json_pointer |
| `tables` | `equity_grant_delete` | `DELETE /people/{id}/equities/{entry_id}` | write | — | json_pointer |
| `tables` | `equity_grant_list` | `GET /people/{id}/equities` | read | — | json_pointer |
| `tables` | `equity_grant_update` | `PUT /people/{id}/equities/{entry_id}` | write | — | json_pointer |
| `tables` | `lifecycle_bulk_list` | `GET /bulk/people/lifecycle` | read | cursor_param | json_pointer |
| `tables` | `lifecycle_list` | `GET /people/{id}/lifecycle` | read | — | json_pointer |
| `tables` | `payroll_history_list` | `GET /payroll/history` | read | — | json_pointer |
| `tables` | `right_to_work_bulk_list` | `GET /bulk/people/right-to-work` | read | cursor_param | json_pointer |
| `tables` | `right_to_work_create` | `POST /people/{id}/right-to-work` | write | — | json_pointer |
| `tables` | `right_to_work_delete` | `DELETE /people/{id}/right-to-work/{entry_id}` | write | — | json_pointer |
| `tables` | `right_to_work_update` | `PUT /people/{id}/right-to-work/{entry_id}` | write | — | json_pointer |
| `tables` | `salary_bulk_list` | `GET /bulk/people/salaries` | read | cursor_param | json_pointer |
| `tables` | `salary_create` | `POST /people/{id}/salaries` | write | — | json_pointer |
| `tables` | `salary_delete` | `DELETE /people/{id}/salaries/{entry_id}` | write | — | json_pointer |
| `tables` | `salary_list` | `GET /people/{id}/salaries` | read | — | json_pointer |
| `tables` | `training_create` | `POST /people/{id}/training` | write | — | json_pointer |
| `tables` | `training_delete` | `DELETE /people/{id}/training/{entry_id}` | write | — | json_pointer |
| `tables` | `training_list` | `GET /people/{id}/training` | read | — | json_pointer |
| `tables` | `variable_payment_bulk_list` | `GET /bulk/people/variable` | read | cursor_param | json_pointer |
| `tables` | `variable_payment_create` | `POST /people/{id}/variable` | write | — | json_pointer |
| `tables` | `variable_payment_delete` | `DELETE /people/{id}/variable/{entry_id}` | write | — | json_pointer |
| `tables` | `variable_payment_list` | `GET /people/{id}/variable` | read | — | json_pointer |
| `tables` | `variable_payment_update` | `PUT /people/{id}/variable/{entry_id}` | write | — | json_pointer |
| `tables` | `work_bulk_list` | `GET /bulk/people/work` | read | cursor_param | json_pointer |
| `tables` | `work_create` | `POST /people/{id}/work` | write | — | json_pointer |
| `tables` | `work_delete` | `DELETE /people/{id}/work/{entry_id}` | write | — | json_pointer |
| `tables` | `work_list` | `GET /people/{id}/work` | read | — | json_pointer |
| `tables` | `work_update` | `PUT /people/{id}/work/{entry_id}` | write | — | json_pointer |
| `timeoff` | `calendar_event_search` | `POST /timeoff/calendars/events/search` | read | body_cursor | json_pointer |
| `timeoff` | `employee_calendar_search` | `POST /timeoff/calendars/employees/search` | read | body_cursor | json_pointer |
| `timeoff` | `time_off_absence_list` | `GET /timeoff/whosout` | read | — | json_pointer |
| `timeoff` | `time_off_balance_adjust` | `POST /timeoff/employees/{id}/adjustments` | write | — | json_pointer |
| `timeoff` | `time_off_balance_get` | `GET /timeoff/employees/{id}/balance` | read | — | json_pointer |
| `timeoff` | `time_off_policy_get` | `GET /timeoff/policies` | read | — | json_pointer |
| `timeoff` | `time_off_policy_name_list` | `GET /timeoff/policies/names` | read | — | json_pointer |
| `timeoff` | `time_off_policy_type_get` | `GET /timeoff/policy-types/{policyType}` | read | — | json_pointer |
| `timeoff` | `time_off_policy_type_list` | `GET /timeoff/policy-types` | read | — | json_pointer |
| `timeoff` | `time_off_reason_code_add` | `POST /timeoff/policy-types/{policyType}/reason-codes` | write | — | json_pointer |
| `timeoff` | `time_off_reason_code_list` | `GET /timeoff/policy-types/{policyType}/reason-codes` | read | — | json_pointer |
| `timeoff` | `time_off_request_change_list` | `GET /timeoff/requests/changes` | read | — | json_pointer |
| `timeoff` | `time_off_request_create` | `POST /timeoff/employees/{id}/requests` | write | — | json_pointer |
| `timeoff` | `time_off_request_delete` | `DELETE /timeoff/employees/{id}/requests/{requestId}` | write | — | json_pointer |
| `timeoff` | `time_off_request_get` | `GET /timeoff/employees/{id}/requests/{requestId}` | read | — | json_pointer |
| `timeoff` | `time_off_today_list` | `GET /timeoff/outtoday` | read | — | json_pointer |

Écrites à la main et gardées : `time_off_request_changes`.

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `DELETE /learning/lms-integrations/{provider-identifier}` | réservée aux fournisseurs de formation intégrés à Bob (alimentation de leur catalogue) | réglages |
| `GET /company/reports/download/{reportName}` | suite de l'export différé, non repris : rapport lu directement par /company/reports/{reportId}/download | réglages |
| `GET /company/reports/{reportId}/download-async` | rend l'adresse du rapport dans un en-tête (202, relances) : rapport lu directement par /company/reports/{reportId}/download | réglages |
| `GET /hiring/assessments/{assessmentRequestId}` | réservée aux partenaires de Bob (évaluations et vérifications d'antécédents), appelée en réponse à leurs propres demandes | réglages |
| `GET /hiring/background-checks/{backgroundCheckRequestId}` | réservée aux partenaires de Bob (évaluations et vérifications d'antécédents), appelée en réponse à leurs propres demandes | réglages |
| `GET /payroll/hub/us/connection/status` | réservée aux partenaires de retraite de Bob (paie des États-Unis) | réglages |
| `GET /payroll/hub/us/employees` | réservée aux partenaires de retraite de Bob (paie des États-Unis) | réglages |
| `GET /payroll/hub/us/employers` | réservée aux partenaires de retraite de Bob (paie des États-Unis) | réglages |
| `GET /payroll/hub/us/employers/{employerId}/deduction-plans` | réservée aux partenaires de retraite de Bob (paie des États-Unis) | réglages |
| `GET /payroll/hub/us/employers/{employerId}/employees` | réservée aux partenaires de retraite de Bob (paie des États-Unis) | réglages |
| `GET /payroll/hub/us/employers/{employerId}/employees/deductions` | réservée aux partenaires de retraite de Bob (paie des États-Unis) | réglages |
| `GET /payroll/hub/us/employers/{employerId}/pay-codes` | réservée aux partenaires de retraite de Bob (paie des États-Unis) | réglages |
| `GET /payroll/hub/us/employers/{employerId}/pay-cycles` | réservée aux partenaires de retraite de Bob (paie des États-Unis) | réglages |
| `GET /payroll/hub/us/pay-codes` | réservée aux partenaires de retraite de Bob (paie des États-Unis) | réglages |
| `GET /payroll/hub/us/pay-cycles/{payCycleId}` | réservée aux partenaires de retraite de Bob (paie des États-Unis) | réglages |
| `GET /payroll/hub/us/pay-cycles/{payCycleId}/paychecks` | réservée aux partenaires de retraite de Bob (paie des États-Unis) | réglages |
| `PATCH /hiring/assessments/{assessmentRequestId}` | réservée aux partenaires de Bob (évaluations et vérifications d'antécédents), appelée en réponse à leurs propres demandes | réglages |
| `PATCH /hiring/background-checks/{backgroundCheckRequestId}` | réservée aux partenaires de Bob (évaluations et vérifications d'antécédents), appelée en réponse à leurs propres demandes | réglages |
| `PATCH /learning/lms-integrations/{provider-identifier}/training-content` | réservée aux fournisseurs de formation intégrés à Bob (alimentation de leur catalogue) | réglages |
| `PATCH /learning/lms-integrations/{provider-identifier}/training-content/archive` | réservée aux fournisseurs de formation intégrés à Bob (alimentation de leur catalogue) | réglages |
| `POST /docs/people/{id}/confidential/upload` | envoi multipart d'un fichier : non repris (le même document s'envoie par une adresse publique) | réglages |
| `POST /docs/people/{id}/folders/{folderId}/upload` | envoi multipart d'un fichier : non repris (le même document s'envoie par une adresse publique) | réglages |
| `POST /docs/people/{id}/shared/upload` | envoi multipart d'un fichier : non repris (le même document s'envoie par une adresse publique) | réglages |
| `POST /hiring/assessments/packages` | réservée aux partenaires de Bob (évaluations et vérifications d'antécédents), appelée en réponse à leurs propres demandes | réglages |
| `POST /hiring/assessments/packages/delete` | réservée aux partenaires de Bob (évaluations et vérifications d'antécédents), appelée en réponse à leurs propres demandes | réglages |
| `POST /hiring/background-checks/packages` | réservée aux partenaires de Bob (évaluations et vérifications d'antécédents), appelée en réponse à leurs propres demandes | réglages |
| `POST /hiring/background-checks/packages/delete` | réservée aux partenaires de Bob (évaluations et vérifications d'antécédents), appelée en réponse à leurs propres demandes | réglages |
| `POST /learning/lms-integrations` | réservée aux fournisseurs de formation intégrés à Bob (alimentation de leur catalogue) | réglages |
| `POST /learning/lms-integrations/{provider-identifier}/training-content` | réservée aux fournisseurs de formation intégrés à Bob (alimentation de leur catalogue) | réglages |
| `POST /learning/lms-integrations/{provider-identifier}/xapi/statements` | réservée aux fournisseurs de formation intégrés à Bob (alimentation de leur catalogue) | réglages |
| `POST /payroll/hub/us/employers/{employerId}/employees/{employeeId}/deductions` | réservée aux partenaires de retraite de Bob (paie des États-Unis) | réglages |
| `PUT /payroll/hub/us/employers/{employerId}/employees/{employeeId}/deductions/{deductionId}` | réservée aux partenaires de retraite de Bob (paie des États-Unis) | réglages |

## Écarts depuis la génération précédente

Version `0.1.1` (spécification `1.0.0`) : ajouts ou modifications compatibles.
* Modifiées : `actual_payment_search`, `application_form_answer_search`, `application_search`, `attendance_clock_in`, `attendance_clock_out`, `attendance_daily_breakdown_search`, `attendance_entry_search`, `attendance_summary_search`, `calendar_event_search`, `candidate_education_search`, `candidate_experience_search`, `candidate_language_search`, `candidate_membership_search`, `candidate_qualification_search`, `candidate_search`, `candidate_skill_search`, `candidate_volunteering_search`, `custom_table_entry_update`, `employee_calendar_search`, `employee_search`, `employer_metadata_search`, `employer_search`, `evaluation_search`, `goal_create`, `goal_cycle_search`, `goal_search`, `goal_type_search`, `goal_update`, `interview_search`, `job_opening_search`, `job_profile_search`, `key_result_create`, `key_result_search`, `key_result_update`, `offer_search`, `position_budget_create`, `position_budget_search`, `position_budget_update`, `position_create`, `position_opening_create`, `position_opening_search`, `position_opening_update`, `position_update`, `project_client_search`, `project_create`, `project_search`, `project_task_create`, `project_task_search`, `project_task_update`, `project_update`, `scorecard_template_search`, `skill_search`, `work_location_metadata_search`, `work_location_search`

## Points à relire

- [x] `auth` : moyens basic : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai named_list_list ; « qui suis-je » absent
- [x] `cases` : aucun moyen rejouable par les cas enregistrés (bearer, clé, OAuth, session) : cas à écrire à la main ; report_download : entrées du cas fixées par les réglages (report_id) ; textes d'exemple remplacés par des textes fictifs ([cases.replace]) : 11
- [x] `effects` : POST /attendance/daily-breakdown/search : effet read imposé par les réglages ; POST /attendance/entries/search : effet read imposé par les réglages ; POST /attendance/project-clients/search : effet read imposé par les réglages ; POST /attendance/project-tasks/search : effet read imposé par les réglages ; POST /attendance/projects/search : effet read imposé par les réglages ; POST /attendance/summaries/search : effet read imposé par les réglages ; POST /employers/metadata/search : effet read imposé par les réglages ; POST /employers/search : effet read imposé par les réglages ; POST /employers/work-locations/metadata/search : effet read imposé par les réglages ; POST /employers/{employerId}/work-locations/search : effet read imposé par les réglages ; POST /goals/goal-cycles/search : effet read imposé par les réglages ; POST /goals/goal-types/search : effet read imposé par les réglages ; POST /goals/goals/key-results/search : effet read imposé par les réglages ; POST /goals/goals/search : effet read imposé par les réglages ; POST /hiring/application-form-answers/search : effet read imposé par les réglages ; POST /hiring/applications/search : effet read imposé par les réglages ; POST /hiring/candidate-educations/search : effet read imposé par les réglages ; POST /hiring/candidate-experiences/search : effet read imposé par les réglages ; POST /hiring/candidate-languages/search : effet read imposé par les réglages ; POST /hiring/candidate-professional-associations-memberships/search : effet read imposé par les réglages ; POST /hiring/candidate-qualifications-licenses/search : effet read imposé par les réglages ; POST /hiring/candidate-skills/search : effet read imposé par les réglages ; POST /hiring/candidate-volunteer-experiences/search : effet read imposé par les réglages ; POST /hiring/candidates/search : effet read imposé par les réglages ; POST /hiring/evaluation-scorecard-templates/search : effet read imposé par les réglages ; POST /hiring/evaluations/search : effet read imposé par les réglages ; POST /hiring/interviews/search : effet read imposé par les réglages ; POST /hiring/job-ads/search : effet read imposé par les réglages ; POST /hiring/job-openings/search : effet read imposé par les réglages ; POST /hiring/offers/search : effet read imposé par les réglages ; POST /job-catalog/job-profiles/search : effet read imposé par les réglages ; POST /objects/position/search : effet read imposé par les réglages ; POST /people/actual-payments/search : effet read imposé par les réglages ; POST /people/search : effet read imposé par les réglages ; POST /people/{identifier} : effet read imposé par les réglages ; POST /positions/position-budget/search : effet read imposé par les réglages ; POST /positions/position-openings/search : effet read imposé par les réglages ; POST /skills/search : effet read imposé par les réglages ; POST /timeoff/calendars/employees/search : effet read imposé par les réglages ; POST /timeoff/calendars/events/search : effet read imposé par les réglages
- [x] `i18n` : clés lyxal_i18n connect.hibob.name, connect.hibob.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : PUT /people/custom-tables/{employee_id}/{custom_table_id}/{entry_id} : corps à clés libres, taille sérialisée bornée (réglages [inputs] free_bodies) ; applicant_create.fields : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; application_form_answer_search.filters[].values[] : plusieurs types déclarés, types admis contrôlés (forme non contrôlée) ; application_search.filters[].values[] : plusieurs types déclarés, types admis contrôlés (forme non contrôlée) ; attendance_clock_in.clock_in_time : format date-time écarté (réglages [inputs] plain) ; attendance_clock_out.clock_out_time : format date-time écarté (réglages [inputs] plain) ; bank_account_create.iban : règle iban déduite du nom ; bank_account_update.iban : règle iban déduite du nom ; candidate_education_search.filters[].values[] : plusieurs types déclarés, types admis contrôlés (forme non contrôlée) ; candidate_experience_search.filters[].values[] : plusieurs types déclarés, types admis contrôlés (forme non contrôlée) ; candidate_language_search.filters[].values[] : plusieurs types déclarés, types admis contrôlés (forme non contrôlée) ; candidate_membership_search.filters[].values[] : plusieurs types déclarés, types admis contrôlés (forme non contrôlée) ; candidate_qualification_search.filters[].values[] : plusieurs types déclarés, types admis contrôlés (forme non contrôlée) ; candidate_search.filters[].values[] : plusieurs types déclarés, types admis contrôlés (forme non contrôlée) ; candidate_skill_search.filters[].values[] : plusieurs types déclarés, types admis contrôlés (forme non contrôlée) ; candidate_volunteering_search.filters[].values[] : plusieurs types déclarés, types admis contrôlés (forme non contrôlée) ; deduction_create.amount.currency : règle currency_code déduite du nom ; deduction_update.amount.currency : règle currency_code déduite du nom ; employer_metadata_search.fields : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; employment_create.actual_working_pattern : oneOf : forme la plus large (taille sérialisée bornée) ; employment_update.actual_working_pattern : oneOf : forme la plus large (taille sérialisée bornée) ; entitlement_create.amount.currency : règle currency_code déduite du nom ; entitlement_update.amount.currency : règle currency_code déduite du nom ; equity_grant_create.exercise_price.currency : règle currency_code déduite du nom ; equity_grant_create.grant_amount.currency : règle currency_code déduite du nom ; equity_grant_update.exercise_price.currency : règle currency_code déduite du nom ; equity_grant_update.grant_amount.currency : règle currency_code déduite du nom ; evaluation_search.filters[].values[] : plusieurs types déclarés, types admis contrôlés (forme non contrôlée) ; goal_create.items[].fields : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; goal_update.items[].fields : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; interview_search.filters[].values[] : plusieurs types déclarés, types admis contrôlés (forme non contrôlée) ; job_ad_search.filters[].values[] : plusieurs types déclarés, types admis contrôlés (forme non contrôlée) ; job_opening_search.filters[].values[] : plusieurs types déclarés, types admis contrôlés (forme non contrôlée) ; key_result_create.items[].fields : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; key_result_progress_update.key_results[].currentValue : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; key_result_update.items[].fields : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; offer_search.filters[].values[] : plusieurs types déclarés, types admis contrôlés (forme non contrôlée) ; position_budget_create.items[].fields : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; position_budget_update.items[].fields : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; position_create.items[].fields : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; position_opening_create.items[].fields : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; position_opening_update.items[].fields : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; position_update.items[].fields : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; project_create.items[].fields : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; project_task_create.items[].fields : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; project_task_update.items[].fields : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; project_update.items[].fields : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; salary_create.base.currency : règle currency_code déduite du nom ; scorecard_template_search.filters[].values[] : plusieurs types déclarés, types admis contrôlés (forme non contrôlée) ; training_create.cost.currency : règle currency_code déduite du nom ; variable_payment_create.amount.currency : règle currency_code déduite du nom ; variable_payment_update.amount.currency : règle currency_code déduite du nom ; work_location_metadata_search.fields : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects)
- [x] `license` : licence de la spécification : aucune : non recopiée dans le dépôt (empreinte dans coverage.md, pages lues le 2026-12-30), lue pour les noms, chemins et schémas
- [x] `output` : 47 succès dont la description ne dit pas le contenu, rendus tels quels sauf une page HTML (output.format any) : attendance_entry_update, bank_account_create, bank_account_delete, bank_account_update, custom_table_entry_create, custom_table_entry_delete, custom_table_entry_update, document_confidential_delete, document_folder_document_delete, document_shared_delete, employee_access_revoke, employee_avatar_by_email_get, employee_avatar_get, employee_avatar_set, employee_email_update, employee_field_delete, employee_field_update, employee_invite, employee_start_date_set, employee_terminate, employee_update, employment_create, employment_delete, employment_update, equity_grant_create, equity_grant_delete, equity_grant_update, named_list_item_delete, named_list_item_update, position_budget_update, position_cancel, position_cancellation_schedule, position_opening_update, position_update, project_task_update, project_update, salary_create, salary_delete, time_off_balance_adjust, time_off_reason_code_add, time_off_request_create, time_off_request_delete, training_create, training_delete, work_create, work_delete, work_update ; bank_account_list : réponse entière (restricted_columns à côté de values) ; employment_list : réponse entière (restricted_columns à côté de values) ; equity_grant_list : réponse entière (restricted_columns à côté de values) ; lifecycle_list : réponse entière (restricted_columns à côté de values) ; salary_list : réponse entière (restricted_columns à côté de values) ; time_off_policy_get : réponse entière (allowance, approvalRequired, bookingWorkDaysOnly, description, maxBalance, minBalance… à côté de yosIncrease) ; training_list : réponse entière (restricted_columns à côté de values) ; variable_payment_list : réponse entière (restricted_columns à côté de values) ; work_list : réponse entière (restricted_columns à côté de values)
- [x] `pagination` : custom_table_metadata_list : liste sans pagination reconnue (none) ; employee_profile_list : liste sans pagination reconnue (none) ; employee_search : liste sans pagination reconnue (none) ; employee_table_metadata_list : liste sans pagination reconnue (none) ; employer_metadata_search : liste sans pagination reconnue (none) ; goal_cycle_metadata_list : liste sans pagination reconnue (none) ; goal_metadata_list : liste sans pagination reconnue (none) ; goal_type_metadata_list : liste sans pagination reconnue (none) ; job_family_group_metadata_list : liste sans pagination reconnue (none) ; job_family_metadata_list : liste sans pagination reconnue (none) ; job_profile_metadata_list : liste sans pagination reconnue (none) ; job_role_metadata_list : liste sans pagination reconnue (none) ; key_result_metadata_list : liste sans pagination reconnue (none) ; key_result_search : liste sans pagination reconnue (none) ; onboarding_wizard_list : liste sans pagination reconnue (none) ; payroll_history_list : liste sans pagination reconnue (none) ; project_client_metadata_list : liste sans pagination reconnue (none) ; project_metadata_list : liste sans pagination reconnue (none) ; project_task_metadata_list : liste sans pagination reconnue (none) ; report_list : liste sans pagination reconnue (none) ; skill_proficiency_level_list : liste sans pagination reconnue (none) ; task_list : liste sans pagination reconnue (none) ; time_off_absence_list : liste sans pagination reconnue (none) ; time_off_policy_name_list : liste sans pagination reconnue (none) ; time_off_policy_type_list : liste sans pagination reconnue (none) ; time_off_reason_code_list : liste sans pagination reconnue (none) ; time_off_request_change_list : liste sans pagination reconnue (none) ; time_off_today_list : liste sans pagination reconnue (none) ; work_location_metadata_search : liste sans pagination reconnue (none)
- [x] `polling` : déclencheurs polling proposés (opération de liste à réponse propre { items, cursor }, CONNECTORS.md §15) : time_off_request_change_list (since)
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 1} (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs secrets retirés des réponses (output.redact) : downloadLink (1)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : attendance_entry_delete, bank_account_create, bank_account_delete, bank_account_update, custom_table_entry_create, custom_table_entry_delete, custom_table_entry_update, deduction_create, deduction_delete, deduction_update, dependent_delete, document_confidential_delete, document_folder_document_delete, document_shared_delete, employee_access_revoke, employee_create, employee_email_update, employee_field_delete, employee_invite, employee_terminate, employee_update, employment_create, employment_delete, employment_update, entitlement_delete, equity_grant_create, equity_grant_delete, equity_grant_update, goal_delete, key_result_delete, named_list_item_delete, position_budget_create, position_budget_update, position_cancel, position_cancellation_schedule, position_opening_delete, right_to_work_create, right_to_work_delete, right_to_work_update, salary_create, salary_delete, time_off_balance_adjust, time_off_request_delete, training_delete, variable_payment_create, variable_payment_delete, variable_payment_update, work_delete
