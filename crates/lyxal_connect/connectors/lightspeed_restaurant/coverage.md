# Couverture du connecteur `lightspeed_restaurant`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Lightspeed Restaurant K Series API, version `1.0.0` (OpenAPI 3.1.0)
* Empreinte de la spécification : `sha256:aa2e09a7d8a55177d6b880a675d89154f2689e7ab34ce012c3131986a5a4a842`
* Source : https://api-portal.lsk.lightspeed.app/openapi/public.json (lue le 2026-12-31 ; sans les réservations de plateforme ; liste des articles déclarée comme une liste)
* Licence de la spécification : aucune : non recopiée dans le dépôt (empreinte dans coverage.md)
* Version du connecteur : `0.1.0`
* Opérations : 70 générées, 18 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `id_cards` | `id_card_batch_create` | `POST /id-cards/v1/business-locations/{businessLocationId}/batches` | write | — | http_status |
| `id_cards` | `id_card_consumer_update` | `PATCH /id-cards/v1/business-locations/{businessLocationId}/cards/{cardId}/consumer` | write | — | http_status |
| `id_cards` | `id_card_create` | `POST /id-cards/v1/business-locations/{businessLocationId}/batches/{batchId}/cards` | write | — | http_status |
| `id_cards` | `id_card_get` | `GET /id-cards/v1/business-locations/{businessLocationId}/cards/{cardId}` | read | — | http_status |
| `items` | `allergen_list` | `GET /i/allergens` | read | — | http_status |
| `items` | `item_create` | `POST /items/v1/items` | write | — | http_status |
| `items` | `item_get` | `GET /items/v1/items/{id}` | read | — | http_status |
| `items` | `item_list` | `GET /items/v1/items` | read | offset_limit | http_status |
| `items` | `item_screen_add` | `POST /items/integration/v2/business-locations/{businessLocationId}/items/{itemId}/screens/{screenId}` | write | — | http_status |
| `items` | `item_screens_add` | `POST /items/integration/v2/business-locations/{businessLocationId}/items/{itemId}/screens` | write | — | http_status |
| `items` | `item_update` | `PUT /items/v1/items/{id}` | write | — | http_status |
| `items` | `locale_get` | `GET /i/locales/{businessId}` | read | — | http_status |
| `items` | `locale_update` | `PUT /i/locales/{businessId}` | write | — | http_status |
| `items` | `location_item_create` | `POST /items/integration/v2/business-locations/{businessLocationId}/items` | write | — | http_status |
| `items` | `location_item_get` | `GET /items/integration/v2/business-locations/{businessLocationId}/items/{itemId}` | read | — | http_status |
| `items` | `menu_create` | `POST /items/integration/v2/business-locations/{businessLocationId}/menus` | write | — | http_status |
| `items` | `menu_item_remove` | `DELETE /items/integration/v2/business-locations/{businessLocationId}/menus/{menuId}/items/{itemId}` | write | — | http_status |
| `items` | `menu_screen_item_remove` | `DELETE /items/integration/v2/business-locations/{businessLocationId}/menus/{menuId}/screens/{screenId}/items/{itemId}` | write | — | http_status |
| `items` | `rich_item_delete` | `DELETE /i/richItem/{businessId}/{sku}` | write | — | http_status |
| `items` | `rich_item_get` | `GET /i/richItem/{businessId}/{sku}` | read | — | http_status |
| `items` | `rich_item_list` | `GET /i/richItem/{businessId}` | read | page_number | http_status |
| `items` | `rich_item_picture_spec_get` | `GET /i/richItem/{businessId}/pictureSpec` | read | — | http_status |
| `items` | `rich_item_replace` | `PUT /i/richItem/{businessId}/{sku}` | write | — | http_status |
| `items` | `rich_item_search` | `POST /i/richItem/{businessId}/itemsBySkus` | read | — | http_status |
| `orders` | `check_get` | `GET /o/op/1/order/accounts/{accountIdentifier}` | read | — | http_status |
| `orders` | `dine_in_order_create` | `POST /o/op/1/order/local` | write | — | http_status |
| `orders` | `discount_list` | `GET /o/op/1/menu/discounts` | read | — | http_status |
| `orders` | `floorplan_list` | `GET /o/op/data/{businessLocationId}/floorplans` | read | — | http_status |
| `orders` | `floorplan_table_list` | `GET /o/op/data/{businessLocationId}/floorplans/{floorPlanId}/tables` | read | — | http_status |
| `orders` | `item_availability_list` | `GET /o/op/1/itemAvailability` | read | page_number | http_status |
| `orders` | `item_availability_search` | `POST /o/op/1/itemAvailability` | read | page_number | http_status |
| `orders` | `menu_get` | `GET /o/op/2/menu/load/{menuId}` | read | — | http_status |
| `orders` | `menu_list` | `GET /o/op/1/menu/list` | read | — | http_status |
| `orders` | `message_print` | `POST /o/op/1/printMsg` | write | — | http_status |
| `orders` | `modifier_list` | `GET /o/op/1/menu/modifiers` | read | — | http_status |
| `orders` | `online_order_readiness_get` | `GET /o/op/1/onlineOrderReadiness` | read | — | http_status |
| `orders` | `open_check_list` | `GET /o/op/1/order/table/getCheck` | read | — | http_status |
| `orders` | `order_business_list` | `GET /o/op/data/businesses` | read | — | http_status |
| `orders` | `order_payment_create` | `POST /o/op/1/pay` | write | — | http_status |
| `orders` | `order_profile_get` | `GET /o/op/data/{businessLocationId}/account-profiles/tagcode/{tagCode}` | read | — | http_status |
| `orders` | `order_profile_list` | `GET /o/op/data/account-profiles` | read | — | http_status |
| `orders` | `table_check_get` | `GET /o/op/1/order/table/{tableNumber}/getCheck` | read | — | http_status |
| `orders` | `takeaway_order_create` | `POST /o/op/1/order/toGo` | write | — | http_status |
| `orders` | `tax_breakdown_compute` | `POST /tp/v1/business-locations/{businessLocationId}/tax-breakdown` | read | — | http_status |
| `sales` | `aborted_order_list` | `GET /f/v2/beta/business-location/{businessLocationId}/aborted-orders` | read | — | http_status |
| `sales` | `accounting_group_list` | `GET /f/finance/{businessLocationId}/accountingGroups` | read | — | http_status |
| `sales` | `aggregated_sales_get` | `GET /f/finance/{businessLocationId}/aggregatedSales` | read | — | http_status |
| `sales` | `business_list` | `GET /f/data/businesses` | read | page_number | http_status |
| `sales` | `daily_financials_get` | `GET /f/finance/{businessLocationId}/dailyFinancials` | read | — | http_status |
| `sales` | `daily_sales_get` | `GET /f/v2/business-location/{businessLocationId}/sales-daily` | read | — | http_status |
| `sales` | `financials_get` | `GET /f/finance/{businessLocationId}/financials/{from}/{to}` | read | — | http_status |
| `sales` | `lightspeed_payment_list` | `GET /f/v2/business-location/{businessLocationId}/lightspeed-payments` | read | cursor_param | http_status |
| `sales` | `payment_method_list` | `GET /f/finance/{businessLocationId}/paymentMethods` | read | — | http_status |
| `sales` | `revenue_center_list` | `GET /pms/v1/business-locations/{businessLocationId}/revenue-centers` | read | — | http_status |
| `sales` | `sale_by_external_reference_get` | `GET /f/finance/{businessLocationId}/saleByExternalReference` | read | — | http_status |
| `sales` | `sale_list` | `GET /f/v2/business-location/{businessLocationId}/sales` | read | page_token | http_status |
| `sales` | `tax_rate_list` | `GET /f/finance/{businessLocationId}/tax-rates` | read | — | http_status |
| `staff` | `back_office_role_list` | `GET /staff/v1/businessLocations/{businessLocationId}/userTypes/BACK_OFFICE/roles` | read | — | http_status |
| `staff` | `back_office_user_list` | `GET /staff/v1/businessLocations/{businessLocationId}/userTypes/BACK_OFFICE` | read | page_number | http_status |
| `staff` | `pos_role_list` | `GET /staff/v1/businessLocations/{businessLocationId}/userTypes/POS/roles` | read | — | http_status |
| `staff` | `pos_user_create` | `POST /staff/v1/businessLocations/{businessLocationId}/userTypes/POS` | write | — | http_status |
| `staff` | `pos_user_list` | `GET /staff/v1/businessLocations/{businessLocationId}/userTypes/POS` | read | page_number | http_status |
| `staff` | `pos_user_update` | `PUT /staff/v1/businessLocations/{businessLocationId}/userTypes/POS/{staffId}` | write | — | http_status |
| `staff` | `report_access_level_list` | `GET /staff/v1/businessLocations/{businessLocationId}/userTypes/POS/reportAccess` | read | — | http_status |
| `staff` | `shift_list` | `GET /staff/v1/businessLocations/{businessLocationId}/shift` | read | page_number | http_status |
| `staff` | `staff_get` | `GET /staff/v1/businessLocations/{businessLocationId}/staff/{staffId}` | read | — | http_status |
| `staff` | `staff_group_get` | `GET /staff/v1/businessLocations/{businessLocationId}/groups/{groupId}` | read | — | http_status |
| `staff` | `staff_group_list` | `GET /staff/v1/businessLocations/{businessLocationId}/groups` | read | page_number | http_status |
| `staff` | `staff_location_access_add` | `POST /staff/v1/business/{businessId}/assignStaff/{staffId}` | write | — | http_status |
| `staff` | `staff_location_access_remove` | `DELETE /staff/v1/businessLocations/{businessLocationId}/unAssignStaff/{staffId}` | write | — | http_status |

