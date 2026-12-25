# Couverture du connecteur `klaviyo`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Klaviyo API, version `2026-10-15` (OpenAPI 3.0.2)
* Empreinte de la spécification : `sha256:ed3a9a9fd426f2bcb6db3f8e9fbdb8389ac950378dc8710649320d3d3d550520`
* Source : https://raw.githubusercontent.com/klaviyo/openapi/main/openapi/stable.json
* Licence de la spécification : MIT (dépôt klaviyo/openapi), texte recopié dans specs/klaviyo/LICENSE
* Version du connecteur : `0.1.0`
* Opérations : 233 générées, 203 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `accounts` | `account_get` | `GET /api/accounts/{id}` | read | — | json_pointer |
| `accounts` | `account_list` | `GET /api/accounts` | read | next_url | json_pointer |
| `campaigns` | `campaign_audience_campaign_get` | `GET /api/campaign-audiences/{id}/campaign` | read | — | json_pointer |
| `campaigns` | `campaign_audience_clone` | `POST /api/campaign-audience-clone` | write | — | json_pointer |
| `campaigns` | `campaign_audience_create` | `POST /api/campaign-audiences` | write | — | json_pointer |
| `campaigns` | `campaign_audience_delete` | `DELETE /api/campaign-audiences/{id}` | write | — | json_pointer |
| `campaigns` | `campaign_audience_get` | `GET /api/campaign-audiences/{id}` | read | — | json_pointer |
| `campaigns` | `campaign_audience_message_list` | `GET /api/campaign-audiences/{id}/campaign-messages` | read | next_url | json_pointer |
| `campaigns` | `campaign_audience_update` | `PATCH /api/campaign-audiences/{id}` | write | — | json_pointer |
| `campaigns` | `campaign_campaign_audience_list` | `GET /api/campaigns/{id}/campaign-audiences` | read | next_url | json_pointer |
| `campaigns` | `campaign_campaign_message_list` | `GET /api/campaigns/{id}/campaign-messages` | read | next_url | json_pointer |
| `campaigns` | `campaign_clone` | `POST /api/campaign-clone` | write | — | json_pointer |
| `campaigns` | `campaign_create` | `POST /api/campaigns` | write | — | json_pointer |
| `campaigns` | `campaign_delete` | `DELETE /api/campaigns/{id}` | write | — | json_pointer |
| `campaigns` | `campaign_get` | `GET /api/campaigns/{id}` | read | — | json_pointer |
| `campaigns` | `campaign_list` | `GET /api/campaigns` | read | next_url | json_pointer |
| `campaigns` | `campaign_message_audience_get` | `GET /api/campaign-messages/{id}/campaign-audience` | read | — | json_pointer |
| `campaigns` | `campaign_message_campaign_get` | `GET /api/campaign-messages/{id}/campaign` | read | — | json_pointer |
| `campaigns` | `campaign_message_clone` | `POST /api/campaign-message-clone` | write | — | json_pointer |
| `campaigns` | `campaign_message_create` | `POST /api/campaign-messages` | write | — | json_pointer |
| `campaigns` | `campaign_message_delete` | `DELETE /api/campaign-messages/{id}` | write | — | json_pointer |
| `campaigns` | `campaign_message_get` | `GET /api/campaign-messages/{id}` | read | — | json_pointer |
| `campaigns` | `campaign_message_image_get` | `GET /api/campaign-messages/{id}/image` | read | — | json_pointer |
| `campaigns` | `campaign_message_image_update` | `PATCH /api/campaign-messages/{id}/relationships/image` | write | — | json_pointer |
| `campaigns` | `campaign_message_list` | `GET /api/campaign-messages` | read | next_url | json_pointer |
| `campaigns` | `campaign_message_schedule` | `POST /api/campaign-message-schedule` | write | — | json_pointer |
| `campaigns` | `campaign_message_schedule_update` | `PATCH /api/campaign-message-schedule/{id}` | write | — | json_pointer |
| `campaigns` | `campaign_message_tag_list` | `GET /api/campaign-messages/{id}/tags` | read | next_url | json_pointer |
| `campaigns` | `campaign_message_template_assign` | `POST /api/campaign-message-assign-template` | write | — | json_pointer |
| `campaigns` | `campaign_message_template_get` | `GET /api/campaign-messages/{id}/template` | read | — | json_pointer |
| `campaigns` | `campaign_message_update` | `PATCH /api/campaign-messages/{id}` | write | — | json_pointer |
| `campaigns` | `campaign_message_variation_list` | `GET /api/campaign-messages/{id}/campaign-variations` | read | next_url | json_pointer |
| `campaigns` | `campaign_recipient_estimation_get` | `GET /api/campaign-recipient-estimations/{id}` | read | — | json_pointer |
| `campaigns` | `campaign_recipient_estimation_job_get` | `GET /api/campaign-recipient-estimation-jobs/{id}` | read | — | json_pointer |
| `campaigns` | `campaign_recipient_estimation_refresh` | `POST /api/campaign-recipient-estimation-jobs` | write | — | json_pointer |
| `campaigns` | `campaign_send` | `POST /api/campaign-send-jobs` | write | — | json_pointer |
| `campaigns` | `campaign_send_job_cancel` | `PATCH /api/campaign-send-jobs/{id}` | write | — | json_pointer |
| `campaigns` | `campaign_send_job_get` | `GET /api/campaign-send-jobs/{id}` | read | — | json_pointer |
| `campaigns` | `campaign_tag_list` | `GET /api/campaigns/{id}/tags` | read | next_url | json_pointer |
| `campaigns` | `campaign_update` | `PATCH /api/campaigns/{id}` | write | — | json_pointer |
| `campaigns` | `campaign_variation_create` | `POST /api/campaign-variations` | write | — | json_pointer |
| `campaigns` | `campaign_variation_delete` | `DELETE /api/campaign-variations/{id}` | write | — | json_pointer |
| `campaigns` | `campaign_variation_get` | `GET /api/campaign-variations/{id}` | read | — | json_pointer |
| `campaigns` | `campaign_variation_image_get` | `GET /api/campaign-variations/{id}/image` | read | — | json_pointer |
| `campaigns` | `campaign_variation_message_get` | `GET /api/campaign-variations/{id}/campaign-message` | read | — | json_pointer |
| `campaigns` | `campaign_variation_translation_get` | `GET /api/campaign-variations/{id}/translation` | read | — | json_pointer |
| `campaigns` | `campaign_variation_update` | `PATCH /api/campaign-variations/{id}` | write | — | json_pointer |
| `catalogs` | `back_in_stock_subscription_create` | `POST /api/back-in-stock-subscriptions` | write | — | json_pointer |
| `catalogs` | `catalog_category_create` | `POST /api/catalog-categories` | write | — | json_pointer |
| `catalogs` | `catalog_category_delete` | `DELETE /api/catalog-categories/{id}` | write | — | json_pointer |
| `catalogs` | `catalog_category_get` | `GET /api/catalog-categories/{id}` | read | — | json_pointer |
| `catalogs` | `catalog_category_item_list` | `GET /api/catalog-categories/{id}/items` | read | next_url | json_pointer |
| `catalogs` | `catalog_category_items_add` | `POST /api/catalog-categories/{id}/relationships/items` | write | — | json_pointer |
| `catalogs` | `catalog_category_items_remove` | `DELETE /api/catalog-categories/{id}/relationships/items` | write | — | json_pointer |
| `catalogs` | `catalog_category_items_replace` | `PATCH /api/catalog-categories/{id}/relationships/items` | write | — | json_pointer |
| `catalogs` | `catalog_category_list` | `GET /api/catalog-categories` | read | next_url | json_pointer |
| `catalogs` | `catalog_category_update` | `PATCH /api/catalog-categories/{id}` | write | — | json_pointer |
| `catalogs` | `catalog_item_categories_add` | `POST /api/catalog-items/{id}/relationships/categories` | write | — | json_pointer |
| `catalogs` | `catalog_item_categories_remove` | `DELETE /api/catalog-items/{id}/relationships/categories` | write | — | json_pointer |
| `catalogs` | `catalog_item_categories_replace` | `PATCH /api/catalog-items/{id}/relationships/categories` | write | — | json_pointer |
| `catalogs` | `catalog_item_category_list` | `GET /api/catalog-items/{id}/categories` | read | next_url | json_pointer |
| `catalogs` | `catalog_item_create` | `POST /api/catalog-items` | write | — | json_pointer |
| `catalogs` | `catalog_item_delete` | `DELETE /api/catalog-items/{id}` | write | — | json_pointer |
| `catalogs` | `catalog_item_get` | `GET /api/catalog-items/{id}` | read | — | json_pointer |
| `catalogs` | `catalog_item_list` | `GET /api/catalog-items` | read | next_url | json_pointer |
| `catalogs` | `catalog_item_update` | `PATCH /api/catalog-items/{id}` | write | — | json_pointer |
| `catalogs` | `catalog_item_variant_list` | `GET /api/catalog-items/{id}/variants` | read | next_url | json_pointer |
| `catalogs` | `catalog_variant_create` | `POST /api/catalog-variants` | write | — | json_pointer |
| `catalogs` | `catalog_variant_delete` | `DELETE /api/catalog-variants/{id}` | write | — | json_pointer |
| `catalogs` | `catalog_variant_get` | `GET /api/catalog-variants/{id}` | read | — | json_pointer |
| `catalogs` | `catalog_variant_list` | `GET /api/catalog-variants` | read | next_url | json_pointer |
| `catalogs` | `catalog_variant_update` | `PATCH /api/catalog-variants/{id}` | write | — | json_pointer |
| `coupons` | `coupon_code_coupon_get` | `GET /api/coupon-codes/{id}/coupon` | read | — | json_pointer |
| `coupons` | `coupon_code_create` | `POST /api/coupon-codes` | write | — | json_pointer |
| `coupons` | `coupon_code_delete` | `DELETE /api/coupon-codes/{id}` | write | — | json_pointer |
| `coupons` | `coupon_code_get` | `GET /api/coupon-codes/{id}` | read | — | json_pointer |
| `coupons` | `coupon_code_list` | `GET /api/coupon-codes` | read | next_url | json_pointer |
| `coupons` | `coupon_code_update` | `PATCH /api/coupon-codes/{id}` | write | — | json_pointer |
| `coupons` | `coupon_coupon_code_list` | `GET /api/coupons/{id}/coupon-codes` | read | next_url | json_pointer |
| `coupons` | `coupon_create` | `POST /api/coupons` | write | — | json_pointer |
| `coupons` | `coupon_delete` | `DELETE /api/coupons/{id}` | write | — | json_pointer |
| `coupons` | `coupon_get` | `GET /api/coupons/{id}` | read | — | json_pointer |
| `coupons` | `coupon_list` | `GET /api/coupons` | read | next_url | json_pointer |
| `coupons` | `coupon_update` | `PATCH /api/coupons/{id}` | write | — | json_pointer |
| `events` | `event_create` | `POST /api/events` | write | — | json_pointer |
| `events` | `event_get` | `GET /api/events/{id}` | read | — | json_pointer |
| `events` | `event_list` | `GET /api/events` | read | next_url | json_pointer |
| `events` | `event_metric_get` | `GET /api/events/{id}/metric` | read | — | json_pointer |
| `events` | `event_profile_get` | `GET /api/events/{id}/profile` | read | — | json_pointer |
| `flows` | `flow_action_delete` | `DELETE /api/flow-actions/{id}` | write | — | json_pointer |
| `flows` | `flow_action_flow_get` | `GET /api/flow-actions/{id}/flow` | read | — | json_pointer |
| `flows` | `flow_action_get` | `GET /api/flow-actions/{id}` | read | — | json_pointer |
| `flows` | `flow_action_message_list` | `GET /api/flow-actions/{id}/flow-messages` | read | next_url | json_pointer |
| `flows` | `flow_delete` | `DELETE /api/flows/{id}` | write | — | json_pointer |
| `flows` | `flow_flow_action_list` | `GET /api/flows/{id}/flow-actions` | read | next_url | json_pointer |
| `flows` | `flow_get` | `GET /api/flows/{id}` | read | — | json_pointer |
| `flows` | `flow_list` | `GET /api/flows` | read | next_url | json_pointer |
| `flows` | `flow_message_action_get` | `GET /api/flow-messages/{id}/flow-action` | read | — | json_pointer |
| `flows` | `flow_message_get` | `GET /api/flow-messages/{id}` | read | — | json_pointer |
| `flows` | `flow_message_template_get` | `GET /api/flow-messages/{id}/template` | read | — | json_pointer |
| `flows` | `flow_tag_list` | `GET /api/flows/{id}/tags` | read | next_url | json_pointer |
| `flows` | `flow_update` | `PATCH /api/flows/{id}` | write | — | json_pointer |
| `forms` | `form_create` | `POST /api/forms` | write | — | json_pointer |
| `forms` | `form_delete` | `DELETE /api/forms/{id}` | write | — | json_pointer |
| `forms` | `form_form_version_list` | `GET /api/forms/{id}/form-versions` | read | next_url | json_pointer |
| `forms` | `form_get` | `GET /api/forms/{id}` | read | — | json_pointer |
| `forms` | `form_list` | `GET /api/forms` | read | next_url | json_pointer |
| `forms` | `form_publish` | `POST /api/form-publish-jobs` | write | — | json_pointer |
| `forms` | `form_unpublish` | `POST /api/form-unpublish-jobs` | write | — | json_pointer |
| `forms` | `form_update` | `PATCH /api/forms/{id}` | write | — | json_pointer |
| `forms` | `form_version_form_get` | `GET /api/form-versions/{id}/form` | read | — | json_pointer |
| `forms` | `form_version_get` | `GET /api/form-versions/{id}` | read | — | json_pointer |
| `images` | `image_get` | `GET /api/images/{id}` | read | — | json_pointer |
| `images` | `image_import` | `POST /api/images` | write | — | json_pointer |
| `images` | `image_list` | `GET /api/images` | read | next_url | json_pointer |
| `images` | `image_update` | `PATCH /api/images/{id}` | write | — | json_pointer |
| `lists` | `list_create` | `POST /api/lists` | write | — | json_pointer |
| `lists` | `list_delete` | `DELETE /api/lists/{id}` | write | — | json_pointer |
| `lists` | `list_flow_list` | `GET /api/lists/{id}/flow-triggers` | read | next_url | json_pointer |
| `lists` | `list_get` | `GET /api/lists/{id}` | read | — | json_pointer |
| `lists` | `list_list` | `GET /api/lists` | read | next_url | json_pointer |
| `lists` | `list_profile_list` | `GET /api/lists/{id}/profiles` | read | next_url | json_pointer |
| `lists` | `list_profiles_add` | `POST /api/lists/{id}/relationships/profiles` | write | — | json_pointer |
| `lists` | `list_profiles_remove` | `DELETE /api/lists/{id}/relationships/profiles` | write | — | json_pointer |
| `lists` | `list_tag_list` | `GET /api/lists/{id}/tags` | read | next_url | json_pointer |
| `lists` | `list_update` | `PATCH /api/lists/{id}` | write | — | json_pointer |
| `messages` | `conversation_message_send` | `POST /api/conversation-messages` | write | — | json_pointer |
| `metrics` | `custom_metric_create` | `POST /api/custom-metrics` | write | — | json_pointer |
| `metrics` | `custom_metric_delete` | `DELETE /api/custom-metrics/{id}` | write | — | json_pointer |
| `metrics` | `custom_metric_get` | `GET /api/custom-metrics/{id}` | read | — | json_pointer |
| `metrics` | `custom_metric_list` | `GET /api/custom-metrics` | read | next_url | json_pointer |
| `metrics` | `custom_metric_metric_list` | `GET /api/custom-metrics/{id}/metrics` | read | next_url | json_pointer |
| `metrics` | `custom_metric_update` | `PATCH /api/custom-metrics/{id}` | write | — | json_pointer |
| `metrics` | `mapped_metric_custom_metric_get` | `GET /api/mapped-metrics/{id}/custom-metric` | read | — | json_pointer |
| `metrics` | `mapped_metric_get` | `GET /api/mapped-metrics/{id}` | read | — | json_pointer |
| `metrics` | `mapped_metric_list` | `GET /api/mapped-metrics` | read | next_url | json_pointer |
| `metrics` | `mapped_metric_metric_get` | `GET /api/mapped-metrics/{id}/metric` | read | — | json_pointer |
| `metrics` | `mapped_metric_update` | `PATCH /api/mapped-metrics/{id}` | write | — | json_pointer |
| `metrics` | `metric_aggregate_query` | `POST /api/metric-aggregates` | read | — | json_pointer |
| `metrics` | `metric_flow_list` | `GET /api/metrics/{id}/flow-triggers` | read | next_url | json_pointer |
| `metrics` | `metric_get` | `GET /api/metrics/{id}` | read | — | json_pointer |
| `metrics` | `metric_list` | `GET /api/metrics` | read | next_url | json_pointer |
| `metrics` | `metric_metric_property_list` | `GET /api/metrics/{id}/metric-properties` | read | next_url | json_pointer |
| `metrics` | `metric_property_get` | `GET /api/metric-properties/{id}` | read | — | json_pointer |
| `metrics` | `metric_property_metric_get` | `GET /api/metric-properties/{id}/metric` | read | — | json_pointer |
| `profiles` | `profile_conversation_get` | `GET /api/profiles/{id}/conversation` | read | — | json_pointer |
| `profiles` | `profile_conversation_list` | `GET /api/profiles/{id}/conversations` | read | next_url | json_pointer |
| `profiles` | `profile_create` | `POST /api/profiles` | write | — | json_pointer |
| `profiles` | `profile_deletion_request` | `POST /api/data-privacy-deletion-jobs` | write | — | json_pointer |
| `profiles` | `profile_get` | `GET /api/profiles/{id}` | read | — | json_pointer |
| `profiles` | `profile_list` | `GET /api/profiles` | read | next_url | json_pointer |
| `profiles` | `profile_list_list` | `GET /api/profiles/{id}/lists` | read | next_url | json_pointer |
| `profiles` | `profile_merge` | `POST /api/profile-merge` | write | — | json_pointer |
| `profiles` | `profile_segment_list` | `GET /api/profiles/{id}/segments` | read | next_url | json_pointer |
| `profiles` | `profile_subscribe` | `POST /api/profile-subscription-bulk-create-jobs` | write | — | json_pointer |
| `profiles` | `profile_suppress` | `POST /api/profile-suppression-bulk-create-jobs` | write | — | json_pointer |
| `profiles` | `profile_suppression_job_get` | `GET /api/profile-suppression-bulk-create-jobs/{job_id}` | read | — | json_pointer |
| `profiles` | `profile_suppression_job_list` | `GET /api/profile-suppression-bulk-create-jobs` | read | next_url | json_pointer |
| `profiles` | `profile_unsubscribe` | `POST /api/profile-subscription-bulk-delete-jobs` | write | — | json_pointer |
| `profiles` | `profile_unsuppress` | `POST /api/profile-suppression-bulk-delete-jobs` | write | — | json_pointer |
| `profiles` | `profile_unsuppression_job_get` | `GET /api/profile-suppression-bulk-delete-jobs/{job_id}` | read | — | json_pointer |
| `profiles` | `profile_unsuppression_job_list` | `GET /api/profile-suppression-bulk-delete-jobs` | read | next_url | json_pointer |
| `profiles` | `profile_update` | `PATCH /api/profiles/{id}` | write | — | json_pointer |
| `profiles` | `profile_upsert` | `POST /api/profile-import` | write | — | json_pointer |
| `reporting` | `campaign_report_query` | `POST /api/campaign-values-reports` | read | — | json_pointer |
| `reporting` | `flow_report_query` | `POST /api/flow-values-reports` | read | — | json_pointer |
| `reporting` | `flow_series_report_query` | `POST /api/flow-series-reports` | read | — | json_pointer |
| `reporting` | `form_report_query` | `POST /api/form-values-reports` | read | — | json_pointer |
| `reporting` | `form_series_report_query` | `POST /api/form-series-reports` | read | — | json_pointer |
| `reporting` | `segment_report_query` | `POST /api/segment-values-reports` | read | — | json_pointer |
| `reporting` | `segment_series_report_query` | `POST /api/segment-series-reports` | read | — | json_pointer |
| `reviews` | `review_get` | `GET /api/reviews/{id}` | read | — | json_pointer |
| `reviews` | `review_list` | `GET /api/reviews` | read | next_url | json_pointer |
| `reviews` | `review_update` | `PATCH /api/reviews/{id}` | write | — | json_pointer |
| `segments` | `segment_create` | `POST /api/segments` | write | — | json_pointer |
| `segments` | `segment_delete` | `DELETE /api/segments/{id}` | write | — | json_pointer |
| `segments` | `segment_flow_list` | `GET /api/segments/{id}/flow-triggers` | read | next_url | json_pointer |
| `segments` | `segment_get` | `GET /api/segments/{id}` | read | — | json_pointer |
| `segments` | `segment_list` | `GET /api/segments` | read | next_url | json_pointer |
| `segments` | `segment_profile_list` | `GET /api/segments/{id}/profiles` | read | next_url | json_pointer |
| `segments` | `segment_tag_list` | `GET /api/segments/{id}/tags` | read | next_url | json_pointer |
| `segments` | `segment_update` | `PATCH /api/segments/{id}` | write | — | json_pointer |
| `tags` | `tag_campaigns_add` | `POST /api/tags/{id}/relationships/campaigns` | write | — | json_pointer |
| `tags` | `tag_campaigns_remove` | `DELETE /api/tags/{id}/relationships/campaigns` | write | — | json_pointer |
| `tags` | `tag_create` | `POST /api/tags` | write | — | json_pointer |
| `tags` | `tag_delete` | `DELETE /api/tags/{id}` | write | — | json_pointer |
| `tags` | `tag_flows_add` | `POST /api/tags/{id}/relationships/flows` | write | — | json_pointer |
| `tags` | `tag_flows_remove` | `DELETE /api/tags/{id}/relationships/flows` | write | — | json_pointer |
| `tags` | `tag_get` | `GET /api/tags/{id}` | read | — | json_pointer |
| `tags` | `tag_group_create` | `POST /api/tag-groups` | write | — | json_pointer |
| `tags` | `tag_group_delete` | `DELETE /api/tag-groups/{id}` | write | — | json_pointer |
| `tags` | `tag_group_get` | `GET /api/tag-groups/{id}` | read | — | json_pointer |
| `tags` | `tag_group_list` | `GET /api/tag-groups` | read | next_url | json_pointer |
| `tags` | `tag_group_tag_list` | `GET /api/tag-groups/{id}/tags` | read | next_url | json_pointer |
| `tags` | `tag_group_update` | `PATCH /api/tag-groups/{id}` | write | — | json_pointer |
| `tags` | `tag_list` | `GET /api/tags` | read | next_url | json_pointer |
| `tags` | `tag_lists_add` | `POST /api/tags/{id}/relationships/lists` | write | — | json_pointer |
| `tags` | `tag_lists_remove` | `DELETE /api/tags/{id}/relationships/lists` | write | — | json_pointer |
| `tags` | `tag_segments_add` | `POST /api/tags/{id}/relationships/segments` | write | — | json_pointer |
| `tags` | `tag_segments_remove` | `DELETE /api/tags/{id}/relationships/segments` | write | — | json_pointer |
| `tags` | `tag_tag_group_get` | `GET /api/tags/{id}/tag-group` | read | — | json_pointer |
| `tags` | `tag_update` | `PATCH /api/tags/{id}` | write | — | json_pointer |
| `templates` | `template_clone` | `POST /api/template-clone` | write | — | json_pointer |
| `templates` | `template_conversion_job_create` | `POST /api/template-conversion-jobs` | write | — | json_pointer |
| `templates` | `template_conversion_job_get` | `GET /api/template-conversion-jobs/{id}` | read | — | json_pointer |
| `templates` | `template_conversion_job_list` | `GET /api/template-conversion-jobs` | read | next_url | json_pointer |
| `templates` | `template_create` | `POST /api/templates` | write | — | json_pointer |
| `templates` | `template_delete` | `DELETE /api/templates/{id}` | write | — | json_pointer |
| `templates` | `template_get` | `GET /api/templates/{id}` | read | — | json_pointer |
| `templates` | `template_list` | `GET /api/templates` | read | next_url | json_pointer |
| `templates` | `template_preview_send` | `POST /api/template-preview-send-jobs` | write | — | json_pointer |
| `templates` | `template_render` | `POST /api/template-render` | read | — | json_pointer |
| `templates` | `template_update` | `PATCH /api/templates/{id}` | write | — | json_pointer |
| `templates` | `universal_content_clone` | `POST /api/template-universal-content-clone` | write | — | json_pointer |
| `templates` | `universal_content_create` | `POST /api/template-universal-content` | write | — | json_pointer |
| `templates` | `universal_content_delete` | `DELETE /api/template-universal-content/{id}` | write | — | json_pointer |
| `templates` | `universal_content_get` | `GET /api/template-universal-content/{id}` | read | — | json_pointer |
| `templates` | `universal_content_list` | `GET /api/template-universal-content` | read | next_url | json_pointer |
| `templates` | `universal_content_update` | `PATCH /api/template-universal-content/{id}` | write | — | json_pointer |
| `translations` | `translation_campaign_variation_get` | `GET /api/translations/{id}/campaign-variation` | read | — | json_pointer |
| `translations` | `translation_create` | `POST /api/translations` | write | — | json_pointer |
| `translations` | `translation_delete` | `DELETE /api/translations/{id}` | write | — | json_pointer |
| `translations` | `translation_flow_message_get` | `GET /api/translations/{id}/flow-message` | read | — | json_pointer |
| `translations` | `translation_get` | `GET /api/translations/{id}` | read | — | json_pointer |
| `translations` | `translation_list` | `GET /api/translations` | read | next_url | json_pointer |
| `translations` | `translation_template_get` | `GET /api/translations/{id}/template` | read | — | json_pointer |
| `translations` | `translation_template_universal_content_get` | `GET /api/translations/{id}/template-universal-content` | read | — | json_pointer |
| `translations` | `translation_update` | `PATCH /api/translations/{id}` | write | — | json_pointer |
| `webhooks` | `webhook_delete` | `DELETE /api/webhooks/{id}` | write | — | json_pointer |
| `webhooks` | `webhook_get` | `GET /api/webhooks/{id}` | read | — | json_pointer |
| `webhooks` | `webhook_list` | `GET /api/webhooks` | read | next_url | json_pointer |
| `webhooks` | `webhook_topic_get` | `GET /api/webhook-topics/{id}` | read | — | json_pointer |
| `webhooks` | `webhook_topic_list` | `GET /api/webhook-topics` | read | next_url | json_pointer |

