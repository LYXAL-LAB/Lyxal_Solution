# Couverture du connecteur `zoom`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : 3 descriptions OpenAPI, version `2` (OpenAPI en 3 fichiers)
* Empreinte de la spécification : `sha256:87d95f264895febf6baad154ca961253d7b55628347daa18604d6cbf775b4bd6`
* Source : https://developers.zoom.us/api/zoap/{meetings,users,phone}/methods/ (descriptions OpenAPI 3.0.0 de l'API v2, lues le 2026-12-24)
* Licence de la spécification : aucune licence publiée : non recopiées, adresses et empreinte notées
* Version du connecteur : `0.1.0`
* Opérations : 188 générées, 505 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `groups` | `contact_group_create` | `POST /contacts/groups` | write | — | json_pointer |
| `groups` | `contact_group_delete` | `DELETE /contacts/groups/{groupId}` | write | — | json_pointer |
| `groups` | `contact_group_get` | `GET /contacts/groups/{groupId}` | read | — | json_pointer |
| `groups` | `contact_group_list` | `GET /contacts/groups` | read | cursor_param | json_pointer |
| `groups` | `contact_group_member_add` | `POST /contacts/groups/{groupId}/members` | write | — | json_pointer |
| `groups` | `contact_group_member_delete` | `DELETE /contacts/groups/{groupId}/members` | write | — | json_pointer |
| `groups` | `contact_group_member_list` | `GET /contacts/groups/{groupId}/members` | read | cursor_param | json_pointer |
| `groups` | `contact_group_update` | `PATCH /contacts/groups/{groupId}` | write | — | json_pointer |
| `groups` | `group_admin_add` | `POST /groups/{groupId}/admins` | write | — | json_pointer |
| `groups` | `group_admin_delete` | `DELETE /groups/{groupId}/admins/{userId}` | write | — | json_pointer |
| `groups` | `group_admin_list` | `GET /groups/{groupId}/admins` | read | cursor_param | json_pointer |
| `groups` | `group_create` | `POST /groups` | write | — | json_pointer |
| `groups` | `group_delete` | `DELETE /groups/{groupId}` | write | — | json_pointer |
| `groups` | `group_get` | `GET /groups/{groupId}` | read | — | json_pointer |
| `groups` | `group_list` | `GET /groups` | read | cursor_param | json_pointer |
| `groups` | `group_member_add` | `POST /groups/{groupId}/members` | write | — | json_pointer |
| `groups` | `group_member_delete` | `DELETE /groups/{groupId}/members/{memberId}` | write | — | json_pointer |
| `groups` | `group_member_list` | `GET /groups/{groupId}/members` | read | cursor_param | json_pointer |
| `groups` | `group_member_update` | `PATCH /groups/{groupId}/members/{memberId}` | write | — | json_pointer |
| `groups` | `group_update` | `PATCH /groups/{groupId}` | write | — | json_pointer |
| `meetings` | `live_meeting_control` | `PATCH /live_meetings/{meetingId}/events` | write | — | json_pointer |
| `meetings` | `live_meeting_message_delete` | `DELETE /live_meetings/{meetingId}/chat/messages/{messageId}` | write | — | json_pointer |
| `meetings` | `live_meeting_message_update` | `PATCH /live_meetings/{meetingId}/chat/messages/{messageId}` | write | — | json_pointer |
| `meetings` | `meeting_create` | `POST /users/{userId}/meetings` | write | — | json_pointer |
| `meetings` | `meeting_delete` | `DELETE /meetings/{meetingId}` | write | — | json_pointer |
| `meetings` | `meeting_get` | `GET /meetings/{meetingId}` | read | — | json_pointer |
| `meetings` | `meeting_list` | `GET /users/{userId}/meetings` | read | cursor_param | json_pointer |
| `meetings` | `meeting_poll_bulk_create` | `POST /meetings/{meetingId}/batch_polls` | write | — | json_pointer |
| `meetings` | `meeting_poll_create` | `POST /meetings/{meetingId}/polls` | write | — | json_pointer |
| `meetings` | `meeting_poll_delete` | `DELETE /meetings/{meetingId}/polls/{pollId}` | write | — | json_pointer |
| `meetings` | `meeting_poll_get` | `GET /meetings/{meetingId}/polls/{pollId}` | read | — | json_pointer |
| `meetings` | `meeting_poll_list` | `GET /meetings/{meetingId}/polls` | read | — | json_pointer |
| `meetings` | `meeting_poll_update` | `PUT /meetings/{meetingId}/polls/{pollId}` | write | — | json_pointer |
| `meetings` | `meeting_status_update` | `PUT /meetings/{meetingId}/status` | write | — | json_pointer |
| `meetings` | `meeting_survey_delete` | `DELETE /meetings/{meetingId}/survey` | write | — | json_pointer |
| `meetings` | `meeting_survey_get` | `GET /meetings/{meetingId}/survey` | read | — | json_pointer |
| `meetings` | `meeting_survey_update` | `PATCH /meetings/{meetingId}/survey` | write | — | json_pointer |
| `meetings` | `meeting_template_create` | `POST /users/{userId}/meeting_templates` | write | — | json_pointer |
| `meetings` | `meeting_template_list` | `GET /users/{userId}/meeting_templates` | read | — | json_pointer |
| `meetings` | `meeting_update` | `PATCH /meetings/{meetingId}` | write | — | json_pointer |
| `meetings` | `past_meeting_get` | `GET /past_meetings/{meetingId}` | read | — | json_pointer |
| `meetings` | `past_meeting_instance_list` | `GET /past_meetings/{meetingId}/instances` | read | — | json_pointer |
| `meetings` | `past_meeting_participant_list` | `GET /past_meetings/{meetingId}/participants` | read | cursor_param | json_pointer |
| `meetings` | `past_meeting_poll_list` | `GET /past_meetings/{meetingId}/polls` | read | — | json_pointer |
| `meetings` | `past_meeting_question_list` | `GET /past_meetings/{meetingId}/qa` | read | — | json_pointer |
| `meetings` | `upcoming_meeting_list` | `GET /users/{userId}/upcoming_meetings` | read | — | json_pointer |
| `phone` | `blocked_number_create` | `POST /phone/blocked_list` | write | — | json_pointer |
| `phone` | `blocked_number_delete` | `DELETE /phone/blocked_list/{blockedListId}` | write | — | json_pointer |
| `phone` | `blocked_number_get` | `GET /phone/blocked_list/{blockedListId}` | read | — | json_pointer |
| `phone` | `blocked_number_list` | `GET /phone/blocked_list` | read | cursor_param | json_pointer |
| `phone` | `blocked_number_update` | `PATCH /phone/blocked_list/{blockedListId}` | write | — | json_pointer |
| `phone` | `call_element_get` | `GET /phone/call_element/{callElementId}` | read | — | json_pointer |
| `phone` | `call_element_recording_get` | `GET /phone/call_element/{callElementId}/recording` | read | — | json_pointer |
| `phone` | `call_history_get` | `GET /phone/call_history/{callHistoryUuid}` | read | — | json_pointer |
| `phone` | `call_history_list` | `GET /phone/call_history` | read | cursor_param | json_pointer |
| `phone` | `call_queue_get` | `GET /phone/call_queues/{callQueueId}` | read | — | json_pointer |
| `phone` | `call_queue_list` | `GET /phone/call_queues` | read | cursor_param | json_pointer |
| `phone` | `call_queue_member_add` | `POST /phone/call_queues/{callQueueId}/members` | write | — | json_pointer |
| `phone` | `call_queue_member_delete` | `DELETE /phone/call_queues/{callQueueId}/members/{memberId}` | write | — | json_pointer |
| `phone` | `call_queue_member_list` | `GET /phone/call_queues/{callQueueId}/members` | read | — | json_pointer |
| `phone` | `call_queue_recording_list` | `GET /phone/call_queues/{callQueueId}/recordings` | read | cursor_param | json_pointer |
| `phone` | `call_summary_get` | `GET /phone/user/{userId}/ai_call_summary/{aiCallSummaryId}` | read | — | json_pointer |
| `phone` | `external_contact_create` | `POST /phone/external_contacts` | write | — | json_pointer |
| `phone` | `external_contact_delete` | `DELETE /phone/external_contacts/{externalContactId}` | write | — | json_pointer |
| `phone` | `external_contact_get` | `GET /phone/external_contacts/{externalContactId}` | read | — | json_pointer |
| `phone` | `external_contact_list` | `GET /phone/external_contacts` | read | cursor_param | json_pointer |
| `phone` | `external_contact_update` | `PATCH /phone/external_contacts/{externalContactId}` | write | — | json_pointer |
| `phone` | `phone_calling_plan_list` | `GET /phone/calling_plans` | read | — | json_pointer |
| `phone` | `phone_recording_delete` | `DELETE /phone/recordings/{recordingId}` | write | — | json_pointer |
| `phone` | `phone_recording_list` | `GET /phone/recordings` | read | cursor_param | json_pointer |
| `phone` | `phone_site_get` | `GET /phone/sites/{siteId}` | read | — | json_pointer |
| `phone` | `phone_site_list` | `GET /phone/sites` | read | cursor_param | json_pointer |
| `phone` | `phone_user_get` | `GET /phone/users/{userId}` | read | — | json_pointer |
| `phone` | `phone_user_list` | `GET /phone/users` | read | cursor_param | json_pointer |
| `phone` | `sms_message_get` | `GET /phone/sms/sessions/{sessionId}/messages/{messageId}` | read | — | json_pointer |
| `phone` | `sms_send` | `POST /phone/sms/messages` | write | — | json_pointer |
| `phone` | `sms_session_list` | `GET /phone/sms/sessions` | read | cursor_param | json_pointer |
| `phone` | `sms_session_message_list` | `GET /phone/sms/sessions/{sessionId}` | read | cursor_param | json_pointer |
| `phone` | `user_call_history_delete` | `DELETE /phone/users/{userId}/call_history/{callElementId}` | write | — | json_pointer |
| `phone` | `user_call_history_list` | `GET /phone/users/{userId}/call_history` | read | cursor_param | json_pointer |
| `phone` | `user_call_history_sync` | `GET /phone/users/{userId}/call_history/sync` | read | — | json_pointer |
| `phone` | `user_phone_recording_list` | `GET /phone/users/{userId}/recordings` | read | cursor_param | json_pointer |
| `phone` | `user_sms_session_list` | `GET /phone/users/{userId}/sms/sessions` | read | cursor_param | json_pointer |
| `phone` | `user_voicemail_list` | `GET /phone/users/{userId}/voice_mails` | read | cursor_param | json_pointer |
| `phone` | `voicemail_delete` | `DELETE /phone/voice_mails/{voicemailId}` | write | — | json_pointer |
| `phone` | `voicemail_get` | `GET /phone/voice_mails/{voicemailId}` | read | — | json_pointer |
| `phone` | `voicemail_list` | `GET /phone/voice_mails` | read | cursor_param | json_pointer |
| `phone` | `voicemail_update` | `PATCH /phone/voice_mails/{voicemailId}` | write | — | json_pointer |
| `recordings` | `meeting_recording_delete_all` | `DELETE /meetings/{meetingId}/recordings` | write | — | json_pointer |
| `recordings` | `meeting_recording_get` | `GET /meetings/{meetingId}/recordings` | read | — | json_pointer |
| `recordings` | `meeting_recording_recover` | `PUT /meetings/{meetingUUID}/recordings/status` | write | — | json_pointer |
| `recordings` | `meeting_summary_delete` | `DELETE /meetings/{meetingId}/meeting_summary` | write | — | json_pointer |
| `recordings` | `meeting_summary_get` | `GET /meetings/{meetingId}/meeting_summary` | read | — | json_pointer |
| `recordings` | `meeting_summary_list` | `GET /meetings/meeting_summaries` | read | cursor_param | json_pointer |
| `recordings` | `recording_analytics_detail_list` | `GET /meetings/{meetingId}/recordings/analytics_details` | read | cursor_param | json_pointer |
| `recordings` | `recording_analytics_summary_get` | `GET /meetings/{meetingId}/recordings/analytics_summary` | read | — | json_pointer |
| `recordings` | `recording_file_delete` | `DELETE /meetings/{meetingId}/recordings/{recordingId}` | write | — | json_pointer |
| `recordings` | `recording_file_recover` | `PUT /meetings/{meetingId}/recordings/{recordingId}/status` | write | — | json_pointer |
| `recordings` | `recording_list` | `GET /users/{userId}/recordings` | read | cursor_param | json_pointer |
| `recordings` | `recording_registrant_add` | `POST /meetings/{meetingId}/recordings/registrants` | write | — | json_pointer |
| `recordings` | `recording_registrant_list` | `GET /meetings/{meetingId}/recordings/registrants` | read | cursor_param | json_pointer |
| `recordings` | `recording_registrant_status_update` | `PUT /meetings/{meetingId}/recordings/registrants/status` | write | — | json_pointer |
| `recordings` | `recording_registration_question_get` | `GET /meetings/{meetingId}/recordings/registrants/questions` | read | — | json_pointer |
| `recordings` | `recording_registration_question_update` | `PATCH /meetings/{meetingId}/recordings/registrants/questions` | write | — | json_pointer |
| `recordings` | `transcript_delete` | `DELETE /meetings/{meetingId}/transcript` | write | — | json_pointer |
| `recordings` | `user_meeting_summary_list` | `GET /users/{userId}/meeting_summaries` | read | cursor_param | json_pointer |
| `registrants` | `meeting_registrant_add` | `POST /meetings/{meetingId}/registrants` | write | — | json_pointer |
| `registrants` | `meeting_registrant_bulk_add` | `POST /meetings/{meetingId}/batch_registrants` | write | — | json_pointer |
| `registrants` | `meeting_registrant_delete` | `DELETE /meetings/{meetingId}/registrants/{registrantId}` | write | — | json_pointer |
| `registrants` | `meeting_registrant_get` | `GET /meetings/{meetingId}/registrants/{registrantId}` | read | — | json_pointer |
| `registrants` | `meeting_registrant_list` | `GET /meetings/{meetingId}/registrants` | read | cursor_param | json_pointer |
| `registrants` | `meeting_registrant_status_update` | `PUT /meetings/{meetingId}/registrants/status` | write | — | json_pointer |
| `registrants` | `meeting_registration_question_get` | `GET /meetings/{meetingId}/registrants/questions` | read | — | json_pointer |
| `registrants` | `meeting_registration_question_update` | `PATCH /meetings/{meetingId}/registrants/questions` | write | — | json_pointer |
| `registrants` | `webinar_registrant_add` | `POST /webinars/{webinarId}/registrants` | write | — | json_pointer |
| `registrants` | `webinar_registrant_bulk_add` | `POST /webinars/{webinarId}/batch_registrants` | write | — | json_pointer |
| `registrants` | `webinar_registrant_delete` | `DELETE /webinars/{webinarId}/registrants/{registrantId}` | write | — | json_pointer |
| `registrants` | `webinar_registrant_get` | `GET /webinars/{webinarId}/registrants/{registrantId}` | read | — | json_pointer |
| `registrants` | `webinar_registrant_list` | `GET /webinars/{webinarId}/registrants` | read | cursor_param | json_pointer |
| `registrants` | `webinar_registrant_status_update` | `PUT /webinars/{webinarId}/registrants/status` | write | — | json_pointer |
| `registrants` | `webinar_registration_question_get` | `GET /webinars/{webinarId}/registrants/questions` | read | — | json_pointer |
| `registrants` | `webinar_registration_question_update` | `PATCH /webinars/{webinarId}/registrants/questions` | write | — | json_pointer |
| `reports` | `cloud_recording_report_get` | `GET /report/cloud_recording` | read | — | json_pointer |
| `reports` | `daily_usage_report_get` | `GET /report/daily` | read | — | json_pointer |
| `reports` | `host_report_list` | `GET /report/users` | read | cursor_param | json_pointer |
| `reports` | `meeting_activity_list` | `GET /report/meeting_activities` | read | cursor_param | json_pointer |
| `reports` | `meeting_history_list` | `GET /report/history_meetings` | read | cursor_param | json_pointer |
| `reports` | `meeting_report_get` | `GET /report/meetings/{meetingId}` | read | — | json_pointer |
| `reports` | `meeting_report_participant_list` | `GET /report/meetings/{meetingId}/participants` | read | cursor_param | json_pointer |
| `reports` | `meeting_report_poll_get` | `GET /report/meetings/{meetingId}/polls` | read | — | json_pointer |
| `reports` | `meeting_report_question_get` | `GET /report/meetings/{meetingId}/qa` | read | — | json_pointer |
| `reports` | `meeting_report_survey_get` | `GET /report/meetings/{meetingId}/survey` | read | — | json_pointer |
| `reports` | `operation_log_list` | `GET /report/operationlogs` | read | cursor_param | json_pointer |
| `reports` | `sign_in_report_list` | `GET /report/activities` | read | cursor_param | json_pointer |
| `reports` | `telephone_report_list` | `GET /report/telephone` | read | cursor_param | json_pointer |
| `reports` | `upcoming_event_list` | `GET /report/upcoming_events` | read | cursor_param | json_pointer |
| `reports` | `user_meeting_report_list` | `GET /report/users/{userId}/meetings` | read | cursor_param | json_pointer |
| `reports` | `webinar_report_get` | `GET /report/webinars/{webinarId}` | read | — | json_pointer |
| `reports` | `webinar_report_participant_list` | `GET /report/webinars/{webinarId}/participants` | read | cursor_param | json_pointer |
| `reports` | `webinar_report_poll_get` | `GET /report/webinars/{webinarId}/polls` | read | — | json_pointer |
| `reports` | `webinar_report_question_get` | `GET /report/webinars/{webinarId}/qa` | read | — | json_pointer |
| `reports` | `webinar_report_survey_get` | `GET /report/webinars/{webinarId}/survey` | read | — | json_pointer |
| `users` | `user_assistant_add` | `POST /users/{userId}/assistants` | write | — | json_pointer |
| `users` | `user_assistant_delete` | `DELETE /users/{userId}/assistants/{assistantId}` | write | — | json_pointer |
| `users` | `user_assistant_delete_all` | `DELETE /users/{userId}/assistants` | write | — | json_pointer |
| `users` | `user_assistant_list` | `GET /users/{userId}/assistants` | read | — | json_pointer |
| `users` | `user_create` | `POST /users` | write | — | json_pointer |
| `users` | `user_delete` | `DELETE /users/{userId}` | write | — | json_pointer |
| `users` | `user_email_check` | `GET /users/email` | read | — | json_pointer |
| `users` | `user_get` | `GET /users/{userId}` | read | — | json_pointer |
| `users` | `user_list` | `GET /users` | read | cursor_param | json_pointer |
| `users` | `user_permission_list` | `GET /users/{userId}/permissions` | read | — | json_pointer |
| `users` | `user_picture_delete` | `DELETE /users/{userId}/picture` | write | — | json_pointer |
| `users` | `user_presence_get` | `GET /users/{userId}/presence_status` | read | — | json_pointer |
| `users` | `user_presence_update` | `PUT /users/{userId}/presence_status` | write | — | json_pointer |
| `users` | `user_scheduler_delete` | `DELETE /users/{userId}/schedulers/{schedulerId}` | write | — | json_pointer |
| `users` | `user_scheduler_delete_all` | `DELETE /users/{userId}/schedulers` | write | — | json_pointer |
| `users` | `user_scheduler_list` | `GET /users/{userId}/schedulers` | read | — | json_pointer |
| `users` | `user_status_update` | `PUT /users/{userId}/status` | write | — | json_pointer |
| `users` | `user_summary_get` | `GET /users/summary` | read | — | json_pointer |
| `users` | `user_update` | `PATCH /users/{userId}` | write | — | json_pointer |
| `webinars` | `live_webinar_message_delete` | `DELETE /live_webinars/{webinarId}/chat/messages/{messageId}` | write | — | json_pointer |
| `webinars` | `past_webinar_instance_list` | `GET /past_webinars/{webinarId}/instances` | read | — | json_pointer |
| `webinars` | `past_webinar_participant_list` | `GET /past_webinars/{webinarId}/participants` | read | cursor_param | json_pointer |
| `webinars` | `past_webinar_poll_list` | `GET /past_webinars/{webinarId}/polls` | read | — | json_pointer |
| `webinars` | `past_webinar_question_list` | `GET /past_webinars/{webinarId}/qa` | read | — | json_pointer |
| `webinars` | `webinar_absentee_list` | `GET /past_webinars/{webinarId}/absentees` | read | cursor_param | json_pointer |
| `webinars` | `webinar_create` | `POST /users/{userId}/webinars` | write | — | json_pointer |
| `webinars` | `webinar_delete` | `DELETE /webinars/{webinarId}` | write | — | json_pointer |
| `webinars` | `webinar_get` | `GET /webinars/{webinarId}` | read | — | json_pointer |
| `webinars` | `webinar_list` | `GET /users/{userId}/webinars` | read | cursor_param | json_pointer |
| `webinars` | `webinar_panelist_add` | `POST /webinars/{webinarId}/panelists` | write | — | json_pointer |
| `webinars` | `webinar_panelist_delete` | `DELETE /webinars/{webinarId}/panelists/{panelistId}` | write | — | json_pointer |
| `webinars` | `webinar_panelist_delete_all` | `DELETE /webinars/{webinarId}/panelists` | write | — | json_pointer |
| `webinars` | `webinar_panelist_list` | `GET /webinars/{webinarId}/panelists` | read | — | json_pointer |
| `webinars` | `webinar_poll_create` | `POST /webinars/{webinarId}/polls` | write | — | json_pointer |
| `webinars` | `webinar_poll_delete` | `DELETE /webinars/{webinarId}/polls/{pollId}` | write | — | json_pointer |
| `webinars` | `webinar_poll_get` | `GET /webinars/{webinarId}/polls/{pollId}` | read | — | json_pointer |
| `webinars` | `webinar_poll_list` | `GET /webinars/{webinarId}/polls` | read | — | json_pointer |
| `webinars` | `webinar_poll_update` | `PUT /webinars/{webinarId}/polls/{pollId}` | write | — | json_pointer |
| `webinars` | `webinar_status_update` | `PUT /webinars/{webinarId}/status` | write | — | json_pointer |
| `webinars` | `webinar_survey_delete` | `DELETE /webinars/{webinarId}/survey` | write | — | json_pointer |
| `webinars` | `webinar_survey_get` | `GET /webinars/{webinarId}/survey` | read | — | json_pointer |
| `webinars` | `webinar_survey_update` | `PATCH /webinars/{webinarId}/survey` | write | — | json_pointer |
| `webinars` | `webinar_template_create` | `POST /users/{userId}/webinar_templates` | write | — | json_pointer |
| `webinars` | `webinar_template_list` | `GET /users/{userId}/webinar_templates` | read | — | json_pointer |
| `webinars` | `webinar_tracking_source_list` | `GET /webinars/{webinarId}/tracking_sources` | read | — | json_pointer |
| `webinars` | `webinar_update` | `PATCH /webinars/{webinarId}` | write | — | json_pointer |

