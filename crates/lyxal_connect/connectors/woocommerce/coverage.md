# Couverture du connecteur `woocommerce`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : WooCommerce REST API v3 (description minimale), version `v3` (OpenAPI 3.0.3)
* Empreinte de la spécification : `sha256:c799822e45d4eb4c3529dfb910010838d79920219b74d65a91b67f190df1b121`
* Source : https://woocommerce.github.io/woocommerce-rest-api-docs/ (documentation publique lue le 2026-12-24 : description écrite d'après elle)
* Licence de la spécification : description écrite pour Lyxal d'après la documentation publique (faits seulement), sous la licence du crate
* Version du connecteur : `0.1.0`
* Opérations : 106 générées, 10 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `catalog` | `product_attribute_create` | `POST /wp-json/wc/v3/products/attributes` | write | — | json_pointer |
| `catalog` | `product_attribute_delete` | `DELETE /wp-json/wc/v3/products/attributes/{id}` | write | — | json_pointer |
| `catalog` | `product_attribute_get` | `GET /wp-json/wc/v3/products/attributes/{id}` | read | — | json_pointer |
| `catalog` | `product_attribute_list` | `GET /wp-json/wc/v3/products/attributes` | read | — | json_pointer |
| `catalog` | `product_attribute_term_create` | `POST /wp-json/wc/v3/products/attributes/{attribute_id}/terms` | write | — | json_pointer |
| `catalog` | `product_attribute_term_delete` | `DELETE /wp-json/wc/v3/products/attributes/{attribute_id}/terms/{id}` | write | — | json_pointer |
| `catalog` | `product_attribute_term_get` | `GET /wp-json/wc/v3/products/attributes/{attribute_id}/terms/{id}` | read | — | json_pointer |
| `catalog` | `product_attribute_term_list` | `GET /wp-json/wc/v3/products/attributes/{attribute_id}/terms` | read | link_header | json_pointer |
| `catalog` | `product_attribute_term_update` | `PUT /wp-json/wc/v3/products/attributes/{attribute_id}/terms/{id}` | write | — | json_pointer |
| `catalog` | `product_attribute_update` | `PUT /wp-json/wc/v3/products/attributes/{id}` | write | — | json_pointer |
| `catalog` | `product_category_create` | `POST /wp-json/wc/v3/products/categories` | write | — | json_pointer |
| `catalog` | `product_category_delete` | `DELETE /wp-json/wc/v3/products/categories/{id}` | write | — | json_pointer |
| `catalog` | `product_category_get` | `GET /wp-json/wc/v3/products/categories/{id}` | read | — | json_pointer |
| `catalog` | `product_category_list` | `GET /wp-json/wc/v3/products/categories` | read | link_header | json_pointer |
| `catalog` | `product_category_update` | `PUT /wp-json/wc/v3/products/categories/{id}` | write | — | json_pointer |
| `catalog` | `product_review_create` | `POST /wp-json/wc/v3/products/reviews` | write | — | json_pointer |
| `catalog` | `product_review_delete` | `DELETE /wp-json/wc/v3/products/reviews/{id}` | write | — | json_pointer |
| `catalog` | `product_review_get` | `GET /wp-json/wc/v3/products/reviews/{id}` | read | — | json_pointer |
| `catalog` | `product_review_list` | `GET /wp-json/wc/v3/products/reviews` | read | link_header | json_pointer |
| `catalog` | `product_review_update` | `PUT /wp-json/wc/v3/products/reviews/{id}` | write | — | json_pointer |
| `catalog` | `product_tag_create` | `POST /wp-json/wc/v3/products/tags` | write | — | json_pointer |
| `catalog` | `product_tag_delete` | `DELETE /wp-json/wc/v3/products/tags/{id}` | write | — | json_pointer |
| `catalog` | `product_tag_get` | `GET /wp-json/wc/v3/products/tags/{id}` | read | — | json_pointer |
| `catalog` | `product_tag_list` | `GET /wp-json/wc/v3/products/tags` | read | link_header | json_pointer |
| `catalog` | `product_tag_update` | `PUT /wp-json/wc/v3/products/tags/{id}` | write | — | json_pointer |
| `catalog` | `shipping_class_create` | `POST /wp-json/wc/v3/products/shipping_classes` | write | — | json_pointer |
| `catalog` | `shipping_class_delete` | `DELETE /wp-json/wc/v3/products/shipping_classes/{id}` | write | — | json_pointer |
| `catalog` | `shipping_class_get` | `GET /wp-json/wc/v3/products/shipping_classes/{id}` | read | — | json_pointer |
| `catalog` | `shipping_class_list` | `GET /wp-json/wc/v3/products/shipping_classes` | read | link_header | json_pointer |
| `catalog` | `shipping_class_update` | `PUT /wp-json/wc/v3/products/shipping_classes/{id}` | write | — | json_pointer |
| `coupons` | `coupon_create` | `POST /wp-json/wc/v3/coupons` | write | — | json_pointer |
| `coupons` | `coupon_delete` | `DELETE /wp-json/wc/v3/coupons/{id}` | write | — | json_pointer |
| `coupons` | `coupon_get` | `GET /wp-json/wc/v3/coupons/{id}` | read | — | json_pointer |
| `coupons` | `coupon_list` | `GET /wp-json/wc/v3/coupons` | read | link_header | json_pointer |
| `coupons` | `coupon_update` | `PUT /wp-json/wc/v3/coupons/{id}` | write | — | json_pointer |
| `customers` | `customer_create` | `POST /wp-json/wc/v3/customers` | write | — | json_pointer |
| `customers` | `customer_delete` | `DELETE /wp-json/wc/v3/customers/{id}` | write | — | json_pointer |
| `customers` | `customer_get` | `GET /wp-json/wc/v3/customers/{id}` | read | — | json_pointer |
| `customers` | `customer_list` | `GET /wp-json/wc/v3/customers` | read | link_header | json_pointer |
| `customers` | `customer_update` | `PUT /wp-json/wc/v3/customers/{id}` | write | — | json_pointer |
| `data` | `continent_get` | `GET /wp-json/wc/v3/data/continents/{location}` | read | — | json_pointer |
| `data` | `continent_list` | `GET /wp-json/wc/v3/data/continents` | read | — | json_pointer |
| `data` | `country_get` | `GET /wp-json/wc/v3/data/countries/{location}` | read | — | json_pointer |
| `data` | `country_list` | `GET /wp-json/wc/v3/data/countries` | read | — | json_pointer |
| `data` | `currency_get` | `GET /wp-json/wc/v3/data/currencies/{currency}` | read | — | json_pointer |
| `data` | `currency_list` | `GET /wp-json/wc/v3/data/currencies` | read | — | json_pointer |
| `data` | `store_currency_get` | `GET /wp-json/wc/v3/data/currencies/current` | read | — | json_pointer |
| `orders` | `order_create` | `POST /wp-json/wc/v3/orders` | write | — | json_pointer |
| `orders` | `order_delete` | `DELETE /wp-json/wc/v3/orders/{id}` | write | — | json_pointer |
| `orders` | `order_details_send` | `POST /wp-json/wc/v3/orders/{id}/actions/send_order_details` | write | — | json_pointer |
| `orders` | `order_email_send` | `POST /wp-json/wc/v3/orders/{id}/actions/send_email` | write | — | json_pointer |
| `orders` | `order_email_template_list` | `GET /wp-json/wc/v3/orders/{id}/actions/email_templates` | read | — | json_pointer |
| `orders` | `order_get` | `GET /wp-json/wc/v3/orders/{id}` | read | — | json_pointer |
| `orders` | `order_list` | `GET /wp-json/wc/v3/orders` | read | link_header | json_pointer |
| `orders` | `order_note_create` | `POST /wp-json/wc/v3/orders/{order_id}/notes` | write | — | json_pointer |
| `orders` | `order_note_delete` | `DELETE /wp-json/wc/v3/orders/{order_id}/notes/{id}` | write | — | json_pointer |
| `orders` | `order_note_get` | `GET /wp-json/wc/v3/orders/{order_id}/notes/{id}` | read | — | json_pointer |
| `orders` | `order_note_list` | `GET /wp-json/wc/v3/orders/{order_id}/notes` | read | — | json_pointer |
| `orders` | `order_update` | `PUT /wp-json/wc/v3/orders/{id}` | write | — | json_pointer |
| `products` | `product_create` | `POST /wp-json/wc/v3/products` | write | — | json_pointer |
| `products` | `product_custom_field_name_list` | `GET /wp-json/wc/v3/products/custom-fields/names` | read | link_header | json_pointer |
| `products` | `product_delete` | `DELETE /wp-json/wc/v3/products/{id}` | write | — | json_pointer |
| `products` | `product_duplicate` | `POST /wp-json/wc/v3/products/{id}/duplicate` | write | — | json_pointer |
| `products` | `product_get` | `GET /wp-json/wc/v3/products/{id}` | read | — | json_pointer |
| `products` | `product_list` | `GET /wp-json/wc/v3/products` | read | link_header | json_pointer |
| `products` | `product_update` | `PUT /wp-json/wc/v3/products/{id}` | write | — | json_pointer |
| `products` | `product_variation_create` | `POST /wp-json/wc/v3/products/{product_id}/variations` | write | — | json_pointer |
| `products` | `product_variation_delete` | `DELETE /wp-json/wc/v3/products/{product_id}/variations/{id}` | write | — | json_pointer |
| `products` | `product_variation_get` | `GET /wp-json/wc/v3/products/{product_id}/variations/{id}` | read | — | json_pointer |
| `products` | `product_variation_list` | `GET /wp-json/wc/v3/products/{product_id}/variations` | read | link_header | json_pointer |
| `products` | `product_variation_update` | `PUT /wp-json/wc/v3/products/{product_id}/variations/{id}` | write | — | json_pointer |
| `refunds` | `order_refund_create` | `POST /wp-json/wc/v3/orders/{order_id}/refunds` | write | — | json_pointer |
| `refunds` | `order_refund_delete` | `DELETE /wp-json/wc/v3/orders/{order_id}/refunds/{id}` | write | — | json_pointer |
| `refunds` | `order_refund_get` | `GET /wp-json/wc/v3/orders/{order_id}/refunds/{id}` | read | — | json_pointer |
| `refunds` | `order_refund_list` | `GET /wp-json/wc/v3/orders/{order_id}/refunds` | read | link_header | json_pointer |
| `refunds` | `order_refund_preview` | `POST /wp-json/wc/v3/orders/{order_id}/refunds/preview` | read | — | json_pointer |
| `refunds` | `refund_list` | `GET /wp-json/wc/v3/refunds` | read | link_header | json_pointer |
| `reports` | `coupon_total_report` | `GET /wp-json/wc/v3/reports/coupons/totals` | read | — | json_pointer |
| `reports` | `customer_total_report` | `GET /wp-json/wc/v3/reports/customers/totals` | read | — | json_pointer |
| `reports` | `order_total_report` | `GET /wp-json/wc/v3/reports/orders/totals` | read | — | json_pointer |
| `reports` | `product_total_report` | `GET /wp-json/wc/v3/reports/products/totals` | read | — | json_pointer |
| `reports` | `review_total_report` | `GET /wp-json/wc/v3/reports/reviews/totals` | read | — | json_pointer |
| `reports` | `sales_report` | `GET /wp-json/wc/v3/reports/sales` | read | — | json_pointer |
| `reports` | `top_seller_report` | `GET /wp-json/wc/v3/reports/top_sellers` | read | — | json_pointer |
| `shipping` | `shipping_method_get` | `GET /wp-json/wc/v3/shipping_methods/{id}` | read | — | json_pointer |
| `shipping` | `shipping_method_list` | `GET /wp-json/wc/v3/shipping_methods` | read | — | json_pointer |
| `shipping` | `shipping_zone_create` | `POST /wp-json/wc/v3/shipping/zones` | write | — | json_pointer |
| `shipping` | `shipping_zone_delete` | `DELETE /wp-json/wc/v3/shipping/zones/{id}` | write | — | json_pointer |
| `shipping` | `shipping_zone_get` | `GET /wp-json/wc/v3/shipping/zones/{id}` | read | — | json_pointer |
| `shipping` | `shipping_zone_list` | `GET /wp-json/wc/v3/shipping/zones` | read | — | json_pointer |
| `shipping` | `shipping_zone_location_list` | `GET /wp-json/wc/v3/shipping/zones/{id}/locations` | read | — | json_pointer |
| `shipping` | `shipping_zone_location_set` | `PUT /wp-json/wc/v3/shipping/zones/{id}/locations` | write | — | json_pointer |
| `shipping` | `shipping_zone_method_add` | `POST /wp-json/wc/v3/shipping/zones/{zone_id}/methods` | write | — | json_pointer |
| `shipping` | `shipping_zone_method_get` | `GET /wp-json/wc/v3/shipping/zones/{zone_id}/methods/{id}` | read | — | json_pointer |
| `shipping` | `shipping_zone_method_list` | `GET /wp-json/wc/v3/shipping/zones/{zone_id}/methods` | read | — | json_pointer |
| `shipping` | `shipping_zone_method_remove` | `DELETE /wp-json/wc/v3/shipping/zones/{zone_id}/methods/{id}` | write | — | json_pointer |
| `shipping` | `shipping_zone_method_update` | `PUT /wp-json/wc/v3/shipping/zones/{zone_id}/methods/{id}` | write | — | json_pointer |
| `shipping` | `shipping_zone_update` | `PUT /wp-json/wc/v3/shipping/zones/{id}` | write | — | json_pointer |
| `taxes` | `tax_class_create` | `POST /wp-json/wc/v3/taxes/classes` | write | — | json_pointer |
| `taxes` | `tax_class_delete` | `DELETE /wp-json/wc/v3/taxes/classes/{slug}` | write | — | json_pointer |
| `taxes` | `tax_class_list` | `GET /wp-json/wc/v3/taxes/classes` | read | — | json_pointer |
| `taxes` | `tax_rate_create` | `POST /wp-json/wc/v3/taxes` | write | — | json_pointer |
| `taxes` | `tax_rate_delete` | `DELETE /wp-json/wc/v3/taxes/{id}` | write | — | json_pointer |
| `taxes` | `tax_rate_get` | `GET /wp-json/wc/v3/taxes/{id}` | read | — | json_pointer |
| `taxes` | `tax_rate_list` | `GET /wp-json/wc/v3/taxes` | read | link_header | json_pointer |
| `taxes` | `tax_rate_update` | `PUT /wp-json/wc/v3/taxes/{id}` | write | — | json_pointer |

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `GET /wp-json/wc/v3/customers/{id}/downloads` | adresses de téléchargement personnelles, clé de commande comprise | réglages |

