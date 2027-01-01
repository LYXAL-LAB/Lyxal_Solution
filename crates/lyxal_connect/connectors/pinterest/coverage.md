# Couverture du connecteur `pinterest`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Pinterest REST API, version `5.32.0` (OpenAPI 3.0.3)
* Empreinte de la spécification : `sha256:2c0c07bf6259529bcc2dba70f67a66a083982140cf548aeaaa4ce81769d21b5b`
* Source : https://raw.githubusercontent.com/pinterest/api-description/main/v5/openapi.yaml (version 5.32.0, lue le 2027-01-01)
* Licence de la spécification : MIT (description non recopiée : gardée hors du dépôt, empreinte dans coverage.md)
* Version du connecteur : `0.1.0`
* Opérations : 96 générées, 228 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `account` | `follower_list` | `GET /user_account/followers` | read | cursor_param | json_pointer |
| `account` | `following_board_list` | `GET /user_account/following/boards` | read | cursor_param | json_pointer |
| `account` | `following_create` | `POST /user_account/following/{username}` | write | — | json_pointer |
| `account` | `following_list` | `GET /user_account/following` | read | cursor_param | json_pointer |
| `account` | `user_account_analytics_get` | `GET /user_account/analytics` | read | — | json_pointer |
| `account` | `user_account_business_list` | `GET /user_account/businesses` | read | — | json_pointer |
| `account` | `user_account_get` | `GET /user_account` | read | — | json_pointer |
| `account` | `user_account_top_pin_list` | `GET /user_account/analytics/top_pins` | read | — | json_pointer |
| `account` | `user_account_top_video_pin_list` | `GET /user_account/analytics/top_video_pins` | read | — | json_pointer |
| `account` | `user_interest_list` | `GET /users/{username}/interests/follow` | read | cursor_param | json_pointer |
| `account` | `website_create` | `POST /user_account/websites` | write | — | json_pointer |
| `account` | `website_delete` | `DELETE /user_account/websites` | write | — | json_pointer |
| `account` | `website_list` | `GET /user_account/websites` | read | cursor_param | json_pointer |
| `ads` | `ad_account_analytics_get` | `GET /ad_accounts/{ad_account_id}/analytics` | read | — | json_pointer |
| `ads` | `ad_account_get` | `GET /ad_accounts/{ad_account_id}` | read | — | json_pointer |
| `ads` | `ad_account_list` | `GET /ad_accounts` | read | cursor_param | json_pointer |
| `ads` | `ad_account_targeting_analytics_get` | `GET /ad_accounts/{ad_account_id}/targeting_analytics` | read | — | json_pointer |
| `ads` | `ad_analytics_get` | `GET /ad_accounts/{ad_account_id}/ads/analytics` | read | — | json_pointer |
| `ads` | `ad_country_list` | `GET /resources/ad_account_countries` | read | — | json_pointer |
| `ads` | `ad_get` | `GET /ad_accounts/{ad_account_id}/ads/{ad_id}` | read | — | json_pointer |
| `ads` | `ad_group_analytics_get` | `GET /ad_accounts/{ad_account_id}/ad_groups/analytics` | read | — | json_pointer |
| `ads` | `ad_group_get` | `GET /ad_accounts/{ad_account_id}/ad_groups/{ad_group_id}` | read | — | json_pointer |
| `ads` | `ad_group_list` | `GET /ad_accounts/{ad_account_id}/ad_groups` | read | cursor_param | json_pointer |
| `ads` | `ad_group_targeting_analytics_get` | `GET /ad_accounts/{ad_account_id}/ad_groups/targeting_analytics` | read | — | json_pointer |
| `ads` | `ad_list` | `GET /ad_accounts/{ad_account_id}/ads` | read | cursor_param | json_pointer |
| `ads` | `ad_metric_list` | `GET /resources/delivery_metrics` | read | — | json_pointer |
| `ads` | `ad_metric_state_get` | `GET /resources/metrics_ready_state` | read | — | json_pointer |
| `ads` | `ad_pin_analytics_get` | `GET /ad_accounts/{ad_account_id}/pins/analytics` | read | — | json_pointer |
| `ads` | `ad_targeting_analytics_get` | `GET /ad_accounts/{ad_account_id}/ads/targeting_analytics` | read | — | json_pointer |
| `ads` | `campaign_analytics_get` | `GET /ad_accounts/{ad_account_id}/campaigns/analytics` | read | — | json_pointer |
| `ads` | `campaign_get` | `GET /ad_accounts/{ad_account_id}/campaigns/{campaign_id}` | read | — | json_pointer |
| `ads` | `campaign_list` | `GET /ad_accounts/{ad_account_id}/campaigns` | read | cursor_param | json_pointer |
| `ads` | `campaign_targeting_analytics_get` | `GET /ad_accounts/{ad_account_id}/campaigns/targeting_analytics` | read | — | json_pointer |
| `ads` | `lead_form_question_list` | `GET /resources/lead_form_questions` | read | — | json_pointer |
| `ads` | `targeting_interest_get` | `GET /resources/targeting/interests/{interest_id}` | read | — | json_pointer |
| `ads` | `targeting_option_list` | `GET /resources/targeting/{targeting_type}` | read | — | json_pointer |
| `boards` | `board_create` | `POST /boards` | write | — | json_pointer |
| `boards` | `board_delete` | `DELETE /boards/{board_id}` | write | — | json_pointer |
| `boards` | `board_get` | `GET /boards/{board_id}` | read | — | json_pointer |
| `boards` | `board_list` | `GET /boards` | read | cursor_param | json_pointer |
| `boards` | `board_pin_list` | `GET /boards/{board_id}/pins` | read | cursor_param | json_pointer |
| `boards` | `board_section_create` | `POST /boards/{board_id}/sections` | write | — | json_pointer |
| `boards` | `board_section_delete` | `DELETE /boards/{board_id}/sections/{section_id}` | write | — | json_pointer |
| `boards` | `board_section_list` | `GET /boards/{board_id}/sections` | read | cursor_param | json_pointer |
| `boards` | `board_section_pin_list` | `GET /boards/{board_id}/sections/{section_id}/pins` | read | cursor_param | json_pointer |
| `boards` | `board_section_update` | `PATCH /boards/{board_id}/sections/{section_id}` | write | — | json_pointer |
| `boards` | `board_update` | `PATCH /boards/{board_id}` | write | — | json_pointer |
| `catalogs` | `catalog_create` | `POST /catalogs` | write | — | json_pointer |
| `catalogs` | `catalog_filter_value_list` | `GET /catalogs/available_filter_values` | read | — | json_pointer |
| `catalogs` | `catalog_item_batch_create` | `POST /catalogs/items/batch` | write | — | json_pointer |
| `catalogs` | `catalog_item_batch_get` | `GET /catalogs/items/batch/{batch_id}` | read | — | json_pointer |
| `catalogs` | `catalog_item_query` | `POST /catalogs/items` | read | — | json_pointer |
| `catalogs` | `catalog_list` | `GET /catalogs` | read | cursor_param | json_pointer |
| `catalogs` | `catalog_report_stat_list` | `GET /catalogs/reports/stats` | read | cursor_param | json_pointer |
| `catalogs` | `catalog_update` | `PATCH /catalogs/{catalog_id}` | write | — | json_pointer |
| `catalogs` | `feed_create` | `POST /catalogs/feeds` | write | — | json_pointer |
| `catalogs` | `feed_delete` | `DELETE /catalogs/feeds/{feed_id}` | write | — | json_pointer |
| `catalogs` | `feed_get` | `GET /catalogs/feeds/{feed_id}` | read | — | json_pointer |
| `catalogs` | `feed_ingest` | `POST /catalogs/feeds/{feed_id}/ingest` | write | — | json_pointer |
| `catalogs` | `feed_list` | `GET /catalogs/feeds` | read | cursor_param | json_pointer |
| `catalogs` | `feed_result_issue_list` | `GET /catalogs/processing_results/{processing_result_id}/item_issues` | read | cursor_param | json_pointer |
| `catalogs` | `feed_result_list` | `GET /catalogs/feeds/{feed_id}/processing_results` | read | cursor_param | json_pointer |
| `catalogs` | `feed_update` | `PATCH /catalogs/feeds/{feed_id}` | write | — | json_pointer |
| `catalogs` | `product_group_count_get` | `GET /catalogs/product_groups/{product_group_id}/product_counts` | read | — | json_pointer |
| `catalogs` | `product_group_create` | `POST /catalogs/product_groups` | write | — | json_pointer |
| `catalogs` | `product_group_delete` | `DELETE /catalogs/product_groups/{product_group_id}` | write | — | json_pointer |
| `catalogs` | `product_group_get` | `GET /catalogs/product_groups/{product_group_id}` | read | — | json_pointer |
| `catalogs` | `product_group_list` | `GET /catalogs/product_groups` | read | cursor_param | json_pointer |
| `catalogs` | `product_group_multi_create` | `POST /catalogs/product_groups/multiple` | write | — | json_pointer |
| `catalogs` | `product_group_multi_delete` | `DELETE /catalogs/product_groups/multiple` | write | — | json_pointer |
| `catalogs` | `product_group_product_list` | `GET /catalogs/product_groups/{product_group_id}/products` | read | cursor_param | json_pointer |
| `catalogs` | `product_group_update` | `PATCH /catalogs/product_groups/{product_group_id}` | write | — | json_pointer |
| `catalogs` | `product_search` | `POST /catalogs/products/get_by_product_group_filters` | read | cursor_param | json_pointer |
| `discovery` | `board_search` | `GET /search/boards` | read | cursor_param | json_pointer |
| `discovery` | `partner_pin_search` | `GET /search/partner/pins` | read | cursor_param | json_pointer |
| `discovery` | `pin_search` | `GET /search/pins` | read | cursor_param | json_pointer |
| `discovery` | `term_related_list` | `GET /terms/related` | read | — | json_pointer |
| `discovery` | `term_suggested_list` | `GET /terms/suggested` | read | — | json_pointer |
| `discovery` | `trend_article_list` | `GET /trends/editorial_articles` | read | — | json_pointer |
| `discovery` | `trend_keyword_list` | `GET /trends/keywords/{region}/top/{trend_type}` | read | — | json_pointer |
| `discovery` | `trend_product_category_get` | `GET /trends/product_categories/details` | read | — | json_pointer |
| `discovery` | `trend_product_category_list` | `GET /trends/product_categories/trending` | read | — | json_pointer |
| `discovery` | `trend_topic_list` | `GET /trends/topics/featured` | read | — | json_pointer |
| `pins` | `media_get` | `GET /media/{media_id}` | read | — | json_pointer |
| `pins` | `media_list` | `GET /media` | read | cursor_param | json_pointer |
| `pins` | `pin_analytics_get` | `GET /pins/{pin_id}/analytics` | read | — | json_pointer |
| `pins` | `pin_create` | `POST /pins` | write | — | json_pointer |
| `pins` | `pin_delete` | `DELETE /pins/{pin_id}` | write | — | json_pointer |
| `pins` | `pin_get` | `GET /pins/{pin_id}` | read | — | json_pointer |
| `pins` | `pin_list` | `GET /pins` | read | cursor_param | json_pointer |
| `pins` | `pin_multi_analytics_get` | `GET /pins/analytics` | read | — | json_pointer |
| `pins` | `pin_product_tag_create` | `POST /pins/{pin_id}/product_tags` | write | — | json_pointer |
| `pins` | `pin_product_tag_delete` | `POST /pins/{pin_id}/product_tags/bulk-delete` | write | — | json_pointer |
| `pins` | `pin_product_tag_list` | `GET /pins/{pin_id}/product_tags` | read | — | json_pointer |
| `pins` | `pin_save` | `POST /pins/{pin_id}/save` | write | — | json_pointer |
| `pins` | `pin_update` | `PATCH /pins/{pin_id}` | write | — | json_pointer |

