# Couverture du connecteur `partoo`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Partoo Rest API, version `v2` (OpenAPI 3.1.0)
* Empreinte de la spécification : `sha256:6b1419558f140ae82e8f45ef28e89426fcc776f44fedfcee10b3a5f3fcd2496d`
* Source : https://developers.partoo.co/assets/openapi/openapi-bundled.yaml (lue le 2027-01-01)
* Licence de la spécification : aucune : non recopiée dans le dépôt (empreinte dans coverage.md)
* Version du connecteur : `0.1.0`
* Opérations : 141 générées, 27 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `account` | `business_plan_list` | `GET /business/{business_id}/plans` | read | — | http_status |
| `account` | `business_plan_set` | `POST /business/{business_id}/plans` | write | — | http_status |
| `account` | `custom_role_create` | `POST /custom_role` | write | — | http_status |
| `account` | `custom_role_delete` | `DELETE /custom_role/{custom_role_api_id}` | write | — | http_status |
| `account` | `custom_role_duplicate` | `POST /custom_role/duplicate` | write | — | http_status |
| `account` | `custom_role_get` | `GET /custom_role/{custom_role_api_id}` | read | — | http_status |
| `account` | `custom_role_list` | `GET /custom_role` | read | page_number | http_status |
| `account` | `custom_role_update` | `POST /custom_role/{custom_role_api_id}` | write | — | http_status |
| `account` | `org_create` | `POST /org` | write | — | http_status |
| `account` | `org_custom_role_status_get` | `GET /org/{org_id}/switch_to_custom_roles` | read | — | http_status |
| `account` | `org_custom_role_switch` | `POST /org/{org_id}/switch_to_custom_roles` | write | — | http_status |
| `account` | `org_delete` | `DELETE /org/{org_id}` | write | — | http_status |
| `account` | `org_get` | `GET /org/{org_id}` | read | — | http_status |
| `account` | `org_list` | `GET /org/search` | read | page_number | http_status |
| `account` | `org_plan_list` | `GET /org/{org_id}/plans` | read | — | http_status |
| `account` | `org_plan_set` | `POST /org/{org_id}/plans` | write | — | http_status |
| `account` | `org_update` | `POST /org/{org_id}` | write | — | http_status |
| `account` | `permission_list` | `GET /permissions` | read | — | http_status |
| `account` | `user_business_list` | `GET /user/{user_id}/businesses` | read | page_number | http_status |
| `account` | `user_create` | `POST /user` | write | — | http_status |
| `account` | `user_delete` | `DELETE /user/{user_id}` | write | — | http_status |
| `account` | `user_get` | `GET /user/{user_id}` | read | — | http_status |
| `account` | `user_invite` | `POST /user/{user_id}/invite` | write | — | http_status |
| `account` | `user_list` | `GET /user/search` | read | page_number | http_status |
| `account` | `user_me_get` | `GET /user/me` | read | — | http_status |
| `account` | `user_preference_get` | `GET /user/{user_id}/preferences` | read | — | http_status |
| `account` | `user_preference_set` | `POST /user/{user_id}/preferences` | write | — | http_status |
| `account` | `user_update` | `POST /user/{user_id}` | write | — | http_status |
| `businesses` | `action_link_type_list` | `GET /place_action_links` | read | — | http_status |
| `businesses` | `attribute_list` | `GET /attributes/list` | read | — | http_status |
| `businesses` | `business_action_link_list` | `GET /business/{business_id}/place_action_links` | read | — | http_status |
| `businesses` | `business_action_link_set` | `POST /business/{business_id}/place_action_links` | write | — | http_status |
| `businesses` | `business_additional_data_get` | `GET /business/{business_id}/additional_data` | read | — | http_status |
| `businesses` | `business_additional_data_set` | `POST /business/{business_id}/additional_data` | write | — | http_status |
| `businesses` | `business_attribute_list` | `GET /business/{business_id}/attributes` | read | — | http_status |
| `businesses` | `business_attribute_set` | `POST /business/{business_id}/attributes` | write | — | http_status |
| `businesses` | `business_connection_stats_get` | `GET /business/connections_stats` | read | — | http_status |
| `businesses` | `business_create` | `POST /business` | write | — | http_status |
| `businesses` | `business_delete` | `DELETE /business/{business_id}` | write | — | http_status |
| `businesses` | `business_food_menu_delete` | `DELETE /business/{business_id}/food_menus` | write | — | http_status |
| `businesses` | `business_food_menu_list` | `GET /business/{business_id}/food_menus` | read | — | http_status |
| `businesses` | `business_food_menu_set` | `POST /business/{business_id}/food_menus` | write | — | http_status |
| `businesses` | `business_free_service_set` | `POST /business/{business_id}/free_form_services` | write | — | http_status |
| `businesses` | `business_get` | `GET /business/{business_id}` | read | — | http_status |
| `businesses` | `business_list` | `GET /business/search` | read | page_number | http_status |
| `businesses` | `business_lodging_get` | `GET /business/{business_id}/lodging` | read | — | http_status |
| `businesses` | `business_lodging_set` | `POST /business/{business_id}/lodging` | write | — | http_status |
| `businesses` | `business_more_hours_list` | `GET /business/{business_id}/more_hours` | read | — | http_status |
| `businesses` | `business_more_hours_set` | `POST /business/{business_id}/more_hours` | write | — | http_status |
| `businesses` | `business_service_delete` | `DELETE /business/{business_id}/services/{service_id}` | write | — | http_status |
| `businesses` | `business_service_list` | `GET /business/{business_id}/services` | read | — | http_status |
| `businesses` | `business_stats_get` | `GET /business/search/stats` | read | — | http_status |
| `businesses` | `business_structured_service_set` | `POST /business/{business_id}/structured_services` | write | — | http_status |
| `businesses` | `business_update` | `POST /business/{business_id}` | write | — | http_status |
| `businesses` | `category_get` | `GET /categories/{category_id}` | read | — | http_status |
| `businesses` | `category_list` | `GET /categories` | read | page_number | http_status |
| `businesses` | `category_suggestion_list` | `GET /categories/{category_id}/suggestions` | read | — | http_status |
| `businesses` | `custom_field_create` | `POST /custom_fields` | write | — | http_status |
| `businesses` | `custom_field_delete` | `DELETE /custom_fields/{custom_field_id}` | write | — | http_status |
| `businesses` | `custom_field_list` | `GET /custom_fields` | read | — | http_status |
| `businesses` | `custom_field_order_set` | `POST /custom_fields/order` | write | — | http_status |
| `businesses` | `custom_field_section_create` | `POST /custom_fields/section` | write | — | http_status |
| `businesses` | `custom_field_section_delete` | `DELETE /custom_fields/section/{section_id}` | write | — | http_status |
| `businesses` | `custom_field_section_list` | `GET /custom_fields/section` | read | — | http_status |
| `businesses` | `custom_field_section_update` | `PUT /custom_fields/section/{section_id}` | write | — | http_status |
| `businesses` | `custom_field_update` | `PUT /custom_fields/{custom_field_id}` | write | — | http_status |
| `businesses` | `google_location_get` | `GET /google-oauth-accounts/locations/{google_location_id}` | read | — | http_status |
| `businesses` | `google_location_list` | `GET /google-oauth-accounts/locations/search` | read | page_number | http_status |
| `businesses` | `google_verification_option_list` | `GET /verifications/google-locations/{google_location_id}/options` | read | — | http_status |
| `businesses` | `google_verification_start` | `POST /verifications/google-locations/{google_location_id}/start` | write | — | http_status |
| `businesses` | `holiday_list` | `GET /holidays/{country}` | read | — | http_status |
| `businesses` | `lodging_option_list` | `GET /lodging/list` | read | — | http_status |
| `businesses` | `more_hours_type_list` | `GET /more_hours/list` | read | — | http_status |
| `businesses` | `section_create` | `POST /sections` | write | — | http_status |
| `businesses` | `section_delete` | `DELETE /sections/{section_id}` | write | — | http_status |
| `businesses` | `section_get` | `GET /sections/{section_id}` | read | — | http_status |
| `businesses` | `section_group_create` | `POST /sections/{section_id}/groups` | write | — | http_status |
| `businesses` | `section_group_delete` | `DELETE /sections/{section_id}/groups/{group_id}` | write | — | http_status |
| `businesses` | `section_group_get` | `GET /sections/{section_id}/groups/{group_id}` | read | — | http_status |
| `businesses` | `section_group_update` | `POST /sections/{section_id}/groups/{group_id}` | write | — | http_status |
| `businesses` | `section_list` | `GET /sections` | read | page_number | http_status |
| `businesses` | `section_update` | `POST /sections/{section_id}` | write | — | http_status |
| `businesses` | `service_suggestion_list` | `GET /services/suggestions` | read | — | http_status |
| `feedback` | `feedback_campaign_requirement_list` | `GET /feedback/campaign/requirements` | read | — | http_status |
| `feedback` | `feedback_campaign_send` | `POST /feedback/campaign/send` | write | — | http_status |
| `feedback` | `feedback_email_template_create` | `POST /feedback/email-templates` | write | — | http_status |
| `feedback` | `feedback_email_template_delete` | `DELETE /feedback/email-templates/{template_id}` | write | — | http_status |
| `feedback` | `feedback_email_template_list` | `GET /feedback/email-templates` | read | page_number | http_status |
| `feedback` | `feedback_email_template_update` | `PUT /feedback/email-templates/{template_id}` | write | — | http_status |
| `feedback` | `feedback_form_list` | `GET /feedback/feedback_form` | read | — | http_status |
| `feedback` | `feedback_form_stats_send` | `POST /feedback/feedback_form/stats` | write | — | http_status |
| `feedback` | `feedback_form_update` | `PUT /feedback/feedback_form/{feedback_form_id}` | write | — | http_status |
| `feedback` | `feedback_metric_list` | `GET /feedback/analytics/metrics` | read | page_number | http_status |
| `feedback` | `feedback_reply_suggestion_get` | `GET /feedback/feedback_result/fetch-suggestion/{feedback_result_id}/{index}` | read | — | http_status |
| `feedback` | `feedback_result_get` | `GET /feedback/feedback_result/{feedback_result_id}` | read | — | http_status |
| `feedback` | `feedback_result_list` | `GET /feedback/feedback_result` | read | — | http_status |
| `feedback` | `feedback_result_reply` | `POST /feedback/feedback_result/{feedback_result_id}/reply` | write | — | http_status |
| `messages` | `conversation_get` | `GET /conversations/{conversation_id}` | read | — | http_status |
| `messages` | `conversation_list` | `GET /conversations` | read | cursor_param | http_status |
| `messages` | `conversation_read` | `POST /conversations/{conversation_id}/read` | write | — | http_status |
| `messages` | `conversation_update` | `PATCH /conversations/{conversation_id}` | write | — | http_status |
| `messages` | `custom_channel_message_create` | `POST /custom-channels/{channel_id}/messages` | write | — | http_status |
| `messages` | `message_list` | `GET /messages` | read | cursor_param | http_status |
| `messages` | `message_retry` | `POST /messages/{message_id}/retry` | write | — | http_status |
| `messages` | `message_send` | `POST /messages` | write | — | http_status |
| `messages` | `messaging_setting_list` | `GET /messaging/settings` | read | page_number | http_status |
| `messages` | `messaging_setting_update` | `POST /messaging/settings/{setting_id}` | write | — | http_status |
| `messages` | `messaging_template_create` | `POST /messaging/templates` | write | — | http_status |
| `messages` | `messaging_template_delete` | `DELETE /messaging/templates/{template_id}` | write | — | http_status |
| `messages` | `messaging_template_list` | `GET /messaging/templates` | read | — | http_status |
| `messages` | `messaging_template_update` | `PUT /messaging/templates/{template_id}` | write | — | http_status |
| `presence` | `diffusion_error_get` | `POST /diffusion_errors/{business_id}` | read | — | http_status |
| `presence` | `post_create` | `POST /posts` | write | — | http_status |
| `presence` | `post_delete` | `DELETE /posts/{post_id}` | write | — | http_status |
| `presence` | `post_list` | `GET /posts` | read | page_number | http_status |
| `presence` | `post_update` | `PUT /posts/{post_id}` | write | — | http_status |
| `presence` | `presence_keyword_list` | `GET /presence_analytics/keywords` | read | page_number | http_status |
| `presence` | `presence_metric_list` | `GET /presence_analytics/metrics` | read | page_number | http_status |
| `presence` | `publisher_state_list` | `GET /publisher_states` | read | — | http_status |
| `reviews` | `review_count_get` | `GET /reviews/count` | read | — | http_status |
| `reviews` | `review_delete` | `DELETE /reviews/{review_id}` | write | — | http_status |
| `reviews` | `review_invitation_list` | `GET /review_booster/search-invitation` | read | — | http_status |
| `reviews` | `review_invitation_send` | `POST /review_booster/send_invitation` | write | — | http_status |
| `reviews` | `review_invitation_sender_get` | `GET /review_booster/expeditor` | read | — | http_status |
| `reviews` | `review_invitation_sender_set` | `POST /review_booster/expeditor` | write | — | http_status |
| `reviews` | `review_invitation_status_get` | `GET /review_booster/invitation_status` | read | — | http_status |
| `reviews` | `review_invitation_template_get` | `GET /review_booster/template` | read | — | http_status |
| `reviews` | `review_invitation_template_update` | `PUT /review_booster/template` | write | — | http_status |
| `reviews` | `review_list` | `GET /reviews` | read | cursor_param | http_status |
| `reviews` | `review_metric_list` | `GET /review_analytics/metrics` | read | page_number | http_status |
| `reviews` | `review_partner_list` | `GET /review-partners` | read | — | http_status |
| `reviews` | `review_push` | `POST /reviews` | write | — | http_status |
| `reviews` | `review_reply_create` | `POST /comments` | write | — | http_status |
| `reviews` | `review_reply_delete` | `DELETE /comments/{comment_id}` | write | — | http_status |
| `reviews` | `review_reply_suggestion_get` | `GET /reviews/fetch-suggestion/{review_id}/{index}` | read | — | http_status |
| `reviews` | `review_reply_update` | `PUT /comments/{comment_id}` | write | — | http_status |
| `reviews` | `review_state_update` | `PUT /reviews/{review_id}` | write | — | http_status |
| `reviews` | `review_template_create` | `POST /reviews/template` | write | — | http_status |
| `reviews` | `review_template_delete` | `DELETE /reviews/template/{template_id}` | write | — | http_status |
| `reviews` | `review_template_list` | `GET /reviews/templates/search` | read | page_number | http_status |
| `reviews` | `review_template_placeholder_list` | `GET /reviews/templates/placeholders` | read | — | http_status |