Écrites à la main et gardées : `user_whoami`.

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `DELETE /devices/zpa/vendors/{vendor}/mac_addresses/{macAddress}` | parc d'appareils : administration du compte | réglages |
| `DELETE /devices/{deviceId}` | parc d'appareils : administration du compte | réglages |
| `DELETE /divisions/{divisionId}` | divisions : administration du compte | réglages |
| `DELETE /groups/{groupId}/settings/virtual_backgrounds` | réglages, habillage et canaux d'un groupe : administration du compte | réglages |
| `DELETE /h323/devices/{deviceId}` | appareils H.323 et SIP : administration du compte | réglages |
| `DELETE /meetings/{meetingId}/open_apps` | applications ouvertes en réunion : administration du compte | réglages |
| `DELETE /past_meetings/{meetingUUID}/archive_files` | archivage réglementaire : fichiers utiles par leur seule adresse de téléchargement | réglages |
| `DELETE /phone/alert_settings/{alertSettingId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `DELETE /phone/audios/{audioId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `DELETE /phone/auto_receptionists/{autoReceptionistId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `DELETE /phone/auto_receptionists/{autoReceptionistId}/phone_numbers` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `DELETE /phone/auto_receptionists/{autoReceptionistId}/phone_numbers/{phoneNumberId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `DELETE /phone/auto_receptionists/{autoReceptionistId}/policies/{policyType}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `DELETE /phone/auto_receptionists/{autoReceptionistId}/settings/{settingType}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `DELETE /phone/call_queues/{callQueueId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `DELETE /phone/call_queues/{callQueueId}/custom_groups/{customGroupId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `DELETE /phone/call_queues/{callQueueId}/custom_groups/{customGroupId}/members/{extensionId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `DELETE /phone/call_queues/{callQueueId}/members` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `DELETE /phone/call_queues/{callQueueId}/phone_numbers` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `DELETE /phone/call_queues/{callQueueId}/phone_numbers/{phoneNumberId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `DELETE /phone/call_queues/{callQueueId}/policies/{policyType}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `DELETE /phone/call_queues/{callQueueId}/settings/{settingType}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `DELETE /phone/carrier_reseller/numbers/{number}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `DELETE /phone/common_areas/{commonAreaId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `DELETE /phone/common_areas/{commonAreaId}/calling_plans/{type}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `DELETE /phone/common_areas/{commonAreaId}/outbound_calling/exception_rules/{exceptionRuleId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `DELETE /phone/common_areas/{commonAreaId}/phone_numbers/{phoneNumberId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `DELETE /phone/common_areas/{commonAreaId}/settings/{settingType}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `DELETE /phone/devices/{deviceId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `DELETE /phone/devices/{deviceId}/extensions/{extensionId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `DELETE /phone/dial_by_name_directory/extensions` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `DELETE /phone/emergency_addresses/{emergencyAddressId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `DELETE /phone/emergency_number_pools/phone_numbers/{phoneNumberId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `DELETE /phone/emergency_services/routing_rules/{routingRuleIdentifier}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `DELETE /phone/extension/{extensionId}/call_handling/settings/{settingType}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `DELETE /phone/extension/{extensionId}/inbound_blocked/rules` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `DELETE /phone/extension/{extensionId}/line_keys/{lineKeyId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `DELETE /phone/fax/logs/{faxLogId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `DELETE /phone/firmware_update_rules/{ruleId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `DELETE /phone/group_call_pickup/{groupId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `DELETE /phone/group_call_pickup/{groupId}/members/{extensionId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `DELETE /phone/inbound_blocked/extension_rules/statistics` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `DELETE /phone/inbound_blocked/rules` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `DELETE /phone/locations/{locationId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `DELETE /phone/monitoring_groups/{monitoringGroupId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `DELETE /phone/monitoring_groups/{monitoringGroupId}/monitor_members` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `DELETE /phone/monitoring_groups/{monitoringGroupId}/monitor_members/{memberExtensionId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `DELETE /phone/numbers` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `DELETE /phone/outbound_caller_id/customized_numbers` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `DELETE /phone/outbound_calling/exception_rules/{exceptionRuleId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `DELETE /phone/peering/numbers` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `DELETE /phone/private_directory/members/{extensionId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `DELETE /phone/provision_templates/{templateId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `DELETE /phone/push_to_talk/channels/{channelId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `DELETE /phone/push_to_talk/channels/{channelId}/members/{extensionId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `DELETE /phone/roles/{roleId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `DELETE /phone/roles/{roleId}/members` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `DELETE /phone/roles/{roleId}/targets` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `DELETE /phone/rooms/{roomId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `DELETE /phone/rooms/{roomId}/calling_plans/{type}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `DELETE /phone/rooms/{roomId}/phone_numbers/{phoneNumberId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `DELETE /phone/routing_rules/{routingRuleId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `DELETE /phone/shared_line_appearances/{executiveUserId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `DELETE /phone/shared_line_groups/{sharedLineGroupId}/settings/{settingType}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `DELETE /phone/shared_line_groups/{slgId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `DELETE /phone/shared_line_groups/{slgId}/members` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `DELETE /phone/shared_line_groups/{slgId}/members/{memberId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `DELETE /phone/shared_line_groups/{slgId}/phone_numbers` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `DELETE /phone/shared_line_groups/{slgId}/phone_numbers/{phoneNumberId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `DELETE /phone/shared_line_groups/{slgId}/policies/{policyType}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `DELETE /phone/sites/{siteId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `DELETE /phone/sites/{siteId}/dial_by_name_directory/extensions` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `DELETE /phone/sites/{siteId}/emergency_services/routing_rules/{routingRuleIdentifier}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `DELETE /phone/sites/{siteId}/outbound_caller_id/customized_numbers` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `DELETE /phone/sites/{siteId}/outbound_calling/exception_rules/{exceptionRuleId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `DELETE /phone/sites/{siteId}/settings/{settingType}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `DELETE /phone/sms_campaigns/{smsCampaignId}/phone_numbers/{phoneNumberId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `DELETE /phone/users/{userId}/call_forward_settings/{hourType}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `DELETE /phone/users/{userId}/calling_plans/{planType}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `DELETE /phone/users/{userId}/outbound_caller_id/customized_numbers` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `DELETE /phone/users/{userId}/outbound_calling/exception_rules/{exceptionRuleId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `DELETE /phone/users/{userId}/phone_numbers/{phoneNumberId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `DELETE /phone/users/{userId}/profile_settings/{settingType}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `DELETE /phone/users/{userId}/settings/{settingType}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `DELETE /sip_phones/phones/{phoneId}` | comptes de téléphone SIP : mots de passe | réglages |
| `DELETE /tracking_fields/{fieldId}` | champs de suivi : administration du compte | réglages |
| `DELETE /users/{userId}/settings/virtual_backgrounds` | réglages, habillage ou appareils d'une personne : administration du compte (mots de passe mêlés aux réglages) | réglages |
| `DELETE /users/{userId}/token` | jetons de connexion unique : administration du compte | réglages |
| `DELETE /users/{userId}/tsp/{tspId}` | comptes d'audioconférence d'un opérateur : codes d'accès | réglages |
| `DELETE /webinars/{webinarId}/branding/name_tags` | habillage d'un webinaire (envois multipart de fichiers) | réglages |
| `DELETE /webinars/{webinarId}/branding/virtual_backgrounds` | habillage d'un webinaire (envois multipart de fichiers) | réglages |
| `DELETE /webinars/{webinarId}/branding/wallpaper` | habillage d'un webinaire (envois multipart de fichiers) | réglages |
| `GET /archive_files` | archivage réglementaire : fichiers utiles par leur seule adresse de téléchargement | réglages |
| `GET /archive_files/download_audit` | archivage réglementaire : fichiers utiles par leur seule adresse de téléchargement | réglages |
| `GET /archive_files/statistics` | archivage réglementaire : fichiers utiles par leur seule adresse de téléchargement | réglages |
| `GET /devices` | parc d'appareils : administration du compte | réglages |
| `GET /devices/groups` | parc d'appareils : administration du compte | réglages |
| `GET /devices/zpa/settings` | parc d'appareils : administration du compte | réglages |
| `GET /devices/zpa/zdm_groups/{zdmGroupId}/versions` | parc d'appareils : administration du compte | réglages |
| `GET /devices/{deviceId}` | parc d'appareils : administration du compte | réglages |
| `GET /divisions` | divisions : administration du compte | réglages |
| `GET /divisions/{divisionId}` | divisions : administration du compte | réglages |
| `GET /divisions/{divisionId}/users` | divisions : administration du compte | réglages |
| `GET /groups/{groupId}/channels` | réglages, habillage et canaux d'un groupe : administration du compte | réglages |
| `GET /groups/{groupId}/lock_settings` | réglages, habillage et canaux d'un groupe : administration du compte | réglages |
| `GET /groups/{groupId}/settings` | réglages, habillage et canaux d'un groupe : administration du compte | réglages |
| `GET /groups/{groupId}/settings/registration` | réglages, habillage et canaux d'un groupe : administration du compte | réglages |
| `GET /h323/devices` | appareils H.323 et SIP : administration du compte | réglages |
| `GET /meetings/{meetingId}/invitation` | texte d'invitation avec le lien d'entrée et le code d'accès | réglages |
| `GET /meetings/{meetingId}/jointoken/live_streaming` | diffusion en direct : adresse et clé de flux | réglages |
| `GET /meetings/{meetingId}/jointoken/local_archiving` | rend un jeton d'entrée pour un robot d'enregistrement ou d'archivage | réglages |
| `GET /meetings/{meetingId}/jointoken/local_recording` | rend un jeton d'entrée pour un robot d'enregistrement ou d'archivage | réglages |
| `GET /meetings/{meetingId}/livestream` | diffusion en direct : adresse et clé de flux | réglages |
| `GET /meetings/{meetingId}/recordings/settings` | réglages d'un enregistrement : mot de passe mêlé | réglages |
| `GET /meetings/{meetingId}/token` | rend un jeton de réunion | réglages |
| `GET /meetings/{meetingId}/transcript` | utile par sa seule adresse de téléchargement | réglages |
| `GET /past_meetings/{meetingUUID}/archive_files` | archivage réglementaire : fichiers utiles par leur seule adresse de téléchargement | réglages |
| `GET /phone/account_settings` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/alert_settings` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/alert_settings/{alertSettingId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/audios/{audioId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/auto_receptionists` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/auto_receptionists/{autoReceptionistId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/auto_receptionists/{autoReceptionistId}/call_handling/settings` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/auto_receptionists/{autoReceptionistId}/ivr` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/auto_receptionists/{autoReceptionistId}/policies` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/auto_receptionists/{autoReceptionistId}/policies_v2/{policyType}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/auto_receptionists/{autoReceptionistId}/settings` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/billing_accounts` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/billing_accounts/{billingAccountId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/call_element/{callElementId}/voice_mail` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/call_logs/{id}/recordings` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/call_queue_analytics` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/call_queues/{callQueueId}/call_handling/settings` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/call_queues/{callQueueId}/custom_groups` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/call_queues/{callQueueId}/custom_groups/{customGroupId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/call_queues/{callQueueId}/policies` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/call_queues/{callQueueId}/policies_v2/{policyType}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/call_queues/{callQueueId}/settings` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/carrier_peering/numbers` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/carrier_reseller/numbers` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/common_areas` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/common_areas/activation_codes` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/common_areas/{commonAreaId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/common_areas/{commonAreaId}/call_handling/settings` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/common_areas/{commonAreaId}/outbound_calling/countries_regions` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/common_areas/{commonAreaId}/outbound_calling/exception_rules` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/common_areas/{commonAreaId}/policies_v2/{policyType}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/common_areas/{commonAreaId}/settings` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/devices` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/devices/{deviceId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/devices/{deviceId}/line_keys` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/dial_by_name_directory/extensions` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/emergency_addresses` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/emergency_addresses/{emergencyAddressId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/emergency_number_pools/phone_numbers` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/emergency_service_settings` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/emergency_services/routing_rules` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/extension/{extensionId}/call_handling/settings` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/extension/{extensionId}/fax/logs` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/extension/{extensionId}/inbound_blocked/rules` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/extension/{extensionId}/line_keys` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/fax/cover_pages` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/fax/cover_pages/download/{coverId}` | fichier son ou transcription : réponse binaire ou redirection vers une adresse signée | réglages |
| `GET /phone/fax/logs` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/fax/logs/{faxLogId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/fax/logs/{faxLogId}/file/{fileId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/firmware_update_rules` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/firmware_update_rules/{ruleId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/firmwares` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/group_call_pickup` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/group_call_pickup/{groupId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/group_call_pickup/{groupId}/members` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/groups/{groupId}/policies/{policyType}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/groups/{groupId}/settings` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/inbound_blocked/extension_rules/statistics` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/inbound_blocked/rules` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/locations` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/locations/{locationId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/metrics/call_logs` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/metrics/call_logs/{callId}/qos` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/metrics/call_logs/{call_id}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/metrics/emergency_services/default_emergency_address/users` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/metrics/emergency_services/detectable_personal_location/users` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/metrics/emergency_services/location_sharing_permission/users` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/metrics/emergency_services/nomadic_emergency_services/users` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/metrics/emergency_services/realtime_location/devices` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/metrics/emergency_services/realtime_location/users` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/metrics/location_tracking` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/metrics/past_calls` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/monitoring_groups` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/monitoring_groups/{monitoringGroupId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/monitoring_groups/{monitoringGroupId}/monitor_members` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/numbers` | dépréciée par la spécification | réglages |
| `GET /phone/numbers/{phoneNumberId}` | dépréciée par la spécification | réglages |
| `GET /phone/outbound_caller_id/customized_numbers` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/outbound_calling/countries_regions` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/outbound_calling/exception_rules` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/peering/numbers` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/plans` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/policies/{policyType}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/ported_numbers/orders` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/ported_numbers/orders/{orderId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/private_directory/members` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/provision_templates` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/provision_templates/{templateId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/push_to_talk/channels` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/push_to_talk/channels/{channelId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/push_to_talk/channels/{channelId}/members` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/recording/download/{fileId}` | fichier son ou transcription : réponse binaire ou redirection vers une adresse signée | réglages |
| `GET /phone/recording_transcript/download/{recordingId}` | fichier son ou transcription : réponse binaire ou redirection vers une adresse signée | réglages |
| `GET /phone/reports/call_charges` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/reports/fax_charges` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/reports/operationlogs` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/reports/sms_charges` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/roles` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/roles/{roleId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/roles/{roleId}/members` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/roles/{roleId}/targets` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/rooms` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/rooms/unassigned` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/rooms/{roomId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/routing_rules` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/routing_rules/{routingRuleId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/setting_templates` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/setting_templates/{templateId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/settings` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/shared_line_appearances` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/shared_line_appearances/{executiveUserId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/shared_line_groups` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/shared_line_groups/{sharedLineGroupId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/shared_line_groups/{sharedLineGroupId}/call_handling/settings` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/shared_line_groups/{sharedLineGroupId}/policies` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/shared_line_groups/{sharedLineGroupId}/policies_v2/{policyType}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/shared_line_groups/{sharedLineGroupId}/settings` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/sip_groups` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/sip_trunk/trunks` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/sites/{siteId}/dial_by_name_directory/extensions` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/sites/{siteId}/emergency_number_pools/phone_numbers` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/sites/{siteId}/emergency_services/routing_rules` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/sites/{siteId}/outbound_caller_id/customized_numbers` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/sites/{siteId}/outbound_calling/countries_regions` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/sites/{siteId}/outbound_calling/exception_rules` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/sites/{siteId}/policies/{policyType}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/sites/{siteId}/settings/{settingType}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/smartphones` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/sms/sessions/{sessionId}/sync` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/sms_campaigns` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/sms_campaigns/{smsCampaignId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/sms_campaigns/{smsCampaignId}/phone_numbers/opt_status` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/sms_consent/{consentId}/phone_numbers/opt_status` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/user/{userId}/ai_call_summary/{aiCallSummaryId}/transcript` | fichier son ou transcription : réponse binaire ou redirection vers une adresse signée | réglages |
| `GET /phone/user/{userId}/sms_campaigns/phone_numbers/opt_status` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/users/{userId}/audios` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/users/{userId}/call_handling/settings` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/users/{userId}/call_logs/{id}/voice_mail` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/users/{userId}/outbound_caller_id/customized_numbers` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/users/{userId}/outbound_calling/countries_regions` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/users/{userId}/outbound_calling/exception_rules` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/users/{userId}/policies/{policyType}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/users/{userId}/settings` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/users/{userId}/sms/sessions/sync` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/users/{userId}/whatsapp/sessions` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/voice_mails/download/{fileId}` | fichier son ou transcription : réponse binaire ou redirection vers une adresse signée | réglages |
| `GET /phone/whatsapp/sessions` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/whatsapp/sessions/{sessionId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /phone/whatsapp/sessions/{sessionId}/messages/{messageId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `GET /report/billing` | rapport de facturation ou d'administration du compte, hors du périmètre | réglages |
| `GET /report/billing/invoices` | rapport de facturation ou d'administration du compte, hors du périmètre | réglages |
| `GET /report/disclaimer` | rapport de facturation ou d'administration du compte, hors du périmètre | réglages |
| `GET /report/mesh_participants` | rapport de facturation ou d'administration du compte, hors du périmètre | réglages |
| `GET /report/remote_support` | rapport de facturation ou d'administration du compte, hors du périmètre | réglages |
| `GET /sip_phones/phones` | comptes de téléphone SIP : mots de passe | réglages |
| `GET /tracking_fields` | champs de suivi : administration du compte | réglages |
| `GET /tracking_fields/{fieldId}` | champs de suivi : administration du compte | réglages |
| `GET /tsp` | comptes d'audioconférence d'un opérateur : codes d'accès | réglages |
| `GET /users/me/zak` | rend le jeton ZAK, qui démarre une réunion au nom de la personne | réglages |
| `GET /users/vanity_name` | nom du lien personnel de réunion | réglages |
| `GET /users/{userId}/collaboration_devices` | réglages, habillage ou appareils d'une personne : administration du compte (mots de passe mêlés aux réglages) | réglages |
| `GET /users/{userId}/collaboration_devices/{collaborationDeviceId}` | réglages, habillage ou appareils d'une personne : administration du compte (mots de passe mêlés aux réglages) | réglages |
| `GET /users/{userId}/meeting_summary_templates` | réglages, habillage ou appareils d'une personne : administration du compte (mots de passe mêlés aux réglages) | réglages |
| `GET /users/{userId}/meeting_templates/{meetingTemplateId}` | réglages d'un modèle : mots de passe et numéros d'accès mêlés, sans usage courant | réglages |
| `GET /users/{userId}/pac` | comptes d'audioconférence : codes d'accès | réglages |
| `GET /users/{userId}/settings` | réglages, habillage ou appareils d'une personne : administration du compte (mots de passe mêlés aux réglages) | réglages |
| `GET /users/{userId}/settings/sensitive_label` | réglages, habillage ou appareils d'une personne : administration du compte (mots de passe mêlés aux réglages) | réglages |
| `GET /users/{userId}/token` | rend un jeton d'accès de la personne | réglages |
| `GET /users/{userId}/tsp` | comptes d'audioconférence d'un opérateur : codes d'accès | réglages |
| `GET /users/{userId}/tsp/{tspId}` | comptes d'audioconférence d'un opérateur : codes d'accès | réglages |
| `GET /webinars/{webinarId}/branding` | habillage d'un webinaire (envois multipart de fichiers) | réglages |
| `GET /webinars/{webinarId}/jointoken/live_streaming` | diffusion en direct : adresse et clé de flux | réglages |
| `GET /webinars/{webinarId}/jointoken/local_archiving` | rend un jeton d'entrée pour un robot d'enregistrement ou d'archivage | réglages |
| `GET /webinars/{webinarId}/jointoken/local_recording` | rend un jeton d'entrée pour un robot d'enregistrement ou d'archivage | réglages |
| `GET /webinars/{webinarId}/livestream` | diffusion en direct : adresse et clé de flux | réglages |
| `GET /webinars/{webinarId}/token` | rend un jeton de webinaire | réglages |
| `PATCH /archive_files/{fileId}` | archivage réglementaire : fichiers utiles par leur seule adresse de téléchargement | réglages |
| `PATCH /devices/{deviceId}` | parc d'appareils : administration du compte | réglages |
| `PATCH /devices/{deviceId}/assign_group` | parc d'appareils : administration du compte | réglages |
| `PATCH /devices/{deviceId}/assignment` | parc d'appareils : administration du compte | réglages |
| `PATCH /divisions/{divisionId}` | divisions : administration du compte | réglages |
| `PATCH /groups/{groupId}/lock_settings` | réglages, habillage et canaux d'un groupe : administration du compte | réglages |
| `PATCH /groups/{groupId}/settings` | réglages, habillage et canaux d'un groupe : administration du compte | réglages |
| `PATCH /groups/{groupId}/settings/registration` | réglages, habillage et canaux d'un groupe : administration du compte | réglages |
| `PATCH /h323/devices/{deviceId}` | appareils H.323 et SIP : administration du compte | réglages |
| `PATCH /live_meetings/{meetingId}/rtms_app/status` | flux de médias en temps réel : hors du modèle requête et réponse | réglages |
| `PATCH /meetings/{meetingId}/livestream` | diffusion en direct : adresse et clé de flux | réglages |
| `PATCH /meetings/{meetingId}/livestream/status` | diffusion en direct : adresse et clé de flux | réglages |
| `PATCH /meetings/{meetingId}/recordings/settings` | réglages d'un enregistrement : mot de passe en entrée | réglages |
| `PATCH /phone/alert_settings/{alertSettingId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `PATCH /phone/audios/{audioId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `PATCH /phone/auto_receptionists/{autoReceptionistId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `PATCH /phone/auto_receptionists/{autoReceptionistId}/call_handling/settings/{hourType}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `PATCH /phone/auto_receptionists/{autoReceptionistId}/ivr` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `PATCH /phone/auto_receptionists/{autoReceptionistId}/policies` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `PATCH /phone/auto_receptionists/{autoReceptionistId}/policies/{policyType}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `PATCH /phone/auto_receptionists/{autoReceptionistId}/policies_v2/{policyType}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `PATCH /phone/auto_receptionists/{autoReceptionistId}/settings/{settingType}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `PATCH /phone/call_history/{callElementId}/client_code` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `PATCH /phone/call_queues/{callQueueId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `PATCH /phone/call_queues/{callQueueId}/call_handling/settings/{hourType}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `PATCH /phone/call_queues/{callQueueId}/custom_groups/{customGroupId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `PATCH /phone/call_queues/{callQueueId}/policies` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `PATCH /phone/call_queues/{callQueueId}/policies/{policyType}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `PATCH /phone/call_queues/{callQueueId}/policies_v2/{policyType}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `PATCH /phone/call_queues/{callQueueId}/settings/{settingType}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `PATCH /phone/carrier_reseller/numbers` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `PATCH /phone/common_areas/{commonAreaId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `PATCH /phone/common_areas/{commonAreaId}/call_handling/settings/{hourType}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `PATCH /phone/common_areas/{commonAreaId}/outbound_calling/countries_regions` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `PATCH /phone/common_areas/{commonAreaId}/outbound_calling/exception_rules/{exceptionRuleId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `PATCH /phone/common_areas/{commonAreaId}/pin_code` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `PATCH /phone/common_areas/{commonAreaId}/policies_v2/{policyType}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `PATCH /phone/common_areas/{commonAreaId}/settings/{settingType}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `PATCH /phone/devices/{deviceId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `PATCH /phone/devices/{deviceId}/line_keys` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `PATCH /phone/emergency_addresses/{emergencyAddressId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `PATCH /phone/emergency_service_settings` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `PATCH /phone/emergency_services/routing_rules/{routingRuleIdentifier}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `PATCH /phone/extension/{extensionId}/call_handling/settings/{settingType}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `PATCH /phone/extension/{extensionId}/line_keys` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `PATCH /phone/fax/logs/{faxLogId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `PATCH /phone/firmware_update_rules/{ruleId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `PATCH /phone/group_call_pickup/{groupId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `PATCH /phone/groups/{groupId}/policies/{policyType}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `PATCH /phone/inbound_blocked/extension_rules/statistics/blocked_for_all` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `PATCH /phone/inbound_blocked/rules/{blockedRuleId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `PATCH /phone/locations/{locationId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `PATCH /phone/monitoring_groups/{monitoringGroupId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `PATCH /phone/numbers/sites/{siteId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `PATCH /phone/numbers/{phoneNumberId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `PATCH /phone/outbound_calling/countries_regions` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `PATCH /phone/outbound_calling/exception_rules/{exceptionRuleId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `PATCH /phone/peering/numbers` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `PATCH /phone/policies/{policyType}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `PATCH /phone/private_directory/members/{extensionId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `PATCH /phone/provision_templates/{templateId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `PATCH /phone/push_to_talk/channels/{channelId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `PATCH /phone/recordings/{recordingId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `PATCH /phone/roles/{roleId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `PATCH /phone/rooms/{roomId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `PATCH /phone/routing_rules/{routingRuleId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `PATCH /phone/setting_templates/{templateId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `PATCH /phone/settings` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `PATCH /phone/shared_line_appearances/{executiveUserId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `PATCH /phone/shared_line_groups/{sharedLineGroupId}/call_handling/settings/{hourType}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `PATCH /phone/shared_line_groups/{sharedLineGroupId}/policies` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `PATCH /phone/shared_line_groups/{sharedLineGroupId}/policies_v2/{policyType}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `PATCH /phone/shared_line_groups/{sharedLineGroupId}/settings/{settingType}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `PATCH /phone/shared_line_groups/{slgId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `PATCH /phone/shared_line_groups/{slgId}/policies/{policyType}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `PATCH /phone/sites/{siteId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `PATCH /phone/sites/{siteId}/emergency_services/routing_rules/{routingRuleIdentifier}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `PATCH /phone/sites/{siteId}/outbound_calling/countries_regions` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `PATCH /phone/sites/{siteId}/outbound_calling/exception_rules/{exceptionRuleId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `PATCH /phone/sites/{siteId}/policies/{policyType}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `PATCH /phone/sites/{siteId}/settings/{settingType}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `PATCH /phone/sms_campaigns/{smsCampaignId}/phone_numbers/opt_status` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `PATCH /phone/user/{userId}/calls/{callId}/rtms_app/status` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `PATCH /phone/users/{userId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `PATCH /phone/users/{userId}/call_handling/settings/{hourType}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `PATCH /phone/users/{userId}/outbound_calling/countries_regions` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `PATCH /phone/users/{userId}/outbound_calling/exception_rules/{exceptionRuleId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `PATCH /phone/users/{userId}/policies/{policyType}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `PATCH /phone/users/{userId}/settings` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `PATCH /phone/users/{userId}/settings/{settingType}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `PATCH /sip_phones/phones/{phoneId}` | comptes de téléphone SIP : mots de passe | réglages |
| `PATCH /tracking_fields/{fieldId}` | champs de suivi : administration du compte | réglages |
| `PATCH /tsp` | comptes d'audioconférence d'un opérateur : codes d'accès | réglages |
| `PATCH /users/{userId}/settings` | réglages, habillage ou appareils d'une personne : administration du compte (mots de passe mêlés aux réglages) | réglages |
| `PATCH /users/{userId}/tsp/settings` | comptes d'audioconférence d'un opérateur : codes d'accès | réglages |
| `PATCH /users/{userId}/tsp/{tspId}` | comptes d'audioconférence d'un opérateur : codes d'accès | réglages |
| `PATCH /webinars/{webinarId}/branding/name_tags/{nameTagId}` | habillage d'un webinaire (envois multipart de fichiers) | réglages |
| `PATCH /webinars/{webinarId}/branding/virtual_backgrounds` | habillage d'un webinaire (envois multipart de fichiers) | réglages |
| `PATCH /webinars/{webinarId}/livestream` | diffusion en direct : adresse et clé de flux | réglages |
| `PATCH /webinars/{webinarId}/livestream/status` | diffusion en direct : adresse et clé de flux | réglages |
| `POST /devices` | parc d'appareils : administration du compte | réglages |
| `POST /devices/zpa/assignment` | parc d'appareils : administration du compte | réglages |
| `POST /devices/zpa/upgrade` | parc d'appareils : administration du compte | réglages |
| `POST /divisions` | divisions : administration du compte | réglages |
| `POST /divisions/{divisionId}/users` | divisions : administration du compte | réglages |
| `POST /fax/files` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `POST /groups/{groupId}/settings/meeting_waiting_room_branding` | réglages, habillage et canaux d'un groupe : administration du compte | réglages |
| `POST /groups/{groupId}/settings/virtual_backgrounds` | réglages, habillage et canaux d'un groupe : administration du compte | réglages |
| `POST /groups/{groupId}/settings/webinar_waiting_room_branding` | réglages, habillage et canaux d'un groupe : administration du compte | réglages |
| `POST /h323/devices` | appareils H.323 et SIP : administration du compte | réglages |
| `POST /meetings/{meetingId}/invite_links` | rend des liens personnels d'entrée | réglages |
| `POST /meetings/{meetingId}/open_apps` | applications ouvertes en réunion : administration du compte | réglages |
| `POST /meetings/{meetingId}/sip_dialing` | rend une adresse SIP avec le code d'accès | réglages |
| `POST /phone/alert_settings` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `POST /phone/auto_receptionists` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `POST /phone/auto_receptionists/{autoReceptionistId}/phone_numbers` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `POST /phone/auto_receptionists/{autoReceptionistId}/policies/{policyType}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `POST /phone/auto_receptionists/{autoReceptionistId}/settings/{settingType}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `POST /phone/batch_locations` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `POST /phone/byoc_numbers` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `POST /phone/call_queues` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `POST /phone/call_queues/{callQueueId}/custom_groups` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `POST /phone/call_queues/{callQueueId}/custom_groups/{customGroupId}/members` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `POST /phone/call_queues/{callQueueId}/phone_numbers` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `POST /phone/call_queues/{callQueueId}/policies/{policyType}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `POST /phone/call_queues/{callQueueId}/settings/{settingType}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `POST /phone/carrier_reseller/numbers` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `POST /phone/common_areas` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `POST /phone/common_areas/activation_code` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `POST /phone/common_areas/template_id/{templateId}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `POST /phone/common_areas/{commonAreaId}/calling_plans` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `POST /phone/common_areas/{commonAreaId}/outbound_calling/exception_rules` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `POST /phone/common_areas/{commonAreaId}/phone_numbers` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `POST /phone/common_areas/{commonAreaId}/settings/{settingType}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `POST /phone/devices` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `POST /phone/devices/sync` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `POST /phone/devices/{deviceId}/extensions` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `POST /phone/devices/{deviceId}/reboot` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `POST /phone/dial_by_name_directory/extensions` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `POST /phone/emergency_addresses` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `POST /phone/emergency_number_pools/phone_numbers` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `POST /phone/emergency_services/routing_rules` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `POST /phone/extension/{extensionId}/call_handling/settings/{settingType}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `POST /phone/extension/{extensionId}/inbound_blocked/rules` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `POST /phone/fax/documents` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `POST /phone/firmware_update_rules` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `POST /phone/group_call_pickup` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `POST /phone/group_call_pickup/{groupId}/members` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `POST /phone/inbound_blocked/rules` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `POST /phone/locations` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `POST /phone/monitoring_groups` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `POST /phone/monitoring_groups/{monitoringGroupId}/monitor_members` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `POST /phone/outbound_caller_id/customized_numbers` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `POST /phone/outbound_calling/exception_rules` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `POST /phone/peering/numbers` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `POST /phone/private_directory/members` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `POST /phone/provision_templates` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `POST /phone/push_to_talk/channels` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `POST /phone/push_to_talk/channels/{channelId}/members` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `POST /phone/roles` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `POST /phone/roles/{roleId}/members` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `POST /phone/roles/{roleId}/targets` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `POST /phone/rooms` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `POST /phone/rooms/{roomId}/calling_plans` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `POST /phone/rooms/{roomId}/phone_numbers` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `POST /phone/routing_rules` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `POST /phone/setting_templates` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `POST /phone/shared_line_appearances` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `POST /phone/shared_line_groups` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `POST /phone/shared_line_groups/{sharedLineGroupId}/settings/{settingType}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `POST /phone/shared_line_groups/{slgId}/members` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `POST /phone/shared_line_groups/{slgId}/phone_numbers` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `POST /phone/shared_line_groups/{slgId}/policies/{policyType}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `POST /phone/sites` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `POST /phone/sites/{siteId}/dial_by_name_directory/extensions` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `POST /phone/sites/{siteId}/emergency_services/routing_rules` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `POST /phone/sites/{siteId}/outbound_caller_id/customized_numbers` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `POST /phone/sites/{siteId}/outbound_calling/exception_rules` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `POST /phone/sites/{siteId}/settings/{settingType}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `POST /phone/sms_campaigns/{smsCampaignId}/phone_numbers` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `POST /phone/users/batch` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `POST /phone/users/{userId}/audios` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `POST /phone/users/{userId}/audios/batch` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `POST /phone/users/{userId}/call_forward_settings/{hourType}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `POST /phone/users/{userId}/calling_plans` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `POST /phone/users/{userId}/outbound_caller_id/customized_numbers` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `POST /phone/users/{userId}/outbound_calling/exception_rules` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `POST /phone/users/{userId}/phone_numbers` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `POST /phone/users/{userId}/profile_settings/{settingType}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `POST /phone/users/{userId}/settings/{settingType}` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `POST /phone/whatsapp/messages` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `POST /sip_phones/phones` | comptes de téléphone SIP : mots de passe | réglages |
| `POST /tracking_fields` | champs de suivi : administration du compte | réglages |
| `POST /users/features` | refus par élément (fail_details) rendus dans une réponse 201 | réglages |
| `POST /users/{userId}/picture` | envoi multipart/form-data d'un fichier | réglages |
| `POST /users/{userId}/settings/meeting_waiting_room_branding` | réglages, habillage ou appareils d'une personne : administration du compte (mots de passe mêlés aux réglages) | réglages |
| `POST /users/{userId}/settings/virtual_backgrounds` | réglages, habillage ou appareils d'une personne : administration du compte (mots de passe mêlés aux réglages) | réglages |
| `POST /users/{userId}/settings/webinar_waiting_room_branding` | réglages, habillage ou appareils d'une personne : administration du compte (mots de passe mêlés aux réglages) | réglages |
| `POST /users/{userId}/tsp` | comptes d'audioconférence d'un opérateur : codes d'accès | réglages |
| `POST /webinars/{webinarId}/branding/name_tags` | habillage d'un webinaire (envois multipart de fichiers) | réglages |
| `POST /webinars/{webinarId}/branding/virtual_backgrounds` | habillage d'un webinaire (envois multipart de fichiers) | réglages |
| `POST /webinars/{webinarId}/branding/wallpaper` | habillage d'un webinaire (envois multipart de fichiers) | réglages |
| `POST /webinars/{webinarId}/invite_links` | rend des liens personnels d'entrée | réglages |
| `POST /webinars/{webinarId}/sip_dialing` | rend une adresse SIP avec le code d'accès | réglages |
| `PUT /phone/call_logs/{callLogId}/client_code` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `PUT /phone/devices/{deviceId}/provision_templates` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `PUT /phone/recordings/{recordingId}/status` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `PUT /phone/users/batch` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `PUT /phone/users/{userId}/calling_plans` | réglage ou administration de la téléphonie du compte, hors du périmètre | réglages |
| `PUT /users/{userId}/email` | change l'adresse de connexion d'une personne : administration du compte | réglages |
| `PUT /users/{userId}/password` | reçoit un mot de passe | réglages |

## Écarts depuis la génération précédente

Version `0.1.1` (spécification `2`) : ajouts ou modifications compatibles.
* Modifiées : `call_queue_member_add`, `live_meeting_control`, `meeting_poll_bulk_create`, `meeting_recording_delete_all`, `meeting_recording_get`, `meeting_recording_recover`, `meeting_registrant_bulk_add`, `meeting_report_get`, `meeting_report_participant_list`, `meeting_report_poll_get`, `meeting_report_question_get`, `meeting_report_survey_get`, `meeting_summary_delete`, `meeting_summary_get`, `past_meeting_get`, `past_meeting_participant_list`, `past_meeting_poll_list`, `past_meeting_question_list`, `past_webinar_participant_list`, `past_webinar_poll_list`, `past_webinar_question_list`, `recording_analytics_detail_list`, `recording_analytics_summary_get`, `recording_file_delete`, `recording_file_recover`, `recording_registration_question_get`, `recording_registration_question_update`, `transcript_delete`, `webinar_absentee_list`, `webinar_get`, `webinar_registrant_bulk_add`, `webinar_report_get`, `webinar_report_participant_list`, `webinar_report_poll_get`, `webinar_report_question_get`, `webinar_report_survey_get`, `webinar_status_update`

## Points à relire

- [x] `auth` : moyens oauth2_code : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai user_whoami ; « qui suis-je » user_whoami
- [x] `cases` : call_history_list : entrées du cas fixées par les réglages (call_results, call_types, connect_types, cost_center, department, directions, extension_types, from, group_ids, keyword, next_page_token, number_types, page_size, recording_status, site_ids, time_type, to, with_voicemail) ; phone_user_list : exemple du paramètre status contraire à son schéma, écarté ; recording_list : exemple du paramètre recording_source_type contraire à son schéma, écarté ; user_call_history_list : entrées du cas fixées par les réglages (call_results, call_types, connect_types, cost_center, department, directions, extension_types, from, group_ids, keyword, next_page_token, number_types, page_size, recording_status, site_ids, time_type, to, user_id, with_voicemail) ; user_update : entrées du cas fixées par les réglages (about_me, cms_user_id, company, cost_center, dept, display_name, first_name, group_id, job_title, language, last_name, linkedin_url, location, login_type, manager, phone_country, phone_number, plan_united_type, pmi, pronouns, pronouns_option, remove_tsp_credentials, timezone, type, use_pmi, user_id, zoom_one_type)
- [x] `i18n` : clés lyxal_i18n connect.zoom.name, connect.zoom.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : PATCH /meetings/{meetingId} : propriétés du corps non reprises (réglages [inputs.body_omitted]) : password, settings/audio_conference_info, settings/authentication_exception ; PATCH /users/{userId} : propriétés du corps non reprises (réglages [inputs.body_omitted]) : host_key, vanity_name ; PATCH /webinars/{webinarId} : propriétés du corps non reprises (réglages [inputs.body_omitted]) : password, settings/audio_conference_info ; POST /users : propriétés du corps non reprises (réglages [inputs.body_omitted]) : user_info/password ; POST /users/{userId}/meetings : propriétés du corps non reprises (réglages [inputs.body_omitted]) : password, settings/audio_conference_info ; POST /users/{userId}/webinars : propriétés du corps non reprises (réglages [inputs.body_omitted]) : password, settings/audio_conference_info ; external_contact_create.profile_picture.base64_encoding : contenu de fichier en Base64, 4000000 caractères au plus (réglages [inputs] base64_content) ; external_contact_update.profile_picture.base64_encoding : contenu de fichier en Base64, 4000000 caractères au plus (réglages [inputs] base64_content) ; meeting_poll_bulk_create.polls[].questions[].prompts[] : objet de plus de 4 niveaux, taille sérialisée bornée ; meeting_registrant_add.country : règle country_code_iso2 déduite du nom ; meeting_report_poll_get.meeting_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; meeting_survey_update.custom_survey.questions[].prompts[] : objet de plus de 4 niveaux, taille sérialisée bornée ; meeting_update.settings.global_dial_in_numbers[].country : règle country_code_iso2 déduite du nom ; paramètre de requête next_page_token ajouté à 1 lectures de liste (réglages [inputs.list_query] : non déclaré par la description) ; paramètre page_number non repris (réglages [inputs] query_omitted) ; recording_registrant_add.country : règle country_code_iso2 déduite du nom ; sms_send.attachments[].base64_encoding : contenu de fichier en Base64, 4000000 caractères au plus (réglages [inputs] base64_content) ; user_update.phone_numbers[].country : règle country_code_iso2 déduite du nom ; webinar_registrant_add.country : règle country_code_iso2 déduite du nom ; webinar_survey_update.custom_survey.questions[].prompts[] : objet de plus de 4 niveaux, taille sérialisée bornée
- [x] `license` : licence de la spécification : aucune licence publiée : non recopiées, adresses et empreinte notées
- [x] `output` : 4 succès dont la description ne dit pas le contenu, rendus tels quels sauf une page HTML (output.format any) : call_queue_member_add, live_meeting_control, meeting_recording_recover, webinar_status_update ; cloud_recording_report_get : réponse entière (from, to à côté de cloud_recording_storage) ; daily_usage_report_get : réponse entière (month, year à côté de dates) ; meeting_report_poll_get : réponse entière (id, start_time, uuid à côté de questions) ; meeting_report_question_get : réponse entière (id, start_time, uuid à côté de questions) ; meeting_report_survey_get : réponse entière (meeting_id, meeting_uuid, start_time, survey_id, survey_name à côté de survey_answers) ; past_meeting_poll_list : réponse entière (id, start_time, uuid à côté de questions) ; past_meeting_question_list : réponse entière (id, start_time, uuid à côté de questions) ; past_webinar_poll_list : réponse entière (id, start_time, uuid à côté de questions) ; past_webinar_question_list : réponse entière (id, start_time, uuid à côté de questions) ; recording_analytics_summary_get : réponse entière (from, to à côté de analytics_summary) ; webinar_report_poll_get : réponse entière (id, start_time, uuid à côté de questions) ; webinar_report_question_get : réponse entière (id, start_time, uuid à côté de questions) ; webinar_report_survey_get : réponse entière (start_time, survey_id, survey_name, webinar_id, webinar_uuid à côté de survey_answers)
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 10} (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs secrets retirés des réponses (output.redact) : audio_conference_info (4), chat_join_url (2), download_access_token (1), download_url (11), dynamic_host_key (2), encrypted_passcode (2), encrypted_password (2), file_url (1), h323_passcode (2), h323_password (2), host_key (1), join_url (17), participant_pin_code (4), passcode (1), password (5), personal_meeting_url (1), play_url (2), profile_picture_download_url (2), pstn_password (2), recording_play_passcode (2), registration_url (4), share_url (4), start_url (4), tracking_url (1), transcript_download_url (2), transcript_url (1), vanity_url (1)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : blocked_number_delete, call_queue_member_delete, contact_group_delete, contact_group_member_delete, external_contact_delete, group_admin_delete, group_delete, group_member_delete, live_meeting_message_delete, live_webinar_message_delete, meeting_delete, meeting_poll_delete, meeting_recording_delete_all, meeting_registrant_delete, meeting_summary_delete, meeting_survey_delete, phone_recording_delete, recording_file_delete, transcript_delete, user_assistant_delete, user_assistant_delete_all, user_call_history_delete, user_delete, user_picture_delete, user_scheduler_delete, user_scheduler_delete_all, user_status_update, voicemail_delete, webinar_delete, webinar_panelist_delete, webinar_panelist_delete_all, webinar_poll_delete, webinar_registrant_delete, webinar_survey_delete
