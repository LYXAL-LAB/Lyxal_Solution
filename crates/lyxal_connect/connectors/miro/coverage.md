# Couverture du connecteur `miro`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Miro Developer Platform, version `v2.0` (OpenAPI 3.0.1)
* Empreinte de la spécification : `sha256:f0e17b5b43c92ff2d85c7fbe9a84301e39df1d3c14e6738cd939a6d7142f44dd`
* Source : non notée
* Licence de la spécification : aucune licence déclarée par la description : non recopiée dans le dépôt (sha256 f0e17b5b43c92ff2d85c7fbe9a84301e39df1d3c14e6738cd939a6d7142f44dd, relevée en décembre 2026), lue pour les noms, chemins et schémas
* Version du connecteur : `0.1.0`
* Opérations : 72 générées, 125 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `boards` | `board_copy` | `PUT /v2/boards` | write | — | json_pointer |
| `boards` | `board_create` | `POST /v2/boards` | write | — | json_pointer |
| `boards` | `board_delete` | `DELETE /v2/boards/{board_id}` | write | — | json_pointer |
| `boards` | `board_get` | `GET /v2/boards/{board_id}` | read | — | json_pointer |
| `boards` | `board_list` | `GET /v2/boards` | read | offset_limit | json_pointer |
| `boards` | `board_member_add` | `POST /v2/boards/{board_id}/members` | write | — | json_pointer |
| `boards` | `board_member_get` | `GET /v2/boards/{board_id}/members/{board_member_id}` | read | — | json_pointer |
| `boards` | `board_member_list` | `GET /v2/boards/{board_id}/members` | read | offset_limit | json_pointer |
| `boards` | `board_member_remove` | `DELETE /v2/boards/{board_id}/members/{board_member_id}` | write | — | json_pointer |
| `boards` | `board_member_update` | `PATCH /v2/boards/{board_id}/members/{board_member_id}` | write | — | json_pointer |
| `boards` | `board_update` | `PATCH /v2/boards/{board_id}` | write | — | json_pointer |
| `cards` | `board_app_card_create` | `POST /v2/boards/{board_id}/app_cards` | write | — | json_pointer |
| `cards` | `board_app_card_delete` | `DELETE /v2/boards/{board_id}/app_cards/{item_id}` | write | — | json_pointer |
| `cards` | `board_app_card_get` | `GET /v2/boards/{board_id}/app_cards/{item_id}` | read | — | json_pointer |
| `cards` | `board_app_card_update` | `PATCH /v2/boards/{board_id}/app_cards/{item_id}` | write | — | json_pointer |
| `cards` | `board_card_create` | `POST /v2/boards/{board_id}/cards` | write | — | json_pointer |
| `cards` | `board_card_delete` | `DELETE /v2/boards/{board_id}/cards/{item_id}` | write | — | json_pointer |
| `cards` | `board_card_get` | `GET /v2/boards/{board_id}/cards/{item_id}` | read | — | json_pointer |
| `cards` | `board_card_update` | `PATCH /v2/boards/{board_id}/cards/{item_id}` | write | — | json_pointer |
| `connectors` | `board_connector_create` | `POST /v2/boards/{board_id}/connectors` | write | — | json_pointer |
| `connectors` | `board_connector_delete` | `DELETE /v2/boards/{board_id}/connectors/{connector_id}` | write | — | json_pointer |
| `connectors` | `board_connector_get` | `GET /v2/boards/{board_id}/connectors/{connector_id}` | read | — | json_pointer |
| `connectors` | `board_connector_list` | `GET /v2/boards/{board_id}/connectors` | read | cursor_param | json_pointer |
| `connectors` | `board_connector_update` | `PATCH /v2/boards/{board_id}/connectors/{connector_id}` | write | — | json_pointer |
| `content` | `board_doc_create` | `POST /v2/boards/{board_id}/docs` | write | — | json_pointer |
| `content` | `board_doc_delete` | `DELETE /v2/boards/{board_id}/docs/{item_id}` | write | — | json_pointer |
| `content` | `board_doc_get` | `GET /v2/boards/{board_id}/docs/{item_id}` | read | — | json_pointer |
| `content` | `board_shape_create` | `POST /v2/boards/{board_id}/shapes` | write | — | json_pointer |
| `content` | `board_shape_delete` | `DELETE /v2/boards/{board_id}/shapes/{item_id}` | write | — | json_pointer |
| `content` | `board_shape_get` | `GET /v2/boards/{board_id}/shapes/{item_id}` | read | — | json_pointer |
| `content` | `board_shape_update` | `PATCH /v2/boards/{board_id}/shapes/{item_id}` | write | — | json_pointer |
| `content` | `board_sticky_note_create` | `POST /v2/boards/{board_id}/sticky_notes` | write | — | json_pointer |
| `content` | `board_sticky_note_delete` | `DELETE /v2/boards/{board_id}/sticky_notes/{item_id}` | write | — | json_pointer |
| `content` | `board_sticky_note_get` | `GET /v2/boards/{board_id}/sticky_notes/{item_id}` | read | — | json_pointer |
| `content` | `board_sticky_note_update` | `PATCH /v2/boards/{board_id}/sticky_notes/{item_id}` | write | — | json_pointer |
| `content` | `board_text_create` | `POST /v2/boards/{board_id}/texts` | write | — | json_pointer |
| `content` | `board_text_delete` | `DELETE /v2/boards/{board_id}/texts/{item_id}` | write | — | json_pointer |
| `content` | `board_text_get` | `GET /v2/boards/{board_id}/texts/{item_id}` | read | — | json_pointer |
| `content` | `board_text_update` | `PATCH /v2/boards/{board_id}/texts/{item_id}` | write | — | json_pointer |
| `groups` | `board_frame_create` | `POST /v2/boards/{board_id}/frames` | write | — | json_pointer |
| `groups` | `board_frame_delete` | `DELETE /v2/boards/{board_id}/frames/{item_id}` | write | — | json_pointer |
| `groups` | `board_frame_get` | `GET /v2/boards/{board_id}/frames/{item_id}` | read | — | json_pointer |
| `groups` | `board_frame_update` | `PATCH /v2/boards/{board_id}/frames/{item_id}` | write | — | json_pointer |
| `groups` | `board_group_create` | `POST /v2/boards/{board_id}/groups` | write | — | json_pointer |
| `groups` | `board_group_get` | `GET /v2/boards/{board_id}/groups/{group_id}` | read | — | json_pointer |
| `groups` | `board_group_item_list` | `GET /v2/boards/{board_id}/groups/items` | read | — | json_pointer |
| `groups` | `board_group_list` | `GET /v2/boards/{board_id}/groups` | read | cursor_param | json_pointer |
| `groups` | `board_group_ungroup` | `DELETE /v2/boards/{board_id}/groups/{group_id}` | write | — | json_pointer |
| `groups` | `board_group_update` | `PUT /v2/boards/{board_id}/groups/{group_id}` | write | — | json_pointer |
| `items` | `board_item_bulk_create` | `POST /v2/boards/{board_id}/items/bulk` | write | — | json_pointer |
| `items` | `board_item_delete` | `DELETE /v2/boards/{board_id}/items/{item_id}` | write | — | json_pointer |
| `items` | `board_item_get` | `GET /v2/boards/{board_id}/items/{item_id}` | read | — | json_pointer |
| `items` | `board_item_list` | `GET /v2/boards/{board_id}/items` | read | cursor_param | json_pointer |
| `items` | `board_item_move` | `PATCH /v2/boards/{board_id}/items/{item_id}` | write | — | json_pointer |
| `media` | `board_document_create` | `POST /v2/boards/{board_id}/documents` | write | — | json_pointer |
| `media` | `board_document_delete` | `DELETE /v2/boards/{board_id}/documents/{item_id}` | write | — | json_pointer |
| `media` | `board_document_get` | `GET /v2/boards/{board_id}/documents/{item_id}` | read | — | json_pointer |
| `media` | `board_document_update` | `PATCH /v2/boards/{board_id}/documents/{item_id}` | write | — | json_pointer |
| `media` | `board_embed_create` | `POST /v2/boards/{board_id}/embeds` | write | — | json_pointer |
| `media` | `board_embed_delete` | `DELETE /v2/boards/{board_id}/embeds/{item_id}` | write | — | json_pointer |
| `media` | `board_embed_get` | `GET /v2/boards/{board_id}/embeds/{item_id}` | read | — | json_pointer |
| `media` | `board_embed_update` | `PATCH /v2/boards/{board_id}/embeds/{item_id}` | write | — | json_pointer |
| `media` | `board_image_create` | `POST /v2/boards/{board_id}/images` | write | — | json_pointer |
| `media` | `board_image_delete` | `DELETE /v2/boards/{board_id}/images/{item_id}` | write | — | json_pointer |
| `media` | `board_image_get` | `GET /v2/boards/{board_id}/images/{item_id}` | read | — | json_pointer |
| `media` | `board_image_update` | `PATCH /v2/boards/{board_id}/images/{item_id}` | write | — | json_pointer |
| `tags` | `board_item_tag_list` | `GET /v2/boards/{board_id}/items/{item_id}/tags` | read | — | json_pointer |
| `tags` | `board_tag_create` | `POST /v2/boards/{board_id}/tags` | write | — | json_pointer |
| `tags` | `board_tag_delete` | `DELETE /v2/boards/{board_id}/tags/{tag_id}` | write | — | json_pointer |
| `tags` | `board_tag_get` | `GET /v2/boards/{board_id}/tags/{tag_id}` | read | — | json_pointer |
| `tags` | `board_tag_list` | `GET /v2/boards/{board_id}/tags` | read | offset_limit | json_pointer |
| `tags` | `board_tag_update` | `PATCH /v2/boards/{board_id}/tags/{tag_id}` | write | — | json_pointer |

