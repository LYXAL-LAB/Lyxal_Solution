# Couverture du connecteur `intercom`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Intercom API, version `2.19` (OpenAPI 3.0.1)
* Empreinte de la spécification : `sha256:d0ece369de40ee54cd61189e402963f17c4b28a182dec0646771fd6bd04c5790`
* Source : https://github.com/intercom/Intercom-OpenAPI/blob/5b910908fe227659f32c6c986b3944c04043e3a8/descriptions/2.19/api.intercom.io.yaml
* Licence de la spécification : MIT (texte recopié : specs/intercom/LICENSE)
* Version du connecteur : `0.1.0`
* Opérations : 212 générées, 79 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `articles` | `article_create` | `POST /articles` | write | — | json_pointer |
| `articles` | `article_delete` | `DELETE /articles/{article_id}` | write | — | json_pointer |
| `articles` | `article_draft_get` | `GET /articles/{id}/draft` | read | — | json_pointer |
| `articles` | `article_draft_publish` | `POST /articles/{id}/draft/publish` | write | — | json_pointer |
| `articles` | `article_draft_update` | `PUT /articles/{id}/draft` | write | — | json_pointer |
| `articles` | `article_get` | `GET /articles/{article_id}` | read | — | json_pointer |
| `articles` | `article_list` | `GET /articles` | read | page_number | json_pointer |
| `articles` | `article_search` | `GET /articles/search` | read | — | json_pointer |
| `articles` | `article_tag_attach` | `POST /articles/{article_id}/tags` | write | — | json_pointer |
| `articles` | `article_tag_detach` | `DELETE /articles/{article_id}/tags/{id}` | write | — | json_pointer |
| `articles` | `article_update` | `PUT /articles/{article_id}` | write | — | json_pointer |
| `articles` | `article_version_get` | `GET /articles/{article_id}/versions/{id}` | read | — | json_pointer |
| `articles` | `article_version_list` | `GET /articles/{article_id}/versions` | read | page_number | json_pointer |
| `articles` | `content_search` | `GET /content/search` | read | page_number | json_pointer |
| `articles` | `content_snippet_create` | `POST /content_snippets` | write | — | json_pointer |
| `articles` | `content_snippet_delete` | `DELETE /content_snippets/{id}` | write | — | json_pointer |
| `articles` | `content_snippet_get` | `GET /content_snippets/{id}` | read | — | json_pointer |
| `articles` | `content_snippet_list` | `GET /content_snippets` | read | page_number | json_pointer |
| `articles` | `content_snippet_tag_attach` | `POST /content_snippets/{content_snippet_id}/tags` | write | — | json_pointer |
| `articles` | `content_snippet_tag_detach` | `DELETE /content_snippets/{content_snippet_id}/tags/{id}` | write | — | json_pointer |
| `articles` | `content_snippet_update` | `PUT /content_snippets/{id}` | write | — | json_pointer |
| `articles` | `dynamic_content_create` | `POST /dynamic_contents` | write | — | json_pointer |
| `articles` | `dynamic_content_delete` | `DELETE /dynamic_contents/{id}` | write | — | json_pointer |
| `articles` | `dynamic_content_get` | `GET /dynamic_contents/{id}` | read | — | json_pointer |
| `articles` | `dynamic_content_list` | `GET /dynamic_contents` | read | page_number | json_pointer |
| `articles` | `dynamic_content_update` | `PUT /dynamic_contents/{id}` | write | — | json_pointer |
| `articles` | `folder_create` | `POST /folders` | write | — | json_pointer |
| `articles` | `folder_delete` | `DELETE /folders/{id}` | write | — | json_pointer |
| `articles` | `folder_get` | `GET /folders/{id}` | read | — | json_pointer |
| `articles` | `folder_list` | `GET /folders` | read | page_number | json_pointer |
| `articles` | `folder_update` | `PUT /folders/{id}` | write | — | json_pointer |
| `articles` | `help_center_collection_create` | `POST /help_center/collections` | write | — | json_pointer |
| `articles` | `help_center_collection_delete` | `DELETE /help_center/collections/{collection_id}` | write | — | json_pointer |
| `articles` | `help_center_collection_get` | `GET /help_center/collections/{collection_id}` | read | — | json_pointer |
| `articles` | `help_center_collection_list` | `GET /help_center/collections` | read | page_number | json_pointer |
| `articles` | `help_center_collection_update` | `PUT /help_center/collections/{collection_id}` | write | — | json_pointer |
| `articles` | `help_center_get` | `GET /help_center/help_centers/{help_center_id}` | read | — | json_pointer |
| `articles` | `help_center_list` | `GET /help_center/help_centers` | read | — | json_pointer |
| `articles` | `help_center_redirect_create` | `POST /help_center/help_centers/{help_center_id}/redirects` | write | — | json_pointer |
| `articles` | `help_center_redirect_delete` | `DELETE /help_center/help_centers/{help_center_id}/redirects/{id}` | write | — | json_pointer |
| `articles` | `help_center_redirect_get` | `GET /help_center/help_centers/{help_center_id}/redirects/{id}` | read | — | json_pointer |
| `articles` | `help_center_redirect_list` | `GET /help_center/help_centers/{help_center_id}/redirects` | read | page_number | json_pointer |
| `articles` | `internal_article_create` | `POST /internal_articles` | write | — | json_pointer |
| `articles` | `internal_article_delete` | `DELETE /internal_articles/{internal_article_id}` | write | — | json_pointer |
| `articles` | `internal_article_get` | `GET /internal_articles/{internal_article_id}` | read | — | json_pointer |
| `articles` | `internal_article_list` | `GET /internal_articles` | read | page_number | json_pointer |
| `articles` | `internal_article_search` | `GET /internal_articles/search` | read | page_number | json_pointer |
| `articles` | `internal_article_tag_attach` | `POST /internal_articles/{internal_article_id}/tags` | write | — | json_pointer |
| `articles` | `internal_article_tag_detach` | `DELETE /internal_articles/{internal_article_id}/tags/{id}` | write | — | json_pointer |
| `articles` | `internal_article_update` | `PUT /internal_articles/{internal_article_id}` | write | — | json_pointer |
| `articles` | `news_item_create` | `POST /news/news_items` | write | — | json_pointer |
| `articles` | `news_item_delete` | `DELETE /news/news_items/{news_item_id}` | write | — | json_pointer |
| `articles` | `news_item_get` | `GET /news/news_items/{news_item_id}` | read | — | json_pointer |
| `articles` | `news_item_list` | `GET /news/news_items` | read | page_number | json_pointer |
| `articles` | `news_item_update` | `PUT /news/news_items/{news_item_id}` | write | — | json_pointer |
| `articles` | `newsfeed_get` | `GET /news/newsfeeds/{newsfeed_id}` | read | — | json_pointer |
| `articles` | `newsfeed_item_list` | `GET /news/newsfeeds/{newsfeed_id}/items` | read | page_number | json_pointer |
| `articles` | `newsfeed_list` | `GET /news/newsfeeds` | read | page_number | json_pointer |
| `companies` | `company_contact_list` | `GET /companies/{company_id}/contacts` | read | cursor_param | json_pointer |
| `companies` | `company_delete` | `DELETE /companies/{company_id}` | write | — | json_pointer |
| `companies` | `company_find` | `GET /companies` | read | — | json_pointer |
| `companies` | `company_get` | `GET /companies/{company_id}` | read | — | json_pointer |
| `companies` | `company_list` | `POST /companies/list` | read | page_number | json_pointer |
| `companies` | `company_note_create` | `POST /companies/{company_id}/notes` | write | — | json_pointer |
| `companies` | `company_note_list` | `GET /companies/{company_id}/notes` | read | page_number | json_pointer |
| `companies` | `company_search` | `POST /companies/search` | read | — | json_pointer |
| `companies` | `company_segment_list` | `GET /companies/{company_id}/segments` | read | — | json_pointer |
| `companies` | `company_update` | `PUT /companies/{company_id}` | write | — | json_pointer |
| `companies` | `company_upsert` | `POST /companies` | write | — | json_pointer |
| `contacts` | `contact_activity_list` | `GET /contacts/activities` | read | cursor_param | json_pointer |
| `contacts` | `contact_archive` | `POST /contacts/{contact_id}/archive` | write | — | json_pointer |
| `contacts` | `contact_banner_dismiss` | `POST /contacts/{id}/banners/{view_id}/dismiss` | write | — | json_pointer |
| `contacts` | `contact_banner_list` | `GET /contacts/{id}/banners` | read | — | json_pointer |
| `contacts` | `contact_block` | `POST /contacts/{contact_id}/block` | write | — | json_pointer |
| `contacts` | `contact_company_attach` | `POST /contacts/{contact_id}/companies` | write | — | json_pointer |
| `contacts` | `contact_company_detach` | `DELETE /contacts/{contact_id}/companies/{company_id}` | write | — | json_pointer |
| `contacts` | `contact_company_list` | `GET /contacts/{contact_id}/companies` | read | page_number | json_pointer |
| `contacts` | `contact_create` | `POST /contacts` | write | — | json_pointer |
| `contacts` | `contact_delete` | `DELETE /contacts/{contact_id}` | write | — | json_pointer |
| `contacts` | `contact_deleted_list` | `GET /contacts/deleted` | read | page_number | json_pointer |
| `contacts` | `contact_get` | `GET /contacts/{contact_id}` | read | — | json_pointer |
| `contacts` | `contact_get_by_external_id` | `GET /contacts/find_by_external_id/{external_id}` | read | — | json_pointer |
| `contacts` | `contact_granted_company_detach` | `DELETE /contacts/{contact_id}/granted_companies/{company_id}` | write | — | json_pointer |
| `contacts` | `contact_granted_company_list` | `GET /contacts/{contact_id}/granted_companies` | read | page_number | json_pointer |
| `contacts` | `contact_granted_company_update` | `PUT /contacts/{contact_id}/granted_companies` | write | — | json_pointer |
| `contacts` | `contact_list` | `GET /contacts` | read | cursor_param | json_pointer |
| `contacts` | `contact_merge` | `POST /contacts/merge` | write | — | json_pointer |
| `contacts` | `contact_merge_history_list` | `GET /contacts/{id}/merge_histories` | read | cursor_param | json_pointer |
| `contacts` | `contact_note_create` | `POST /contacts/{contact_id}/notes` | write | — | json_pointer |
| `contacts` | `contact_note_list` | `GET /contacts/{contact_id}/notes` | read | page_number | json_pointer |
| `contacts` | `contact_search` | `POST /contacts/search` | read | — | json_pointer |
| `contacts` | `contact_segment_list` | `GET /contacts/{contact_id}/segments` | read | — | json_pointer |
| `contacts` | `contact_subscription_attach` | `POST /contacts/{contact_id}/subscriptions` | write | — | json_pointer |
| `contacts` | `contact_subscription_detach` | `DELETE /contacts/{contact_id}/subscriptions/{subscription_id}` | write | — | json_pointer |
| `contacts` | `contact_subscription_list` | `GET /contacts/{contact_id}/subscriptions` | read | — | json_pointer |
| `contacts` | `contact_tag_attach` | `POST /contacts/{contact_id}/tags` | write | — | json_pointer |
| `contacts` | `contact_tag_detach` | `DELETE /contacts/{contact_id}/tags/{tag_id}` | write | — | json_pointer |
| `contacts` | `contact_tag_list` | `GET /contacts/{contact_id}/tags` | read | — | json_pointer |
| `contacts` | `contact_unarchive` | `POST /contacts/{contact_id}/unarchive` | write | — | json_pointer |
| `contacts` | `contact_update` | `PUT /contacts/{contact_id}` | write | — | json_pointer |
| `contacts` | `event_create` | `POST /events` | write | — | json_pointer |
| `contacts` | `event_list` | `GET /events` | read | — | json_pointer |
| `contacts` | `event_summary_create` | `POST /events/summaries` | write | — | json_pointer |
| `contacts` | `note_delete` | `DELETE /notes/{note_id}` | write | — | json_pointer |
| `contacts` | `note_get` | `GET /notes/{note_id}` | read | — | json_pointer |
| `contacts` | `segment_get` | `GET /segments/{segment_id}` | read | — | json_pointer |
| `contacts` | `segment_list` | `GET /segments` | read | — | json_pointer |
| `contacts` | `subscription_type_get` | `GET /subscription_types/{id}` | read | — | json_pointer |
| `contacts` | `subscription_type_list` | `GET /subscription_types` | read | — | json_pointer |
| `contacts` | `visitor_convert` | `POST /visitors/convert` | write | — | json_pointer |
| `contacts` | `visitor_get` | `GET /visitors` | read | — | json_pointer |
| `contacts` | `visitor_update` | `PUT /visitors` | write | — | json_pointer |
| `conversations` | `conversation_attribute_create` | `POST /conversations/attributes` | write | — | json_pointer |
| `conversations` | `conversation_attribute_delete` | `DELETE /conversations/attributes/{id}` | write | — | json_pointer |
| `conversations` | `conversation_attribute_get` | `GET /conversations/attributes/{id}` | read | — | json_pointer |
| `conversations` | `conversation_attribute_list` | `GET /conversations/attributes` | read | — | json_pointer |
| `conversations` | `conversation_attribute_option_create` | `POST /conversations/attributes/{id}/options` | write | — | json_pointer |
| `conversations` | `conversation_attribute_option_delete` | `DELETE /conversations/attributes/{id}/options/{option_id}` | write | — | json_pointer |
| `conversations` | `conversation_attribute_option_update` | `PUT /conversations/attributes/{id}/options/{option_id}` | write | — | json_pointer |
| `conversations` | `conversation_attribute_update` | `PUT /conversations/attributes/{id}` | write | — | json_pointer |
| `conversations` | `conversation_convert` | `POST /conversations/{conversation_id}/convert` | write | — | json_pointer |
| `conversations` | `conversation_create` | `POST /conversations` | write | — | json_pointer |
| `conversations` | `conversation_customer_attach` | `POST /conversations/{conversation_id}/customers` | write | — | json_pointer |
| `conversations` | `conversation_customer_detach` | `DELETE /conversations/{conversation_id}/customers/{contact_id}` | write | — | json_pointer |
| `conversations` | `conversation_delete` | `DELETE /conversations/{conversation_id}` | write | — | json_pointer |
| `conversations` | `conversation_deleted_list` | `GET /conversations/deleted` | read | page_number | json_pointer |
| `conversations` | `conversation_get` | `GET /conversations/{conversation_id}` | read | — | json_pointer |
| `conversations` | `conversation_handling_event_list` | `GET /conversations/{id}/handling_events` | read | — | json_pointer |
| `conversations` | `conversation_hitl_event_list` | `GET /conversations/{id}/hitl_events` | read | — | json_pointer |
| `conversations` | `conversation_list` | `GET /conversations` | read | cursor_param | json_pointer |
| `conversations` | `conversation_manage` | `POST /conversations/{conversation_id}/parts` | write | — | json_pointer |
| `conversations` | `conversation_merge` | `POST /conversations/{id}/merge` | write | — | json_pointer |
| `conversations` | `conversation_rate` | `POST /conversations/{conversation_id}/rating` | write | — | json_pointer |
| `conversations` | `conversation_redact` | `POST /conversations/redact` | write | — | json_pointer |
| `conversations` | `conversation_reply` | `POST /conversations/{conversation_id}/reply` | write | — | json_pointer |
| `conversations` | `conversation_search` | `POST /conversations/search` | read | — | json_pointer |
| `conversations` | `conversation_side_conversation_list` | `GET /conversations/{id}/side_conversations` | read | page_number | json_pointer |
| `conversations` | `conversation_tag_attach` | `POST /conversations/{conversation_id}/tags` | write | — | json_pointer |
| `conversations` | `conversation_tag_detach` | `DELETE /conversations/{conversation_id}/tags/{tag_id}` | write | — | json_pointer |
| `conversations` | `conversation_team_handling_segment_list` | `GET /conversations/{id}/team_handling_segments` | read | — | json_pointer |
| `conversations` | `conversation_update` | `PUT /conversations/{conversation_id}` | write | — | json_pointer |
| `data` | `custom_object_instance_delete` | `DELETE /custom_object_instances/{custom_object_type_identifier}/{custom_object_instance_id}` | write | — | json_pointer |
| `data` | `custom_object_instance_delete_by_external_id` | `DELETE /custom_object_instances/{custom_object_type_identifier}` | write | — | json_pointer |
| `data` | `custom_object_instance_find` | `GET /custom_object_instances/{custom_object_type_identifier}` | read | — | json_pointer |
| `data` | `custom_object_instance_get` | `GET /custom_object_instances/{custom_object_type_identifier}/{custom_object_instance_id}` | read | — | json_pointer |
| `data` | `custom_object_instance_upsert` | `POST /custom_object_instances/{custom_object_type_identifier}` | write | — | json_pointer |
| `data` | `data_attribute_create` | `POST /data_attributes` | write | — | json_pointer |
| `data` | `data_attribute_list` | `GET /data_attributes` | read | — | json_pointer |
| `data` | `data_attribute_update` | `PUT /data_attributes/{data_attribute_id}` | write | — | json_pointer |
| `data` | `message_create` | `POST /messages` | write | — | json_pointer |
| `data` | `message_status_list` | `GET /messages/status` | read | cursor_param | json_pointer |
| `data` | `message_whatsapp_status_get` | `GET /messages/whatsapp/status` | read | — | json_pointer |
| `data` | `tag_delete` | `DELETE /tags/{tag_id}` | write | — | json_pointer |
| `data` | `tag_get` | `GET /tags/{tag_id}` | read | — | json_pointer |
| `data` | `tag_list` | `GET /tags` | read | — | json_pointer |
| `data` | `tag_update` | `PUT /tags/{tag_id}` | write | — | json_pointer |
| `data` | `tag_upsert` | `POST /tags` | write | — | json_pointer |
| `tickets` | `ticket_change_type` | `POST /tickets/{ticket_id}/change_type` | write | — | json_pointer |
| `tickets` | `ticket_create` | `POST /tickets` | write | — | json_pointer |
| `tickets` | `ticket_delete` | `DELETE /tickets/{ticket_id}` | write | — | json_pointer |
| `tickets` | `ticket_get` | `GET /tickets/{ticket_id}` | read | — | json_pointer |
| `tickets` | `ticket_linked_conversation_attach` | `POST /tickets/{ticket_id}/linked_conversations` | write | — | json_pointer |
| `tickets` | `ticket_linked_conversation_detach` | `DELETE /tickets/{ticket_id}/linked_conversations/{id}` | write | — | json_pointer |
| `tickets` | `ticket_reply` | `POST /tickets/{ticket_id}/reply` | write | — | json_pointer |
| `tickets` | `ticket_search` | `POST /tickets/search` | read | — | json_pointer |
| `tickets` | `ticket_state_list` | `GET /ticket_states` | read | — | json_pointer |
| `tickets` | `ticket_tag_attach` | `POST /tickets/{ticket_id}/tags` | write | — | json_pointer |
| `tickets` | `ticket_tag_detach` | `DELETE /tickets/{ticket_id}/tags/{tag_id}` | write | — | json_pointer |
| `tickets` | `ticket_type_attribute_create` | `POST /ticket_types/{ticket_type_id}/attributes` | write | — | json_pointer |
| `tickets` | `ticket_type_attribute_update` | `PUT /ticket_types/{ticket_type_id}/attributes/{attribute_id}` | write | — | json_pointer |
| `tickets` | `ticket_type_create` | `POST /ticket_types` | write | — | json_pointer |
| `tickets` | `ticket_type_get` | `GET /ticket_types/{ticket_type_id}` | read | — | json_pointer |
| `tickets` | `ticket_type_list` | `GET /ticket_types` | read | — | json_pointer |
| `tickets` | `ticket_type_update` | `PUT /ticket_types/{ticket_type_id}` | write | — | json_pointer |
| `tickets` | `ticket_update` | `PUT /tickets/{ticket_id}` | write | — | json_pointer |
| `workspace` | `admin_away_update` | `PUT /admins/{admin_id}/away` | write | — | json_pointer |
| `workspace` | `admin_get` | `GET /admins/{admin_id}` | read | — | json_pointer |
| `workspace` | `admin_get_by_email` | `GET /admins/find_by_email` | read | — | json_pointer |
| `workspace` | `admin_list` | `GET /admins` | read | — | json_pointer |
| `workspace` | `audience_create` | `POST /audiences` | write | — | json_pointer |
| `workspace` | `audience_delete` | `DELETE /audiences/{id}` | write | — | json_pointer |
| `workspace` | `audience_get` | `GET /audiences/{id}` | read | — | json_pointer |
| `workspace` | `audience_list` | `GET /audiences` | read | page_number | json_pointer |
| `workspace` | `audience_update` | `PUT /audiences/{id}` | write | — | json_pointer |
| `workspace` | `away_status_reason_list` | `GET /away_status_reasons` | read | — | json_pointer |
| `workspace` | `brand_get` | `GET /brands/{id}` | read | — | json_pointer |
| `workspace` | `brand_list` | `GET /brands` | read | — | json_pointer |
| `workspace` | `call_get` | `GET /calls/{call_id}` | read | — | json_pointer |
| `workspace` | `call_list` | `GET /calls` | read | page_number | json_pointer |
| `workspace` | `call_recording_delete` | `DELETE /calls/{call_id}/recording` | write | — | json_pointer |
| `workspace` | `call_search` | `POST /calls/search` | read | — | json_pointer |
| `workspace` | `email_get` | `GET /emails/{id}` | read | — | json_pointer |
| `workspace` | `email_list` | `GET /emails` | read | — | json_pointer |
| `workspace` | `macro_get` | `GET /macros/{id}` | read | — | json_pointer |
| `workspace` | `macro_list` | `GET /macros` | read | cursor_param | json_pointer |
| `workspace` | `office_hours_exception_create` | `POST /office_hours_schedules/{office_hours_schedule_id}/office_hours_exceptions` | write | — | json_pointer |
| `workspace` | `office_hours_exception_delete` | `DELETE /office_hours_schedules/{office_hours_schedule_id}/office_hours_exceptions/{id}` | write | — | json_pointer |
| `workspace` | `office_hours_exception_get` | `GET /office_hours_schedules/{office_hours_schedule_id}/office_hours_exceptions/{id}` | read | — | json_pointer |
| `workspace` | `office_hours_exception_list` | `GET /office_hours_schedules/{office_hours_schedule_id}/office_hours_exceptions` | read | — | json_pointer |
| `workspace` | `office_hours_exception_update` | `PUT /office_hours_schedules/{office_hours_schedule_id}/office_hours_exceptions/{id}` | write | — | json_pointer |
| `workspace` | `office_hours_schedule_create` | `POST /office_hours_schedules` | write | — | json_pointer |
| `workspace` | `office_hours_schedule_delete` | `DELETE /office_hours_schedules/{id}` | write | — | json_pointer |
| `workspace` | `office_hours_schedule_get` | `GET /office_hours_schedules/{id}` | read | — | json_pointer |
| `workspace` | `office_hours_schedule_list` | `GET /office_hours_schedules` | read | — | json_pointer |
| `workspace` | `office_hours_schedule_update` | `PUT /office_hours_schedules/{id}` | write | — | json_pointer |
| `workspace` | `role_get` | `GET /roles/{id}` | read | — | json_pointer |
| `workspace` | `role_list` | `GET /roles` | read | — | json_pointer |
| `workspace` | `sla_rule_get` | `GET /sla_rules/{id}` | read | — | json_pointer |
| `workspace` | `sla_rule_list` | `GET /sla_rules` | read | — | json_pointer |
| `workspace` | `team_get` | `GET /teams/{team_id}` | read | — | json_pointer |
| `workspace` | `team_list` | `GET /teams` | read | — | json_pointer |
| `workspace` | `team_metrics_get` | `GET /teams/{team_id}/metrics` | read | — | json_pointer |

