# Couverture du connecteur `clickup`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : ClickUp API v2 Reference, version `2.0` (OpenAPI 3.1.0)
* Empreinte de la spécification : `sha256:1719294ea0236399bad79c8f102ea9a65e88b00c7851fe999bd901e6d63684de`
* Source : https://developer.clickup.com/openapi/clickup-api-v2-reference.json (description OpenAPI 3.1 de l'API v2, lue le 2026-12-24)
* Licence de la spécification : aucune licence de la description : non recopiée, adresse et empreinte notées
* Version du connecteur : `0.1.0`
* Opérations : 129 générées, 9 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `checklists` | `checklist_delete` | `DELETE /v2/checklist/{checklist_id}` | write | — | json_pointer |
| `checklists` | `checklist_item_create` | `POST /v2/checklist/{checklist_id}/checklist_item` | write | — | json_pointer |
| `checklists` | `checklist_item_delete` | `DELETE /v2/checklist/{checklist_id}/checklist_item/{checklist_item_id}` | write | — | json_pointer |
| `checklists` | `checklist_item_update` | `PUT /v2/checklist/{checklist_id}/checklist_item/{checklist_item_id}` | write | — | json_pointer |
| `checklists` | `checklist_update` | `PUT /v2/checklist/{checklist_id}` | write | — | json_pointer |
| `checklists` | `task_checklist_create` | `POST /v2/task/{task_id}/checklist` | write | — | json_pointer |
| `comments` | `comment_delete` | `DELETE /v2/comment/{comment_id}` | write | — | json_pointer |
| `comments` | `comment_reply_create` | `POST /v2/comment/{comment_id}/reply` | write | — | json_pointer |
| `comments` | `comment_reply_list` | `GET /v2/comment/{comment_id}/reply` | read | — | json_pointer |
| `comments` | `comment_update` | `PUT /v2/comment/{comment_id}` | write | — | json_pointer |
| `comments` | `list_comment_create` | `POST /v2/list/{list_id}/comment` | write | — | json_pointer |
| `comments` | `list_comment_list` | `GET /v2/list/{list_id}/comment` | read | — | json_pointer |
| `comments` | `task_comment_create` | `POST /v2/task/{task_id}/comment` | write | — | json_pointer |
| `comments` | `task_comment_list` | `GET /v2/task/{task_id}/comment` | read | — | json_pointer |
| `comments` | `view_comment_create` | `POST /v2/view/{view_id}/comment` | write | — | json_pointer |
| `comments` | `view_comment_list` | `GET /v2/view/{view_id}/comment` | read | — | json_pointer |
| `custom_fields` | `folder_field_list` | `GET /v2/folder/{folder_id}/field` | read | — | json_pointer |
| `custom_fields` | `list_field_list` | `GET /v2/list/{list_id}/field` | read | — | json_pointer |
| `custom_fields` | `space_field_list` | `GET /v2/space/{space_id}/field` | read | — | json_pointer |
| `custom_fields` | `task_field_clear` | `DELETE /v2/task/{task_id}/field/{field_id}` | write | — | json_pointer |
| `custom_fields` | `task_field_set` | `POST /v2/task/{task_id}/field/{field_id}` | write | — | json_pointer |
| `custom_fields` | `workspace_field_list` | `GET /v2/team/{team_id}/field` | read | — | json_pointer |
| `folders` | `folder_delete` | `DELETE /v2/folder/{folder_id}` | write | — | json_pointer |
| `folders` | `folder_get` | `GET /v2/folder/{folder_id}` | read | — | json_pointer |
| `folders` | `folder_move` | `PUT /v2/folder/{folder_id}/position` | write | — | json_pointer |
| `folders` | `folder_update` | `PUT /v2/folder/{folder_id}` | write | — | json_pointer |
| `folders` | `space_folder_create` | `POST /v2/space/{space_id}/folder` | write | — | json_pointer |
| `folders` | `space_folder_create_from_template` | `POST /v2/space/{space_id}/folder_template/{template_id}` | write | — | json_pointer |
| `folders` | `space_folder_list` | `GET /v2/space/{space_id}/folder` | read | — | json_pointer |
| `goals` | `goal_create` | `POST /v2/team/{team_id}/goal` | write | — | json_pointer |
| `goals` | `goal_delete` | `DELETE /v2/goal/{goal_id}` | write | — | json_pointer |
| `goals` | `goal_get` | `GET /v2/goal/{goal_id}` | read | — | json_pointer |
| `goals` | `goal_key_result_create` | `POST /v2/goal/{goal_id}/key_result` | write | — | json_pointer |
| `goals` | `goal_list` | `GET /v2/team/{team_id}/goal` | read | — | json_pointer |
| `goals` | `goal_update` | `PUT /v2/goal/{goal_id}` | write | — | json_pointer |
| `goals` | `key_result_delete` | `DELETE /v2/key_result/{key_result_id}` | write | — | json_pointer |
| `goals` | `key_result_update` | `PUT /v2/key_result/{key_result_id}` | write | — | json_pointer |
| `groups` | `group_create` | `POST /v2/team/{team_id}/group` | write | — | json_pointer |
| `groups` | `group_delete` | `DELETE /v2/group/{group_id}` | write | — | json_pointer |
| `groups` | `group_list` | `GET /v2/group` | read | — | json_pointer |
| `groups` | `group_update` | `PUT /v2/group/{group_id}` | write | — | json_pointer |
| `guests` | `folder_guest_add` | `POST /v2/folder/{folder_id}/guest/{guest_id}` | write | — | json_pointer |
| `guests` | `folder_guest_remove` | `DELETE /v2/folder/{folder_id}/guest/{guest_id}` | write | — | json_pointer |
| `guests` | `guest_delete` | `DELETE /v2/team/{team_id}/guest/{guest_id}` | write | — | json_pointer |
| `guests` | `guest_get` | `GET /v2/team/{team_id}/guest/{guest_id}` | read | — | json_pointer |
| `guests` | `guest_invite` | `POST /v2/team/{team_id}/guest` | write | — | json_pointer |
| `guests` | `guest_update` | `PUT /v2/team/{team_id}/guest/{guest_id}` | write | — | json_pointer |
| `guests` | `list_guest_add` | `POST /v2/list/{list_id}/guest/{guest_id}` | write | — | json_pointer |
| `guests` | `list_guest_remove` | `DELETE /v2/list/{list_id}/guest/{guest_id}` | write | — | json_pointer |
| `guests` | `task_guest_add` | `POST /v2/task/{task_id}/guest/{guest_id}` | write | — | json_pointer |
| `guests` | `task_guest_remove` | `DELETE /v2/task/{task_id}/guest/{guest_id}` | write | — | json_pointer |
| `lists` | `folder_list_create` | `POST /v2/folder/{folder_id}/list` | write | — | json_pointer |
| `lists` | `folder_list_create_from_template` | `POST /v2/folder/{folder_id}/list_template/{template_id}` | write | — | json_pointer |
| `lists` | `folder_list_list` | `GET /v2/folder/{folder_id}/list` | read | — | json_pointer |
| `lists` | `list_delete` | `DELETE /v2/list/{list_id}` | write | — | json_pointer |
| `lists` | `list_get` | `GET /v2/list/{list_id}` | read | — | json_pointer |
| `lists` | `list_task_add` | `POST /v2/list/{list_id}/task/{task_id}` | write | — | json_pointer |
| `lists` | `list_task_remove` | `DELETE /v2/list/{list_id}/task/{task_id}` | write | — | json_pointer |
| `lists` | `list_update` | `PUT /v2/list/{list_id}` | write | — | json_pointer |
| `lists` | `space_list_create` | `POST /v2/space/{space_id}/list` | write | — | json_pointer |
| `lists` | `space_list_create_from_template` | `POST /v2/space/{space_id}/list_template/{template_id}` | write | — | json_pointer |
| `lists` | `space_list_list` | `GET /v2/space/{space_id}/list` | read | — | json_pointer |
| `members` | `list_member_list` | `GET /v2/list/{list_id}/member` | read | — | json_pointer |
| `members` | `task_member_list` | `GET /v2/task/{task_id}/member` | read | — | json_pointer |
| `spaces` | `space_create` | `POST /v2/team/{team_id}/space` | write | — | json_pointer |
| `spaces` | `space_delete` | `DELETE /v2/space/{space_id}` | write | — | json_pointer |
| `spaces` | `space_get` | `GET /v2/space/{space_id}` | read | — | json_pointer |
| `spaces` | `space_list` | `GET /v2/team/{team_id}/space` | read | — | json_pointer |
| `spaces` | `space_update` | `PUT /v2/space/{space_id}` | write | — | json_pointer |
| `tags` | `space_tag_create` | `POST /v2/space/{space_id}/tag` | write | — | json_pointer |
| `tags` | `space_tag_delete` | `DELETE /v2/space/{space_id}/tag/{tag_name}` | write | — | json_pointer |
| `tags` | `space_tag_list` | `GET /v2/space/{space_id}/tag` | read | — | json_pointer |
| `tags` | `space_tag_update` | `PUT /v2/space/{space_id}/tag/{tag_name}` | write | — | json_pointer |
| `tags` | `task_tag_add` | `POST /v2/task/{task_id}/tag/{tag_name}` | write | — | json_pointer |
| `tags` | `task_tag_remove` | `DELETE /v2/task/{task_id}/tag/{tag_name}` | write | — | json_pointer |
| `tasks` | `list_task_list` | `GET /v2/list/{list_id}/task` | read | page_number | json_pointer |
| `tasks` | `task_create` | `POST /v2/list/{list_id}/task` | write | — | json_pointer |
| `tasks` | `task_create_from_template` | `POST /v2/list/{list_id}/taskTemplate/{template_id}` | write | — | json_pointer |
| `tasks` | `task_delete` | `DELETE /v2/task/{task_id}` | write | — | json_pointer |
| `tasks` | `task_dependency_add` | `POST /v2/task/{task_id}/dependency` | write | — | json_pointer |
| `tasks` | `task_dependency_remove` | `DELETE /v2/task/{task_id}/dependency` | write | — | json_pointer |
| `tasks` | `task_get` | `GET /v2/task/{task_id}` | read | — | json_pointer |
| `tasks` | `task_link_add` | `POST /v2/task/{task_id}/link/{links_to}` | write | — | json_pointer |
| `tasks` | `task_link_remove` | `DELETE /v2/task/{task_id}/link/{links_to}` | write | — | json_pointer |
| `tasks` | `task_merge` | `POST /v2/task/{task_id}/merge` | write | — | json_pointer |
| `tasks` | `task_time_in_status_bulk_get` | `GET /v2/task/bulk_time_in_status/task_ids` | read | — | json_pointer |
| `tasks` | `task_time_in_status_get` | `GET /v2/task/{task_id}/time_in_status` | read | — | json_pointer |
| `tasks` | `task_update` | `PUT /v2/task/{task_id}` | write | — | json_pointer |
| `tasks` | `team_task_list` | `GET /v2/team/{team_Id}/task` | read | page_number | json_pointer |
| `time_tracking` | `time_entry_create` | `POST /v2/team/{team_Id}/time_entries` | write | — | json_pointer |
| `time_tracking` | `time_entry_current_get` | `GET /v2/team/{team_id}/time_entries/current` | read | — | json_pointer |
| `time_tracking` | `time_entry_delete` | `DELETE /v2/team/{team_id}/time_entries/{timer_id}` | write | — | json_pointer |
| `time_tracking` | `time_entry_get` | `GET /v2/team/{team_id}/time_entries/{timer_id}` | read | — | json_pointer |
| `time_tracking` | `time_entry_history_list` | `GET /v2/team/{team_id}/time_entries/{timer_id}/history` | read | — | json_pointer |
| `time_tracking` | `time_entry_list` | `GET /v2/team/{team_Id}/time_entries` | read | — | json_pointer |
| `time_tracking` | `time_entry_start` | `POST /v2/team/{team_Id}/time_entries/start` | write | — | json_pointer |
| `time_tracking` | `time_entry_stop` | `POST /v2/team/{team_id}/time_entries/stop` | write | — | json_pointer |
| `time_tracking` | `time_entry_tag_add` | `POST /v2/team/{team_id}/time_entries/tags` | write | — | json_pointer |
| `time_tracking` | `time_entry_tag_list` | `GET /v2/team/{team_id}/time_entries/tags` | read | — | json_pointer |
| `time_tracking` | `time_entry_tag_remove` | `DELETE /v2/team/{team_id}/time_entries/tags` | write | — | json_pointer |
| `time_tracking` | `time_entry_tag_update` | `PUT /v2/team/{team_id}/time_entries/tags` | write | — | json_pointer |
| `time_tracking` | `time_entry_update` | `PUT /v2/team/{team_id}/time_entries/{timer_id}` | write | — | json_pointer |
| `users` | `user_delete` | `DELETE /v2/team/{team_id}/user/{user_id}` | write | — | json_pointer |
| `users` | `user_get` | `GET /v2/team/{team_id}/user/{user_id}` | read | — | json_pointer |
| `users` | `user_invite` | `POST /v2/team/{team_id}/user` | write | — | json_pointer |
| `users` | `user_update` | `PUT /v2/team/{team_id}/user/{user_id}` | write | — | json_pointer |
| `views` | `folder_view_create` | `POST /v2/folder/{folder_id}/view` | write | — | json_pointer |
| `views` | `folder_view_list` | `GET /v2/folder/{folder_id}/view` | read | — | json_pointer |
| `views` | `list_view_create` | `POST /v2/list/{list_id}/view` | write | — | json_pointer |
| `views` | `list_view_list` | `GET /v2/list/{list_id}/view` | read | — | json_pointer |
| `views` | `space_view_create` | `POST /v2/space/{space_id}/view` | write | — | json_pointer |
| `views` | `space_view_list` | `GET /v2/space/{space_id}/view` | read | — | json_pointer |
| `views` | `view_delete` | `DELETE /v2/view/{view_id}` | write | — | json_pointer |
| `views` | `view_get` | `GET /v2/view/{view_id}` | read | — | json_pointer |
| `views` | `view_task_list` | `GET /v2/view/{view_id}/task` | read | page_number | json_pointer |
| `views` | `view_update` | `PUT /v2/view/{view_id}` | write | — | json_pointer |
| `views` | `workspace_view_create` | `POST /v2/team/{team_id}/view` | write | — | json_pointer |
| `views` | `workspace_view_list` | `GET /v2/team/{team_id}/view` | read | — | json_pointer |
| `webhooks` | `webhook_delete` | `DELETE /v2/webhook/{webhook_id}` | write | — | json_pointer |
| `webhooks` | `webhook_list` | `GET /v2/team/{team_id}/webhook` | read | — | json_pointer |
| `workspaces` | `workspace_custom_role_list` | `GET /v2/team/{team_id}/customroles` | read | — | json_pointer |
| `workspaces` | `workspace_folder_template_list` | `GET /v2/team/{team_id}/folder_template` | read | — | json_pointer |
| `workspaces` | `workspace_list` | `GET /v2/team` | read | — | json_pointer |
| `workspaces` | `workspace_list_template_list` | `GET /v2/team/{team_id}/list_template` | read | — | json_pointer |
| `workspaces` | `workspace_plan_get` | `GET /v2/team/{team_id}/plan` | read | — | json_pointer |
| `workspaces` | `workspace_seats_get` | `GET /v2/team/{team_id}/seats` | read | — | json_pointer |
| `workspaces` | `workspace_shared_get` | `GET /v2/team/{team_id}/shared` | read | — | json_pointer |
| `workspaces` | `workspace_task_template_list` | `GET /v2/team/{team_id}/taskTemplate` | read | — | json_pointer |
| `workspaces` | `workspace_task_type_list` | `GET /v2/team/{team_id}/custom_item` | read | — | json_pointer |

