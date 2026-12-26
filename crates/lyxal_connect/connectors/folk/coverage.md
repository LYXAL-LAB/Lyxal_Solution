# Couverture du connecteur `folk`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Folk External API, version `2025-06-09` (OpenAPI 3.1.0)
* Empreinte de la spécification : `sha256:3bd5681a639185674eee3df0b563e35fcf579c4e3d5cd02004435c258b2394c2`
* Source : non notée
* Licence de la spécification : aucune licence déclarée par la description : non recopiée dans le dépôt (sha256 3bd5681a639185674eee3df0b563e35fcf579c4e3d5cd02004435c258b2394c2, relevée en décembre 2026), lue pour les noms, chemins et schémas
* Version du connecteur : `0.1.0`
* Opérations : 90 générées, 18 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `campaigns` | `campaign_cancel_schedule` | `POST /v1/campaigns/{campaignId}/cancel-schedule` | write | — | json_pointer |
| `campaigns` | `campaign_create` | `POST /v1/campaigns` | write | — | json_pointer |
| `campaigns` | `campaign_delete` | `DELETE /v1/campaigns/{campaignId}` | write | — | json_pointer |
| `campaigns` | `campaign_draft` | `POST /v1/campaigns/{campaignId}/draft` | write | — | json_pointer |
| `campaigns` | `campaign_get` | `GET /v1/campaigns/{campaignId}` | read | — | json_pointer |
| `campaigns` | `campaign_launch` | `POST /v1/campaigns/{campaignId}/launch` | write | — | json_pointer |
| `campaigns` | `campaign_list` | `GET /v1/campaigns` | read | next_url | json_pointer |
| `campaigns` | `campaign_message_get` | `GET /v1/campaigns/{campaignId}/messages/{messageId}` | read | — | json_pointer |
| `campaigns` | `campaign_message_list` | `GET /v1/campaigns/{campaignId}/messages` | read | next_url | json_pointer |
| `campaigns` | `campaign_message_update` | `PATCH /v1/campaigns/{campaignId}/messages/{messageId}` | write | — | json_pointer |
| `campaigns` | `campaign_recipient_delete` | `DELETE /v1/campaigns/{campaignId}/recipients/{contactId}` | write | — | json_pointer |
| `campaigns` | `campaign_review` | `POST /v1/campaigns/{campaignId}/review` | write | — | json_pointer |
| `campaigns` | `campaign_stop` | `POST /v1/campaigns/{campaignId}/stop` | write | — | json_pointer |
| `campaigns` | `campaign_update` | `PATCH /v1/campaigns/{campaignId}` | write | — | json_pointer |
| `campaigns` | `campaign_variable_list` | `GET /v1/campaigns/{campaignId}/variables` | read | next_url | json_pointer |
| `campaigns` | `message_sender_list` | `GET /v1/message-senders` | read | next_url | json_pointer |
| `companies` | `company_create` | `POST /v1/companies` | write | — | json_pointer |
| `companies` | `company_delete` | `DELETE /v1/companies/{companyId}` | write | — | json_pointer |
| `companies` | `company_get` | `GET /v1/companies/{companyId}` | read | — | json_pointer |
| `companies` | `company_list` | `GET /v1/companies` | read | next_url | json_pointer |
| `companies` | `company_research_create` | `POST /v1/company-researches` | write | — | json_pointer |
| `companies` | `company_research_get` | `GET /v1/company-researches/{researchId}` | read | next_url | json_pointer |
| `companies` | `company_research_list` | `GET /v1/company-researches` | read | next_url | json_pointer |
| `companies` | `company_search` | `POST /v1/companies/search` | read | next_url | json_pointer |
| `companies` | `company_update` | `PATCH /v1/companies/{companyId}` | write | — | json_pointer |
| `groups` | `group_create` | `POST /v1/groups` | write | — | json_pointer |
| `groups` | `group_custom_field_create` | `POST /v1/groups/{groupId}/custom-fields/{entityType}` | write | — | json_pointer |
| `groups` | `group_custom_field_get` | `GET /v1/groups/{groupId}/custom-fields/{entityType}/{customFieldName}` | read | — | json_pointer |
| `groups` | `group_custom_field_list` | `GET /v1/groups/{groupId}/custom-fields/{entityType}` | read | next_url | json_pointer |
| `groups` | `group_custom_field_update` | `PATCH /v1/groups/{groupId}/custom-fields/{entityType}/{customFieldName}` | write | — | json_pointer |
| `groups` | `group_list` | `GET /v1/groups` | read | next_url | json_pointer |
| `groups` | `group_member_create` | `POST /v1/groups/{groupId}/members` | write | — | json_pointer |
| `groups` | `group_member_delete` | `DELETE /v1/groups/{groupId}/members/{userId}` | write | — | json_pointer |
| `groups` | `group_member_list` | `GET /v1/groups/{groupId}/members` | read | next_url | json_pointer |
| `groups` | `group_member_update` | `PATCH /v1/groups/{groupId}/members/{userId}` | write | — | json_pointer |
| `groups` | `group_update` | `PATCH /v1/groups/{groupId}` | write | — | json_pointer |
| `notes` | `interaction_create` | `POST /v1/interactions` | write | — | json_pointer |
| `notes` | `interaction_delete` | `DELETE /v1/interactions/{interactionId}` | write | — | json_pointer |
| `notes` | `interaction_get` | `GET /v1/interactions/{interactionId}` | read | — | json_pointer |
| `notes` | `interaction_list` | `GET /v1/interactions` | read | next_url | json_pointer |
| `notes` | `interaction_update` | `PATCH /v1/interactions/{interactionId}` | write | — | json_pointer |
| `notes` | `note_create` | `POST /v1/notes` | write | — | json_pointer |
| `notes` | `note_delete` | `DELETE /v1/notes/{noteId}` | write | — | json_pointer |
| `notes` | `note_get` | `GET /v1/notes/{noteId}` | read | — | json_pointer |
| `notes` | `note_list` | `GET /v1/notes` | read | next_url | json_pointer |
| `notes` | `note_update` | `PATCH /v1/notes/{noteId}` | write | — | json_pointer |
| `objects` | `object_create` | `POST /v1/groups/{groupId}/{objectType}` | write | — | json_pointer |
| `objects` | `object_delete` | `DELETE /v1/groups/{groupId}/{objectType}/{objectId}` | write | — | json_pointer |
| `objects` | `object_get` | `GET /v1/groups/{groupId}/{objectType}/{objectId}` | read | — | json_pointer |
| `objects` | `object_list` | `GET /v1/groups/{groupId}/{objectType}` | read | next_url | json_pointer |
| `objects` | `object_search` | `POST /v1/groups/{groupId}/{objectType}/search` | read | next_url | json_pointer |
| `objects` | `object_update` | `PATCH /v1/groups/{groupId}/{objectType}/{objectId}` | write | — | json_pointer |
| `people` | `person_create` | `POST /v1/people` | write | — | json_pointer |
| `people` | `person_delete` | `DELETE /v1/people/{personId}` | write | — | json_pointer |
| `people` | `person_enrichment_create` | `POST /v1/person-enrichments` | write | — | json_pointer |
| `people` | `person_enrichment_get` | `GET /v1/person-enrichments/{enrichmentId}` | read | next_url | json_pointer |
| `people` | `person_enrichment_list` | `GET /v1/person-enrichments` | read | next_url | json_pointer |
| `people` | `person_get` | `GET /v1/people/{personId}` | read | — | json_pointer |
| `people` | `person_list` | `GET /v1/people` | read | next_url | json_pointer |
| `people` | `person_search` | `POST /v1/people/search` | read | next_url | json_pointer |
| `people` | `person_update` | `PATCH /v1/people/{personId}` | write | — | json_pointer |
| `tasks` | `task_create` | `POST /v1/tasks` | write | — | json_pointer |
| `tasks` | `task_delete` | `DELETE /v1/tasks/{taskId}` | write | — | json_pointer |
| `tasks` | `task_get` | `GET /v1/tasks/{taskId}` | read | — | json_pointer |
| `tasks` | `task_list` | `GET /v1/tasks` | read | next_url | json_pointer |
| `tasks` | `task_mark_as_done` | `POST /v1/tasks/{taskId}/mark-as-done` | write | — | json_pointer |
| `tasks` | `task_mark_as_todo` | `POST /v1/tasks/{taskId}/mark-as-todo` | write | — | json_pointer |
| `tasks` | `task_update` | `PATCH /v1/tasks/{taskId}` | write | — | json_pointer |
| `views` | `dashboard_chart_create` | `POST /v1/dashboards/{dashboardId}/charts` | write | — | json_pointer |
| `views` | `dashboard_chart_delete` | `DELETE /v1/dashboards/{dashboardId}/charts/{chartId}` | write | — | json_pointer |
| `views` | `dashboard_chart_get` | `GET /v1/dashboards/{dashboardId}/charts/{chartId}` | read | — | json_pointer |
| `views` | `dashboard_chart_update` | `PATCH /v1/dashboards/{dashboardId}/charts/{chartId}` | write | — | json_pointer |
| `views` | `dashboard_create` | `POST /v1/dashboards` | write | — | json_pointer |
| `views` | `dashboard_delete` | `DELETE /v1/dashboards/{dashboardId}` | write | — | json_pointer |
| `views` | `dashboard_get` | `GET /v1/dashboards/{dashboardId}` | read | — | json_pointer |
| `views` | `dashboard_list` | `GET /v1/dashboards` | read | next_url | json_pointer |
| `views` | `dashboard_update` | `PATCH /v1/dashboards/{dashboardId}` | write | — | json_pointer |
| `views` | `view_create` | `POST /v1/views` | write | — | json_pointer |
| `views` | `view_delete` | `DELETE /v1/views/{viewId}` | write | — | json_pointer |
| `views` | `view_get` | `GET /v1/views/{viewId}` | read | — | json_pointer |
| `views` | `view_list` | `GET /v1/views` | read | next_url | json_pointer |
| `views` | `view_update` | `PATCH /v1/views/{viewId}` | write | — | json_pointer |
| `workspace` | `credit_get` | `GET /v1/credits` | read | next_url | json_pointer |
| `workspace` | `user_get` | `GET /v1/users/{userId}` | read | — | json_pointer |
| `workspace` | `user_list` | `GET /v1/users` | read | next_url | json_pointer |
| `workspace` | `user_me_get` | `GET /v1/users/me` | read | — | json_pointer |
| `workspace` | `webhook_delete` | `DELETE /v1/webhooks/{webhookId}` | write | — | json_pointer |
| `workspace` | `webhook_get` | `GET /v1/webhooks/{webhookId}` | read | — | json_pointer |
| `workspace` | `webhook_list` | `GET /v1/webhooks` | read | next_url | json_pointer |
| `workspace` | `webhook_update` | `PATCH /v1/webhooks/{webhookId}` | write | — | json_pointer |

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `DELETE /v1/reminders/{reminderId}` | dépréciée par la spécification | automatique |
| `GET /v1/interactions/past` | dépréciée par la spécification | automatique |
| `GET /v1/interactions/upcoming` | dépréciée par la spécification | automatique |
| `GET /v1/reminders` | dépréciée par la spécification | automatique |
| `GET /v1/reminders/{reminderId}` | dépréciée par la spécification | automatique |
| `PATCH /v1/reminders/{reminderId}` | dépréciée par la spécification | automatique |
| `POST /v1/campaigns/{campaignId}/messages/batch/update` | lot : un message refusé est rendu dans une réponse 200 ; employer l'opération sur un message | réglages |
| `POST /v1/companies/batch/create` | lot : une fiche refusée est rendue dans une réponse 200 ; employer l'opération sur une fiche | réglages |
| `POST /v1/companies/batch/delete` | lot : une fiche refusée est rendue dans une réponse 200 ; employer l'opération sur une fiche | réglages |
| `POST /v1/companies/batch/update` | lot : une fiche refusée est rendue dans une réponse 200 ; employer l'opération sur une fiche | réglages |
| `POST /v1/groups/{groupId}/{objectType}/batch/create` | lot : une fiche refusée est rendue dans une réponse 200 ; employer l'opération sur une fiche | réglages |
| `POST /v1/groups/{groupId}/{objectType}/batch/delete` | lot : une fiche refusée est rendue dans une réponse 200 ; employer l'opération sur une fiche | réglages |
| `POST /v1/groups/{groupId}/{objectType}/batch/update` | lot : une fiche refusée est rendue dans une réponse 200 ; employer l'opération sur une fiche | réglages |
| `POST /v1/people/batch/create` | lot : une fiche refusée est rendue dans une réponse 200 ; employer l'opération sur une fiche | réglages |
| `POST /v1/people/batch/delete` | lot : une fiche refusée est rendue dans une réponse 200 ; employer l'opération sur une fiche | réglages |
| `POST /v1/people/batch/update` | lot : une fiche refusée est rendue dans une réponse 200 ; employer l'opération sur une fiche | réglages |
| `POST /v1/reminders` | dépréciée par la spécification | automatique |
| `POST /v1/webhooks` | rend le secret de signature du webhook : à créer dans folk | réglages |

