# Couverture du connecteur `figma`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Figma API, version `0.47.0` (OpenAPI 3.1.0)
* Empreinte de la spécification : `sha256:490cc17e98f72b8e5eff8f3cfcf8df2e059a67d89993c607761c2e9d6234fb7f`
* Source : https://github.com/figma/rest-api-spec (openapi/openapi.yaml, version 0.47.0, lue le 2026-12-25 ; recopiée compressée)
* Licence de la spécification : MIT (Copyright 2023 Figma), recopiée dans specs/figma/LICENSE
* Version du connecteur : `0.1.0`
* Opérations : 37 générées, 22 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `analytics` | `library_component_action_list` | `GET /v1/analytics/libraries/{file_key}/component/actions` | read | cursor_param | http_status |
| `analytics` | `library_component_usage_list` | `GET /v1/analytics/libraries/{file_key}/component/usages` | read | cursor_param | http_status |
| `analytics` | `library_style_action_list` | `GET /v1/analytics/libraries/{file_key}/style/actions` | read | cursor_param | http_status |
| `analytics` | `library_style_usage_list` | `GET /v1/analytics/libraries/{file_key}/style/usages` | read | cursor_param | http_status |
| `analytics` | `library_variable_action_list` | `GET /v1/analytics/libraries/{file_key}/variable/actions` | read | cursor_param | http_status |
| `analytics` | `library_variable_usage_list` | `GET /v1/analytics/libraries/{file_key}/variable/usages` | read | cursor_param | http_status |
| `comments` | `file_comment_create` | `POST /v1/files/{file_key}/comments` | write | — | http_status |
| `comments` | `file_comment_delete` | `DELETE /v1/files/{file_key}/comments/{comment_id}` | write | — | http_status |
| `comments` | `file_comment_list` | `GET /v1/files/{file_key}/comments` | read | — | http_status |
| `comments` | `file_comment_reaction_create` | `POST /v1/files/{file_key}/comments/{comment_id}/reactions` | write | — | http_status |
| `comments` | `file_comment_reaction_delete` | `DELETE /v1/files/{file_key}/comments/{comment_id}/reactions` | write | — | http_status |
| `comments` | `file_comment_reaction_list` | `GET /v1/files/{file_key}/comments/{comment_id}/reactions` | read | cursor_param | http_status |
| `dev_resources` | `file_dev_resource_delete` | `DELETE /v1/files/{file_key}/dev_resources/{dev_resource_id}` | write | — | http_status |
| `dev_resources` | `file_dev_resource_list` | `GET /v1/files/{file_key}/dev_resources` | read | — | http_status |
| `files` | `file_get` | `GET /v1/files/{file_key}` | read | — | http_status |
| `files` | `file_meta_get` | `GET /v1/files/{file_key}/meta` | read | — | http_status |
| `files` | `file_node_get` | `GET /v1/files/{file_key}/nodes` | read | — | http_status |
| `files` | `file_version_list` | `GET /v1/files/{file_key}/versions` | read | next_url | http_status |
| `folders` | `folder_file_list` | `GET /v2/folders/{folder_id}/files` | read | — | http_status |
| `folders` | `folder_meta_get` | `GET /v2/folders/{folder_id}/meta` | read | — | http_status |
| `folders` | `subfolder_list` | `GET /v2/folders/{folder_id}/folders` | read | — | http_status |
| `folders` | `team_folder_list` | `GET /v2/teams/{team_id}/folders` | read | — | http_status |
| `libraries` | `component_get` | `GET /v1/components/{key}` | read | — | http_status |
| `libraries` | `component_set_get` | `GET /v1/component_sets/{key}` | read | — | http_status |
| `libraries` | `file_component_list` | `GET /v1/files/{file_key}/components` | read | — | http_status |
| `libraries` | `file_component_set_list` | `GET /v1/files/{file_key}/component_sets` | read | — | http_status |
| `libraries` | `file_style_list` | `GET /v1/files/{file_key}/styles` | read | — | http_status |
| `libraries` | `style_get` | `GET /v1/styles/{key}` | read | — | http_status |
| `libraries` | `team_component_list` | `GET /v1/teams/{team_id}/components` | read | cursor_param | http_status |
| `libraries` | `team_component_set_list` | `GET /v1/teams/{team_id}/component_sets` | read | cursor_param | http_status |
| `libraries` | `team_style_list` | `GET /v1/teams/{team_id}/styles` | read | cursor_param | http_status |
| `variables` | `file_variable_local_get` | `GET /v1/files/{file_key}/variables/local` | read | — | http_status |
| `variables` | `file_variable_published_get` | `GET /v1/files/{file_key}/variables/published` | read | — | http_status |
| `variables` | `file_variable_update` | `POST /v1/files/{file_key}/variables` | write | — | http_status |
| `webhooks` | `webhook_delete` | `DELETE /v2/webhooks/{webhook_id}` | write | — | http_status |
| `webhooks` | `webhook_get` | `GET /v2/webhooks/{webhook_id}` | read | — | http_status |
| `webhooks` | `webhook_list` | `GET /v2/webhooks` | read | cursor_param | http_status |

