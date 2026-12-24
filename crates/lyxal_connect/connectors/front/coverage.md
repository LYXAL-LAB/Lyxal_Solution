# Couverture du connecteur `front`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Core API, version `1.0.0` (OpenAPI 3.0.0)
* Empreinte de la spécification : `sha256:ffa36ae3f60e31b699d04039b47a3c80b0a1b339a623799f735198e17c0f18ce`
* Source : https://github.com/frontapp/front-api-specs (core-api/core-api.json, « Core API » version 1.0.0, téléchargée le 2026-12-23, non recopiée)
* Licence de la spécification : aucun fichier de licence dans le dépôt public de Front : description non recopiée dans le dépôt, lue pour les noms, chemins et schémas
* Version du connecteur : `0.1.0`
* Opérations : 226 générées, 21 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `accounts` | `account_contact_add` | `POST /accounts/{account_id}/contacts` | write | — | http_status |
| `accounts` | `account_contact_delete` | `DELETE /accounts/{account_id}/contacts` | write | — | http_status |
| `accounts` | `account_contact_list` | `GET /accounts/{account_id}/contacts` | read | next_url | http_status |
| `accounts` | `account_create` | `POST /accounts` | write | — | http_status |
| `accounts` | `account_delete` | `DELETE /accounts/{account_id}` | write | — | http_status |
| `accounts` | `account_get` | `GET /accounts/{account_id}` | read | — | http_status |
| `accounts` | `account_list` | `GET /accounts` | read | next_url | http_status |
| `accounts` | `account_update` | `PATCH /accounts/{account_id}` | write | — | http_status |
| `analytics` | `analytic_report_create` | `POST /analytics/reports` | write | — | http_status |
| `analytics` | `analytic_report_get` | `GET /analytics/reports/{report_uid}` | read | — | http_status |
| `contacts` | `contact_conversation_list` | `GET /contacts/{contact_id}/conversations` | read | next_url | http_status |
| `contacts` | `contact_create` | `POST /contacts` | write | — | http_status |
| `contacts` | `contact_delete` | `DELETE /contacts/{contact_id}` | write | — | http_status |
| `contacts` | `contact_get` | `GET /contacts/{contact_id}` | read | — | http_status |
| `contacts` | `contact_handle_create` | `POST /contacts/{contact_id}/handles` | write | — | http_status |
| `contacts` | `contact_handle_delete` | `DELETE /contacts/{contact_id}/handles` | write | — | http_status |
| `contacts` | `contact_list` | `GET /contacts` | read | next_url | http_status |
| `contacts` | `contact_list_contact_add` | `POST /contact_lists/{contact_list_id}/contacts` | write | — | http_status |
| `contacts` | `contact_list_contact_delete` | `DELETE /contact_lists/{contact_list_id}/contacts` | write | — | http_status |
| `contacts` | `contact_list_contact_list` | `GET /contact_lists/{contact_list_id}/contacts` | read | next_url | http_status |
| `contacts` | `contact_list_create` | `POST /contact_lists` | write | — | http_status |
| `contacts` | `contact_list_delete` | `DELETE /contact_lists/{contact_list_id}` | write | — | http_status |
| `contacts` | `contact_list_list` | `GET /contact_lists` | read | next_url | http_status |
| `contacts` | `contact_merge` | `POST /contacts/merge` | write | — | http_status |
| `contacts` | `contact_note_create` | `POST /contacts/{contact_id}/notes` | write | — | http_status |
| `contacts` | `contact_note_list` | `GET /contacts/{contact_id}/notes` | read | next_url | http_status |
| `contacts` | `contact_update` | `PATCH /contacts/{contact_id}` | write | — | http_status |
| `contacts` | `team_contact_create` | `POST /teams/{team_id}/contacts` | write | — | http_status |
| `contacts` | `team_contact_list` | `GET /teams/{team_id}/contacts` | read | next_url | http_status |
| `contacts` | `team_contact_list_create` | `POST /teams/{team_id}/contact_lists` | write | — | http_status |
| `contacts` | `team_contact_list_list` | `GET /teams/{team_id}/contact_lists` | read | next_url | http_status |
| `contacts` | `teammate_contact_create` | `POST /teammates/{teammate_id}/contacts` | write | — | http_status |
| `contacts` | `teammate_contact_list` | `GET /teammates/{teammate_id}/contacts` | read | next_url | http_status |
| `contacts` | `teammate_contact_list_create` | `POST /teammates/{teammate_id}/contact_lists` | write | — | http_status |
| `contacts` | `teammate_contact_list_list` | `GET /teammates/{teammate_id}/contact_lists` | read | next_url | http_status |
| `conversations` | `comment_get` | `GET /comments/{comment_id}` | read | — | http_status |
| `conversations` | `comment_mention_list` | `GET /comments/{comment_id}/mentions` | read | next_url | http_status |
| `conversations` | `comment_reply_create` | `POST /comments/{comment_id}/replies` | write | — | http_status |
| `conversations` | `comment_update` | `PATCH /comments/{comment_id}` | write | — | http_status |
| `conversations` | `company_status_get` | `GET /company/statuses/{status_id}` | read | — | http_status |
| `conversations` | `company_status_list` | `GET /company/statuses` | read | next_url | http_status |
| `conversations` | `conversation_assignee_update` | `PUT /conversations/{conversation_id}/assignee` | write | — | http_status |
| `conversations` | `conversation_comment_create` | `POST /conversations/{conversation_id}/comments` | write | — | http_status |
| `conversations` | `conversation_comment_list` | `GET /conversations/{conversation_id}/comments` | read | next_url | http_status |
| `conversations` | `conversation_create` | `POST /conversations` | write | — | http_status |
| `conversations` | `conversation_delete` | `DELETE /conversations/{conversation_id}` | write | — | http_status |
| `conversations` | `conversation_event_list` | `GET /conversations/{conversation_id}/events` | read | next_url | http_status |
| `conversations` | `conversation_follower_add` | `POST /conversations/{conversation_id}/followers` | write | — | http_status |
| `conversations` | `conversation_follower_delete` | `DELETE /conversations/{conversation_id}/followers` | write | — | http_status |
| `conversations` | `conversation_follower_list` | `GET /conversations/{conversation_id}/followers` | read | next_url | http_status |
| `conversations` | `conversation_get` | `GET /conversations/{conversation_id}` | read | — | http_status |
| `conversations` | `conversation_inbox_list` | `GET /conversations/{conversation_id}/inboxes` | read | next_url | http_status |
| `conversations` | `conversation_link_add` | `POST /conversations/{conversation_id}/links` | write | — | http_status |
| `conversations` | `conversation_link_delete` | `DELETE /conversations/{conversation_id}/links` | write | — | http_status |
| `conversations` | `conversation_linked_conversation_add` | `POST /conversations/{conversation_id}/linked_conversations` | write | — | http_status |
| `conversations` | `conversation_linked_conversation_list` | `GET /conversations/{conversation_id}/linked_conversations` | read | next_url | http_status |
| `conversations` | `conversation_list` | `GET /conversations` | read | next_url | http_status |
| `conversations` | `conversation_message_list` | `GET /conversations/{conversation_id}/messages` | read | next_url | http_status |
| `conversations` | `conversation_reminder_update` | `PATCH /conversations/{conversation_id}/reminders` | write | — | http_status |
| `conversations` | `conversation_search` | `GET /conversations/search/{query}` | read | next_url | http_status |
| `conversations` | `conversation_tag_add` | `POST /conversations/{conversation_id}/tags` | write | — | http_status |
| `conversations` | `conversation_tag_delete` | `DELETE /conversations/{conversation_id}/tags` | write | — | http_status |
| `conversations` | `conversation_update` | `PATCH /conversations/{conversation_id}` | write | — | http_status |
| `conversations` | `link_conversation_list` | `GET /links/{link_id}/conversations` | read | next_url | http_status |
| `conversations` | `link_create` | `POST /links` | write | — | http_status |
| `conversations` | `link_get` | `GET /links/{link_id}` | read | — | http_status |
| `conversations` | `link_list` | `GET /links` | read | next_url | http_status |
| `conversations` | `link_update` | `PATCH /links/{link_id}` | write | — | http_status |
| `events` | `application_event_trigger` | `POST /applications/{application_uid}/events` | write | — | http_status |
| `events` | `event_get` | `GET /events/{event_id}` | read | — | http_status |
| `events` | `event_list` | `GET /events` | read | next_url | http_status |
| `inboxes` | `channel_get` | `GET /channels/{channel_id}` | read | — | http_status |
| `inboxes` | `channel_list` | `GET /channels` | read | next_url | http_status |
| `inboxes` | `channel_validate` | `POST /channels/{channel_id}/validate` | write | — | http_status |
| `inboxes` | `inbox_channel_list` | `GET /inboxes/{inbox_id}/channels` | read | next_url | http_status |
| `inboxes` | `inbox_conversation_list` | `GET /inboxes/{inbox_id}/conversations` | read | next_url | http_status |
| `inboxes` | `inbox_create` | `POST /inboxes` | write | — | http_status |
| `inboxes` | `inbox_get` | `GET /inboxes/{inbox_id}` | read | — | http_status |
| `inboxes` | `inbox_list` | `GET /inboxes` | read | next_url | http_status |
| `inboxes` | `inbox_teammate_add` | `POST /inboxes/{inbox_id}/teammates` | write | — | http_status |
| `inboxes` | `inbox_teammate_delete` | `DELETE /inboxes/{inbox_id}/teammates` | write | — | http_status |
| `inboxes` | `inbox_teammate_list` | `GET /inboxes/{inbox_id}/teammates` | read | next_url | http_status |
| `inboxes` | `inbox_update` | `PATCH /inboxes/{inbox_id}` | write | — | http_status |
| `inboxes` | `team_channel_list` | `GET /teams/{team_id}/channels` | read | next_url | http_status |
| `inboxes` | `team_inbox_create` | `POST /teams/{team_id}/inboxes` | write | — | http_status |
| `inboxes` | `team_inbox_list` | `GET /teams/{team_id}/inboxes` | read | next_url | http_status |
| `inboxes` | `teammate_channel_list` | `GET /teammates/{teammate_id}/channels` | read | next_url | http_status |
| `inboxes` | `teammate_private_inbox_create` | `POST /teammates/{teammate_id}/private_inboxes` | write | — | http_status |
| `inboxes` | `teammate_private_inbox_list` | `GET /teammates/{teammate_id}/private_inboxes` | read | next_url | http_status |
| `knowledge` | `knowledge_base_article_content_get` | `GET /knowledge_base_articles/{article_id}/content` | read | — | http_status |
| `knowledge` | `knowledge_base_article_content_update` | `PATCH /knowledge_base_articles/{article_id}/content` | write | — | http_status |
| `knowledge` | `knowledge_base_article_create` | `POST /knowledge_bases/{knowledge_base_id}/articles` | write | — | http_status |
| `knowledge` | `knowledge_base_article_delete` | `DELETE /knowledge_base_articles/{article_id}` | write | — | http_status |
| `knowledge` | `knowledge_base_article_get` | `GET /knowledge_base_articles/{article_id}` | read | — | http_status |
| `knowledge` | `knowledge_base_article_list` | `GET /knowledge_bases/{knowledge_base_id}/articles` | read | next_url | http_status |
| `knowledge` | `knowledge_base_article_locale_content_get` | `GET /knowledge_base_articles/{article_id}/locales/{locale}/content` | read | — | http_status |
| `knowledge` | `knowledge_base_article_locale_content_update` | `PATCH /knowledge_base_articles/{article_id}/locales/{locale}/content` | write | — | http_status |
| `knowledge` | `knowledge_base_category_article_list` | `GET /knowledge_base_categories/{category_id}/articles` | read | next_url | http_status |
| `knowledge` | `knowledge_base_category_content_get` | `GET /knowledge_base_categories/{category_id}/content` | read | — | http_status |
| `knowledge` | `knowledge_base_category_content_update` | `PATCH /knowledge_base_categories/{category_id}/content` | write | — | http_status |
| `knowledge` | `knowledge_base_category_create` | `POST /knowledge_bases/{knowledge_base_id}/categories` | write | — | http_status |
| `knowledge` | `knowledge_base_category_delete` | `DELETE /knowledge_base_categories/{category_id}` | write | — | http_status |
| `knowledge` | `knowledge_base_category_get` | `GET /knowledge_base_categories/{category_id}` | read | — | http_status |
| `knowledge` | `knowledge_base_category_list` | `GET /knowledge_bases/{knowledge_base_id}/categories` | read | next_url | http_status |
| `knowledge` | `knowledge_base_category_locale_content_get` | `GET /knowledge_base_categories/{category_id}/locales/{locale}/content` | read | — | http_status |
| `knowledge` | `knowledge_base_category_locale_content_update` | `PATCH /knowledge_base_categories/{category_id}/locales/{locale}/content` | write | — | http_status |
| `knowledge` | `knowledge_base_content_get` | `GET /knowledge_bases/{knowledge_base_id}/content` | read | — | http_status |
| `knowledge` | `knowledge_base_content_update` | `PATCH /knowledge_bases/{knowledge_base_id}/content` | write | — | http_status |
| `knowledge` | `knowledge_base_create` | `POST /knowledge_bases` | write | — | http_status |
| `knowledge` | `knowledge_base_get` | `GET /knowledge_bases/{knowledge_base_id}` | read | — | http_status |
| `knowledge` | `knowledge_base_list` | `GET /knowledge_bases` | read | next_url | http_status |
| `knowledge` | `knowledge_base_locale_article_create` | `POST /knowledge_bases/{knowledge_base_id}/locales/{locale}/articles` | write | — | http_status |
| `knowledge` | `knowledge_base_locale_category_create` | `POST /knowledge_bases/{knowledge_base_id}/locales/{locale}/categories` | write | — | http_status |
| `knowledge` | `knowledge_base_locale_content_get` | `GET /knowledge_bases/{knowledge_base_id}/locales/{locale}/content` | read | — | http_status |
| `knowledge` | `knowledge_base_locale_content_update` | `PATCH /knowledge_bases/{knowledge_base_id}/locales/{locale}/content` | write | — | http_status |
| `messages` | `channel_draft_create` | `POST /channels/{channel_id}/drafts` | write | — | http_status |
| `messages` | `channel_incoming_message_create` | `POST /channels/{channel_id}/incoming_messages` | write | — | http_status |
| `messages` | `channel_message_create` | `POST /channels/{channel_id}/messages` | write | — | http_status |
| `messages` | `conversation_draft_create` | `POST /conversations/{conversation_id}/drafts` | write | — | http_status |
| `messages` | `conversation_draft_list` | `GET /conversations/{conversation_id}/drafts` | read | next_url | http_status |
| `messages` | `conversation_message_create` | `POST /conversations/{conversation_id}/messages` | write | — | http_status |
| `messages` | `draft_delete` | `DELETE /drafts/{draft_id}` | write | — | http_status |
| `messages` | `draft_update` | `PATCH /drafts/{message_id}` | write | — | http_status |
| `messages` | `inbox_imported_message_create` | `POST /inboxes/{inbox_id}/imported_messages` | write | — | http_status |
| `messages` | `message_get` | `GET /messages/{message_id}` | read | — | http_status |
| `messages` | `message_seen_get` | `GET /messages/{message_id}/seen` | read | next_url | http_status |
| `messages` | `message_seen_mark` | `POST /messages/{message_id}/seen` | write | — | http_status |
| `planning` | `shift_create` | `POST /shifts` | write | — | http_status |
| `planning` | `shift_get` | `GET /shifts/{shift_id}` | read | — | http_status |
| `planning` | `shift_list` | `GET /shifts` | read | next_url | http_status |
| `planning` | `shift_teammate_add` | `POST /shifts/{shift_id}/teammates` | write | — | http_status |
| `planning` | `shift_teammate_delete` | `DELETE /shifts/{shift_id}/teammates` | write | — | http_status |
| `planning` | `shift_teammate_list` | `GET /shifts/{shift_id}/teammates` | read | next_url | http_status |
| `planning` | `shift_update` | `PATCH /shifts/{shift_id}` | write | — | http_status |
| `planning` | `team_shift_create` | `POST /teams/{team_id}/shifts` | write | — | http_status |
| `planning` | `team_shift_list` | `GET /teams/{team_id}/shifts` | read | next_url | http_status |
| `planning` | `team_time_off_list` | `GET /teams/{team_id}/time_offs` | read | next_url | http_status |
| `planning` | `teammate_shift_list` | `GET /teammates/{teammate_id}/shifts` | read | next_url | http_status |
| `planning` | `teammate_time_off_create` | `POST /teammates/{teammate_id}/time_offs` | write | — | http_status |
| `planning` | `teammate_time_off_list` | `GET /teammates/{teammate_id}/time_offs` | read | next_url | http_status |
| `planning` | `time_off_delete` | `DELETE /time_offs/{time_off_id}` | write | — | http_status |
| `planning` | `time_off_get` | `GET /time_offs/{time_off_id}` | read | — | http_status |
| `planning` | `time_off_update` | `PATCH /time_offs/{time_off_id}` | write | — | http_status |
| `settings` | `account_custom_field_list` | `GET /accounts/custom_fields` | read | next_url | http_status |
| `settings` | `company_rule_list` | `GET /company/rules` | read | next_url | http_status |
| `settings` | `company_tag_create` | `POST /company/tags` | write | — | http_status |
| `settings` | `company_tag_list` | `GET /company/tags` | read | next_url | http_status |
| `settings` | `contact_custom_field_list` | `GET /contacts/custom_fields` | read | next_url | http_status |
| `settings` | `conversation_custom_field_list` | `GET /conversations/custom_fields` | read | next_url | http_status |
| `settings` | `inbox_custom_field_list` | `GET /inboxes/custom_fields` | read | next_url | http_status |
| `settings` | `link_custom_field_list` | `GET /links/custom_fields` | read | next_url | http_status |
| `settings` | `rule_get` | `GET /rules/{rule_id}` | read | — | http_status |
| `settings` | `rule_list` | `GET /rules` | read | next_url | http_status |
| `settings` | `tag_child_create` | `POST /tags/{tag_id}/children` | write | — | http_status |
| `settings` | `tag_child_list` | `GET /tags/{tag_id}/children` | read | next_url | http_status |
| `settings` | `tag_conversation_list` | `GET /tags/{tag_id}/conversations` | read | next_url | http_status |
| `settings` | `tag_create` | `POST /tags` | write | — | http_status |
| `settings` | `tag_delete` | `DELETE /tags/{tag_id}` | write | — | http_status |
| `settings` | `tag_get` | `GET /tags/{tag_id}` | read | — | http_status |
| `settings` | `tag_list` | `GET /tags` | read | next_url | http_status |
| `settings` | `tag_update` | `PATCH /tags/{tag_id}` | write | — | http_status |
| `settings` | `team_rule_list` | `GET /teams/{team_id}/rules` | read | next_url | http_status |
| `settings` | `team_tag_create` | `POST /teams/{team_id}/tags` | write | — | http_status |
| `settings` | `team_tag_list` | `GET /teams/{team_id}/tags` | read | next_url | http_status |
| `settings` | `team_view_create` | `POST /teams/{team_id}/views` | write | — | http_status |
| `settings` | `team_view_list` | `GET /teams/{team_id}/views` | read | next_url | http_status |
| `settings` | `teammate_custom_field_list` | `GET /teammates/custom_fields` | read | next_url | http_status |
| `settings` | `teammate_rule_list` | `GET /teammates/{teammate_id}/rules` | read | next_url | http_status |
| `settings` | `teammate_tag_create` | `POST /teammates/{teammate_id}/tags` | write | — | http_status |
| `settings` | `teammate_tag_list` | `GET /teammates/{teammate_id}/tags` | read | next_url | http_status |
| `settings` | `view_get` | `GET /views/{view_id}` | read | — | http_status |
| `settings` | `view_list` | `GET /views` | read | next_url | http_status |
| `settings` | `view_teammate_add` | `POST /views/{view_id}/teammates` | write | — | http_status |
| `settings` | `view_update` | `PATCH /views/{view_id}` | write | — | http_status |
| `team` | `me_get` | `GET /me` | read | — | http_status |
| `team` | `team_get` | `GET /teams/{team_id}` | read | — | http_status |
| `team` | `team_list` | `GET /teams` | read | next_url | http_status |
| `team` | `team_teammate_add` | `POST /teams/{team_id}/teammates` | write | — | http_status |
| `team` | `team_teammate_delete` | `DELETE /teams/{team_id}/teammates` | write | — | http_status |
| `team` | `teammate_conversation_list` | `GET /teammates/{teammate_id}/conversations` | read | next_url | http_status |
| `team` | `teammate_get` | `GET /teammates/{teammate_id}` | read | — | http_status |
| `team` | `teammate_group_create` | `POST /teammate_groups` | write | — | http_status |
| `team` | `teammate_group_delete` | `DELETE /teammate_groups/{teammate_group_id}` | write | — | http_status |
| `team` | `teammate_group_get` | `GET /teammate_groups/{teammate_group_id}` | read | — | http_status |
| `team` | `teammate_group_inbox_add` | `POST /teammate_groups/{teammate_group_id}/inboxes` | write | — | http_status |
| `team` | `teammate_group_inbox_delete` | `DELETE /teammate_groups/{teammate_group_id}/inboxes` | write | — | http_status |
| `team` | `teammate_group_inbox_list` | `GET /teammate_groups/{teammate_group_id}/inboxes` | read | next_url | http_status |
| `team` | `teammate_group_list` | `GET /teammate_groups` | read | next_url | http_status |
| `team` | `teammate_group_team_add` | `POST /teammate_groups/{teammate_group_id}/teams` | write | — | http_status |
| `team` | `teammate_group_team_delete` | `DELETE /teammate_groups/{teammate_group_id}/teams` | write | — | http_status |
| `team` | `teammate_group_team_list` | `GET /teammate_groups/{teammate_group_id}/teams` | read | next_url | http_status |
| `team` | `teammate_group_teammate_add` | `POST /teammate_groups/{teammate_group_id}/teammates` | write | — | http_status |
| `team` | `teammate_group_teammate_delete` | `DELETE /teammate_groups/{teammate_group_id}/teammates` | write | — | http_status |
| `team` | `teammate_group_teammate_list` | `GET /teammate_groups/{teammate_group_id}/teammates` | read | next_url | http_status |
| `team` | `teammate_group_update` | `PATCH /teammate_groups/{teammate_group_id}` | write | — | http_status |
| `team` | `teammate_list` | `GET /teammates` | read | next_url | http_status |
| `team` | `teammate_update` | `PATCH /teammates/{teammate_id}` | write | — | http_status |
| `templates` | `message_template_create` | `POST /message_templates` | write | — | http_status |
| `templates` | `message_template_delete` | `DELETE /message_templates/{message_template_id}` | write | — | http_status |
| `templates` | `message_template_folder_child_create` | `POST /message_template_folders/{message_template_folder_id}/message_template_folders` | write | — | http_status |
| `templates` | `message_template_folder_child_list` | `GET /message_template_folders/{message_template_folder_id}/message_template_folders` | read | next_url | http_status |
| `templates` | `message_template_folder_create` | `POST /message_template_folders` | write | — | http_status |
| `templates` | `message_template_folder_delete` | `DELETE /message_template_folders/{message_template_folder_id}` | write | — | http_status |
| `templates` | `message_template_folder_get` | `GET /message_template_folders/{message_template_folder_id}` | read | — | http_status |
| `templates` | `message_template_folder_list` | `GET /message_template_folders` | read | next_url | http_status |
| `templates` | `message_template_folder_template_create` | `POST /message_template_folders/{message_template_folder_id}/message_templates` | write | — | http_status |
| `templates` | `message_template_folder_template_list` | `GET /message_template_folders/{message_template_folder_id}/message_templates` | read | next_url | http_status |
| `templates` | `message_template_folder_update` | `PATCH /message_template_folders/{message_template_folder_id}` | write | — | http_status |
| `templates` | `message_template_get` | `GET /message_templates/{message_template_id}` | read | — | http_status |
| `templates` | `message_template_list` | `GET /message_templates` | read | next_url | http_status |
| `templates` | `message_template_update` | `PATCH /message_templates/{message_template_id}` | write | — | http_status |
| `templates` | `signature_delete` | `DELETE /signatures/{signature_id}` | write | — | http_status |
| `templates` | `signature_get` | `GET /signatures/{signature_id}` | read | — | http_status |
| `templates` | `signature_update` | `PATCH /signatures/{signature_id}` | write | — | http_status |
| `templates` | `team_message_template_create` | `POST /teams/{team_id}/message_templates` | write | — | http_status |
| `templates` | `team_message_template_folder_create` | `POST /teams/{team_id}/message_template_folders` | write | — | http_status |
| `templates` | `team_message_template_folder_list` | `GET /teams/{team_id}/message_template_folders` | read | next_url | http_status |
| `templates` | `team_message_template_list` | `GET /teams/{team_id}/message_templates` | read | next_url | http_status |
| `templates` | `team_signature_create` | `POST /teams/{team_id}/signatures` | write | — | http_status |
| `templates` | `team_signature_list` | `GET /teams/{team_id}/signatures` | read | next_url | http_status |
| `templates` | `teammate_message_template_create` | `POST /teammates/{teammate_id}/message_templates` | write | — | http_status |
| `templates` | `teammate_message_template_folder_create` | `POST /teammates/{teammate_id}/message_template_folders` | write | — | http_status |
| `templates` | `teammate_message_template_folder_list` | `GET /teammates/{teammate_id}/message_template_folders` | read | next_url | http_status |
| `templates` | `teammate_message_template_list` | `GET /teammates/{teammate_id}/message_templates` | read | next_url | http_status |
| `templates` | `teammate_signature_create` | `POST /teammates/{teammate_id}/signatures` | write | — | http_status |
| `templates` | `teammate_signature_list` | `GET /teammates/{teammate_id}/signatures` | read | next_url | http_status |

