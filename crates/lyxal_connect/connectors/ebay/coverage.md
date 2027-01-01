# Couverture du connecteur `ebay`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : eBay, version `2026-12-31` (OpenAPI 3.0.0)
* Empreinte de la spécification : `sha256:795975e60f63842802f871c22c3acde7277edad3a524b14951fbbac3fd153ab4`
* Source : https://developer.ebay.com/api-docs/master/sell/fulfillment/openapi/3/sell_fulfillment_v1_oas3.json et onze autres (lues le 2026-12-31)
* Licence de la spécification : eBay API License Agreement : non recopiées dans le dépôt (empreinte dans coverage.md)
* Version du connecteur : `0.1.0`
* Opérations : 146 générées, 10 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `account` | `advertising_eligibility_get` | `GET /sell/account/v1/advertising_eligibility` | read | — | json_pointer |
| `account` | `custom_policy_create` | `POST /sell/account/v1/custom_policy/` | write | — | json_pointer |
| `account` | `custom_policy_get` | `GET /sell/account/v1/custom_policy/{custom_policy_id}` | read | — | json_pointer |
| `account` | `custom_policy_list` | `GET /sell/account/v1/custom_policy/` | read | — | json_pointer |
| `account` | `custom_policy_replace` | `PUT /sell/account/v1/custom_policy/{custom_policy_id}` | write | — | json_pointer |
| `account` | `fulfillment_policy_create` | `POST /sell/account/v1/fulfillment_policy/` | write | — | json_pointer |
| `account` | `fulfillment_policy_delete` | `DELETE /sell/account/v1/fulfillment_policy/{fulfillmentPolicyId}` | write | — | json_pointer |
| `account` | `fulfillment_policy_get` | `GET /sell/account/v1/fulfillment_policy/{fulfillmentPolicyId}` | read | — | json_pointer |
| `account` | `fulfillment_policy_get_by_name` | `GET /sell/account/v1/fulfillment_policy/get_by_policy_name` | read | — | json_pointer |
| `account` | `fulfillment_policy_list` | `GET /sell/account/v1/fulfillment_policy` | read | — | json_pointer |
| `account` | `fulfillment_policy_replace` | `PUT /sell/account/v1/fulfillment_policy/{fulfillmentPolicyId}` | write | — | json_pointer |
| `account` | `kyc_check_list` | `GET /sell/account/v1/kyc` | read | — | json_pointer |
| `account` | `payment_policy_create` | `POST /sell/account/v1/payment_policy` | write | — | json_pointer |
| `account` | `payment_policy_delete` | `DELETE /sell/account/v1/payment_policy/{payment_policy_id}` | write | — | json_pointer |
| `account` | `payment_policy_get` | `GET /sell/account/v1/payment_policy/{payment_policy_id}` | read | — | json_pointer |
| `account` | `payment_policy_get_by_name` | `GET /sell/account/v1/payment_policy/get_by_policy_name` | read | — | json_pointer |
| `account` | `payment_policy_list` | `GET /sell/account/v1/payment_policy` | read | — | json_pointer |
| `account` | `payment_policy_replace` | `PUT /sell/account/v1/payment_policy/{payment_policy_id}` | write | — | json_pointer |
| `account` | `payments_onboarding_get` | `GET /sell/account/v1/payments_program/{marketplace_id}/{payments_program_type}/onboarding` | read | — | json_pointer |
| `account` | `payments_program_get` | `GET /sell/account/v1/payments_program/{marketplace_id}/{payments_program_type}` | read | — | json_pointer |
| `account` | `program_list` | `GET /sell/account/v1/program/get_opted_in_programs` | read | — | json_pointer |
| `account` | `program_opt_in` | `POST /sell/account/v1/program/opt_in` | write | — | json_pointer |
| `account` | `program_opt_out` | `POST /sell/account/v1/program/opt_out` | write | — | json_pointer |
| `account` | `rate_table_list` | `GET /sell/account/v1/rate_table` | read | — | json_pointer |
| `account` | `return_policy_create` | `POST /sell/account/v1/return_policy` | write | — | json_pointer |
| `account` | `return_policy_delete` | `DELETE /sell/account/v1/return_policy/{return_policy_id}` | write | — | json_pointer |
| `account` | `return_policy_get` | `GET /sell/account/v1/return_policy/{return_policy_id}` | read | — | json_pointer |
| `account` | `return_policy_get_by_name` | `GET /sell/account/v1/return_policy/get_by_policy_name` | read | — | json_pointer |
| `account` | `return_policy_list` | `GET /sell/account/v1/return_policy` | read | — | json_pointer |
| `account` | `return_policy_replace` | `PUT /sell/account/v1/return_policy/{return_policy_id}` | write | — | json_pointer |
| `account` | `sales_tax_delete` | `DELETE /sell/account/v1/sales_tax/{countryCode}/{jurisdictionId}` | write | — | json_pointer |
| `account` | `sales_tax_get` | `GET /sell/account/v1/sales_tax/{countryCode}/{jurisdictionId}` | read | — | json_pointer |
| `account` | `sales_tax_list` | `GET /sell/account/v1/sales_tax` | read | — | json_pointer |
| `account` | `sales_tax_replace` | `PUT /sell/account/v1/sales_tax/{countryCode}/{jurisdictionId}` | write | — | json_pointer |
| `account` | `selling_privilege_get` | `GET /sell/account/v1/privilege` | read | — | json_pointer |
| `account` | `subscription_list` | `GET /sell/account/v1/subscription` | read | — | json_pointer |
| `analytics` | `seller_standard_get` | `GET /sell/analytics/v1/seller_standards_profile/{program}/{cycle}` | read | — | json_pointer |
| `analytics` | `seller_standard_list` | `GET /sell/analytics/v1/seller_standards_profile` | read | — | json_pointer |
| `analytics` | `service_metric_get` | `GET /sell/analytics/v1/customer_service_metric/{customer_service_metric_type}/{evaluation_type}` | read | — | json_pointer |
| `analytics` | `traffic_report_get` | `GET /sell/analytics/v1/traffic_report` | read | — | json_pointer |
| `categories` | `category_aspect_list` | `GET /commerce/taxonomy/v1/category_tree/{category_tree_id}/get_item_aspects_for_category` | read | — | json_pointer |
| `categories` | `category_compatibility_property_list` | `GET /commerce/taxonomy/v1/category_tree/{category_tree_id}/get_compatibility_properties` | read | — | json_pointer |
| `categories` | `category_compatibility_value_list` | `GET /commerce/taxonomy/v1/category_tree/{category_tree_id}/get_compatibility_property_values` | read | — | json_pointer |
| `categories` | `category_subtree_get` | `GET /commerce/taxonomy/v1/category_tree/{category_tree_id}/get_category_subtree` | read | — | json_pointer |
| `categories` | `category_suggestion_list` | `GET /commerce/taxonomy/v1/category_tree/{category_tree_id}/get_category_suggestions` | read | — | json_pointer |
| `categories` | `category_tree_get` | `GET /commerce/taxonomy/v1/category_tree/{category_tree_id}` | read | — | json_pointer |
| `categories` | `default_category_tree_get` | `GET /commerce/taxonomy/v1/get_default_category_tree_id` | read | — | json_pointer |
| `categories` | `expired_category_list` | `GET /commerce/taxonomy/v1/category_tree/{category_tree_id}/get_expired_categories` | read | — | json_pointer |
| `feedback` | `awaiting_feedback_list` | `GET /commerce/feedback/v1/awaiting_feedback` | read | offset_limit | json_pointer |
| `feedback` | `feedback_leave` | `POST /commerce/feedback/v1/feedback` | write | — | json_pointer |
| `feedback` | `feedback_list` | `GET /commerce/feedback/v1/feedback` | read | offset_limit | json_pointer |
| `feedback` | `feedback_respond` | `POST /commerce/feedback/v1/respond_to_feedback` | write | — | json_pointer |
| `feedback` | `feedback_summary_get` | `GET /commerce/feedback/v1/feedback_rating_summary` | read | — | json_pointer |
| `inventory` | `inventory_item_delete` | `DELETE /sell/inventory/v1/inventory_item/{sku}` | write | — | json_pointer |
| `inventory` | `inventory_item_get` | `GET /sell/inventory/v1/inventory_item/{sku}` | read | — | json_pointer |
| `inventory` | `inventory_item_get_many` | `POST /sell/inventory/v1/bulk_get_inventory_item` | read | — | json_pointer |
| `inventory` | `inventory_item_group_delete` | `DELETE /sell/inventory/v1/inventory_item_group/{inventoryItemGroupKey}` | write | — | json_pointer |
| `inventory` | `inventory_item_group_get` | `GET /sell/inventory/v1/inventory_item_group/{inventoryItemGroupKey}` | read | — | json_pointer |
| `inventory` | `inventory_item_group_replace` | `PUT /sell/inventory/v1/inventory_item_group/{inventoryItemGroupKey}` | write | — | json_pointer |
| `inventory` | `inventory_item_list` | `GET /sell/inventory/v1/inventory_item` | read | next_url | json_pointer |
| `inventory` | `inventory_item_replace` | `PUT /sell/inventory/v1/inventory_item/{sku}` | write | — | json_pointer |
| `inventory` | `listing_fee_get` | `POST /sell/inventory/v1/offer/get_listing_fees` | read | — | json_pointer |
| `inventory` | `listing_location_delete` | `DELETE /sell/inventory/v1/listing/{listingId}/sku/{sku}/locations` | write | — | json_pointer |
| `inventory` | `listing_location_list` | `GET /sell/inventory/v1/listing/{listingId}/sku/{sku}/locations` | read | — | json_pointer |
| `inventory` | `listing_location_replace` | `PUT /sell/inventory/v1/listing/{listingId}/sku/{sku}/locations` | write | — | json_pointer |
| `inventory` | `location_create` | `POST /sell/inventory/v1/location/{merchantLocationKey}` | write | — | json_pointer |
| `inventory` | `location_delete` | `DELETE /sell/inventory/v1/location/{merchantLocationKey}` | write | — | json_pointer |
| `inventory` | `location_disable` | `POST /sell/inventory/v1/location/{merchantLocationKey}/disable` | write | — | json_pointer |
| `inventory` | `location_enable` | `POST /sell/inventory/v1/location/{merchantLocationKey}/enable` | write | — | json_pointer |
| `inventory` | `location_get` | `GET /sell/inventory/v1/location/{merchantLocationKey}` | read | — | json_pointer |
| `inventory` | `location_list` | `GET /sell/inventory/v1/location` | read | next_url | json_pointer |
| `inventory` | `location_update` | `POST /sell/inventory/v1/location/{merchantLocationKey}/update_location_details` | write | — | json_pointer |
| `inventory` | `offer_create` | `POST /sell/inventory/v1/offer` | write | — | json_pointer |
| `inventory` | `offer_delete` | `DELETE /sell/inventory/v1/offer/{offerId}` | write | — | json_pointer |
| `inventory` | `offer_get` | `GET /sell/inventory/v1/offer/{offerId}` | read | — | json_pointer |
| `inventory` | `offer_group_publish` | `POST /sell/inventory/v1/offer/publish_by_inventory_item_group` | write | — | json_pointer |
| `inventory` | `offer_group_withdraw` | `POST /sell/inventory/v1/offer/withdraw_by_inventory_item_group` | write | — | json_pointer |
| `inventory` | `offer_list` | `GET /sell/inventory/v1/offer` | read | next_url | json_pointer |
| `inventory` | `offer_publish` | `POST /sell/inventory/v1/offer/{offerId}/publish` | write | — | json_pointer |
| `inventory` | `offer_replace` | `PUT /sell/inventory/v1/offer/{offerId}` | write | — | json_pointer |
| `inventory` | `offer_withdraw` | `POST /sell/inventory/v1/offer/{offerId}/withdraw` | write | — | json_pointer |
| `inventory` | `product_compatibility_delete` | `DELETE /sell/inventory/v1/inventory_item/{sku}/product_compatibility` | write | — | json_pointer |
| `inventory` | `product_compatibility_get` | `GET /sell/inventory/v1/inventory_item/{sku}/product_compatibility` | read | — | json_pointer |
| `inventory` | `product_compatibility_replace` | `PUT /sell/inventory/v1/inventory_item/{sku}/product_compatibility` | write | — | json_pointer |
| `listings` | `listing_compatibility_check` | `POST /buy/browse/v1/item/{item_id}/check_compatibility` | read | — | json_pointer |
| `listings` | `listing_get` | `GET /buy/browse/v1/item/{item_id}` | read | — | json_pointer |
| `listings` | `listing_get_by_legacy_id` | `GET /buy/browse/v1/item/get_item_by_legacy_id` | read | — | json_pointer |
| `listings` | `listing_get_many` | `GET /buy/browse/v1/item/` | read | — | json_pointer |
| `listings` | `listing_group_get` | `GET /buy/browse/v1/item/get_items_by_item_group` | read | — | json_pointer |
| `listings` | `listing_search` | `GET /buy/browse/v1/item_summary/search` | read | next_url | json_pointer |
| `listings` | `listing_search_by_image` | `POST /buy/browse/v1/item_summary/search_by_image` | read | next_url | json_pointer |
| `marketing` | `buyer_offer_send` | `POST /sell/negotiation/v1/send_offer_to_interested_buyers` | write | — | json_pointer |
| `marketing` | `listing_recommendation_find` | `POST /sell/recommendation/v1/find` | read | next_url | json_pointer |
| `marketing` | `offer_eligible_listing_list` | `GET /sell/negotiation/v1/find_eligible_items` | read | next_url | json_pointer |
| `messages` | `conversation_get` | `GET /commerce/message/v1/conversation/{conversation_id}` | read | next_url | json_pointer |
| `messages` | `conversation_list` | `GET /commerce/message/v1/conversation` | read | next_url | json_pointer |
| `messages` | `conversation_update` | `POST /commerce/message/v1/update_conversation` | write | — | json_pointer |
| `messages` | `message_send` | `POST /commerce/message/v1/send_message` | write | — | json_pointer |
| `metadata` | `automotive_policy_get` | `GET /sell/metadata/v1/marketplace/{marketplace_id}/get_automotive_parts_compatibility_policies` | read | — | json_pointer |
| `metadata` | `category_policy_get` | `GET /sell/metadata/v1/marketplace/{marketplace_id}/get_category_policies` | read | — | json_pointer |
| `metadata` | `classified_ad_policy_get` | `GET /sell/metadata/v1/marketplace/{marketplace_id}/get_classified_ad_policies` | read | — | json_pointer |
| `metadata` | `compatibility_multi_value_list` | `POST /sell/metadata/v1/compatibilities/get_multi_compatibility_property_values` | read | — | json_pointer |
| `metadata` | `compatibility_property_list` | `POST /sell/metadata/v1/compatibilities/get_compatibility_property_names` | read | — | json_pointer |
| `metadata` | `compatibility_search` | `POST /sell/metadata/v1/compatibilities/get_compatibilities_by_specification` | read | — | json_pointer |
| `metadata` | `compatibility_value_list` | `POST /sell/metadata/v1/compatibilities/get_compatibility_property_values` | read | — | json_pointer |
| `metadata` | `excluded_shipping_location_list` | `GET /sell/metadata/v1/shipping/marketplace/{marketplace_id}/get_exclude_shipping_locations` | read | — | json_pointer |
| `metadata` | `handling_time_list` | `GET /sell/metadata/v1/shipping/marketplace/{marketplace_id}/get_handling_times` | read | — | json_pointer |
| `metadata` | `hazardous_label_get` | `GET /sell/metadata/v1/marketplace/{marketplace_id}/get_hazardous_materials_labels` | read | — | json_pointer |
| `metadata` | `item_condition_policy_get` | `GET /sell/metadata/v1/marketplace/{marketplace_id}/get_item_condition_policies` | read | — | json_pointer |
| `metadata` | `listing_structure_policy_get` | `GET /sell/metadata/v1/marketplace/{marketplace_id}/get_listing_structure_policies` | read | — | json_pointer |
| `metadata` | `listing_type_policy_get` | `GET /sell/metadata/v1/marketplace/{marketplace_id}/get_listing_type_policies` | read | — | json_pointer |
| `metadata` | `marketplace_currency_get` | `GET /sell/metadata/v1/marketplace/{marketplace_id}/get_currencies` | read | — | json_pointer |
| `metadata` | `marketplace_return_policy_get` | `GET /sell/metadata/v1/marketplace/{marketplace_id}/get_return_policies` | read | — | json_pointer |
| `metadata` | `marketplace_shipping_policy_get` | `GET /sell/metadata/v1/marketplace/{marketplace_id}/get_shipping_policies` | read | — | json_pointer |
| `metadata` | `motors_policy_get` | `GET /sell/metadata/v1/marketplace/{marketplace_id}/get_motors_listing_policies` | read | — | json_pointer |
| `metadata` | `negotiated_price_policy_get` | `GET /sell/metadata/v1/marketplace/{marketplace_id}/get_negotiated_price_policies` | read | — | json_pointer |
| `metadata` | `producer_responsibility_policy_get` | `GET /sell/metadata/v1/marketplace/{marketplace_id}/get_extended_producer_responsibility_policies` | read | — | json_pointer |
| `metadata` | `product_compatibility_search` | `POST /sell/metadata/v1/compatibilities/get_product_compatibilities` | read | — | json_pointer |
| `metadata` | `regulatory_policy_get` | `GET /sell/metadata/v1/marketplace/{marketplace_id}/get_regulatory_policies` | read | — | json_pointer |
| `metadata` | `safety_label_get` | `GET /sell/metadata/v1/marketplace/{marketplace_id}/get_product_safety_labels` | read | — | json_pointer |
| `metadata` | `sales_tax_jurisdiction_list` | `GET /sell/metadata/v1/country/{countryCode}/sales_tax_jurisdiction` | read | — | json_pointer |
| `metadata` | `shipping_carrier_list` | `GET /sell/metadata/v1/shipping/marketplace/{marketplace_id}/get_shipping_carriers` | read | — | json_pointer |
| `metadata` | `shipping_location_list` | `GET /sell/metadata/v1/shipping/marketplace/{marketplace_id}/get_shipping_locations` | read | — | json_pointer |
| `metadata` | `shipping_service_list` | `GET /sell/metadata/v1/shipping/marketplace/{marketplace_id}/get_shipping_services` | read | — | json_pointer |
| `metadata` | `site_visibility_policy_get` | `GET /sell/metadata/v1/marketplace/{marketplace_id}/get_site_visibility_policies` | read | — | json_pointer |
| `orders` | `dispute_accept` | `POST /sell/fulfillment/v1/payment_dispute/{payment_dispute_id}/accept` | write | — | json_pointer |
| `orders` | `dispute_activity_list` | `GET /sell/fulfillment/v1/payment_dispute/{payment_dispute_id}/activity` | read | — | json_pointer |
| `orders` | `dispute_contest` | `POST /sell/fulfillment/v1/payment_dispute/{payment_dispute_id}/contest` | write | — | json_pointer |
| `orders` | `dispute_evidence_add` | `POST /sell/fulfillment/v1/payment_dispute/{payment_dispute_id}/add_evidence` | write | — | json_pointer |
| `orders` | `dispute_evidence_get` | `GET /sell/fulfillment/v1/payment_dispute/{payment_dispute_id}/fetch_evidence_content` | read | — | json_pointer |
| `orders` | `dispute_evidence_update` | `POST /sell/fulfillment/v1/payment_dispute/{payment_dispute_id}/update_evidence` | write | — | json_pointer |
| `orders` | `dispute_get` | `GET /sell/fulfillment/v1/payment_dispute/{payment_dispute_id}` | read | — | json_pointer |
| `orders` | `dispute_list` | `GET /sell/fulfillment/v1/payment_dispute_summary` | read | next_url | json_pointer |
| `orders` | `order_get` | `GET /sell/fulfillment/v1/order/{orderId}` | read | — | json_pointer |
| `orders` | `order_list` | `GET /sell/fulfillment/v1/order` | read | next_url | json_pointer |
| `orders` | `shipment_create` | `POST /sell/fulfillment/v1/order/{orderId}/shipping_fulfillment` | write | — | json_pointer |
| `orders` | `shipment_get` | `GET /sell/fulfillment/v1/order/{orderId}/shipping_fulfillment/{fulfillmentId}` | read | — | json_pointer |
| `orders` | `shipment_list` | `GET /sell/fulfillment/v1/order/{orderId}/shipping_fulfillment` | read | — | json_pointer |
| `store` | `store_category_create` | `POST /sell/stores/v1/store/categories` | write | — | json_pointer |
| `store` | `store_category_delete` | `DELETE /sell/stores/v1/store/categories/{category_id}` | write | — | json_pointer |
| `store` | `store_category_list` | `GET /sell/stores/v1/store/categories` | read | — | json_pointer |
| `store` | `store_category_move` | `POST /sell/stores/v1/store/categories/move_category` | write | — | json_pointer |
| `store` | `store_category_rename` | `PUT /sell/stores/v1/store/categories/{category_id}` | write | — | json_pointer |
| `store` | `store_get` | `GET /sell/stores/v1/store` | read | — | json_pointer |
| `store` | `store_task_get` | `GET /sell/stores/v1/store/tasks/{task_id}` | read | — | json_pointer |
| `store` | `store_task_list` | `GET /sell/stores/v1/store/tasks` | read | — | json_pointer |