Écrites à la main et gardées : `user_whoami`.

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `GET /v1/activity_logs` | journal de l'organisation, réservé à un administrateur d'une offre Enterprise (jeton d'organisation ou portée org:activity_log_read) | réglages |
| `GET /v1/ai_usage/daily` | réservée au jeton d'organisation | réglages |
| `GET /v1/files/{file_key}/images` | rend des adresses signées d'images, lisibles par quiconque pendant 14 jours | réglages |
| `GET /v1/images/{file_key}` | rend des adresses signées d'images, lisibles par quiconque pendant 30 jours | réglages |
| `GET /v1/me` | écrite à la main (user_whoami) : seuls l'identifiant et le nom affiché de la personne sont rendus | réglages |
| `GET /v1/oembed` | code HTML d'intégration d'une adresse, sans donnée du fichier | réglages |
| `GET /v1/payments` | reçoit un jeton de paiement d'une extension (plugin_payment_token) | réglages |
| `GET /v1/projects/{project_id}/files` | dépréciée par Figma au profit de GET /v2/folders/{folder_id}/files | réglages |
| `GET /v1/projects/{project_id}/meta` | dépréciée par Figma au profit de GET /v2/folders/{folder_id}/meta | réglages |
| `GET /v1/teams/{team_id}` | réservée aux applications OAuth privées et aux jetons d'organisation | réglages |
| `GET /v1/teams/{team_id}/projects` | dépréciée par Figma au profit de GET /v2/teams/{team_id}/folders | réglages |
| `GET /v2/teams/{team_id}/webhooks` | dépréciée par Figma au profit de GET /v2/webhooks | réglages |
| `GET /v2/webhooks/{webhook_id}/requests` | rend les messages envoyés, qui portent le code de vérification (passcode) du webhook | réglages |
| `POST /v1/dev_resources` | résultat par élément : un lien refusé est rendu dans errors d'une réponse 200 | réglages |
| `POST /v1/developer_logs` | journal des jetons et des appels de l'organisation, réservé au jeton d'organisation | réglages |
| `POST /v1/files/{file_key}/duplicate` | réservée aux applications OAuth privées d'une offre Enterprise | réglages |
| `POST /v1/teams` | réservée aux applications OAuth privées d'une offre Enterprise | réglages |
| `POST /v1/teams/{team_id}/folders` | réservée aux applications OAuth privées d'une offre Enterprise | réglages |
| `POST /v1/teams/{team_id}/invites` | réservée aux applications OAuth privées d'une offre Enterprise | réglages |
| `POST /v2/webhooks` | reçoit et rend le code de vérification (passcode) du webhook | réglages |
| `PUT /v1/dev_resources` | résultat par élément : un lien refusé est rendu dans errors d'une réponse 200 | réglages |
| `PUT /v2/webhooks/{webhook_id}` | reçoit et rend le code de vérification (passcode) du webhook | réglages |

## Écarts depuis la génération précédente

Version `0.1.1` (spécification `0.47.0`) : ajouts ou modifications compatibles.
* Modifiées : `file_dev_resource_delete`

## Points à relire

- [x] `auth` : moyens api_key_header, oauth2_code : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai user_whoami ; « qui suis-je » user_whoami
- [x] `cases` : file_node_get : entrées du cas fixées par les réglages (depth, file_key, ids) ; file_variable_update : entrées du cas fixées par les réglages (variable_collections, variable_mode_values, variables)
- [x] `i18n` : clés lyxal_i18n connect.figma.name, connect.figma.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : file_comment_create.client_meta : oneOf : forme la plus large (taille sérialisée bornée) ; file_variable_update.variable_mode_values[].value : oneOf : forme la plus large (taille sérialisée bornée) ; paramètre after non repris (réglages [inputs] query_omitted) ; paramètre before non repris (réglages [inputs] query_omitted)
- [x] `license` : licence de la spécification : MIT (Copyright 2023 Figma), recopiée dans specs/figma/LICENSE
- [x] `output` : 1 succès dont la description ne dit pas le contenu, rendus tels quels sauf une page HTML (output.format any) : file_dev_resource_delete ; folder_file_list : réponse entière (name à côté de files) ; subfolder_list : réponse entière (name à côté de folders) ; team_folder_list : réponse entière (name à côté de folders)
- [x] `pagination` : file_comment_list : liste sans pagination reconnue (none) ; file_component_list : liste sans pagination reconnue (none) ; file_component_set_list : liste sans pagination reconnue (none) ; file_dev_resource_list : liste sans pagination reconnue (none) ; file_style_list : liste sans pagination reconnue (none)
- [x] `rate_limit` : débit déclaré : {"burst": 5, "level": "connection", "per_second": 1} (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs secrets retirés des réponses (output.redact) : endpoint (3), img_url (14), passcode (3), thumbnailUrl (2), thumbnail_url (14)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : file_comment_delete, file_comment_reaction_delete, file_dev_resource_delete, file_variable_update, webhook_delete
