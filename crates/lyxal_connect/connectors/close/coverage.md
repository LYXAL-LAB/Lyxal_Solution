# Couverture du connecteur `close`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : API Endpoints, version `1.0.0` (OpenAPI 3.1.0)
* Empreinte de la spécification : `sha256:af96b03a640dbb991c85f91b953c613b719e12084f24046ee1a4186938705af9`
* Source : non notée
* Licence de la spécification : aucune licence déclarée par la description : non recopiée dans le dépôt (sha256 af96b03a640dbb991c85f91b953c613b719e12084f24046ee1a4186938705af9, relevée en décembre 2026), lue pour les noms, chemins et schémas
* Version du connecteur : `0.1.0`
* Opérations : 248 générées, 60 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `activities` | `activity_created_get` | `GET /activity/created/{id}/` | read | — | json_pointer |
| `activities` | `activity_created_list` | `GET /activity/created/` | read | offset_limit | json_pointer |
| `activities` | `activity_custom_delete` | `DELETE /activity/custom/{id}/` | write | — | json_pointer |
| `activities` | `activity_custom_get` | `GET /activity/custom/{id}/` | read | — | json_pointer |
| `activities` | `activity_custom_list` | `GET /activity/custom/` | read | offset_limit | json_pointer |
| `activities` | `activity_form_submission_delete` | `DELETE /activity/form_submission/{id}/` | write | — | json_pointer |
| `activities` | `activity_form_submission_get` | `GET /activity/form_submission/{id}/` | read | — | json_pointer |
| `activities` | `activity_form_submission_list` | `GET /activity/form_submission/` | read | offset_limit | json_pointer |
| `activities` | `activity_import_update_delete` | `DELETE /activity/import_update/{id}/` | write | — | json_pointer |
| `activities` | `activity_import_update_get` | `GET /activity/import_update/{id}/` | read | — | json_pointer |
| `activities` | `activity_import_update_list` | `GET /activity/import_update/` | read | offset_limit | json_pointer |
| `activities` | `activity_lead_merge_get` | `GET /activity/lead_merge/{id}/` | read | — | json_pointer |
| `activities` | `activity_lead_merge_list` | `GET /activity/lead_merge/` | read | offset_limit | json_pointer |
| `activities` | `activity_list` | `GET /activity/` | read | offset_limit | json_pointer |
| `activities` | `activity_status_change_lead_delete` | `DELETE /activity/status_change/lead/{id}/` | write | — | json_pointer |
| `activities` | `activity_status_change_lead_get` | `GET /activity/status_change/lead/{id}/` | read | — | json_pointer |
| `activities` | `activity_status_change_lead_list` | `GET /activity/status_change/lead/` | read | offset_limit | json_pointer |
| `activities` | `activity_status_change_opportunity_delete` | `DELETE /activity/status_change/opportunity/{id}/` | write | — | json_pointer |
| `activities` | `activity_status_change_opportunity_get` | `GET /activity/status_change/opportunity/{id}/` | read | — | json_pointer |
| `activities` | `activity_status_change_opportunity_list` | `GET /activity/status_change/opportunity/` | read | offset_limit | json_pointer |
| `activities` | `activity_task_completed_delete` | `DELETE /activity/task_completed/{id}/` | write | — | json_pointer |
| `activities` | `activity_task_completed_get` | `GET /activity/task_completed/{id}/` | read | — | json_pointer |
| `activities` | `activity_task_completed_list` | `GET /activity/task_completed/` | read | offset_limit | json_pointer |
| `activities` | `custom_activity_delete` | `DELETE /custom_activity/{id}/` | write | — | json_pointer |
| `activities` | `custom_activity_get` | `GET /custom_activity/{id}/` | read | — | json_pointer |
| `activities` | `custom_activity_list` | `GET /custom_activity/` | read | — | json_pointer |
| `bulk_actions` | `bulk_action_delete_get` | `GET /bulk_action/delete/{id}/` | read | — | json_pointer |
| `bulk_actions` | `bulk_action_delete_list` | `GET /bulk_action/delete/` | read | offset_limit | json_pointer |
| `bulk_actions` | `bulk_action_edit_get` | `GET /bulk_action/edit/{id}/` | read | — | json_pointer |
| `bulk_actions` | `bulk_action_edit_list` | `GET /bulk_action/edit/` | read | offset_limit | json_pointer |
| `bulk_actions` | `bulk_action_email_get` | `GET /bulk_action/email/{id}/` | read | — | json_pointer |
| `bulk_actions` | `bulk_action_email_list` | `GET /bulk_action/email/` | read | offset_limit | json_pointer |
| `bulk_actions` | `bulk_action_sequence_subscription_get` | `GET /bulk_action/sequence_subscription/{id}/` | read | — | json_pointer |
| `bulk_actions` | `bulk_action_sequence_subscription_list` | `GET /bulk_action/sequence_subscription/` | read | offset_limit | json_pointer |
| `calls` | `activity_call_create` | `POST /activity/call/` | write | — | json_pointer |
| `calls` | `activity_call_delete` | `DELETE /activity/call/{id}/` | write | — | json_pointer |
| `calls` | `activity_call_get` | `GET /activity/call/{id}/` | read | — | json_pointer |
| `calls` | `activity_call_list` | `GET /activity/call/` | read | offset_limit | json_pointer |
| `calls` | `activity_call_update` | `PUT /activity/call/{id}/` | write | — | json_pointer |
| `calls` | `dialer_get` | `GET /dialer/{id}/` | read | — | json_pointer |
| `calls` | `dialer_list` | `GET /dialer/` | read | offset_limit | json_pointer |
| `comments` | `comment_create` | `POST /comment/` | write | — | json_pointer |
| `comments` | `comment_delete` | `DELETE /comment/{id}/` | write | — | json_pointer |
| `comments` | `comment_get` | `GET /comment/{id}/` | read | — | json_pointer |
| `comments` | `comment_list` | `GET /comment/` | read | — | json_pointer |
| `comments` | `comment_thread_get` | `GET /comment_thread/{id}/` | read | — | json_pointer |
| `comments` | `comment_thread_list` | `GET /comment_thread/` | read | offset_limit | json_pointer |
| `comments` | `comment_update` | `PUT /comment/{id}/` | write | — | json_pointer |
| `contacts` | `contact_delete` | `DELETE /contact/{id}/` | write | — | json_pointer |
| `contacts` | `contact_get` | `GET /contact/{id}/` | read | — | json_pointer |
| `contacts` | `contact_list` | `GET /contact/` | read | offset_limit | json_pointer |
| `custom_fields` | `custom_field_activity_delete` | `DELETE /custom_field/activity/{id}/` | write | — | json_pointer |
| `custom_fields` | `custom_field_activity_get` | `GET /custom_field/activity/{id}/` | read | — | json_pointer |
| `custom_fields` | `custom_field_activity_list` | `GET /custom_field/activity/` | read | offset_limit | json_pointer |
| `custom_fields` | `custom_field_contact_delete` | `DELETE /custom_field/contact/{id}/` | write | — | json_pointer |
| `custom_fields` | `custom_field_contact_get` | `GET /custom_field/contact/{id}/` | read | — | json_pointer |
| `custom_fields` | `custom_field_contact_list` | `GET /custom_field/contact/` | read | offset_limit | json_pointer |
| `custom_fields` | `custom_field_custom_object_type_delete` | `DELETE /custom_field/custom_object_type/{id}/` | write | — | json_pointer |
| `custom_fields` | `custom_field_custom_object_type_get` | `GET /custom_field/custom_object_type/{id}/` | read | — | json_pointer |
| `custom_fields` | `custom_field_custom_object_type_list` | `GET /custom_field/custom_object_type/` | read | — | json_pointer |
| `custom_fields` | `custom_field_lead_delete` | `DELETE /custom_field/lead/{id}/` | write | — | json_pointer |
| `custom_fields` | `custom_field_lead_get` | `GET /custom_field/lead/{id}/` | read | — | json_pointer |
| `custom_fields` | `custom_field_lead_list` | `GET /custom_field/lead/` | read | offset_limit | json_pointer |
| `custom_fields` | `custom_field_opportunity_delete` | `DELETE /custom_field/opportunity/{id}/` | write | — | json_pointer |
| `custom_fields` | `custom_field_opportunity_get` | `GET /custom_field/opportunity/{id}/` | read | — | json_pointer |
| `custom_fields` | `custom_field_opportunity_list` | `GET /custom_field/opportunity/` | read | offset_limit | json_pointer |
| `custom_fields` | `custom_field_schema_get` | `GET /custom_field_schema/{object_type}/` | read | — | json_pointer |
| `custom_fields` | `custom_field_shared_association_delete` | `DELETE /custom_field/shared/{scf_id}/association/{object_type}/` | write | — | json_pointer |
| `custom_fields` | `custom_field_shared_association_get` | `GET /custom_field/shared/{scf_id}/association/{object_type}/` | read | — | json_pointer |
| `custom_fields` | `custom_field_shared_delete` | `DELETE /custom_field/shared/{id}/` | write | — | json_pointer |
| `custom_fields` | `custom_field_shared_get` | `GET /custom_field/shared/{id}/` | read | — | json_pointer |
| `custom_fields` | `custom_field_shared_list` | `GET /custom_field/shared/` | read | — | json_pointer |
| `custom_fields` | `field_enrich` | `POST /enrich_field/` | write | — | json_pointer |
| `custom_objects` | `custom_object_delete` | `DELETE /custom_object/{id}/` | write | — | json_pointer |
| `custom_objects` | `custom_object_get` | `GET /custom_object/{id}/` | read | — | json_pointer |
| `custom_objects` | `custom_object_list` | `GET /custom_object/` | read | — | json_pointer |
| `custom_objects` | `custom_object_type_delete` | `DELETE /custom_object_type/{id}/` | write | — | json_pointer |
| `custom_objects` | `custom_object_type_get` | `GET /custom_object_type/{id}/` | read | — | json_pointer |
| `custom_objects` | `custom_object_type_list` | `GET /custom_object_type/` | read | — | json_pointer |
| `emails` | `activity_email_create` | `POST /activity/email/` | write | — | json_pointer |
| `emails` | `activity_email_delete` | `DELETE /activity/email/{id}/` | write | — | json_pointer |
| `emails` | `activity_email_get` | `GET /activity/email/{id}/` | read | — | json_pointer |
| `emails` | `activity_email_list` | `GET /activity/email/` | read | offset_limit | json_pointer |
| `emails` | `activity_email_update` | `PUT /activity/email/{id}/` | write | — | json_pointer |
| `emails` | `activity_emailthread_delete` | `DELETE /activity/emailthread/{id}/` | write | — | json_pointer |
| `emails` | `activity_emailthread_get` | `GET /activity/emailthread/{id}/` | read | — | json_pointer |
| `emails` | `activity_emailthread_list` | `GET /activity/emailthread/` | read | offset_limit | json_pointer |
| `emails` | `email_template_delete` | `DELETE /email_template/{id}/` | write | — | json_pointer |
| `emails` | `email_template_get` | `GET /email_template/{id}/` | read | — | json_pointer |
| `emails` | `email_template_list` | `GET /email_template/` | read | offset_limit | json_pointer |
| `emails` | `email_template_render` | `GET /email_template/{id}/render/` | read | — | json_pointer |
| `emails` | `send_as_delete` | `DELETE /send_as/{id}/` | write | — | json_pointer |
| `emails` | `send_as_get` | `GET /send_as/{id}/` | read | — | json_pointer |
| `emails` | `send_as_list` | `GET /send_as/` | read | — | json_pointer |
| `emails` | `send_as_user_delete` | `DELETE /send_as/` | write | — | json_pointer |
| `emails` | `unsubscribe_email_create` | `POST /unsubscribe/email/` | write | — | json_pointer |
| `emails` | `unsubscribe_email_delete` | `DELETE /unsubscribe/email/{email_address}/` | write | — | json_pointer |
| `emails` | `unsubscribe_email_list` | `GET /unsubscribe/email/` | read | — | json_pointer |
| `events` | `event_get` | `GET /event/{id}/` | read | — | json_pointer |
| `events` | `event_list` | `GET /event/` | read | cursor_param | json_pointer |
| `leads` | `lead_delete` | `DELETE /lead/{id}/` | write | — | json_pointer |
| `leads` | `lead_file_list` | `GET /lead/{id}/files/` | read | offset_limit | json_pointer |
| `leads` | `lead_get` | `GET /lead/{id}/` | read | — | json_pointer |
| `leads` | `lead_list` | `GET /lead/` | read | offset_limit | json_pointer |
| `leads` | `lead_merge` | `POST /lead/merge/` | write | — | json_pointer |
| `meetings` | `activity_meeting_delete` | `DELETE /activity/meeting/{id}/` | write | — | json_pointer |
| `meetings` | `activity_meeting_get` | `GET /activity/meeting/{id}/` | read | — | json_pointer |
| `meetings` | `activity_meeting_integration_create` | `POST /activity/meeting/{id}/integration/` | write | — | json_pointer |
| `meetings` | `activity_meeting_list` | `GET /activity/meeting/` | read | offset_limit | json_pointer |
| `meetings` | `activity_meeting_update` | `PUT /activity/meeting/{id}/` | write | — | json_pointer |
| `meetings` | `outcome_create` | `POST /outcome/` | write | — | json_pointer |
| `meetings` | `outcome_delete` | `DELETE /outcome/{id}/` | write | — | json_pointer |
| `meetings` | `outcome_get` | `GET /outcome/{id}/` | read | — | json_pointer |
| `meetings` | `outcome_list` | `GET /outcome/` | read | offset_limit | json_pointer |
| `meetings` | `outcome_update` | `PUT /outcome/{id}/` | write | — | json_pointer |
| `meetings` | `playbook_archive` | `POST /playbook/{id}/archive/` | write | — | json_pointer |
| `meetings` | `playbook_create` | `POST /playbook/` | write | — | json_pointer |
| `meetings` | `playbook_delete` | `DELETE /playbook/{id}/` | write | — | json_pointer |
| `meetings` | `playbook_get` | `GET /playbook/{id}/` | read | — | json_pointer |
| `meetings` | `playbook_list` | `GET /playbook/` | read | offset_limit | json_pointer |
| `meetings` | `playbook_unarchive` | `POST /playbook/{id}/unarchive/` | write | — | json_pointer |
| `meetings` | `playbook_update` | `PUT /playbook/{id}/` | write | — | json_pointer |
| `meetings` | `scheduling_link_delete` | `DELETE /scheduling_link/{id}/` | write | — | json_pointer |
| `meetings` | `scheduling_link_get` | `GET /scheduling_link/{id}/` | read | — | json_pointer |
| `meetings` | `scheduling_link_integration_delete` | `DELETE /scheduling_link/integration/{source_id}/` | write | — | json_pointer |
| `meetings` | `scheduling_link_list` | `GET /scheduling_link/` | read | — | json_pointer |
| `meetings` | `shared_scheduling_link_delete` | `DELETE /shared_scheduling_link/{id}/` | write | — | json_pointer |
| `meetings` | `shared_scheduling_link_get` | `GET /shared_scheduling_link/{id}/` | read | — | json_pointer |
| `meetings` | `shared_scheduling_link_list` | `GET /shared_scheduling_link/` | read | — | json_pointer |
| `messages` | `activity_sms_create` | `POST /activity/sms/` | write | — | json_pointer |
| `messages` | `activity_sms_delete` | `DELETE /activity/sms/{id}/` | write | — | json_pointer |
| `messages` | `activity_sms_get` | `GET /activity/sms/{id}/` | read | — | json_pointer |
| `messages` | `activity_sms_list` | `GET /activity/sms/` | read | offset_limit | json_pointer |
| `messages` | `activity_sms_update` | `PUT /activity/sms/{id}/` | write | — | json_pointer |
| `messages` | `activity_whatsapp_message_create` | `POST /activity/whatsapp_message/` | write | — | json_pointer |
| `messages` | `activity_whatsapp_message_delete` | `DELETE /activity/whatsapp_message/{id}/` | write | — | json_pointer |
| `messages` | `activity_whatsapp_message_get` | `GET /activity/whatsapp_message/{id}/` | read | — | json_pointer |
| `messages` | `activity_whatsapp_message_list` | `GET /activity/whatsapp_message/` | read | offset_limit | json_pointer |
| `messages` | `activity_whatsapp_message_update` | `PUT /activity/whatsapp_message/{id}/` | write | — | json_pointer |
| `messages` | `sms_template_create` | `POST /sms_template/` | write | — | json_pointer |
| `messages` | `sms_template_delete` | `DELETE /sms_template/{id}/` | write | — | json_pointer |
| `messages` | `sms_template_get` | `GET /sms_template/{id}/` | read | — | json_pointer |
| `messages` | `sms_template_list` | `GET /sms_template/` | read | offset_limit | json_pointer |
| `messages` | `sms_template_render` | `GET /sms_template/{id}/render/` | read | — | json_pointer |
| `messages` | `sms_template_update` | `PUT /sms_template/{id}/` | write | — | json_pointer |
| `notes` | `activity_note_create` | `POST /activity/note/` | write | — | json_pointer |
| `notes` | `activity_note_delete` | `DELETE /activity/note/{id}/` | write | — | json_pointer |
| `notes` | `activity_note_get` | `GET /activity/note/{id}/` | read | — | json_pointer |
| `notes` | `activity_note_list` | `GET /activity/note/` | read | offset_limit | json_pointer |
| `notes` | `activity_note_update` | `PUT /activity/note/{id}/` | write | — | json_pointer |
| `opportunities` | `opportunity_delete` | `DELETE /opportunity/{id}/` | write | — | json_pointer |
| `opportunities` | `opportunity_get` | `GET /opportunity/{id}/` | read | — | json_pointer |
| `opportunities` | `opportunity_list` | `GET /opportunity/` | read | offset_limit | json_pointer |
| `organization` | `connected_account_get` | `GET /connected_account/{id}/` | read | — | json_pointer |
| `organization` | `connected_account_list` | `GET /connected_account/` | read | — | json_pointer |
| `organization` | `group_create` | `POST /group/` | write | — | json_pointer |
| `organization` | `group_delete` | `DELETE /group/{id}/` | write | — | json_pointer |
| `organization` | `group_get` | `GET /group/{id}/` | read | — | json_pointer |
| `organization` | `group_list` | `GET /group/` | read | — | json_pointer |
| `organization` | `group_member_add` | `POST /group/{group_id}/member/` | write | — | json_pointer |
| `organization` | `group_member_remove` | `DELETE /group/{group_id}/member/{user_id}/` | write | — | json_pointer |
| `organization` | `group_update` | `PUT /group/{id}/` | write | — | json_pointer |
| `organization` | `me_get` | `GET /me/` | read | — | json_pointer |
| `organization` | `membership_bulk_update` | `PUT /membership/` | write | — | json_pointer |
| `organization` | `membership_create` | `POST /membership/` | write | — | json_pointer |
| `organization` | `membership_delete` | `DELETE /membership/{id}/` | write | — | json_pointer |
| `organization` | `membership_pinned_view_list` | `GET /membership/{id}/pinned_views/` | read | — | json_pointer |
| `organization` | `membership_pinned_view_update` | `PUT /membership/{id}/pinned_views/` | write | — | json_pointer |
| `organization` | `membership_update` | `PUT /membership/{id}/` | write | — | json_pointer |
| `organization` | `organization_get` | `GET /organization/{id}/` | read | — | json_pointer |
| `organization` | `organization_update` | `PUT /organization/{id}/` | write | — | json_pointer |
| `organization` | `role_delete` | `DELETE /role/{id}/` | write | — | json_pointer |
| `organization` | `role_get` | `GET /role/{id}/` | read | — | json_pointer |
| `organization` | `role_list` | `GET /role/` | read | — | json_pointer |
| `organization` | `user_availability_list` | `GET /user/availability/` | read | — | json_pointer |
| `organization` | `user_get` | `GET /user/{id}/` | read | — | json_pointer |
| `organization` | `user_list` | `GET /user/` | read | offset_limit | json_pointer |
| `phone_numbers` | `blocked_phone_number_create` | `POST /blocked_phone_number/` | write | — | json_pointer |
| `phone_numbers` | `blocked_phone_number_delete` | `DELETE /blocked_phone_number/{id}/` | write | — | json_pointer |
| `phone_numbers` | `blocked_phone_number_get` | `GET /blocked_phone_number/{id}/` | read | — | json_pointer |
| `phone_numbers` | `blocked_phone_number_list` | `GET /blocked_phone_number/` | read | offset_limit | json_pointer |
| `phone_numbers` | `blocked_phone_number_settings_get` | `GET /blocked_phone_number/settings/` | read | — | json_pointer |
| `phone_numbers` | `blocked_phone_number_settings_update` | `PUT /blocked_phone_number/settings/` | write | — | json_pointer |
| `phone_numbers` | `blocked_phone_number_update` | `PUT /blocked_phone_number/{id}/` | write | — | json_pointer |
| `phone_numbers` | `phone_number_delete` | `DELETE /phone_number/{id}/` | write | — | json_pointer |
| `phone_numbers` | `phone_number_get` | `GET /phone_number/{id}/` | read | — | json_pointer |
| `phone_numbers` | `phone_number_list` | `GET /phone_number/` | read | offset_limit | json_pointer |
| `phone_numbers` | `phone_number_rent` | `POST /phone_number/request/internal/` | write | — | json_pointer |
| `phone_numbers` | `phone_number_update` | `PUT /phone_number/{id}/` | write | — | json_pointer |
| `reports` | `export_get` | `GET /export/{id}/` | read | — | json_pointer |
| `reports` | `export_lead_get` | `GET /export/lead/{id}/` | read | — | json_pointer |
| `reports` | `export_lead_list` | `GET /export/lead/` | read | offset_limit | json_pointer |
| `reports` | `export_list` | `GET /export/` | read | offset_limit | json_pointer |
| `reports` | `export_opportunity_get` | `GET /export/opportunity/{id}/` | read | — | json_pointer |
| `reports` | `export_opportunity_list` | `GET /export/opportunity/` | read | offset_limit | json_pointer |
| `reports` | `report_activity` | `POST /report/activity/` | read | — | json_pointer |
| `reports` | `report_activity_metric_list` | `GET /report/activity/metrics/` | read | — | json_pointer |
| `reports` | `report_custom` | `GET /report/custom/{org_id}/` | read | — | json_pointer |
| `reports` | `report_funnel_opportunity_stages` | `POST /report/funnel/opportunity/stages/` | read | — | json_pointer |
| `reports` | `report_funnel_opportunity_totals` | `POST /report/funnel/opportunity/totals/` | read | — | json_pointer |
| `reports` | `report_sent_emails` | `GET /report/sent_emails/{org_id}/` | read | — | json_pointer |
| `reports` | `report_statuses_lead` | `GET /report/statuses/lead/{org_id}/` | read | — | json_pointer |
| `reports` | `report_statuses_opportunity` | `GET /report/statuses/opportunity/{org_id}/` | read | — | json_pointer |
| `search` | `data_search` | `POST /data/search/` | read | body_cursor | json_pointer |
| `search` | `saved_search_delete` | `DELETE /saved_search/{id}/` | write | — | json_pointer |
| `search` | `saved_search_get` | `GET /saved_search/{id}/` | read | — | json_pointer |
| `search` | `saved_search_list` | `GET /saved_search/` | read | offset_limit | json_pointer |
| `sequences` | `sequence_delete` | `DELETE /sequence/{id}/` | write | — | json_pointer |
| `sequences` | `sequence_get` | `GET /sequence/{id}/` | read | — | json_pointer |
| `sequences` | `sequence_list` | `GET /sequence/` | read | offset_limit | json_pointer |
| `sequences` | `sequence_subscription_delete` | `DELETE /sequence_subscription/{id}/` | write | — | json_pointer |
| `sequences` | `sequence_subscription_get` | `GET /sequence_subscription/{id}/` | read | — | json_pointer |
| `sequences` | `sequence_subscription_list` | `GET /sequence_subscription/` | read | offset_limit | json_pointer |
| `settings` | `form_get` | `GET /form/{id}/` | read | — | json_pointer |
| `settings` | `form_list` | `GET /form/` | read | offset_limit | json_pointer |
| `settings` | `integration_link_create` | `POST /integration_link/` | write | — | json_pointer |
| `settings` | `integration_link_delete` | `DELETE /integration_link/{id}/` | write | — | json_pointer |
| `settings` | `integration_link_get` | `GET /integration_link/{id}/` | read | — | json_pointer |
| `settings` | `integration_link_list` | `GET /integration_link/` | read | — | json_pointer |
| `settings` | `integration_link_update` | `PUT /integration_link/{id}/` | write | — | json_pointer |
| `settings` | `pipeline_create` | `POST /pipeline/` | write | — | json_pointer |
| `settings` | `pipeline_delete` | `DELETE /pipeline/{id}/` | write | — | json_pointer |
| `settings` | `pipeline_get` | `GET /pipeline/{id}/` | read | — | json_pointer |
| `settings` | `pipeline_list` | `GET /pipeline/` | read | — | json_pointer |
| `settings` | `pipeline_update` | `PUT /pipeline/{id}/` | write | — | json_pointer |
| `settings` | `standard_object_label_delete` | `DELETE /standard_object_label/{label_type}/` | write | — | json_pointer |
| `settings` | `standard_object_label_get` | `GET /standard_object_label/{label_type}/` | read | — | json_pointer |
| `settings` | `standard_object_label_list` | `GET /standard_object_label/` | read | — | json_pointer |
| `settings` | `standard_object_label_update` | `PUT /standard_object_label/{label_type}/` | write | — | json_pointer |
| `settings` | `status_lead_create` | `POST /status/lead/` | write | — | json_pointer |
| `settings` | `status_lead_delete` | `DELETE /status/lead/{id}/` | write | — | json_pointer |
| `settings` | `status_lead_get` | `GET /status/lead/{id}/` | read | — | json_pointer |
| `settings` | `status_lead_list` | `GET /status/lead/` | read | — | json_pointer |
| `settings` | `status_lead_update` | `PUT /status/lead/{id}/` | write | — | json_pointer |
| `settings` | `status_opportunity_create` | `POST /status/opportunity/` | write | — | json_pointer |
| `settings` | `status_opportunity_delete` | `DELETE /status/opportunity/{id}/` | write | — | json_pointer |
| `settings` | `status_opportunity_get` | `GET /status/opportunity/{id}/` | read | — | json_pointer |
| `settings` | `status_opportunity_list` | `GET /status/opportunity/` | read | — | json_pointer |
| `settings` | `status_opportunity_update` | `PUT /status/opportunity/{id}/` | write | — | json_pointer |
| `tasks` | `task_bulk_update` | `PUT /task/` | write | — | json_pointer |
| `tasks` | `task_delete` | `DELETE /task/{id}/` | write | — | json_pointer |
| `tasks` | `task_get` | `GET /task/{id}/` | read | — | json_pointer |
| `tasks` | `task_list` | `GET /task/` | read | offset_limit | json_pointer |
| `tasks` | `task_update` | `PUT /task/{id}/` | write | — | json_pointer |
| `webhooks` | `webhook_delete` | `DELETE /webhook/{id}/` | write | — | json_pointer |
| `webhooks` | `webhook_get` | `GET /webhook/{id}/` | read | — | json_pointer |
| `webhooks` | `webhook_list` | `GET /webhook/` | read | — | json_pointer |
| `webhooks` | `webhook_update` | `PUT /webhook/{id}/` | write | — | json_pointer |

