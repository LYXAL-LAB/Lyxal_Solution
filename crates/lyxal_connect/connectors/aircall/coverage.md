# Couverture du connecteur `aircall`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Aircall Public API (description minimale), version `1` (OpenAPI 3.0.3)
* Empreinte de la spécification : `sha256:6d344c43004fd66d25a078a41c3f6c9c6cc956485935838513ac420041e0eb0b`
* Source : https://developers.aircall.io/api-references/ (documentation publique lue le 2026-12-26 : description écrite d'après elle)
* Licence de la spécification : description écrite pour Lyxal d'après la documentation publique (faits seulement), sous la licence du crate
* Version du connecteur : `0.1.0`
* Opérations : 130 générées, 0 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `account` | `company_get` | `GET /v1/company` | read | — | http_status |
| `account` | `integration_disable` | `POST /v1/integrations/disable` | write | — | http_status |
| `account` | `integration_enable` | `POST /v1/integrations/enable` | write | — | http_status |
| `account` | `webhook_delete` | `DELETE /v1/webhooks/{webhook_id}` | write | — | http_status |
| `account` | `webhook_get` | `GET /v1/webhooks/{webhook_id}` | read | — | http_status |
| `account` | `webhook_list` | `GET /v1/webhooks` | read | next_url | http_status |
| `calls` | `call_archive` | `PUT /v1/calls/{id}/archive` | write | — | http_status |
| `calls` | `call_comment_add` | `POST /v1/calls/{id}/comments` | write | — | http_status |
| `calls` | `call_get` | `GET /v1/calls/{id}` | read | — | http_status |
| `calls` | `call_insight_card_add` | `POST /v1/calls/{id}/insight_cards` | write | — | http_status |
| `calls` | `call_list` | `GET /v1/calls` | read | next_url | http_status |
| `calls` | `call_recording_delete` | `DELETE /v1/calls/{id}/recording` | write | — | http_status |
| `calls` | `call_recording_pause` | `POST /v1/calls/{id}/pause_recording` | write | — | http_status |
| `calls` | `call_recording_resume` | `POST /v1/calls/{id}/resume_recording` | write | — | http_status |
| `calls` | `call_search` | `GET /v1/calls/search` | read | next_url | http_status |
| `calls` | `call_tag_add` | `POST /v1/calls/{id}/tags` | write | — | http_status |
| `calls` | `call_transfer` | `POST /v1/calls/{id}/transfers` | write | — | http_status |
| `calls` | `call_unarchive` | `PUT /v1/calls/{id}/unarchive` | write | — | http_status |
| `calls` | `call_voicemail_delete` | `DELETE /v1/calls/{id}/voicemail` | write | — | http_status |
| `campaigns` | `campaign_agent_list` | `GET /v1/campaigns/{id}/agents` | read | next_url | json_pointer |
| `campaigns` | `campaign_archive` | `POST /v1/campaigns/{id}/archive` | write | — | json_pointer |
| `campaigns` | `campaign_call_outcome_list` | `GET /v1/campaigns/{id}/call_outcomes` | read | next_url | json_pointer |
| `campaigns` | `campaign_call_outcome_set` | `POST /v1/campaigns/{id}/call_outcomes` | write | — | json_pointer |
| `campaigns` | `campaign_contact_add` | `POST /v1/campaigns/{id}/contacts` | write | — | success_code |
| `campaigns` | `campaign_contact_import_get` | `GET /v1/campaigns/{id}/contact_imports/{import_id}` | read | — | json_pointer |
| `campaigns` | `campaign_contact_list` | `GET /v1/campaigns/{id}/contacts` | read | next_url | json_pointer |
| `campaigns` | `campaign_contact_remove` | `DELETE /v1/campaigns/{id}/contacts/{phone_number}` | write | — | json_pointer |
| `campaigns` | `campaign_create` | `POST /v1/campaigns` | write | — | json_pointer |
| `campaigns` | `campaign_delete` | `DELETE /v1/campaigns/{id}` | write | — | json_pointer |
| `campaigns` | `campaign_duplicate` | `POST /v1/campaigns/{id}/duplicate` | write | — | json_pointer |
| `campaigns` | `campaign_eligible_number_list` | `GET /v1/campaign_eligible_numbers` | read | next_url | json_pointer |
| `campaigns` | `campaign_get` | `GET /v1/campaigns/{id}` | read | — | json_pointer |
| `campaigns` | `campaign_launch` | `POST /v1/campaigns/{id}/launch` | write | — | json_pointer |
| `campaigns` | `campaign_line_list` | `GET /v1/campaigns/{id}/lines` | read | next_url | json_pointer |
| `campaigns` | `campaign_list` | `GET /v1/campaigns` | read | next_url | json_pointer |
| `campaigns` | `campaign_outcome_create` | `POST /v1/campaign_outcomes` | write | — | json_pointer |
| `campaigns` | `campaign_outcome_delete` | `DELETE /v1/campaign_outcomes/{id}` | write | — | json_pointer |
| `campaigns` | `campaign_outcome_get` | `GET /v1/campaign_outcomes/{id}` | read | — | json_pointer |
| `campaigns` | `campaign_outcome_list` | `GET /v1/campaign_outcomes` | read | next_url | json_pointer |
| `campaigns` | `campaign_outcome_update` | `PUT /v1/campaign_outcomes/{id}` | write | — | json_pointer |
| `campaigns` | `campaign_pause` | `POST /v1/campaigns/{id}/pause` | write | — | json_pointer |
| `campaigns` | `campaign_queue_item_list` | `GET /v1/campaigns/{id}/queue_items` | read | next_url | json_pointer |
| `campaigns` | `campaign_queue_item_reorder` | `POST /v1/campaigns/{id}/queue_items/{queue_item_id}/reorder` | write | — | json_pointer |
| `campaigns` | `campaign_queue_item_schedule` | `POST /v1/campaigns/{id}/queue_items/{queue_item_id}/schedule` | write | — | json_pointer |
| `campaigns` | `campaign_resume` | `POST /v1/campaigns/{id}/resume` | write | — | json_pointer |
| `campaigns` | `campaign_stats_get` | `GET /v1/campaigns/{id}/stats` | read | — | json_pointer |
| `campaigns` | `campaign_team_add` | `POST /v1/campaigns/{id}/teams` | write | — | json_pointer |
| `campaigns` | `campaign_team_list` | `GET /v1/campaigns/{id}/teams` | read | next_url | json_pointer |
| `campaigns` | `campaign_team_remove` | `DELETE /v1/campaigns/{id}/teams/{team_id}` | write | — | json_pointer |
| `campaigns` | `campaign_update` | `PUT /v1/campaigns/{id}` | write | — | json_pointer |
| `campaigns` | `campaign_user_add` | `POST /v1/campaigns/{id}/users` | write | — | json_pointer |
| `campaigns` | `campaign_user_list` | `GET /v1/campaigns/{id}/users` | read | next_url | json_pointer |
| `campaigns` | `campaign_user_remove` | `DELETE /v1/campaigns/{id}/users/{user_id}` | write | — | json_pointer |
| `contacts` | `contact_create` | `POST /v1/contacts` | write | — | http_status |
| `contacts` | `contact_delete` | `DELETE /v1/contacts/{id}` | write | — | http_status |
| `contacts` | `contact_email_add` | `POST /v1/contacts/{id}/email_details` | write | — | http_status |
| `contacts` | `contact_email_delete` | `DELETE /v1/contacts/{id}/email_details/{email_id}` | write | — | http_status |
| `contacts` | `contact_email_update` | `PUT /v1/contacts/{id}/email_details/{email_id}` | write | — | http_status |
| `contacts` | `contact_get` | `GET /v1/contacts/{id}` | read | — | http_status |
| `contacts` | `contact_list` | `GET /v1/contacts` | read | next_url | http_status |
| `contacts` | `contact_phone_add` | `POST /v1/contacts/{id}/phone_details` | write | — | http_status |
| `contacts` | `contact_phone_delete` | `DELETE /v1/contacts/{id}/phone_details/{phone_number_id}` | write | — | http_status |
| `contacts` | `contact_phone_update` | `PUT /v1/contacts/{id}/phone_details/{phone_number_id}` | write | — | http_status |
| `contacts` | `contact_search` | `GET /v1/contacts/search` | read | next_url | http_status |
| `contacts` | `contact_update` | `POST /v1/contacts/{id}` | write | — | http_status |
| `conversations` | `conversation_assign` | `POST /v1/conversations/{id}/assign` | write | — | http_status |
| `conversations` | `conversation_close` | `POST /v1/conversations/{id}/close` | write | — | http_status |
| `conversations` | `conversation_engagement_list` | `GET /v1/conversations/{id}/engagements` | read | next_url | http_status |
| `conversations` | `conversation_get` | `GET /v1/conversations/{id}` | read | — | http_status |
| `conversations` | `conversation_list` | `GET /v1/conversations` | read | next_url | http_status |
| `conversations` | `conversation_mark_as_read` | `POST /v1/conversations/{id}/mark_as_read` | write | — | http_status |
| `conversations` | `conversation_mark_as_unread` | `POST /v1/conversations/{id}/mark_as_unread` | write | — | http_status |
| `conversations` | `conversation_reopen` | `POST /v1/conversations/{id}/reopen` | write | — | http_status |
| `dialer` | `dialer_campaign_create` | `POST /v1/users/{user_id}/dialer_campaign` | write | — | http_status |
| `dialer` | `dialer_campaign_delete` | `DELETE /v1/users/{user_id}/dialer_campaign` | write | — | http_status |
| `dialer` | `dialer_campaign_get` | `GET /v1/users/{user_id}/dialer_campaign` | read | — | http_status |
| `dialer` | `dialer_campaign_number_add` | `POST /v1/users/{user_id}/dialer_campaign/phone_numbers` | write | — | http_status |
| `dialer` | `dialer_campaign_number_list` | `GET /v1/users/{user_id}/dialer_campaign/phone_numbers` | read | — | http_status |
| `dialer` | `dialer_campaign_number_remove` | `DELETE /v1/users/{user_id}/dialer_campaign/phone_numbers/{id}` | write | — | http_status |
| `dialer` | `voice_agent_call_start` | `POST /v1/outbound-calls/agents/{agent_id}` | write | — | http_status |
| `intelligence` | `call_action_item_list` | `GET /v1/calls/{call_id}/action_items` | read | — | http_status |
| `intelligence` | `call_custom_summary_get` | `GET /v1/calls/{call_id}/custom_summary_result` | read | — | http_status |
| `intelligence` | `call_playbook_result_get` | `GET /v1/calls/{call_id}/playbook_result` | read | — | http_status |
| `intelligence` | `call_predicted_csat_get` | `GET /v1/calls/{call_id}/predicted_csat` | read | — | http_status |
| `intelligence` | `call_sentiment_get` | `GET /v1/calls/{call_id}/sentiments` | read | — | http_status |
| `intelligence` | `call_summary_get` | `GET /v1/calls/{call_id}/summary` | read | — | http_status |
| `intelligence` | `call_topic_get` | `GET /v1/calls/{call_id}/topics` | read | — | http_status |
| `intelligence` | `call_transcription_get` | `GET /v1/calls/{call_id}/transcription` | read | — | http_status |
| `intelligence` | `evaluation_list` | `GET /v2/evaluations` | read | — | http_status |
| `intelligence` | `scorecard_category_average_list` | `GET /v2/scorecards/{scorecard_id}/categories/average` | read | — | http_status |
| `intelligence` | `scorecard_list` | `GET /v2/scorecards` | read | page_token | http_status |
| `intelligence` | `scorecard_trend_list` | `GET /v2/scorecards/{scorecard_id}/trend` | read | — | http_status |
| `intelligence` | `scorecard_user_score_list` | `GET /v2/scorecards/{scorecard_id}/users-matrix` | read | page_token | http_status |
| `intelligence` | `tracker_get` | `GET /v1/trackers/{tracker_id}` | read | — | http_status |
| `intelligence` | `tracker_list` | `GET /v1/trackers` | read | — | http_status |
| `messages` | `bulk_group_message_send` | `POST /v1/numbers/{id}/messages/group/send` | write | — | http_status |
| `messages` | `bulk_message_send` | `POST /v1/numbers/{id}/messages/send` | write | — | http_status |
| `messages` | `bulk_whatsapp_message_send` | `POST /v1/messages/whatsapp/send` | write | — | http_status |
| `messages` | `group_message_send` | `POST /v1/numbers/{id}/messages/group/native/send` | write | — | http_status |
| `messages` | `message_send` | `POST /v1/numbers/{id}/messages/native/send` | write | — | http_status |
| `messages` | `number_message_configuration_delete` | `DELETE /v1/numbers/{id}/messages/configuration` | write | — | http_status |
| `messages` | `number_message_configuration_get` | `GET /v1/numbers/{id}/messages/configuration` | read | — | http_status |
| `messages` | `number_whatsapp_status_get` | `GET /v1/numbers/{id}/whatsapp_status` | read | — | http_status |
| `messages` | `sms_template_list` | `GET /v1/sms/templates` | read | page_number | http_status |
| `messages` | `whatsapp_message_send` | `POST /v1/messages/send/whatsapp/native` | write | — | http_status |
| `messages` | `whatsapp_template_list` | `GET /v1/numbers/{id}/templates` | read | page_token | http_status |
| `numbers` | `number_get` | `GET /v1/numbers/{id}` | read | — | http_status |
| `numbers` | `number_list` | `GET /v1/numbers` | read | next_url | http_status |
| `numbers` | `number_registration_status_get` | `GET /v1/numbers/{id}/registration_status` | read | — | http_status |
| `numbers` | `number_update` | `PUT /v1/numbers/{id}` | write | — | http_status |
| `tags` | `tag_create` | `POST /v1/tags` | write | — | http_status |
| `tags` | `tag_delete` | `DELETE /v1/tags/{id}` | write | — | http_status |
| `tags` | `tag_get` | `GET /v1/tags/{id}` | read | — | http_status |
| `tags` | `tag_list` | `GET /v1/tags` | read | next_url | http_status |
| `tags` | `tag_update` | `PUT /v1/tags/{id}` | write | — | http_status |
| `teams` | `team_create` | `POST /v1/teams` | write | — | http_status |
| `teams` | `team_delete` | `DELETE /v1/teams/{id}` | write | — | http_status |
| `teams` | `team_get` | `GET /v1/teams/{id}` | read | — | http_status |
| `teams` | `team_list` | `GET /v1/teams` | read | next_url | http_status |
| `teams` | `team_user_add` | `POST /v1/teams/{team_id}/users/{user_id}` | write | — | http_status |
| `teams` | `team_user_remove` | `DELETE /v1/teams/{team_id}/users/{user_id}` | write | — | http_status |
| `users` | `user_availability_get` | `GET /v1/users/{id}/availability` | read | — | http_status |
| `users` | `user_availability_list` | `GET /v1/users/availabilities` | read | next_url | http_status |
| `users` | `user_call_start` | `POST /v1/users/{id}/calls` | write | — | http_status |
| `users` | `user_create` | `POST /v2/users` | write | — | http_status |
| `users` | `user_dial` | `POST /v1/users/{id}/dial` | write | — | http_status |
| `users` | `user_get` | `GET /v2/users/{id}` | read | — | http_status |
| `users` | `user_list` | `GET /v2/users` | read | next_url | http_status |
| `users` | `user_number_list` | `GET /v2/users/{id}/numbers` | read | next_url | http_status |
| `users` | `user_update` | `PUT /v2/users/{id}` | write | — | http_status |

