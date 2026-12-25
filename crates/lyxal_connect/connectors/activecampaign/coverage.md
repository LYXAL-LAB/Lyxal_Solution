# Couverture du connecteur `activecampaign`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : ActiveCampaign API v3 (blocs OpenAPI des pages de la référence), version `3` (OpenAPI 3.1.0)
* Empreinte de la spécification : `sha256:91d2c30fc692beac00c7af22c48e2a839ec6c026ddd0b1799c2a7ce992535db9`
* Source : https://developers.activecampaign.com/llms.txt (index de la référence ; blocs OpenAPI de ses pages, extraits le 2026-12-24, non recopiés)
* Licence de la spécification : aucune licence déclarée par la description : non recopiée dans le dépôt, lue pour les noms, chemins et schémas
* Version du connecteur : `0.1.0`
* Opérations : 196 générées, 377 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `accounts` | `account_contact_create` | `POST /accountContacts` | write | — | json_pointer |
| `accounts` | `account_contact_delete` | `DELETE /accountContacts/{id}` | write | — | json_pointer |
| `accounts` | `account_contact_get` | `GET /accountContacts/{id}` | read | — | json_pointer |
| `accounts` | `account_contact_list` | `GET /accountContacts` | read | offset_limit | json_pointer |
| `accounts` | `account_contact_update` | `PUT /accountContacts/{id}` | write | — | json_pointer |
| `accounts` | `account_create` | `POST /accounts` | write | — | json_pointer |
| `accounts` | `account_delete` | `DELETE /accounts/{id}` | write | — | json_pointer |
| `accounts` | `account_field_create` | `POST /accountCustomFieldMeta` | write | — | json_pointer |
| `accounts` | `account_field_delete` | `DELETE /accountCustomFieldMeta/{id}` | write | — | json_pointer |
| `accounts` | `account_field_get` | `GET /accountCustomFieldMeta/{id}` | read | — | json_pointer |
| `accounts` | `account_field_list` | `GET /accountCustomFieldMeta` | read | offset_limit | json_pointer |
| `accounts` | `account_field_update` | `PUT /accountCustomFieldMeta/{id}` | write | — | json_pointer |
| `accounts` | `account_field_value_create` | `POST /accountCustomFieldData` | write | — | json_pointer |
| `accounts` | `account_field_value_delete` | `DELETE /accountCustomFieldData/{id}` | write | — | json_pointer |
| `accounts` | `account_field_value_get` | `GET /accountCustomFieldData/{id}` | read | — | json_pointer |
| `accounts` | `account_field_value_list` | `GET /accountCustomFieldData` | read | offset_limit | json_pointer |
| `accounts` | `account_field_value_update` | `PUT /accountCustomFieldData/{id}` | write | — | json_pointer |
| `accounts` | `account_get` | `GET /accounts/{id}` | read | — | json_pointer |
| `accounts` | `account_list` | `GET /accounts` | read | offset_limit | json_pointer |
| `accounts` | `account_note_create` | `POST /accounts/{id}/notes` | write | — | json_pointer |
| `accounts` | `account_note_update` | `PUT /accounts/{id}/notes/{noteId}` | write | — | json_pointer |
| `accounts` | `account_update` | `PUT /accounts/{id}` | write | — | json_pointer |
| `automations` | `automation_block_list` | `GET /automations/{id}/blocks` | read | — | json_pointer |
| `automations` | `automation_entry_create` | `POST /contactAutomations` | write | — | json_pointer |
| `automations` | `automation_entry_delete` | `DELETE /contactAutomations/{id}` | write | — | json_pointer |
| `automations` | `automation_entry_get` | `GET /contactAutomations/{id}` | read | — | json_pointer |
| `automations` | `automation_entry_list` | `GET /contactAutomations` | read | offset_limit | json_pointer |
| `automations` | `automation_get` | `GET /automations/{id}` | read | — | json_pointer |
| `automations` | `automation_list` | `GET /automations` | read | offset_limit | json_pointer |
| `automations` | `automation_trigger_list` | `GET /automations/{id}/triggers` | read | — | json_pointer |
| `campaigns` | `address_create` | `POST /addresses` | write | — | json_pointer |
| `campaigns` | `address_delete` | `DELETE /addresses/{id}` | write | — | json_pointer |
| `campaigns` | `address_get` | `GET /addresses/{id}` | read | — | json_pointer |
| `campaigns` | `address_list` | `GET /addresses` | read | offset_limit | json_pointer |
| `campaigns` | `address_update` | `PUT /addresses/{id}` | write | — | json_pointer |
| `campaigns` | `campaign_bounce_list` | `GET /campaigns/{campaignId}/reports/bounces` | read | offset_limit | json_pointer |
| `campaigns` | `campaign_copy` | `POST /campaigns/{id}/copy` | write | — | json_pointer |
| `campaigns` | `campaign_create` | `POST /campaign` | write | — | json_pointer |
| `campaigns` | `campaign_get` | `GET /campaigns/{id}` | read | — | json_pointer |
| `campaigns` | `campaign_list` | `GET /campaigns` | read | offset_limit | json_pointer |
| `campaigns` | `campaign_message_list` | `GET /campaigns/{id}/campaignMessages` | read | — | json_pointer |
| `campaigns` | `campaign_open_list` | `GET /campaigns/{campaignId}/reports/opens` | read | offset_limit | json_pointer |
| `campaigns` | `campaign_pause` | `PUT /campaigns/{campaignId}/pause` | write | — | json_pointer |
| `campaigns` | `campaign_report_get` | `GET /campaigns/{campaignId}/reportTotals` | read | — | json_pointer |
| `campaigns` | `campaign_resume` | `PUT /campaigns/{campaignId}/resume` | write | — | json_pointer |
| `campaigns` | `campaign_stop` | `PUT /campaigns/{campaignId}/stop` | write | — | json_pointer |
| `campaigns` | `campaign_unopen_list` | `GET /campaigns/{campaignId}/reports/unopens` | read | offset_limit | json_pointer |
| `campaigns` | `campaign_unsubscribe_list` | `GET /campaigns/{campaignId}/reports/unsubscribes` | read | offset_limit | json_pointer |
| `campaigns` | `campaign_update` | `PUT /campaigns/{id}/edit` | write | — | json_pointer |
| `campaigns` | `form_get` | `GET /forms/{id}` | read | — | json_pointer |
| `campaigns` | `form_list` | `GET /forms` | read | offset_limit | json_pointer |
| `campaigns` | `message_create` | `POST /messages` | write | — | json_pointer |
| `campaigns` | `message_delete` | `DELETE /messages/{id}` | write | — | json_pointer |
| `campaigns` | `message_get` | `GET /messages/{id}` | read | — | json_pointer |
| `campaigns` | `message_list` | `GET /messages` | read | offset_limit | json_pointer |
| `campaigns` | `message_update` | `PUT /messages/{id}` | write | — | json_pointer |
| `campaigns` | `template_get` | `GET /templates/{id}` | read | — | json_pointer |
| `campaigns` | `template_list` | `GET /templates` | read | offset_limit | json_pointer |
| `contacts` | `contact_account_list` | `GET /contacts/{id}/accountContacts` | read | — | json_pointer |
| `contacts` | `contact_activity_list` | `GET /activities` | read | offset_limit | json_pointer |
| `contacts` | `contact_automation_list` | `GET /contacts/{id}/contactAutomations` | read | — | json_pointer |
| `contacts` | `contact_bounce_list` | `GET /contacts/{id}/bounceLogs` | read | — | json_pointer |
| `contacts` | `contact_create` | `POST /contacts` | write | — | json_pointer |
| `contacts` | `contact_deal_link_list` | `GET /contacts/{id}/contactDeals` | read | — | json_pointer |
| `contacts` | `contact_deal_list` | `GET /contacts/{id}/deals` | read | — | json_pointer |
| `contacts` | `contact_delete` | `DELETE /contacts/{id}` | write | — | json_pointer |
| `contacts` | `contact_field_value_list` | `GET /contacts/{id}/fieldValues` | read | — | json_pointer |
| `contacts` | `contact_get` | `GET /contacts/{id}` | read | — | json_pointer |
| `contacts` | `contact_import_get` | `GET /import/info` | read | — | json_pointer |
| `contacts` | `contact_import_status_list` | `GET /import/bulk_import` | read | — | json_pointer |
| `contacts` | `contact_list` | `GET /contacts` | read | offset_limit | json_pointer |
| `contacts` | `contact_merge` | `POST /contact/merge` | write | — | json_pointer |
| `contacts` | `contact_note_create` | `POST /contacts/{contactId}/notes` | write | — | json_pointer |
| `contacts` | `contact_note_list` | `GET /contacts/{contactId}/notes` | read | — | json_pointer |
| `contacts` | `contact_score_list` | `GET /contacts/{id}/scoreValues` | read | — | json_pointer |
| `contacts` | `contact_subscription_list` | `GET /contacts/{id}/contactLists` | read | — | json_pointer |
| `contacts` | `contact_subscription_set` | `POST /contactLists` | write | — | json_pointer |
| `contacts` | `contact_sync` | `POST /contact/sync` | write | — | json_pointer |
| `contacts` | `contact_tag_add` | `POST /contactTags` | write | — | json_pointer |
| `contacts` | `contact_tag_link_list` | `GET /contacts/{id}/contactTags` | read | — | json_pointer |
| `contacts` | `contact_tag_remove` | `DELETE /contactTags/{id}` | write | — | json_pointer |
| `contacts` | `contact_update` | `PUT /contacts/{id}` | write | — | json_pointer |
| `custom_objects` | `object_record_delete` | `DELETE /customObjects/records/{schemaId}/{recordId}` | write | — | json_pointer |
| `custom_objects` | `object_record_external_delete` | `DELETE /customObjects/records/{schemaId}/external/{externalId}` | write | — | json_pointer |
| `custom_objects` | `object_record_external_get` | `GET /customObjects/records/{schemaId}/external/{externalId}` | read | — | json_pointer |
| `custom_objects` | `object_record_get` | `GET /customObjects/records/{schemaId}/{recordId}` | read | — | json_pointer |
| `custom_objects` | `object_record_list` | `GET /customObjects/records/{schemaId}` | read | offset_limit | json_pointer |
| `custom_objects` | `object_record_save` | `POST /customObjects/records/{schemaId}` | write | — | json_pointer |
| `custom_objects` | `object_schema_get` | `GET /customObjects/schemas/{id}` | read | — | json_pointer |
| `custom_objects` | `object_schema_list` | `GET /customObjects/schemas` | read | offset_limit | json_pointer |
| `deals` | `deal_activity_list` | `GET /dealActivities` | read | offset_limit | json_pointer |
| `deals` | `deal_contact_create` | `POST /contactDeals` | write | — | json_pointer |
| `deals` | `deal_contact_delete` | `DELETE /contactDeals/{id}` | write | — | json_pointer |
| `deals` | `deal_contact_get` | `GET /contactDeals/{id}` | read | — | json_pointer |
| `deals` | `deal_contact_list` | `GET /contactDeals` | read | offset_limit | json_pointer |
| `deals` | `deal_contact_update` | `PUT /contactDeals/{id}` | write | — | json_pointer |
| `deals` | `deal_create` | `POST /deals` | write | — | json_pointer |
| `deals` | `deal_delete` | `DELETE /deals/{id}` | write | — | json_pointer |
| `deals` | `deal_field_create` | `POST /dealCustomFieldMeta` | write | — | json_pointer |
| `deals` | `deal_field_delete` | `DELETE /dealCustomFieldMeta/{id}` | write | — | json_pointer |
| `deals` | `deal_field_get` | `GET /dealCustomFieldMeta/{id}` | read | — | json_pointer |
| `deals` | `deal_field_list` | `GET /dealCustomFieldMeta` | read | offset_limit | json_pointer |
| `deals` | `deal_field_update` | `PUT /dealCustomFieldMeta/{id}` | write | — | json_pointer |
| `deals` | `deal_field_value_create` | `POST /dealCustomFieldData` | write | — | json_pointer |
| `deals` | `deal_field_value_delete` | `DELETE /dealCustomFieldData/{id}` | write | — | json_pointer |
| `deals` | `deal_field_value_get` | `GET /dealCustomFieldData/{id}` | read | — | json_pointer |
| `deals` | `deal_field_value_list` | `GET /dealCustomFieldData` | read | offset_limit | json_pointer |
| `deals` | `deal_field_value_update` | `PUT /dealCustomFieldData/{id}` | write | — | json_pointer |
| `deals` | `deal_get` | `GET /deals/{id}` | read | — | json_pointer |
| `deals` | `deal_list` | `GET /deals` | read | offset_limit | json_pointer |
| `deals` | `deal_note_create` | `POST /deals/{id}/notes` | write | — | json_pointer |
| `deals` | `deal_note_update` | `PUT /deals/{id}/notes/{noteId}` | write | — | json_pointer |
| `deals` | `deal_owner_bulk_update` | `PATCH /deals/bulkUpdate` | write | — | json_pointer |
| `deals` | `deal_role_create` | `POST /dealRoles` | write | — | json_pointer |
| `deals` | `deal_role_delete` | `DELETE /dealRoles/{id}` | write | — | json_pointer |
| `deals` | `deal_role_list` | `GET /dealRoles` | read | offset_limit | json_pointer |
| `deals` | `deal_stage_create` | `POST /dealStages` | write | — | json_pointer |
| `deals` | `deal_stage_deal_move` | `PUT /dealStages/{id}/deals` | write | — | json_pointer |
| `deals` | `deal_stage_delete` | `DELETE /dealStages/{id}` | write | — | json_pointer |
| `deals` | `deal_stage_get` | `GET /dealStages/{id}` | read | — | json_pointer |
| `deals` | `deal_stage_list` | `GET /dealStages` | read | offset_limit | json_pointer |
| `deals` | `deal_stage_update` | `PUT /dealStages/{id}` | write | — | json_pointer |
| `deals` | `deal_update` | `PUT /deals/{id}` | write | — | json_pointer |
| `deals` | `pipeline_create` | `POST /dealGroups` | write | — | json_pointer |
| `deals` | `pipeline_delete` | `DELETE /dealGroups/{id}` | write | — | json_pointer |
| `deals` | `pipeline_get` | `GET /dealGroups/{id}` | read | — | json_pointer |
| `deals` | `pipeline_list` | `GET /dealGroups` | read | offset_limit | json_pointer |
| `deals` | `pipeline_update` | `PUT /dealGroups/{id}` | write | — | json_pointer |
| `ecommerce` | `connection_create` | `POST /connections` | write | — | json_pointer |
| `ecommerce` | `connection_delete` | `DELETE /connections/{id}` | write | — | json_pointer |
| `ecommerce` | `connection_get` | `GET /connections/{id}` | read | — | json_pointer |
| `ecommerce` | `connection_list` | `GET /connections` | read | offset_limit | json_pointer |
| `ecommerce` | `connection_update` | `PUT /connections/{id}` | write | — | json_pointer |
| `ecommerce` | `customer_create` | `POST /ecomCustomers` | write | — | json_pointer |
| `ecommerce` | `customer_delete` | `DELETE /ecomCustomers/{id}` | write | — | json_pointer |
| `ecommerce` | `customer_get` | `GET /ecomCustomers/{id}` | read | — | json_pointer |
| `ecommerce` | `customer_list` | `GET /ecomCustomers` | read | offset_limit | json_pointer |
| `ecommerce` | `customer_update` | `PUT /ecomCustomers/{id}` | write | — | json_pointer |
| `ecommerce` | `order_create` | `POST /ecomOrders` | write | — | json_pointer |
| `ecommerce` | `order_delete` | `DELETE /ecomOrders/{ecomOrderId}` | write | — | json_pointer |
| `ecommerce` | `order_get` | `GET /ecomOrders/{ecomOrderId}` | read | — | json_pointer |
| `ecommerce` | `order_item_list` | `GET /ecomOrders/{id}/orderProducts` | read | — | json_pointer |
| `ecommerce` | `order_list` | `GET /ecomOrders` | read | offset_limit | json_pointer |
| `ecommerce` | `order_product_list` | `GET /ecomOrderProducts` | read | offset_limit | json_pointer |
| `ecommerce` | `order_update` | `PUT /ecomOrders/{ecomOrderId}` | write | — | json_pointer |
| `fields` | `field_create` | `POST /fields` | write | — | json_pointer |
| `fields` | `field_delete` | `DELETE /fields/{id}` | write | — | json_pointer |
| `fields` | `field_get` | `GET /fields/{id}` | read | — | json_pointer |
| `fields` | `field_list` | `GET /fields` | read | offset_limit | json_pointer |
| `fields` | `field_list_link_create` | `POST /fieldRels` | write | — | json_pointer |
| `fields` | `field_option_bulk_create` | `POST /fieldOption/bulk` | write | — | json_pointer |
| `fields` | `field_option_delete` | `DELETE /fieldOptions/{id}` | write | — | json_pointer |
| `fields` | `field_option_get` | `GET /fieldOptions/{id}` | read | — | json_pointer |
| `fields` | `field_option_list` | `GET /fieldOptions` | read | offset_limit | json_pointer |
| `fields` | `field_update` | `PUT /fields/{id}` | write | — | json_pointer |
| `fields` | `field_value_create` | `POST /fieldValues` | write | — | json_pointer |
| `fields` | `field_value_delete` | `DELETE /fieldValues/{id}` | write | — | json_pointer |
| `fields` | `field_value_get` | `GET /fieldValues/{id}` | read | — | json_pointer |
| `fields` | `field_value_list` | `GET /fieldValues` | read | offset_limit | json_pointer |
| `fields` | `field_value_update` | `PUT /fieldValues/{id}` | write | — | json_pointer |
| `lists` | `list_create` | `POST /lists` | write | — | json_pointer |
| `lists` | `list_delete` | `DELETE /lists/{id}` | write | — | json_pointer |
| `lists` | `list_get` | `GET /lists/{id}` | read | — | json_pointer |
| `lists` | `list_list` | `GET /lists` | read | offset_limit | json_pointer |
| `lists` | `list_update` | `PUT /lists/{id}` | write | — | json_pointer |
| `lists` | `tag_create` | `POST /tags` | write | — | json_pointer |
| `lists` | `tag_delete` | `DELETE /tags/{id}` | write | — | json_pointer |
| `lists` | `tag_get` | `GET /tags/{id}` | read | — | json_pointer |
| `lists` | `tag_list` | `GET /tags` | read | offset_limit | json_pointer |
| `lists` | `tag_update` | `PUT /tags/{id}` | write | — | json_pointer |
| `tasks` | `note_create` | `POST /notes` | write | — | json_pointer |
| `tasks` | `note_delete` | `DELETE /notes/{id}` | write | — | json_pointer |
| `tasks` | `note_get` | `GET /notes/{id}` | read | — | json_pointer |
| `tasks` | `note_list` | `GET /notes` | read | offset_limit | json_pointer |
| `tasks` | `note_update` | `PUT /notes/{id}` | write | — | json_pointer |
| `tasks` | `task_create` | `POST /dealTasks` | write | — | json_pointer |
| `tasks` | `task_delete` | `DELETE /dealTasks/{id}` | write | — | json_pointer |
| `tasks` | `task_get` | `GET /dealTasks/{id}` | read | — | json_pointer |
| `tasks` | `task_list` | `GET /dealTasks` | read | offset_limit | json_pointer |
| `tasks` | `task_outcome_create` | `POST /taskOutcomes` | write | — | json_pointer |
| `tasks` | `task_outcome_delete` | `DELETE /taskOutcomes/{id}` | write | — | json_pointer |
| `tasks` | `task_outcome_get` | `GET /taskOutcomes/{id}` | read | — | json_pointer |
| `tasks` | `task_outcome_list` | `GET /taskOutcomes` | read | offset_limit | json_pointer |
| `tasks` | `task_outcome_update` | `PUT /taskOutcomes/{id}` | write | — | json_pointer |
| `tasks` | `task_type_create` | `POST /dealTasktypes` | write | — | json_pointer |
| `tasks` | `task_type_delete` | `DELETE /dealTasktypes/{id}` | write | — | json_pointer |
| `tasks` | `task_type_get` | `GET /dealTasktypes/{id}` | read | — | json_pointer |
| `tasks` | `task_type_list` | `GET /dealTasktypes` | read | offset_limit | json_pointer |
| `tasks` | `task_type_update` | `PUT /dealTasktypes/{id}` | write | — | json_pointer |
| `tasks` | `task_update` | `PUT /dealTasks/{id}` | write | — | json_pointer |
| `users` | `group_get` | `GET /groups/{id}` | read | — | json_pointer |
| `users` | `group_list` | `GET /groups` | read | offset_limit | json_pointer |
| `users` | `score_get` | `GET /scores/{id}` | read | — | json_pointer |
| `users` | `score_list` | `GET /scores` | read | offset_limit | json_pointer |
| `users` | `user_get` | `GET /users/{id}` | read | — | json_pointer |
| `users` | `user_list` | `GET /users` | read | offset_limit | json_pointer |