Écrites à la main et gardées : `order_changes`, `price_quantity_update`, `service_check`, `stock_quantity_update`, `user_whoami`.

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `GET /commerce/taxonomy/v1/category_tree/{category_tree_id}/fetch_item_aspects` | archive entière de plusieurs dizaines de Mio, au-delà de la taille d'une réponse | réglages |
| `POST /commerce/message/v1/bulk_update_conversation` | lot dont les échecs sont comptés dans un 200 (updateFailureCount) : conversation_update, une conversation par appel | réglages |
| `POST /sell/account/v1/bulk_create_or_replace_sales_tax` | lot dont les refus sont rendus élément par élément dans un 200 ou un 207 : sales_tax_replace, une taxe par appel | réglages |
| `POST /sell/fulfillment/v1/order/{order_id}/issue_refund` | signature de chaque requête par une clé (vendeurs de l'Union européenne et du Royaume-Uni) : besoin signalé | réglages |
| `POST /sell/fulfillment/v1/payment_dispute/{payment_dispute_id}/upload_evidence_file` | envoi multipart à venir | réglages |
| `POST /sell/inventory/v1/bulk_create_offer` | lot dont les refus sont rendus élément par élément dans un 200 ou un 207 : offer_create, une offre par appel | réglages |
| `POST /sell/inventory/v1/bulk_create_or_replace_inventory_item` | lot dont les refus sont rendus élément par élément dans un 200 ou un 207 : inventory_item_replace, un article par appel | réglages |
| `POST /sell/inventory/v1/bulk_migrate_listing` | lot dont les refus sont rendus élément par élément dans un 200 ou un 207 | réglages |
| `POST /sell/inventory/v1/bulk_publish_offer` | lot dont les refus sont rendus élément par élément dans un 200 ou un 207 : offer_publish, une offre par appel | réglages |
| `POST /sell/inventory/v1/bulk_update_price_quantity` | écrite à la main (price_quantity_update, stock_quantity_update) : refus rendus élément par élément dans un 200 ou un 207 | réglages |

## Écarts depuis la génération précédente

Première génération (version `0.1.0`, spécification `2026-12-31`).

## Points à relire

- [x] `auth` : moyens session, oauth2_client_credentials : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai service_check ; « qui suis-je » absent
- [x] `effects` : POST /buy/browse/v1/item/{item_id}/check_compatibility : effet read imposé par les réglages ; POST /buy/browse/v1/item_summary/search_by_image : effet read imposé par les réglages ; POST /sell/inventory/v1/bulk_get_inventory_item : effet read imposé par les réglages ; POST /sell/inventory/v1/offer/get_listing_fees : effet read imposé par les réglages ; POST /sell/metadata/v1/compatibilities/get_compatibilities_by_specification : effet read imposé par les réglages ; POST /sell/metadata/v1/compatibilities/get_compatibility_property_names : effet read imposé par les réglages ; POST /sell/metadata/v1/compatibilities/get_compatibility_property_values : effet read imposé par les réglages ; POST /sell/metadata/v1/compatibilities/get_multi_compatibility_property_values : effet read imposé par les réglages ; POST /sell/metadata/v1/compatibilities/get_product_compatibilities : effet read imposé par les réglages ; POST /sell/recommendation/v1/find : effet read imposé par les réglages
- [x] `i18n` : clés lyxal_i18n connect.ebay.name, connect.ebay.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : buyer_offer_send.offered_items[].price.currency : règle currency_code déduite du nom ; dispute_accept.return_address.country : règle country_code_iso2 déduite du nom ; dispute_contest.return_address.country : règle country_code_iso2 déduite du nom ; fulfillment_policy_create.shipping_options[].insuranceFee.currency : règle currency_code déduite du nom ; fulfillment_policy_create.shipping_options[].packageHandlingCost.currency : règle currency_code déduite du nom ; fulfillment_policy_create.shipping_options[].shippingServices[].additionalShippingCost : objet de plus de 4 niveaux, taille sérialisée bornée ; fulfillment_policy_create.shipping_options[].shippingServices[].shipToLocations : objet de plus de 4 niveaux, taille sérialisée bornée ; fulfillment_policy_create.shipping_options[].shippingServices[].shippingCost : objet de plus de 4 niveaux, taille sérialisée bornée ; fulfillment_policy_create.shipping_options[].shippingServices[].surcharge : objet de plus de 4 niveaux, taille sérialisée bornée ; fulfillment_policy_replace.shipping_options[].insuranceFee.currency : règle currency_code déduite du nom ; fulfillment_policy_replace.shipping_options[].packageHandlingCost.currency : règle currency_code déduite du nom ; fulfillment_policy_replace.shipping_options[].shippingServices[].additionalShippingCost : objet de plus de 4 niveaux, taille sérialisée bornée ; fulfillment_policy_replace.shipping_options[].shippingServices[].shipToLocations : objet de plus de 4 niveaux, taille sérialisée bornée ; fulfillment_policy_replace.shipping_options[].shippingServices[].shippingCost : objet de plus de 4 niveaux, taille sérialisée bornée ; fulfillment_policy_replace.shipping_options[].shippingServices[].surcharge : objet de plus de 4 niveaux, taille sérialisée bornée ; inventory_item_replace.availability.shipToLocationAvailability.availabilityDistributions[].fulfillmentTime : objet de plus de 4 niveaux, taille sérialisée bornée ; listing_search_by_image.image : contenu de fichier en Base64, 4000000 caractères au plus (réglages [inputs] base64_content) ; location_create.location.address.country : règle country_code_iso2 déduite du nom ; location_create.phone : règle phone déduite du nom ; location_update.location.address.country : règle country_code_iso2 déduite du nom ; location_update.phone : règle phone déduite du nom ; offer_create.extended_producer_responsibility.ecoParticipationFee.currency : règle currency_code déduite du nom ; offer_create.listing_description : longueur admise 500000 (réglages [inputs.text_lengths]) ; offer_create.listing_policies.bestOfferTerms.autoAcceptPrice.currency : règle currency_code déduite du nom ; offer_create.listing_policies.bestOfferTerms.autoDeclinePrice.currency : règle currency_code déduite du nom ; offer_create.listing_policies.regionalProductCompliancePolicies.countryPolicies[].country : règle country_code_iso2 déduite du nom ; offer_create.listing_policies.regionalTakeBackPolicies.countryPolicies[].country : règle country_code_iso2 déduite du nom ; offer_create.listing_policies.shippingCostOverrides[].additionalShippingCost.currency : règle currency_code déduite du nom ; offer_create.listing_policies.shippingCostOverrides[].shippingCost.currency : règle currency_code déduite du nom ; offer_create.listing_policies.shippingCostOverrides[].surcharge.currency : règle currency_code déduite du nom ; offer_create.pricing_summary.auctionReservePrice.currency : règle currency_code déduite du nom ; offer_create.pricing_summary.auctionStartPrice.currency : règle currency_code déduite du nom ; offer_create.pricing_summary.minimumAdvertisedPrice.currency : règle currency_code déduite du nom ; offer_create.pricing_summary.originalRetailPrice.currency : règle currency_code déduite du nom ; offer_create.pricing_summary.price.currency : règle currency_code déduite du nom ; offer_create.regulatory.manufacturer.country : règle country_code_iso2 déduite du nom ; offer_create.regulatory.manufacturer.phone : règle phone déduite du nom ; offer_create.regulatory.responsiblePersons[].country : règle country_code_iso2 déduite du nom ; offer_create.regulatory.responsiblePersons[].phone : règle phone déduite du nom ; offer_replace.extended_producer_responsibility.ecoParticipationFee.currency : règle currency_code déduite du nom ; offer_replace.listing_description : longueur admise 500000 (réglages [inputs.text_lengths]) ; offer_replace.listing_policies.bestOfferTerms.autoAcceptPrice.currency : règle currency_code déduite du nom ; offer_replace.listing_policies.bestOfferTerms.autoDeclinePrice.currency : règle currency_code déduite du nom ; offer_replace.listing_policies.regionalProductCompliancePolicies.countryPolicies[].country : règle country_code_iso2 déduite du nom ; offer_replace.listing_policies.regionalTakeBackPolicies.countryPolicies[].country : règle country_code_iso2 déduite du nom ; offer_replace.listing_policies.shippingCostOverrides[].additionalShippingCost.currency : règle currency_code déduite du nom ; offer_replace.listing_policies.shippingCostOverrides[].shippingCost.currency : règle currency_code déduite du nom ; offer_replace.listing_policies.shippingCostOverrides[].surcharge.currency : règle currency_code déduite du nom ; offer_replace.pricing_summary.auctionReservePrice.currency : règle currency_code déduite du nom ; offer_replace.pricing_summary.auctionStartPrice.currency : règle currency_code déduite du nom ; offer_replace.pricing_summary.minimumAdvertisedPrice.currency : règle currency_code déduite du nom ; offer_replace.pricing_summary.originalRetailPrice.currency : règle currency_code déduite du nom ; offer_replace.pricing_summary.price.currency : règle currency_code déduite du nom ; offer_replace.regulatory.manufacturer.country : règle country_code_iso2 déduite du nom ; offer_replace.regulatory.manufacturer.phone : règle phone déduite du nom ; offer_replace.regulatory.responsiblePersons[].country : règle country_code_iso2 déduite du nom ; offer_replace.regulatory.responsiblePersons[].phone : règle phone déduite du nom ; payment_policy_create.deposit.amount.currency : règle currency_code déduite du nom ; payment_policy_replace.deposit.amount.currency : règle currency_code déduite du nom ; rate_table_list.country_code : règle country_code_iso2 déduite du nom ; sales_tax_delete.country_code : règle country_code_iso2 déduite du nom ; sales_tax_get.country_code : règle country_code_iso2 déduite du nom ; sales_tax_jurisdiction_list.country_code : règle country_code_iso2 déduite du nom ; sales_tax_list.country_code : règle country_code_iso2 déduite du nom ; sales_tax_replace.country_code : règle country_code_iso2 déduite du nom
- [x] `license` : licence de la spécification : eBay API License Agreement : non recopiées dans le dépôt (empreinte dans coverage.md)
- [x] `output` : 3 succès dont la description ne dit pas le contenu, rendus tels quels sauf une page HTML (output.format any) : store_category_create, store_category_delete, store_category_move ; category_suggestion_list : réponse entière (categoryTreeId, categoryTreeVersion à côté de categorySuggestions) ; compatibility_multi_value_list : réponse entière (metadataVersion à côté de compatibilities) ; compatibility_property_list : réponse entière (categoryId à côté de properties) ; compatibility_value_list : réponse entière (metadataVersion, propertyName à côté de propertyValues) ; custom_policy_list : réponse entière (href à côté de customPolicies) ; dispute_evidence_get : réponse binaire, rendue { size, content_type, content_base64 } ; fulfillment_policy_list : réponse entière (href à côté de fulfillmentPolicies) ; listing_compatibility_check : réponse entière (compatibilityStatus à côté de warnings) ; listing_get_many : réponse entière (warnings à côté de items) ; listing_group_get : réponse entière (commonDescriptions, warnings à côté de items) ; payment_policy_list : réponse entière (href à côté de paymentPolicies) ; payments_onboarding_get : réponse entière (onboardingStatus à côté de steps) ; product_compatibility_get : réponse entière (sku à côté de compatibleProducts) ; return_policy_get_by_name : réponse entière (description, extendedHolidayReturnsOffered, internationalOverride, marketplaceId, name, refundMethod… à côté de categoryTypes) ; return_policy_list : réponse entière (href à côté de returnPolicies) ; subscription_list : réponse entière (href à côté de subscriptions) ; traffic_report_get : réponse entière (dimensionMetadata, endDate, header, lastUpdatedDate, startDate, warnings à côté de records)
- [x] `pagination` : 2 listes sans maximum connu de taille de page, terminées sur une page vide : awaiting_feedback_list, feedback_list ; advertising_eligibility_get : liste sans pagination reconnue (none) ; category_aspect_list : liste sans pagination reconnue (none) ; category_compatibility_property_list : liste sans pagination reconnue (none) ; category_compatibility_value_list : liste sans pagination reconnue (none) ; compatibility_search : liste sans pagination reconnue (none) ; dispute_activity_list : liste sans pagination reconnue (none) ; excluded_shipping_location_list : liste sans pagination reconnue (none) ; expired_category_list : liste sans pagination reconnue (none) ; feedback_summary_get : liste sans pagination reconnue (none) ; handling_time_list : liste sans pagination reconnue (none) ; inventory_item_get_many : liste sans pagination reconnue (none) ; kyc_check_list : liste sans pagination reconnue (none) ; listing_fee_get : liste sans pagination reconnue (none) ; listing_location_list : liste sans pagination reconnue (none) ; product_compatibility_search : liste sans pagination reconnue (none) ; program_list : liste sans pagination reconnue (none) ; rate_table_list : liste sans pagination reconnue (none) ; sales_tax_jurisdiction_list : liste sans pagination reconnue (none) ; sales_tax_list : liste sans pagination reconnue (none) ; seller_standard_list : liste sans pagination reconnue (none) ; shipping_carrier_list : liste sans pagination reconnue (none) ; shipping_location_list : liste sans pagination reconnue (none) ; shipping_service_list : liste sans pagination reconnue (none) ; store_category_list : liste sans pagination reconnue (none) ; store_task_list : liste sans pagination reconnue (none)
- [x] `rate_limit` : débit non déclaré (documentation du service) et limites des réponses (4 Mio)
- [x] `scopes` : moyen oauth2_client_credentials : 1 portées offertes à l'autorisation (offered_scopes), exigées par aucune opération ; portées de Discovery lues comme des alternatives (une seule suffit) : une portée exigée par méthode, la première de [discovery] scope_order qu'elle accepte (sinon une portée de lecture pour une lecture, hors cloud-platform), les autres offertes à l'autorisation (offered_scopes)
- [x] `secrets` : champs au nom secret acceptés avec leur raison ([secrets.exceptions]) : redemptionCode
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : buyer_offer_send, dispute_accept, dispute_contest, dispute_evidence_add, dispute_evidence_update, feedback_leave, feedback_respond, fulfillment_policy_delete, inventory_item_delete, inventory_item_group_delete, listing_location_delete, location_delete, message_send, offer_delete, offer_group_publish, offer_group_withdraw, offer_publish, offer_withdraw, payment_policy_create, payment_policy_delete, payment_policy_replace, product_compatibility_delete, program_opt_in, program_opt_out, return_policy_delete, sales_tax_delete, shipment_create, store_category_delete