Écrites à la main et gardées : `account_whoami`.

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `GET /ad_accounts/{ad_account_id}/reports` | rapport différé lu par un jeton, puis par une adresse signée : les lectures directes de statistiques suffisent | réglages |
| `GET /catalogs/reports` | rapport différé lu par un jeton, puis par une adresse signée | réglages |
| `GET /user_account/websites/verification` | code de vérification d'un site, seul contenu de la réponse : un secret ne passe jamais par une opération | réglages |
| `PATCH /ad_accounts/{ad_account_id}/ad_groups` | dépense publicitaire : écriture de la publicité hors du périmètre retenu au lot P13 | réglages |
| `PATCH /ad_accounts/{ad_account_id}/ads` | dépense publicitaire : écriture de la publicité hors du périmètre retenu au lot P13 | réglages |
| `PATCH /ad_accounts/{ad_account_id}/campaigns` | dépense publicitaire : écriture de la publicité hors du périmètre retenu au lot P13 | réglages |
| `POST /ad_accounts` | ouverture d'un compte publicitaire : écriture de la publicité hors du périmètre retenu au lot P13 | réglages |
| `POST /ad_accounts/{ad_account_id}/ad_groups` | dépense publicitaire : écriture de la publicité hors du périmètre retenu au lot P13 | réglages |
| `POST /ad_accounts/{ad_account_id}/ads` | dépense publicitaire : écriture de la publicité hors du périmètre retenu au lot P13 | réglages |
| `POST /ad_accounts/{ad_account_id}/campaigns` | dépense publicitaire : écriture de la publicité hors du périmètre retenu au lot P13 | réglages |
| `POST /ad_accounts/{ad_account_id}/reports` | rapport différé lu ensuite par un jeton rendu, puis par une adresse signée : les lectures directes de statistiques suffisent | réglages |
| `POST /catalogs/reports` | rapport différé lu ensuite par un jeton rendu, puis par une adresse signée | réglages |
| `POST /media` | téléversement par adresse signée : le fichier est envoyé à un autre hôte avec des champs signés rendus par la réponse ; une épingle se crée depuis l'adresse publique d'une image | réglages |