Écrites à la main et gardées : `me_whoami`.

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `DELETE /contact_groups/{contact_group_id}` | dépréciée par la spécification | automatique |
| `DELETE /contact_groups/{contact_group_id}/contacts` | groupes de contacts dépréciés par la description (remplacés par les listes de contacts) : dernière opération non marquée | réglages |
| `GET /analytics/exports/{export_id}` | rend l'adresse de téléchargement d'un export d'activité (url) | réglages |
| `GET /comments/{comment_id}/download/{attachment_link_id}` | contenu binaire d'une pièce jointe (25 Mo au plus), au-delà de la limite des réponses | réglages |
| `GET /contact_groups` | dépréciée par la spécification | automatique |
| `GET /contact_groups/{contact_group_id}/contacts` | dépréciée par la spécification | automatique |
| `GET /custom_fields` | dépréciée par la spécification | automatique |
| `GET /download/{attachment_link_id}` | contenu binaire d'une pièce jointe (25 Mo au plus), au-delà de la limite des réponses | réglages |
| `GET /knowledge_base_articles/{article_id}/download/{attachment_id}` | contenu binaire d'une pièce jointe (25 Mo au plus), au-delà de la limite des réponses | réglages |
| `GET /message_templates/{message_template_id}/download/{attachment_link_id}` | contenu binaire d'une pièce jointe (25 Mo au plus), au-delà de la limite des réponses | réglages |
| `GET /messages/{message_id}/download/{attachment_link_id}` | contenu binaire d'une pièce jointe (25 Mo au plus), au-delà de la limite des réponses | réglages |
| `GET /teammates/{teammate_id}/contact_groups` | dépréciée par la spécification | automatique |
| `GET /teammates/{teammate_id}/inboxes` | dépréciée par la spécification | automatique |
| `GET /teams/{team_id}/contact_groups` | dépréciée par la spécification | automatique |
| `PATCH /channels/{channel_id}` | reçoit l'adresse de rappel d'un canal (settings.webhook_url), qui peut porter des identifiants | réglages |
| `POST /analytics/exports` | export d'activité rendu par une adresse de téléchargement (url) | réglages |
| `POST /contact_groups` | dépréciée par la spécification | automatique |
| `POST /contact_groups/{contact_group_id}/contacts` | dépréciée par la spécification | automatique |
| `POST /inboxes/{inbox_id}/channels` | reçoit les identifiants du canal (settings.credentials, settings.auth_token) et son adresse de rappel | réglages |
| `POST /teammates/{teammate_id}/contact_groups` | dépréciée par la spécification | automatique |
| `POST /teams/{team_id}/contact_groups` | dépréciée par la spécification | automatique |