Écrites à la main et gardées : `user_whoami`.

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `GET /users/me` | écrite à la main (user_whoami) : seuls l'identifiant et l'adresse électronique sont rendus | réglages |

Hors du périmètre retenu (`[scope]` des réglages), par raison :

| Raison | Opérations |
| :--- | ---: |
| hors du périmètre retenu au lot C8 c (contacts, listes, entreprises, affaires, tâches, automatisations, campagnes, boutique, objets personnalisés ; le reste : ROADMAP) | 370 |
| reçoit ou rend une adresse de rappel, seule protection d'un webhook non signé | 6 |

## Écarts depuis la génération précédente

Version `0.1.1` (spécification `3`) : ajouts ou modifications compatibles.
* Modifiées : `account_contact_list`, `account_field_list`, `account_field_value_list`, `account_list`, `address_list`, `connection_list`, `customer_list`, `deal_contact_list`, `deal_field_list`, `deal_field_value_list`, `deal_role_list`, `field_list`, `field_option_list`, `field_value_list`, `message_list`, `note_list`, `object_record_list`, `object_schema_list`, `order_list`, `order_product_list`, `score_list`, `tag_list`, `task_list`, `task_outcome_delete`, `task_outcome_list`, `task_type_delete`, `task_type_list`, `template_list`