Écrites à la main et gardées : `activity_custom_create`, `activity_custom_update`, `contact_create`, `contact_update`, `custom_object_create`, `custom_object_update`, `lead_create`, `lead_update`, `opportunity_create`, `opportunity_update`, `task_create`.

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `POST /activity/custom/` | écrite à la main : corps à champs personnalisés, contrôlé champ par champ | réglages |
| `POST /activity/status_change/lead/` | corps non décrit par Close (« Any type ») : aucune entrée ne pourrait être contrôlée | réglages |
| `POST /activity/status_change/opportunity/` | corps non décrit par Close (« Any type ») : aucune entrée ne pourrait être contrôlée | réglages |
| `POST /bulk_action/delete/` | corps non décrit par Close (« Any type ») : aucune entrée ne pourrait être contrôlée | réglages |
| `POST /bulk_action/edit/` | corps non décrit par Close (« Any type ») : aucune entrée ne pourrait être contrôlée | réglages |
| `POST /bulk_action/email/` | corps non décrit par Close (« Any type ») : aucune entrée ne pourrait être contrôlée | réglages |
| `POST /bulk_action/sequence_subscription/` | corps non décrit par Close (« Any type ») : aucune entrée ne pourrait être contrôlée | réglages |
| `POST /contact/` | écrite à la main : corps à champs personnalisés, contrôlé champ par champ | réglages |
| `POST /custom_activity/` | corps non décrit par Close (« Any type ») : aucune entrée ne pourrait être contrôlée | réglages |
| `POST /custom_field/activity/` | corps non décrit par Close (« Any type ») : aucune entrée ne pourrait être contrôlée | réglages |
| `POST /custom_field/contact/` | corps non décrit par Close (« Any type ») : aucune entrée ne pourrait être contrôlée | réglages |
| `POST /custom_field/custom_object_type/` | corps non décrit par Close (« Any type ») : aucune entrée ne pourrait être contrôlée | réglages |
| `POST /custom_field/lead/` | corps non décrit par Close (« Any type ») : aucune entrée ne pourrait être contrôlée | réglages |
| `POST /custom_field/opportunity/` | corps non décrit par Close (« Any type ») : aucune entrée ne pourrait être contrôlée | réglages |
| `POST /custom_field/shared/` | corps non décrit par Close (« Any type ») : aucune entrée ne pourrait être contrôlée | réglages |
| `POST /custom_field/shared/{scf_id}/association/` | corps non décrit par Close (« Any type ») : aucune entrée ne pourrait être contrôlée | réglages |
| `POST /custom_object/` | écrite à la main : corps à champs personnalisés | réglages |
| `POST /custom_object_type/` | corps non décrit par Close (« Any type ») : aucune entrée ne pourrait être contrôlée | réglages |
| `POST /email_template/` | corps non décrit par Close (« Any type ») : aucune entrée ne pourrait être contrôlée | réglages |
| `POST /export/lead/` | l'export n'a d'autre résultat qu'une adresse de téléchargement signée | réglages |
| `POST /export/opportunity/` | l'export n'a d'autre résultat qu'une adresse de téléchargement signée | réglages |
| `POST /files/upload/` | rend une adresse de téléversement signée, sans données personnelles à joindre autrement | réglages |
| `POST /lead/` | écrite à la main : corps à champs personnalisés, contrôlé champ par champ | réglages |
| `POST /lead/{id}/files/` | reçoit l'adresse d'un fichier déposé, que ce connecteur ne peut pas déposer | réglages |
| `POST /opportunity/` | écrite à la main : corps à champs personnalisés, contrôlé champ par champ | réglages |
| `POST /role/` | corps non décrit par Close (« Any type ») : aucune entrée ne pourrait être contrôlée | réglages |
| `POST /saved_search/` | corps non décrit par Close (« Any type ») : aucune entrée ne pourrait être contrôlée | réglages |
| `POST /scheduling_link/` | corps non décrit par Close (« Any type ») : aucune entrée ne pourrait être contrôlée | réglages |
| `POST /scheduling_link/integration/` | corps non décrit par Close (« Any type ») : aucune entrée ne pourrait être contrôlée | réglages |
| `POST /send_as/` | corps non décrit par Close (« Any type ») : aucune entrée ne pourrait être contrôlée | réglages |
| `POST /send_as/bulk/` | corps non décrit par Close (« Any type ») : aucune entrée ne pourrait être contrôlée | réglages |
| `POST /sequence/` | corps non décrit par Close (« Any type ») : aucune entrée ne pourrait être contrôlée | réglages |
| `POST /sequence_subscription/` | corps non décrit par Close (« Any type ») : aucune entrée ne pourrait être contrôlée | réglages |
| `POST /shared_scheduling_link/` | corps non décrit par Close (« Any type ») : aucune entrée ne pourrait être contrôlée | réglages |
| `POST /shared_scheduling_link_association/` | corps non décrit par Close (« Any type ») : aucune entrée ne pourrait être contrôlée | réglages |
| `POST /shared_scheduling_link_association/unmap/` | corps non décrit par Close (« Any type ») : aucune entrée ne pourrait être contrôlée | réglages |
| `POST /task/` | écrite à la main : deux formes de tâche, corps contrôlé champ par champ | réglages |
| `POST /webhook/` | rend la clé de signature du webhook : à créer dans Close | réglages |
| `PUT /activity/custom/{id}/` | écrite à la main : corps à champs personnalisés, contrôlé champ par champ | réglages |
| `PUT /contact/{id}/` | écrite à la main : corps à champs personnalisés, contrôlé champ par champ | réglages |
| `PUT /custom_activity/{id}/` | corps non décrit par Close (« Any type ») : aucune entrée ne pourrait être contrôlée | réglages |
| `PUT /custom_field/activity/{id}/` | corps non décrit par Close (« Any type ») : aucune entrée ne pourrait être contrôlée | réglages |
| `PUT /custom_field/contact/{id}/` | corps non décrit par Close (« Any type ») : aucune entrée ne pourrait être contrôlée | réglages |
| `PUT /custom_field/custom_object_type/{id}/` | corps non décrit par Close (« Any type ») : aucune entrée ne pourrait être contrôlée | réglages |
| `PUT /custom_field/lead/{id}/` | corps non décrit par Close (« Any type ») : aucune entrée ne pourrait être contrôlée | réglages |
| `PUT /custom_field/opportunity/{id}/` | corps non décrit par Close (« Any type ») : aucune entrée ne pourrait être contrôlée | réglages |
| `PUT /custom_field/shared/{id}/` | corps non décrit par Close (« Any type ») : aucune entrée ne pourrait être contrôlée | réglages |
| `PUT /custom_field/shared/{scf_id}/association/{object_type}/` | corps non décrit par Close (« Any type ») : aucune entrée ne pourrait être contrôlée | réglages |
| `PUT /custom_field_schema/{object_type}/` | corps non décrit par Close (« Any type ») : aucune entrée ne pourrait être contrôlée | réglages |
| `PUT /custom_object/{id}/` | écrite à la main : corps à champs personnalisés | réglages |
| `PUT /custom_object_type/{id}/` | corps non décrit par Close (« Any type ») : aucune entrée ne pourrait être contrôlée | réglages |
| `PUT /email_template/{id}/` | corps non décrit par Close (« Any type ») : aucune entrée ne pourrait être contrôlée | réglages |
| `PUT /lead/{id}/` | écrite à la main : corps à champs personnalisés, contrôlé champ par champ | réglages |
| `PUT /opportunity/{id}/` | écrite à la main : corps à champs personnalisés, contrôlé champ par champ | réglages |
| `PUT /role/{id}/` | corps non décrit par Close (« Any type ») : aucune entrée ne pourrait être contrôlée | réglages |
| `PUT /saved_search/{id}/` | corps non décrit par Close (« Any type ») : aucune entrée ne pourrait être contrôlée | réglages |
| `PUT /scheduling_link/{id}/` | corps non décrit par Close (« Any type ») : aucune entrée ne pourrait être contrôlée | réglages |
| `PUT /sequence/{id}/` | corps non décrit par Close (« Any type ») : aucune entrée ne pourrait être contrôlée | réglages |
| `PUT /sequence_subscription/{id}/` | corps non décrit par Close (« Any type ») : aucune entrée ne pourrait être contrôlée | réglages |
| `PUT /shared_scheduling_link/{id}/` | corps non décrit par Close (« Any type ») : aucune entrée ne pourrait être contrôlée | réglages |

