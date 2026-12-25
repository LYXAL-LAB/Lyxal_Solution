# Couverture du connecteur `ankorstore`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Ankorstore APIs, version `1.0.0` (OpenAPI 3.1.0)
* Empreinte de la spécification : `sha256:e57aec746461a94e18f891dfc4f6d7fd4b4dfd3908f2a226b7271d08b0a3ced5`
* Source : https://ankorstore.github.io/api-docs/ (description OpenAPI inscrite dans la page, version 1.0.0, lue le 2026-12-24 ; recopiée compressée, chemins de l'import de produits préfixés, jetons d'exemple remplacés)
* Licence de la spécification : CC0 1.0 Universal (info.license de la description), recopiée avec le texte de la licence dans crates/lyxal_connect/specs/ankorstore/LICENSE
* Version du connecteur : `0.1.0`
* Opérations : 66 générées, 58 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `account` | `currency_rate_list` | `GET /api/v1/currencies/rates/latest` | read | — | json_pointer |
| `account` | `external_integration_status_update` | `POST /api/v1/integration/external-integrations/-actions/update-status` | write | — | json_pointer |
| `account` | `my_config_get` | `GET /api/v1/me/config` | read | — | json_pointer |
| `account` | `user_config_get` | `GET /api/v1/users/{id}/config` | read | — | json_pointer |
| `brands` | `brand_contact_create` | `POST /api/v1/brands/brand-contacts` | write | — | json_pointer |
| `brands` | `brand_contact_delete` | `DELETE /api/v1/brands/brand-contacts/{id}` | write | — | json_pointer |
| `brands` | `brand_contact_update` | `PATCH /api/v1/brands/brand-contacts/{id}` | write | — | json_pointer |
| `brands` | `brand_list` | `GET /api/v1/brands` | read | — | json_pointer |
| `brands` | `brand_payout_list` | `GET /api/v1/brands/payouts` | read | offset_limit | json_pointer |
| `brands` | `brand_retailer_get` | `GET /api/v1/brands/retailers/{retailerId}` | read | — | json_pointer |
| `brands` | `franco_zone_setting_get` | `GET /api/v1/brands/franco-zone-settings/{brandId}` | read | — | json_pointer |
| `brands` | `franco_zone_setting_replace` | `PATCH /api/v1/brands/franco-zone-settings/{brandId}` | write | — | json_pointer |
| `brands` | `my_brand_get` | `GET /api/v1/brands/me` | read | — | json_pointer |
| `brands` | `promo_code_create` | `POST /api/v1/promo-codes` | write | — | json_pointer |
| `brands` | `promo_code_delete` | `DELETE /api/v1/promo-codes/{id}` | write | — | json_pointer |
| `brands` | `promo_code_get` | `GET /api/v1/promo-codes/{id}` | read | — | json_pointer |
| `brands` | `promo_code_list` | `GET /api/v1/promo-codes` | read | next_url | json_pointer |
| `brands` | `promo_code_update` | `PATCH /api/v1/promo-codes/{id}` | write | — | json_pointer |
| `catalog` | `error_report_create` | `POST /api/v1/catalog/exchange/error-reports` | write | — | json_pointer |
| `catalog` | `error_report_download` | `GET /api/v1/catalog/exchange/storage/error-reports/{id}` | read | — | json_pointer |
| `catalog` | `error_report_get` | `GET /api/v1/catalog/exchange/error-reports/{id}` | read | — | json_pointer |
| `catalog` | `error_report_list` | `GET /api/v1/catalog/exchange/error-reports` | read | — | json_pointer |
| `catalog` | `import_job_create` | `POST /api/pim/v1/product-variants/import` | write | — | json_pointer |
| `catalog` | `import_job_finalize` | `POST /api/pim/v1/import-jobs/{id}/finalize` | write | — | json_pointer |
| `catalog` | `import_job_get` | `GET /api/pim/v1/import-jobs/{id}` | read | — | json_pointer |
| `catalog` | `import_job_item_append` | `POST /api/pim/v1/import-jobs/{id}/items` | write | — | json_pointer |
| `catalog` | `import_job_item_list` | `GET /api/pim/v1/import-jobs/{id}/items` | read | next_url | json_pointer |
| `catalog` | `import_job_list` | `GET /api/pim/v1/import-jobs` | read | next_url | json_pointer |
| `catalog` | `product_get` | `GET /api/v1/products/{product}` | read | — | json_pointer |
| `catalog` | `product_list` | `GET /api/v1/products` | read | next_url | json_pointer |
| `catalog` | `product_variant_get` | `GET /api/v1/product-variants/{productVariant}` | read | — | json_pointer |
| `catalog` | `product_variant_list` | `GET /api/v1/product-variants` | read | next_url | json_pointer |
| `catalog` | `product_variant_price_list` | `GET /api/v1/product-variant-prices` | read | — | json_pointer |
| `catalog` | `product_variant_price_update` | `PATCH /api/v1/product-variants/{productVariant}/prices` | write | — | json_pointer |
| `catalog` | `product_variant_stock_bulk_update` | `POST /api/v1/operations` | write | — | json_pointer |
| `catalog` | `product_variant_stock_update` | `PATCH /api/v1/product-variants/{productVariant}/stock` | write | — | json_pointer |
| `orders` | `billing_export_create` | `POST /api/v1/ordering/billing-exports` | write | — | json_pointer |
| `orders` | `billing_export_list` | `GET /api/v1/ordering/billing-exports` | read | — | json_pointer |
| `orders` | `master_order_get` | `GET /api/v1/master-orders/{master_order}` | read | — | json_pointer |
| `orders` | `master_order_item_update` | `POST /api/v1/ordering/master-orders/{id}/-actions/update-order-items` | write | — | json_pointer |
| `orders` | `master_order_list` | `GET /api/v1/master-orders` | read | next_url | json_pointer |
| `orders` | `master_order_update` | `PATCH /api/v1/master-orders/{master_order}` | write | — | json_pointer |
| `orders` | `order_fulfillability_get` | `GET /api/v1/orders/{order}/is-fulfillable` | read | — | json_pointer |
| `orders` | `order_fulfillment_stock_get` | `GET /api/v1/orders/{order}/fulfillment-stock` | read | — | json_pointer |
| `orders` | `order_get` | `GET /api/v1/orders/{order}` | read | — | json_pointer |
| `orders` | `order_list` | `GET /api/v1/orders` | read | next_url | json_pointer |
| `orders` | `order_transition` | `POST /api/v1/orders/{order}/-actions/transition` | write | — | json_pointer |
| `shipping` | `brand_shipping_setting_get` | `GET /api/v1/brands/shipping-settings/{shippingSettingsId}` | read | — | json_pointer |
| `shipping` | `brand_shipping_setting_update` | `PATCH /api/v1/brands/shipping-settings/{shippingSettingsId}` | write | — | json_pointer |
| `shipping` | `futurlog_integration_delete` | `DELETE /api/v1/brands/futurlog-integration` | write | — | json_pointer |
| `shipping` | `futurlog_integration_get` | `GET /api/v1/brands/futurlog-integration` | read | — | json_pointer |
| `shipping` | `futurlog_integration_upsert` | `POST /api/v1/brands/futurlog-integration` | write | — | json_pointer |
| `shipping` | `master_order_tracking_create` | `POST /api/v1/master-orders/{orderId}/tracking` | write | — | json_pointer |
| `shipping` | `master_order_tracking_get` | `GET /api/v1/master-orders/{orderId}/tracking` | read | — | json_pointer |
| `shipping` | `master_order_tracking_update` | `PATCH /api/v1/master-orders/{orderId}/tracking` | write | — | json_pointer |
| `shipping` | `order_pickup_schedule` | `POST /api/v1/orders/{order}/ship/schedule-pickup` | write | — | json_pointer |
| `shipping` | `shipping_quote_confirm` | `POST /api/v1/shipping-quotes/{quote}/confirm` | write | — | json_pointer |
| `shipping` | `shipping_quote_list` | `POST /api/v1/orders/{order}/shipping-quotes` | write | — | json_pointer |
| `stock` | `stock_location_list` | `GET /api/astral/v1/stock/locations` | read | next_url | json_pointer |
| `stock` | `stock_posting_list` | `GET /api/astral/v1/stock/postings` | read | next_url | json_pointer |
| `stock` | `stock_state_list` | `GET /api/astral/v1/stock/state` | read | next_url | json_pointer |
| `stock` | `stock_state_update` | `PATCH /api/astral/v1/stock/state` | write | — | json_pointer |
| `stock` | `stock_transaction_list` | `GET /api/astral/v1/stock/transactions` | read | next_url | json_pointer |
| `webhooks` | `application_list` | `GET /api/v1/applications` | read | — | json_pointer |
| `webhooks` | `webhook_event_list` | `GET /api/v1/webhook-subscriptions/events` | read | — | json_pointer |
| `webhooks` | `webhook_subscription_delete` | `DELETE /api/v1/webhook-subscriptions/{webhookSubscriptionId}` | write | — | json_pointer |