Écrites à la main et gardées : `account_whoami`.

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `DELETE /api/brand-buttons/{id}` | charte graphique du compte (logos, boutons, couleurs, réseaux sociaux) : réglage fait dans Klaviyo, hors du périmètre de la première version | réglages |
| `DELETE /api/brand-colors/{id}` | charte graphique du compte (logos, boutons, couleurs, réseaux sociaux) : réglage fait dans Klaviyo, hors du périmètre de la première version | réglages |
| `DELETE /api/brand-logos/{id}` | charte graphique du compte (logos, boutons, couleurs, réseaux sociaux) : réglage fait dans Klaviyo, hors du périmètre de la première version | réglages |
| `DELETE /api/brand-social-groups/{id}` | charte graphique du compte (logos, boutons, couleurs, réseaux sociaux) : réglage fait dans Klaviyo, hors du périmètre de la première version | réglages |
| `DELETE /api/data-sources/{id}` | objets personnalisés (sources, schémas, correspondances) : intégration de données à part, hors du périmètre de la première version | réglages |
| `DELETE /api/object-schemas/{id}/relationships/object-schemas` | objets personnalisés (sources, schémas, correspondances) : intégration de données à part, hors du périmètre de la première version | réglages |
| `DELETE /api/object-schemas/{id}/relationships/profile-object-schemas` | objets personnalisés (sources, schémas, correspondances) : intégration de données à part, hors du périmètre de la première version | réglages |
| `DELETE /api/object-types/{id}` | objets personnalisés (sources, schémas, correspondances) : intégration de données à part, hors du périmètre de la première version | réglages |
| `DELETE /api/push-tokens/{id}` | jeton d'appareil des notifications push (rendu ou reçu) : un secret ne passe jamais par une opération | réglages |
| `DELETE /api/web-feeds/{id}` | l'adresse d'un flux web peut porter des identifiants d'accès : un secret ne passe jamais par une opération | réglages |
| `GET /api/billing-usage` | consommation facturée du compte : hors du périmètre de la première version | réglages |
| `GET /api/billing-usage/{id}` | consommation facturée du compte : hors du périmètre de la première version | réglages |
| `GET /api/brand-buttons` | charte graphique du compte (logos, boutons, couleurs, réseaux sociaux) : réglage fait dans Klaviyo, hors du périmètre de la première version | réglages |
| `GET /api/brand-buttons/{id}` | charte graphique du compte (logos, boutons, couleurs, réseaux sociaux) : réglage fait dans Klaviyo, hors du périmètre de la première version | réglages |
| `GET /api/brand-colors` | charte graphique du compte (logos, boutons, couleurs, réseaux sociaux) : réglage fait dans Klaviyo, hors du périmètre de la première version | réglages |
| `GET /api/brand-colors/{id}` | charte graphique du compte (logos, boutons, couleurs, réseaux sociaux) : réglage fait dans Klaviyo, hors du périmètre de la première version | réglages |
| `GET /api/brand-email-defaults` | charte graphique du compte (logos, boutons, couleurs, réseaux sociaux) : réglage fait dans Klaviyo, hors du périmètre de la première version | réglages |
| `GET /api/brand-email-defaults/{id}` | charte graphique du compte (logos, boutons, couleurs, réseaux sociaux) : réglage fait dans Klaviyo, hors du périmètre de la première version | réglages |
| `GET /api/brand-logos` | charte graphique du compte (logos, boutons, couleurs, réseaux sociaux) : réglage fait dans Klaviyo, hors du périmètre de la première version | réglages |
| `GET /api/brand-logos/{id}` | charte graphique du compte (logos, boutons, couleurs, réseaux sociaux) : réglage fait dans Klaviyo, hors du périmètre de la première version | réglages |
| `GET /api/brand-social-groups` | charte graphique du compte (logos, boutons, couleurs, réseaux sociaux) : réglage fait dans Klaviyo, hors du périmètre de la première version | réglages |
| `GET /api/brand-social-groups/{id}` | charte graphique du compte (logos, boutons, couleurs, réseaux sociaux) : réglage fait dans Klaviyo, hors du périmètre de la première version | réglages |
| `GET /api/brand-voice/{id}` | charte graphique du compte (logos, boutons, couleurs, réseaux sociaux) : réglage fait dans Klaviyo, hors du périmètre de la première version | réglages |
| `GET /api/campaign-audiences/{id}/relationships/campaign` | identifiants seuls d'objets liés, que rend aussi l'opération de même objet sans « relationships » | réglages |
| `GET /api/campaign-audiences/{id}/relationships/campaign-messages` | identifiants seuls d'objets liés, que rend aussi l'opération de même objet sans « relationships » | réglages |
| `GET /api/campaign-messages/{id}/relationships/campaign` | identifiants seuls d'objets liés, que rend aussi l'opération de même objet sans « relationships » | réglages |
| `GET /api/campaign-messages/{id}/relationships/campaign-audience` | identifiants seuls d'objets liés, que rend aussi l'opération de même objet sans « relationships » | réglages |
| `GET /api/campaign-messages/{id}/relationships/campaign-variations` | identifiants seuls d'objets liés, que rend aussi l'opération de même objet sans « relationships » | réglages |
| `GET /api/campaign-messages/{id}/relationships/image` | identifiants seuls d'objets liés, que rend aussi l'opération de même objet sans « relationships » | réglages |
| `GET /api/campaign-messages/{id}/relationships/tags` | identifiants seuls d'objets liés, que rend aussi l'opération de même objet sans « relationships » | réglages |
| `GET /api/campaign-messages/{id}/relationships/template` | identifiants seuls d'objets liés, que rend aussi l'opération de même objet sans « relationships » | réglages |
| `GET /api/campaign-variations/{id}/relationships/campaign-message` | identifiants seuls d'objets liés, que rend aussi l'opération de même objet sans « relationships » | réglages |
| `GET /api/campaign-variations/{id}/relationships/image` | identifiants seuls d'objets liés, que rend aussi l'opération de même objet sans « relationships » | réglages |
| `GET /api/campaign-variations/{id}/relationships/translation` | identifiants seuls d'objets liés, que rend aussi l'opération de même objet sans « relationships » | réglages |
| `GET /api/campaigns/{id}/relationships/campaign-audiences` | identifiants seuls d'objets liés, que rend aussi l'opération de même objet sans « relationships » | réglages |
| `GET /api/campaigns/{id}/relationships/campaign-messages` | identifiants seuls d'objets liés, que rend aussi l'opération de même objet sans « relationships » | réglages |
| `GET /api/campaigns/{id}/relationships/tags` | identifiants seuls d'objets liés, que rend aussi l'opération de même objet sans « relationships » | réglages |
| `GET /api/catalog-categories/{id}/relationships/items` | identifiants seuls d'objets liés, que rend aussi l'opération de même objet sans « relationships » | réglages |
| `GET /api/catalog-category-bulk-create-jobs` | travail groupé du catalogue (résultat par élément rendu plus tard) : opérations d'un seul élément reprises | réglages |
| `GET /api/catalog-category-bulk-create-jobs/{job_id}` | travail groupé du catalogue (résultat par élément rendu plus tard) : opérations d'un seul élément reprises | réglages |
| `GET /api/catalog-category-bulk-delete-jobs` | travail groupé du catalogue (résultat par élément rendu plus tard) : opérations d'un seul élément reprises | réglages |
| `GET /api/catalog-category-bulk-delete-jobs/{job_id}` | travail groupé du catalogue (résultat par élément rendu plus tard) : opérations d'un seul élément reprises | réglages |
| `GET /api/catalog-category-bulk-update-jobs` | travail groupé du catalogue (résultat par élément rendu plus tard) : opérations d'un seul élément reprises | réglages |
| `GET /api/catalog-category-bulk-update-jobs/{job_id}` | travail groupé du catalogue (résultat par élément rendu plus tard) : opérations d'un seul élément reprises | réglages |
| `GET /api/catalog-item-bulk-create-jobs` | travail groupé du catalogue (résultat par élément rendu plus tard) : opérations d'un seul élément reprises | réglages |
| `GET /api/catalog-item-bulk-create-jobs/{job_id}` | travail groupé du catalogue (résultat par élément rendu plus tard) : opérations d'un seul élément reprises | réglages |
| `GET /api/catalog-item-bulk-delete-jobs` | travail groupé du catalogue (résultat par élément rendu plus tard) : opérations d'un seul élément reprises | réglages |
| `GET /api/catalog-item-bulk-delete-jobs/{job_id}` | travail groupé du catalogue (résultat par élément rendu plus tard) : opérations d'un seul élément reprises | réglages |
| `GET /api/catalog-item-bulk-update-jobs` | travail groupé du catalogue (résultat par élément rendu plus tard) : opérations d'un seul élément reprises | réglages |
| `GET /api/catalog-item-bulk-update-jobs/{job_id}` | travail groupé du catalogue (résultat par élément rendu plus tard) : opérations d'un seul élément reprises | réglages |
| `GET /api/catalog-items/{id}/relationships/categories` | identifiants seuls d'objets liés, que rend aussi l'opération de même objet sans « relationships » | réglages |
| `GET /api/catalog-items/{id}/relationships/variants` | identifiants seuls d'objets liés, que rend aussi l'opération de même objet sans « relationships » | réglages |
| `GET /api/catalog-variant-bulk-create-jobs` | travail groupé du catalogue (résultat par élément rendu plus tard) : opérations d'un seul élément reprises | réglages |
| `GET /api/catalog-variant-bulk-create-jobs/{job_id}` | travail groupé du catalogue (résultat par élément rendu plus tard) : opérations d'un seul élément reprises | réglages |
| `GET /api/catalog-variant-bulk-delete-jobs` | travail groupé du catalogue (résultat par élément rendu plus tard) : opérations d'un seul élément reprises | réglages |
| `GET /api/catalog-variant-bulk-delete-jobs/{job_id}` | travail groupé du catalogue (résultat par élément rendu plus tard) : opérations d'un seul élément reprises | réglages |
| `GET /api/catalog-variant-bulk-update-jobs` | travail groupé du catalogue (résultat par élément rendu plus tard) : opérations d'un seul élément reprises | réglages |
| `GET /api/catalog-variant-bulk-update-jobs/{job_id}` | travail groupé du catalogue (résultat par élément rendu plus tard) : opérations d'un seul élément reprises | réglages |
| `GET /api/coupon-code-bulk-create-jobs` | travail groupé de codes de coupon (résultat par élément rendu plus tard) : opérations d'un seul élément reprises | réglages |
| `GET /api/coupon-code-bulk-create-jobs/{job_id}` | travail groupé de codes de coupon (résultat par élément rendu plus tard) : opérations d'un seul élément reprises | réglages |
| `GET /api/coupon-codes/{id}/relationships/coupon` | identifiants seuls d'objets liés, que rend aussi l'opération de même objet sans « relationships » | réglages |
| `GET /api/coupons/{id}/relationships/coupon-codes` | identifiants seuls d'objets liés, que rend aussi l'opération de même objet sans « relationships » | réglages |
| `GET /api/custom-metrics/{id}/relationships/metrics` | identifiants seuls d'objets liés, que rend aussi l'opération de même objet sans « relationships » | réglages |
| `GET /api/data-sources` | objets personnalisés (sources, schémas, correspondances) : intégration de données à part, hors du périmètre de la première version | réglages |
| `GET /api/data-sources/{id}` | objets personnalisés (sources, schémas, correspondances) : intégration de données à part, hors du périmètre de la première version | réglages |
| `GET /api/events/{id}/relationships/metric` | identifiants seuls d'objets liés, que rend aussi l'opération de même objet sans « relationships » | réglages |
| `GET /api/events/{id}/relationships/profile` | identifiants seuls d'objets liés, que rend aussi l'opération de même objet sans « relationships » | réglages |
| `GET /api/flow-actions/{id}/relationships/flow` | identifiants seuls d'objets liés, que rend aussi l'opération de même objet sans « relationships » | réglages |
| `GET /api/flow-actions/{id}/relationships/flow-messages` | identifiants seuls d'objets liés, que rend aussi l'opération de même objet sans « relationships » | réglages |
| `GET /api/flow-messages/{id}/relationships/flow-action` | identifiants seuls d'objets liés, que rend aussi l'opération de même objet sans « relationships » | réglages |
| `GET /api/flow-messages/{id}/relationships/template` | identifiants seuls d'objets liés, que rend aussi l'opération de même objet sans « relationships » | réglages |
| `GET /api/flows/{id}/relationships/flow-actions` | identifiants seuls d'objets liés, que rend aussi l'opération de même objet sans « relationships » | réglages |
| `GET /api/flows/{id}/relationships/tags` | identifiants seuls d'objets liés, que rend aussi l'opération de même objet sans « relationships » | réglages |
| `GET /api/form-versions/{id}/relationships/form` | identifiants seuls d'objets liés, que rend aussi l'opération de même objet sans « relationships » | réglages |
| `GET /api/forms/{id}/relationships/form-versions` | identifiants seuls d'objets liés, que rend aussi l'opération de même objet sans « relationships » | réglages |
| `GET /api/lists/{id}/relationships/flow-triggers` | identifiants seuls d'objets liés, que rend aussi l'opération de même objet sans « relationships » | réglages |
| `GET /api/lists/{id}/relationships/profiles` | identifiants seuls d'objets liés, que rend aussi l'opération de même objet sans « relationships » | réglages |
| `GET /api/lists/{id}/relationships/tags` | identifiants seuls d'objets liés, que rend aussi l'opération de même objet sans « relationships » | réglages |
| `GET /api/mapped-metrics/{id}/relationships/custom-metric` | identifiants seuls d'objets liés, que rend aussi l'opération de même objet sans « relationships » | réglages |
| `GET /api/mapped-metrics/{id}/relationships/metric` | identifiants seuls d'objets liés, que rend aussi l'opération de même objet sans « relationships » | réglages |
| `GET /api/metric-properties/{id}/relationships/metric` | identifiants seuls d'objets liés, que rend aussi l'opération de même objet sans « relationships » | réglages |
| `GET /api/metrics/{id}/relationships/flow-triggers` | identifiants seuls d'objets liés, que rend aussi l'opération de même objet sans « relationships » | réglages |
| `GET /api/metrics/{id}/relationships/metric-properties` | identifiants seuls d'objets liés, que rend aussi l'opération de même objet sans « relationships » | réglages |
| `GET /api/object-records/{id}` | objets personnalisés (sources, schémas, correspondances) : intégration de données à part, hors du périmètre de la première version | réglages |
| `GET /api/object-schemas/{id}` | objets personnalisés (sources, schémas, correspondances) : intégration de données à part, hors du périmètre de la première version | réglages |
| `GET /api/object-schemas/{id}/relationships/object-schemas` | objets personnalisés (sources, schémas, correspondances) : intégration de données à part, hors du périmètre de la première version | réglages |
| `GET /api/object-schemas/{id}/relationships/profile-object-schemas` | objets personnalisés (sources, schémas, correspondances) : intégration de données à part, hors du périmètre de la première version | réglages |
| `GET /api/object-schemas/{id}/relationships/source-mapping` | objets personnalisés (sources, schémas, correspondances) : intégration de données à part, hors du périmètre de la première version | réglages |
| `GET /api/object-schemas/{id}/source-mapping` | objets personnalisés (sources, schémas, correspondances) : intégration de données à part, hors du périmètre de la première version | réglages |
| `GET /api/object-types` | objets personnalisés (sources, schémas, correspondances) : intégration de données à part, hors du périmètre de la première version | réglages |
| `GET /api/object-types/{id}` | objets personnalisés (sources, schémas, correspondances) : intégration de données à part, hors du périmètre de la première version | réglages |
| `GET /api/object-types/{id}/current-schema` | objets personnalisés (sources, schémas, correspondances) : intégration de données à part, hors du périmètre de la première version | réglages |
| `GET /api/object-types/{id}/draft-schema` | objets personnalisés (sources, schémas, correspondances) : intégration de données à part, hors du périmètre de la première version | réglages |
| `GET /api/object-types/{id}/object-ingestion-logs` | objets personnalisés (sources, schémas, correspondances) : intégration de données à part, hors du périmètre de la première version | réglages |
| `GET /api/object-types/{id}/object-records` | objets personnalisés (sources, schémas, correspondances) : intégration de données à part, hors du périmètre de la première version | réglages |
| `GET /api/object-types/{id}/relationships/current-schema` | objets personnalisés (sources, schémas, correspondances) : intégration de données à part, hors du périmètre de la première version | réglages |
| `GET /api/object-types/{id}/relationships/draft-schema` | objets personnalisés (sources, schémas, correspondances) : intégration de données à part, hors du périmètre de la première version | réglages |
| `GET /api/object-types/{id}/relationships/object-ingestion-logs` | objets personnalisés (sources, schémas, correspondances) : intégration de données à part, hors du périmètre de la première version | réglages |
| `GET /api/object-types/{id}/relationships/object-records` | objets personnalisés (sources, schémas, correspondances) : intégration de données à part, hors du périmètre de la première version | réglages |
| `GET /api/object-types/{id}/relationships/object-types` | objets personnalisés (sources, schémas, correspondances) : intégration de données à part, hors du périmètre de la première version | réglages |
| `GET /api/object-types/{id}/relationships/profile-object-types` | objets personnalisés (sources, schémas, correspondances) : intégration de données à part, hors du périmètre de la première version | réglages |
| `GET /api/object-types/{id}/relationships/schema-versions` | objets personnalisés (sources, schémas, correspondances) : intégration de données à part, hors du périmètre de la première version | réglages |
| `GET /api/object-types/{id}/schema-versions` | objets personnalisés (sources, schémas, correspondances) : intégration de données à part, hors du périmètre de la première version | réglages |
| `GET /api/profile-bulk-import-jobs` | import groupé de profils (résultat par élément rendu plus tard) : opérations d'un seul élément reprises | réglages |
| `GET /api/profile-bulk-import-jobs/{id}/import-errors` | import groupé de profils (résultat par élément rendu plus tard) : opérations d'un seul élément reprises | réglages |
| `GET /api/profile-bulk-import-jobs/{id}/lists` | import groupé de profils (résultat par élément rendu plus tard) : opérations d'un seul élément reprises | réglages |
| `GET /api/profile-bulk-import-jobs/{id}/profiles` | import groupé de profils (résultat par élément rendu plus tard) : opérations d'un seul élément reprises | réglages |
| `GET /api/profile-bulk-import-jobs/{id}/relationships/lists` | identifiants seuls d'objets liés, que rend aussi l'opération de même objet sans « relationships » | réglages |
| `GET /api/profile-bulk-import-jobs/{id}/relationships/profiles` | identifiants seuls d'objets liés, que rend aussi l'opération de même objet sans « relationships » | réglages |
| `GET /api/profile-bulk-import-jobs/{job_id}` | import groupé de profils (résultat par élément rendu plus tard) : opérations d'un seul élément reprises | réglages |
| `GET /api/profiles/{id}/push-tokens` | jeton d'appareil des notifications push (rendu ou reçu) : un secret ne passe jamais par une opération | réglages |
| `GET /api/profiles/{id}/relationships/conversation` | identifiants seuls d'objets liés, que rend aussi l'opération de même objet sans « relationships » | réglages |
| `GET /api/profiles/{id}/relationships/conversations` | identifiants seuls d'objets liés, que rend aussi l'opération de même objet sans « relationships » | réglages |
| `GET /api/profiles/{id}/relationships/lists` | identifiants seuls d'objets liés, que rend aussi l'opération de même objet sans « relationships » | réglages |
| `GET /api/profiles/{id}/relationships/push-tokens` | jeton d'appareil des notifications push (rendu ou reçu) : un secret ne passe jamais par une opération | réglages |
| `GET /api/profiles/{id}/relationships/segments` | identifiants seuls d'objets liés, que rend aussi l'opération de même objet sans « relationships » | réglages |
| `GET /api/push-tokens` | jeton d'appareil des notifications push (rendu ou reçu) : un secret ne passe jamais par une opération | réglages |
| `GET /api/push-tokens/{id}` | jeton d'appareil des notifications push (rendu ou reçu) : un secret ne passe jamais par une opération | réglages |
| `GET /api/push-tokens/{id}/profile` | jeton d'appareil des notifications push (rendu ou reçu) : un secret ne passe jamais par une opération | réglages |
| `GET /api/push-tokens/{id}/relationships/profile` | jeton d'appareil des notifications push (rendu ou reçu) : un secret ne passe jamais par une opération | réglages |
| `GET /api/segments/{id}/relationships/flow-triggers` | identifiants seuls d'objets liés, que rend aussi l'opération de même objet sans « relationships » | réglages |
| `GET /api/segments/{id}/relationships/profiles` | identifiants seuls d'objets liés, que rend aussi l'opération de même objet sans « relationships » | réglages |
| `GET /api/segments/{id}/relationships/tags` | identifiants seuls d'objets liés, que rend aussi l'opération de même objet sans « relationships » | réglages |
| `GET /api/source-mappings/{id}` | objets personnalisés (sources, schémas, correspondances) : intégration de données à part, hors du périmètre de la première version | réglages |
| `GET /api/tag-groups/{id}/relationships/tags` | identifiants seuls d'objets liés, que rend aussi l'opération de même objet sans « relationships » | réglages |
| `GET /api/tags/{id}/relationships/campaigns` | identifiants seuls d'objets liés, que rend aussi l'opération de même objet sans « relationships » | réglages |
| `GET /api/tags/{id}/relationships/flows` | identifiants seuls d'objets liés, que rend aussi l'opération de même objet sans « relationships » | réglages |
| `GET /api/tags/{id}/relationships/lists` | identifiants seuls d'objets liés, que rend aussi l'opération de même objet sans « relationships » | réglages |
| `GET /api/tags/{id}/relationships/segments` | identifiants seuls d'objets liés, que rend aussi l'opération de même objet sans « relationships » | réglages |
| `GET /api/tags/{id}/relationships/tag-group` | identifiants seuls d'objets liés, que rend aussi l'opération de même objet sans « relationships » | réglages |
| `GET /api/text-messaging-configurations/{id}` | expéditeurs de SMS et leur enregistrement réglementaire auprès des opérateurs : réglage fait dans Klaviyo | réglages |
| `GET /api/text-messaging-sender-registrations/{id}` | expéditeurs de SMS et leur enregistrement réglementaire auprès des opérateurs : réglage fait dans Klaviyo | réglages |
| `GET /api/text-messaging-senders` | expéditeurs de SMS et leur enregistrement réglementaire auprès des opérateurs : réglage fait dans Klaviyo | réglages |
| `GET /api/text-messaging-senders/{id}` | expéditeurs de SMS et leur enregistrement réglementaire auprès des opérateurs : réglage fait dans Klaviyo | réglages |
| `GET /api/text-messaging-senders/{id}/relationships/text-messaging-sender-registration` | expéditeurs de SMS et leur enregistrement réglementaire auprès des opérateurs : réglage fait dans Klaviyo | réglages |
| `GET /api/text-messaging-senders/{id}/text-messaging-sender-registration` | expéditeurs de SMS et leur enregistrement réglementaire auprès des opérateurs : réglage fait dans Klaviyo | réglages |
| `GET /api/tracking-settings` | réglage du suivi des liens (UTM) du compte : fait dans Klaviyo | réglages |
| `GET /api/tracking-settings/{id}` | réglage du suivi des liens (UTM) du compte : fait dans Klaviyo | réglages |
| `GET /api/translations/{id}/relationships/campaign-variation` | identifiants seuls d'objets liés, que rend aussi l'opération de même objet sans « relationships » | réglages |
| `GET /api/translations/{id}/relationships/flow-message` | identifiants seuls d'objets liés, que rend aussi l'opération de même objet sans « relationships » | réglages |
| `GET /api/translations/{id}/relationships/template` | identifiants seuls d'objets liés, que rend aussi l'opération de même objet sans « relationships » | réglages |
| `GET /api/translations/{id}/relationships/template-universal-content` | identifiants seuls d'objets liés, que rend aussi l'opération de même objet sans « relationships » | réglages |
| `GET /api/web-feeds` | l'adresse d'un flux web peut porter des identifiants d'accès : un secret ne passe jamais par une opération | réglages |
| `GET /api/web-feeds/{id}` | l'adresse d'un flux web peut porter des identifiants d'accès : un secret ne passe jamais par une opération | réglages |
| `GET /client/geofences` | API du navigateur d'un visiteur, appelée avec la seule clé publique du compte : hors d'une connexion de serveur | réglages |
| `GET /client/ip-allowlists/{id}` | API du navigateur d'un visiteur, appelée avec la seule clé publique du compte : hors d'une connexion de serveur | réglages |
| `GET /client/review-values-reports` | API du navigateur d'un visiteur, appelée avec la seule clé publique du compte : hors d'une connexion de serveur | réglages |
| `GET /client/reviews` | API du navigateur d'un visiteur, appelée avec la seule clé publique du compte : hors d'une connexion de serveur | réglages |
| `PATCH /api/brand-buttons/{id}` | charte graphique du compte (logos, boutons, couleurs, réseaux sociaux) : réglage fait dans Klaviyo, hors du périmètre de la première version | réglages |
| `PATCH /api/brand-colors/{id}` | charte graphique du compte (logos, boutons, couleurs, réseaux sociaux) : réglage fait dans Klaviyo, hors du périmètre de la première version | réglages |
| `PATCH /api/brand-email-defaults/{id}` | charte graphique du compte (logos, boutons, couleurs, réseaux sociaux) : réglage fait dans Klaviyo, hors du périmètre de la première version | réglages |
| `PATCH /api/brand-logos/{id}` | charte graphique du compte (logos, boutons, couleurs, réseaux sociaux) : réglage fait dans Klaviyo, hors du périmètre de la première version | réglages |
| `PATCH /api/brand-social-groups/{id}` | charte graphique du compte (logos, boutons, couleurs, réseaux sociaux) : réglage fait dans Klaviyo, hors du périmètre de la première version | réglages |
| `PATCH /api/brand-voice/{id}` | charte graphique du compte (logos, boutons, couleurs, réseaux sociaux) : réglage fait dans Klaviyo, hors du périmètre de la première version | réglages |
| `PATCH /api/flow-actions/{id}` | la définition d'une action d'appel de webhook porte son adresse et ses en-têtes, donc des identifiants : un secret ne passe jamais par une opération | réglages |
| `PATCH /api/object-schemas/{id}` | objets personnalisés (sources, schémas, correspondances) : intégration de données à part, hors du périmètre de la première version | réglages |
| `PATCH /api/object-schemas/{id}/relationships/object-schemas` | objets personnalisés (sources, schémas, correspondances) : intégration de données à part, hors du périmètre de la première version | réglages |
| `PATCH /api/object-schemas/{id}/relationships/profile-object-schemas` | objets personnalisés (sources, schémas, correspondances) : intégration de données à part, hors du périmètre de la première version | réglages |
| `PATCH /api/source-mappings/{id}` | objets personnalisés (sources, schémas, correspondances) : intégration de données à part, hors du périmètre de la première version | réglages |
| `PATCH /api/tracking-settings/{id}` | réglage du suivi des liens (UTM) du compte : fait dans Klaviyo | réglages |
| `PATCH /api/web-feeds/{id}` | l'adresse d'un flux web peut porter des identifiants d'accès : un secret ne passe jamais par une opération | réglages |
| `PATCH /api/webhooks/{id}` | reçoit la clé de signature du webhook (secret_key) : un secret ne passe jamais par une opération | réglages |
| `POST /api/brand-buttons` | charte graphique du compte (logos, boutons, couleurs, réseaux sociaux) : réglage fait dans Klaviyo, hors du périmètre de la première version | réglages |
| `POST /api/brand-colors` | charte graphique du compte (logos, boutons, couleurs, réseaux sociaux) : réglage fait dans Klaviyo, hors du périmètre de la première version | réglages |
| `POST /api/brand-logos` | charte graphique du compte (logos, boutons, couleurs, réseaux sociaux) : réglage fait dans Klaviyo, hors du périmètre de la première version | réglages |
| `POST /api/brand-social-groups` | charte graphique du compte (logos, boutons, couleurs, réseaux sociaux) : réglage fait dans Klaviyo, hors du périmètre de la première version | réglages |
| `POST /api/catalog-category-bulk-create-jobs` | travail groupé du catalogue (résultat par élément rendu plus tard) : opérations d'un seul élément reprises | réglages |
| `POST /api/catalog-category-bulk-delete-jobs` | travail groupé du catalogue (résultat par élément rendu plus tard) : opérations d'un seul élément reprises | réglages |
| `POST /api/catalog-category-bulk-update-jobs` | travail groupé du catalogue (résultat par élément rendu plus tard) : opérations d'un seul élément reprises | réglages |
| `POST /api/catalog-item-bulk-create-jobs` | travail groupé du catalogue (résultat par élément rendu plus tard) : opérations d'un seul élément reprises | réglages |
| `POST /api/catalog-item-bulk-delete-jobs` | travail groupé du catalogue (résultat par élément rendu plus tard) : opérations d'un seul élément reprises | réglages |
| `POST /api/catalog-item-bulk-update-jobs` | travail groupé du catalogue (résultat par élément rendu plus tard) : opérations d'un seul élément reprises | réglages |
| `POST /api/catalog-variant-bulk-create-jobs` | travail groupé du catalogue (résultat par élément rendu plus tard) : opérations d'un seul élément reprises | réglages |
| `POST /api/catalog-variant-bulk-delete-jobs` | travail groupé du catalogue (résultat par élément rendu plus tard) : opérations d'un seul élément reprises | réglages |
| `POST /api/catalog-variant-bulk-update-jobs` | travail groupé du catalogue (résultat par élément rendu plus tard) : opérations d'un seul élément reprises | réglages |
| `POST /api/coupon-code-bulk-create-jobs` | travail groupé de codes de coupon (résultat par élément rendu plus tard) : opérations d'un seul élément reprises | réglages |
| `POST /api/data-source-record-bulk-create-jobs` | objets personnalisés (sources, schémas, correspondances) : intégration de données à part, hors du périmètre de la première version | réglages |
| `POST /api/data-source-record-create-jobs` | objets personnalisés (sources, schémas, correspondances) : intégration de données à part, hors du périmètre de la première version | réglages |
| `POST /api/data-sources` | objets personnalisés (sources, schémas, correspondances) : intégration de données à part, hors du périmètre de la première version | réglages |
| `POST /api/event-bulk-create-jobs` | travail groupé sans suivi : la réponse n'annonce aucun résultat par événement ; POST /api/events repris | réglages |
| `POST /api/flow-actions` | la définition d'une action d'appel de webhook porte son adresse et ses en-têtes, donc des identifiants : un secret ne passe jamais par une opération | réglages |
| `POST /api/flows` | la définition d'une action d'appel de webhook porte son adresse et ses en-têtes, donc des identifiants : un secret ne passe jamais par une opération | réglages |
| `POST /api/image-upload` | envoi de fichier en multipart : POST /api/images reprend une image depuis son adresse | réglages |
| `POST /api/object-record-bulk-delete-jobs` | objets personnalisés (sources, schémas, correspondances) : intégration de données à part, hors du périmètre de la première version | réglages |
| `POST /api/object-schemas` | objets personnalisés (sources, schémas, correspondances) : intégration de données à part, hors du périmètre de la première version | réglages |
| `POST /api/object-schemas/{id}/relationships/object-schemas` | objets personnalisés (sources, schémas, correspondances) : intégration de données à part, hors du périmètre de la première version | réglages |
| `POST /api/object-schemas/{id}/relationships/profile-object-schemas` | objets personnalisés (sources, schémas, correspondances) : intégration de données à part, hors du périmètre de la première version | réglages |
| `POST /api/object-types` | objets personnalisés (sources, schémas, correspondances) : intégration de données à part, hors du périmètre de la première version | réglages |
| `POST /api/profile-bulk-import-jobs` | import groupé de profils (résultat par élément rendu plus tard) : opérations d'un seul élément reprises | réglages |
| `POST /api/push-tokens` | jeton d'appareil des notifications push (rendu ou reçu) : un secret ne passe jamais par une opération | réglages |
| `POST /api/text-messaging-configurations` | expéditeurs de SMS et leur enregistrement réglementaire auprès des opérateurs : réglage fait dans Klaviyo | réglages |
| `POST /api/text-messaging-sender-registrations` | expéditeurs de SMS et leur enregistrement réglementaire auprès des opérateurs : réglage fait dans Klaviyo | réglages |
| `POST /api/text-messaging-senders` | expéditeurs de SMS et leur enregistrement réglementaire auprès des opérateurs : réglage fait dans Klaviyo | réglages |
| `POST /api/web-feeds` | l'adresse d'un flux web peut porter des identifiants d'accès : un secret ne passe jamais par une opération | réglages |
| `POST /api/webhooks` | reçoit la clé de signature du webhook (secret_key) : un secret ne passe jamais par une opération | réglages |
| `POST /client/back-in-stock-subscriptions` | API du navigateur d'un visiteur, appelée avec la seule clé publique du compte : hors d'une connexion de serveur | réglages |
| `POST /client/event-bulk-create` | API du navigateur d'un visiteur, appelée avec la seule clé publique du compte : hors d'une connexion de serveur | réglages |
| `POST /client/events` | API du navigateur d'un visiteur, appelée avec la seule clé publique du compte : hors d'une connexion de serveur | réglages |
| `POST /client/profiles` | API du navigateur d'un visiteur, appelée avec la seule clé publique du compte : hors d'une connexion de serveur | réglages |
| `POST /client/push-token-unregister` | API du navigateur d'un visiteur, appelée avec la seule clé publique du compte : hors d'une connexion de serveur | réglages |
| `POST /client/push-tokens` | API du navigateur d'un visiteur, appelée avec la seule clé publique du compte : hors d'une connexion de serveur | réglages |
| `POST /client/reviews` | API du navigateur d'un visiteur, appelée avec la seule clé publique du compte : hors d'une connexion de serveur | réglages |
| `POST /client/subscriptions` | API du navigateur d'un visiteur, appelée avec la seule clé publique du compte : hors d'une connexion de serveur | réglages |