## Écarts depuis la génération précédente

Première génération (version `0.1.0`, spécification `2025-06-09`).

## Points à relire

- [x] `auth` : moyens bearer : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai user_me_get ; « qui suis-je » absent
- [x] `cases` : company_research_create : exemple de réponse sans /data/items : liste vide ajoutée au cas ; person_enrichment_create : exemple de réponse sans /data/items : liste vide ajoutée au cas
- [x] `effects` : POST /v1/companies/search : effet read imposé par les réglages ; POST /v1/groups/{groupId}/{objectType}/search : effet read imposé par les réglages ; POST /v1/people/search : effet read imposé par les réglages
- [x] `excluded` : exclusions automatiques à confirmer (ou opérations à écrire à la main) : DELETE /v1/reminders/{reminderId}, GET /v1/interactions/past, GET /v1/interactions/upcoming, GET /v1/reminders, GET /v1/reminders/{reminderId}, PATCH /v1/reminders/{reminderId}, POST /v1/reminders
- [x] `i18n` : clés lyxal_i18n connect.folk.name, connect.folk.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : PATCH /v1/webhooks/{webhookId} : propriétés du corps non reprises (réglages [inputs.body_omitted]) : targetUrl ; campaign_create.recipients : oneOf : forme la plus large (taille sérialisée bornée) ; campaign_create.sender : anyOf : forme la plus large (taille sérialisée bornée) ; campaign_create.steps[].sender : anyOf : forme la plus large (taille sérialisée bornée) ; campaign_update.sender : anyOf : forme la plus large (taille sérialisée bornée) ; campaign_update.steps[].sender : anyOf : forme la plus large (taille sérialisée bornée) ; company_create.foundation_year : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; company_create.funding_raised : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; company_update.foundation_year : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; company_update.funding_raised : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; dashboard_chart_update.filter.conditions[].value : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; dashboard_chart_update.measure : oneOf : forme la plus large (taille sérialisée bornée) ; group_custom_field_update.config : oneOf : forme la plus large (taille sérialisée bornée) ; interaction_create.activity_type : anyOf : première forme retenue ; interaction_create.type : anyOf : première forme retenue ; interaction_get.interaction_id : anyOf : première forme retenue ; interaction_list.imported_types : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; interaction_list.user_id : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; interaction_update.activity_type : anyOf : première forme retenue ; paramètre combinator non repris (réglages [inputs] query_omitted) ; paramètre filter non repris (réglages [inputs] query_omitted) ; person_create.birthday : anyOf : première forme retenue ; person_update.birthday : anyOf : première forme retenue ; view_update.filter.conditions[].value : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; view_update.position : anyOf : forme la plus large (taille sérialisée bornée)
- [x] `license` : licence de la spécification : aucune licence déclarée par la description : non recopiée dans le dépôt (sha256 3bd5681a639185674eee3df0b563e35fcf579c4e3d5cd02004435c258b2394c2, relevée en décembre 2026), lue pour les noms, chemins et schémas
- [x] `polling` : déclencheurs polling proposés (opération de liste à réponse propre { items, cursor }, CONNECTORS.md §15) : note_list (createdAfter)
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 8} (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs au nom secret acceptés avec leur raison ([secrets.exceptions]) : campaign_variable_list:token ; champs secrets retirés des réponses (output.redact) : redactedSigningSecret (3), targetUrl (3)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : campaign_delete, campaign_launch, campaign_recipient_delete, company_delete, company_research_create, dashboard_chart_delete, dashboard_delete, group_member_create, group_member_delete, group_member_update, interaction_delete, note_delete, object_delete, person_delete, person_enrichment_create, task_delete, view_delete, webhook_delete