Écrites à la main et gardées : `board_changes`, `board_document_upload`, `board_frame_item_list`, `board_image_upload`, `board_item_tag_add`, `board_item_tag_remove`, `board_tag_item_list`, `token_whoami`.

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `DELETE /v2/boards/{board_id_PlatformTags}/items/{item_id}` | écrite à la main : board_item_tag_remove | réglages |
| `DELETE /v2/boards/{board_id}/groups/{group_id}?` | même appel que board_group_ungroup avec delete_items à vrai | réglages |
| `GET /v1/oauth-token` | contexte du jeton : token_whoami (écrite à la main) | réglages |
| `GET /v2/boards/{board_id_PlatformContainers}/items` | écrite à la main : board_frame_item_list | réglages |
| `GET /v2/boards/{board_id_PlatformTags}/items` | écrite à la main : board_tag_item_list | réglages |
| `PATCH /v2/boards/{board_id_PlatformFileUpload}/documents/{item_id}` | remplacement d'un fichier : supprimer l'élément puis board_document_upload | réglages |
| `PATCH /v2/boards/{board_id_PlatformFileUpload}/images/{item_id}` | remplacement d'un fichier : supprimer l'élément puis board_image_upload | réglages |
| `POST /v2/boards/{board_id_PlatformFileUpload}/documents` | écrite à la main : board_document_upload | réglages |
| `POST /v2/boards/{board_id_PlatformFileUpload}/images` | écrite à la main : board_image_upload | réglages |
| `POST /v2/boards/{board_id_PlatformTags}/items/{item_id}` | écrite à la main : board_item_tag_add | réglages |
| `POST /v2/boards/{board_id_Platformcreateitemsinbulkusingfilefromdevice}/items/bulk` | plusieurs fichiers dans un envoi, que l'encodeur multipart n'offre pas (un fichier) : board_image_upload, board_document_upload | réglages |

