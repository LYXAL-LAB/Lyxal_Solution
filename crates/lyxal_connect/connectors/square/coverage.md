# Couverture du connecteur `square`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Square, version `2.0` (OpenAPI 3.0.0)
* Empreinte de la spécification : `sha256:4b0ed98b941e571518eace10fe8045bf0dd2f54e1ba63c67bff6bbc5d2dc1690`
* Source : https://raw.githubusercontent.com/square/connect-api-specification/master/api.json (description OpenAPI « Square » 2.0, version d'API 2026-12-16, lue en décembre 2026 ; recopiée compressée, jetons et secrets d'exemple remplacés)
* Licence de la spécification : Apache License 2.0 (info.license de la description), recopiée avec le texte de la licence dans crates/lyxal_connect/specs/square/LICENSE
* Version du connecteur : `0.1.0`
* Opérations : 293 générées, 39 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `bookings` | `availability_search` | `POST /v2/bookings/availability/search` | read | — | json_pointer |
| `bookings` | `booking_bulk_get` | `POST /v2/bookings/bulk-retrieve` | read | — | json_pointer |
| `bookings` | `booking_cancel` | `POST /v2/bookings/{booking_id}/cancel` | write | — | json_pointer |
| `bookings` | `booking_create` | `POST /v2/bookings` | write | — | json_pointer |
| `bookings` | `booking_custom_attribute_bulk_delete` | `POST /v2/bookings/custom-attributes/bulk-delete` | write | — | json_pointer |
| `bookings` | `booking_custom_attribute_bulk_upsert` | `POST /v2/bookings/custom-attributes/bulk-upsert` | write | — | json_pointer |
| `bookings` | `booking_custom_attribute_definition_create` | `POST /v2/bookings/custom-attribute-definitions` | write | — | json_pointer |
| `bookings` | `booking_custom_attribute_definition_delete` | `DELETE /v2/bookings/custom-attribute-definitions/{key}` | write | — | json_pointer |
| `bookings` | `booking_custom_attribute_definition_get` | `GET /v2/bookings/custom-attribute-definitions/{key}` | read | — | json_pointer |
| `bookings` | `booking_custom_attribute_definition_list` | `GET /v2/bookings/custom-attribute-definitions` | read | cursor_param | json_pointer |
| `bookings` | `booking_custom_attribute_definition_update` | `PUT /v2/bookings/custom-attribute-definitions/{key}` | write | — | json_pointer |
| `bookings` | `booking_custom_attribute_delete` | `DELETE /v2/bookings/{booking_id}/custom-attributes/{key}` | write | — | json_pointer |
| `bookings` | `booking_custom_attribute_get` | `GET /v2/bookings/{booking_id}/custom-attributes/{key}` | read | — | json_pointer |
| `bookings` | `booking_custom_attribute_list` | `GET /v2/bookings/{booking_id}/custom-attributes` | read | cursor_param | json_pointer |
| `bookings` | `booking_custom_attribute_upsert` | `PUT /v2/bookings/{booking_id}/custom-attributes/{key}` | write | — | json_pointer |
| `bookings` | `booking_get` | `GET /v2/bookings/{booking_id}` | read | — | json_pointer |
| `bookings` | `booking_list` | `GET /v2/bookings` | read | cursor_param | json_pointer |
| `bookings` | `booking_update` | `PUT /v2/bookings/{booking_id}` | write | — | json_pointer |
| `bookings` | `business_booking_profile_get` | `GET /v2/bookings/business-booking-profile` | read | — | json_pointer |
| `bookings` | `location_booking_profile_get` | `GET /v2/bookings/location-booking-profiles/{location_id}` | read | — | json_pointer |
| `bookings` | `location_booking_profile_list` | `GET /v2/bookings/location-booking-profiles` | read | cursor_param | json_pointer |
| `bookings` | `team_member_booking_profile_bulk_get` | `POST /v2/bookings/team-member-booking-profiles/bulk-retrieve` | read | — | json_pointer |
| `bookings` | `team_member_booking_profile_get` | `GET /v2/bookings/team-member-booking-profiles/{team_member_id}` | read | — | json_pointer |
| `bookings` | `team_member_booking_profile_list` | `GET /v2/bookings/team-member-booking-profiles` | read | cursor_param | json_pointer |
| `catalog` | `catalog_info_get` | `GET /v2/catalog/info` | read | — | json_pointer |
| `catalog` | `catalog_item_search` | `POST /v2/catalog/search-catalog-items` | read | body_cursor | json_pointer |
| `catalog` | `catalog_object_batch_delete` | `POST /v2/catalog/batch-delete` | write | — | json_pointer |
| `catalog` | `catalog_object_batch_get` | `POST /v2/catalog/batch-retrieve` | read | — | json_pointer |
| `catalog` | `catalog_object_batch_upsert` | `POST /v2/catalog/batch-upsert` | write | — | json_pointer |
| `catalog` | `catalog_object_delete` | `DELETE /v2/catalog/object/{object_id}` | write | — | json_pointer |
| `catalog` | `catalog_object_get` | `GET /v2/catalog/object/{object_id}` | read | — | json_pointer |
| `catalog` | `catalog_object_list` | `GET /v2/catalog/list` | read | cursor_param | json_pointer |
| `catalog` | `catalog_object_search` | `POST /v2/catalog/search` | read | body_cursor | json_pointer |
| `catalog` | `catalog_object_upsert` | `POST /v2/catalog/object` | write | — | json_pointer |
| `catalog` | `item_modifier_list_update` | `POST /v2/catalog/update-item-modifier-lists` | write | — | json_pointer |
| `catalog` | `item_tax_update` | `POST /v2/catalog/update-item-taxes` | write | — | json_pointer |
| `checkout` | `checkout_location_settings_get` | `GET /v2/online-checkout/location-settings/{location_id}` | read | — | json_pointer |
| `checkout` | `checkout_location_settings_update` | `PUT /v2/online-checkout/location-settings/{location_id}` | write | — | json_pointer |
| `checkout` | `checkout_merchant_settings_get` | `GET /v2/online-checkout/merchant-settings` | read | — | json_pointer |
| `checkout` | `checkout_merchant_settings_update` | `PUT /v2/online-checkout/merchant-settings` | write | — | json_pointer |
| `checkout` | `payment_link_create` | `POST /v2/online-checkout/payment-links` | write | — | json_pointer |
| `checkout` | `payment_link_delete` | `DELETE /v2/online-checkout/payment-links/{id}` | write | — | json_pointer |
| `checkout` | `payment_link_get` | `GET /v2/online-checkout/payment-links/{id}` | read | — | json_pointer |
| `checkout` | `payment_link_list` | `GET /v2/online-checkout/payment-links` | read | cursor_param | json_pointer |
| `checkout` | `payment_link_update` | `PUT /v2/online-checkout/payment-links/{id}` | write | — | json_pointer |
| `customers` | `customer_bulk_create` | `POST /v2/customers/bulk-create` | write | — | json_pointer |
| `customers` | `customer_bulk_delete` | `POST /v2/customers/bulk-delete` | write | — | json_pointer |
| `customers` | `customer_bulk_get` | `POST /v2/customers/bulk-retrieve` | read | — | json_pointer |
| `customers` | `customer_bulk_update` | `POST /v2/customers/bulk-update` | write | — | json_pointer |
| `customers` | `customer_create` | `POST /v2/customers` | write | — | json_pointer |
| `customers` | `customer_custom_attribute_bulk_upsert` | `POST /v2/customers/custom-attributes/bulk-upsert` | write | — | json_pointer |
| `customers` | `customer_custom_attribute_definition_create` | `POST /v2/customers/custom-attribute-definitions` | write | — | json_pointer |
| `customers` | `customer_custom_attribute_definition_delete` | `DELETE /v2/customers/custom-attribute-definitions/{key}` | write | — | json_pointer |
| `customers` | `customer_custom_attribute_definition_get` | `GET /v2/customers/custom-attribute-definitions/{key}` | read | — | json_pointer |
| `customers` | `customer_custom_attribute_definition_list` | `GET /v2/customers/custom-attribute-definitions` | read | cursor_param | json_pointer |
| `customers` | `customer_custom_attribute_definition_update` | `PUT /v2/customers/custom-attribute-definitions/{key}` | write | — | json_pointer |
| `customers` | `customer_custom_attribute_delete` | `DELETE /v2/customers/{customer_id}/custom-attributes/{key}` | write | — | json_pointer |
| `customers` | `customer_custom_attribute_get` | `GET /v2/customers/{customer_id}/custom-attributes/{key}` | read | — | json_pointer |
| `customers` | `customer_custom_attribute_list` | `GET /v2/customers/{customer_id}/custom-attributes` | read | cursor_param | json_pointer |
| `customers` | `customer_custom_attribute_upsert` | `POST /v2/customers/{customer_id}/custom-attributes/{key}` | write | — | json_pointer |
| `customers` | `customer_delete` | `DELETE /v2/customers/{customer_id}` | write | — | json_pointer |
| `customers` | `customer_get` | `GET /v2/customers/{customer_id}` | read | — | json_pointer |
| `customers` | `customer_group_add` | `PUT /v2/customers/{customer_id}/groups/{group_id}` | write | — | json_pointer |
| `customers` | `customer_group_create` | `POST /v2/customers/groups` | write | — | json_pointer |
| `customers` | `customer_group_delete` | `DELETE /v2/customers/groups/{group_id}` | write | — | json_pointer |
| `customers` | `customer_group_get` | `GET /v2/customers/groups/{group_id}` | read | — | json_pointer |
| `customers` | `customer_group_list` | `GET /v2/customers/groups` | read | cursor_param | json_pointer |
| `customers` | `customer_group_remove` | `DELETE /v2/customers/{customer_id}/groups/{group_id}` | write | — | json_pointer |
| `customers` | `customer_group_update` | `PUT /v2/customers/groups/{group_id}` | write | — | json_pointer |
| `customers` | `customer_list` | `GET /v2/customers` | read | cursor_param | json_pointer |
| `customers` | `customer_search` | `POST /v2/customers/search` | read | body_cursor | json_pointer |
| `customers` | `customer_segment_get` | `GET /v2/customers/segments/{segment_id}` | read | — | json_pointer |
| `customers` | `customer_segment_list` | `GET /v2/customers/segments` | read | cursor_param | json_pointer |
| `customers` | `customer_update` | `PUT /v2/customers/{customer_id}` | write | — | json_pointer |
| `events` | `event_disable` | `PUT /v2/events/disable` | write | — | json_pointer |
| `events` | `event_enable` | `PUT /v2/events/enable` | write | — | json_pointer |
| `events` | `event_search` | `POST /v2/events` | read | body_cursor | json_pointer |
| `events` | `event_type_list` | `GET /v2/events/types` | read | — | json_pointer |
| `events` | `webhook_event_type_list` | `GET /v2/webhooks/event-types` | read | — | json_pointer |
| `events` | `webhook_subscription_delete` | `DELETE /v2/webhooks/subscriptions/{subscription_id}` | write | — | json_pointer |
| `events` | `webhook_subscription_get` | `GET /v2/webhooks/subscriptions/{subscription_id}` | read | — | json_pointer |
| `events` | `webhook_subscription_list` | `GET /v2/webhooks/subscriptions` | read | cursor_param | json_pointer |
| `events` | `webhook_subscription_test` | `POST /v2/webhooks/subscriptions/{subscription_id}/test` | write | — | json_pointer |
| `events` | `webhook_subscription_update` | `PUT /v2/webhooks/subscriptions/{subscription_id}` | write | — | json_pointer |
| `gift_cards` | `gift_card_activity_create` | `POST /v2/gift-cards/activities` | write | — | json_pointer |
| `gift_cards` | `gift_card_activity_list` | `GET /v2/gift-cards/activities` | read | cursor_param | json_pointer |
| `gift_cards` | `gift_card_create` | `POST /v2/gift-cards` | write | — | json_pointer |
| `gift_cards` | `gift_card_customer_link` | `POST /v2/gift-cards/{gift_card_id}/link-customer` | write | — | json_pointer |
| `gift_cards` | `gift_card_customer_unlink` | `POST /v2/gift-cards/{gift_card_id}/unlink-customer` | write | — | json_pointer |
| `gift_cards` | `gift_card_get` | `GET /v2/gift-cards/{id}` | read | — | json_pointer |
| `gift_cards` | `gift_card_list` | `GET /v2/gift-cards` | read | cursor_param | json_pointer |
| `inventory` | `inventory_adjustment_get` | `GET /v2/inventory/adjustments/{adjustment_id}` | read | — | json_pointer |
| `inventory` | `inventory_adjustment_reason_create` | `POST /v2/inventory/adjustment-reasons/create` | write | — | json_pointer |
| `inventory` | `inventory_adjustment_reason_delete` | `POST /v2/inventory/adjustment-reasons/delete` | write | — | json_pointer |
| `inventory` | `inventory_adjustment_reason_get` | `POST /v2/inventory/adjustment-reasons/retrieve` | read | — | json_pointer |
| `inventory` | `inventory_adjustment_reason_list` | `GET /v2/inventory/adjustment-reasons` | read | — | json_pointer |
| `inventory` | `inventory_adjustment_reason_restore` | `POST /v2/inventory/adjustment-reasons/restore` | write | — | json_pointer |
| `inventory` | `inventory_adjustment_reason_update` | `PUT /v2/inventory/adjustment-reasons/update` | write | — | json_pointer |
| `inventory` | `inventory_adjustment_update` | `PUT /v2/inventory/adjustments/update` | write | — | json_pointer |
| `inventory` | `inventory_batch_change` | `POST /v2/inventory/changes/batch-create` | write | — | json_pointer |
| `inventory` | `inventory_change_batch_get` | `POST /v2/inventory/changes/batch-retrieve` | read | body_cursor | json_pointer |
| `inventory` | `inventory_count_batch_get` | `POST /v2/inventory/counts/batch-retrieve` | read | body_cursor | json_pointer |
| `inventory` | `inventory_count_get` | `GET /v2/inventory/{catalog_object_id}` | read | cursor_param | json_pointer |
| `inventory` | `inventory_physical_count_get` | `GET /v2/inventory/physical-counts/{physical_count_id}` | read | — | json_pointer |
| `inventory` | `transfer_order_cancel` | `POST /v2/transfer-orders/{transfer_order_id}/cancel` | write | — | json_pointer |
| `inventory` | `transfer_order_create` | `POST /v2/transfer-orders` | write | — | json_pointer |
| `inventory` | `transfer_order_delete` | `DELETE /v2/transfer-orders/{transfer_order_id}` | write | — | json_pointer |
| `inventory` | `transfer_order_get` | `GET /v2/transfer-orders/{transfer_order_id}` | read | — | json_pointer |
| `inventory` | `transfer_order_receive` | `POST /v2/transfer-orders/{transfer_order_id}/receive` | write | — | json_pointer |
| `inventory` | `transfer_order_search` | `POST /v2/transfer-orders/search` | read | body_cursor | json_pointer |
| `inventory` | `transfer_order_start` | `POST /v2/transfer-orders/{transfer_order_id}/start` | write | — | json_pointer |
| `inventory` | `transfer_order_update` | `PUT /v2/transfer-orders/{transfer_order_id}` | write | — | json_pointer |
| `inventory` | `vendor_bulk_create` | `POST /v2/vendors/bulk-create` | write | — | json_pointer |
| `inventory` | `vendor_bulk_get` | `POST /v2/vendors/bulk-retrieve` | read | — | json_pointer |
| `inventory` | `vendor_bulk_update` | `PUT /v2/vendors/bulk-update` | write | — | json_pointer |
| `inventory` | `vendor_create` | `POST /v2/vendors/create` | write | — | json_pointer |
| `inventory` | `vendor_get` | `GET /v2/vendors/{vendor_id}` | read | — | json_pointer |
| `inventory` | `vendor_search` | `POST /v2/vendors/search` | read | body_cursor | json_pointer |
| `inventory` | `vendor_update` | `PUT /v2/vendors/{vendor_id}` | write | — | json_pointer |
| `invoices` | `invoice_attachment_delete` | `DELETE /v2/invoices/{invoice_id}/attachments/{attachment_id}` | write | — | json_pointer |
| `invoices` | `invoice_cancel` | `POST /v2/invoices/{invoice_id}/cancel` | write | — | json_pointer |
| `invoices` | `invoice_create` | `POST /v2/invoices` | write | — | json_pointer |
| `invoices` | `invoice_delete` | `DELETE /v2/invoices/{invoice_id}` | write | — | json_pointer |
| `invoices` | `invoice_get` | `GET /v2/invoices/{invoice_id}` | read | — | json_pointer |
| `invoices` | `invoice_list` | `GET /v2/invoices` | read | cursor_param | json_pointer |
| `invoices` | `invoice_publish` | `POST /v2/invoices/{invoice_id}/publish` | write | — | json_pointer |
| `invoices` | `invoice_search` | `POST /v2/invoices/search` | read | body_cursor | json_pointer |
| `invoices` | `invoice_update` | `PUT /v2/invoices/{invoice_id}` | write | — | json_pointer |
| `loyalty` | `loyalty_account_create` | `POST /v2/loyalty/accounts` | write | — | json_pointer |
| `loyalty` | `loyalty_account_get` | `GET /v2/loyalty/accounts/{account_id}` | read | — | json_pointer |
| `loyalty` | `loyalty_account_search` | `POST /v2/loyalty/accounts/search` | read | body_cursor | json_pointer |
| `loyalty` | `loyalty_event_search` | `POST /v2/loyalty/events/search` | read | body_cursor | json_pointer |
| `loyalty` | `loyalty_point_accumulate` | `POST /v2/loyalty/accounts/{account_id}/accumulate` | write | — | json_pointer |
| `loyalty` | `loyalty_point_adjust` | `POST /v2/loyalty/accounts/{account_id}/adjust` | write | — | json_pointer |
| `loyalty` | `loyalty_point_calculate` | `POST /v2/loyalty/programs/{program_id}/calculate` | read | — | json_pointer |
| `loyalty` | `loyalty_program_get` | `GET /v2/loyalty/programs/{program_id}` | read | — | json_pointer |
| `loyalty` | `loyalty_promotion_cancel` | `POST /v2/loyalty/programs/{program_id}/promotions/{promotion_id}/cancel` | write | — | json_pointer |
| `loyalty` | `loyalty_promotion_create` | `POST /v2/loyalty/programs/{program_id}/promotions` | write | — | json_pointer |
| `loyalty` | `loyalty_promotion_get` | `GET /v2/loyalty/programs/{program_id}/promotions/{promotion_id}` | read | — | json_pointer |
| `loyalty` | `loyalty_promotion_list` | `GET /v2/loyalty/programs/{program_id}/promotions` | read | cursor_param | json_pointer |
| `loyalty` | `loyalty_reward_create` | `POST /v2/loyalty/rewards` | write | — | json_pointer |
| `loyalty` | `loyalty_reward_delete` | `DELETE /v2/loyalty/rewards/{reward_id}` | write | — | json_pointer |
| `loyalty` | `loyalty_reward_get` | `GET /v2/loyalty/rewards/{reward_id}` | read | — | json_pointer |
| `loyalty` | `loyalty_reward_redeem` | `POST /v2/loyalty/rewards/{reward_id}/redeem` | write | — | json_pointer |
| `loyalty` | `loyalty_reward_search` | `POST /v2/loyalty/rewards/search` | read | body_cursor | json_pointer |
| `merchant` | `channel_bulk_get` | `POST /v2/channels/bulk-retrieve` | read | — | json_pointer |
| `merchant` | `channel_get` | `GET /v2/channels/{channel_id}` | read | — | json_pointer |
| `merchant` | `channel_list` | `GET /v2/channels` | read | cursor_param | json_pointer |
| `merchant` | `location_create` | `POST /v2/locations` | write | — | json_pointer |
| `merchant` | `location_custom_attribute_bulk_delete` | `POST /v2/locations/custom-attributes/bulk-delete` | write | — | json_pointer |
| `merchant` | `location_custom_attribute_bulk_upsert` | `POST /v2/locations/custom-attributes/bulk-upsert` | write | — | json_pointer |
| `merchant` | `location_custom_attribute_definition_create` | `POST /v2/locations/custom-attribute-definitions` | write | — | json_pointer |
| `merchant` | `location_custom_attribute_definition_delete` | `DELETE /v2/locations/custom-attribute-definitions/{key}` | write | — | json_pointer |
| `merchant` | `location_custom_attribute_definition_get` | `GET /v2/locations/custom-attribute-definitions/{key}` | read | — | json_pointer |
| `merchant` | `location_custom_attribute_definition_list` | `GET /v2/locations/custom-attribute-definitions` | read | cursor_param | json_pointer |
| `merchant` | `location_custom_attribute_definition_update` | `PUT /v2/locations/custom-attribute-definitions/{key}` | write | — | json_pointer |
| `merchant` | `location_custom_attribute_delete` | `DELETE /v2/locations/{location_id}/custom-attributes/{key}` | write | — | json_pointer |
| `merchant` | `location_custom_attribute_get` | `GET /v2/locations/{location_id}/custom-attributes/{key}` | read | — | json_pointer |
| `merchant` | `location_custom_attribute_list` | `GET /v2/locations/{location_id}/custom-attributes` | read | cursor_param | json_pointer |
| `merchant` | `location_custom_attribute_upsert` | `POST /v2/locations/{location_id}/custom-attributes/{key}` | write | — | json_pointer |
| `merchant` | `location_get` | `GET /v2/locations/{location_id}` | read | — | json_pointer |
| `merchant` | `location_list` | `GET /v2/locations` | read | — | json_pointer |
| `merchant` | `location_update` | `PUT /v2/locations/{location_id}` | write | — | json_pointer |
| `merchant` | `merchant_custom_attribute_bulk_delete` | `POST /v2/merchants/custom-attributes/bulk-delete` | write | — | json_pointer |
| `merchant` | `merchant_custom_attribute_bulk_upsert` | `POST /v2/merchants/custom-attributes/bulk-upsert` | write | — | json_pointer |
| `merchant` | `merchant_custom_attribute_definition_create` | `POST /v2/merchants/custom-attribute-definitions` | write | — | json_pointer |
| `merchant` | `merchant_custom_attribute_definition_delete` | `DELETE /v2/merchants/custom-attribute-definitions/{key}` | write | — | json_pointer |
| `merchant` | `merchant_custom_attribute_definition_get` | `GET /v2/merchants/custom-attribute-definitions/{key}` | read | — | json_pointer |
| `merchant` | `merchant_custom_attribute_definition_list` | `GET /v2/merchants/custom-attribute-definitions` | read | cursor_param | json_pointer |
| `merchant` | `merchant_custom_attribute_definition_update` | `PUT /v2/merchants/custom-attribute-definitions/{key}` | write | — | json_pointer |
| `merchant` | `merchant_custom_attribute_delete` | `DELETE /v2/merchants/{merchant_id}/custom-attributes/{key}` | write | — | json_pointer |
| `merchant` | `merchant_custom_attribute_get` | `GET /v2/merchants/{merchant_id}/custom-attributes/{key}` | read | — | json_pointer |
| `merchant` | `merchant_custom_attribute_list` | `GET /v2/merchants/{merchant_id}/custom-attributes` | read | cursor_param | json_pointer |
| `merchant` | `merchant_custom_attribute_upsert` | `POST /v2/merchants/{merchant_id}/custom-attributes/{key}` | write | — | json_pointer |
| `merchant` | `merchant_get` | `GET /v2/merchants/{merchant_id}` | read | — | json_pointer |
| `merchant` | `merchant_list` | `GET /v2/merchants` | read | cursor_param | json_pointer |
| `merchant` | `site_list` | `GET /v2/sites` | read | — | json_pointer |
| `merchant` | `site_snippet_delete` | `DELETE /v2/sites/{site_id}/snippet` | write | — | json_pointer |
| `merchant` | `site_snippet_get` | `GET /v2/sites/{site_id}/snippet` | read | — | json_pointer |
| `merchant` | `site_snippet_upsert` | `POST /v2/sites/{site_id}/snippet` | write | — | json_pointer |
| `orders` | `order_batch_get` | `POST /v2/orders/batch-retrieve` | read | — | json_pointer |
| `orders` | `order_calculate` | `POST /v2/orders/calculate` | read | — | json_pointer |
| `orders` | `order_clone` | `POST /v2/orders/clone` | write | — | json_pointer |
| `orders` | `order_create` | `POST /v2/orders` | write | — | json_pointer |
| `orders` | `order_custom_attribute_bulk_delete` | `POST /v2/orders/custom-attributes/bulk-delete` | write | — | json_pointer |
| `orders` | `order_custom_attribute_bulk_upsert` | `POST /v2/orders/custom-attributes/bulk-upsert` | write | — | json_pointer |
| `orders` | `order_custom_attribute_definition_create` | `POST /v2/orders/custom-attribute-definitions` | write | — | json_pointer |
| `orders` | `order_custom_attribute_definition_delete` | `DELETE /v2/orders/custom-attribute-definitions/{key}` | write | — | json_pointer |
| `orders` | `order_custom_attribute_definition_get` | `GET /v2/orders/custom-attribute-definitions/{key}` | read | — | json_pointer |
| `orders` | `order_custom_attribute_definition_list` | `GET /v2/orders/custom-attribute-definitions` | read | cursor_param | json_pointer |
| `orders` | `order_custom_attribute_definition_update` | `PUT /v2/orders/custom-attribute-definitions/{key}` | write | — | json_pointer |
| `orders` | `order_custom_attribute_delete` | `DELETE /v2/orders/{order_id}/custom-attributes/{custom_attribute_key}` | write | — | json_pointer |
| `orders` | `order_custom_attribute_get` | `GET /v2/orders/{order_id}/custom-attributes/{custom_attribute_key}` | read | — | json_pointer |
| `orders` | `order_custom_attribute_list` | `GET /v2/orders/{order_id}/custom-attributes` | read | cursor_param | json_pointer |
| `orders` | `order_custom_attribute_upsert` | `POST /v2/orders/{order_id}/custom-attributes/{custom_attribute_key}` | write | — | json_pointer |
| `orders` | `order_get` | `GET /v2/orders/{order_id}` | read | — | json_pointer |
| `orders` | `order_pay` | `POST /v2/orders/{order_id}/pay` | write | — | json_pointer |
| `orders` | `order_search` | `POST /v2/orders/search` | read | body_cursor | json_pointer |
| `orders` | `order_update` | `PUT /v2/orders/{order_id}` | write | — | json_pointer |
| `payments` | `apple_pay_domain_register` | `POST /v2/apple-pay/domains` | write | — | json_pointer |
| `payments` | `bank_account_by_v1_id_get` | `GET /v2/bank-accounts/by-v1-id/{v1_bank_account_id}` | read | — | json_pointer |
| `payments` | `bank_account_disable` | `POST /v2/bank-accounts/{bank_account_id}/disable` | write | — | json_pointer |
| `payments` | `bank_account_get` | `GET /v2/bank-accounts/{bank_account_id}` | read | — | json_pointer |
| `payments` | `bank_account_list` | `GET /v2/bank-accounts` | read | cursor_param | json_pointer |
| `payments` | `card_create` | `POST /v2/cards` | write | — | json_pointer |
| `payments` | `card_disable` | `POST /v2/cards/{card_id}/disable` | write | — | json_pointer |
| `payments` | `card_get` | `GET /v2/cards/{card_id}` | read | — | json_pointer |
| `payments` | `card_list` | `GET /v2/cards` | read | cursor_param | json_pointer |
| `payments` | `dispute_accept` | `POST /v2/disputes/{dispute_id}/accept` | write | — | json_pointer |
| `payments` | `dispute_evidence_delete` | `DELETE /v2/disputes/{dispute_id}/evidence/{evidence_id}` | write | — | json_pointer |
| `payments` | `dispute_evidence_get` | `GET /v2/disputes/{dispute_id}/evidence/{evidence_id}` | read | — | json_pointer |
| `payments` | `dispute_evidence_list` | `GET /v2/disputes/{dispute_id}/evidence` | read | cursor_param | json_pointer |
| `payments` | `dispute_evidence_submit` | `POST /v2/disputes/{dispute_id}/submit-evidence` | write | — | json_pointer |
| `payments` | `dispute_evidence_text_create` | `POST /v2/disputes/{dispute_id}/evidence-text` | write | — | json_pointer |
| `payments` | `dispute_get` | `GET /v2/disputes/{dispute_id}` | read | — | json_pointer |
| `payments` | `dispute_list` | `GET /v2/disputes` | read | cursor_param | json_pointer |
| `payments` | `payment_cancel` | `POST /v2/payments/{payment_id}/cancel` | write | — | json_pointer |
| `payments` | `payment_cancel_by_idempotency_key` | `POST /v2/payments/cancel` | write | — | json_pointer |
| `payments` | `payment_complete` | `POST /v2/payments/{payment_id}/complete` | write | — | json_pointer |
| `payments` | `payment_create` | `POST /v2/payments` | write | — | json_pointer |
| `payments` | `payment_get` | `GET /v2/payments/{payment_id}` | read | — | json_pointer |
| `payments` | `payment_list` | `GET /v2/payments` | read | cursor_param | json_pointer |
| `payments` | `payment_update` | `PUT /v2/payments/{payment_id}` | write | — | json_pointer |
| `payments` | `payout_entry_list` | `GET /v2/payouts/{payout_id}/payout-entries` | read | cursor_param | json_pointer |
| `payments` | `payout_get` | `GET /v2/payouts/{payout_id}` | read | — | json_pointer |
| `payments` | `payout_list` | `GET /v2/payouts` | read | cursor_param | json_pointer |
| `payments` | `refund_create` | `POST /v2/refunds` | write | — | json_pointer |
| `payments` | `refund_get` | `GET /v2/refunds/{refund_id}` | read | — | json_pointer |
| `payments` | `refund_list` | `GET /v2/refunds` | read | cursor_param | json_pointer |
| `subscriptions` | `subscription_action_delete` | `DELETE /v2/subscriptions/{subscription_id}/actions/{action_id}` | write | — | json_pointer |
| `subscriptions` | `subscription_billing_anchor_change` | `POST /v2/subscriptions/{subscription_id}/billing-anchor` | write | — | json_pointer |
| `subscriptions` | `subscription_cancel` | `POST /v2/subscriptions/{subscription_id}/cancel` | write | — | json_pointer |
| `subscriptions` | `subscription_create` | `POST /v2/subscriptions` | write | — | json_pointer |
| `subscriptions` | `subscription_event_list` | `GET /v2/subscriptions/{subscription_id}/events` | read | cursor_param | json_pointer |
| `subscriptions` | `subscription_get` | `GET /v2/subscriptions/{subscription_id}` | read | — | json_pointer |
| `subscriptions` | `subscription_pause` | `POST /v2/subscriptions/{subscription_id}/pause` | write | — | json_pointer |
| `subscriptions` | `subscription_plan_bulk_swap` | `POST /v2/subscriptions/bulk-swap-plan` | write | — | json_pointer |
| `subscriptions` | `subscription_plan_swap` | `POST /v2/subscriptions/{subscription_id}/swap-plan` | write | — | json_pointer |
| `subscriptions` | `subscription_resume` | `POST /v2/subscriptions/{subscription_id}/resume` | write | — | json_pointer |
| `subscriptions` | `subscription_search` | `POST /v2/subscriptions/search` | read | body_cursor | json_pointer |
| `subscriptions` | `subscription_update` | `PUT /v2/subscriptions/{subscription_id}` | write | — | json_pointer |
| `team` | `break_type_create` | `POST /v2/labor/break-types` | write | — | json_pointer |
| `team` | `break_type_delete` | `DELETE /v2/labor/break-types/{id}` | write | — | json_pointer |
| `team` | `break_type_get` | `GET /v2/labor/break-types/{id}` | read | — | json_pointer |
| `team` | `break_type_list` | `GET /v2/labor/break-types` | read | cursor_param | json_pointer |
| `team` | `break_type_update` | `PUT /v2/labor/break-types/{id}` | write | — | json_pointer |
| `team` | `job_create` | `POST /v2/team-members/jobs` | write | — | json_pointer |
| `team` | `job_get` | `GET /v2/team-members/jobs/{job_id}` | read | — | json_pointer |
| `team` | `job_list` | `GET /v2/team-members/jobs` | read | cursor_param | json_pointer |
| `team` | `job_update` | `PUT /v2/team-members/jobs/{job_id}` | write | — | json_pointer |
| `team` | `scheduled_shift_bulk_publish` | `POST /v2/labor/scheduled-shifts/bulk-publish` | write | — | json_pointer |
| `team` | `scheduled_shift_create` | `POST /v2/labor/scheduled-shifts` | write | — | json_pointer |
| `team` | `scheduled_shift_get` | `GET /v2/labor/scheduled-shifts/{id}` | read | — | json_pointer |
| `team` | `scheduled_shift_publish` | `POST /v2/labor/scheduled-shifts/{id}/publish` | write | — | json_pointer |
| `team` | `scheduled_shift_search` | `POST /v2/labor/scheduled-shifts/search` | read | body_cursor | json_pointer |
| `team` | `scheduled_shift_update` | `PUT /v2/labor/scheduled-shifts/{id}` | write | — | json_pointer |
| `team` | `team_member_bulk_create` | `POST /v2/team-members/bulk-create` | write | — | json_pointer |
| `team` | `team_member_bulk_update` | `POST /v2/team-members/bulk-update` | write | — | json_pointer |
| `team` | `team_member_create` | `POST /v2/team-members` | write | — | json_pointer |
| `team` | `team_member_get` | `GET /v2/team-members/{team_member_id}` | read | — | json_pointer |
| `team` | `team_member_search` | `POST /v2/team-members/search` | read | body_cursor | json_pointer |
| `team` | `team_member_update` | `PUT /v2/team-members/{team_member_id}` | write | — | json_pointer |
| `team` | `team_member_wage_get` | `GET /v2/labor/team-member-wages/{id}` | read | — | json_pointer |
| `team` | `team_member_wage_list` | `GET /v2/labor/team-member-wages` | read | cursor_param | json_pointer |
| `team` | `timecard_create` | `POST /v2/labor/timecards` | write | — | json_pointer |
| `team` | `timecard_delete` | `DELETE /v2/labor/timecards/{id}` | write | — | json_pointer |
| `team` | `timecard_get` | `GET /v2/labor/timecards/{id}` | read | — | json_pointer |
| `team` | `timecard_search` | `POST /v2/labor/timecards/search` | read | body_cursor | json_pointer |
| `team` | `timecard_update` | `PUT /v2/labor/timecards/{id}` | write | — | json_pointer |
| `team` | `wage_setting_get` | `GET /v2/team-members/{team_member_id}/wage-setting` | read | — | json_pointer |
| `team` | `wage_setting_update` | `PUT /v2/team-members/{team_member_id}/wage-setting` | write | — | json_pointer |
| `team` | `workweek_config_list` | `GET /v2/labor/workweek-configs` | read | cursor_param | json_pointer |
| `team` | `workweek_config_update` | `PUT /v2/labor/workweek-configs/{id}` | write | — | json_pointer |
| `terminal` | `cash_drawer_shift_event_list` | `GET /v2/cash-drawers/shifts/{shift_id}/events` | read | cursor_param | json_pointer |
| `terminal` | `cash_drawer_shift_get` | `GET /v2/cash-drawers/shifts/{shift_id}` | read | — | json_pointer |
| `terminal` | `cash_drawer_shift_list` | `GET /v2/cash-drawers/shifts` | read | cursor_param | json_pointer |
| `terminal` | `device_get` | `GET /v2/devices/{device_id}` | read | — | json_pointer |
| `terminal` | `device_list` | `GET /v2/devices` | read | cursor_param | json_pointer |
| `terminal` | `terminal_action_cancel` | `POST /v2/terminals/actions/{action_id}/cancel` | write | — | json_pointer |
| `terminal` | `terminal_action_create` | `POST /v2/terminals/actions` | write | — | json_pointer |
| `terminal` | `terminal_action_dismiss` | `POST /v2/terminals/actions/{action_id}/dismiss` | write | — | json_pointer |
| `terminal` | `terminal_action_get` | `GET /v2/terminals/actions/{action_id}` | read | — | json_pointer |
| `terminal` | `terminal_action_search` | `POST /v2/terminals/actions/search` | read | body_cursor | json_pointer |
| `terminal` | `terminal_checkout_cancel` | `POST /v2/terminals/checkouts/{checkout_id}/cancel` | write | — | json_pointer |
| `terminal` | `terminal_checkout_create` | `POST /v2/terminals/checkouts` | write | — | json_pointer |
| `terminal` | `terminal_checkout_dismiss` | `POST /v2/terminals/checkouts/{checkout_id}/dismiss` | write | — | json_pointer |
| `terminal` | `terminal_checkout_get` | `GET /v2/terminals/checkouts/{checkout_id}` | read | — | json_pointer |
| `terminal` | `terminal_checkout_search` | `POST /v2/terminals/checkouts/search` | read | body_cursor | json_pointer |
| `terminal` | `terminal_refund_cancel` | `POST /v2/terminals/refunds/{terminal_refund_id}/cancel` | write | — | json_pointer |
| `terminal` | `terminal_refund_create` | `POST /v2/terminals/refunds` | write | — | json_pointer |
| `terminal` | `terminal_refund_dismiss` | `POST /v2/terminals/refunds/{terminal_refund_id}/dismiss` | write | — | json_pointer |
| `terminal` | `terminal_refund_get` | `GET /v2/terminals/refunds/{terminal_refund_id}` | read | — | json_pointer |
| `terminal` | `terminal_refund_search` | `POST /v2/terminals/refunds/search` | read | body_cursor | json_pointer |

