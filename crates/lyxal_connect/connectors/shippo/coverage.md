# Couverture du connecteur `shippo`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Shippo external API., version `2018-02-08` (OpenAPI 3.1.0)
* Empreinte de la spécification : `sha256:a3aa93bde917f537f18d6298625f8ac416697a10d4f519f0fd9dbf493dee1cd7`
* Source : https://docs.goshippo.com/spec/shippoapi/public-api.yaml (lue le 2026-12-31)
* Licence de la spécification : aucune : non recopiée dans le dépôt (empreinte dans coverage.md)
* Version du connecteur : `0.1.0`
* Opérations : 53 générées, 19 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `addresses` | `address_create` | `POST /addresses` | write | — | http_status |
| `addresses` | `address_get` | `GET /addresses/{AddressId}` | read | — | http_status |
| `addresses` | `address_list` | `GET /addresses` | read | next_url | http_status |
| `addresses` | `address_validate` | `GET /addresses/{AddressId}/validate` | read | — | http_status |
| `carriers` | `carrier_account_get` | `GET /carrier_accounts/{CarrierAccountId}` | read | — | http_status |
| `carriers` | `carrier_account_list` | `GET /carrier_accounts` | read | next_url | http_status |
| `customs` | `customs_declaration_create` | `POST /customs/declarations` | write | — | http_status |
| `customs` | `customs_declaration_get` | `GET /customs/declarations/{CustomsDeclarationId}` | read | — | http_status |
| `customs` | `customs_declaration_list` | `GET /customs/declarations` | read | next_url | http_status |
| `customs` | `customs_item_create` | `POST /customs/items` | write | — | http_status |
| `customs` | `customs_item_get` | `GET /customs/items/{CustomsItemId}` | read | — | http_status |
| `customs` | `customs_item_list` | `GET /customs/items` | read | next_url | http_status |
| `labels` | `batch_create` | `POST /batches` | write | — | http_status |
| `labels` | `batch_get` | `GET /batches/{BatchId}` | read | — | http_status |
| `labels` | `batch_purchase` | `POST /batches/{BatchId}/purchase` | write | — | http_status |
| `labels` | `batch_shipment_add` | `POST /batches/{BatchId}/add_shipments` | write | — | http_status |
| `labels` | `batch_shipment_remove` | `POST /batches/{BatchId}/remove_shipments` | write | — | http_status |
| `labels` | `manifest_get` | `GET /manifests/{ManifestId}` | read | — | http_status |
| `labels` | `manifest_list` | `GET /manifests` | read | next_url | http_status |
| `labels` | `refund_get` | `GET /refunds/{RefundId}` | read | — | http_status |
| `labels` | `refund_list` | `GET /refunds/` | read | — | http_status |
| `labels` | `transaction_get` | `GET /transactions/{TransactionId}` | read | — | http_status |
| `labels` | `transaction_list` | `GET /transactions` | read | next_url | http_status |
| `orders` | `order_create` | `POST /orders` | write | — | http_status |
| `orders` | `order_get` | `GET /orders/{OrderId}` | read | — | http_status |
| `orders` | `order_list` | `GET /orders` | read | next_url | http_status |
| `orders` | `order_packing_slip_get` | `GET /orders/{OrderId}/packingslip/` | read | — | http_status |
| `parcels` | `carrier_parcel_template_get` | `GET /parcel-templates/{CarrierParcelTemplateToken}` | read | — | http_status |
| `parcels` | `carrier_parcel_template_list` | `GET /parcel-templates` | read | — | http_status |
| `parcels` | `parcel_create` | `POST /parcels` | write | — | http_status |
| `parcels` | `parcel_get` | `GET /parcels/{ParcelId}` | read | — | http_status |
| `parcels` | `parcel_list` | `GET /parcels` | read | next_url | http_status |
| `parcels` | `user_parcel_template_create` | `POST /user-parcel-templates` | write | — | http_status |
| `parcels` | `user_parcel_template_delete` | `DELETE /user-parcel-templates/{UserParcelTemplateObjectId}` | write | — | http_status |
| `parcels` | `user_parcel_template_get` | `GET /user-parcel-templates/{UserParcelTemplateObjectId}` | read | — | http_status |
| `parcels` | `user_parcel_template_list` | `GET /user-parcel-templates` | read | — | http_status |
| `parcels` | `user_parcel_template_update` | `PUT /user-parcel-templates/{UserParcelTemplateObjectId}` | write | — | http_status |
| `shipments` | `checkout_parcel_template_delete` | `DELETE /live-rates/settings/parcel-template` | write | — | http_status |
| `shipments` | `checkout_parcel_template_get` | `GET /live-rates/settings/parcel-template` | read | — | http_status |
| `shipments` | `checkout_parcel_template_update` | `PUT /live-rates/settings/parcel-template` | write | — | http_status |
| `shipments` | `live_rate_create` | `POST /live-rates` | write | — | http_status |
| `shipments` | `rate_get` | `GET /rates/{RateId}` | read | — | http_status |
| `shipments` | `service_group_create` | `POST /service-groups` | write | — | http_status |
| `shipments` | `service_group_delete` | `DELETE /service-groups/{ServiceGroupId}` | write | — | http_status |
| `shipments` | `service_group_list` | `GET /service-groups` | read | — | http_status |
| `shipments` | `service_group_update` | `PUT /service-groups` | write | — | http_status |
| `shipments` | `shipment_create` | `POST /shipments` | write | — | http_status |
| `shipments` | `shipment_get` | `GET /shipments/{ShipmentId}` | read | — | http_status |
| `shipments` | `shipment_list` | `GET /shipments` | read | next_url | http_status |
| `shipments` | `shipment_rate_list` | `GET /shipments/{ShipmentId}/rates` | read | next_url | http_status |
| `shipments` | `shipment_rate_list_by_currency` | `GET /shipments/{ShipmentId}/rates/{CurrencyCode}` | read | next_url | http_status |
| `tracking` | `tracking_create` | `POST /tracks` | write | — | http_status |
| `tracking` | `tracking_get` | `GET /tracks/{Carrier}/{TrackingNumber}` | read | — | http_status |

