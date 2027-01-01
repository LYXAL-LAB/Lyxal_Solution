# Couverture du connecteur `la_growth_machine`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : La Growth Machine API, version `1.0.0` (OpenAPI 3.1.0)
* Empreinte de la spécification : `sha256:4ad0eaf0a3b26c2d276f2c5ab556698b81a9f2de7ff850ddad05364787f153a7`
* Source : https://docs.lagrowthmachine.com/ (description OpenAPI publique, relevée en décembre 2026)
* Licence de la spécification : aucune licence déclarée par la description : non recopiée dans le dépôt (sha256 adde326cfb81750d757dcc70282259bbbebc2a6c9a41a8abb71da12b2b336a19), lue pour les noms, chemins et schémas
* Version du connecteur : `0.1.0`
* Opérations : 58 générées, 12 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `audiences` | `audience_create` | `POST /audiences/create` | write | — | json_pointer |
| `audiences` | `audience_get` | `GET /audiences/{audienceId}/detail` | read | — | json_pointer |
| `audiences` | `audience_import` | `POST /audiences` | write | — | json_pointer |
| `audiences` | `audience_lead_list` | `GET /audiences/{audienceId}/leads` | read | offset_limit | json_pointer |
| `audiences` | `audience_list` | `GET /audiences` | read | — | json_pointer |
| `campaigns` | `campaign_duplicate` | `POST /campaigns/{campaignId}/duplicate` | write | — | json_pointer |
| `campaigns` | `campaign_get` | `GET /campaigns/{campaignId}` | read | — | json_pointer |
| `campaigns` | `campaign_launch` | `POST /campaigns/{campaignId}/launch` | write | — | json_pointer |
| `campaigns` | `campaign_lead_stats_list` | `GET /campaigns/{campaignId}/statsleads` | read | cursor_param | json_pointer |
| `campaigns` | `campaign_list` | `GET /campaigns` | read | offset_limit | json_pointer |
| `campaigns` | `campaign_message_list` | `GET /campaigns/{campaignId}/messages` | read | — | json_pointer |
| `campaigns` | `campaign_message_update` | `POST /campaigns/{campaignId}/messages/{templateId}` | write | — | json_pointer |
| `campaigns` | `campaign_reply_agent_get` | `GET /campaigns/{campaignId}/reply-agent` | read | — | json_pointer |
| `campaigns` | `campaign_reply_agent_update` | `POST /campaigns/{campaignId}/reply-agent` | write | — | json_pointer |
| `campaigns` | `campaign_stats_get` | `GET /campaigns/{campaignId}/stats` | read | — | json_pointer |
| `campaigns` | `campaign_status_update` | `POST /campaigns/{campaignId}/status` | write | — | json_pointer |
| `campaigns` | `campaign_step_list` | `GET /campaigns/{campaignId}/steps` | read | — | json_pointer |
| `campaigns` | `campaign_step_message_add` | `POST /campaigns/{campaignId}/steps/{stepId}/message` | write | — | json_pointer |
| `campaigns` | `campaign_template_list` | `GET /campaigns/public` | read | — | json_pointer |
| `campaigns` | `campaign_update` | `POST /campaigns/{campaignId}/settings` | write | — | json_pointer |
| `campaigns` | `lead_message_delete` | `DELETE /campaigns/{campaignId}/steps/{stepId}/lead-messages/{leadId}` | write | — | json_pointer |
| `campaigns` | `lead_message_get` | `GET /campaigns/{campaignId}/steps/{stepId}/lead-messages/{leadId}` | read | — | json_pointer |
| `campaigns` | `lead_message_list` | `GET /campaigns/{campaignId}/steps/{stepId}/lead-messages` | read | cursor_param | json_pointer |
| `campaigns` | `lead_message_write` | `POST /campaigns/{campaignId}/steps/{stepId}/lead-messages/{leadId}` | write | — | json_pointer |
| `company_blacklist` | `blacklist_company_list` | `GET /company-blacklist` | read | offset_limit | json_pointer |
| `conversations` | `conversation_archive` | `POST /inbox/conversations/archive` | write | — | json_pointer |
| `conversations` | `conversation_message_list` | `GET /conversations/{conversationId}/messages` | read | — | json_pointer |
| `conversations` | `conversation_note_update` | `POST /inbox/conversations/note` | write | — | json_pointer |
| `conversations` | `conversation_search` | `GET /conversations/search` | read | cursor_param | json_pointer |
| `conversations` | `conversation_snooze` | `POST /inbox/conversations/snooze` | write | — | json_pointer |
| `conversations` | `conversation_unarchive` | `POST /inbox/conversations/unarchive` | write | — | json_pointer |
| `conversations` | `conversation_unsnooze` | `POST /inbox/conversations/unsnooze` | write | — | json_pointer |
| `credits` | `credit_get` | `GET /credits` | read | — | json_pointer |
| `crm` | `crm_contact_search` | `POST /crm/search` | read | — | json_pointer |
| `identities` | `identity_list` | `GET /identities` | read | — | json_pointer |
| `identities` | `identity_preference_delete` | `DELETE /identities/{identityId}/preferences/{preferenceId}` | write | — | json_pointer |
| `identities` | `identity_preference_list` | `GET /identities/{identityId}/preferences` | read | — | json_pointer |
| `identities` | `identity_preference_save` | `POST /identities/{identityId}/preferences` | write | — | json_pointer |
| `inbox` | `email_send` | `POST /inbox/email` | write | — | json_pointer |
| `inbox` | `linkedin_message_send` | `POST /inbox/linkedin` | write | — | json_pointer |
| `leads` | `lead_audience_remove` | `POST /leads/removefromaudience` | write | — | json_pointer |
| `leads` | `lead_conversation_list` | `GET /leads/{leadId}/conversations` | read | — | json_pointer |
| `leads` | `lead_enrich` | `POST /leads/enrich` | write | — | json_pointer |
| `leads` | `lead_enrichment_get` | `GET /leads/enrich/{enrichRequestId}` | read | — | json_pointer |
| `leads` | `lead_import_create` | `POST /leads/imports` | write | — | json_pointer |
| `leads` | `lead_import_get` | `GET /leads/imports/{importId}` | read | — | json_pointer |
| `leads` | `lead_import_list` | `GET /leads/imports` | read | offset_limit | json_pointer |
| `leads` | `lead_log_list` | `GET /leads/{leadId}/logs` | read | offset_limit | json_pointer |
| `leads` | `lead_save` | `POST /leads` | write | — | json_pointer |
| `leads` | `lead_search` | `GET /leads/search` | read | — | json_pointer |
| `leads` | `lead_status_update` | `POST /leads/status` | write | — | json_pointer |
| `manual_tasks` | `call_task_complete` | `POST /manualtasks/call/complete` | write | — | json_pointer |
| `manual_tasks` | `manual_task_list` | `GET /manualtasks` | read | offset_limit | json_pointer |
| `manual_tasks` | `message_task_complete` | `POST /manualtasks/message/complete` | write | — | json_pointer |
| `members` | `me_get` | `GET /me` | read | — | json_pointer |
| `members` | `member_list` | `GET /members` | read | — | json_pointer |
| `posts` | `post_enrich` | `POST /posts/enrich` | write | — | json_pointer |
| `workspace` | `workspace_list` | `GET /workspaces` | read | — | json_pointer |