Hors du périmètre retenu (`[scope]` des réglages), par raison :

| Raison | Opérations |
| :--- | ---: |
| administration de l'organisation, réservée à un administrateur de l'offre Enterprise | 79 |
| version d'essai du fournisseur, sans engagement de stabilité | 19 |
| SCIM : autre hôte (miro.com/api/v1/scim) et autre jeton, réservé à l'offre Enterprise | 14 |
| révocation du jeton : faite dans Miro, en retirant l'application | 2 |

## Écarts depuis la génération précédente

Version `0.1.1` (spécification `v2.0`) : ajouts ou modifications compatibles.
* Ajoutées : `board_app_card_create`, `board_app_card_delete`, `board_app_card_get`, `board_app_card_update`, `board_card_create`, `board_card_delete`, `board_card_get`, `board_card_update`, `board_connector_create`, `board_connector_delete`, `board_connector_get`, `board_connector_list`, `board_connector_update`, `board_copy`, `board_create`, `board_delete`, `board_doc_create`, `board_doc_delete`, `board_doc_get`, `board_document_create`, `board_document_delete`, `board_document_get`, `board_document_update`, `board_embed_create`, `board_embed_delete`, `board_embed_get`, `board_embed_update`, `board_frame_create`, `board_frame_delete`, `board_frame_get`, `board_frame_update`, `board_get`, `board_group_create`, `board_group_get`, `board_group_item_list`, `board_group_list`, `board_group_ungroup`, `board_group_update`, `board_image_create`, `board_image_delete`, `board_image_get`, `board_image_update`, `board_item_bulk_create`, `board_item_delete`, `board_item_get`, `board_item_list`, `board_item_move`, `board_item_tag_list`, `board_list`, `board_member_add`, `board_member_get`, `board_member_list`, `board_member_remove`, `board_member_update`, `board_shape_create`, `board_shape_delete`, `board_shape_get`, `board_shape_update`, `board_sticky_note_create`, `board_sticky_note_delete`, `board_sticky_note_get`, `board_sticky_note_update`, `board_tag_create`, `board_tag_delete`, `board_tag_get`, `board_tag_list`, `board_tag_update`, `board_text_create`, `board_text_delete`, `board_text_get`, `board_text_update`, `board_update`