Écrites à la main et gardées : `merchant_whoami`.

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `DELETE /v2/customers/{customer_id}/cards/{card_id}` | dépréciée par la spécification | automatique |
| `DELETE /v2/labor/shifts/{id}` | dépréciée par la spécification | automatique |
| `GET /v1/{location_id}/orders` | dépréciée par la spécification | automatique |
| `GET /v1/{location_id}/orders/{order_id}` | dépréciée par la spécification | automatique |
| `GET /v2/devices/codes` | rend les codes qui ouvrent une session sur un terminal | réglages |
| `GET /v2/devices/codes/{id}` | rend le code qui ouvre une session sur un terminal | réglages |
| `GET /v2/employees` | dépréciée par la spécification | automatique |
| `GET /v2/employees/{id}` | dépréciée par la spécification | automatique |
| `GET /v2/inventory/adjustment/{adjustment_id}` | dépréciée par la spécification | automatique |
| `GET /v2/inventory/physical-count/{physical_count_id}` | dépréciée par la spécification | automatique |
| `GET /v2/inventory/{catalog_object_id}/changes` | dépréciée par la spécification | automatique |
| `GET /v2/labor/employee-wages` | dépréciée par la spécification | automatique |
| `GET /v2/labor/employee-wages/{id}` | dépréciée par la spécification | automatique |
| `GET /v2/labor/shifts/{id}` | dépréciée par la spécification | automatique |
| `GET /v2/locations/{location_id}/transactions` | dépréciée par la spécification | automatique |
| `GET /v2/locations/{location_id}/transactions/{transaction_id}` | dépréciée par la spécification | automatique |
| `GET /v2/loyalty/programs` | dépréciée par la spécification | automatique |
| `POST /oauth2/revoke` | demande d'un en-tête propre portant le secret de l'application ; jamais par une opération | réglages |
| `POST /oauth2/token` | point de jeton : la connexion OAuth 2.0 s'en charge | réglages |
| `POST /oauth2/token/status` | état du jeton : la connexion s'en charge | réglages |
| `POST /v2/bank-accounts` | reçoit un jeton de compte bancaire à usage unique tiré par la page de paiement | réglages |
| `POST /v2/catalog/images` | envoi en deux parties dont une en JSON, non offert | réglages |
| `POST /v2/customers/{customer_id}/cards` | dépréciée par la spécification | automatique |
| `POST /v2/devices/codes` | rend le code qui ouvre une session sur un terminal | réglages |
| `POST /v2/disputes/{dispute_id}/evidence-files` | envoi en deux parties dont une en JSON, non offert | réglages |
| `POST /v2/gift-cards/from-gan` | reçoit le numéro d'une carte cadeau, moyen de paiement au porteur | réglages |
| `POST /v2/gift-cards/from-nonce` | reçoit un jeton de carte à usage unique tiré par la page de paiement | réglages |
| `POST /v2/inventory/batch-change` | dépréciée par la spécification | automatique |
| `POST /v2/inventory/batch-retrieve-changes` | dépréciée par la spécification | automatique |
| `POST /v2/inventory/batch-retrieve-counts` | dépréciée par la spécification | automatique |
| `POST /v2/invoices/{invoice_id}/attachments` | envoi en deux parties dont une en JSON, non offert | réglages |
| `POST /v2/labor/shifts` | dépréciée par la spécification | automatique |
| `POST /v2/labor/shifts/search` | dépréciée par la spécification | automatique |
| `POST /v2/locations/{location_id}/checkouts` | dépréciée par la spécification | automatique |
| `POST /v2/webhooks/subscriptions` | rend la clé de signature des alertes ; l'alerte se crée dans la console de Square | réglages |
| `POST /v2/webhooks/subscriptions/{subscription_id}/signature-key` | rend la nouvelle clé de signature des alertes | réglages |
| `PUT /v1/{location_id}/orders/{order_id}` | dépréciée par la spécification | automatique |
| `PUT /v2/catalog/images/{image_id}` | envoi en deux parties dont une en JSON, non offert | réglages |
| `PUT /v2/labor/shifts/{id}` | dépréciée par la spécification | automatique |