Écrites à la main et gardées : `blacklist_company_add`, `blacklist_company_remove`, `conversation_changes`, `lead_unsubscribe`, `workspace_whoami`.

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `DELETE /inboxWebhooks/{webhookId}` | webhooks non signés : non repris (interrogation des conversations) | réglages |
| `GET /campaigns/accessible/{code}` | code d'accès dans le chemin | réglages |
| `GET /inboxWebhooks` | webhooks non signés : non repris (interrogation des conversations) | réglages |
| `POST /campaigns/duplicate/accessible/{code}` | code d'accès dans le chemin | réglages |
| `POST /campaigns/{campaignId}/lead-messages` | lot : un message refusé est rendu dans une réponse 200 ; employer l'opération sur un message | réglages |
| `POST /campaigns/{campaignId}/share-by-code` | rend un code qui ouvre la campagne à un autre compte | réglages |
| `POST /campaigns/{campaignId}/stop-sharing-by-code` | partage par code non repris | réglages |
| `POST /company-blacklist` | lot : un domaine refusé est rendu dans une réponse 200 ; écrite à la main pour un domaine (blacklist_company_add) | réglages |
| `POST /company-blacklist/remove` | lot : un domaine refusé est rendu dans une réponse 200 ; écrite à la main pour un domaine (blacklist_company_remove) | réglages |
| `POST /inboxWebhooks` | webhooks non signés, jeton jamais rendu : non repris (interrogation des conversations) | réglages |
| `POST /leads/unsubscribe` | lot : une ligne refusée est rendue dans une réponse 200 ; écrite à la main pour un contact (lead_unsubscribe) | réglages |
| `POST /leads/visitors/{provider}/{audienceId}` | adresse appelée par un autre service (visiteurs d'un site) | réglages |

## Écarts depuis la génération précédente

Première génération (version `0.1.0`, spécification `1.0.0`).

## Points à relire

- [x] `auth` : moyens bearer : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai workspace_whoami ; « qui suis-je » workspace_whoami
- [x] `cases` : textes d'exemple remplacés par des textes fictifs ([cases.replace]) : 2
- [x] `effects` : POST /crm/search : effet read imposé par les réglages
- [x] `i18n` : clés lyxal_i18n connect.la_growth_machine.name, connect.la_growth_machine.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : campaign_message_update.new_html : longueur admise 65536 (réglages [inputs.text_lengths]) ; campaign_step_message_add.new_html : longueur admise 65536 (réglages [inputs.text_lengths]) ; conversation_search.audienceIds : liste sans explode lue comme un texte à virgules ; conversation_search.campaignIds : liste sans explode lue comme un texte à virgules ; conversation_search.identityIds : liste sans explode lue comme un texte à virgules ; conversation_search.lastMessageStatus : liste sans explode lue comme un texte à virgules ; conversation_search.lastMessageType : liste sans explode lue comme un texte à virgules ; conversation_search.leadIds : liste sans explode lue comme un texte à virgules ; conversation_search.status : liste sans explode lue comme un texte à virgules ; email_send.message.html : longueur admise 262144 (réglages [inputs.text_lengths]) ; email_send.message.text : longueur admise 262144 (réglages [inputs.text_lengths]) ; en-tête X-LGM-Workspace non repris (réglages [inputs] headers_omitted) ; lead_audience_remove.audience : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; lead_message_write.new_html : longueur admise 65536 (réglages [inputs.text_lengths]) ; lead_save.phone : règle phone déduite du nom ; lead_status_update.campaign : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; linkedin_message_send.message : longueur admise 65536 (réglages [inputs.text_lengths]) ; message_task_complete.message : longueur admise 65536 (réglages [inputs.text_lengths]) ; paramètre getLeadsBefore non repris (réglages [inputs] query_omitted)
- [x] `license` : licence de la spécification : aucune licence déclarée par la description : non recopiée dans le dépôt (sha256 adde326cfb81750d757dcc70282259bbbebc2a6c9a41a8abb71da12b2b336a19), lue pour les noms, chemins et schémas
- [x] `output` : conversation_message_list : réponse entière (restricted à côté de data) ; lead_conversation_list : réponse entière (restricted à côté de data) ; lead_search : réponse entière (lead à côté de recentLogs) ; workspace_list : réponse entière (multiWorkspace à côté de workspaces)
- [x] `pagination` : audience_list : liste sans pagination reconnue (none) ; campaign_message_list : liste sans pagination reconnue (none) ; campaign_step_list : liste sans pagination reconnue (none) ; campaign_template_list : liste sans pagination reconnue (none) ; crm_contact_search : liste sans pagination reconnue (none) ; identity_list : liste sans pagination reconnue (none) ; identity_preference_list : liste sans pagination reconnue (none) ; member_list : liste sans pagination reconnue (none)
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 2} (documentation du service) et limites des réponses (4 Mio)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : campaign_launch, campaign_reply_agent_update, campaign_status_update, email_send, identity_preference_delete, lead_enrich, lead_message_delete, lead_message_write, lead_status_update, linkedin_message_send, message_task_complete, post_enrich
