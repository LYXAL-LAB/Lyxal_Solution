# Couverture du connecteur `webflow`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Data API, version `2.0.0` (OpenAPI 3.1.0)
* Empreinte de la spécification : `sha256:a765cfec420d5f9c3dc4fe5af81396594a27547a591ba6c25ac1248e64a967f7`
* Source : https://github.com/webflow/openapi-spec (openapi/v2.yml, Data API 2.0.0, lue le 2026-12-24)
* Licence de la spécification : MIT (Copyright 2024 Webflow), recopiée dans specs/webflow/LICENSE
* Version du connecteur : `0.1.0`
* Opérations : 115 générées, 11 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `analytics` | `time_on_page_report_get` | `GET /sites/{site_id}/analyze/reports/time_on_page` | read | — | json_pointer |
| `analytics` | `top_dimension_report_get` | `GET /sites/{site_id}/analyze/reports/top_dimensions` | read | — | json_pointer |
| `analytics` | `top_event_report_get` | `GET /sites/{site_id}/analyze/reports/top_events` | read | — | json_pointer |
| `analytics` | `top_page_report_get` | `GET /sites/{site_id}/analyze/reports/top_pages` | read | — | json_pointer |
| `analytics` | `traffic_report_get` | `GET /sites/{site_id}/analyze/reports/traffic` | read | — | json_pointer |
| `assets` | `asset_delete` | `DELETE /assets/{asset_id}` | write | — | json_pointer |
| `assets` | `asset_folder_create` | `POST /sites/{site_id}/asset_folders` | write | — | json_pointer |
| `assets` | `asset_folder_get` | `GET /asset_folders/{asset_folder_id}` | read | — | json_pointer |
| `assets` | `asset_folder_list` | `GET /sites/{site_id}/asset_folders` | read | — | json_pointer |
| `assets` | `asset_get` | `GET /assets/{asset_id}` | read | — | json_pointer |
| `assets` | `asset_list` | `GET /sites/{site_id}/assets` | read | offset_limit | json_pointer |
| `assets` | `asset_update` | `PATCH /assets/{asset_id}` | write | — | json_pointer |
| `assets` | `font_delete` | `DELETE /sites/{site_id}/custom_fonts/{font_id}` | write | — | json_pointer |
| `assets` | `font_get` | `GET /sites/{site_id}/custom_fonts/{font_id}` | read | — | json_pointer |
| `assets` | `font_list` | `GET /sites/{site_id}/custom_fonts` | read | offset_limit | json_pointer |
| `assets` | `font_update` | `PATCH /sites/{site_id}/custom_fonts/{font_id}` | write | — | json_pointer |
| `cms` | `collection_create` | `POST /sites/{site_id}/collections` | write | — | json_pointer |
| `cms` | `collection_delete` | `DELETE /collections/{collection_id}` | write | — | json_pointer |
| `cms` | `collection_field_create` | `POST /collections/{collection_id}/fields` | write | — | json_pointer |
| `cms` | `collection_field_delete` | `DELETE /collections/{collection_id}/fields/{field_id}` | write | — | json_pointer |
| `cms` | `collection_field_update` | `PATCH /collections/{collection_id}/fields/{field_id}` | write | — | json_pointer |
| `cms` | `collection_get` | `GET /collections/{collection_id}` | read | — | json_pointer |
| `cms` | `collection_list` | `GET /sites/{site_id}/collections` | read | — | json_pointer |
| `cms` | `collection_update` | `PATCH /collections/{collection_id}` | write | — | json_pointer |
| `cms` | `item_bulk_delete` | `DELETE /collections/{collection_id}/items` | write | — | json_pointer |
| `cms` | `item_bulk_update` | `PATCH /collections/{collection_id}/items` | write | — | json_pointer |
| `cms` | `item_create` | `POST /collections/{collection_id}/items` | write | — | json_pointer |
| `cms` | `item_delete` | `DELETE /collections/{collection_id}/items/{item_id}` | write | — | json_pointer |
| `cms` | `item_get` | `GET /collections/{collection_id}/items/{item_id}` | read | — | json_pointer |
| `cms` | `item_list` | `GET /collections/{collection_id}/items` | read | offset_limit | json_pointer |
| `cms` | `item_locale_create` | `POST /collections/{collection_id}/items/bulk` | write | — | json_pointer |
| `cms` | `item_update` | `PATCH /collections/{collection_id}/items/{item_id}` | write | — | json_pointer |
| `cms` | `live_item_bulk_unpublish` | `DELETE /collections/{collection_id}/items/live` | write | — | json_pointer |
| `cms` | `live_item_bulk_update` | `PATCH /collections/{collection_id}/items/live` | write | — | json_pointer |
| `cms` | `live_item_create` | `POST /collections/{collection_id}/items/live` | write | — | json_pointer |
| `cms` | `live_item_get` | `GET /collections/{collection_id}/items/{item_id}/live` | read | — | json_pointer |
| `cms` | `live_item_list` | `GET /collections/{collection_id}/items/live` | read | offset_limit | json_pointer |
| `cms` | `live_item_unpublish` | `DELETE /collections/{collection_id}/items/{item_id}/live` | write | — | json_pointer |
| `cms` | `live_item_update` | `PATCH /collections/{collection_id}/items/{item_id}/live` | write | — | json_pointer |
| `comments` | `comment_reply_create` | `POST /sites/{site_id}/comments/{comment_thread_id}/replies` | write | — | json_pointer |
| `comments` | `comment_reply_list` | `GET /sites/{site_id}/comments/{comment_thread_id}/replies` | read | offset_limit | json_pointer |
| `comments` | `comment_thread_get` | `GET /sites/{site_id}/comments/{comment_thread_id}` | read | — | json_pointer |
| `comments` | `comment_thread_list` | `GET /sites/{site_id}/comments` | read | offset_limit | json_pointer |
| `comments` | `comment_thread_resolve` | `PATCH /sites/{site_id}/comments/{comment_thread_id}` | write | — | json_pointer |
| `custom_code` | `custom_code_block_list` | `GET /sites/{site_id}/custom_code/blocks` | read | offset_limit | json_pointer |
| `custom_code` | `page_custom_code_delete` | `DELETE /pages/{page_id}/custom_code` | write | — | json_pointer |
| `custom_code` | `page_custom_code_get` | `GET /pages/{page_id}/custom_code` | read | — | json_pointer |
| `custom_code` | `page_custom_code_set` | `PUT /pages/{page_id}/custom_code` | write | — | json_pointer |
| `custom_code` | `script_hosted_register` | `POST /sites/{site_id}/registered_scripts/hosted` | write | — | json_pointer |
| `custom_code` | `script_inline_register` | `POST /sites/{site_id}/registered_scripts/inline` | write | — | json_pointer |
| `custom_code` | `script_list` | `GET /sites/{site_id}/registered_scripts` | read | — | json_pointer |
| `custom_code` | `site_custom_code_delete` | `DELETE /sites/{site_id}/custom_code` | write | — | json_pointer |
| `custom_code` | `site_custom_code_get` | `GET /sites/{site_id}/custom_code` | read | — | json_pointer |
| `custom_code` | `site_custom_code_set` | `PUT /sites/{site_id}/custom_code` | write | — | json_pointer |
| `ecommerce` | `ecommerce_setting_get` | `GET /sites/{site_id}/ecommerce/settings` | read | — | json_pointer |
| `ecommerce` | `inventory_get` | `GET /collections/{sku_collection_id}/items/{sku_id}/inventory` | read | — | json_pointer |
| `ecommerce` | `inventory_update` | `PATCH /collections/{sku_collection_id}/items/{sku_id}/inventory` | write | — | json_pointer |
| `ecommerce` | `order_fulfill` | `POST /sites/{site_id}/orders/{order_id}/fulfill` | write | — | json_pointer |
| `ecommerce` | `order_get` | `GET /sites/{site_id}/orders/{order_id}` | read | — | json_pointer |
| `ecommerce` | `order_list` | `GET /sites/{site_id}/orders` | read | offset_limit | json_pointer |
| `ecommerce` | `order_refund` | `POST /sites/{site_id}/orders/{order_id}/refund` | write | — | json_pointer |
| `ecommerce` | `order_unfulfill` | `POST /sites/{site_id}/orders/{order_id}/unfulfill` | write | — | json_pointer |
| `ecommerce` | `order_update` | `PATCH /sites/{site_id}/orders/{order_id}` | write | — | json_pointer |
| `ecommerce` | `product_create` | `POST /sites/{site_id}/products` | write | — | json_pointer |
| `ecommerce` | `product_get` | `GET /sites/{site_id}/products/{product_id}` | read | — | json_pointer |
| `ecommerce` | `product_list` | `GET /sites/{site_id}/products` | read | offset_limit | json_pointer |
| `ecommerce` | `product_sku_create` | `POST /sites/{site_id}/products/{product_id}/skus` | write | — | json_pointer |
| `ecommerce` | `product_sku_update` | `PATCH /sites/{site_id}/products/{product_id}/skus/{sku_id}` | write | — | json_pointer |
| `ecommerce` | `product_update` | `PATCH /sites/{site_id}/products/{product_id}` | write | — | json_pointer |
| `forms` | `form_get` | `GET /forms/{form_id}` | read | — | json_pointer |
| `forms` | `form_list` | `GET /sites/{site_id}/forms` | read | offset_limit | json_pointer |
| `forms` | `form_submission_delete` | `DELETE /form_submissions/{form_submission_id}` | write | — | json_pointer |
| `forms` | `form_submission_get` | `GET /form_submissions/{form_submission_id}` | read | — | json_pointer |
| `forms` | `form_submission_list` | `GET /forms/{form_id}/submissions` | read | offset_limit | json_pointer |
| `forms` | `form_submission_update` | `PATCH /form_submissions/{form_submission_id}` | write | — | json_pointer |
| `forms` | `site_form_submission_list` | `GET /sites/{site_id}/forms/{form_id}/submissions` | read | offset_limit | json_pointer |
| `forms` | `site_submission_delete` | `DELETE /sites/{site_id}/form_submissions/{form_submission_id}` | write | — | json_pointer |
| `forms` | `site_submission_get` | `GET /sites/{site_id}/form_submissions/{form_submission_id}` | read | — | json_pointer |
| `forms` | `site_submission_list` | `GET /sites/{site_id}/form_submissions` | read | offset_limit | json_pointer |
| `forms` | `site_submission_update` | `PATCH /sites/{site_id}/form_submissions/{form_submission_id}` | write | — | json_pointer |
| `pages` | `component_content_get` | `GET /sites/{site_id}/components/{component_id}/dom` | read | offset_limit | json_pointer |
| `pages` | `component_list` | `GET /sites/{site_id}/components` | read | offset_limit | json_pointer |
| `pages` | `component_property_list` | `GET /sites/{site_id}/components/{component_id}/properties` | read | offset_limit | json_pointer |
| `pages` | `page_content_get` | `GET /pages/{page_id}/dom` | read | offset_limit | json_pointer |
| `pages` | `page_get` | `GET /pages/{page_id}` | read | — | json_pointer |
| `pages` | `page_list` | `GET /sites/{site_id}/pages` | read | offset_limit | json_pointer |
| `pages` | `page_update` | `PUT /pages/{page_id}` | write | — | json_pointer |
| `sites` | `google_tag_delete` | `DELETE /sites/{site_id}/integrations/google_tags/{tag_id}` | write | — | json_pointer |
| `sites` | `google_tag_delete_all` | `DELETE /sites/{site_id}/integrations/google_tags` | write | — | json_pointer |
| `sites` | `google_tag_list` | `GET /sites/{site_id}/integrations/google_tags` | read | — | json_pointer |
| `sites` | `google_tag_update` | `PATCH /sites/{site_id}/integrations/google_tags` | write | — | json_pointer |
| `sites` | `site_activity_list` | `GET /sites/{site_id}/activity_logs` | read | offset_limit | json_pointer |
| `sites` | `site_create` | `POST /workspaces/{workspace_id}/sites` | write | — | json_pointer |
| `sites` | `site_delete` | `DELETE /sites/{site_id}` | write | — | json_pointer |
| `sites` | `site_domain_list` | `GET /sites/{site_id}/custom_domains` | read | — | json_pointer |
| `sites` | `site_get` | `GET /sites/{site_id}` | read | — | json_pointer |
| `sites` | `site_list` | `GET /sites` | read | — | json_pointer |
| `sites` | `site_plan_get` | `GET /sites/{site_id}/plan` | read | — | json_pointer |
| `sites` | `site_publish` | `POST /sites/{site_id}/publish` | write | — | json_pointer |
| `sites` | `site_redirect_create` | `POST /sites/{site_id}/redirects` | write | — | json_pointer |
| `sites` | `site_redirect_delete` | `DELETE /sites/{site_id}/redirects/{redirect_id}` | write | — | json_pointer |
| `sites` | `site_redirect_list` | `GET /sites/{site_id}/redirects` | read | — | json_pointer |
| `sites` | `site_redirect_update` | `PATCH /sites/{site_id}/redirects/{redirect_id}` | write | — | json_pointer |
| `sites` | `site_robots_delete` | `DELETE /sites/{site_id}/robots_txt` | write | — | json_pointer |
| `sites` | `site_robots_get` | `GET /sites/{site_id}/robots_txt` | read | — | json_pointer |
| `sites` | `site_robots_replace` | `PUT /sites/{site_id}/robots_txt` | write | — | json_pointer |
| `sites` | `site_robots_update` | `PATCH /sites/{site_id}/robots_txt` | write | — | json_pointer |
| `sites` | `site_update` | `PATCH /sites/{site_id}` | write | — | json_pointer |
| `sites` | `well_known_file_delete` | `DELETE /sites/{site_id}/well_known` | write | — | json_pointer |
| `sites` | `well_known_file_set` | `PUT /sites/{site_id}/well_known` | write | — | json_pointer |
| `sites` | `workspace_audit_log_list` | `GET /workspaces/{workspace_id_or_slug}/audit_logs` | read | offset_limit | json_pointer |
| `token` | `token_introspect` | `GET /token/introspect` | read | — | json_pointer |
| `webhooks` | `webhook_delete` | `DELETE /webhooks/{webhook_id}` | write | — | json_pointer |
| `webhooks` | `webhook_get` | `GET /webhooks/{webhook_id}` | read | — | json_pointer |
| `webhooks` | `webhook_list` | `GET /sites/{site_id}/webhooks` | read | — | json_pointer |

