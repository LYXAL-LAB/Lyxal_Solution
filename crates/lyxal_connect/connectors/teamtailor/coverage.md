# Couverture du connecteur `teamtailor`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Teamtailor, version `20240904` (OpenAPI 3.0.3)
* Empreinte de la spécification : `sha256:3d832038d1eb546afaaffe9c486422acff5092ebc738141ba9fdaed83992d9b6`
* Source : https://docs.teamtailor.com/ (collection Postman publique, lue le 2026-12-30)
* Licence de la spécification : aucune : non recopiée dans le dépôt (empreinte dans coverage.md), lue pour les noms, chemins et attributs
* Version du connecteur : `0.1.0`
* Opérations : 195 générées, 2 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `candidates` | `activity_get` | `GET /activities/{id}` | read | — | json_pointer |
| `candidates` | `answer_create` | `POST /answers` | write | — | json_pointer |
| `candidates` | `answer_get` | `GET /answers/{id}` | read | — | json_pointer |
| `candidates` | `answer_list` | `GET /answers` | read | next_url | json_pointer |
| `candidates` | `candidate_create` | `POST /candidates` | write | — | json_pointer |
| `candidates` | `candidate_delete` | `DELETE /candidates/{id}` | write | — | json_pointer |
| `candidates` | `candidate_get` | `GET /candidates/{id}` | read | — | json_pointer |
| `candidates` | `candidate_list` | `GET /candidates` | read | next_url | json_pointer |
| `candidates` | `candidate_update` | `PATCH /candidates/{id}` | write | — | json_pointer |
| `candidates` | `job_application_create` | `POST /job-applications` | write | — | json_pointer |
| `candidates` | `job_application_delete` | `DELETE /job-applications/{id}` | write | — | json_pointer |
| `candidates` | `job_application_get` | `GET /job-applications/{id}` | read | — | json_pointer |
| `candidates` | `job_application_list` | `GET /job-applications` | read | next_url | json_pointer |
| `candidates` | `job_application_update` | `PATCH /job-applications/{id}` | write | — | json_pointer |
| `candidates` | `movement_get` | `GET /movements/{id}` | read | — | json_pointer |
| `candidates` | `movement_list` | `GET /movements` | read | next_url | json_pointer |
| `candidates` | `note_create` | `POST /notes` | write | — | json_pointer |
| `candidates` | `note_delete` | `DELETE /notes/{id}` | write | — | json_pointer |
| `candidates` | `note_get` | `GET /notes/{id}` | read | — | json_pointer |
| `candidates` | `note_list` | `GET /notes` | read | next_url | json_pointer |
| `candidates` | `note_update` | `PATCH /notes/{id}` | write | — | json_pointer |
| `candidates` | `nps_response_get` | `GET /nps-responses/{id}` | read | — | json_pointer |
| `candidates` | `nps_response_list` | `GET /nps-responses` | read | next_url | json_pointer |
| `candidates` | `partner_result_get` | `GET /partner-results/{id}` | read | — | json_pointer |
| `candidates` | `partner_result_list` | `GET /partner-results` | read | next_url | json_pointer |
| `candidates` | `referral_get` | `GET /referrals/{id}` | read | — | json_pointer |
| `candidates` | `referral_list` | `GET /referrals` | read | next_url | json_pointer |
| `candidates` | `reject_reason_create` | `POST /reject-reasons` | write | — | json_pointer |
| `candidates` | `reject_reason_delete` | `DELETE /reject-reasons/{id}` | write | — | json_pointer |
| `candidates` | `reject_reason_get` | `GET /reject-reasons/{id}` | read | — | json_pointer |
| `candidates` | `reject_reason_list` | `GET /reject-reasons` | read | next_url | json_pointer |
| `candidates` | `reject_reason_update` | `PATCH /reject-reasons/{id}` | write | — | json_pointer |
| `candidates` | `todo_create` | `POST /todos` | write | — | json_pointer |
| `candidates` | `todo_delete` | `DELETE /todos/{id}` | write | — | json_pointer |
| `candidates` | `todo_get` | `GET /todos/{id}` | read | — | json_pointer |
| `candidates` | `todo_list` | `GET /todos` | read | next_url | json_pointer |
| `candidates` | `todo_update` | `PATCH /todos/{id}` | write | — | json_pointer |
| `candidates` | `upload_create` | `POST /uploads` | write | — | json_pointer |
| `candidates` | `upload_list` | `GET /uploads` | read | next_url | json_pointer |
| `company` | `company_get` | `GET /company` | read | — | json_pointer |
| `company` | `company_update` | `PATCH /company` | write | — | json_pointer |
| `company` | `department_create` | `POST /departments` | write | — | json_pointer |
| `company` | `department_delete` | `DELETE /departments/{id}` | write | — | json_pointer |
| `company` | `department_get` | `GET /departments/{id}` | read | — | json_pointer |
| `company` | `department_list` | `GET /departments` | read | next_url | json_pointer |
| `company` | `department_update` | `PATCH /departments/{id}` | write | — | json_pointer |
| `company` | `division_get` | `GET /divisions/{id}` | read | — | json_pointer |
| `company` | `division_list` | `GET /divisions` | read | next_url | json_pointer |
| `company` | `location_create` | `POST /locations` | write | — | json_pointer |
| `company` | `location_delete` | `DELETE /locations/{id}` | write | — | json_pointer |
| `company` | `location_get` | `GET /locations/{id}` | read | — | json_pointer |
| `company` | `location_list` | `GET /locations` | read | next_url | json_pointer |
| `company` | `location_update` | `PATCH /locations/{id}` | write | — | json_pointer |
| `company` | `region_create` | `POST /regions` | write | — | json_pointer |
| `company` | `region_get` | `GET /regions/{id}` | read | — | json_pointer |
| `company` | `region_list` | `GET /regions` | read | next_url | json_pointer |
| `company` | `role_create` | `POST /roles` | write | — | json_pointer |
| `company` | `role_delete` | `DELETE /roles/{id}` | write | — | json_pointer |
| `company` | `role_get` | `GET /roles/{id}` | read | — | json_pointer |
| `company` | `role_list` | `GET /roles` | read | next_url | json_pointer |
| `company` | `team_create` | `POST /teams` | write | — | json_pointer |
| `company` | `team_delete` | `DELETE /teams/{id}` | write | — | json_pointer |
| `company` | `team_get` | `GET /teams/{id}` | read | — | json_pointer |
| `company` | `team_list` | `GET /teams` | read | next_url | json_pointer |
| `company` | `team_membership_create` | `POST /team-memberships` | write | — | json_pointer |
| `company` | `team_membership_delete` | `DELETE /team-memberships/{id}` | write | — | json_pointer |
| `company` | `team_membership_get` | `GET /team-memberships/{id}` | read | — | json_pointer |
| `company` | `team_membership_list` | `GET /team-memberships` | read | next_url | json_pointer |
| `company` | `team_update` | `PATCH /teams/{id}` | write | — | json_pointer |
| `company` | `user_create` | `POST /users` | write | — | json_pointer |
| `company` | `user_delete` | `DELETE /users/{id}` | write | — | json_pointer |
| `company` | `user_get` | `GET /users/{id}` | read | — | json_pointer |
| `company` | `user_list` | `GET /users` | read | next_url | json_pointer |
| `company` | `user_update` | `PATCH /users/{id}` | write | — | json_pointer |
| `custom_fields` | `custom_field_create` | `POST /custom-fields` | write | — | json_pointer |
| `custom_fields` | `custom_field_get` | `GET /custom-fields/{id}` | read | — | json_pointer |
| `custom_fields` | `custom_field_list` | `GET /custom-fields` | read | next_url | json_pointer |
| `custom_fields` | `custom_field_option_create` | `POST /custom-field-options` | write | — | json_pointer |
| `custom_fields` | `custom_field_option_delete` | `DELETE /custom-field-options/{id}` | write | — | json_pointer |
| `custom_fields` | `custom_field_option_list` | `GET /custom-field-options` | read | next_url | json_pointer |
| `custom_fields` | `custom_field_option_update` | `PATCH /custom-field-options/{id}` | write | — | json_pointer |
| `custom_fields` | `custom_field_select_create` | `POST /custom-field-selects` | write | — | json_pointer |
| `custom_fields` | `custom_field_select_update` | `PATCH /custom-field-selects/{id}` | write | — | json_pointer |
| `custom_fields` | `custom_field_update` | `PATCH /custom-fields/{id}` | write | — | json_pointer |
| `custom_fields` | `custom_field_value_create` | `POST /custom-field-values` | write | — | json_pointer |
| `custom_fields` | `custom_field_value_delete` | `DELETE /custom-field-values/{id}` | write | — | json_pointer |
| `custom_fields` | `custom_field_value_get` | `GET /custom-field-values/{id}` | read | — | json_pointer |
| `custom_fields` | `custom_field_value_list` | `GET /custom-field-values` | read | next_url | json_pointer |
| `custom_fields` | `custom_field_value_update` | `PATCH /custom-field-values/{id}` | write | — | json_pointer |
| `interviews` | `group_meeting_session_get` | `GET /group-meeting-sessions/{id}` | read | — | json_pointer |
| `interviews` | `group_meeting_session_list` | `GET /group-meeting-sessions` | read | next_url | json_pointer |
| `interviews` | `interview_get` | `GET /interviews/{id}` | read | — | json_pointer |
| `interviews` | `interview_kit_get` | `GET /interview-kits/{id}` | read | — | json_pointer |
| `interviews` | `interview_kit_list` | `GET /interview-kits` | read | next_url | json_pointer |
| `interviews` | `interview_list` | `GET /interviews` | read | next_url | json_pointer |
| `interviews` | `meeting_event_get` | `GET /meeting-events/{id}` | read | — | json_pointer |
| `interviews` | `meeting_event_list` | `GET /meeting-events` | read | next_url | json_pointer |
| `interviews` | `scorecard_pick_get` | `GET /scorecard-picks/{id}` | read | — | json_pointer |
| `interviews` | `scorecard_pick_list` | `GET /scorecard-picks` | read | next_url | json_pointer |
| `interviews` | `scorecard_score_get` | `GET /scorecard-scores/{id}` | read | — | json_pointer |
| `interviews` | `scorecard_score_list` | `GET /scorecard-scores` | read | next_url | json_pointer |
| `jobs` | `job_create` | `POST /jobs` | write | — | json_pointer |
| `jobs` | `job_get` | `GET /jobs/{id}` | read | — | json_pointer |
| `jobs` | `job_list` | `GET /jobs` | read | next_url | json_pointer |
| `jobs` | `job_template_create` | `POST /job-templates` | write | — | json_pointer |
| `jobs` | `job_template_delete` | `DELETE /job-templates/{id}` | write | — | json_pointer |
| `jobs` | `job_template_get` | `GET /job-templates/{id}` | read | — | json_pointer |
| `jobs` | `job_template_list` | `GET /job-templates` | read | next_url | json_pointer |
| `jobs` | `job_template_update` | `PATCH /job-templates/{id}` | write | — | json_pointer |
| `jobs` | `job_update` | `PATCH /jobs/{id}` | write | — | json_pointer |
| `jobs` | `picked_question_list` | `GET /picked-questions` | read | next_url | json_pointer |
| `jobs` | `question_list` | `GET /questions` | read | next_url | json_pointer |
| `jobs` | `scorecard_criterion_get` | `GET /scorecard-criteria/{id}` | read | — | json_pointer |
| `jobs` | `scorecard_criterion_list` | `GET /scorecard-criteria` | read | next_url | json_pointer |
| `jobs` | `stage_create` | `POST /stages` | write | — | json_pointer |
| `jobs` | `stage_get` | `GET /stages/{id}` | read | — | json_pointer |
| `jobs` | `stage_list` | `GET /stages` | read | next_url | json_pointer |
| `jobs` | `stage_type_get` | `GET /stage-types/{id}` | read | — | json_pointer |
| `jobs` | `stage_type_list` | `GET /stage-types` | read | next_url | json_pointer |
| `jobs` | `trigger_get` | `GET /triggers/{id}` | read | — | json_pointer |
| `jobs` | `trigger_list` | `GET /triggers` | read | next_url | json_pointer |
| `offers` | `job_offer_approval_flow_create` | `POST /job-offer-approval-flows` | write | — | json_pointer |
| `offers` | `job_offer_approval_flow_delete` | `DELETE /job-offer-approval-flows/{id}` | write | — | json_pointer |
| `offers` | `job_offer_approval_flow_get` | `GET /job-offer-approval-flows/{id}` | read | — | json_pointer |
| `offers` | `job_offer_approval_flow_list` | `GET /job-offer-approval-flows` | read | next_url | json_pointer |
| `offers` | `job_offer_approval_flow_update` | `PATCH /job-offer-approval-flows/{id}` | write | — | json_pointer |
| `offers` | `job_offer_get` | `GET /job-offers/{id}` | read | — | json_pointer |
| `offers` | `job_offer_list` | `GET /job-offers` | read | next_url | json_pointer |
| `offers` | `job_offer_template_create` | `POST /job-offer-templates` | write | — | json_pointer |
| `offers` | `job_offer_template_delete` | `DELETE /job-offer-templates/{id}` | write | — | json_pointer |
| `offers` | `job_offer_template_get` | `GET /job-offer-templates/{id}` | read | — | json_pointer |
| `offers` | `job_offer_template_list` | `GET /job-offer-templates` | read | next_url | json_pointer |
| `offers` | `job_offer_template_update` | `PATCH /job-offer-templates/{id}` | write | — | json_pointer |
| `onboarding` | `form_answer_get` | `GET /form-answers/{id}` | read | — | json_pointer |
| `onboarding` | `form_answer_list` | `GET /form-answers` | read | next_url | json_pointer |
| `onboarding` | `form_get` | `GET /forms/{id}` | read | — | json_pointer |
| `onboarding` | `form_list` | `GET /forms` | read | next_url | json_pointer |
| `onboarding` | `form_question_get` | `GET /form-questions/{id}` | read | — | json_pointer |
| `onboarding` | `form_question_list` | `GET /form-questions` | read | next_url | json_pointer |
| `onboarding` | `onboarding_get` | `GET /onboardings/{id}` | read | — | json_pointer |
| `onboarding` | `onboarding_list` | `GET /onboardings` | read | next_url | json_pointer |
| `onboarding` | `onboarding_template_create` | `POST /onboarding-templates` | write | — | json_pointer |
| `onboarding` | `onboarding_template_delete` | `DELETE /onboarding-templates/{id}` | write | — | json_pointer |
| `onboarding` | `onboarding_template_get` | `GET /onboarding-templates/{id}` | read | — | json_pointer |
| `onboarding` | `onboarding_template_list` | `GET /onboarding-templates` | read | next_url | json_pointer |
| `onboarding` | `onboarding_template_update` | `PATCH /onboarding-templates/{id}` | write | — | json_pointer |
| `requisitions` | `job_approval_flow_create` | `POST /job-approval-flows` | write | — | json_pointer |
| `requisitions` | `job_approval_flow_delete` | `DELETE /job-approval-flows/{id}` | write | — | json_pointer |
| `requisitions` | `job_approval_flow_get` | `GET /job-approval-flows/{id}` | read | — | json_pointer |
| `requisitions` | `job_approval_flow_list` | `GET /job-approval-flows` | read | next_url | json_pointer |
| `requisitions` | `job_approval_flow_update` | `PATCH /job-approval-flows/{id}` | write | — | json_pointer |
| `requisitions` | `requisition_create` | `POST /requisitions` | write | — | json_pointer |
| `requisitions` | `requisition_flow_create` | `POST /requisition-flows` | write | — | json_pointer |
| `requisitions` | `requisition_flow_delete` | `DELETE /requisition-flows/{id}` | write | — | json_pointer |
| `requisitions` | `requisition_flow_get` | `GET /requisition-flows/{id}` | read | — | json_pointer |
| `requisitions` | `requisition_flow_list` | `GET /requisition-flows` | read | next_url | json_pointer |
| `requisitions` | `requisition_flow_update` | `PATCH /requisition-flows/{id}` | write | — | json_pointer |
| `requisitions` | `requisition_get` | `GET /requisitions/{id}` | read | — | json_pointer |
| `requisitions` | `requisition_list` | `GET /requisitions` | read | next_url | json_pointer |
| `requisitions` | `requisition_step_verdict_get` | `GET /requisition-step-verdicts/{id}` | read | — | json_pointer |
| `requisitions` | `requisition_step_verdict_update` | `PATCH /requisition-step-verdicts/{id}` | write | — | json_pointer |
| `requisitions` | `requisition_update` | `PATCH /requisitions/{id}` | write | — | json_pointer |
| `settings` | `audit_event_get` | `GET /audit-events/{id}` | read | — | json_pointer |
| `settings` | `audit_event_list` | `GET /audit-events` | read | next_url | json_pointer |
| `settings` | `automatic_deletion_setting_create` | `POST /automatic-deletion-settings` | write | — | json_pointer |
| `settings` | `automatic_deletion_setting_delete` | `DELETE /automatic-deletion-settings/{id}` | write | — | json_pointer |
| `settings` | `automatic_deletion_setting_get` | `GET /automatic-deletion-settings/{id}` | read | — | json_pointer |
| `settings` | `automatic_deletion_setting_list` | `GET /automatic-deletion-settings` | read | next_url | json_pointer |
| `settings` | `automatic_deletion_setting_update` | `PATCH /automatic-deletion-settings/{id}` | write | — | json_pointer |
| `settings` | `copilot_setting_list` | `GET /copilot-settings` | read | next_url | json_pointer |
| `settings` | `copilot_setting_update` | `PATCH /copilot-settings/{id}` | write | — | json_pointer |
| `settings` | `data_privacy_setting_create` | `POST /data-privacy-settings` | write | — | json_pointer |
| `settings` | `data_privacy_setting_delete` | `DELETE /data-privacy-settings/{id}` | write | — | json_pointer |
| `settings` | `data_privacy_setting_get` | `GET /data-privacy-settings/{id}` | read | — | json_pointer |
| `settings` | `data_privacy_setting_list` | `GET /data-privacy-settings` | read | next_url | json_pointer |
| `settings` | `data_privacy_setting_update` | `PATCH /data-privacy-settings/{id}` | write | — | json_pointer |
| `settings` | `data_request_create` | `POST /data-requests` | write | — | json_pointer |
| `settings` | `data_request_get` | `GET /data-requests/{id}` | read | — | json_pointer |
| `settings` | `data_request_list` | `GET /data-requests` | read | next_url | json_pointer |
| `settings` | `data_request_setting_get` | `GET /data-request-setting` | read | — | json_pointer |
| `settings` | `data_request_setting_update` | `PATCH /data-request-setting` | write | — | json_pointer |
| `settings` | `data_request_update` | `PATCH /data-requests/{id}` | write | — | json_pointer |
| `settings` | `feature_get` | `GET /features/{id}` | read | — | json_pointer |
| `settings` | `feature_list` | `GET /features` | read | next_url | json_pointer |
| `settings` | `feature_update` | `PATCH /features/{id}` | write | — | json_pointer |
| `settings` | `message_template_create` | `POST /message-templates` | write | — | json_pointer |
| `settings` | `message_template_delete` | `DELETE /message-templates/{id}` | write | — | json_pointer |
| `settings` | `message_template_get` | `GET /message-templates/{id}` | read | — | json_pointer |
| `settings` | `message_template_list` | `GET /message-templates` | read | next_url | json_pointer |
| `settings` | `message_template_update` | `PATCH /message-templates/{id}` | write | — | json_pointer |
| `settings` | `notification_setting_get` | `GET /notification-settings/{id}` | read | — | json_pointer |
| `settings` | `notification_setting_list` | `GET /notification-settings` | read | next_url | json_pointer |
| `settings` | `notification_setting_update` | `PATCH /notification-settings/{id}` | write | — | json_pointer |
| `settings` | `privacy_policy_get` | `GET /privacy-policy` | read | — | json_pointer |
| `settings` | `privacy_policy_update` | `PATCH /privacy-policy` | write | — | json_pointer |

