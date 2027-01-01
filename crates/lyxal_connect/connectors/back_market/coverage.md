# Couverture du connecteur `back_market`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Back Market - API Guidelines, version `0.1.1` (OpenAPI 3.0.3)
* Empreinte de la spécification : `sha256:1a98cc14eeeb6e9df4cc01f8d17d1d9a7a6fade493bf07d7137b89007e84d7b9`
* Source : https://api.backmarket.dev/openapi.yaml (lue le 2026-12-31)
* Licence de la spécification : aucune : non recopiée dans le dépôt (empreinte dans coverage.md)
* Version du connecteur : `0.1.0`
* Opérations : 36 générées, 6 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `after_sales` | `care_folder_get` | `GET /ws/sav/{careFolderId}` | read | — | http_status |
| `after_sales` | `care_folder_list` | `GET /ws/sav` | read | next_url | http_status |
| `after_sales` | `care_item_transfer` | `POST /ws/sav/{careFolderId}/item-transfer` | write | — | http_status |
| `after_sales` | `care_note_set` | `POST /ws/sav/{careFolderId}/note` | write | — | http_status |
| `after_sales` | `refund_create` | `POST /ws/sav/refund` | write | — | http_status |
| `buyback` | `buyback_competitor_get` | `GET /ws/buyback/v1/competitors/{listingId}` | read | — | http_status |
| `buyback` | `buyback_counter_offer_reason_list` | `GET /ws/buyback/v1/orders/{buybackOrderId}/counter-offers/reasons` | read | — | http_status |
| `buyback` | `buyback_listing_get` | `GET /ws/buyback/v1/listings/{buybackListingId}` | read | — | http_status |
| `buyback` | `buyback_listing_list` | `GET /ws/buyback/v1/listings` | read | next_url | http_status |
| `buyback` | `buyback_listing_update` | `PUT /ws/buyback/v1/listings/{buybackListingId}` | write | — | http_status |
| `buyback` | `buyback_message_list` | `GET /ws/buyback/v1/orders/{buybackOrderId}/messages` | read | next_url | http_status |
| `buyback` | `buyback_message_send` | `POST /ws/buyback/v1/orders/{buybackOrderId}/messages` | write | — | http_status |
| `buyback` | `buyback_order_get` | `GET /ws/buyback/v1/orders/{buybackOrderId}` | read | — | http_status |
| `buyback` | `buyback_order_list` | `GET /ws/buyback/v1/orders` | read | next_url | http_status |
| `buyback` | `buyback_order_suspend` | `PUT /ws/buyback/v1/orders/{buybackOrderId}/suspend` | write | — | http_status |
| `buyback` | `buyback_order_validate` | `PUT /ws/buyback/v1/orders/{buybackOrderId}/validate` | write | — | http_status |
| `buyback` | `buyback_pending_reply_list` | `GET /ws/buyback/v1/orders/pending-reply` | read | next_url | http_status |
| `buyback` | `buyback_suspend_reason_list` | `GET /ws/buyback/v1/orders/suspend-reasons` | read | — | http_status |
| `listings` | `backbox_list` | `GET /ws/listings_bi` | read | next_url | http_status |
| `listings` | `catalog_import` | `POST /ws/listings` | write | — | http_status |
| `listings` | `category_branch_get` | `GET /ws/category/tree/{categoryId}` | read | — | http_status |
| `listings` | `category_tree_get` | `GET /ws/category/tree` | read | — | http_status |
| `listings` | `competitor_get` | `GET /ws/backbox/v1/competitors/{listingId}` | read | — | http_status |
| `listings` | `listing_find` | `GET /ws/listings/detail` | read | — | http_status |
| `listings` | `listing_get` | `GET /ws/listings/{listingId}` | read | — | http_status |
| `listings` | `listing_list` | `GET /ws/listings` | read | next_url | http_status |
| `listings` | `listing_update` | `POST /ws/listings/{listingId}` | write | — | http_status |
| `listings` | `task_get` | `GET /ws/tasks/{taskId}` | read | — | http_status |
| `orders` | `order_get` | `GET /ws/orders/{order_id}` | read | — | http_status |
| `orders` | `order_list` | `GET /ws/orders` | read | next_url | http_status |
| `orders` | `order_update` | `POST /ws/orders/{order_id}` | write | — | http_status |
| `orders` | `orderline_update` | `PATCH /ws/orderlines/{orderline_id}` | write | — | http_status |
| `shipping` | `delivery_get` | `GET /ws/shipping/v1/deliveries/{id}` | read | — | http_status |
| `shipping` | `delivery_list` | `GET /ws/shipping/v1/deliveries` | read | next_url | http_status |
| `shipping` | `return_shipment_get` | `GET /ws/shipping/v2/returns/{shipment_id}` | read | — | http_status |
| `shipping` | `return_shipment_list` | `GET /ws/shipping/v2/returns` | read | next_url | http_status |