Écrites à la main et gardées : `user_whoami`.

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `GET /token/authorized_by` | écrite à la main (user_whoami) : seuls l'identifiant et le prénom sont rendus | réglages |
| `POST /collections/{collection_id}/items/publish` | refus par élément (errors) rendus dans une réponse 202 | réglages |
| `POST /pages/{page_id}/dom` | refus par élément (errors) rendus dans une réponse 200 | réglages |
| `POST /sites/{site_id}/assets` | rend une adresse et des champs de téléversement signés | réglages |
| `POST /sites/{site_id}/components/{component_id}/dom` | refus par élément (errors) rendus dans une réponse 200 | réglages |
| `POST /sites/{site_id}/components/{component_id}/properties` | refus par élément (errors) rendus dans une réponse 200 | réglages |
| `POST /sites/{site_id}/custom_fonts` | rend une adresse et des champs de téléversement signés | réglages |
| `POST /sites/{site_id}/custom_fonts/batchCreate` | rend des adresses de téléversement signées ; refus par élément (failed) dans une réponse 200 | réglages |
| `POST /sites/{site_id}/custom_fonts/batchDelete` | refus par élément (failed) rendus dans une réponse 200 | réglages |
| `POST /sites/{site_id}/webhooks` | rend le secret de signature du webhook | réglages |
| `PUT /sites/{site_id}/custom_fonts/{font_id}/file` | rend une adresse et des champs de téléversement signés | réglages |