## Écarts depuis la génération précédente

Première génération (version `0.1.0`, spécification `1.0.0`).

## Points à relire

- [x] `auth` : moyens basic, oauth2_code : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai me_get ; « qui suis-je » absent
- [x] `cases` : activity_list : exemple de réponse sans /data : liste vide ajoutée au cas ; comment_thread_list : exemple de réponse sans /data : liste vide ajoutée au cas ; custom_field_activity_list : exemple de réponse sans /data : liste vide ajoutée au cas ; custom_field_contact_list : exemple de réponse sans /data : liste vide ajoutée au cas ; custom_field_lead_list : exemple de réponse sans /data : liste vide ajoutée au cas ; custom_field_opportunity_list : exemple de réponse sans /data : liste vide ajoutée au cas ; dialer_list : exemple de réponse sans /data : liste vide ajoutée au cas ; email_template_list : exemple de réponse sans /data : liste vide ajoutée au cas ; sequence_list : exemple de réponse sans /data : liste vide ajoutée au cas ; sequence_subscription_list : exemple de réponse sans /data : liste vide ajoutée au cas ; sms_template_list : exemple de réponse sans /data : liste vide ajoutée au cas ; user_list : exemple de réponse sans /data : liste vide ajoutée au cas
- [x] `effects` : POST /data/search/ : effet read imposé par les réglages ; POST /report/activity/ : effet read imposé par les réglages ; POST /report/funnel/opportunity/stages/ : effet read imposé par les réglages ; POST /report/funnel/opportunity/totals/ : effet read imposé par les réglages
- [x] `i18n` : clés lyxal_i18n connect.close.name, connect.close.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : POST /activity/call/ : propriétés du corps non reprises (réglages [inputs.body_omitted]) : recording_url, voicemail_url ; POST /activity/email/ : propriétés du corps non reprises (réglages [inputs.body_omitted]) : attachments ; POST /activity/note/ : propriétés du corps non reprises (réglages [inputs.body_omitted]) : attachments ; POST /activity/sms/ : propriétés du corps non reprises (réglages [inputs.body_omitted]) : attachments ; POST /activity/whatsapp_message/ : propriétés du corps non reprises (réglages [inputs.body_omitted]) : attachments ; PUT /activity/call/{id}/ : propriétés du corps non reprises (réglages [inputs.body_omitted]) : recording_url, voicemail_url ; PUT /activity/email/{id}/ : propriétés du corps non reprises (réglages [inputs.body_omitted]) : attachments ; PUT /activity/note/{id}/ : propriétés du corps non reprises (réglages [inputs.body_omitted]) : attachments ; PUT /activity/sms/{id}/ : propriétés du corps non reprises (réglages [inputs.body_omitted]) : attachments ; PUT /activity/whatsapp_message/{id}/ : propriétés du corps non reprises (réglages [inputs.body_omitted]) : attachments ; PUT /membership/ : propriétés du corps non reprises (réglages [inputs.body_omitted]) : hangup_recording_url ; PUT /membership/{id}/ : propriétés du corps non reprises (réglages [inputs.body_omitted]) : hangup_recording_url ; PUT /phone_number/{id}/ : propriétés du corps non reprises (réglages [inputs.body_omitted]) : voicemail_greeting_url ; PUT /webhook/{id}/ : propriétés du corps non reprises (réglages [inputs.body_omitted]) : url, verify_ssl ; activity_call_list.activity_at_gt : oneOf : jour, ou jour et heure, admis ; activity_call_list.activity_at_gte : oneOf : jour, ou jour et heure, admis ; activity_call_list.activity_at_lt : oneOf : jour, ou jour et heure, admis ; activity_call_list.activity_at_lte : oneOf : jour, ou jour et heure, admis ; activity_call_list.date_created_gt : oneOf : jour, ou jour et heure, admis ; activity_call_list.date_created_gte : oneOf : jour, ou jour et heure, admis ; activity_call_list.date_created_lt : oneOf : jour, ou jour et heure, admis ; activity_call_list.date_created_lte : oneOf : jour, ou jour et heure, admis ; activity_created_list.activity_at_gt : oneOf : jour, ou jour et heure, admis ; activity_created_list.activity_at_gte : oneOf : jour, ou jour et heure, admis ; activity_created_list.activity_at_lt : oneOf : jour, ou jour et heure, admis ; activity_created_list.activity_at_lte : oneOf : jour, ou jour et heure, admis ; activity_created_list.date_created_gt : oneOf : jour, ou jour et heure, admis ; activity_created_list.date_created_gte : oneOf : jour, ou jour et heure, admis ; activity_created_list.date_created_lt : oneOf : jour, ou jour et heure, admis ; activity_created_list.date_created_lte : oneOf : jour, ou jour et heure, admis ; activity_custom_list.activity_at_gt : oneOf : jour, ou jour et heure, admis ; activity_custom_list.activity_at_gte : oneOf : jour, ou jour et heure, admis ; activity_custom_list.activity_at_lt : oneOf : jour, ou jour et heure, admis ; activity_custom_list.activity_at_lte : oneOf : jour, ou jour et heure, admis ; activity_custom_list.date_created_gt : oneOf : jour, ou jour et heure, admis ; activity_custom_list.date_created_gte : oneOf : jour, ou jour et heure, admis ; activity_custom_list.date_created_lt : oneOf : jour, ou jour et heure, admis ; activity_custom_list.date_created_lte : oneOf : jour, ou jour et heure, admis ; activity_email_create.opens[].opened_at : oneOf : jour, ou jour et heure, admis ; activity_email_list.activity_at_gt : oneOf : jour, ou jour et heure, admis ; activity_email_list.activity_at_gte : oneOf : jour, ou jour et heure, admis ; activity_email_list.activity_at_lt : oneOf : jour, ou jour et heure, admis ; activity_email_list.activity_at_lte : oneOf : jour, ou jour et heure, admis ; activity_email_list.date_created_gt : oneOf : jour, ou jour et heure, admis ; activity_email_list.date_created_gte : oneOf : jour, ou jour et heure, admis ; activity_email_list.date_created_lt : oneOf : jour, ou jour et heure, admis ; activity_email_list.date_created_lte : oneOf : jour, ou jour et heure, admis ; activity_email_update.opens[].opened_at : oneOf : jour, ou jour et heure, admis ; activity_emailthread_list.activity_at_gt : oneOf : jour, ou jour et heure, admis ; activity_emailthread_list.activity_at_gte : oneOf : jour, ou jour et heure, admis ; activity_emailthread_list.activity_at_lt : oneOf : jour, ou jour et heure, admis ; activity_emailthread_list.activity_at_lte : oneOf : jour, ou jour et heure, admis ; activity_emailthread_list.date_created_gt : oneOf : jour, ou jour et heure, admis ; activity_emailthread_list.date_created_gte : oneOf : jour, ou jour et heure, admis ; activity_emailthread_list.date_created_lt : oneOf : jour, ou jour et heure, admis ; activity_emailthread_list.date_created_lte : oneOf : jour, ou jour et heure, admis ; activity_form_submission_list.activity_at_gt : oneOf : jour, ou jour et heure, admis ; activity_form_submission_list.activity_at_gte : oneOf : jour, ou jour et heure, admis ; activity_form_submission_list.activity_at_lt : oneOf : jour, ou jour et heure, admis ; activity_form_submission_list.activity_at_lte : oneOf : jour, ou jour et heure, admis ; activity_form_submission_list.date_created_gt : oneOf : jour, ou jour et heure, admis ; activity_form_submission_list.date_created_gte : oneOf : jour, ou jour et heure, admis ; activity_form_submission_list.date_created_lt : oneOf : jour, ou jour et heure, admis ; activity_form_submission_list.date_created_lte : oneOf : jour, ou jour et heure, admis ; activity_import_update_list.activity_at_gt : oneOf : jour, ou jour et heure, admis ; activity_import_update_list.activity_at_gte : oneOf : jour, ou jour et heure, admis ; activity_import_update_list.activity_at_lt : oneOf : jour, ou jour et heure, admis ; activity_import_update_list.activity_at_lte : oneOf : jour, ou jour et heure, admis ; activity_import_update_list.date_created_gt : oneOf : jour, ou jour et heure, admis ; activity_import_update_list.date_created_gte : oneOf : jour, ou jour et heure, admis ; activity_import_update_list.date_created_lt : oneOf : jour, ou jour et heure, admis ; activity_import_update_list.date_created_lte : oneOf : jour, ou jour et heure, admis ; activity_lead_merge_list.activity_at_gt : oneOf : jour, ou jour et heure, admis ; activity_lead_merge_list.activity_at_gte : oneOf : jour, ou jour et heure, admis ; activity_lead_merge_list.activity_at_lt : oneOf : jour, ou jour et heure, admis ; activity_lead_merge_list.activity_at_lte : oneOf : jour, ou jour et heure, admis ; activity_lead_merge_list.date_created_gt : oneOf : jour, ou jour et heure, admis ; activity_lead_merge_list.date_created_gte : oneOf : jour, ou jour et heure, admis ; activity_lead_merge_list.date_created_lt : oneOf : jour, ou jour et heure, admis ; activity_lead_merge_list.date_created_lte : oneOf : jour, ou jour et heure, admis ; activity_list.activity_at_gt : oneOf : jour, ou jour et heure, admis ; activity_list.activity_at_gte : oneOf : jour, ou jour et heure, admis ; activity_list.activity_at_lt : oneOf : jour, ou jour et heure, admis ; activity_list.activity_at_lte : oneOf : jour, ou jour et heure, admis ; activity_list.date_created_gt : oneOf : jour, ou jour et heure, admis ; activity_list.date_created_gte : oneOf : jour, ou jour et heure, admis ; activity_list.date_created_lt : oneOf : jour, ou jour et heure, admis ; activity_list.date_created_lte : oneOf : jour, ou jour et heure, admis ; activity_meeting_list.activity_at_gt : oneOf : jour, ou jour et heure, admis ; activity_meeting_list.activity_at_gte : oneOf : jour, ou jour et heure, admis ; activity_meeting_list.activity_at_lt : oneOf : jour, ou jour et heure, admis ; activity_meeting_list.activity_at_lte : oneOf : jour, ou jour et heure, admis ; activity_meeting_list.date_created_gt : oneOf : jour, ou jour et heure, admis ; activity_meeting_list.date_created_gte : oneOf : jour, ou jour et heure, admis ; activity_meeting_list.date_created_lt : oneOf : jour, ou jour et heure, admis ; activity_meeting_list.date_created_lte : oneOf : jour, ou jour et heure, admis ; activity_note_list.activity_at_gt : oneOf : jour, ou jour et heure, admis ; activity_note_list.activity_at_gte : oneOf : jour, ou jour et heure, admis ; activity_note_list.activity_at_lt : oneOf : jour, ou jour et heure, admis ; activity_note_list.activity_at_lte : oneOf : jour, ou jour et heure, admis ; activity_note_list.date_created_gt : oneOf : jour, ou jour et heure, admis ; activity_note_list.date_created_gte : oneOf : jour, ou jour et heure, admis ; activity_note_list.date_created_lt : oneOf : jour, ou jour et heure, admis ; activity_note_list.date_created_lte : oneOf : jour, ou jour et heure, admis ; activity_sms_create.local_phone : règle phone déduite du nom ; activity_sms_create.remote_phone : règle phone déduite du nom ; activity_sms_list.activity_at_gt : oneOf : jour, ou jour et heure, admis ; activity_sms_list.activity_at_gte : oneOf : jour, ou jour et heure, admis ; activity_sms_list.activity_at_lt : oneOf : jour, ou jour et heure, admis ; activity_sms_list.activity_at_lte : oneOf : jour, ou jour et heure, admis ; activity_sms_list.date_created_gt : oneOf : jour, ou jour et heure, admis ; activity_sms_list.date_created_gte : oneOf : jour, ou jour et heure, admis ; activity_sms_list.date_created_lt : oneOf : jour, ou jour et heure, admis ; activity_sms_list.date_created_lte : oneOf : jour, ou jour et heure, admis ; activity_sms_update.local_phone : règle phone déduite du nom ; activity_sms_update.remote_phone : règle phone déduite du nom ; activity_status_change_lead_list.activity_at_gt : oneOf : jour, ou jour et heure, admis ; activity_status_change_lead_list.activity_at_gte : oneOf : jour, ou jour et heure, admis ; activity_status_change_lead_list.activity_at_lt : oneOf : jour, ou jour et heure, admis ; activity_status_change_lead_list.activity_at_lte : oneOf : jour, ou jour et heure, admis ; activity_status_change_lead_list.date_created_gt : oneOf : jour, ou jour et heure, admis ; activity_status_change_lead_list.date_created_gte : oneOf : jour, ou jour et heure, admis ; activity_status_change_lead_list.date_created_lt : oneOf : jour, ou jour et heure, admis ; activity_status_change_lead_list.date_created_lte : oneOf : jour, ou jour et heure, admis ; activity_status_change_opportunity_list.activity_at_gt : oneOf : jour, ou jour et heure, admis ; activity_status_change_opportunity_list.activity_at_gte : oneOf : jour, ou jour et heure, admis ; activity_status_change_opportunity_list.activity_at_lt : oneOf : jour, ou jour et heure, admis ; activity_status_change_opportunity_list.activity_at_lte : oneOf : jour, ou jour et heure, admis ; activity_status_change_opportunity_list.date_created_gt : oneOf : jour, ou jour et heure, admis ; activity_status_change_opportunity_list.date_created_gte : oneOf : jour, ou jour et heure, admis ; activity_status_change_opportunity_list.date_created_lt : oneOf : jour, ou jour et heure, admis ; activity_status_change_opportunity_list.date_created_lte : oneOf : jour, ou jour et heure, admis ; activity_task_completed_list.activity_at_gt : oneOf : jour, ou jour et heure, admis ; activity_task_completed_list.activity_at_gte : oneOf : jour, ou jour et heure, admis ; activity_task_completed_list.activity_at_lt : oneOf : jour, ou jour et heure, admis ; activity_task_completed_list.activity_at_lte : oneOf : jour, ou jour et heure, admis ; activity_task_completed_list.date_created_gt : oneOf : jour, ou jour et heure, admis ; activity_task_completed_list.date_created_gte : oneOf : jour, ou jour et heure, admis ; activity_task_completed_list.date_created_lt : oneOf : jour, ou jour et heure, admis ; activity_task_completed_list.date_created_lte : oneOf : jour, ou jour et heure, admis ; activity_whatsapp_message_create.local_phone : règle phone déduite du nom ; activity_whatsapp_message_create.remote_phone : règle phone déduite du nom ; activity_whatsapp_message_list.activity_at_gt : oneOf : jour, ou jour et heure, admis ; activity_whatsapp_message_list.activity_at_gte : oneOf : jour, ou jour et heure, admis ; activity_whatsapp_message_list.activity_at_lt : oneOf : jour, ou jour et heure, admis ; activity_whatsapp_message_list.activity_at_lte : oneOf : jour, ou jour et heure, admis ; activity_whatsapp_message_list.date_created_gt : oneOf : jour, ou jour et heure, admis ; activity_whatsapp_message_list.date_created_gte : oneOf : jour, ou jour et heure, admis ; activity_whatsapp_message_list.date_created_lt : oneOf : jour, ou jour et heure, admis ; activity_whatsapp_message_list.date_created_lte : oneOf : jour, ou jour et heure, admis ; activity_whatsapp_message_update.local_phone : règle phone déduite du nom ; activity_whatsapp_message_update.remote_phone : règle phone déduite du nom ; data_search.query : oneOf : forme la plus large (taille sérialisée bornée) ; data_search.sort[].field : oneOf : forme la plus large (taille sérialisée bornée) ; organization_update.currency : règle currency_code déduite du nom ; phone_number_update.phone_numbers[] : règle phone déduite du nom ; task_bulk_update.body_date : oneOf : jour, ou jour et heure, admis ; task_bulk_update.date : oneOf : jour, ou jour et heure, admis ; task_bulk_update.date_created_gt : oneOf : jour, ou jour et heure, admis ; task_bulk_update.date_created_gte : oneOf : jour, ou jour et heure, admis ; task_bulk_update.date_created_lt : oneOf : jour, ou jour et heure, admis ; task_bulk_update.date_created_lte : oneOf : jour, ou jour et heure, admis ; task_bulk_update.date_gt : oneOf : jour, ou jour et heure, admis ; task_bulk_update.date_gte : oneOf : jour, ou jour et heure, admis ; task_bulk_update.date_lt : oneOf : jour, ou jour et heure, admis ; task_bulk_update.date_lte : oneOf : jour, ou jour et heure, admis ; task_bulk_update.date_updated_gt : oneOf : jour, ou jour et heure, admis ; task_bulk_update.date_updated_gte : oneOf : jour, ou jour et heure, admis ; task_bulk_update.date_updated_lt : oneOf : jour, ou jour et heure, admis ; task_bulk_update.date_updated_lte : oneOf : jour, ou jour et heure, admis ; task_bulk_update.due_date : oneOf : jour, ou jour et heure, admis ; task_bulk_update.due_date_gt : oneOf : jour, ou jour et heure, admis ; task_bulk_update.due_date_gte : oneOf : jour, ou jour et heure, admis ; task_bulk_update.due_date_lt : oneOf : jour, ou jour et heure, admis ; task_bulk_update.due_date_lte : oneOf : jour, ou jour et heure, admis ; task_list.date : oneOf : jour, ou jour et heure, admis ; task_list.date_created_gt : oneOf : jour, ou jour et heure, admis ; task_list.date_created_gte : oneOf : jour, ou jour et heure, admis ; task_list.date_created_lt : oneOf : jour, ou jour et heure, admis ; task_list.date_created_lte : oneOf : jour, ou jour et heure, admis ; task_list.date_gt : oneOf : jour, ou jour et heure, admis ; task_list.date_gte : oneOf : jour, ou jour et heure, admis ; task_list.date_lt : oneOf : jour, ou jour et heure, admis ; task_list.date_lte : oneOf : jour, ou jour et heure, admis ; task_list.date_updated_gt : oneOf : jour, ou jour et heure, admis ; task_list.date_updated_gte : oneOf : jour, ou jour et heure, admis ; task_list.date_updated_lt : oneOf : jour, ou jour et heure, admis ; task_list.date_updated_lte : oneOf : jour, ou jour et heure, admis ; task_list.due_date : oneOf : jour, ou jour et heure, admis ; task_list.due_date_gt : oneOf : jour, ou jour et heure, admis ; task_list.due_date_gte : oneOf : jour, ou jour et heure, admis ; task_list.due_date_lt : oneOf : jour, ou jour et heure, admis ; task_list.due_date_lte : oneOf : jour, ou jour et heure, admis ; task_update.date : oneOf : jour, ou jour et heure, admis ; task_update.due_date : oneOf : jour, ou jour et heure, admis
- [x] `license` : licence de la spécification : aucune licence déclarée par la description : non recopiée dans le dépôt (sha256 af96b03a640dbb991c85f91b953c613b719e12084f24046ee1a4186938705af9, relevée en décembre 2026), lue pour les noms, chemins et schémas
- [x] `pagination` : group_list : liste sans pagination reconnue (none) ; integration_link_list : liste sans pagination reconnue (none) ; pipeline_list : liste sans pagination reconnue (none) ; standard_object_label_list : liste sans pagination reconnue (none) ; status_lead_list : liste sans pagination reconnue (none) ; status_opportunity_list : liste sans pagination reconnue (none)
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 10} (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs secrets retirés des réponses (output.redact) : /**/artifacts/*/artifact_data/url (8), /**/attachments/*/url (29), conference_links (7), download_url (11), hangup_recording_url (5), imap (2), recording_url (11), signature_key (3), smtp (2), thumbnail_url (30), url (3), voicemail_greeting_url (4), voicemail_url (11)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : activity_call_delete, activity_custom_delete, activity_email_create, activity_email_delete, activity_email_update, activity_emailthread_delete, activity_form_submission_delete, activity_import_update_delete, activity_meeting_delete, activity_note_delete, activity_sms_create, activity_sms_delete, activity_sms_update, activity_status_change_lead_delete, activity_status_change_opportunity_delete, activity_task_completed_delete, activity_whatsapp_message_delete, blocked_phone_number_delete, comment_delete, contact_delete, custom_activity_delete, custom_field_activity_delete, custom_field_contact_delete, custom_field_custom_object_type_delete, custom_field_lead_delete, custom_field_opportunity_delete, custom_field_shared_association_delete, custom_field_shared_delete, custom_object_delete, custom_object_type_delete, email_template_delete, group_delete, group_member_add, group_member_remove, integration_link_delete, lead_delete, lead_merge, membership_bulk_update, membership_create, membership_delete, membership_update, opportunity_delete, organization_update, outcome_delete, phone_number_delete, phone_number_rent, pipeline_delete, playbook_delete, role_delete, saved_search_delete, scheduling_link_delete, scheduling_link_integration_delete, send_as_delete, send_as_user_delete, sequence_delete, sequence_subscription_delete, shared_scheduling_link_delete, sms_template_delete, standard_object_label_delete, status_lead_delete, status_opportunity_delete, task_bulk_update, task_delete, unsubscribe_email_create, unsubscribe_email_delete, webhook_delete