Hors du périmètre retenu (`[scope]` des réglages), par raison :

| Raison | Opérations |
| :--- | ---: |
| hors du périmètre retenu au lot P13 (accès des équipes, facturation, mesures de conversion, listes de clients, formulaires de prospects, médiathèque, intégrations) | 170 |
| catalogues partagés, traduits ou par magasin : hors du périmètre retenu au lot P13 | 21 |
| préparation d'une publicité : hors du périmètre retenu au lot P13 | 14 |
| bac à sable, rapports de marque et modèles de rapport de la publicité : hors du périmètre retenu au lot P13 | 7 |
| demande et révocation de jeton : parcours tenu par lyxal_connect, jamais une opération | 3 |

## Écarts depuis la génération précédente

Première génération (version `0.1.0`, spécification `5.32.0`).

## Points à relire

- [x] `auth` : moyens oauth2_code : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai account_whoami ; « qui suis-je » account_whoami
- [x] `cases` : ad_metric_state_get : entrées du cas fixées par les réglages (date) ; feed_create : entrées du cas fixées par les réglages (location)
- [x] `effects` : POST /catalogs/items : effet read imposé par les réglages ; POST /catalogs/products/get_by_product_group_filters : effet read imposé par les réglages
- [x] `i18n` : clés lyxal_i18n connect.pinterest.name, connect.pinterest.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : ad_account_analytics_get.columns : liste sans explode lue comme un texte à virgules ; ad_account_targeting_analytics_get.attribution_types : liste sans explode lue comme un texte à virgules ; ad_account_targeting_analytics_get.columns : liste sans explode lue comme un texte à virgules ; ad_account_targeting_analytics_get.targeting_types : liste sans explode lue comme un texte à virgules ; ad_analytics_get.columns : liste sans explode lue comme un texte à virgules ; ad_group_analytics_get.columns : liste sans explode lue comme un texte à virgules ; ad_group_targeting_analytics_get.attribution_types : liste sans explode lue comme un texte à virgules ; ad_group_targeting_analytics_get.columns : liste sans explode lue comme un texte à virgules ; ad_group_targeting_analytics_get.targeting_types : liste sans explode lue comme un texte à virgules ; ad_pin_analytics_get.columns : liste sans explode lue comme un texte à virgules ; ad_targeting_analytics_get.attribution_types : liste sans explode lue comme un texte à virgules ; ad_targeting_analytics_get.columns : liste sans explode lue comme un texte à virgules ; ad_targeting_analytics_get.targeting_types : liste sans explode lue comme un texte à virgules ; campaign_analytics_get.columns : liste sans explode lue comme un texte à virgules ; campaign_targeting_analytics_get.attribution_types : liste sans explode lue comme un texte à virgules ; campaign_targeting_analytics_get.columns : liste sans explode lue comme un texte à virgules ; campaign_targeting_analytics_get.targeting_types : liste sans explode lue comme un texte à virgules ; catalog_item_query.filters : oneOf : forme la plus large (taille sérialisée bornée) ; catalog_item_query.language : anyOf : première forme retenue ; catalog_report_stat_list.parameters : oneOf : forme la plus large (taille sérialisée bornée) ; feed_create.default_locale : anyOf : première forme retenue ; following_create.username : motif remplacé par les réglages ([inputs.patterns]) ; paramètre client_id non repris (réglages [inputs] query_omitted) ; paramètre oauth_signature non repris (réglages [inputs] query_omitted) ; paramètre timestamp non repris (réglages [inputs] query_omitted) ; partner_pin_search.country_code : règle country_code_iso2 déduite du nom ; pin_analytics_get.metric_types : liste sans explode lue comme un texte à virgules ; pin_create.media_source : oneOf : forme la plus large (taille sérialisée bornée) ; pin_multi_analytics_get.metric_types : liste sans explode lue comme un texte à virgules ; product_group_list.id : liste sans explode lue comme un texte à virgules ; product_group_multi_delete.id : liste sans explode lue comme un texte à virgules ; user_account_analytics_get.metric_types : liste sans explode lue comme un texte à virgules ; user_account_top_pin_list.metric_types : liste sans explode lue comme un texte à virgules ; user_account_top_video_pin_list.metric_types : liste sans explode lue comme un texte à virgules ; user_interest_list.username : motif remplacé par les réglages ([inputs.patterns])
- [x] `license` : licence de la spécification : MIT (description non recopiée : gardée hors du dépôt, empreinte dans coverage.md)
- [x] `output` : 1 succès dont la description ne dit pas le contenu, rendus tels quels sauf une page HTML (output.format any) : lead_form_question_list ; term_related_list : réponse entière (id, related_term_count à côté de related_terms_list) ; user_account_top_pin_list : réponse entière (date_availability, sort_by à côté de pins) ; user_account_top_video_pin_list : réponse entière (date_availability, sort_by à côté de pins)
- [x] `pagination` : ad_account_targeting_analytics_get : liste sans pagination reconnue (none) ; ad_country_list : liste sans pagination reconnue (none) ; ad_group_targeting_analytics_get : liste sans pagination reconnue (none) ; ad_metric_list : liste sans pagination reconnue (none) ; ad_targeting_analytics_get : liste sans pagination reconnue (none) ; campaign_targeting_analytics_get : liste sans pagination reconnue (none) ; catalog_item_query : liste sans pagination reconnue (none) ; pin_product_tag_list : liste sans pagination reconnue (none)
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 5, "wait": {"header": "x-ratelimit-reset", "unit": "seconds"}} (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs au nom secret acceptés avec leur raison ([secrets.exceptions]) : pin_click, pin_thumbnail_urls ; champs secrets retirés des réponses (output.redact) : password (5)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : board_create, board_delete, board_section_delete, feed_delete, following_create, pin_create, pin_delete, pin_save, product_group_delete, product_group_multi_delete, website_delete