Écrites à la main et gardées : `user_whoami`.

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `DELETE /v2/task/{task_id}/time/{interval_id}` | ancien suivi du temps, remplacé par les entrées de temps (time_entry_*) | réglages |
| `GET /v2/task/{task_id}/time` | ancien suivi du temps, remplacé par les entrées de temps (time_entry_*) | réglages |
| `GET /v2/user` | écrite à la main (user_whoami) : seuls l'identifiant et le nom de la personne sont rendus | réglages |
| `POST /v2/oauth/token` | échange de jeton : le secret client et le jeton passent par le moyen OAuth 2.0 du connecteur | réglages |
| `POST /v2/task/{task_id}/attachment` | corps multipart/form-data : fonction propre ou encodeur à écrire à la main | automatique |
| `POST /v2/task/{task_id}/time` | ancien suivi du temps, remplacé par les entrées de temps (time_entry_*) | réglages |
| `POST /v2/team/{team_id}/webhook` | rend le secret de signature du webhook et reçoit l'adresse de rappel : le webhook se crée par l'API de ClickUp, hors de Lyxal | réglages |
| `PUT /v2/task/{task_id}/time/{interval_id}` | ancien suivi du temps, remplacé par les entrées de temps (time_entry_*) | réglages |
| `PUT /v2/webhook/{webhook_id}` | reçoit l'adresse de rappel, qui porte la clé d'un point d'arrivée | réglages |

