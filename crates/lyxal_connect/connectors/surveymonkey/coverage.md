# Couverture du connecteur `surveymonkey`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : SurveyMonkey API v3 (description minimale), version `v3` (OpenAPI 3.0.3)
* Empreinte de la spécification : `sha256:e47c92b63aa1dc5375f828a1fea60a3a09446b3a10b07690e390e4d195ac43e0`
* Source : https://api.surveymonkey.com/v3/docs (documentation publique lue le 2026-12-25 : description écrite d'après elle)
* Licence de la spécification : description écrite pour Lyxal d'après la documentation publique (faits seulement), sous la licence du crate
* Version du connecteur : `0.1.0`
* Opérations : 127 générées, 17 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `collectors` | `collector_create` | `POST /surveys/{survey_id}/collectors` | write | — | json_pointer |
| `collectors` | `collector_delete` | `DELETE /collectors/{collector_id}` | write | — | json_pointer |
| `collectors` | `collector_get` | `GET /collectors/{collector_id}` | read | — | json_pointer |
| `collectors` | `collector_list` | `GET /surveys/{survey_id}/collectors` | read | next_url | json_pointer |
| `collectors` | `collector_stats_get` | `GET /collectors/{collector_id}/stats` | read | — | json_pointer |
| `collectors` | `collector_update` | `PATCH /collectors/{collector_id}` | write | — | json_pointer |
| `contacts` | `contact_create` | `POST /contacts` | write | — | json_pointer |
| `contacts` | `contact_delete` | `DELETE /contacts/{contact_id}` | write | — | json_pointer |
| `contacts` | `contact_details_list` | `GET /contacts/bulk` | read | next_url | json_pointer |
| `contacts` | `contact_field_get` | `GET /contact_fields/{contact_field_id}` | read | — | json_pointer |
| `contacts` | `contact_field_list` | `GET /contact_fields` | read | next_url | json_pointer |
| `contacts` | `contact_field_update` | `PATCH /contact_fields/{contact_field_id}` | write | — | json_pointer |
| `contacts` | `contact_get` | `GET /contacts/{contact_id}` | read | — | json_pointer |
| `contacts` | `contact_list` | `GET /contacts` | read | next_url | json_pointer |
| `contacts` | `contact_list_contact_create` | `POST /contact_lists/{contact_list_id}/contacts` | write | — | json_pointer |
| `contacts` | `contact_list_contact_details_list` | `GET /contact_lists/{contact_list_id}/contacts/bulk` | read | next_url | json_pointer |
| `contacts` | `contact_list_contact_list` | `GET /contact_lists/{contact_list_id}/contacts` | read | next_url | json_pointer |
| `contacts` | `contact_list_copy` | `POST /contact_lists/{contact_list_id}/copy` | write | — | json_pointer |
| `contacts` | `contact_list_create` | `POST /contact_lists` | write | — | json_pointer |
| `contacts` | `contact_list_delete` | `DELETE /contact_lists/{contact_list_id}` | write | — | json_pointer |
| `contacts` | `contact_list_get` | `GET /contact_lists/{contact_list_id}` | read | — | json_pointer |
| `contacts` | `contact_list_list` | `GET /contact_lists` | read | next_url | json_pointer |
| `contacts` | `contact_list_merge` | `POST /contact_lists/{contact_list_id}/merge` | write | — | json_pointer |
| `contacts` | `contact_list_update` | `PATCH /contact_lists/{contact_list_id}` | write | — | json_pointer |
| `contacts` | `contact_replace` | `PUT /contacts/{contact_id}` | write | — | json_pointer |
| `contacts` | `contact_update` | `PATCH /contacts/{contact_id}` | write | — | json_pointer |
| `groups` | `group_activity_count` | `GET /groups/{group_id}/activities/{action_type}` | read | — | json_pointer |
| `groups` | `group_activity_list` | `GET /groups/{group_id}/activities` | read | — | json_pointer |
| `groups` | `group_get` | `GET /groups/{group_id}` | read | — | json_pointer |
| `groups` | `group_list` | `GET /groups` | read | next_url | json_pointer |
| `groups` | `group_member_get` | `GET /groups/{group_id}/members/{member_id}` | read | — | json_pointer |
| `groups` | `group_member_list` | `GET /groups/{group_id}/members` | read | next_url | json_pointer |
| `library` | `question_bank_question_list` | `GET /question_bank/questions` | read | next_url | json_pointer |
| `library` | `survey_category_list` | `GET /survey_categories` | read | next_url | json_pointer |
| `library` | `survey_language_list` | `GET /survey_languages` | read | next_url | json_pointer |
| `library` | `survey_template_list` | `GET /survey_templates` | read | next_url | json_pointer |
| `library` | `team_survey_template_list` | `GET /team_survey_templates` | read | next_url | json_pointer |
| `messages` | `message_create` | `POST /collectors/{collector_id}/messages` | write | — | json_pointer |
| `messages` | `message_delete` | `DELETE /collectors/{collector_id}/messages/{message_id}` | write | — | json_pointer |
| `messages` | `message_get` | `GET /collectors/{collector_id}/messages/{message_id}` | read | — | json_pointer |
| `messages` | `message_list` | `GET /collectors/{collector_id}/messages` | read | next_url | json_pointer |
| `messages` | `message_recipient_create` | `POST /collectors/{collector_id}/messages/{message_id}/recipients` | write | — | json_pointer |
| `messages` | `message_recipient_list` | `GET /collectors/{collector_id}/messages/{message_id}/recipients` | read | next_url | json_pointer |
| `messages` | `message_replace` | `PUT /collectors/{collector_id}/messages/{message_id}` | write | — | json_pointer |
| `messages` | `message_send` | `POST /collectors/{collector_id}/messages/{message_id}/send` | write | — | json_pointer |
| `messages` | `message_stats_get` | `GET /surveys/{survey_id}/collectors/{collector_id}/messages/{message_id}/stats` | read | — | json_pointer |
| `messages` | `message_update` | `PATCH /collectors/{collector_id}/messages/{message_id}` | write | — | json_pointer |
| `messages` | `recipient_delete` | `DELETE /collectors/{collector_id}/recipients/{recipient_id}` | write | — | json_pointer |
| `messages` | `recipient_get` | `GET /collectors/{collector_id}/recipients/{recipient_id}` | read | — | json_pointer |
| `messages` | `recipient_list` | `GET /collectors/{collector_id}/recipients` | read | next_url | json_pointer |
| `questions` | `page_create` | `POST /surveys/{survey_id}/pages` | write | — | json_pointer |
| `questions` | `page_delete` | `DELETE /surveys/{survey_id}/pages/{page_id}` | write | — | json_pointer |
| `questions` | `page_get` | `GET /surveys/{survey_id}/pages/{page_id}` | read | — | json_pointer |
| `questions` | `page_list` | `GET /surveys/{survey_id}/pages` | read | next_url | json_pointer |
| `questions` | `page_replace` | `PUT /surveys/{survey_id}/pages/{page_id}` | write | — | json_pointer |
| `questions` | `page_update` | `PATCH /surveys/{survey_id}/pages/{page_id}` | write | — | json_pointer |
| `questions` | `question_create` | `POST /surveys/{survey_id}/pages/{page_id}/questions` | write | — | json_pointer |
| `questions` | `question_delete` | `DELETE /surveys/{survey_id}/pages/{page_id}/questions/{question_id}` | write | — | json_pointer |
| `questions` | `question_get` | `GET /surveys/{survey_id}/pages/{page_id}/questions/{question_id}` | read | — | json_pointer |
| `questions` | `question_list` | `GET /surveys/{survey_id}/pages/{page_id}/questions` | read | next_url | json_pointer |
| `questions` | `question_replace` | `PUT /surveys/{survey_id}/pages/{page_id}/questions/{question_id}` | write | — | json_pointer |
| `questions` | `question_update` | `PATCH /surveys/{survey_id}/pages/{page_id}/questions/{question_id}` | write | — | json_pointer |
| `responses` | `collector_response_create` | `POST /collectors/{collector_id}/responses` | write | — | json_pointer |
| `responses` | `collector_response_delete` | `DELETE /collectors/{collector_id}/responses/{response_id}` | write | — | json_pointer |
| `responses` | `collector_response_details_get` | `GET /collectors/{collector_id}/responses/{response_id}/details` | read | — | json_pointer |
| `responses` | `collector_response_details_list` | `GET /collectors/{collector_id}/responses/bulk` | read | next_url | json_pointer |
| `responses` | `collector_response_get` | `GET /collectors/{collector_id}/responses/{response_id}` | read | — | json_pointer |
| `responses` | `collector_response_list` | `GET /collectors/{collector_id}/responses` | read | next_url | json_pointer |
| `responses` | `collector_response_replace` | `PUT /collectors/{collector_id}/responses/{response_id}` | write | — | json_pointer |
| `responses` | `collector_response_update` | `PATCH /collectors/{collector_id}/responses/{response_id}` | write | — | json_pointer |
| `responses` | `survey_response_delete` | `DELETE /surveys/{survey_id}/responses/{response_id}` | write | — | json_pointer |
| `responses` | `survey_response_details_get` | `GET /surveys/{survey_id}/responses/{response_id}/details` | read | — | json_pointer |
| `responses` | `survey_response_details_list` | `GET /surveys/{survey_id}/responses/bulk` | read | next_url | json_pointer |
| `responses` | `survey_response_get` | `GET /surveys/{survey_id}/responses/{response_id}` | read | — | json_pointer |
| `responses` | `survey_response_list` | `GET /surveys/{survey_id}/responses` | read | next_url | json_pointer |
| `responses` | `survey_response_replace` | `PUT /surveys/{survey_id}/responses/{response_id}` | write | — | json_pointer |
| `responses` | `survey_response_update` | `PATCH /surveys/{survey_id}/responses/{response_id}` | write | — | json_pointer |
| `results` | `benchmark_bundle_analyze` | `GET /benchmark_bundles/{bundle_id}/analyze` | read | — | json_pointer |
| `results` | `benchmark_bundle_get` | `GET /benchmark_bundles/{bundle_id}` | read | — | json_pointer |
| `results` | `benchmark_bundle_list` | `GET /benchmark_bundles` | read | next_url | json_pointer |
| `results` | `page_rollup_list` | `GET /surveys/{survey_id}/pages/{page_id}/rollups` | read | — | json_pointer |
| `results` | `page_trend_list` | `GET /surveys/{survey_id}/pages/{page_id}/trends` | read | next_url | json_pointer |
| `results` | `question_benchmark_get` | `GET /surveys/{survey_id}/pages/{page_id}/questions/{question_id}/benchmark` | read | — | json_pointer |
| `results` | `question_rollup_get` | `GET /surveys/{survey_id}/pages/{page_id}/questions/{question_id}/rollups` | read | — | json_pointer |
| `results` | `question_trend_get` | `GET /surveys/{survey_id}/pages/{page_id}/questions/{question_id}/trends` | read | — | json_pointer |
| `results` | `survey_rollup_list` | `GET /surveys/{survey_id}/rollups` | read | — | json_pointer |
| `results` | `survey_trend_list` | `GET /surveys/{survey_id}/trends` | read | next_url | json_pointer |
| `surveys` | `survey_create` | `POST /surveys` | write | — | json_pointer |
| `surveys` | `survey_delete` | `DELETE /surveys/{survey_id}` | write | — | json_pointer |
| `surveys` | `survey_details_get` | `GET /surveys/{survey_id}/details` | read | — | json_pointer |
| `surveys` | `survey_folder_create` | `POST /survey_folders` | write | — | json_pointer |
| `surveys` | `survey_folder_list` | `GET /survey_folders` | read | next_url | json_pointer |
| `surveys` | `survey_get` | `GET /surveys/{survey_id}` | read | — | json_pointer |
| `surveys` | `survey_list` | `GET /surveys` | read | next_url | json_pointer |
| `surveys` | `survey_replace` | `PUT /surveys/{survey_id}` | write | — | json_pointer |
| `surveys` | `survey_result_link_list` | `GET /surveys/{survey_id}/share_list` | read | — | json_pointer |
| `surveys` | `survey_search` | `GET /surveys/search` | read | next_url | json_pointer |
| `surveys` | `survey_update` | `PATCH /surveys/{survey_id}` | write | — | json_pointer |
| `translations` | `translation_create` | `POST /surveys/{survey_id}/languages/{language_code}` | write | — | json_pointer |
| `translations` | `translation_delete` | `DELETE /surveys/{survey_id}/languages/{language_code}` | write | — | json_pointer |
| `translations` | `translation_get` | `GET /surveys/{survey_id}/languages/{language_code}` | read | — | json_pointer |
| `translations` | `translation_list` | `GET /surveys/{survey_id}/languages` | read | next_url | json_pointer |
| `translations` | `translation_update` | `PATCH /surveys/{survey_id}/languages/{language_code}` | write | — | json_pointer |
| `users` | `user_shared_resource_list` | `GET /users/{user_id}/shared` | read | next_url | json_pointer |
| `users` | `user_workgroup_list` | `GET /users/{user_id}/workgroups` | read | next_url | json_pointer |
| `webhooks` | `webhook_delete` | `DELETE /webhooks/{webhook_id}` | write | — | json_pointer |
| `webhooks` | `webhook_get` | `GET /webhooks/{webhook_id}` | read | — | json_pointer |
| `webhooks` | `webhook_list` | `GET /webhooks` | read | next_url | json_pointer |
| `workgroups` | `organization_create` | `POST /organizations` | write | — | json_pointer |
| `workgroups` | `organization_get` | `GET /organizations/{organization_id}` | read | — | json_pointer |
| `workgroups` | `organization_list` | `GET /organizations` | read | next_url | json_pointer |
| `workgroups` | `organization_update` | `PATCH /organizations/{organization_id}` | write | — | json_pointer |
| `workgroups` | `role_list` | `GET /roles` | read | next_url | json_pointer |
| `workgroups` | `workgroup_create` | `POST /workgroups` | write | — | json_pointer |
| `workgroups` | `workgroup_delete` | `DELETE /workgroups/{workgroup_id}` | write | — | json_pointer |
| `workgroups` | `workgroup_get` | `GET /workgroups/{workgroup_id}` | read | — | json_pointer |
| `workgroups` | `workgroup_list` | `GET /workgroups` | read | next_url | json_pointer |
| `workgroups` | `workgroup_member_add` | `POST /workgroups/{workgroup_id}/members` | write | — | json_pointer |
| `workgroups` | `workgroup_member_get` | `GET /workgroups/{workgroup_id}/members/{member_id}` | read | — | json_pointer |
| `workgroups` | `workgroup_member_list` | `GET /workgroups/{workgroup_id}/members` | read | next_url | json_pointer |
| `workgroups` | `workgroup_member_remove` | `DELETE /workgroups/{workgroup_id}/members/{member_id}` | write | — | json_pointer |
| `workgroups` | `workgroup_member_update` | `PATCH /workgroups/{workgroup_id}/members/{member_id}` | write | — | json_pointer |
| `workgroups` | `workgroup_share_create` | `POST /workgroups/{workgroup_id}/shares` | write | — | json_pointer |
| `workgroups` | `workgroup_share_delete` | `DELETE /workgroups/{workgroup_id}/shares/{share_id}` | write | — | json_pointer |
| `workgroups` | `workgroup_share_get` | `GET /workgroups/{workgroup_id}/shares/{share_id}` | read | — | json_pointer |
| `workgroups` | `workgroup_share_list` | `GET /workgroups/{workgroup_id}/shares` | read | next_url | json_pointer |
| `workgroups` | `workgroup_update` | `PATCH /workgroups/{workgroup_id}` | write | — | json_pointer |

