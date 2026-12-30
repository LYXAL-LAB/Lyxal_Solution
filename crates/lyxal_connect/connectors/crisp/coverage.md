# Couverture du connecteur `crisp`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Crisp REST API (description minimale), version `1` (OpenAPI 3.0.3)
* Empreinte de la spécification : `sha256:965d55b5a41c85fd5b56d1a347b4552407af83d78e1639c515355513acab03c6`
* Source : https://docs.crisp.chat/references/rest-api/v1/ (documentation publique lue le 2026-12-26 : description écrite d'après elle)
* Licence de la spécification : description écrite pour Lyxal d'après la documentation publique (faits seulement), sous la licence du crate
* Version du connecteur : `0.1.0`
* Opérations : 117 générées, 0 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `campaigns` | `campaign_template_create` | `POST /campaigns/template` | write | — | json_pointer |
| `campaigns` | `campaign_template_delete` | `DELETE /campaigns/template/{template_id}` | write | — | json_pointer |
| `campaigns` | `campaign_template_get` | `GET /campaigns/template/{template_id}` | read | — | json_pointer |
| `campaigns` | `campaign_template_list` | `GET /campaigns/templates/{page_number}` | read | — | json_pointer |
| `campaigns` | `campaign_template_replace` | `PUT /campaigns/template/{template_id}` | write | — | json_pointer |
| `campaigns` | `campaign_template_update` | `PATCH /campaigns/template/{template_id}` | write | — | json_pointer |
| `conversations` | `conversation_block_get` | `GET /conversation/{session_id}/block` | read | — | json_pointer |
| `conversations` | `conversation_block_update` | `PATCH /conversation/{session_id}/block` | write | — | json_pointer |
| `conversations` | `conversation_chatbox_purge` | `POST /conversation/{session_id}/purge` | write | — | json_pointer |
| `conversations` | `conversation_create` | `POST /conversation` | write | — | json_pointer |
| `conversations` | `conversation_data_key_delete` | `DELETE /conversations/suggest/data` | write | — | json_pointer |
| `conversations` | `conversation_data_key_list` | `GET /conversations/suggest/data/{page_number}` | read | — | json_pointer |
| `conversations` | `conversation_delete` | `DELETE /conversation/{session_id}` | write | — | json_pointer |
| `conversations` | `conversation_event_list` | `GET /conversation/{session_id}/events/{page_number}` | read | — | json_pointer |
| `conversations` | `conversation_feedback_request` | `POST /conversation/{session_id}/feedback` | write | — | json_pointer |
| `conversations` | `conversation_file_list` | `GET /conversation/{session_id}/files/{page_number}` | read | — | json_pointer |
| `conversations` | `conversation_get` | `GET /conversation/{session_id}` | read | — | json_pointer |
| `conversations` | `conversation_identity_request` | `POST /conversation/{session_id}/verify/identity` | write | — | json_pointer |
| `conversations` | `conversation_inbox_update` | `PATCH /conversation/{session_id}/inbox` | write | — | json_pointer |
| `conversations` | `conversation_initiate` | `POST /conversation/{session_id}/initiate` | write | — | json_pointer |
| `conversations` | `conversation_list` | `GET /conversations/{page_number}` | read | — | json_pointer |
| `conversations` | `conversation_lock_get` | `GET /conversation/{session_id}/lock` | read | — | json_pointer |
| `conversations` | `conversation_lock_update` | `PATCH /conversation/{session_id}/lock` | write | — | json_pointer |
| `conversations` | `conversation_meta_get` | `GET /conversation/{session_id}/meta` | read | — | json_pointer |
| `conversations` | `conversation_meta_update` | `PATCH /conversation/{session_id}/meta` | write | — | json_pointer |
| `conversations` | `conversation_open_set` | `PATCH /conversation/{session_id}/open` | write | — | json_pointer |
| `conversations` | `conversation_page_list` | `GET /conversation/{session_id}/pages/{page_number}` | read | — | json_pointer |
| `conversations` | `conversation_participant_get` | `GET /conversation/{session_id}/participants` | read | — | json_pointer |
| `conversations` | `conversation_participant_update` | `PUT /conversation/{session_id}/participants` | write | — | json_pointer |
| `conversations` | `conversation_relation_get` | `GET /conversation/{session_id}/relations` | read | — | json_pointer |
| `conversations` | `conversation_reminder_create` | `POST /conversation/{session_id}/reminder` | write | — | json_pointer |
| `conversations` | `conversation_report` | `POST /conversation/{session_id}/report` | write | — | json_pointer |
| `conversations` | `conversation_routing_get` | `GET /conversation/{session_id}/routing` | read | — | json_pointer |
| `conversations` | `conversation_routing_update` | `PATCH /conversation/{session_id}/routing` | write | — | json_pointer |
| `conversations` | `conversation_segment_delete` | `DELETE /conversations/suggest/segment` | write | — | json_pointer |
| `conversations` | `conversation_segment_list` | `GET /conversations/suggest/segments/{page_number}` | read | — | json_pointer |
| `conversations` | `conversation_state_get` | `GET /conversation/{session_id}/state` | read | — | json_pointer |
| `conversations` | `conversation_state_update` | `PATCH /conversation/{session_id}/state` | write | — | json_pointer |
| `conversations` | `conversation_transcript_send` | `POST /conversation/{session_id}/transcript` | write | — | json_pointer |
| `conversations` | `conversation_verify_get` | `GET /conversation/{session_id}/verify` | read | — | json_pointer |
| `conversations` | `conversation_verify_update` | `PATCH /conversation/{session_id}/verify` | write | — | json_pointer |
| `helpdesk` | `helpdesk_alternate_get` | `GET /helpdesk/tree/alternates/{locale}/{type}/{path}` | read | — | json_pointer |
| `helpdesk` | `helpdesk_content_get` | `GET /helpdesk/tree/content/{locale}/{type}/{path}` | read | — | json_pointer |
| `helpdesk` | `helpdesk_content_update` | `PUT /helpdesk/tree/content/{locale}/{type}/{path}` | write | — | json_pointer |
| `helpdesk` | `helpdesk_entry_create` | `POST /helpdesk/tree/path/{locale}/{type}/{path}` | write | — | json_pointer |
| `helpdesk` | `helpdesk_entry_delete` | `DELETE /helpdesk/tree/path/{locale}/{type}/{path}` | write | — | json_pointer |
| `helpdesk` | `helpdesk_entry_get` | `GET /helpdesk/tree/path/{locale}/{type}/{path}` | read | — | json_pointer |
| `helpdesk` | `helpdesk_entry_page_get` | `GET /helpdesk/tree/page/{locale}/{type}/{path}` | read | — | json_pointer |
| `helpdesk` | `helpdesk_entry_update` | `PATCH /helpdesk/tree/path/{locale}/{type}/{path}` | write | — | json_pointer |
| `helpdesk` | `helpdesk_feedback_list` | `GET /helpdesk/feedback/list/{locale}/{type}/{page_number}` | read | — | json_pointer |
| `helpdesk` | `helpdesk_get` | `GET /helpdesk` | read | — | json_pointer |
| `helpdesk` | `helpdesk_locale_create` | `POST /helpdesk/locale` | write | — | json_pointer |
| `helpdesk` | `helpdesk_locale_delete` | `DELETE /helpdesk/locale/{locale}` | write | — | json_pointer |
| `helpdesk` | `helpdesk_locale_get` | `GET /helpdesk/locale/{locale}` | read | — | json_pointer |
| `helpdesk` | `helpdesk_locale_list` | `GET /helpdesk/locales/{page_number}` | read | — | json_pointer |
| `helpdesk` | `helpdesk_metadata_get` | `GET /helpdesk/tree/metadata/{locale}/{type}/{path}` | read | — | json_pointer |
| `helpdesk` | `helpdesk_metadata_update` | `PATCH /helpdesk/tree/metadata/{locale}/{type}/{path}` | write | — | json_pointer |
| `helpdesk` | `helpdesk_page_get` | `GET /helpdesk/page/entity/{locale}/{type}/{entity_id}` | read | — | json_pointer |
| `helpdesk` | `helpdesk_page_list` | `GET /helpdesk/page/list/{locale}/{type}/{page_number}` | read | — | json_pointer |
| `helpdesk` | `helpdesk_rating_get` | `GET /helpdesk/feedback/ratings/{locale}/{type}` | read | — | json_pointer |
| `helpdesk` | `helpdesk_redirection_create` | `POST /helpdesk/redirection` | write | — | json_pointer |
| `helpdesk` | `helpdesk_redirection_delete` | `DELETE /helpdesk/redirection/{redirection_id}` | write | — | json_pointer |
| `helpdesk` | `helpdesk_redirection_get` | `GET /helpdesk/redirection/{redirection_id}` | read | — | json_pointer |
| `helpdesk` | `helpdesk_redirection_list` | `GET /helpdesk/redirections/{page_number}` | read | — | json_pointer |
| `helpdesk` | `helpdesk_settings_get` | `GET /helpdesk/settings` | read | — | json_pointer |
| `helpdesk` | `helpdesk_settings_update` | `PATCH /helpdesk/settings` | write | — | json_pointer |
| `helpdesk` | `helpdesk_tree_list` | `GET /helpdesk/tree/list/{locale}/{type}/{page_number}` | read | — | json_pointer |
| `messages` | `conversation_mark_as_unread` | `PATCH /conversation/{session_id}/unread` | write | — | json_pointer |
| `messages` | `message_compose` | `PATCH /conversation/{session_id}/compose` | write | — | json_pointer |
| `messages` | `message_delete` | `DELETE /conversation/{session_id}/message/{fingerprint}` | write | — | json_pointer |
| `messages` | `message_get` | `GET /conversation/{session_id}/message/{fingerprint}` | read | — | json_pointer |
| `messages` | `message_list` | `GET /conversation/{session_id}/messages` | read | — | json_pointer |
| `messages` | `message_mark_as_delivered` | `PATCH /conversation/{session_id}/delivered` | write | — | json_pointer |
| `messages` | `message_mark_as_read` | `PATCH /conversation/{session_id}/read` | write | — | json_pointer |
| `messages` | `message_send` | `POST /conversation/{session_id}/message` | write | — | json_pointer |
| `messages` | `message_update` | `PATCH /conversation/{session_id}/message/{fingerprint}` | write | — | json_pointer |
| `messages` | `original_message_get` | `GET /conversation/{session_id}/original/{original_id}` | read | — | json_pointer |
| `people` | `people_data_key_delete` | `DELETE /people/suggest/data` | write | — | json_pointer |
| `people` | `people_data_key_list` | `GET /people/suggest/data/{page_number}` | read | — | json_pointer |
| `people` | `people_event_name_delete` | `DELETE /people/suggest/event` | write | — | json_pointer |
| `people` | `people_event_name_list` | `GET /people/suggest/events/{page_number}` | read | — | json_pointer |
| `people` | `people_segment_delete` | `DELETE /people/suggest/segment` | write | — | json_pointer |
| `people` | `people_segment_list` | `GET /people/suggest/segments/{page_number}` | read | — | json_pointer |
| `people` | `people_stats_get` | `GET /people/stats` | read | — | json_pointer |
| `people` | `profile_conversation_list` | `GET /people/conversations/{people_id}/list/{page_number}` | read | — | json_pointer |
| `people` | `profile_create` | `POST /people/profile` | write | — | json_pointer |
| `people` | `profile_data_get` | `GET /people/data/{people_id}` | read | — | json_pointer |
| `people` | `profile_data_replace` | `PUT /people/data/{people_id}` | write | — | json_pointer |
| `people` | `profile_data_update` | `PATCH /people/data/{people_id}` | write | — | json_pointer |
| `people` | `profile_delete` | `DELETE /people/profile/{people_id}` | write | — | json_pointer |
| `people` | `profile_event_create` | `POST /people/events/{people_id}` | write | — | json_pointer |
| `people` | `profile_event_list` | `GET /people/events/{people_id}/list/{page_number}` | read | — | json_pointer |
| `people` | `profile_get` | `GET /people/profile/{people_id}` | read | — | json_pointer |
| `people` | `profile_list` | `GET /people/profiles/{page_number}` | read | — | json_pointer |
| `people` | `profile_replace` | `PUT /people/profile/{people_id}` | write | — | json_pointer |
| `people` | `profile_subscription_get` | `GET /people/subscription/{people_id}` | read | — | json_pointer |
| `people` | `profile_subscription_update` | `PATCH /people/subscription/{people_id}` | write | — | json_pointer |
| `people` | `profile_update` | `PATCH /people/profile/{people_id}` | write | — | json_pointer |
| `team` | `active_operator_list` | `GET /operators/active` | read | — | json_pointer |
| `team` | `availability_get` | `GET /availability/status` | read | — | json_pointer |
| `team` | `operator_availability_list` | `GET /availability/operators` | read | — | json_pointer |
| `team` | `operator_email_send` | `POST /operators/email` | write | — | json_pointer |
| `team` | `operator_get` | `GET /operator/{user_id}` | read | — | json_pointer |
| `team` | `operator_list` | `GET /operators/list` | read | — | json_pointer |
| `team` | `team_get` | `GET /team/{team_id}` | read | — | json_pointer |
| `team` | `team_list` | `GET /teams/list/{page_number}` | read | — | json_pointer |
| `visitors` | `visitor_count` | `GET /visitors/count` | read | — | json_pointer |
| `visitors` | `visitor_list` | `GET /visitors/list/{page_number}` | read | — | json_pointer |
| `visitors` | `visitor_map_get` | `GET /visitors/map` | read | — | json_pointer |
| `workspace` | `analytics_generate` | `POST /analytics/generate` | read | — | json_pointer |
| `workspace` | `inbox_get` | `GET /inbox/{inbox_id}` | read | — | json_pointer |
| `workspace` | `inbox_list` | `GET /inboxes/list/{page_number}` | read | — | json_pointer |
| `workspace` | `verify_settings_get` | `GET /verify/settings` | read | — | json_pointer |
| `workspace` | `verify_settings_update` | `PATCH /verify/settings` | write | — | json_pointer |
| `workspace` | `website_get` | `GET /` | read | — | json_pointer |
| `workspace` | `website_settings_get` | `GET /settings` | read | — | json_pointer |
| `workspace` | `website_settings_update` | `PATCH /settings` | write | — | json_pointer |