Écrites à la main et gardées : `account_whoami`, `sale_changes`.

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `DELETE /o/wh/1/webhook/{endpointId}` | les webhooks de commande se règlent avec leur mot de passe, hors de ce connecteur | réglages |
| `DELETE /o/wh/1/webhook/{endpointId}/business-locations/{businessLocationId}` | les webhooks de commande se règlent avec leur mot de passe, hors de ce connecteur | réglages |
| `DELETE /pms/v1/providers/{id}` | le logiciel hôtelier se relie dans Lightspeed | réglages |
| `DELETE /staff/v1/businessLocations/{businessLocationId}/webhooks/{webhookId}` | les webhooks se règlent dans Lightspeed | réglages |
| `GET /o/op/1/menu/load/{menuId}` | dépréciée : menu_get (version 2) | réglages |
| `GET /o/wh/1/webhook/{endpointId}` | rend le mot de passe du point d'arrivée | réglages |
| `GET /o/wh/1/webhook/{endpointId}/business-locations` | les webhooks de commande se règlent avec leur mot de passe, hors de ce connecteur | réglages |
| `GET /pms/v1/providers` | rend la clé du logiciel hôtelier | réglages |
| `GET /pms/v1/providers/{id}` | rend la clé du logiciel hôtelier | réglages |
| `GET /staff/v1/businessLocations/{businessLocationId}/webhooks` | les webhooks se règlent dans Lightspeed ; leur adresse porte la clé de réception | réglages |
| `PATCH /i/richItem/{businessId}/{sku}` | image en base64 : à charger dans Lightspeed | réglages |
| `PATCH /staff/v1/businessLocations/{businessLocationId}/webhooks/{webhookId}` | enverrait les données de l'équipe vers une adresse libre | réglages |
| `POST /o/wh/1/webhook` | reçoit et rend le mot de passe du point d'arrivée | réglages |
| `POST /pms/v1/providers` | reçoit et rend la clé du logiciel hôtelier | réglages |
| `POST /staff/v1/businessLocations/{businessLocationId}/webhooks` | enverrait les données de l'équipe vers une adresse libre | réglages |
| `PUT /o/wh/1/webhook` | reçoit et rend le mot de passe du point d'arrivée | réglages |
| `PUT /o/wh/1/webhook/{endpointId}/business-locations/{businessLocationId}` | enverrait les commandes d'un restaurant vers une adresse libre | réglages |
| `PUT /pms/v1/providers/{id}` | reçoit et rend la clé du logiciel hôtelier | réglages |

