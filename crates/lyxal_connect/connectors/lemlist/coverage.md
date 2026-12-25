# Couverture du connecteur `lemlist`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : lemlist API, version `1.0.0` (OpenAPI 3.0.0)
* Empreinte de la spécification : `sha256:db87053a05bc3cfb999042095ab2066e96cfe9d0aa3c1b45fb153cacb3c6a371`
* Source : https://developer.lemlist.com/api-reference/openapi/v2.json (description OpenAPI 3.0 « lemlist API » 1.0.0, téléchargée le 2026-12-24)
* Licence de la spécification : aucune licence déclarée par la description : non recopiée dans le dépôt, lue pour les noms, chemins et schémas
* Version du connecteur : `0.1.0`
* Opérations : 204 générées, 75 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `activities` | `activity_list` | `GET /activities` | read | offset_limit | http_status |
| `activities` | `activity_recording_delete` | `DELETE /activities/{activityId}/recording-transcript` | write | — | success_code |
| `activities` | `call_status_list` | `GET /call-statuses` | read | — | http_status |
| `activities` | `task_create` | `POST /tasks` | write | — | http_status |
| `activities` | `task_filter_list` | `GET /v2/tasks/filters` | read | — | http_status |
| `activities` | `task_ignore` | `POST /tasks/ignore` | write | — | http_status |
| `activities` | `task_search` | `GET /v2/tasks` | read | page_number | http_status |
| `activities` | `task_update` | `PATCH /tasks` | write | — | http_status |
| `campaigns` | `campaign_archive` | `POST /campaigns/{campaignId}/archive` | write | — | http_status |
| `campaigns` | `campaign_check_list` | `GET /campaigns/{campaignId}/statutes` | read | — | http_status |
| `campaigns` | `campaign_create` | `POST /campaigns` | write | — | http_status |
| `campaigns` | `campaign_duplicate` | `POST /campaigns/{campaignId}/duplicate` | write | — | http_status |
| `campaigns` | `campaign_get` | `GET /campaigns/{campaignId}` | read | — | http_status |
| `campaigns` | `campaign_lead_export` | `GET /v2/campaigns/{campaignId}/export/leads` | read | — | http_status |
| `campaigns` | `campaign_list` | `GET /campaigns` | read | — | http_status |
| `campaigns` | `campaign_pause` | `POST /campaigns/{campaignId}/pause` | write | — | http_status |
| `campaigns` | `campaign_report_list` | `GET /campaigns/reports` | read | — | http_status |
| `campaigns` | `campaign_schedule_associate` | `POST /campaigns/{campaignId}/schedules/{scheduleId}` | write | — | http_status |
| `campaigns` | `campaign_schedule_list` | `GET /campaigns/{campaignId}/schedules/` | read | — | http_status |
| `campaigns` | `campaign_sender_add` | `POST /campaigns/{campaignId}/senders` | write | — | http_status |
| `campaigns` | `campaign_sender_exclusion_list` | `GET /campaigns/{campaignId}/dynamic-sender-exclusions` | read | — | http_status |
| `campaigns` | `campaign_sender_exclusion_replace` | `PUT /campaigns/{campaignId}/dynamic-sender-exclusions` | write | — | http_status |
| `campaigns` | `campaign_sender_list` | `GET /campaigns/{campaignId}/senders` | read | — | http_status |
| `campaigns` | `campaign_sender_remove` | `DELETE /campaigns/{campaignId}/senders/{userId}` | write | — | http_status |
| `campaigns` | `campaign_sender_replace` | `PUT /campaigns/{campaignId}/senders` | write | — | http_status |
| `campaigns` | `campaign_sender_update` | `PATCH /campaigns/{campaignId}/senders/{userId}` | write | — | http_status |
| `campaigns` | `campaign_settings_get` | `GET /campaigns/{campaignId}/settings` | read | — | http_status |
| `campaigns` | `campaign_settings_update` | `PATCH /campaigns/{campaignId}/settings` | write | — | http_status |
| `campaigns` | `campaign_start` | `POST /campaigns/{campaignId}/start` | write | — | http_status |
| `campaigns` | `campaign_stats_batch` | `POST /v2/campaigns/stats/batch` | read | — | http_status |
| `campaigns` | `campaign_stats_get` | `GET /v2/campaigns/{campaignId}/stats` | read | — | http_status |
| `campaigns` | `campaign_step_skip` | `POST /campaigns/{campaignId}/steps/{stepId}/skip` | write | — | http_status |
| `campaigns` | `campaign_unarchive` | `POST /campaigns/{campaignId}/unarchive` | write | — | http_status |
| `campaigns` | `campaign_update` | `PATCH /campaigns/{campaignId}` | write | — | http_status |
| `campaigns` | `schedule_create` | `POST /schedules` | write | — | http_status |
| `campaigns` | `schedule_delete` | `DELETE /schedules/{scheduleId}` | write | — | http_status |
| `campaigns` | `schedule_get` | `GET /schedules/{scheduleId}` | read | — | http_status |
| `campaigns` | `schedule_list` | `GET /schedules` | read | — | http_status |
| `campaigns` | `schedule_update` | `PATCH /schedules/{scheduleId}` | write | — | http_status |
| `campaigns` | `sender_list` | `GET /senders` | read | — | http_status |
| `campaigns` | `team_sender_exclusion_list` | `GET /team/dynamic-sender-exclusions` | read | — | http_status |
| `campaigns` | `team_sender_exclusion_replace` | `PUT /team/dynamic-sender-exclusions` | write | — | http_status |
| `companies` | `company_crm_connect` | `POST /companies/crm/search-and-connect` | write | — | success_code |
| `companies` | `company_crm_create` | `POST /companies/crm/create` | write | — | success_code |
| `companies` | `company_delete` | `DELETE /companies/{companyId}` | write | — | success_code |
| `companies` | `company_get` | `GET /companies/{companyId}` | read | — | http_status |
| `companies` | `company_list` | `GET /companies` | read | offset_limit | http_status |
| `companies` | `company_list_create` | `POST /companies/lists` | write | — | http_status |
| `companies` | `company_list_entities_update` | `POST /companies/lists/{listId}/entities` | write | — | http_status |
| `companies` | `company_list_list` | `GET /companies/lists` | read | — | http_status |
| `companies` | `company_note_create` | `POST /companies/{companyId}/notes` | write | — | http_status |
| `companies` | `company_note_list` | `GET /companies/{companyId}/notes` | read | page_number | http_status |
| `companies` | `company_save` | `POST /companies` | write | — | success_code |
| `contacts` | `contact_crm_connect` | `POST /contacts/crm/search-and-connect` | write | — | success_code |
| `contacts` | `contact_crm_create` | `POST /contacts/crm/create` | write | — | success_code |
| `contacts` | `contact_delete` | `DELETE /contacts/{idOrEmail}` | write | — | success_code |
| `contacts` | `contact_filter_list` | `GET /v2/contacts/filters` | read | — | http_status |
| `contacts` | `contact_get` | `GET /contacts/{idOrEmail}` | read | — | http_status |
| `contacts` | `contact_list_create` | `POST /contacts/lists` | write | — | http_status |
| `contacts` | `contact_list_entities_update` | `POST /contacts/lists/{listId}/entities` | write | — | http_status |
| `contacts` | `contact_list_list` | `GET /contacts/lists` | read | — | http_status |
| `contacts` | `contact_note_create` | `POST /contacts/{idOrEmail}/notes` | write | — | http_status |
| `contacts` | `contact_note_list` | `GET /contacts/{idOrEmail}/notes` | read | page_number | http_status |
| `contacts` | `contact_save` | `POST /contacts` | write | — | success_code |
| `contacts` | `contact_search` | `GET /v2/contacts` | read | offset_limit | http_status |
| `contacts` | `crm_log_list` | `GET /v2/crm/logs` | read | page_number | http_status |
| `deliverability` | `deliverability_alert_create` | `POST /deliverability/alerts` | write | — | http_status |
| `deliverability` | `deliverability_alert_delete` | `DELETE /deliverability/alerts/{alertId}` | write | — | http_status |
| `deliverability` | `deliverability_alert_get` | `GET /deliverability/alerts/{alertId}` | read | — | http_status |
| `deliverability` | `deliverability_alert_list` | `GET /deliverability/alerts` | read | — | http_status |
| `deliverability` | `deliverability_alert_update` | `PATCH /deliverability/alerts/{alertId}` | write | — | http_status |
| `deliverability` | `deliverability_incident_list` | `GET /deliverability/incidents` | read | offset_limit | http_status |
| `deliverability` | `self_recovery_config_get` | `GET /self-recovery/config` | read | — | http_status |
| `deliverability` | `self_recovery_config_update` | `PATCH /self-recovery/config` | write | — | http_status |
| `deliverability` | `self_recovery_history_list` | `GET /self-recovery/history` | read | offset_limit | http_status |
| `deliverability` | `sender_picture_status_list` | `GET /sender-picture/mailboxes` | read | — | http_status |
| `deliverability` | `sender_picture_sync` | `POST /sender-picture/sync` | write | — | http_status |
| `deliverability` | `warmup_error_list` | `GET /warmup/errors` | read | — | http_status |
| `deliverability` | `warmup_pause` | `POST /warmup/{userMailboxId}/pause` | write | — | success_code |
| `deliverability` | `warmup_settings_get` | `GET /warmup/{userMailboxId}/settings` | read | — | http_status |
| `deliverability` | `warmup_settings_update` | `PATCH /warmup/{userMailboxId}/settings` | write | — | success_code |
| `deliverability` | `warmup_start` | `POST /warmup/{userMailboxId}/start` | write | — | success_code |
| `enrichment` | `enrichment_create` | `POST /enrich` | write | — | http_status |
| `enrichment` | `enrichment_get` | `GET /enrich/{enrichId}` | read | — | http_status |
| `enrichment` | `enrichment_provider_list` | `GET /v2/enrichments/providers` | read | — | http_status |
| `enrichment` | `enrichment_waterfall_create` | `POST /v2/enrichments/waterfalls` | write | — | http_status |
| `enrichment` | `enrichment_waterfall_delete` | `DELETE /v2/enrichments/waterfalls/{waterfallId}` | write | — | http_status |
| `enrichment` | `enrichment_waterfall_get` | `GET /v2/enrichments/waterfalls/{waterfallId}` | read | — | http_status |
| `enrichment` | `enrichment_waterfall_list` | `GET /v2/enrichments/waterfalls` | read | — | http_status |
| `enrichment` | `enrichment_waterfall_reset` | `PUT /v2/enrichments/waterfalls/{waterfallId}/reset` | write | — | http_status |
| `enrichment` | `enrichment_waterfall_update` | `PATCH /v2/enrichments/waterfalls/{waterfallId}` | write | — | http_status |
| `enrichment` | `lead_enrich` | `POST /leads/{leadId}/enrich` | write | — | http_status |
| `inbox` | `inbox_conversation_label_attach` | `POST /inbox/conversations/labels/{contactId}` | write | — | success_code |
| `inbox` | `inbox_conversation_label_remove` | `DELETE /inbox/conversations/labels/{contactId}` | write | — | success_code |
| `inbox` | `inbox_conversation_list` | `GET /inbox` | read | page_number | http_status |
| `inbox` | `inbox_draft_delete` | `DELETE /inbox/{contactId}/drafts/{draftId}` | write | — | success_code |
| `inbox` | `inbox_draft_list` | `GET /inbox/{contactId}/drafts` | read | — | http_status |
| `inbox` | `inbox_email_send` | `POST /inbox/email` | write | — | success_code |
| `inbox` | `inbox_label_create` | `POST /inbox/labels` | write | — | http_status |
| `inbox` | `inbox_label_get` | `GET /inbox/labels/{labelId}` | read | — | http_status |
| `inbox` | `inbox_label_list` | `GET /inbox/labels` | read | — | http_status |
| `inbox` | `inbox_linkedin_send` | `POST /inbox/linkedin` | write | — | success_code |
| `inbox` | `inbox_message_list` | `GET /inbox/{contactId}` | read | offset_limit | http_status |
| `inbox` | `inbox_sms_send` | `POST /inbox/sms` | write | — | success_code |
| `inbox` | `inbox_whatsapp_send` | `POST /inbox/whatsapp` | write | — | success_code |
| `leads` | `campaign_lead_create` | `POST /campaigns/{campaignId}/leads/` | write | — | http_status |
| `leads` | `campaign_lead_delete` | `DELETE /campaigns/{campaignId}/leads/{leadId}` | write | — | http_status |
| `leads` | `campaign_lead_import` | `POST /campaigns/{campaignId}/leads/import` | write | — | success_code |
| `leads` | `campaign_lead_list` | `GET /campaigns/{campaignId}/leads/` | read | offset_limit | http_status |
| `leads` | `campaign_lead_mark_interested` | `POST /campaigns/{campaignId}/leads/{leadIdOrEmail}/interested` | write | — | http_status |
| `leads` | `campaign_lead_mark_not_interested` | `POST /campaigns/{campaignId}/leads/{leadIdOrEmail}/notinterested` | write | — | http_status |
| `leads` | `campaign_lead_unsubscribe` | `DELETE /campaigns/{campaignId}/leads/{email}` | write | — | http_status |
| `leads` | `campaign_lead_update` | `PATCH /campaigns/{campaignId}/leads/{leadId}` | write | — | http_status |
| `leads` | `crm_filter_list` | `GET /crm/filters` | read | — | http_status |
| `leads` | `lead_end` | `POST /leads/end/{leadIdOrEmail}` | write | — | http_status |
| `leads` | `lead_find` | `GET /leads` | read | — | http_status |
| `leads` | `lead_get_by_email` | `GET /leads/{email}` | read | — | http_status |
| `leads` | `lead_launch` | `POST /leads/review/{leadId}` | write | — | success_code |
| `leads` | `lead_mark_interested` | `POST /leads/interested/{leadIdOrEmail}` | write | — | http_status |
| `leads` | `lead_mark_not_interested` | `POST /leads/notinterested/{leadIdOrEmail}` | write | — | http_status |
| `leads` | `lead_pause` | `POST /leads/pause/{leadId}` | write | — | http_status |
| `leads` | `lead_resume` | `POST /leads/start/{leadId}` | write | — | success_code |
| `leads` | `lead_step_personalization_reset` | `DELETE /campaigns/{campaignId}/leads/{leadIdOrEmail}/steps/{stepId}/personalization` | write | — | http_status |
| `leads` | `lead_step_personalize` | `PUT /campaigns/{campaignId}/leads/{leadIdOrEmail}/steps/{stepId}/personalization` | write | — | http_status |
| `people_database` | `async_operation_get` | `GET /async-operations/{asyncOperationId}` | read | — | http_status |
| `people_database` | `database_company_search` | `POST /database/companies` | read | — | http_status |
| `people_database` | `database_filter_list` | `GET /database/filters` | read | — | http_status |
| `people_database` | `database_people_push` | `POST /contacts/push-from-people-database` | write | — | http_status |
| `people_database` | `database_people_search` | `POST /database/people` | read | — | http_status |
| `people_database` | `database_persona_create` | `POST /database/personas` | write | — | http_status |
| `people_database` | `database_persona_delete` | `DELETE /database/personas/{personaId}` | write | — | http_status |
| `people_database` | `database_persona_list` | `GET /database/personas` | read | — | http_status |
| `people_database` | `database_post_engager_search` | `POST /database/people/linkedin-post-engagement` | read | — | http_status |
| `people_database` | `database_saved_search_create` | `POST /database/saved-searches` | write | — | http_status |
| `people_database` | `database_saved_search_delete` | `DELETE /database/saved-searches/{savedSearchId}` | write | — | http_status |
| `people_database` | `database_saved_search_get` | `GET /database/saved-searches/{savedSearchId}` | read | — | http_status |
| `people_database` | `database_saved_search_list` | `GET /database/saved-searches` | read | — | http_status |
| `people_database` | `database_saved_search_update` | `PATCH /database/saved-searches/{savedSearchId}` | write | — | http_status |
| `sequences` | `campaign_sequence_list` | `GET /campaigns/{campaignId}/sequences` | read | — | http_status |
| `sequences` | `sequence_step_create` | `POST /sequences/{sequenceId}/steps` | write | — | http_status |
| `sequences` | `sequence_step_delete` | `DELETE /sequences/{sequenceId}/steps/{stepId}` | write | — | success_code |
| `sequences` | `sequence_step_update` | `PATCH /sequences/{sequenceId}/steps/{stepId}` | write | — | http_status |
| `sequences` | `step_ab_test_create` | `POST /sequences/{sequenceId}/steps/{stepId}/ab-test` | write | — | http_status |
| `sequences` | `step_ab_test_delete` | `DELETE /sequences/{sequenceId}/steps/{stepId}/ab-test` | write | — | success_code |
| `sequences` | `step_ab_test_get` | `GET /sequences/{sequenceId}/steps/{stepId}/ab-test` | read | — | http_status |
| `sequences` | `step_ab_test_update` | `PATCH /sequences/{sequenceId}/steps/{stepId}/ab-test` | write | — | http_status |
| `sequences` | `step_ab_test_winner_select` | `POST /sequences/{sequenceId}/steps/{stepId}/ab-test/winner` | write | — | http_status |
| `sequences` | `step_branch_create` | `POST /sequences/{sequenceId}/steps/{stepId}/branches` | write | — | http_status |
| `sequences` | `step_branch_delete` | `DELETE /sequences/{sequenceId}/steps/{stepId}/branches/{branchSequenceId}` | write | — | success_code |
| `sequences` | `step_branch_list` | `GET /sequences/{sequenceId}/steps/{stepId}/branches` | read | — | http_status |
| `sequences` | `step_branch_reorder` | `PATCH /sequences/{sequenceId}/steps/{stepId}/branches` | write | — | http_status |
| `sequences` | `step_branch_update` | `PATCH /sequences/{sequenceId}/steps/{stepId}/branches/{branchSequenceId}` | write | — | http_status |
| `sequences` | `step_sender_get` | `GET /sequences/{sequenceId}/steps/{stepId}/sender` | read | — | http_status |
| `sequences` | `step_sender_remove` | `DELETE /sequences/{sequenceId}/steps/{stepId}/sender` | write | — | http_status |
| `sequences` | `step_sender_set` | `PUT /sequences/{sequenceId}/steps/{stepId}/sender` | write | — | http_status |
| `signals` | `campaign_signal_trigger_add` | `POST /campaigns/{campaignId}/triggers/watch-lists` | write | — | http_status |
| `signals` | `campaign_signal_trigger_remove` | `DELETE /campaigns/{campaignId}/triggers/watch-lists/{watchListId}` | write | — | http_status |
| `signals` | `external_signal_push` | `POST /watchlist/{watchListId}/external-signals` | write | — | success_code |
| `signals` | `signal_agent_create` | `POST /watchlist` | write | — | http_status |
| `signals` | `signal_agent_crm_list_monitor` | `POST /watchlist/crm-lists` | write | — | http_status |
| `signals` | `signal_agent_delete` | `DELETE /watchlist` | write | — | http_status |
| `signals` | `signal_agent_history_list` | `GET /watchlist/history` | read | page_number | http_status |
| `signals` | `signal_agent_list` | `GET /watchlist` | read | page_number | http_status |
| `signals` | `signal_agent_update` | `PATCH /watchlist` | write | — | http_status |
| `signals` | `signal_filter_list` | `GET /watchlist/filters` | read | — | http_status |
| `signals` | `signal_filter_value_list` | `GET /watchlist/filter-values` | read | — | http_status |
| `signals` | `signal_list` | `GET /watchlist/signals` | read | page_number | http_status |
| `signals` | `signal_mark` | `PUT /watchlist/signals` | write | — | http_status |
| `signals` | `signal_profile_view_member_list` | `GET /watchlist/linkedin-profile-views/members` | read | — | http_status |
| `signals` | `signal_type_list` | `GET /watchlist/library` | read | — | http_status |
| `team` | `field_delete` | `DELETE /fields/{entity}/{name}` | write | — | success_code |
| `team` | `field_list` | `GET /fields` | read | — | http_status |
| `team` | `field_save` | `POST /fields` | write | — | success_code |
| `team` | `team_credits_get` | `GET /team/credits` | read | — | http_status |
| `team` | `team_crm_user_list` | `GET /team/crmUsers` | read | — | http_status |
| `team` | `team_role_list` | `GET /team/roles` | read | — | http_status |
| `team` | `team_sender_list` | `GET /team/senders` | read | — | http_status |
| `team` | `user_channel_list` | `GET /user/channels` | read | — | http_status |
| `team` | `user_get` | `GET /users/{userId}` | read | — | http_status |
| `team` | `user_group_create` | `POST /v2/user-groups` | write | — | http_status |
| `team` | `user_group_delete` | `DELETE /v2/user-groups/{userGroupId}` | write | — | http_status |
| `team` | `user_group_get` | `GET /v2/user-groups/{userGroupId}` | read | — | http_status |
| `team` | `user_group_list` | `GET /v2/user-groups` | read | — | http_status |
| `team` | `user_group_members_update` | `POST /v2/user-groups/{userGroupId}/members` | write | — | http_status |
| `team` | `user_group_update` | `PATCH /v2/user-groups/{userGroupId}` | write | — | http_status |
| `team` | `user_language_update` | `PATCH /users/{userId}/language` | write | — | http_status |
| `team` | `user_linkedin_limits_update` | `PATCH /users/{userId}/linkedin-limits` | write | — | http_status |
| `team` | `user_sending_settings_get` | `GET /user/sending-settings` | read | — | http_status |
| `team` | `user_sending_settings_update` | `PATCH /user/sending-settings` | write | — | success_code |
| `team` | `user_signature_get` | `GET /users/{userId}/signature` | read | — | http_status |
| `team` | `user_signature_update` | `PATCH /users/{userId}/signature` | write | — | http_status |
| `templates` | `message_template_get` | `GET /message-templates/{templateId}` | read | — | http_status |
| `templates` | `message_template_list` | `GET /message-templates` | read | page_number | http_status |
| `templates` | `message_template_tag_list` | `GET /message-templates/tags` | read | page_number | http_status |
| `templates` | `snippet_get` | `GET /snippets/{snippetId}` | read | — | http_status |
| `templates` | `snippet_list` | `GET /snippets` | read | page_number | http_status |
| `unsubscribes` | `unsubscribe_contact_create` | `POST /v2/unsubscribes/contacts/{contactId}` | write | — | http_status |
| `unsubscribes` | `unsubscribe_contact_delete` | `DELETE /v2/unsubscribes/contacts/{contactId}` | write | — | http_status |
| `unsubscribes` | `unsubscribe_contact_get` | `GET /v2/unsubscribes/contacts/{contactId}` | read | — | http_status |
| `unsubscribes` | `unsubscribe_variable_bulk_create` | `POST /v2/unsubscribes/variables` | write | — | http_status |
| `unsubscribes` | `unsubscribe_variable_create` | `POST /v2/unsubscribes/variables/{value}` | write | — | http_status |
| `unsubscribes` | `unsubscribe_variable_delete` | `DELETE /v2/unsubscribes/variables/{value}` | write | — | http_status |
| `unsubscribes` | `unsubscribe_variable_get` | `GET /v2/unsubscribes/variables/{value}` | read | — | http_status |
| `unsubscribes` | `unsubscribe_variable_list` | `GET /v2/unsubscribes/variables` | read | offset_limit | http_status |

