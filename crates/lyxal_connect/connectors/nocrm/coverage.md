# Couverture du connecteur `nocrm`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : noCRM.io (description minimale), version `v2` (OpenAPI 3.0.3)
* Empreinte de la spécification : `sha256:8501041710519b5c9c215b567010f0c21b3dde16f2420f341a32942ebf3ff86f`
* Source : https://www.nocrm.io/api (documentation publique lue le 2026-12-26 : description écrite d'après elle)
* Licence de la spécification : description écrite pour Lyxal d'après la documentation publique (faits seulement), sous la licence du crate
* Version du connecteur : `0.1.0`
* Opérations : 72 générées, 0 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `clients` | `client_create` | `POST /v2/clients` | write | — | json_pointer |
| `clients` | `client_delete` | `DELETE /v2/clients/{id}` | write | — | json_pointer |
| `clients` | `client_get` | `GET /v2/clients/{id}` | read | — | json_pointer |
| `clients` | `client_list` | `GET /v2/clients` | read | — | json_pointer |
| `clients` | `client_update` | `PUT /v2/clients/{id}` | write | — | json_pointer |
| `comments` | `lead_comment_create` | `POST /v2/leads/{lead_id}/comments` | write | — | json_pointer |
| `comments` | `lead_comment_delete` | `DELETE /v2/leads/{lead_id}/comments/{id}` | write | — | json_pointer |
| `comments` | `lead_comment_list` | `GET /v2/leads/{lead_id}/comments` | read | — | json_pointer |
| `comments` | `lead_comment_update` | `PUT /v2/leads/{lead_id}/comments/{id}` | write | — | json_pointer |
| `comments` | `prospect_comment_create` | `POST /v2/spreadsheets/{spreadsheet_id}/rows/{prospect_id}/comments` | write | — | json_pointer |
| `comments` | `prospect_comment_update` | `PUT /v2/spreadsheets/{spreadsheet_id}/rows/{prospect_id}/comments/{id}` | write | — | json_pointer |
| `comments` | `prospecting_list_comment_create` | `POST /v2/spreadsheets/{spreadsheet_id}/comments` | write | — | json_pointer |
| `follow_ups` | `follow_up_create` | `POST /v2/leads/{lead_id}/follow_ups/create_from_template` | write | — | json_pointer |
| `follow_ups` | `follow_up_list` | `GET /v2/follow_ups` | read | — | json_pointer |
| `follow_ups` | `follow_up_task_update` | `PUT /v2/follow_ups/{follow_up_id}/tasks/{task_id}` | write | — | json_pointer |
| `leads` | `lead_action_list` | `GET /v2/leads/{lead_id}/action_histories` | read | offset_limit | json_pointer |
| `leads` | `lead_assign` | `POST /v2/leads/{id}/assign` | write | — | json_pointer |
| `leads` | `lead_attachment_delete` | `DELETE /v2/leads/{lead_id}/attachments/{id}` | write | — | json_pointer |
| `leads` | `lead_attachment_list` | `GET /v2/leads/{lead_id}/attachments` | read | — | json_pointer |
| `leads` | `lead_client_add` | `POST /v2/leads/{id}/add_to_client` | write | — | json_pointer |
| `leads` | `lead_create` | `POST /v2/leads` | write | — | json_pointer |
| `leads` | `lead_delete` | `DELETE /v2/leads/{id}` | write | — | json_pointer |
| `leads` | `lead_duplicate` | `POST /v2/leads/{id}/duplicate_lead` | write | — | json_pointer |
| `leads` | `lead_duplicate_list` | `GET /v2/leads/{lead_id}/duplicates` | read | — | json_pointer |
| `leads` | `lead_email_send` | `POST /v2/leads/{lead_id}/emails/send_email_from_template` | write | — | json_pointer |
| `leads` | `lead_get` | `GET /v2/leads/{id}` | read | — | json_pointer |
| `leads` | `lead_list` | `GET /v2/leads` | read | offset_limit | json_pointer |
| `leads` | `lead_next_step_move` | `GET /simple/leads/{lead_id}/next_step` | write | — | json_pointer |
| `leads` | `lead_random_assign` | `GET /simple/leads/{lead_id}/assign/random` | write | — | json_pointer |
| `leads` | `lead_round_robin_assign` | `GET /simple/leads/{lead_id}/assign/round_robin` | write | — | json_pointer |
| `leads` | `lead_team_random_assign` | `GET /simple/leads/{lead_id}/assign/random_in_a_team` | write | — | json_pointer |
| `leads` | `lead_update` | `PUT /v2/leads/{id}` | write | — | json_pointer |
| `leads` | `unassigned_lead_list` | `GET /v2/leads/unassigned` | read | — | json_pointer |
| `prospecting` | `called_prospect_list` | `GET /v2/rows/called_from` | read | — | json_pointer |
| `prospecting` | `prospect_add` | `POST /v2/spreadsheets/{spreadsheet_id}/rows` | write | — | json_pointer |
| `prospecting` | `prospect_delete` | `DELETE /v2/spreadsheets/{spreadsheet_id}/rows/{id}` | write | — | json_pointer |
| `prospecting` | `prospect_field_update` | `PUT /v2/spreadsheets/{spreadsheet_id}/rows/{id}/update_fields` | write | — | json_pointer |
| `prospecting` | `prospect_lead_create` | `POST /v2/spreadsheets/{spreadsheet_id}/rows/{id}/create_lead` | write | — | json_pointer |
| `prospecting` | `prospect_search` | `GET /v2/rows` | read | — | json_pointer |
| `prospecting` | `prospect_update` | `PUT /v2/spreadsheets/{spreadsheet_id}/rows/{id}` | write | — | json_pointer |
| `prospecting` | `prospecting_list_assign` | `POST /v2/spreadsheets/{id}/assign` | write | — | json_pointer |
| `prospecting` | `prospecting_list_create` | `POST /v2/spreadsheets` | write | — | json_pointer |
| `prospecting` | `prospecting_list_get` | `GET /v2/spreadsheets/{id}` | read | — | json_pointer |
| `prospecting` | `prospecting_list_list` | `GET /v2/spreadsheets` | read | offset_limit | json_pointer |
| `settings` | `account_ping` | `GET /v2/ping` | read | — | json_pointer |
| `settings` | `activity_list` | `GET /v2/activities` | read | — | json_pointer |
| `settings` | `category_create` | `POST /v2/category` | write | — | json_pointer |
| `settings` | `category_list` | `GET /v2/categories` | read | — | json_pointer |
| `settings` | `field_create` | `POST /v2/fields` | write | — | json_pointer |
| `settings` | `field_list` | `GET /v2/fields` | read | — | json_pointer |
| `settings` | `pipeline_list` | `GET /v2/pipelines` | read | — | json_pointer |
| `settings` | `predefined_tag_create` | `POST /v2/predefined_tags` | write | — | json_pointer |
| `settings` | `predefined_tag_list` | `GET /v2/predefined_tags` | read | — | json_pointer |
| `settings` | `step_get` | `GET /v2/steps/{id}` | read | — | json_pointer |
| `settings` | `step_list` | `GET /v2/steps` | read | — | json_pointer |
| `users` | `team_create` | `POST /v2/teams` | write | — | json_pointer |
| `users` | `team_delete` | `DELETE /v2/teams/{id}` | write | — | json_pointer |
| `users` | `team_get` | `GET /v2/teams/{id}` | read | — | json_pointer |
| `users` | `team_list` | `GET /v2/teams` | read | — | json_pointer |
| `users` | `team_member_add` | `POST /v2/teams/{id}/add_member` | write | — | json_pointer |
| `users` | `team_member_remove` | `DELETE /v2/teams/{id}/remove_member` | write | — | json_pointer |
| `users` | `team_update` | `PUT /v2/teams/{id}` | write | — | json_pointer |
| `users` | `user_activation_email_send` | `GET /v2/users/{id}/send_activation_email` | write | — | json_pointer |
| `users` | `user_create` | `POST /v2/users` | write | — | json_pointer |
| `users` | `user_disable` | `PUT /v2/users/{id}/disable` | write | — | json_pointer |
| `users` | `user_get` | `GET /v2/users/{id}` | read | — | json_pointer |
| `users` | `user_list` | `GET /v2/users` | read | — | json_pointer |
| `webhooks` | `webhook_disable` | `DELETE /v2/webhooks/{id}` | write | — | json_pointer |
| `webhooks` | `webhook_enable` | `PUT /v2/webhooks/{id}/activate` | write | — | json_pointer |
| `webhooks` | `webhook_event_get` | `GET /v2/webhook_events/{id}` | read | — | json_pointer |
| `webhooks` | `webhook_event_list` | `GET /v2/webhook_events` | read | — | json_pointer |
| `webhooks` | `webhook_list` | `GET /v2/webhooks` | read | — | json_pointer |

