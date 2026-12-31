# Couverture du connecteur `innovorder`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Innovorder, version `2026-12-23` (OpenAPI 3.0.3)
* Empreinte de la spécification : `sha256:07e2e629bee6111ba87c07b78cf8c436cd7c1f15ecfdfaae6f55c1e481bb01b8`
* Source : https://developers.innovorder.io/llms-full.txt (référence du 2026-12-23 lue le 2026-12-31, ramenée à OpenAPI depuis ses exemples)
* Licence de la spécification : aucune : non recopiée dans le dépôt (empreinte dans coverage.md)
* Version du connecteur : `0.1.0`
* Opérations : 137 générées, 303 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `customers` | `address_create` | `POST /customers/{customerId}/address` | write | — | json_pointer |
| `customers` | `address_list` | `GET /customers/{customerId}/addresses` | read | — | json_pointer |
| `customers` | `address_update` | `PUT /customers/{customerId}/address/{addressId}` | write | — | json_pointer |
| `customers` | `badge_create` | `POST /customers/{customerId}/badges` | write | — | json_pointer |
| `customers` | `badge_delete` | `DELETE /customers/{customerId}/badges/{badgeId}` | write | — | json_pointer |
| `customers` | `badge_update` | `PUT /customers/{customerId}/badges/{badgeId}` | write | — | json_pointer |
| `customers` | `balance_get` | `GET /customers/{customerId}/balance` | read | — | json_pointer |
| `customers` | `balance_history_list` | `GET /customers/{customerId}/balance_history` | read | offset_limit | json_pointer |
| `customers` | `balance_transaction_cancel` | `DELETE /transactions/{transactionId}` | write | — | json_pointer |
| `customers` | `balance_transaction_create` | `POST /transactions/ewallet` | write | — | json_pointer |
| `customers` | `balance_transaction_list` | `GET /transactions` | read | offset_limit | json_pointer |
| `customers` | `changed_customer_list` | `GET /brands/{brandId}/customers` | read | cursor_param | json_pointer |
| `customers` | `customer_create` | `POST /brands/{brandId}/customers` | write | — | json_pointer |
| `customers` | `customer_get` | `GET /customers/{customerId}` | read | — | json_pointer |
| `customers` | `customer_list` | `GET /customers` | read | — | json_pointer |
| `customers` | `customer_metadata_get` | `GET /brands/{brandId}/customers/{customerId}/metadata` | read | — | json_pointer |
| `customers` | `customer_restore` | `POST /customers/{customerId}/unarchive` | write | — | json_pointer |
| `customers` | `customer_update` | `PUT /customers/{customerId}` | write | — | json_pointer |
| `customers` | `guest_group_get` | `GET /guest_groups/{groupId}` | read | — | json_pointer |
| `customers` | `guest_group_list` | `GET /guest_groups` | read | — | json_pointer |
| `customers` | `loyalty_card_delete` | `DELETE /loyalty_cards/{loyaltyCardId}` | write | — | json_pointer |
| `customers` | `loyalty_card_get` | `GET /loyalty_cards/{loyaltyCardId}` | read | — | json_pointer |
| `customers` | `loyalty_card_list` | `GET /loyalty_cards` | read | offset_limit | json_pointer |
| `customers` | `pricing_rule_list` | `GET /pricing_rules` | read | — | json_pointer |
| `customers` | `transaction_reason_list` | `GET /transaction_reasons` | read | — | json_pointer |
| `guests` | `communication_create` | `POST /guest-app/admin/deployments/{deploymentId}/communications` | write | — | json_pointer |
| `guests` | `communication_get` | `GET /guest-app/admin/deployments/{deploymentId}/communications/{communicationId}` | read | — | json_pointer |
| `guests` | `communication_list` | `GET /guest-app/admin/deployments/{deploymentId}/communications` | read | cursor_param | json_pointer |
| `guests` | `communication_publish` | `POST /guest-app/admin/deployments/{deploymentId}/communications/{communicationId}/publication` | write | — | json_pointer |
| `guests` | `communication_update` | `PUT /guest-app/admin/deployments/{deploymentId}/communications/{communicationId}` | write | — | json_pointer |
| `guests` | `dish_rating_list` | `GET /guest-app/admin/restaurants/{restaurantId}/rating-details` | read | offset_limit | json_pointer |
| `guests` | `dish_rating_summary_list` | `GET /guest-app/admin/restaurants/{restaurantId}/rating-aggregates` | read | — | json_pointer |
| `menus` | `category_availability_set` | `PUT /availability/{menuId}/{channelId}/category/{categoryId}` | write | — | json_pointer |
| `menus` | `category_create` | `POST /menus/{menuId}/categories` | write | — | json_pointer |
| `menus` | `category_delete` | `DELETE /menus/{menuId}/categories/{categoryId}` | write | — | json_pointer |
| `menus` | `category_get` | `GET /menus/{menuId}/categories/{categoryId}` | read | — | json_pointer |
| `menus` | `category_list` | `GET /menus/{menuId}/categories` | read | offset_limit | json_pointer |
| `menus` | `category_order_set` | `PUT /menus/{menuId}/categories/layout` | write | — | json_pointer |
| `menus` | `category_product_add` | `POST /menus/{menuId}/categories/{categoryId}/products` | write | — | json_pointer |
| `menus` | `category_update` | `PUT /menus/{menuId}/categories/{categoryId}` | write | — | json_pointer |
| `menus` | `menu_content_get` | `GET /menus/{menuId}/hash_map` | read | — | json_pointer |
| `menus` | `menu_create` | `POST /v2/menus` | write | — | json_pointer |
| `menus` | `menu_delete` | `DELETE /menus/{menuId}` | write | — | json_pointer |
| `menus` | `menu_get` | `GET /menus/{menuId}` | read | — | json_pointer |
| `menus` | `menu_list` | `GET /v2/menus` | read | — | json_pointer |
| `menus` | `menu_publish` | `POST /v2/menus/{menuId}/channels/{channelId}/publish` | write | — | json_pointer |
| `menus` | `menu_update` | `PUT /v2/menus/{menuId}` | write | — | json_pointer |
| `menus` | `product_availability_set` | `PUT /availability/{menuId}/{channelId}/product/{productId}` | write | — | json_pointer |
| `menus` | `product_create` | `POST /menus/{menuId}/products` | write | — | json_pointer |
| `menus` | `product_delete` | `DELETE /menus/{menuId}/products/{signature}` | write | — | json_pointer |
| `menus` | `product_get` | `GET /menus/{menuId}/products/{signature}` | read | — | json_pointer |
| `menus` | `product_list` | `GET /menus/{menuId}/products` | read | offset_limit | json_pointer |
| `menus` | `product_quantity_set` | `PUT /menus/{menuId}/products/{signature}/quantity` | write | — | json_pointer |
| `menus` | `product_update` | `PUT /menus/{menuId}/products/{signature}` | write | — | json_pointer |
| `menus` | `sku_create` | `POST /brands/{brandId}/sku` | write | — | json_pointer |
| `menus` | `sku_list` | `GET /brands/{brandId}/sku` | read | — | json_pointer |
| `menus` | `sku_update` | `PATCH /brands/{brandId}/skus/{skuId}` | write | — | json_pointer |
| `menus` | `step_create` | `POST /menus/{menuId}/steps` | write | — | json_pointer |
| `menus` | `step_delete` | `DELETE /menus/{menuId}/steps/{signature}` | write | — | json_pointer |
| `menus` | `step_get` | `GET /menus/{menuId}/steps/{signature}` | read | — | json_pointer |
| `menus` | `step_list` | `GET /menus/{menuId}/steps` | read | offset_limit | json_pointer |
| `menus` | `step_update` | `PUT /menus/{menuId}/steps/{signature}` | write | — | json_pointer |
| `menus` | `tag_create` | `POST /menus/{menuId}/tags` | write | — | json_pointer |
| `menus` | `tag_delete` | `DELETE /menus/{menuId}/tags/{tagId}` | write | — | json_pointer |
| `menus` | `tag_get` | `GET /menus/{menuId}/tags/{tagId}` | read | — | json_pointer |
| `menus` | `tag_list` | `GET /menus/{menuId}/tags` | read | — | json_pointer |
| `menus` | `tag_update` | `PUT /menus/{menuId}/tags/{tagId}` | write | — | json_pointer |
| `orders` | `current_table_layout_get` | `GET /table_layout` | read | — | json_pointer |
| `orders` | `kitchen_display_get` | `GET /restaurants/{restaurantId}/kitchen_display` | read | — | json_pointer |
| `orders` | `kitchen_ticket_get` | `GET /v1/restaurants/{restaurantId}/tickets/{orderId}` | read | — | json_pointer |
| `orders` | `kitchen_ticket_list` | `GET /v1/restaurants/{restaurantId}/tickets` | read | — | json_pointer |
| `orders` | `order_cancel` | `POST /v1/orders/{orderPosId}/cancel-with-contra-entry` | write | — | json_pointer |
| `orders` | `order_create` | `POST /orders` | write | — | json_pointer |
| `orders` | `order_get` | `GET /v1/orders/{orderId}` | read | — | json_pointer |
| `orders` | `order_list` | `GET /v1/orders` | read | offset_limit | json_pointer |
| `orders` | `order_preview` | `POST /orders/preview` | write | — | json_pointer |
| `orders` | `room_get` | `GET /rooms/{roomUuid}` | read | — | json_pointer |
| `orders` | `table_layout_get` | `GET /table-layouts/{tableLayoutUuid}` | read | — | json_pointer |
| `orders` | `table_layout_list` | `GET /table-layouts` | read | — | json_pointer |
| `orders` | `table_session_list` | `GET /table_sessions` | read | — | json_pointer |
| `pricing` | `coupon_create` | `POST /promocodes` | write | — | json_pointer |
| `pricing` | `coupon_delete` | `DELETE /promocodes/{promocodeId}` | write | — | json_pointer |
| `pricing` | `coupon_list` | `GET /promocodes` | read | — | json_pointer |
| `pricing` | `coupon_update` | `PUT /promocodes/{promocodeId}` | write | — | json_pointer |
| `pricing` | `entrance_fee_get` | `GET /entrance_fees/{entranceFeeId}` | read | — | json_pointer |
| `pricing` | `entrance_fee_list` | `GET /brands/{brandId}/entrance_fees` | read | — | json_pointer |
| `pricing` | `grant_get` | `GET /grants/{grantId}` | read | — | json_pointer |
| `pricing` | `grant_list` | `GET /brands/{brandId}/grants` | read | — | json_pointer |
| `pricing` | `pricing_rule_get` | `GET /pricing_rules/{pricingRuleId}` | read | — | json_pointer |
| `reports` | `ereporting_closure_list` | `GET /v1/ereporting/closures` | read | — | json_pointer |
| `reports` | `ereporting_closure_order_list` | `GET /v1/ereporting/closures/{closureId}/orders` | read | cursor_param | json_pointer |
| `reports` | `ereporting_report_get` | `GET /v1/ereporting/reports` | read | — | json_pointer |
| `reports` | `treasury_report_get` | `GET /reports/treasury` | read | — | json_pointer |
| `reservations` | `reservation_list` | `GET /guest-app/reservations/admin/deployments/{deploymentId}/restaurants/{restaurantId}` | read | offset_limit | json_pointer |
| `reservations` | `reservation_rule_get` | `GET /guest-app/reservations/admin/deployments/{deploymentId}/restaurants/{restaurantId}/settings` | read | — | json_pointer |
| `reservations` | `reservation_rule_update` | `PUT /guest-app/reservations/admin/deployments/{deploymentId}/restaurants/{restaurantId}/settings` | write | — | json_pointer |
| `reservations` | `reservation_slot_create` | `POST /guest-app/reservations/admin/deployments/{deploymentId}/restaurants/{restaurantId}/slots` | write | — | json_pointer |
| `reservations` | `reservation_slot_delete` | `DELETE /guest-app/reservations/admin/deployments/{deploymentId}/restaurants/{restaurantId}/slots/{slotId}` | write | — | json_pointer |
| `reservations` | `reservation_slot_list` | `GET /guest-app/reservations/admin/deployments/{deploymentId}/restaurants/{restaurantId}/slots` | read | — | json_pointer |
| `reservations` | `reservation_slot_update` | `PUT /guest-app/reservations/admin/deployments/{deploymentId}/restaurants/{restaurantId}/slots/{slotId}` | write | — | json_pointer |
| `reservations` | `reservation_status_update` | `POST /guest-app/reservations/admin/deployments/{deploymentId}/restaurants/{restaurantId}/{reservationId}/actions` | write | — | json_pointer |
| `restaurants` | `brand_delivery_area_list` | `GET /areas/brand/{brandId}` | read | — | json_pointer |
| `restaurants` | `brand_get` | `GET /brands/{brandId}` | read | — | json_pointer |
| `restaurants` | `brand_legal_get` | `GET /brands/{brandId}/legal` | read | — | json_pointer |
| `restaurants` | `brand_list` | `GET /brand_groups/{brandGroupId}/brands` | read | — | json_pointer |
| `restaurants` | `brand_pickup_point_list` | `GET /brands/{brandId}/pickup_points` | read | — | json_pointer |
| `restaurants` | `brand_pickup_schedule_list` | `GET /brands/{brandId}/pickup_schedules` | read | — | json_pointer |
| `restaurants` | `brand_vat_rates_get` | `GET /api/v1/brands/{id}/vat-rates` | read | — | json_pointer |
| `restaurants` | `channel_list` | `GET /brands/{brandId}/channels` | read | — | json_pointer |
| `restaurants` | `consumption_mode_list` | `GET /consumption_modes` | read | — | json_pointer |
| `restaurants` | `external_id_list` | `GET /external_ids_mappings` | read | — | json_pointer |
| `restaurants` | `external_id_set` | `PUT /external_ids_mappings` | write | — | json_pointer |
| `restaurants` | `payment_configuration_get` | `GET /brands/{brandId}/payment_configuration` | read | — | json_pointer |
| `restaurants` | `payment_method_list` | `GET /payment_methods` | read | — | json_pointer |
| `restaurants` | `pickup_point_get` | `GET /pickup_points/{pickupPointId}` | read | — | json_pointer |
| `restaurants` | `pickup_point_update` | `PUT /pickup_points/{pickupPointId}` | write | — | json_pointer |
| `restaurants` | `pos_device_list` | `GET /pos_devices` | read | — | json_pointer |
| `restaurants` | `restaurant_delivery_area_list` | `GET /areas/restaurant/{restaurantId}` | read | — | json_pointer |
| `restaurants` | `restaurant_get` | `GET /restaurants/{restaurantId}` | read | — | json_pointer |
| `restaurants` | `restaurant_group_list` | `GET /brands/{brandId}/groups` | read | — | json_pointer |
| `restaurants` | `restaurant_legal_get` | `GET /restaurants/{restaurantId}/legal` | read | — | json_pointer |
| `restaurants` | `restaurant_list` | `GET /brands/{brandId}/restaurants` | read | — | json_pointer |
| `restaurants` | `restaurant_pickup_point_list` | `GET /restaurants/{restaurantId}/pickup_points` | read | — | json_pointer |
| `restaurants` | `restaurant_pickup_schedule_list` | `GET /restaurants/{restaurantId}/pickup_schedules` | read | — | json_pointer |
| `restaurants` | `restaurant_vat_rates_get` | `GET /api/v1/restaurants/{id}/vat-rates` | read | — | json_pointer |
| `restaurants` | `shift_create` | `POST /shifts` | write | — | json_pointer |
| `restaurants` | `shift_delete` | `DELETE /shifts/{shiftId}` | write | — | json_pointer |
| `restaurants` | `shift_get` | `GET /shifts/{shiftId}` | read | — | json_pointer |
| `restaurants` | `shift_list` | `GET /restaurants/{restaurantId}/shifts` | read | — | json_pointer |
| `restaurants` | `shift_update` | `PUT /shifts/{shiftId}` | write | — | json_pointer |
| `restaurants` | `till_day_status_get` | `GET /v1/restaurants/{restaurantId}/pos_shifts/{date}` | read | — | json_pointer |
| `stock` | `product_stock_history_get` | `GET /v2/restaurants/{restaurantId}/stock/movements/by-product/{productId}` | read | — | json_pointer |
| `stock` | `stock_delivery_create` | `POST /v2/restaurants/{restaurantId}/stock/deliveries` | write | — | json_pointer |
| `stock` | `stock_delivery_get` | `GET /v2/restaurants/{restaurantId}/stock/deliveries/{deliveryId}` | read | — | json_pointer |
| `stock` | `stock_delivery_list` | `GET /v2/restaurants/{restaurantId}/stock/deliveries` | read | — | json_pointer |
| `stock` | `stock_list` | `GET /v2/restaurants/{restaurantId}/stock` | read | cursor_param | json_pointer |
| `stock` | `stock_movement_list` | `GET /v2/restaurants/{restaurantId}/stock/movements` | read | cursor_param | json_pointer |

