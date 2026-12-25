# Couverture du connecteur `attio`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Attio API, version `2.0.0` (OpenAPI 3.1.0)
* Empreinte de la spécification : `sha256:2b0a85fd1352d81a0d6ba812586889af616ff44c406b07e2e33cc853a3ca6943`
* Source : non notée
* Licence de la spécification : aucune licence déclarée par la description : non recopiée dans le dépôt (sha256 2b0a85fd1352d81a0d6ba812586889af616ff44c406b07e2e33cc853a3ca6943, relevée en décembre 2026), lue pour les noms, chemins et schémas
* Version du connecteur : `0.1.0`
* Opérations : 97 générées, 11 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `activities` | `activity_create` | `POST /v2/activities` | write | — | json_pointer |
| `activities` | `activity_delete` | `DELETE /v2/activities/{activity}` | write | — | json_pointer |
| `activities` | `activity_get` | `GET /v2/activities/{activity}` | read | — | json_pointer |
| `activities` | `activity_list` | `GET /v2/activities` | read | cursor_param | json_pointer |
| `activities` | `activity_record_create` | `POST /v2/activities/{activity}/records` | write | — | json_pointer |
| `activities` | `activity_record_delete` | `DELETE /v2/activities/{activity}/records/{record_id}` | write | — | json_pointer |
| `activities` | `activity_record_get` | `GET /v2/activities/{activity}/records/{record_id}` | read | — | json_pointer |
| `activities` | `activity_record_query` | `POST /v2/activities/{activity}/records/query` | read | — | json_pointer |
| `activities` | `activity_record_replace` | `PUT /v2/activities/{activity}/records/{record_id}` | write | — | json_pointer |
| `activities` | `activity_record_update` | `PATCH /v2/activities/{activity}/records/{record_id}` | write | — | json_pointer |
| `activities` | `activity_record_upsert` | `PUT /v2/activities/{activity}/records` | write | — | json_pointer |
| `activities` | `activity_update` | `PATCH /v2/activities/{activity}` | write | — | json_pointer |
| `attributes` | `attribute_create` | `POST /v2/{target}/{identifier}/attributes` | write | — | json_pointer |
| `attributes` | `attribute_get` | `GET /v2/{target}/{identifier}/attributes/{attribute}` | read | — | json_pointer |
| `attributes` | `attribute_list` | `GET /v2/{target}/{identifier}/attributes` | read | offset_limit | json_pointer |
| `attributes` | `attribute_option_create` | `POST /v2/{target}/{identifier}/attributes/{attribute}/options` | write | — | json_pointer |
| `attributes` | `attribute_option_list` | `GET /v2/{target}/{identifier}/attributes/{attribute}/options` | read | — | json_pointer |
| `attributes` | `attribute_option_update` | `PATCH /v2/{target}/{identifier}/attributes/{attribute}/options/{option}` | write | — | json_pointer |
| `attributes` | `attribute_status_create` | `POST /v2/{target}/{identifier}/attributes/{attribute}/statuses` | write | — | json_pointer |
| `attributes` | `attribute_status_list` | `GET /v2/{target}/{identifier}/attributes/{attribute}/statuses` | read | — | json_pointer |
| `attributes` | `attribute_status_update` | `PATCH /v2/{target}/{identifier}/attributes/{attribute}/statuses/{status}` | write | — | json_pointer |
| `attributes` | `attribute_update` | `PATCH /v2/{target}/{identifier}/attributes/{attribute}` | write | — | json_pointer |
| `comments` | `comment_create` | `POST /v2/comments` | write | — | json_pointer |
| `comments` | `comment_delete` | `DELETE /v2/comments/{comment_id}` | write | — | json_pointer |
| `comments` | `comment_get` | `GET /v2/comments/{comment_id}` | read | — | json_pointer |
| `comments` | `thread_get` | `GET /v2/threads/{thread_id}` | read | cursor_param | json_pointer |
| `comments` | `thread_list` | `GET /v2/threads` | read | offset_limit | json_pointer |
| `files` | `file_create` | `POST /v2/files` | write | — | json_pointer |
| `files` | `file_delete` | `DELETE /v2/files/{file_id}` | write | — | json_pointer |
| `files` | `file_get` | `GET /v2/files/{file_id}` | read | — | json_pointer |
| `files` | `file_list` | `GET /v2/files` | read | cursor_param | json_pointer |
| `lists` | `list_create` | `POST /v2/lists` | write | — | json_pointer |
| `lists` | `list_entry_attribute_value_list` | `GET /v2/lists/{list}/entries/{entry_id}/attributes/{attribute}/values` | read | offset_limit | json_pointer |
| `lists` | `list_entry_create` | `POST /v2/lists/{list}/entries` | write | — | json_pointer |
| `lists` | `list_entry_delete` | `DELETE /v2/lists/{list}/entries/{entry_id}` | write | — | json_pointer |
| `lists` | `list_entry_get` | `GET /v2/lists/{list}/entries/{entry_id}` | read | — | json_pointer |
| `lists` | `list_entry_query` | `POST /v2/lists/{list}/entries/query` | read | — | json_pointer |
| `lists` | `list_entry_replace` | `PUT /v2/lists/{list}/entries/{entry_id}` | write | — | json_pointer |
| `lists` | `list_entry_update` | `PATCH /v2/lists/{list}/entries/{entry_id}` | write | — | json_pointer |
| `lists` | `list_entry_upsert` | `PUT /v2/lists/{list}/entries` | write | — | json_pointer |
| `lists` | `list_get` | `GET /v2/lists/{list}` | read | — | json_pointer |
| `lists` | `list_list` | `GET /v2/lists` | read | — | json_pointer |
| `lists` | `list_update` | `PATCH /v2/lists/{list}` | write | — | json_pointer |
| `meetings` | `call_recording_delete` | `DELETE /v2/meetings/{meeting_id}/call_recordings/{call_recording_id}` | write | — | json_pointer |
| `meetings` | `call_recording_get` | `GET /v2/meetings/{meeting_id}/call_recordings/{call_recording_id}` | read | — | json_pointer |
| `meetings` | `call_recording_list` | `GET /v2/meetings/{meeting_id}/call_recordings` | read | cursor_param | json_pointer |
| `meetings` | `meeting_create` | `POST /v2/meetings` | write | — | json_pointer |
| `meetings` | `meeting_delete` | `DELETE /v2/meetings/{meeting_id}` | write | — | json_pointer |
| `meetings` | `meeting_get` | `GET /v2/meetings/{meeting_id}` | read | — | json_pointer |
| `meetings` | `meeting_list` | `GET /v2/meetings` | read | cursor_param | json_pointer |
| `meetings` | `meeting_record_add` | `PATCH /v2/meetings/{meeting_id}` | write | — | json_pointer |
| `meetings` | `meeting_record_replace` | `PUT /v2/meetings/{meeting_id}` | write | — | json_pointer |
| `notes` | `note_create` | `POST /v2/notes` | write | — | json_pointer |
| `notes` | `note_delete` | `DELETE /v2/notes/{note_id}` | write | — | json_pointer |
| `notes` | `note_get` | `GET /v2/notes/{note_id}` | read | — | json_pointer |
| `notes` | `note_list` | `GET /v2/notes` | read | offset_limit | json_pointer |
| `notes` | `note_update` | `PATCH /v2/notes/{note_id}` | write | — | json_pointer |
| `objects` | `object_create` | `POST /v2/objects` | write | — | json_pointer |
| `objects` | `object_delete` | `DELETE /v2/objects/{object}` | write | — | json_pointer |
| `objects` | `object_get` | `GET /v2/objects/{object}` | read | — | json_pointer |
| `objects` | `object_list` | `GET /v2/objects` | read | — | json_pointer |
| `objects` | `object_update` | `PATCH /v2/objects/{object}` | write | — | json_pointer |
| `records` | `object_record_attribute_value_list` | `GET /v2/objects/{object}/records/{record_id}/attributes/{attribute}/values` | read | offset_limit | json_pointer |
| `records` | `object_record_create` | `POST /v2/objects/{object}/records` | write | — | json_pointer |
| `records` | `object_record_delete` | `DELETE /v2/objects/{object}/records/{record_id}` | write | — | json_pointer |
| `records` | `object_record_entry_list` | `GET /v2/objects/{object}/records/{record_id}/entries` | read | offset_limit | json_pointer |
| `records` | `object_record_get` | `GET /v2/objects/{object}/records/{record_id}` | read | — | json_pointer |
| `records` | `object_record_merge` | `POST /v2/objects/{object}/records/merge` | write | — | json_pointer |
| `records` | `object_record_query` | `POST /v2/objects/{object}/records/query` | read | — | json_pointer |
| `records` | `object_record_replace` | `PUT /v2/objects/{object}/records/{record_id}` | write | — | json_pointer |
| `records` | `object_record_search` | `POST /v2/objects/records/search` | read | — | json_pointer |
| `records` | `object_record_update` | `PATCH /v2/objects/{object}/records/{record_id}` | write | — | json_pointer |
| `records` | `object_record_upsert` | `PUT /v2/objects/{object}/records` | write | — | json_pointer |
| `tasks` | `task_create` | `POST /v2/tasks` | write | — | json_pointer |
| `tasks` | `task_delete` | `DELETE /v2/tasks/{task_id}` | write | — | json_pointer |
| `tasks` | `task_get` | `GET /v2/tasks/{task_id}` | read | — | json_pointer |
| `tasks` | `task_list` | `GET /v2/tasks` | read | offset_limit | json_pointer |
| `tasks` | `task_update` | `PATCH /v2/tasks/{task_id}` | write | — | json_pointer |
| `views` | `list_view_create` | `POST /v2/lists/{list}/views` | write | — | json_pointer |
| `views` | `list_view_delete` | `DELETE /v2/lists/{list}/views/{view_id}` | write | — | json_pointer |
| `views` | `list_view_get` | `GET /v2/lists/{list}/views/{view_id}` | read | — | json_pointer |
| `views` | `list_view_list` | `GET /v2/lists/{list}/views` | read | cursor_param | json_pointer |
| `views` | `list_view_update` | `PATCH /v2/lists/{list}/views/{view_id}` | write | — | json_pointer |
| `views` | `object_view_create` | `POST /v2/objects/{object}/views` | write | — | json_pointer |
| `views` | `object_view_delete` | `DELETE /v2/objects/{object}/views/{view_id}` | write | — | json_pointer |
| `views` | `object_view_get` | `GET /v2/objects/{object}/views/{view_id}` | read | — | json_pointer |
| `views` | `object_view_list` | `GET /v2/objects/{object}/views` | read | cursor_param | json_pointer |
| `views` | `object_view_update` | `PATCH /v2/objects/{object}/views/{view_id}` | write | — | json_pointer |
| `webhooks` | `webhook_delete` | `DELETE /v2/webhooks/{webhook_id}` | write | — | json_pointer |
| `webhooks` | `webhook_get` | `GET /v2/webhooks/{webhook_id}` | read | — | json_pointer |
| `webhooks` | `webhook_list` | `GET /v2/webhooks` | read | offset_limit | json_pointer |
| `workspace` | `blocklist_address_delete` | `DELETE /v2/workspace_blocklist_addresses/{address}` | write | — | json_pointer |
| `workspace` | `blocklist_address_list` | `GET /v2/workspace_blocklist_addresses` | read | cursor_param | json_pointer |
| `workspace` | `blocklist_address_upsert` | `PUT /v2/workspace_blocklist_addresses` | write | — | json_pointer |
| `workspace` | `sequence_unsubscribe` | `POST /v2/sequences/unsubscribed_emails` | write | — | json_pointer |
| `workspace` | `workspace_member_get` | `GET /v2/workspace_members/{workspace_member_id}` | read | — | json_pointer |
| `workspace` | `workspace_member_list` | `GET /v2/workspace_members` | read | — | json_pointer |

