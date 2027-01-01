# Couverture du connecteur `monday`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : monday.com API, version `2026-10` (GraphQL (schéma SDL))
* Empreinte de la spécification : `sha256:0a71d85bd5b176955908986eed8b3c97d13aa9f8d4533f39ecc27080a7515c00`
* Source : https://api.monday.com/v2/get_schema?format=sdl (schéma GraphQL de la version 2026-10, lu le 2026-12-24)
* Licence de la spécification : aucune licence déclarée : non recopié, adresse et empreinte notées
* Version du connecteur : `0.1.0`
* Opérations : 89 générées, 246 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `boards` | `automation_list` | `query board_automations` | read | graphql_cursor | graphql_errors |
| `boards` | `board_archive` | `mutation archive_board` | write | — | graphql_errors |
| `boards` | `board_create` | `mutation create_board` | write | — | graphql_errors |
| `boards` | `board_delete` | `mutation delete_board` | write | — | graphql_errors |
| `boards` | `board_duplicate` | `mutation duplicate_board` | write | — | graphql_errors |
| `boards` | `board_list` | `query boards` | read | page_number | graphql_errors |
| `boards` | `board_team_add` | `mutation add_teams_to_board` | write | — | graphql_errors |
| `boards` | `board_team_remove` | `mutation delete_teams_from_board` | write | — | graphql_errors |
| `boards` | `board_user_add` | `mutation add_users_to_board` | write | — | graphql_errors |
| `boards` | `board_user_remove` | `mutation delete_subscribers_from_board` | write | — | graphql_errors |
| `boards` | `group_archive` | `mutation archive_group` | write | — | graphql_errors |
| `boards` | `group_create` | `mutation create_group` | write | — | graphql_errors |
| `boards` | `group_delete` | `mutation delete_group` | write | — | graphql_errors |
| `boards` | `group_duplicate` | `mutation duplicate_group` | write | — | graphql_errors |
| `boards` | `group_update` | `mutation update_group` | write | — | graphql_errors |
| `boards` | `tag_create` | `mutation create_or_get_tag` | write | — | graphql_errors |
| `boards` | `tag_list` | `query tags` | read | — | graphql_errors |
| `columns` | `column_create` | `mutation create_column` | write | — | graphql_errors |
| `columns` | `column_delete` | `mutation delete_column` | write | — | graphql_errors |
| `columns` | `column_metadata_update` | `mutation change_column_metadata` | write | — | graphql_errors |
| `columns` | `column_title_update` | `mutation change_column_title` | write | — | graphql_errors |
| `columns` | `column_type_schema_get` | `query get_column_type_schema` | read | — | graphql_errors |
| `columns` | `column_update` | `mutation update_column` | write | — | graphql_errors |
| `columns` | `dropdown_column_create` | `mutation create_dropdown_column` | write | — | graphql_errors |
| `columns` | `dropdown_column_update` | `mutation update_dropdown_column` | write | — | graphql_errors |
| `columns` | `status_column_create` | `mutation create_status_column` | write | — | graphql_errors |
| `columns` | `status_column_update` | `mutation update_status_column` | write | — | graphql_errors |
| `docs` | `doc_block_bulk_create` | `mutation create_doc_blocks` | write | — | graphql_errors |
| `docs` | `doc_block_create` | `mutation create_doc_block` | write | — | graphql_errors |
| `docs` | `doc_block_delete` | `mutation delete_doc_block` | write | — | graphql_errors |
| `docs` | `doc_block_update` | `mutation update_doc_block` | write | — | graphql_errors |
| `docs` | `doc_create` | `mutation create_doc` | write | — | graphql_errors |
| `docs` | `doc_list` | `query docs` | read | page_number | graphql_errors |
| `docs` | `doc_version_list` | `query doc_version_history` | read | — | graphql_errors |
| `items` | `asset_list` | `query assets` | read | — | graphql_errors |
| `items` | `item_archive` | `mutation archive_item` | write | — | graphql_errors |
| `items` | `item_board_move` | `mutation move_item_to_board` | write | — | graphql_errors |
| `items` | `item_create` | `mutation create_item` | write | — | graphql_errors |
| `items` | `item_delete` | `mutation delete_item` | write | — | graphql_errors |
| `items` | `item_duplicate` | `mutation duplicate_item` | write | — | graphql_errors |
| `items` | `item_group_move` | `mutation move_item_to_group` | write | — | graphql_errors |
| `items` | `item_list` | `query items` | read | page_number | graphql_errors |
| `items` | `item_position_update` | `mutation change_item_position` | write | — | graphql_errors |
| `items` | `item_simple_value_update` | `mutation change_simple_column_value` | write | — | graphql_errors |
| `items` | `item_value_update` | `mutation change_column_value` | write | — | graphql_errors |
| `items` | `item_values_update` | `mutation change_multiple_column_values` | write | — | graphql_errors |
| `items` | `subitem_create` | `mutation create_subitem` | write | — | graphql_errors |
| `timeline` | `custom_activity_create` | `mutation create_custom_activity` | write | — | graphql_errors |
| `timeline` | `custom_activity_delete` | `mutation delete_custom_activity` | write | — | graphql_errors |
| `timeline` | `custom_activity_list` | `query custom_activity` | read | — | graphql_errors |
| `timeline` | `timeline_item_create` | `mutation create_timeline_item` | write | — | graphql_errors |
| `timeline` | `timeline_item_delete` | `mutation delete_timeline_item` | write | — | graphql_errors |
| `timeline` | `timeline_item_get` | `query timeline_item` | read | — | graphql_errors |
| `updates` | `item_update_clear` | `mutation clear_item_updates` | write | — | graphql_errors |
| `updates` | `notification_create` | `mutation create_notification` | write | — | graphql_errors |
| `updates` | `notification_list` | `query notifications` | read | — | graphql_errors |
| `updates` | `reply_list` | `query replies` | read | page_number | graphql_errors |
| `updates` | `update_create` | `mutation create_update` | write | — | graphql_errors |
| `updates` | `update_delete` | `mutation delete_update` | write | — | graphql_errors |
| `updates` | `update_edit` | `mutation edit_update` | write | — | graphql_errors |
| `updates` | `update_like` | `mutation like_update` | write | — | graphql_errors |
| `updates` | `update_list` | `query updates` | read | page_number | graphql_errors |
| `updates` | `update_pin` | `mutation pin_to_top` | write | — | graphql_errors |
| `updates` | `update_unlike` | `mutation unlike_update` | write | — | graphql_errors |
| `updates` | `update_unpin` | `mutation unpin_from_top` | write | — | graphql_errors |
| `users` | `account_get` | `query account` | read | — | graphql_errors |
| `users` | `account_role_list` | `query account_roles` | read | — | graphql_errors |
| `users` | `department_list` | `query departments` | read | — | graphql_errors |
| `users` | `team_create` | `mutation create_team` | write | — | graphql_errors |
| `users` | `team_delete` | `mutation delete_team` | write | — | graphql_errors |
| `users` | `team_list` | `query teams` | read | — | graphql_errors |
| `users` | `time_off_list` | `query time_offs` | read | graphql_cursor | graphql_errors |
| `users` | `user_list` | `query users` | read | page_number | graphql_errors |
| `users` | `user_time_off_list` | `query user_pto` | read | — | graphql_errors |
| `users` | `work_schedule_list` | `query work_schedules` | read | graphql_cursor | graphql_errors |
| `webhooks` | `webhook_delete` | `mutation delete_webhook` | write | — | graphql_errors |
| `webhooks` | `webhook_list` | `query webhooks` | read | — | graphql_errors |
| `workspaces` | `folder_create` | `mutation create_folder` | write | — | graphql_errors |
| `workspaces` | `folder_delete` | `mutation delete_folder` | write | — | graphql_errors |
| `workspaces` | `folder_list` | `query folders` | read | page_number | graphql_errors |
| `workspaces` | `folder_update` | `mutation update_folder` | write | — | graphql_errors |
| `workspaces` | `workspace_create` | `mutation create_workspace` | write | — | graphql_errors |
| `workspaces` | `workspace_delete` | `mutation delete_workspace` | write | — | graphql_errors |
| `workspaces` | `workspace_list` | `query workspaces` | read | page_number | graphql_errors |
| `workspaces` | `workspace_team_add` | `mutation add_teams_to_workspace` | write | — | graphql_errors |
| `workspaces` | `workspace_team_remove` | `mutation delete_teams_from_workspace` | write | — | graphql_errors |
| `workspaces` | `workspace_update` | `mutation update_workspace` | write | — | graphql_errors |
| `workspaces` | `workspace_user_add` | `mutation add_users_to_workspace` | write | — | graphql_errors |
| `workspaces` | `workspace_user_remove` | `mutation delete_users_from_workspace` | write | — | graphql_errors |

