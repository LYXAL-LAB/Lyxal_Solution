# Couverture du connecteur `asana`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Asana, version `1.0` (OpenAPI 3.0.0)
* Empreinte de la spécification : `sha256:f0ad9f36e3855d8073fed2ddd3d7b9a9108804805176a388cb49f58f226bc5c9`
* Source : https://raw.githubusercontent.com/Asana/openapi/master/defs/asana_oas.yaml (description OpenAPI 3.0 « Asana » 1.0, lue le 2026-12-24 ; recopiée compressée, jetons de page d'exemple remplacés)
* Licence de la spécification : Apache License 2.0 (info.license de la description), recopiée avec le texte de la licence dans crates/lyxal_connect/specs/asana/LICENSE
* Version du connecteur : `0.1.0`
* Opérations : 301 générées, 10 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `administration` | `audit_log_event_list` | `GET /workspaces/{workspace_gid}/audit_log_events` | read | cursor_param | http_status |
| `attachments` | `attachment_delete` | `DELETE /attachments/{attachment_gid}` | write | — | http_status |
| `attachments` | `attachment_get` | `GET /attachments/{attachment_gid}` | read | — | http_status |
| `attachments` | `attachment_list` | `GET /attachments` | read | cursor_param | http_status |
| `automation` | `agent_get` | `GET /agents/{agent_gid}` | read | — | http_status |
| `automation` | `job_get` | `GET /jobs/{job_gid}` | read | — | http_status |
| `automation` | `rule_trigger_run` | `POST /rule_triggers/{rule_trigger_gid}/run` | write | — | http_status |
| `automation` | `workspace_agent_list` | `GET /workspaces/{workspace_gid}/agents` | read | cursor_param | http_status |
| `automation` | `workspace_ai_studio_run_list` | `GET /workspaces/{workspace_gid}/ai_studio/runs` | read | cursor_param | http_status |
| `automation` | `workspace_ai_studio_seat_list` | `GET /workspaces/{workspace_gid}/ai_studio/seats` | read | cursor_param | http_status |
| `command` | `command_coding_agent_list` | `GET /command/coding_agents` | read | cursor_param | http_status |
| `command` | `command_coding_agent_session_create` | `POST /command/coding_agent_sessions` | write | — | http_status |
| `command` | `command_coding_agent_session_get` | `GET /command/coding_agent_sessions/{session_gid}` | read | — | http_status |
| `command` | `command_label_create` | `POST /command/labels` | write | — | http_status |
| `command` | `command_label_delete` | `DELETE /command/labels/{label_gid}` | write | — | http_status |
| `command` | `command_membership_create` | `POST /command/memberships` | write | — | http_status |
| `command` | `command_membership_delete` | `DELETE /command/memberships/{membership_gid}` | write | — | http_status |
| `command` | `command_membership_get` | `GET /command/memberships/{membership_gid}` | read | — | http_status |
| `command` | `command_membership_list` | `GET /command/memberships` | read | cursor_param | http_status |
| `command` | `command_membership_update` | `PUT /command/memberships/{membership_gid}` | write | — | http_status |
| `command` | `command_release_create` | `POST /command/releases` | write | — | http_status |
| `command` | `command_release_delete` | `DELETE /command/releases/{release_gid}` | write | — | http_status |
| `command` | `command_release_dependency_add` | `POST /command/releases/{release_gid}/dependencies/add` | write | — | http_status |
| `command` | `command_release_dependency_remove` | `POST /command/releases/{release_gid}/dependencies/remove` | write | — | http_status |
| `command` | `command_release_dependent_add` | `POST /command/releases/{release_gid}/dependents/add` | write | — | http_status |
| `command` | `command_release_dependent_remove` | `POST /command/releases/{release_gid}/dependents/remove` | write | — | http_status |
| `command` | `command_release_get` | `GET /command/releases/{release_gid}` | read | — | http_status |
| `command` | `command_release_list` | `GET /command/releases` | read | cursor_param | http_status |
| `command` | `command_release_teamspace_add` | `POST /command/releases/{release_gid}/teamspaces/add` | write | — | http_status |
| `command` | `command_release_teamspace_remove` | `POST /command/releases/{release_gid}/teamspaces/remove` | write | — | http_status |
| `command` | `command_release_ticket_add` | `POST /command/releases/{release_gid}/tickets/add` | write | — | http_status |
| `command` | `command_release_ticket_list` | `GET /command/releases/{release_gid}/tickets` | read | cursor_param | http_status |
| `command` | `command_release_ticket_remove` | `POST /command/releases/{release_gid}/tickets/remove` | write | — | http_status |
| `command` | `command_release_update` | `PUT /command/releases/{release_gid}` | write | — | http_status |
| `command` | `command_teamspace_create` | `POST /command/teamspaces` | write | — | http_status |
| `command` | `command_teamspace_delete` | `DELETE /command/teamspaces/{teamspace_gid}` | write | — | http_status |
| `command` | `command_teamspace_get` | `GET /command/teamspaces/{teamspace_gid}` | read | — | http_status |
| `command` | `command_teamspace_list` | `GET /command/teamspaces` | read | cursor_param | http_status |
| `command` | `command_teamspace_ticket_list` | `GET /command/teamspaces/{teamspace_gid}/tickets` | read | cursor_param | http_status |
| `command` | `command_teamspace_update` | `PUT /command/teamspaces/{teamspace_gid}` | write | — | http_status |
| `command` | `command_ticket_create` | `POST /command/tickets` | write | — | http_status |
| `command` | `command_ticket_delete` | `DELETE /command/tickets/{ticket_gid}` | write | — | http_status |
| `command` | `command_ticket_get` | `GET /command/tickets/{ticket_gid}` | read | — | http_status |
| `command` | `command_ticket_label_add` | `POST /command/tickets/{ticket_gid}/labels/add` | write | — | http_status |
| `command` | `command_ticket_label_remove` | `POST /command/tickets/{ticket_gid}/labels/remove` | write | — | http_status |
| `command` | `command_ticket_todo_create` | `POST /command/tickets/{ticket_gid}/todos` | write | — | http_status |
| `command` | `command_ticket_update` | `PUT /command/tickets/{ticket_gid}` | write | — | http_status |
| `command` | `command_todo_delete` | `DELETE /command/todos/{todo_gid}` | write | — | http_status |
| `command` | `command_todo_get` | `GET /command/todos/{todo_gid}` | read | — | http_status |
| `command` | `command_todo_update` | `PUT /command/todos/{todo_gid}` | write | — | http_status |
| `custom_fields` | `custom_field_create` | `POST /custom_fields` | write | — | http_status |
| `custom_fields` | `custom_field_delete` | `DELETE /custom_fields/{custom_field_gid}` | write | — | http_status |
| `custom_fields` | `custom_field_enum_option_create` | `POST /custom_fields/{custom_field_gid}/enum_options` | write | — | http_status |
| `custom_fields` | `custom_field_enum_option_move` | `POST /custom_fields/{custom_field_gid}/enum_options/insert` | write | — | http_status |
| `custom_fields` | `custom_field_enum_option_update` | `PUT /enum_options/{enum_option_gid}` | write | — | http_status |
| `custom_fields` | `custom_field_get` | `GET /custom_fields/{custom_field_gid}` | read | — | http_status |
| `custom_fields` | `custom_field_update` | `PUT /custom_fields/{custom_field_gid}` | write | — | http_status |
| `custom_fields` | `custom_type_get` | `GET /custom_types/{custom_type_gid}` | read | — | http_status |
| `custom_fields` | `custom_type_list` | `GET /custom_types` | read | cursor_param | http_status |
| `custom_fields` | `goal_custom_field_setting_list` | `GET /goals/{goal_gid}/custom_field_settings` | read | cursor_param | http_status |
| `custom_fields` | `portfolio_custom_field_setting_list` | `GET /portfolios/{portfolio_gid}/custom_field_settings` | read | cursor_param | http_status |
| `custom_fields` | `project_custom_field_setting_list` | `GET /projects/{project_gid}/custom_field_settings` | read | cursor_param | http_status |
| `custom_fields` | `team_custom_field_setting_list` | `GET /teams/{team_gid}/custom_field_settings` | read | — | http_status |
| `custom_fields` | `workspace_custom_field_list` | `GET /workspaces/{workspace_gid}/custom_fields` | read | cursor_param | http_status |
| `goals` | `goal_create` | `POST /goals` | write | — | http_status |
| `goals` | `goal_custom_field_setting_add` | `POST /goals/{goal_gid}/addCustomFieldSetting` | write | — | http_status |
| `goals` | `goal_custom_field_setting_remove` | `POST /goals/{goal_gid}/removeCustomFieldSetting` | write | — | http_status |
| `goals` | `goal_delete` | `DELETE /goals/{goal_gid}` | write | — | http_status |
| `goals` | `goal_follower_add` | `POST /goals/{goal_gid}/addFollowers` | write | — | http_status |
| `goals` | `goal_follower_remove` | `POST /goals/{goal_gid}/removeFollowers` | write | — | http_status |
| `goals` | `goal_get` | `GET /goals/{goal_gid}` | read | — | http_status |
| `goals` | `goal_list` | `GET /goals` | read | cursor_param | http_status |
| `goals` | `goal_metric_set` | `POST /goals/{goal_gid}/setMetric` | write | — | http_status |
| `goals` | `goal_metric_value_update` | `POST /goals/{goal_gid}/setMetricCurrentValue` | write | — | http_status |
| `goals` | `goal_parent_goal_list` | `GET /goals/{goal_gid}/parentGoals` | read | — | http_status |
| `goals` | `goal_relationship_get` | `GET /goal_relationships/{goal_relationship_gid}` | read | — | http_status |
| `goals` | `goal_relationship_list` | `GET /goal_relationships` | read | cursor_param | http_status |
| `goals` | `goal_relationship_update` | `PUT /goal_relationships/{goal_relationship_gid}` | write | — | http_status |
| `goals` | `goal_supporting_relationship_add` | `POST /goals/{goal_gid}/addSupportingRelationship` | write | — | http_status |
| `goals` | `goal_supporting_relationship_remove` | `POST /goals/{goal_gid}/removeSupportingRelationship` | write | — | http_status |
| `goals` | `goal_update` | `PUT /goals/{goal_gid}` | write | — | http_status |
| `goals` | `time_period_get` | `GET /time_periods/{time_period_gid}` | read | — | http_status |
| `goals` | `time_period_list` | `GET /time_periods` | read | cursor_param | http_status |
| `memberships` | `access_request_approve` | `POST /access_requests/{access_request_gid}/approve` | write | — | http_status |
| `memberships` | `access_request_create` | `POST /access_requests` | write | — | http_status |
| `memberships` | `access_request_list` | `GET /access_requests` | read | — | http_status |
| `memberships` | `access_request_reject` | `POST /access_requests/{access_request_gid}/reject` | write | — | http_status |
| `memberships` | `membership_create` | `POST /memberships` | write | — | http_status |
| `memberships` | `membership_delete` | `DELETE /memberships/{membership_gid}` | write | — | http_status |
| `memberships` | `membership_get` | `GET /memberships/{membership_gid}` | read | — | http_status |
| `memberships` | `membership_list` | `GET /memberships` | read | cursor_param | http_status |
| `memberships` | `membership_update` | `PUT /memberships/{membership_gid}` | write | — | http_status |
| `notifications` | `user_notification_list` | `GET /users/{user_gid}/notifications` | read | cursor_param | http_status |
| `notifications` | `user_notification_mark_read` | `POST /users/{user_gid}/notifications/markRead` | write | — | http_status |
| `notifications` | `user_notification_mark_unread` | `POST /users/{user_gid}/notifications/markUnread` | write | — | http_status |
| `portfolios` | `portfolio_create` | `POST /portfolios` | write | — | http_status |
| `portfolios` | `portfolio_custom_field_setting_add` | `POST /portfolios/{portfolio_gid}/addCustomFieldSetting` | write | — | http_status |
| `portfolios` | `portfolio_custom_field_setting_remove` | `POST /portfolios/{portfolio_gid}/removeCustomFieldSetting` | write | — | http_status |
| `portfolios` | `portfolio_delete` | `DELETE /portfolios/{portfolio_gid}` | write | — | http_status |
| `portfolios` | `portfolio_duplicate` | `POST /portfolios/{portfolio_gid}/duplicate` | write | — | http_status |
| `portfolios` | `portfolio_get` | `GET /portfolios/{portfolio_gid}` | read | — | http_status |
| `portfolios` | `portfolio_item_add` | `POST /portfolios/{portfolio_gid}/addItem` | write | — | http_status |
| `portfolios` | `portfolio_item_list` | `GET /portfolios/{portfolio_gid}/items` | read | cursor_param | http_status |
| `portfolios` | `portfolio_item_remove` | `POST /portfolios/{portfolio_gid}/removeItem` | write | — | http_status |
| `portfolios` | `portfolio_list` | `GET /portfolios` | read | cursor_param | http_status |
| `portfolios` | `portfolio_member_add` | `POST /portfolios/{portfolio_gid}/addMembers` | write | — | http_status |
| `portfolios` | `portfolio_member_list` | `GET /portfolios/{portfolio_gid}/portfolio_memberships` | read | cursor_param | http_status |
| `portfolios` | `portfolio_member_remove` | `POST /portfolios/{portfolio_gid}/removeMembers` | write | — | http_status |
| `portfolios` | `portfolio_membership_get` | `GET /portfolio_memberships/{portfolio_membership_gid}` | read | — | http_status |
| `portfolios` | `portfolio_membership_list` | `GET /portfolio_memberships` | read | cursor_param | http_status |
| `portfolios` | `portfolio_project_setting_list` | `GET /portfolios/{portfolio_gid}/project_portfolio_settings` | read | cursor_param | http_status |
| `portfolios` | `portfolio_update` | `PUT /portfolios/{portfolio_gid}` | write | — | http_status |
| `portfolios` | `project_portfolio_setting_get` | `GET /project_portfolio_settings/{project_portfolio_setting_gid}` | read | — | http_status |
| `portfolios` | `project_portfolio_setting_list` | `GET /projects/{project_gid}/project_portfolio_settings` | read | cursor_param | http_status |
| `portfolios` | `project_portfolio_setting_update` | `PUT /project_portfolio_settings/{project_portfolio_setting_gid}` | write | — | http_status |
| `projects` | `project_brief_create` | `POST /projects/{project_gid}/project_briefs` | write | — | http_status |
| `projects` | `project_brief_delete` | `DELETE /project_briefs/{project_brief_gid}` | write | — | http_status |
| `projects` | `project_brief_get` | `GET /project_briefs/{project_brief_gid}` | read | — | http_status |
| `projects` | `project_brief_update` | `PUT /project_briefs/{project_brief_gid}` | write | — | http_status |
| `projects` | `project_create` | `POST /projects` | write | — | http_status |
| `projects` | `project_custom_field_setting_add` | `POST /projects/{project_gid}/addCustomFieldSetting` | write | — | http_status |
| `projects` | `project_custom_field_setting_remove` | `POST /projects/{project_gid}/removeCustomFieldSetting` | write | — | http_status |
| `projects` | `project_delete` | `DELETE /projects/{project_gid}` | write | — | http_status |
| `projects` | `project_duplicate` | `POST /projects/{project_gid}/duplicate` | write | — | http_status |
| `projects` | `project_follower_add` | `POST /projects/{project_gid}/addFollowers` | write | — | http_status |
| `projects` | `project_follower_remove` | `POST /projects/{project_gid}/removeFollowers` | write | — | http_status |
| `projects` | `project_get` | `GET /projects/{project_gid}` | read | — | http_status |
| `projects` | `project_list` | `GET /projects` | read | cursor_param | http_status |
| `projects` | `project_member_add` | `POST /projects/{project_gid}/addMembers` | write | — | http_status |
| `projects` | `project_member_list` | `GET /projects/{project_gid}/project_memberships` | read | cursor_param | http_status |
| `projects` | `project_member_remove` | `POST /projects/{project_gid}/removeMembers` | write | — | http_status |
| `projects` | `project_membership_get` | `GET /project_memberships/{project_membership_gid}` | read | — | http_status |
| `projects` | `project_rollup` | `POST /projects/{project_gid}/rollup` | write | — | http_status |
| `projects` | `project_status_create` | `POST /projects/{project_gid}/project_statuses` | write | — | http_status |
| `projects` | `project_status_delete` | `DELETE /project_statuses/{project_status_gid}` | write | — | http_status |
| `projects` | `project_status_get` | `GET /project_statuses/{project_status_gid}` | read | — | http_status |
| `projects` | `project_status_list` | `GET /projects/{project_gid}/project_statuses` | read | cursor_param | http_status |
| `projects` | `project_task_count_get` | `GET /projects/{project_gid}/task_counts` | read | — | http_status |
| `projects` | `project_template_create` | `POST /projects/{project_gid}/saveAsTemplate` | write | — | http_status |
| `projects` | `project_update` | `PUT /projects/{project_gid}` | write | — | http_status |
| `projects` | `status_update_create` | `POST /status_updates` | write | — | http_status |
| `projects` | `status_update_delete` | `DELETE /status_updates/{status_update_gid}` | write | — | http_status |
| `projects` | `status_update_get` | `GET /status_updates/{status_update_gid}` | read | — | http_status |
| `projects` | `status_update_list` | `GET /status_updates` | read | cursor_param | http_status |
| `projects` | `task_project_list` | `GET /tasks/{task_gid}/projects` | read | cursor_param | http_status |
| `projects` | `team_project_create` | `POST /teams/{team_gid}/projects` | write | — | http_status |
| `projects` | `team_project_list` | `GET /teams/{team_gid}/projects` | read | cursor_param | http_status |
| `projects` | `workspace_project_create` | `POST /workspaces/{workspace_gid}/projects` | write | — | http_status |
| `projects` | `workspace_project_list` | `GET /workspaces/{workspace_gid}/projects` | read | cursor_param | http_status |
| `projects` | `workspace_project_search` | `GET /workspaces/{workspace_gid}/projects/search` | read | — | http_status |
| `resources` | `allocation_create` | `POST /allocations` | write | — | http_status |
| `resources` | `allocation_delete` | `DELETE /allocations/{allocation_gid}` | write | — | http_status |
| `resources` | `allocation_get` | `GET /allocations/{allocation_gid}` | read | — | http_status |
| `resources` | `allocation_list` | `GET /allocations` | read | cursor_param | http_status |
| `resources` | `allocation_update` | `PUT /allocations/{allocation_gid}` | write | — | http_status |
| `resources` | `budget_create` | `POST /budgets` | write | — | http_status |
| `resources` | `budget_delete` | `DELETE /budgets/{budget_gid}` | write | — | http_status |
| `resources` | `budget_get` | `GET /budgets/{budget_gid}` | read | — | http_status |
| `resources` | `budget_list` | `GET /budgets` | read | — | http_status |
| `resources` | `budget_update` | `PUT /budgets/{budget_gid}` | write | — | http_status |
| `resources` | `rate_create` | `POST /rates` | write | — | http_status |
| `resources` | `rate_delete` | `DELETE /rates/{rate_gid}` | write | — | http_status |
| `resources` | `rate_get` | `GET /rates/{rate_gid}` | read | — | http_status |
| `resources` | `rate_list` | `GET /rates` | read | cursor_param | http_status |
| `resources` | `rate_update` | `PUT /rates/{rate_gid}` | write | — | http_status |
| `sections` | `project_section_create` | `POST /projects/{project_gid}/sections` | write | — | http_status |
| `sections` | `project_section_list` | `GET /projects/{project_gid}/sections` | read | cursor_param | http_status |
| `sections` | `project_section_move` | `POST /projects/{project_gid}/sections/insert` | write | — | http_status |
| `sections` | `section_delete` | `DELETE /sections/{section_gid}` | write | — | http_status |
| `sections` | `section_get` | `GET /sections/{section_gid}` | read | — | http_status |
| `sections` | `section_task_add` | `POST /sections/{section_gid}/addTask` | write | — | http_status |
| `sections` | `section_update` | `PUT /sections/{section_gid}` | write | — | http_status |
| `stories` | `goal_story_create` | `POST /goals/{goal_gid}/stories` | write | — | http_status |
| `stories` | `goal_story_list` | `GET /goals/{goal_gid}/stories` | read | cursor_param | http_status |
| `stories` | `reaction_list` | `GET /reactions` | read | cursor_param | http_status |
| `stories` | `record_story_create` | `POST /records/{record_gid}/stories` | write | — | http_status |
| `stories` | `record_story_list` | `GET /records/{record_gid}/stories` | read | cursor_param | http_status |
| `stories` | `story_delete` | `DELETE /stories/{story_gid}` | write | — | http_status |
| `stories` | `story_get` | `GET /stories/{story_gid}` | read | — | http_status |
| `stories` | `story_update` | `PUT /stories/{story_gid}` | write | — | http_status |
| `stories` | `task_story_create` | `POST /tasks/{task_gid}/stories` | write | — | http_status |
| `stories` | `task_story_list` | `GET /tasks/{task_gid}/stories` | read | cursor_param | http_status |
| `tables` | `record_create` | `POST /records` | write | — | http_status |
| `tables` | `record_delete` | `DELETE /records/{record_gid}` | write | — | http_status |
| `tables` | `record_get` | `GET /records/{record_gid}` | read | — | http_status |
| `tables` | `record_update` | `PUT /records/{record_gid}` | write | — | http_status |
| `tables` | `table_create` | `POST /tables` | write | — | http_status |
| `tables` | `table_custom_field_setting_add` | `POST /tables/{table_gid}/addCustomFieldSetting` | write | — | http_status |
| `tables` | `table_custom_field_setting_list` | `GET /tables/{table_gid}/custom_field_settings` | read | cursor_param | http_status |
| `tables` | `table_custom_field_setting_remove` | `POST /tables/{table_gid}/removeCustomFieldSetting` | write | — | http_status |
| `tables` | `table_delete` | `DELETE /tables/{table_gid}` | write | — | http_status |
| `tables` | `table_get` | `GET /tables/{table_gid}` | read | — | http_status |
| `tables` | `table_record_list` | `GET /tables/{table_gid}/records` | read | cursor_param | http_status |
| `tables` | `table_update` | `PUT /tables/{table_gid}` | write | — | http_status |
| `tables` | `workspace_record_search` | `GET /workspaces/{workspace_gid}/records/search` | read | — | http_status |
| `tables` | `workspace_table_list` | `GET /workspaces/{workspace_gid}/tables` | read | cursor_param | http_status |
| `tags` | `tag_create` | `POST /tags` | write | — | http_status |
| `tags` | `tag_delete` | `DELETE /tags/{tag_gid}` | write | — | http_status |
| `tags` | `tag_get` | `GET /tags/{tag_gid}` | read | — | http_status |
| `tags` | `tag_list` | `GET /tags` | read | cursor_param | http_status |
| `tags` | `tag_update` | `PUT /tags/{tag_gid}` | write | — | http_status |
| `tags` | `task_tag_list` | `GET /tasks/{task_gid}/tags` | read | cursor_param | http_status |
| `tags` | `workspace_tag_create` | `POST /workspaces/{workspace_gid}/tags` | write | — | http_status |
| `tags` | `workspace_tag_list` | `GET /workspaces/{workspace_gid}/tags` | read | cursor_param | http_status |
| `tasks` | `project_task_list` | `GET /projects/{project_gid}/tasks` | read | cursor_param | http_status |
| `tasks` | `section_task_list` | `GET /sections/{section_gid}/tasks` | read | cursor_param | http_status |
| `tasks` | `tag_task_list` | `GET /tags/{tag_gid}/tasks` | read | cursor_param | http_status |
| `tasks` | `task_create` | `POST /tasks` | write | — | http_status |
| `tasks` | `task_custom_id_get` | `GET /workspaces/{workspace_gid}/tasks/custom_id/{custom_id}` | read | — | http_status |
| `tasks` | `task_delete` | `DELETE /tasks/{task_gid}` | write | — | http_status |
| `tasks` | `task_dependency_add` | `POST /tasks/{task_gid}/addDependencies` | write | — | http_status |
| `tasks` | `task_dependency_list` | `GET /tasks/{task_gid}/dependencies` | read | cursor_param | http_status |
| `tasks` | `task_dependency_remove` | `POST /tasks/{task_gid}/removeDependencies` | write | — | http_status |
| `tasks` | `task_dependent_add` | `POST /tasks/{task_gid}/addDependents` | write | — | http_status |
| `tasks` | `task_dependent_list` | `GET /tasks/{task_gid}/dependents` | read | cursor_param | http_status |
| `tasks` | `task_dependent_remove` | `POST /tasks/{task_gid}/removeDependents` | write | — | http_status |
| `tasks` | `task_duplicate` | `POST /tasks/{task_gid}/duplicate` | write | — | http_status |
| `tasks` | `task_follower_add` | `POST /tasks/{task_gid}/addFollowers` | write | — | http_status |
| `tasks` | `task_follower_remove` | `POST /tasks/{task_gid}/removeFollowers` | write | — | http_status |
| `tasks` | `task_get` | `GET /tasks/{task_gid}` | read | — | http_status |
| `tasks` | `task_list` | `GET /tasks` | read | cursor_param | http_status |
| `tasks` | `task_parent_set` | `POST /tasks/{task_gid}/setParent` | write | — | http_status |
| `tasks` | `task_project_add` | `POST /tasks/{task_gid}/addProject` | write | — | http_status |
| `tasks` | `task_project_remove` | `POST /tasks/{task_gid}/removeProject` | write | — | http_status |
| `tasks` | `task_rollup` | `POST /tasks/{task_gid}/rollup` | write | — | http_status |
| `tasks` | `task_subtask_create` | `POST /tasks/{task_gid}/subtasks` | write | — | http_status |
| `tasks` | `task_subtask_list` | `GET /tasks/{task_gid}/subtasks` | read | cursor_param | http_status |
| `tasks` | `task_tag_add` | `POST /tasks/{task_gid}/addTag` | write | — | http_status |
| `tasks` | `task_tag_remove` | `POST /tasks/{task_gid}/removeTag` | write | — | http_status |
| `tasks` | `task_update` | `PUT /tasks/{task_gid}` | write | — | http_status |
| `tasks` | `user_task_list_task_list` | `GET /user_task_lists/{user_task_list_gid}/tasks` | read | cursor_param | http_status |
| `tasks` | `workspace_task_search` | `GET /workspaces/{workspace_gid}/tasks/search` | read | — | http_status |
| `teams` | `team_create` | `POST /teams` | write | — | http_status |
| `teams` | `team_get` | `GET /teams/{team_gid}` | read | — | http_status |
| `teams` | `team_member_list` | `GET /teams/{team_gid}/team_memberships` | read | cursor_param | http_status |
| `teams` | `team_membership_get` | `GET /team_memberships/{team_membership_gid}` | read | — | http_status |
| `teams` | `team_membership_list` | `GET /team_memberships` | read | cursor_param | http_status |
| `teams` | `team_update` | `PUT /teams/{team_gid}` | write | — | http_status |
| `teams` | `team_user_add` | `POST /teams/{team_gid}/addUser` | write | — | http_status |
| `teams` | `team_user_remove` | `POST /teams/{team_gid}/removeUser` | write | — | http_status |
| `teams` | `user_team_list` | `GET /users/{user_gid}/teams` | read | cursor_param | http_status |
| `teams` | `user_team_membership_list` | `GET /users/{user_gid}/team_memberships` | read | cursor_param | http_status |
| `teams` | `workspace_team_list` | `GET /workspaces/{workspace_gid}/teams` | read | cursor_param | http_status |
| `templates` | `project_template_delete` | `DELETE /project_templates/{project_template_gid}` | write | — | http_status |
| `templates` | `project_template_get` | `GET /project_templates/{project_template_gid}` | read | — | http_status |
| `templates` | `project_template_instantiate` | `POST /project_templates/{project_template_gid}/instantiateProject` | write | — | http_status |
| `templates` | `project_template_list` | `GET /project_templates` | read | cursor_param | http_status |
| `templates` | `task_template_delete` | `DELETE /task_templates/{task_template_gid}` | write | — | http_status |
| `templates` | `task_template_get` | `GET /task_templates/{task_template_gid}` | read | — | http_status |
| `templates` | `task_template_instantiate` | `POST /task_templates/{task_template_gid}/instantiateTask` | write | — | http_status |
| `templates` | `task_template_list` | `GET /task_templates` | read | cursor_param | http_status |
| `templates` | `team_project_template_list` | `GET /teams/{team_gid}/project_templates` | read | cursor_param | http_status |
| `time_tracking` | `task_time_tracking_entry_create` | `POST /tasks/{task_gid}/time_tracking_entries` | write | — | http_status |
| `time_tracking` | `task_time_tracking_entry_list` | `GET /tasks/{task_gid}/time_tracking_entries` | read | cursor_param | http_status |
| `time_tracking` | `time_tracking_category_create` | `POST /time_tracking_categories` | write | — | http_status |
| `time_tracking` | `time_tracking_category_delete` | `DELETE /time_tracking_categories/{time_tracking_category_gid}` | write | — | http_status |
| `time_tracking` | `time_tracking_category_entry_list` | `GET /time_tracking_categories/{time_tracking_category_gid}/time_tracking_entries` | read | cursor_param | http_status |
| `time_tracking` | `time_tracking_category_get` | `GET /time_tracking_categories/{time_tracking_category_gid}` | read | — | http_status |
| `time_tracking` | `time_tracking_category_list` | `GET /time_tracking_categories` | read | cursor_param | http_status |
| `time_tracking` | `time_tracking_category_update` | `PUT /time_tracking_categories/{time_tracking_category_gid}` | write | — | http_status |
| `time_tracking` | `time_tracking_entry_delete` | `DELETE /time_tracking_entries/{time_tracking_entry_gid}` | write | — | http_status |
| `time_tracking` | `time_tracking_entry_get` | `GET /time_tracking_entries/{time_tracking_entry_gid}` | read | — | http_status |
| `time_tracking` | `time_tracking_entry_list` | `GET /time_tracking_entries` | read | cursor_param | http_status |
| `time_tracking` | `time_tracking_entry_update` | `PUT /time_tracking_entries/{time_tracking_entry_gid}` | write | — | http_status |
| `time_tracking` | `timesheet_approval_status_create` | `POST /timesheet_approval_statuses` | write | — | http_status |
| `time_tracking` | `timesheet_approval_status_get` | `GET /timesheet_approval_statuses/{timesheet_approval_status_gid}` | read | — | http_status |
| `time_tracking` | `timesheet_approval_status_list` | `GET /timesheet_approval_statuses` | read | cursor_param | http_status |
| `time_tracking` | `timesheet_approval_status_update` | `PUT /timesheet_approval_statuses/{timesheet_approval_status_gid}` | write | — | http_status |
| `users` | `ooo_entry_create` | `POST /ooo_entries` | write | — | http_status |
| `users` | `ooo_entry_delete` | `DELETE /ooo_entries/{ooo_entry_gid}` | write | — | http_status |
| `users` | `ooo_entry_get` | `GET /ooo_entries/{ooo_entry_gid}` | read | — | http_status |
| `users` | `ooo_entry_list` | `GET /ooo_entries` | read | cursor_param | http_status |
| `users` | `ooo_entry_update` | `PUT /ooo_entries/{ooo_entry_gid}` | write | — | http_status |
| `users` | `team_user_list` | `GET /teams/{team_gid}/users` | read | cursor_param | http_status |
| `users` | `user_favorite_list` | `GET /users/{user_gid}/favorites` | read | cursor_param | http_status |
| `users` | `user_get` | `GET /users/{user_gid}` | read | — | http_status |
| `users` | `user_list` | `GET /users` | read | cursor_param | http_status |
| `users` | `user_own_task_list_get` | `GET /users/{user_gid}/user_task_list` | read | — | http_status |
| `users` | `user_task_list_get` | `GET /user_task_lists/{user_task_list_gid}` | read | — | http_status |
| `users` | `user_update` | `PUT /users/{user_gid}` | write | — | http_status |
| `users` | `workspace_user_get` | `GET /workspaces/{workspace_gid}/users/{user_gid}` | read | — | http_status |
| `users` | `workspace_user_list` | `GET /workspaces/{workspace_gid}/users` | read | cursor_param | http_status |
| `users` | `workspace_user_update` | `PUT /workspaces/{workspace_gid}/users/{user_gid}` | write | — | http_status |
| `webhooks` | `webhook_delete` | `DELETE /webhooks/{webhook_gid}` | write | — | http_status |
| `webhooks` | `webhook_get` | `GET /webhooks/{webhook_gid}` | read | — | http_status |
| `webhooks` | `webhook_list` | `GET /webhooks` | read | cursor_param | http_status |
| `webhooks` | `webhook_update` | `PUT /webhooks/{webhook_gid}` | write | — | http_status |
| `workspaces` | `role_create` | `POST /roles` | write | — | http_status |
| `workspaces` | `role_delete` | `DELETE /roles/{role_gid}` | write | — | http_status |
| `workspaces` | `role_get` | `GET /roles/{role_gid}` | read | — | http_status |
| `workspaces` | `role_list` | `GET /roles` | read | cursor_param | http_status |
| `workspaces` | `role_update` | `PUT /roles/{role_gid}` | write | — | http_status |
| `workspaces` | `user_workspace_membership_list` | `GET /users/{user_gid}/workspace_memberships` | read | cursor_param | http_status |
| `workspaces` | `workspace_get` | `GET /workspaces/{workspace_gid}` | read | — | http_status |
| `workspaces` | `workspace_list` | `GET /workspaces` | read | cursor_param | http_status |
| `workspaces` | `workspace_member_list` | `GET /workspaces/{workspace_gid}/workspace_memberships` | read | cursor_param | http_status |
| `workspaces` | `workspace_membership_get` | `GET /workspace_memberships/{workspace_membership_gid}` | read | — | http_status |
| `workspaces` | `workspace_typeahead_search` | `GET /workspaces/{workspace_gid}/typeahead` | read | — | http_status |
| `workspaces` | `workspace_update` | `PUT /workspaces/{workspace_gid}` | write | — | http_status |
| `workspaces` | `workspace_user_add` | `POST /workspaces/{workspace_gid}/addUser` | write | — | http_status |
| `workspaces` | `workspace_user_remove` | `POST /workspaces/{workspace_gid}/removeUser` | write | — | http_status |

