# Couverture du connecteur `freshservice`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Freshservice API v2 (description minimale), version `v2` (OpenAPI 3.0.3)
* Empreinte de la spécification : `sha256:b2c8a4d4fc000d0449e70d017321d134d1c7166f3a0980883bc481fe3d569492`
* Source : https://api.freshservice.com/ (documentation publique lue le 2026-12-24 : description écrite d'après elle)
* Licence de la spécification : description écrite pour Lyxal d'après la documentation publique (faits seulement), sous la licence du crate
* Version du connecteur : `0.1.0`
* Opérations : 166 générées, 12 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `assets` | `asset_component_list` | `GET /api/v2/assets/{display_id}/components` | read | link_header | json_pointer |
| `assets` | `asset_contract_list` | `GET /api/v2/assets/{display_id}/contracts` | read | link_header | json_pointer |
| `assets` | `asset_create` | `POST /api/v2/assets` | write | — | json_pointer |
| `assets` | `asset_delete` | `DELETE /api/v2/assets/{display_id}` | write | — | json_pointer |
| `assets` | `asset_get` | `GET /api/v2/assets/{display_id}` | read | — | json_pointer |
| `assets` | `asset_list` | `GET /api/v2/assets` | read | link_header | json_pointer |
| `assets` | `asset_move` | `PUT /api/v2/assets/{display_id}/move_workspace` | write | — | json_pointer |
| `assets` | `asset_relationship_list` | `GET /api/v2/assets/{display_id}/relationships` | read | link_header | json_pointer |
| `assets` | `asset_request_list` | `GET /api/v2/assets/{display_id}/requests` | read | link_header | json_pointer |
| `assets` | `asset_restore` | `PUT /api/v2/assets/{display_id}/restore` | write | — | json_pointer |
| `assets` | `asset_type_field_list` | `GET /api/v2/asset_types/{id}/fields` | read | — | json_pointer |
| `assets` | `asset_type_get` | `GET /api/v2/asset_types/{id}` | read | — | json_pointer |
| `assets` | `asset_type_list` | `GET /api/v2/asset_types` | read | link_header | json_pointer |
| `assets` | `asset_update` | `PUT /api/v2/assets/{display_id}` | write | — | json_pointer |
| `assets` | `product_create` | `POST /api/v2/products` | write | — | json_pointer |
| `assets` | `product_delete` | `DELETE /api/v2/products/{id}` | write | — | json_pointer |
| `assets` | `product_get` | `GET /api/v2/products/{id}` | read | — | json_pointer |
| `assets` | `product_list` | `GET /api/v2/products` | read | link_header | json_pointer |
| `assets` | `product_update` | `PUT /api/v2/products/{id}` | write | — | json_pointer |
| `assets` | `relationship_type_list` | `GET /api/v2/relationship_types` | read | link_header | json_pointer |
| `assets` | `vendor_create` | `POST /api/v2/vendors` | write | — | json_pointer |
| `assets` | `vendor_delete` | `DELETE /api/v2/vendors/{id}` | write | — | json_pointer |
| `assets` | `vendor_get` | `GET /api/v2/vendors/{id}` | read | — | json_pointer |
| `assets` | `vendor_list` | `GET /api/v2/vendors` | read | link_header | json_pointer |
| `assets` | `vendor_update` | `PUT /api/v2/vendors/{id}` | write | — | json_pointer |
| `changes` | `change_approval_cancel` | `PUT /api/v2/changes/{change_id}/approvals/{id}` | write | — | json_pointer |
| `changes` | `change_approval_get` | `GET /api/v2/changes/{change_id}/approvals/{id}` | read | — | json_pointer |
| `changes` | `change_approval_list` | `GET /api/v2/changes/{id}/approvals` | read | link_header | json_pointer |
| `changes` | `change_approval_remind` | `PUT /api/v2/changes/{change_id}/approvals/{id}/remind` | write | — | json_pointer |
| `changes` | `change_create` | `POST /api/v2/changes` | write | — | json_pointer |
| `changes` | `change_delete` | `DELETE /api/v2/changes/{id}` | write | — | json_pointer |
| `changes` | `change_field_list` | `GET /api/v2/change_form_fields` | read | — | json_pointer |
| `changes` | `change_get` | `GET /api/v2/changes/{id}` | read | — | json_pointer |
| `changes` | `change_list` | `GET /api/v2/changes` | read | link_header | json_pointer |
| `changes` | `change_move` | `PUT /api/v2/changes/{id}/move_workspace` | write | — | json_pointer |
| `changes` | `change_note_create` | `POST /api/v2/changes/{id}/notes` | write | — | json_pointer |
| `changes` | `change_note_delete` | `DELETE /api/v2/changes/{change_id}/notes/{id}` | write | — | json_pointer |
| `changes` | `change_note_list` | `GET /api/v2/changes/{id}/notes` | read | link_header | json_pointer |
| `changes` | `change_note_update` | `PUT /api/v2/changes/{change_id}/notes/{id}` | write | — | json_pointer |
| `changes` | `change_task_create` | `POST /api/v2/changes/{id}/tasks` | write | — | json_pointer |
| `changes` | `change_task_delete` | `DELETE /api/v2/changes/{change_id}/tasks/{id}` | write | — | json_pointer |
| `changes` | `change_task_list` | `GET /api/v2/changes/{id}/tasks` | read | link_header | json_pointer |
| `changes` | `change_task_update` | `PUT /api/v2/changes/{change_id}/tasks/{id}` | write | — | json_pointer |
| `changes` | `change_update` | `PUT /api/v2/changes/{id}` | write | — | json_pointer |
| `conversations` | `conversation_attachment_delete` | `DELETE /api/v2/conversations/{conversation_id}/attachments/{id}` | write | — | json_pointer |
| `conversations` | `conversation_delete` | `DELETE /api/v2/conversations/{id}` | write | — | json_pointer |
| `conversations` | `conversation_list` | `GET /api/v2/tickets/{id}/conversations` | read | link_header | json_pointer |
| `conversations` | `conversation_update` | `PUT /api/v2/conversations/{id}` | write | — | json_pointer |
| `conversations` | `ticket_note_create` | `POST /api/v2/tickets/{id}/notes` | write | — | json_pointer |
| `conversations` | `ticket_reply_create` | `POST /api/v2/tickets/{id}/reply` | write | — | json_pointer |
| `people` | `agent_get` | `GET /api/v2/agents/{id}` | read | — | json_pointer |
| `people` | `agent_group_create` | `POST /api/v2/groups` | write | — | json_pointer |
| `people` | `agent_group_delete` | `DELETE /api/v2/groups/{id}` | write | — | json_pointer |
| `people` | `agent_group_get` | `GET /api/v2/groups/{id}` | read | — | json_pointer |
| `people` | `agent_group_list` | `GET /api/v2/groups` | read | link_header | json_pointer |
| `people` | `agent_group_update` | `PUT /api/v2/groups/{id}` | write | — | json_pointer |
| `people` | `agent_list` | `GET /api/v2/agents` | read | link_header | json_pointer |
| `people` | `department_create` | `POST /api/v2/departments` | write | — | json_pointer |
| `people` | `department_delete` | `DELETE /api/v2/departments/{id}` | write | — | json_pointer |
| `people` | `department_field_list` | `GET /api/v2/department_fields` | read | — | json_pointer |
| `people` | `department_get` | `GET /api/v2/departments/{id}` | read | — | json_pointer |
| `people` | `department_list` | `GET /api/v2/departments` | read | link_header | json_pointer |
| `people` | `department_update` | `PUT /api/v2/departments/{id}` | write | — | json_pointer |
| `people` | `requester_create` | `POST /api/v2/requesters` | write | — | json_pointer |
| `people` | `requester_deactivate` | `DELETE /api/v2/requesters/{id}` | write | — | json_pointer |
| `people` | `requester_field_list` | `GET /api/v2/requester_fields` | read | — | json_pointer |
| `people` | `requester_get` | `GET /api/v2/requesters/{id}` | read | — | json_pointer |
| `people` | `requester_group_create` | `POST /api/v2/requester_groups` | write | — | json_pointer |
| `people` | `requester_group_delete` | `DELETE /api/v2/requester_groups/{id}` | write | — | json_pointer |
| `people` | `requester_group_get` | `GET /api/v2/requester_groups/{id}` | read | — | json_pointer |
| `people` | `requester_group_list` | `GET /api/v2/requester_groups` | read | link_header | json_pointer |
| `people` | `requester_group_member_add` | `POST /api/v2/requester_groups/{requester_group_id}/members/{requester_id}` | write | — | json_pointer |
| `people` | `requester_group_member_list` | `GET /api/v2/requester_groups/{id}/members` | read | link_header | json_pointer |
| `people` | `requester_group_member_remove` | `DELETE /api/v2/requester_groups/{requester_group_id}/members/{requester_id}` | write | — | json_pointer |
| `people` | `requester_group_update` | `PUT /api/v2/requester_groups/{id}` | write | — | json_pointer |
| `people` | `requester_list` | `GET /api/v2/requesters` | read | link_header | json_pointer |
| `people` | `requester_merge` | `PUT /api/v2/requesters/{id}/merge` | write | — | json_pointer |
| `people` | `requester_reactivate` | `PUT /api/v2/requesters/{id}/reactivate` | write | — | json_pointer |
| `people` | `requester_update` | `PUT /api/v2/requesters/{id}` | write | — | json_pointer |
| `people` | `role_get` | `GET /api/v2/roles/{id}` | read | — | json_pointer |
| `people` | `role_list` | `GET /api/v2/roles` | read | link_header | json_pointer |
| `problems` | `problem_create` | `POST /api/v2/problems` | write | — | json_pointer |
| `problems` | `problem_delete` | `DELETE /api/v2/problems/{id}` | write | — | json_pointer |
| `problems` | `problem_field_list` | `GET /api/v2/problem_form_fields` | read | — | json_pointer |
| `problems` | `problem_get` | `GET /api/v2/problems/{id}` | read | — | json_pointer |
| `problems` | `problem_list` | `GET /api/v2/problems` | read | link_header | json_pointer |
| `problems` | `problem_move` | `PUT /api/v2/problems/{id}/move_workspace` | write | — | json_pointer |
| `problems` | `problem_note_create` | `POST /api/v2/problems/{id}/notes` | write | — | json_pointer |
| `problems` | `problem_note_delete` | `DELETE /api/v2/problems/{problem_id}/notes/{id}` | write | — | json_pointer |
| `problems` | `problem_note_list` | `GET /api/v2/problems/{id}/notes` | read | link_header | json_pointer |
| `problems` | `problem_note_update` | `PUT /api/v2/problems/{problem_id}/notes/{id}` | write | — | json_pointer |
| `problems` | `problem_restore` | `PUT /api/v2/problems/{id}/restore` | write | — | json_pointer |
| `problems` | `problem_task_create` | `POST /api/v2/problems/{id}/tasks` | write | — | json_pointer |
| `problems` | `problem_task_delete` | `DELETE /api/v2/problems/{problem_id}/tasks/{id}` | write | — | json_pointer |
| `problems` | `problem_task_list` | `GET /api/v2/problems/{id}/tasks` | read | link_header | json_pointer |
| `problems` | `problem_task_update` | `PUT /api/v2/problems/{problem_id}/tasks/{id}` | write | — | json_pointer |
| `problems` | `problem_update` | `PUT /api/v2/problems/{id}` | write | — | json_pointer |
| `requests` | `requested_item_add` | `POST /api/v2/tickets/{id}/requested_items` | write | — | json_pointer |
| `requests` | `requested_item_list` | `GET /api/v2/tickets/{id}/requested_items` | read | link_header | json_pointer |
| `requests` | `requested_item_update` | `PUT /api/v2/tickets/{ticket_id}/requested_items/{id}` | write | — | json_pointer |
| `requests` | `service_category_list` | `GET /api/v2/service_catalog/categories` | read | link_header | json_pointer |
| `requests` | `service_item_get` | `GET /api/v2/service_catalog/items/{display_id}` | read | — | json_pointer |
| `requests` | `service_item_list` | `GET /api/v2/service_catalog/items` | read | link_header | json_pointer |
| `requests` | `service_item_search` | `GET /api/v2/service_catalog/items/search` | read | page_number | json_pointer |
| `requests` | `service_request_create` | `POST /api/v2/service_catalog/items/{display_id}/place_request` | write | — | json_pointer |
| `requests` | `ticket_approval_cancel` | `PUT /api/v2/tickets/{ticket_id}/approvals/{id}` | write | — | json_pointer |
| `requests` | `ticket_approval_get` | `GET /api/v2/tickets/{ticket_id}/approvals/{id}` | read | — | json_pointer |
| `requests` | `ticket_approval_list` | `GET /api/v2/tickets/{id}/approvals` | read | link_header | json_pointer |
| `requests` | `ticket_approval_remind` | `PUT /api/v2/tickets/{ticket_id}/approvals/{id}/remind` | write | — | json_pointer |
| `settings` | `announcement_get` | `GET /api/v2/announcements/{id}` | read | — | json_pointer |
| `settings` | `announcement_list` | `GET /api/v2/announcements` | read | link_header | json_pointer |
| `settings` | `business_hour_get` | `GET /api/v2/business_hours/{id}` | read | — | json_pointer |
| `settings` | `business_hour_list` | `GET /api/v2/business_hours` | read | link_header | json_pointer |
| `settings` | `canned_response_folder_list` | `GET /api/v2/canned_response_folders` | read | link_header | json_pointer |
| `settings` | `canned_response_folder_response_list` | `GET /api/v2/canned_response_folders/{id}/canned_responses` | read | link_header | json_pointer |
| `settings` | `canned_response_get` | `GET /api/v2/canned_responses/{id}` | read | — | json_pointer |
| `settings` | `canned_response_list` | `GET /api/v2/canned_responses` | read | link_header | json_pointer |
| `settings` | `location_create` | `POST /api/v2/locations` | write | — | json_pointer |
| `settings` | `location_delete` | `DELETE /api/v2/locations/{id}` | write | — | json_pointer |
| `settings` | `location_get` | `GET /api/v2/locations/{id}` | read | — | json_pointer |
| `settings` | `location_list` | `GET /api/v2/locations` | read | link_header | json_pointer |
| `settings` | `location_update` | `PUT /api/v2/locations/{id}` | write | — | json_pointer |
| `settings` | `sla_policy_list` | `GET /api/v2/sla_policies` | read | link_header | json_pointer |
| `settings` | `workspace_list` | `GET /api/v2/workspaces` | read | link_header | json_pointer |
| `solutions` | `solution_article_approval_request` | `PUT /api/v2/solutions/articles/{id}/send_for_approval` | write | — | json_pointer |
| `solutions` | `solution_article_create` | `POST /api/v2/solutions/articles` | write | — | json_pointer |
| `solutions` | `solution_article_delete` | `DELETE /api/v2/solutions/articles/{id}` | write | — | json_pointer |
| `solutions` | `solution_article_get` | `GET /api/v2/solutions/articles/{id}` | read | — | json_pointer |
| `solutions` | `solution_article_list` | `GET /api/v2/solutions/articles` | read | link_header | json_pointer |
| `solutions` | `solution_article_restore` | `PUT /api/v2/solutions/articles/{id}/restore` | write | — | json_pointer |
| `solutions` | `solution_article_search` | `GET /api/v2/solutions/articles/search` | read | page_number | json_pointer |
| `solutions` | `solution_article_update` | `PUT /api/v2/solutions/articles/{id}` | write | — | json_pointer |
| `solutions` | `solution_category_create` | `POST /api/v2/solutions/categories` | write | — | json_pointer |
| `solutions` | `solution_category_delete` | `DELETE /api/v2/solutions/categories/{id}` | write | — | json_pointer |
| `solutions` | `solution_category_get` | `GET /api/v2/solutions/categories/{id}` | read | — | json_pointer |
| `solutions` | `solution_category_list` | `GET /api/v2/solutions/categories` | read | link_header | json_pointer |
| `solutions` | `solution_category_update` | `PUT /api/v2/solutions/categories/{id}` | write | — | json_pointer |
| `solutions` | `solution_folder_create` | `POST /api/v2/solutions/folders` | write | — | json_pointer |
| `solutions` | `solution_folder_delete` | `DELETE /api/v2/solutions/folders/{id}` | write | — | json_pointer |
| `solutions` | `solution_folder_get` | `GET /api/v2/solutions/folders/{id}` | read | — | json_pointer |
| `solutions` | `solution_folder_list` | `GET /api/v2/solutions/folders` | read | link_header | json_pointer |
| `solutions` | `solution_folder_update` | `PUT /api/v2/solutions/folders/{id}` | write | — | json_pointer |
| `tasks` | `ticket_task_create` | `POST /api/v2/tickets/{id}/tasks` | write | — | json_pointer |
| `tasks` | `ticket_task_delete` | `DELETE /api/v2/tickets/{ticket_id}/tasks/{id}` | write | — | json_pointer |
| `tasks` | `ticket_task_list` | `GET /api/v2/tickets/{id}/tasks` | read | link_header | json_pointer |
| `tasks` | `ticket_task_update` | `PUT /api/v2/tickets/{ticket_id}/tasks/{id}` | write | — | json_pointer |
| `tasks` | `time_entry_create` | `POST /api/v2/tickets/{id}/time_entries` | write | — | json_pointer |
| `tasks` | `time_entry_delete` | `DELETE /api/v2/tickets/{ticket_id}/time_entries/{id}` | write | — | json_pointer |
| `tasks` | `time_entry_get` | `GET /api/v2/tickets/{ticket_id}/time_entries/{id}` | read | — | json_pointer |
| `tasks` | `time_entry_list` | `GET /api/v2/tickets/{id}/time_entries` | read | link_header | json_pointer |
| `tasks` | `time_entry_update` | `PUT /api/v2/tickets/{ticket_id}/time_entries/{id}` | write | — | json_pointer |
| `tickets` | `ticket_activity_list` | `GET /api/v2/tickets/{id}/activities` | read | next_url | json_pointer |
| `tickets` | `ticket_attachment_delete` | `DELETE /api/v2/tickets/{ticket_id}/attachments/{id}` | write | — | json_pointer |
| `tickets` | `ticket_child_create` | `POST /api/v2/tickets/{id}/create_child_ticket` | write | — | json_pointer |
| `tickets` | `ticket_create` | `POST /api/v2/tickets` | write | — | json_pointer |
| `tickets` | `ticket_csat_get` | `GET /api/v2/tickets/{id}/csat_response` | read | — | json_pointer |
| `tickets` | `ticket_delete` | `DELETE /api/v2/tickets/{id}` | write | — | json_pointer |
| `tickets` | `ticket_demote` | `PUT /api/v2/tickets/{id}/demote` | write | — | json_pointer |
| `tickets` | `ticket_field_list` | `GET /api/v2/ticket_form_fields` | read | — | json_pointer |
| `tickets` | `ticket_filter` | `GET /api/v2/tickets/filter` | read | page_number | json_pointer |
| `tickets` | `ticket_get` | `GET /api/v2/tickets/{id}` | read | — | json_pointer |
| `tickets` | `ticket_list` | `GET /api/v2/tickets` | read | link_header | json_pointer |
| `tickets` | `ticket_move` | `PUT /api/v2/tickets/{id}/move_workspace` | write | — | json_pointer |
| `tickets` | `ticket_promote` | `PUT /api/v2/tickets/{id}/promote` | write | — | json_pointer |
| `tickets` | `ticket_restore` | `PUT /api/v2/tickets/{id}/restore` | write | — | json_pointer |
| `tickets` | `ticket_update` | `PUT /api/v2/tickets/{id}` | write | — | json_pointer |

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `DELETE /api/v2/agents/{id}` | retire un compte d'agent : à faire dans Freshservice | réglages |
| `DELETE /api/v2/agents/{id}/forget` | effacement définitif d'une personne et de ses tickets | réglages |
| `DELETE /api/v2/requesters/{id}/forget` | effacement définitif d'une personne et de ses tickets | réglages |
| `DELETE /api/v2/solutions/articles/{id}/delete_forever` | effacement définitif : la corbeille est offerte | réglages |
| `GET /api/v2/attachments/{id}` | mène à l'adresse signée d'un fichier | réglages |
| `POST /api/v2/agents` | crée un compte d'agent, compté dans l'abonnement : à faire dans Freshservice | réglages |
| `POST /api/v2/audit_log/export` | export dont l'adresse de téléchargement est rendue sans autre contrôle | réglages |
| `PUT /api/v2/agents/{id}` | modifie les rôles et les droits d'un agent : à faire dans Freshservice | réglages |
| `PUT /api/v2/agents/{id}/convert_to_requester` | change le rang d'un compte : à faire dans Freshservice | réglages |
| `PUT /api/v2/agents/{id}/reactivate` | rend son compte à un agent, compté dans l'abonnement | réglages |
| `PUT /api/v2/assets/{display_id}/delete_forever` | effacement définitif : la corbeille est offerte | réglages |
| `PUT /api/v2/requesters/{id}/convert_to_agent` | donne un compte d'agent, compté dans l'abonnement | réglages |