## Écarts depuis la génération précédente

Version `0.2.1` (spécification `1.0.0`) : ajouts ou modifications compatibles.
* En-tête modifié (`connector.json`).

## Points à relire

- [x] `auth` : moyens oauth2_code : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai account_whoami ; « qui suis-je » account_whoami
- [x] `effects` : POST /i/richItem/{businessId}/itemsBySkus : effet read imposé par les réglages ; POST /o/op/1/itemAvailability : effet read imposé par les réglages ; POST /tp/v1/business-locations/{businessLocationId}/tax-breakdown : effet read imposé par les réglages
- [x] `i18n` : clés lyxal_i18n connect.lightspeed_restaurant.name, connect.lightspeed_restaurant.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : POST /staff/v1/businessLocations/{businessLocationId}/userTypes/POS : propriétés du corps non reprises (réglages [inputs.body_omitted]) : pinCode ; PUT /staff/v1/businessLocations/{businessLocationId}/userTypes/POS/{staffId} : propriétés du corps non reprises (réglages [inputs.body_omitted]) : pinCode ; dine_in_order_create.items[].subItems[].modifiers[] : objet de plus de 4 niveaux, taille sérialisée bornée ; dine_in_order_create.items[].subItems[].subItems[] : objet de plus de 4 niveaux, taille sérialisée bornée ; takeaway_order_create.items[].subItems[].modifiers[] : objet de plus de 4 niveaux, taille sérialisée bornée ; takeaway_order_create.items[].subItems[].subItems[] : objet de plus de 4 niveaux, taille sérialisée bornée
- [x] `license` : licence de la spécification : aucune : non recopiée dans le dépôt (empreinte dans coverage.md)
- [x] `output` : 2 succès dont la description ne dit pas le contenu, rendus tels quels sauf une page HTML (output.format any) : item_screen_add, locale_update ; aggregated_sales_get : réponse entière (businessName, dataComplete, groupByKey, groupByValue, nextStartOfDayAsIso8601, numberOfSales… à côté de children) ; daily_financials_get : réponse entière (businessLocationId, businessName, dataComplete, nextStartOfDayAsIso8601 à côté de sales) ; daily_sales_get : réponse entière (dataComplete, nextStartOfDayAsIso8601 à côté de sales) ; order_profile_list : réponse entière (businessLocationId à côté de accountProfileList)
- [x] `pagination` : 6 listes sans maximum connu de taille de page, terminées sur une page vide : back_office_user_list, business_list, pos_user_list, rich_item_list, shift_list, staff_group_list
- [x] `rate_limit` : débit non déclaré (documentation du service) et limites des réponses (4 Mio)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : dine_in_order_create, id_card_create, item_create, item_update, location_item_create, menu_create, menu_item_remove, menu_screen_item_remove, message_print, order_payment_create, pos_user_create, pos_user_update, rich_item_delete, staff_location_access_add, staff_location_access_remove, takeaway_order_create
- [x] `webhooks` : webhooks lus (vérification, poignée de main et cycle de vie à écrire à la main, CONNECTORS.md §14) : apeItem availability notification, apeOnline Ordering API Readiness notification, apeOrder notification, apePayment notification, pms-integration{subscriber-host}/charge, reservation-servicePOS reservation updated notification, reservation-serviceReservation error notification, reservation-serviceReservation integration notification, reservation-serviceReservation onboarding notification, reservation-serviceReservation order notification, staff-apiShift notification