## Écarts depuis la génération précédente

Première génération (version `0.1.0`, spécification `1.0.0`).

## Points à relire

- [x] `auth` : moyens bearer, oauth2_code : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai me_whoami ; « qui suis-je » me_whoami
- [x] `cases` : textes d'exemple remplacés par des textes fictifs ([cases.replace]) : 27
- [x] `excluded` : exclusions automatiques à confirmer (ou opérations à écrire à la main) : DELETE /contact_groups/{contact_group_id}, GET /contact_groups, GET /contact_groups/{contact_group_id}/contacts, GET /custom_fields, GET /teammates/{teammate_id}/contact_groups, GET /teammates/{teammate_id}/inboxes, GET /teams/{team_id}/contact_groups, POST /contact_groups, POST /contact_groups/{contact_group_id}/contacts, POST /teammates/{teammate_id}/contact_groups, POST /teams/{team_id}/contact_groups
- [x] `i18n` : clés lyxal_i18n connect.front.name, connect.front.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : analytic_report_create.filters : anyOf : forme la plus large (taille sérialisée bornée) ; channel_draft_create.body : longueur admise 1000000 (réglages [inputs.text_lengths]) ; channel_draft_create.quote_body : longueur admise 1000000 (réglages [inputs.text_lengths]) ; channel_incoming_message_create.body : longueur admise 1000000 (réglages [inputs.text_lengths]) ; channel_message_create.body : longueur admise 1000000 (réglages [inputs.text_lengths]) ; channel_message_create.text : longueur admise 200000 (réglages [inputs.text_lengths]) ; comment_reply_create.body : longueur admise 1000000 (réglages [inputs.text_lengths]) ; comment_update.body : longueur admise 1000000 (réglages [inputs.text_lengths]) ; contact_note_create.body : longueur admise 1000000 (réglages [inputs.text_lengths]) ; conversation_comment_create.body : longueur admise 1000000 (réglages [inputs.text_lengths]) ; conversation_create.comment.body : longueur admise 1000000 (réglages [inputs.text_lengths]) ; conversation_draft_create.body : longueur admise 1000000 (réglages [inputs.text_lengths]) ; conversation_draft_create.quote_body : longueur admise 1000000 (réglages [inputs.text_lengths]) ; conversation_message_create.body : longueur admise 1000000 (réglages [inputs.text_lengths]) ; conversation_message_create.quote_body : longueur admise 1000000 (réglages [inputs.text_lengths]) ; conversation_message_create.text : longueur admise 200000 (réglages [inputs.text_lengths]) ; draft_update.body : longueur admise 1000000 (réglages [inputs.text_lengths]) ; draft_update.quote_body : longueur admise 1000000 (réglages [inputs.text_lengths]) ; inbox_imported_message_create.body : longueur admise 1000000 (réglages [inputs.text_lengths]) ; knowledge_base_article_content_update.content : longueur admise 1000000 (réglages [inputs.text_lengths]) ; knowledge_base_article_create.content : longueur admise 1000000 (réglages [inputs.text_lengths]) ; knowledge_base_article_locale_content_update.content : longueur admise 1000000 (réglages [inputs.text_lengths]) ; knowledge_base_locale_article_create.content : longueur admise 1000000 (réglages [inputs.text_lengths]) ; message_template_create.body : longueur admise 1000000 (réglages [inputs.text_lengths]) ; message_template_folder_template_create.body : longueur admise 1000000 (réglages [inputs.text_lengths]) ; paramètre page_token non repris (réglages [inputs] query_omitted) ; signature_update.body : longueur admise 1000000 (réglages [inputs.text_lengths]) ; team_message_template_create.body : longueur admise 1000000 (réglages [inputs.text_lengths]) ; team_signature_create.body : longueur admise 1000000 (réglages [inputs.text_lengths]) ; teammate_message_template_create.body : longueur admise 1000000 (réglages [inputs.text_lengths]) ; teammate_signature_create.body : longueur admise 1000000 (réglages [inputs.text_lengths]) ; teammate_time_off_create.auto_responder.body : longueur admise 1000000 (réglages [inputs.text_lengths]) ; time_off_update.auto_responder.body : longueur admise 1000000 (réglages [inputs.text_lengths])
- [x] `license` : licence de la spécification : aucun fichier de licence dans le dépôt public de Front : description non recopiée dans le dépôt, lue pour les noms, chemins et schémas
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 1} (documentation du service) et limites des réponses (4 Mio)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : account_contact_delete, account_delete, channel_incoming_message_create, channel_message_create, contact_delete, contact_handle_delete, contact_list_contact_delete, contact_list_delete, contact_merge, conversation_delete, conversation_follower_delete, conversation_link_delete, conversation_message_create, conversation_tag_delete, draft_delete, inbox_imported_message_create, inbox_teammate_add, inbox_teammate_delete, knowledge_base_article_delete, knowledge_base_category_delete, message_template_delete, message_template_folder_delete, shift_teammate_delete, signature_delete, tag_delete, team_teammate_add, team_teammate_delete, teammate_group_delete, teammate_group_inbox_add, teammate_group_inbox_delete, teammate_group_team_add, teammate_group_team_delete, teammate_group_teammate_add, teammate_group_teammate_delete, teammate_update, time_off_delete