## Écarts depuis la génération précédente

Version `0.1.1` (spécification `2.0`) : ajouts ou modifications compatibles.
* Modifiées : `task_merge`

## Points à relire

- [x] `auth` : moyens bearer, oauth2_code : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai user_whoami ; « qui suis-je » user_whoami
- [x] `cases` : group_list : exemple du paramètre group_ids contraire à son schéma, écarté ; space_tag_update : entrées du cas fixées par les réglages (tag) ; textes d'exemple remplacés par des textes fictifs ([cases.replace]) : 14 ; workspace_task_type_list : exemple de réponse d'une autre forme que le schéma : réponse synthétisée
- [x] `excluded` : exclusions automatiques à confirmer (ou opérations à écrire à la main) : POST /v2/task/{task_id}/attachment
- [x] `i18n` : clés lyxal_i18n connect.clickup.name, connect.clickup.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : PUT /v2/comment/{comment_id} : propriétés du corps non reprises (réglages [inputs.body_omitted]) : group_assignee ; comment_reply_create.comment_markdown : longueur admise 200000 (réglages [inputs.text_lengths]) ; comment_reply_create.comment_text : longueur admise 200000 (réglages [inputs.text_lengths]) ; comment_update.comment_text : longueur admise 200000 (réglages [inputs.text_lengths]) ; folder_field_list : en-tête Content-Type non repris (réservé ou nom refusé) ; folder_list_create.content : longueur admise 200000 (réglages [inputs.text_lengths]) ; folder_list_create.markdown_content : longueur admise 200000 (réglages [inputs.text_lengths]) ; folder_list_create_from_template.options.content : longueur admise 200000 (réglages [inputs.text_lengths]) ; folder_view_create.columns : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; folder_view_create.filters : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; folder_view_create.sorting : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; goal_create.description : longueur admise 200000 (réglages [inputs.text_lengths]) ; goal_delete : en-tête Content-Type non repris (réservé ou nom refusé) ; goal_update.description : longueur admise 200000 (réglages [inputs.text_lengths]) ; list_comment_create.comment_text : longueur admise 200000 (réglages [inputs.text_lengths]) ; list_delete : en-tête Content-Type non repris (réservé ou nom refusé) ; list_field_list : en-tête Content-Type non repris (réservé ou nom refusé) ; list_update.content : longueur admise 200000 (réglages [inputs.text_lengths]) ; list_update.markdown_content : longueur admise 200000 (réglages [inputs.text_lengths]) ; list_view_create.columns : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; list_view_create.filters : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; list_view_create.sorting : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; space_field_list : en-tête Content-Type non repris (réservé ou nom refusé) ; space_folder_create_from_template.options.content : longueur admise 200000 (réglages [inputs.text_lengths]) ; space_list_create.content : longueur admise 200000 (réglages [inputs.text_lengths]) ; space_list_create.markdown_content : longueur admise 200000 (réglages [inputs.text_lengths]) ; space_list_create_from_template.options.content : longueur admise 200000 (réglages [inputs.text_lengths]) ; space_tag_list : en-tête Content-Type non repris (réservé ou nom refusé) ; space_view_create.columns : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; space_view_create.filters : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; space_view_create.sorting : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; task_comment_create.comment_markdown : longueur admise 200000 (réglages [inputs.text_lengths]) ; task_comment_create.comment_text : longueur admise 200000 (réglages [inputs.text_lengths]) ; task_create.description : longueur admise 200000 (réglages [inputs.text_lengths]) ; task_create.markdown_content : longueur admise 200000 (réglages [inputs.text_lengths]) ; task_delete : en-tête Content-Type non repris (réservé ou nom refusé) ; task_tag_add : en-tête Content-Type non repris (réservé ou nom refusé) ; task_tag_remove : en-tête Content-Type non repris (réservé ou nom refusé) ; task_time_in_status_bulk_get : en-tête Content-Type non repris (réservé ou nom refusé) ; task_time_in_status_get : en-tête Content-Type non repris (réservé ou nom refusé) ; task_update.description : longueur admise 200000 (réglages [inputs.text_lengths]) ; task_update.markdown_content : longueur admise 200000 (réglages [inputs.text_lengths]) ; texte vide accepté dans les champs facultatifs des corps d'écriture (réglages [inputs] empty_strings) ; time_entry_create.description : longueur admise 200000 (réglages [inputs.text_lengths]) ; time_entry_current_get : en-tête Content-Type non repris (réservé ou nom refusé) ; time_entry_delete : en-tête Content-Type non repris (réservé ou nom refusé) ; time_entry_get : en-tête Content-Type non repris (réservé ou nom refusé) ; time_entry_history_list : en-tête Content-Type non repris (réservé ou nom refusé) ; time_entry_list : en-tête Content-Type non repris (réservé ou nom refusé) ; time_entry_start.description : longueur admise 200000 (réglages [inputs.text_lengths]) ; time_entry_stop : en-tête Content-Type non repris (réservé ou nom refusé) ; time_entry_tag_list : en-tête Content-Type non repris (réservé ou nom refusé) ; time_entry_update.description : longueur admise 200000 (réglages [inputs.text_lengths]) ; view_comment_create.comment_text : longueur admise 200000 (réglages [inputs.text_lengths]) ; view_update.columns : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; view_update.filters : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; view_update.sorting : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; workspace_field_list : en-tête Content-Type non repris (réservé ou nom refusé) ; workspace_folder_template_list : en-tête Content-Type non repris (réservé ou nom refusé) ; workspace_list_template_list : en-tête Content-Type non repris (réservé ou nom refusé) ; workspace_task_template_list : en-tête Content-Type non repris (réservé ou nom refusé) ; workspace_view_create.columns : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; workspace_view_create.filters : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; workspace_view_create.sorting : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects)
- [x] `license` : licence de la spécification : aucune licence de la description : non recopiée, adresse et empreinte notées
- [x] `output` : 1 succès dont la description ne dit pas le contenu, rendus tels quels sauf une page HTML (output.format any) : task_merge ; task_time_in_status_get : réponse entière (current_status à côté de status_history)
- [x] `pagination` : comment_reply_list : liste sans pagination reconnue (none) ; folder_field_list : liste sans pagination reconnue (none) ; folder_list_list : liste sans pagination reconnue (none) ; folder_view_list : liste sans pagination reconnue (none) ; group_list : liste sans pagination reconnue (none) ; list_comment_list : liste sans pagination reconnue (none) ; list_field_list : liste sans pagination reconnue (none) ; list_member_list : liste sans pagination reconnue (none) ; list_view_list : liste sans pagination reconnue (none) ; space_field_list : liste sans pagination reconnue (none) ; space_folder_list : liste sans pagination reconnue (none) ; space_list : liste sans pagination reconnue (none) ; space_list_list : liste sans pagination reconnue (none) ; space_tag_list : liste sans pagination reconnue (none) ; space_view_list : liste sans pagination reconnue (none) ; task_comment_list : liste sans pagination reconnue (none) ; task_member_list : liste sans pagination reconnue (none) ; time_entry_list : liste sans pagination reconnue (none) ; time_entry_tag_list : liste sans pagination reconnue (none) ; view_comment_list : liste sans pagination reconnue (none) ; webhook_list : liste sans pagination reconnue (none) ; workspace_custom_role_list : liste sans pagination reconnue (none) ; workspace_field_list : liste sans pagination reconnue (none) ; workspace_folder_template_list : liste sans pagination reconnue (none) ; workspace_list : liste sans pagination reconnue (none) ; workspace_list_template_list : liste sans pagination reconnue (none) ; workspace_task_template_list : liste sans pagination reconnue (none) ; workspace_task_type_list : liste sans pagination reconnue (none) ; workspace_view_list : liste sans pagination reconnue (none)
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 1, "wait": {"header": "x-ratelimit-reset", "unit": "unix_seconds"}} (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs secrets retirés des réponses (output.redact) : /attachments/*/thumbnail_large (1), /attachments/*/thumbnail_medium (1), /attachments/*/thumbnail_small (1), /attachments/*/url (1), /attachments/*/url_w_host (1), /attachments/*/url_w_query (1), editor_token (1), endpoint (1), inbound_address (21), secret (1), token (16)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : checklist_delete, checklist_item_delete, comment_delete, folder_delete, folder_guest_add, folder_guest_remove, goal_delete, group_create, group_delete, group_update, guest_delete, guest_invite, guest_update, key_result_delete, list_delete, list_guest_add, list_guest_remove, list_task_remove, space_delete, space_tag_delete, task_delete, task_dependency_remove, task_field_clear, task_guest_add, task_guest_remove, task_link_remove, task_merge, task_tag_remove, time_entry_delete, time_entry_tag_remove, user_delete, user_invite, user_update, view_delete, webhook_delete
