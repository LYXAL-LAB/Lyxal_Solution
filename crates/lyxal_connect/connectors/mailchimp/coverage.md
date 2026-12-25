# Couverture du connecteur `mailchimp`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Mailchimp Marketing API, version `3.0.91` (Swagger 2.0 (converti))
* Empreinte de la spécification : `sha256:679948168fa7261de40c8d78281a32ea8af566a5af7e8a770c7e036d083ce9ed`
* Source : https://api.mailchimp.com/schema/3.0/Swagger.json?expand (description Swagger 2.0 de l'API Marketing 3.0.91, lue le 2026-12-24)
* Licence de la spécification : licence propriétaire de Mailchimp (Client Library License Agreement) : non recopiée, adresse et empreinte notées
* Version du connecteur : `0.1.0`
* Opérations : 287 générées, 22 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `account` | `activity_feed_get` | `GET /activity-feed/chimp-chatter` | read | offset_limit | json_pointer |
| `account` | `authorized_app_get` | `GET /authorized-apps/{app_id}` | read | — | json_pointer |
| `account` | `authorized_app_list` | `GET /authorized-apps` | read | offset_limit | json_pointer |
| `account` | `connected_site_add` | `POST /connected-sites` | write | — | json_pointer |
| `account` | `connected_site_delete` | `DELETE /connected-sites/{connected_site_id}` | write | — | json_pointer |
| `account` | `connected_site_get` | `GET /connected-sites/{connected_site_id}` | read | — | json_pointer |
| `account` | `connected_site_list` | `GET /connected-sites` | read | offset_limit | json_pointer |
| `account` | `connected_site_pixel_disable` | `POST /connected-sites/{connected_site_id}/actions/disable-pixel` | write | — | json_pointer |
| `account` | `connected_site_pixel_enable` | `POST /connected-sites/{connected_site_id}/actions/enable-pixel` | write | — | json_pointer |
| `account` | `connected_site_script_verify` | `POST /connected-sites/{connected_site_id}/actions/verify-script-installation` | write | — | json_pointer |
| `account` | `connected_site_update` | `PATCH /connected-sites/{connected_site_id}` | write | — | json_pointer |
| `account` | `sending_domain_add` | `POST /verified-domains` | write | — | json_pointer |
| `account` | `sending_domain_delete` | `DELETE /verified-domains/{domain_name}` | write | — | json_pointer |
| `account` | `sending_domain_get` | `GET /verified-domains/{domain_name}` | read | — | json_pointer |
| `account` | `sending_domain_list` | `GET /verified-domains` | read | — | json_pointer |
| `account` | `service_check` | `GET /ping` | read | — | json_pointer |
| `audiences` | `audience_contact_add` | `POST /audiences/{audience_id}/contacts` | write | — | json_pointer |
| `audiences` | `audience_contact_archive` | `POST /audiences/{audience_id}/contacts/{contact_id}/actions/archive` | write | — | json_pointer |
| `audiences` | `audience_contact_delete` | `DELETE /audiences/{audience_id}/contacts/{contact_id}` | write | — | json_pointer |
| `audiences` | `audience_contact_forget` | `POST /audiences/{audience_id}/contacts/{contact_id}/actions/forget` | write | — | json_pointer |
| `audiences` | `audience_contact_get` | `GET /audiences/{audience_id}/contacts/{contact_id}` | read | — | json_pointer |
| `audiences` | `audience_contact_list` | `GET /audiences/{audience_id}/contacts` | read | cursor_param | json_pointer |
| `audiences` | `audience_contact_update` | `PATCH /audiences/{audience_id}/contacts/{contact_id}` | write | — | json_pointer |
| `audiences` | `audience_get` | `GET /audiences/{audience_id}` | read | — | json_pointer |
| `audiences` | `audience_list` | `GET /audiences` | read | offset_limit | json_pointer |
| `audiences` | `segment_count_get` | `GET /segments/{segment_id}/count` | read | — | json_pointer |
| `audiences` | `segment_create` | `POST /segments` | write | — | json_pointer |
| `audiences` | `segment_delete` | `DELETE /segments/{segment_id}` | write | — | json_pointer |
| `audiences` | `segment_get` | `GET /segments/{segment_id}` | read | — | json_pointer |
| `audiences` | `segment_list` | `GET /segments` | read | cursor_param | json_pointer |
| `audiences` | `segment_snapshot_create` | `POST /segments/{segment_id}/snapshots` | write | — | json_pointer |
| `audiences` | `segment_snapshot_get` | `GET /segments/{segment_id}/snapshots/{snapshot_id}` | read | — | json_pointer |
| `audiences` | `segment_snapshot_member_list` | `GET /segments/{segment_id}/snapshots/{snapshot_id}/members` | read | cursor_param | json_pointer |
| `audiences` | `segment_update` | `PATCH /segments/{segment_id}` | write | — | json_pointer |
| `automations` | `automation_archive` | `POST /automations/{workflow_id}/actions/archive` | write | — | json_pointer |
| `automations` | `automation_create` | `POST /automations` | write | — | json_pointer |
| `automations` | `automation_email_delete` | `DELETE /automations/{workflow_id}/emails/{workflow_email_id}` | write | — | json_pointer |
| `automations` | `automation_email_get` | `GET /automations/{workflow_id}/emails/{workflow_email_id}` | read | — | json_pointer |
| `automations` | `automation_email_list` | `GET /automations/{workflow_id}/emails` | read | — | json_pointer |
| `automations` | `automation_email_pause` | `POST /automations/{workflow_id}/emails/{workflow_email_id}/actions/pause` | write | — | json_pointer |
| `automations` | `automation_email_start` | `POST /automations/{workflow_id}/emails/{workflow_email_id}/actions/start` | write | — | json_pointer |
| `automations` | `automation_email_subscriber_add` | `POST /automations/{workflow_id}/emails/{workflow_email_id}/queue` | write | — | json_pointer |
| `automations` | `automation_email_subscriber_get` | `GET /automations/{workflow_id}/emails/{workflow_email_id}/queue/{subscriber_hash}` | read | — | json_pointer |
| `automations` | `automation_email_subscriber_list` | `GET /automations/{workflow_id}/emails/{workflow_email_id}/queue` | read | — | json_pointer |
| `automations` | `automation_email_update` | `PATCH /automations/{workflow_id}/emails/{workflow_email_id}` | write | — | json_pointer |
| `automations` | `automation_get` | `GET /automations/{workflow_id}` | read | — | json_pointer |
| `automations` | `automation_list` | `GET /automations` | read | offset_limit | json_pointer |
| `automations` | `automation_pause` | `POST /automations/{workflow_id}/actions/pause-all-emails` | write | — | json_pointer |
| `automations` | `automation_removed_subscriber_get` | `GET /automations/{workflow_id}/removed-subscribers/{subscriber_hash}` | read | — | json_pointer |
| `automations` | `automation_removed_subscriber_list` | `GET /automations/{workflow_id}/removed-subscribers` | read | — | json_pointer |
| `automations` | `automation_start` | `POST /automations/{workflow_id}/actions/start-all-emails` | write | — | json_pointer |
| `automations` | `automation_subscriber_remove` | `POST /automations/{workflow_id}/removed-subscribers` | write | — | json_pointer |
| `automations` | `customer_journey_step_trigger` | `POST /customer-journeys/journeys/{journey_id}/steps/{step_id}/actions/trigger` | write | — | json_pointer |
| `campaigns` | `campaign_cancel_send` | `POST /campaigns/{campaign_id}/actions/cancel-send` | write | — | json_pointer |
| `campaigns` | `campaign_content_get` | `GET /campaigns/{campaign_id}/content` | read | — | json_pointer |
| `campaigns` | `campaign_content_set` | `PUT /campaigns/{campaign_id}/content` | write | — | json_pointer |
| `campaigns` | `campaign_create` | `POST /campaigns` | write | — | json_pointer |
| `campaigns` | `campaign_delete` | `DELETE /campaigns/{campaign_id}` | write | — | json_pointer |
| `campaigns` | `campaign_feedback_add` | `POST /campaigns/{campaign_id}/feedback` | write | — | json_pointer |
| `campaigns` | `campaign_feedback_delete` | `DELETE /campaigns/{campaign_id}/feedback/{feedback_id}` | write | — | json_pointer |
| `campaigns` | `campaign_feedback_get` | `GET /campaigns/{campaign_id}/feedback/{feedback_id}` | read | — | json_pointer |
| `campaigns` | `campaign_feedback_list` | `GET /campaigns/{campaign_id}/feedback` | read | — | json_pointer |
| `campaigns` | `campaign_feedback_update` | `PATCH /campaigns/{campaign_id}/feedback/{feedback_id}` | write | — | json_pointer |
| `campaigns` | `campaign_folder_create` | `POST /campaign-folders` | write | — | json_pointer |
| `campaigns` | `campaign_folder_delete` | `DELETE /campaign-folders/{folder_id}` | write | — | json_pointer |
| `campaigns` | `campaign_folder_get` | `GET /campaign-folders/{folder_id}` | read | — | json_pointer |
| `campaigns` | `campaign_folder_list` | `GET /campaign-folders` | read | offset_limit | json_pointer |
| `campaigns` | `campaign_folder_update` | `PATCH /campaign-folders/{folder_id}` | write | — | json_pointer |
| `campaigns` | `campaign_get` | `GET /campaigns/{campaign_id}` | read | — | json_pointer |
| `campaigns` | `campaign_list` | `GET /campaigns` | read | offset_limit | json_pointer |
| `campaigns` | `campaign_pause` | `POST /campaigns/{campaign_id}/actions/pause` | write | — | json_pointer |
| `campaigns` | `campaign_replicate` | `POST /campaigns/{campaign_id}/actions/replicate` | write | — | json_pointer |
| `campaigns` | `campaign_resend_create` | `POST /campaigns/{campaign_id}/actions/create-resend` | write | — | json_pointer |
| `campaigns` | `campaign_resume` | `POST /campaigns/{campaign_id}/actions/resume` | write | — | json_pointer |
| `campaigns` | `campaign_schedule` | `POST /campaigns/{campaign_id}/actions/schedule` | write | — | json_pointer |
| `campaigns` | `campaign_search` | `GET /search-campaigns` | read | — | json_pointer |
| `campaigns` | `campaign_send` | `POST /campaigns/{campaign_id}/actions/send` | write | — | json_pointer |
| `campaigns` | `campaign_send_checklist_get` | `GET /campaigns/{campaign_id}/send-checklist` | read | — | json_pointer |
| `campaigns` | `campaign_test_send` | `POST /campaigns/{campaign_id}/actions/test` | write | — | json_pointer |
| `campaigns` | `campaign_unschedule` | `POST /campaigns/{campaign_id}/actions/unschedule` | write | — | json_pointer |
| `campaigns` | `campaign_update` | `PATCH /campaigns/{campaign_id}` | write | — | json_pointer |
| `campaigns` | `facebook_ad_get` | `GET /facebook-ads/{outreach_id}` | read | — | json_pointer |
| `campaigns` | `facebook_ad_list` | `GET /facebook-ads` | read | offset_limit | json_pointer |
| `content` | `file_add` | `POST /file-manager/files` | write | — | json_pointer |
| `content` | `file_delete` | `DELETE /file-manager/files/{file_id}` | write | — | json_pointer |
| `content` | `file_folder_create` | `POST /file-manager/folders` | write | — | json_pointer |
| `content` | `file_folder_delete` | `DELETE /file-manager/folders/{folder_id}` | write | — | json_pointer |
| `content` | `file_folder_file_list` | `GET /file-manager/folders/{folder_id}/files` | read | offset_limit | json_pointer |
| `content` | `file_folder_get` | `GET /file-manager/folders/{folder_id}` | read | — | json_pointer |
| `content` | `file_folder_list` | `GET /file-manager/folders` | read | offset_limit | json_pointer |
| `content` | `file_folder_update` | `PATCH /file-manager/folders/{folder_id}` | write | — | json_pointer |
| `content` | `file_get` | `GET /file-manager/files/{file_id}` | read | — | json_pointer |
| `content` | `file_list` | `GET /file-manager/files` | read | offset_limit | json_pointer |
| `content` | `file_update` | `PATCH /file-manager/files/{file_id}` | write | — | json_pointer |
| `content` | `landing_page_content_get` | `GET /landing-pages/{page_id}/content` | read | — | json_pointer |
| `content` | `landing_page_create` | `POST /landing-pages` | write | — | json_pointer |
| `content` | `landing_page_delete` | `DELETE /landing-pages/{page_id}` | write | — | json_pointer |
| `content` | `landing_page_get` | `GET /landing-pages/{page_id}` | read | — | json_pointer |
| `content` | `landing_page_list` | `GET /landing-pages` | read | — | json_pointer |
| `content` | `landing_page_publish` | `POST /landing-pages/{page_id}/actions/publish` | write | — | json_pointer |
| `content` | `landing_page_unpublish` | `POST /landing-pages/{page_id}/actions/unpublish` | write | — | json_pointer |
| `content` | `landing_page_update` | `PATCH /landing-pages/{page_id}` | write | — | json_pointer |
| `content` | `template_create` | `POST /templates` | write | — | json_pointer |
| `content` | `template_default_content_get` | `GET /templates/{template_id}/default-content` | read | — | json_pointer |
| `content` | `template_delete` | `DELETE /templates/{template_id}` | write | — | json_pointer |
| `content` | `template_folder_create` | `POST /template-folders` | write | — | json_pointer |
| `content` | `template_folder_delete` | `DELETE /template-folders/{folder_id}` | write | — | json_pointer |
| `content` | `template_folder_get` | `GET /template-folders/{folder_id}` | read | — | json_pointer |
| `content` | `template_folder_list` | `GET /template-folders` | read | offset_limit | json_pointer |
| `content` | `template_folder_update` | `PATCH /template-folders/{folder_id}` | write | — | json_pointer |
| `content` | `template_get` | `GET /templates/{template_id}` | read | — | json_pointer |
| `content` | `template_list` | `GET /templates` | read | offset_limit | json_pointer |
| `content` | `template_update` | `PATCH /templates/{template_id}` | write | — | json_pointer |
| `ecommerce` | `account_order_list` | `GET /ecommerce/orders` | read | offset_limit | json_pointer |
| `ecommerce` | `cart_add` | `POST /ecommerce/stores/{store_id}/carts` | write | — | json_pointer |
| `ecommerce` | `cart_delete` | `DELETE /ecommerce/stores/{store_id}/carts/{cart_id}` | write | — | json_pointer |
| `ecommerce` | `cart_get` | `GET /ecommerce/stores/{store_id}/carts/{cart_id}` | read | — | json_pointer |
| `ecommerce` | `cart_line_add` | `POST /ecommerce/stores/{store_id}/carts/{cart_id}/lines` | write | — | json_pointer |
| `ecommerce` | `cart_line_delete` | `DELETE /ecommerce/stores/{store_id}/carts/{cart_id}/lines/{line_id}` | write | — | json_pointer |
| `ecommerce` | `cart_line_get` | `GET /ecommerce/stores/{store_id}/carts/{cart_id}/lines/{line_id}` | read | — | json_pointer |
| `ecommerce` | `cart_line_list` | `GET /ecommerce/stores/{store_id}/carts/{cart_id}/lines` | read | offset_limit | json_pointer |
| `ecommerce` | `cart_line_update` | `PATCH /ecommerce/stores/{store_id}/carts/{cart_id}/lines/{line_id}` | write | — | json_pointer |
| `ecommerce` | `cart_list` | `GET /ecommerce/stores/{store_id}/carts` | read | offset_limit | json_pointer |
| `ecommerce` | `cart_update` | `PATCH /ecommerce/stores/{store_id}/carts/{cart_id}` | write | — | json_pointer |
| `ecommerce` | `customer_add` | `POST /ecommerce/stores/{store_id}/customers` | write | — | json_pointer |
| `ecommerce` | `customer_delete` | `DELETE /ecommerce/stores/{store_id}/customers/{customer_id}` | write | — | json_pointer |
| `ecommerce` | `customer_get` | `GET /ecommerce/stores/{store_id}/customers/{customer_id}` | read | — | json_pointer |
| `ecommerce` | `customer_list` | `GET /ecommerce/stores/{store_id}/customers` | read | offset_limit | json_pointer |
| `ecommerce` | `customer_update` | `PATCH /ecommerce/stores/{store_id}/customers/{customer_id}` | write | — | json_pointer |
| `ecommerce` | `customer_upsert` | `PUT /ecommerce/stores/{store_id}/customers/{customer_id}` | write | — | json_pointer |
| `ecommerce` | `order_add` | `POST /ecommerce/stores/{store_id}/orders` | write | — | json_pointer |
| `ecommerce` | `order_delete` | `DELETE /ecommerce/stores/{store_id}/orders/{order_id}` | write | — | json_pointer |
| `ecommerce` | `order_get` | `GET /ecommerce/stores/{store_id}/orders/{order_id}` | read | — | json_pointer |
| `ecommerce` | `order_line_add` | `POST /ecommerce/stores/{store_id}/orders/{order_id}/lines` | write | — | json_pointer |
| `ecommerce` | `order_line_delete` | `DELETE /ecommerce/stores/{store_id}/orders/{order_id}/lines/{line_id}` | write | — | json_pointer |
| `ecommerce` | `order_line_get` | `GET /ecommerce/stores/{store_id}/orders/{order_id}/lines/{line_id}` | read | — | json_pointer |
| `ecommerce` | `order_line_list` | `GET /ecommerce/stores/{store_id}/orders/{order_id}/lines` | read | offset_limit | json_pointer |
| `ecommerce` | `order_line_update` | `PATCH /ecommerce/stores/{store_id}/orders/{order_id}/lines/{line_id}` | write | — | json_pointer |
| `ecommerce` | `order_list` | `GET /ecommerce/stores/{store_id}/orders` | read | offset_limit | json_pointer |
| `ecommerce` | `order_update` | `PATCH /ecommerce/stores/{store_id}/orders/{order_id}` | write | — | json_pointer |
| `ecommerce` | `order_upsert` | `PUT /ecommerce/stores/{store_id}/orders/{order_id}` | write | — | json_pointer |
| `ecommerce` | `product_add` | `POST /ecommerce/stores/{store_id}/products` | write | — | json_pointer |
| `ecommerce` | `product_delete` | `DELETE /ecommerce/stores/{store_id}/products/{product_id}` | write | — | json_pointer |
| `ecommerce` | `product_get` | `GET /ecommerce/stores/{store_id}/products/{product_id}` | read | — | json_pointer |
| `ecommerce` | `product_image_add` | `POST /ecommerce/stores/{store_id}/products/{product_id}/images` | write | — | json_pointer |
| `ecommerce` | `product_image_delete` | `DELETE /ecommerce/stores/{store_id}/products/{product_id}/images/{image_id}` | write | — | json_pointer |
| `ecommerce` | `product_image_get` | `GET /ecommerce/stores/{store_id}/products/{product_id}/images/{image_id}` | read | — | json_pointer |
| `ecommerce` | `product_image_list` | `GET /ecommerce/stores/{store_id}/products/{product_id}/images` | read | offset_limit | json_pointer |
| `ecommerce` | `product_image_update` | `PATCH /ecommerce/stores/{store_id}/products/{product_id}/images/{image_id}` | write | — | json_pointer |
| `ecommerce` | `product_list` | `GET /ecommerce/stores/{store_id}/products` | read | offset_limit | json_pointer |
| `ecommerce` | `product_update` | `PATCH /ecommerce/stores/{store_id}/products/{product_id}` | write | — | json_pointer |
| `ecommerce` | `product_upsert` | `PUT /ecommerce/stores/{store_id}/products/{product_id}` | write | — | json_pointer |
| `ecommerce` | `product_variant_add` | `POST /ecommerce/stores/{store_id}/products/{product_id}/variants` | write | — | json_pointer |
| `ecommerce` | `product_variant_delete` | `DELETE /ecommerce/stores/{store_id}/products/{product_id}/variants/{variant_id}` | write | — | json_pointer |
| `ecommerce` | `product_variant_get` | `GET /ecommerce/stores/{store_id}/products/{product_id}/variants/{variant_id}` | read | — | json_pointer |
| `ecommerce` | `product_variant_list` | `GET /ecommerce/stores/{store_id}/products/{product_id}/variants` | read | offset_limit | json_pointer |
| `ecommerce` | `product_variant_update` | `PATCH /ecommerce/stores/{store_id}/products/{product_id}/variants/{variant_id}` | write | — | json_pointer |
| `ecommerce` | `product_variant_upsert` | `PUT /ecommerce/stores/{store_id}/products/{product_id}/variants/{variant_id}` | write | — | json_pointer |
| `ecommerce` | `promo_code_add` | `POST /ecommerce/stores/{store_id}/promo-rules/{promo_rule_id}/promo-codes` | write | — | json_pointer |
| `ecommerce` | `promo_code_delete` | `DELETE /ecommerce/stores/{store_id}/promo-rules/{promo_rule_id}/promo-codes/{promo_code_id}` | write | — | json_pointer |
| `ecommerce` | `promo_code_get` | `GET /ecommerce/stores/{store_id}/promo-rules/{promo_rule_id}/promo-codes/{promo_code_id}` | read | — | json_pointer |
| `ecommerce` | `promo_code_list` | `GET /ecommerce/stores/{store_id}/promo-rules/{promo_rule_id}/promo-codes` | read | offset_limit | json_pointer |
| `ecommerce` | `promo_code_update` | `PATCH /ecommerce/stores/{store_id}/promo-rules/{promo_rule_id}/promo-codes/{promo_code_id}` | write | — | json_pointer |
| `ecommerce` | `promo_rule_add` | `POST /ecommerce/stores/{store_id}/promo-rules` | write | — | json_pointer |
| `ecommerce` | `promo_rule_delete` | `DELETE /ecommerce/stores/{store_id}/promo-rules/{promo_rule_id}` | write | — | json_pointer |
| `ecommerce` | `promo_rule_get` | `GET /ecommerce/stores/{store_id}/promo-rules/{promo_rule_id}` | read | — | json_pointer |
| `ecommerce` | `promo_rule_list` | `GET /ecommerce/stores/{store_id}/promo-rules` | read | offset_limit | json_pointer |
| `ecommerce` | `promo_rule_update` | `PATCH /ecommerce/stores/{store_id}/promo-rules/{promo_rule_id}` | write | — | json_pointer |
| `ecommerce` | `store_add` | `POST /ecommerce/stores` | write | — | json_pointer |
| `ecommerce` | `store_delete` | `DELETE /ecommerce/stores/{store_id}` | write | — | json_pointer |
| `ecommerce` | `store_get` | `GET /ecommerce/stores/{store_id}` | read | — | json_pointer |
| `ecommerce` | `store_list` | `GET /ecommerce/stores` | read | offset_limit | json_pointer |
| `ecommerce` | `store_update` | `PATCH /ecommerce/stores/{store_id}` | write | — | json_pointer |
| `lists` | `interest_category_create` | `POST /lists/{list_id}/interest-categories` | write | — | json_pointer |
| `lists` | `interest_category_delete` | `DELETE /lists/{list_id}/interest-categories/{interest_category_id}` | write | — | json_pointer |
| `lists` | `interest_category_get` | `GET /lists/{list_id}/interest-categories/{interest_category_id}` | read | — | json_pointer |
| `lists` | `interest_category_list` | `GET /lists/{list_id}/interest-categories` | read | offset_limit | json_pointer |
| `lists` | `interest_category_update` | `PATCH /lists/{list_id}/interest-categories/{interest_category_id}` | write | — | json_pointer |
| `lists` | `interest_create` | `POST /lists/{list_id}/interest-categories/{interest_category_id}/interests` | write | — | json_pointer |
| `lists` | `interest_delete` | `DELETE /lists/{list_id}/interest-categories/{interest_category_id}/interests/{interest_id}` | write | — | json_pointer |
| `lists` | `interest_get` | `GET /lists/{list_id}/interest-categories/{interest_category_id}/interests/{interest_id}` | read | — | json_pointer |
| `lists` | `interest_list` | `GET /lists/{list_id}/interest-categories/{interest_category_id}/interests` | read | offset_limit | json_pointer |
| `lists` | `interest_update` | `PATCH /lists/{list_id}/interest-categories/{interest_category_id}/interests/{interest_id}` | write | — | json_pointer |
| `lists` | `list_abuse_report_get` | `GET /lists/{list_id}/abuse-reports/{report_id}` | read | — | json_pointer |
| `lists` | `list_abuse_report_list` | `GET /lists/{list_id}/abuse-reports` | read | offset_limit | json_pointer |
| `lists` | `list_activity_get` | `GET /lists/{list_id}/activity` | read | offset_limit | json_pointer |
| `lists` | `list_client_list` | `GET /lists/{list_id}/clients` | read | — | json_pointer |
| `lists` | `list_create` | `POST /lists` | write | — | json_pointer |
| `lists` | `list_delete` | `DELETE /lists/{list_id}` | write | — | json_pointer |
| `lists` | `list_get` | `GET /lists/{list_id}` | read | — | json_pointer |
| `lists` | `list_growth_history_get` | `GET /lists/{list_id}/growth-history/{month}` | read | — | json_pointer |
| `lists` | `list_growth_history_list` | `GET /lists/{list_id}/growth-history` | read | offset_limit | json_pointer |
| `lists` | `list_list` | `GET /lists` | read | offset_limit | json_pointer |
| `lists` | `list_location_list` | `GET /lists/{list_id}/locations` | read | — | json_pointer |
| `lists` | `list_segment_create` | `POST /lists/{list_id}/segments` | write | — | json_pointer |
| `lists` | `list_segment_delete` | `DELETE /lists/{list_id}/segments/{segment_id}` | write | — | json_pointer |
| `lists` | `list_segment_get` | `GET /lists/{list_id}/segments/{segment_id}` | read | — | json_pointer |
| `lists` | `list_segment_list` | `GET /lists/{list_id}/segments` | read | offset_limit | json_pointer |
| `lists` | `list_segment_member_add` | `POST /lists/{list_id}/segments/{segment_id}/members` | write | — | json_pointer |
| `lists` | `list_segment_member_delete` | `DELETE /lists/{list_id}/segments/{segment_id}/members/{subscriber_hash}` | write | — | json_pointer |
| `lists` | `list_segment_member_list` | `GET /lists/{list_id}/segments/{segment_id}/members` | read | offset_limit | json_pointer |
| `lists` | `list_segment_update` | `PATCH /lists/{list_id}/segments/{segment_id}` | write | — | json_pointer |
| `lists` | `list_tag_search` | `GET /lists/{list_id}/tag-search` | read | — | json_pointer |
| `lists` | `list_update` | `PATCH /lists/{list_id}` | write | — | json_pointer |
| `lists` | `list_webhook_delete` | `DELETE /lists/{list_id}/webhooks/{webhook_id}` | write | — | json_pointer |
| `lists` | `list_webhook_get` | `GET /lists/{list_id}/webhooks/{webhook_id}` | read | — | json_pointer |
| `lists` | `list_webhook_list` | `GET /lists/{list_id}/webhooks` | read | — | json_pointer |
| `lists` | `merge_field_create` | `POST /lists/{list_id}/merge-fields` | write | — | json_pointer |
| `lists` | `merge_field_delete` | `DELETE /lists/{list_id}/merge-fields/{merge_id}` | write | — | json_pointer |
| `lists` | `merge_field_get` | `GET /lists/{list_id}/merge-fields/{merge_id}` | read | — | json_pointer |
| `lists` | `merge_field_list` | `GET /lists/{list_id}/merge-fields` | read | offset_limit | json_pointer |
| `lists` | `merge_field_update` | `PATCH /lists/{list_id}/merge-fields/{merge_id}` | write | — | json_pointer |
| `lists` | `signup_form_list` | `GET /lists/{list_id}/signup-forms` | read | — | json_pointer |
| `lists` | `signup_form_set` | `POST /lists/{list_id}/signup-forms` | write | — | json_pointer |
| `lists` | `survey_create` | `POST /lists/{list_id}/surveys` | write | — | json_pointer |
| `lists` | `survey_delete` | `DELETE /lists/{list_id}/surveys/{survey_id}` | write | — | json_pointer |
| `lists` | `survey_email_create` | `POST /lists/{list_id}/surveys/{survey_id}/actions/create-email` | write | — | json_pointer |
| `lists` | `survey_get` | `GET /lists/{list_id}/surveys/{survey_id}` | read | — | json_pointer |
| `lists` | `survey_list` | `GET /lists/{list_id}/surveys` | read | — | json_pointer |
| `lists` | `survey_publish` | `POST /lists/{list_id}/surveys/{survey_id}/actions/publish` | write | — | json_pointer |
| `lists` | `survey_replicate` | `POST /lists/{list_id}/surveys/{survey_id}/actions/replicate` | write | — | json_pointer |
| `lists` | `survey_unpublish` | `POST /lists/{list_id}/surveys/{survey_id}/actions/unpublish` | write | — | json_pointer |
| `lists` | `survey_update` | `PATCH /lists/{list_id}/surveys/{survey_id}` | write | — | json_pointer |
| `members` | `list_member_add` | `POST /lists/{list_id}/members` | write | — | json_pointer |
| `members` | `list_member_archive` | `DELETE /lists/{list_id}/members/{subscriber_hash}` | write | — | json_pointer |
| `members` | `list_member_delete_permanent` | `POST /lists/{list_id}/members/{subscriber_hash}/actions/delete-permanent` | write | — | json_pointer |
| `members` | `list_member_get` | `GET /lists/{list_id}/members/{subscriber_hash}` | read | — | json_pointer |
| `members` | `list_member_list` | `GET /lists/{list_id}/members` | read | offset_limit | json_pointer |
| `members` | `list_member_update` | `PATCH /lists/{list_id}/members/{subscriber_hash}` | write | — | json_pointer |
| `members` | `list_member_upsert` | `PUT /lists/{list_id}/members/{subscriber_hash}` | write | — | json_pointer |
| `members` | `member_activity_feed_get` | `GET /lists/{list_id}/members/{subscriber_hash}/activity-feed` | read | offset_limit | json_pointer |
| `members` | `member_activity_get` | `GET /lists/{list_id}/members/{subscriber_hash}/activity` | read | — | json_pointer |
| `members` | `member_event_add` | `POST /lists/{list_id}/members/{subscriber_hash}/events` | write | — | json_pointer |
| `members` | `member_event_list` | `GET /lists/{list_id}/members/{subscriber_hash}/events` | read | offset_limit | json_pointer |
| `members` | `member_goal_list` | `GET /lists/{list_id}/members/{subscriber_hash}/goals` | read | — | json_pointer |
| `members` | `member_note_add` | `POST /lists/{list_id}/members/{subscriber_hash}/notes` | write | — | json_pointer |
| `members` | `member_note_delete` | `DELETE /lists/{list_id}/members/{subscriber_hash}/notes/{note_id}` | write | — | json_pointer |
| `members` | `member_note_get` | `GET /lists/{list_id}/members/{subscriber_hash}/notes/{note_id}` | read | — | json_pointer |
| `members` | `member_note_list` | `GET /lists/{list_id}/members/{subscriber_hash}/notes` | read | offset_limit | json_pointer |
| `members` | `member_note_update` | `PATCH /lists/{list_id}/members/{subscriber_hash}/notes/{note_id}` | write | — | json_pointer |
| `members` | `member_search` | `GET /search-members` | read | — | json_pointer |
| `members` | `member_tag_list` | `GET /lists/{list_id}/members/{subscriber_hash}/tags` | read | offset_limit | json_pointer |
| `members` | `member_tag_update` | `POST /lists/{list_id}/members/{subscriber_hash}/tags` | write | — | json_pointer |
| `reports` | `campaign_report_get` | `GET /reports/{campaign_id}` | read | — | json_pointer |
| `reports` | `campaign_report_list` | `GET /reports` | read | offset_limit | json_pointer |
| `reports` | `facebook_ad_product_activity_list` | `GET /reporting/facebook-ads/{outreach_id}/ecommerce-product-activity` | read | offset_limit | json_pointer |
| `reports` | `facebook_ad_report_get` | `GET /reporting/facebook-ads/{outreach_id}` | read | — | json_pointer |
| `reports` | `facebook_ad_report_list` | `GET /reporting/facebook-ads` | read | offset_limit | json_pointer |
| `reports` | `landing_page_report_get` | `GET /reporting/landing-pages/{outreach_id}` | read | — | json_pointer |
| `reports` | `landing_page_report_list` | `GET /reporting/landing-pages` | read | offset_limit | json_pointer |
| `reports` | `report_abuse_get` | `GET /reports/{campaign_id}/abuse-reports/{report_id}` | read | — | json_pointer |
| `reports` | `report_abuse_list` | `GET /reports/{campaign_id}/abuse-reports` | read | — | json_pointer |
| `reports` | `report_advice_list` | `GET /reports/{campaign_id}/advice` | read | — | json_pointer |
| `reports` | `report_domain_list` | `GET /reports/{campaign_id}/domain-performance` | read | — | json_pointer |
| `reports` | `report_eepurl_get` | `GET /reports/{campaign_id}/eepurl` | read | — | json_pointer |
| `reports` | `report_email_activity_get` | `GET /reports/{campaign_id}/email-activity/{subscriber_hash}` | read | — | json_pointer |
| `reports` | `report_email_activity_list` | `GET /reports/{campaign_id}/email-activity` | read | offset_limit | json_pointer |
| `reports` | `report_link_get` | `GET /reports/{campaign_id}/click-details/{link_id}` | read | — | json_pointer |
| `reports` | `report_link_list` | `GET /reports/{campaign_id}/click-details` | read | offset_limit | json_pointer |
| `reports` | `report_link_member_get` | `GET /reports/{campaign_id}/click-details/{link_id}/members/{subscriber_hash}` | read | — | json_pointer |
| `reports` | `report_link_member_list` | `GET /reports/{campaign_id}/click-details/{link_id}/members` | read | offset_limit | json_pointer |
| `reports` | `report_location_list` | `GET /reports/{campaign_id}/locations` | read | offset_limit | json_pointer |
| `reports` | `report_open_get` | `GET /reports/{campaign_id}/open-details/{subscriber_hash}` | read | — | json_pointer |
| `reports` | `report_open_list` | `GET /reports/{campaign_id}/open-details` | read | offset_limit | json_pointer |
| `reports` | `report_product_activity_list` | `GET /reports/{campaign_id}/ecommerce-product-activity` | read | offset_limit | json_pointer |
| `reports` | `report_recipient_get` | `GET /reports/{campaign_id}/sent-to/{subscriber_hash}` | read | — | json_pointer |
| `reports` | `report_recipient_list` | `GET /reports/{campaign_id}/sent-to` | read | offset_limit | json_pointer |
| `reports` | `report_unsubscribe_get` | `GET /reports/{campaign_id}/unsubscribed/{subscriber_hash}` | read | — | json_pointer |
| `reports` | `report_unsubscribe_list` | `GET /reports/{campaign_id}/unsubscribed` | read | offset_limit | json_pointer |
| `reports` | `sub_report_list` | `GET /reports/{campaign_id}/sub-reports` | read | — | json_pointer |
| `reports` | `survey_answer_list` | `GET /reporting/surveys/{survey_id}/questions/{question_id}/answers` | read | — | json_pointer |
| `reports` | `survey_question_report_get` | `GET /reporting/surveys/{survey_id}/questions/{question_id}` | read | — | json_pointer |
| `reports` | `survey_question_report_list` | `GET /reporting/surveys/{survey_id}/questions` | read | — | json_pointer |
| `reports` | `survey_report_get` | `GET /reporting/surveys/{survey_id}` | read | — | json_pointer |
| `reports` | `survey_report_list` | `GET /reporting/surveys` | read | offset_limit | json_pointer |
| `reports` | `survey_response_get` | `GET /reporting/surveys/{survey_id}/responses/{response_id}` | read | — | json_pointer |
| `reports` | `survey_response_list` | `GET /reporting/surveys/{survey_id}/responses` | read | — | json_pointer |
| `sms` | `sms_campaign_cancel_send` | `POST /sms-campaigns/{sms_campaign_id}/actions/cancel-send` | write | — | json_pointer |
| `sms` | `sms_campaign_content_get` | `GET /sms-campaigns/{sms_campaign_id}/content` | read | — | json_pointer |
| `sms` | `sms_campaign_content_set` | `PUT /sms-campaigns/{sms_campaign_id}/content` | write | — | json_pointer |
| `sms` | `sms_campaign_create` | `POST /sms-campaigns` | write | — | json_pointer |
| `sms` | `sms_campaign_delete` | `DELETE /sms-campaigns/{sms_campaign_id}` | write | — | json_pointer |
| `sms` | `sms_campaign_get` | `GET /sms-campaigns/{sms_campaign_id}` | read | — | json_pointer |
| `sms` | `sms_campaign_list` | `GET /sms-campaigns` | read | offset_limit | json_pointer |
| `sms` | `sms_campaign_schedule` | `POST /sms-campaigns/{sms_campaign_id}/actions/schedule` | write | — | json_pointer |
| `sms` | `sms_campaign_send` | `POST /sms-campaigns/{sms_campaign_id}/actions/send` | write | — | json_pointer |
| `sms` | `sms_campaign_update` | `PATCH /sms-campaigns/{sms_campaign_id}` | write | — | json_pointer |

