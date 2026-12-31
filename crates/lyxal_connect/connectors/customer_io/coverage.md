# Couverture du connecteur `customer_io`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Customer.io API Reference, version `1.0.0` (OpenAPI 3.1.0)
* Empreinte de la spécification : `sha256:a04cd9e2664e886ef03536fb89eb82b7ecfc6efa661a9c32da33cc3170ee1657`
* Source : https://docs.customer.io/integrations/api/ (description OpenAPI, lue le 2026-12-31)
* Licence de la spécification : aucune : non recopiée dans le dépôt (empreinte dans coverage.md)
* Version du connecteur : `0.1.0`
* Opérations : 230 générées, 50 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `assets` | `asset_file_delete` | `DELETE /v1/assets/files/{id}` | write | — | json_pointer |
| `assets` | `asset_file_get` | `GET /v1/assets/files/{id}` | read | — | json_pointer |
| `assets` | `asset_file_update` | `PUT /v1/assets/files/{id}` | write | — | json_pointer |
| `assets` | `asset_folder_create` | `POST /v1/assets/folders` | write | — | json_pointer |
| `assets` | `asset_folder_delete` | `DELETE /v1/assets/folders/{id}` | write | — | json_pointer |
| `assets` | `asset_folder_get` | `GET /v1/assets/folders/{id}` | read | — | json_pointer |
| `assets` | `asset_folder_list` | `GET /v1/assets/folders` | read | page_number | json_pointer |
| `assets` | `asset_folder_update` | `PUT /v1/assets/folders/{id}` | write | — | json_pointer |
| `assets` | `asset_list` | `GET /v1/assets` | read | page_number | json_pointer |
| `broadcasts` | `broadcast_action_get` | `GET /v1/broadcasts/{broadcast_id}/actions/{action_id}` | read | — | json_pointer |
| `broadcasts` | `broadcast_action_language_get` | `GET /v1/broadcasts/{broadcast_id}/actions/{action_id}/language/{language}` | read | — | json_pointer |
| `broadcasts` | `broadcast_action_language_update` | `PUT /v1/broadcasts/{broadcast_id}/actions/{action_id}/language/{language}` | write | — | json_pointer |
| `broadcasts` | `broadcast_action_link_metric_get` | `GET /v1/broadcasts/{broadcast_id}/actions/{action_id}/metrics/links` | read | — | json_pointer |
| `broadcasts` | `broadcast_action_list` | `GET /v1/broadcasts/{broadcast_id}/actions` | read | — | json_pointer |
| `broadcasts` | `broadcast_action_metric_get` | `GET /v1/broadcasts/{broadcast_id}/actions/{action_id}/metrics` | read | — | json_pointer |
| `broadcasts` | `broadcast_action_update` | `PUT /v1/broadcasts/{broadcast_id}/actions/{action_id}` | write | — | json_pointer |
| `broadcasts` | `broadcast_get` | `GET /v1/broadcasts/{broadcast_id}` | read | — | json_pointer |
| `broadcasts` | `broadcast_link_metric_get` | `GET /v1/broadcasts/{broadcast_id}/metrics/links` | read | — | json_pointer |
| `broadcasts` | `broadcast_list` | `GET /v1/broadcasts` | read | — | json_pointer |
| `broadcasts` | `broadcast_message_list` | `GET /v1/broadcasts/{broadcast_id}/messages` | read | cursor_param | json_pointer |
| `broadcasts` | `broadcast_metric_get` | `GET /v1/broadcasts/{broadcast_id}/metrics` | read | — | json_pointer |
| `broadcasts` | `broadcast_trigger` | `POST /v1/campaigns/{broadcast_id}/triggers` | write | — | json_pointer |
| `broadcasts` | `broadcast_trigger_cancel` | `POST /v1/campaigns/{broadcast_id}/triggers/{trigger_id}/cancel` | write | — | json_pointer |
| `broadcasts` | `broadcast_trigger_error_list` | `GET /v1/campaigns/{broadcast_id}/triggers/{trigger_id}/errors` | read | cursor_param | json_pointer |
| `broadcasts` | `broadcast_trigger_get` | `GET /v1/campaigns/{broadcast_id}/triggers/{trigger_id}` | read | — | json_pointer |
| `broadcasts` | `broadcast_trigger_list` | `GET /v1/broadcasts/{broadcast_id}/triggers` | read | — | json_pointer |
| `campaigns` | `campaign_action_get` | `GET /v1/campaigns/{campaign_id}/actions/{action_id}` | read | — | json_pointer |
| `campaigns` | `campaign_action_language_get` | `GET /v1/campaigns/{campaign_id}/actions/{action_id}/language/{language}` | read | — | json_pointer |
| `campaigns` | `campaign_action_language_update` | `PUT /v1/campaigns/{campaign_id}/actions/{action_id}/language/{language}` | write | — | json_pointer |
| `campaigns` | `campaign_action_link_metric_get` | `GET /v1/campaigns/{campaign_id}/actions/{action_id}/metrics/links` | read | — | json_pointer |
| `campaigns` | `campaign_action_list` | `GET /v1/campaigns/{campaign_id}/actions` | read | cursor_param | json_pointer |
| `campaigns` | `campaign_action_metric_get` | `GET /v1/campaigns/{campaign_id}/actions/{action_id}/metrics` | read | — | json_pointer |
| `campaigns` | `campaign_action_update` | `PUT /v1/campaigns/{campaign_id}/actions/{action_id}` | write | — | json_pointer |
| `campaigns` | `campaign_get` | `GET /v1/campaigns/{campaign_id}` | read | — | json_pointer |
| `campaigns` | `campaign_journey_metric_get` | `GET /v1/campaigns/{campaign_id}/journey_metrics` | read | — | json_pointer |
| `campaigns` | `campaign_link_metric_get` | `GET /v1/campaigns/{campaign_id}/metrics/links` | read | — | json_pointer |
| `campaigns` | `campaign_list` | `GET /v1/campaigns` | read | — | json_pointer |
| `campaigns` | `campaign_message_list` | `GET /v1/campaigns/{campaign_id}/messages` | read | cursor_param | json_pointer |
| `campaigns` | `campaign_metric_get` | `GET /v1/campaigns/{campaign_id}/metrics` | read | — | json_pointer |
| `collections` | `collection_create` | `POST /v1/collections` | write | — | json_pointer |
| `collections` | `collection_delete` | `DELETE /v1/collections/{collection_id}` | write | — | json_pointer |
| `collections` | `collection_get` | `GET /v1/collections/{collection_id}` | read | — | json_pointer |
| `collections` | `collection_list` | `GET /v1/collections` | read | — | json_pointer |
| `collections` | `collection_row_list` | `GET /v1/collections/{collection_id}/content` | read | cursor_param | json_pointer |
| `collections` | `collection_row_replace` | `PUT /v1/collections/{collection_id}/content` | write | — | json_pointer |
| `collections` | `collection_row_write` | `POST /v1/collections/{collection_id}/writes` | write | — | json_pointer |
| `collections` | `collection_source_check` | `POST /v1/collections/sources/{source_id}/check` | read | — | json_pointer |
| `collections` | `collection_source_delete` | `DELETE /v1/collections/sources/{source_id}` | write | — | json_pointer |
| `collections` | `collection_source_get` | `GET /v1/collections/sources/{source_id}` | read | — | json_pointer |
| `collections` | `collection_source_list` | `GET /v1/collections/sources` | read | — | json_pointer |
| `collections` | `collection_sync_delete` | `DELETE /v1/collections/{collection_id}/sync` | write | — | json_pointer |
| `collections` | `collection_sync_get` | `GET /v1/collections/{collection_id}/sync` | read | — | json_pointer |
| `collections` | `collection_sync_reject_list` | `GET /v1/collections/{collection_id}/sync/rejects` | read | cursor_param | json_pointer |
| `collections` | `collection_sync_run` | `POST /v1/collections/{collection_id}/sync/poll` | write | — | json_pointer |
| `collections` | `collection_sync_set` | `PUT /v1/collections/{collection_id}/sync` | write | — | json_pointer |
| `collections` | `collection_update` | `PUT /v1/collections/{collection_id}` | write | — | json_pointer |
| `collections` | `collection_write_get` | `GET /v1/collections/{collection_id}/writes/{write_id}` | read | — | json_pointer |
| `live_notifications` | `live_notification_end` | `POST /v1/live_notifications/end` | write | — | json_pointer |
| `live_notifications` | `live_notification_get` | `GET /v1/live_notifications/{instance_id}` | read | — | json_pointer |
| `live_notifications` | `live_notification_start` | `POST /v1/live_notifications/start` | write | — | json_pointer |
| `live_notifications` | `live_notification_update` | `POST /v1/live_notifications/update` | write | — | json_pointer |
| `messages` | `message_archive_get` | `GET /v1/messages/{message_id}/archived_message` | read | — | json_pointer |
| `messages` | `message_get` | `GET /v1/messages/{message_id}` | read | — | json_pointer |
| `messages` | `message_list` | `GET /v1/messages` | read | cursor_param | json_pointer |
| `newsletters` | `newsletter_activate` | `POST /v1/newsletters/{newsletter_id}/activate` | write | — | json_pointer |
| `newsletters` | `newsletter_content_get` | `GET /v1/newsletters/{newsletter_id}/contents/{content_id}` | read | — | json_pointer |
| `newsletters` | `newsletter_content_link_metric_get` | `GET /v1/newsletters/{newsletter_id}/contents/{content_id}/metrics/links` | read | — | json_pointer |
| `newsletters` | `newsletter_content_list` | `GET /v1/newsletters/{newsletter_id}/contents` | read | — | json_pointer |
| `newsletters` | `newsletter_content_metric_get` | `GET /v1/newsletters/{newsletter_id}/contents/{content_id}/metrics` | read | — | json_pointer |
| `newsletters` | `newsletter_content_update` | `PUT /v1/newsletters/{newsletter_id}/contents/{content_id}` | write | — | json_pointer |
| `newsletters` | `newsletter_create` | `POST /v1/newsletters` | write | — | json_pointer |
| `newsletters` | `newsletter_delete` | `DELETE /v1/newsletters/{newsletter_id}` | write | — | json_pointer |
| `newsletters` | `newsletter_get` | `GET /v1/newsletters/{newsletter_id}` | read | — | json_pointer |
| `newsletters` | `newsletter_language_create` | `POST /v1/newsletters/{newsletter_id}/language` | write | — | json_pointer |
| `newsletters` | `newsletter_language_delete` | `DELETE /v1/newsletters/{newsletter_id}/language/{language}` | write | — | json_pointer |
| `newsletters` | `newsletter_language_get` | `GET /v1/newsletters/{newsletter_id}/language/{language}` | read | — | json_pointer |
| `newsletters` | `newsletter_language_update` | `PUT /v1/newsletters/{newsletter_id}/language/{language}` | write | — | json_pointer |
| `newsletters` | `newsletter_link_metric_get` | `GET /v1/newsletters/{newsletter_id}/metrics/links` | read | — | json_pointer |
| `newsletters` | `newsletter_list` | `GET /v1/newsletters` | read | cursor_param | json_pointer |
| `newsletters` | `newsletter_message_list` | `GET /v1/newsletters/{newsletter_id}/messages` | read | cursor_param | json_pointer |
| `newsletters` | `newsletter_metric_get` | `GET /v1/newsletters/{newsletter_id}/metrics` | read | — | json_pointer |
| `newsletters` | `newsletter_schedule` | `POST /v1/newsletters/{newsletter_id}/schedule` | write | — | json_pointer |
| `newsletters` | `newsletter_send` | `POST /v1/newsletters/{newsletter_id}/send` | write | — | json_pointer |
| `newsletters` | `newsletter_test_group_create` | `POST /v1/newsletters/{newsletter_id}/test_groups` | write | — | json_pointer |
| `newsletters` | `newsletter_test_group_list` | `GET /v1/newsletters/{newsletter_id}/test_groups` | read | — | json_pointer |
| `newsletters` | `newsletter_test_language_create` | `POST /v1/newsletters/{newsletter_id}/test_group/{test_group_id}/language` | write | — | json_pointer |
| `newsletters` | `newsletter_test_language_delete` | `DELETE /v1/newsletters/{newsletter_id}/test_group/{test_group_id}/language/{language}` | write | — | json_pointer |
| `newsletters` | `newsletter_test_language_get` | `GET /v1/newsletters/{newsletter_id}/test_group/{test_group_id}/language/{language}` | read | — | json_pointer |
| `newsletters` | `newsletter_test_language_update` | `PUT /v1/newsletters/{newsletter_id}/test_group/{test_group_id}/language/{language}` | write | — | json_pointer |
| `newsletters` | `newsletter_trigger` | `POST /v1/newsletters/{newsletter_id}/triggers` | write | — | json_pointer |
| `newsletters` | `newsletter_trigger_cancel` | `POST /v1/newsletters/{newsletter_id}/triggers/{trigger_id}/cancel` | write | — | json_pointer |
| `objects` | `object_get` | `GET /v1/objects/{object_type_id}/{object_id}/attributes` | read | — | json_pointer |
| `objects` | `object_relationship_list` | `GET /v1/objects/{object_type_id}/{object_id}/relationships` | read | cursor_param | json_pointer |
| `objects` | `object_search` | `POST /v1/objects` | read | cursor_param | json_pointer |
| `objects` | `object_type_list` | `GET /v1/object_types` | read | — | json_pointer |
| `people` | `activity_list` | `GET /v1/activities` | read | cursor_param | json_pointer |
| `people` | `person_activity_list` | `GET /v1/customers/{customer_id}/activities` | read | cursor_param | json_pointer |
| `people` | `person_batch_get` | `POST /v1/customers/attributes` | read | — | json_pointer |
| `people` | `person_find` | `GET /v1/customers` | read | — | json_pointer |
| `people` | `person_get` | `GET /v1/customers/{customer_id}/attributes` | read | — | json_pointer |
| `people` | `person_message_list` | `GET /v1/customers/{customer_id}/messages` | read | cursor_param | json_pointer |
| `people` | `person_optout_list` | `GET /v1/customers/{customer_id}/optouts` | read | — | json_pointer |
| `people` | `person_optout_update` | `PUT /v1/customers/{customer_id}/optouts` | write | — | json_pointer |
| `people` | `person_relationship_list` | `GET /v1/customers/{customer_id}/relationships` | read | cursor_param | json_pointer |
| `people` | `person_search` | `POST /v1/customers` | read | cursor_param | json_pointer |
| `people` | `person_segment_list` | `GET /v1/customers/{customer_id}/segments` | read | — | json_pointer |
| `people` | `person_subscription_get` | `GET /v1/customers/{customer_id}/subscription_preferences` | read | — | json_pointer |
| `segments` | `segment_count_get` | `GET /v1/segments/{segment_id}/customer_count` | read | — | json_pointer |
| `segments` | `segment_create` | `POST /v1/segments` | write | — | json_pointer |
| `segments` | `segment_delete` | `DELETE /v1/segments/{segment_id}` | write | — | json_pointer |
| `segments` | `segment_get` | `GET /v1/segments/{segment_id}` | read | — | json_pointer |
| `segments` | `segment_list` | `GET /v1/segments` | read | — | json_pointer |
| `segments` | `segment_person_list` | `GET /v1/segments/{segment_id}/membership` | read | cursor_param | json_pointer |
| `segments` | `segment_usage_get` | `GET /v1/segments/{segment_id}/used_by` | read | — | json_pointer |
| `studio_emails` | `studio_email_change_list` | `GET /v1/design_studio/emails/{id}/unpublished_changes` | read | — | json_pointer |
| `studio_emails` | `studio_email_create` | `POST /v1/design_studio/emails` | write | — | json_pointer |
| `studio_emails` | `studio_email_delete` | `DELETE /v1/design_studio/emails/{id}` | write | — | json_pointer |
| `studio_emails` | `studio_email_get` | `GET /v1/design_studio/emails/{id}` | read | — | json_pointer |
| `studio_emails` | `studio_email_language_create` | `POST /v1/design_studio/emails/{id}/languages` | write | — | json_pointer |
| `studio_emails` | `studio_email_language_delete` | `DELETE /v1/design_studio/emails/{id}/languages/{language}` | write | — | json_pointer |
| `studio_emails` | `studio_email_language_get` | `GET /v1/design_studio/emails/{id}/languages/{language}` | read | — | json_pointer |
| `studio_emails` | `studio_email_language_list` | `GET /v1/design_studio/emails/{id}/languages` | read | — | json_pointer |
| `studio_emails` | `studio_email_language_update` | `PUT /v1/design_studio/emails/{id}/languages/{language}` | write | — | json_pointer |
| `studio_emails` | `studio_email_link` | `POST /v1/design_studio/emails/{id}/link` | write | — | json_pointer |
| `studio_emails` | `studio_email_list` | `GET /v1/design_studio/emails` | read | — | json_pointer |
| `studio_emails` | `studio_email_preview` | `POST /v1/design_studio/emails/{id}/preview` | read | — | json_pointer |
| `studio_emails` | `studio_email_publish` | `POST /v1/design_studio/emails/{id}/publish` | write | — | json_pointer |
| `studio_emails` | `studio_email_publish_status_get` | `GET /v1/design_studio/emails/{id}/publish_status` | read | — | json_pointer |
| `studio_emails` | `studio_email_render_get` | `GET /v1/design_studio/emails/{id}/render` | read | — | json_pointer |
| `studio_emails` | `studio_email_review_get` | `GET /v1/design_studio/emails/{id}/review` | read | — | json_pointer |
| `studio_emails` | `studio_email_test_send` | `POST /v1/design_studio/emails/{id}/test_send` | write | — | json_pointer |
| `studio_emails` | `studio_email_update` | `PUT /v1/design_studio/emails/{id}` | write | — | json_pointer |
| `studio_emails` | `studio_email_version_create` | `POST /v1/design_studio/emails/{id}/versions` | write | — | json_pointer |
| `studio_emails` | `studio_email_version_delete` | `DELETE /v1/design_studio/emails/{id}/versions/{version_id}` | write | — | json_pointer |
| `studio_emails` | `studio_email_version_get` | `GET /v1/design_studio/emails/{id}/versions/{version_id}` | read | — | json_pointer |
| `studio_emails` | `studio_email_version_list` | `GET /v1/design_studio/emails/{id}/versions` | read | — | json_pointer |
| `studio_emails` | `studio_email_version_restore` | `POST /v1/design_studio/emails/{id}/versions/{version_id}/restore` | write | — | json_pointer |
| `studio_library` | `studio_component_create` | `POST /v1/design_studio/components` | write | — | json_pointer |
| `studio_library` | `studio_component_delete` | `DELETE /v1/design_studio/components/{id}` | write | — | json_pointer |
| `studio_library` | `studio_component_get` | `GET /v1/design_studio/components/{id}` | read | — | json_pointer |
| `studio_library` | `studio_component_list` | `GET /v1/design_studio/components` | read | — | json_pointer |
| `studio_library` | `studio_component_update` | `PUT /v1/design_studio/components/{id}` | write | — | json_pointer |
| `studio_library` | `studio_folder_create` | `POST /v1/design_studio/folders` | write | — | json_pointer |
| `studio_library` | `studio_folder_delete` | `DELETE /v1/design_studio/folders/{id}` | write | — | json_pointer |
| `studio_library` | `studio_folder_get` | `GET /v1/design_studio/folders/{id}` | read | — | json_pointer |
| `studio_library` | `studio_folder_list` | `GET /v1/design_studio/folders` | read | page_number | json_pointer |
| `studio_library` | `studio_folder_update` | `PUT /v1/design_studio/folders/{id}` | write | — | json_pointer |
| `studio_messages` | `studio_in_app_change_list` | `GET /v1/design_studio/in_app/{id}/unpublished_changes` | read | — | json_pointer |
| `studio_messages` | `studio_in_app_create` | `POST /v1/design_studio/in_app` | write | — | json_pointer |
| `studio_messages` | `studio_in_app_delete` | `DELETE /v1/design_studio/in_app/{id}` | write | — | json_pointer |
| `studio_messages` | `studio_in_app_get` | `GET /v1/design_studio/in_app/{id}` | read | — | json_pointer |
| `studio_messages` | `studio_in_app_link` | `POST /v1/design_studio/in_app/{id}/link` | write | — | json_pointer |
| `studio_messages` | `studio_in_app_list` | `GET /v1/design_studio/in_app` | read | — | json_pointer |
| `studio_messages` | `studio_in_app_publish` | `POST /v1/design_studio/in_app/{id}/publish` | write | — | json_pointer |
| `studio_messages` | `studio_in_app_render_get` | `GET /v1/design_studio/in_app/{id}/render` | read | — | json_pointer |
| `studio_messages` | `studio_in_app_update` | `PUT /v1/design_studio/in_app/{id}` | write | — | json_pointer |
| `studio_messages` | `studio_sms_create` | `POST /v1/design_studio/sms` | write | — | json_pointer |
| `studio_messages` | `studio_sms_delete` | `DELETE /v1/design_studio/sms/{id}` | write | — | json_pointer |
| `studio_messages` | `studio_sms_get` | `GET /v1/design_studio/sms/{id}` | read | — | json_pointer |
| `studio_messages` | `studio_sms_link` | `POST /v1/design_studio/sms/{id}/link` | write | — | json_pointer |
| `studio_messages` | `studio_sms_list` | `GET /v1/design_studio/sms` | read | — | json_pointer |
| `studio_messages` | `studio_sms_publish` | `POST /v1/design_studio/sms/{id}/publish` | write | — | json_pointer |
| `studio_messages` | `studio_sms_update` | `PUT /v1/design_studio/sms/{id}` | write | — | json_pointer |
| `studio_messages` | `studio_whatsapp_create` | `POST /v1/design_studio/whatsapp` | write | — | json_pointer |
| `studio_messages` | `studio_whatsapp_delete` | `DELETE /v1/design_studio/whatsapp/{id}` | write | — | json_pointer |
| `studio_messages` | `studio_whatsapp_get` | `GET /v1/design_studio/whatsapp/{id}` | read | — | json_pointer |
| `studio_messages` | `studio_whatsapp_link` | `POST /v1/design_studio/whatsapp/{id}/link` | write | — | json_pointer |
| `studio_messages` | `studio_whatsapp_list` | `GET /v1/design_studio/whatsapp` | read | — | json_pointer |
| `studio_messages` | `studio_whatsapp_publish` | `POST /v1/design_studio/whatsapp/{id}/publish` | write | — | json_pointer |
| `studio_messages` | `studio_whatsapp_status_get` | `GET /v1/design_studio/whatsapp/{id}/status` | read | — | json_pointer |
| `studio_messages` | `studio_whatsapp_submit` | `POST /v1/design_studio/whatsapp/{id}/submit` | write | — | json_pointer |
| `studio_messages` | `studio_whatsapp_update` | `PUT /v1/design_studio/whatsapp/{id}` | write | — | json_pointer |
| `subscriptions` | `optout_list` | `GET /v1/optouts` | read | cursor_param | json_pointer |
| `subscriptions` | `subscription_channel_list` | `GET /v1/subscription_channels` | read | — | json_pointer |
| `subscriptions` | `subscription_topic_list` | `GET /v1/subscription_topics` | read | — | json_pointer |
| `suppressions` | `suppression_add` | `POST /v1/esp/suppression/{suppression_type}/{email_address}` | write | — | json_pointer |
| `suppressions` | `suppression_delete` | `DELETE /v1/esp/suppression/{suppression_type}/{email_address}` | write | — | json_pointer |
| `suppressions` | `suppression_domain_list` | `GET /v1/esp/domains/{domain_name}/suppression/{suppression_type}` | read | cursor_param | json_pointer |
| `suppressions` | `suppression_find` | `GET /v1/esp/search_suppression/{email_address}` | read | — | json_pointer |
| `suppressions` | `suppression_list` | `GET /v1/esp/suppression/{suppression_type}` | read | offset_limit | json_pointer |
| `tracking` | `account_region_get` | `GET /api/v1/accounts/region` | read | — | json_pointer |
| `tracking` | `anonymous_event_send` | `POST /api/v1/events` | write | — | json_pointer |
| `tracking` | `delivery_metric_send` | `POST /api/v1/metrics` | write | — | json_pointer |
| `tracking` | `entity_send` | `POST /api/v2/entity` | write | — | json_pointer |
| `tracking` | `form_submit` | `POST /api/v1/forms/{form_id}/submit` | write | — | json_pointer |
| `tracking` | `person_delete` | `DELETE /api/v1/customers/{identifier}` | write | — | json_pointer |
| `tracking` | `person_device_delete` | `DELETE /api/v1/customers/{identifier}/devices/{device_id}` | write | — | json_pointer |
| `tracking` | `person_device_set` | `PUT /api/v1/customers/{identifier}/devices` | write | — | json_pointer |
| `tracking` | `person_event_send` | `POST /api/v1/customers/{identifier}/events` | write | — | json_pointer |
| `tracking` | `person_merge` | `POST /api/v1/merge_customers` | write | — | json_pointer |
| `tracking` | `person_suppress` | `POST /api/v1/customers/{identifier}/suppress` | write | — | json_pointer |
| `tracking` | `person_unsuppress` | `POST /api/v1/customers/{identifier}/unsuppress` | write | — | json_pointer |
| `tracking` | `person_update` | `PUT /api/v1/customers/{identifier}` | write | — | json_pointer |
| `tracking` | `segment_person_add` | `POST /api/v1/segments/{segment_id}/add_customers` | write | — | json_pointer |
| `tracking` | `segment_person_remove` | `POST /api/v1/segments/{segment_id}/remove_customers` | write | — | json_pointer |
| `transactional` | `email_send` | `POST /v1/send/email` | write | — | json_pointer |
| `transactional` | `in_app_send` | `POST /v1/send/in_app` | write | — | json_pointer |
| `transactional` | `inbox_message_send` | `POST /v1/send/inbox_message` | write | — | json_pointer |
| `transactional` | `push_send` | `POST /v1/send/push` | write | — | json_pointer |
| `transactional` | `sms_send` | `POST /v1/send/sms` | write | — | json_pointer |
| `transactional` | `transactional_content_get` | `GET /v1/transactional/{transactional_id}/contents/{content_id}` | read | — | json_pointer |
| `transactional` | `transactional_content_list` | `GET /v1/transactional/{transactional_id}/contents` | read | — | json_pointer |
| `transactional` | `transactional_content_update` | `PUT /v1/transactional/{transactional_id}/content/{content_id}` | write | — | json_pointer |
| `transactional` | `transactional_get` | `GET /v1/transactional/{transactional_id}` | read | — | json_pointer |
| `transactional` | `transactional_language_get` | `GET /v1/transactional/{transactional_id}/language/{language}` | read | — | json_pointer |
| `transactional` | `transactional_language_update` | `PUT /v1/transactional/{transactional_id}/language/{language}` | write | — | json_pointer |
| `transactional` | `transactional_link_metric_get` | `GET /v1/transactional/{transactional_id}/metrics/links` | read | — | json_pointer |
| `transactional` | `transactional_list` | `GET /v1/transactional` | read | — | json_pointer |
| `transactional` | `transactional_message_list` | `GET /v1/transactional/{transactional_id}/messages` | read | cursor_param | json_pointer |
| `transactional` | `transactional_metric_get` | `GET /v1/transactional/{transactional_id}/metrics` | read | — | json_pointer |
| `transactional` | `web_push_send` | `POST /v1/send/web_push` | write | — | json_pointer |
| `transactional` | `whatsapp_send` | `POST /v1/send/whatsapp` | write | — | json_pointer |
| `workspace` | `audit_log_get` | `GET /v1/audit_logs/{id}` | read | — | json_pointer |
| `workspace` | `audit_log_list` | `GET /v1/audit_logs` | read | — | json_pointer |
| `workspace` | `data_index_attribute_set` | `POST /v1/data_index/attributes` | write | — | json_pointer |
| `workspace` | `data_index_event_set` | `POST /v1/data_index/events` | write | — | json_pointer |
| `workspace` | `export_delivery_create` | `POST /v1/exports/deliveries` | write | — | json_pointer |
| `workspace` | `export_get` | `GET /v1/exports/{export_id}` | read | — | json_pointer |
| `workspace` | `export_list` | `GET /v1/exports` | read | — | json_pointer |
| `workspace` | `export_person_create` | `POST /v1/exports/customers` | write | — | json_pointer |
| `workspace` | `import_get` | `GET /v1/imports/{import_id}` | read | — | json_pointer |
| `workspace` | `ip_address_list` | `GET /v1/info/ip_addresses` | read | — | json_pointer |
| `workspace` | `sender_identity_get` | `GET /v1/sender_identities/{sender_id}` | read | — | json_pointer |
| `workspace` | `sender_identity_list` | `GET /v1/sender_identities` | read | cursor_param | json_pointer |
| `workspace` | `sender_identity_usage_get` | `GET /v1/sender_identities/{sender_id}/used_by` | read | — | json_pointer |
| `workspace` | `snippet_create` | `POST /v1/snippets` | write | — | json_pointer |
| `workspace` | `snippet_delete` | `DELETE /v1/snippets/{snippet_name}` | write | — | json_pointer |
| `workspace` | `snippet_list` | `GET /v1/snippets` | read | — | json_pointer |
| `workspace` | `snippet_set` | `PUT /v1/snippets` | write | — | json_pointer |
| `workspace` | `workspace_list` | `GET /v1/workspaces` | read | — | json_pointer |

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `DELETE /v1/design_studio/emails/{id}/languages/{language}/preview_link` | lien d'aperçu public d'un message | réglages |
| `DELETE /v1/design_studio/emails/{id}/preview_link` | lien d'aperçu public d'un message | réglages |
| `DELETE /v1/design_studio/sms/{id}/preview_link` | lien d'aperçu public d'un message | réglages |
| `DELETE /v1/design_studio/whatsapp/{id}/preview_link` | lien d'aperçu public d'un message | réglages |
| `DELETE /v1/reporting_webhooks/{webhook_id}` | adresse de rappel, qui peut porter un secret : réglée dans Customer.io | réglages |
| `GET /v1/account/audit_logs` | demande une clé du journal ou un jeton de compte de service, pas la clé d'un espace de travail | réglages |
| `GET /v1/account/audit_logs/{id}` | demande une clé du journal ou un jeton de compte de service, pas la clé d'un espace de travail | réglages |
| `GET /v1/design_studio/emails/{id}/inbox_previews/{run_id}` | aperçus facturés rendus en images par des adresses à clé | réglages |
| `GET /v1/design_studio/emails/{id}/inbox_previews/{run_id}/captures/{client_id}` | aperçus facturés rendus en images par des adresses à clé | réglages |
| `GET /v1/design_studio/emails/{id}/languages/{language}/preview_link` | lien d'aperçu public d'un message | réglages |
| `GET /v1/design_studio/emails/{id}/preview_link` | lien d'aperçu public d'un message | réglages |
| `GET /v1/design_studio/inbox_previews/clients` | aperçus facturés rendus en images par des adresses à clé | réglages |
| `GET /v1/design_studio/inbox_previews/credits` | aperçus facturés rendus en images par des adresses à clé | réglages |
| `GET /v1/design_studio/inbox_previews/jobs` | aperçus facturés rendus en images par des adresses à clé | réglages |
| `GET /v1/design_studio/sms/{id}/preview_link` | lien d'aperçu public d'un message | réglages |
| `GET /v1/design_studio/whatsapp/{id}/preview_link` | lien d'aperçu public d'un message | réglages |
| `GET /v1/exports/{export_id}/download` | rend une adresse signée | réglages |
| `GET /v1/reporting_webhooks` | adresse de rappel, qui peut porter un secret : réglée dans Customer.io | réglages |
| `GET /v1/reporting_webhooks/{webhook_id}` | adresse de rappel, qui peut porter un secret : réglée dans Customer.io | réglages |
| `GET /v1/subscription_center/{customer_id}/token` | rend un jeton du centre d'abonnement d'une personne | réglages |
| `PATCH /v1/design_studio/emails/{id}/languages/{language}/preview_link` | lien d'aperçu public d'un message | réglages |
| `PATCH /v1/design_studio/emails/{id}/preview_link` | lien d'aperçu public d'un message | réglages |
| `PATCH /v1/design_studio/sms/{id}/preview_link` | lien d'aperçu public d'un message | réglages |
| `PATCH /v1/design_studio/whatsapp/{id}/preview_link` | lien d'aperçu public d'un message | réglages |
| `POST /alias` | API Pipelines : clé d'une source, autre hôte ; l'API Track fait le même travail | réglages |
| `POST /api/v1/push/events` | dépréciée par le service | réglages |
| `POST /api/v2/batch` | lot dont une partie peut être refusée : entity_send, un élément à la fois | réglages |
| `POST /batch` | API Pipelines : clé d'une source, autre hôte ; l'API Track fait le même travail | réglages |
| `POST /group` | API Pipelines : clé d'une source, autre hôte ; l'API Track fait le même travail | réglages |
| `POST /identify` | API Pipelines : clé d'une source, autre hôte ; l'API Track fait le même travail | réglages |
| `POST /page` | API Pipelines : clé d'une source, autre hôte ; l'API Track fait le même travail | réglages |
| `POST /screen` | API Pipelines : clé d'une source, autre hôte ; l'API Track fait le même travail | réglages |
| `POST /track` | API Pipelines : clé d'une source, autre hôte ; l'API Track fait le même travail | réglages |
| `POST /unsubscribe/{delivery_id}` | page de désinscription appelée par le destinataire | réglages |
| `POST /v1/assets/files` | envoi en multipart/form-data | réglages |
| `POST /v1/collections/sources` | reçoit les identifiants d'un stockage | réglages |
| `POST /v1/design_studio/emails/{id}/inbox_previews` | aperçus facturés rendus en images par des adresses à clé | réglages |
| `POST /v1/design_studio/emails/{id}/languages/{language}/preview_link` | lien d'aperçu public d'un message | réglages |
| `POST /v1/design_studio/emails/{id}/languages/{language}/preview_link/snapshot` | lien d'aperçu public d'un message | réglages |
| `POST /v1/design_studio/emails/{id}/preview_link` | lien d'aperçu public d'un message | réglages |
| `POST /v1/design_studio/emails/{id}/preview_link/snapshot` | lien d'aperçu public d'un message | réglages |
| `POST /v1/design_studio/sms/{id}/preview_link` | lien d'aperçu public d'un message | réglages |
| `POST /v1/design_studio/sms/{id}/preview_link/snapshot` | lien d'aperçu public d'un message | réglages |
| `POST /v1/design_studio/whatsapp/{id}/preview_link` | lien d'aperçu public d'un message | réglages |
| `POST /v1/design_studio/whatsapp/{id}/preview_link/snapshot` | lien d'aperçu public d'un message | réglages |
| `POST /v1/imports` | reçoit l'adresse d'un fichier, qui peut être signée | réglages |
| `POST /v1/live_notifications/batch` | lot dont une partie peut être refusée : une notification à la fois | réglages |
| `POST /v1/reporting_webhooks` | adresse de rappel, qui peut porter un secret : réglée dans Customer.io | réglages |
| `POST /v1/service_accounts/oauth/token` | rend un jeton de session | réglages |
| `PUT /v1/reporting_webhooks/{webhook_id}` | adresse de rappel, qui peut porter un secret : réglée dans Customer.io | réglages |

