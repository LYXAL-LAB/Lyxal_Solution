# Couverture du connecteur `todoist`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Todoist API, version `1` (OpenAPI 3.1.0)
* Empreinte de la spécification : `sha256:405108a4ff162ec2f516dce9c2c01ae5f6c88d8352a6e2ce3f5b75cda03c5399`
* Source : https://developer.todoist.com/openapi.json (description OpenAPI 3.1 de l'API v1, lue le 2026-12-24)
* Licence de la spécification : aucune licence de la description : non recopiée, adresse et empreinte notées
* Version du connecteur : `0.1.0`
* Opérations : 103 générées, 23 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `comments` | `comment_create` | `POST /api/v1/comments` | write | — | json_pointer |
| `comments` | `comment_delete` | `DELETE /api/v1/comments/{comment_id}` | write | — | json_pointer |
| `comments` | `comment_get` | `GET /api/v1/comments/{comment_id}` | read | — | json_pointer |
| `comments` | `comment_list` | `GET /api/v1/comments` | read | cursor_param | json_pointer |
| `comments` | `comment_reaction_create` | `POST /api/v1/comments/{comment_id}/reactions` | write | — | json_pointer |
| `comments` | `comment_reaction_remove` | `POST /api/v1/comments/{comment_id}/reactions/remove` | write | — | json_pointer |
| `comments` | `comment_update` | `POST /api/v1/comments/{comment_id}` | write | — | json_pointer |
| `labels` | `filter_delete` | `DELETE /api/v1/filters/{filter_id}` | write | — | json_pointer |
| `labels` | `label_create` | `POST /api/v1/labels` | write | — | json_pointer |
| `labels` | `label_delete` | `DELETE /api/v1/labels/{label_id}` | write | — | json_pointer |
| `labels` | `label_get` | `GET /api/v1/labels/{label_id}` | read | — | json_pointer |
| `labels` | `label_list` | `GET /api/v1/labels` | read | cursor_param | json_pointer |
| `labels` | `label_search` | `GET /api/v1/labels/search` | read | cursor_param | json_pointer |
| `labels` | `label_update` | `POST /api/v1/labels/{label_id}` | write | — | json_pointer |
| `labels` | `shared_label_list` | `GET /api/v1/labels/shared` | read | cursor_param | json_pointer |
| `labels` | `shared_label_remove` | `POST /api/v1/labels/shared/remove` | write | — | json_pointer |
| `labels` | `shared_label_rename` | `POST /api/v1/labels/shared/rename` | write | — | json_pointer |
| `projects` | `folder_create` | `POST /api/v1/folders` | write | — | json_pointer |
| `projects` | `folder_delete` | `DELETE /api/v1/folders/{folder_id}` | write | — | json_pointer |
| `projects` | `folder_get` | `GET /api/v1/folders/{folder_id}` | read | — | json_pointer |
| `projects` | `folder_list` | `GET /api/v1/folders` | read | cursor_param | json_pointer |
| `projects` | `folder_update` | `POST /api/v1/folders/{folder_id}` | write | — | json_pointer |
| `projects` | `project_archive` | `POST /api/v1/projects/{project_id}/archive` | write | — | json_pointer |
| `projects` | `project_archived_list` | `GET /api/v1/projects/archived` | read | cursor_param | json_pointer |
| `projects` | `project_collaborator_list` | `GET /api/v1/projects/{project_id}/collaborators` | read | cursor_param | json_pointer |
| `projects` | `project_create` | `POST /api/v1/projects` | write | — | json_pointer |
| `projects` | `project_create_from_template` | `POST /api/v1/projects/from_template` | write | — | json_pointer |
| `projects` | `project_delete` | `DELETE /api/v1/projects/{project_id}` | write | — | json_pointer |
| `projects` | `project_get` | `GET /api/v1/projects/{project_id}` | read | — | json_pointer |
| `projects` | `project_import_template` | `POST /api/v1/projects/{project_id}/import_template` | write | — | json_pointer |
| `projects` | `project_join` | `POST /api/v1/projects/{project_id}/join` | write | — | json_pointer |
| `projects` | `project_list` | `GET /api/v1/projects` | read | cursor_param | json_pointer |
| `projects` | `project_permission_list` | `GET /api/v1/projects/permissions` | read | — | json_pointer |
| `projects` | `project_search` | `GET /api/v1/projects/search` | read | cursor_param | json_pointer |
| `projects` | `project_unarchive` | `POST /api/v1/projects/{project_id}/unarchive` | write | — | json_pointer |
| `projects` | `project_update` | `POST /api/v1/projects/{project_id}` | write | — | json_pointer |
| `reminders` | `location_reminder_create` | `POST /api/v1/location_reminders` | write | — | json_pointer |
| `reminders` | `location_reminder_delete` | `DELETE /api/v1/location_reminders/{reminder_id}` | write | — | json_pointer |
| `reminders` | `location_reminder_get` | `GET /api/v1/location_reminders/{reminder_id}` | read | — | json_pointer |
| `reminders` | `location_reminder_list` | `GET /api/v1/location_reminders` | read | cursor_param | json_pointer |
| `reminders` | `location_reminder_update` | `POST /api/v1/location_reminders/{reminder_id}` | write | — | json_pointer |
| `reminders` | `reminder_create` | `POST /api/v1/reminders` | write | — | json_pointer |
| `reminders` | `reminder_delete` | `DELETE /api/v1/reminders/{reminder_id}` | write | — | json_pointer |
| `reminders` | `reminder_get` | `GET /api/v1/reminders/{reminder_id}` | read | — | json_pointer |
| `reminders` | `reminder_list` | `GET /api/v1/reminders` | read | cursor_param | json_pointer |
| `reminders` | `reminder_update` | `POST /api/v1/reminders/{reminder_id}` | write | — | json_pointer |
| `sections` | `section_archive` | `POST /api/v1/sections/{section_id}/archive` | write | — | json_pointer |
| `sections` | `section_archived_list` | `GET /api/v1/sections/archived` | read | cursor_param | json_pointer |
| `sections` | `section_create` | `POST /api/v1/sections` | write | — | json_pointer |
| `sections` | `section_delete` | `DELETE /api/v1/sections/{section_id}` | write | — | json_pointer |
| `sections` | `section_get` | `GET /api/v1/sections/{section_id}` | read | — | json_pointer |
| `sections` | `section_list` | `GET /api/v1/sections` | read | cursor_param | json_pointer |
| `sections` | `section_search` | `GET /api/v1/sections/search` | read | cursor_param | json_pointer |
| `sections` | `section_unarchive` | `POST /api/v1/sections/{section_id}/unarchive` | write | — | json_pointer |
| `sections` | `section_update` | `POST /api/v1/sections/{section_id}` | write | — | json_pointer |
| `tasks` | `task_close` | `POST /api/v1/tasks/{task_id}/close` | write | — | json_pointer |
| `tasks` | `task_completed_by_due_date_list` | `GET /api/v1/tasks/completed/by_due_date` | read | cursor_param | json_pointer |
| `tasks` | `task_completed_list` | `GET /api/v1/tasks/completed/by_completion_date` | read | cursor_param | json_pointer |
| `tasks` | `task_create` | `POST /api/v1/tasks` | write | — | json_pointer |
| `tasks` | `task_delete` | `DELETE /api/v1/tasks/{task_id}` | write | — | json_pointer |
| `tasks` | `task_filter` | `GET /api/v1/tasks/filter` | read | cursor_param | json_pointer |
| `tasks` | `task_get` | `GET /api/v1/tasks/{task_id}` | read | — | json_pointer |
| `tasks` | `task_list` | `GET /api/v1/tasks` | read | cursor_param | json_pointer |
| `tasks` | `task_move` | `POST /api/v1/tasks/{task_id}/move` | write | — | json_pointer |
| `tasks` | `task_quick_create` | `POST /api/v1/tasks/quick` | write | — | json_pointer |
| `tasks` | `task_reopen` | `POST /api/v1/tasks/{task_id}/reopen` | write | — | json_pointer |
| `tasks` | `task_update` | `POST /api/v1/tasks/{task_id}` | write | — | json_pointer |
| `templates` | `project_template_csv_export` | `GET /api/v1/templates/file` | read | — | json_pointer |
| `templates` | `project_template_preview_get` | `GET /api/v1/templates/preview` | read | — | json_pointer |
| `templates` | `template_category_list` | `GET /api/v1/templates/categories` | read | — | json_pointer |
| `templates` | `template_description_generate` | `POST /api/v1/templates/generate_description` | write | — | json_pointer |
| `templates` | `template_get` | `GET /api/v1/templates/{template_id}` | read | — | json_pointer |
| `templates` | `template_import_into_project` | `POST /api/v1/templates/import_into_project_from_template_id` | write | — | json_pointer |
| `templates` | `template_list` | `GET /api/v1/templates` | read | cursor_param | json_pointer |
| `templates` | `template_preview_get` | `GET /api/v1/templates/{template_id}/preview` | read | — | json_pointer |
| `templates` | `template_use` | `POST /api/v1/templates/{template_id}/use` | write | — | json_pointer |
| `templates` | `template_user_create` | `POST /api/v1/templates/user` | write | — | json_pointer |
| `templates` | `template_user_delete` | `DELETE /api/v1/templates/user/{template_id}` | write | — | json_pointer |
| `templates` | `template_user_update` | `PUT /api/v1/templates/user/{template_id}` | write | — | json_pointer |
| `user` | `activity_list` | `GET /api/v1/activities` | read | cursor_param | json_pointer |
| `user` | `id_mapping_get` | `GET /api/v1/id_mappings/{obj_name}/{obj_ids}` | read | — | json_pointer |
| `user` | `notification_setting_update` | `PUT /api/v1/notification_setting` | write | — | json_pointer |
| `user` | `productivity_stats_get` | `GET /api/v1/tasks/completed/stats` | read | — | json_pointer |
| `user` | `subscription_get` | `POST /api/v1/payments/get_subscription_info` | read | — | json_pointer |
| `user` | `subscription_reactivate` | `POST /api/v1/payments/reactivate_plan` | write | — | json_pointer |
| `user` | `usage_billing_history_list` | `GET /api/v1/usage_billing/history` | read | cursor_param | json_pointer |
| `user` | `usage_billing_state_get` | `GET /api/v1/usage_billing/state` | read | — | json_pointer |
| `user` | `usage_billing_summary_get` | `GET /api/v1/usage_billing/usage_summary` | read | — | json_pointer |
| `workspaces` | `workspace_create` | `POST /api/v1/workspaces` | write | — | json_pointer |
| `workspaces` | `workspace_delete` | `DELETE /api/v1/workspaces/{workspace_id}` | write | — | json_pointer |
| `workspaces` | `workspace_get` | `GET /api/v1/workspaces/{workspace_id}` | read | — | json_pointer |
| `workspaces` | `workspace_invitation_list` | `GET /api/v1/workspaces/invitations/all` | read | — | json_pointer |
| `workspaces` | `workspace_invitation_revoke` | `POST /api/v1/workspaces/invitations/delete` | write | — | json_pointer |
| `workspaces` | `workspace_invited_email_list` | `GET /api/v1/workspaces/invitations` | read | — | json_pointer |
| `workspaces` | `workspace_list` | `GET /api/v1/workspaces` | read | — | json_pointer |
| `workspaces` | `workspace_member_delete` | `DELETE /api/v1/workspaces/{workspace_id}/users/{user_id}` | write | — | json_pointer |
| `workspaces` | `workspace_member_invite` | `POST /api/v1/workspaces/{workspace_id}/users/invite` | write | — | json_pointer |
| `workspaces` | `workspace_member_list` | `GET /api/v1/workspaces/users` | read | cursor_param | json_pointer |
| `workspaces` | `workspace_member_update` | `POST /api/v1/workspaces/{workspace_id}/users/{user_id}` | write | — | json_pointer |
| `workspaces` | `workspace_plan_get` | `GET /api/v1/workspaces/plan_details` | read | — | json_pointer |
| `workspaces` | `workspace_project_active_list` | `GET /api/v1/workspaces/{workspace_id}/projects/active` | read | cursor_param | json_pointer |
| `workspaces` | `workspace_project_archived_list` | `GET /api/v1/workspaces/{workspace_id}/projects/archived` | read | cursor_param | json_pointer |
| `workspaces` | `workspace_update` | `POST /api/v1/workspaces/{workspace_id}` | write | — | json_pointer |