Écrites à la main et gardées : `account_whoami`.

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `DELETE /batch-webhooks/{batch_webhook_id}` | webhooks des opérations par lot, non reprises | réglages |
| `DELETE /batches/{batch_id}` | opérations par lot : résultats dans une archive à adresse signée, refus par élément non lus | réglages |
| `GET /` | écrite à la main (account_whoami) : seuls l'identifiant et le nom du compte sont rendus | réglages |
| `GET /account-exports` | export du compte utile par sa seule adresse de téléchargement, ouverte 90 jours à qui la détient | réglages |
| `GET /account-exports/{export_id}` | export du compte utile par sa seule adresse de téléchargement, ouverte 90 jours à qui la détient | réglages |
| `GET /batch-webhooks` | webhooks des opérations par lot, non reprises | réglages |
| `GET /batch-webhooks/{batch_webhook_id}` | webhooks des opérations par lot, non reprises | réglages |
| `GET /batches` | opérations par lot : résultats dans une archive à adresse signée, refus par élément non lus | réglages |
| `GET /batches/{batch_id}` | opérations par lot : résultats dans une archive à adresse signée, refus par élément non lus | réglages |
| `GET /conversations` | dépréciée par Mailchimp (boîte de réception de l'application à la place) | réglages |
| `GET /conversations/{conversation_id}` | dépréciée par Mailchimp (boîte de réception de l'application à la place) | réglages |
| `GET /conversations/{conversation_id}/messages` | dépréciée par Mailchimp (boîte de réception de l'application à la place) | réglages |
| `GET /conversations/{conversation_id}/messages/{message_id}` | dépréciée par Mailchimp (boîte de réception de l'application à la place) | réglages |
| `PATCH /batch-webhooks/{batch_webhook_id}` | webhooks des opérations par lot, non reprises | réglages |
| `PATCH /lists/{list_id}/webhooks/{webhook_id}` | reçoit l'adresse de rappel d'un webhook, qui peut porter un secret | réglages |
| `POST /account-exports` | export du compte utile par sa seule adresse de téléchargement, ouverte 90 jours à qui la détient | réglages |
| `POST /batch-webhooks` | rend le secret de signature du webhook | réglages |
| `POST /batches` | opérations par lot : résultats dans une archive à adresse signée, refus par élément non lus | réglages |
| `POST /lists/{list_id}` | inscription par lot : refus par élément (errors) rendus dans une réponse 200 | réglages |
| `POST /lists/{list_id}/segments/{segment_id}` | ajout et retrait par lot : refus par élément (errors) rendus dans une réponse 200 | réglages |
| `POST /lists/{list_id}/webhooks` | rend le secret de signature du webhook | réglages |
| `POST /verified-domains/{domain_name}/actions/verify` | reçoit le code de vérification envoyé par courriel | réglages |

## Écarts depuis la génération précédente

Version `0.1.1` (spécification `3.0.91`) : ajouts ou modifications compatibles.
* Modifiées : `account_order_list`, `audience_contact_get`, `audience_contact_list`, `audience_get`, `audience_list`, `authorized_app_get`, `authorized_app_list`, `automation_get`, `automation_list`, `campaign_content_get`, `campaign_feedback_get`, `campaign_feedback_list`, `campaign_folder_get`, `campaign_folder_list`, `campaign_get`, `campaign_list`, `campaign_report_get`, `campaign_report_list`, `campaign_search`, `campaign_send_checklist_get`, `cart_get`, `cart_line_get`, `cart_line_list`, `cart_list`, `connected_site_get`, `connected_site_list`, `customer_get`, `customer_list`, `facebook_ad_get`, `facebook_ad_list`, `facebook_ad_product_activity_list`, `facebook_ad_report_get`, `facebook_ad_report_list`, `file_folder_file_list`, `file_folder_get`, `file_folder_list`, `file_get`, `file_list`, `interest_category_get`, `interest_category_list`, `interest_get`, `interest_list`, `landing_page_content_get`, `landing_page_get`, `landing_page_list`, `landing_page_report_get`, `landing_page_report_list`, `list_abuse_report_get`, `list_abuse_report_list`, `list_activity_get`, `list_client_list`, `list_get`, `list_growth_history_get`, `list_growth_history_list`, `list_list`, `list_location_list`, `list_member_get`, `list_member_list`, `list_segment_get`, `list_segment_list`, `list_segment_member_list`, `member_activity_feed_get`, `member_activity_get`, `member_event_list`, `member_goal_list`, `member_note_get`, `member_note_list`, `member_search`, `member_tag_list`, `merge_field_get`, `merge_field_list`, `order_get`, `order_line_get`, `order_line_list`, `order_list`, `product_get`, `product_image_get`, `product_image_list`, `product_list`, `product_variant_get`, `product_variant_list`, `promo_code_get`, `promo_code_list`, `promo_rule_get`, `promo_rule_list`, `report_abuse_get`, `report_abuse_list`, `report_advice_list`, `report_domain_list`, `report_eepurl_get`, `report_email_activity_get`, `report_email_activity_list`, `report_link_get`, `report_link_list`, `report_link_member_get`, `report_link_member_list`, `report_location_list`, `report_open_get`, `report_open_list`, `report_product_activity_list`, `report_recipient_get`, `report_recipient_list`, `report_unsubscribe_get`, `report_unsubscribe_list`, `segment_get`, `segment_list`, `segment_snapshot_member_list`, `sms_campaign_content_get`, `sms_campaign_get`, `sms_campaign_list`, `store_get`, `store_list`, `sub_report_list`, `survey_answer_list`, `survey_question_report_get`, `survey_question_report_list`, `survey_report_get`, `survey_report_list`, `survey_response_list`, `template_default_content_get`, `template_folder_get`, `template_folder_list`, `template_get`, `template_list`

## Points à relire

- [x] `auth` : moyens bearer, oauth2_code : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai account_whoami ; « qui suis-je » account_whoami
- [x] `cases` : promo_code_add : entrées du cas fixées par les réglages (code, enabled, id, promo_rule_id, redemption_url, store_id) ; promo_code_update : entrées du cas fixées par les réglages (code, enabled, promo_code_id, promo_rule_id, redemption_url, store_id) ; promo_rule_add : entrées du cas fixées par les réglages (amount, description, enabled, id, store_id, target, title, type) ; promo_rule_update : entrées du cas fixées par les réglages (amount, description, enabled, promo_rule_id, store_id, title)
- [x] `i18n` : clés lyxal_i18n connect.mailchimp.name, connect.mailchimp.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : account_order_list.exclude_fields : liste sans explode lue comme un texte à virgules ; account_order_list.fields : liste sans explode lue comme un texte à virgules ; audience_contact_add.sms_channel.sms_phone : règle phone déduite du nom ; audience_contact_get.exclude_fields : liste sans explode lue comme un texte à virgules ; audience_contact_get.fields : liste sans explode lue comme un texte à virgules ; audience_contact_list.exclude_fields : liste sans explode lue comme un texte à virgules ; audience_contact_list.fields : liste sans explode lue comme un texte à virgules ; audience_contact_update.sms_channel.sms_phone : règle phone déduite du nom ; audience_get.exclude_fields : liste sans explode lue comme un texte à virgules ; audience_get.fields : liste sans explode lue comme un texte à virgules ; audience_list.exclude_fields : liste sans explode lue comme un texte à virgules ; audience_list.fields : liste sans explode lue comme un texte à virgules ; authorized_app_get.exclude_fields : liste sans explode lue comme un texte à virgules ; authorized_app_get.fields : liste sans explode lue comme un texte à virgules ; authorized_app_list.exclude_fields : liste sans explode lue comme un texte à virgules ; authorized_app_list.fields : liste sans explode lue comme un texte à virgules ; automation_get.exclude_fields : liste sans explode lue comme un texte à virgules ; automation_get.fields : liste sans explode lue comme un texte à virgules ; automation_list.exclude_fields : liste sans explode lue comme un texte à virgules ; automation_list.fields : liste sans explode lue comme un texte à virgules ; campaign_content_get.exclude_fields : liste sans explode lue comme un texte à virgules ; campaign_content_get.fields : liste sans explode lue comme un texte à virgules ; campaign_content_set.html : longueur admise 1000000 (réglages [inputs.text_lengths]) ; campaign_content_set.plain_text : longueur admise 200000 (réglages [inputs.text_lengths]) ; campaign_content_set.variate_contents[].html : longueur admise 1000000 (réglages [inputs.text_lengths]) ; campaign_content_set.variate_contents[].plain_text : longueur admise 200000 (réglages [inputs.text_lengths]) ; campaign_feedback_get.exclude_fields : liste sans explode lue comme un texte à virgules ; campaign_feedback_get.fields : liste sans explode lue comme un texte à virgules ; campaign_feedback_list.exclude_fields : liste sans explode lue comme un texte à virgules ; campaign_feedback_list.fields : liste sans explode lue comme un texte à virgules ; campaign_folder_get.exclude_fields : liste sans explode lue comme un texte à virgules ; campaign_folder_get.fields : liste sans explode lue comme un texte à virgules ; campaign_folder_list.exclude_fields : liste sans explode lue comme un texte à virgules ; campaign_folder_list.fields : liste sans explode lue comme un texte à virgules ; campaign_get.exclude_fields : liste sans explode lue comme un texte à virgules ; campaign_get.fields : liste sans explode lue comme un texte à virgules ; campaign_list.exclude_fields : liste sans explode lue comme un texte à virgules ; campaign_list.fields : liste sans explode lue comme un texte à virgules ; campaign_report_get.exclude_fields : liste sans explode lue comme un texte à virgules ; campaign_report_get.fields : liste sans explode lue comme un texte à virgules ; campaign_report_list.exclude_fields : liste sans explode lue comme un texte à virgules ; campaign_report_list.fields : liste sans explode lue comme un texte à virgules ; campaign_search.exclude_fields : liste sans explode lue comme un texte à virgules ; campaign_search.fields : liste sans explode lue comme un texte à virgules ; campaign_send_checklist_get.exclude_fields : liste sans explode lue comme un texte à virgules ; campaign_send_checklist_get.fields : liste sans explode lue comme un texte à virgules ; cart_add.currency_code : règle currency_code déduite du nom ; cart_add.customer.address.country_code : règle country_code_iso2 déduite du nom ; cart_get.exclude_fields : liste sans explode lue comme un texte à virgules ; cart_get.fields : liste sans explode lue comme un texte à virgules ; cart_line_get.exclude_fields : liste sans explode lue comme un texte à virgules ; cart_line_get.fields : liste sans explode lue comme un texte à virgules ; cart_line_list.exclude_fields : liste sans explode lue comme un texte à virgules ; cart_line_list.fields : liste sans explode lue comme un texte à virgules ; cart_list.exclude_fields : liste sans explode lue comme un texte à virgules ; cart_list.fields : liste sans explode lue comme un texte à virgules ; cart_update.currency_code : règle currency_code déduite du nom ; cart_update.customer.address.country_code : règle country_code_iso2 déduite du nom ; connected_site_get.exclude_fields : liste sans explode lue comme un texte à virgules ; connected_site_get.fields : liste sans explode lue comme un texte à virgules ; connected_site_list.exclude_fields : liste sans explode lue comme un texte à virgules ; connected_site_list.fields : liste sans explode lue comme un texte à virgules ; customer_add.address.country_code : règle country_code_iso2 déduite du nom ; customer_add.sms_phone_number : règle phone déduite du nom ; customer_get.exclude_fields : liste sans explode lue comme un texte à virgules ; customer_get.fields : liste sans explode lue comme un texte à virgules ; customer_list.exclude_fields : liste sans explode lue comme un texte à virgules ; customer_list.fields : liste sans explode lue comme un texte à virgules ; customer_update.address.country_code : règle country_code_iso2 déduite du nom ; customer_upsert.address.country_code : règle country_code_iso2 déduite du nom ; customer_upsert.sms_phone_number : règle phone déduite du nom ; facebook_ad_get.exclude_fields : liste sans explode lue comme un texte à virgules ; facebook_ad_get.fields : liste sans explode lue comme un texte à virgules ; facebook_ad_list.exclude_fields : liste sans explode lue comme un texte à virgules ; facebook_ad_list.fields : liste sans explode lue comme un texte à virgules ; facebook_ad_product_activity_list.exclude_fields : liste sans explode lue comme un texte à virgules ; facebook_ad_product_activity_list.fields : liste sans explode lue comme un texte à virgules ; facebook_ad_report_get.exclude_fields : liste sans explode lue comme un texte à virgules ; facebook_ad_report_get.fields : liste sans explode lue comme un texte à virgules ; facebook_ad_report_list.exclude_fields : liste sans explode lue comme un texte à virgules ; facebook_ad_report_list.fields : liste sans explode lue comme un texte à virgules ; file_add.file_data : contenu de fichier en Base64, 4000000 caractères au plus (réglages [inputs] base64_content) ; file_folder_file_list.exclude_fields : liste sans explode lue comme un texte à virgules ; file_folder_file_list.fields : liste sans explode lue comme un texte à virgules ; file_folder_get.exclude_fields : liste sans explode lue comme un texte à virgules ; file_folder_get.fields : liste sans explode lue comme un texte à virgules ; file_folder_list.exclude_fields : liste sans explode lue comme un texte à virgules ; file_folder_list.fields : liste sans explode lue comme un texte à virgules ; file_get.exclude_fields : liste sans explode lue comme un texte à virgules ; file_get.fields : liste sans explode lue comme un texte à virgules ; file_list.exclude_fields : liste sans explode lue comme un texte à virgules ; file_list.fields : liste sans explode lue comme un texte à virgules ; interest_category_get.exclude_fields : liste sans explode lue comme un texte à virgules ; interest_category_get.fields : liste sans explode lue comme un texte à virgules ; interest_category_list.exclude_fields : liste sans explode lue comme un texte à virgules ; interest_category_list.fields : liste sans explode lue comme un texte à virgules ; interest_get.exclude_fields : liste sans explode lue comme un texte à virgules ; interest_get.fields : liste sans explode lue comme un texte à virgules ; interest_list.exclude_fields : liste sans explode lue comme un texte à virgules ; interest_list.fields : liste sans explode lue comme un texte à virgules ; landing_page_content_get.exclude_fields : liste sans explode lue comme un texte à virgules ; landing_page_content_get.fields : liste sans explode lue comme un texte à virgules ; landing_page_get.exclude_fields : liste sans explode lue comme un texte à virgules ; landing_page_get.fields : liste sans explode lue comme un texte à virgules ; landing_page_list.exclude_fields : liste sans explode lue comme un texte à virgules ; landing_page_list.fields : liste sans explode lue comme un texte à virgules ; landing_page_report_get.exclude_fields : liste sans explode lue comme un texte à virgules ; landing_page_report_get.fields : liste sans explode lue comme un texte à virgules ; landing_page_report_list.exclude_fields : liste sans explode lue comme un texte à virgules ; landing_page_report_list.fields : liste sans explode lue comme un texte à virgules ; list_abuse_report_get.exclude_fields : liste sans explode lue comme un texte à virgules ; list_abuse_report_get.fields : liste sans explode lue comme un texte à virgules ; list_abuse_report_list.exclude_fields : liste sans explode lue comme un texte à virgules ; list_abuse_report_list.fields : liste sans explode lue comme un texte à virgules ; list_activity_get.exclude_fields : liste sans explode lue comme un texte à virgules ; list_activity_get.fields : liste sans explode lue comme un texte à virgules ; list_client_list.exclude_fields : liste sans explode lue comme un texte à virgules ; list_client_list.fields : liste sans explode lue comme un texte à virgules ; list_create.contact.country : règle country_code_iso2 déduite du nom ; list_get.exclude_fields : liste sans explode lue comme un texte à virgules ; list_get.fields : liste sans explode lue comme un texte à virgules ; list_growth_history_get.exclude_fields : liste sans explode lue comme un texte à virgules ; list_growth_history_get.fields : liste sans explode lue comme un texte à virgules ; list_growth_history_list.exclude_fields : liste sans explode lue comme un texte à virgules ; list_growth_history_list.fields : liste sans explode lue comme un texte à virgules ; list_list.exclude_fields : liste sans explode lue comme un texte à virgules ; list_list.fields : liste sans explode lue comme un texte à virgules ; list_location_list.exclude_fields : liste sans explode lue comme un texte à virgules ; list_location_list.fields : liste sans explode lue comme un texte à virgules ; list_member_get.exclude_fields : liste sans explode lue comme un texte à virgules ; list_member_get.fields : liste sans explode lue comme un texte à virgules ; list_member_list.exclude_fields : liste sans explode lue comme un texte à virgules ; list_member_list.fields : liste sans explode lue comme un texte à virgules ; list_segment_get.exclude_fields : liste sans explode lue comme un texte à virgules ; list_segment_get.fields : liste sans explode lue comme un texte à virgules ; list_segment_list.exclude_fields : liste sans explode lue comme un texte à virgules ; list_segment_list.fields : liste sans explode lue comme un texte à virgules ; list_segment_member_list.exclude_fields : liste sans explode lue comme un texte à virgules ; list_segment_member_list.fields : liste sans explode lue comme un texte à virgules ; list_update.contact.country : règle country_code_iso2 déduite du nom ; member_activity_feed_get.activity_filters : liste sans explode lue comme un texte à virgules ; member_activity_feed_get.exclude_fields : liste sans explode lue comme un texte à virgules ; member_activity_feed_get.fields : liste sans explode lue comme un texte à virgules ; member_activity_get.action : liste sans explode lue comme un texte à virgules ; member_activity_get.exclude_fields : liste sans explode lue comme un texte à virgules ; member_activity_get.fields : liste sans explode lue comme un texte à virgules ; member_event_list.exclude_fields : liste sans explode lue comme un texte à virgules ; member_event_list.fields : liste sans explode lue comme un texte à virgules ; member_goal_list.exclude_fields : liste sans explode lue comme un texte à virgules ; member_goal_list.fields : liste sans explode lue comme un texte à virgules ; member_note_get.exclude_fields : liste sans explode lue comme un texte à virgules ; member_note_get.fields : liste sans explode lue comme un texte à virgules ; member_note_list.exclude_fields : liste sans explode lue comme un texte à virgules ; member_note_list.fields : liste sans explode lue comme un texte à virgules ; member_search.exclude_fields : liste sans explode lue comme un texte à virgules ; member_search.fields : liste sans explode lue comme un texte à virgules ; member_tag_list.exclude_fields : liste sans explode lue comme un texte à virgules ; member_tag_list.fields : liste sans explode lue comme un texte à virgules ; merge_field_get.exclude_fields : liste sans explode lue comme un texte à virgules ; merge_field_get.fields : liste sans explode lue comme un texte à virgules ; merge_field_list.exclude_fields : liste sans explode lue comme un texte à virgules ; merge_field_list.fields : liste sans explode lue comme un texte à virgules ; order_add.billing_address.country_code : règle country_code_iso2 déduite du nom ; order_add.currency_code : règle currency_code déduite du nom ; order_add.customer.address.country_code : règle country_code_iso2 déduite du nom ; order_add.lines[].product.images[] : objet de plus de 4 niveaux, taille sérialisée bornée ; order_add.lines[].product.variants[] : objet de plus de 4 niveaux, taille sérialisée bornée ; order_add.shipping_address.country_code : règle country_code_iso2 déduite du nom ; order_get.exclude_fields : liste sans explode lue comme un texte à virgules ; order_get.fields : liste sans explode lue comme un texte à virgules ; order_line_add.product.images[].variant_ids[] : plusieurs types déclarés, types admis contrôlés (forme non contrôlée) ; order_line_get.exclude_fields : liste sans explode lue comme un texte à virgules ; order_line_get.fields : liste sans explode lue comme un texte à virgules ; order_line_list.exclude_fields : liste sans explode lue comme un texte à virgules ; order_line_list.fields : liste sans explode lue comme un texte à virgules ; order_list.exclude_fields : liste sans explode lue comme un texte à virgules ; order_list.fields : liste sans explode lue comme un texte à virgules ; order_update.billing_address.country_code : règle country_code_iso2 déduite du nom ; order_update.currency_code : règle currency_code déduite du nom ; order_update.customer.address.country_code : règle country_code_iso2 déduite du nom ; order_update.shipping_address.country_code : règle country_code_iso2 déduite du nom ; order_upsert.billing_address.country_code : règle country_code_iso2 déduite du nom ; order_upsert.currency_code : règle currency_code déduite du nom ; order_upsert.customer.address.country_code : règle country_code_iso2 déduite du nom ; order_upsert.lines[].product.images[] : objet de plus de 4 niveaux, taille sérialisée bornée ; order_upsert.lines[].product.variants[] : objet de plus de 4 niveaux, taille sérialisée bornée ; order_upsert.shipping_address.country_code : règle country_code_iso2 déduite du nom ; product_add.images[].variant_ids[] : plusieurs types déclarés, types admis contrôlés (forme non contrôlée) ; product_get.exclude_fields : liste sans explode lue comme un texte à virgules ; product_get.fields : liste sans explode lue comme un texte à virgules ; product_image_add.variant_ids[] : plusieurs types déclarés, types admis contrôlés (forme non contrôlée) ; product_image_get.exclude_fields : liste sans explode lue comme un texte à virgules ; product_image_get.fields : liste sans explode lue comme un texte à virgules ; product_image_list.exclude_fields : liste sans explode lue comme un texte à virgules ; product_image_list.fields : liste sans explode lue comme un texte à virgules ; product_image_update.variant_ids[] : plusieurs types déclarés, types admis contrôlés (forme non contrôlée) ; product_list.exclude_fields : liste sans explode lue comme un texte à virgules ; product_list.fields : liste sans explode lue comme un texte à virgules ; product_update.images[].variant_ids[] : plusieurs types déclarés, types admis contrôlés (forme non contrôlée) ; product_upsert.images[].variant_ids[] : plusieurs types déclarés, types admis contrôlés (forme non contrôlée) ; product_variant_get.exclude_fields : liste sans explode lue comme un texte à virgules ; product_variant_get.fields : liste sans explode lue comme un texte à virgules ; product_variant_list.exclude_fields : liste sans explode lue comme un texte à virgules ; product_variant_list.fields : liste sans explode lue comme un texte à virgules ; promo_code_get.exclude_fields : liste sans explode lue comme un texte à virgules ; promo_code_get.fields : liste sans explode lue comme un texte à virgules ; promo_code_list.exclude_fields : liste sans explode lue comme un texte à virgules ; promo_code_list.fields : liste sans explode lue comme un texte à virgules ; promo_rule_get.exclude_fields : liste sans explode lue comme un texte à virgules ; promo_rule_get.fields : liste sans explode lue comme un texte à virgules ; promo_rule_list.exclude_fields : liste sans explode lue comme un texte à virgules ; promo_rule_list.fields : liste sans explode lue comme un texte à virgules ; report_abuse_get.exclude_fields : liste sans explode lue comme un texte à virgules ; report_abuse_get.fields : liste sans explode lue comme un texte à virgules ; report_abuse_list.exclude_fields : liste sans explode lue comme un texte à virgules ; report_abuse_list.fields : liste sans explode lue comme un texte à virgules ; report_advice_list.exclude_fields : liste sans explode lue comme un texte à virgules ; report_advice_list.fields : liste sans explode lue comme un texte à virgules ; report_domain_list.exclude_fields : liste sans explode lue comme un texte à virgules ; report_domain_list.fields : liste sans explode lue comme un texte à virgules ; report_eepurl_get.exclude_fields : liste sans explode lue comme un texte à virgules ; report_eepurl_get.fields : liste sans explode lue comme un texte à virgules ; report_email_activity_get.exclude_fields : liste sans explode lue comme un texte à virgules ; report_email_activity_get.fields : liste sans explode lue comme un texte à virgules ; report_email_activity_list.exclude_fields : liste sans explode lue comme un texte à virgules ; report_email_activity_list.fields : liste sans explode lue comme un texte à virgules ; report_link_get.exclude_fields : liste sans explode lue comme un texte à virgules ; report_link_get.fields : liste sans explode lue comme un texte à virgules ; report_link_list.exclude_fields : liste sans explode lue comme un texte à virgules ; report_link_list.fields : liste sans explode lue comme un texte à virgules ; report_link_member_get.exclude_fields : liste sans explode lue comme un texte à virgules ; report_link_member_get.fields : liste sans explode lue comme un texte à virgules ; report_link_member_list.exclude_fields : liste sans explode lue comme un texte à virgules ; report_link_member_list.fields : liste sans explode lue comme un texte à virgules ; report_location_list.exclude_fields : liste sans explode lue comme un texte à virgules ; report_location_list.fields : liste sans explode lue comme un texte à virgules ; report_open_get.exclude_fields : liste sans explode lue comme un texte à virgules ; report_open_get.fields : liste sans explode lue comme un texte à virgules ; report_open_list.exclude_fields : liste sans explode lue comme un texte à virgules ; report_open_list.fields : liste sans explode lue comme un texte à virgules ; report_product_activity_list.exclude_fields : liste sans explode lue comme un texte à virgules ; report_product_activity_list.fields : liste sans explode lue comme un texte à virgules ; report_recipient_get.exclude_fields : liste sans explode lue comme un texte à virgules ; report_recipient_get.fields : liste sans explode lue comme un texte à virgules ; report_recipient_list.exclude_fields : liste sans explode lue comme un texte à virgules ; report_recipient_list.fields : liste sans explode lue comme un texte à virgules ; report_unsubscribe_get.exclude_fields : liste sans explode lue comme un texte à virgules ; report_unsubscribe_get.fields : liste sans explode lue comme un texte à virgules ; report_unsubscribe_list.exclude_fields : liste sans explode lue comme un texte à virgules ; report_unsubscribe_list.fields : liste sans explode lue comme un texte à virgules ; segment_create.definition.contacts.email.marketing[] : objet de plus de 4 niveaux, taille sérialisée bornée ; segment_create.definition.contacts.email.transactional[] : objet de plus de 4 niveaux, taille sérialisée bornée ; segment_create.definition.contacts.sms.marketing[] : objet de plus de 4 niveaux, taille sérialisée bornée ; segment_create.definition.contacts.sms.transactional[] : objet de plus de 4 niveaux, taille sérialisée bornée ; segment_create.definition.contacts.whatsapp.marketing[] : objet de plus de 4 niveaux, taille sérialisée bornée ; segment_create.definition.contacts.whatsapp.transactional[] : objet de plus de 4 niveaux, taille sérialisée bornée ; segment_create.definition.location.country_code : règle country_code_iso2 déduite du nom ; segment_get.exclude_fields : liste sans explode lue comme un texte à virgules ; segment_get.fields : liste sans explode lue comme un texte à virgules ; segment_list.exclude_fields : liste sans explode lue comme un texte à virgules ; segment_list.fields : liste sans explode lue comme un texte à virgules ; segment_snapshot_member_list.exclude_fields : liste sans explode lue comme un texte à virgules ; segment_snapshot_member_list.fields : liste sans explode lue comme un texte à virgules ; segment_update.definition.contacts.email.marketing[] : objet de plus de 4 niveaux, taille sérialisée bornée ; segment_update.definition.contacts.email.transactional[] : objet de plus de 4 niveaux, taille sérialisée bornée ; segment_update.definition.contacts.sms.marketing[] : objet de plus de 4 niveaux, taille sérialisée bornée ; segment_update.definition.contacts.sms.transactional[] : objet de plus de 4 niveaux, taille sérialisée bornée ; segment_update.definition.contacts.whatsapp.marketing[] : objet de plus de 4 niveaux, taille sérialisée bornée ; segment_update.definition.contacts.whatsapp.transactional[] : objet de plus de 4 niveaux, taille sérialisée bornée ; segment_update.definition.location.country_code : règle country_code_iso2 déduite du nom ; sms_campaign_content_get.exclude_fields : liste sans explode lue comme un texte à virgules ; sms_campaign_content_get.fields : liste sans explode lue comme un texte à virgules ; sms_campaign_get.exclude_fields : liste sans explode lue comme un texte à virgules ; sms_campaign_get.fields : liste sans explode lue comme un texte à virgules ; sms_campaign_list.exclude_fields : liste sans explode lue comme un texte à virgules ; sms_campaign_list.fields : liste sans explode lue comme un texte à virgules ; store_add.address.country_code : règle country_code_iso2 déduite du nom ; store_add.currency_code : règle currency_code déduite du nom ; store_get.exclude_fields : liste sans explode lue comme un texte à virgules ; store_get.fields : liste sans explode lue comme un texte à virgules ; store_list.exclude_fields : liste sans explode lue comme un texte à virgules ; store_list.fields : liste sans explode lue comme un texte à virgules ; store_update.address.country_code : règle country_code_iso2 déduite du nom ; store_update.currency_code : règle currency_code déduite du nom ; sub_report_list.exclude_fields : liste sans explode lue comme un texte à virgules ; sub_report_list.fields : liste sans explode lue comme un texte à virgules ; survey_answer_list.exclude_fields : liste sans explode lue comme un texte à virgules ; survey_answer_list.fields : liste sans explode lue comme un texte à virgules ; survey_create.sections[].question.options[] : objet de plus de 4 niveaux, taille sérialisée bornée ; survey_question_report_get.exclude_fields : liste sans explode lue comme un texte à virgules ; survey_question_report_get.fields : liste sans explode lue comme un texte à virgules ; survey_question_report_list.exclude_fields : liste sans explode lue comme un texte à virgules ; survey_question_report_list.fields : liste sans explode lue comme un texte à virgules ; survey_report_get.exclude_fields : liste sans explode lue comme un texte à virgules ; survey_report_get.fields : liste sans explode lue comme un texte à virgules ; survey_report_list.exclude_fields : liste sans explode lue comme un texte à virgules ; survey_report_list.fields : liste sans explode lue comme un texte à virgules ; survey_response_list.exclude_fields : liste sans explode lue comme un texte à virgules ; survey_response_list.fields : liste sans explode lue comme un texte à virgules ; survey_update.sections[].question.options[] : objet de plus de 4 niveaux, taille sérialisée bornée ; template_create.html : longueur admise 1000000 (réglages [inputs.text_lengths]) ; template_default_content_get.exclude_fields : liste sans explode lue comme un texte à virgules ; template_default_content_get.fields : liste sans explode lue comme un texte à virgules ; template_folder_get.exclude_fields : liste sans explode lue comme un texte à virgules ; template_folder_get.fields : liste sans explode lue comme un texte à virgules ; template_folder_list.exclude_fields : liste sans explode lue comme un texte à virgules ; template_folder_list.fields : liste sans explode lue comme un texte à virgules ; template_get.exclude_fields : liste sans explode lue comme un texte à virgules ; template_get.fields : liste sans explode lue comme un texte à virgules ; template_list.exclude_fields : liste sans explode lue comme un texte à virgules ; template_list.fields : liste sans explode lue comme un texte à virgules ; template_update.html : longueur admise 1000000 (réglages [inputs.text_lengths])
- [x] `license` : licence de la spécification : licence propriétaire de Mailchimp (Client Library License Agreement) : non recopiée, adresse et empreinte notées
- [x] `output` : 7 succès dont la description ne dit pas le contenu, rendus tels quels sauf une page HTML (output.format any) : survey_create, survey_get, survey_list, survey_publish, survey_replicate, survey_unpublish, survey_update ; campaign_send_checklist_get : réponse entière (is_ready à côté de items) ; landing_page_content_get : réponse entière (html, json à côté de _links) ; member_search : réponse entière (exact_matches, full_search à côté de _links) ; template_default_content_get : réponse entière (sections à côté de _links)
- [x] `pagination` : campaign_search : liste sans pagination reconnue (none) ; list_tag_search : liste sans pagination reconnue (none) ; sending_domain_list : liste sans pagination reconnue (none)
- [x] `polling` : déclencheurs polling proposés (opération de liste à réponse propre { items, cursor }, CONNECTORS.md §15) : audience_contact_list (created_since, updated_since); report_email_activity_list (since); report_open_list (since)
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 10} (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs secrets retirés des réponses (output.redact) : checkout_url (4), order_url (6), share_password (3), share_url (7), unique_email_id (8), url (2)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : audience_contact_delete, audience_contact_forget, automation_email_delete, automation_email_start, automation_start, campaign_delete, campaign_feedback_delete, campaign_folder_delete, campaign_resume, campaign_schedule, campaign_send, cart_delete, cart_line_delete, connected_site_delete, customer_delete, customer_journey_step_trigger, file_delete, file_folder_delete, interest_category_delete, interest_delete, landing_page_delete, list_delete, list_member_archive, list_member_delete_permanent, list_segment_delete, list_segment_member_delete, list_webhook_delete, member_note_delete, merge_field_delete, order_delete, order_line_delete, product_delete, product_image_delete, product_variant_delete, promo_code_delete, promo_rule_delete, segment_delete, sending_domain_delete, sms_campaign_delete, sms_campaign_schedule, sms_campaign_send, store_delete, survey_delete, survey_email_create, template_delete, template_folder_delete
