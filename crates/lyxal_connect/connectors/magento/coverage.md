# Couverture du connecteur `magento`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Magento REST (description minimale), version `2.4.9` (OpenAPI 3.0.3)
* Empreinte de la spécification : `sha256:addd139292c05ae118e0aeeaa21560f90bfa6f5887a2d7168e0aad7645f0f439`
* Source : https://adobe-commerce.redoc.ly/2.4.9-admin/ (documentation publique lue le 2026-12-26 : description écrite d'après elle)
* Licence de la spécification : description écrite pour Lyxal d'après la documentation publique (faits seulement), sous la licence du crate
* Version du connecteur : `0.1.0`
* Opérations : 40 générées, 0 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `catalog` | `category_create` | `POST /V1/categories` | write | — | http_status |
| `catalog` | `category_delete` | `DELETE /V1/categories/{categoryId}` | write | — | success_code |
| `catalog` | `category_get` | `GET /V1/categories/{categoryId}` | read | — | http_status |
| `catalog` | `category_product_add` | `POST /V1/categories/{categoryId}/products` | write | — | success_code |
| `catalog` | `category_product_remove` | `DELETE /V1/categories/{categoryId}/products/{sku}` | write | — | success_code |
| `catalog` | `category_tree_get` | `GET /V1/categories` | read | — | http_status |
| `catalog` | `category_update` | `PUT /V1/categories/{id}` | write | — | http_status |
| `catalog` | `product_create` | `POST /V1/products` | write | — | http_status |
| `catalog` | `product_delete` | `DELETE /V1/products/{sku}` | write | — | success_code |
| `catalog` | `product_get` | `GET /V1/products/{sku}` | read | — | http_status |
| `catalog` | `product_media_list` | `GET /V1/products/{sku}/media` | read | — | http_status |
| `catalog` | `product_update` | `PUT /V1/products/{sku}` | write | — | http_status |
| `customers` | `customer_create` | `POST /V1/customers` | write | — | http_status |
| `customers` | `customer_delete` | `DELETE /V1/customers/{customerId}` | write | — | success_code |
| `customers` | `customer_get` | `GET /V1/customers/{customerId}` | read | — | http_status |
| `customers` | `customer_update` | `PUT /V1/customers/{customerId}` | write | — | http_status |
| `documents` | `credit_memo_get` | `GET /V1/creditmemo/{id}` | read | — | http_status |
| `documents` | `invoice_capture` | `POST /V1/invoices/{id}/capture` | write | — | success_code |
| `documents` | `invoice_get` | `GET /V1/invoices/{id}` | read | — | http_status |
| `documents` | `invoice_refund` | `POST /V1/invoice/{invoiceId}/refund` | write | — | http_status |
| `documents` | `shipment_get` | `GET /V1/shipment/{id}` | read | — | http_status |
| `documents` | `shipment_track_add` | `POST /V1/shipment/track` | write | — | http_status |
| `inventory` | `salable_quantity_get` | `GET /V1/inventory/get-product-salable-quantity/{sku}/{stockId}` | read | — | http_status |
| `inventory` | `stock_quantity_set` | `POST /V1/inventory/source-items` | write | — | http_status |
| `marketing` | `coupon_create` | `POST /V1/coupons` | write | — | http_status |
| `marketing` | `coupon_delete` | `DELETE /V1/coupons/{couponId}` | write | — | success_code |
| `marketing` | `coupon_get` | `GET /V1/coupons/{couponId}` | read | — | http_status |
| `orders` | `order_cancel` | `POST /V1/orders/{id}/cancel` | write | — | success_code |
| `orders` | `order_comment_add` | `POST /V1/orders/{id}/comments` | write | — | success_code |
| `orders` | `order_comment_list` | `GET /V1/orders/{id}/comments` | read | — | http_status |
| `orders` | `order_get` | `GET /V1/orders/{id}` | read | — | http_status |
| `orders` | `order_hold` | `POST /V1/orders/{id}/hold` | write | — | success_code |
| `orders` | `order_invoice` | `POST /V1/order/{orderId}/invoice` | write | — | http_status |
| `orders` | `order_refund` | `POST /V1/order/{orderId}/refund` | write | — | http_status |
| `orders` | `order_ship` | `POST /V1/order/{orderId}/ship` | write | — | http_status |
| `orders` | `order_status_get` | `GET /V1/orders/{id}/statuses` | read | — | http_status |
| `orders` | `order_unhold` | `POST /V1/orders/{id}/unhold` | write | — | success_code |
| `store` | `country_list` | `GET /V1/directory/countries` | read | — | http_status |
| `store` | `store_view_list` | `GET /V1/store/storeViews` | read | — | http_status |
| `store` | `website_list` | `GET /V1/store/websites` | read | — | http_status |

Écrites à la main et gardées : `record_list`.

## Opérations exclues

Aucune.

## Écarts depuis la génération précédente

Première génération (version `0.1.0`, spécification `2.4.9`).

## Points à relire

- [x] `auth` : moyens bearer : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai store_view_list ; « qui suis-je » absent
- [x] `i18n` : clés lyxal_i18n connect.magento.name, connect.magento.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : texte vide accepté dans les champs facultatifs des corps d'écriture (réglages [inputs] empty_strings)
- [x] `license` : licence de la spécification : description écrite pour Lyxal d'après la documentation publique (faits seulement), sous la licence du crate
- [x] `output` : category_tree_get : réponse entière (id, is_active, level, name, parent_id, position… à côté de children_data)
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 3} (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs secrets retirés des réponses (output.redact) : additional_data (1), additional_information (1), cc_debug_request_body (1), cc_debug_response_body (1), cc_debug_response_serialized (1), cc_number_enc (1), cc_secure_verify (1), confirmation (3), downloadable_product_links (3), downloadable_product_samples (3), echeck_account_name (1), echeck_routing_number (1), gift_cards (1), giftcard_created_codes (1), payment_additional_info (1), protect_code (1), vault_payment_token (1)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : category_delete, category_product_remove, coupon_create, coupon_delete, customer_create, customer_delete, customer_update, invoice_capture, invoice_refund, order_cancel, order_invoice, order_refund, order_ship, product_create, product_delete, product_update, stock_quantity_set