## Écarts depuis la génération précédente

Version `0.1.1` (spécification `2026-10-15`) : ajouts ou modifications compatibles.
* Modifiées : `back_in_stock_subscription_create`, `conversation_message_send`, `event_create`, `profile_deletion_request`, `profile_subscribe`, `profile_unsubscribe`

## Points à relire

- [x] `auth` : moyens bearer, oauth2_code : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai account_whoami ; « qui suis-je » account_whoami
- [x] `cases` : back_in_stock_subscription_create : entrées du cas fixées par les réglages (profile) ; template_update : entrées du cas fixées par les réglages (html) ; textes d'exemple remplacés par des textes fictifs ([cases.replace]) : 10
- [x] `effects` : POST /api/campaign-values-reports : effet read imposé par les réglages ; POST /api/flow-series-reports : effet read imposé par les réglages ; POST /api/flow-values-reports : effet read imposé par les réglages ; POST /api/form-series-reports : effet read imposé par les réglages ; POST /api/form-values-reports : effet read imposé par les réglages ; POST /api/metric-aggregates : effet read imposé par les réglages ; POST /api/segment-series-reports : effet read imposé par les réglages ; POST /api/segment-values-reports : effet read imposé par les réglages ; POST /api/template-render : effet read imposé par les réglages
- [x] `i18n` : clés lyxal_i18n connect.klaviyo.name, connect.klaviyo.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : DELETE /api/catalog-categories/{id}/relationships/items : corps JSON:API gardé avec son enveloppe (liste, union ou membres hors de type, id, attributes, relationships) ; DELETE /api/catalog-items/{id}/relationships/categories : corps JSON:API gardé avec son enveloppe (liste, union ou membres hors de type, id, attributes, relationships) ; DELETE /api/lists/{id}/relationships/profiles : corps JSON:API gardé avec son enveloppe (liste, union ou membres hors de type, id, attributes, relationships) ; DELETE /api/tags/{id}/relationships/campaigns : corps JSON:API gardé avec son enveloppe (liste, union ou membres hors de type, id, attributes, relationships) ; DELETE /api/tags/{id}/relationships/flows : corps JSON:API gardé avec son enveloppe (liste, union ou membres hors de type, id, attributes, relationships) ; DELETE /api/tags/{id}/relationships/lists : corps JSON:API gardé avec son enveloppe (liste, union ou membres hors de type, id, attributes, relationships) ; DELETE /api/tags/{id}/relationships/segments : corps JSON:API gardé avec son enveloppe (liste, union ou membres hors de type, id, attributes, relationships) ; PATCH /api/catalog-categories/{id}/relationships/items : corps JSON:API gardé avec son enveloppe (liste, union ou membres hors de type, id, attributes, relationships) ; PATCH /api/catalog-items/{id}/relationships/categories : corps JSON:API gardé avec son enveloppe (liste, union ou membres hors de type, id, attributes, relationships) ; PATCH /api/profiles/{id} : corps JSON:API gardé avec son enveloppe (liste, union ou membres hors de type, id, attributes, relationships) ; POST /api/campaign-audience-clone : corps JSON:API gardé avec son enveloppe (attributes sans propriétés décrites, ou nom déjà pris) ; POST /api/campaign-message-clone : corps JSON:API gardé avec son enveloppe (attributes sans propriétés décrites, ou nom déjà pris) ; POST /api/catalog-categories/{id}/relationships/items : corps JSON:API gardé avec son enveloppe (liste, union ou membres hors de type, id, attributes, relationships) ; POST /api/catalog-items/{id}/relationships/categories : corps JSON:API gardé avec son enveloppe (liste, union ou membres hors de type, id, attributes, relationships) ; POST /api/lists/{id}/relationships/profiles : corps JSON:API gardé avec son enveloppe (liste, union ou membres hors de type, id, attributes, relationships) ; POST /api/profile-import : corps JSON:API gardé avec son enveloppe (liste, union ou membres hors de type, id, attributes, relationships) ; POST /api/tags/{id}/relationships/campaigns : corps JSON:API gardé avec son enveloppe (liste, union ou membres hors de type, id, attributes, relationships) ; POST /api/tags/{id}/relationships/flows : corps JSON:API gardé avec son enveloppe (liste, union ou membres hors de type, id, attributes, relationships) ; POST /api/tags/{id}/relationships/lists : corps JSON:API gardé avec son enveloppe (liste, union ou membres hors de type, id, attributes, relationships) ; POST /api/tags/{id}/relationships/segments : corps JSON:API gardé avec son enveloppe (liste, union ou membres hors de type, id, attributes, relationships) ; POST /api/template-universal-content-clone : corps JSON:API gardé avec son enveloppe (attributes sans propriétés décrites, ou nom déjà pris) ; back_in_stock_subscription_create.profile.data.attributes.phone_number : règle phone déduite du nom ; campaign_audience_get.include : liste sans explode lue comme un texte à virgules ; campaign_campaign_message_list.include : liste sans explode lue comme un texte à virgules ; campaign_create.messages[].variations[].definition : objet de plus de 4 niveaux, taille sérialisée bornée ; campaign_get.include : liste sans explode lue comme un texte à virgules ; campaign_list.include : liste sans explode lue comme un texte à virgules ; campaign_message_create.variations[].definition.details : oneOf : forme la plus large (taille sérialisée bornée) ; campaign_message_get.include : liste sans explode lue comme un texte à virgules ; campaign_message_list.include : liste sans explode lue comme un texte à virgules ; campaign_report_query.timeframe : oneOf : forme la plus large (taille sérialisée bornée) ; campaign_variation_create.definition.details : oneOf : forme la plus large (taille sérialisée bornée) ; campaign_variation_get.include : liste sans explode lue comme un texte à virgules ; campaign_variation_update.definition.details : oneOf : forme la plus large (taille sérialisée bornée) ; catalog_category_item_list.include : liste sans explode lue comme un texte à virgules ; catalog_item_get.include : liste sans explode lue comme un texte à virgules ; catalog_item_list.include : liste sans explode lue comme un texte à virgules ; coupon_code_get.include : liste sans explode lue comme un texte à virgules ; coupon_code_list.include : liste sans explode lue comme un texte à virgules ; custom_metric_create.definition.metric_groups[].metric_filters[] : objet de plus de 4 niveaux, taille sérialisée bornée ; custom_metric_get.include : liste sans explode lue comme un texte à virgules ; custom_metric_list.include : liste sans explode lue comme un texte à virgules ; custom_metric_update.definition.metric_groups[].metric_filters[] : objet de plus de 4 niveaux, taille sérialisée bornée ; event_create.profile.data.attributes.location.latitude : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; event_create.profile.data.attributes.location.longitude : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; event_create.profile.data.attributes.phone_number : règle phone déduite du nom ; event_create.profile.data.meta.patch_properties.unset : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; event_create.value_currency : règle currency_code déduite du nom ; event_get.include : liste sans explode lue comme un texte à virgules ; event_list.include : liste sans explode lue comme un texte à virgules ; event_profile_get.additional-fields[profile] : liste sans explode lue comme un texte à virgules ; flow_action_get.include : liste sans explode lue comme un texte à virgules ; flow_get.additional-fields[flow] : liste sans explode lue comme un texte à virgules ; flow_get.include : liste sans explode lue comme un texte à virgules ; flow_list.include : liste sans explode lue comme un texte à virgules ; flow_message_get.include : liste sans explode lue comme un texte à virgules ; flow_report_query.timeframe : oneOf : forme la plus large (taille sérialisée bornée) ; flow_series_report_query.timeframe : oneOf : forme la plus large (taille sérialisée bornée) ; form_create.definition.versions[].dynamic_button.data : objet de plus de 4 niveaux, taille sérialisée bornée ; form_create.definition.versions[].properties.side_image_settings : objet de plus de 4 niveaux, taille sérialisée bornée ; form_create.definition.versions[].steps[] : objet de plus de 4 niveaux, taille sérialisée bornée ; form_create.definition.versions[].styles.background_image : objet de plus de 4 niveaux, taille sérialisée bornée ; form_create.definition.versions[].styles.banner_styles : objet de plus de 4 niveaux, taille sérialisée bornée ; form_create.definition.versions[].styles.border_styles : objet de plus de 4 niveaux, taille sérialisée bornée ; form_create.definition.versions[].styles.close_button : objet de plus de 4 niveaux, taille sérialisée bornée ; form_create.definition.versions[].styles.custom_css : objet de plus de 4 niveaux, taille sérialisée bornée ; form_create.definition.versions[].styles.drop_shadow : objet de plus de 4 niveaux, taille sérialisée bornée ; form_create.definition.versions[].styles.input_styles : objet de plus de 4 niveaux, taille sérialisée bornée ; form_create.definition.versions[].styles.margin : objet de plus de 4 niveaux, taille sérialisée bornée ; form_create.definition.versions[].styles.mobile_overlay : objet de plus de 4 niveaux, taille sérialisée bornée ; form_create.definition.versions[].styles.padding : objet de plus de 4 niveaux, taille sérialisée bornée ; form_create.definition.versions[].styles.rich_text_styles : objet de plus de 4 niveaux, taille sérialisée bornée ; form_create.definition.versions[].teasers[] : objet de plus de 4 niveaux, taille sérialisée bornée ; form_report_query.timeframe : oneOf : forme la plus large (taille sérialisée bornée) ; form_series_report_query.timeframe : oneOf : forme la plus large (taille sérialisée bornée) ; form_update.definition.versions[].dynamic_button.data : objet de plus de 4 niveaux, taille sérialisée bornée ; form_update.definition.versions[].properties.side_image_settings : objet de plus de 4 niveaux, taille sérialisée bornée ; form_update.definition.versions[].steps[] : objet de plus de 4 niveaux, taille sérialisée bornée ; form_update.definition.versions[].styles.background_image : objet de plus de 4 niveaux, taille sérialisée bornée ; form_update.definition.versions[].styles.banner_styles : objet de plus de 4 niveaux, taille sérialisée bornée ; form_update.definition.versions[].styles.border_styles : objet de plus de 4 niveaux, taille sérialisée bornée ; form_update.definition.versions[].styles.close_button : objet de plus de 4 niveaux, taille sérialisée bornée ; form_update.definition.versions[].styles.custom_css : objet de plus de 4 niveaux, taille sérialisée bornée ; form_update.definition.versions[].styles.drop_shadow : objet de plus de 4 niveaux, taille sérialisée bornée ; form_update.definition.versions[].styles.input_styles : objet de plus de 4 niveaux, taille sérialisée bornée ; form_update.definition.versions[].styles.margin : objet de plus de 4 niveaux, taille sérialisée bornée ; form_update.definition.versions[].styles.mobile_overlay : objet de plus de 4 niveaux, taille sérialisée bornée ; form_update.definition.versions[].styles.padding : objet de plus de 4 niveaux, taille sérialisée bornée ; form_update.definition.versions[].styles.rich_text_styles : objet de plus de 4 niveaux, taille sérialisée bornée ; form_update.definition.versions[].teasers[] : objet de plus de 4 niveaux, taille sérialisée bornée ; form_version_get.include : liste sans explode lue comme un texte à virgules ; list_get.additional-fields[list] : liste sans explode lue comme un texte à virgules ; list_get.include : liste sans explode lue comme un texte à virgules ; list_list.include : liste sans explode lue comme un texte à virgules ; list_profile_list.additional-fields[profile] : liste sans explode lue comme un texte à virgules ; mapped_metric_get.include : liste sans explode lue comme un texte à virgules ; mapped_metric_list.include : liste sans explode lue comme un texte à virgules ; metric_get.include : liste sans explode lue comme un texte à virgules ; metric_list.include : liste sans explode lue comme un texte à virgules ; metric_metric_property_list.additional-fields[metric-property] : liste sans explode lue comme un texte à virgules ; metric_property_get.additional-fields[metric-property] : liste sans explode lue comme un texte à virgules ; metric_property_get.include : liste sans explode lue comme un texte à virgules ; paramètre fields[account] non repris (réglages [inputs] query_omitted) ; paramètre fields[attribution] non repris (réglages [inputs] query_omitted) ; paramètre fields[campaign-audience] non repris (réglages [inputs] query_omitted) ; paramètre fields[campaign-message-schedule] non repris (réglages [inputs] query_omitted) ; paramètre fields[campaign-message] non repris (réglages [inputs] query_omitted) ; paramètre fields[campaign-recipient-estimation-job] non repris (réglages [inputs] query_omitted) ; paramètre fields[campaign-recipient-estimation] non repris (réglages [inputs] query_omitted) ; paramètre fields[campaign-send-job] non repris (réglages [inputs] query_omitted) ; paramètre fields[campaign-values-report] non repris (réglages [inputs] query_omitted) ; paramètre fields[campaign-variation] non repris (réglages [inputs] query_omitted) ; paramètre fields[campaign] non repris (réglages [inputs] query_omitted) ; paramètre fields[catalog-category] non repris (réglages [inputs] query_omitted) ; paramètre fields[catalog-item] non repris (réglages [inputs] query_omitted) ; paramètre fields[catalog-variant] non repris (réglages [inputs] query_omitted) ; paramètre fields[conversation] non repris (réglages [inputs] query_omitted) ; paramètre fields[coupon-code] non repris (réglages [inputs] query_omitted) ; paramètre fields[coupon] non repris (réglages [inputs] query_omitted) ; paramètre fields[custom-metric] non repris (réglages [inputs] query_omitted) ; paramètre fields[event] non repris (réglages [inputs] query_omitted) ; paramètre fields[flow-action] non repris (réglages [inputs] query_omitted) ; paramètre fields[flow-message] non repris (réglages [inputs] query_omitted) ; paramètre fields[flow-series-report] non repris (réglages [inputs] query_omitted) ; paramètre fields[flow-values-report] non repris (réglages [inputs] query_omitted) ; paramètre fields[flow] non repris (réglages [inputs] query_omitted) ; paramètre fields[form-publish-job] non repris (réglages [inputs] query_omitted) ; paramètre fields[form-series-report] non repris (réglages [inputs] query_omitted) ; paramètre fields[form-unpublish-job] non repris (réglages [inputs] query_omitted) ; paramètre fields[form-values-report] non repris (réglages [inputs] query_omitted) ; paramètre fields[form-version] non repris (réglages [inputs] query_omitted) ; paramètre fields[form] non repris (réglages [inputs] query_omitted) ; paramètre fields[image] non repris (réglages [inputs] query_omitted) ; paramètre fields[list] non repris (réglages [inputs] query_omitted) ; paramètre fields[mapped-metric] non repris (réglages [inputs] query_omitted) ; paramètre fields[metric-aggregate] non repris (réglages [inputs] query_omitted) ; paramètre fields[metric-property] non repris (réglages [inputs] query_omitted) ; paramètre fields[metric] non repris (réglages [inputs] query_omitted) ; paramètre fields[profile-suppression-bulk-create-job] non repris (réglages [inputs] query_omitted) ; paramètre fields[profile-suppression-bulk-delete-job] non repris (réglages [inputs] query_omitted) ; paramètre fields[profile] non repris (réglages [inputs] query_omitted) ; paramètre fields[push-token] non repris (réglages [inputs] query_omitted) ; paramètre fields[review] non repris (réglages [inputs] query_omitted) ; paramètre fields[segment-series-report] non repris (réglages [inputs] query_omitted) ; paramètre fields[segment-values-report] non repris (réglages [inputs] query_omitted) ; paramètre fields[segment] non repris (réglages [inputs] query_omitted) ; paramètre fields[tag-group] non repris (réglages [inputs] query_omitted) ; paramètre fields[tag] non repris (réglages [inputs] query_omitted) ; paramètre fields[template-conversion-job] non repris (réglages [inputs] query_omitted) ; paramètre fields[template-preview-send-job] non repris (réglages [inputs] query_omitted) ; paramètre fields[template-universal-content] non repris (réglages [inputs] query_omitted) ; paramètre fields[template] non repris (réglages [inputs] query_omitted) ; paramètre fields[translation] non repris (réglages [inputs] query_omitted) ; paramètre fields[webhook-topic] non repris (réglages [inputs] query_omitted) ; paramètre fields[webhook] non repris (réglages [inputs] query_omitted) ; profile_create.additional-fields[profile] : liste sans explode lue comme un texte à virgules ; profile_create.location.latitude : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; profile_create.location.longitude : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; profile_create.phone_number : règle phone déduite du nom ; profile_deletion_request.profile.data.attributes.phone_number : règle phone déduite du nom ; profile_get.additional-fields[profile] : liste sans explode lue comme un texte à virgules ; profile_get.include : liste sans explode lue comme un texte à virgules ; profile_list.additional-fields[profile] : liste sans explode lue comme un texte à virgules ; profile_list.include : liste sans explode lue comme un texte à virgules ; profile_subscribe.profiles.data : 1 élément(s) au plus par appel (réglages [inputs.list_lengths]) ; profile_subscribe.profiles.data[].attributes.phone_number : règle phone déduite du nom ; profile_subscribe.profiles.data[].attributes.subscriptions : objet de plus de 4 niveaux, taille sérialisée bornée ; profile_suppress.profiles.data : 1 élément(s) au plus par appel (réglages [inputs.list_lengths]) ; profile_unsubscribe.profiles.data : 1 élément(s) au plus par appel (réglages [inputs.list_lengths]) ; profile_unsubscribe.profiles.data[].attributes.phone_number : règle phone déduite du nom ; profile_unsubscribe.profiles.data[].attributes.subscriptions : objet de plus de 4 niveaux, taille sérialisée bornée ; profile_unsuppress.profiles.data : 1 élément(s) au plus par appel (réglages [inputs.list_lengths]) ; profile_update.additional-fields[profile] : liste sans explode lue comme un texte à virgules ; profile_update.data.attributes.location.latitude : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; profile_update.data.attributes.location.longitude : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; profile_update.data.attributes.phone_number : règle phone déduite du nom ; profile_update.data.meta.patch_properties.unset : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; profile_upsert.additional-fields[profile] : liste sans explode lue comme un texte à virgules ; profile_upsert.data.attributes.location.latitude : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; profile_upsert.data.attributes.location.longitude : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; profile_upsert.data.attributes.phone_number : règle phone déduite du nom ; profile_upsert.data.meta.patch_properties.unset : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; review_get.include : liste sans explode lue comme un texte à virgules ; review_list.include : liste sans explode lue comme un texte à virgules ; review_update.status : oneOf : forme la plus large (taille sérialisée bornée) ; segment_get.additional-fields[segment] : liste sans explode lue comme un texte à virgules ; segment_get.include : liste sans explode lue comme un texte à virgules ; segment_list.include : liste sans explode lue comme un texte à virgules ; segment_profile_list.additional-fields[profile] : liste sans explode lue comme un texte à virgules ; segment_report_query.timeframe : oneOf : forme la plus large (taille sérialisée bornée) ; segment_series_report_query.timeframe : oneOf : forme la plus large (taille sérialisée bornée) ; tag_get.include : liste sans explode lue comme un texte à virgules ; tag_list.include : liste sans explode lue comme un texte à virgules ; template_create.additional-fields[template] : liste sans explode lue comme un texte à virgules ; template_create.definition.body.sections[].data : objet de plus de 4 niveaux, taille sérialisée bornée ; template_create.definition.body.sections[].rows[] : objet de plus de 4 niveaux, taille sérialisée bornée ; template_get.additional-fields[template] : liste sans explode lue comme un texte à virgules ; template_list.additional-fields[template] : liste sans explode lue comme un texte à virgules ; template_update.additional-fields[template] : liste sans explode lue comme un texte à virgules ; template_update.definition.body.sections[].data : objet de plus de 4 niveaux, taille sérialisée bornée ; template_update.definition.body.sections[].rows[] : objet de plus de 4 niveaux, taille sérialisée bornée ; translation_create.additional-fields[translation] : liste sans explode lue comme un texte à virgules ; translation_get.additional-fields[translation] : liste sans explode lue comme un texte à virgules ; translation_get.include : liste sans explode lue comme un texte à virgules ; translation_list.include : liste sans explode lue comme un texte à virgules ; translation_update.additional-fields[translation] : liste sans explode lue comme un texte à virgules ; universal_content_create.definition : oneOf : forme la plus large (taille sérialisée bornée) ; universal_content_update.definition : oneOf : forme la plus large (taille sérialisée bornée) ; webhook_get.include : liste sans explode lue comme un texte à virgules ; webhook_list.include : liste sans explode lue comme un texte à virgules
- [x] `license` : licence de la spécification : MIT (dépôt klaviyo/openapi), texte recopié dans specs/klaviyo/LICENSE
- [x] `output` : 6 succès dont la description ne dit pas le contenu, rendus tels quels sauf une page HTML (output.format any) : back_in_stock_subscription_create, conversation_message_send, event_create, profile_deletion_request, profile_subscribe, profile_unsubscribe
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 10} (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs au nom secret acceptés avec leur raison ([secrets.exceptions]) : pin_color, public_api_key ; champs secrets retirés des réponses (output.redact) : /**/definition/url (7), /**/message/url (7), endpoint_url (2), headers (7), screenshot_url (18), token (2)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : back_in_stock_subscription_create, campaign_audience_delete, campaign_delete, campaign_message_delete, campaign_message_schedule, campaign_message_schedule_update, campaign_send, campaign_variation_delete, catalog_category_delete, catalog_category_items_remove, catalog_category_items_replace, catalog_item_categories_remove, catalog_item_categories_replace, catalog_item_delete, catalog_variant_delete, conversation_message_send, coupon_code_delete, coupon_delete, custom_metric_delete, flow_action_delete, flow_delete, flow_update, form_delete, form_publish, list_delete, list_profiles_remove, profile_deletion_request, profile_merge, profile_subscribe, profile_suppress, profile_unsubscribe, profile_unsuppress, segment_delete, tag_campaigns_remove, tag_delete, tag_flows_remove, tag_group_delete, tag_lists_remove, tag_segments_remove, template_delete, template_preview_send, translation_delete, universal_content_delete, webhook_delete