Écrites à la main et gardées : `team_whoami`.

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `DELETE /campaigns/{campaignId}/leads/` | description sans paramètre qui désigne le prospect : même route que campaign_lead_unsubscribe | réglages |
| `DELETE /hooks/{hookId}` | webhooks : la création reçoit le secret de signature (secret) et la liste rend les adresses de rappel ; un secret ne passe jamais par une opération | réglages |
| `DELETE /leads/{leadId}/variables` | variables personnalisées passées en paramètres de requête à noms libres (customField1 à 3 ne sont que des exemples) : aucune liaison déclarée ne porte un nom libre (besoin signalé) | réglages |
| `DELETE /overview-boards` | tableaux de bord de l'application (affichage) : hors du périmètre | réglages |
| `DELETE /user/email-accounts/{emailAccountId}` | comptes d'envoi : suite de la connexion d'une boîte (exclue) | réglages |
| `DELETE /v2/enrichments/providers/{providerId}/connection` | suite de la connexion d'un fournisseur d'enrichissement (exclue) | réglages |
| `DELETE /views/{viewId}` | vues de l'application (affichage des tableaux) : hors du périmètre | réglages |
| `GET /calls/{id}` | appels : rend les adresses de l'enregistrement et de la transcription (recordingUrl, transcriptUrl), adresses signées | réglages |
| `GET /campaigns/{campaignId}/export/leads` | dépréciée par la spécification | automatique |
| `GET /campaigns/{campaignId}/export/start` | export des statistiques en fichier : rend un jeton de téléchargement et une adresse signée ; un secret ne passe jamais par une opération | réglages |
| `GET /campaigns/{campaignId}/export/{exportId}/status` | export des statistiques en fichier : rend l'adresse signée du fichier ; un secret ne passe jamais par une opération | réglages |
| `GET /contact-sourcing` | suite de POST /contact-sourcing (exclue) | réglages |
| `GET /contacts` | dépréciée par la spécification | automatique |
| `GET /contacts/export` | export en fichier CSV seulement (contact_search rend les mêmes lignes en JSON) | réglages |
| `GET /database/companies/export` | export en fichier CSV seulement (database_company_search rend les mêmes lignes en JSON) | réglages |
| `GET /database/people/export` | export en fichier CSV seulement (database_people_search rend les mêmes lignes en JSON) | réglages |
| `GET /domains-core/mailboxes` | achat de noms de domaine et de boîtes (facturation du compte) : hors du périmètre | réglages |
| `GET /domains-core/team-domains` | achat de noms de domaine et de boîtes (facturation du compte) : hors du périmètre | réglages |
| `GET /duplicates` | doublons : bêta fermée (403 hors des équipes inscrites) | réglages |
| `GET /duplicates/counts` | doublons : bêta fermée (403 hors des équipes inscrites) | réglages |
| `GET /duplicates/merge/{batchId}` | doublons : bêta fermée (403 hors des équipes inscrites) | réglages |
| `GET /hooks` | webhooks : la création reçoit le secret de signature (secret) et la liste rend les adresses de rappel ; un secret ne passe jamais par une opération | réglages |
| `GET /inbox/{contactId}/drafts/{draftId}` | brouillons : rend les adresses signées des pièces jointes | réglages |
| `GET /lemwarm/errors` | dépréciée par la spécification | automatique |
| `GET /lemwarm/{userMailboxId}/settings` | dépréciée par la spécification | automatique |
| `GET /overview-boards` | tableaux de bord de l'application (affichage) : hors du périmètre | réglages |
| `GET /overview-boards/widgets` | tableaux de bord de l'application (affichage) : hors du périmètre | réglages |
| `GET /tasks` | dépréciée par la spécification | automatique |
| `GET /team` | rend les webhooks de l'équipe avec leurs adresses de rappel (hooks[].targetUrl) : remplacée par team_whoami, écrite à la main, qui ne rend que l'identifiant et le nom de l'équipe | réglages |
| `GET /v2/reports/dashboards` | tableaux de bord de l'application (affichage) : hors du périmètre | réglages |
| `GET /v2/unsubscribes/exports/contacts` | export en fichier CSV par défaut, sans liste JSON paginée équivalente : l'état d'un contact se lit par unsubscribe_contact_get | réglages |
| `GET /v2/unsubscribes/exports/variables` | export en fichier CSV par défaut (unsubscribe_variable_list rend les mêmes lignes en JSON) | réglages |
| `GET /views` | vues de l'application (affichage des tableaux) : hors du périmètre | réglages |
| `GET /views/fields` | vues de l'application (affichage des tableaux) : hors du périmètre | réglages |
| `PATCH /calls/{id}` | appels : reçoit et rend les adresses de l'enregistrement et de la transcription (recordingUrl, transcriptUrl), adresses signées | réglages |
| `PATCH /domains-core/mailboxes/{mailboxId}` | achat de noms de domaine et de boîtes (facturation du compte) : hors du périmètre | réglages |
| `PATCH /inbox/{contactId}/drafts/{draftId}` | brouillons : pièces jointes par adresses de fichiers (attachments[].url), rendues signées | réglages |
| `PATCH /leads/{leadId}/variables` | variables personnalisées passées en paramètres de requête à noms libres (customField1 à 3 ne sont que des exemples) : aucune liaison déclarée ne porte un nom libre (besoin signalé) | réglages |
| `PATCH /lemwarm/{userMailboxId}/settings` | dépréciée par la spécification | automatique |
| `PATCH /views/{viewId}` | vues de l'application (affichage des tableaux) : hors du périmètre | réglages |
| `POST /calls` | appels : reçoit et rend les adresses de l'enregistrement et de la transcription (recordingUrl, transcriptUrl), adresses signées | réglages |
| `POST /campaigns/{campaignId}/abm-leads` | bêta, réponse non décrite | réglages |
| `POST /campaigns/{campaignId}/leads/{leadIdOrEmail}/steps/{stepId}/skip` | dépréciée par la spécification | automatique |
| `POST /campaigns/{campaignId}/steps/{stepId}/skip-for-leads` | réponse 2xx qui range les prospects refusés ou introuvables par courriel (notFound, notEligible) : un refus serait annoncé comme un succès, et son motif est une donnée personnelle | réglages |
| `POST /companies/merge` | fusion par lots dont le 2xx n'annonce pas la fin (remainingIds à renvoyer, « success » vrai avant la fin) : un succès partiel serait annoncé comme complet | réglages |
| `POST /companies/{companyId}/engage` | bêta, réponse non décrite | réglages |
| `POST /contact-sourcing` | réponse 2xx qui porte une erreur par entreprise (errors) sans résultat d'ensemble : un refus serait annoncé comme un succès | réglages |
| `POST /contact-sourcing/contacts` | suite de POST /contact-sourcing (exclue) | réglages |
| `POST /contacts/merge` | fusion par lots dont le 2xx n'annonce pas la fin (remainingIds à renvoyer, « success » vrai avant la fin) : un succès partiel serait annoncé comme complet | réglages |
| `POST /domains-core/purchase` | achat de noms de domaine et de boîtes (facturation du compte) : hors du périmètre | réglages |
| `POST /domains-core/search` | achat de noms de domaine et de boîtes (facturation du compte) : hors du périmètre | réglages |
| `POST /domains-core/{domainId}/mailboxes` | achat de noms de domaine et de boîtes (facturation du compte) : hors du périmètre | réglages |
| `POST /duplicates/dismiss` | doublons : bêta fermée (403 hors des équipes inscrites) | réglages |
| `POST /duplicates/merge` | doublons : bêta fermée (403 hors des équipes inscrites) | réglages |
| `POST /hooks` | webhooks : la création reçoit le secret de signature (secret) et la liste rend les adresses de rappel ; un secret ne passe jamais par une opération | réglages |
| `POST /inbox/{contactId}/drafts` | brouillons : pièces jointes par adresses de fichiers (attachments[].url), rendues signées | réglages |
| `POST /leads/audio` | corps multipart/form-data : fonction propre ou encodeur à écrire à la main | automatique |
| `POST /leads/{leadId}/variables` | variables personnalisées passées en paramètres de requête à noms libres (customField1 à 3 ne sont que des exemples) : aucune liaison déclarée ne porte un nom libre (besoin signalé) | réglages |
| `POST /lemwarm/{userMailboxId}/pause` | dépréciée par la spécification | automatique |
| `POST /lemwarm/{userMailboxId}/start` | dépréciée par la spécification | automatique |
| `POST /overview-boards` | tableaux de bord de l'application (affichage) : hors du périmètre | réglages |
| `POST /team/invitations` | réponse 2xx qui porte un résultat par invitation (invitée, déjà membre, refusée) sans résultat d'ensemble : un refus serait annoncé comme un succès (besoin signalé : lecture d'un résultat par élément) | réglages |
| `POST /user/email-accounts` | comptes d'envoi : reçoit les mots de passe SMTP et IMAP de la boîte ; un secret ne passe jamais par une opération | réglages |
| `POST /user/email-accounts/{emailAccountId}/test` | comptes d'envoi : suite de la connexion d'une boîte (exclue) | réglages |
| `POST /v2/enrichments/bulk` | réponse 2xx qui porte un résultat par élément (acceptée ou refusée avec son motif) sans résultat d'ensemble : un refus serait annoncé comme un succès (enrichment_create enrichit une personne à la fois) | réglages |
| `POST /v2/reports/dashboards` | tableaux de bord de l'application (affichage) : hors du périmètre | réglages |
| `POST /v2/reports/dashboards/reorder` | tableaux de bord de l'application (affichage) : hors du périmètre | réglages |
| `POST /v2/reports/widgets/query` | tableaux de bord de l'application (affichage) : hors du périmètre | réglages |
| `POST /views` | vues de l'application (affichage des tableaux) : hors du périmètre | réglages |
| `POST /views/{viewId}/duplicate` | vues de l'application (affichage des tableaux) : hors du périmètre | réglages |
| `PUT /campaigns/{campaignId}/export/{exportId}/email/{email}` | export des statistiques en fichier : envoie par courriel l'adresse signée du fichier (export exclu) | réglages |
| `PUT /overview-boards` | tableaux de bord de l'application (affichage) : hors du périmètre | réglages |
| `PUT /overview-boards/default` | tableaux de bord de l'application (affichage) : hors du périmètre | réglages |
| `PUT /v2/enrichments/providers/{providerId}/connection` | reçoit la clé d'API du fournisseur d'enrichissement (apiKey) ; un secret ne passe jamais par une opération | réglages |
| `PUT /views/tabs` | vues de l'application (affichage des tableaux) : hors du périmètre | réglages |