Écrites à la main et gardées : `review_changes`.

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `DELETE /webhooks/{webhook_id}` | webhooks réglés dans Partoo : leurs adresses et en-têtes propres peuvent porter un jeton | réglages |
| `GET /api_keys` | clés d'API du compte : un secret ne passe jamais par une opération déclarée | réglages |
| `GET /api_keys/{key_id}` | clés d'API du compte : un secret ne passe jamais par une opération déclarée | réglages |
| `GET /business/{business_id}/business_fields` | dépréciée par la spécification | automatique |
| `GET /business/{business_id}/subscription` | dépréciée par la spécification | automatique |
| `GET /connection/check_token` | reçoit et rend un jeton de connexion : un secret ne passe jamais par une opération déclarée | réglages |
| `GET /org/{org_id}/business_fields` | dépréciée par la spécification | automatique |
| `GET /reviews/qualitative-evolution` | dépréciée par la spécification | automatique |
| `GET /reviews/quantitative-evolution` | dépréciée par la spécification | automatique |
| `GET /reviews/stats` | dépréciée par la spécification | automatique |
| `GET /v2/reviews` | dépréciée par la spécification | automatique |
| `GET /webhooks` | webhooks réglés dans Partoo : leurs adresses et en-têtes propres peuvent porter un jeton | réglages |
| `GET /webhooks/events` | liste des événements d'un webhook, réglé dans Partoo | réglages |
| `GET /webhooks/{webhook_id}` | webhooks réglés dans Partoo : leurs adresses et en-têtes propres peuvent porter un jeton | réglages |
| `PATCH /webhooks/{webhook_id}` | webhooks réglés dans Partoo : leurs adresses et en-têtes propres peuvent porter un jeton | réglages |
| `POST /api_keys` | rend une clé d'API : un secret ne passe jamais par une opération déclarée | réglages |
| `POST /api_keys/revoke/{key_id}` | clés d'API du compte : un secret ne passe jamais par une opération déclarée | réglages |
| `POST /business/{business_id}/subscribe` | dépréciée par la spécification | automatique |
| `POST /business/{business_id}/unsubscribe` | dépréciée par la spécification | automatique |
| `POST /connection/generate_token` | rend un jeton de connexion d'une personne : un secret ne passe jamais par une opération déclarée | réglages |
| `POST /connection/revoke_token` | reçoit un jeton de connexion : un secret ne passe jamais par une opération déclarée | réglages |
| `POST /conversations/{conversation_id}` | dépréciée par la spécification | automatique |
| `POST /publisher_errors/{business_id}` | dépréciée par la spécification | automatique |
| `POST /verifications/google-locations/{google_location_id}/complete` | reçoit le code de vérification de Google : un secret ne passe jamais par une opération déclarée | réglages |
| `POST /webhooks` | webhooks réglés dans Partoo : leurs adresses et en-têtes propres peuvent porter un jeton | réglages |
| `POST /webhooks/tryout` | envoie un essai à une adresse choisie, qui peut porter un jeton | réglages |
| `PUT /api_keys/{key_id}` | clés d'API du compte : un secret ne passe jamais par une opération déclarée | réglages |