Écrites à la main et gardées : `board_item_list`, `item_next_page_list`, `item_search`, `user_whoami`.

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `mutation activate_form` | formulaires désignés par le jeton de leur lien public (formToken), et mot de passe de formulaire | réglages |
| `mutation activate_managed_column` | réglage d'affichage, objets et modèles propres à l'interface de monday.com, hors du périmètre | réglages |
| `mutation activate_users` | refus par personne ou par élément (ou tâche de fond) rendus dans une réponse 200, ou administration du compte | réglages |
| `mutation add_content_to_doc_from_markdown` | refus rendus dans success et error d'une réponse 200, que le format déclaré ne lit pas | réglages |
| `mutation add_file_to_column` | envoi multipart d'un fichier | réglages |
| `mutation add_file_to_update` | envoi multipart d'un fichier | réglages |
| `mutation add_required_column` | réglage d'affichage, objets et modèles propres à l'interface de monday.com, hors du périmètre | réglages |
| `mutation add_subscribers_to_board` | dépréciée : add_users_to_board la remplace | réglages |
| `mutation add_subscribers_to_object` | réglage d'affichage, objets et modèles propres à l'interface de monday.com, hors du périmètre | réglages |
| `mutation add_users_to_team` | refus par personne ou par élément (ou tâche de fond) rendus dans une réponse 200, ou administration du compte | réglages |
| `mutation archive_object` | réglage d'affichage, objets et modèles propres à l'interface de monday.com, hors du périmètre | réglages |
| `mutation assign_department_members` | refus par personne ou par élément (ou tâche de fond) rendus dans une réponse 200, ou administration du compte | réglages |
| `mutation assign_department_owner` | refus par personne ou par élément (ou tâche de fond) rendus dans une réponse 200, ou administration du compte | réglages |
| `mutation assign_team_owners` | refus par personne ou par élément (ou tâche de fond) rendus dans une réponse 200, ou administration du compte | réglages |
| `mutation assign_time_off` | refus par personne ou par élément (ou tâche de fond) rendus dans une réponse 200, ou administration du compte | réglages |
| `mutation assign_work_schedule` | refus par personne ou par élément (ou tâche de fond) rendus dans une réponse 200, ou administration du compte | réglages |
| `mutation attach_dropdown_managed_column` | réglage d'affichage, objets et modèles propres à l'interface de monday.com, hors du périmètre | réglages |
| `mutation attach_status_managed_column` | réglage d'affichage, objets et modèles propres à l'interface de monday.com, hors du périmètre | réglages |
| `mutation backfill_items` | refus par personne ou par élément (ou tâche de fond) rendus dans une réponse 200, ou administration du compte | réglages |
| `mutation batch_extend_trial_period` | applications du marché et du cadre de développement, hors du périmètre | réglages |
| `mutation batch_update_dependency_column` | issue rendue dans un texte JSON libre ou un champ success d'une réponse 200, que le format déclaré ne lit pas | réglages |
| `mutation bulk_archive_items` | refus par personne ou par élément (ou tâche de fond) rendus dans une réponse 200, ou administration du compte | réglages |
| `mutation bulk_delete_items` | refus par personne ou par élément (ou tâche de fond) rendus dans une réponse 200, ou administration du compte | réglages |
| `mutation bulk_object_schema_column_actions` | refus par personne ou par élément (ou tâche de fond) rendus dans une réponse 200, ou administration du compte | réglages |
| `mutation change_board_kind` | réglage du compte ou suppression en lot, hors du périmètre | réglages |
| `mutation clear_users_department` | refus par personne ou par élément (ou tâche de fond) rendus dans une réponse 200, ou administration du compte | réglages |
| `mutation complexity` | outil de l'API, sans donnée du compte | réglages |
| `mutation configure_categorize_ai_column` | assistants d'intelligence artificielle de monday.com, facturés, hors du périmètre | réglages |
| `mutation configure_extract_ai_column` | assistants d'intelligence artificielle de monday.com, facturés, hors du périmètre | réglages |
| `mutation configure_improve_text_ai_column` | assistants d'intelligence artificielle de monday.com, facturés, hors du périmètre | réglages |
| `mutation configure_open_block_ai_column` | assistants d'intelligence artificielle de monday.com, facturés, hors du périmètre | réglages |
| `mutation configure_person_assignment_ai_column` | assistants d'intelligence artificielle de monday.com, facturés, hors du périmètre | réglages |
| `mutation configure_summarize_ai_column` | assistants d'intelligence artificielle de monday.com, facturés, hors du périmètre | réglages |
| `mutation configure_translate_ai_column` | assistants d'intelligence artificielle de monday.com, facturés, hors du périmètre | réglages |
| `mutation configure_write_me_ai_column` | assistants d'intelligence artificielle de monday.com, facturés, hors du périmètre | réglages |
| `mutation connect_board_to_object_schema` | réglage d'affichage, objets et modèles propres à l'interface de monday.com, hors du périmètre | réglages |
| `mutation connect_project_to_portfolio` | issue rendue dans un texte JSON libre ou un champ success d'une réponse 200, que le format déclaré ne lit pas | réglages |
| `mutation convert_board_to_project` | issue rendue dans un texte JSON libre ou un champ success d'une réponse 200, que le format déclaré ne lit pas | réglages |
| `mutation create_app` | applications du marché et du cadre de développement, hors du périmètre | réglages |
| `mutation create_app_feature` | applications du marché et du cadre de développement, hors du périmètre | réglages |
| `mutation create_article` | réglage d'affichage, objets et modèles propres à l'interface de monday.com, hors du périmètre | réglages |
| `mutation create_board_export` | exports et tâches de fond, utiles par une adresse de téléchargement ou sans la tâche elle-même | réglages |
| `mutation create_dashboard` | réglage d'affichage, objets et modèles propres à l'interface de monday.com, hors du périmètre | réglages |
| `mutation create_department` | refus par personne ou par élément (ou tâche de fond) rendus dans une réponse 200, ou administration du compte | réglages |
| `mutation create_dropdown_managed_column` | réglage d'affichage, objets et modèles propres à l'interface de monday.com, hors du périmètre | réglages |
| `mutation create_favorite` | réglage d'affichage, objets et modèles propres à l'interface de monday.com, hors du périmètre | réglages |
| `mutation create_form` | formulaires désignés par le jeton de leur lien public (formToken), et mot de passe de formulaire | réglages |
| `mutation create_form_question` | formulaires désignés par le jeton de leur lien public (formToken), et mot de passe de formulaire | réglages |
| `mutation create_form_tag` | formulaires désignés par le jeton de leur lien public (formToken), et mot de passe de formulaire | réglages |
| `mutation create_marketplace_app_discount` | applications du marché et du cadre de développement, hors du périmètre | réglages |
| `mutation create_object` | réglage d'affichage, objets et modèles propres à l'interface de monday.com, hors du périmètre | réglages |
| `mutation create_object_relations` | réglage d'affichage, objets et modèles propres à l'interface de monday.com, hors du périmètre | réglages |
| `mutation create_object_schema` | réglage d'affichage, objets et modèles propres à l'interface de monday.com, hors du périmètre | réglages |
| `mutation create_object_schema_columns` | réglage d'affichage, objets et modèles propres à l'interface de monday.com, hors du périmètre | réglages |
| `mutation create_portfolio` | issue rendue dans un texte JSON libre ou un champ success d'une réponse 200, que le format déclaré ne lit pas | réglages |
| `mutation create_project` | issue rendue dans un texte JSON libre ou un champ success d'une réponse 200, que le format déclaré ne lit pas | réglages |
| `mutation create_pto_entry` | refus par personne ou par élément (ou tâche de fond) rendus dans une réponse 200, ou administration du compte | réglages |
| `mutation create_service_user` | rend un jeton d'accès de compte de service, ou administre ces jetons | réglages |
| `mutation create_status_managed_column` | réglage d'affichage, objets et modèles propres à l'interface de monday.com, hors du périmètre | réglages |
| `mutation create_time_off` | refus par personne ou par élément (ou tâche de fond) rendus dans une réponse 200, ou administration du compte | réglages |
| `mutation create_time_off_entry` | refus par personne ou par élément (ou tâche de fond) rendus dans une réponse 200, ou administration du compte | réglages |
| `mutation create_validation_rule` | réglage d'affichage, objets et modèles propres à l'interface de monday.com, hors du périmètre | réglages |
| `mutation create_view` | réglage d'affichage, objets et modèles propres à l'interface de monday.com, hors du périmètre | réglages |
| `mutation create_view_table` | réglage d'affichage, objets et modèles propres à l'interface de monday.com, hors du périmètre | réglages |
| `mutation create_webhook` | adresse de rappel dont les événements, signés par un jeton JWT ou non signés, ne sont pas vérifiables à la réception | réglages |
| `mutation create_widget` | réglage d'affichage, objets et modèles propres à l'interface de monday.com, hors du périmètre | réglages |
| `mutation create_work_schedule` | refus par personne ou par élément (ou tâche de fond) rendus dans une réponse 200, ou administration du compte | réglages |
| `mutation deactivate_form` | formulaires désignés par le jeton de leur lien public (formToken), et mot de passe de formulaire | réglages |
| `mutation deactivate_managed_column` | réglage d'affichage, objets et modèles propres à l'interface de monday.com, hors du périmètre | réglages |
| `mutation deactivate_users` | refus par personne ou par élément (ou tâche de fond) rendus dans une réponse 200, ou administration du compte | réglages |
| `mutation delete_app_lifecycle_subscription` | applications du marché et du cadre de développement, hors du périmètre | réglages |
| `mutation delete_article` | réglage d'affichage, objets et modèles propres à l'interface de monday.com, hors du périmètre | réglages |
| `mutation delete_board_automation` | moteur d'automatisation : suivi interne, hors du périmètre | réglages |
| `mutation delete_dashboard` | réglage d'affichage, objets et modèles propres à l'interface de monday.com, hors du périmètre | réglages |
| `mutation delete_department` | refus par personne ou par élément (ou tâche de fond) rendus dans une réponse 200, ou administration du compte | réglages |
| `mutation delete_doc` | issue rendue dans un texte JSON libre ou un champ success d'une réponse 200, que le format déclaré ne lit pas | réglages |
| `mutation delete_doc_blocks` | réglage du compte ou suppression en lot, hors du périmètre | réglages |
| `mutation delete_favorite` | réglage d'affichage, objets et modèles propres à l'interface de monday.com, hors du périmètre | réglages |
| `mutation delete_form_tag` | formulaires désignés par le jeton de leur lien public (formToken), et mot de passe de formulaire | réglages |
| `mutation delete_managed_column` | réglage d'affichage, objets et modèles propres à l'interface de monday.com, hors du périmètre | réglages |
| `mutation delete_marketplace_app_discount` | applications du marché et du cadre de développement, hors du périmètre | réglages |
| `mutation delete_object` | réglage d'affichage, objets et modèles propres à l'interface de monday.com, hors du périmètre | réglages |
| `mutation delete_object_relation` | réglage d'affichage, objets et modèles propres à l'interface de monday.com, hors du périmètre | réglages |
| `mutation delete_object_schema` | réglage d'affichage, objets et modèles propres à l'interface de monday.com, hors du périmètre | réglages |
| `mutation delete_pto_entry` | refus par personne ou par élément (ou tâche de fond) rendus dans une réponse 200, ou administration du compte | réglages |
| `mutation delete_question` | formulaires désignés par le jeton de leur lien public (formToken), et mot de passe de formulaire | réglages |
| `mutation delete_time_off` | refus par personne ou par élément (ou tâche de fond) rendus dans une réponse 200, ou administration du compte | réglages |
| `mutation delete_time_off_entry` | refus par personne ou par élément (ou tâche de fond) rendus dans une réponse 200, ou administration du compte | réglages |
| `mutation delete_validation_rule` | réglage d'affichage, objets et modèles propres à l'interface de monday.com, hors du périmètre | réglages |
| `mutation delete_view` | réglage d'affichage, objets et modèles propres à l'interface de monday.com, hors du périmètre | réglages |
| `mutation delete_widget` | réglage d'affichage, objets et modèles propres à l'interface de monday.com, hors du périmètre | réglages |
| `mutation delete_work_schedule` | refus par personne ou par élément (ou tâche de fond) rendus dans une réponse 200, ou administration du compte | réglages |
| `mutation detach_boards_from_object_schema` | réglage d'affichage, objets et modèles propres à l'interface de monday.com, hors du périmètre | réglages |
| `mutation duplicate_doc` | issue rendue dans un texte JSON libre ou un champ success d'une réponse 200, que le format déclaré ne lit pas | réglages |
| `mutation duplicate_view` | réglage d'affichage, objets et modèles propres à l'interface de monday.com, hors du périmètre | réglages |
| `mutation enroll_items_to_sequence` | refus par personne ou par élément (ou tâche de fond) rendus dans une réponse 200, ou administration du compte | réglages |
| `mutation execute_integration_block` | moteur d'automatisation : suivi interne, hors du périmètre | réglages |
| `mutation grant_marketplace_app_discount` | applications du marché et du cadre de développement, hors du périmètre | réglages |
| `mutation import_doc_from_html` | refus rendus dans success et error d'une réponse 200, que le format déclaré ne lit pas | réglages |
| `mutation increase_app_subscription_operations` | applications du marché et du cadre de développement, hors du périmètre | réglages |
| `mutation ingest_items` | refus par personne ou par élément (ou tâche de fond) rendus dans une réponse 200, ou administration du compte | réglages |
| `mutation invite_users` | refus par personne ou par élément (ou tâche de fond) rendus dans une réponse 200, ou administration du compte | réglages |
| `mutation promote_app` | applications du marché et du cadre de développement, hors du périmètre | réglages |
| `mutation publish_article` | réglage d'affichage, objets et modèles propres à l'interface de monday.com, hors du périmètre | réglages |
| `mutation publish_object` | réglage d'affichage, objets et modèles propres à l'interface de monday.com, hors du périmètre | réglages |
| `mutation regenerate_service_user_token` | rend un jeton d'accès de compte de service, ou administre ces jetons | réglages |
| `mutation remove_ai_from_column` | assistants d'intelligence artificielle de monday.com, facturés, hors du périmètre | réglages |
| `mutation remove_mock_app_subscription` | reçoit une partie du secret de signature d'une application | réglages |
| `mutation remove_required_column` | réglage d'affichage, objets et modèles propres à l'interface de monday.com, hors du périmètre | réglages |
| `mutation remove_team_owners` | refus par personne ou par élément (ou tâche de fond) rendus dans une réponse 200, ou administration du compte | réglages |
| `mutation remove_users_from_team` | refus par personne ou par élément (ou tâche de fond) rendus dans une réponse 200, ou administration du compte | réglages |
| `mutation restore_view` | réglage d'affichage, objets et modèles propres à l'interface de monday.com, hors du périmètre | réglages |
| `mutation revoke_service_user_tokens` | rend un jeton d'accès de compte de service, ou administre ces jetons | réglages |
| `mutation run_prompt` | assistants d'intelligence artificielle de monday.com, facturés, hors du périmètre | réglages |
| `mutation set_board_permission` | refus par personne ou par élément (ou tâche de fond) rendus dans une réponse 200, ou administration du compte | réglages |
| `mutation set_form_password` | formulaires désignés par le jeton de leur lien public (formToken), et mot de passe de formulaire | réglages |
| `mutation set_item_description_content` | refus rendus dans success et error d'une réponse 200, que le format déclaré ne lit pas | réglages |
| `mutation set_mock_app_subscription` | reçoit une partie du secret de signature d'une application | réglages |
| `mutation set_object_schema_column_active_state` | réglage d'affichage, objets et modèles propres à l'interface de monday.com, hors du périmètre | réglages |
| `mutation shorten_form_url` | formulaires désignés par le jeton de leur lien public (formToken), et mot de passe de formulaire | réglages |
| `mutation submit_api_feedback` | outil de l'API, sans donnée du compte | réglages |
| `mutation unassign_department_owners` | refus par personne ou par élément (ou tâche de fond) rendus dans une réponse 200, ou administration du compte | réglages |
| `mutation unassign_time_off` | refus par personne ou par élément (ou tâche de fond) rendus dans une réponse 200, ou administration du compte | réglages |
| `mutation unassign_work_schedule` | refus par personne ou par élément (ou tâche de fond) rendus dans une réponse 200, ou administration du compte | réglages |
| `mutation undo_action` | refus par personne ou par élément (ou tâche de fond) rendus dans une réponse 200, ou administration du compte | réglages |
| `mutation unpublish_object` | réglage d'affichage, objets et modèles propres à l'interface de monday.com, hors du périmètre | réglages |
| `mutation update_app` | applications du marché et du cadre de développement, hors du périmètre | réglages |
| `mutation update_app_feature` | applications du marché et du cadre de développement, hors du périmètre | réglages |
| `mutation update_app_lifecycle_subscription` | applications du marché et du cadre de développement, hors du périmètre | réglages |
| `mutation update_article_block` | réglage d'affichage, objets et modèles propres à l'interface de monday.com, hors du périmètre | réglages |
| `mutation update_assets_on_item` | fichiers désignés par des adresses que monday.com appelle | réglages |
| `mutation update_board` | issue rendue dans un texte JSON libre ou un champ success d'une réponse 200, que le format déclaré ne lit pas | réglages |
| `mutation update_board_hierarchy` | issue rendue dans un texte JSON libre ou un champ success d'une réponse 200, que le format déclaré ne lit pas | réglages |
| `mutation update_dashboard` | réglage d'affichage, objets et modèles propres à l'interface de monday.com, hors du périmètre | réglages |
| `mutation update_department` | refus par personne ou par élément (ou tâche de fond) rendus dans une réponse 200, ou administration du compte | réglages |
| `mutation update_dependency_column` | issue rendue dans un texte JSON libre ou un champ success d'une réponse 200, que le format déclaré ne lit pas | réglages |
| `mutation update_directory_resources_attributes` | refus par personne ou par élément (ou tâche de fond) rendus dans une réponse 200, ou administration du compte | réglages |
| `mutation update_doc_name` | issue rendue dans un texte JSON libre ou un champ success d'une réponse 200, que le format déclaré ne lit pas | réglages |
| `mutation update_dropdown_managed_column` | réglage d'affichage, objets et modèles propres à l'interface de monday.com, hors du périmètre | réglages |
| `mutation update_email_domain` | refus par personne ou par élément (ou tâche de fond) rendus dans une réponse 200, ou administration du compte | réglages |
| `mutation update_favorite_position` | réglage d'affichage, objets et modèles propres à l'interface de monday.com, hors du périmètre | réglages |
| `mutation update_form` | formulaires désignés par le jeton de leur lien public (formToken), et mot de passe de formulaire | réglages |
| `mutation update_form_question` | formulaires désignés par le jeton de leur lien public (formToken), et mot de passe de formulaire | réglages |
| `mutation update_form_settings` | formulaires désignés par le jeton de leur lien public (formToken), et mot de passe de formulaire | réglages |
| `mutation update_multiple_users` | refus par personne ou par élément (ou tâche de fond) rendus dans une réponse 200, ou administration du compte | réglages |
| `mutation update_mute_board_settings` | réglage d'affichage, objets et modèles propres à l'interface de monday.com, hors du périmètre | réglages |
| `mutation update_notification_setting` | réglage d'affichage, objets et modèles propres à l'interface de monday.com, hors du périmètre | réglages |
| `mutation update_object` | réglage d'affichage, objets et modèles propres à l'interface de monday.com, hors du périmètre | réglages |
| `mutation update_object_schema` | réglage d'affichage, objets et modèles propres à l'interface de monday.com, hors du périmètre | réglages |
| `mutation update_object_schema_columns` | réglage d'affichage, objets et modèles propres à l'interface de monday.com, hors du périmètre | réglages |
| `mutation update_overview_hierarchy` | issue rendue dans un texte JSON libre ou un champ success d'une réponse 200, que le format déclaré ne lit pas | réglages |
| `mutation update_pto_entry` | refus par personne ou par élément (ou tâche de fond) rendus dans une réponse 200, ou administration du compte | réglages |
| `mutation update_status_managed_column` | réglage d'affichage, objets et modèles propres à l'interface de monday.com, hors du périmètre | réglages |
| `mutation update_teams_board_role` | refus par personne ou par élément (ou tâche de fond) rendus dans une réponse 200, ou administration du compte | réglages |
| `mutation update_time_off` | refus par personne ou par élément (ou tâche de fond) rendus dans une réponse 200, ou administration du compte | réglages |
| `mutation update_time_off_entry` | refus par personne ou par élément (ou tâche de fond) rendus dans une réponse 200, ou administration du compte | réglages |
| `mutation update_users_board_role` | refus par personne ou par élément (ou tâche de fond) rendus dans une réponse 200, ou administration du compte | réglages |
| `mutation update_users_role` | refus par personne ou par élément (ou tâche de fond) rendus dans une réponse 200, ou administration du compte | réglages |
| `mutation update_validation_rule` | réglage d'affichage, objets et modèles propres à l'interface de monday.com, hors du périmètre | réglages |
| `mutation update_view` | réglage d'affichage, objets et modèles propres à l'interface de monday.com, hors du périmètre | réglages |
| `mutation update_view_table` | réglage d'affichage, objets et modèles propres à l'interface de monday.com, hors du périmètre | réglages |
| `mutation update_work_schedule` | refus par personne ou par élément (ou tâche de fond) rendus dans une réponse 200, ou administration du compte | réglages |
| `mutation use_template` | issue rendue dans un texte JSON libre ou un champ success d'une réponse 200, que le format déclaré ne lit pas | réglages |
| `query account_availability_defaults` | administration du compte, hors du périmètre | réglages |
| `query account_connections` | connexions d'intégration à d'autres services : administration du compte | réglages |
| `query account_trigger_statistics` | moteur d'automatisation : suivi interne, hors du périmètre | réglages |
| `query account_triggers_statistics_by_entity_id` | moteur d'automatisation : suivi interne, hors du périmètre | réglages |
| `query aggregate` | données lues par des champs à arguments, ou calcul propre à l'interface, que le document généré ne sélectionne pas | réglages |
| `query aggregate_history` | données lues par des champs à arguments, ou calcul propre à l'interface, que le document généré ne sélectionne pas | réglages |
| `query all_widgets_schema` | réglage d'affichage, objets et modèles propres à l'interface de monday.com, hors du périmètre | réglages |
| `query allowed_sequences_to_enroll` | campagnes par courriel de monday.com, hors du périmètre | réglages |
| `query analytics_events` | campagnes par courriel de monday.com, hors du périmètre | réglages |
| `query app` | applications du marché et du cadre de développement, hors du périmètre | réglages |
| `query app_installs` | applications du marché et du cadre de développement, hors du périmètre | réglages |
| `query app_subscription` | applications du marché et du cadre de développement, hors du périmètre | réglages |
| `query app_subscription_operations` | applications du marché et du cadre de développement, hors du périmètre | réglages |
| `query app_subscriptions` | applications du marché et du cadre de développement, hors du périmètre | réglages |
| `query apps_monetization_info` | applications du marché et du cadre de développement, hors du périmètre | réglages |
| `query apps_monetization_status` | applications du marché et du cadre de développement, hors du périmètre | réglages |
| `query article_blocks` | réglage d'affichage, objets et modèles propres à l'interface de monday.com, hors du périmètre | réglages |
| `query articles` | réglage d'affichage, objets et modèles propres à l'interface de monday.com, hors du périmètre | réglages |
| `query ask_developer_docs` | outil de l'API, sans donnée du compte | réglages |
| `query audit_event_catalogue` | administration du compte, hors du périmètre | réglages |
| `query audit_logs` | administration du compte, hors du périmètre | réglages |
| `query block_events` | moteur d'automatisation : suivi interne, hors du périmètre | réglages |
| `query board_candidates` | données lues par des champs à arguments, ou calcul propre à l'interface, que le document généré ne sélectionne pas | réglages |
| `query board_dependencies` | données lues par des champs à arguments, ou calcul propre à l'interface, que le document généré ne sélectionne pas | réglages |
| `query brand_kit` | campagnes par courriel de monday.com, hors du périmètre | réglages |
| `query campaign` | campagnes par courriel de monday.com, hors du périmètre | réglages |
| `query campaigns` | campagnes par courriel de monday.com, hors du périmètre | réglages |
| `query complexity` | outil de l'API, sans donnée du compte | réglages |
| `query connection` | connexions d'intégration à d'autres services : administration du compte | réglages |
| `query connection_board_ids` | connexions d'intégration à d'autres services : administration du compte | réglages |
| `query connections` | connexions d'intégration à d'autres services : administration du compte | réglages |
| `query dependency_column_config` | données lues par des champs à arguments, ou calcul propre à l'interface, que le document généré ne sélectionne pas | réglages |
| `query doc_version_diff` | données lues par des champs à arguments, ou calcul propre à l'interface, que le document généré ne sélectionne pas | réglages |
| `query empty` | outil de l'API, sans donnée du compte | réglages |
| `query export_events` | exports et tâches de fond, utiles par une adresse de téléchargement ou sans la tâche elle-même | réglages |
| `query export_graph` | exports et tâches de fond, utiles par une adresse de téléchargement ou sans la tâche elle-même | réglages |
| `query export_job_status` | exports et tâches de fond, utiles par une adresse de téléchargement ou sans la tâche elle-même | réglages |
| `query export_markdown_from_doc` | refus rendus dans success et error d'une réponse 200, que le format déclaré ne lit pas | réglages |
| `query favorites` | réglage d'affichage, objets et modèles propres à l'interface de monday.com, hors du périmètre | réglages |
| `query fetch_job_status` | exports et tâches de fond, utiles par une adresse de téléchargement ou sans la tâche elle-même | réglages |
| `query form` | formulaires désignés par le jeton de leur lien public (formToken), et mot de passe de formulaire | réglages |
| `query get_app_lifecycle_subscriptions` | applications du marché et du cadre de développement, hors du périmètre | réglages |
| `query get_directory_resources` | administration du compte, hors du périmètre | réglages |
| `query get_object_schemas` | réglage d'affichage, objets et modèles propres à l'interface de monday.com, hors du périmètre | réglages |
| `query get_view_schema_by_type` | réglage d'affichage, objets et modèles propres à l'interface de monday.com, hors du périmètre | réglages |
| `query insight` | campagnes par courriel de monday.com, hors du périmètre | réglages |
| `query insights` | campagnes par courriel de monday.com, hors du périmètre | réglages |
| `query item_dependency` | données lues par des champs à arguments, ou calcul propre à l'interface, que le document généré ne sélectionne pas | réglages |
| `query items_history` | données lues par des champs à arguments, ou calcul propre à l'interface, que le document généré ne sélectionne pas | réglages |
| `query items_page_by_column_values` | écrites à la main (item_search, item_next_page_list) : le document généré ne sélectionne que les identifiants des valeurs de colonnes | réglages |
| `query job_status` | exports et tâches de fond, utiles par une adresse de téléchargement ou sans la tâche elle-même | réglages |
| `query knowledge_base_search` | assistants d'intelligence artificielle de monday.com, facturés, hors du périmètre | réglages |
| `query managed_column` | réglage d'affichage, objets et modèles propres à l'interface de monday.com, hors du périmètre | réglages |
| `query marketplace_app_discounts` | applications du marché et du cadre de développement, hors du périmètre | réglages |
| `query me` | écrite à la main (user_whoami) : seuls l'identifiant et le nom sont demandés | réglages |
| `query mute_board_settings` | réglage d'affichage, objets et modèles propres à l'interface de monday.com, hors du périmètre | réglages |
| `query next_items_page` | écrites à la main (item_search, item_next_page_list) : le document généré ne sélectionne que les identifiants des valeurs de colonnes | réglages |
| `query notetaker` | assistants d'intelligence artificielle de monday.com, facturés, hors du périmètre | réglages |
| `query notifications_settings` | réglage d'affichage, objets et modèles propres à l'interface de monday.com, hors du périmètre | réglages |
| `query object_relations` | réglage d'affichage, objets et modèles propres à l'interface de monday.com, hors du périmètre | réglages |
| `query object_types_unique_keys` | réglage d'affichage, objets et modèles propres à l'interface de monday.com, hors du périmètre | réglages |
| `query objects` | réglage d'affichage, objets et modèles propres à l'interface de monday.com, hors du périmètre | réglages |
| `query platform_api` | outil de l'API, sans donnée du compte | réglages |
| `query resources_availability` | administration du compte, hors du périmètre | réglages |
| `query search` | données lues par des champs à arguments, ou calcul propre à l'interface, que le document généré ne sélectionne pas | réglages |
| `query segment` | campagnes par courriel de monday.com, hors du périmètre | réglages |
| `query segments` | campagnes par courriel de monday.com, hors du périmètre | réglages |
| `query service_user_tokens` | rend un jeton d'accès de compte de service, ou administre ces jetons | réglages |
| `query service_users` | rend un jeton d'accès de compte de service, ou administre ces jetons | réglages |
| `query settings` | campagnes par courriel de monday.com, hors du périmètre | réglages |
| `query sprints` | données lues par des champs à arguments, ou calcul propre à l'interface, que le document généré ne sélectionne pas | réglages |
| `query template_installation_status` | exports et tâches de fond, utiles par une adresse de téléchargement ou sans la tâche elle-même | réglages |
| `query timeline` | données lues par des champs à arguments, ou calcul propre à l'interface, que le document généré ne sélectionne pas | réglages |
| `query tool_events` | moteur d'automatisation : suivi interne, hors du périmètre | réglages |
| `query trigger_event` | moteur d'automatisation : suivi interne, hors du périmètre | réglages |
| `query trigger_events` | moteur d'automatisation : suivi interne, hors du périmètre | réglages |
| `query usage` | campagnes par courriel de monday.com, hors du périmètre | réglages |
| `query user_configs` | administration du compte, hors du périmètre | réglages |
| `query user_connections` | connexions d'intégration à d'autres services : administration du compte | réglages |
| `query validations` | réglage d'affichage, objets et modèles propres à l'interface de monday.com, hors du périmètre | réglages |
| `query version` | outil de l'API, sans donnée du compte | réglages |
| `query versions` | outil de l'API, sans donnée du compte | réglages |
| `query would_create_mls_rollup_cycle` | données lues par des champs à arguments, ou calcul propre à l'interface, que le document généré ne sélectionne pas | réglages |