Écrites à la main et gardées : `user_whoami`.

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `GET /events` | le premier jeton de suivi n'est rendu que dans une réponse 412 (refus) : l'opération ne peut pas démarrer ; déclencheur events (webhook) à la place | réglages |
| `GET /organization_exports/{organization_export_gid}` | l'adresse signée du fichier (download_url) est tout l'objet de l'opération | réglages |
| `GET /tables/{table_gid}/getCustomFieldSettings` | dépréciée par la spécification | automatique |
| `GET /workspaces/{workspace_gid}/events` | le premier jeton de suivi n'est rendu que dans une réponse 412 (refus) : l'opération ne peut pas démarrer ; déclencheur events (webhook) à la place | réglages |
| `POST /attachments` | corps multipart/form-data : fonction propre ou encodeur à écrire à la main | automatique |
| `POST /batch` | opérations groupées : le résultat de chaque action est rendu dans un 200, refus compris ; les opérations s'appellent une à une | réglages |
| `POST /exports/graph` | son résultat est un fichier à adresse signée (download_url) | réglages |
| `POST /exports/resource` | son résultat est un fichier à adresse signée (download_url) | réglages |
| `POST /organization_exports` | son résultat est un fichier à adresse signée (download_url) | réglages |
| `POST /webhooks` | reçoit l'adresse de rappel d'un point d'arrivée, qui porte sa clé, et rend le secret du webhook (X-Hook-Secret) : le webhook se crée chez Asana | réglages |

