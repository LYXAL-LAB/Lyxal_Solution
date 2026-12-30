# Couverture du connecteur `kizeo_forms`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Kizeo Forms, version `2026-12-30` (OpenAPI 3.1.0)
* Empreinte de la spécification : `sha256:2db5f2891dee6134ac6f9b893f71205ee6b2356943dfb748463b7208ba2d84ee`
* Source : https://kizeo.github.io/kizeo-forms-documentations/docs/en/restv3 et https://forms.kizeo.com/rest/v3/doc (documentation publique lue le 2026-12-30 : description écrite d'après elle)
* Licence de la spécification : description écrite pour Lyxal d'après la documentation publique (faits seulement), sous la licence du crate
* Version du connecteur : `0.1.0`
* Opérations : 48 générées, 1 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `data` | `form_data_get` | `GET /v3/forms/{form_id}/data/{data_id}` | read | — | http_status |
| `data` | `form_data_mark_read` | `POST /v3/forms/{form_id}/markasreadbyaction/{action}` | write | — | success_code |
| `data` | `form_data_mark_unread` | `POST /v3/forms/{form_id}/markasunreadbyaction/{action}` | write | — | success_code |
| `data` | `form_data_push` | `POST /v3/forms/{form_id}/push` | write | — | http_status |
| `data` | `form_data_search` | `POST /v3/forms/{form_id}/data/advanced` | write | — | http_status |
| `data` | `form_data_unread_list` | `GET /v3/forms/{form_id}/data/unread/{action}/{limit}` | read | — | http_status |
| `data` | `pushed_data_list` | `GET /v3/forms/push/inbox` | read | — | http_status |
| `exports` | `export_list` | `GET /v3/forms/{form_id}/exports` | read | — | http_status |
| `exports` | `form_data_export_download` | `GET /v3/forms/{form_id}/data/{data_id}/exports/{export_id}` | read | — | http_status |
| `exports` | `form_data_export_pdf_download` | `GET /v3/forms/{form_id}/data/{data_id}/exports/{export_id}/pdf` | read | — | http_status |
| `exports` | `form_data_media_download` | `GET /v3/forms/{form_id}/data/{data_id}/medias/{media_name}` | read | — | http_status |
| `exports` | `form_data_pdf_download` | `GET /v3/forms/{form_id}/data/{data_id}/pdf` | read | — | http_status |
| `exports` | `form_data_picture_download` | `GET /v3/forms/{form_id}/data/{data_id}/form_pictures/{media_name}` | read | — | http_status |
| `exports` | `multiple_data_csv_custom_download` | `POST /v3/forms/{form_id}/data/multiple/csv_custom` | write | — | http_status |
| `exports` | `multiple_data_csv_download` | `POST /v3/forms/{form_id}/data/multiple/csv` | write | — | http_status |
| `exports` | `multiple_data_excel_custom_download` | `POST /v3/forms/{form_id}/data/multiple/excel_custom` | write | — | http_status |
| `exports` | `multiple_data_excel_download` | `POST /v3/forms/{form_id}/data/multiple/excel` | write | — | http_status |
| `exports` | `multiple_data_export_pdf_download` | `POST /v3/forms/{form_id}/multiple_data/exports/{export_id}/pdf` | write | — | http_status |
| `forms` | `form_get` | `GET /v3/forms/{form_id}` | read | — | http_status |
| `forms` | `form_list` | `GET /v3/forms` | read | — | http_status |
| `groups` | `group_create` | `POST /v3/group` | write | — | success_code |
| `groups` | `group_delete` | `DELETE /v3/group/{group_id}` | write | — | http_status |
| `groups` | `group_get` | `GET /v3/group/{group_id}` | read | — | http_status |
| `groups` | `group_leader_add` | `POST /v3/group/{group_id}/leader/{leader_id}` | write | — | http_status |
| `groups` | `group_leader_add_many` | `POST /v3/group/{group_id}/leaders` | write | — | http_status |
| `groups` | `group_leader_list` | `GET /v3/group/{group_id}/leaders` | read | — | http_status |
| `groups` | `group_leader_remove` | `DELETE /v3/group/{group_id}/leader/{leader_id}` | write | — | http_status |
| `groups` | `group_list` | `GET /v3/groups` | read | — | http_status |
| `groups` | `group_ordered_list` | `GET /v3/groups/ordered` | read | — | http_status |
| `groups` | `group_update` | `PUT /v3/group/{group_id}` | write | — | http_status |
| `groups` | `group_user_add` | `POST /v3/group/{group_id}/user/{user_id}` | write | — | http_status |
| `groups` | `group_user_add_many` | `POST /v3/group/{group_id}/users` | write | — | success_code |
| `groups` | `group_user_list` | `GET /v3/group/{group_id}/users` | read | — | http_status |
| `groups` | `group_user_remove` | `DELETE /v3/group/{group_id}/user/{user_id}` | write | — | http_status |
| `lists` | `list_complete_get` | `GET /v3/lists/{list_id}/complete` | read | — | http_status |
| `lists` | `list_definition_get` | `GET /public/v4/lists/{list_id}/definition` | read | — | http_status |
| `lists` | `list_get` | `GET /v3/lists/{list_id}` | read | — | http_status |
| `lists` | `list_item_create` | `POST /public/v4/lists/{list_id}/items` | write | — | http_status |
| `lists` | `list_item_delete` | `DELETE /public/v4/lists/{list_id}/items/{item_id}` | write | — | http_status |
| `lists` | `list_item_get` | `GET /public/v4/lists/{list_id}/items/{item_id}` | read | — | http_status |
| `lists` | `list_item_list` | `GET /public/v4/lists/{list_id}/items` | read | offset_limit | http_status |
| `lists` | `list_item_update` | `PATCH /public/v4/lists/{list_id}/items/{item_id}` | write | — | http_status |
| `lists` | `list_item_update_many` | `PATCH /public/v4/lists/{list_id}/items` | write | — | http_status |
| `lists` | `list_items_replace` | `PUT /v3/lists/{list_id}` | write | — | http_status |
| `lists` | `list_list` | `GET /v3/lists` | read | — | http_status |
| `users` | `user_delete` | `DELETE /v3/users/{user_id}` | write | — | success_code |
| `users` | `user_list` | `GET /v3/users` | read | — | http_status |
| `users` | `user_update` | `PUT /v3/users/{user_id}` | write | — | success_code |

