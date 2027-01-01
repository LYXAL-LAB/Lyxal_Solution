# Couverture du connecteur `trustpilot`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Trustpilot, version `1` (OpenAPI 3.0.3)
* Empreinte de la spécification : `sha256:65f713385172df4f5953a020a891037503a366757ae19f83698450534cb7b89a`
* Source : https://developers.trustpilot.com/ (pages de référence lues le 2027-01-01)
* Licence de la spécification : aucune : non recopiée dans le dépôt (empreinte dans coverage.md)
* Version du connecteur : `0.1.0`
* Opérations : 76 générées, 5 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `business_units` | `business_unit_category_list` | `GET /v1/business-units/{businessUnitId}/categories` | read | — | http_status |
| `business_units` | `business_unit_find` | `GET /v1/business-units/find` | read | — | http_status |
| `business_units` | `business_unit_get` | `GET /v1/business-units/{businessUnitId}` | read | — | http_status |
| `business_units` | `business_unit_guarantee_get` | `GET /v1/business-units/{businessUnitId}/customerguarantee` | read | — | http_status |
| `business_units` | `business_unit_header_get` | `GET /v1/business-units/{businessUnitId}/images/header` | read | — | http_status |
| `business_units` | `business_unit_image_list` | `GET /v1/business-units/{businessUnitId}/images` | read | — | http_status |
| `business_units` | `business_unit_link_list` | `GET /v1/business-units/{businessUnitId}/web-links` | read | — | http_status |
| `business_units` | `business_unit_list` | `GET /v1/business-units/all` | read | page_token | http_status |
| `business_units` | `business_unit_logo_get` | `GET /v1/business-units/{businessUnitId}/images/logo` | read | — | http_status |
| `business_units` | `business_unit_profile_get` | `GET /v1/business-units/{businessUnitId}/profileinfo` | read | — | http_status |
| `business_units` | `business_unit_promotion_box_get` | `GET /v1/business-units/{businessUnitId}/promotion-box` | read | — | http_status |
| `business_units` | `business_unit_promotion_get` | `GET /v1/business-units/{businessUnitId}/profilepromotion` | read | — | http_status |
| `business_units` | `business_unit_promotion_image_get` | `GET /v1/business-units/{businessUnitId}/images/promotion-box` | read | — | http_status |
| `business_units` | `business_unit_review_all_list` | `GET /v1/business-units/{businessUnitId}/all-reviews` | read | page_token | http_status |
| `business_units` | `business_unit_review_list` | `GET /v1/business-units/{businessUnitId}/reviews` | read | page_number | http_status |
| `business_units` | `business_unit_search` | `GET /v1/business-units/search` | read | page_number | http_status |
| `business_units` | `category_business_unit_list` | `GET /v1/categories/{categoryId}/business-units` | read | page_number | http_status |
| `business_units` | `category_get` | `GET /v1/categories/{categoryId}` | read | — | http_status |
| `business_units` | `category_list` | `GET /v1/categories` | read | — | http_status |
| `business_units` | `location_create` | `POST /v1/private/business-units/{businessUnitId}/locations/external-id` | write | — | http_status |
| `business_units` | `location_delete` | `DELETE /v1/private/business-units/{businessUnitId}/locations/external-id/{customerLocationId}` | write | — | http_status |
| `business_units` | `location_get` | `GET /v1/private/business-units/{businessUnitId}/locations/external-id/{customerLocationId}` | read | — | http_status |
| `business_units` | `location_list` | `GET /v1/private/business-units/{businessUnitId}/locations` | read | page_number | http_status |
| `business_units` | `location_update` | `PATCH /v1/private/business-units/{businessUnitId}/locations/external-id/{customerLocationId}` | write | — | http_status |
| `business_units` | `private_review_list` | `GET /v1/private/business-units/{businessUnitId}/reviews` | read | page_number | http_status |
| `consumers` | `consumer_deletion_list` | `GET /v1/consumers/deletions` | read | page_token | http_status |
| `consumers` | `consumer_get` | `GET /v1/consumers/{consumerId}` | read | — | http_status |
| `consumers` | `consumer_link_list` | `GET /v1/consumers/{consumerId}/web-links` | read | — | http_status |
| `consumers` | `consumer_profile_get` | `GET /v1/consumers/{consumerId}/profile` | read | — | http_status |
| `consumers` | `consumer_profile_list` | `POST /v1/consumers/profile/bulk` | read | — | http_status |
| `consumers` | `consumer_review_list` | `GET /v1/consumers/{consumerId}/reviews` | read | page_number | http_status |
| `consumers` | `product_review_deletion_list` | `GET /v1/product-reviews/deletions` | read | page_token | http_status |
| `consumers` | `review_deletion_list` | `GET /v1/reviews/deletions` | read | page_token | http_status |
| `invitations` | `invitation_create` | `POST /v1/private/business-units/{businessUnitId}/email-invitations` | write | — | http_status |
| `invitations` | `invitation_data_delete` | `POST /v1/private/business-units/{businessUnitId}/invitation-data/delete` | write | — | http_status |
| `invitations` | `invitation_link_create` | `POST /v1/private/business-units/{businessUnitId}/invitation-links` | write | — | http_status |
| `invitations` | `invitation_template_list` | `GET /v1/private/business-units/{businessUnitId}/templates` | read | — | http_status |
| `product_reviews` | `imported_product_review_list` | `GET /v1/product-reviews/business-units/{businessUnitId}/imported-reviews` | read | page_number | http_status |
| `product_reviews` | `imported_product_review_summary_get` | `GET /v1/product-reviews/business-units/{businessUnitId}/imported-reviews-summaries` | read | — | http_status |
| `product_reviews` | `private_product_review_list` | `GET /v1/private/product-reviews/business-units/{businessUnitId}/reviews` | read | page_number | http_status |
| `product_reviews` | `product_attribute_summary_get` | `POST /v1/product-reviews/business-units/{businessUnitId}/attribute-summaries` | read | — | http_status |
| `product_reviews` | `product_comment_create` | `POST /v1/private/conversations/{conversationId}/comments` | write | — | http_status |
| `product_reviews` | `product_comment_get` | `GET /v1/private/conversations/{conversationId}/comments/{commentId}` | read | — | http_status |
| `product_reviews` | `product_comment_update` | `PUT /v1/private/conversations/{conversationId}/comments/{commentId}` | write | — | http_status |
| `product_reviews` | `product_conversation_create` | `POST /v1/private/product-reviews/{reviewId}/create-conversation` | write | — | http_status |
| `product_reviews` | `product_conversation_get` | `GET /v1/private/conversations/{conversationId}` | read | — | http_status |
| `product_reviews` | `product_invitation_link_create` | `POST /v1/private/product-reviews/business-units/{businessUnitId}/invitation-links` | write | — | http_status |
| `product_reviews` | `product_public_conversation_get` | `GET /v1/conversations/{conversationId}` | read | — | http_status |
| `product_reviews` | `product_review_get` | `GET /v1/private/product-reviews/{reviewId}` | read | — | http_status |
| `product_reviews` | `product_review_list` | `GET /v1/product-reviews/business-units/{businessUnitId}/reviews` | read | page_number | http_status |
| `product_reviews` | `product_review_summary_batch_get` | `POST /v1/product-reviews/business-units/{businessUnitId}/batch-summaries` | read | — | http_status |
| `product_reviews` | `product_review_summary_get` | `GET /v1/product-reviews/business-units/{businessUnitId}` | read | — | http_status |
| `product_reviews` | `product_review_summary_list` | `GET /v1/private/product-reviews/business-units/{businessUnitId}/summaries` | read | page_number | http_status |
| `products` | `product_delete` | `DELETE /v1/private/business-units/{businessUnitId}/catalog/products/{productId}` | write | — | http_status |
| `products` | `product_get` | `GET /v1/private/business-units/{businessUnitId}/catalog/products/{productId}` | read | — | http_status |
| `products` | `product_list` | `GET /v1/private/business-units/{businessUnitId}/catalog/products` | read | page_number | http_status |
| `products` | `product_set` | `POST /v1/private/business-units/{businessUnitId}/catalog/products` | write | — | http_status |
| `resources` | `country_list` | `GET /v1/resources/metadata/countries` | read | — | http_status |
| `resources` | `icon_image_get` | `GET /v1/resources/images/icons` | read | — | http_status |
| `resources` | `image_list` | `GET /v1/resources/images` | read | — | http_status |
| `resources` | `locale_list` | `GET /v1/resources/metadata/locales` | read | — | http_status |
| `resources` | `logo_image_get` | `GET /v1/resources/images/logos` | read | — | http_status |
| `resources` | `star_image_get` | `GET /v1/resources/images/stars/{stars}` | read | — | http_status |
| `resources` | `star_label_get` | `GET /v1/resources/strings/stars/{stars}` | read | — | http_status |
| `reviews` | `find_reviewer_create` | `POST /v1/private/reviews/{reviewId}/find-reviewer` | write | — | http_status |
| `reviews` | `private_review_get` | `GET /v1/private/reviews/{reviewId}` | read | — | http_status |
| `reviews` | `review_get` | `GET /v1/reviews/{reviewId}` | read | — | http_status |
| `reviews` | `review_latest_list` | `GET /v1/reviews/latest` | read | — | http_status |
| `reviews` | `review_like_list` | `GET /v1/reviews/{reviewId}/likes` | read | — | http_status |
| `reviews` | `review_link_list` | `GET /v1/reviews/{reviewId}/web-links` | read | — | http_status |
| `reviews` | `review_reply_create` | `POST /v1/private/reviews/{reviewId}/reply` | write | — | http_status |
| `reviews` | `review_reply_delete` | `DELETE /v1/private/reviews/{reviewId}/reply` | write | — | http_status |
| `reviews` | `review_tag_add` | `PUT /v1/private/reviews/{reviewId}/tags` | write | — | http_status |
| `reviews` | `review_tag_delete` | `DELETE /v1/private/reviews/{reviewId}/tags` | write | — | http_status |
| `reviews` | `review_tag_list` | `GET /v1/private/reviews/{reviewId}/tags` | read | — | http_status |
| `reviews` | `review_tag_set` | `POST /v1/private/reviews/{reviewId}/tags` | write | — | http_status |