## Écarts depuis la génération précédente

Première génération (version `0.1.0`, spécification `2.0`).

## Points à relire

- [x] `auth` : moyens bearer, oauth2_code : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai merchant_whoami ; « qui suis-je » merchant_whoami
- [x] `cases` : card_create : entrées du cas fixées par les réglages (card, idempotency_key, source_id) ; catalog_item_search : entrées du cas fixées par les réglages (custom_attribute_filters, limit, text_filter) ; inventory_adjustment_update : entrées du cas fixées par les réglages (adjustment, idempotency_key) ; order_update : entrées du cas fixées par les réglages (fields_to_clear, idempotency_key, order, order_id) ; scheduled_shift_bulk_publish : entrées du cas fixées par les réglages (scheduled_shift_notification_audience, scheduled_shifts) ; scheduled_shift_search : entrées du cas fixées par les réglages (limit, query) ; textes d'exemple remplacés par des textes fictifs ([cases.replace]) : 67 ; vendor_create : entrées du cas fixées par les réglages (idempotency_key, vendor)
- [x] `effects` : POST /v2/bookings/availability/search : effet read imposé par les réglages ; POST /v2/bookings/bulk-retrieve : effet read imposé par les réglages ; POST /v2/bookings/team-member-booking-profiles/bulk-retrieve : effet read imposé par les réglages ; POST /v2/catalog/batch-retrieve : effet read imposé par les réglages ; POST /v2/catalog/search : effet read imposé par les réglages ; POST /v2/catalog/search-catalog-items : effet read imposé par les réglages ; POST /v2/channels/bulk-retrieve : effet read imposé par les réglages ; POST /v2/customers/bulk-retrieve : effet read imposé par les réglages ; POST /v2/customers/search : effet read imposé par les réglages ; POST /v2/events : effet read imposé par les réglages ; POST /v2/inventory/adjustment-reasons/retrieve : effet read imposé par les réglages ; POST /v2/inventory/changes/batch-retrieve : effet read imposé par les réglages ; POST /v2/inventory/counts/batch-retrieve : effet read imposé par les réglages ; POST /v2/invoices/search : effet read imposé par les réglages ; POST /v2/labor/scheduled-shifts/search : effet read imposé par les réglages ; POST /v2/labor/timecards/search : effet read imposé par les réglages ; POST /v2/loyalty/accounts/search : effet read imposé par les réglages ; POST /v2/loyalty/events/search : effet read imposé par les réglages ; POST /v2/loyalty/programs/{program_id}/calculate : effet read imposé par les réglages ; POST /v2/loyalty/rewards/search : effet read imposé par les réglages ; POST /v2/orders/batch-retrieve : effet read imposé par les réglages ; POST /v2/orders/calculate : effet read imposé par les réglages ; POST /v2/orders/search : effet read imposé par les réglages ; POST /v2/subscriptions/search : effet read imposé par les réglages ; POST /v2/team-members/search : effet read imposé par les réglages ; POST /v2/terminals/actions/search : effet read imposé par les réglages ; POST /v2/terminals/checkouts/search : effet read imposé par les réglages ; POST /v2/terminals/refunds/search : effet read imposé par les réglages ; POST /v2/transfer-orders/search : effet read imposé par les réglages ; POST /v2/vendors/bulk-retrieve : effet read imposé par les réglages ; POST /v2/vendors/search : effet read imposé par les réglages
- [x] `excluded` : exclusions automatiques à confirmer (ou opérations à écrire à la main) : DELETE /v2/customers/{customer_id}/cards/{card_id}, DELETE /v2/labor/shifts/{id}, GET /v1/{location_id}/orders, GET /v1/{location_id}/orders/{order_id}, GET /v2/employees, GET /v2/employees/{id}, GET /v2/inventory/adjustment/{adjustment_id}, GET /v2/inventory/physical-count/{physical_count_id}, GET /v2/inventory/{catalog_object_id}/changes, GET /v2/labor/employee-wages, GET /v2/labor/employee-wages/{id}, GET /v2/labor/shifts/{id}, GET /v2/locations/{location_id}/transactions, GET /v2/locations/{location_id}/transactions/{transaction_id}, GET /v2/loyalty/programs, POST /v2/customers/{customer_id}/cards, POST /v2/inventory/batch-change, POST /v2/inventory/batch-retrieve-changes, POST /v2/inventory/batch-retrieve-counts, POST /v2/labor/shifts, POST /v2/labor/shifts/search, POST /v2/locations/{location_id}/checkouts, PUT /v1/{location_id}/orders/{order_id}, PUT /v2/labor/shifts/{id}
- [x] `i18n` : clés lyxal_i18n connect.square.name, connect.square.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : POST /v2/cards : propriétés du corps non reprises (réglages [inputs.body_omitted]) : card/exp_month, card/exp_year, source_id, verification_token ; POST /v2/cards : source_id (réglages [inputs.added]) ; POST /v2/gift-cards : propriétés du corps non reprises (réglages [inputs.body_omitted]) : gift_card/gan, gift_card/gan_source ; POST /v2/payments : propriétés du corps non reprises (réglages [inputs.body_omitted]) : offline_payment_details, source_id, verification_token ; POST /v2/payments : source_id (réglages [inputs.added]) ; POST /v2/refunds : destination_id (réglages [inputs.added]) ; POST /v2/refunds : propriétés du corps non reprises (réglages [inputs.body_omitted]) : destination_id ; availability_search.query.filter.segment_filters[].team_member_id_filter : objet de plus de 4 niveaux, taille sérialisée bornée ; booking_custom_attribute_upsert.custom_attribute.value : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; catalog_object_batch_upsert.batches[].objects[].availability_period_data : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_batch_upsert.batches[].objects[].catalog_v1_ids[] : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_batch_upsert.batches[].objects[].category_data : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_batch_upsert.batches[].objects[].custom_attribute_definition_data : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_batch_upsert.batches[].objects[].discount_data : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_batch_upsert.batches[].objects[].image_data : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_batch_upsert.batches[].objects[].item_data : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_batch_upsert.batches[].objects[].item_option_data : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_batch_upsert.batches[].objects[].item_option_value_data : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_batch_upsert.batches[].objects[].item_variation_data : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_batch_upsert.batches[].objects[].measurement_unit_data : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_batch_upsert.batches[].objects[].modifier_data : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_batch_upsert.batches[].objects[].modifier_list_data : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_batch_upsert.batches[].objects[].pricing_rule_data : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_batch_upsert.batches[].objects[].product_set_data : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_batch_upsert.batches[].objects[].quick_amounts_settings_data : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_batch_upsert.batches[].objects[].subscription_plan_data : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_batch_upsert.batches[].objects[].subscription_plan_variation_data : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_batch_upsert.batches[].objects[].tax_data : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_batch_upsert.batches[].objects[].time_period_data : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_upsert.object.custom_attribute_definition_data.selection_config.allowed_selections[] : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_upsert.object.item_data.food_and_beverage_details.dietary_preferences[] : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_upsert.object.item_data.food_and_beverage_details.ingredients[] : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_upsert.object.item_data.modifier_list_info[].modifier_overrides[] : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_upsert.object.item_data.variations[].availability_period_data : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_upsert.object.item_data.variations[].catalog_v1_ids[] : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_upsert.object.item_data.variations[].category_data : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_upsert.object.item_data.variations[].custom_attribute_definition_data : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_upsert.object.item_data.variations[].discount_data : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_upsert.object.item_data.variations[].image_data : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_upsert.object.item_data.variations[].item_data : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_upsert.object.item_data.variations[].item_option_data : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_upsert.object.item_data.variations[].item_option_value_data : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_upsert.object.item_data.variations[].item_variation_data : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_upsert.object.item_data.variations[].measurement_unit_data : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_upsert.object.item_data.variations[].modifier_data : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_upsert.object.item_data.variations[].modifier_list_data : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_upsert.object.item_data.variations[].pricing_rule_data : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_upsert.object.item_data.variations[].product_set_data : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_upsert.object.item_data.variations[].quick_amounts_settings_data : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_upsert.object.item_data.variations[].subscription_plan_data : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_upsert.object.item_data.variations[].subscription_plan_variation_data : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_upsert.object.item_data.variations[].tax_data : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_upsert.object.item_data.variations[].time_period_data : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_upsert.object.item_option_data.values[].availability_period_data : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_upsert.object.item_option_data.values[].catalog_v1_ids[] : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_upsert.object.item_option_data.values[].category_data : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_upsert.object.item_option_data.values[].custom_attribute_definition_data : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_upsert.object.item_option_data.values[].discount_data : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_upsert.object.item_option_data.values[].image_data : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_upsert.object.item_option_data.values[].item_data : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_upsert.object.item_option_data.values[].item_option_data : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_upsert.object.item_option_data.values[].item_option_value_data : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_upsert.object.item_option_data.values[].item_variation_data : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_upsert.object.item_option_data.values[].measurement_unit_data : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_upsert.object.item_option_data.values[].modifier_data : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_upsert.object.item_option_data.values[].modifier_list_data : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_upsert.object.item_option_data.values[].pricing_rule_data : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_upsert.object.item_option_data.values[].product_set_data : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_upsert.object.item_option_data.values[].quick_amounts_settings_data : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_upsert.object.item_option_data.values[].subscription_plan_data : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_upsert.object.item_option_data.values[].subscription_plan_variation_data : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_upsert.object.item_option_data.values[].tax_data : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_upsert.object.item_option_data.values[].time_period_data : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_upsert.object.item_variation_data.location_overrides[].price_money : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_upsert.object.item_variation_data.vendor_information[].unit_cost_money : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_upsert.object.modifier_data.location_overrides[].price_money : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_upsert.object.modifier_list_data.modifiers[].availability_period_data : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_upsert.object.modifier_list_data.modifiers[].catalog_v1_ids[] : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_upsert.object.modifier_list_data.modifiers[].category_data : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_upsert.object.modifier_list_data.modifiers[].custom_attribute_definition_data : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_upsert.object.modifier_list_data.modifiers[].discount_data : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_upsert.object.modifier_list_data.modifiers[].image_data : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_upsert.object.modifier_list_data.modifiers[].item_data : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_upsert.object.modifier_list_data.modifiers[].item_option_data : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_upsert.object.modifier_list_data.modifiers[].item_option_value_data : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_upsert.object.modifier_list_data.modifiers[].item_variation_data : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_upsert.object.modifier_list_data.modifiers[].measurement_unit_data : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_upsert.object.modifier_list_data.modifiers[].modifier_data : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_upsert.object.modifier_list_data.modifiers[].modifier_list_data : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_upsert.object.modifier_list_data.modifiers[].pricing_rule_data : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_upsert.object.modifier_list_data.modifiers[].product_set_data : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_upsert.object.modifier_list_data.modifiers[].quick_amounts_settings_data : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_upsert.object.modifier_list_data.modifiers[].subscription_plan_data : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_upsert.object.modifier_list_data.modifiers[].subscription_plan_variation_data : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_upsert.object.modifier_list_data.modifiers[].tax_data : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_upsert.object.modifier_list_data.modifiers[].time_period_data : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_upsert.object.quick_amounts_settings_data.amounts[].amount : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_upsert.object.subscription_plan_data.phases[].pricing : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_upsert.object.subscription_plan_data.phases[].recurring_price_money : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_upsert.object.subscription_plan_data.subscription_plan_variations[].availability_period_data : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_upsert.object.subscription_plan_data.subscription_plan_variations[].catalog_v1_ids[] : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_upsert.object.subscription_plan_data.subscription_plan_variations[].category_data : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_upsert.object.subscription_plan_data.subscription_plan_variations[].custom_attribute_definition_data : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_upsert.object.subscription_plan_data.subscription_plan_variations[].discount_data : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_upsert.object.subscription_plan_data.subscription_plan_variations[].image_data : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_upsert.object.subscription_plan_data.subscription_plan_variations[].item_data : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_upsert.object.subscription_plan_data.subscription_plan_variations[].item_option_data : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_upsert.object.subscription_plan_data.subscription_plan_variations[].item_option_value_data : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_upsert.object.subscription_plan_data.subscription_plan_variations[].item_variation_data : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_upsert.object.subscription_plan_data.subscription_plan_variations[].measurement_unit_data : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_upsert.object.subscription_plan_data.subscription_plan_variations[].modifier_data : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_upsert.object.subscription_plan_data.subscription_plan_variations[].modifier_list_data : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_upsert.object.subscription_plan_data.subscription_plan_variations[].pricing_rule_data : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_upsert.object.subscription_plan_data.subscription_plan_variations[].product_set_data : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_upsert.object.subscription_plan_data.subscription_plan_variations[].quick_amounts_settings_data : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_upsert.object.subscription_plan_data.subscription_plan_variations[].subscription_plan_data : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_upsert.object.subscription_plan_data.subscription_plan_variations[].subscription_plan_variation_data : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_upsert.object.subscription_plan_data.subscription_plan_variations[].tax_data : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_upsert.object.subscription_plan_data.subscription_plan_variations[].time_period_data : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_upsert.object.subscription_plan_variation_data.phases[].pricing : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_object_upsert.object.subscription_plan_variation_data.phases[].recurring_price_money : objet de plus de 4 niveaux, taille sérialisée bornée ; checkout_merchant_settings_update.merchant_settings.payment_methods.afterpay_clearpay.item_eligibility_range.max : objet de plus de 4 niveaux, taille sérialisée bornée ; checkout_merchant_settings_update.merchant_settings.payment_methods.afterpay_clearpay.item_eligibility_range.min : objet de plus de 4 niveaux, taille sérialisée bornée ; checkout_merchant_settings_update.merchant_settings.payment_methods.afterpay_clearpay.order_eligibility_range.max : objet de plus de 4 niveaux, taille sérialisée bornée ; checkout_merchant_settings_update.merchant_settings.payment_methods.afterpay_clearpay.order_eligibility_range.min : objet de plus de 4 niveaux, taille sérialisée bornée ; customer_custom_attribute_upsert.custom_attribute.value : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; customer_search.query.filter.custom_attribute.filters[] : objet de plus de 4 niveaux, taille sérialisée bornée ; invoice_create.invoice.payment_requests[].reminders[] : objet de plus de 4 niveaux, taille sérialisée bornée ; invoice_update.invoice.payment_requests[].reminders[] : objet de plus de 4 niveaux, taille sérialisée bornée ; location_custom_attribute_upsert.custom_attribute.value : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; merchant_custom_attribute_upsert.custom_attribute.value : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; order_calculate.order.fulfillments[].delivery_details.recipient : objet de plus de 4 niveaux, taille sérialisée bornée ; order_calculate.order.fulfillments[].in_store_details.recipient : objet de plus de 4 niveaux, taille sérialisée bornée ; order_calculate.order.fulfillments[].pickup_details.curbside_pickup_details : objet de plus de 4 niveaux, taille sérialisée bornée ; order_calculate.order.fulfillments[].pickup_details.recipient : objet de plus de 4 niveaux, taille sérialisée bornée ; order_calculate.order.fulfillments[].shipment_details.recipient : objet de plus de 4 niveaux, taille sérialisée bornée ; order_calculate.order.line_items[].applied_discounts[] : objet de plus de 4 niveaux, taille sérialisée bornée ; order_calculate.order.line_items[].applied_service_charges[] : objet de plus de 4 niveaux, taille sérialisée bornée ; order_calculate.order.line_items[].applied_taxes[] : objet de plus de 4 niveaux, taille sérialisée bornée ; order_calculate.order.line_items[].modifiers[] : objet de plus de 4 niveaux, taille sérialisée bornée ; order_calculate.order.line_items[].pricing_blocklists.blocked_discounts[] : objet de plus de 4 niveaux, taille sérialisée bornée ; order_calculate.order.line_items[].pricing_blocklists.blocked_service_charges[] : objet de plus de 4 niveaux, taille sérialisée bornée ; order_calculate.order.line_items[].pricing_blocklists.blocked_taxes[] : objet de plus de 4 niveaux, taille sérialisée bornée ; order_calculate.order.line_items[].quantity_unit.measurement_unit : objet de plus de 4 niveaux, taille sérialisée bornée ; order_calculate.order.service_charges[].applied_taxes[] : objet de plus de 4 niveaux, taille sérialisée bornée ; order_create.order.fulfillments[].delivery_details.recipient : objet de plus de 4 niveaux, taille sérialisée bornée ; order_create.order.fulfillments[].in_store_details.recipient : objet de plus de 4 niveaux, taille sérialisée bornée ; order_create.order.fulfillments[].pickup_details.curbside_pickup_details : objet de plus de 4 niveaux, taille sérialisée bornée ; order_create.order.fulfillments[].pickup_details.recipient : objet de plus de 4 niveaux, taille sérialisée bornée ; order_create.order.fulfillments[].shipment_details.recipient : objet de plus de 4 niveaux, taille sérialisée bornée ; order_create.order.line_items[].applied_discounts[] : objet de plus de 4 niveaux, taille sérialisée bornée ; order_create.order.line_items[].applied_service_charges[] : objet de plus de 4 niveaux, taille sérialisée bornée ; order_create.order.line_items[].applied_taxes[] : objet de plus de 4 niveaux, taille sérialisée bornée ; order_create.order.line_items[].modifiers[] : objet de plus de 4 niveaux, taille sérialisée bornée ; order_create.order.line_items[].pricing_blocklists.blocked_discounts[] : objet de plus de 4 niveaux, taille sérialisée bornée ; order_create.order.line_items[].pricing_blocklists.blocked_service_charges[] : objet de plus de 4 niveaux, taille sérialisée bornée ; order_create.order.line_items[].pricing_blocklists.blocked_taxes[] : objet de plus de 4 niveaux, taille sérialisée bornée ; order_create.order.line_items[].quantity_unit.measurement_unit : objet de plus de 4 niveaux, taille sérialisée bornée ; order_create.order.service_charges[].applied_taxes[] : objet de plus de 4 niveaux, taille sérialisée bornée ; order_custom_attribute_upsert.custom_attribute.value : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; order_update.order.fulfillments[].delivery_details.recipient : objet de plus de 4 niveaux, taille sérialisée bornée ; order_update.order.fulfillments[].in_store_details.recipient : objet de plus de 4 niveaux, taille sérialisée bornée ; order_update.order.fulfillments[].pickup_details.curbside_pickup_details : objet de plus de 4 niveaux, taille sérialisée bornée ; order_update.order.fulfillments[].pickup_details.recipient : objet de plus de 4 niveaux, taille sérialisée bornée ; order_update.order.fulfillments[].shipment_details.recipient : objet de plus de 4 niveaux, taille sérialisée bornée ; order_update.order.line_items[].applied_discounts[] : objet de plus de 4 niveaux, taille sérialisée bornée ; order_update.order.line_items[].applied_service_charges[] : objet de plus de 4 niveaux, taille sérialisée bornée ; order_update.order.line_items[].applied_taxes[] : objet de plus de 4 niveaux, taille sérialisée bornée ; order_update.order.line_items[].modifiers[] : objet de plus de 4 niveaux, taille sérialisée bornée ; order_update.order.line_items[].pricing_blocklists.blocked_discounts[] : objet de plus de 4 niveaux, taille sérialisée bornée ; order_update.order.line_items[].pricing_blocklists.blocked_service_charges[] : objet de plus de 4 niveaux, taille sérialisée bornée ; order_update.order.line_items[].pricing_blocklists.blocked_taxes[] : objet de plus de 4 niveaux, taille sérialisée bornée ; order_update.order.line_items[].quantity_unit.measurement_unit : objet de plus de 4 niveaux, taille sérialisée bornée ; order_update.order.service_charges[].applied_taxes[] : objet de plus de 4 niveaux, taille sérialisée bornée ; payment_create.app_fee_allocations[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; payment_link_create.order.fulfillments[].delivery_details.recipient : objet de plus de 4 niveaux, taille sérialisée bornée ; payment_link_create.order.fulfillments[].in_store_details.recipient : objet de plus de 4 niveaux, taille sérialisée bornée ; payment_link_create.order.fulfillments[].pickup_details.curbside_pickup_details : objet de plus de 4 niveaux, taille sérialisée bornée ; payment_link_create.order.fulfillments[].pickup_details.recipient : objet de plus de 4 niveaux, taille sérialisée bornée ; payment_link_create.order.fulfillments[].shipment_details.recipient : objet de plus de 4 niveaux, taille sérialisée bornée ; payment_link_create.order.line_items[].applied_discounts[] : objet de plus de 4 niveaux, taille sérialisée bornée ; payment_link_create.order.line_items[].applied_service_charges[] : objet de plus de 4 niveaux, taille sérialisée bornée ; payment_link_create.order.line_items[].applied_taxes[] : objet de plus de 4 niveaux, taille sérialisée bornée ; payment_link_create.order.line_items[].modifiers[] : objet de plus de 4 niveaux, taille sérialisée bornée ; payment_link_create.order.line_items[].pricing_blocklists.blocked_discounts[] : objet de plus de 4 niveaux, taille sérialisée bornée ; payment_link_create.order.line_items[].pricing_blocklists.blocked_service_charges[] : objet de plus de 4 niveaux, taille sérialisée bornée ; payment_link_create.order.line_items[].pricing_blocklists.blocked_taxes[] : objet de plus de 4 niveaux, taille sérialisée bornée ; payment_link_create.order.line_items[].quantity_unit.measurement_unit : objet de plus de 4 niveaux, taille sérialisée bornée ; payment_link_create.order.service_charges[].applied_taxes[] : objet de plus de 4 niveaux, taille sérialisée bornée ; payment_update.payment.app_fee_allocations[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; refund_create.app_fee_allocations[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; subscription_update.subscription.actions[].phases[] : objet de plus de 4 niveaux, taille sérialisée bornée ; team_member_create.team_member.wage_setting.job_assignments[].annual_rate : objet de plus de 4 niveaux, taille sérialisée bornée ; team_member_create.team_member.wage_setting.job_assignments[].hourly_rate : objet de plus de 4 niveaux, taille sérialisée bornée ; team_member_update.team_member.wage_setting.job_assignments[].annual_rate : objet de plus de 4 niveaux, taille sérialisée bornée ; team_member_update.team_member.wage_setting.job_assignments[].hourly_rate : objet de plus de 4 niveaux, taille sérialisée bornée
- [x] `license` : licence de la spécification : Apache License 2.0 (info.license de la description), recopiée avec le texte de la licence dans crates/lyxal_connect/specs/square/LICENSE
- [x] `output` : booking_bulk_get : réponse entière (bookings à côté de errors) ; business_booking_profile_get : réponse entière (business_booking_profile à côté de errors) ; catalog_info_get : réponse entière (limits, standard_unit_description_group à côté de errors) ; channel_bulk_get : réponse entière (responses à côté de errors) ; checkout_merchant_settings_get : réponse entière (merchant_settings à côté de errors) ; customer_bulk_get : réponse entière (responses à côté de errors) ; inventory_adjustment_reason_get : réponse entière (adjustment_reason à côté de errors) ; loyalty_point_calculate : réponse entière (points, promotion_points à côté de errors) ; order_calculate : réponse entière (order à côté de errors) ; site_snippet_get : réponse entière (snippet à côté de errors) ; team_member_booking_profile_bulk_get : réponse entière (team_member_booking_profiles à côté de errors) ; vendor_bulk_get : réponse entière (responses à côté de errors) ; wage_setting_get : réponse entière (wage_setting à côté de errors)
- [x] `pagination` : availability_search : liste sans pagination reconnue (none) ; inventory_adjustment_reason_list : liste sans pagination reconnue (none) ; location_list : liste sans pagination reconnue (none) ; order_batch_get : liste sans pagination reconnue (none) ; site_list : liste sans pagination reconnue (none)
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 10} (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs au nom secret acceptés avec leur raison ([secrets.exceptions]) : merchant_token, public_url, version_token ; champs secrets retirés des réponses (output.redact) : gan (5), gift_card_gan (2), payment_source_token (6), signature_key (3), token (1) ; entrées au nom secret acceptées avec leur raison ([secrets.inputs]) : payment_version_token, version_token
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : apple_pay_domain_register, bank_account_disable, booking_custom_attribute_bulk_delete, booking_custom_attribute_definition_delete, booking_custom_attribute_delete, break_type_delete, card_create, card_disable, catalog_object_batch_delete, catalog_object_delete, checkout_location_settings_update, checkout_merchant_settings_update, customer_bulk_delete, customer_custom_attribute_definition_delete, customer_custom_attribute_delete, customer_delete, customer_group_delete, customer_group_remove, dispute_accept, dispute_evidence_delete, dispute_evidence_submit, gift_card_activity_create, gift_card_create, invoice_attachment_delete, invoice_cancel, invoice_delete, invoice_publish, location_custom_attribute_bulk_delete, location_custom_attribute_definition_delete, location_custom_attribute_delete, loyalty_point_adjust, loyalty_reward_delete, loyalty_reward_redeem, merchant_custom_attribute_bulk_delete, merchant_custom_attribute_definition_delete, merchant_custom_attribute_delete, order_custom_attribute_bulk_delete, order_custom_attribute_definition_delete, order_custom_attribute_delete, order_pay, payment_cancel, payment_cancel_by_idempotency_key, payment_complete, payment_create, payment_link_create, payment_link_delete, payment_link_update, payment_update, refund_create, site_snippet_delete, site_snippet_upsert, subscription_action_delete, subscription_billing_anchor_change, subscription_cancel, subscription_create, subscription_pause, subscription_plan_bulk_swap, subscription_plan_swap, subscription_resume, subscription_update, team_member_bulk_update, terminal_checkout_create, terminal_refund_cancel, terminal_refund_create, terminal_refund_dismiss, timecard_delete, transfer_order_cancel, transfer_order_create, transfer_order_delete, transfer_order_receive, transfer_order_start, transfer_order_update, wage_setting_update, webhook_subscription_delete