Écrites à la main et gardées : `manifest_create`, `pickup_create`, `refund_create`, `transaction_changes`, `transaction_create`.

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `DELETE /webhooks/{webhookId}` | les webhooks se règlent dans Shippo | réglages |
| `GET /carrier_accounts/reg-status` | suivi de l'ouverture d'un compte de transporteur, faite dans Shippo | réglages |
| `GET /carrier_accounts/{CarrierAccountObjectId}/signin/initiate` | redirection vers la connexion d'un transporteur | réglages |
| `GET /shippo-accounts` | comptes gérés d'une plateforme : hors de ce connecteur | réglages |
| `GET /shippo-accounts/{ShippoAccountId}` | comptes gérés d'une plateforme : hors de ce connecteur | réglages |
| `GET /webhooks` | leur adresse peut porter une clé de réception ; ils se règlent dans Shippo | réglages |
| `GET /webhooks/{webhookId}` | leur adresse peut porter une clé de réception | réglages |
| `POST /carrier_accounts` | reçoit les identifiants d'un compte de transporteur : à relier dans Shippo | réglages |
| `POST /carrier_accounts/register/new` | ouvre un compte chez un transporteur et accepte ses conditions : à faire dans Shippo | réglages |
| `POST /embedded/authz` | rend un jeton d'accès (JWT) | réglages |
| `POST /manifests` | écrite à la main (manifest_create) : réponse propre, un échec y est rendu dans un 2xx | réglages |
| `POST /pickups` | écrite à la main (pickup_create) : réponse propre, un échec y est rendu dans un 2xx | réglages |
| `POST /refunds` | écrite à la main (refund_create) : réponse propre, un échec y est rendu dans un 2xx | réglages |
| `POST /shippo-accounts` | comptes gérés d'une plateforme : hors de ce connecteur | réglages |
| `POST /transactions` | écrite à la main (transaction_create) : réponse propre, un échec y est rendu dans un 2xx | réglages |
| `POST /webhooks` | enverrait les données des envois vers une adresse libre | réglages |
| `PUT /carrier_accounts/{CarrierAccountId}` | reçoit les identifiants d'un compte de transporteur | réglages |
| `PUT /shippo-accounts/{ShippoAccountId}` | comptes gérés d'une plateforme : hors de ce connecteur | réglages |
| `PUT /webhooks/{webhookId}` | enverrait les données des envois vers une adresse libre | réglages |