## Opérations exclues

Aucune.

## Écarts depuis la génération précédente

Version `0.1.0` (spécification `1`) : ajouts ou modifications compatibles.

## Points à relire

- [x] `auth` : moyens basic : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai website_get ; « qui suis-je » absent
- [x] `effects` : POST /analytics/generate : effet read imposé par les réglages
- [x] `i18n` : clés lyxal_i18n connect.crisp.name, connect.crisp.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : PATCH /helpdesk/settings : propriétés du corps non reprises (réglages [inputs.body_omitted]) : access/password ; campaign_template_list.page_number : valeur par défaut 1 (réglages [inputs.defaults]) ; campaign_template_replace.content : longueur admise 100000 (réglages [inputs.text_lengths]) ; campaign_template_update.content : longueur admise 100000 (réglages [inputs.text_lengths]) ; conversation_data_key_list.page_number : valeur par défaut 1 (réglages [inputs.defaults]) ; conversation_event_list.page_number : valeur par défaut 1 (réglages [inputs.defaults]) ; conversation_file_list.page_number : valeur par défaut 1 (réglages [inputs.defaults]) ; conversation_list.page_number : valeur par défaut 1 (réglages [inputs.defaults]) ; conversation_meta_update.phone : règle phone déduite du nom ; conversation_page_list.page_number : valeur par défaut 1 (réglages [inputs.defaults]) ; conversation_segment_list.page_number : valeur par défaut 1 (réglages [inputs.defaults]) ; helpdesk_content_update.content : longueur admise 100000 (réglages [inputs.text_lengths]) ; helpdesk_feedback_list.page_number : valeur par défaut 1 (réglages [inputs.defaults]) ; helpdesk_locale_list.page_number : valeur par défaut 1 (réglages [inputs.defaults]) ; helpdesk_page_list.page_number : valeur par défaut 1 (réglages [inputs.defaults]) ; helpdesk_redirection_list.page_number : valeur par défaut 1 (réglages [inputs.defaults]) ; helpdesk_tree_list.page_number : valeur par défaut 1 (réglages [inputs.defaults]) ; inbox_list.page_number : valeur par défaut 1 (réglages [inputs.defaults]) ; message_send.content : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; message_send.original.content : longueur admise 100000 (réglages [inputs.text_lengths]) ; message_update.content : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; people_data_key_list.page_number : valeur par défaut 1 (réglages [inputs.defaults]) ; people_event_name_list.page_number : valeur par défaut 1 (réglages [inputs.defaults]) ; people_segment_list.page_number : valeur par défaut 1 (réglages [inputs.defaults]) ; profile_conversation_list.page_number : valeur par défaut 1 (réglages [inputs.defaults]) ; profile_create.person.phone : règle phone déduite du nom ; profile_event_list.page_number : valeur par défaut 1 (réglages [inputs.defaults]) ; profile_list.page_number : valeur par défaut 1 (réglages [inputs.defaults]) ; profile_replace.person.phone : règle phone déduite du nom ; profile_update.person.phone : règle phone déduite du nom ; team_list.page_number : valeur par défaut 1 (réglages [inputs.defaults]) ; visitor_list.page_number : valeur par défaut 1 (réglages [inputs.defaults]) ; website_settings_update.contact.phone : règle phone déduite du nom
- [x] `license` : licence de la spécification : description écrite pour Lyxal d'après la documentation publique (faits seulement), sous la licence du crate
- [x] `pagination` : active_operator_list : liste sans pagination reconnue (none) ; availability_get : liste sans pagination reconnue (none) ; campaign_template_get : liste sans pagination reconnue (none) ; campaign_template_list : liste sans pagination reconnue (none) ; conversation_block_get : liste sans pagination reconnue (none) ; conversation_data_key_list : liste sans pagination reconnue (none) ; conversation_event_list : liste sans pagination reconnue (none) ; conversation_file_list : liste sans pagination reconnue (none) ; conversation_get : liste sans pagination reconnue (none) ; conversation_list : liste sans pagination reconnue (none) ; conversation_lock_get : liste sans pagination reconnue (none) ; conversation_meta_get : liste sans pagination reconnue (none) ; conversation_page_list : liste sans pagination reconnue (none) ; conversation_participant_get : liste sans pagination reconnue (none) ; conversation_relation_get : liste sans pagination reconnue (none) ; conversation_routing_get : liste sans pagination reconnue (none) ; conversation_segment_list : liste sans pagination reconnue (none) ; conversation_state_get : liste sans pagination reconnue (none) ; conversation_verify_get : liste sans pagination reconnue (none) ; helpdesk_alternate_get : liste sans pagination reconnue (none) ; helpdesk_content_get : liste sans pagination reconnue (none) ; helpdesk_entry_get : liste sans pagination reconnue (none) ; helpdesk_entry_page_get : liste sans pagination reconnue (none) ; helpdesk_feedback_list : liste sans pagination reconnue (none) ; helpdesk_get : liste sans pagination reconnue (none) ; helpdesk_locale_get : liste sans pagination reconnue (none) ; helpdesk_locale_list : liste sans pagination reconnue (none) ; helpdesk_metadata_get : liste sans pagination reconnue (none) ; helpdesk_page_get : liste sans pagination reconnue (none) ; helpdesk_page_list : liste sans pagination reconnue (none) ; helpdesk_rating_get : liste sans pagination reconnue (none) ; helpdesk_redirection_get : liste sans pagination reconnue (none) ; helpdesk_redirection_list : liste sans pagination reconnue (none) ; helpdesk_settings_get : liste sans pagination reconnue (none) ; helpdesk_tree_list : liste sans pagination reconnue (none) ; inbox_get : liste sans pagination reconnue (none) ; inbox_list : liste sans pagination reconnue (none) ; message_get : liste sans pagination reconnue (none) ; message_list : liste sans pagination reconnue (none) ; operator_availability_list : liste sans pagination reconnue (none) ; operator_get : liste sans pagination reconnue (none) ; operator_list : liste sans pagination reconnue (none) ; original_message_get : liste sans pagination reconnue (none) ; people_data_key_list : liste sans pagination reconnue (none) ; people_event_name_list : liste sans pagination reconnue (none) ; people_segment_list : liste sans pagination reconnue (none) ; people_stats_get : liste sans pagination reconnue (none) ; profile_conversation_list : liste sans pagination reconnue (none) ; profile_data_get : liste sans pagination reconnue (none) ; profile_event_list : liste sans pagination reconnue (none) ; profile_get : liste sans pagination reconnue (none) ; profile_list : liste sans pagination reconnue (none) ; profile_subscription_get : liste sans pagination reconnue (none) ; team_get : liste sans pagination reconnue (none) ; team_list : liste sans pagination reconnue (none) ; verify_settings_get : liste sans pagination reconnue (none) ; visitor_count : liste sans pagination reconnue (none) ; visitor_list : liste sans pagination reconnue (none) ; visitor_map_get : liste sans pagination reconnue (none) ; website_get : liste sans pagination reconnue (none) ; website_settings_get : liste sans pagination reconnue (none)
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 5} (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs au nom secret acceptés avec leur raison ([secrets.exceptions]) : helpdesk_settings_get:jwt_auth_url ; champs secrets retirés des réponses (output.redact) : identifier (1), jwt_secret (1), key (1), password (1) ; entrées au nom secret acceptées avec leur raison ([secrets.inputs]) : access.jwt_auth_url
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : campaign_template_delete, conversation_data_key_delete, conversation_delete, conversation_feedback_request, conversation_identity_request, conversation_report, conversation_segment_delete, conversation_transcript_send, helpdesk_entry_delete, helpdesk_locale_delete, helpdesk_redirection_delete, helpdesk_settings_update, message_delete, message_send, operator_email_send, people_data_key_delete, people_event_name_delete, people_segment_delete, profile_delete, website_settings_update