Écrites à la main et gardées : `user_whoami`.

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `DELETE /api/v1/access_tokens` | révocation : reçoit le jeton d'accès et le secret de l'application | réglages |
| `DELETE /api/v1/emails` | adresses électroniques secrètes non offertes | réglages |
| `DELETE /api/v1/uploads` | téléversements non repris (envoi multipart) | réglages |
| `GET /api/v1/backups` | reçoit un code de second facteur et rend les adresses des sauvegardes | réglages |
| `GET /api/v1/backups/download` | sauvegarde entière du compte (archive ZIP) | réglages |
| `GET /api/v1/templates/url` | rend l'adresse de téléchargement d'un export, lisible sans authentification | réglages |
| `GET /api/v1/user` | écrite à la main (user_whoami) : la réponse porte le jeton d'API de la personne, seuls son identifiant et son nom sont rendus | réglages |
| `POST /api/v1/access_tokens/migrate_personal_token` | échange de jeton : reçoit et rend un jeton d'accès | réglages |
| `POST /api/v1/payments/cancel_plan_with_redirect_to_stripe` | rend l'adresse du portail de facturation, ouverte sans authentification | réglages |
| `POST /api/v1/projects/import` | corps multipart/form-data : fonction propre ou encodeur à écrire à la main | automatique |
| `POST /api/v1/projects/{project_id}/import` | corps multipart/form-data : fonction propre ou encodeur à écrire à la main | automatique |
| `POST /api/v1/revoke` | révocation : reçoit le jeton d'accès | réglages |
| `POST /api/v1/templates/create_project_from_file` | corps multipart/form-data : fonction propre ou encodeur à écrire à la main | automatique |
| `POST /api/v1/templates/import_into_project_from_file` | corps multipart/form-data : fonction propre ou encodeur à écrire à la main | automatique |
| `POST /api/v1/templates/user/import` | import d'un fichier (envoi multipart ou CSV) : un modèle se crée depuis un projet ou un contenu (template_user_create) | réglages |
| `POST /api/v1/templates/user/preview` | corps multipart/form-data : fonction propre ou encodeur à écrire à la main | automatique |
| `POST /api/v1/uploads` | corps multipart/form-data : fonction propre ou encodeur à écrire à la main | automatique |
| `POST /api/v1/usage_billing/top_up` | rend l'adresse d'une page de paiement à usage unique | réglages |
| `POST /api/v1/workspaces/join` | reçoit un code d'invitation | réglages |
| `POST /api/v1/workspaces/logo` | corps multipart/form-data : fonction propre ou encodeur à écrire à la main | automatique |
| `PUT /api/v1/emails` | rend l'adresse électronique secrète d'une tâche ou d'un projet : qui la connaît y écrit | réglages |
| `PUT /api/v1/workspaces/invitations/{invite_code}/accept` | code d'invitation dans l'adresse | réglages |
| `PUT /api/v1/workspaces/invitations/{invite_code}/reject` | code d'invitation dans l'adresse | réglages |