Écrites à la main et gardées : `user_whoami`.

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `GET /v2/emails` | en version alpha, ouverte sur demande à Attio | réglages |
| `GET /v2/files/{file_id}/download` | redirige vers une adresse de téléchargement signée | réglages |
| `GET /v2/meetings/{meeting_id}/call_recordings/{call_recording_id}/transcript` | dépréciée : la transcription est rendue avec l'enregistrement | réglages |
| `GET /v2/self` | écrite à la main (user_whoami) : l'état et les portées du jeton ne sont pas rendus | réglages |
| `PATCH /v2/webhooks/{webhook_id}` | change l'adresse de rappel d'un webhook, qui peut porter un secret | réglages |
| `POST /v2/files/upload` | envoi de fichier en multipart, non repris | réglages |
| `POST /v2/meetings/{meeting_id}/call_recordings` | reçoit l'adresse de téléchargement d'un enregistrement | réglages |
| `POST /v2/sql` | requête SQL libre, en bêta, réservée à une offre : ses portées dépendent des tables nommées dans le texte et ne se déclarent pas | réglages |
| `POST /v2/webhooks` | rend le secret de signature du webhook : à créer dans Attio | réglages |
| `PUT /v2/lists/{list}/entries/{entry_id}/attributes/{attribute}/values` | en bêta : réécrit l'historique des valeurs sans prévenir les webhooks | réglages |
| `PUT /v2/objects/{object}/records/{record_id}/attributes/{attribute}/values` | en bêta : réécrit l'historique des valeurs sans prévenir les webhooks | réglages |