## Écarts depuis la génération précédente

Première génération (version `0.1.0`, spécification `1.0.0`).

## Points à relire

- [x] `auth` : moyens bearer : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai workspace_list ; « qui suis-je » absent
- [x] `cases` : textes d'exemple remplacés par des textes fictifs ([cases.replace]) : 14
- [x] `core` : règle manquante du Core (signalée au CTO, non ajoutée) : uuid en texte (la règle uuid du Core n'accepte qu'un UUID natif) : remplacé par regex
- [x] `effects` : POST /v1/collections/sources/{source_id}/check : effet read imposé par les réglages ; POST /v1/customers : effet read imposé par les réglages ; POST /v1/customers/attributes : effet read imposé par les réglages ; POST /v1/design_studio/emails/{id}/preview : effet read imposé par les réglages ; POST /v1/objects : effet read imposé par les réglages
- [x] `i18n` : clés lyxal_i18n connect.customer_io.name, connect.customer_io.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : PUT /v1/broadcasts/{broadcast_id}/actions/{action_id} : propriétés du corps non reprises (réglages [inputs.body_omitted]) : broadcast_id ; PUT /v1/broadcasts/{broadcast_id}/actions/{action_id}/language/{language} : propriétés du corps non reprises (réglages [inputs.body_omitted]) : broadcast_id ; PUT /v1/campaigns/{campaign_id}/actions/{action_id} : propriétés du corps non reprises (réglages [inputs.body_omitted]) : broadcast_id, campaign_id ; PUT /v1/campaigns/{campaign_id}/actions/{action_id}/language/{language} : propriétés du corps non reprises (réglages [inputs.body_omitted]) : broadcast_id, campaign_id ; anonymous_event_send.data : oneOf : forme la plus large (taille sérialisée bornée) ; broadcast_action_language_update.body : longueur admise 1000000 (réglages [inputs.text_lengths]) ; broadcast_action_language_update.body_amp : longueur admise 1000000 (réglages [inputs.text_lengths]) ; broadcast_action_language_update.body_json : longueur admise 1000000 (réglages [inputs.text_lengths]) ; broadcast_action_update.body : longueur admise 1000000 (réglages [inputs.text_lengths]) ; broadcast_action_update.body_amp : longueur admise 1000000 (réglages [inputs.text_lengths]) ; broadcast_action_update.body_json : longueur admise 1000000 (réglages [inputs.text_lengths]) ; broadcast_trigger.per_user_data[].phone : règle phone déduite du nom ; campaign_action_language_update.body : longueur admise 1000000 (réglages [inputs.text_lengths]) ; campaign_action_language_update.body_amp : longueur admise 1000000 (réglages [inputs.text_lengths]) ; campaign_action_language_update.body_json : longueur admise 1000000 (réglages [inputs.text_lengths]) ; campaign_action_update.body : longueur admise 1000000 (réglages [inputs.text_lengths]) ; campaign_action_update.body_amp : longueur admise 1000000 (réglages [inputs.text_lengths]) ; campaign_action_update.body_json : longueur admise 1000000 (réglages [inputs.text_lengths]) ; delivery_metric_send.recipient : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; email_send.body : longueur admise 1000000 (réglages [inputs.text_lengths]) ; email_send.body_amp : longueur admise 1000000 (réglages [inputs.text_lengths]) ; email_send.body_plain : longueur admise 1000000 (réglages [inputs.text_lengths]) ; email_send.identifiers : oneOf : formes au choix, propriétés de toutes les formes admises ; email_send.transactional_message_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; en-tête X-Workspace-Id non repris (réglages [inputs] headers_omitted) ; entity_send.attributes : oneOf : forme la plus large (taille sérialisée bornée) ; entity_send.cio_relationships[].identifiers : anyOf : formes au choix, propriétés de toutes les formes admises ; entity_send.cio_relationships[].relationship_attributes : oneOf : forme la plus large (taille sérialisée bornée) ; entity_send.device : anyOf : formes au choix, propriétés de toutes les formes admises ; entity_send.identifiers : anyOf : formes au choix, propriétés de toutes les formes admises ; entity_send.identifiers.phone : règle phone déduite du nom ; entity_send.primary : oneOf : formes au choix, propriétés de toutes les formes admises ; entity_send.secondary : oneOf : formes au choix, propriétés de toutes les formes admises ; entity_send.timestamp_ms : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; form_submit.data : oneOf : forme la plus large (taille sérialisée bornée) ; in_app_send.identifiers : oneOf : formes au choix, propriétés de toutes les formes admises ; in_app_send.transactional_message_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; inbox_message_send.identifiers : oneOf : formes au choix, propriétés de toutes les formes admises ; inbox_message_send.transactional_message_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; live_notification_end.push_payload.alert.body : longueur admise 1000000 (réglages [inputs.text_lengths]) ; live_notification_start.identifiers.phone : règle phone déduite du nom ; live_notification_start.push_payload.alert.body : longueur admise 1000000 (réglages [inputs.text_lengths]) ; live_notification_update.push_payload.alert.body : longueur admise 1000000 (réglages [inputs.text_lengths]) ; newsletter_content_update.body : longueur admise 1000000 (réglages [inputs.text_lengths]) ; newsletter_content_update.body_amp : longueur admise 1000000 (réglages [inputs.text_lengths]) ; newsletter_content_update.body_plain : longueur admise 1000000 (réglages [inputs.text_lengths]) ; newsletter_create.body : longueur admise 1000000 (réglages [inputs.text_lengths]) ; newsletter_create.body_json : longueur admise 1000000 (réglages [inputs.text_lengths]) ; newsletter_create.body_plain : longueur admise 1000000 (réglages [inputs.text_lengths]) ; newsletter_language_create.body : longueur admise 1000000 (réglages [inputs.text_lengths]) ; newsletter_language_create.body_amp : longueur admise 1000000 (réglages [inputs.text_lengths]) ; newsletter_language_create.body_json : longueur admise 1000000 (réglages [inputs.text_lengths]) ; newsletter_language_create.body_plain : longueur admise 1000000 (réglages [inputs.text_lengths]) ; newsletter_language_update.body : longueur admise 1000000 (réglages [inputs.text_lengths]) ; newsletter_language_update.body_amp : longueur admise 1000000 (réglages [inputs.text_lengths]) ; newsletter_language_update.body_plain : longueur admise 1000000 (réglages [inputs.text_lengths]) ; newsletter_test_language_create.body : longueur admise 1000000 (réglages [inputs.text_lengths]) ; newsletter_test_language_create.body_amp : longueur admise 1000000 (réglages [inputs.text_lengths]) ; newsletter_test_language_create.body_json : longueur admise 1000000 (réglages [inputs.text_lengths]) ; newsletter_test_language_create.body_plain : longueur admise 1000000 (réglages [inputs.text_lengths]) ; newsletter_test_language_update.body : longueur admise 1000000 (réglages [inputs.text_lengths]) ; newsletter_test_language_update.body_amp : longueur admise 1000000 (réglages [inputs.text_lengths]) ; newsletter_test_language_update.body_plain : longueur admise 1000000 (réglages [inputs.text_lengths]) ; newsletter_trigger.per_user_data[].phone : règle phone déduite du nom ; paramètre keys non repris (réglages [inputs] query_omitted) ; person_event_send.data : oneOf : forme la plus large (taille sérialisée bornée) ; person_merge.primary : oneOf : formes au choix, propriétés de toutes les formes admises ; person_merge.secondary : oneOf : formes au choix, propriétés de toutes les formes admises ; push_send.identifiers : oneOf : formes au choix, propriétés de toutes les formes admises ; push_send.to : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; push_send.transactional_message_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; sms_send.identifiers : oneOf : formes au choix, propriétés de toutes les formes admises ; sms_send.transactional_message_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; snippet_create.value : longueur admise 1000000 (réglages [inputs.text_lengths]) ; snippet_set.value : longueur admise 1000000 (réglages [inputs.text_lengths]) ; studio_component_create.content : longueur admise 1000000 (réglages [inputs.text_lengths]) ; studio_component_update.content : longueur admise 1000000 (réglages [inputs.text_lengths]) ; studio_email_create.content.amp : longueur admise 1000000 (réglages [inputs.text_lengths]) ; studio_email_create.content.html : longueur admise 1000000 (réglages [inputs.text_lengths]) ; studio_email_create.envelope.headers[].value : longueur admise 1000000 (réglages [inputs.text_lengths]) ; studio_email_create.transformers.url_parameters.parameters[].value : longueur admise 1000000 (réglages [inputs.text_lengths]) ; studio_email_language_create.content.amp : longueur admise 1000000 (réglages [inputs.text_lengths]) ; studio_email_language_create.content.html : longueur admise 1000000 (réglages [inputs.text_lengths]) ; studio_email_language_create.envelope.headers[].value : longueur admise 1000000 (réglages [inputs.text_lengths]) ; studio_email_language_create.transformers.url_parameters.parameters[].value : longueur admise 1000000 (réglages [inputs.text_lengths]) ; studio_email_language_update.content.amp : longueur admise 1000000 (réglages [inputs.text_lengths]) ; studio_email_language_update.content.html : longueur admise 1000000 (réglages [inputs.text_lengths]) ; studio_email_language_update.envelope.headers[].value : longueur admise 1000000 (réglages [inputs.text_lengths]) ; studio_email_language_update.transformers.url_parameters.parameters[].value : longueur admise 1000000 (réglages [inputs.text_lengths]) ; studio_email_update.content.amp : longueur admise 1000000 (réglages [inputs.text_lengths]) ; studio_email_update.content.html : longueur admise 1000000 (réglages [inputs.text_lengths]) ; studio_email_update.envelope.headers[].value : longueur admise 1000000 (réglages [inputs.text_lengths]) ; studio_email_update.transformers.url_parameters.parameters[].value : longueur admise 1000000 (réglages [inputs.text_lengths]) ; studio_in_app_create.content : longueur admise 1000000 (réglages [inputs.text_lengths]) ; studio_in_app_update.content : longueur admise 1000000 (réglages [inputs.text_lengths]) ; studio_sms_create.content : longueur admise 1000000 (réglages [inputs.text_lengths]) ; studio_sms_update.content : longueur admise 1000000 (réglages [inputs.text_lengths]) ; studio_whatsapp_create.content : longueur admise 1000000 (réglages [inputs.text_lengths]) ; studio_whatsapp_update.content : longueur admise 1000000 (réglages [inputs.text_lengths]) ; transactional_content_update.body : longueur admise 1000000 (réglages [inputs.text_lengths]) ; transactional_content_update.body_amp : longueur admise 1000000 (réglages [inputs.text_lengths]) ; transactional_content_update.headers[].value : longueur admise 1000000 (réglages [inputs.text_lengths]) ; transactional_language_update.body : longueur admise 1000000 (réglages [inputs.text_lengths]) ; transactional_language_update.body_amp : longueur admise 1000000 (réglages [inputs.text_lengths]) ; transactional_language_update.headers[].value : longueur admise 1000000 (réglages [inputs.text_lengths]) ; web_push_send.identifiers : oneOf : formes au choix, propriétés de toutes les formes admises ; web_push_send.transactional_message_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; whatsapp_send.identifiers : oneOf : formes au choix, propriétés de toutes les formes admises ; whatsapp_send.transactional_message_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée)
- [x] `license` : licence de la spécification : aucune : non recopiée dans le dépôt (empreinte dans coverage.md)
- [x] `output` : 14 succès dont la description ne dit pas le contenu, rendus tels quels sauf une page HTML (output.format any) : anonymous_event_send, collection_sync_run, delivery_metric_send, entity_send, person_delete, person_device_delete, person_device_set, person_event_send, person_merge, person_suppress, person_unsuppress, person_update, segment_person_add, segment_person_remove ; audit_log_list : réponse entière (service_accounts, users à côté de data) ; studio_email_publish_status_get : réponse entière (status à côté de mappings) ; studio_email_review_get : réponse entière (checks, node_id, score, status à côté de findings)
- [x] `pagination` : broadcast_action_link_metric_get : liste sans pagination reconnue (none) ; broadcast_action_list : liste sans pagination reconnue (none) ; broadcast_link_metric_get : liste sans pagination reconnue (none) ; broadcast_list : liste sans pagination reconnue (none) ; broadcast_trigger_list : liste sans pagination reconnue (none) ; campaign_action_link_metric_get : liste sans pagination reconnue (none) ; campaign_link_metric_get : liste sans pagination reconnue (none) ; campaign_list : liste sans pagination reconnue (none) ; collection_list : liste sans pagination reconnue (none) ; collection_source_list : liste sans pagination reconnue (none) ; export_list : liste sans pagination reconnue (none) ; ip_address_list : liste sans pagination reconnue (none) ; newsletter_content_link_metric_get : liste sans pagination reconnue (none) ; newsletter_content_list : liste sans pagination reconnue (none) ; newsletter_link_metric_get : liste sans pagination reconnue (none) ; newsletter_test_group_list : liste sans pagination reconnue (none) ; object_type_list : liste sans pagination reconnue (none) ; person_batch_get : liste sans pagination reconnue (none) ; person_find : liste sans pagination reconnue (none) ; person_optout_list : liste sans pagination reconnue (none) ; person_segment_list : liste sans pagination reconnue (none) ; segment_list : liste sans pagination reconnue (none) ; snippet_list : liste sans pagination reconnue (none) ; studio_email_language_list : liste sans pagination reconnue (none) ; studio_email_version_list : liste sans pagination reconnue (none) ; subscription_channel_list : liste sans pagination reconnue (none) ; subscription_topic_list : liste sans pagination reconnue (none) ; transactional_content_list : liste sans pagination reconnue (none) ; transactional_link_metric_get : liste sans pagination reconnue (none) ; transactional_list : liste sans pagination reconnue (none) ; workspace_list : liste sans pagination reconnue (none)
- [x] `polling` : déclencheurs polling proposés (opération de liste à réponse propre { items, cursor }, CONNECTORS.md §15) : studio_folder_list (created_after, updated_after)
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 10} (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs secrets retirés des réponses (output.redact) : /action/headers (4), /action/url (4), /actions/*/headers (2), /actions/*/url (2), /archived_message/headers (1), /archived_message/url (1), /content/headers (3), /contents/*/headers (1), error_download_url (1), warning_download_url (1), webpush_auth (2), webpush_p256dh (2) ; entrées au nom secret acceptées avec leur raison ([secrets.inputs]) : custom_device.token, device.token
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : asset_file_delete, asset_folder_delete, broadcast_action_language_update, broadcast_action_update, broadcast_trigger, campaign_action_language_update, campaign_action_update, collection_delete, collection_row_replace, collection_source_delete, collection_sync_delete, email_send, entity_send, in_app_send, inbox_message_send, live_notification_end, live_notification_start, live_notification_update, newsletter_activate, newsletter_content_update, newsletter_create, newsletter_delete, newsletter_language_delete, newsletter_language_update, newsletter_schedule, newsletter_send, newsletter_test_language_delete, newsletter_trigger, person_delete, person_device_delete, person_merge, person_optout_update, person_suppress, person_unsuppress, push_send, segment_delete, sms_send, snippet_delete, snippet_set, studio_component_delete, studio_email_delete, studio_email_language_delete, studio_email_publish, studio_email_test_send, studio_email_version_delete, studio_folder_delete, studio_in_app_delete, studio_in_app_publish, studio_sms_delete, studio_sms_publish, studio_whatsapp_delete, studio_whatsapp_publish, studio_whatsapp_submit, suppression_add, suppression_delete, transactional_content_update, transactional_language_update, web_push_send, whatsapp_send
- [x] `webhooks` : webhooks lus (vérification, poignée de main et cycle de vie à écrire à la main, CONNECTORS.md §14) : reportingWebhook
