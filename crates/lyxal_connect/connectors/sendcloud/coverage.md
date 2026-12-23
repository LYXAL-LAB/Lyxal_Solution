# Couverture du connecteur `sendcloud`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : 32 descriptions OpenAPI, version `3.0.0` (OpenAPI en 32 fichiers)
* Empreinte de la spécification : `sha256:3909ef60ffdaa8eb41c825ab1dbad18c7bc6b4ed1be4f0e035570b416a403a4a`
* Source : https://sendcloud.dev/llms.txt (liste des 34 descriptions OpenAPI de l'API v3, téléchargées le 2026-12-23 ; 32 recopiées sans modification)
* Licence de la spécification : Apache 2.0 (info.license de chaque description), recopiées avec le texte de la licence dans crates/lyxal_connect/specs/sendcloud/LICENSE
* Version du connecteur : `0.1.0`
* Opérations : 119 générées, 9 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `account` | `brand_get` | `GET /brands/{id}` | read | — | http_status |
| `account` | `brand_list` | `GET /brands` | read | link_header | http_status |
| `account` | `event_list` | `GET /events` | read | link_header | http_status |
| `account` | `organization_get` | `GET /organization` | read | — | http_status |
| `account` | `user_auth_metadata_get` | `GET /user/auth/metadata` | read | — | http_status |
| `addresses` | `saved_contact_create` | `POST /addresses/saved-contacts` | write | — | http_status |
| `addresses` | `saved_contact_delete` | `DELETE /addresses/saved-contacts/{id}` | write | — | http_status |
| `addresses` | `saved_contact_get` | `GET /addresses/saved-contacts/{id}` | read | — | http_status |
| `addresses` | `saved_contact_list` | `GET /addresses/saved-contacts` | read | link_header | http_status |
| `addresses` | `saved_contact_update` | `PATCH /addresses/saved-contacts/{id}` | write | — | http_status |
| `addresses` | `sender_address_get` | `GET /addresses/sender-addresses/{id}` | read | — | http_status |
| `addresses` | `sender_address_list` | `GET /addresses/sender-addresses` | read | link_header | http_status |
| `analytics` | `parcel_report_create` | `POST /reporting/parcels` | write | — | http_status |
| `analytics` | `parcel_report_get` | `GET /reporting/parcels/{report_id}` | read | — | http_status |
| `analytics` | `transit_time_carrier_list` | `GET /analytics/transit-times/carriers` | read | — | http_status |
| `analytics` | `transit_time_shipping_option_list` | `GET /analytics/transit-times/shipping-options` | read | — | http_status |
| `contracts` | `contract_delete` | `DELETE /contracts/{id}` | write | — | http_status |
| `contracts` | `contract_get` | `GET /contracts/{id}` | read | — | http_status |
| `contracts` | `contract_list` | `GET /contracts` | read | link_header | http_status |
| `contracts` | `contract_schema_list` | `GET /contracts/schemas` | read | — | http_status |
| `event_subscriptions` | `event_connection_delete` | `DELETE /event-subscriptions/connections/{id}` | write | — | http_status |
| `event_subscriptions` | `event_connection_get` | `GET /event-subscriptions/connections/{id}` | read | — | http_status |
| `event_subscriptions` | `event_connection_list` | `GET /event-subscriptions/connections` | read | — | http_status |
| `event_subscriptions` | `event_subscription_create` | `POST /event-subscriptions/subscriptions` | write | — | http_status |
| `event_subscriptions` | `event_subscription_delete` | `DELETE /event-subscriptions/subscriptions/{id}` | write | — | http_status |
| `event_subscriptions` | `event_subscription_get` | `GET /event-subscriptions/subscriptions/{id}` | read | — | http_status |
| `event_subscriptions` | `event_subscription_list` | `GET /event-subscriptions/subscriptions` | read | — | http_status |
| `event_subscriptions` | `event_subscription_test_send` | `POST /event-subscriptions/broadcast/test/{subscription_id}` | write | — | http_status |
| `event_subscriptions` | `event_subscription_update` | `PATCH /event-subscriptions/subscriptions/{id}` | write | — | http_status |
| `integrations` | `integration_delete` | `DELETE /integrations/{id}` | write | — | http_status |
| `integrations` | `integration_get` | `GET /integrations/{id}` | read | — | http_status |
| `integrations` | `integration_list` | `GET /integrations` | read | — | http_status |
| `integrations` | `integration_log_create` | `POST /integrations/{id}/logs` | write | — | http_status |
| `integrations` | `integration_log_list` | `GET /integrations/{id}/logs` | read | link_header | http_status |
| `integrations` | `integration_log_list_all` | `GET /integrations/logs` | read | link_header | http_status |
| `integrations` | `integration_update` | `PATCH /integrations/{id}` | write | — | http_status |
| `integrations` | `shop_order_status_list` | `GET /shop-order-statuses` | read | — | http_status |
| `integrations` | `shop_order_status_mapping_get` | `GET /shop-order-statuses/mapping` | read | — | http_status |
| `integrations` | `shop_order_status_mapping_set` | `POST /shop-order-statuses/mapping` | write | — | http_status |
| `integrations` | `shop_order_status_replace` | `POST /shop-order-statuses` | write | — | http_status |
| `invoices` | `exchange_rate_list` | `GET /exchange-rates` | read | link_header | http_status |
| `invoices` | `invoice_get` | `GET /invoices/{invoice_id}` | read | — | http_status |
| `invoices` | `invoice_item_get` | `GET /invoice-items/{invoice_item_id}` | read | — | http_status |
| `invoices` | `invoice_item_list` | `GET /invoice-items` | read | link_header | http_status |
| `invoices` | `invoice_list` | `GET /invoices` | read | link_header | http_status |
| `orders` | `order_batch_upsert` | `POST /orders` | write | — | http_status |
| `orders` | `order_delete` | `DELETE /orders/{id}` | write | — | http_status |
| `orders` | `order_get` | `GET /orders/{id}` | read | — | http_status |
| `orders` | `order_list` | `GET /orders` | read | link_header | http_status |
| `orders` | `order_update` | `PATCH /orders/{id}` | write | — | http_status |
| `parcels` | `parcel_document_bulk_get` | `GET /parcel-documents/{type}` | read | — | http_status |
| `parcels` | `parcel_document_get` | `GET /parcels/{id}/documents/{type}` | read | — | http_status |
| `parcels` | `parcel_status_list` | `GET /parcels/statuses` | read | — | http_status |
| `parcels` | `parcel_tracking_create` | `POST /parcels/tracking` | write | — | http_status |
| `parcels` | `parcel_tracking_get` | `GET /parcels/tracking/{tracking_number}` | read | — | http_status |
| `pickups` | `pickup_cancel` | `POST /pickups/{id}/cancel` | write | — | http_status |
| `pickups` | `pickup_create` | `POST /pickups` | write | — | http_status |
| `pickups` | `pickup_get` | `GET /pickups/{id}` | read | — | http_status |
| `pickups` | `pickup_list` | `GET /pickups` | read | link_header | http_status |
| `returns` | `return_cancel` | `PATCH /returns/{id}/cancel` | write | — | http_status |
| `returns` | `return_create` | `POST /returns` | write | — | http_status |
| `returns` | `return_create_sync` | `POST /returns/announce-synchronously` | write | — | http_status |
| `returns` | `return_get` | `GET /returns/{id}` | read | — | http_status |
| `returns` | `return_list` | `GET /returns` | read | — | http_status |
| `returns` | `return_validate` | `POST /returns/validate` | read | — | http_status |
| `service_points` | `service_point_check_availability` | `POST /service-points/{service_point_id}/check-availability` | read | — | http_status |
| `service_points` | `service_point_get` | `GET /service-points/{service_point_id}` | read | — | http_status |
| `service_points` | `service_point_list` | `GET /service-points` | read | — | http_status |
| `shipments` | `address_validate` | `POST /addresses/validate` | read | — | http_status |
| `shipments` | `deutsche_post_order_finalize` | `POST /carriers/dp/finalize-order` | write | — | http_status |
| `shipments` | `duties_and_taxes_calculate` | `POST /shipping/duties-and-taxes` | read | — | http_status |
| `shipments` | `order_label_create_async` | `POST /orders/create-labels-async` | write | — | http_status |
| `shipments` | `order_label_create_sync` | `POST /orders/create-label-sync` | write | — | http_status |
| `shipments` | `shipment_announce` | `POST /shipments/announce` | write | — | http_status |
| `shipments` | `shipment_announce_async` | `POST /shipments` | write | — | http_status |
| `shipments` | `shipment_announce_with_rules` | `POST /shipments/announce-with-shipping-rules` | write | — | http_status |
| `shipments` | `shipment_announce_with_rules_async` | `POST /shipments/create-with-shipping-rules` | write | — | http_status |
| `shipments` | `shipment_cancel` | `POST /shipments/{id}/cancel` | write | — | http_status |
| `shipments` | `shipment_get` | `GET /shipments/{id}` | read | — | http_status |
| `shipments` | `shipment_list` | `GET /shipments` | read | link_header | http_status |
| `shipments` | `shipment_return_portal_url_get` | `GET /shipments/{id}/return-portal-url` | read | — | http_status |
| `shipping_options` | `checkout_delivery_option_list` | `POST /checkout/delivery-options` | read | — | http_status |
| `shipping_options` | `shipping_option_list` | `POST /shipping-options` | read | — | http_status |
| `shipping_options` | `shipping_option_list_by_method` | `POST /compat/shipping-options` | read | — | http_status |
| `shipping_settings` | `cut_off_time_create` | `POST /operational-settings/cut-off-times` | write | — | http_status |
| `shipping_settings` | `cut_off_time_get` | `GET /operational-settings/cut-off-times/{cut_off_time_id}` | read | — | http_status |
| `shipping_settings` | `cut_off_time_list` | `GET /operational-settings/cut-off-times` | read | — | http_status |
| `shipping_settings` | `cut_off_time_update` | `PATCH /operational-settings/cut-off-times/{cut_off_time_id}` | write | — | http_status |
| `shipping_settings` | `shipping_default_list` | `GET /shipping-defaults` | read | — | http_status |
| `shipping_settings` | `shipping_default_update` | `PATCH /shipping-defaults` | write | — | http_status |
| `shipping_settings` | `shipping_rule_action_get` | `GET /shipping-rules/actions/{identifier}` | read | — | http_status |
| `shipping_settings` | `shipping_rule_action_list` | `GET /shipping-rules/actions` | read | — | http_status |
| `shipping_settings` | `shipping_rule_condition_get` | `GET /shipping-rules/conditions/{identifier}` | read | — | http_status |
| `shipping_settings` | `shipping_rule_condition_list` | `GET /shipping-rules/conditions` | read | — | http_status |
| `shipping_settings` | `shipping_rule_create` | `POST /shipping-rules/rules` | write | — | http_status |
| `shipping_settings` | `shipping_rule_delete` | `DELETE /shipping-rules/rules/{rule_id}` | write | — | http_status |
| `shipping_settings` | `shipping_rule_get` | `GET /shipping-rules/rules/{rule_id}` | read | — | http_status |
| `shipping_settings` | `shipping_rule_list` | `GET /shipping-rules/rules` | read | link_header | http_status |
| `shipping_settings` | `shipping_rule_operator_list` | `GET /shipping-rules/operators` | read | — | http_status |
| `shipping_settings` | `shipping_rule_reorder` | `POST /shipping-rules/rules/reorder` | write | — | http_status |
| `shipping_settings` | `shipping_rule_update` | `PATCH /shipping-rules/rules/{rule_id}` | write | — | http_status |
| `support` | `carrier_support_contact_create` | `POST /dsf/carrier-support-contacts` | write | — | http_status |
| `support` | `carrier_support_contact_delete` | `DELETE /dsf/carrier-support-contacts/{id}` | write | — | http_status |
| `support` | `carrier_support_contact_list` | `GET /dsf/carrier-support-contacts` | read | — | http_status |
| `support` | `carrier_support_contact_update` | `PATCH /dsf/carrier-support-contacts/{id}` | write | — | http_status |
| `support` | `claim_letter_create` | `POST /dsf/documents/generate/claim-letter` | write | — | http_status |
| `support` | `sales_invoice_create` | `POST /dsf/documents/generate/invoice` | write | — | http_status |
| `support` | `support_ticket_address_change_create` | `POST /dsf/tickets/address-change` | write | — | http_status |
| `support` | `support_ticket_damage_create` | `POST /dsf/tickets/damage` | write | — | http_status |
| `support` | `support_ticket_delay_create` | `POST /dsf/tickets/delay` | write | — | http_status |
| `support` | `support_ticket_get` | `GET /dsf/tickets/{ticket_id}` | read | — | http_status |
| `support` | `support_ticket_late_delivery_create` | `POST /dsf/tickets/late-delivery` | write | — | http_status |
| `support` | `support_ticket_list` | `GET /dsf/tickets` | read | page_number | http_status |
| `support` | `support_ticket_lost_create` | `POST /dsf/tickets/lost` | write | — | http_status |
| `support` | `support_ticket_not_received_create` | `POST /dsf/tickets/delivered-but-not-received` | write | — | http_status |
| `support` | `support_ticket_other_create` | `POST /dsf/tickets/other` | write | — | http_status |
| `support` | `support_ticket_requested_data_list` | `GET /dsf/tickets/requested-data` | read | page_number | http_status |
| `support` | `support_ticket_requested_data_submit` | `POST /dsf/tickets/requested-data` | write | — | http_status |
| `support` | `support_ticket_unjust_return_create` | `POST /dsf/tickets/unjust-return` | write | — | http_status |

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `GET /checkout/configurations/{configuration_id}/delivery-options` | dépréciée par la spécification | automatique |
| `PATCH /contracts/{id}` | identifiants du compte chez le transporteur en entrée (contract_data) : un secret ne passe jamais par l'entrée d'une opération | réglages |
| `PATCH /event-subscriptions/connections/{id}` | secret d'authentification de la destination en entrée (auth_config) : un secret ne passe jamais par l'entrée d'une opération | réglages |
| `POST /contracts` | identifiants du compte chez le transporteur en entrée (contract_data : champs libres de la connexion au transporteur) : un secret ne passe jamais par l'entrée d'une opération | réglages |
| `POST /dsf/files` | corps multipart/form-data : fonction propre ou encodeur à écrire à la main | automatique |
| `POST /event-subscriptions/connections` | secret d'authentification de la destination en entrée (auth_config : jeton, mot de passe ou clé d'API du point appelé) : un secret ne passe jamais par l'entrée d'une opération | réglages |
| `POST /event-subscriptions/connections/{id}/authorization` | parcours d'autorisation OAuth d'un service tiers (Klaviyo) mené par une personne dans son navigateur | réglages |
| `POST /fetch-shipping-options` | dépréciée par la spécification | automatique |
| `POST /shipments/documents` | corps multipart/form-data : fonction propre ou encodeur à écrire à la main | automatique |