## Écarts depuis la génération précédente

Première génération (version `0.1.0`, spécification `1.0`).

## Points à relire

- [x] `auth` : moyens bearer, oauth2_code : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai user_whoami ; « qui suis-je » user_whoami
- [x] `cases` : access_request_create : entrées du cas fixées par les réglages (data) ; allocation_create : entrées du cas fixées par les réglages (data) ; allocation_update : entrées du cas fixées par les réglages (data) ; budget_create : entrées du cas fixées par les réglages (data) ; budget_update : entrées du cas fixées par les réglages (data) ; command_coding_agent_session_create : entrées du cas fixées par les réglages (data) ; command_label_create : entrées du cas fixées par les réglages (data) ; command_membership_create : entrées du cas fixées par les réglages (data) ; command_membership_update : entrées du cas fixées par les réglages (data) ; command_release_create : entrées du cas fixées par les réglages (data) ; command_release_dependency_add : entrées du cas fixées par les réglages (data) ; command_release_dependency_remove : entrées du cas fixées par les réglages (data) ; command_release_dependent_add : entrées du cas fixées par les réglages (data) ; command_release_dependent_remove : entrées du cas fixées par les réglages (data) ; command_release_teamspace_add : entrées du cas fixées par les réglages (data) ; command_release_teamspace_remove : entrées du cas fixées par les réglages (data) ; command_release_ticket_add : entrées du cas fixées par les réglages (data) ; command_release_ticket_remove : entrées du cas fixées par les réglages (data) ; command_release_update : entrées du cas fixées par les réglages (data) ; command_teamspace_create : entrées du cas fixées par les réglages (data) ; command_teamspace_update : entrées du cas fixées par les réglages (data) ; command_ticket_create : entrées du cas fixées par les réglages (data) ; command_ticket_label_add : entrées du cas fixées par les réglages (data) ; command_ticket_label_remove : entrées du cas fixées par les réglages (data) ; command_ticket_todo_create : entrées du cas fixées par les réglages (data) ; command_ticket_update : entrées du cas fixées par les réglages (data) ; command_todo_update : entrées du cas fixées par les réglages (data) ; custom_field_create : entrées du cas fixées par les réglages (data) ; custom_field_enum_option_create : entrées du cas fixées par les réglages (data) ; custom_field_enum_option_move : entrées du cas fixées par les réglages (data) ; custom_field_enum_option_update : entrées du cas fixées par les réglages (data) ; custom_field_update : entrées du cas fixées par les réglages (data) ; goal_create : entrées du cas fixées par les réglages (data) ; goal_custom_field_setting_add : entrées du cas fixées par les réglages (data) ; goal_custom_field_setting_remove : entrées du cas fixées par les réglages (data) ; goal_follower_add : entrées du cas fixées par les réglages (data) ; goal_follower_remove : entrées du cas fixées par les réglages (data) ; goal_list : exemple du paramètre time_periods contraire à son schéma, écarté ; goal_metric_set : entrées du cas fixées par les réglages (data) ; goal_metric_value_update : entrées du cas fixées par les réglages (data) ; goal_relationship_update : entrées du cas fixées par les réglages (data) ; goal_story_create : entrées du cas fixées par les réglages (data) ; goal_supporting_relationship_add : entrées du cas fixées par les réglages (data) ; goal_supporting_relationship_remove : entrées du cas fixées par les réglages (data) ; goal_update : entrées du cas fixées par les réglages (data) ; membership_create : entrées du cas fixées par les réglages (data) ; membership_update : entrées du cas fixées par les réglages (data) ; ooo_entry_create : entrées du cas fixées par les réglages (data) ; ooo_entry_update : entrées du cas fixées par les réglages (data) ; portfolio_create : entrées du cas fixées par les réglages (data) ; portfolio_custom_field_setting_add : entrées du cas fixées par les réglages (data) ; portfolio_custom_field_setting_remove : entrées du cas fixées par les réglages (data) ; portfolio_duplicate : entrées du cas fixées par les réglages (data) ; portfolio_item_add : entrées du cas fixées par les réglages (data) ; portfolio_item_remove : entrées du cas fixées par les réglages (data) ; portfolio_member_add : entrées du cas fixées par les réglages (data) ; portfolio_member_remove : entrées du cas fixées par les réglages (data) ; portfolio_update : entrées du cas fixées par les réglages (data) ; project_brief_create : entrées du cas fixées par les réglages (data) ; project_brief_update : entrées du cas fixées par les réglages (data) ; project_create : entrées du cas fixées par les réglages (data) ; project_custom_field_setting_add : entrées du cas fixées par les réglages (data) ; project_custom_field_setting_remove : entrées du cas fixées par les réglages (data) ; project_duplicate : entrées du cas fixées par les réglages (data) ; project_follower_add : entrées du cas fixées par les réglages (data) ; project_follower_remove : entrées du cas fixées par les réglages (data) ; project_member_add : entrées du cas fixées par les réglages (data) ; project_member_remove : entrées du cas fixées par les réglages (data) ; project_portfolio_setting_update : entrées du cas fixées par les réglages (data) ; project_section_create : entrées du cas fixées par les réglages (data) ; project_section_move : entrées du cas fixées par les réglages (data) ; project_status_create : entrées du cas fixées par les réglages (data) ; project_template_create : entrées du cas fixées par les réglages (data) ; project_template_instantiate : entrées du cas fixées par les réglages (data) ; project_update : entrées du cas fixées par les réglages (data) ; rate_create : entrées du cas fixées par les réglages (data) ; rate_update : entrées du cas fixées par les réglages (data) ; record_create : entrées du cas fixées par les réglages (data) ; record_story_create : entrées du cas fixées par les réglages (data) ; record_update : entrées du cas fixées par les réglages (data) ; role_create : entrées du cas fixées par les réglages (data) ; role_update : entrées du cas fixées par les réglages (data) ; rule_trigger_run : entrées du cas fixées par les réglages (data) ; section_task_add : entrées du cas fixées par les réglages (data) ; section_update : entrées du cas fixées par les réglages (data) ; status_update_create : entrées du cas fixées par les réglages (data) ; story_update : entrées du cas fixées par les réglages (data) ; table_create : entrées du cas fixées par les réglages (data) ; table_custom_field_setting_add : entrées du cas fixées par les réglages (data) ; table_custom_field_setting_remove : entrées du cas fixées par les réglages (data) ; table_update : entrées du cas fixées par les réglages (data) ; tag_create : entrées du cas fixées par les réglages (data) ; tag_update : entrées du cas fixées par les réglages (data) ; task_create : entrées du cas fixées par les réglages (data) ; task_dependency_add : entrées du cas fixées par les réglages (data) ; task_dependent_add : entrées du cas fixées par les réglages (data) ; task_duplicate : entrées du cas fixées par les réglages (data) ; task_follower_add : entrées du cas fixées par les réglages (data) ; task_follower_remove : entrées du cas fixées par les réglages (data) ; task_parent_set : entrées du cas fixées par les réglages (data) ; task_project_remove : entrées du cas fixées par les réglages (data) ; task_story_create : entrées du cas fixées par les réglages (data) ; task_subtask_create : entrées du cas fixées par les réglages (data) ; task_tag_add : entrées du cas fixées par les réglages (data) ; task_tag_remove : entrées du cas fixées par les réglages (data) ; task_template_instantiate : entrées du cas fixées par les réglages (data) ; task_time_tracking_entry_create : entrées du cas fixées par les réglages (data) ; task_update : entrées du cas fixées par les réglages (data) ; team_create : entrées du cas fixées par les réglages (data) ; team_project_create : entrées du cas fixées par les réglages (data) ; team_update : entrées du cas fixées par les réglages (data) ; team_user_add : entrées du cas fixées par les réglages (data) ; team_user_remove : entrées du cas fixées par les réglages (data) ; textes d'exemple remplacés par des textes fictifs ([cases.replace]) : 3 ; time_tracking_category_create : entrées du cas fixées par les réglages (data) ; time_tracking_category_update : entrées du cas fixées par les réglages (data) ; time_tracking_entry_update : entrées du cas fixées par les réglages (data) ; timesheet_approval_status_create : entrées du cas fixées par les réglages (data) ; timesheet_approval_status_update : entrées du cas fixées par les réglages (data) ; user_update : entrées du cas fixées par les réglages (data) ; webhook_update : entrées du cas fixées par les réglages (data) ; workspace_project_create : entrées du cas fixées par les réglages (data) ; workspace_tag_create : entrées du cas fixées par les réglages (data) ; workspace_update : entrées du cas fixées par les réglages (data) ; workspace_user_add : entrées du cas fixées par les réglages (data) ; workspace_user_remove : entrées du cas fixées par les réglages (data) ; workspace_user_update : entrées du cas fixées par les réglages (data)
- [x] `excluded` : exclusions automatiques à confirmer (ou opérations à écrire à la main) : GET /tables/{table_gid}/getCustomFieldSettings, POST /attachments
- [x] `i18n` : clés lyxal_i18n connect.asana.name, connect.asana.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : access_request_list.opt_fields : liste sans explode lue comme un texte à virgules ; agent_get.opt_fields : liste sans explode lue comme un texte à virgules ; allocation_create.opt_fields : liste sans explode lue comme un texte à virgules ; allocation_get.opt_fields : liste sans explode lue comme un texte à virgules ; allocation_list.opt_fields : liste sans explode lue comme un texte à virgules ; allocation_update.opt_fields : liste sans explode lue comme un texte à virgules ; attachment_get.opt_fields : liste sans explode lue comme un texte à virgules ; attachment_list.opt_fields : liste sans explode lue comme un texte à virgules ; budget_get.opt_fields : liste sans explode lue comme un texte à virgules ; budget_update.opt_fields : liste sans explode lue comme un texte à virgules ; command_coding_agent_list.opt_fields : liste sans explode lue comme un texte à virgules ; command_coding_agent_session_create.opt_fields : liste sans explode lue comme un texte à virgules ; command_coding_agent_session_get.opt_fields : liste sans explode lue comme un texte à virgules ; command_label_create.opt_fields : liste sans explode lue comme un texte à virgules ; command_membership_create.opt_fields : liste sans explode lue comme un texte à virgules ; command_membership_get.opt_fields : liste sans explode lue comme un texte à virgules ; command_membership_list.opt_fields : liste sans explode lue comme un texte à virgules ; command_membership_update.opt_fields : liste sans explode lue comme un texte à virgules ; command_release_create.opt_fields : liste sans explode lue comme un texte à virgules ; command_release_dependency_add.opt_fields : liste sans explode lue comme un texte à virgules ; command_release_dependency_remove.opt_fields : liste sans explode lue comme un texte à virgules ; command_release_dependent_add.opt_fields : liste sans explode lue comme un texte à virgules ; command_release_dependent_remove.opt_fields : liste sans explode lue comme un texte à virgules ; command_release_get.opt_fields : liste sans explode lue comme un texte à virgules ; command_release_list.opt_fields : liste sans explode lue comme un texte à virgules ; command_release_teamspace_add.opt_fields : liste sans explode lue comme un texte à virgules ; command_release_teamspace_remove.opt_fields : liste sans explode lue comme un texte à virgules ; command_release_ticket_add.opt_fields : liste sans explode lue comme un texte à virgules ; command_release_ticket_list.opt_fields : liste sans explode lue comme un texte à virgules ; command_release_ticket_remove.opt_fields : liste sans explode lue comme un texte à virgules ; command_release_update.opt_fields : liste sans explode lue comme un texte à virgules ; command_teamspace_create.opt_fields : liste sans explode lue comme un texte à virgules ; command_teamspace_get.opt_fields : liste sans explode lue comme un texte à virgules ; command_teamspace_list.opt_fields : liste sans explode lue comme un texte à virgules ; command_teamspace_ticket_list.opt_fields : liste sans explode lue comme un texte à virgules ; command_teamspace_update.opt_fields : liste sans explode lue comme un texte à virgules ; command_ticket_create.opt_fields : liste sans explode lue comme un texte à virgules ; command_ticket_get.opt_fields : liste sans explode lue comme un texte à virgules ; command_ticket_label_add.opt_fields : liste sans explode lue comme un texte à virgules ; command_ticket_label_remove.opt_fields : liste sans explode lue comme un texte à virgules ; command_ticket_todo_create.opt_fields : liste sans explode lue comme un texte à virgules ; command_ticket_update.opt_fields : liste sans explode lue comme un texte à virgules ; command_todo_get.opt_fields : liste sans explode lue comme un texte à virgules ; command_todo_update.opt_fields : liste sans explode lue comme un texte à virgules ; custom_field_create.data.currency_code : règle currency_code déduite du nom ; custom_field_create.opt_fields : liste sans explode lue comme un texte à virgules ; custom_field_enum_option_create.opt_fields : liste sans explode lue comme un texte à virgules ; custom_field_enum_option_move.opt_fields : liste sans explode lue comme un texte à virgules ; custom_field_enum_option_update.opt_fields : liste sans explode lue comme un texte à virgules ; custom_field_get.opt_fields : liste sans explode lue comme un texte à virgules ; custom_field_update.data.currency_code : règle currency_code déduite du nom ; custom_field_update.opt_fields : liste sans explode lue comme un texte à virgules ; custom_type_get.opt_fields : liste sans explode lue comme un texte à virgules ; custom_type_list.opt_fields : liste sans explode lue comme un texte à virgules ; goal_create.opt_fields : liste sans explode lue comme un texte à virgules ; goal_custom_field_setting_add.data.custom_field : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; goal_custom_field_setting_list.opt_fields : liste sans explode lue comme un texte à virgules ; goal_follower_add.opt_fields : liste sans explode lue comme un texte à virgules ; goal_follower_remove.opt_fields : liste sans explode lue comme un texte à virgules ; goal_get.opt_fields : liste sans explode lue comme un texte à virgules ; goal_list.opt_fields : liste sans explode lue comme un texte à virgules ; goal_metric_set.data.currency_code : règle currency_code déduite du nom ; goal_metric_set.opt_fields : liste sans explode lue comme un texte à virgules ; goal_metric_value_update.opt_fields : liste sans explode lue comme un texte à virgules ; goal_parent_goal_list.opt_fields : liste sans explode lue comme un texte à virgules ; goal_relationship_get.opt_fields : liste sans explode lue comme un texte à virgules ; goal_relationship_list.opt_fields : liste sans explode lue comme un texte à virgules ; goal_relationship_update.opt_fields : liste sans explode lue comme un texte à virgules ; goal_story_create.opt_fields : liste sans explode lue comme un texte à virgules ; goal_story_list.opt_fields : liste sans explode lue comme un texte à virgules ; goal_supporting_relationship_add.opt_fields : liste sans explode lue comme un texte à virgules ; goal_update.opt_fields : liste sans explode lue comme un texte à virgules ; job_get.opt_fields : liste sans explode lue comme un texte à virgules ; membership_list.opt_fields : liste sans explode lue comme un texte à virgules ; ooo_entry_create.opt_fields : liste sans explode lue comme un texte à virgules ; ooo_entry_get.opt_fields : liste sans explode lue comme un texte à virgules ; ooo_entry_list.opt_fields : liste sans explode lue comme un texte à virgules ; ooo_entry_update.opt_fields : liste sans explode lue comme un texte à virgules ; paramètre opt_pretty non repris (réglages [inputs] query_omitted) ; portfolio_create.opt_fields : liste sans explode lue comme un texte à virgules ; portfolio_custom_field_setting_add.data.custom_field : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; portfolio_custom_field_setting_list.opt_fields : liste sans explode lue comme un texte à virgules ; portfolio_duplicate.opt_fields : liste sans explode lue comme un texte à virgules ; portfolio_get.opt_fields : liste sans explode lue comme un texte à virgules ; portfolio_item_list.opt_fields : liste sans explode lue comme un texte à virgules ; portfolio_list.opt_fields : liste sans explode lue comme un texte à virgules ; portfolio_member_add.opt_fields : liste sans explode lue comme un texte à virgules ; portfolio_member_list.opt_fields : liste sans explode lue comme un texte à virgules ; portfolio_member_remove.opt_fields : liste sans explode lue comme un texte à virgules ; portfolio_membership_get.opt_fields : liste sans explode lue comme un texte à virgules ; portfolio_membership_list.opt_fields : liste sans explode lue comme un texte à virgules ; portfolio_project_setting_list.opt_fields : liste sans explode lue comme un texte à virgules ; portfolio_update.opt_fields : liste sans explode lue comme un texte à virgules ; project_brief_create.opt_fields : liste sans explode lue comme un texte à virgules ; project_brief_get.opt_fields : liste sans explode lue comme un texte à virgules ; project_brief_update.opt_fields : liste sans explode lue comme un texte à virgules ; project_create.opt_fields : liste sans explode lue comme un texte à virgules ; project_custom_field_setting_add.data.custom_field : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; project_custom_field_setting_add.opt_fields : liste sans explode lue comme un texte à virgules ; project_custom_field_setting_list.opt_fields : liste sans explode lue comme un texte à virgules ; project_duplicate.data.include : motif remplacé par les réglages ([inputs.body_patterns]) ; project_duplicate.opt_fields : liste sans explode lue comme un texte à virgules ; project_follower_add.opt_fields : liste sans explode lue comme un texte à virgules ; project_follower_remove.opt_fields : liste sans explode lue comme un texte à virgules ; project_get.opt_fields : liste sans explode lue comme un texte à virgules ; project_list.opt_fields : liste sans explode lue comme un texte à virgules ; project_member_add.opt_fields : liste sans explode lue comme un texte à virgules ; project_member_list.opt_fields : liste sans explode lue comme un texte à virgules ; project_member_remove.opt_fields : liste sans explode lue comme un texte à virgules ; project_membership_get.opt_fields : liste sans explode lue comme un texte à virgules ; project_portfolio_setting_get.opt_fields : liste sans explode lue comme un texte à virgules ; project_portfolio_setting_list.opt_fields : liste sans explode lue comme un texte à virgules ; project_portfolio_setting_update.opt_fields : liste sans explode lue comme un texte à virgules ; project_rollup.opt_fields : liste sans explode lue comme un texte à virgules ; project_section_create.opt_fields : liste sans explode lue comme un texte à virgules ; project_section_list.opt_fields : liste sans explode lue comme un texte à virgules ; project_status_create.opt_fields : liste sans explode lue comme un texte à virgules ; project_status_get.opt_fields : liste sans explode lue comme un texte à virgules ; project_status_list.opt_fields : liste sans explode lue comme un texte à virgules ; project_task_count_get.opt_fields : liste sans explode lue comme un texte à virgules ; project_task_list.opt_fields : liste sans explode lue comme un texte à virgules ; project_template_create.opt_fields : liste sans explode lue comme un texte à virgules ; project_template_get.opt_fields : liste sans explode lue comme un texte à virgules ; project_template_instantiate.data.requested_dates[].value : format date-time contredit par l'exemple, écarté ; project_template_instantiate.opt_fields : liste sans explode lue comme un texte à virgules ; project_template_list.opt_fields : liste sans explode lue comme un texte à virgules ; project_update.opt_fields : liste sans explode lue comme un texte à virgules ; rate_create.opt_fields : liste sans explode lue comme un texte à virgules ; rate_get.opt_fields : liste sans explode lue comme un texte à virgules ; rate_list.opt_fields : liste sans explode lue comme un texte à virgules ; rate_update.opt_fields : liste sans explode lue comme un texte à virgules ; record_create.opt_fields : liste sans explode lue comme un texte à virgules ; record_get.opt_fields : liste sans explode lue comme un texte à virgules ; record_story_create.opt_fields : liste sans explode lue comme un texte à virgules ; record_story_list.opt_fields : liste sans explode lue comme un texte à virgules ; record_update.opt_fields : liste sans explode lue comme un texte à virgules ; role_create.opt_fields : liste sans explode lue comme un texte à virgules ; role_get.opt_fields : liste sans explode lue comme un texte à virgules ; role_list.opt_fields : liste sans explode lue comme un texte à virgules ; role_update.opt_fields : liste sans explode lue comme un texte à virgules ; section_get.opt_fields : liste sans explode lue comme un texte à virgules ; section_task_list.opt_fields : liste sans explode lue comme un texte à virgules ; section_update.opt_fields : liste sans explode lue comme un texte à virgules ; status_update_create.opt_fields : liste sans explode lue comme un texte à virgules ; status_update_get.opt_fields : liste sans explode lue comme un texte à virgules ; status_update_list.opt_fields : liste sans explode lue comme un texte à virgules ; story_get.opt_fields : liste sans explode lue comme un texte à virgules ; story_update.opt_fields : liste sans explode lue comme un texte à virgules ; table_create.opt_fields : liste sans explode lue comme un texte à virgules ; table_custom_field_setting_add.data.custom_field : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; table_custom_field_setting_add.opt_fields : liste sans explode lue comme un texte à virgules ; table_custom_field_setting_list.opt_fields : liste sans explode lue comme un texte à virgules ; table_get.opt_fields : liste sans explode lue comme un texte à virgules ; table_record_list.opt_fields : liste sans explode lue comme un texte à virgules ; table_update.opt_fields : liste sans explode lue comme un texte à virgules ; tag_create.opt_fields : liste sans explode lue comme un texte à virgules ; tag_get.opt_fields : liste sans explode lue comme un texte à virgules ; tag_list.opt_fields : liste sans explode lue comme un texte à virgules ; tag_task_list.opt_fields : liste sans explode lue comme un texte à virgules ; tag_update.opt_fields : liste sans explode lue comme un texte à virgules ; task_create.opt_fields : liste sans explode lue comme un texte à virgules ; task_dependency_list.opt_fields : liste sans explode lue comme un texte à virgules ; task_dependent_list.opt_fields : liste sans explode lue comme un texte à virgules ; task_duplicate.data.include : motif remplacé par les réglages ([inputs.body_patterns]) ; task_duplicate.opt_fields : liste sans explode lue comme un texte à virgules ; task_follower_add.opt_fields : liste sans explode lue comme un texte à virgules ; task_follower_remove.opt_fields : liste sans explode lue comme un texte à virgules ; task_get.opt_fields : liste sans explode lue comme un texte à virgules ; task_list.opt_fields : liste sans explode lue comme un texte à virgules ; task_parent_set.opt_fields : liste sans explode lue comme un texte à virgules ; task_project_list.opt_fields : liste sans explode lue comme un texte à virgules ; task_rollup.opt_fields : liste sans explode lue comme un texte à virgules ; task_story_create.opt_fields : liste sans explode lue comme un texte à virgules ; task_story_list.opt_fields : liste sans explode lue comme un texte à virgules ; task_subtask_create.opt_fields : liste sans explode lue comme un texte à virgules ; task_subtask_list.opt_fields : liste sans explode lue comme un texte à virgules ; task_tag_list.opt_fields : liste sans explode lue comme un texte à virgules ; task_template_get.opt_fields : liste sans explode lue comme un texte à virgules ; task_template_instantiate.opt_fields : liste sans explode lue comme un texte à virgules ; task_template_list.opt_fields : liste sans explode lue comme un texte à virgules ; task_time_tracking_entry_create.opt_fields : liste sans explode lue comme un texte à virgules ; task_time_tracking_entry_list.opt_fields : liste sans explode lue comme un texte à virgules ; task_update.opt_fields : liste sans explode lue comme un texte à virgules ; team_create.opt_fields : liste sans explode lue comme un texte à virgules ; team_custom_field_setting_list.opt_fields : liste sans explode lue comme un texte à virgules ; team_get.opt_fields : liste sans explode lue comme un texte à virgules ; team_member_list.opt_fields : liste sans explode lue comme un texte à virgules ; team_membership_get.opt_fields : liste sans explode lue comme un texte à virgules ; team_membership_list.opt_fields : liste sans explode lue comme un texte à virgules ; team_project_create.opt_fields : liste sans explode lue comme un texte à virgules ; team_project_list.opt_fields : liste sans explode lue comme un texte à virgules ; team_project_template_list.opt_fields : liste sans explode lue comme un texte à virgules ; team_update.opt_fields : liste sans explode lue comme un texte à virgules ; team_user_add.opt_fields : liste sans explode lue comme un texte à virgules ; team_user_list.opt_fields : liste sans explode lue comme un texte à virgules ; time_period_get.opt_fields : liste sans explode lue comme un texte à virgules ; time_period_list.opt_fields : liste sans explode lue comme un texte à virgules ; time_tracking_category_create.opt_fields : liste sans explode lue comme un texte à virgules ; time_tracking_category_entry_list.opt_fields : liste sans explode lue comme un texte à virgules ; time_tracking_category_get.opt_fields : liste sans explode lue comme un texte à virgules ; time_tracking_category_list.opt_fields : liste sans explode lue comme un texte à virgules ; time_tracking_category_update.opt_fields : liste sans explode lue comme un texte à virgules ; time_tracking_entry_get.opt_fields : liste sans explode lue comme un texte à virgules ; time_tracking_entry_list.opt_fields : liste sans explode lue comme un texte à virgules ; time_tracking_entry_update.opt_fields : liste sans explode lue comme un texte à virgules ; timesheet_approval_status_create.opt_fields : liste sans explode lue comme un texte à virgules ; timesheet_approval_status_get.opt_fields : liste sans explode lue comme un texte à virgules ; timesheet_approval_status_list.opt_fields : liste sans explode lue comme un texte à virgules ; timesheet_approval_status_update.opt_fields : liste sans explode lue comme un texte à virgules ; user_favorite_list.opt_fields : liste sans explode lue comme un texte à virgules ; user_get.opt_fields : liste sans explode lue comme un texte à virgules ; user_list.opt_fields : liste sans explode lue comme un texte à virgules ; user_notification_list.opt_fields : liste sans explode lue comme un texte à virgules ; user_notification_mark_read.opt_fields : liste sans explode lue comme un texte à virgules ; user_notification_mark_unread.opt_fields : liste sans explode lue comme un texte à virgules ; user_own_task_list_get.opt_fields : liste sans explode lue comme un texte à virgules ; user_task_list_get.opt_fields : liste sans explode lue comme un texte à virgules ; user_task_list_task_list.opt_fields : liste sans explode lue comme un texte à virgules ; user_team_list.opt_fields : liste sans explode lue comme un texte à virgules ; user_team_membership_list.opt_fields : liste sans explode lue comme un texte à virgules ; user_update.opt_fields : liste sans explode lue comme un texte à virgules ; user_workspace_membership_list.opt_fields : liste sans explode lue comme un texte à virgules ; webhook_get.opt_fields : liste sans explode lue comme un texte à virgules ; webhook_list.opt_fields : liste sans explode lue comme un texte à virgules ; webhook_update.opt_fields : liste sans explode lue comme un texte à virgules ; workspace_agent_list.opt_fields : liste sans explode lue comme un texte à virgules ; workspace_custom_field_list.opt_fields : liste sans explode lue comme un texte à virgules ; workspace_get.opt_fields : liste sans explode lue comme un texte à virgules ; workspace_list.opt_fields : liste sans explode lue comme un texte à virgules ; workspace_member_list.opt_fields : liste sans explode lue comme un texte à virgules ; workspace_membership_get.opt_fields : liste sans explode lue comme un texte à virgules ; workspace_project_create.opt_fields : liste sans explode lue comme un texte à virgules ; workspace_project_list.opt_fields : liste sans explode lue comme un texte à virgules ; workspace_project_search.opt_fields : liste sans explode lue comme un texte à virgules ; workspace_record_search.opt_fields : liste sans explode lue comme un texte à virgules ; workspace_table_list.opt_fields : liste sans explode lue comme un texte à virgules ; workspace_tag_create.opt_fields : liste sans explode lue comme un texte à virgules ; workspace_tag_list.opt_fields : liste sans explode lue comme un texte à virgules ; workspace_task_search.opt_fields : liste sans explode lue comme un texte à virgules ; workspace_team_list.opt_fields : liste sans explode lue comme un texte à virgules ; workspace_typeahead_search.opt_fields : liste sans explode lue comme un texte à virgules ; workspace_update.opt_fields : liste sans explode lue comme un texte à virgules ; workspace_user_add.opt_fields : liste sans explode lue comme un texte à virgules ; workspace_user_get.opt_fields : liste sans explode lue comme un texte à virgules ; workspace_user_list.opt_fields : liste sans explode lue comme un texte à virgules ; workspace_user_update.opt_fields : liste sans explode lue comme un texte à virgules
- [x] `license` : licence de la spécification : Apache License 2.0 (info.license de la description), recopiée avec le texte de la licence dans crates/lyxal_connect/specs/asana/LICENSE
- [x] `pagination` : access_request_list : liste sans pagination reconnue (none) ; budget_list : liste sans pagination reconnue (none) ; goal_parent_goal_list : liste sans pagination reconnue (none) ; team_custom_field_setting_list : liste sans pagination reconnue (none) ; workspace_project_search : liste sans pagination reconnue (none) ; workspace_record_search : liste sans pagination reconnue (none) ; workspace_task_search : liste sans pagination reconnue (none) ; workspace_typeahead_search : liste sans pagination reconnue (none)
- [x] `polling` : déclencheurs polling proposés (opération de liste à réponse propre { items, cursor }, CONNECTORS.md §15) : command_release_ticket_list (modified_since); command_teamspace_ticket_list (modified_since); goal_story_list (created_after); record_story_list (created_after); status_update_list (created_since); table_record_list (modified_since); task_list (modified_since); task_story_list (created_after)
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 2} (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs secrets retirés des réponses (output.redact) : download_url (301), target (4), view_url (301)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : access_request_approve, access_request_reject, allocation_delete, attachment_delete, budget_delete, command_coding_agent_session_create, command_label_delete, command_membership_create, command_membership_delete, command_membership_update, command_release_delete, command_teamspace_delete, command_ticket_delete, command_todo_delete, custom_field_delete, goal_delete, membership_create, membership_delete, membership_update, ooo_entry_delete, portfolio_delete, portfolio_member_add, portfolio_member_remove, project_brief_delete, project_delete, project_member_add, project_member_remove, project_rollup, project_status_delete, project_template_delete, rate_delete, record_delete, role_create, role_delete, role_update, rule_trigger_run, section_delete, status_update_delete, story_delete, table_delete, tag_delete, task_delete, task_rollup, task_template_delete, team_user_add, team_user_remove, time_tracking_category_delete, time_tracking_entry_delete, user_update, webhook_delete, workspace_update, workspace_user_add, workspace_user_remove, workspace_user_update