## Points à relire

- [x] `auth` : moyens api_key_header : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai user_whoami ; « qui suis-je » user_whoami
- [x] `cases` : campaign_bounce_list : entrées du cas fixées par les réglages (offset) ; campaign_open_list : entrées du cas fixées par les réglages (offset) ; campaign_unopen_list : entrées du cas fixées par les réglages (offset) ; campaign_unsubscribe_list : entrées du cas fixées par les réglages (offset) ; deal_list : entrées du cas fixées par les réglages (filters_owner, filters_stage, filters_status, filters_tag, limit) ; object_record_save : entrées du cas fixées par les réglages (record) ; task_list : entrées du cas fixées par les réglages (filters_assignee_userid, filters_d_tasktypeid, filters_reltype, filters_status, limit)
- [x] `i18n` : clés lyxal_i18n connect.activecampaign.name, connect.activecampaign.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : account_contact_list.limit : valeur par défaut 100 (réglages [inputs.defaults]) ; account_create.account.matchingEnabled : plusieurs types : forme la plus large ; account_create.account.matchingEnabled : plusieurs types déclarés, types admis contrôlés (forme non contrôlée) ; account_field_create.account_custom_field_metum.fieldDefault : plusieurs types : forme la plus large ; account_field_create.account_custom_field_metum.fieldDefault : plusieurs types déclarés, types admis contrôlés (forme non contrôlée) ; account_field_create.account_custom_field_metum.fieldOptions : plusieurs types : forme la plus large ; account_field_list.limit : valeur par défaut 100 (réglages [inputs.defaults]) ; account_field_value_create.account_custom_field_datum.fieldValue : plusieurs types : forme la plus large ; account_field_value_create.account_custom_field_datum.fieldValue : plusieurs types déclarés, types admis contrôlés (forme non contrôlée) ; account_field_value_list.limit : valeur par défaut 100 (réglages [inputs.defaults]) ; account_field_value_update.account_custom_field_datum.fieldValue : plusieurs types : forme la plus large ; account_field_value_update.account_custom_field_datum.fieldValue : plusieurs types déclarés, types admis contrôlés (forme non contrôlée) ; account_list.limit : valeur par défaut 100 (réglages [inputs.defaults]) ; account_note_create.note.note : longueur admise 65536 (réglages [inputs.text_lengths]) ; account_note_update.note.note : longueur admise 65536 (réglages [inputs.text_lengths]) ; account_update.account.fields[].fieldValue : plusieurs types : forme la plus large ; account_update.account.fields[].fieldValue : plusieurs types déclarés, types admis contrôlés (forme non contrôlée) ; account_update.account.matchingEnabled : plusieurs types : forme la plus large ; account_update.account.matchingEnabled : plusieurs types déclarés, types admis contrôlés (forme non contrôlée) ; address_list.limit : valeur par défaut 100 (réglages [inputs.defaults]) ; automation_entry_create.contact_automation : anyOf : forme la plus large (taille sérialisée bornée) ; automation_entry_list.limit : valeur par défaut 100 (réglages [inputs.defaults]) ; automation_list.limit : valeur par défaut 100 (réglages [inputs.defaults]) ; campaign_bounce_list.limit : texte de la spécification lu comme un entier (réglages [inputs] integers) ; campaign_bounce_list.limit : valeur par défaut 100 (réglages [inputs.defaults]) ; campaign_bounce_list.offset : texte de la spécification lu comme un entier (réglages [inputs] integers) ; campaign_list.limit : valeur par défaut 100 (réglages [inputs.defaults]) ; campaign_open_list : paramètre objet orders (deepObject) non repris ; campaign_open_list.limit : texte de la spécification lu comme un entier (réglages [inputs] integers) ; campaign_open_list.limit : valeur par défaut 100 (réglages [inputs.defaults]) ; campaign_open_list.offset : texte de la spécification lu comme un entier (réglages [inputs] integers) ; campaign_unopen_list.limit : texte de la spécification lu comme un entier (réglages [inputs] integers) ; campaign_unopen_list.limit : valeur par défaut 100 (réglages [inputs.defaults]) ; campaign_unopen_list.offset : texte de la spécification lu comme un entier (réglages [inputs] integers) ; campaign_unsubscribe_list.limit : texte de la spécification lu comme un entier (réglages [inputs] integers) ; campaign_unsubscribe_list.limit : valeur par défaut 100 (réglages [inputs.defaults]) ; campaign_unsubscribe_list.offset : texte de la spécification lu comme un entier (réglages [inputs] integers) ; connection_list.limit : valeur par défaut 100 (réglages [inputs.defaults]) ; contact_activity_list.limit : valeur par défaut 100 (réglages [inputs.defaults]) ; contact_create.contact.account.id : plusieurs types : forme la plus large ; contact_create.contact.account.id : plusieurs types déclarés, types admis contrôlés (forme non contrôlée) ; contact_create.contact.fieldValues[].field : plusieurs types : forme la plus large ; contact_create.contact.fieldValues[].field : plusieurs types déclarés, types admis contrôlés (forme non contrôlée) ; contact_create.contact.fieldValues[].value : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; contact_create.contact.fields[].field : plusieurs types : forme la plus large ; contact_create.contact.fields[].field : plusieurs types déclarés, types admis contrôlés (forme non contrôlée) ; contact_create.contact.fields[].value : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; contact_create.contact.form : plusieurs types : forme la plus large ; contact_create.contact.form : plusieurs types déclarés, types admis contrôlés (forme non contrôlée) ; contact_create.contact.lists[].list : plusieurs types : forme la plus large ; contact_create.contact.lists[].list : plusieurs types déclarés, types admis contrôlés (forme non contrôlée) ; contact_create.contact.open_tracking_optout : plusieurs types : forme la plus large ; contact_create.contact.organization : plusieurs types : forme la plus large ; contact_create.contact.organization : plusieurs types déclarés, types admis contrôlés (forme non contrôlée) ; contact_create.contact.orgid : plusieurs types : forme la plus large ; contact_create.contact.orgid : plusieurs types déclarés, types admis contrôlés (forme non contrôlée) ; contact_list.limit : valeur par défaut 100 (réglages [inputs.defaults]) ; contact_note_create.note.note : longueur admise 65536 (réglages [inputs.text_lengths]) ; contact_subscription_set.contact_list.contact : plusieurs types : forme la plus large ; contact_subscription_set.contact_list.contact : plusieurs types déclarés, types admis contrôlés (forme non contrôlée) ; contact_subscription_set.contact_list.list : plusieurs types : forme la plus large ; contact_subscription_set.contact_list.list : plusieurs types déclarés, types admis contrôlés (forme non contrôlée) ; contact_subscription_set.contact_list.responder : plusieurs types : forme la plus large ; contact_subscription_set.contact_list.responder : plusieurs types déclarés, types admis contrôlés (forme non contrôlée) ; contact_subscription_set.contact_list.sendInstantAutoresponder : plusieurs types : forme la plus large ; contact_subscription_set.contact_list.sendInstantAutoresponder : plusieurs types déclarés, types admis contrôlés (forme non contrôlée) ; contact_subscription_set.contact_list.sendLastCampaign : plusieurs types : forme la plus large ; contact_subscription_set.contact_list.sendLastCampaign : plusieurs types déclarés, types admis contrôlés (forme non contrôlée) ; contact_subscription_set.contact_list.sourceid : plusieurs types : forme la plus large ; contact_subscription_set.contact_list.sourceid : plusieurs types déclarés, types admis contrôlés (forme non contrôlée) ; contact_subscription_set.contact_list.status : plusieurs types : forme la plus large ; contact_subscription_set.contact_list.suppressInstantAutoresponder : plusieurs types : forme la plus large ; contact_subscription_set.contact_list.suppressInstantAutoresponder : plusieurs types déclarés, types admis contrôlés (forme non contrôlée) ; contact_sync.contact.account.id : plusieurs types : forme la plus large ; contact_sync.contact.account.id : plusieurs types déclarés, types admis contrôlés (forme non contrôlée) ; contact_sync.contact.fieldValues[].field : plusieurs types : forme la plus large ; contact_sync.contact.fieldValues[].field : plusieurs types déclarés, types admis contrôlés (forme non contrôlée) ; contact_sync.contact.fieldValues[].value : plusieurs types : forme la plus large ; contact_sync.contact.fieldValues[].value : plusieurs types déclarés, types admis contrôlés (forme non contrôlée) ; contact_sync.contact.fields[].field : plusieurs types : forme la plus large ; contact_sync.contact.fields[].field : plusieurs types déclarés, types admis contrôlés (forme non contrôlée) ; contact_sync.contact.fields[].value : plusieurs types : forme la plus large ; contact_sync.contact.fields[].value : plusieurs types déclarés, types admis contrôlés (forme non contrôlée) ; contact_sync.contact.form : plusieurs types : forme la plus large ; contact_sync.contact.form : plusieurs types déclarés, types admis contrôlés (forme non contrôlée) ; contact_sync.contact.id : plusieurs types : forme la plus large ; contact_sync.contact.id : plusieurs types déclarés, types admis contrôlés (forme non contrôlée) ; contact_sync.contact.lists[].list : plusieurs types : forme la plus large ; contact_sync.contact.lists[].list : plusieurs types déclarés, types admis contrôlés (forme non contrôlée) ; contact_sync.contact.open_tracking_optout : plusieurs types : forme la plus large ; contact_sync.contact.organization : plusieurs types : forme la plus large ; contact_sync.contact.organization : plusieurs types déclarés, types admis contrôlés (forme non contrôlée) ; contact_sync.contact.orgid : plusieurs types : forme la plus large ; contact_sync.contact.orgid : plusieurs types déclarés, types admis contrôlés (forme non contrôlée) ; contact_sync.contact.tags[] : plusieurs types déclarés, types admis contrôlés (forme non contrôlée) ; contact_update.contact.account.id : plusieurs types : forme la plus large ; contact_update.contact.account.id : plusieurs types déclarés, types admis contrôlés (forme non contrôlée) ; contact_update.contact.fieldValues[].field : plusieurs types : forme la plus large ; contact_update.contact.fieldValues[].field : plusieurs types déclarés, types admis contrôlés (forme non contrôlée) ; contact_update.contact.fieldValues[].value : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; contact_update.contact.fields[].field : plusieurs types : forme la plus large ; contact_update.contact.fields[].field : plusieurs types déclarés, types admis contrôlés (forme non contrôlée) ; contact_update.contact.fields[].value : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; contact_update.contact.form : plusieurs types : forme la plus large ; contact_update.contact.form : plusieurs types déclarés, types admis contrôlés (forme non contrôlée) ; contact_update.contact.lists[].list : plusieurs types : forme la plus large ; contact_update.contact.lists[].list : plusieurs types déclarés, types admis contrôlés (forme non contrôlée) ; contact_update.contact.open_tracking_optout : plusieurs types : forme la plus large ; contact_update.contact.organization : plusieurs types : forme la plus large ; contact_update.contact.organization : plusieurs types déclarés, types admis contrôlés (forme non contrôlée) ; contact_update.contact.orgid : plusieurs types : forme la plus large ; contact_update.contact.orgid : plusieurs types déclarés, types admis contrôlés (forme non contrôlée) ; customer_create.ecom_customer.connection : plusieurs types : forme la plus large ; customer_create.ecom_customer.connection : plusieurs types déclarés, types admis contrôlés (forme non contrôlée) ; customer_list.limit : valeur par défaut 100 (réglages [inputs.defaults]) ; customer_update.ecom_customer.connection : plusieurs types : forme la plus large ; customer_update.ecom_customer.connection : plusieurs types déclarés, types admis contrôlés (forme non contrôlée) ; deal_activity_list.limit : valeur par défaut 100 (réglages [inputs.defaults]) ; deal_contact_create.contact_deal.contact : plusieurs types : forme la plus large ; deal_contact_create.contact_deal.contact : plusieurs types déclarés, types admis contrôlés (forme non contrôlée) ; deal_contact_create.contact_deal.deal : plusieurs types : forme la plus large ; deal_contact_create.contact_deal.deal : plusieurs types déclarés, types admis contrôlés (forme non contrôlée) ; deal_contact_list.limit : valeur par défaut 100 (réglages [inputs.defaults]) ; deal_contact_update.contact_deal.contact : plusieurs types : forme la plus large ; deal_contact_update.contact_deal.contact : plusieurs types déclarés, types admis contrôlés (forme non contrôlée) ; deal_contact_update.contact_deal.deal : plusieurs types : forme la plus large ; deal_contact_update.contact_deal.deal : plusieurs types déclarés, types admis contrôlés (forme non contrôlée) ; deal_create.deal : anyOf : forme la plus large (taille sérialisée bornée) ; deal_field_create.deal_custom_field_metum.fieldDefault : plusieurs types : forme la plus large ; deal_field_create.deal_custom_field_metum.fieldDefault : plusieurs types déclarés, types admis contrôlés (forme non contrôlée) ; deal_field_create.deal_custom_field_metum.fieldOptions : plusieurs types : forme la plus large ; deal_field_create.deal_custom_field_metum.isRequired : plusieurs types : forme la plus large ; deal_field_create.deal_custom_field_metum.isRequired : plusieurs types déclarés, types admis contrôlés (forme non contrôlée) ; deal_field_list.limit : valeur par défaut 100 (réglages [inputs.defaults]) ; deal_field_update.deal_custom_field_metum.isRequired : plusieurs types : forme la plus large ; deal_field_update.deal_custom_field_metum.isRequired : plusieurs types déclarés, types admis contrôlés (forme non contrôlée) ; deal_field_value_create.deal_custom_field_datum.fieldValue : plusieurs types : forme la plus large ; deal_field_value_create.deal_custom_field_datum.fieldValue : plusieurs types déclarés, types admis contrôlés (forme non contrôlée) ; deal_field_value_list.limit : valeur par défaut 100 (réglages [inputs.defaults]) ; deal_field_value_update.deal_custom_field_datum.fieldValue : plusieurs types : forme la plus large ; deal_field_value_update.deal_custom_field_datum.fieldValue : plusieurs types déclarés, types admis contrôlés (forme non contrôlée) ; deal_list.filters[owner] : une valeur ou une liste, liste retenue (réglages [inputs] bracket_lists) ; deal_list.filters[stage] : une valeur ou une liste, liste retenue (réglages [inputs] bracket_lists) ; deal_list.filters[status] : une valeur ou une liste, liste retenue (réglages [inputs] bracket_lists) ; deal_list.filters[tag] : une valeur ou une liste, liste retenue (réglages [inputs] bracket_lists) ; deal_list.limit : valeur par défaut 100 (réglages [inputs.defaults]) ; deal_note_create.note.note : longueur admise 65536 (réglages [inputs.text_lengths]) ; deal_note_update.note.note : longueur admise 65536 (réglages [inputs.text_lengths]) ; deal_owner_bulk_update.deals[].id : plusieurs types : forme la plus large ; deal_owner_bulk_update.deals[].id : plusieurs types déclarés, types admis contrôlés (forme non contrôlée) ; deal_owner_bulk_update.deals[].ownerId : plusieurs types : forme la plus large ; deal_owner_bulk_update.deals[].ownerId : plusieurs types déclarés, types admis contrôlés (forme non contrôlée) ; deal_role_list.limit : valeur par défaut 100 (réglages [inputs.defaults]) ; deal_stage_list.limit : valeur par défaut 100 (réglages [inputs.defaults]) ; field_create.field.show_in_list : plusieurs types : forme la plus large ; field_create.field.show_in_list : plusieurs types déclarés, types admis contrôlés (forme non contrôlée) ; field_create.field.visible : plusieurs types : forme la plus large ; field_create.field.visible : plusieurs types déclarés, types admis contrôlés (forme non contrôlée) ; field_list.limit : valeur par défaut 100 (réglages [inputs.defaults]) ; field_option_list.limit : valeur par défaut 100 (réglages [inputs.defaults]) ; field_update.field.show_in_list : plusieurs types : forme la plus large ; field_update.field.show_in_list : plusieurs types déclarés, types admis contrôlés (forme non contrôlée) ; field_update.field.visible : plusieurs types : forme la plus large ; field_update.field.visible : plusieurs types déclarés, types admis contrôlés (forme non contrôlée) ; field_value_create.field_value.contact : plusieurs types : forme la plus large ; field_value_create.field_value.contact : plusieurs types déclarés, types admis contrôlés (forme non contrôlée) ; field_value_create.field_value.field : plusieurs types : forme la plus large ; field_value_create.field_value.field : plusieurs types déclarés, types admis contrôlés (forme non contrôlée) ; field_value_list.limit : valeur par défaut 100 (réglages [inputs.defaults]) ; field_value_update.field_value.contact : plusieurs types : forme la plus large ; field_value_update.field_value.contact : plusieurs types déclarés, types admis contrôlés (forme non contrôlée) ; field_value_update.field_value.field : plusieurs types : forme la plus large ; field_value_update.field_value.field : plusieurs types déclarés, types admis contrôlés (forme non contrôlée) ; form_list.limit : valeur par défaut 100 (réglages [inputs.defaults]) ; group_list.limit : valeur par défaut 100 (réglages [inputs.defaults]) ; list_list.limit : valeur par défaut 100 (réglages [inputs.defaults]) ; listes de requête écrites à crochets (réglages [inputs] bracket_lists) : filters[assignee_userid][], filters[d_tasktypeid][], filters[owner][], filters[reltype][], filters[stage][], filters[status][], filters[tag][] ; message_create.message.html : longueur admise 1000000 (réglages [inputs.text_lengths]) ; message_create.message.priority : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; message_create.message.text : longueur admise 200000 (réglages [inputs.text_lengths]) ; message_list.limit : valeur par défaut 100 (réglages [inputs.defaults]) ; message_update.message.html : longueur admise 1000000 (réglages [inputs.text_lengths]) ; message_update.message.priority : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; message_update.message.text : longueur admise 200000 (réglages [inputs.text_lengths]) ; note_create.note : anyOf : forme la plus large (taille sérialisée bornée) ; note_create.note.note : longueur admise 65536 (réglages [inputs.text_lengths]) ; note_list.limit : valeur par défaut 100 (réglages [inputs.defaults]) ; note_update.note.note : longueur admise 65536 (réglages [inputs.text_lengths]) ; object_record_list : paramètre objet filters (deepObject) non repris ; object_record_list.limit : valeur par défaut 100 (réglages [inputs.defaults]) ; object_record_save.record.fields[].value : plusieurs types : forme la plus large ; object_record_save.record.fields[].value : plusieurs types déclarés, types admis contrôlés (forme non contrôlée) ; object_schema_list : paramètre objet filters (deepObject) non repris ; object_schema_list : paramètre objet orders (deepObject) non repris ; object_schema_list.limit : valeur par défaut 100 (réglages [inputs.defaults]) ; order_create.ecom_order.externalCreatedDate : format date écarté (réglages [inputs] plain) ; order_list.limit : valeur par défaut 100 (réglages [inputs.defaults]) ; order_product_list.limit : valeur par défaut 100 (réglages [inputs.defaults]) ; order_update.ecom_order.externalCreatedDate : format date-time écarté (réglages [inputs] plain) ; paramètre de requête limit ajouté à 6 lectures de liste (réglages [inputs.list_query] : non déclaré par la description) ; paramètre de requête offset ajouté à 6 lectures de liste (réglages [inputs.list_query] : non déclaré par la description) ; paramètre filters[fields][{fieldId}] non repris (réglages [inputs] query_omitted) ; pipeline_create.deal_group.stages[].order : plusieurs types : forme la plus large ; pipeline_create.deal_group.stages[].order : plusieurs types déclarés, types admis contrôlés (forme non contrôlée) ; pipeline_list.limit : valeur par défaut 100 (réglages [inputs.defaults]) ; pipeline_update.deal_group.groups[] : plusieurs types déclarés, types admis contrôlés (forme non contrôlée) ; pipeline_update.deal_group.users[] : plusieurs types déclarés, types admis contrôlés (forme non contrôlée) ; score_list.limit : valeur par défaut 100 (réglages [inputs.defaults]) ; tag_list.limit : valeur par défaut 100 (réglages [inputs.defaults]) ; task_create.deal_task.duedate : format date écarté (réglages [inputs] plain) ; task_create.deal_task.note : longueur admise 65536 (réglages [inputs.text_lengths]) ; task_list.filters[assignee_userid] : une valeur ou une liste, liste retenue (réglages [inputs] bracket_lists) ; task_list.filters[d_tasktypeid] : une valeur ou une liste, liste retenue (réglages [inputs] bracket_lists) ; task_list.filters[reltype] : une valeur ou une liste, liste retenue (réglages [inputs] bracket_lists) ; task_list.filters[status] : une valeur ou une liste, liste retenue (réglages [inputs] bracket_lists) ; task_list.limit : valeur par défaut 100 (réglages [inputs.defaults]) ; task_outcome_list.limit : valeur par défaut 100 (réglages [inputs.defaults]) ; task_type_create.deal_tasktype.status : plusieurs types : forme la plus large ; task_type_list.limit : valeur par défaut 100 (réglages [inputs.defaults]) ; task_type_update.deal_tasktype.status : plusieurs types : forme la plus large ; task_update.deal_task.duedate : format date écarté (réglages [inputs] plain) ; task_update.deal_task.note : longueur admise 65536 (réglages [inputs.text_lengths]) ; template_list.limit : valeur par défaut 100 (réglages [inputs.defaults]) ; texte vide accepté dans les champs facultatifs des corps d'écriture (réglages [inputs] empty_strings) ; user_list.limit : valeur par défaut 100 (réglages [inputs.defaults])
- [x] `license` : licence de la spécification : aucune licence déclarée par la description : non recopiée dans le dépôt, lue pour les noms, chemins et schémas
- [x] `output` : 2 succès dont la description ne dit pas le contenu, rendus tels quels sauf une page HTML (output.format any) : task_outcome_delete, task_type_delete
- [x] `pagination` : 26 listes sans maximum connu de taille de page, terminées sur une page vide : account_contact_list, account_field_list, account_field_value_list, account_list, address_list, connection_list, customer_list, deal_contact_list, deal_field_list, deal_field_value_list, deal_role_list, field_list, field_option_list, field_value_list, message_list, note_list, object_record_list, object_schema_list, order_list, order_product_list, score_list, tag_list, task_list, task_outcome_list, task_type_list, template_list
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 5} (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs au nom secret acceptés avec leur raison ([secrets.exceptions]) : token ; champs secrets retirés des réponses (output.redact) : hash (18), orderUrl (4), twitter_token (3), twitter_token_secret (3)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : account_contact_delete, account_delete, account_field_delete, account_field_value_delete, address_delete, automation_entry_create, automation_entry_delete, campaign_resume, campaign_stop, connection_delete, contact_delete, contact_merge, contact_tag_remove, customer_delete, deal_contact_delete, deal_delete, deal_field_delete, deal_field_value_delete, deal_owner_bulk_update, deal_role_delete, deal_stage_deal_move, deal_stage_delete, field_delete, field_option_delete, field_value_delete, list_delete, message_delete, note_delete, object_record_delete, object_record_external_delete, order_delete, pipeline_delete, tag_delete, task_delete, task_outcome_delete, task_type_delete
