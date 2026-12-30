# Couverture du connecteur `yuman`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Yuman API, version `1.3.1` (OpenAPI 3.1.0 à la forme de Swagger 2.0 (converti))
* Empreinte de la spécification : `sha256:e4e5733b896cb66b4172cd87e22e4c2630ce144980b496b9092002e730f6a98c`
* Source : https://api.yuman.io/v1/openapi
* Licence de la spécification : MIT déclarée par la description, sans son texte : non recopiée dans le dépôt (empreinte dans coverage.md, relevée en décembre 2026), lue pour les noms, chemins et schémas
* Version du connecteur : `0.1.0`
* Opérations : 151 générées, 0 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `absences` | `absence_create` | `POST /absences` | write | — | http_status |
| `absences` | `absence_delete` | `DELETE /absences/{id}` | write | — | http_status |
| `absences` | `absence_get` | `GET /absences/{id}` | read | — | http_status |
| `absences` | `absence_list` | `GET /absences` | read | page_number | http_status |
| `absences` | `absence_update` | `PATCH /absences/{id}` | write | — | http_status |
| `absences` | `user_field_list` | `GET /users/fields` | read | — | http_status |
| `absences` | `user_get` | `GET /users/{id}` | read | — | http_status |
| `absences` | `user_list` | `GET /users` | read | page_number | http_status |
| `clients` | `client_category_list` | `GET /clients/categories` | read | — | http_status |
| `clients` | `client_create` | `POST /clients` | write | — | http_status |
| `clients` | `client_delete` | `DELETE /clients/{id}` | write | — | http_status |
| `clients` | `client_field_list` | `GET /clients/fields` | read | — | http_status |
| `clients` | `client_get` | `GET /clients/{id}` | read | — | http_status |
| `clients` | `client_list` | `GET /clients` | read | page_number | http_status |
| `clients` | `client_search` | `POST /clients/filter` | read | page_number | http_status |
| `clients` | `client_stats` | `POST /clients/stats` | read | — | http_status |
| `clients` | `client_update` | `PATCH /clients/{id}` | write | — | http_status |
| `clients` | `contact_category_list` | `GET /contacts/categories` | read | — | http_status |
| `clients` | `contact_create` | `POST /contacts` | write | — | http_status |
| `clients` | `contact_delete` | `DELETE /contacts/{id}` | write | — | http_status |
| `clients` | `contact_field_list` | `GET /contacts/fields` | read | — | http_status |
| `clients` | `contact_get` | `GET /contacts/{id}` | read | — | http_status |
| `clients` | `contact_link` | `POST /contacts/{id}/link_to_client_or_site` | write | — | http_status |
| `clients` | `contact_list` | `GET /contacts` | read | page_number | http_status |
| `clients` | `contact_search` | `POST /contacts/filter` | read | page_number | http_status |
| `clients` | `contact_unlink` | `DELETE /contacts/{id}/unlink_from_client_or_site` | write | — | http_status |
| `clients` | `contact_update` | `PATCH /contacts/{id}` | write | — | http_status |
| `clients` | `site_category_list` | `GET /sites/categories` | read | — | http_status |
| `clients` | `site_create` | `POST /sites` | write | — | http_status |
| `clients` | `site_delete` | `DELETE /sites/{id}` | write | — | http_status |
| `clients` | `site_field_list` | `GET /sites/fields` | read | — | http_status |
| `clients` | `site_get` | `GET /sites/{id}` | read | — | http_status |
| `clients` | `site_list` | `GET /sites` | read | page_number | http_status |
| `clients` | `site_search` | `POST /sites/filter` | read | page_number | http_status |
| `clients` | `site_stats` | `POST /sites/stats` | read | — | http_status |
| `clients` | `site_update` | `PATCH /sites/{id}` | write | — | http_status |
| `contracts` | `contract_category_list` | `GET /contracts/categories` | read | — | http_status |
| `contracts` | `contract_create` | `POST /contracts` | write | — | http_status |
| `contracts` | `contract_delete` | `DELETE /contracts/{id}` | write | — | http_status |
| `contracts` | `contract_field_list` | `GET /contracts/fields` | read | — | http_status |
| `contracts` | `contract_get` | `GET /contracts/{id}` | read | — | http_status |
| `contracts` | `contract_list` | `GET /contracts` | read | page_number | http_status |
| `contracts` | `contract_search` | `POST /contracts/filter` | read | page_number | http_status |
| `contracts` | `contract_update` | `PATCH /contracts/{id}` | write | — | http_status |
| `equipment` | `material_category_list` | `GET /materials/categories` | read | — | http_status |
| `equipment` | `material_create` | `POST /materials` | write | — | http_status |
| `equipment` | `material_delete` | `DELETE /materials/{id}` | write | — | http_status |
| `equipment` | `material_downtime_close` | `POST /materials/{id}/downtimes/close` | write | — | http_status |
| `equipment` | `material_downtime_create` | `POST /materials/{id}/downtimes` | write | — | http_status |
| `equipment` | `material_field_list` | `GET /materials/fields` | read | — | http_status |
| `equipment` | `material_get` | `GET /materials/{id}` | read | — | http_status |
| `equipment` | `material_list` | `GET /materials` | read | page_number | http_status |
| `equipment` | `material_search` | `POST /materials/filter` | read | page_number | http_status |
| `equipment` | `material_stats` | `POST /materials/stats` | read | — | http_status |
| `equipment` | `material_update` | `PATCH /materials/{id}` | write | — | http_status |
| `equipment` | `meter_category_list` | `GET /meters/categories` | read | — | http_status |
| `equipment` | `meter_create` | `POST /meters` | write | — | http_status |
| `equipment` | `meter_delete` | `DELETE /meters/{id}` | write | — | http_status |
| `equipment` | `meter_field_list` | `GET /meters/fields` | read | — | http_status |
| `equipment` | `meter_get` | `GET /meters/{id}` | read | — | http_status |
| `equipment` | `meter_list` | `GET /meters` | read | page_number | http_status |
| `equipment` | `meter_reading_create` | `POST /meters/{id}/readings` | write | — | http_status |
| `equipment` | `meter_search` | `POST /meters/filter` | read | page_number | http_status |
| `equipment` | `meter_update` | `PATCH /meters/{id}` | write | — | http_status |
| `products` | `product_category_list` | `GET /products/categories` | read | — | http_status |
| `products` | `product_create` | `POST /products` | write | — | http_status |
| `products` | `product_delete` | `DELETE /products/{id}` | write | — | http_status |
| `products` | `product_field_list` | `GET /products/fields` | read | — | http_status |
| `products` | `product_get` | `GET /products/{id}` | read | — | http_status |
| `products` | `product_list` | `GET /products` | read | page_number | http_status |
| `products` | `product_search` | `POST /products/filter` | read | page_number | http_status |
| `products` | `product_stats` | `POST /products/stats` | read | — | http_status |
| `products` | `product_stock_modify` | `POST /products/{id}/stocks/modify` | write | — | http_status |
| `products` | `product_stock_set` | `POST /products/{id}/stocks/set` | write | — | http_status |
| `products` | `product_storehouse_list` | `GET /products/storehouses` | read | — | http_status |
| `products` | `product_update` | `PATCH /products/{id}` | write | — | http_status |
| `purchases` | `purchase_invoice_category_list` | `GET /purchase_invoices/categories` | read | — | http_status |
| `purchases` | `purchase_invoice_create` | `POST /purchase_invoices` | write | — | http_status |
| `purchases` | `purchase_invoice_delete` | `DELETE /purchase_invoices/{id}` | write | — | http_status |
| `purchases` | `purchase_invoice_field_list` | `GET /purchase_invoices/fields` | read | — | http_status |
| `purchases` | `purchase_invoice_get` | `GET /purchase_invoices/{id}` | read | — | http_status |
| `purchases` | `purchase_invoice_list` | `GET /purchase_invoices` | read | page_number | http_status |
| `purchases` | `purchase_invoice_search` | `POST /purchase_invoices/filter` | read | page_number | http_status |
| `purchases` | `purchase_invoice_update` | `PATCH /purchase_invoices/{id}` | write | — | http_status |
| `purchases` | `purchase_order_category_list` | `GET /purchase_orders/categories` | read | — | http_status |
| `purchases` | `purchase_order_create` | `POST /purchase_orders` | write | — | http_status |
| `purchases` | `purchase_order_delete` | `DELETE /purchase_orders/{id}` | write | — | http_status |
| `purchases` | `purchase_order_field_list` | `GET /purchase_orders/fields` | read | — | http_status |
| `purchases` | `purchase_order_get` | `GET /purchase_orders/{id}` | read | — | http_status |
| `purchases` | `purchase_order_list` | `GET /purchase_orders` | read | page_number | http_status |
| `purchases` | `purchase_order_search` | `POST /purchase_orders/filter` | read | page_number | http_status |
| `purchases` | `purchase_order_stats` | `POST /purchase_orders/stats` | read | — | http_status |
| `purchases` | `purchase_order_update` | `PATCH /purchase_orders/{id}` | write | — | http_status |
| `purchases` | `supplier_category_list` | `GET /suppliers/categories` | read | — | http_status |
| `purchases` | `supplier_create` | `POST /suppliers` | write | — | http_status |
| `purchases` | `supplier_delete` | `DELETE /suppliers/{id}` | write | — | http_status |
| `purchases` | `supplier_field_list` | `GET /suppliers/fields` | read | — | http_status |
| `purchases` | `supplier_get` | `GET /suppliers/{id}` | read | — | http_status |
| `purchases` | `supplier_list` | `GET /suppliers` | read | page_number | http_status |
| `purchases` | `supplier_product_create` | `POST /suppliers/{id}/product_suppliers` | write | — | http_status |
| `purchases` | `supplier_product_delete` | `DELETE /suppliers/{id}/product_suppliers/{product_supplier_id}` | write | — | http_status |
| `purchases` | `supplier_product_list` | `GET /suppliers/{id}/product_suppliers` | read | — | http_status |
| `purchases` | `supplier_product_update` | `PATCH /suppliers/{id}/product_suppliers/{product_supplier_id}` | write | — | http_status |
| `purchases` | `supplier_search` | `POST /suppliers/filter` | read | page_number | http_status |
| `purchases` | `supplier_stats` | `POST /suppliers/stats` | read | — | http_status |
| `purchases` | `supplier_update` | `PATCH /suppliers/{id}` | write | — | http_status |
| `sales` | `billing_category_get` | `GET /billing_categories/{id}` | read | — | http_status |
| `sales` | `billing_category_list` | `GET /billing_categories` | read | page_number | http_status |
| `sales` | `invoice_category_list` | `GET /invoices/categories` | read | — | http_status |
| `sales` | `invoice_create` | `POST /invoices` | write | — | http_status |
| `sales` | `invoice_delete` | `DELETE /invoices/{id}` | write | — | http_status |
| `sales` | `invoice_field_list` | `GET /invoices/fields` | read | — | http_status |
| `sales` | `invoice_get` | `GET /invoices/{id}` | read | — | http_status |
| `sales` | `invoice_list` | `GET /invoices` | read | page_number | http_status |
| `sales` | `invoice_search` | `POST /invoices/filter` | read | page_number | http_status |
| `sales` | `invoice_stats` | `POST /invoices/stats` | read | — | http_status |
| `sales` | `invoice_update` | `PATCH /invoices/{id}` | write | — | http_status |
| `sales` | `payment_create` | `POST /payments` | write | — | http_status |
| `sales` | `quote_category_list` | `GET /quotes/categories` | read | — | http_status |
| `sales` | `quote_create` | `POST /quotes` | write | — | http_status |
| `sales` | `quote_delete` | `DELETE /quotes/{id}` | write | — | http_status |
| `sales` | `quote_field_list` | `GET /quotes/fields` | read | — | http_status |
| `sales` | `quote_get` | `GET /quotes/{id}` | read | — | http_status |
| `sales` | `quote_list` | `GET /quotes` | read | page_number | http_status |
| `sales` | `quote_search` | `POST /quotes/filter` | read | page_number | http_status |
| `sales` | `quote_stats` | `POST /quotes/stats` | read | — | http_status |
| `sales` | `quote_update` | `PATCH /quotes/{id}` | write | — | http_status |
| `sales` | `vat_rate_list` | `GET /vat_rates` | read | page_number | http_status |
| `workorders` | `workorder_category_list` | `GET /workorders/categories` | read | — | http_status |
| `workorders` | `workorder_create` | `POST /workorders` | write | — | http_status |
| `workorders` | `workorder_custom_form_add` | `POST /workorders/{id}/custom_forms` | write | — | http_status |
| `workorders` | `workorder_custom_form_list` | `GET /workorders/custom_forms` | read | — | http_status |
| `workorders` | `workorder_custom_form_remove` | `DELETE /workorders/{workorder_id}/custom_forms/{id}` | write | — | http_status |
| `workorders` | `workorder_delete` | `DELETE /workorders/{id}` | write | — | http_status |
| `workorders` | `workorder_demand_category_list` | `GET /workorder_demands/categories` | read | — | http_status |
| `workorders` | `workorder_demand_create` | `POST /workorder_demands` | write | — | http_status |
| `workorders` | `workorder_demand_delete` | `DELETE /workorder_demands/{id}` | write | — | http_status |
| `workorders` | `workorder_demand_field_list` | `GET /workorder_demands/fields` | read | — | http_status |
| `workorders` | `workorder_demand_get` | `GET /workorder_demands/{id}` | read | — | http_status |
| `workorders` | `workorder_demand_list` | `GET /workorder_demands` | read | page_number | http_status |
| `workorders` | `workorder_demand_search` | `POST /workorder_demands/filter` | read | page_number | http_status |
| `workorders` | `workorder_demand_stats` | `POST /workorder_demands/stats` | read | — | http_status |
| `workorders` | `workorder_demand_update` | `PATCH /workorder_demands/{id}` | write | — | http_status |
| `workorders` | `workorder_field_list` | `GET /workorders/fields` | read | — | http_status |
| `workorders` | `workorder_get` | `GET /workorders/{id}` | read | — | http_status |
| `workorders` | `workorder_list` | `GET /workorders` | read | page_number | http_status |
| `workorders` | `workorder_material_add` | `POST /workorders/{workorder_id}/materials` | write | — | http_status |
| `workorders` | `workorder_material_remove` | `DELETE /workorders/{workorder_id}/materials/{id}` | write | — | http_status |
| `workorders` | `workorder_search` | `POST /workorders/filter` | read | page_number | http_status |
| `workorders` | `workorder_stats` | `POST /workorders/stats` | read | — | http_status |
| `workorders` | `workorder_update` | `PATCH /workorders/{id}` | write | — | http_status |