Écrites à la main et gardées : `account_whoami`.

## Opérations exclues

Aucune.

## Écarts depuis la génération précédente

Première génération (version `0.1.0`, spécification `1`).

## Points à relire

- [x] `auth` : moyens basic, oauth2_code : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai company_get ; « qui suis-je » absent
- [x] `i18n` : clés lyxal_i18n connect.aircall.name, connect.aircall.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : call_comment_add.content : longueur admise 10000 (réglages [inputs.text_lengths]) ; campaign_contact_add.country_code : règle country_code_iso2 déduite du nom ; campaign_eligible_number_list.country : règle country_code_iso2 déduite du nom ; dialer_campaign_create.phone_numbers[] : règle phone déduite du nom ; dialer_campaign_number_add.phone_numbers[] : règle phone déduite du nom ; sms_template_list.per_page : valeur par défaut 100 (réglages [inputs.defaults])
- [x] `license` : licence de la spécification : description écrite pour Lyxal d'après la documentation publique (faits seulement), sous la licence du crate
- [x] `output` : call_custom_summary_get : réponse entière (call_id, custom_summary, id, language, number_id à côté de summary_template_results) ; call_playbook_result_get : réponse entière (adherence_score, call_id, created_at, id, number_id, playbook… à côté de playbook_result_topics)
- [x] `pagination` : dialer_campaign_number_list : liste sans pagination reconnue (none) ; evaluation_list : liste sans pagination reconnue (none) ; scorecard_category_average_list : liste sans pagination reconnue (none) ; scorecard_trend_list : liste sans pagination reconnue (none) ; tracker_list : liste sans pagination reconnue (none)
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 2} (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs au nom secret acceptés avec leur raison ([secrets.exceptions]) : whatsapp_template_list:currentToken ; champs secrets retirés des réponses (output.redact) : asset (5), callbackUrl (1), media_details (1), media_url (6), presigned_url (1), recording (5), recording_short_url (5), token (3), url (2), voicemail (5), voicemail_short_url (5)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : bulk_group_message_send, bulk_message_send, bulk_whatsapp_message_send, call_recording_delete, call_transfer, call_voicemail_delete, campaign_contact_add, campaign_contact_remove, campaign_delete, campaign_launch, campaign_outcome_delete, campaign_resume, campaign_team_remove, campaign_user_remove, contact_delete, contact_email_delete, contact_phone_delete, dialer_campaign_delete, dialer_campaign_number_remove, group_message_send, integration_disable, message_send, number_message_configuration_delete, tag_delete, team_delete, team_user_remove, user_call_start, user_create, voice_agent_call_start, webhook_delete, whatsapp_message_send