Écrites à la main et gardées : `user_whoami`.

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `DELETE /admins/remove` | administration des comptes de l'espace | réglages |
| `DELETE /ai/content_import_sources/{source_id}` | agent d'intelligence artificielle d'Intercom et ses sources, facturés : hors du périmètre | réglages |
| `DELETE /ai/external_pages/{external_page_id}/tags/{id}` | agent d'intelligence artificielle d'Intercom et ses sources, facturés : hors du périmètre | réglages |
| `DELETE /ai/external_pages/{page_id}` | agent d'intelligence artificielle d'Intercom et ses sources, facturés : hors du périmètre | réglages |
| `DELETE /conversations/stream/token` | jeton d'écoute des conversations d'un contact, tout l'objet de l'opération | réglages |
| `DELETE /data_connectors/{id}` | connecteurs sortants d'Intercom : en-têtes et corps de requêtes à d'autres services, secret client en entrée | réglages |
| `GET /admins/activity_log_event_types` | journal d'audit des administrateurs (adresses IP, données libres par événement) | réglages |
| `GET /admins/activity_logs` | journal d'audit des administrateurs (adresses IP, données libres par événement) | réglages |
| `GET /ai/api_template_sources/{id}` | agent d'intelligence artificielle d'Intercom et ses sources, facturés : hors du périmètre | réglages |
| `GET /ai/content_import_sources` | agent d'intelligence artificielle d'Intercom et ses sources, facturés : hors du périmètre | réglages |
| `GET /ai/content_import_sources/{source_id}` | agent d'intelligence artificielle d'Intercom et ses sources, facturés : hors du périmètre | réglages |
| `GET /ai/external_pages` | agent d'intelligence artificielle d'Intercom et ses sources, facturés : hors du périmètre | réglages |
| `GET /ai/external_pages/{page_id}` | agent d'intelligence artificielle d'Intercom et ses sources, facturés : hors du périmètre | réglages |
| `GET /auth_tokens` | identifiants d'autres services rangés dans Intercom : secret en entrée, ou réglage qui n'a de sens qu'avec lui | réglages |
| `GET /auth_tokens/{id}` | identifiants d'autres services rangés dans Intercom : secret en entrée, ou réglage qui n'a de sens qu'avec lui | réglages |
| `GET /calls/{call_id}/recording` | redirection vers une adresse de téléchargement signée, ou fichier de texte sans taille bornée | réglages |
| `GET /calls/{id}/transcript` | redirection vers une adresse de téléchargement signée, ou fichier de texte sans taille bornée | réglages |
| `GET /companies/bulk/{id}` | envoi groupé dont l'issue se lit élément par élément dans une tâche de fond | réglages |
| `GET /companies/scroll` | parcours par paramètre de défilement d'une minute, un seul à la fois par application : company_list le remplace | réglages |
| `GET /contacts/bulk/{id}` | envoi groupé dont l'issue se lit élément par élément dans une tâche de fond | réglages |
| `GET /data_connectors` | connecteurs sortants d'Intercom : en-têtes et corps de requêtes à d'autres services, secret client en entrée | réglages |
| `GET /data_connectors/{data_connector_id}/execution_results` | connecteurs sortants d'Intercom : en-têtes et corps de requêtes à d'autres services, secret client en entrée | réglages |
| `GET /data_connectors/{data_connector_id}/execution_results/{id}` | connecteurs sortants d'Intercom : en-têtes et corps de requêtes à d'autres services, secret client en entrée | réglages |
| `GET /data_connectors/{id}` | connecteurs sortants d'Intercom : en-têtes et corps de requêtes à d'autres services, secret client en entrée | réglages |
| `GET /data_connectors/{id}/versions` | connecteurs sortants d'Intercom : en-têtes et corps de requêtes à d'autres services, secret client en entrée | réglages |
| `GET /data_connectors/{id}/versions/{version_id}` | connecteurs sortants d'Intercom : en-têtes et corps de requêtes à d'autres services, secret client en entrée | réglages |
| `GET /download/content/data/{job_identifier}` | exports : résultat par une adresse de téléchargement ou un fichier compressé sans taille bornée | réglages |
| `GET /download/reporting_data/{job_identifier}` | exports : résultat par une adresse de téléchargement ou un fichier compressé sans taille bornée | réglages |
| `GET /export/content/data/{job_identifier}` | exports : résultat par une adresse de téléchargement ou un fichier compressé sans taille bornée | réglages |
| `GET /export/reporting_data/get_datasets` | exports : résultat par une adresse de téléchargement ou un fichier compressé sans taille bornée | réglages |
| `GET /export/reporting_data/{job_identifier}` | exports : résultat par une adresse de téléchargement ou un fichier compressé sans taille bornée | réglages |
| `GET /export/workflows/{id}` | exports : résultat par une adresse de téléchargement ou un fichier compressé sans taille bornée | réglages |
| `GET /fin_voice/collect/{id}` | agent d'intelligence artificielle d'Intercom et ses sources, facturés : hors du périmètre | réglages |
| `GET /fin_voice/conversation/{conversation_id}` | agent d'intelligence artificielle d'Intercom et ses sources, facturés : hors du périmètre | réglages |
| `GET /fin_voice/external_id/{external_id}` | agent d'intelligence artificielle d'Intercom et ses sources, facturés : hors du périmètre | réglages |
| `GET /fin_voice/phone_number/{phone_number}` | agent d'intelligence artificielle d'Intercom et ses sources, facturés : hors du périmètre | réglages |
| `GET /ip_allowlist` | réglage de sécurité de l'espace : une erreur ferme l'accès à l'API | réglages |
| `GET /jobs/status/{job_id}` | création par une tâche de fond, dont l'issue se lit ailleurs : ticket_create rend le ticket | réglages |
| `GET /me` | écrite à la main (user_whoami) : seuls l'espace de travail et son nom sont rendus | réglages |
| `PATCH /auth_tokens/{id}` | identifiants d'autres services rangés dans Intercom : secret en entrée, ou réglage qui n'a de sens qu'avec lui | réglages |
| `PATCH /data_connectors/{id}` | connecteurs sortants d'Intercom : en-têtes et corps de requêtes à d'autres services, secret client en entrée | réglages |
| `PATCH /data_connectors/{id}/versions/{version_id}` | connecteurs sortants d'Intercom : en-têtes et corps de requêtes à d'autres services, secret client en entrée | réglages |
| `POST /admins/activity_logs/search` | journal d'audit des administrateurs (adresses IP, données libres par événement) | réglages |
| `POST /ai/api_template_sources` | agent d'intelligence artificielle d'Intercom et ses sources, facturés : hors du périmètre | réglages |
| `POST /ai/api_template_sources/{id}/sync` | agent d'intelligence artificielle d'Intercom et ses sources, facturés : hors du périmètre | réglages |
| `POST /ai/content_import_sources` | agent d'intelligence artificielle d'Intercom et ses sources, facturés : hors du périmètre | réglages |
| `POST /ai/external_pages` | agent d'intelligence artificielle d'Intercom et ses sources, facturés : hors du périmètre | réglages |
| `POST /ai/external_pages/{external_page_id}/tags` | agent d'intelligence artificielle d'Intercom et ses sources, facturés : hors du périmètre | réglages |
| `POST /auth_tokens` | identifiants d'autres services rangés dans Intercom : secret en entrée, ou réglage qui n'a de sens qu'avec lui | réglages |
| `POST /companies/bulk` | envoi groupé dont l'issue se lit élément par élément dans une tâche de fond | réglages |
| `POST /companies/bulk/delete` | envoi groupé dont l'issue se lit élément par élément dans une tâche de fond | réglages |
| `POST /contacts/bulk` | envoi groupé dont l'issue se lit élément par élément dans une tâche de fond | réglages |
| `POST /contacts/bulk/delete` | envoi groupé dont l'issue se lit élément par élément dans une tâche de fond | réglages |
| `POST /contacts/merge/preview` | aperçu de fusion propre à l'interface | réglages |
| `POST /content/bulk_actions` | action groupée dont l'issue se lit élément par élément | réglages |
| `POST /conversations/stream/token` | jeton d'écoute des conversations d'un contact, tout l'objet de l'opération | réglages |
| `POST /data_connectors` | connecteurs sortants d'Intercom : en-têtes et corps de requêtes à d'autres services, secret client en entrée | réglages |
| `POST /ecommerce/connectors/{import_source_id}/catalog` | agent d'intelligence artificielle d'Intercom et ses sources, facturés : hors du périmètre | réglages |
| `POST /ecommerce/connectors/{import_source_id}/events` | agent d'intelligence artificielle d'Intercom et ses sources, facturés : hors du périmètre | réglages |
| `POST /export/cancel/{job_identifier}` | exports : résultat par une adresse de téléchargement ou un fichier compressé sans taille bornée | réglages |
| `POST /export/content/data` | exports : résultat par une adresse de téléchargement ou un fichier compressé sans taille bornée | réglages |
| `POST /export/reporting_data/enqueue` | exports : résultat par une adresse de téléchargement ou un fichier compressé sans taille bornée | réglages |
| `POST /fin/ask` | agent d'intelligence artificielle d'Intercom et ses sources, facturés : hors du périmètre | réglages |
| `POST /fin/capabilities` | agent d'intelligence artificielle d'Intercom et ses sources, facturés : hors du périmètre | réglages |
| `POST /fin/csat` | agent d'intelligence artificielle d'Intercom et ses sources, facturés : hors du périmètre | réglages |
| `POST /fin/escalate` | agent d'intelligence artificielle d'Intercom et ses sources, facturés : hors du périmètre | réglages |
| `POST /fin/procedures/{procedure_id}/run` | agent d'intelligence artificielle d'Intercom et ses sources, facturés : hors du périmètre | réglages |
| `POST /fin/reply` | agent d'intelligence artificielle d'Intercom et ses sources, facturés : hors du périmètre | réglages |
| `POST /fin/start` | agent d'intelligence artificielle d'Intercom et ses sources, facturés : hors du périmètre | réglages |
| `POST /fin_voice/register` | agent d'intelligence artificielle d'Intercom et ses sources, facturés : hors du périmètre | réglages |
| `POST /phone_call_redirects` | rend un lien personnel de conversation | réglages |
| `POST /procedures/{procedure_id}/proactive_trigger` | agent d'intelligence artificielle d'Intercom et ses sources, facturés : hors du périmètre | réglages |
| `POST /tickets/enqueue` | création par une tâche de fond, dont l'issue se lit ailleurs : ticket_create rend le ticket | réglages |
| `PUT /ai/api_template_sources/{id}` | agent d'intelligence artificielle d'Intercom et ses sources, facturés : hors du périmètre | réglages |
| `PUT /ai/content_import_sources/{source_id}` | agent d'intelligence artificielle d'Intercom et ses sources, facturés : hors du périmètre | réglages |
| `PUT /ai/external_pages/{page_id}` | agent d'intelligence artificielle d'Intercom et ses sources, facturés : hors du périmètre | réglages |
| `PUT /companies/bulk` | envoi groupé dont l'issue se lit élément par élément dans une tâche de fond | réglages |
| `PUT /contacts/bulk` | envoi groupé dont l'issue se lit élément par élément dans une tâche de fond | réglages |
| `PUT /ip_allowlist` | réglage de sécurité de l'espace : une erreur ferme l'accès à l'API | réglages |