## Écarts depuis la génération précédente

Version `0.1.1` (spécification `2.0.0`) : ajouts ou modifications compatibles.
* Modifiées : `well_known_file_set`

## Points à relire

- [x] `auth` : moyens bearer, oauth2_code : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai user_whoami ; « qui suis-je » user_whoami
- [x] `cases` : product_sku_create : entrées du cas fixées par les réglages (product_id, publish_status, site_id, skus) ; product_sku_update : entrées du cas fixées par les réglages (product_id, publish_status, site_id, sku, sku_id)
- [x] `i18n` : clés lyxal_i18n connect.webflow.name, connect.webflow.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : google_tag_update.google_tag_ids[].tagId : motif remplacé par les réglages ([inputs.body_patterns]) ; item_bulk_update.items[].fieldData : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; item_list : paramètre objet createdOn (deepObject) non repris ; item_list : paramètre objet filter (deepObject) non repris ; item_list : paramètre objet lastPublished (deepObject) non repris ; item_list : paramètre objet lastUpdated (deepObject) non repris ; item_list : paramètre objet sort (deepObject) non repris ; item_locale_create.field_data : oneOf : forme la plus large (taille sérialisée bornée) ; item_update.field_data : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; live_item_bulk_update.items[].fieldData : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; live_item_list : paramètre objet createdOn (deepObject) non repris ; live_item_list : paramètre objet filter (deepObject) non repris ; live_item_list : paramètre objet lastPublished (deepObject) non repris ; live_item_list : paramètre objet lastUpdated (deepObject) non repris ; live_item_list : paramètre objet sort (deepObject) non repris ; live_item_update.field_data : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; product_create.product.fieldData : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; product_create.sku.fieldData : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; product_sku_create.skus[].fieldData : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; product_sku_update.sku.fieldData : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; product_update.product.fieldData : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; product_update.sku.fieldData : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; time_on_page_report_get : paramètre objet filter (deepObject) non repris ; time_on_page_report_get : paramètre objet timeseries (deepObject) non repris ; time_on_page_report_get.country : règle country_code_iso2 déduite du nom ; top_dimension_report_get : paramètre objet filter (deepObject) non repris ; top_dimension_report_get.country : règle country_code_iso2 déduite du nom ; top_event_report_get : paramètre objet filter (deepObject) non repris ; top_event_report_get : paramètre objet timeseries (deepObject) non repris ; top_event_report_get.country : règle country_code_iso2 déduite du nom ; top_page_report_get : paramètre objet filter (deepObject) non repris ; top_page_report_get : paramètre objet timeseries (deepObject) non repris ; top_page_report_get.country : règle country_code_iso2 déduite du nom ; traffic_report_get : paramètre objet filter (deepObject) non repris ; traffic_report_get.country : règle country_code_iso2 déduite du nom ; well_known_file_set.file_data : longueur admise 200000 (réglages [inputs.text_lengths])
- [x] `license` : licence de la spécification : MIT (Copyright 2024 Webflow), recopiée dans specs/webflow/LICENSE
- [x] `output` : 1 succès dont la description ne dit pas le contenu, rendus tels quels sauf une page HTML (output.format any) : well_known_file_set ; page_custom_code_get : réponse entière (createdOn, lastUpdated à côté de scripts) ; site_custom_code_get : réponse entière (createdOn, lastUpdated à côté de scripts) ; site_robots_get : réponse entière (sitemap à côté de rules) ; time_on_page_report_get : réponse entière (bucketing, filter, metricScope, report, window à côté de data) ; top_dimension_report_get : réponse entière (dimension, filter, metricScope, report, window à côté de data) ; top_event_report_get : réponse entière (bucketing, filter, report, window à côté de data) ; top_page_report_get : réponse entière (bucketing, filter, report, sortBy, window à côté de data) ; traffic_report_get : réponse entière (bucketing, filter, metricScope, report, window à côté de data)
- [x] `pagination` : asset_folder_list : liste sans pagination reconnue (none) ; collection_list : liste sans pagination reconnue (none) ; google_tag_list : liste sans pagination reconnue (none) ; script_list : liste sans pagination reconnue (none) ; site_domain_list : liste sans pagination reconnue (none) ; site_list : liste sans pagination reconnue (none) ; site_redirect_list : liste sans pagination reconnue (none) ; webhook_list : liste sans pagination reconnue (none)
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 1} (documentation du service) et limites des réponses (4 Mio)
- [x] `scopes` : moyen oauth2_code : 2 portées offertes à l'autorisation (offered_scopes), exigées par aucune opération
- [x] `secrets` : champs secrets retirés des réponses (output.redact) : /downloadFiles/*/url (5), /orders/*/downloadFiles/*/url (1), url (2)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : asset_delete, collection_delete, collection_field_delete, font_delete, form_submission_delete, google_tag_delete, google_tag_delete_all, item_bulk_delete, item_delete, live_item_bulk_unpublish, live_item_unpublish, order_refund, page_custom_code_delete, page_custom_code_set, script_hosted_register, script_inline_register, site_custom_code_delete, site_custom_code_set, site_delete, site_publish, site_redirect_delete, site_robots_delete, site_submission_delete, webhook_delete, well_known_file_delete, well_known_file_set
- [x] `webhooks` : webhooks lus (vérification, poignée de main et cycle de vie à écrire à la main, CONNECTORS.md §14) : collection_item_changed, collection_item_created, collection_item_deleted, collection_item_published, collection_item_unpublished, comment_created, ecomm_inventory_changed, ecomm_new_order, ecomm_order_changed, form_submission, page_created, page_deleted, page_metadata_updated, site_publish