## Écarts depuis la génération précédente

Première génération (version `0.1.0`, spécification `2.0.0`).

## Points à relire

- [x] `auth` : moyens bearer, oauth2_code : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai user_whoami ; « qui suis-je » user_whoami
- [x] `cases` : textes d'exemple remplacés par des textes fictifs ([cases.replace]) : 9
- [x] `core` : règle manquante du Core (signalée au CTO, non ajoutée) : uuid en texte (la règle uuid du Core n'accepte qu'un UUID natif) : remplacé par regex
- [x] `effects` : POST /v2/activities/{activity}/records/query : effet read imposé par les réglages ; POST /v2/lists/{list}/entries/query : effet read imposé par les réglages ; POST /v2/objects/records/search : effet read imposé par les réglages ; POST /v2/objects/{object}/records/query : effet read imposé par les réglages
- [x] `i18n` : clés lyxal_i18n connect.attio.name, connect.attio.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : attribute_create.data.default_value : oneOf : forme la plus large (taille sérialisée bornée) ; attribute_list.limit : valeur par défaut 200 (réglages [inputs.defaults]) ; attribute_update.data.default_value : oneOf : forme la plus large (taille sérialisée bornée) ; comment_create.data : anyOf : forme la plus large (taille sérialisée bornée) ; list_entry_attribute_value_list.limit : valeur par défaut 200 (réglages [inputs.defaults]) ; list_view_create.data.attributes[].attribute : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; list_view_create.data.kanban.aggregation.attribute : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; list_view_create.data.kanban.status_attribute : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; list_view_create.data.sorts[].attribute : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; list_view_update.data.attributes[].attribute : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; list_view_update.data.kanban.aggregation.attribute : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; list_view_update.data.kanban.status_attribute : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; list_view_update.data.sorts[].attribute : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; meeting_create.data.end : anyOf : forme la plus large (taille sérialisée bornée) ; meeting_create.data.participants[].is_organizer : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; meeting_create.data.start : anyOf : forme la plus large (taille sérialisée bornée) ; note_list.limit : valeur par défaut 10 (réglages [inputs.defaults]) ; object_record_attribute_value_list.limit : valeur par défaut 200 (réglages [inputs.defaults]) ; object_record_entry_list.limit : valeur par défaut 100 (réglages [inputs.defaults]) ; object_record_search.request_as : anyOf : forme la plus large (taille sérialisée bornée) ; object_view_create.data.attributes[].attribute : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; object_view_create.data.kanban.aggregation.attribute : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; object_view_create.data.kanban.status_attribute : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; object_view_create.data.sorts[].attribute : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; object_view_update.data.attributes[].attribute : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; object_view_update.data.kanban.aggregation.attribute : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; object_view_update.data.kanban.status_attribute : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; object_view_update.data.sorts[].attribute : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; task_create.data.linked_records : anyOf : listes d'éléments de types différents, tous admis ; task_list.limit : valeur par défaut 500 (réglages [inputs.defaults]) ; task_update.data.linked_records : anyOf : listes d'éléments de types différents, tous admis ; thread_list.limit : valeur par défaut 10 (réglages [inputs.defaults]) ; webhook_list.limit : valeur par défaut 10 (réglages [inputs.defaults])
- [x] `license` : licence de la spécification : aucune licence déclarée par la description : non recopiée dans le dépôt (sha256 2b0a85fd1352d81a0d6ba812586889af616ff44c406b07e2e33cc853a3ca6943, relevée en décembre 2026), lue pour les noms, chemins et schémas
- [x] `pagination` : activity_record_query : liste sans pagination reconnue (none) ; attribute_option_list : liste sans pagination reconnue (none) ; attribute_status_list : liste sans pagination reconnue (none) ; list_entry_query : liste sans pagination reconnue (none) ; list_list : liste sans pagination reconnue (none) ; object_list : liste sans pagination reconnue (none) ; object_record_query : liste sans pagination reconnue (none) ; object_record_search : liste sans pagination reconnue (none) ; workspace_member_list : liste sans pagination reconnue (none)
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 20} (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs secrets retirés des réponses (output.redact) : target_url (2), video_url (1)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : activity_delete, activity_record_delete, blocklist_address_delete, blocklist_address_upsert, call_recording_delete, comment_delete, file_delete, list_entry_delete, list_view_delete, meeting_delete, note_delete, object_delete, object_record_delete, object_record_merge, object_view_delete, sequence_unsubscribe, task_delete, webhook_delete
