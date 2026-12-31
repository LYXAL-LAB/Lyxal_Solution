# Couverture du connecteur `zoho_crm`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : 55 descriptions OpenAPI, version `8, 8.0` (OpenAPI en 55 fichiers)
* Empreinte de la spécification : `sha256:234c1cfd399039b643a71614009db774564b67fb072b65f884df1a65f8975c43`
* Source : https://github.com/zoho/crm-oas (descriptions OpenAPI 3.1 de l'API v8, commit 6a539a0f4d58193cd570740344e1a82965881c62 du 2026-12-23 ; 55 descriptions retenues sur 121)
* Licence de la spécification : aucune licence déclarée par le dépôt : non recopiées, lues pour les noms, chemins et schémas
* Version du connecteur : `0.1.0`
* Opérations : 81 générées, 181 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `metadata` | `custom_view_get` | `GET /settings/custom_views/{id}` | read | — | json_pointer |
| `metadata` | `custom_view_list` | `GET /settings/custom_views` | read | page_number | json_pointer |
| `metadata` | `field_get` | `GET /settings/fields/{fieldId}` | read | — | json_pointer |
| `metadata` | `field_list` | `GET /settings/fields` | read | — | json_pointer |
| `metadata` | `global_picklist_get` | `GET /settings/global_picklists/{id}` | read | — | json_pointer |
| `metadata` | `global_picklist_list` | `GET /settings/global_picklists` | read | — | json_pointer |
| `metadata` | `layout_get` | `GET /settings/layouts/{id}` | read | — | json_pointer |
| `metadata` | `layout_list` | `GET /settings/layouts` | read | — | json_pointer |
| `metadata` | `module_get` | `GET /settings/modules/{moduleIdentifier}` | read | — | json_pointer |
| `metadata` | `module_list` | `GET /settings/modules` | read | — | json_pointer |
| `metadata` | `picklist_value_list` | `GET /settings/fields/{fieldId}/pick_list_values` | read | — | json_pointer |
| `metadata` | `pipeline_get` | `GET /settings/pipeline/{pipelineIdentifier}` | read | — | json_pointer |
| `metadata` | `pipeline_list` | `GET /settings/pipeline` | read | — | json_pointer |
| `metadata` | `related_list_list` | `GET /settings/related_lists` | read | — | json_pointer |
| `notes` | `note_create` | `POST /Notes` | write | — | success_code |
| `notes` | `note_delete` | `DELETE /Notes/{id}` | write | — | success_code |
| `notes` | `note_get` | `GET /Notes/{id}` | read | — | json_pointer |
| `notes` | `note_list` | `GET /Notes` | read | page_token | json_pointer |
| `notes` | `note_update` | `PUT /Notes/{id}` | write | — | success_code |
| `notes` | `record_note_list` | `GET /{parentRecordModule}/{parentRecordId}/Notes` | read | page_number | json_pointer |
| `organization` | `business_hours_get` | `GET /settings/business_hours` | read | — | json_pointer |
| `organization` | `currency_get` | `GET /org/currencies/{currency}` | read | — | json_pointer |
| `organization` | `currency_list` | `GET /org/currencies` | read | — | json_pointer |
| `organization` | `holiday_list` | `GET /settings/holidays` | read | page_number | json_pointer |
| `organization` | `profile_get` | `GET /settings/profiles/{id}` | read | — | json_pointer |
| `organization` | `profile_list` | `GET /settings/profiles` | read | page_number | json_pointer |
| `organization` | `role_get` | `GET /settings/roles/{role}` | read | — | json_pointer |
| `organization` | `role_list` | `GET /settings/roles` | read | — | json_pointer |
| `organization` | `territory_get` | `GET /settings/territories/{id}` | read | — | json_pointer |
| `organization` | `territory_list` | `GET /settings/territories` | read | page_number | json_pointer |
| `organization` | `user_get` | `GET /users/{user}` | read | — | json_pointer |
| `organization` | `user_group_get` | `GET /settings/user_groups/{group}` | read | — | json_pointer |
| `organization` | `user_group_list` | `GET /settings/user_groups` | read | page_number | json_pointer |
| `organization` | `user_list` | `GET /users` | read | page_number | json_pointer |
| `records` | `record_blueprint_get` | `GET /{moduleApiName}/{recordId}/actions/blueprint` | read | — | json_pointer |
| `records` | `record_blueprint_update` | `PUT /{moduleApiName}/{recordId}/actions/blueprint` | write | — | success_code |
| `records` | `record_clone` | `POST /{module}/{recordId}/actions/clone` | write | — | success_code |
| `records` | `record_count` | `GET /{moduleApiName}/actions/count` | read | — | json_pointer |
| `records` | `record_create` | `POST /{module}` | write | — | success_code |
| `records` | `record_delete` | `DELETE /{module}/{recordId}` | write | — | success_code |
| `records` | `record_deleted_list` | `GET /{module}/deleted` | read | page_number | json_pointer |
| `records` | `record_get` | `GET /{module}/{recordId}` | read | — | json_pointer |
| `records` | `record_list` | `GET /{module}` | read | page_token | json_pointer |
| `records` | `record_owner_change` | `POST /{module}/{record}/actions/change_owner` | write | — | success_code |
| `records` | `record_query` | `POST /coql` | read | — | json_pointer |
| `records` | `record_search` | `GET /{module}/search` | read | page_number | json_pointer |
| `records` | `record_timeline_list` | `GET /{module}/{recordId}/__timeline` | read | page_token | json_pointer |
| `records` | `record_update` | `PUT /{module}/{recordId}` | write | — | success_code |
| `records` | `record_upsert` | `POST /{module}/upsert` | write | — | success_code |
| `related_records` | `attachment_delete` | `DELETE /{moduleApiName}/{recordId}/Attachments/{id}` | write | — | success_code |
| `related_records` | `attachment_download` | `GET /{moduleApiName}/{recordId}/Attachments/{id}` | read | — | json_pointer |
| `related_records` | `attachment_list` | `GET /{moduleApiName}/{recordId}/Attachments` | read | — | json_pointer |
| `related_records` | `related_record_deleted_list` | `GET /{parentRecordModule}/deleted/{parentRecord}/{relatedList}` | read | page_number | json_pointer |
| `related_records` | `related_record_get` | `GET /{parentRecordModule}/{parentRecord}/{relatedList}/{record}` | read | — | json_pointer |
| `related_records` | `related_record_link` | `PUT /{parentRecordModule}/{parentRecord}/{relatedList}/{record}` | write | — | success_code |
| `related_records` | `related_record_list` | `GET /{parentRecordModule}/{parentRecord}/{relatedList}` | read | page_token | json_pointer |
| `related_records` | `related_record_unlink` | `DELETE /{parentRecordModule}/{parentRecord}/{relatedList}/{record}` | write | — | success_code |
| `sales` | `contact_role_create` | `POST /Contacts/roles` | write | — | success_code |
| `sales` | `contact_role_delete` | `DELETE /Contacts/roles/{role}` | write | — | success_code |
| `sales` | `contact_role_get` | `GET /Contacts/roles/{role}` | read | — | json_pointer |
| `sales` | `contact_role_list` | `GET /Contacts/roles` | read | — | json_pointer |
| `sales` | `contact_role_update` | `PUT /Contacts/roles/{role}` | write | — | success_code |
| `sales` | `deal_contact_get` | `GET /{module}/{dealId}/Contact_Roles/{contactId}` | read | — | json_pointer |
| `sales` | `deal_contact_link` | `PUT /{module}/{dealId}/Contact_Roles/{contactId}` | write | — | success_code |
| `sales` | `deal_contact_list` | `GET /{module}/{dealId}/Contact_Roles` | read | — | json_pointer |
| `sales` | `deal_contact_unlink` | `DELETE /{module}/{dealId}/Contact_Roles/{contactId}` | write | — | success_code |
| `sales` | `email_template_list` | `GET /settings/email_templates` | read | page_number | json_pointer |
| `sales` | `from_address_list` | `GET /settings/emails/actions/from_addresses` | read | — | json_pointer |
| `sales` | `inventory_record_convert` | `POST /{moduleApiName}/{id}/actions/convert` | write | — | success_code |
| `sales` | `inventory_template_get` | `GET /settings/inventory_templates/{templateId}` | read | — | json_pointer |
| `sales` | `inventory_template_list` | `GET /settings/inventory_templates` | read | page_number | json_pointer |
| `sales` | `lead_conversion_option_get` | `GET /Leads/{leadId}/__conversion_options` | read | — | json_pointer |
| `sales` | `lead_convert` | `POST /Leads/{leadId}/actions/convert` | write | — | success_code |
| `sales` | `meeting_cancel` | `POST /Events/{event}/actions/cancel` | write | — | success_code |
| `sales` | `record_mail_send` | `POST /{moduleName}/{id}/actions/send_mail` | write | — | success_code |
| `tags` | `record_tag_add` | `POST /{module}/{id}/actions/add_tags` | write | — | success_code |
| `tags` | `record_tag_remove` | `POST /{module}/{id}/actions/remove_tags` | write | — | success_code |
| `tags` | `tag_create` | `POST /settings/tags` | write | — | success_code |
| `tags` | `tag_delete` | `DELETE /settings/tags/{id}` | write | — | success_code |
| `tags` | `tag_list` | `GET /settings/tags` | read | — | json_pointer |
| `tags` | `tag_update` | `PUT /settings/tags/{id}` | write | — | success_code |