## Écarts depuis la génération précédente

Version `0.1.0` (spécification `1`) : ajouts ou modifications compatibles.
* Modifiées : `workspace_update`

## Points à relire

- [x] `auth` : moyens bearer, oauth2_code : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai user_whoami ; « qui suis-je » user_whoami
- [x] `cases` : activity_list : entrées du cas fixées par les réglages (date_from) ; activity_list : exemple du paramètre object_event_types contraire à son schéma, écarté ; filter_delete : entrées du cas fixées par les réglages (filter_id) ; label_delete : entrées du cas fixées par les réglages (label_id) ; label_get : entrées du cas fixées par les réglages (label_id) ; label_update : entrées du cas fixées par les réglages (label_id) ; textes d'exemple remplacés par des textes fictifs ([cases.replace]) : 9
- [x] `effects` : POST /api/v1/payments/get_subscription_info : effet read imposé par les réglages
- [x] `excluded` : exclusions automatiques à confirmer (ou opérations à écrire à la main) : POST /api/v1/projects/import, POST /api/v1/projects/{project_id}/import, POST /api/v1/templates/create_project_from_file, POST /api/v1/templates/import_into_project_from_file, POST /api/v1/templates/user/preview, POST /api/v1/uploads, POST /api/v1/workspaces/logo
- [x] `i18n` : clés lyxal_i18n connect.todoist.name, connect.todoist.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : POST /api/v1/workspaces/{workspace_id} : propriétés du corps non reprises (réglages [inputs.body_omitted]) : invite_code ; activity_list.initiator_id : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; activity_list.object_id : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; activity_list.object_type : anyOf : première forme retenue ; activity_list.parent_item_id : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; activity_list.parent_project_id : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; activity_list.workspace_id : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; label_create.color : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; paramètre public_key non repris (réglages [inputs] query_omitted) ; project_create.color : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; template_user_create.color : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; workspace_create.properties.country : règle country_code_iso2 déduite du nom ; workspace_update.properties.country : règle country_code_iso2 déduite du nom
- [x] `license` : licence de la spécification : aucune licence de la description : non recopiée, adresse et empreinte notées
- [x] `output` : project_template_csv_export : réponse en texte (output.format) ; project_template_preview_get : réponse entière (notes, project_notes, project_view_options_defaults, projects, reminders, sections… à côté de items) ; usage_billing_state_get : réponse entière (available_amount, available_units, currency, depleted, is_settled_low_balance, low_balance… à côté de top_up_presets) ; usage_billing_summary_get : réponse entière (charged_amount, charged_units, currency, usage_count à côté de groups) ; workspace_plan_get : réponse entière (cancel_at_period_end, current_active_projects, current_member_count, current_plan, current_plan_status, downgrade_at… à côté de price_list)
- [x] `pagination` : template_category_list : liste sans pagination reconnue (none)
- [x] `polling` : déclencheurs polling proposés (opération de liste à réponse propre { items, cursor }, CONNECTORS.md §15) : task_completed_list (since); task_completed_by_due_date_list (since)
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 1} (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs secrets retirés des réponses (output.redact) : billing_portal_switch_to_annual_url (2), billing_portal_url (2), invite_code (4), public_key (16)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : comment_delete, filter_delete, folder_delete, label_delete, location_reminder_delete, project_delete, reminder_delete, section_delete, subscription_reactivate, task_delete, template_user_delete, workspace_delete, workspace_invitation_revoke, workspace_member_delete, workspace_member_invite, workspace_member_update
