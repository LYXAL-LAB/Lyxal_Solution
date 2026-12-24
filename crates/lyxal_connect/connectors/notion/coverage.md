# Couverture du connecteur `notion`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Notion API, version `1.0.0` (OpenAPI 3.1.0)
* Empreinte de la spécification : `sha256:480cbe57a4539cdfd28058c6052e88ee307de19477cd7d158a3921262f4a8377`
* Source : https://developers.notion.com/openapi.json (téléchargée le 2026-12-05, non recopiée)
* Licence de la spécification : aucune licence déclarée par la description (conditions d'utilisation de Notion seulement) : non recopiée dans le dépôt, lue pour les noms, chemins et schémas
* Version du connecteur : `0.1.0`
* Opérations : 60 générées, 8 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `agent_skills` | `skill_plugin_list` | `GET /v1/ai/plugins` | read | cursor_param | json_pointer |
| `agents` | `agent_batch` | `POST /v1/agents/batch` | write | — | json_pointer |
| `agents` | `agent_credit_limit_update` | `PATCH /v1/agents/{agent_id}/credit_limit` | write | — | json_pointer |
| `agents` | `agent_delete` | `DELETE /v1/agents/{agent_id}` | write | — | json_pointer |
| `agents` | `agent_get` | `GET /v1/agents/{agent_id}` | read | — | json_pointer |
| `agents` | `agent_insights_get` | `GET /v1/agents/{agent_id}/insights` | read | — | json_pointer |
| `agents` | `agent_query` | `POST /v1/agents/query` | read | body_cursor | json_pointer |
| `agents` | `agent_update` | `PATCH /v1/agents/{agent_id}` | write | — | json_pointer |
| `async_tasks` | `async_task_get` | `GET /v1/async_tasks/{task_id}` | read | — | json_pointer |
| `blocks` | `block_children_append` | `PATCH /v1/blocks/{block_id}/children` | write | — | json_pointer |
| `blocks` | `block_children_list` | `GET /v1/blocks/{block_id}/children` | read | cursor_param | json_pointer |
| `blocks` | `block_delete` | `DELETE /v1/blocks/{block_id}` | write | — | json_pointer |
| `blocks` | `block_get` | `GET /v1/blocks/{block_id}` | read | — | json_pointer |
| `blocks` | `block_update` | `PATCH /v1/blocks/{block_id}` | write | — | json_pointer |
| `comments` | `comment_create` | `POST /v1/comments` | write | — | json_pointer |
| `comments` | `comment_delete` | `DELETE /v1/comments/{comment_id}` | write | — | json_pointer |
| `comments` | `comment_get` | `GET /v1/comments/{comment_id}` | read | — | json_pointer |
| `comments` | `comment_list` | `GET /v1/comments` | read | cursor_param | json_pointer |
| `comments` | `comment_update` | `PATCH /v1/comments/{comment_id}` | write | — | json_pointer |
| `custom_emojis` | `custom_emoji_list` | `GET /v1/custom_emojis` | read | cursor_param | json_pointer |
| `data_sources` | `data_source_create` | `POST /v1/data_sources` | write | — | json_pointer |
| `data_sources` | `data_source_get` | `GET /v1/data_sources/{data_source_id}` | read | — | json_pointer |
| `data_sources` | `data_source_query` | `POST /v1/data_sources/{data_source_id}/query` | read | body_cursor | json_pointer |
| `data_sources` | `data_source_template_list` | `GET /v1/data_sources/{data_source_id}/templates` | read | cursor_param | json_pointer |
| `data_sources` | `data_source_update` | `PATCH /v1/data_sources/{data_source_id}` | write | — | json_pointer |
| `databases` | `database_create` | `POST /v1/databases` | write | — | json_pointer |
| `databases` | `database_get` | `GET /v1/databases/{database_id}` | read | — | json_pointer |
| `databases` | `database_update` | `PATCH /v1/databases/{database_id}` | write | — | json_pointer |
| `file_uploads` | `file_upload_complete` | `POST /v1/file_uploads/{file_upload_id}/complete` | write | — | json_pointer |
| `file_uploads` | `file_upload_create` | `POST /v1/file_uploads` | write | — | json_pointer |
| `file_uploads` | `file_upload_get` | `GET /v1/file_uploads/{file_upload_id}` | read | — | json_pointer |
| `file_uploads` | `file_upload_list` | `GET /v1/file_uploads` | read | cursor_param | json_pointer |
| `meeting_notes` | `meeting_note_block_create` | `POST /v1/blocks/meeting_notes` | write | — | json_pointer |
| `meeting_notes` | `meeting_note_block_query` | `POST /v1/blocks/meeting_notes/query` | read | body_cursor | json_pointer |
| `meeting_notes` | `meeting_note_create` | `POST /v1/meeting_notes` | write | — | json_pointer |
| `meeting_notes` | `meeting_note_update` | `PATCH /v1/meeting_notes/{meeting_note_id}` | write | — | json_pointer |
| `pages` | `page_create` | `POST /v1/pages` | write | — | json_pointer |
| `pages` | `page_get` | `GET /v1/pages/{page_id}` | read | — | json_pointer |
| `pages` | `page_markdown_get` | `GET /v1/pages/{page_id}/markdown` | read | — | json_pointer |
| `pages` | `page_markdown_update` | `PATCH /v1/pages/{page_id}/markdown` | write | — | json_pointer |
| `pages` | `page_move` | `POST /v1/pages/{page_id}/move` | write | — | json_pointer |
| `pages` | `page_property_get` | `GET /v1/pages/{page_id}/properties/{property_id}` | read | — | json_pointer |
| `pages` | `page_update` | `PATCH /v1/pages/{page_id}` | write | — | json_pointer |
| `search` | `search` | `POST /v1/search` | read | body_cursor | json_pointer |
| `sessions` | `session_cancel` | `POST /v1/sessions/{session_id}/cancel` | write | — | json_pointer |
| `sessions` | `session_event_query` | `POST /v1/sessions/{session_id}/events/query` | read | body_cursor | json_pointer |
| `sessions` | `session_get` | `GET /v1/sessions/{session_id}` | read | — | json_pointer |
| `sessions` | `session_message_send` | `POST /v1/sessions` | write | — | json_pointer |
| `sessions` | `session_query` | `POST /v1/sessions/query` | read | body_cursor | json_pointer |
| `users` | `user_get` | `GET /v1/users/{user_id}` | read | — | json_pointer |
| `users` | `user_list` | `GET /v1/users` | read | cursor_param | json_pointer |
| `users` | `user_me` | `GET /v1/users/me` | read | — | json_pointer |
| `views` | `view_create` | `POST /v1/views` | write | — | json_pointer |
| `views` | `view_delete` | `DELETE /v1/views/{view_id}` | write | — | json_pointer |
| `views` | `view_get` | `GET /v1/views/{view_id}` | read | — | json_pointer |
| `views` | `view_list` | `GET /v1/views` | read | cursor_param | json_pointer |
| `views` | `view_query_create` | `POST /v1/views/{view_id}/queries` | write | — | json_pointer |
| `views` | `view_query_delete` | `DELETE /v1/views/{view_id}/queries/{query_id}` | write | — | json_pointer |
| `views` | `view_query_get` | `GET /v1/views/{view_id}/queries/{query_id}` | read | — | json_pointer |
| `views` | `view_update` | `PATCH /v1/views/{view_id}` | write | — | json_pointer |

Écrites à la main et gardées : `data_source_changes`, `file_upload_send`, `page_changes`, `skill_upload`, `workspace_whoami`.

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `GET /v1/ai/plugins/{id}` | adresse signée à durée courte, seul contenu utile de la réponse : un secret ne passe jamais par une opération déclarée (téléchargement ou téléversement par Rust à venir) | réglages |
| `GET /v1/ai/skills/{id}` | adresse signée à durée courte, seul contenu utile de la réponse : un secret ne passe jamais par une opération déclarée (téléchargement ou téléversement par Rust à venir) | réglages |
| `PATCH /v1/agents/{agent_id}/status` | dépréciée par la spécification : remplacée par agent_update (champ status) | réglages |
| `POST /v1/ai/skills/{id}/upload` | écrite à la main (skill_upload) : archive envoyée par l'encodeur multipart_form_data (corps de 4 Mio au plus) | réglages |
| `POST /v1/file_uploads/{file_upload_id}/send` | écrite à la main (file_upload_send) : corps multipart/form-data par l'encodeur multipart_form_data, envoi en une partie seulement (corps de 4 Mio au plus, parties de Notion de 5 Mio au moins) | réglages |
| `POST /v1/oauth/introspect` | introspection du jeton : authentification Basic du client, réservée à l'intégration elle-même | réglages |
| `POST /v1/oauth/revoke` | révocation du jeton : cycle de vie de la connexion (Rust), authentification Basic du client | réglages |
| `POST /v1/oauth/token` | échange du code et renouvellement : faits par le parcours OAuth de lyxal_connect (Rust), authentification Basic du client, jamais une opération | réglages |

## Écarts depuis la génération précédente

Première génération (version `0.1.0`, spécification `1.0.0`).

## Points à relire

- [x] `auth` : moyens bearer, oauth2_code : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai user_me ; « qui suis-je » workspace_whoami
- [x] `core` : règle manquante du Core (signalée au CTO, non ajoutée) : uuid en texte (la règle uuid du Core n'accepte qu'un UUID natif) : remplacé par regex
- [x] `effects` : POST /v1/agents/query : effet read imposé par les réglages ; POST /v1/blocks/meeting_notes/query : effet read imposé par les réglages ; POST /v1/data_sources/{data_source_id}/query : effet read imposé par les réglages ; POST /v1/search : effet read imposé par les réglages ; POST /v1/sessions/query : effet read imposé par les réglages ; POST /v1/sessions/{session_id}/events/query : effet read imposé par les réglages
- [x] `i18n` : clés lyxal_i18n connect.notion.name, connect.notion.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : agent_credit_limit_update.agent_id : anyOf : première forme retenue ; agent_delete.agent_id : anyOf : première forme retenue ; agent_get.agent_id : anyOf : première forme retenue ; agent_insights_get.agent_id : anyOf : première forme retenue ; agent_query.filter : oneOf : forme la plus large (taille sérialisée bornée) ; agent_update.agent_id : anyOf : première forme retenue ; agent_update.model : oneOf : forme la plus large (taille sérialisée bornée) ; block_children_append.position : anyOf : forme la plus large (taille sérialisée bornée) ; comment_create.display_name : oneOf : forme la plus large (taille sérialisée bornée) ; data_source_query.filter : anyOf : forme la plus large (taille sérialisée bornée) ; database_create.cover : oneOf : forme la plus large (taille sérialisée bornée) ; database_create.icon : oneOf : forme la plus large (taille sérialisée bornée) ; database_create.parent : oneOf : forme la plus large (taille sérialisée bornée) ; database_update.cover : oneOf : forme la plus large (taille sérialisée bornée) ; database_update.icon : oneOf : forme la plus large (taille sérialisée bornée) ; database_update.parent : oneOf : forme la plus large (taille sérialisée bornée) ; meeting_note_create.parent : oneOf : forme la plus large (taille sérialisée bornée) ; page_create.parent : anyOf : forme la plus large (taille sérialisée bornée) ; page_create.position : anyOf : forme la plus large (taille sérialisée bornée) ; page_create.template : anyOf : forme la plus large (taille sérialisée bornée) ; page_move.parent : oneOf : forme la plus large (taille sérialisée bornée) ; page_update.template : anyOf : forme la plus large (taille sérialisée bornée) ; search.filter : anyOf : forme la plus large (taille sérialisée bornée) ; search.sort : anyOf : forme la plus large (taille sérialisée bornée) ; session_event_query.filter : oneOf : forme la plus large (taille sérialisée bornée) ; session_query.filter : oneOf : forme la plus large (taille sérialisée bornée) ; view_create.configuration : oneOf : forme la plus large (taille sérialisée bornée) ; view_create.filter : anyOf : forme la plus large (taille sérialisée bornée) ; view_create.placement : oneOf : forme la plus large (taille sérialisée bornée) ; view_create.position : oneOf : forme la plus large (taille sérialisée bornée) ; view_update.configuration : oneOf : forme la plus large (taille sérialisée bornée)
- [x] `license` : licence de la spécification : aucune licence déclarée par la description (conditions d'utilisation de Notion seulement) : non recopiée dans le dépôt, lue pour les noms, chemins et schémas
- [x] `rate_limit` : débit déclaré : {"burst": 10, "level": "connection", "per_second": 3} (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs secrets retirés des réponses (output.redact) : /**/file/url (31), upload_url (4)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : agent_delete, block_delete, comment_delete, view_delete, view_query_delete
- [x] `webhooks` : webhooks lus (vérification, poignée de main et cycle de vie à écrire à la main, CONNECTORS.md §14) : commentCreated, commentDeleted, commentUpdated, dataSourceContentUpdated, dataSourceCreated, dataSourceDeleted, dataSourceMoved, dataSourceSchemaUpdated, dataSourceUndeleted, databaseContentUpdated, databaseCreated, databaseDeleted, databaseMoved, databaseSchemaUpdated, databaseUndeleted, fileUploadCompleted, fileUploadCreated, fileUploadExpired, fileUploadUploadFailed, pageContentUpdated, pageCreated, pageDeleted, pageLocked, pageMoved, pagePermissionsUpdated, pagePropertiesUpdated, pageTranscriptionBlockTranscriptDeleted, pageUndeleted, pageUnlocked, viewCreated, viewDeleted, viewUpdated