## Opérations exclues

Aucune.

## Écarts depuis la génération précédente

Version `0.1.0` (spécification `v2`) : ajouts ou modifications compatibles.

## Points à relire

- [x] `auth` : moyens api_key_header : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai account_ping ; « qui suis-je » absent
- [x] `effects` : GET /simple/leads/{lead_id}/assign/random : effet write imposé par les réglages ; GET /simple/leads/{lead_id}/assign/random_in_a_team : effet write imposé par les réglages ; GET /simple/leads/{lead_id}/assign/round_robin : effet write imposé par les réglages ; GET /simple/leads/{lead_id}/next_step : effet write imposé par les réglages ; GET /v2/users/{id}/send_activation_email : effet write imposé par les réglages
- [x] `i18n` : clés lyxal_i18n connect.nocrm.name, connect.nocrm.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : client_create.description : longueur admise 20000 (réglages [inputs.text_lengths]) ; client_update.description : longueur admise 20000 (réglages [inputs.text_lengths]) ; lead_action_list.limit : valeur par défaut 100 (réglages [inputs.defaults]) ; lead_comment_create.content : longueur admise 20000 (réglages [inputs.text_lengths]) ; lead_comment_update.content : longueur admise 20000 (réglages [inputs.text_lengths]) ; lead_create.description : longueur admise 20000 (réglages [inputs.text_lengths]) ; lead_list.limit : valeur par défaut 100 (réglages [inputs.defaults]) ; lead_update.append_desc : longueur admise 20000 (réglages [inputs.text_lengths]) ; lead_update.description : longueur admise 20000 (réglages [inputs.text_lengths]) ; prospect_add.content[][] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; prospect_comment_create.content : longueur admise 20000 (réglages [inputs.text_lengths]) ; prospect_comment_update.content : longueur admise 20000 (réglages [inputs.text_lengths]) ; prospect_update.content[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; prospecting_list_comment_create.content : longueur admise 20000 (réglages [inputs.text_lengths]) ; prospecting_list_create.content[][] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; prospecting_list_create.description : longueur admise 20000 (réglages [inputs.text_lengths]) ; prospecting_list_list.limit : valeur par défaut 100 (réglages [inputs.defaults]) ; unassigned_lead_list.limit : valeur par défaut 100 (réglages [inputs.defaults])
- [x] `license` : licence de la spécification : description écrite pour Lyxal d'après la documentation publique (faits seulement), sous la licence du crate
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 1} (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs secrets retirés des réponses (output.redact) : /**/attachments/*/permalink (20), /**/attachments/*/url (20), /data/**/attachments/*/permalink (2), /data/**/attachments/*/url (2), signature (2), target (1), url (1)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : client_delete, lead_attachment_delete, lead_comment_delete, lead_delete, lead_email_send, prospect_delete, team_delete, team_member_add, team_member_remove, user_activation_email_send, user_create, user_disable, webhook_disable