Hors du périmètre retenu (`[scope]` des réglages), par raison :

| Raison | Opérations |
| :--- | ---: |
| réglages de la boutique et des extensions : clés des moyens de paiement, chemins et versions du serveur | 4 |
| traitement par lots : les refus sont rendus élément par élément dans un 200 | 4 |
| reçoit le secret de signature et l'adresse de livraison du webhook | 1 |

## Écarts depuis la génération précédente

Première génération (version `0.1.0`, spécification `v3`).

## Points à relire

- [x] `auth` : moyens basic : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai store_currency_get ; « qui suis-je » absent
- [x] `effects` : POST /wp-json/wc/v3/orders/{order_id}/refunds/preview : effet read imposé par les réglages
- [x] `i18n` : clés lyxal_i18n connect.woocommerce.name, connect.woocommerce.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : POST /wp-json/wc/v3/customers : propriétés du corps non reprises (réglages [inputs.body_omitted]) : password ; POST /wp-json/wc/v3/orders/{order_id}/refunds : propriétés du corps non reprises (réglages [inputs.body_omitted]) : compute_totals ; POST /wp-json/wc/v3/products : propriétés du corps non reprises (réglages [inputs.body_omitted]) : downloads ; POST /wp-json/wc/v3/products/{product_id}/variations : propriétés du corps non reprises (réglages [inputs.body_omitted]) : downloads ; POST /wp-json/wc/v3/shipping/zones/{zone_id}/methods : propriétés du corps non reprises (réglages [inputs.body_omitted]) : settings ; PUT /wp-json/wc/v3/customers/{id} : propriétés du corps non reprises (réglages [inputs.body_omitted]) : password ; PUT /wp-json/wc/v3/products/{id} : propriétés du corps non reprises (réglages [inputs.body_omitted]) : downloads ; PUT /wp-json/wc/v3/products/{product_id}/variations/{id} : propriétés du corps non reprises (réglages [inputs.body_omitted]) : downloads ; PUT /wp-json/wc/v3/shipping/zones/{zone_id}/methods/{id} : propriétés du corps non reprises (réglages [inputs.body_omitted]) : settings ; coupon_create.description : longueur admise 1000000 (réglages [inputs.text_lengths]) ; coupon_list.exclude : liste sans explode lue comme un texte à virgules ; coupon_list.include : liste sans explode lue comme un texte à virgules ; coupon_update.description : longueur admise 1000000 (réglages [inputs.text_lengths]) ; currency_get.currency : règle currency_code déduite du nom ; customer_list.exclude : liste sans explode lue comme un texte à virgules ; customer_list.include : liste sans explode lue comme un texte à virgules ; order_list.exclude : liste sans explode lue comme un texte à virgules ; order_list.include : liste sans explode lue comme un texte à virgules ; order_list.parent : liste sans explode lue comme un texte à virgules ; order_list.parent_exclude : liste sans explode lue comme un texte à virgules ; order_list.status : liste sans explode lue comme un texte à virgules ; order_refund_list.exclude : liste sans explode lue comme un texte à virgules ; order_refund_list.include : liste sans explode lue comme un texte à virgules ; order_refund_list.parent : liste sans explode lue comme un texte à virgules ; order_refund_list.parent_exclude : liste sans explode lue comme un texte à virgules ; paramètre context non repris (réglages [inputs] query_omitted) ; paramètre offset non repris (réglages [inputs] query_omitted) ; paramètre page non repris (réglages [inputs] query_omitted) ; product_attribute_term_create.description : longueur admise 1000000 (réglages [inputs.text_lengths]) ; product_attribute_term_list.exclude : liste sans explode lue comme un texte à virgules ; product_attribute_term_list.include : liste sans explode lue comme un texte à virgules ; product_attribute_term_update.description : longueur admise 1000000 (réglages [inputs.text_lengths]) ; product_category_create.description : longueur admise 1000000 (réglages [inputs.text_lengths]) ; product_category_list.exclude : liste sans explode lue comme un texte à virgules ; product_category_list.include : liste sans explode lue comme un texte à virgules ; product_category_update.description : longueur admise 1000000 (réglages [inputs.text_lengths]) ; product_create.description : longueur admise 1000000 (réglages [inputs.text_lengths]) ; product_create.short_description : longueur admise 200000 (réglages [inputs.text_lengths]) ; product_list.exclude : liste sans explode lue comme un texte à virgules ; product_list.include : liste sans explode lue comme un texte à virgules ; product_list.parent : liste sans explode lue comme un texte à virgules ; product_list.parent_exclude : liste sans explode lue comme un texte à virgules ; product_list.search_fields : liste sans explode lue comme un texte à virgules ; product_review_list.exclude : liste sans explode lue comme un texte à virgules ; product_review_list.include : liste sans explode lue comme un texte à virgules ; product_review_list.product : liste sans explode lue comme un texte à virgules ; product_review_list.reviewer : liste sans explode lue comme un texte à virgules ; product_review_list.reviewer_email : liste sans explode lue comme un texte à virgules ; product_review_list.reviewer_exclude : liste sans explode lue comme un texte à virgules ; product_tag_create.description : longueur admise 1000000 (réglages [inputs.text_lengths]) ; product_tag_list.exclude : liste sans explode lue comme un texte à virgules ; product_tag_list.include : liste sans explode lue comme un texte à virgules ; product_tag_update.description : longueur admise 1000000 (réglages [inputs.text_lengths]) ; product_update.description : longueur admise 1000000 (réglages [inputs.text_lengths]) ; product_update.short_description : longueur admise 200000 (réglages [inputs.text_lengths]) ; product_variation_create.description : longueur admise 1000000 (réglages [inputs.text_lengths]) ; product_variation_create.manage_stock : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; product_variation_list.exclude : liste sans explode lue comme un texte à virgules ; product_variation_list.include : liste sans explode lue comme un texte à virgules ; product_variation_list.parent : liste sans explode lue comme un texte à virgules ; product_variation_list.parent_exclude : liste sans explode lue comme un texte à virgules ; product_variation_update.description : longueur admise 1000000 (réglages [inputs.text_lengths]) ; product_variation_update.manage_stock : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; refund_list.exclude : liste sans explode lue comme un texte à virgules ; refund_list.include : liste sans explode lue comme un texte à virgules ; refund_list.parent : liste sans explode lue comme un texte à virgules ; refund_list.parent_exclude : liste sans explode lue comme un texte à virgules ; shipping_class_create.description : longueur admise 1000000 (réglages [inputs.text_lengths]) ; shipping_class_list.exclude : liste sans explode lue comme un texte à virgules ; shipping_class_list.include : liste sans explode lue comme un texte à virgules ; shipping_class_update.description : longueur admise 1000000 (réglages [inputs.text_lengths]) ; texte vide accepté dans les champs facultatifs des corps d'écriture (réglages [inputs] empty_strings)
- [x] `license` : licence de la spécification : description écrite pour Lyxal d'après la documentation publique (faits seulement), sous la licence du crate
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 3} (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs secrets retirés des réponses (output.redact) : downloads (11), meta_data (31), order_key (5), password (5), payment_url (5), settings (5)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : coupon_create, coupon_delete, coupon_update, customer_create, customer_delete, customer_update, order_create, order_delete, order_details_send, order_email_send, order_note_create, order_note_delete, order_refund_create, order_refund_delete, order_update, product_attribute_delete, product_attribute_term_delete, product_category_delete, product_create, product_delete, product_review_delete, product_tag_delete, product_update, product_variation_delete, product_variation_update, shipping_class_delete, shipping_zone_create, shipping_zone_delete, shipping_zone_location_set, shipping_zone_method_add, shipping_zone_method_remove, shipping_zone_method_update, shipping_zone_update, tax_class_create, tax_class_delete, tax_rate_create, tax_rate_delete, tax_rate_update