## Écarts depuis la génération précédente

Première génération (version `0.1.0`, spécification `v2`).

## Points à relire

- [x] `auth` : moyens api_key_header : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai user_me_get ; « qui suis-je » absent
- [x] `cases` : business_list : exemple du paramètre business__in contraire à son schéma, écarté ; business_list : exemple du paramètre code__in contraire à son schéma, écarté ; business_list : exemple du paramètre completion_rate contraire à son schéma, écarté ; business_list : exemple du paramètre features__in contraire à son schéma, écarté ; business_list : exemple du paramètre features__notin contraire à son schéma, écarté ; business_list : exemple du paramètre groups contraire à son schéma, écarté ; business_stats_get : exemple du paramètre business__in contraire à son schéma, écarté ; business_stats_get : exemple du paramètre completion_rate contraire à son schéma, écarté ; business_stats_get : exemple du paramètre features__in contraire à son schéma, écarté ; business_stats_get : exemple du paramètre features__notin contraire à son schéma, écarté ; business_stats_get : exemple du paramètre groups contraire à son schéma, écarté ; conversation_list : exemple du paramètre business__in contraire à son schéma, écarté ; feedback_result_list : exemple du paramètre business__in contraire à son schéma, écarté ; feedback_result_list : exemple du paramètre nps__in contraire à son schéma, écarté ; feedback_result_list : exemple du paramètre state__in contraire à son schéma, écarté ; messaging_setting_list : exemple du paramètre business__in contraire à son schéma, écarté ; org_list : exemple du paramètre has_feature contraire à son schéma, écarté ; post_list : exemple du paramètre business__in contraire à son schéma, écarté ; publisher_state_list : exemple du paramètre business__in contraire à son schéma, écarté ; publisher_state_list : exemple du paramètre publishers contraire à son schéma, écarté ; publisher_state_list : exemple du paramètre states contraire à son schéma, écarté ; review_count_get : exemple du paramètre business__in contraire à son schéma, écarté ; review_count_get : exemple du paramètre content__isnull contraire à son schéma, écarté ; review_count_get : exemple du paramètre gmb_rating__in contraire à son schéma, écarté ; review_count_get : exemple du paramètre keywords contraire à son schéma, écarté ; review_count_get : exemple du paramètre partner__in contraire à son schéma, écarté ; review_count_get : exemple du paramètre recommended__in contraire à son schéma, écarté ; review_count_get : exemple du paramètre state__in contraire à son schéma, écarté ; review_count_get : exemple du paramètre state__notin contraire à son schéma, écarté ; review_count_get : exemple du paramètre tag_label__in contraire à son schéma, écarté ; review_count_get : exemple du paramètre tripadvisor_rating__in contraire à son schéma, écarté ; review_list : exemple du paramètre business__in contraire à son schéma, écarté ; review_list : exemple du paramètre content__isnull contraire à son schéma, écarté ; review_list : exemple du paramètre gmb_rating__in contraire à son schéma, écarté ; review_list : exemple du paramètre keywords contraire à son schéma, écarté ; review_list : exemple du paramètre partner__in contraire à son schéma, écarté ; review_list : exemple du paramètre recommended__in contraire à son schéma, écarté ; review_list : exemple du paramètre state__in contraire à son schéma, écarté ; review_list : exemple du paramètre state__notin contraire à son schéma, écarté ; review_list : exemple du paramètre tag_label__in contraire à son schéma, écarté ; review_list : exemple du paramètre tripadvisor_rating__in contraire à son schéma, écarté ; review_template_list : exemple du paramètre language__in contraire à son schéma, écarté ; service_suggestion_list : exemple du paramètre business__in contraire à son schéma, écarté ; textes d'exemple remplacés par des textes fictifs ([cases.replace]) : 7
- [x] `effects` : POST /diffusion_errors/{business_id} : effet read imposé par les réglages
- [x] `excluded` : exclusions automatiques à confirmer (ou opérations à écrire à la main) : GET /business/{business_id}/business_fields, GET /business/{business_id}/subscription, GET /org/{org_id}/business_fields, GET /reviews/qualitative-evolution, GET /reviews/quantitative-evolution, GET /reviews/stats, GET /v2/reviews, POST /business/{business_id}/subscribe, POST /business/{business_id}/unsubscribe, POST /conversations/{conversation_id}, POST /publisher_errors/{business_id}
- [x] `i18n` : clés lyxal_i18n connect.partoo.name, connect.partoo.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : POST /user : propriétés du corps non reprises (réglages [inputs.body_omitted]) : password ; POST /user/{user_id} : propriétés du corps non reprises (réglages [inputs.body_omitted]) : password ; attribute_list.country : règle country_code_iso2 déduite du nom ; business_attribute_list.country : règle country_code_iso2 déduite du nom ; business_create.contacts[].phone_numbers[] : règle phone déduite du nom ; business_create.country : règle country_code_iso2 déduite du nom ; business_food_menu_set.menus[].items[].media : objet de plus de 4 niveaux, taille sérialisée bornée ; business_list.country : règle country_code_iso2 déduite du nom ; business_list.per_page : valeur par défaut 100 (réglages [inputs.defaults]) ; business_more_hours_list.country : règle country_code_iso2 déduite du nom ; business_stats_get.country : règle country_code_iso2 déduite du nom ; business_update.contacts[].phone_numbers[] : règle phone déduite du nom ; business_update.country : règle country_code_iso2 déduite du nom ; category_get.category_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; category_list.country : règle country_code_iso2 déduite du nom ; category_list.per_page : valeur par défaut 100 (réglages [inputs.defaults]) ; category_suggestion_list.category_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; custom_role_duplicate : paramètre de chemin custom_role_api_id absent du chemin, non repris ; custom_role_list.per_page : valeur par défaut 100 (réglages [inputs.defaults]) ; diffusion_error_get.contacts[].phone_numbers[] : règle phone déduite du nom ; diffusion_error_get.country : règle country_code_iso2 déduite du nom ; feedback_email_template_list.per_page : valeur par défaut 100 (réglages [inputs.defaults]) ; feedback_metric_list.dimensions : liste sans explode lue comme un texte à virgules ; google_verification_start.phone_number : règle phone déduite du nom ; holiday_list.country : règle country_code_iso2 déduite du nom ; messaging_setting_list.per_page : valeur par défaut 100 (réglages [inputs.defaults]) ; more_hours_type_list.country : règle country_code_iso2 déduite du nom ; org_list.per_page : valeur par défaut 100 (réglages [inputs.defaults]) ; post_create.data.image_url : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; post_list.per_page : valeur par défaut 100 (réglages [inputs.defaults]) ; post_update.image_url : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; presence_keyword_list.dimensions : liste sans explode lue comme un texte à virgules ; presence_keyword_list.metrics : liste sans explode lue comme un texte à virgules ; presence_keyword_list.per_page : valeur par défaut 500 (réglages [inputs.defaults]) ; presence_metric_list.dimensions : liste sans explode lue comme un texte à virgules ; presence_metric_list.metrics : liste sans explode lue comme un texte à virgules ; presence_metric_list.per_page : valeur par défaut 500 (réglages [inputs.defaults]) ; review_invitation_list.target_phone : règle phone déduite du nom ; review_invitation_send.target_phone : règle phone déduite du nom ; review_list.cursor : valeur par défaut "1" (réglages [inputs.defaults]) ; review_list.per_page : valeur par défaut 100 (réglages [inputs.defaults]) ; review_metric_list.dimensions : liste sans explode lue comme un texte à virgules ; review_metric_list.metrics : liste sans explode lue comme un texte à virgules ; user_business_list.per_page : valeur par défaut 100 (réglages [inputs.defaults]) ; user_list.per_page : valeur par défaut 100 (réglages [inputs.defaults])
- [x] `license` : licence de la spécification : aucune : non recopiée dans le dépôt (empreinte dans coverage.md)
- [x] `output` : feedback_form_list : réponse entière (max_page à côté de items) ; feedback_result_list : réponse entière (max_page à côté de items) ; google_verification_option_list : réponse entière (message, status à côté de options) ; review_invitation_list : réponse entière (max_page à côté de review_invitations)
- [x] `pagination` : action_link_type_list : liste sans pagination reconnue (none) ; attribute_list : liste sans pagination reconnue (none) ; business_action_link_list : liste sans pagination reconnue (none) ; business_attribute_list : liste sans pagination reconnue (none) ; business_food_menu_list : liste sans pagination reconnue (none) ; business_lodging_get : liste sans pagination reconnue (none) ; business_more_hours_list : liste sans pagination reconnue (none) ; business_service_list : liste sans pagination reconnue (none) ; category_suggestion_list : liste sans pagination reconnue (none) ; custom_field_list : liste sans pagination reconnue (none) ; custom_field_section_list : liste sans pagination reconnue (none) ; more_hours_type_list : liste sans pagination reconnue (none) ; org_plan_list : liste sans pagination reconnue (none) ; permission_list : liste sans pagination reconnue (none) ; review_partner_list : liste sans pagination reconnue (none) ; service_suggestion_list : liste sans pagination reconnue (none)
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 5} (documentation du service) et limites des réponses (4 Mio)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : business_create, business_delete, business_food_menu_delete, business_plan_set, business_service_delete, business_update, custom_field_delete, custom_field_section_delete, custom_role_delete, custom_role_update, feedback_campaign_send, feedback_email_template_delete, feedback_result_reply, google_verification_start, message_retry, message_send, messaging_template_delete, org_create, org_custom_role_switch, org_delete, org_plan_set, post_create, post_delete, post_update, review_delete, review_invitation_send, review_reply_create, review_reply_delete, review_reply_update, review_template_delete, section_delete, section_group_delete, user_create, user_delete, user_invite, user_update
