# Couverture du connecteur `lightspeed_retail`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Lightspeed Retail X-Series, version `2026-10` (OpenAPI 3.1.0)
* Empreinte de la spécification : `sha256:a3736933163f6ebb68342177a708b54f818ad9cbff923517a63a8dc0a3422537`
* Source : https://x-series-api.lightspeedhq.com/reference (blocs OpenAPI de la référence, version 2026-10, lus le 2026-12-31)
* Licence de la spécification : aucune : non recopiée dans le dépôt (empreinte dans coverage.md)
* Version du connecteur : `0.1.0`
* Opérations : 194 générées, 22 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `account` | `audit_event_list` | `GET /auditlog_events` | read | offset_limit | http_status |
| `account` | `business_rule_create` | `POST /workflows/rules` | write | — | http_status |
| `account` | `business_rule_delete` | `DELETE /workflows/rules/{id}` | write | — | http_status |
| `account` | `business_rule_list` | `GET /workflows/rules` | read | — | http_status |
| `account` | `current_user_get` | `GET /user` | read | — | http_status |
| `account` | `custom_field_create` | `POST /workflows/custom_fields` | write | — | http_status |
| `account` | `custom_field_delete` | `DELETE /workflows/custom_fields/{id}` | write | — | http_status |
| `account` | `custom_field_list` | `GET /workflows/custom_fields` | read | — | http_status |
| `account` | `custom_field_update` | `PUT /workflows/custom_fields/{id}` | write | — | http_status |
| `account` | `custom_field_value_list` | `GET /workflows/custom_fields/values` | read | — | http_status |
| `account` | `custom_field_value_set` | `POST /workflows/custom_fields/values` | write | — | http_status |
| `account` | `retailer_get` | `GET /retailer` | read | — | http_status |
| `account` | `security_event_list` | `GET /security_events` | read | offset_limit | http_status |
| `account` | `user_delete` | `DELETE /users/{id}` | write | — | http_status |
| `account` | `user_get` | `GET /users/{id}` | read | — | http_status |
| `account` | `user_list` | `GET /users` | read | cursor_param | http_status |
| `account` | `user_sale_totals_get` | `GET /users/{id}/sale_totals` | read | — | http_status |
| `account` | `user_search` | `POST /users/bulk` | read | — | http_status |
| `account` | `user_session_delete` | `DELETE /users/{id}/sessions` | write | — | http_status |
| `credits` | `gift_card_by_id_get` | `GET /gift_cards/by_id/{id}` | read | — | http_status |
| `credits` | `gift_card_by_number_get` | `GET /gift_cards/by_number/{card_number}` | read | — | http_status |
| `credits` | `gift_card_by_number_void` | `DELETE /gift_cards/by_number/{card_number}` | write | — | http_status |
| `credits` | `gift_card_create` | `POST /gift_cards` | write | — | http_status |
| `credits` | `gift_card_list` | `GET /gift_cards` | read | cursor_param | http_status |
| `credits` | `gift_card_transaction_create` | `POST /gift_cards/{card_number}/transactions` | write | — | http_status |
| `credits` | `gift_card_transaction_get` | `GET /gift_cards/transactions/{transaction_id}` | read | — | http_status |
| `credits` | `gift_card_transaction_reverse` | `DELETE /gift_cards/transactions/{transaction_id}` | write | — | http_status |
| `credits` | `gift_card_void` | `DELETE /gift_cards/by_id/{id}` | write | — | http_status |
| `credits` | `store_credit_balance_get` | `GET /store_credits/{customer_id}/balance` | read | — | http_status |
| `credits` | `store_credit_balance_search` | `POST /store_credits/balances-bulk` | read | — | http_status |
| `credits` | `store_credit_bulk_create` | `POST /store_credits/bulk` | write | — | http_status |
| `credits` | `store_credit_get` | `GET /store_credits/{customer_id}` | read | — | http_status |
| `credits` | `store_credit_hold_create` | `POST /store_credits/{customer_id}/hold` | write | — | http_status |
| `credits` | `store_credit_hold_reverse` | `POST /store_credits/{customer_id}/hold/reverse` | write | — | http_status |
| `credits` | `store_credit_list` | `GET /store_credits` | read | offset_limit | http_status |
| `credits` | `store_credit_report_get` | `GET /store_credits/report` | read | — | http_status |
| `credits` | `store_credit_transaction_create` | `POST /store_credits/{customer_id}/transactions` | write | — | http_status |
| `customers` | `customer_address_create` | `POST /customers/{customer_id}/addresses` | write | — | http_status |
| `customers` | `customer_address_delete` | `DELETE /customers/{customer_id}/addresses/{address_id}` | write | — | http_status |
| `customers` | `customer_address_get` | `GET /customers/{customer_id}/addresses/{address_id}` | read | — | http_status |
| `customers` | `customer_address_list` | `GET /customers/{customer_id}/addresses` | read | — | http_status |
| `customers` | `customer_address_update` | `PUT /customers/{customer_id}/addresses/{address_id}` | write | — | http_status |
| `customers` | `customer_contact_channel_create` | `POST /customers/{customer_id}/contact_channels` | write | — | http_status |
| `customers` | `customer_contact_channel_default_set` | `POST /customers/{customer_id}/contact_channels/default` | write | — | http_status |
| `customers` | `customer_contact_channel_delete` | `DELETE /customers/{customer_id}/contact_channels/{contact_channel_id}` | write | — | http_status |
| `customers` | `customer_contact_channel_get` | `GET /customers/{customer_id}/contact_channels/{contact_channel_id}` | read | — | http_status |
| `customers` | `customer_contact_channel_list` | `GET /customers/{customer_id}/contact_channels` | read | — | http_status |
| `customers` | `customer_contact_channel_replace_all` | `PUT /customers/{customer_id}/contact_channels` | write | — | http_status |
| `customers` | `customer_contact_channel_update` | `PUT /customers/{customer_id}/contact_channels/{contact_channel_id}` | write | — | http_status |
| `customers` | `customer_create` | `POST /customers` | write | — | http_status |
| `customers` | `customer_delete` | `DELETE /customers/{id}` | write | — | http_status |
| `customers` | `customer_get` | `GET /customers/{id}` | read | — | http_status |
| `customers` | `customer_group_create` | `POST /customer_groups` | write | — | http_status |
| `customers` | `customer_group_customer_add` | `POST /customer_groups/{customer_group_id}/customers` | write | — | http_status |
| `customers` | `customer_group_customer_list` | `GET /customer_groups/{customer_group_id}/customers` | read | cursor_param | http_status |
| `customers` | `customer_group_customer_remove` | `DELETE /customer_groups/{customer_group_id}/customers` | write | — | http_status |
| `customers` | `customer_group_get` | `GET /customer_groups/{id}` | read | — | http_status |
| `customers` | `customer_group_list` | `GET /customer_groups` | read | cursor_param | http_status |
| `customers` | `customer_group_update` | `PUT /customer_groups/{id}` | write | — | http_status |
| `customers` | `customer_list` | `GET /customers` | read | cursor_param | http_status |
| `customers` | `customer_tax_bulk_update` | `POST /customer_taxes/bulk` | write | — | http_status |
| `customers` | `customer_tax_list` | `GET /customer_taxes` | read | cursor_param | http_status |
| `customers` | `customer_update` | `PUT /customers/{id}` | write | — | http_status |
| `customers` | `loyalty_adjustment_bulk_create` | `POST /loyalty/adjustments/bulk` | write | — | http_status |
| `fulfillments` | `fulfillment_fulfill` | `POST /fulfillments/{id}/fulfill` | write | — | http_status |
| `fulfillments` | `fulfillment_history_get` | `GET /fulfillments/{id}/history` | read | cursor_param | http_status |
| `fulfillments` | `fulfillment_list` | `GET /fulfillments` | read | page_number | http_status |
| `fulfillments` | `fulfillment_pack` | `POST /fulfillments/{id}/pack` | write | — | http_status |
| `fulfillments` | `fulfillment_pick` | `POST /fulfillments/{id}/pick` | write | — | http_status |
| `fulfillments` | `sale_fulfill` | `POST /fulfillments/fulfill` | write | — | http_status |
| `inventory` | `consignment_create` | `POST /consignments` | write | — | http_status |
| `inventory` | `consignment_delete` | `DELETE /consignments/{consignment_id}` | write | — | http_status |
| `inventory` | `consignment_get` | `GET /consignments/{consignment_id}` | read | — | http_status |
| `inventory` | `consignment_list` | `GET /consignments` | read | cursor_param | http_status |
| `inventory` | `consignment_product_bulk_update` | `POST /consignments/{consignment_id}/bulk` | write | — | http_status |
| `inventory` | `consignment_product_create` | `POST /consignments/{consignment_id}/products` | write | — | http_status |
| `inventory` | `consignment_product_delete` | `DELETE /consignments/{consignment_id}/products/{id}` | write | — | http_status |
| `inventory` | `consignment_product_list` | `GET /consignments/{consignment_id}/products` | read | cursor_param | http_status |
| `inventory` | `consignment_product_update` | `PUT /consignments/{consignment_id}/products/{id}` | write | — | http_status |
| `inventory` | `consignment_totals_get` | `GET /consignments/{consignment_id}/totals` | read | — | http_status |
| `inventory` | `consignment_update` | `PUT /consignments/{consignment_id}` | write | — | http_status |
| `inventory` | `custom_inventory_adjustment_reason_create` | `POST /custom_inventory_adjustment_reasons` | write | — | http_status |
| `inventory` | `custom_inventory_adjustment_reason_list` | `GET /custom_inventory_adjustment_reasons` | read | cursor_param | http_status |
| `inventory` | `custom_inventory_adjustment_reason_update` | `PUT /custom_inventory_adjustment_reasons/{custom-reason-id}` | write | — | http_status |
| `inventory` | `inventory_level_search` | `POST /inventory_levels` | read | — | http_status |
| `inventory` | `inventory_reorder_point_set` | `POST /inventory/reorder_points` | write | — | http_status |
| `inventory` | `inventory_search` | `POST /inventory` | read | — | http_status |
| `inventory` | `product_inventory_get` | `GET /inventory/{product_id}` | read | — | http_status |
| `inventory` | `product_inventory_level_get` | `GET /inventory_levels/{product_id}` | read | — | http_status |
| `inventory` | `purchase_order_delivery_line_item_list` | `GET /purchase_orders/{purchase_order_id}/deliveries/{delivery_id}/line_items` | read | cursor_param | http_status |
| `inventory` | `purchase_order_delivery_list` | `GET /purchase_orders/{purchase_order_id}/deliveries` | read | cursor_param | http_status |
| `inventory` | `purchase_order_get` | `GET /purchase_orders/{purchase_order_id}` | read | — | http_status |
| `inventory` | `purchase_order_line_item_list` | `GET /purchase_orders/{purchase_order_id}/line_items` | read | cursor_param | http_status |
| `inventory` | `purchase_order_list` | `GET /purchase_orders` | read | cursor_param | http_status |
| `inventory` | `serial_number_create` | `POST /serialnumbers` | write | — | http_status |
| `inventory` | `serial_number_delete` | `DELETE /serialnumbers/{id}` | write | — | http_status |
| `inventory` | `serial_number_get` | `GET /serialnumbers/{id}` | read | — | http_status |
| `inventory` | `serial_number_list` | `GET /serialnumbers` | read | cursor_param | http_status |
| `inventory` | `stock_adjustment_create` | `POST /stock_adjustments` | write | — | http_status |
| `inventory` | `stock_adjustment_list` | `GET /stock_adjustments` | read | cursor_param | http_status |
| `inventory` | `supplier_create` | `POST /suppliers` | write | — | http_status |
| `inventory` | `supplier_delete` | `DELETE /suppliers/{supplier_id}` | write | — | http_status |
| `inventory` | `supplier_get` | `GET /suppliers/{supplier_id}` | read | — | http_status |
| `inventory` | `supplier_list` | `GET /suppliers` | read | cursor_param | http_status |
| `inventory` | `supplier_update` | `PUT /suppliers/{supplier_id}` | write | — | http_status |
| `products` | `brand_create` | `POST /brands` | write | — | http_status |
| `products` | `brand_delete` | `DELETE /brands/{brand_id}` | write | — | http_status |
| `products` | `brand_get` | `GET /brands/{brand_id}` | read | — | http_status |
| `products` | `brand_list` | `GET /brands` | read | cursor_param | http_status |
| `products` | `brand_update` | `PUT /brands/{brand_id}` | write | — | http_status |
| `products` | `price_book_create` | `POST /price_books` | write | — | http_status |
| `products` | `price_book_entry_create` | `POST /price_books/{id}/products` | write | — | http_status |
| `products` | `price_book_entry_delete` | `DELETE /price_books/{id}/products` | write | — | http_status |
| `products` | `price_book_entry_list` | `GET /price_books/{id}/products` | read | offset_limit | http_status |
| `products` | `price_book_entry_replace` | `PUT /price_books/{id}/products` | write | — | http_status |
| `products` | `price_book_entry_update` | `PATCH /price_books/{id}/products` | write | — | http_status |
| `products` | `price_book_get` | `GET /price_books/{id}` | read | — | http_status |
| `products` | `price_book_list` | `GET /price_books` | read | cursor_param | http_status |
| `products` | `price_book_product_list` | `GET /price_book_products` | read | cursor_param | http_status |
| `products` | `price_book_update` | `PUT /price_books/{id}` | write | — | http_status |
| `products` | `product_category_bulk_delete` | `DELETE /product_categories/bulk` | write | — | http_status |
| `products` | `product_category_bulk_upsert` | `POST /product_categories/bulk` | write | — | http_status |
| `products` | `product_category_list` | `GET /product_categories` | read | cursor_param | http_status |
| `products` | `product_code_generate` | `POST /products/generate_product_codes` | write | — | http_status |
| `products` | `product_delete` | `DELETE /products/{id}` | write | — | http_status |
| `products` | `product_family_by_product_get` | `GET /products/{id}/family` | read | — | http_status |
| `products` | `product_family_create` | `POST /product_families` | write | — | http_status |
| `products` | `product_family_delete` | `DELETE /product_families/{id}` | write | — | http_status |
| `products` | `product_family_get` | `GET /product_families/{id}` | read | — | http_status |
| `products` | `product_family_image_delete` | `DELETE /product_families/{id}/images/{image_id}` | write | — | http_status |
| `products` | `product_family_product_add` | `POST /product_families/{id}/products` | write | — | http_status |
| `products` | `product_family_update` | `PATCH /product_families/{id}` | write | — | http_status |
| `products` | `product_get` | `GET /products/{id}` | read | — | http_status |
| `products` | `product_image_delete` | `DELETE /products/{id}/images/{image_id}` | write | — | http_status |
| `products` | `product_image_get` | `GET /product_images/{product_image_id}` | read | — | http_status |
| `products` | `product_image_position_set` | `PUT /product_images/{product_image_id}` | write | — | http_status |
| `products` | `product_list` | `GET /products` | read | cursor_param | http_status |
| `products` | `product_price_book_list` | `GET /products/{id}/price_book_products` | read | cursor_param | http_status |
| `products` | `product_type_get` | `GET /product_types/{id}` | read | — | http_status |
| `products` | `product_update` | `PATCH /products/{id}` | write | — | http_status |
| `products` | `tag_create` | `POST /tags` | write | — | http_status |
| `products` | `tag_delete` | `DELETE /tags/{tag_id}` | write | — | http_status |
| `products` | `tag_get` | `GET /tags/{tag_id}` | read | — | http_status |
| `products` | `tag_list` | `GET /tags` | read | cursor_param | http_status |
| `products` | `tag_update` | `PUT /tags/{tag_id}` | write | — | http_status |
| `products` | `variant_attribute_create` | `POST /variant_attributes` | write | — | http_status |
| `products` | `variant_attribute_delete` | `DELETE /variant_attributes/{attribute_id}` | write | — | http_status |
| `products` | `variant_attribute_get` | `GET /variant_attributes/{attribute_id}` | read | — | http_status |
| `products` | `variant_attribute_list` | `GET /variant_attributes` | read | — | http_status |
| `products` | `variant_attribute_update` | `PUT /variant_attributes/{attribute_id}` | write | — | http_status |
| `promotions` | `discount_compute` | `POST /discount` | read | — | http_status |
| `promotions` | `promo_code_bulk_delete` | `DELETE /promocode/bulk` | write | — | http_status |
| `promotions` | `promo_code_status_get` | `POST /promocode/bulk/active` | read | — | http_status |
| `promotions` | `promotion_create` | `POST /promotions` | write | — | http_status |
| `promotions` | `promotion_get` | `GET /promotions/{id}` | read | — | http_status |
| `promotions` | `promotion_list` | `GET /promotions` | read | offset_limit | http_status |
| `promotions` | `promotion_product_list` | `GET /promotions/{id}/products` | read | — | http_status |
| `promotions` | `promotion_promo_code_list` | `GET /promotions/{id}/promocodes` | read | — | http_status |
| `promotions` | `promotion_search` | `GET /promotions/search` | read | offset_limit | http_status |
| `promotions` | `promotion_update` | `PUT /promotions/{id}` | write | — | http_status |
| `sales` | `quote_get` | `GET /quotes/{id}` | read | — | http_status |
| `sales` | `quote_list` | `GET /quotes` | read | cursor_param | http_status |
| `sales` | `resource_search` | `GET /search` | read | offset_limit | http_status |
| `sales` | `sale_create` | `POST /sales` | write | — | http_status |
| `sales` | `sale_get` | `GET /sales/{id}` | read | — | http_status |
| `sales` | `sale_list` | `GET /sales` | read | cursor_param | http_status |
| `sales` | `sale_return` | `POST /sales/{id}/actions/return` | write | — | http_status |
| `sales` | `sale_update` | `PUT /sales/{id}` | write | — | http_status |
| `services` | `customer_service_item_list` | `GET /service_items/customer/{customer_id}` | read | cursor_param | http_status |
| `services` | `service_agenda_get` | `GET /services_agenda/outlet/{outlet_id}` | read | — | http_status |
| `services` | `service_create` | `POST /services` | write | — | http_status |
| `services` | `service_get` | `GET /services/{id}` | read | — | http_status |
| `services` | `service_list` | `GET /services` | read | cursor_param | http_status |
| `services` | `service_status_create` | `POST /service_statuses` | write | — | http_status |
| `services` | `service_status_delete` | `DELETE /service_statuses/{id}` | write | — | http_status |
| `services` | `service_status_get` | `GET /service_statuses/{id}` | read | — | http_status |
| `services` | `service_status_list` | `GET /service_statuses` | read | — | http_status |
| `services` | `service_status_update` | `PATCH /service_statuses/{id}` | write | — | http_status |
| `stores` | `button_layout_get` | `GET /button_layouts/{id}` | read | — | http_status |
| `stores` | `button_layout_list` | `GET /button_layouts` | read | cursor_param | http_status |
| `stores` | `channel_list` | `GET /channels` | read | cursor_param | http_status |
| `stores` | `outlet_get` | `GET /outlets/{id}` | read | — | http_status |
| `stores` | `outlet_list` | `GET /outlets` | read | cursor_param | http_status |
| `stores` | `outlet_tax_list` | `GET /outlet_taxes` | read | cursor_param | http_status |
| `stores` | `payment_type_list` | `GET /payment_types` | read | cursor_param | http_status |
| `stores` | `register_close` | `PUT /registers/{register_id}/actions/close` | write | — | http_status |
| `stores` | `register_get` | `GET /registers/{id}` | read | — | http_status |
| `stores` | `register_list` | `GET /registers` | read | cursor_param | http_status |
| `stores` | `register_open` | `PUT /registers/{register_id}/actions/open` | write | — | http_status |
| `stores` | `register_payments_summary_get` | `GET /registers/{id}/payments_summary` | read | — | http_status |
| `stores` | `shift_list` | `GET /shifts` | read | cursor_param | http_status |
| `stores` | `tax_create` | `POST /taxes` | write | — | http_status |
| `stores` | `tax_get` | `GET /taxes/{id}` | read | — | http_status |
| `stores` | `tax_list` | `GET /taxes` | read | cursor_param | http_status |