Écrites à la main et gardées : `account_whoami`, `order_changes`.

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `DELETE /areas/{areaId}/consumption_modes/{consumptionModeId}` | plan de salle, zones et horaires : à modifier dans Innovorder | réglages |
| `DELETE /brands/{brandId}/auto_raz` | remise à zéro ou transfert de soldes, sans retour possible | réglages |
| `DELETE /brands/{brandId}/customers/{customerId}/metadata` | corps et adresse contradictoires dans la référence | réglages |
| `DELETE /brands/{brandId}/customers/{customerId}/metadata/entries/{metadataId}` | corps et adresse contradictoires dans la référence | réglages |
| `DELETE /brands/{brandId}/promotional_banners/{promotionalBannerId}` | présentation des commandes en ligne et des bornes : à régler dans Innovorder | réglages |
| `DELETE /brands/{brandId}/rollback_last_raz` | remise à zéro ou transfert de soldes, sans retour possible | réglages |
| `DELETE /cards/{cardId}` | parcours de paiement d'un convive : hors d'un automatisme | réglages |
| `DELETE /carts/{cartId}` | parcours de paiement d'un convive : hors d'un automatisme | réglages |
| `DELETE /consumption_modes/{consumptionModeId}` | plan de salle, zones et horaires : à modifier dans Innovorder | réglages |
| `DELETE /cross-selling/{crossSellingId}` | présentation des commandes en ligne et des bornes : à régler dans Innovorder | réglages |
| `DELETE /entrance_fees/{entranceFeeId}` | subventions et droits d'admission : à régler dans Innovorder | réglages |
| `DELETE /grants/{grantId}` | subventions et droits d'admission : à régler dans Innovorder | réglages |
| `DELETE /guest-app/admin/deployments/{deploymentId}/domain` | mise en service de l'application des convives : à faire dans Innovorder | réglages |
| `DELETE /guest_groups` | détail propre à la restauration collective, non repris | réglages |
| `DELETE /library/brand/{imageId}` | images et parc de caisses : à gérer dans Innovorder | réglages |
| `DELETE /library/restaurant/{imageId}` | images et parc de caisses : à gérer dans Innovorder | réglages |
| `DELETE /loyalty_cards/{loyaltyCardId}/royalties` | détail propre à la restauration collective, non repris | réglages |
| `DELETE /pricing_rules/{pricingRuleId}` | subventions et droits d'admission : à régler dans Innovorder | réglages |
| `DELETE /promotional_banners/{promotionalBannerId}` | présentation des commandes en ligne et des bornes : à régler dans Innovorder | réglages |
| `DELETE /restaurants/{restaurantId}/pos_access/groups/{groupId}` | droits, codes et écrans des caisses : à gérer dans Innovorder | réglages |
| `DELETE /restaurants/{restaurantId}/pos_access/users/{userId}` | comptes et mots de passe du back-office | réglages |
| `DELETE /rooms/{roomUuid}` | plan de salle, zones et horaires : à modifier dans Innovorder | réglages |
| `DELETE /table-layouts/{tableLayoutUuid}` | plan de salle, zones et horaires : à modifier dans Innovorder | réglages |
| `DELETE /v1/loyalty/restaurants/{restaurantId}/config` | fidélité tenue par un tiers : clé du fournisseur, autorisation ou session de caisse | réglages |
| `DELETE /v2/menus/{menuId}/pos_layout_functions/{posLayoutFunctionId}` | droits, codes et écrans des caisses : à gérer dans Innovorder | réglages |
| `GET /api/v1/restaurants/{id}/operation-zones` | réglage ou journal interne de la plateforme | réglages |
| `GET /api/v1/vat-configuration` | réglage ou journal interne de la plateforme | réglages |
| `GET /areas/{areaUuid}/area_schedules` | aide à la saisie d'une commande en ligne | réglages |
| `GET /brand/{brandHash}/restaurants` | présentation des commandes en ligne et des bornes : à régler dans Innovorder | réglages |
| `GET /brand/{brandHash}/restaurants_families` | présentation des commandes en ligne et des bornes : à régler dans Innovorder | réglages |
| `GET /brand/{brandId}/brand_restaurant_families` | fiche légale et organisation de l'enseigne : à modifier dans Innovorder | réglages |
| `GET /brand/{brandId}/restaurants/closest` | ancienne forme : version 2 reprise | réglages |
| `GET /brand_groups/{brandId}/user` | rend le jeton d'une enseigne | réglages |
| `GET /brands/webordering-configuration/{brandHash}` | présentation des commandes en ligne et des bornes : à régler dans Innovorder | réglages |
| `GET /brands/{brandId}/active_students_entities` | détail propre à la restauration collective, non repris | réglages |
| `GET /brands/{brandId}/auto_raz` | remise à zéro ou transfert de soldes, sans retour possible | réglages |
| `GET /brands/{brandId}/customers/paymentTypes/{paymentType}/count` | détail propre à la restauration collective, non repris | réglages |
| `GET /brands/{brandId}/default_pricing_policy` | réglage ou journal interne de la plateforme | réglages |
| `GET /brands/{brandId}/enable_customer_email_domain_names_whitelisting` | présentation des commandes en ligne et des bornes : à régler dans Innovorder | réglages |
| `GET /brands/{brandId}/entrance_fees/list` | subventions et droits d'admission : à régler dans Innovorder | réglages |
| `GET /brands/{brandId}/ewallet-reloader` | écrans de recharge d'un convive | réglages |
| `GET /brands/{brandId}/ewallet_consumption_modes` | écrans de recharge d'un convive | réglages |
| `GET /brands/{brandId}/grants/list` | subventions et droits d'admission : à régler dans Innovorder | réglages |
| `GET /brands/{brandId}/last_raz` | remise à zéro ou transfert de soldes, sans retour possible | réglages |
| `GET /brands/{brandId}/loyalty` | fidélité tenue par un tiers : clé du fournisseur, autorisation ou session de caisse | réglages |
| `GET /brands/{brandId}/modules` | réglage ou journal interne de la plateforme | réglages |
| `GET /brands/{brandId}/operation-zone-status` | réglage ou journal interne de la plateforme | réglages |
| `GET /brands/{brandId}/promotional_banner_targets` | présentation des commandes en ligne et des bornes : à régler dans Innovorder | réglages |
| `GET /brands/{brandId}/promotional_banner_targets/cel_products` | présentation des commandes en ligne et des bornes : à régler dans Innovorder | réglages |
| `GET /brands/{brandId}/promotional_banners` | présentation des commandes en ligne et des bornes : à régler dans Innovorder | réglages |
| `GET /brands/{brandId}/promotional_banners_settings` | présentation des commandes en ligne et des bornes : à régler dans Innovorder | réglages |
| `GET /brands/{brandId}/raz_contact_email` | remise à zéro ou transfert de soldes, sans retour possible | réglages |
| `GET /brands/{brandId}/social_network` | présentation des commandes en ligne et des bornes : à régler dans Innovorder | réglages |
| `GET /brands/{brandId}/students_entities` | détail propre à la restauration collective, non repris | réglages |
| `GET /brands/{brandId}/whitelisted_customer_email_domain_names` | présentation des commandes en ligne et des bornes : à régler dans Innovorder | réglages |
| `GET /cards` | parcours de paiement d'un convive : hors d'un automatisme | réglages |
| `GET /cross-selling` | présentation des commandes en ligne et des bornes : à régler dans Innovorder | réglages |
| `GET /cross-selling/brands/{brandId}/products` | présentation des commandes en ligne et des bornes : à régler dans Innovorder | réglages |
| `GET /cross-selling/{crossSellingId}` | présentation des commandes en ligne et des bornes : à régler dans Innovorder | réglages |
| `GET /customers/export` | fichier envoyé ou rendu, ou adresse de téléchargement signée | réglages |
| `GET /customers/export/async` | fichier envoyé ou rendu, ou adresse de téléchargement signée | réglages |
| `GET /customers/{customerId}/activity` | détail propre à la restauration collective, non repris | réglages |
| `GET /customers/{customerId}/activity/{key}` | détail propre à la restauration collective, non repris | réglages |
| `GET /customers/{customerId}/activity/{key}/receipts/{receiptKey}` | fichier envoyé ou rendu, ou adresse de téléchargement signée | réglages |
| `GET /customers/{customerId}/balance_history/count` | détail propre à la restauration collective, non repris | réglages |
| `GET /customers/{customerId}/channel/{channelId}` | détail propre à la restauration collective, non repris | réglages |
| `GET /customers/{customerId}/disabled_badges` | détail propre à la restauration collective, non repris | réglages |
| `GET /customers/{customerId}/ewallet_automatic_reload` | détail propre à la restauration collective, non repris | réglages |
| `GET /customers/{customerId}/payment_daily_limit` | détail propre à la restauration collective, non repris | réglages |
| `GET /deliveries/restaurant/{restaurantId}` | aide à la saisie d'une commande en ligne | réglages |
| `GET /ewallet/reload/{provider}/app` | écrans de recharge d'un convive | réglages |
| `GET /guest-app/admin/deployments/{deploymentId}/domain` | mise en service de l'application des convives : à faire dans Innovorder | réglages |
| `GET /guest-app/admin/deployments/{deploymentId}/setup` | mise en service de l'application des convives : à faire dans Innovorder | réglages |
| `GET /guest-app/brands/{brandId}/status` | mise en service de l'application des convives : à faire dans Innovorder | réglages |
| `GET /guest-app/configuration` | mise en service de l'application des convives : à faire dans Innovorder | réglages |
| `GET /guest-app/deployments/{deploymentId}/communications` | écran du convive : jeton du convive exigé, que le compte d'intégration n'a pas | réglages |
| `GET /guest-app/deployments/{deploymentId}/history` | écran du convive : jeton du convive exigé, que le compte d'intégration n'a pas | réglages |
| `GET /guest-app/deployments/{deploymentId}/history/{entryId}` | écran du convive : jeton du convive exigé, que le compte d'intégration n'a pas | réglages |
| `GET /guest-app/deployments/{deploymentId}/history/{entryId}/receipts/{receiptId}` | écran du convive : jeton du convive exigé, que le compte d'intégration n'a pas | réglages |
| `GET /guest-app/deployments/{deploymentId}/restaurants` | écran du convive : jeton du convive exigé, que le compte d'intégration n'a pas | réglages |
| `GET /guest-app/ordering-handoff/{code}` | reçoit ou rend un jeton de session à usage unique | réglages |
| `GET /guest-app/reservations/deployments/{deploymentId}` | écran du convive : jeton du convive exigé, que le compte d'intégration n'a pas | réglages |
| `GET /guest-app/reservations/deployments/{deploymentId}/attempts/{attemptId}` | écran du convive : jeton du convive exigé, que le compte d'intégration n'a pas | réglages |
| `GET /guest-app/reservations/deployments/{deploymentId}/restaurants/{restaurantId}/slots` | écran du convive : jeton du convive exigé, que le compte d'intégration n'a pas | réglages |
| `GET /guest-app/reservations/deployments/{deploymentId}/{reservationId}` | écran du convive : jeton du convive exigé, que le compte d'intégration n'a pas | réglages |
| `GET /guest-app/restaurants/{restaurantId}/menus` | écran du convive : jeton du convive exigé, que le compte d'intégration n'a pas | réglages |
| `GET /guest-app/restaurants/{restaurantId}/ratings` | écran du convive : jeton du convive exigé, que le compte d'intégration n'a pas | réglages |
| `GET /guest-app/topups/{operationId}` | écran du convive : paiement par carte ou recharge, avec son jeton | réglages |
| `GET /guest-app/wallet/{deploymentId}/{provider}` | écran du convive : jeton du convive exigé, que le compte d'intégration n'a pas | réglages |
| `GET /history` | réglage ou journal interne de la plateforme | réglages |
| `GET /history/{historyId}` | réglage ou journal interne de la plateforme | réglages |
| `GET /library/brand/{brandId}` | images et parc de caisses : à gérer dans Innovorder | réglages |
| `GET /library/pos_devices/{posDeviceId}` | images et parc de caisses : à gérer dans Innovorder | réglages |
| `GET /library/restaurant/{restaurantId}` | images et parc de caisses : à gérer dans Innovorder | réglages |
| `GET /location/autocomplete` | aide à la saisie d'une commande en ligne | réglages |
| `GET /location/geocode` | aide à la saisie d'une commande en ligne | réglages |
| `GET /location/place_details` | aide à la saisie d'une commande en ligne | réglages |
| `GET /loyalty_cards/count` | détail propre à la restauration collective, non repris | réglages |
| `GET /loyalty_cards/validate` | détail propre à la restauration collective, non repris | réglages |
| `GET /menu_operations/{menuOperationId}/archived-menu/signed-url` | fichier envoyé ou rendu, ou adresse de téléchargement signée | réglages |
| `GET /menus` | ancienne forme : version 2 reprise | réglages |
| `GET /menus/restaurants` | ancienne forme : version 2 reprise | réglages |
| `GET /menus/{menuId}/export` | fichier envoyé ou rendu, ou adresse de téléchargement signée | réglages |
| `GET /menus/{menuId}/products-export` | fichier envoyé ou rendu, ou adresse de téléchargement signée | réglages |
| `GET /minimum_urssaf` | réglage ou journal interne de la plateforme | réglages |
| `GET /minimum_urssaf/current` | réglage ou journal interne de la plateforme | réglages |
| `GET /minimum_urssaf/{minimumUrssafId}` | réglage ou journal interne de la plateforme | réglages |
| `GET /multi-orders/{multiOrderId}` | parcours de paiement d'un convive : hors d'un automatisme | réglages |
| `GET /oauth/me` | écrite à la main : account_whoami | réglages |
| `GET /order_payments/{orderPaymentId}` | parcours de paiement d'un convive : hors d'un automatisme | réglages |
| `GET /order_pickup_points/orders/{orderId}` | autre forme de lecture d'une commande | réglages |
| `GET /order_pickup_points/pickup_points/{pickupPointId}` | autre forme de lecture d'une commande | réglages |
| `GET /order_pickup_points/{orderPickupPointId}` | autre forme de lecture d'une commande | réglages |
| `GET /orders/areas/{areaUuid}/count_by_schedules` | aide à la saisie d'une commande en ligne | réglages |
| `GET /orders/count_by_interval` | autre forme de lecture d'une commande | réglages |
| `GET /orders/schedule_availability` | aide à la saisie d'une commande en ligne | réglages |
| `GET /orders/summary/{exportType}` | fichier envoyé ou rendu, ou adresse de téléchargement signée | réglages |
| `GET /orders/tickets/export/count` | fichier envoyé ou rendu, ou adresse de téléchargement signée | réglages |
| `GET /orders/tickets/{orderId}` | fichier envoyé ou rendu, ou adresse de téléchargement signée | réglages |
| `GET /pos_devices/compliant_versions` | images et parc de caisses : à gérer dans Innovorder | réglages |
| `GET /pricing_rules/list` | subventions et droits d'admission : à régler dans Innovorder | réglages |
| `GET /pricing_rules/minimal` | subventions et droits d'admission : à régler dans Innovorder | réglages |
| `GET /pricing_rules/{pricingRuleId}/count_related_customers` | subventions et droits d'admission : à régler dans Innovorder | réglages |
| `GET /promotional_banners/brand/{brandId}/active/foodcourt` | présentation des commandes en ligne et des bornes : à régler dans Innovorder | réglages |
| `GET /promotional_banners/restaurant/{restaurantId}` | présentation des commandes en ligne et des bornes : à régler dans Innovorder | réglages |
| `GET /promotional_banners/restaurant/{restaurantId}/active` | présentation des commandes en ligne et des bornes : à régler dans Innovorder | réglages |
| `GET /report_generation` | fichier envoyé ou rendu, ou adresse de téléchargement signée | réglages |
| `GET /report_generation/{reportGenerationId}/signed-url` | fichier envoyé ou rendu, ou adresse de téléchargement signée | réglages |
| `GET /restaurants` | ancienne forme : version 2 reprise | réglages |
| `GET /restaurants/v2/list` | subventions et droits d'admission : à régler dans Innovorder | réglages |
| `GET /restaurants/{restaurantId}/attendance` | autre forme de lecture d'une commande | réglages |
| `GET /restaurants/{restaurantId}/modules` | réglage ou journal interne de la plateforme | réglages |
| `GET /restaurants/{restaurantId}/modules/{moduleId}` | réglage ou journal interne de la plateforme | réglages |
| `GET /restaurants/{restaurantId}/pos_access/groups` | droits, codes et écrans des caisses : à gérer dans Innovorder | réglages |
| `GET /restaurants/{restaurantId}/pos_access/groups/{groupId}` | droits, codes et écrans des caisses : à gérer dans Innovorder | réglages |
| `GET /restaurants/{restaurantId}/pos_access/roles` | droits, codes et écrans des caisses : à gérer dans Innovorder | réglages |
| `GET /restaurants/{restaurantId}/pos_access/roles/permissions` | droits, codes et écrans des caisses : à gérer dans Innovorder | réglages |
| `GET /restaurants/{restaurantId}/pos_access/roles/{roleId}` | droits, codes et écrans des caisses : à gérer dans Innovorder | réglages |
| `GET /restaurants/{restaurantId}/pos_access/users` | comptes et mots de passe du back-office | réglages |
| `GET /restaurants/{restaurantId}/pos_access/users/{userId}` | comptes et mots de passe du back-office | réglages |
| `GET /users` | comptes et mots de passe du back-office | réglages |
| `GET /users/{userId}/restaurants` | comptes et mots de passe du back-office | réglages |
| `GET /v1/ereporting/export` | mêmes chiffres que ereporting_report_get, en un fichier qui peut demander 150 secondes : au-delà du délai d'un appel (30 secondes) | réglages |
| `GET /v1/loyalty/brands/{brandId}/config` | fidélité tenue par un tiers : clé du fournisseur, autorisation ou session de caisse | réglages |
| `GET /v1/loyalty/brands/{brandId}/restaurants/{restaurantId}/oauth` | fidélité tenue par un tiers : clé du fournisseur, autorisation ou session de caisse | réglages |
| `GET /v1/loyalty/providers/{provider}/oauth/redirect` | fidélité tenue par un tiers : clé du fournisseur, autorisation ou session de caisse | réglages |
| `GET /v1/loyalty/restaurants/{restaurantId}/config` | fidélité tenue par un tiers : clé du fournisseur, autorisation ou session de caisse | réglages |
| `GET /v1/loyalty/restaurants/{restaurantId}/customers/{customerId}/member` | fidélité tenue par un tiers : clé du fournisseur, autorisation ou session de caisse | réglages |
| `GET /v1/loyalty/restaurants/{restaurantId}/customers/{externalId}/points` | fidélité tenue par un tiers : clé du fournisseur, autorisation ou session de caisse | réglages |
| `GET /v1/loyalty/restaurants/{restaurantId}/eligibility` | fidélité tenue par un tiers : clé du fournisseur, autorisation ou session de caisse | réglages |
| `GET /v1/loyalty/restaurants/{restaurantId}/programs` | fidélité tenue par un tiers : clé du fournisseur, autorisation ou session de caisse | réglages |
| `GET /v1/orders/payment-methods/manual-options` | parcours de paiement d'un convive : hors d'un automatisme | réglages |
| `GET /v1/orders/search` | autre forme de lecture d'une commande | réglages |
| `GET /v1/orders/uuid/{orderUuid}` | autre forme de lecture d'une commande | réglages |
| `GET /v1/orders/{orderId}/history` | réglage ou journal interne de la plateforme | réglages |
| `GET /v2/menus/operations` | traitement en lot, suivi à part dans Innovorder | réglages |
| `GET /v2/menus/{menuId}/pos_layout/groups/{parentPosLayoutItemId}` | droits, codes et écrans des caisses : à gérer dans Innovorder | réglages |
| `GET /v2/menus/{menuId}/pos_layout_functions` | droits, codes et écrans des caisses : à gérer dans Innovorder | réglages |
| `GET /v2/menus/{menuId}/pos_layout_functions/{posLayoutFunctionId}` | droits, codes et écrans des caisses : à gérer dans Innovorder | réglages |
| `GET /v2/restaurants/{restaurantId}/stock/deliveries/{deliveryId}/report` | fichier envoyé ou rendu, ou adresse de téléchargement signée | réglages |
| `GET /v2/restaurants/{restaurantId}/stock/settings` | réglage ou envoi en masse | réglages |
| `PATCH /brands/{brandId}/promotional_banners/{promotionalBannerId}/toggle` | présentation des commandes en ligne et des bornes : à régler dans Innovorder | réglages |
| `PATCH /menus/{menuId}/products` | traitement en lot, suivi à part dans Innovorder | réglages |
| `PATCH /promotional_banners/{promotionalBannerId}/restaurant/{restaurantId}/toggle` | présentation des commandes en ligne et des bornes : à régler dans Innovorder | réglages |
| `PATCH /promotional_banners/{promotionalBannerId}/toggle` | présentation des commandes en ligne et des bornes : à régler dans Innovorder | réglages |
| `PATCH /restaurants/{restaurantId}/pos_access/groups/{groupId}` | droits, codes et écrans des caisses : à gérer dans Innovorder | réglages |
| `PATCH /restaurants/{restaurantId}/pos_access/roles/{roleId}` | droits, codes et écrans des caisses : à gérer dans Innovorder | réglages |
| `PATCH /restaurants/{restaurantId}/pos_access/users/{userId}` | comptes et mots de passe du back-office | réglages |
| `POST /areas/restaurant/{restaurantId}` | plan de salle, zones et horaires : à modifier dans Innovorder | réglages |
| `POST /areas/{areaId}/consumption_modes/{consumptionModeId}` | plan de salle, zones et horaires : à modifier dans Innovorder | réglages |
| `POST /brand/{brandId}/brand_restaurant_families` | fiche légale et organisation de l'enseigne : à modifier dans Innovorder | réglages |
| `POST /brands/{brandId}/auto_raz` | remise à zéro ou transfert de soldes, sans retour possible | réglages |
| `POST /brands/{brandId}/customers/{customerId}/metadata` | corps et adresse contradictoires dans la référence | réglages |
| `POST /brands/{brandId}/customers/{customerId}/metadata/entries` | corps et adresse contradictoires dans la référence | réglages |
| `POST /brands/{brandId}/modules` | réglage ou journal interne de la plateforme | réglages |
| `POST /brands/{brandId}/promotional_banners` | présentation des commandes en ligne et des bornes : à régler dans Innovorder | réglages |
| `POST /brands/{brandId}/raz_contact_email` | remise à zéro ou transfert de soldes, sans retour possible | réglages |
| `POST /brands/{brandId}/raz_send_email` | remise à zéro ou transfert de soldes, sans retour possible | réglages |
| `POST /brands/{brandId}/skus/bulk_delete` | réglage ou envoi en masse | réglages |
| `POST /brands/{brandId}/social_network` | présentation des commandes en ligne et des bornes : à régler dans Innovorder | réglages |
| `POST /cards/v2` | parcours de paiement d'un convive : hors d'un automatisme | réglages |
| `POST /consumption_modes` | plan de salle, zones et horaires : à modifier dans Innovorder | réglages |
| `POST /cross-selling` | présentation des commandes en ligne et des bornes : à régler dans Innovorder | réglages |
| `POST /cross-selling/enabled/with-products` | présentation des commandes en ligne et des bornes : à régler dans Innovorder | réglages |
| `POST /cross-selling/{crossSellingId}/duplicate` | présentation des commandes en ligne et des bornes : à régler dans Innovorder | réglages |
| `POST /customers/import` | fichier envoyé ou rendu, ou adresse de téléchargement signée | réglages |
| `POST /customers/import_phoenix` | fichier envoyé ou rendu, ou adresse de téléchargement signée | réglages |
| `POST /customers/transactions` | crédit d'un solde repris par balance_transaction_create (POST /transactions/ewallet) | réglages |
| `POST /entrance_fees` | subventions et droits d'admission : à régler dans Innovorder | réglages |
| `POST /grants` | subventions et droits d'admission : à régler dans Innovorder | réglages |
| `POST /guest-app/admin/deployments/{deploymentId}/atlas-sync` | mise en service de l'application des convives : à faire dans Innovorder | réglages |
| `POST /guest-app/admin/deployments/{deploymentId}/domain/check` | mise en service de l'application des convives : à faire dans Innovorder | réglages |
| `POST /guest-app/atlas-session` | reçoit ou rend un jeton de session à usage unique | réglages |
| `POST /guest-app/cards` | écran du convive : paiement par carte ou recharge, avec son jeton | réglages |
| `POST /guest-app/custom-module-session` | reçoit ou rend un jeton de session à usage unique | réglages |
| `POST /guest-app/ordering-handoff` | reçoit ou rend un jeton de session à usage unique | réglages |
| `POST /guest-app/reservations` | écran du convive : jeton du convive exigé, que le compte d'intégration n'a pas | réglages |
| `POST /guest-app/reservations/deployments/{deploymentId}/{reservationId}/cancel` | écran du convive : jeton du convive exigé, que le compte d'intégration n'a pas | réglages |
| `POST /guest-app/reservations/public/{deploymentId}/{reservationId}/cancel` | reçoit ou rend un jeton de session à usage unique | réglages |
| `POST /guest-app/reservations/public/{deploymentId}/{reservationId}/view` | reçoit ou rend un jeton de session à usage unique | réglages |
| `POST /guest-app/sso` | reçoit ou rend un jeton de session à usage unique | réglages |
| `POST /guest-app/topups` | écran du convive : paiement par carte ou recharge, avec son jeton | réglages |
| `POST /guest-app/topups/{operationId}/resume` | écran du convive : paiement par carte ou recharge, avec son jeton | réglages |
| `POST /guest_groups` | détail propre à la restauration collective, non repris | réglages |
| `POST /guest_groups/import` | fichier envoyé ou rendu, ou adresse de téléchargement signée | réglages |
| `POST /library/brand/{brandId}` | images et parc de caisses : à gérer dans Innovorder | réglages |
| `POST /library/pos_devices/{posDeviceId}` | images et parc de caisses : à gérer dans Innovorder | réglages |
| `POST /library/restaurant/{restaurantId}` | images et parc de caisses : à gérer dans Innovorder | réglages |
| `POST /library/restaurants/{restaurantId}/pos_devices/dual_screen` | images et parc de caisses : à gérer dans Innovorder | réglages |
| `POST /menus` | ancienne forme : version 2 reprise | réglages |
| `POST /menus/copy_product` | traitement en lot, suivi à part dans Innovorder | réglages |
| `POST /menus/copy_product/validate` | traitement en lot, suivi à part dans Innovorder | réglages |
| `POST /menus/copy_step` | traitement en lot, suivi à part dans Innovorder | réglages |
| `POST /menus/copy_step/validate` | traitement en lot, suivi à part dans Innovorder | réglages |
| `POST /menus/import` | fichier envoyé ou rendu, ou adresse de téléchargement signée | réglages |
| `POST /menus/pricing_revaluation` | traitement en lot, suivi à part dans Innovorder | réglages |
| `POST /menus/{menuId}/duplicate` | traitement en lot, suivi à part dans Innovorder | réglages |
| `POST /menus/{menuId}/products/{signature}/duplicate` | traitement en lot, suivi à part dans Innovorder | réglages |
| `POST /menus/{menuId}/steps/convert` | traitement en lot, suivi à part dans Innovorder | réglages |
| `POST /menus/{menuId}/steps/{signature}/duplicate` | traitement en lot, suivi à part dans Innovorder | réglages |
| `POST /multi-orders` | parcours de paiement d'un convive : hors d'un automatisme | réglages |
| `POST /multi-orders/confirm` | parcours de paiement d'un convive : hors d'un automatisme | réglages |
| `POST /multi-orders/preview` | parcours de paiement d'un convive : hors d'un automatisme | réglages |
| `POST /multi-orders/receipt` | parcours de paiement d'un convive : hors d'un automatisme | réglages |
| `POST /oauth/login` | appel de connexion : fait par le moyen session | réglages |
| `POST /order_pickup_points` | autre forme de lecture d'une commande | réglages |
| `POST /orders/bulk` | réglage ou envoi en masse | réglages |
| `POST /orders/confirm` | parcours de paiement d'un convive : hors d'un automatisme | réglages |
| `POST /orders/confirm/adyen` | parcours de paiement d'un convive : hors d'un automatisme | réglages |
| `POST /orders/receipt` | réglage ou envoi en masse | réglages |
| `POST /orders/tickets/export` | fichier envoyé ou rendu, ou adresse de téléchargement signée | réglages |
| `POST /pricing_rules` | subventions et droits d'admission : à régler dans Innovorder | réglages |
| `POST /pricing_rules/import` | fichier envoyé ou rendu, ou adresse de téléchargement signée | réglages |
| `POST /promotional_banners/restaurant/{restaurantId}` | présentation des commandes en ligne et des bornes : à régler dans Innovorder | réglages |
| `POST /promotional_banners/{promotionalBannerId}/duplicate` | présentation des commandes en ligne et des bornes : à régler dans Innovorder | réglages |
| `POST /restaurants/kiosk/reload` | présentation des commandes en ligne et des bornes : à régler dans Innovorder | réglages |
| `POST /restaurants/{restaurantId}/modules` | réglage ou journal interne de la plateforme | réglages |
| `POST /restaurants/{restaurantId}/pickup_schedules` | plan de salle, zones et horaires : à modifier dans Innovorder | réglages |
| `POST /restaurants/{restaurantId}/pos_access/groups` | droits, codes et écrans des caisses : à gérer dans Innovorder | réglages |
| `POST /restaurants/{restaurantId}/pos_access/publish` | droits, codes et écrans des caisses : à gérer dans Innovorder | réglages |
| `POST /restaurants/{restaurantId}/pos_access/users` | comptes et mots de passe du back-office | réglages |
| `POST /rooms` | plan de salle, zones et horaires : à modifier dans Innovorder | réglages |
| `POST /table-layouts` | plan de salle, zones et horaires : à modifier dans Innovorder | réglages |
| `POST /table-layouts/{tableLayoutUuid}/publish` | plan de salle, zones et horaires : à modifier dans Innovorder | réglages |
| `POST /tracking/promotional_banner_event` | présentation des commandes en ligne et des bornes : à régler dans Innovorder | réglages |
| `POST /transactions/ewallet/transfer` | remise à zéro ou transfert de soldes, sans retour possible | réglages |
| `POST /users/manager` | comptes et mots de passe du back-office | réglages |
| `POST /v1/loyalty/deals/applicable` | dépréciée | réglages |
| `POST /v1/loyalty/pairing` | reçoit un mot de passe | réglages |
| `POST /v1/loyalty/promotions/applicable` | fidélité tenue par un tiers : clé du fournisseur, autorisation ou session de caisse | réglages |
| `POST /v1/loyalty/restaurants/{restaurantId}/cart/loyalty-data` | fidélité tenue par un tiers : clé du fournisseur, autorisation ou session de caisse | réglages |
| `POST /v1/loyalty/restaurants/{restaurantId}/cart/void` | fidélité tenue par un tiers : clé du fournisseur, autorisation ou session de caisse | réglages |
| `POST /v1/loyalty/restaurants/{restaurantId}/customers/{customerId}/enrollment` | fidélité tenue par un tiers : clé du fournisseur, autorisation ou session de caisse | réglages |
| `POST /v1/loyalty/restaurants/{restaurantId}/members/register` | fidélité tenue par un tiers : clé du fournisseur, autorisation ou session de caisse | réglages |
| `POST /v1/loyalty/restaurants/{restaurantId}/promocode` | fidélité tenue par un tiers : clé du fournisseur, autorisation ou session de caisse | réglages |
| `POST /v2/menus/{menuId}/pos_layout_functions` | droits, codes et écrans des caisses : à gérer dans Innovorder | réglages |
| `POST /v2/restaurants/{restaurantId}/stock/parse-delivery` | fichier envoyé ou rendu, ou adresse de téléchargement signée | réglages |
| `POST /v2/restaurants/{restaurantId}/stock/products/{productId}/raz` | remise à zéro ou transfert de soldes, sans retour possible | réglages |
| `POST /v2/restaurants/{restaurantId}/stock/raz` | remise à zéro ou transfert de soldes, sans retour possible | réglages |
| `PUT /api/v1/restaurants/{id}/operation-zones/{operationZoneId}/configure` | réglage ou journal interne de la plateforme | réglages |
| `PUT /brand/{brandId}/legal` | fiche légale et organisation de l'enseigne : à modifier dans Innovorder | réglages |
| `PUT /brand/{brandId}/restaurants/{restaurantId}` | fiche légale et organisation de l'enseigne : à modifier dans Innovorder | réglages |
| `PUT /brands/{brandId}` | fiche légale et organisation de l'enseigne : à modifier dans Innovorder | réglages |
| `PUT /brands/{brandId}/customers/loader` | exige un mot de passe pour le client créé | réglages |
| `PUT /brands/{brandId}/customers/{customerId}/metadata/entries/{metadataId}` | corps et adresse contradictoires dans la référence | réglages |
| `PUT /brands/{brandId}/default_pricing_policy` | réglage ou journal interne de la plateforme | réglages |
| `PUT /brands/{brandId}/enable_customer_email_domain_names_whitelisting` | présentation des commandes en ligne et des bornes : à régler dans Innovorder | réglages |
| `PUT /brands/{brandId}/options` | réglage ou journal interne de la plateforme | réglages |
| `PUT /brands/{brandId}/payment_configuration` | réglage des encaissements : à faire dans Innovorder | réglages |
| `PUT /brands/{brandId}/promotional_banners/{promotionalBannerId}` | présentation des commandes en ligne et des bornes : à régler dans Innovorder | réglages |
| `PUT /brands/{brandId}/promotional_banners_settings` | présentation des commandes en ligne et des bornes : à régler dans Innovorder | réglages |
| `PUT /brands/{brandId}/reset_transactions` | remise à zéro ou transfert de soldes, sans retour possible | réglages |
| `PUT /brands/{brandId}/reset_transactions/execute` | remise à zéro ou transfert de soldes, sans retour possible | réglages |
| `PUT /brands/{brandId}/social_network` | présentation des commandes en ligne et des bornes : à régler dans Innovorder | réglages |
| `PUT /brands/{brandId}/whitelisted_customer_email_domain_names` | présentation des commandes en ligne et des bornes : à régler dans Innovorder | réglages |
| `PUT /brands/{brandId}/{customerId}/reset_transactions` | remise à zéro ou transfert de soldes, sans retour possible | réglages |
| `PUT /consumption_modes/{consumptionModeId}` | plan de salle, zones et horaires : à modifier dans Innovorder | réglages |
| `PUT /cross-selling/{crossSellingId}` | présentation des commandes en ligne et des bornes : à régler dans Innovorder | réglages |
| `PUT /cross-selling/{crossSellingId}/status` | présentation des commandes en ligne et des bornes : à régler dans Innovorder | réglages |
| `PUT /customers/{customerId}/reset_password` | reçoit un mot de passe | réglages |
| `PUT /entrance_fees/{entranceFeeId}` | subventions et droits d'admission : à régler dans Innovorder | réglages |
| `PUT /ewallet/balance` | remise à zéro ou transfert de soldes, sans retour possible | réglages |
| `PUT /grants/{grantId}` | subventions et droits d'admission : à régler dans Innovorder | réglages |
| `PUT /guest-app/admin/deployments/{deploymentId}/domain` | mise en service de l'application des convives : à faire dans Innovorder | réglages |
| `PUT /guest-app/occurrences/{occurrenceId}/rating` | écran du convive : jeton du convive exigé, que le compte d'intégration n'a pas | réglages |
| `PUT /guest_groups` | détail propre à la restauration collective, non repris | réglages |
| `PUT /library/brand/{imageId}` | images et parc de caisses : à gérer dans Innovorder | réglages |
| `PUT /library/restaurant/{imageId}` | images et parc de caisses : à gérer dans Innovorder | réglages |
| `PUT /menus/{menuId}` | ancienne forme : version 2 reprise | réglages |
| `PUT /order_payments/{orderPaymentId}` | parcours de paiement d'un convive : hors d'un automatisme | réglages |
| `PUT /payment_methods` | réglage des encaissements : à faire dans Innovorder | réglages |
| `PUT /pricing_rules/{pricingRuleId}` | subventions et droits d'admission : à régler dans Innovorder | réglages |
| `PUT /promotional_banners/{promotionalBannerId}` | présentation des commandes en ligne et des bornes : à régler dans Innovorder | réglages |
| `PUT /restaurants/{restaurantId}/legal` | fiche légale et organisation de l'enseigne : à modifier dans Innovorder | réglages |
| `PUT /restaurants/{restaurantId}/shifts_closure_hour` | fiche légale et organisation de l'enseigne : à modifier dans Innovorder | réglages |
| `PUT /rooms/{roomUuid}` | plan de salle, zones et horaires : à modifier dans Innovorder | réglages |
| `PUT /table-layouts/{tableLayoutUuid}` | plan de salle, zones et horaires : à modifier dans Innovorder | réglages |
| `PUT /users/{userId}` | comptes et mots de passe du back-office | réglages |
| `PUT /users/{userId}/restaurants/bulk` | comptes et mots de passe du back-office | réglages |
| `PUT /v1/loyalty/restaurants/{restaurantId}/config` | fidélité tenue par un tiers : clé du fournisseur, autorisation ou session de caisse | réglages |
| `PUT /v2/menus/{menuId}/pos_layout` | droits, codes et écrans des caisses : à gérer dans Innovorder | réglages |
| `PUT /v2/menus/{menuId}/pos_layout_functions/{posLayoutFunctionId}` | droits, codes et écrans des caisses : à gérer dans Innovorder | réglages |
| `PUT /v2/restaurants/{restaurantId}/stock/settings` | réglage ou envoi en masse | réglages |