## Écarts depuis la génération précédente

Première génération (version `0.1.0`, spécification `v2`).

## Points à relire

- [x] `auth` : moyens basic : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai workspace_list ; « qui suis-je » absent
- [x] `i18n` : clés lyxal_i18n connect.freshservice.name, connect.freshservice.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : agent_group_create.description : longueur admise 1000000 (réglages [inputs.text_lengths]) ; agent_group_update.description : longueur admise 1000000 (réglages [inputs.text_lengths]) ; asset_create.description : longueur admise 1000000 (réglages [inputs.text_lengths]) ; asset_update.description : longueur admise 1000000 (réglages [inputs.text_lengths]) ; change_create.description : longueur admise 1000000 (réglages [inputs.text_lengths]) ; change_create.planning_fields.backout_plan.description : longueur admise 1000000 (réglages [inputs.text_lengths]) ; change_create.planning_fields.change_impact.description : longueur admise 1000000 (réglages [inputs.text_lengths]) ; change_create.planning_fields.reason_for_change.description : longueur admise 1000000 (réglages [inputs.text_lengths]) ; change_create.planning_fields.rollout_plan.description : longueur admise 1000000 (réglages [inputs.text_lengths]) ; change_note_create.body : longueur admise 1000000 (réglages [inputs.text_lengths]) ; change_note_update.body : longueur admise 1000000 (réglages [inputs.text_lengths]) ; change_task_create.description : longueur admise 1000000 (réglages [inputs.text_lengths]) ; change_task_update.description : longueur admise 1000000 (réglages [inputs.text_lengths]) ; change_update.description : longueur admise 1000000 (réglages [inputs.text_lengths]) ; change_update.planning_fields.backout_plan.description : longueur admise 1000000 (réglages [inputs.text_lengths]) ; change_update.planning_fields.change_impact.description : longueur admise 1000000 (réglages [inputs.text_lengths]) ; change_update.planning_fields.reason_for_change.description : longueur admise 1000000 (réglages [inputs.text_lengths]) ; change_update.planning_fields.rollout_plan.description : longueur admise 1000000 (réglages [inputs.text_lengths]) ; conversation_update.body : longueur admise 1000000 (réglages [inputs.text_lengths]) ; department_create.description : longueur admise 1000000 (réglages [inputs.text_lengths]) ; department_update.description : longueur admise 1000000 (réglages [inputs.text_lengths]) ; location_create.address.country : règle country_code_iso2 déduite du nom ; location_update.address.country : règle country_code_iso2 déduite du nom ; paramètre bypass_mandatory non repris (réglages [inputs] query_omitted) ; paramètre include non repris (réglages [inputs] query_omitted) ; paramètre page non repris (réglages [inputs] query_omitted) ; paramètre start_token non repris (réglages [inputs] query_omitted) ; problem_create.analysis_fields.problem_cause.description : longueur admise 1000000 (réglages [inputs.text_lengths]) ; problem_create.analysis_fields.problem_impact.description : longueur admise 1000000 (réglages [inputs.text_lengths]) ; problem_create.analysis_fields.problem_symptom.description : longueur admise 1000000 (réglages [inputs.text_lengths]) ; problem_create.description : longueur admise 1000000 (réglages [inputs.text_lengths]) ; problem_note_create.body : longueur admise 1000000 (réglages [inputs.text_lengths]) ; problem_note_update.body : longueur admise 1000000 (réglages [inputs.text_lengths]) ; problem_task_create.description : longueur admise 1000000 (réglages [inputs.text_lengths]) ; problem_task_update.description : longueur admise 1000000 (réglages [inputs.text_lengths]) ; problem_update.analysis_fields.problem_cause.description : longueur admise 1000000 (réglages [inputs.text_lengths]) ; problem_update.analysis_fields.problem_impact.description : longueur admise 1000000 (réglages [inputs.text_lengths]) ; problem_update.analysis_fields.problem_symptom.description : longueur admise 1000000 (réglages [inputs.text_lengths]) ; problem_update.description : longueur admise 1000000 (réglages [inputs.text_lengths]) ; product_create.description : longueur admise 1000000 (réglages [inputs.text_lengths]) ; product_update.description : longueur admise 1000000 (réglages [inputs.text_lengths]) ; requester_group_create.description : longueur admise 1000000 (réglages [inputs.text_lengths]) ; requester_group_update.description : longueur admise 1000000 (réglages [inputs.text_lengths]) ; service_item_search.per_page : valeur par défaut 30 (réglages [inputs.defaults]) ; solution_article_create.description : longueur admise 1000000 (réglages [inputs.text_lengths]) ; solution_article_search.per_page : valeur par défaut 30 (réglages [inputs.defaults]) ; solution_article_update.description : longueur admise 1000000 (réglages [inputs.text_lengths]) ; solution_category_create.description : longueur admise 1000000 (réglages [inputs.text_lengths]) ; solution_category_update.description : longueur admise 1000000 (réglages [inputs.text_lengths]) ; solution_folder_create.description : longueur admise 1000000 (réglages [inputs.text_lengths]) ; solution_folder_update.description : longueur admise 1000000 (réglages [inputs.text_lengths]) ; ticket_child_create.description : longueur admise 1000000 (réglages [inputs.text_lengths]) ; ticket_create.description : longueur admise 1000000 (réglages [inputs.text_lengths]) ; ticket_filter.per_page : valeur par défaut 30 (réglages [inputs.defaults]) ; ticket_note_create.body : longueur admise 1000000 (réglages [inputs.text_lengths]) ; ticket_reply_create.body : longueur admise 1000000 (réglages [inputs.text_lengths]) ; ticket_task_create.description : longueur admise 1000000 (réglages [inputs.text_lengths]) ; ticket_task_update.description : longueur admise 1000000 (réglages [inputs.text_lengths]) ; ticket_update.description : longueur admise 1000000 (réglages [inputs.text_lengths]) ; vendor_create.address.country : règle country_code_iso2 déduite du nom ; vendor_create.description : longueur admise 1000000 (réglages [inputs.text_lengths]) ; vendor_update.address.country : règle country_code_iso2 déduite du nom ; vendor_update.description : longueur admise 1000000 (réglages [inputs.text_lengths])
- [x] `license` : licence de la spécification : description écrite pour Lyxal d'après la documentation publique (faits seulement), sous la licence du crate
- [x] `polling` : déclencheurs polling proposés (opération de liste à réponse propre { items, cursor }, CONNECTORS.md §15) : change_list (updated_since); problem_list (updated_since); ticket_list (updated_since)
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 1} (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs secrets retirés des réponses (output.redact) : /**/icon_detail/url (1), /change/description (4), /changes/*/description (1), attachment_url (40), body (10), canonical_url (40), description (23), icon_url (5), resolution_notes_html (7)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : agent_group_create, agent_group_delete, agent_group_update, asset_delete, change_approval_cancel, change_approval_remind, change_delete, change_note_create, change_note_delete, change_task_delete, conversation_attachment_delete, conversation_delete, conversation_update, department_delete, location_delete, problem_delete, problem_note_create, problem_note_delete, problem_task_delete, product_delete, requested_item_add, requested_item_update, requester_create, requester_deactivate, requester_group_delete, requester_group_member_add, requester_group_member_remove, requester_merge, requester_reactivate, requester_update, service_request_create, solution_article_approval_request, solution_article_create, solution_article_delete, solution_article_update, solution_category_delete, solution_folder_create, solution_folder_delete, solution_folder_update, ticket_approval_cancel, ticket_approval_remind, ticket_attachment_delete, ticket_child_create, ticket_create, ticket_delete, ticket_note_create, ticket_promote, ticket_reply_create, ticket_task_delete, ticket_update, time_entry_delete, vendor_delete