Écrites à la main et gardées : `form_data_changes`, `user_whoami`.

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `POST /v3/users` | exige le mot de passe de l'utilisateur : création dans Kizeo Forms | réglages |

## Écarts depuis la génération précédente

Version `0.1.1` (spécification `2026-12-30`) : ajouts ou modifications compatibles.
* Modifiées : `list_item_list`

## Points à relire

- [x] `auth` : moyens bearer : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai user_whoami ; « qui suis-je » user_whoami
- [x] `i18n` : clés lyxal_i18n connect.kizeo_forms.name, connect.kizeo_forms.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : PUT /v3/users/{user_id} : propriétés du corps non reprises (réglages [inputs.body_omitted]) : password
- [x] `license` : licence de la spécification : description écrite pour Lyxal d'après la documentation publique (faits seulement), sous la licence du crate
- [x] `output` : form_data_export_download : réponse binaire, rendue { size, content_type, content_base64 } ; form_data_export_pdf_download : réponse binaire, rendue { size, content_type, content_base64 } ; form_data_media_download : réponse binaire, rendue { size, content_type, content_base64 } ; form_data_pdf_download : réponse binaire, rendue { size, content_type, content_base64 } ; form_data_picture_download : réponse binaire, rendue { size, content_type, content_base64 } ; multiple_data_csv_custom_download : réponse binaire, rendue { size, content_type, content_base64 } ; multiple_data_csv_download : réponse binaire, rendue { size, content_type, content_base64 } ; multiple_data_excel_custom_download : réponse binaire, rendue { size, content_type, content_base64 } ; multiple_data_excel_download : réponse binaire, rendue { size, content_type, content_base64 } ; multiple_data_export_pdf_download : réponse binaire, rendue { size, content_type, content_base64 } ; pushed_data_list : réponse entière (status à côté de data)
- [x] `pagination` : export_list : liste sans pagination reconnue (none) ; form_get : liste sans pagination reconnue (none) ; form_list : liste sans pagination reconnue (none) ; group_leader_list : liste sans pagination reconnue (none) ; group_list : liste sans pagination reconnue (none) ; group_ordered_list : liste sans pagination reconnue (none) ; group_user_list : liste sans pagination reconnue (none) ; list_complete_get : liste sans pagination reconnue (none) ; list_get : liste sans pagination reconnue (none) ; list_list : liste sans pagination reconnue (none) ; user_list : liste sans pagination reconnue (none)
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 2} (documentation du service) et limites des réponses (4 Mio)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : group_delete, group_leader_remove, group_user_remove, list_item_delete, user_delete