## Points à relire

- [x] `auth` : moyens oauth2_code, bearer : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai token_whoami ; « qui suis-je » token_whoami
- [x] `cases` : board_group_get : exemple du paramètre group_id contraire à son schéma, écarté ; board_group_ungroup : exemple du paramètre group_id contraire à son schéma, écarté ; board_group_update : exemple du paramètre group_id contraire à son schéma, écarté
- [x] `i18n` : clés lyxal_i18n connect.miro.name, connect.miro.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : board_connector_list.limit : texte de la spécification lu comme un entier (réglages [inputs] integers) ; board_doc_create.data.content : longueur admise 100000 (réglages [inputs.text_lengths]) ; board_item_bulk_create.body[].data : oneOf : forme la plus large (taille sérialisée bornée) ; board_item_bulk_create.body[].style : oneOf : forme la plus large (taille sérialisée bornée) ; board_item_list.limit : texte de la spécification lu comme un entier (réglages [inputs] integers) ; board_list.limit : texte de la spécification lu comme un entier (réglages [inputs] integers) ; board_list.offset : texte de la spécification lu comme un entier (réglages [inputs] integers) ; board_member_list.limit : texte de la spécification lu comme un entier (réglages [inputs] integers) ; board_member_list.offset : texte de la spécification lu comme un entier (réglages [inputs] integers) ; board_shape_create.data.content : longueur admise 100000 (réglages [inputs.text_lengths]) ; board_shape_update.data.content : longueur admise 100000 (réglages [inputs.text_lengths]) ; board_sticky_note_create.data.content : longueur admise 100000 (réglages [inputs.text_lengths]) ; board_sticky_note_update.data.content : longueur admise 100000 (réglages [inputs.text_lengths]) ; board_tag_list.limit : texte de la spécification lu comme un entier (réglages [inputs] integers) ; board_tag_list.offset : texte de la spécification lu comme un entier (réglages [inputs] integers) ; board_text_create.data.content : longueur admise 100000 (réglages [inputs.text_lengths]) ; board_text_update.data.content : longueur admise 100000 (réglages [inputs.text_lengths])
- [x] `license` : licence de la spécification : aucune licence déclarée par la description : non recopiée dans le dépôt (sha256 f0e17b5b43c92ff2d85c7fbe9a84301e39df1d3c14e6738cd939a6d7142f44dd, relevée en décembre 2026), lue pour les noms, chemins et schémas
- [x] `pagination` : board_item_tag_list : liste sans pagination reconnue (none)
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 5} (documentation du service) et limites des réponses (4 Mio)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : board_app_card_delete, board_card_delete, board_connector_delete, board_delete, board_doc_delete, board_document_delete, board_embed_delete, board_frame_delete, board_group_ungroup, board_image_delete, board_item_delete, board_member_add, board_member_remove, board_member_update, board_shape_delete, board_sticky_note_delete, board_tag_delete, board_text_delete, board_update