Écrites à la main et gardées : `brand_whoami`.

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `DELETE /api/fulfillment/v1/media` | authentifiée par le cookie de session du navigateur (ankorstore_session), non par un jeton d'application | réglages |
| `DELETE /api/fulfillment/v1/media/{mediaUuid}` | authentifiée par le cookie de session du navigateur (ankorstore_session), non par un jeton d'application | réglages |
| `DELETE /api/v1/fulfillment/replenishments/{id}` | dépréciée par la spécification | automatique |
| `GET /api/fulfillment/v1/media` | authentifiée par le cookie de session du navigateur (ankorstore_session), non par un jeton d'application | réglages |
| `GET /api/v1/brand-registration/options` | parcours d'inscription d'une marque, dont les autres étapes portent des secrets : inutile à une marque connectée | réglages |
| `GET /api/v1/brands/franco` | dépréciée par la spécification | automatique |
| `GET /api/v1/brands/franco-settings` | dépréciée par la spécification | automatique |
| `GET /api/v1/catalog/integrations/operations/{operationId}` | dépréciée par la spécification | automatique |
| `GET /api/v1/catalog/integrations/operations/{operationId}/results` | dépréciée par la spécification | automatique |
| `GET /api/v1/fulfillment/bundles` | dépréciée par la spécification | automatique |
| `GET /api/v1/fulfillment/fulfillable` | dépréciée par la spécification | automatique |
| `GET /api/v1/fulfillment/items` | dépréciée par la spécification | automatique |
| `GET /api/v1/fulfillment/items/{id}` | dépréciée par la spécification | automatique |
| `GET /api/v1/fulfillment/items/{id}/lots` | dépréciée par la spécification | automatique |
| `GET /api/v1/fulfillment/items/{id}/relationships/lots` | dépréciée par la spécification | automatique |
| `GET /api/v1/fulfillment/lots` | dépréciée par la spécification | automatique |
| `GET /api/v1/fulfillment/orders` | dépréciée par la spécification | automatique |
| `GET /api/v1/fulfillment/orders/{id}` | dépréciée par la spécification | automatique |
| `GET /api/v1/fulfillment/replenishments` | dépréciée par la spécification | automatique |
| `GET /api/v1/fulfillment/replenishments/{id}` | dépréciée par la spécification | automatique |
| `GET /api/v1/master-orders/{orderId}/-actions/check-fulfillability` | dépréciée par la spécification | automatique |
| `GET /api/v1/master-orders/{orderId}/fulfillment-orders` | dépréciée par la spécification | automatique |
| `GET /api/v1/master-orders/{orderId}/relationships/fulfillment-orders` | dépréciée par la spécification | automatique |
| `GET /api/v1/order-pay/order-pay-customer` | dépréciée par la spécification | automatique |
| `GET /api/v1/order-pay/order-pay-customer/{order_pay_customer}` | dépréciée par la spécification | automatique |
| `GET /api/v1/order-pay/order-pay-orders/{id}` | dépréciée par la spécification | automatique |
| `GET /api/v1/ordering/billing-exports/{billing_export}/-actions/download` | contenu d'un fichier décrit dans un document JSON:API (data.file en binaire) : forme de la réponse non vérifiable sans compte ; état de l'export lu par la liste | réglages |
| `GET /api/v1/platform/config` | réglages internes de l'application web d'Ankorstore (clé publique Stripe, bascules), sans usage pour une intégration | réglages |
| `PATCH /api/v1/catalog/integrations/operations/{operationId}` | dépréciée par la spécification | automatique |
| `PATCH /api/v1/email-verifications/{email_verification}` | reçoit le code de vérification envoyé à une adresse (parcours d'inscription) : un secret ne passe jamais par une opération déclarée | réglages |
| `PATCH /api/v1/fulfillment/replenishments/{id}` | dépréciée par la spécification | automatique |
| `PATCH /api/v1/order-pay/order-pay-customer/{order_pay_customer}` | dépréciée par la spécification | automatique |
| `PATCH /api/v1/order-pay/order-pay-orders/{id}` | dépréciée par la spécification | automatique |
| `PATCH /api/v1/webhook-subscriptions/{webhookSubscriptionId}` | rend le secret de signature de l'abonnement (signingSecret) et reçoit une adresse de rappel : abonnement modifié dans l'espace « Intégrations » d'Ankorstore | réglages |
| `POST /api/fulfillment/v1/media/upload` | authentifiée par le cookie de session du navigateur (ankorstore_session) ; envoi multipart | réglages |
| `POST /api/testing/orders/create` | commande d'essai : bac à sable seulement | réglages |
| `POST /api/v1/brand-registration/checks` | parcours d'inscription : reçoit le jeton de vérification de l'adresse électronique | réglages |
| `POST /api/v1/brands/franco-settings` | dépréciée par la spécification | automatique |
| `POST /api/v1/catalog/integrations/operations` | dépréciée par la spécification | automatique |
| `POST /api/v1/catalog/integrations/operations/delete` | dépréciée par la spécification | automatique |
| `POST /api/v1/catalog/integrations/operations/{operationId}/products` | dépréciée par la spécification | automatique |
| `POST /api/v1/email-verifications` | envoi d'un code de vérification sous la protection d'un reCAPTCHA (jeton d'un navigateur) : parcours d'inscription, hors d'un connecteur | réglages |
| `POST /api/v1/external-orders/non-ankorstore-fulfillment-orders` | dépréciée par la spécification | automatique |
| `POST /api/v1/fulfillment/costs/order` | dépréciée par la spécification | automatique |
| `POST /api/v1/fulfillment/feasibility` | dépréciée par la spécification | automatique |
| `POST /api/v1/fulfillment/items` | dépréciée par la spécification | automatique |
| `POST /api/v1/fulfillment/replenishments` | dépréciée par la spécification | automatique |
| `POST /api/v1/master-orders/{orderId}/-actions/request-fulfillment` | dépréciée par la spécification | automatique |
| `POST /api/v1/order-pay/order-pay-customer` | dépréciée par la spécification | automatique |
| `POST /api/v1/order-pay/order-pay-orders` | dépréciée par la spécification | automatique |
| `POST /api/v1/order-pay/order-pay-orders/{id}/-actions/cancel` | dépréciée par la spécification | automatique |
| `POST /api/v1/order-pay/order-pay-orders/{id}/-actions/confirm` | dépréciée par la spécification | automatique |
| `POST /api/v1/orders/{order}/accept` | dépréciée par la spécification | automatique |
| `POST /api/v1/orders/{order}/reject` | dépréciée par la spécification | automatique |
| `POST /api/v1/outbound-brand-registrations` | réservée à l'équipe commerciale d'Ankorstore : secret partagé en en-tête (Attio-Secret), rend un lien d'inscription personnel | réglages |
| `POST /api/v1/product-variants/{productVariant}/declare-fulfillment-item` | dépréciée par la spécification | automatique |
| `POST /api/v1/webhook-subscriptions` | rend le secret de signature de l'abonnement (signingSecret) et reçoit une adresse de rappel : abonnement créé dans l'espace « Intégrations » d'Ankorstore | réglages |
| `POST /auth/api/brand-registration` | inscription d'une marque : reçoit le mot de passe du compte créé et un jeton de vérification | réglages |

## Écarts depuis la génération précédente

Version `0.1.1` (spécification `1.0.0`) : ajouts ou modifications compatibles.
* Modifiées : `error_report_download`, `webhook_subscription_delete`

## Points à relire

- [x] `auth` : moyens oauth2_client_credentials : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai brand_whoami ; « qui suis-je » brand_whoami
- [x] `cases` : master_order_tracking_update : entrées du cas fixées par les réglages (carrier, status) ; textes d'exemple remplacés par des textes fictifs ([cases.replace]) : 13
- [x] `core` : règle manquante du Core (signalée au CTO, non ajoutée) : uuid en texte (la règle uuid du Core n'accepte qu'un UUID natif) : remplacé par regex
- [x] `excluded` : exclusions automatiques à confirmer (ou opérations à écrire à la main) : DELETE /api/v1/fulfillment/replenishments/{id}, GET /api/v1/brands/franco, GET /api/v1/brands/franco-settings, GET /api/v1/catalog/integrations/operations/{operationId}, GET /api/v1/catalog/integrations/operations/{operationId}/results, GET /api/v1/fulfillment/bundles, GET /api/v1/fulfillment/fulfillable, GET /api/v1/fulfillment/items, GET /api/v1/fulfillment/items/{id}, GET /api/v1/fulfillment/items/{id}/lots, GET /api/v1/fulfillment/items/{id}/relationships/lots, GET /api/v1/fulfillment/lots, GET /api/v1/fulfillment/orders, GET /api/v1/fulfillment/orders/{id}, GET /api/v1/fulfillment/replenishments, GET /api/v1/fulfillment/replenishments/{id}, GET /api/v1/master-orders/{orderId}/-actions/check-fulfillability, GET /api/v1/master-orders/{orderId}/fulfillment-orders, GET /api/v1/master-orders/{orderId}/relationships/fulfillment-orders, GET /api/v1/order-pay/order-pay-customer, GET /api/v1/order-pay/order-pay-customer/{order_pay_customer}, GET /api/v1/order-pay/order-pay-orders/{id}, PATCH /api/v1/catalog/integrations/operations/{operationId}, PATCH /api/v1/fulfillment/replenishments/{id}, PATCH /api/v1/order-pay/order-pay-customer/{order_pay_customer}, PATCH /api/v1/order-pay/order-pay-orders/{id}, POST /api/v1/brands/franco-settings, POST /api/v1/catalog/integrations/operations, POST /api/v1/catalog/integrations/operations/delete, POST /api/v1/catalog/integrations/operations/{operationId}/products, POST /api/v1/external-orders/non-ankorstore-fulfillment-orders, POST /api/v1/fulfillment/costs/order, POST /api/v1/fulfillment/feasibility, POST /api/v1/fulfillment/items, POST /api/v1/fulfillment/replenishments, POST /api/v1/master-orders/{orderId}/-actions/request-fulfillment, POST /api/v1/order-pay/order-pay-customer, POST /api/v1/order-pay/order-pay-orders, POST /api/v1/order-pay/order-pay-orders/{id}/-actions/cancel, POST /api/v1/order-pay/order-pay-orders/{id}/-actions/confirm, POST /api/v1/orders/{order}/accept, POST /api/v1/orders/{order}/reject, POST /api/v1/product-variants/{productVariant}/declare-fulfillment-item
- [x] `i18n` : clés lyxal_i18n connect.ankorstore.name, connect.ankorstore.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : PATCH /api/astral/v1/stock/state : corps JSON:API gardé avec son enveloppe (liste, union ou membres hors de type, id, attributes, relationships) ; PATCH /api/v1/brands/shipping-settings/{shippingSettingsId} : corps JSON:API gardé avec son enveloppe (autre forme que { data }) ; PATCH /api/v1/master-orders/{orderId}/tracking : attributes facultatif ; fourni, il exige status, carrier (entrées facultatives, contrainte contrôlée par le fournisseur) ; PATCH /api/v1/master-orders/{orderId}/tracking : relationships facultatif ; fourni, il exige shipmentParcel (entrées facultatives, contrainte contrôlée par le fournisseur) ; PATCH /api/v1/product-variants/{productVariant}/stock : corps JSON:API gardé avec son enveloppe (liste, union ou membres hors de type, id, attributes, relationships) ; POST /api/pim/v1/import-jobs/{id}/items : corps JSON:API gardé avec son enveloppe (autre forme que { data }) ; POST /api/pim/v1/product-variants/import : corps JSON:API gardé avec son enveloppe (autre forme que { data }) ; POST /api/v1/master-orders/{orderId}/tracking : attributes facultatif dans la description, attributs obligatoires gardés (écriture sans objet sinon) : status, carrier ; POST /api/v1/master-orders/{orderId}/tracking : relationships facultatif ; fourni, il exige shipmentParcel (entrées facultatives, contrainte contrôlée par le fournisseur) ; POST /api/v1/operations : corps JSON:API gardé avec son enveloppe (autre forme que { data }) ; POST /api/v1/orders/{order}/-actions/transition : corps JSON:API gardé avec son enveloppe (liste, union ou membres hors de type, id, attributes, relationships) ; POST /api/v1/orders/{order}/ship/schedule-pickup : corps JSON:API gardé avec son enveloppe (autre forme que { data }) ; POST /api/v1/orders/{order}/shipping-quotes : corps JSON:API gardé avec son enveloppe (autre forme que { data }) ; POST /api/v1/shipping-quotes/{quote}/confirm : corps JSON:API gardé avec son enveloppe (autre forme que { data }) ; application_list.include : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; import_job_create.data[].attributes : oneOf : forme la plus large (taille sérialisée bornée) ; import_job_item_append.data[].attributes : oneOf : forme la plus large (taille sérialisée bornée) ; master_order_get.include : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; master_order_list.include : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; master_order_tracking_create.include : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; master_order_tracking_create.shipment_parcel.data[].attributes.shippedItems[] : objet de plus de 4 niveaux, taille sérialisée bornée ; master_order_tracking_get.include : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; master_order_tracking_update.include : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; master_order_tracking_update.shipment_parcel.data[].attributes.shippedItems[] : objet de plus de 4 niveaux, taille sérialisée bornée ; order_get.include : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; order_list.include : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; order_transition.data : oneOf : forme la plus large (taille sérialisée bornée) ; order_transition.include : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; paramètre page[before] non repris (réglages [inputs] query_omitted) ; product_get.include : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; product_list.include : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; product_variant_get.include : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; product_variant_list.include : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; product_variant_stock_bulk_update.atomic_operations[].data : anyOf : forme la plus large (taille sérialisée bornée) ; product_variant_stock_update.data : anyOf : forme la plus large (taille sérialisée bornée) ; promo_code_create.benefit : oneOf : forme la plus large (taille sérialisée bornée) ; promo_code_update.benefit : oneOf : forme la plus large (taille sérialisée bornée) ; shipping_quote_confirm.tracking : oneOf : forme la plus large (taille sérialisée bornée) ; stock_state_update.data[].attributes.quantities[] : objet de plus de 4 niveaux, taille sérialisée bornée
- [x] `license` : licence de la spécification : CC0 1.0 Universal (info.license de la description), recopiée avec le texte de la licence dans crates/lyxal_connect/specs/ankorstore/LICENSE
- [x] `output` : 1 succès dont la description ne dit pas le contenu, rendus tels quels sauf une page HTML (output.format any) : webhook_subscription_delete ; billing_export_list : réponse entière (jsonapi à côté de data) ; brand_list : réponse entière (jsonapi à côté de data) ; currency_rate_list : réponse entière (jsonapi à côté de data) ; error_report_download : réponse binaire, rendue { size, content_type, content_base64 } ; error_report_list : réponse entière (jsonapi à côté de data)
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 6} (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs secrets retirés des réponses (output.redact) : clientSecret (1), downloadLink (2), downloadUrl (3), labelUrl (7), signingSecret (1), webhookUrl (1)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : brand_contact_delete, franco_zone_setting_replace, futurlog_integration_delete, import_job_create, import_job_finalize, master_order_item_update, order_pickup_schedule, order_transition, product_variant_price_update, product_variant_stock_bulk_update, product_variant_stock_update, promo_code_delete, shipping_quote_confirm, stock_state_update, webhook_subscription_delete
- [x] `webhooks` : webhooks lus (vérification, poignée de main et cycle de vie à écrire à la main, CONNECTORS.md §14) : externalOrder, order