Écrites à la main et gardées : `workorder_changes`.

## Opérations exclues

Aucune.

## Écarts depuis la génération précédente

Version `0.1.1` (spécification `1.3.1`) : ajouts ou modifications compatibles.
* Modifiées : `supplier_create`, `supplier_update`

## Points à relire

- [x] `auth` : moyens bearer : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai user_list ; « qui suis-je » absent
- [x] `cases` : client_create : entrées du cas fixées par les réglages (active, end_of_month, payment_delay, prospect) ; client_update : entrées du cas fixées par les réglages (active, end_of_month, payment_delay) ; invoice_create : entrées du cas fixées par les réglages (credit_note, end_of_month) ; invoice_search : exemple de réponse sans /items : liste vide ajoutée au cas ; invoice_update : entrées du cas fixées par les réglages (end_of_month) ; payment_create : entrées du cas fixées par les réglages (amount_cents) ; purchase_invoice_search : exemple de réponse sans /items : liste vide ajoutée au cas ; quote_search : exemple de réponse sans /items : liste vide ajoutée au cas ; site_create : entrées du cas fixées par les réglages (default_technician_id) ; site_update : entrées du cas fixées par les réglages (default_technician_id) ; supplier_create : entrées du cas fixées par les réglages (active) ; supplier_product_create : entrées du cas fixées par les réglages (reference) ; supplier_product_update : entrées du cas fixées par les réglages (reference) ; supplier_search : exemple de réponse sans /items : liste vide ajoutée au cas ; supplier_update : entrées du cas fixées par les réglages (active) ; textes d'exemple remplacés par des textes fictifs ([cases.replace]) : 10
- [x] `effects` : POST /clients/filter : effet read imposé par les réglages ; POST /clients/stats : effet read imposé par les réglages ; POST /contacts/filter : effet read imposé par les réglages ; POST /contracts/filter : effet read imposé par les réglages ; POST /invoices/filter : effet read imposé par les réglages ; POST /invoices/stats : effet read imposé par les réglages ; POST /materials/filter : effet read imposé par les réglages ; POST /materials/stats : effet read imposé par les réglages ; POST /meters/filter : effet read imposé par les réglages ; POST /products/filter : effet read imposé par les réglages ; POST /products/stats : effet read imposé par les réglages ; POST /purchase_invoices/filter : effet read imposé par les réglages ; POST /purchase_orders/filter : effet read imposé par les réglages ; POST /purchase_orders/stats : effet read imposé par les réglages ; POST /quotes/filter : effet read imposé par les réglages ; POST /quotes/stats : effet read imposé par les réglages ; POST /sites/filter : effet read imposé par les réglages ; POST /sites/stats : effet read imposé par les réglages ; POST /suppliers/filter : effet read imposé par les réglages ; POST /suppliers/stats : effet read imposé par les réglages ; POST /workorder_demands/filter : effet read imposé par les réglages ; POST /workorder_demands/stats : effet read imposé par les réglages ; POST /workorders/filter : effet read imposé par les réglages ; POST /workorders/stats : effet read imposé par les réglages
- [x] `i18n` : clés lyxal_i18n connect.yuman.name, connect.yuman.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : DELETE /suppliers/{id}/product_suppliers/{product_supplier_id} : paramètre de chemin product_supplier_id sans schéma, lu comme un texte ; DELETE /workorders/{workorder_id}/custom_forms/{id} : paramètre de chemin workorder_id sans schéma, lu comme un texte ; DELETE /workorders/{workorder_id}/materials/{id} : paramètre de chemin workorder_id sans schéma, lu comme un texte ; PATCH /suppliers/{id}/product_suppliers/{product_supplier_id} : paramètre de chemin product_supplier_id sans schéma, lu comme un texte ; POST /workorders/{id}/custom_forms : paramètre de chemin id sans schéma, lu comme un texte ; POST /workorders/{workorder_id}/materials : paramètre de chemin workorder_id sans schéma, lu comme un texte ; absence_list.embed : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; client_list.embed : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; client_search.embed : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; contact_list.embed : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; contact_search.embed : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; contract_search.embed : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; invoice_search.embed : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; material_list.embed : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; material_search.embed : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; meter_list.embed : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; meter_search.embed : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; payment_create.amount_currency : règle currency_code déduite du nom ; product_list.embed : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; purchase_invoice_search.embed : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; purchase_order_search.embed : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; quote_search.embed : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; site_list.embed : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; site_search.embed : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; supplier_list.embed : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; supplier_search.embed : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; user_get.embed : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; user_list.embed : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; vat_rate_list.embed : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; workorder_demand_list.embed : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; workorder_demand_search.embed : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; workorder_list.embed : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; workorder_search.embed : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé
- [x] `license` : licence de la spécification : MIT déclarée par la description, sans son texte : non recopiée dans le dépôt (empreinte dans coverage.md, relevée en décembre 2026), lue pour les noms, chemins et schémas
- [x] `output` : client_stats : réponse entière (aggregate, data, field, labels à côté de group_by) ; invoice_stats : réponse entière (aggregate, data, field, labels à côté de group_by) ; material_stats : réponse entière (aggregate, data, field, labels à côté de group_by) ; product_stats : réponse entière (aggregate, data, field, labels à côté de group_by) ; product_storehouse_list : réponse entière (total_entries à côté de items) ; purchase_order_stats : réponse entière (aggregate, data, field, labels à côté de group_by) ; quote_stats : réponse entière (aggregate, data, field, labels à côté de group_by) ; site_stats : réponse entière (aggregate, data, field, labels à côté de group_by) ; supplier_stats : réponse entière (aggregate, data, field, labels à côté de group_by) ; workorder_demand_stats : réponse entière (aggregate, data, field, labels à côté de group_by) ; workorder_stats : réponse entière (aggregate, data, field, labels à côté de group_by)
- [x] `pagination` : client_category_list : liste sans pagination reconnue (none) ; client_field_list : liste sans pagination reconnue (none) ; contact_category_list : liste sans pagination reconnue (none) ; contact_field_list : liste sans pagination reconnue (none) ; contract_category_list : liste sans pagination reconnue (none) ; contract_field_list : liste sans pagination reconnue (none) ; invoice_category_list : liste sans pagination reconnue (none) ; invoice_field_list : liste sans pagination reconnue (none) ; material_category_list : liste sans pagination reconnue (none) ; material_field_list : liste sans pagination reconnue (none) ; meter_category_list : liste sans pagination reconnue (none) ; meter_field_list : liste sans pagination reconnue (none) ; product_category_list : liste sans pagination reconnue (none) ; product_field_list : liste sans pagination reconnue (none) ; purchase_invoice_category_list : liste sans pagination reconnue (none) ; purchase_invoice_field_list : liste sans pagination reconnue (none) ; purchase_order_category_list : liste sans pagination reconnue (none) ; purchase_order_field_list : liste sans pagination reconnue (none) ; quote_category_list : liste sans pagination reconnue (none) ; quote_field_list : liste sans pagination reconnue (none) ; site_category_list : liste sans pagination reconnue (none) ; site_field_list : liste sans pagination reconnue (none) ; supplier_category_list : liste sans pagination reconnue (none) ; supplier_field_list : liste sans pagination reconnue (none) ; user_field_list : liste sans pagination reconnue (none) ; workorder_category_list : liste sans pagination reconnue (none) ; workorder_custom_form_list : liste sans pagination reconnue (none) ; workorder_demand_category_list : liste sans pagination reconnue (none) ; workorder_demand_field_list : liste sans pagination reconnue (none) ; workorder_field_list : liste sans pagination reconnue (none)
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 2} (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs secrets retirés des réponses (output.redact) : signature_url (13)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : absence_delete, client_delete, contact_delete, contact_unlink, contract_delete, invoice_delete, material_delete, meter_delete, payment_create, product_delete, purchase_invoice_delete, purchase_order_delete, quote_delete, site_delete, supplier_delete, supplier_product_delete, workorder_custom_form_remove, workorder_delete, workorder_demand_delete, workorder_material_remove