## Écarts depuis la génération précédente

Version `0.1.1` (spécification `2.19`) : ajouts ou modifications compatibles.
* Modifiées : `article_version_list`, `company_note_list`, `contact_granted_company_list`, `contact_note_list`, `content_snippet_list`, `event_create`, `event_summary_create`, `folder_list`, `help_center_redirect_list`, `internal_article_list`, `internal_article_search`, `tag_delete`

## Points à relire

- [x] `auth` : moyens bearer, oauth2_code : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai user_whoami ; « qui suis-je » user_whoami
- [x] `cases` : contact_subscription_attach : entrées du cas fixées par les réglages (id) ; content_search : entrées du cas fixées par les réglages (content_types, locales, page, per_page, query, states, tag_ids, tag_operator) ; content_search : exemple du paramètre any_tag_ids contraire à son schéma, écarté ; content_search : exemple du paramètre created_by_ids contraire à son schéma, écarté ; content_search : exemple du paramètre folder_ids contraire à son schéma, écarté ; content_search : exemple du paramètre last_updated_by_ids contraire à son schéma, écarté ; conversation_customer_attach : entrées du cas fixées par les réglages (admin_id) ; conversation_customer_detach : entrées du cas fixées par les réglages (admin_id) ; conversation_get : entrées du cas fixées par les réglages (conversation_id, include_part_types) ; conversation_get : exemple du paramètre exclude_part_types contraire à son schéma, écarté ; conversation_tag_attach : entrées du cas fixées par les réglages (admin_id, id) ; conversation_tag_detach : entrées du cas fixées par les réglages (admin_id) ; event_create : entrées du cas fixées par les réglages (created_at, event_name, metadata, user_id) ; event_list : entrées du cas fixées par les réglages (intercom_user_id, per_page, summary, type) ; message_create : entrées du cas fixées par les réglages (body, from, message_type, subject, template, to) ; ticket_reply : entrées du cas fixées par les réglages (admin_id) ; ticket_tag_attach : entrées du cas fixées par les réglages (admin_id, id) ; ticket_tag_detach : entrées du cas fixées par les réglages (admin_id)
- [x] `core` : règle manquante du Core (signalée au CTO, non ajoutée) : uuid en texte (la règle uuid du Core n'accepte qu'un UUID natif) : remplacé par regex
- [x] `effects` : POST /calls/search : effet read imposé par les réglages ; POST /companies/list : effet read imposé par les réglages ; POST /companies/search : effet read imposé par les réglages ; POST /contacts/search : effet read imposé par les réglages ; POST /conversations/search : effet read imposé par les réglages ; POST /tickets/search : effet read imposé par les réglages
- [x] `i18n` : clés lyxal_i18n connect.intercom.name, connect.intercom.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : article_create.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_create.translated_content.ar.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_create.translated_content.bg.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_create.translated_content.bs.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_create.translated_content.ca.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_create.translated_content.cs.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_create.translated_content.da.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_create.translated_content.de.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_create.translated_content.el.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_create.translated_content.en.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_create.translated_content.es.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_create.translated_content.et.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_create.translated_content.fi.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_create.translated_content.fr.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_create.translated_content.he.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_create.translated_content.hr.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_create.translated_content.hu.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_create.translated_content.id.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_create.translated_content.it.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_create.translated_content.ja.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_create.translated_content.ko.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_create.translated_content.lt.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_create.translated_content.lv.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_create.translated_content.mn.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_create.translated_content.nb.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_create.translated_content.nl.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_create.translated_content.pl.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_create.translated_content.pt-BR.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_create.translated_content.pt.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_create.translated_content.ro.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_create.translated_content.ru.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_create.translated_content.sl.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_create.translated_content.sr.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_create.translated_content.sv.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_create.translated_content.tr.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_create.translated_content.vi.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_create.translated_content.zh-CN.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_create.translated_content.zh-TW.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_draft_update.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_draft_update.translated_content.ar.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_draft_update.translated_content.bg.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_draft_update.translated_content.bs.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_draft_update.translated_content.ca.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_draft_update.translated_content.cs.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_draft_update.translated_content.da.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_draft_update.translated_content.de.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_draft_update.translated_content.el.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_draft_update.translated_content.en.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_draft_update.translated_content.es.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_draft_update.translated_content.et.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_draft_update.translated_content.fi.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_draft_update.translated_content.fr.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_draft_update.translated_content.he.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_draft_update.translated_content.hr.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_draft_update.translated_content.hu.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_draft_update.translated_content.id.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_draft_update.translated_content.it.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_draft_update.translated_content.ja.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_draft_update.translated_content.ko.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_draft_update.translated_content.lt.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_draft_update.translated_content.lv.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_draft_update.translated_content.mn.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_draft_update.translated_content.nb.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_draft_update.translated_content.nl.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_draft_update.translated_content.pl.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_draft_update.translated_content.pt-BR.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_draft_update.translated_content.pt.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_draft_update.translated_content.ro.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_draft_update.translated_content.ru.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_draft_update.translated_content.sl.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_draft_update.translated_content.sr.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_draft_update.translated_content.sv.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_draft_update.translated_content.tr.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_draft_update.translated_content.vi.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_draft_update.translated_content.zh-CN.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_draft_update.translated_content.zh-TW.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_update.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_update.translated_content.ar.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_update.translated_content.bg.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_update.translated_content.bs.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_update.translated_content.ca.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_update.translated_content.cs.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_update.translated_content.da.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_update.translated_content.de.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_update.translated_content.el.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_update.translated_content.en.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_update.translated_content.es.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_update.translated_content.et.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_update.translated_content.fi.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_update.translated_content.fr.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_update.translated_content.he.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_update.translated_content.hr.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_update.translated_content.hu.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_update.translated_content.id.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_update.translated_content.it.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_update.translated_content.ja.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_update.translated_content.ko.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_update.translated_content.lt.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_update.translated_content.lv.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_update.translated_content.mn.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_update.translated_content.nb.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_update.translated_content.nl.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_update.translated_content.pl.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_update.translated_content.pt-BR.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_update.translated_content.pt.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_update.translated_content.ro.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_update.translated_content.ru.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_update.translated_content.sl.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_update.translated_content.sr.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_update.translated_content.sv.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_update.translated_content.tr.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_update.translated_content.vi.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_update.translated_content.zh-CN.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; article_update.translated_content.zh-TW.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; audience_create.predicates[].predicates[].predicates[] : objet de plus de 4 niveaux, taille sérialisée bornée ; audience_create.predicates[].predicates[].value : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; audience_create.predicates[].value : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; audience_create.role_predicates[].predicates[].predicates[] : objet de plus de 4 niveaux, taille sérialisée bornée ; audience_create.role_predicates[].predicates[].value : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; audience_create.role_predicates[].value : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; audience_update.predicates[].predicates[].predicates[] : objet de plus de 4 niveaux, taille sérialisée bornée ; audience_update.predicates[].predicates[].value : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; audience_update.predicates[].value : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; audience_update.role_predicates[].predicates[].predicates[] : objet de plus de 4 niveaux, taille sérialisée bornée ; audience_update.role_predicates[].predicates[].value : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; audience_update.role_predicates[].value : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; company_note_create.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; company_search.query : oneOf : formes au choix, propriétés de toutes les formes admises ; company_search.query.value : oneOf : forme la plus large (taille sérialisée bornée) ; company_search.query.value : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; contact_note_create.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; contact_search.query : oneOf : formes au choix, propriétés de toutes les formes admises ; contact_search.query.value : oneOf : forme la plus large (taille sérialisée bornée) ; contact_search.query.value : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; content_search.any_tag_ids : liste sans explode lue comme un texte à virgules ; content_search.content_types : liste sans explode lue comme un texte à virgules ; content_search.created_by_ids : liste sans explode lue comme un texte à virgules ; content_search.folder_ids : liste sans explode lue comme un texte à virgules ; content_search.last_updated_by_ids : liste sans explode lue comme un texte à virgules ; content_search.locales : liste sans explode lue comme un texte à virgules ; content_search.states : liste sans explode lue comme un texte à virgules ; content_search.tag_ids : liste sans explode lue comme un texte à virgules ; conversation_create.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; conversation_customer_attach.customer : oneOf : formes au choix, propriétés de toutes les formes admises ; conversation_get.exclude_part_types : liste sans explode lue comme un texte à virgules ; conversation_get.include_part_types : liste sans explode lue comme un texte à virgules ; conversation_manage.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; conversation_reply.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; conversation_search.query : oneOf : formes au choix, propriétés de toutes les formes admises ; conversation_search.query.value : oneOf : forme la plus large (taille sérialisée bornée) ; conversation_search.query.value : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; dynamic_content_create.variations[].body : longueur admise 200000 (réglages [inputs.text_lengths]) ; dynamic_content_update.variations[].body : longueur admise 200000 (réglages [inputs.text_lengths]) ; event_list : objet filter éclaté en paramètres de requête (réglages [inputs] form_objects) ; internal_article_create.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; internal_article_update.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; message_create.bcc : oneOf : forme la plus large (taille sérialisée bornée) ; message_create.bcc : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; message_create.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; message_create.cc : oneOf : forme la plus large (taille sérialisée bornée) ; message_create.cc : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; message_create.to : oneOf : forme la plus large (taille sérialisée bornée) ; message_create.to : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; news_item_create.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; news_item_update.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; tag_upsert.companies[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; ticket_reply.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; ticket_search.query : oneOf : formes au choix, propriétés de toutes les formes admises ; ticket_search.query.value : oneOf : forme la plus large (taille sérialisée bornée) ; ticket_search.query.value : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; visitor_convert.user : anyOf : formes au choix, propriétés de toutes les formes admises ; visitor_convert.visitor : anyOf : formes au choix, propriétés de toutes les formes admises
- [x] `license` : licence de la spécification : MIT (texte recopié : specs/intercom/LICENSE)
- [x] `output` : 3 succès dont la description ne dit pas le contenu, rendus tels quels sauf une page HTML (output.format any) : event_create, event_summary_create, tag_delete ; admin_list : réponse entière (type à côté de admins) ; away_status_reason_list : réponse entière (type à côté de data) ; brand_list : réponse entière (type à côté de data) ; call_search : réponse entière (type à côté de data) ; company_find : réponse entière (app_id, company_id, created_at, custom_attributes, id, industry… à côté de data) ; company_search : réponse entière (pages, type à côté de data) ; company_segment_list : réponse entière (type à côté de data) ; contact_banner_list : réponse entière (type à côté de data) ; contact_search : réponse entière (pages, type à côté de data) ; contact_segment_list : réponse entière (type à côté de data) ; contact_subscription_list : réponse entière (type à côté de data) ; contact_tag_list : réponse entière (type à côté de data) ; conversation_attribute_list : réponse entière (type à côté de data) ; conversation_hitl_event_list : réponse entière (type à côté de data) ; conversation_search : réponse entière (pages, type à côté de conversations) ; data_attribute_list : réponse entière (type à côté de data) ; email_list : réponse entière (type à côté de data) ; event_list : réponse entière (email, intercom_user_id, pages, type, user_id à côté de events) ; help_center_list : réponse entière (type à côté de data) ; office_hours_exception_list : réponse entière (type à côté de data) ; office_hours_schedule_list : réponse entière (type à côté de data) ; role_list : réponse entière (type à côté de data) ; segment_list : réponse entière (type à côté de segments) ; sla_rule_list : réponse entière (type à côté de data) ; subscription_type_list : réponse entière (type à côté de data) ; tag_list : réponse entière (id, name, type à côté de data) ; team_list : réponse entière (type à côté de teams) ; team_metrics_get : réponse entière (type à côté de data) ; ticket_search : réponse entière (pages, type à côté de tickets) ; ticket_state_list : réponse entière (type à côté de data) ; ticket_type_list : réponse entière (type à côté de data)
- [x] `pagination` : 9 listes sans maximum connu de taille de page, terminées sur une page vide : article_version_list, company_note_list, contact_granted_company_list, contact_note_list, content_snippet_list, folder_list, help_center_redirect_list, internal_article_list, internal_article_search ; conversation_handling_event_list : liste sans pagination reconnue (none) ; conversation_team_handling_segment_list : liste sans pagination reconnue (none)
- [x] `polling` : déclencheurs polling proposés (opération de liste à réponse propre { items, cursor }, CONNECTORS.md §15) : macro_list (updated_since)
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 10, "wait": {"header": "x-ratelimit-reset", "unit": "unix_seconds"}} (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs au nom secret acceptés avec leur raison ([secrets.exceptions]) : url ; champs secrets retirés des réponses (output.redact) : /**/attachments/*/url (18), /**/ticket_attributes/*/*/url (6), /**/ticket_attributes/*/url (6), cover_image_url (6), fin_recording_url (3), fin_transcription_url (3), recording_url (3), transcription_url (3)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : article_delete, article_tag_detach, audience_delete, call_recording_delete, company_delete, contact_company_detach, contact_delete, contact_granted_company_detach, contact_subscription_detach, contact_tag_detach, content_snippet_delete, content_snippet_tag_detach, conversation_attribute_delete, conversation_attribute_option_delete, conversation_customer_detach, conversation_delete, conversation_tag_detach, custom_object_instance_delete, custom_object_instance_delete_by_external_id, dynamic_content_delete, folder_delete, help_center_collection_delete, help_center_redirect_delete, internal_article_delete, internal_article_tag_detach, news_item_delete, note_delete, office_hours_exception_delete, office_hours_schedule_delete, tag_delete, ticket_delete, ticket_linked_conversation_detach, ticket_tag_detach