## Écarts depuis la génération précédente

Version `0.1.0` (spécification `3.0.0`) : ajouts ou modifications compatibles.

## Points à relire

- [x] `auth` : moyens oauth2_client_credentials, basic : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai organization_get ; « qui suis-je » absent
- [x] `cases` : duties_and_taxes_calculate : entrées du cas fixées par les réglages (items, shipping_cost) ; parcel_tracking_create : entrées du cas fixées par les réglages (from_address, to_address) ; pickup_create : entrées du cas fixées par les réglages (body) ; saved_contact_create : entrées du cas fixées par les réglages (address_line2) ; textes d'exemple remplacés par des textes fictifs ([cases.replace]) : 20
- [x] `core` : règle manquante du Core (signalée au CTO, non ajoutée) : uuid en texte (la règle uuid du Core n'accepte qu'un UUID natif) : remplacé par regex
- [x] `effects` : POST /addresses/validate : effet read imposé par les réglages ; POST /checkout/delivery-options : effet read imposé par les réglages ; POST /compat/shipping-options : effet read imposé par les réglages ; POST /returns/validate : effet read imposé par les réglages ; POST /service-points/{service_point_id}/check-availability : effet read imposé par les réglages ; POST /shipping-options : effet read imposé par les réglages ; POST /shipping/duties-and-taxes : effet read imposé par les réglages
- [x] `excluded` : exclusions automatiques à confirmer (ou opérations à écrire à la main) : GET /checkout/configurations/{configuration_id}/delivery-options, POST /dsf/files, POST /fetch-shipping-options, POST /shipments/documents
- [x] `i18n` : clés lyxal_i18n connect.sendcloud.name, connect.sendcloud.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : address_validate.address.country_code : règle country_code_iso2 déduite du nom ; checkout_delivery_option_list.from_address : oneOf : forme la plus large (taille sérialisée bornée) ; checkout_delivery_option_list.to_address.country_code : règle country_code_iso2 déduite du nom ; claim_letter_create.currency_code : règle currency_code déduite du nom ; contract_list.country_code : règle country_code_iso2 déduite du nom ; duties_and_taxes_calculate.currency : règle currency_code déduite du nom ; duties_and_taxes_calculate.from_address.country_code : règle country_code_iso2 déduite du nom ; duties_and_taxes_calculate.items[].origin_country : règle country_code_iso2 déduite du nom ; duties_and_taxes_calculate.items[].price.currency : règle currency_code déduite du nom ; duties_and_taxes_calculate.shipping_cost.currency : règle currency_code déduite du nom ; duties_and_taxes_calculate.to_address.country_code : règle country_code_iso2 déduite du nom ; event_subscription_test_send.phase : anyOf : première forme retenue ; event_subscription_test_send.sub_status : anyOf : première forme retenue ; exchange_rate_list.from_currency : règle currency_code déduite du nom ; exchange_rate_list.to_currency : règle currency_code déduite du nom ; integration_log_create.request.headers : plusieurs types : forme la plus large ; integration_log_create.request.headers : plusieurs types déclarés, types admis contrôlés (forme non contrôlée) ; integration_log_create.request.payload : plusieurs types : forme la plus large ; integration_log_create.request.payload : plusieurs types déclarés, types admis contrôlés (forme non contrôlée) ; integration_log_create.response.body : plusieurs types : forme la plus large ; integration_log_create.response.body : plusieurs types déclarés, types admis contrôlés (forme non contrôlée) ; order_batch_upsert.body[].billing_address.country_code : règle country_code_iso2 déduite du nom ; order_batch_upsert.body[].customs_details.tax_numbers.importer_of_record[] : objet de plus de 4 niveaux, taille sérialisée bornée ; order_batch_upsert.body[].customs_details.tax_numbers.receiver[] : objet de plus de 4 niveaux, taille sérialisée bornée ; order_batch_upsert.body[].customs_details.tax_numbers.sender[] : objet de plus de 4 niveaux, taille sérialisée bornée ; order_batch_upsert.body[].order_details.order_items[] : objet de plus de 4 niveaux, taille sérialisée bornée ; order_batch_upsert.body[].payment_details.discount_granted.currency : règle currency_code déduite du nom ; order_batch_upsert.body[].payment_details.estimated_shipping_price.currency : règle currency_code déduite du nom ; order_batch_upsert.body[].payment_details.estimated_tax_price.currency : règle currency_code déduite du nom ; order_batch_upsert.body[].payment_details.freight_costs.currency : règle currency_code déduite du nom ; order_batch_upsert.body[].payment_details.insurance_costs.currency : règle currency_code déduite du nom ; order_batch_upsert.body[].payment_details.other_costs.currency : règle currency_code déduite du nom ; order_batch_upsert.body[].payment_details.subtotal_price.currency : règle currency_code déduite du nom ; order_batch_upsert.body[].payment_details.total_price.currency : règle currency_code déduite du nom ; order_batch_upsert.body[].service_point_details : oneOf : forme la plus large (taille sérialisée bornée) ; order_batch_upsert.body[].shipping_address.country_code : règle country_code_iso2 déduite du nom ; order_batch_upsert.body[].shipping_details.measurement.dimension : objet de plus de 4 niveaux, taille sérialisée bornée ; order_batch_upsert.body[].shipping_details.measurement.volume : objet de plus de 4 niveaux, taille sérialisée bornée ; order_batch_upsert.body[].shipping_details.measurement.weight : objet de plus de 4 niveaux, taille sérialisée bornée ; order_batch_upsert.body[].shipping_details.ship_with.properties : objet de plus de 4 niveaux, taille sérialisée bornée ; order_label_create_async.orders[].parcels[].dimensions : objet de plus de 4 niveaux, taille sérialisée bornée ; order_label_create_async.orders[].parcels[].parcel_items[] : objet de plus de 4 niveaux, taille sérialisée bornée ; order_label_create_async.orders[].parcels[].weight : objet de plus de 4 niveaux, taille sérialisée bornée ; order_label_create_sync.order : oneOf : forme la plus large (taille sérialisée bornée) ; order_update.billing_address.country_code : règle country_code_iso2 déduite du nom ; order_update.customs_details.tax_numbers.importer_of_record[].country_code : règle country_code_iso2 déduite du nom ; order_update.customs_details.tax_numbers.receiver[].country_code : règle country_code_iso2 déduite du nom ; order_update.customs_details.tax_numbers.sender[].country_code : règle country_code_iso2 déduite du nom ; order_update.order_details.order_items[].measurement.dimension : objet de plus de 4 niveaux, taille sérialisée bornée ; order_update.order_details.order_items[].measurement.volume : objet de plus de 4 niveaux, taille sérialisée bornée ; order_update.order_details.order_items[].measurement.weight : objet de plus de 4 niveaux, taille sérialisée bornée ; order_update.order_details.order_items[].total_price.currency : règle currency_code déduite du nom ; order_update.order_details.order_items[].unit_price.currency : règle currency_code déduite du nom ; order_update.payment_details.discount_granted.currency : règle currency_code déduite du nom ; order_update.payment_details.estimated_shipping_price.currency : règle currency_code déduite du nom ; order_update.payment_details.estimated_tax_price.currency : règle currency_code déduite du nom ; order_update.payment_details.freight_costs.currency : règle currency_code déduite du nom ; order_update.payment_details.insurance_costs.currency : règle currency_code déduite du nom ; order_update.payment_details.other_costs.currency : règle currency_code déduite du nom ; order_update.payment_details.subtotal_price.currency : règle currency_code déduite du nom ; order_update.payment_details.total_price.currency : règle currency_code déduite du nom ; order_update.service_point_details : oneOf : forme la plus large (taille sérialisée bornée) ; order_update.shipping_address.country_code : règle country_code_iso2 déduite du nom ; parcel_document_get : en-tête Accept non repris (réservé ou nom refusé) ; parcel_tracking_create.from_address.country_code : règle country_code_iso2 déduite du nom ; parcel_tracking_create.insurance.insured_value.currency : règle currency_code déduite du nom ; parcel_tracking_create.parcel_items[].origin_country : règle country_code_iso2 déduite du nom ; parcel_tracking_create.parcel_items[].price.currency : règle currency_code déduite du nom ; parcel_tracking_create.parcel_items[].price_per_item.currency : règle currency_code déduite du nom ; parcel_tracking_create.return_price.currency : règle currency_code déduite du nom ; parcel_tracking_create.ship_with : oneOf : forme la plus large (taille sérialisée bornée) ; parcel_tracking_create.shipment.order.total_order_price.currency : règle currency_code déduite du nom ; parcel_tracking_create.shipment.price.currency : règle currency_code déduite du nom ; parcel_tracking_create.to_address.country_code : règle country_code_iso2 déduite du nom ; return_create.customs_information.discount_granted.currency : règle currency_code déduite du nom ; return_create.customs_information.freight_costs.currency : règle currency_code déduite du nom ; return_create.customs_information.importer_of_record.country_code : règle country_code_iso2 déduite du nom ; return_create.customs_information.insurance_costs.currency : règle currency_code déduite du nom ; return_create.customs_information.other_costs.currency : règle currency_code déduite du nom ; return_create.customs_information.tax_numbers.importer_of_record[].country_code : règle country_code_iso2 déduite du nom ; return_create.customs_information.tax_numbers.receiver[].country_code : règle country_code_iso2 déduite du nom ; return_create.customs_information.tax_numbers.sender[].country_code : règle country_code_iso2 déduite du nom ; return_create.from_address.country_code : règle country_code_iso2 déduite du nom ; return_create.to_address.country_code : règle country_code_iso2 déduite du nom ; return_create.total_order_value.currency : règle currency_code déduite du nom ; return_create_sync.customs_information.discount_granted.currency : règle currency_code déduite du nom ; return_create_sync.customs_information.freight_costs.currency : règle currency_code déduite du nom ; return_create_sync.customs_information.importer_of_record.country_code : règle country_code_iso2 déduite du nom ; return_create_sync.customs_information.insurance_costs.currency : règle currency_code déduite du nom ; return_create_sync.customs_information.other_costs.currency : règle currency_code déduite du nom ; return_create_sync.customs_information.tax_numbers.importer_of_record[].country_code : règle country_code_iso2 déduite du nom ; return_create_sync.customs_information.tax_numbers.receiver[].country_code : règle country_code_iso2 déduite du nom ; return_create_sync.customs_information.tax_numbers.sender[].country_code : règle country_code_iso2 déduite du nom ; return_create_sync.from_address.country_code : règle country_code_iso2 déduite du nom ; return_create_sync.to_address.country_code : règle country_code_iso2 déduite du nom ; return_create_sync.total_order_value.currency : règle currency_code déduite du nom ; return_validate.customs_information.discount_granted.currency : règle currency_code déduite du nom ; return_validate.customs_information.freight_costs.currency : règle currency_code déduite du nom ; return_validate.customs_information.importer_of_record.country_code : règle country_code_iso2 déduite du nom ; return_validate.customs_information.insurance_costs.currency : règle currency_code déduite du nom ; return_validate.customs_information.other_costs.currency : règle currency_code déduite du nom ; return_validate.customs_information.tax_numbers.importer_of_record[].country_code : règle country_code_iso2 déduite du nom ; return_validate.customs_information.tax_numbers.receiver[].country_code : règle country_code_iso2 déduite du nom ; return_validate.customs_information.tax_numbers.sender[].country_code : règle country_code_iso2 déduite du nom ; return_validate.from_address.country_code : règle country_code_iso2 déduite du nom ; return_validate.to_address.country_code : règle country_code_iso2 déduite du nom ; return_validate.total_order_value.currency : règle currency_code déduite du nom ; sales_invoice_create.currency_code : règle currency_code déduite du nom ; saved_contact_create.country_code : règle country_code_iso2 déduite du nom ; saved_contact_update.country_code : règle country_code_iso2 déduite du nom ; service_point_list.country_code : règle country_code_iso2 déduite du nom ; shipment_announce.carrier_fields : oneOf : forme la plus large (taille sérialisée bornée) ; shipment_announce.from_address : oneOf : forme la plus large (taille sérialisée bornée) ; shipment_announce.parcels[].additional_insured_price.currency : règle currency_code déduite du nom ; shipment_announce.parcels[].carrier_fields : oneOf : forme la plus large (taille sérialisée bornée) ; shipment_announce.to_address.country_code : règle country_code_iso2 déduite du nom ; shipment_announce.to_service_point : anyOf : forme la plus large (taille sérialisée bornée) ; shipment_announce.total_order_price.currency : règle currency_code déduite du nom ; shipment_announce_async.carrier_fields : oneOf : forme la plus large (taille sérialisée bornée) ; shipment_announce_async.from_address : oneOf : forme la plus large (taille sérialisée bornée) ; shipment_announce_async.parcels[].additional_insured_price.currency : règle currency_code déduite du nom ; shipment_announce_async.parcels[].carrier_fields : oneOf : forme la plus large (taille sérialisée bornée) ; shipment_announce_async.to_address.country_code : règle country_code_iso2 déduite du nom ; shipment_announce_async.to_service_point : anyOf : forme la plus large (taille sérialisée bornée) ; shipment_announce_async.total_order_price.currency : règle currency_code déduite du nom ; shipment_announce_with_rules.carrier_fields : oneOf : forme la plus large (taille sérialisée bornée) ; shipment_announce_with_rules.from_address : oneOf : forme la plus large (taille sérialisée bornée) ; shipment_announce_with_rules.to_address.country_code : règle country_code_iso2 déduite du nom ; shipment_announce_with_rules.to_service_point : anyOf : forme la plus large (taille sérialisée bornée) ; shipment_announce_with_rules.total_order_price.currency : règle currency_code déduite du nom ; shipment_announce_with_rules_async.carrier_fields : oneOf : forme la plus large (taille sérialisée bornée) ; shipment_announce_with_rules_async.from_address : oneOf : forme la plus large (taille sérialisée bornée) ; shipment_announce_with_rules_async.parcels[].additional_insured_price.currency : règle currency_code déduite du nom ; shipment_announce_with_rules_async.parcels[].carrier_fields : oneOf : forme la plus large (taille sérialisée bornée) ; shipment_announce_with_rules_async.to_address.country_code : règle country_code_iso2 déduite du nom ; shipment_announce_with_rules_async.to_service_point : anyOf : forme la plus large (taille sérialisée bornée) ; shipment_announce_with_rules_async.total_order_price.currency : règle currency_code déduite du nom ; shipment_list.parcel_status : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; shipping_default_update.insurance : oneOf : forme la plus large (taille sérialisée bornée) ; shipping_option_list.from_address.country_code : règle country_code_iso2 déduite du nom ; shipping_option_list.from_country_code : règle country_code_iso2 déduite du nom ; shipping_option_list.to_address.country_code : règle country_code_iso2 déduite du nom ; shipping_option_list.to_country_code : règle country_code_iso2 déduite du nom ; shipping_option_list.to_service_point : anyOf : forme la plus large (taille sérialisée bornée) ; support_ticket_delay_create.contents_purchase_price.currency : règle currency_code déduite du nom ; support_ticket_delay_create.contents_sales_price.currency : règle currency_code déduite du nom ; support_ticket_requested_data_submit.sales_data[].currency : règle currency_code déduite du nom ; transit_time_carrier_list.from_country_code[] : règle country_code_iso2 déduite du nom ; transit_time_carrier_list.to_country_code[] : règle country_code_iso2 déduite du nom ; transit_time_shipping_option_list.from_country_code[] : règle country_code_iso2 déduite du nom ; transit_time_shipping_option_list.to_country_code[] : règle country_code_iso2 déduite du nom
- [x] `license` : licence de la spécification : Apache 2.0 (info.license de chaque description), recopiées avec le texte de la licence dans crates/lyxal_connect/specs/sendcloud/LICENSE
- [x] `output` : GET /parcel-documents/{type} : réponse binaire, rendue { size, content_type, content_base64 } ; GET /parcels/{id}/documents/{type} : réponse binaire, rendue { size, content_type, content_base64 }
- [x] `pagination` : address_validate : liste sans pagination reconnue (none) ; checkout_delivery_option_list : liste sans pagination reconnue (none) ; contract_schema_list : liste sans pagination reconnue (none) ; cut_off_time_list : liste sans pagination reconnue (none) ; event_connection_list : liste sans pagination reconnue (none) ; event_subscription_list : liste sans pagination reconnue (none) ; parcel_status_list : liste sans pagination reconnue (none) ; return_validate : liste sans pagination reconnue (none) ; shipping_option_list : liste sans pagination reconnue (none) ; shipping_rule_action_list : liste sans pagination reconnue (none) ; shipping_rule_operator_list : liste sans pagination reconnue (none) ; shop_order_status_list : liste sans pagination reconnue (none) ; transit_time_carrier_list : liste sans pagination reconnue (none) ; transit_time_shipping_option_list : liste sans pagination reconnue (none)
- [x] `polling` : déclencheurs polling proposés (opération de liste à réponse propre { items, cursor }, CONNECTORS.md §15) : support_ticket_list (created_after); invoice_item_list (created_after); shipment_list (updated_after)
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 1} (documentation du service) et limites des réponses (4 Mio)
- [x] `scopes` : moyen oauth2_client_credentials : 29 portées offertes à l'autorisation (offered_scopes), exigées par aucune opération
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : carrier_support_contact_delete, contract_delete, deutsche_post_order_finalize, event_connection_delete, event_subscription_delete, integration_delete, order_delete, order_label_create_async, order_label_create_sync, pickup_cancel, pickup_create, return_cancel, return_create, return_create_sync, saved_contact_delete, shipment_announce, shipment_announce_async, shipment_announce_with_rules, shipment_announce_with_rules_async, shipment_cancel, shipping_rule_delete