## Écarts depuis la génération précédente

Première génération (version `0.1.0`, spécification `2018-02-08`).

## Points à relire

- [x] `auth` : moyens bearer : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai carrier_parcel_template_list ; « qui suis-je » absent
- [x] `cases` : address_create : entrées du cas fixées par les réglages (street3, street_no) ; order_create : entrées du cas fixées par les réglages (to_address) ; textes d'exemple remplacés par des textes fictifs ([cases.replace]) : 1
- [x] `i18n` : clés lyxal_i18n connect.shippo.name, connect.shippo.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : address_create.country : règle country_code_iso2 déduite du nom ; batch_create.batch_shipments[].shipment.address_from : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; batch_create.batch_shipments[].shipment.address_return : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; batch_create.batch_shipments[].shipment.address_to : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; batch_create.batch_shipments[].shipment.customs_declaration : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; batch_create.batch_shipments[].shipment.extra.COD : objet de plus de 4 niveaux, taille sérialisée bornée ; batch_create.batch_shipments[].shipment.extra.accounts_receivable_customer_account : objet de plus de 4 niveaux, taille sérialisée bornée ; batch_create.batch_shipments[].shipment.extra.alcohol : objet de plus de 4 niveaux, taille sérialisée bornée ; batch_create.batch_shipments[].shipment.extra.appropriation_number : objet de plus de 4 niveaux, taille sérialisée bornée ; batch_create.batch_shipments[].shipment.extra.bill_of_lading_number : objet de plus de 4 niveaux, taille sérialisée bornée ; batch_create.batch_shipments[].shipment.extra.billing : objet de plus de 4 niveaux, taille sérialisée bornée ; batch_create.batch_shipments[].shipment.extra.cod_number : objet de plus de 4 niveaux, taille sérialisée bornée ; batch_create.batch_shipments[].shipment.extra.customer_reference : objet de plus de 4 niveaux, taille sérialisée bornée ; batch_create.batch_shipments[].shipment.extra.dangerous_goods : objet de plus de 4 niveaux, taille sérialisée bornée ; batch_create.batch_shipments[].shipment.extra.dealer_order_number : objet de plus de 4 niveaux, taille sérialisée bornée ; batch_create.batch_shipments[].shipment.extra.dept_number : objet de plus de 4 niveaux, taille sérialisée bornée ; batch_create.batch_shipments[].shipment.extra.dry_ice : objet de plus de 4 niveaux, taille sérialisée bornée ; batch_create.batch_shipments[].shipment.extra.fda_product_code : objet de plus de 4 niveaux, taille sérialisée bornée ; batch_create.batch_shipments[].shipment.extra.healthcare_handling : objet de plus de 4 niveaux, taille sérialisée bornée ; batch_create.batch_shipments[].shipment.extra.insurance : objet de plus de 4 niveaux, taille sérialisée bornée ; batch_create.batch_shipments[].shipment.extra.invoice_number : objet de plus de 4 niveaux, taille sérialisée bornée ; batch_create.batch_shipments[].shipment.extra.manifest_number : objet de plus de 4 niveaux, taille sérialisée bornée ; batch_create.batch_shipments[].shipment.extra.model_number : objet de plus de 4 niveaux, taille sérialisée bornée ; batch_create.batch_shipments[].shipment.extra.part_number : objet de plus de 4 niveaux, taille sérialisée bornée ; batch_create.batch_shipments[].shipment.extra.po_number : objet de plus de 4 niveaux, taille sérialisée bornée ; batch_create.batch_shipments[].shipment.extra.production_code : objet de plus de 4 niveaux, taille sérialisée bornée ; batch_create.batch_shipments[].shipment.extra.purchase_request_number : objet de plus de 4 niveaux, taille sérialisée bornée ; batch_create.batch_shipments[].shipment.extra.return_service_type : oneOf : première forme retenue ; batch_create.batch_shipments[].shipment.extra.rma_number : objet de plus de 4 niveaux, taille sérialisée bornée ; batch_create.batch_shipments[].shipment.extra.salesperson_number : objet de plus de 4 niveaux, taille sérialisée bornée ; batch_create.batch_shipments[].shipment.extra.serial_number : objet de plus de 4 niveaux, taille sérialisée bornée ; batch_create.batch_shipments[].shipment.extra.store_number : objet de plus de 4 niveaux, taille sérialisée bornée ; batch_create.batch_shipments[].shipment.extra.transaction_reference_number : objet de plus de 4 niveaux, taille sérialisée bornée ; batch_shipment_add.body[].shipment.address_from : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; batch_shipment_add.body[].shipment.address_return : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; batch_shipment_add.body[].shipment.address_to : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; batch_shipment_add.body[].shipment.customs_declaration : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; batch_shipment_add.body[].shipment.extra.COD : objet de plus de 4 niveaux, taille sérialisée bornée ; batch_shipment_add.body[].shipment.extra.accounts_receivable_customer_account : objet de plus de 4 niveaux, taille sérialisée bornée ; batch_shipment_add.body[].shipment.extra.alcohol : objet de plus de 4 niveaux, taille sérialisée bornée ; batch_shipment_add.body[].shipment.extra.appropriation_number : objet de plus de 4 niveaux, taille sérialisée bornée ; batch_shipment_add.body[].shipment.extra.bill_of_lading_number : objet de plus de 4 niveaux, taille sérialisée bornée ; batch_shipment_add.body[].shipment.extra.billing : objet de plus de 4 niveaux, taille sérialisée bornée ; batch_shipment_add.body[].shipment.extra.cod_number : objet de plus de 4 niveaux, taille sérialisée bornée ; batch_shipment_add.body[].shipment.extra.customer_reference : objet de plus de 4 niveaux, taille sérialisée bornée ; batch_shipment_add.body[].shipment.extra.dangerous_goods : objet de plus de 4 niveaux, taille sérialisée bornée ; batch_shipment_add.body[].shipment.extra.dealer_order_number : objet de plus de 4 niveaux, taille sérialisée bornée ; batch_shipment_add.body[].shipment.extra.dept_number : objet de plus de 4 niveaux, taille sérialisée bornée ; batch_shipment_add.body[].shipment.extra.dry_ice : objet de plus de 4 niveaux, taille sérialisée bornée ; batch_shipment_add.body[].shipment.extra.fda_product_code : objet de plus de 4 niveaux, taille sérialisée bornée ; batch_shipment_add.body[].shipment.extra.healthcare_handling : objet de plus de 4 niveaux, taille sérialisée bornée ; batch_shipment_add.body[].shipment.extra.insurance : objet de plus de 4 niveaux, taille sérialisée bornée ; batch_shipment_add.body[].shipment.extra.invoice_number : objet de plus de 4 niveaux, taille sérialisée bornée ; batch_shipment_add.body[].shipment.extra.manifest_number : objet de plus de 4 niveaux, taille sérialisée bornée ; batch_shipment_add.body[].shipment.extra.model_number : objet de plus de 4 niveaux, taille sérialisée bornée ; batch_shipment_add.body[].shipment.extra.part_number : objet de plus de 4 niveaux, taille sérialisée bornée ; batch_shipment_add.body[].shipment.extra.po_number : objet de plus de 4 niveaux, taille sérialisée bornée ; batch_shipment_add.body[].shipment.extra.production_code : objet de plus de 4 niveaux, taille sérialisée bornée ; batch_shipment_add.body[].shipment.extra.purchase_request_number : objet de plus de 4 niveaux, taille sérialisée bornée ; batch_shipment_add.body[].shipment.extra.return_service_type : oneOf : première forme retenue ; batch_shipment_add.body[].shipment.extra.rma_number : objet de plus de 4 niveaux, taille sérialisée bornée ; batch_shipment_add.body[].shipment.extra.salesperson_number : objet de plus de 4 niveaux, taille sérialisée bornée ; batch_shipment_add.body[].shipment.extra.serial_number : objet de plus de 4 niveaux, taille sérialisée bornée ; batch_shipment_add.body[].shipment.extra.store_number : objet de plus de 4 niveaux, taille sérialisée bornée ; batch_shipment_add.body[].shipment.extra.transaction_reference_number : objet de plus de 4 niveaux, taille sérialisée bornée ; customs_declaration_create.address_importer.country : règle country_code_iso2 déduite du nom ; customs_declaration_create.duties_payor.address.country : règle country_code_iso2 déduite du nom ; customs_declaration_create.items[].origin_country : règle country_code_iso2 déduite du nom ; customs_declaration_create.items[].value_currency : règle currency_code déduite du nom ; customs_item_create.origin_country : règle country_code_iso2 déduite du nom ; customs_item_create.value_currency : règle currency_code déduite du nom ; en-tête SHIPPO-ACCOUNT-ID non repris (réglages [inputs] headers_omitted) ; live_rate_create.address_from : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; live_rate_create.address_to : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; live_rate_create.line_items[].currency : règle currency_code déduite du nom ; live_rate_create.line_items[].manufacture_country : règle country_code_iso2 déduite du nom ; live_rate_create.parcel : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; order_create.currency : règle currency_code déduite du nom ; order_create.from_address.country : règle country_code_iso2 déduite du nom ; order_create.line_items[].currency : règle currency_code déduite du nom ; order_create.line_items[].manufacture_country : règle country_code_iso2 déduite du nom ; order_create.shipping_cost_currency : règle currency_code déduite du nom ; order_create.to_address.country : règle country_code_iso2 déduite du nom ; parcel_create.extra.COD.currency : règle currency_code déduite du nom ; parcel_create.extra.insurance.currency : règle currency_code déduite du nom ; parcel_create.template : oneOf : première forme retenue ; service_group_create.flat_rate_currency : règle currency_code déduite du nom ; service_group_create.free_shipping_threshold_currency : règle currency_code déduite du nom ; service_group_update.flat_rate_currency : règle currency_code déduite du nom ; service_group_update.free_shipping_threshold_currency : règle currency_code déduite du nom ; shipment_create.address_from : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; shipment_create.address_return : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; shipment_create.address_to : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; shipment_create.customs_declaration : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; shipment_create.extra.COD.currency : règle currency_code déduite du nom ; shipment_create.extra.billing.country : règle country_code_iso2 déduite du nom ; shipment_create.extra.insurance.currency : règle currency_code déduite du nom ; shipment_create.extra.return_service_type : oneOf : première forme retenue ; shipment_rate_list_by_currency.currency_code : règle currency_code déduite du nom
- [x] `license` : licence de la spécification : aucune : non recopiée dans le dépôt (empreinte dans coverage.md)
- [x] `output` : order_packing_slip_get : réponse entière (created, expires, slip_url à côté de warning)
- [x] `pagination` : carrier_parcel_template_list : liste sans pagination reconnue (none) ; refund_list : liste sans pagination reconnue (none) ; user_parcel_template_list : liste sans pagination reconnue (none)
- [x] `rate_limit` : débit non déclaré (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs au nom secret acceptés avec leur raison ([secrets.exceptions]) : default_servicelevel_token, extended_token, label_url, pickup_create:confirmation_code, service_level_token, servicelevel_token, token ; champs secrets retirés des réponses (output.redact) : parameters (2), verification_pin (2) ; entrées au nom secret acceptées avec leur raison ([secrets.inputs]) : *service_level_token, *servicelevel_token, *template_token
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : batch_purchase, checkout_parcel_template_delete, service_group_delete, tracking_create, user_parcel_template_delete
- [x] `webhooks` : webhooks lus (vérification, poignée de main et cycle de vie à écrire à la main, CONNECTORS.md §14) : batch, track, transaction