## Écarts depuis la génération précédente

Version `0.1.1` (spécification `1.0.0`) : ajouts ou modifications compatibles.
* Modifiées : `activity_list`, `campaign_lead_export`, `company_note_list`, `contact_note_list`, `inbox_conversation_list`, `inbox_message_list`, `inbox_whatsapp_send`

## Points à relire

- [x] `auth` : moyens basic : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai team_whoami ; « qui suis-je » team_whoami
- [x] `cases` : activity_list : exemple du paramètre isFirst contraire à son schéma, écarté ; activity_list : exemple du paramètre limit contraire à son schéma, écarté ; activity_list : exemple du paramètre offset contraire à son schéma, écarté ; campaign_lead_create : exemple du paramètre deduplicate contraire à son schéma, écarté ; campaign_lead_create : exemple du paramètre findEmail contraire à son schéma, écarté ; campaign_lead_create : exemple du paramètre findPhone contraire à son schéma, écarté ; campaign_lead_create : exemple du paramètre linkedinEnrichment contraire à son schéma, écarté ; campaign_lead_create : exemple du paramètre verifyEmail contraire à son schéma, écarté ; campaign_list : exemple du paramètre limit contraire à son schéma, écarté ; campaign_list : exemple du paramètre offset contraire à son schéma, écarté ; campaign_list : exemple du paramètre page contraire à son schéma, écarté ; company_delete : exemple du paramètre force contraire à son schéma, écarté ; company_list : exemple du paramètre limit contraire à son schéma, écarté ; company_note_list : exemple du paramètre limit contraire à son schéma, écarté ; company_note_list : exemple du paramètre page contraire à son schéma, écarté ; contact_note_list : exemple du paramètre limit contraire à son schéma, écarté ; contact_note_list : exemple du paramètre page contraire à son schéma, écarté ; crm_log_list : exemple du paramètre limit contraire à son schéma, écarté ; crm_log_list : exemple du paramètre page contraire à son schéma, écarté ; enrichment_create : exemple du paramètre findEmail contraire à son schéma, écarté ; enrichment_create : exemple du paramètre findPhone contraire à son schéma, écarté ; enrichment_create : exemple du paramètre linkedinEnrichment contraire à son schéma, écarté ; enrichment_create : exemple du paramètre verifyEmail contraire à son schéma, écarté ; inbox_conversation_list : exemple du paramètre limit contraire à son schéma, écarté ; inbox_conversation_list : exemple du paramètre page contraire à son schéma, écarté ; inbox_message_list : exemple du paramètre limit contraire à son schéma, écarté ; inbox_message_list : exemple du paramètre markAsRead contraire à son schéma, écarté ; inbox_message_list : exemple du paramètre skip contraire à son schéma, écarté ; lead_enrich : exemple du paramètre findEmail contraire à son schéma, écarté ; lead_enrich : exemple du paramètre findPhone contraire à son schéma, écarté ; lead_enrich : exemple du paramètre force contraire à son schéma, écarté ; lead_enrich : exemple du paramètre linkedinEnrichment contraire à son schéma, écarté ; lead_enrich : exemple du paramètre verifyEmail contraire à son schéma, écarté ; message_template_list : exemple du paramètre limit contraire à son schéma, écarté ; message_template_list : exemple du paramètre page contraire à son schéma, écarté ; message_template_tag_list : exemple du paramètre limit contraire à son schéma, écarté ; message_template_tag_list : exemple du paramètre page contraire à son schéma, écarté ; schedule_list : exemple du paramètre limit contraire à son schéma, écarté ; schedule_list : exemple du paramètre offset contraire à son schéma, écarté ; schedule_list : exemple du paramètre page contraire à son schéma, écarté ; signal_agent_history_list : exemple du paramètre limit contraire à son schéma, écarté ; signal_agent_history_list : exemple du paramètre page contraire à son schéma, écarté ; signal_agent_list : exemple du paramètre limit contraire à son schéma, écarté ; signal_agent_list : exemple du paramètre page contraire à son schéma, écarté ; signal_list : exemple du paramètre limit contraire à son schéma, écarté ; signal_list : exemple du paramètre page contraire à son schéma, écarté ; snippet_list : exemple du paramètre limit contraire à son schéma, écarté ; snippet_list : exemple du paramètre page contraire à son schéma, écarté ; textes d'exemple remplacés par des textes fictifs ([cases.replace]) : 11 ; unsubscribe_variable_list : exemple du paramètre limit contraire à son schéma, écarté ; unsubscribe_variable_list : exemple du paramètre offset contraire à son schéma, écarté
- [x] `effects` : POST /database/companies : effet read imposé par les réglages ; POST /database/people : effet read imposé par les réglages ; POST /database/people/linkedin-post-engagement : effet read imposé par les réglages ; POST /v2/campaigns/stats/batch : effet read imposé par les réglages
- [x] `excluded` : exclusions automatiques à confirmer (ou opérations à écrire à la main) : GET /campaigns/{campaignId}/export/leads, GET /contacts, GET /lemwarm/errors, GET /lemwarm/{userMailboxId}/settings, GET /tasks, PATCH /lemwarm/{userMailboxId}/settings, POST /campaigns/{campaignId}/leads/{leadIdOrEmail}/steps/{stepId}/skip, POST /leads/audio, POST /lemwarm/{userMailboxId}/pause, POST /lemwarm/{userMailboxId}/start
- [x] `i18n` : clés lyxal_i18n connect.lemlist.name, connect.lemlist.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : PATCH /sequences/{sequenceId}/steps/{stepId} : propriétés du corps non reprises (réglages [inputs.body_omitted]) : url ; POST /sequences/{sequenceId}/steps : propriétés du corps non reprises (réglages [inputs.body_omitted]) : url ; campaign_lead_export.format : valeur par défaut "json" (réglages [inputs.defaults]) ; campaign_lead_import.deduplicate : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; campaign_lead_import.enrich_feature : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; campaign_lead_import.filter_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; inbox_email_send.message : longueur admise 1000000 (réglages [inputs.text_lengths]) ; inbox_linkedin_send.message : longueur admise 1000000 (réglages [inputs.text_lengths]) ; inbox_sms_send.message : longueur admise 1000000 (réglages [inputs.text_lengths]) ; inbox_whatsapp_send.message : longueur admise 1000000 (réglages [inputs.text_lengths]) ; lead_step_personalize.alt_message : longueur admise 200000 (réglages [inputs.text_lengths]) ; lead_step_personalize.message : longueur admise 1000000 (réglages [inputs.text_lengths]) ; paramètre webhookUrl non repris (réglages [inputs] query_omitted) ; sequence_step_create.alt_message : longueur admise 200000 (réglages [inputs.text_lengths]) ; sequence_step_create.message : longueur admise 1000000 (réglages [inputs.text_lengths]) ; sequence_step_update.alt_message : longueur admise 200000 (réglages [inputs.text_lengths]) ; sequence_step_update.message : longueur admise 1000000 (réglages [inputs.text_lengths]) ; signal_agent_create.signal_opportunity_template.data.message : longueur admise 1000000 (réglages [inputs.text_lengths]) ; signal_list.status : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; signal_list.type : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; step_ab_test_update.alt_message : longueur admise 200000 (réglages [inputs.text_lengths]) ; step_ab_test_update.message : longueur admise 1000000 (réglages [inputs.text_lengths]) ; task_update.message : longueur admise 1000000 (réglages [inputs.text_lengths])
- [x] `license` : licence de la spécification : aucune licence déclarée par la description : non recopiée dans le dépôt, lue pour les noms, chemins et schémas
- [x] `output` : 2 succès dont la description ne dit pas le contenu, rendus tels quels sauf une page HTML (output.format any) : campaign_lead_export, inbox_whatsapp_send ; campaign_check_list : réponse entière (name, status à côté de statutes) ; campaign_stats_batch : réponse entière (errors à côté de results) ; campaign_stats_get : réponse entière (clicked, delivered, invitationAccepted, meetingBooked, messagesBounced, messagesNotSent… à côté de steps) ; database_company_search : réponse entière (limitation, search, size, team, took à côté de results) ; database_people_search : réponse entière (limitation, search, size, team, took à côté de results) ; step_ab_test_get : réponse entière (abTest, altMessage, altMessagePremium, emailTemplateBId, message, plainText… à côté de cc) ; user_sending_settings_get : réponse entière (bcc à côté de emailAccounts)
- [x] `pagination` : 5 listes sans maximum connu de taille de page, terminées sur une page vide : activity_list, company_note_list, contact_note_list, inbox_conversation_list, inbox_message_list ; call_status_list : liste sans pagination reconnue (none) ; contact_filter_list : liste sans pagination reconnue (none) ; database_persona_list : liste sans pagination reconnue (none) ; database_saved_search_list : liste sans pagination reconnue (none) ; deliverability_alert_list : liste sans pagination reconnue (none) ; enrichment_provider_list : liste sans pagination reconnue (none) ; enrichment_waterfall_list : liste sans pagination reconnue (none) ; inbox_draft_list : liste sans pagination reconnue (none) ; signal_profile_view_member_list : liste sans pagination reconnue (none) ; signal_type_list : liste sans pagination reconnue (none) ; task_filter_list : liste sans pagination reconnue (none) ; team_role_list : liste sans pagination reconnue (none) ; user_group_list : liste sans pagination reconnue (none)
- [x] `polling` : déclencheurs polling proposés (opération de liste à réponse propre { items, cursor }, CONNECTORS.md §15) : deliverability_incident_list (since)
- [x] `rate_limit` : débit déclaré : {"burst": 20, "level": "connection", "per_second": 10} (documentation du service) et limites des réponses (4 Mio)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : activity_recording_delete, campaign_lead_create, campaign_lead_delete, campaign_lead_import, campaign_lead_unsubscribe, campaign_sender_remove, campaign_sender_replace, campaign_signal_trigger_remove, campaign_start, campaign_step_skip, company_crm_connect, company_crm_create, company_delete, contact_crm_connect, contact_crm_create, contact_delete, database_people_push, database_persona_delete, database_saved_search_delete, deliverability_alert_delete, enrichment_create, enrichment_waterfall_delete, external_signal_push, field_delete, inbox_conversation_label_remove, inbox_draft_delete, inbox_email_send, inbox_linkedin_send, inbox_sms_send, inbox_whatsapp_send, lead_end, lead_enrich, lead_launch, lead_step_personalization_reset, schedule_delete, sender_picture_sync, sequence_step_delete, signal_agent_create, signal_agent_crm_list_monitor, signal_agent_delete, step_ab_test_delete, step_ab_test_winner_select, step_branch_delete, step_sender_remove, unsubscribe_contact_create, unsubscribe_contact_delete, unsubscribe_variable_bulk_create, unsubscribe_variable_create, unsubscribe_variable_delete, user_group_delete, user_linkedin_limits_update, user_sending_settings_update