Écrites à la main et gardées : `user_whoami`.

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `DELETE /collectors/{collector_id}/responses` | efface d'un coup toutes les réponses d'un collecteur ; la suppression à l'unité est offerte | réglages |
| `GET /errors` | catalogue des codes d'erreur, sans usage métier | réglages |
| `GET /errors/{error_id}` | catalogue des codes d'erreur, sans usage métier | réglages |
| `GET /users/me` | écrite à la main (user_whoami) : utilisateur du jeton, sans son adresse électronique | réglages |
| `PATCH /groups/{group_id}/members/{member_id}` | corps non décrit par la documentation | réglages |
| `PATCH /webhooks/{webhook_id}` | reçoit et rend l'en-tête d'autorisation du destinataire | réglages |
| `POST /collectors/{collector_id}/messages/{message_id}/recipients/bulk` | résultat par destinataire dans une réponse de succès (invalids, bounced, opted_out) ; l'ajout à l'unité est offert | réglages |
| `POST /contact_lists/{contact_list_id}/contacts/bulk` | résultat par contact dans une réponse de succès (invalids, existing) ; la création à l'unité est offerte | réglages |
| `POST /contacts/bulk` | résultat par contact dans une réponse de succès (invalids, existing) ; la création à l'unité est offerte | réglages |
| `POST /surveys/{survey_id}/share` | crée une page de résultats publique, avec mot de passe : l'adresse et sa clé seraient rendues | réglages |
| `POST /webhooks` | reçoit et rend l'en-tête d'autorisation du destinataire | réglages |
| `POST /workgroups/{workgroup_id}/members/bulk` | lot dont la réponse ne dit pas le sort de chaque membre ; l'ajout à l'unité est offert | réglages |
| `POST /workgroups/{workgroup_id}/shares/bulk` | lot dont la réponse ne dit pas le sort de chaque partage ; le partage à l'unité est offert | réglages |
| `PUT /collectors/{collector_id}` | remplace tout le collecteur : sans mot de passe, jamais repris ici, la protection en place serait perdue ; PATCH est offert | réglages |
| `PUT /contact_lists/{contact_list_id}` | même effet que PATCH (le nom seul) | réglages |
| `PUT /surveys/{survey_id}/share` | modifie une page de résultats publique, mot de passe compris | réglages |
| `PUT /webhooks/{webhook_id}` | reçoit et rend l'en-tête d'autorisation du destinataire | réglages |