## Écarts depuis la génération précédente

Première génération (version `0.1.0`, spécification `2026-12-23`).

## Points à relire

- [x] `auth` : moyens session : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai account_whoami ; « qui suis-je » account_whoami
- [x] `cases` : order_cancel : entrées du cas fixées par les réglages (cancellation_reason, cancellation_reason_description) ; textes d'exemple remplacés par des textes fictifs ([cases.replace]) : 1
- [x] `core` : règle manquante du Core (signalée au CTO, non ajoutée) : uuid en texte (la règle uuid du Core n'accepte qu'un UUID natif) : remplacé par regex
- [x] `i18n` : clés lyxal_i18n connect.innovorder.name, connect.innovorder.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : POST /brands/{brandId}/customers : propriétés du corps non reprises (réglages [inputs.body_omitted]) : confirmPassword, password ; order_create.cart[].steps[].products[] : objet de plus de 4 niveaux, taille sérialisée bornée ; order_list.limit : valeur par défaut 100 (réglages [inputs.defaults]) ; order_list.offset : texte de la spécification lu comme un entier (réglages [inputs] integers) ; order_list.phone_number : règle phone déduite du nom ; treasury_report_get.export_json : valeur par défaut true (réglages [inputs.defaults])
- [x] `license` : licence de la spécification : aucune : non recopiée dans le dépôt (empreinte dans coverage.md)
- [x] `output` : 10 succès dont la description ne dit pas le contenu, rendus tels quels sauf une page HTML (output.format any) : communication_publish, communication_update, dish_rating_summary_list, reservation_rule_get, reservation_rule_update, reservation_slot_create, reservation_slot_delete, reservation_slot_list, reservation_slot_update, reservation_status_update ; ereporting_closure_list : réponse entière (date à côté de closures)
- [x] `pagination` : 6 listes sans maximum connu de taille de page, terminées sur une page vide : balance_history_list, balance_transaction_list, category_list, loyalty_card_list, product_list, step_list ; address_list : liste sans pagination reconnue (none) ; brand_pickup_point_list : liste sans pagination reconnue (none) ; consumption_mode_list : liste sans pagination reconnue (none) ; coupon_list : liste sans pagination reconnue (none) ; customer_metadata_get : liste sans pagination reconnue (none) ; entrance_fee_list : liste sans pagination reconnue (none) ; grant_list : liste sans pagination reconnue (none) ; kitchen_ticket_list : liste sans pagination reconnue (none) ; menu_list : liste sans pagination reconnue (none) ; payment_method_list : liste sans pagination reconnue (none) ; pos_device_list : liste sans pagination reconnue (none) ; pricing_rule_list : liste sans pagination reconnue (none) ; restaurant_group_list : liste sans pagination reconnue (none) ; restaurant_list : liste sans pagination reconnue (none) ; restaurant_pickup_point_list : liste sans pagination reconnue (none) ; shift_list : liste sans pagination reconnue (none) ; sku_list : liste sans pagination reconnue (none) ; table_layout_list : liste sans pagination reconnue (none) ; tag_list : liste sans pagination reconnue (none) ; transaction_reason_list : liste sans pagination reconnue (none)
- [x] `rate_limit` : débit non déclaré (documentation du service) et limites des réponses (4 Mio)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : badge_create, badge_delete, badge_update, balance_transaction_cancel, balance_transaction_create, category_delete, communication_publish, coupon_create, coupon_delete, coupon_update, customer_restore, customer_update, loyalty_card_delete, menu_create, menu_delete, menu_publish, menu_update, order_cancel, order_create, product_create, product_delete, product_update, reservation_slot_delete, reservation_status_update, shift_delete, step_delete, tag_delete