Écrites à la main et gardées : `organization_whoami`.

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `DELETE /Contacts/roles` | plusieurs éléments par appel, résultat par élément dans un 2xx : l'opération sur un seul élément est offerte | réglages |
| `DELETE /Notes` | plusieurs éléments par appel, résultat par élément dans un 2xx : l'opération sur un seul élément est offerte | réglages |
| `DELETE /actions/watch` | abonnements aux notifications : jeton de vérification en entrée et rendu, adresse de rappel (déclencheur à étudier) | réglages |
| `DELETE /settings/automation/webhooks` | webhooks : adresses de rappel, en-têtes et paramètres qui peuvent porter un secret | réglages |
| `DELETE /settings/automation/webhooks/{webhookId}` | webhooks : adresses de rappel, en-têtes et paramètres qui peuvent porter un secret | réglages |
| `DELETE /settings/automation/workflow_rules` | automatisations et code de l'organisation : administration de Zoho CRM | réglages |
| `DELETE /settings/automation/workflow_rules/{id}` | automatisations et code de l'organisation : administration de Zoho CRM | réglages |
| `DELETE /settings/custom_views` | administration ou réglages de l'organisation Zoho CRM, hors de l'usage d'un connecteur | réglages |
| `DELETE /settings/fields/{fieldId}` | administration ou réglages de l'organisation Zoho CRM, hors de l'usage d'un connecteur | réglages |
| `DELETE /settings/fields/{fieldId}/pick_list_values/{pickListValueId}` | administration ou réglages de l'organisation Zoho CRM, hors de l'usage d'un connecteur | réglages |
| `DELETE /settings/functions/{fxIdentifier}` | automatisations et code de l'organisation : administration de Zoho CRM | réglages |
| `DELETE /settings/global_picklists` | administration ou réglages de l'organisation Zoho CRM, hors de l'usage d'un connecteur | réglages |
| `DELETE /settings/global_picklists/{id}` | administration ou réglages de l'organisation Zoho CRM, hors de l'usage d'un connecteur | réglages |
| `DELETE /settings/holidays/{holidayId}` | administration ou réglages de l'organisation Zoho CRM, hors de l'usage d'un connecteur | réglages |
| `DELETE /settings/layouts/{id}` | administration ou réglages de l'organisation Zoho CRM, hors de l'usage d'un connecteur | réglages |
| `DELETE /settings/portals/{portal}/user_type/{userType}/users` | portails clients : invitations et accès personnels | réglages |
| `DELETE /settings/profiles/{id}` | administration ou réglages de l'organisation Zoho CRM, hors de l'usage d'un connecteur | réglages |
| `DELETE /settings/roles/{role}` | administration ou réglages de l'organisation Zoho CRM, hors de l'usage d'un connecteur | réglages |
| `DELETE /settings/territories` | administration ou réglages de l'organisation Zoho CRM, hors de l'usage d'un connecteur | réglages |
| `DELETE /settings/territories/{id}` | administration ou réglages de l'organisation Zoho CRM, hors de l'usage d'un connecteur | réglages |
| `DELETE /settings/user_groups/{group}` | administration ou réglages de l'organisation Zoho CRM, hors de l'usage d'un connecteur | réglages |
| `DELETE /settings/variables` | variables de l'organisation : valeurs libres où l'on range des clés d'API | réglages |
| `DELETE /settings/variables/{id}` | variables de l'organisation : valeurs libres où l'on range des clés d'API | réglages |
| `DELETE /users/{user}` | administration ou réglages de l'organisation Zoho CRM, hors de l'usage d'un connecteur | réglages |
| `DELETE /{moduleApiName}/{recordId}/actions/share` | portée propre à chaque module (ZohoCRM.share.<module>), qu'une opération générique ne sait pas exiger | réglages |
| `DELETE /{module}` | administration ou réglages de l'organisation Zoho CRM, hors de l'usage d'un connecteur | réglages |
| `DELETE /{module}/{dealId}/Contact_Roles` | plusieurs éléments par appel, résultat par élément dans un 2xx : l'opération sur un seul élément est offerte | réglages |
| `DELETE /{parentRecordModule}/{parentRecordId}/Notes` | déjà couverte par les opérations des notes (/Notes) | réglages |
| `DELETE /{parentRecordModule}/{parentRecordId}/Notes/{noteId}` | déjà couverte par les opérations des notes (/Notes) | réglages |
| `DELETE /{parentRecordModule}/{parentRecord}/{relatedList}` | administration ou réglages de l'organisation Zoho CRM, hors de l'usage d'un connecteur | réglages |
| `GET /Leads/actions/mass_convert` | traitement de masse asynchrone : résultat par élément hors de la réponse | réglages |
| `GET /actions/watch` | abonnements aux notifications : jeton de vérification en entrée et rendu, adresse de rappel (déclencheur à étudier) | réglages |
| `GET /files` | fichiers : envoi multipart, ou contenu tiré d'un identifiant de fichier chiffré | réglages |
| `GET /org` | écrite à la main (organization_whoami) : seuls l'identifiant et le nom de l'organisation sont rendus | réglages |
| `GET /settings/automation/webhook_failures` | webhooks : adresses de rappel, en-têtes et paramètres qui peuvent porter un secret | réglages |
| `GET /settings/automation/webhooks` | webhooks : adresses de rappel, en-têtes et paramètres qui peuvent porter un secret | réglages |
| `GET /settings/automation/webhooks/actions/associated_modules` | webhooks : adresses de rappel, en-têtes et paramètres qui peuvent porter un secret | réglages |
| `GET /settings/automation/webhooks/actions/usage_reports` | webhooks : adresses de rappel, en-têtes et paramètres qui peuvent porter un secret | réglages |
| `GET /settings/automation/webhooks/{webhookId}` | webhooks : adresses de rappel, en-têtes et paramètres qui peuvent porter un secret | réglages |
| `GET /settings/automation/workflow_rules` | automatisations et code de l'organisation : administration de Zoho CRM | réglages |
| `GET /settings/automation/workflow_rules/actions/actions_count` | automatisations et code de l'organisation : administration de Zoho CRM | réglages |
| `GET /settings/automation/workflow_rules/actions/module_specific_count` | automatisations et code de l'organisation : administration de Zoho CRM | réglages |
| `GET /settings/automation/workflow_rules/actions/rules_count` | automatisations et code de l'organisation : administration de Zoho CRM | réglages |
| `GET /settings/automation/workflow_rules/{id}` | automatisations et code de l'organisation : administration de Zoho CRM | réglages |
| `GET /settings/automation/workflow_rules/{workflowRuleId}/actions/usage` | automatisations et code de l'organisation : administration de Zoho CRM | réglages |
| `GET /settings/fields/{fieldId}/actions/scheduled_jobs` | administration ou réglages de l'organisation Zoho CRM, hors de l'usage d'un connecteur | réglages |
| `GET /settings/fields/{fieldId}/pick_list_values/{pickListValueId}` | administration ou réglages de l'organisation Zoho CRM, hors de l'usage d'un connecteur | réglages |
| `GET /settings/functions` | automatisations et code de l'organisation : administration de Zoho CRM | réglages |
| `GET /settings/functions/__schemas/categories` | automatisations et code de l'organisation : administration de Zoho CRM | réglages |
| `GET /settings/functions/__schemas/runtimes` | automatisations et code de l'organisation : administration de Zoho CRM | réglages |
| `GET /settings/functions/{fxIdentifier}` | automatisations et code de l'organisation : administration de Zoho CRM | réglages |
| `GET /settings/functions/{fxIdentifier}/code` | automatisations et code de l'organisation : administration de Zoho CRM | réglages |
| `GET /settings/global_picklists/{id}/actions/associations` | administration ou réglages de l'organisation Zoho CRM, hors de l'usage d'un connecteur | réglages |
| `GET /settings/global_picklists/{id}/actions/pick_list_values_associations` | administration ou réglages de l'organisation Zoho CRM, hors de l'usage d'un connecteur | réglages |
| `GET /settings/global_picklists/{id}/actions/replaced_values` | administration ou réglages de l'organisation Zoho CRM, hors de l'usage d'un connecteur | réglages |
| `GET /settings/holidays/{holidayId}` | administration ou réglages de l'organisation Zoho CRM, hors de l'usage d'un connecteur | réglages |
| `GET /settings/module/{moduleid}/actions/generate_link` | administration ou réglages de l'organisation Zoho CRM, hors de l'usage d'un connecteur | réglages |
| `GET /settings/portals` | portails clients : invitations et accès personnels | réglages |
| `GET /settings/portals/{portal}` | portails clients : invitations et accès personnels | réglages |
| `GET /settings/portals/{portal}/user_type/{userType}/users` | portails clients : invitations et accès personnels | réglages |
| `GET /settings/tags/actions/mass_delete` | traitement de masse asynchrone : résultat par élément hors de la réponse | réglages |
| `GET /settings/tags/{id}/actions/records_count` | administration ou réglages de l'organisation Zoho CRM, hors de l'usage d'un connecteur | réglages |
| `GET /settings/territories/actions/associated_users_count` | administration ou réglages de l'organisation Zoho CRM, hors de l'usage d'un connecteur | réglages |
| `GET /settings/territories/actions/scheduled_run_rule_jobs` | administration ou réglages de l'organisation Zoho CRM, hors de l'usage d'un connecteur | réglages |
| `GET /settings/territories/{id}/__child_territories` | administration ou réglages de l'organisation Zoho CRM, hors de l'usage d'un connecteur | réglages |
| `GET /settings/user_groups/actions/associated_users_count` | administration ou réglages de l'organisation Zoho CRM, hors de l'usage d'un connecteur | réglages |
| `GET /settings/user_groups/{group}/actions/associations` | administration ou réglages de l'organisation Zoho CRM, hors de l'usage d'un connecteur | réglages |
| `GET /settings/user_groups/{group}/actions/sources_count` | administration ou réglages de l'organisation Zoho CRM, hors de l'usage d'un connecteur | réglages |
| `GET /settings/user_groups/{group}/sources` | administration ou réglages de l'organisation Zoho CRM, hors de l'usage d'un connecteur | réglages |
| `GET /settings/variables` | variables de l'organisation : valeurs libres où l'on range des clés d'API | réglages |
| `GET /settings/variables/{id}` | variables de l'organisation : valeurs libres où l'on range des clés d'API | réglages |
| `GET /settings/variables/{id}/actions/associations` | variables de l'organisation : valeurs libres où l'on range des clés d'API | réglages |
| `GET /users/{user}/actions/associated_groups` | administration ou réglages de l'organisation Zoho CRM, hors de l'usage d'un connecteur | réglages |
| `GET /{moduleApiName}/{recordId}/actions/share` | portée propre à chaque module (ZohoCRM.share.<module>), qu'une opération générique ne sait pas exiger | réglages |
| `GET /{module}/actions/mass_change_owner` | traitement de masse asynchrone : résultat par élément hors de la réponse | réglages |
| `GET /{module}/actions/mass_delete` | traitement de masse asynchrone : résultat par élément hors de la réponse | réglages |
| `GET /{module}/actions/mass_update` | traitement de masse asynchrone : résultat par élément hors de la réponse | réglages |
| `GET /{module}/actions/portal_invite` | portails clients : invitations et accès personnels | réglages |
| `GET /{parentRecordModule}/{parentRecordId}/Notes/{noteId}` | déjà couverte par les opérations des notes (/Notes) | réglages |
| `PATCH /actions/watch` | abonnements aux notifications : jeton de vérification en entrée et rendu, adresse de rappel (déclencheur à étudier) | réglages |
| `PATCH /settings/fields` | administration ou réglages de l'organisation Zoho CRM, hors de l'usage d'un connecteur | réglages |
| `PATCH /settings/fields/{fieldId}` | administration ou réglages de l'organisation Zoho CRM, hors de l'usage d'un connecteur | réglages |
| `PATCH /settings/global_picklists` | administration ou réglages de l'organisation Zoho CRM, hors de l'usage d'un connecteur | réglages |
| `PATCH /settings/global_picklists/{id}` | administration ou réglages de l'organisation Zoho CRM, hors de l'usage d'un connecteur | réglages |
| `PATCH /settings/layouts/{id}` | administration ou réglages de l'organisation Zoho CRM, hors de l'usage d'un connecteur | réglages |
| `PATCH /settings/pipeline` | administration ou réglages de l'organisation Zoho CRM, hors de l'usage d'un connecteur | réglages |
| `PATCH /settings/pipeline/{pipelineIdentifier}` | administration ou réglages de l'organisation Zoho CRM, hors de l'usage d'un connecteur | réglages |
| `PATCH /settings/profiles/{id}` | administration ou réglages de l'organisation Zoho CRM, hors de l'usage d'un connecteur | réglages |
| `POST /Leads/actions/mass_convert` | traitement de masse asynchrone : résultat par élément hors de la réponse | réglages |
| `POST /__composite_requests` | requêtes groupées, résultat par élément dans un 2xx | réglages |
| `POST /actions/watch` | abonnements aux notifications : jeton de vérification en entrée et rendu, adresse de rappel (déclencheur à étudier) | réglages |
| `POST /files` | fichiers : envoi multipart, ou contenu tiré d'un identifiant de fichier chiffré | réglages |
| `POST /org/currencies` | administration ou réglages de l'organisation Zoho CRM, hors de l'usage d'un connecteur | réglages |
| `POST /org/currencies/actions/enable` | administration ou réglages de l'organisation Zoho CRM, hors de l'usage d'un connecteur | réglages |
| `POST /settings/automation/webhooks` | webhooks : adresses de rappel, en-têtes et paramètres qui peuvent porter un secret | réglages |
| `POST /settings/automation/workflow_rules` | automatisations et code de l'organisation : administration de Zoho CRM | réglages |
| `POST /settings/business_hours` | administration ou réglages de l'organisation Zoho CRM, hors de l'usage d'un connecteur | réglages |
| `POST /settings/custom_views` | administration ou réglages de l'organisation Zoho CRM, hors de l'usage d'un connecteur | réglages |
| `POST /settings/fields` | administration ou réglages de l'organisation Zoho CRM, hors de l'usage d'un connecteur | réglages |
| `POST /settings/fields/{fieldId}/actions/replace_pick_list_values` | administration ou réglages de l'organisation Zoho CRM, hors de l'usage d'un connecteur | réglages |
| `POST /settings/functions` | automatisations et code de l'organisation : administration de Zoho CRM | réglages |
| `POST /settings/functions/{fxIdentifier}/actions/publish` | automatisations et code de l'organisation : administration de Zoho CRM | réglages |
| `POST /settings/global_picklists` | administration ou réglages de l'organisation Zoho CRM, hors de l'usage d'un connecteur | réglages |
| `POST /settings/global_picklists/{id}/actions/replace_picklist_values` | administration ou réglages de l'organisation Zoho CRM, hors de l'usage d'un connecteur | réglages |
| `POST /settings/holidays` | administration ou réglages de l'organisation Zoho CRM, hors de l'usage d'un connecteur | réglages |
| `POST /settings/modules` | administration ou réglages de l'organisation Zoho CRM, hors de l'usage d'un connecteur | réglages |
| `POST /settings/pipeline` | administration ou réglages de l'organisation Zoho CRM, hors de l'usage d'un connecteur | réglages |
| `POST /settings/pipeline/actions/transfer` | administration ou réglages de l'organisation Zoho CRM, hors de l'usage d'un connecteur | réglages |
| `POST /settings/portals` | portails clients : invitations et accès personnels | réglages |
| `POST /settings/portals/{portal}/user_type/{userType}/users/action/transfer` | portails clients : invitations et accès personnels | réglages |
| `POST /settings/profiles/{id}/actions/clone` | administration ou réglages de l'organisation Zoho CRM, hors de l'usage d'un connecteur | réglages |
| `POST /settings/roles` | administration ou réglages de l'organisation Zoho CRM, hors de l'usage d'un connecteur | réglages |
| `POST /settings/tags/actions/mass_delete` | traitement de masse asynchrone : résultat par élément hors de la réponse | réglages |
| `POST /settings/tags/{id}/actions/merge` | fusion d'étiquettes : administration | réglages |
| `POST /settings/territories` | administration ou réglages de l'organisation Zoho CRM, hors de l'usage d'un connecteur | réglages |
| `POST /settings/territories/actions/run_rules` | administration ou réglages de l'organisation Zoho CRM, hors de l'usage d'un connecteur | réglages |
| `POST /settings/territories/actions/transfer_and_delete` | administration ou réglages de l'organisation Zoho CRM, hors de l'usage d'un connecteur | réglages |
| `POST /settings/territories/{id}/actions/transfer_and_delete` | administration ou réglages de l'organisation Zoho CRM, hors de l'usage d'un connecteur | réglages |
| `POST /settings/user_groups` | administration ou réglages de l'organisation Zoho CRM, hors de l'usage d'un connecteur | réglages |
| `POST /settings/variables` | variables de l'organisation : valeurs libres où l'on range des clés d'API | réglages |
| `POST /settings/variables/actions/generate_api_name` | variables de l'organisation : valeurs libres où l'on range des clés d'API | réglages |
| `POST /users` | administration ou réglages de l'organisation Zoho CRM, hors de l'usage d'un connecteur | réglages |
| `POST /{moduleApiName}/{recordId}/Attachments` | envoi de fichier multipart, ou adresse de fichier que Zoho irait lire | réglages |
| `POST /{moduleApiName}/{recordId}/actions/share` | portée propre à chaque module (ZohoCRM.share.<module>), qu'une opération générique ne sait pas exiger | réglages |
| `POST /{module}/actions/add_tags` | plusieurs éléments par appel, résultat par élément dans un 2xx : l'opération sur un seul élément est offerte | réglages |
| `POST /{module}/actions/assign_territories` | administration ou réglages de l'organisation Zoho CRM, hors de l'usage d'un connecteur | réglages |
| `POST /{module}/actions/change_owner` | plusieurs éléments par appel, résultat par élément dans un 2xx : l'opération sur un seul élément est offerte | réglages |
| `POST /{module}/actions/mass_change_owner` | traitement de masse asynchrone : résultat par élément hors de la réponse | réglages |
| `POST /{module}/actions/mass_delete` | traitement de masse asynchrone : résultat par élément hors de la réponse | réglages |
| `POST /{module}/actions/mass_update` | traitement de masse asynchrone : résultat par élément hors de la réponse | réglages |
| `POST /{module}/actions/portal_invite` | portails clients : invitations et accès personnels | réglages |
| `POST /{module}/actions/remove_tags` | plusieurs éléments par appel, résultat par élément dans un 2xx : l'opération sur un seul élément est offerte | réglages |
| `POST /{module}/actions/remove_territories` | administration ou réglages de l'organisation Zoho CRM, hors de l'usage d'un connecteur | réglages |
| `POST /{module}/bulk/search` | recherche groupée, même résultat que GET /{module}/search | réglages |
| `POST /{module}/{recordId}/actions/portal_invite` | portails clients : invitations et accès personnels | réglages |
| `POST /{module}/{record}/actions/assign_territories` | administration ou réglages de l'organisation Zoho CRM, hors de l'usage d'un connecteur | réglages |
| `POST /{module}/{record}/actions/remove_territories` | administration ou réglages de l'organisation Zoho CRM, hors de l'usage d'un connecteur | réglages |
| `POST /{parentRecordModule}/{parentRecordId}/Notes` | déjà couverte par les opérations des notes (/Notes) | réglages |
| `PUT /Contacts/roles` | plusieurs éléments par appel, résultat par élément dans un 2xx : l'opération sur un seul élément est offerte | réglages |
| `PUT /Notes` | plusieurs éléments par appel, résultat par élément dans un 2xx : l'opération sur un seul élément est offerte | réglages |
| `PUT /actions/watch` | abonnements aux notifications : jeton de vérification en entrée et rendu, adresse de rappel (déclencheur à étudier) | réglages |
| `PUT /org/currencies` | administration ou réglages de l'organisation Zoho CRM, hors de l'usage d'un connecteur | réglages |
| `PUT /org/currencies/actions/enable` | administration ou réglages de l'organisation Zoho CRM, hors de l'usage d'un connecteur | réglages |
| `PUT /org/currencies/{currency}` | administration ou réglages de l'organisation Zoho CRM, hors de l'usage d'un connecteur | réglages |
| `PUT /settings/automation/webhooks` | webhooks : adresses de rappel, en-têtes et paramètres qui peuvent porter un secret | réglages |
| `PUT /settings/automation/webhooks/{webhookId}` | webhooks : adresses de rappel, en-têtes et paramètres qui peuvent porter un secret | réglages |
| `PUT /settings/automation/workflow_rules` | automatisations et code de l'organisation : administration de Zoho CRM | réglages |
| `PUT /settings/automation/workflow_rules/actions/reorder` | automatisations et code de l'organisation : administration de Zoho CRM | réglages |
| `PUT /settings/automation/workflow_rules/{id}` | automatisations et code de l'organisation : administration de Zoho CRM | réglages |
| `PUT /settings/business_hours` | administration ou réglages de l'organisation Zoho CRM, hors de l'usage d'un connecteur | réglages |
| `PUT /settings/custom_views` | administration ou réglages de l'organisation Zoho CRM, hors de l'usage d'un connecteur | réglages |
| `PUT /settings/custom_views/actions/change_sort` | administration ou réglages de l'organisation Zoho CRM, hors de l'usage d'un connecteur | réglages |
| `PUT /settings/custom_views/{id}` | administration ou réglages de l'organisation Zoho CRM, hors de l'usage d'un connecteur | réglages |
| `PUT /settings/custom_views/{id}/actions/change_sort` | administration ou réglages de l'organisation Zoho CRM, hors de l'usage d'un connecteur | réglages |
| `PUT /settings/functions/{fxIdentifier}` | automatisations et code de l'organisation : administration de Zoho CRM | réglages |
| `PUT /settings/holidays` | administration ou réglages de l'organisation Zoho CRM, hors de l'usage d'un connecteur | réglages |
| `PUT /settings/holidays/{holidayId}` | administration ou réglages de l'organisation Zoho CRM, hors de l'usage d'un connecteur | réglages |
| `PUT /settings/modules` | administration ou réglages de l'organisation Zoho CRM, hors de l'usage d'un connecteur | réglages |
| `PUT /settings/modules/{moduleIdentifier}` | administration ou réglages de l'organisation Zoho CRM, hors de l'usage d'un connecteur | réglages |
| `PUT /settings/pipeline` | administration ou réglages de l'organisation Zoho CRM, hors de l'usage d'un connecteur | réglages |
| `PUT /settings/pipeline/{pipelineIdentifier}` | administration ou réglages de l'organisation Zoho CRM, hors de l'usage d'un connecteur | réglages |
| `PUT /settings/portals/{portal}` | portails clients : invitations et accès personnels | réglages |
| `PUT /settings/portals/{portal}/user_type/{userType}/users/actions/change_status` | portails clients : invitations et accès personnels | réglages |
| `PUT /settings/portals/{portal}/user_type/{userType}/users/{recordId}/actions/change_status` | portails clients : invitations et accès personnels | réglages |
| `PUT /settings/profiles/{id}` | administration ou réglages de l'organisation Zoho CRM, hors de l'usage d'un connecteur | réglages |
| `PUT /settings/roles` | administration ou réglages de l'organisation Zoho CRM, hors de l'usage d'un connecteur | réglages |
| `PUT /settings/roles/{role}` | administration ou réglages de l'organisation Zoho CRM, hors de l'usage d'un connecteur | réglages |
| `PUT /settings/tags` | plusieurs éléments par appel, résultat par élément dans un 2xx : l'opération sur un seul élément est offerte | réglages |
| `PUT /settings/territories` | administration ou réglages de l'organisation Zoho CRM, hors de l'usage d'un connecteur | réglages |
| `PUT /settings/territories/{id}` | administration ou réglages de l'organisation Zoho CRM, hors de l'usage d'un connecteur | réglages |
| `PUT /settings/user_groups/{group}` | administration ou réglages de l'organisation Zoho CRM, hors de l'usage d'un connecteur | réglages |
| `PUT /settings/variables` | variables de l'organisation : valeurs libres où l'on range des clés d'API | réglages |
| `PUT /settings/variables/{id}` | variables de l'organisation : valeurs libres où l'on range des clés d'API | réglages |
| `PUT /users` | administration ou réglages de l'organisation Zoho CRM, hors de l'usage d'un connecteur | réglages |
| `PUT /users/{user}` | administration ou réglages de l'organisation Zoho CRM, hors de l'usage d'un connecteur | réglages |
| `PUT /{moduleApiName}/{recordId}/actions/share` | portée propre à chaque module (ZohoCRM.share.<module>), qu'une opération générique ne sait pas exiger | réglages |
| `PUT /{module}` | administration ou réglages de l'organisation Zoho CRM, hors de l'usage d'un connecteur | réglages |
| `PUT /{module}/{dealId}/Contact_Roles` | plusieurs éléments par appel, résultat par élément dans un 2xx : l'opération sur un seul élément est offerte | réglages |
| `PUT /{parentRecordModule}/{parentRecordId}/Notes` | déjà couverte par les opérations des notes (/Notes) | réglages |
| `PUT /{parentRecordModule}/{parentRecordId}/Notes/{noteId}` | déjà couverte par les opérations des notes (/Notes) | réglages |
| `PUT /{parentRecordModule}/{parentRecord}/{relatedList}` | administration ou réglages de l'organisation Zoho CRM, hors de l'usage d'un connecteur | réglages |