## Écarts depuis la génération précédente

Première génération (version `0.1.0`, spécification `2026-10`).

## Points à relire

- [x] `auth` : moyens bearer, oauth2_code : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai user_whoami ; « qui suis-je » user_whoami
- [x] `graphql` : champs jamais sélectionnés ([graphql] omit_fields) : Asset.public_url, Asset.uploaded_by, Asset.url_thumbnail, AutomationsPage.legacy_automations, Board.activity_logs, Board.communication, Board.creator, Board.inferred_metadata, Board.items_page, Board.manual_metadata, Board.owners, Board.subscribers, Board.team_owners, Board.team_subscribers, Board.updates, Board.updates_page, Board.views, BoardAutomation.notice_message, BoardAutomation.workflow_blocks, BoardAutomation.workflow_host_data, BoardAutomation.workflow_variables, Department.members, Department.owners, Document.created_by, DocumentBlock.created_by, DocumentBlockV2.created_by, Folder.children, Folder.sub_folders, Item.assets, Item.creator, Item.description, Item.email, Item.linked_items, Item.subscribers, Item.updates, Item.updates_page, NotificationV2.board, NotificationV2.creators, NotificationV2.item, NotificationV2.update, Reply.assets, Reply.creator, Reply.likes, Reply.pinned_to_top, Reply.viewers, TimelineItem.board, TimelineItem.item, TimelineItem.user, Update.assets, Update.creator, Update.item, Update.likes, Update.pinned_to_top, Update.viewers, User.account, User.account_products, User.activity_logs, User.bb_visitor_id, User.birthday, User.custom_field_metas, User.custom_field_values, User.serial_number, User.user_config, Workspace.owners_subscribers, Workspace.settings, Workspace.team_owners_subscribers, Workspace.teams_subscribers, Workspace.users_subscribers ; documents GraphQL générés (champs scalaires et identifiants des objets liés, profondeur 2) : sélection à relire, champs à arguments obligatoires omis ; unions GraphQL non développées (fragments à écrire à la main) : DocumentBlockV2.content, ManagedColumn.settings, TimelineItem.metadata
- [x] `i18n` : clés lyxal_i18n connect.monday.name, connect.monday.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : column_create.defaults : longueur admise 100000 (réglages [inputs.text_lengths]) ; column_metadata_update.value : longueur admise 100000 (réglages [inputs.text_lengths]) ; column_update.settings : longueur admise 100000 (réglages [inputs.text_lengths]) ; doc_block_bulk_create.blocks_input[].layout_block.column_style[] : objet de plus de 4 niveaux, taille sérialisée bornée ; doc_block_bulk_create.blocks_input[].list_block.delta_format[] : objet de plus de 4 niveaux, taille sérialisée bornée ; doc_block_bulk_create.blocks_input[].table_block.column_style[] : objet de plus de 4 niveaux, taille sérialisée bornée ; doc_block_bulk_create.blocks_input[].text_block.delta_format[] : objet de plus de 4 niveaux, taille sérialisée bornée ; doc_block_create.content : longueur admise 100000 (réglages [inputs.text_lengths]) ; doc_block_update.content : longueur admise 100000 (réglages [inputs.text_lengths]) ; item_create.column_values : longueur admise 100000 (réglages [inputs.text_lengths]) ; item_simple_value_update.value : longueur admise 100000 (réglages [inputs.text_lengths]) ; item_value_update.value : longueur admise 100000 (réglages [inputs.text_lengths]) ; item_values_update.column_values : longueur admise 100000 (réglages [inputs.text_lengths]) ; scalaires GraphQL sans règle connue (taille sérialisée bornée) : File ; scalaires propres au schéma typés par [graphql.scalars] : CompareValue (string), Date (string), ISO8601DateTime (string), JSON (string) ; subitem_create.column_values : longueur admise 100000 (réglages [inputs.text_lengths]) ; timeline_item_create.content : longueur admise 100000 (réglages [inputs.text_lengths]) ; update_create.body : longueur admise 100000 (réglages [inputs.text_lengths]) ; update_edit.body : longueur admise 100000 (réglages [inputs.text_lengths])
- [x] `license` : licence de la spécification : aucune licence déclarée : non recopié, adresse et empreinte notées
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 10} (documentation du service) et limites des réponses (4 Mio)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : board_delete, board_team_remove, board_user_remove, column_delete, custom_activity_delete, doc_block_delete, folder_delete, group_delete, item_delete, item_update_clear, team_delete, timeline_item_delete, update_delete, webhook_delete, workspace_delete, workspace_team_remove, workspace_user_remove