Écrites à la main et gardées : `account_whoami`, `sale_changes`.

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `DELETE /gift_cards/{card_number}` | dépréciée : gift_card_by_number_delete | réglages |
| `DELETE /webhooks/{id}` | les webhooks se gèrent dans Lightspeed | réglages |
| `DELETE /workflows/remote_rules/{id}` | les règles distantes se gèrent dans Lightspeed | réglages |
| `GET /channel_requests` | journal des requêtes brutes d'une boutique en ligne, en-têtes compris | réglages |
| `GET /channel_requests/{request_id}` | journal des requêtes brutes d'une boutique en ligne, en-têtes compris | réglages |
| `GET /channel_requests/{request_id}.txt` | journal des requêtes brutes d'une boutique en ligne, en-têtes compris | réglages |
| `GET /packing_slip/{pickListGroupID}` | page HTML à imprimer | réglages |
| `GET /partner/billing/subscriptions` | facturation d'une application du catalogue de Lightspeed, sans rapport avec le commerce | réglages |
| `GET /partner/billing/subscriptions/{subscription_id}` | facturation d'une application du catalogue de Lightspeed, sans rapport avec le commerce | réglages |
| `GET /partner/billing/token/{partner_subscription_token}` | prend un jeton d'abonnement dans l'adresse | réglages |
| `GET /product_types` | dépréciée : product_category_list | réglages |
| `GET /webhooks` | les webhooks se gèrent dans Lightspeed ; leur adresse porte la clé de réception | réglages |
| `GET /webhooks/{id}` | les webhooks se gèrent dans Lightspeed ; leur adresse porte la clé de réception | réglages |
| `GET /workflows/remote_rules` | rend des adresses appelées par la caisse, qui peuvent porter une clé | réglages |
| `POST /partial_packing_slip/{pickListGroupID}` | page HTML à imprimer | réglages |
| `POST /partner/billing/token` | rend un jeton d'abonnement | réglages |
| `POST /partner/billing/update-subscription/token` | rend un jeton d'abonnement | réglages |
| `POST /product_families/{id}/images` | fichier en multipart : non offert par ce connecteur | réglages |
| `POST /products/{id}/images` | fichier en multipart : non offert par ce connecteur | réglages |
| `POST /webhooks` | enverrait les ventes et les clients vers une adresse libre | réglages |
| `POST /workflows/remote_rules` | enverrait chaque vente en cours vers une adresse libre | réglages |
| `PUT /webhooks/{id}` | enverrait les ventes et les clients vers une adresse libre | réglages |