Écrites à la main et gardées : `order_changes`.

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `GET /ws/shipping/v1/returns` | dépréciée par la spécification | automatique |
| `GET /ws/shipping/v1/returns/{id}` | dépréciée par la spécification | automatique |
| `POST /ws/orders/{order_id}/invoice` | envoi d'un fichier : non repris | réglages |
| `POST /ws/sav/{careFolderId}/msg` | formulaire multipart avec pièces jointes : non repris | réglages |
| `POST /ws/sav/{careFolderId}/problem` | formulaire multipart avec pièces jointes : non repris | réglages |
| `PUT /ws/buyback/v2/orders/{buybackOrderId}/counter-offers` | formulaire multipart avec photos obligatoires : non repris | réglages |

## Écarts depuis la génération précédente

Première génération (version `0.1.0`, spécification `0.1.1`).

## Points à relire

- [x] `auth` : moyens bearer : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai category_tree_get ; « qui suis-je » absent
- [x] `cases` : buyback_message_send : entrées du cas fixées par les réglages (files) ; order_update : entrées du cas fixées par les réglages (serial_number)
- [x] `core` : règle manquante du Core (signalée au CTO, non ajoutée) : uuid en texte (la règle uuid du Core n'accepte qu'un UUID natif) : remplacé par regex
- [x] `excluded` : exclusions automatiques à confirmer (ou opérations à écrire à la main) : GET /ws/shipping/v1/returns, GET /ws/shipping/v1/returns/{id}
- [x] `i18n` : clés lyxal_i18n connect.back_market.name, connect.back_market.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : buyback_message_send.files[].content : contenu de fichier en Base64, 4000000 caractères au plus (réglages [inputs] base64_content) ; catalog_import.catalog : longueur admise 1000000 (réglages [inputs.text_lengths]) ; delivery_list.end_date : format date-time écarté (réglages [inputs] plain) ; delivery_list.pickup_end_date : format date-time écarté (réglages [inputs] plain) ; delivery_list.pickup_start_date : format date-time écarté (réglages [inputs] plain) ; delivery_list.start_date : format date-time écarté (réglages [inputs] plain) ; listing_get.listing_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; listing_update.currency : règle currency_code déduite du nom ; listing_update.listing_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; listing_update.min_price : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; listing_update.price : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; listing_update.quantity : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; listing_update.shipping_price1 : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; listing_update.shipping_price2 : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; listing_update.shipping_price3 : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; listing_update.warranty_delay : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; return_shipment_list.end_date : format date écarté (réglages [inputs] plain) ; return_shipment_list.pickup_end_date : format date écarté (réglages [inputs] plain) ; return_shipment_list.pickup_start_date : format date écarté (réglages [inputs] plain) ; return_shipment_list.start_date : format date écarté (réglages [inputs] plain)
- [x] `license` : licence de la spécification : aucune : non recopiée dans le dépôt (empreinte dans coverage.md)
- [x] `output` : 1 succès dont la description ne dit pas le contenu, rendus tels quels sauf une page HTML (output.format any) : care_item_transfer ; listing_find : réponse entière (backmarket_id, comment, currency, grade, id, listing_id… à côté de shippings) ; refund_create : réponse en texte (output.format)
- [x] `rate_limit` : débit non déclaré (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs secrets retirés des réponses (output.redact) : documents (5)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : buyback_listing_update, buyback_order_suspend, buyback_order_validate, care_item_transfer, catalog_import, listing_update, order_update, refund_create