## Écarts depuis la génération précédente

Version `0.1.1` (spécification `8, 8.0`) : ajouts ou modifications compatibles.
* Modifiées : `attachment_download`, `user_list`

## Points à relire

- [x] `auth` : moyens oauth2_code : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai organization_whoami ; « qui suis-je » organization_whoami
- [x] `cases` : record_count : entrées du cas fixées par les réglages (criteria, email, module_api_name) ; record_list : entrées du cas fixées par les réglages (fields, ids, module, per_page) ; record_search : entrées du cas fixées par les réglages (criteria, module, page, per_page) ; record_tag_add : entrées du cas fixées par les réglages (id, module, tags) ; record_tag_remove : entrées du cas fixées par les réglages (id, module, tags) ; textes d'exemple remplacés par des textes fictifs ([cases.replace]) : 29
- [x] `effects` : POST /coql : effet read imposé par les réglages
- [x] `i18n` : clés lyxal_i18n connect.zoho_crm.name, connect.zoho_crm.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : POST /Contacts/roles : contact_roles, un seul élément par appel (réglages [inputs] single_items) ; POST /Events/{event}/actions/cancel : data, un seul élément par appel (réglages [inputs] single_items) ; POST /Leads/{leadId}/actions/convert : data, un seul élément par appel (réglages [inputs] single_items) ; POST /Leads/{leadId}/actions/convert : propriétés du corps non reprises (réglages [inputs.body_omitted]) : data/default ; POST /Notes : data, un seul élément par appel (réglages [inputs] single_items) ; POST /settings/tags : tags, un seul élément par appel (réglages [inputs] single_items) ; POST /{moduleApiName}/{id}/actions/convert : data, un seul élément par appel (réglages [inputs] single_items) ; POST /{moduleName}/{id}/actions/send_mail : data, un seul élément par appel (réglages [inputs] single_items) ; POST /{module} : data, un seul élément par appel (réglages [inputs] single_items) ; POST /{module}/upsert : data, un seul élément par appel (réglages [inputs] single_items) ; POST /{module}/{id}/actions/add_tags : propriétés du corps non reprises (réglages [inputs.body_omitted]) : ids ; POST /{module}/{id}/actions/add_tags : tags, un seul élément par appel (réglages [inputs] single_items) ; POST /{module}/{id}/actions/remove_tags : propriétés du corps non reprises (réglages [inputs.body_omitted]) : ids ; POST /{module}/{id}/actions/remove_tags : tags, un seul élément par appel (réglages [inputs] single_items) ; POST /{module}/{recordId}/actions/clone : data, un seul élément par appel (réglages [inputs] single_items) ; PUT /Contacts/roles/{role} : contact_roles, un seul élément par appel (réglages [inputs] single_items) ; PUT /Notes/{id} : data, un seul élément par appel (réglages [inputs] single_items) ; PUT /settings/tags/{id} : tags, un seul élément par appel (réglages [inputs] single_items) ; PUT /{moduleApiName}/{recordId}/actions/blueprint : blueprint, un seul élément par appel (réglages [inputs] single_items) ; PUT /{module}/{dealId}/Contact_Roles/{contactId} : data, un seul élément par appel (réglages [inputs] single_items) ; PUT /{module}/{recordId} : data, un seul élément par appel (réglages [inputs] single_items) ; PUT /{parentRecordModule}/{parentRecord}/{relatedList}/{record} : data, un seul élément par appel (réglages [inputs] single_items) ; attachment_list.fields : motif remplacé par les réglages ([inputs.patterns]) ; deal_contact_get.fields : motif remplacé par les réglages ([inputs.patterns]) ; deal_contact_list.fields : motif remplacé par les réglages ([inputs.patterns]) ; global_picklist_get.fields : liste sans explode lue comme un texte à virgules ; global_picklist_get.fields : motif remplacé par les réglages ([inputs.patterns]) ; global_picklist_get.include : liste sans explode lue comme un texte à virgules ; global_picklist_list.fields : liste sans explode lue comme un texte à virgules ; global_picklist_list.fields : motif remplacé par les réglages ([inputs.patterns]) ; global_picklist_list.include : liste sans explode lue comme un texte à virgules ; module_get.fields : liste sans explode lue comme un texte à virgules ; module_get.fields : motif remplacé par les réglages ([inputs.patterns]) ; module_get.module_identifier : oneOf : première forme retenue ; module_list.fields : liste sans explode lue comme un texte à virgules ; module_list.fields : motif remplacé par les réglages ([inputs.patterns]) ; note_get.fields : motif remplacé par les réglages ([inputs.patterns]) ; note_list.fields : motif remplacé par les réglages ([inputs.patterns]) ; note_list.page : non repris, contraire au curseur de la pagination ; paramètre cross_filters non repris (réglages [inputs] query_omitted) ; paramètre filters non repris (réglages [inputs] query_omitted) ; paramètre id non repris (réglages [inputs] query_omitted) ; paramètre ids non repris (réglages [inputs] query_omitted) ; paramètre inner_details_filters non repris (réglages [inputs] query_omitted) ; paramètre notify non repris (réglages [inputs] query_omitted) ; paramètre over_write non repris (réglages [inputs] query_omitted) ; paramètre owner_id non repris (réglages [inputs] query_omitted) ; paramètre related_modules non repris (réglages [inputs] query_omitted) ; record_list.fields : motif remplacé par les réglages ([inputs.patterns]) ; record_list.ids : liste sans explode lue comme un texte à virgules ; record_list.page : non repris, contraire au curseur de la pagination ; record_note_list.fields : motif remplacé par les réglages ([inputs.patterns]) ; record_search.fields : motif remplacé par les réglages ([inputs.patterns]) ; record_timeline_list.page : non repris, contraire au curseur de la pagination ; related_record_deleted_list.fields : motif remplacé par les réglages ([inputs.patterns]) ; related_record_get.fields : motif remplacé par les réglages ([inputs.patterns]) ; related_record_list.fields : motif remplacé par les réglages ([inputs.patterns]) ; related_record_list.page : non repris, contraire au curseur de la pagination ; territory_list.ids : liste sans explode lue comme un texte à virgules ; user_get.fields : motif remplacé par les réglages ([inputs.patterns]) ; user_list : paramètre objet child_data (deepObject) non repris ; user_list.fields : motif remplacé par les réglages ([inputs.patterns]) ; user_list.ids : liste sans explode lue comme un texte à virgules
- [x] `license` : licence de la spécification : aucune licence déclarée par le dépôt : non recopiées, lues pour les noms, chemins et schémas
- [x] `output` : attachment_download : réponse binaire, rendue { size, content_type, content_base64 }
- [x] `pagination` : 1 listes sans maximum connu de taille de page, terminées sur une page vide : user_list
- [x] `rate_limit` : débit déclaré : {"per_second": 5} (documentation du service) et limites des réponses (4 Mio)
- [x] `scopes` : DELETE /{moduleApiName}/{recordId}/Attachments/{id} : 2 exigences alternatives, portées communes seules exigées ; GET /settings/related_lists : 3 exigences alternatives, portées communes seules exigées ; GET /{moduleApiName}/actions/count : 17 exigences alternatives, portées communes seules exigées ; GET /{moduleApiName}/{recordId}/Attachments : 2 exigences alternatives, portées communes seules exigées ; GET /{moduleApiName}/{recordId}/actions/blueprint : 18 exigences alternatives, portées communes seules exigées ; GET /{module}/search : 24 exigences alternatives, portées communes seules exigées ; GET /{module}/{recordId}/__timeline : 17 exigences alternatives, portées communes seules exigées ; GET /{parentRecordModule}/{parentRecordId}/Notes : 17 exigences alternatives, portées communes seules exigées ; POST /coql : 36 exigences alternatives, portées communes seules exigées ; PUT /{moduleApiName}/{recordId}/actions/blueprint : 18 exigences alternatives, portées communes seules exigées
- [x] `secrets` : champs au nom secret acceptés avec leur raison ([secrets.exceptions]) : _pin_order
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : attachment_delete, contact_role_delete, deal_contact_unlink, inventory_record_convert, lead_convert, note_delete, record_delete, record_mail_send, record_owner_change, related_record_unlink, tag_delete