## Écarts depuis la génération précédente

Première génération (version `0.1.0`, spécification `2026-10`).

## Points à relire

- [x] `auth` : moyens oauth2_code, bearer : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai account_whoami ; « qui suis-je » account_whoami
- [x] `core` : règle manquante du Core (signalée au CTO, non ajoutée) : uuid en texte (la règle uuid du Core n'accepte qu'un UUID natif) : remplacé par regex
- [x] `effects` : POST /discount : effet read imposé par les réglages ; POST /inventory : effet read imposé par les réglages ; POST /inventory_levels : effet read imposé par les réglages ; POST /promocode/bulk/active : effet read imposé par les réglages ; POST /store_credits/balances-bulk : effet read imposé par les réglages ; POST /users/bulk : effet read imposé par les réglages
- [x] `i18n` : clés lyxal_i18n connect.lightspeed_retail.name, connect.lightspeed_retail.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : brand_list.before : non repris, contraire au curseur de la pagination ; button_layout_list.before : non repris, contraire au curseur de la pagination ; channel_list.before : non repris, contraire au curseur de la pagination ; consignment_list.before : non repris, contraire au curseur de la pagination ; consignment_product_list.before : non repris, contraire au curseur de la pagination ; custom_inventory_adjustment_reason_list.before : non repris, contraire au curseur de la pagination ; customer_address_create.country_code : règle country_code_iso2 déduite du nom ; customer_address_update.country_code : règle country_code_iso2 déduite du nom ; customer_group_customer_list.before : non repris, contraire au curseur de la pagination ; customer_group_list.before : non repris, contraire au curseur de la pagination ; customer_list.before : non repris, contraire au curseur de la pagination ; customer_tax_list.before : non repris, contraire au curseur de la pagination ; outlet_list.before : non repris, contraire au curseur de la pagination ; outlet_tax_list.before : non repris, contraire au curseur de la pagination ; paramètre includes[] non repris (réglages [inputs] query_omitted) ; payment_type_list.before : non repris, contraire au curseur de la pagination ; payment_type_list.currency : règle currency_code déduite du nom ; price_book_entry_list.page_size : 1000 au plus (réglages [inputs.maximums]) ; price_book_entry_list.page_size : valeur par défaut 100 (réglages [inputs.defaults]) ; price_book_list.before : non repris, contraire au curseur de la pagination ; price_book_product_list.before : non repris, contraire au curseur de la pagination ; product_price_book_list.before : non repris, contraire au curseur de la pagination ; purchase_order_delivery_line_item_list.before : non repris, contraire au curseur de la pagination ; purchase_order_delivery_list.before : non repris, contraire au curseur de la pagination ; purchase_order_line_item_list.before : non repris, contraire au curseur de la pagination ; purchase_order_list.before : non repris, contraire au curseur de la pagination ; register_list.before : non repris, contraire au curseur de la pagination ; sale_create.line_items[].pricing.adjustments[] : objet de plus de 4 niveaux, taille sérialisée bornée ; sale_create.service_fields.service_line_items[].attributes[] : objet de plus de 4 niveaux, taille sérialisée bornée ; sale_create.service_fields.service_line_items[].pricing.adjustments[] : objet de plus de 4 niveaux, taille sérialisée bornée ; sale_create.service_fields.service_line_items[].promotions[] : objet de plus de 4 niveaux, taille sérialisée bornée ; sale_create.service_fields.service_line_items[].tax_component[] : objet de plus de 4 niveaux, taille sérialisée bornée ; sale_list.before : non repris, contraire au curseur de la pagination ; sale_update.line_items[].pricing.adjustments[] : objet de plus de 4 niveaux, taille sérialisée bornée ; sale_update.service_fields.service_line_items[].attributes[] : objet de plus de 4 niveaux, taille sérialisée bornée ; sale_update.service_fields.service_line_items[].pricing.adjustments[] : objet de plus de 4 niveaux, taille sérialisée bornée ; sale_update.service_fields.service_line_items[].promotions[] : objet de plus de 4 niveaux, taille sérialisée bornée ; sale_update.service_fields.service_line_items[].tax_component[] : objet de plus de 4 niveaux, taille sérialisée bornée ; serial_number_list.before : non repris, contraire au curseur de la pagination ; shift_list.before : non repris, contraire au curseur de la pagination ; stock_adjustment_list.before : non repris, contraire au curseur de la pagination ; store_credit_hold_create.amount : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; supplier_list.before : non repris, contraire au curseur de la pagination ; tag_list.before : non repris, contraire au curseur de la pagination ; tax_list.before : non repris, contraire au curseur de la pagination ; user_list.before : non repris, contraire au curseur de la pagination
- [x] `license` : licence de la spécification : aucune : non recopiée dans le dépôt (empreinte dans coverage.md)
- [x] `output` : 3 succès dont la description ne dit pas le contenu, rendus tels quels sauf une page HTML (output.format any) : customer_group_customer_add, store_credit_hold_reverse, user_session_delete ; user_search : réponse entière (version à côté de data)
- [x] `pagination` : 5 listes sans maximum connu de taille de page, terminées sur une page vide : audit_event_list, promotion_list, promotion_search, security_event_list, store_credit_list ; business_rule_list : liste sans pagination reconnue (none) ; consignment_totals_get : liste sans pagination reconnue (none) ; custom_field_list : liste sans pagination reconnue (none) ; custom_field_value_list : liste sans pagination reconnue (none) ; customer_address_list : liste sans pagination reconnue (none) ; customer_contact_channel_list : liste sans pagination reconnue (none) ; promotion_promo_code_list : liste sans pagination reconnue (none) ; store_credit_balance_search : liste sans pagination reconnue (none) ; user_sale_totals_get : liste sans pagination reconnue (none) ; variant_attribute_list : liste sans pagination reconnue (none)
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 1} (documentation du service) et limites des réponses (4 Mio)
- [x] `scopes` : DELETE /consignments/{consignment_id} : 3 exigences alternatives, portées communes seules exigées ; DELETE /consignments/{consignment_id}/products/{id} : 3 exigences alternatives, portées communes seules exigées ; GET /product_categories : 2 exigences alternatives, portées communes seules exigées ; GET /search : 3 exigences alternatives, portées communes seules exigées ; POST /consignments : 3 exigences alternatives, portées communes seules exigées ; POST /consignments/{consignment_id}/bulk : 3 exigences alternatives, portées communes seules exigées ; POST /consignments/{consignment_id}/products : 3 exigences alternatives, portées communes seules exigées ; PUT /consignments/{consignment_id} : 3 exigences alternatives, portées communes seules exigées ; PUT /consignments/{consignment_id}/products/{id} : 3 exigences alternatives, portées communes seules exigées ; moyen oauth2_code : 3 portées offertes à l'autorisation (offered_scopes), exigées par aucune opération
- [x] `secrets` : champs au nom secret acceptés avec leur raison ([secrets.exceptions]) : id_token ; champs secrets retirés des réponses (output.redact) : configuration_url (1) ; entrées au nom secret acceptées avec leur raison ([secrets.inputs]) : fulfillment_details.shipping_address_token, payments.billing_address_token
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : brand_delete, business_rule_create, business_rule_delete, consignment_create, consignment_delete, consignment_product_bulk_update, consignment_product_create, consignment_product_delete, consignment_product_update, consignment_update, custom_field_delete, customer_address_delete, customer_contact_channel_delete, customer_delete, customer_group_customer_remove, customer_tax_bulk_update, fulfillment_fulfill, gift_card_by_number_void, gift_card_create, gift_card_transaction_create, gift_card_transaction_reverse, gift_card_void, loyalty_adjustment_bulk_create, price_book_create, price_book_entry_create, price_book_entry_delete, price_book_entry_replace, price_book_entry_update, price_book_update, product_category_bulk_delete, product_delete, product_family_delete, product_family_image_delete, product_family_update, product_image_delete, product_update, promo_code_bulk_delete, promotion_create, promotion_update, register_close, register_open, sale_create, sale_fulfill, sale_return, sale_update, serial_number_delete, service_status_delete, stock_adjustment_create, store_credit_bulk_create, store_credit_hold_create, store_credit_hold_reverse, store_credit_transaction_create, supplier_delete, tag_delete, tax_create, user_delete, user_session_delete, variant_attribute_delete