## Écarts depuis la génération précédente

Première génération (version `0.1.0`, spécification `v3`).

## Points à relire

- [x] `auth` : moyens bearer, oauth2_code : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai user_whoami ; « qui suis-je » user_whoami
- [x] `i18n` : clés lyxal_i18n connect.surveymonkey.name, connect.surveymonkey.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : PATCH /collectors/{collector_id} : propriétés du corps non reprises (réglages [inputs.body_omitted]) : password ; POST /surveys/{survey_id}/collectors : propriétés du corps non reprises (réglages [inputs.body_omitted]) : password ; benchmark_bundle_analyze.question_ids : liste sans explode lue comme un texte à virgules ; benchmark_bundle_list.country : règle country_code_iso2 déduite du nom ; collector_list.include : liste sans explode lue comme un texte à virgules ; collector_response_create.custom_variables : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; collector_response_create.pages[].questions[].answers[] : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; collector_response_details_get.page_ids : liste sans explode lue comme un texte à virgules ; collector_response_details_get.question_ids : liste sans explode lue comme un texte à virgules ; collector_response_details_list.collector_ids : liste sans explode lue comme un texte à virgules ; collector_response_details_list.page_ids : liste sans explode lue comme un texte à virgules ; collector_response_details_list.question_ids : liste sans explode lue comme un texte à virgules ; collector_response_replace.custom_variables : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; collector_response_replace.pages[].questions[].answers[] : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; collector_response_update.custom_variables : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; collector_response_update.pages[].questions[].answers[] : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; contact_create.custom_fields : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; contact_list_contact_create.custom_fields : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; contact_replace.custom_fields : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; contact_update.custom_fields : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; group_member_list.division_ids : liste sans explode lue comme un texte à virgules ; group_member_list.include : liste sans explode lue comme un texte à virgules ; message_create.body_html : longueur admise 1000000 (réglages [inputs.text_lengths]) ; message_create.body_text : longueur admise 200000 (réglages [inputs.text_lengths]) ; message_recipient_create.custom_fields : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; message_recipient_create.extra_fields : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; message_recipient_list.include : liste sans explode lue comme un texte à virgules ; message_replace.body_html : longueur admise 1000000 (réglages [inputs.text_lengths]) ; message_replace.body_text : longueur admise 200000 (réglages [inputs.text_lengths]) ; message_update.body_html : longueur admise 1000000 (réglages [inputs.text_lengths]) ; message_update.body_text : longueur admise 200000 (réglages [inputs.text_lengths]) ; page_rollup_list.collector_ids : liste sans explode lue comme un texte à virgules ; page_trend_list.collector_ids : liste sans explode lue comme un texte à virgules ; question_create.answers : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; question_create.display_options : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; question_create.question_bank.modifier_options : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; question_replace.answers : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; question_replace.display_options : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; question_replace.question_bank.modifier_options : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; question_rollup_get.collector_ids : liste sans explode lue comme un texte à virgules ; question_trend_get.collector_ids : liste sans explode lue comme un texte à virgules ; question_update.answers : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; question_update.display_options : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; question_update.question_bank.modifier_options : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; recipient_list.include : liste sans explode lue comme un texte à virgules ; survey_create.custom_variables : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; survey_list.include : liste sans explode lue comme un texte à virgules ; survey_replace.custom_variables : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; survey_response_details_get.page_ids : liste sans explode lue comme un texte à virgules ; survey_response_details_get.question_ids : liste sans explode lue comme un texte à virgules ; survey_response_details_list.collector_ids : liste sans explode lue comme un texte à virgules ; survey_response_details_list.page_ids : liste sans explode lue comme un texte à virgules ; survey_response_details_list.question_ids : liste sans explode lue comme un texte à virgules ; survey_response_replace.custom_variables : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; survey_response_replace.pages[].questions[].answers[] : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; survey_response_update.custom_variables : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; survey_response_update.pages[].questions[].answers[] : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; survey_rollup_list.collector_ids : liste sans explode lue comme un texte à virgules ; survey_trend_list.collector_ids : liste sans explode lue comme un texte à virgules ; survey_update.custom_variables : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; user_shared_resource_list.resource_id : liste sans explode lue comme un texte à virgules ; workgroup_create.metadata : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; workgroup_update.metadata : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects)
- [x] `license` : licence de la spécification : description écrite pour Lyxal d'après la documentation publique (faits seulement), sous la licence du crate
- [x] `output` : benchmark_bundle_analyze : réponse entière (date_end, date_start, id à côté de benchmarks) ; collector_response_details_get : réponse entière (analyze_url, collection_mode, collector_id, custom_value, custom_variables, date_created… à côté de pages) ; group_activity_list : réponse entière (sl_translate à côté de results) ; survey_details_get : réponse entière (analyze_url, buttons_text, category, collect_url, custom_variables, date_created… à côté de pages) ; survey_response_details_get : réponse entière (analyze_url, collection_mode, collector_id, custom_value, custom_variables, date_created… à côté de pages)
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 2} (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs au nom secret acceptés avec leur raison ([secrets.exceptions]) : download_url_error ; champs secrets retirés des réponses (output.redact) : authorization (1), download_url (11), edit_url (17), human_download_url (11), key (1), password (1), preview (6), remove_link (4), subscription_url (1), survey_link (4)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : collector_delete, collector_response_delete, contact_delete, contact_list_delete, message_delete, message_send, organization_update, page_delete, question_delete, recipient_delete, survey_delete, survey_replace, survey_response_delete, translation_delete, webhook_delete, workgroup_delete, workgroup_member_add, workgroup_member_remove, workgroup_member_update, workgroup_share_create, workgroup_share_delete