Écrites à la main et gardées : `review_changes`.

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `GET /v1/business-signup/domain-availability` | ouverture de compte Trustpilot : hors du périmètre | réglages |
| `GET /v1/private/business-units/{businessUnitId}/products` | dépréciée par Trustpilot (retirée le 2027-06-01), remplacée par catalog/products | réglages |
| `POST /v1/consumers/profile/displayname/create` | réponse non décrite par Trustpilot | réglages |
| `POST /v1/consumers/profile/displayname/validate` | réponse non décrite par Trustpilot | réglages |
| `POST /v1/private/business-units/{businessUnitId}/products` | dépréciée par Trustpilot (retirée le 2027-06-01), remplacée par catalog/products | réglages |

## Écarts depuis la génération précédente

Première génération (version `0.1.0`, spécification `1`).

## Points à relire

- [x] `auth` : moyens oauth2_client_credentials, api_key_header : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai category_list ; « qui suis-je » absent
- [x] `effects` : POST /v1/consumers/profile/bulk : effet read imposé par les réglages ; POST /v1/product-reviews/business-units/{businessUnitId}/attribute-summaries : effet read imposé par les réglages ; POST /v1/product-reviews/business-units/{businessUnitId}/batch-summaries : effet read imposé par les réglages
- [x] `i18n` : clés lyxal_i18n connect.trustpilot.name, connect.trustpilot.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : business_unit_category_list.country : règle country_code_iso2 déduite du nom ; business_unit_list.country : liste sans explode lue comme un texte à virgules ; business_unit_review_list.language : liste sans explode lue comme un texte à virgules ; business_unit_review_list.orderBy : liste sans explode lue comme un texte à virgules ; business_unit_review_list.stars : liste sans explode lue comme un texte à virgules ; business_unit_search.country : règle country_code_iso2 déduite du nom ; category_business_unit_list.country : règle country_code_iso2 déduite du nom ; category_get.country : règle country_code_iso2 déduite du nom ; category_list.country : règle country_code_iso2 déduite du nom ; consumer_review_list.language : liste sans explode lue comme un texte à virgules ; consumer_review_list.orderBy : liste sans explode lue comme un texte à virgules ; consumer_review_list.stars : liste sans explode lue comme un texte à virgules ; imported_product_review_list.sku : liste sans explode lue comme un texte à virgules ; imported_product_review_list.stars : liste sans explode lue comme un texte à virgules ; imported_product_review_summary_get.sku : liste sans explode lue comme un texte à virgules ; private_product_review_list.sku : liste sans explode lue comme un texte à virgules ; private_product_review_list.state : liste sans explode lue comme un texte à virgules ; private_review_list.language : liste sans explode lue comme un texte à virgules ; private_review_list.orderBy : liste sans explode lue comme un texte à virgules ; private_review_list.stars : liste sans explode lue comme un texte à virgules ; product_get.variantIds : liste sans explode lue comme un texte à virgules ; product_list.customerProductIds : liste sans explode lue comme un texte à virgules ; product_list.productIds : liste sans explode lue comme un texte à virgules ; product_list.productIdsExclusion : liste sans explode lue comme un texte à virgules ; product_list.skus : liste sans explode lue comme un texte à virgules ; product_list.variantIds : liste sans explode lue comme un texte à virgules ; product_review_list.attributeIds : liste sans explode lue comme un texte à virgules ; product_review_list.productUrl : liste sans explode lue comme un texte à virgules ; product_review_list.sku : liste sans explode lue comme un texte à virgules ; product_review_list.stars : liste sans explode lue comme un texte à virgules ; product_review_summary_get.sku : liste sans explode lue comme un texte à virgules ; product_set.products[].content : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; product_set.products[].variants[].content : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; product_set.products[].variants[].markets : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; review_latest_list.language : liste sans explode lue comme un texte à virgules
- [x] `license` : licence de la spécification : aucune : non recopiée dans le dépôt (empreinte dans coverage.md)
- [x] `output` : 9 succès dont la description ne dit pas le contenu, rendus tels quels sauf une page HTML (output.format any) : invitation_create, invitation_data_delete, location_create, location_delete, review_reply_create, review_reply_delete, review_tag_add, review_tag_delete, review_tag_set ; business_unit_category_list : réponse entière (predictedTopCategory à côté de categories) ; business_unit_find : réponse entière (badFit, country, displayName, id, name, numberOfReviews… à côté de links) ; business_unit_guarantee_get : réponse entière (body, display, header, image, teaser à côté de links) ; business_unit_image_list : réponse entière (profileImage à côté de links) ; business_unit_link_list : réponse entière (evaluateEmbedUrl, evaluateUrl, locale, profileUrl à côté de links) ; business_unit_logo_get : réponse entière (logoUrl à côté de links) ; business_unit_profile_get : réponse entière (address, companyName, description, email, facebookPageId, facebookPageUrl… à côté de links) ; consumer_link_list : réponse entière (locale, profileUrl à côté de links) ; consumer_profile_list : réponse entière (consumers à côté de notFoundConsumerIds) ; imported_product_review_summary_get : réponse entière (numberOfReviews, starsAverage à côté de links) ; locale_list : réponse entière (defaultLocale à côté de locales)
- [x] `pagination` : category_list : liste sans pagination reconnue (none) ; country_list : liste sans pagination reconnue (none) ; image_list : liste sans pagination reconnue (none) ; invitation_template_list : liste sans pagination reconnue (none) ; product_attribute_summary_get : liste sans pagination reconnue (none) ; product_review_summary_batch_get : liste sans pagination reconnue (none) ; review_latest_list : liste sans pagination reconnue (none) ; review_like_list : liste sans pagination reconnue (none) ; review_tag_list : liste sans pagination reconnue (none)
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 2} (documentation du service) et limites des réponses (4 Mio)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : find_reviewer_create, invitation_create, invitation_data_delete, location_delete, product_comment_create, product_comment_update, product_delete, product_set, review_reply_create, review_reply_delete, review_tag_delete
