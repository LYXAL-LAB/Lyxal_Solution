# Couverture du connecteur `ringover`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Ringover Public API, version `2.1.0` (OpenAPI 3.1.1)
* Empreinte de la spécification : `sha256:128594d0ba07e071a839281f6267fb7aac1428ac3a99f3eaaefbe539c4d6bc5f`
* Source : https://developer.ringover.com/web/openapi_public.yml (« Ringover Public API » 2.1.0, téléchargée le 2026-12-23, non recopiée)
* Licence de la spécification : propriétaire (« Proprietary – Contact us for usage terms », https://www.ringover.com/contact) : non recopiée dans le dépôt, lue pour les noms, chemins et schémas
* Version du connecteur : `0.1.0`
* Opérations : 165 générées, 36 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `calls` | `call_archive` | `DELETE /calls/{callId}` | write | — | http_status |
| `calls` | `call_channel_archive` | `DELETE /calls/{callId}/channels/{channelId}` | write | — | http_status |
| `calls` | `call_channel_recording_get` | `GET /calls/{callId}/channels/{channelId}` | read | — | http_status |
| `calls` | `call_current_list` | `POST /calls/current` | read | — | http_status |
| `calls` | `call_get` | `GET /calls/{callId}` | read | — | http_status |
| `calls` | `call_list` | `GET /calls` | read | offset_limit | http_status |
| `calls` | `call_log_archive` | `DELETE /log` | write | — | http_status |
| `calls` | `call_search` | `POST /calls` | read | — | http_status |
| `calls` | `call_survey_list` | `GET /calls/{callId}/surveys` | read | — | http_status |
| `calls` | `callback_create` | `POST /callback` | write | — | http_status |
| `calls` | `channel_dtmf_send` | `POST /channels/{channelId}/events/dtmf` | write | — | http_status |
| `calls` | `channel_hangup` | `POST /channels/{channelId}/events/hangup` | write | — | http_status |
| `calls` | `channel_hold_toggle` | `POST /channels/{channelId}/events/hold/toggle` | write | — | http_status |
| `calls` | `channel_mute_toggle` | `POST /channels/{channelId}/events/mute/toggle` | write | — | http_status |
| `calls` | `channel_record_toggle` | `POST /channels/{channelId}/events/record/toggle` | write | — | http_status |
| `calls` | `channel_transfer` | `POST /channels/{channelId}/events/transfer` | write | — | http_status |
| `calls` | `ivr_callback_create` | `POST /ivrs/{ivrId}/callback` | write | — | http_status |
| `calls` | `tag_create` | `POST /tags` | write | — | http_status |
| `calls` | `tag_get` | `GET /tags/{tagId}` | read | — | http_status |
| `calls` | `tag_list` | `GET /tags` | read | — | http_status |
| `calls` | `task_team_batch_create` | `POST /tasks/team/create_batch` | write | — | http_status |
| `calls` | `task_team_list` | `POST /tasks/team` | read | — | http_status |
| `calls` | `transcription_get` | `GET /transcriptions/{callId}` | read | — | http_status |
| `calls` | `transcription_list` | `GET /transcriptions` | read | — | http_status |
| `campaigns` | `campaign_call_get` | `GET /campaigns/call/{campaignscalllistuuid}` | read | — | http_status |
| `campaigns` | `campaign_call_group_add` | `POST /campaigns/call/{campaignscalllistuuid}/groups` | write | — | http_status |
| `campaigns` | `campaign_call_group_list` | `GET /campaigns/call/{campaignscalllistuuid}/groups` | read | — | http_status |
| `campaigns` | `campaign_call_group_remove` | `DELETE /campaigns/call/{campaignscalllistuuid}/groups` | write | — | http_status |
| `campaigns` | `campaign_call_list` | `GET /campaigns/call` | read | offset_limit | http_status |
| `campaigns` | `campaign_call_list_mine` | `GET /campaigns/call/user` | read | offset_limit | http_status |
| `campaigns` | `campaign_call_log_list` | `GET /campaigns/call/{campaignscalllistuuid}/logs` | read | — | http_status |
| `campaigns` | `campaign_call_maxretry_update` | `PATCH /campaigns/call/{campaignscalllistuuid}/maxretry/{newMaxRetry}` | write | — | http_status |
| `campaigns` | `campaign_call_number_add` | `POST /campaigns/call/{campaignscalllistuuid}/numbers` | write | — | http_status |
| `campaigns` | `campaign_call_number_column_create` | `POST /campaigns/call/{campaignscalllistuuid}/numbers/columns` | write | — | http_status |
| `campaigns` | `campaign_call_number_column_delete` | `DELETE /campaigns/call/{campaignscalllistuuid}/numbers/columns` | write | — | http_status |
| `campaigns` | `campaign_call_number_column_rename` | `PATCH /campaigns/call/{campaignscalllistuuid}/numbers/columns/rename` | write | — | http_status |
| `campaigns` | `campaign_call_number_column_switch` | `PATCH /campaigns/call/{campaignscalllistuuid}/numbers/columns/switch` | write | — | http_status |
| `campaigns` | `campaign_call_number_list` | `GET /campaigns/call/{campaignscalllistuuid}/numbers` | read | — | http_status |
| `campaigns` | `campaign_call_number_remove` | `DELETE /campaigns/call/{campaignscalllistuuid}/numbers` | write | — | http_status |
| `campaigns` | `campaign_call_number_update` | `PATCH /campaigns/call/{campaignscalllistuuid}/numbers` | write | — | http_status |
| `campaigns` | `campaign_call_rename` | `PATCH /campaigns/call/{campaignscalllistuuid}/name/{newname}` | write | — | http_status |
| `campaigns` | `campaign_call_reset` | `POST /campaigns/call/{campaignscalllistuuid}/reset` | write | — | http_status |
| `campaigns` | `campaign_call_script_update` | `PUT /campaigns/call/{campaignscalllistuuid}/script` | write | — | http_status |
| `campaigns` | `campaign_call_start` | `PATCH /campaigns/call/{campaignscalllistuuid}/start` | write | — | http_status |
| `campaigns` | `campaign_call_start_date_update` | `PATCH /campaigns/call/{campaignscalllistuuid}/start/edit` | write | — | http_status |
| `campaigns` | `campaign_call_stop` | `PATCH /campaigns/call/{campaignscalllistuuid}/stop` | write | — | http_status |
| `campaigns` | `campaign_call_tag_clear` | `DELETE /campaigns/call/{campaignscalllistuuid}/tags` | write | — | http_status |
| `campaigns` | `campaign_call_tag_remove` | `DELETE /campaigns/call/{campaignscalllistuuid}/tags/{tagID}` | write | — | http_status |
| `campaigns` | `campaign_call_tag_replace` | `PUT /campaigns/call/{campaignscalllistuuid}/tags` | write | — | http_status |
| `campaigns` | `campaign_call_user_add` | `POST /campaigns/call/{campaignscalllistuuid}/users` | write | — | http_status |
| `campaigns` | `campaign_call_user_list` | `GET /campaigns/call/{campaignscalllistuuid}/users` | read | — | http_status |
| `campaigns` | `campaign_call_user_remove` | `DELETE /campaigns/call/{campaignscalllistuuid}/users` | write | — | http_status |
| `contacts` | `blacklist_number_comment_update` | `PATCH /blacklists/numbers/{phoneNumber}/comment/{newComment}` | write | — | http_status |
| `contacts` | `blacklist_number_create` | `POST /blacklists/numbers` | write | — | http_status |
| `contacts` | `blacklist_number_delete` | `DELETE /blacklists/numbers/{phoneNumber}` | write | — | http_status |
| `contacts` | `blacklist_number_get` | `GET /blacklists/numbers/{phoneNumber}` | read | — | http_status |
| `contacts` | `blacklist_number_list` | `GET /blacklists/numbers` | read | offset_limit | http_status |
| `contacts` | `contact_company_update` | `PATCH /contacts/{contactId}/company/{company}` | write | — | http_status |
| `contacts` | `contact_delete` | `DELETE /contacts/{contactId}` | write | — | http_status |
| `contacts` | `contact_firstname_update` | `PATCH /contacts/{contactId}/firstname/{firstname}` | write | — | http_status |
| `contacts` | `contact_get` | `GET /contacts/{contactId}` | read | — | http_status |
| `contacts` | `contact_lastname_update` | `PATCH /contacts/{contactId}/lastname/{lastname}` | write | — | http_status |
| `contacts` | `contact_list` | `GET /contacts` | read | offset_limit | http_status |
| `contacts` | `contact_number_add` | `POST /contacts/{contactId}/numbers` | write | — | http_status |
| `contacts` | `contact_number_clear` | `DELETE /contacts/{contactId}/numbers` | write | — | http_status |
| `contacts` | `contact_number_delete` | `DELETE /contacts/{contactId}/numbers/{number}` | write | — | http_status |
| `contacts` | `contact_number_update` | `PUT /contacts/{contactId}/numbers/{number}` | write | — | http_status |
| `contacts` | `contact_shared_toggle` | `PATCH /contacts/{contactId}/shared/toggle` | write | — | http_status |
| `contacts` | `contact_update` | `PUT /contacts/{contactId}` | write | — | http_status |
| `contacts` | `user_blacklist_number_comment_update` | `PATCH /users/{userId}/blacklists/numbers/{phoneNumber}/comment/{newComment}` | write | — | http_status |
| `contacts` | `user_blacklist_number_create` | `POST /users/{userId}/blacklists/numbers` | write | — | http_status |
| `contacts` | `user_blacklist_number_delete` | `DELETE /users/{userId}/blacklists/numbers/{phoneNumber}` | write | — | http_status |
| `contacts` | `user_blacklist_number_get` | `GET /users/{userId}/blacklists/numbers/{phoneNumber}` | read | — | http_status |
| `contacts` | `user_blacklist_number_list` | `GET /users/{userId}/blacklists/numbers` | read | offset_limit | http_status |
| `conversations` | `conversation_archive` | `POST /conversations/{convId}/archive` | write | — | http_status |
| `conversations` | `conversation_archive_permanent` | `DELETE /conversations/{convId}/archive` | write | — | http_status |
| `conversations` | `conversation_get` | `GET /conversations/{convId}` | read | — | http_status |
| `conversations` | `conversation_list` | `GET /conversations` | read | offset_limit | http_status |
| `conversations` | `conversation_member_list` | `GET /conversations/{convId}/members` | read | — | http_status |
| `conversations` | `conversation_message_archive` | `POST /conversations/{convId}/messages/{messageId}/archive` | write | — | http_status |
| `conversations` | `conversation_message_archive_permanent` | `DELETE /conversations/{convId}/messages/{messageId}/archive` | write | — | http_status |
| `conversations` | `conversation_message_list` | `GET /conversations/{convId}/messages` | read | — | http_status |
| `conversations` | `conversation_message_unarchive` | `POST /conversations/{convId}/messages/{messageId}/unarchive` | write | — | http_status |
| `conversations` | `conversation_purpose_set` | `POST /conversations/{convId}/purpose` | write | — | http_status |
| `conversations` | `conversation_rename` | `POST /conversations/{convId}/rename/{newName}` | write | — | http_status |
| `conversations` | `conversation_unarchive` | `POST /conversations/{convId}/unarchive` | write | — | http_status |
| `conversations` | `sms_one_way_send` | `POST /push/sms/v1` | write | — | http_status |
| `conversations` | `sms_opt_in` | `POST /sms/opt-in` | write | — | http_status |
| `conversations` | `sms_opt_out` | `POST /sms/opt-out` | write | — | http_status |
| `conversations` | `sms_send` | `POST /push/sms` | write | — | http_status |
| `empower` | `empower_call_delete` | `DELETE /empower/calls` | write | — | http_status |
| `empower` | `empower_call_get` | `GET /empower/call/{callUUID}` | read | — | http_status |
| `empower` | `empower_call_list` | `GET /empower/calls` | read | offset_limit | http_status |
| `empower` | `empower_call_moment_list` | `GET /empower/call/{callUUID}/moments` | read | — | http_status |
| `empower` | `empower_call_search` | `POST /empower/call` | read | — | http_status |
| `empower` | `empower_call_summary_get` | `GET /empower/call/{callUUID}/summary` | read | — | http_status |
| `empower` | `empower_chat_send` | `POST /empower/chat` | write | — | http_status |
| `empower` | `empower_flag_call_add` | `POST /empower/flag/{flag_id}/call/{call_uuid}` | write | — | http_status |
| `empower` | `empower_flag_call_remove` | `DELETE /empower/flag/{flag_id}/call/{call_uuid}` | write | — | http_status |
| `empower` | `empower_flag_list` | `GET /empower/flags` | read | — | http_status |
| `empower` | `empower_log_call_search` | `POST /empower/logs/calls` | read | — | http_status |
| `empower` | `empower_platform_channel_get` | `GET /empower/platform/{platformName}/channel/{channelID}` | read | — | http_status |
| `meets` | `meet_participant_list` | `GET /meets/participants` | read | — | http_status |
| `meets` | `meet_session_get` | `GET /meets/sessions/{event_sync_uuid}` | read | — | http_status |
| `meets` | `meet_session_list` | `GET /meets/{event_uuid}/sessions` | read | — | http_status |
| `meets` | `meet_today_list` | `GET /meets/today` | read | — | http_status |
| `team` | `conference_get` | `GET /conferences/{conferenceId}` | read | — | http_status |
| `team` | `conference_list` | `GET /conferences` | read | — | http_status |
| `team` | `group_free_access_toggle` | `PATCH /groups/{groupId}/isjumper/toggle` | write | — | http_status |
| `team` | `group_get` | `GET /groups/{groupId}` | read | — | http_status |
| `team` | `group_list` | `GET /groups` | read | offset_limit | http_status |
| `team` | `group_user_add` | `POST /groups/{groupId}/users` | write | — | http_status |
| `team` | `group_user_remove` | `DELETE /groups/{groupId}/users` | write | — | http_status |
| `team` | `group_user_ring_duration_update` | `PATCH /groups/{groupId}/users/{userId}/ring_duration/{ringDuration}` | write | — | http_status |
| `team` | `ivr_get` | `GET /ivrs/{ivrId}` | read | — | http_status |
| `team` | `ivr_list` | `GET /ivrs` | read | — | http_status |
| `team` | `ivr_scenario_get` | `GET /ivrs/{ivrId}/scenarios/{scenarioId}` | read | — | http_status |
| `team` | `ivr_scenario_list` | `GET /ivrs/{ivrId}/scenarios` | read | — | http_status |
| `team` | `number_assign` | `PATCH /numbers/{number}` | write | — | http_status |
| `team` | `number_get` | `GET /numbers/{number}` | read | — | http_status |
| `team` | `number_list` | `GET /numbers` | read | — | http_status |
| `team` | `profile_get` | `GET /profiles/{profileId}` | read | — | http_status |
| `team` | `profile_list` | `GET /profiles` | read | — | http_status |
| `team` | `scenario_get` | `GET /scenarios/{scenarioId}` | read | — | http_status |
| `team` | `scenario_list` | `GET /scenarios` | read | — | http_status |
| `team` | `team_get` | `GET /teams` | read | — | http_status |
| `team` | `team_plans_data_get` | `GET /teams/plans_data` | read | — | http_status |
| `users` | `presence_list` | `GET /presences` | read | — | http_status |
| `users` | `snooze_list` | `GET /snoozes` | read | — | http_status |
| `users` | `user_delete` | `DELETE /users/{userId}` | write | — | http_status |
| `users` | `user_get` | `GET /users/{userId}` | read | — | http_status |
| `users` | `user_invite` | `POST /users/invite` | write | — | http_status |
| `users` | `user_list` | `GET /users` | read | — | http_status |
| `users` | `user_planning_day_update` | `PUT /users/{userId}/plannings/{day}` | write | — | http_status |
| `users` | `user_planning_list` | `GET /users/{userId}/plannings` | read | — | http_status |
| `users` | `user_planning_update` | `PUT /users/{userId}/plannings` | write | — | http_status |
| `users` | `user_presence_get` | `GET /users/{userId}/presences` | read | — | http_status |
| `users` | `user_profile_assign` | `POST /users/{userId}/profiles/{profileId}` | write | — | http_status |
| `users` | `user_snooze_log_list` | `GET /users/{userId}/snooze/log` | read | offset_limit | http_status |
| `users` | `user_snooze_set` | `PUT /users/{userId}/snooze` | write | — | http_status |
| `whatsapp` | `whatsapp_account_list` | `GET /whatsapp/accounts` | read | — | http_status |
| `whatsapp` | `whatsapp_conversation_list` | `POST /whatsapp/conversations` | read | — | http_status |
| `whatsapp` | `whatsapp_conversation_message_list` | `GET /whatsapp/conversations/{conversation_uuid}/messages` | read | — | http_status |
| `whatsapp` | `whatsapp_message_send` | `POST /whatsapp/messages` | write | — | http_status |
| `whatsapp` | `whatsapp_template_create` | `POST /whatsapp/templates` | write | — | http_status |
| `whatsapp` | `whatsapp_template_delete` | `DELETE /whatsapp/templates/{template_uuid}` | write | — | http_status |
| `whatsapp` | `whatsapp_template_list` | `GET /whatsapp/{account_uuid}/templates` | read | — | http_status |
| `whatsapp` | `whatsapp_template_send` | `POST /whatsapp/templates/send` | write | — | http_status |
| `whatsapp` | `whatsapp_template_update` | `PUT /whatsapp/templates/{template_uuid}` | write | — | http_status |
| `workflow` | `workflow_campaign_create` | `POST /workflow/campaigns` | write | — | http_status |
| `workflow` | `workflow_campaign_delete` | `DELETE /workflow/campaigns/{campaign_uuid}` | write | — | http_status |
| `workflow` | `workflow_campaign_get` | `GET /workflow/campaigns/{campaign_uuid}` | read | — | http_status |
| `workflow` | `workflow_campaign_lead_import` | `POST /workflow/campaigns/{campaign_uuid}/leads` | write | — | http_status |
| `workflow` | `workflow_campaign_lead_list` | `GET /workflow/campaigns/{campaign_uuid}/leads` | read | cursor_param | http_status |
| `workflow` | `workflow_campaign_list` | `GET /workflow/campaigns` | read | cursor_param | http_status |
| `workflow` | `workflow_campaign_setting_change_list` | `GET /workflow/campaigns/{campaign_uuid}/setting-changes` | read | cursor_param | http_status |
| `workflow` | `workflow_campaign_status_update` | `PATCH /workflow/campaigns/{campaign_uuid}/status` | write | — | http_status |
| `workflow` | `workflow_campaign_update` | `PATCH /workflow/campaigns/{campaign_uuid}` | write | — | http_status |
| `workflow` | `workflow_lead_get` | `GET /workflow/leads/{lead_uuid}` | read | — | http_status |
| `workflow` | `workflow_template_create` | `POST /workflow/templates` | write | — | http_status |
| `workflow` | `workflow_template_draft_update` | `PUT /workflow/templates/{template_uuid}/draft` | write | — | http_status |
| `workflow` | `workflow_template_get` | `GET /workflow/templates/{template_uuid}` | read | — | http_status |
| `workflow` | `workflow_template_list` | `GET /workflow/templates` | read | cursor_param | http_status |
| `workflow` | `workflow_template_publish` | `POST /workflow/templates/{template_uuid}/publish` | write | — | http_status |
| `workflow` | `workflow_template_update` | `PATCH /workflow/templates/{template_uuid}` | write | — | http_status |

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `DELETE /scim/v2/Groups/{id}` | provisionnement SCIM 2.0 destiné à un fournisseur d'identité (type application/scim+json, Europe seulement) : hors des opérations d'un connecteur | réglages |
| `DELETE /scim/v2/Users/{id}` | provisionnement SCIM 2.0 destiné à un fournisseur d'identité (type application/scim+json, Europe seulement) : hors des opérations d'un connecteur | réglages |
| `DELETE /webhooks/{webhookId}` | webhooks : cycle de vie tenu en Rust à venir (ROADMAP), jamais par une opération seule | réglages |
| `GET /meets` | rend le code d'accès (pin) de chaque réunion : un secret ne passe jamais par la sortie d'une opération | réglages |
| `GET /scim/v2/Groups` | provisionnement SCIM 2.0 destiné à un fournisseur d'identité (type application/scim+json, Europe seulement) : hors des opérations d'un connecteur | réglages |
| `GET /scim/v2/Groups/{id}` | provisionnement SCIM 2.0 destiné à un fournisseur d'identité (type application/scim+json, Europe seulement) : hors des opérations d'un connecteur | réglages |
| `GET /scim/v2/ResourceTypes` | provisionnement SCIM 2.0 destiné à un fournisseur d'identité (type application/scim+json, Europe seulement) : hors des opérations d'un connecteur | réglages |
| `GET /scim/v2/Schemas` | provisionnement SCIM 2.0 destiné à un fournisseur d'identité (type application/scim+json, Europe seulement) : hors des opérations d'un connecteur | réglages |
| `GET /scim/v2/ServiceProviderConfig` | provisionnement SCIM 2.0 destiné à un fournisseur d'identité (type application/scim+json, Europe seulement) : hors des opérations d'un connecteur | réglages |
| `GET /scim/v2/Users` | provisionnement SCIM 2.0 destiné à un fournisseur d'identité (type application/scim+json, Europe seulement) : hors des opérations d'un connecteur | réglages |
| `GET /scim/v2/Users/{id}` | provisionnement SCIM 2.0 destiné à un fournisseur d'identité (type application/scim+json, Europe seulement) : hors des opérations d'un connecteur | réglages |
| `GET /webhooks` | rend les clés de signature des webhooks (signing_key, event_signing_keys) : un secret ne passe jamais par la sortie d'une opération | réglages |
| `GET /webhooks/{webhookId}` | rend les clés de signature du webhook (signing_key, event_signing_keys) : un secret ne passe jamais par la sortie d'une opération | réglages |
| `PATCH /conferences/{conferenceId}/pincode/{pincodeId}` | code d'accès (PIN) des participants d'une salle de conférence dans le chemin : un secret ne passe jamais par l'entrée d'une opération | réglages |
| `PATCH /scim/v2/Groups/{id}` | provisionnement SCIM 2.0 destiné à un fournisseur d'identité (type application/scim+json, Europe seulement) : hors des opérations d'un connecteur | réglages |
| `PATCH /scim/v2/Users/{id}` | provisionnement SCIM 2.0 destiné à un fournisseur d'identité (type application/scim+json, Europe seulement) : hors des opérations d'un connecteur | réglages |
| `PATCH /webhooks/signing-version` | rend les clés de signature des webhooks (signing_key, event_signing_keys) : un secret ne passe jamais par la sortie d'une opération | réglages |
| `PATCH /webhooks/{webhookId}/events` | rend les clés de signature du webhook (signing_key, event_signing_keys) : un secret ne passe jamais par la sortie d'une opération | réglages |
| `POST /cdn/download` | contenu d'un fichier du CDN (JSON, audio ou vidéo selon le fichier, sans limite de taille déclarée) : téléchargement non déclarable | réglages |
| `POST /contacts` | corps à deux formes pour deux effets (filtre : lecture ; création : écriture) : la lecture est servie par GET /contacts, la création à écrire à la main (ROADMAP) | réglages |
| `POST /empower/analytics` | réponse JSON ou CSV selon le champ output du corps : forme de sortie non déclarable | réglages |
| `POST /empower/upload/call` | corps multipart/form-data : fonction propre ou encodeur à écrire à la main | automatique |
| `POST /mcp` | point d'accès Model Context Protocol (JSON-RPC pour un client MCP), pas une opération de l'API | réglages |
| `POST /mcp/{token}` | clé d'API dans le chemin de l'adresse (token) : un secret ne passe jamais par l'entrée d'une opération | réglages |
| `POST /meets` | rend le code d'accès (pin) de la réunion créée : un secret ne passe jamais par la sortie d'une opération | réglages |
| `POST /meets/calendar` | rend le code d'accès (pin) de chaque réunion : un secret ne passe jamais par la sortie d'une opération | réglages |
| `POST /scim/v2/Groups` | provisionnement SCIM 2.0 destiné à un fournisseur d'identité (type application/scim+json, Europe seulement) : hors des opérations d'un connecteur | réglages |
| `POST /scim/v2/Groups/.search` | provisionnement SCIM 2.0 destiné à un fournisseur d'identité (type application/scim+json, Europe seulement) : hors des opérations d'un connecteur | réglages |
| `POST /scim/v2/Users` | provisionnement SCIM 2.0 destiné à un fournisseur d'identité (type application/scim+json, Europe seulement) : hors des opérations d'un connecteur | réglages |
| `POST /scim/v2/Users/.search` | provisionnement SCIM 2.0 destiné à un fournisseur d'identité (type application/scim+json, Europe seulement) : hors des opérations d'un connecteur | réglages |
| `POST /users` | dépréciée par Ringover (remplacée par POST /users/invite, reprise) | réglages |
| `POST /webhooks` | rend la clé de signature du webhook créé (signing_key) : abonnement tenu en Rust à venir (ROADMAP), jamais par une opération | réglages |
| `POST /workflow/campaigns/{campaign_uuid}/leads/csv` | corps text/csv : fonction propre ou encodeur à écrire à la main | automatique |
| `PUT /scim/v2/Groups/{id}` | provisionnement SCIM 2.0 destiné à un fournisseur d'identité (type application/scim+json, Europe seulement) : hors des opérations d'un connecteur | réglages |
| `PUT /scim/v2/Users/{id}` | provisionnement SCIM 2.0 destiné à un fournisseur d'identité (type application/scim+json, Europe seulement) : hors des opérations d'un connecteur | réglages |
| `PUT /webhooks/{webhookId}/events` | rend les clés de signature du webhook (signing_key, event_signing_keys) : un secret ne passe jamais par la sortie d'une opération | réglages |

## Écarts depuis la génération précédente

Version `0.1.1` (spécification `2.1.0`) : ajouts ou modifications compatibles.
* Modifiées : `blacklist_number_comment_update`, `blacklist_number_create`, `blacklist_number_delete`, `blacklist_number_list`, `call_archive`, `call_channel_archive`, `call_channel_recording_get`, `call_log_archive`, `campaign_call_list`, `campaign_call_list_mine`, `campaign_call_maxretry_update`, `campaign_call_number_column_create`, `campaign_call_number_column_delete`, `campaign_call_number_column_rename`, `campaign_call_number_column_switch`, `campaign_call_number_remove`, `campaign_call_number_update`, `campaign_call_rename`, `campaign_call_reset`, `campaign_call_script_update`, `campaign_call_start`, `campaign_call_start_date_update`, `campaign_call_stop`, `campaign_call_tag_clear`, `campaign_call_tag_remove`, `campaign_call_tag_replace`, `channel_dtmf_send`, `channel_hangup`, `channel_hold_toggle`, `channel_mute_toggle`, `channel_record_toggle`, `channel_transfer`, `contact_company_update`, `contact_delete`, `contact_firstname_update`, `contact_lastname_update`, `contact_number_add`, `contact_number_clear`, `contact_number_delete`, `contact_number_update`, `contact_shared_toggle`, `conversation_archive`, `conversation_archive_permanent`, `conversation_message_archive`, `conversation_message_archive_permanent`, `conversation_message_unarchive`, `conversation_purpose_set`, `conversation_rename`, `conversation_unarchive`, `empower_call_delete`, `empower_call_list`, `empower_flag_call_add`, `empower_flag_call_remove`, `group_free_access_toggle`, `group_user_add`, `group_user_remove`, `group_user_ring_duration_update`, `number_assign`, `sms_opt_in`, `sms_opt_out`, `tag_create`, `user_blacklist_number_comment_update`, `user_blacklist_number_create`, `user_blacklist_number_delete`, `user_blacklist_number_list`, `user_delete`, `user_planning_day_update`, `user_planning_update`, `user_profile_assign`, `user_snooze_set`, `whatsapp_message_send`, `whatsapp_template_delete`, `whatsapp_template_send`, `whatsapp_template_update`

## Points à relire

- [x] `auth` : moyens bearer : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai team_get ; « qui suis-je » absent
- [x] `cases` : textes d'exemple remplacés par des textes fictifs ([cases.replace]) : 14
- [x] `core` : règle manquante du Core (signalée au CTO, non ajoutée) : uuid en texte (la règle uuid du Core n'accepte qu'un UUID natif) : remplacé par regex
- [x] `effects` : POST /calls : effet read imposé par les réglages ; POST /calls/current : effet read imposé par les réglages ; POST /empower/call : effet read imposé par les réglages ; POST /empower/logs/calls : effet read imposé par les réglages ; POST /tasks/team : effet read imposé par les réglages ; POST /whatsapp/conversations : effet read imposé par les réglages
- [x] `excluded` : exclusions automatiques à confirmer (ou opérations à écrire à la main) : POST /empower/upload/call, POST /workflow/campaigns/{campaign_uuid}/leads/csv
- [x] `i18n` : clés lyxal_i18n connect.ringover.name, connect.ringover.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `license` : licence de la spécification : propriétaire (« Proprietary – Contact us for usage terms », https://www.ringover.com/contact) : non recopiée dans le dépôt, lue pour les noms, chemins et schémas
- [x] `output` : 69 succès dont la description ne dit pas le contenu, rendus tels quels sauf une page HTML (output.format any) : blacklist_number_comment_update, blacklist_number_create, blacklist_number_delete, call_archive, call_channel_archive, call_channel_recording_get, call_log_archive, campaign_call_maxretry_update, campaign_call_number_column_create, campaign_call_number_column_delete, campaign_call_number_column_rename, campaign_call_number_column_switch, campaign_call_number_remove, campaign_call_number_update, campaign_call_rename, campaign_call_reset, campaign_call_script_update, campaign_call_start, campaign_call_start_date_update, campaign_call_stop, campaign_call_tag_clear, campaign_call_tag_remove, campaign_call_tag_replace, channel_dtmf_send, channel_hangup, channel_hold_toggle, channel_mute_toggle, channel_record_toggle, channel_transfer, contact_company_update, contact_delete, contact_firstname_update, contact_lastname_update, contact_number_add, contact_number_clear, contact_number_delete, contact_number_update, contact_shared_toggle, conversation_archive, conversation_archive_permanent, conversation_message_archive, conversation_message_archive_permanent, conversation_message_unarchive, conversation_purpose_set, conversation_rename, conversation_unarchive, empower_call_delete, empower_flag_call_add, empower_flag_call_remove, group_free_access_toggle, group_user_add, group_user_remove, group_user_ring_duration_update, number_assign, sms_opt_in, sms_opt_out, tag_create, user_blacklist_number_comment_update, user_blacklist_number_create, user_blacklist_number_delete, user_delete, user_planning_day_update, user_planning_update, user_profile_assign, user_snooze_set, whatsapp_message_send, whatsapp_template_delete, whatsapp_template_send, whatsapp_template_update ; conversation_message_list : réponse entière (conversation_id, creation_date, is_archived, is_sms_write, last_id_returned_setted, name… à côté de message_list) ; empower_call_summary_get : réponse entière (recap à côté de summary) ; user_planning_list : réponse entière (is_planning, is_snoozed, planning_enable, tz_identifier, tz_now à côté de time_ranges)
- [x] `pagination` : 5 listes sans maximum connu de taille de page, terminées sur une page vide : blacklist_number_list, campaign_call_list, campaign_call_list_mine, empower_call_list, user_blacklist_number_list ; call_current_list : liste sans pagination reconnue (none) ; call_search : liste sans pagination reconnue (none) ; call_survey_list : liste sans pagination reconnue (none) ; conference_list : liste sans pagination reconnue (none) ; empower_log_call_search : liste sans pagination reconnue (none) ; ivr_list : liste sans pagination reconnue (none) ; ivr_scenario_list : liste sans pagination reconnue (none) ; meet_session_list : liste sans pagination reconnue (none) ; meet_today_list : liste sans pagination reconnue (none) ; number_list : liste sans pagination reconnue (none) ; presence_list : liste sans pagination reconnue (none) ; scenario_list : liste sans pagination reconnue (none) ; tag_list : liste sans pagination reconnue (none) ; user_list : liste sans pagination reconnue (none) ; whatsapp_conversation_list : liste sans pagination reconnue (none) ; whatsapp_conversation_message_list : liste sans pagination reconnue (none)
- [x] `rate_limit` : débit déclaré : {"per_second": 2} (documentation du service) et limites des réponses (4 Mio)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : blacklist_number_delete, call_archive, call_channel_archive, call_log_archive, callback_create, campaign_call_group_remove, campaign_call_number_column_delete, campaign_call_number_remove, campaign_call_reset, campaign_call_start, campaign_call_tag_clear, campaign_call_tag_remove, campaign_call_user_remove, channel_dtmf_send, channel_hangup, channel_transfer, contact_delete, contact_number_clear, contact_number_delete, conversation_archive_permanent, conversation_message_archive_permanent, empower_call_delete, empower_flag_call_remove, group_user_remove, ivr_callback_create, number_assign, sms_one_way_send, sms_send, user_blacklist_number_delete, user_delete, user_invite, whatsapp_message_send, whatsapp_template_delete, whatsapp_template_send, workflow_campaign_delete, workflow_campaign_lead_import, workflow_campaign_status_update
- [x] `webhooks` : webhooks lus (vérification, poignée de main et cycle de vie à écrire à la main, CONNECTORS.md §14) : call_answered, call_comments_updated, call_hangup, call_missed, call_record_available, call_ringing, call_tags_updated, call_voicemail, call_voicemail_available, contact, contact_search, empower, ivr_response_code, message, smart_routing, sms_delivery_receipt, summary_available, transcription_available