Écrites à la main et gardées : `company_whoami`, `job_application_changes`.

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `GET /answers/{id}/authenticated-video-url` | rend une adresse de vidéo signée | réglages |
| `POST /files` | envoi multipart d'un fichier de passage, sans autre usage dans l'API déclarée | réglages |

## Écarts depuis la génération précédente

Version `0.1.1` (spécification `20240904`) : ajouts ou modifications compatibles.
* Modifiées : `answer_create`, `candidate_list`, `job_approval_flow_create`, `job_approval_flow_update`, `job_offer_approval_flow_create`, `job_offer_approval_flow_update`, `job_offer_template_create`, `job_offer_template_update`, `job_template_create`, `job_template_update`, `message_template_create`, `message_template_update`, `onboarding_template_create`, `onboarding_template_update`, `referral_list`, `requisition_create`, `requisition_flow_create`, `requisition_flow_update`, `requisition_update`

## Points à relire

- [x] `auth` : moyens bearer : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai company_whoami ; « qui suis-je » company_whoami
- [x] `i18n` : clés lyxal_i18n connect.teamtailor.name, connect.teamtailor.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : job_approval_flow_create.currency : règle currency_code déduite du nom ; job_approval_flow_update.currency : règle currency_code déduite du nom ; job_create.currency : règle currency_code déduite du nom ; job_offer_approval_flow_create.currency : règle currency_code déduite du nom ; job_offer_approval_flow_update.currency : règle currency_code déduite du nom ; job_offer_template_create.currency : règle currency_code déduite du nom ; job_offer_template_update.currency : règle currency_code déduite du nom ; job_template_create.currency : règle currency_code déduite du nom ; job_template_create.stages[].triggers[].data : objet de plus de 4 niveaux, taille sérialisée bornée ; job_template_update.currency : règle currency_code déduite du nom ; job_template_update.stages[].triggers[].data : objet de plus de 4 niveaux, taille sérialisée bornée ; job_update.currency : règle currency_code déduite du nom ; onboarding_template_create.items[].questions[].schema : objet de plus de 4 niveaux, taille sérialisée bornée ; onboarding_template_update.items[].questions[].schema : objet de plus de 4 niveaux, taille sérialisée bornée ; requisition_create.currency : règle currency_code déduite du nom ; requisition_flow_create.currency : règle currency_code déduite du nom ; requisition_flow_update.currency : règle currency_code déduite du nom ; requisition_update.currency : règle currency_code déduite du nom
- [x] `license` : licence de la spécification : aucune : non recopiée dans le dépôt (empreinte dans coverage.md), lue pour les noms, chemins et attributs
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 5} (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs secrets retirés des réponses (output.redact) : /**/attributes/data (2), authenticated-video-url (2), careersite-job-apply-iframe-url (4), careersite-job-apply-url (4), download-url (4), mailbox (4), original-resume (4), resume (4), url (16), video-token (1)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : automatic_deletion_setting_create, automatic_deletion_setting_delete, automatic_deletion_setting_update, candidate_create, candidate_delete, custom_field_option_delete, custom_field_value_delete, data_privacy_setting_create, data_privacy_setting_delete, data_privacy_setting_update, data_request_create, data_request_setting_update, data_request_update, department_delete, feature_update, job_application_create, job_application_delete, job_approval_flow_delete, job_create, job_offer_approval_flow_delete, job_offer_template_delete, job_template_delete, job_update, location_delete, message_template_create, message_template_delete, message_template_update, note_delete, onboarding_template_create, onboarding_template_delete, onboarding_template_update, privacy_policy_update, reject_reason_delete, requisition_flow_delete, requisition_step_verdict_update, role_delete, team_delete, team_membership_delete, todo_delete, user_create, user_delete, user_update
