# Couverture du connecteur `jira`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : The Jira Cloud platform REST API, version `1001.0.0-SNAPSHOT-3cc65813f68b3babcf3710fb6b80844f6193af74` (OpenAPI 3.0.1)
* Empreinte de la spécification : `sha256:b78fbb2d363a607bfcdce87add762fd011a3f779370c7660cc8c84cd7aa85c60`
* Source : https://developer.atlassian.com/cloud/jira/platform/swagger-v3.v3.json
* Licence de la spécification : Apache-2.0
* Version du connecteur : `0.1.0`
* Opérations : 266 générées, 366 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `attachments` | `attachment_delete` | `DELETE /rest/api/3/attachment/{id}` | write | — | http_status |
| `attachments` | `attachment_get` | `GET /rest/api/3/attachment/{id}` | read | — | http_status |
| `attachments` | `attachment_settings_get` | `GET /rest/api/3/attachment/meta` | read | — | http_status |
| `comments` | `comment_batch_get` | `POST /rest/api/3/comment/list` | read | — | http_status |
| `comments` | `comment_create` | `POST /rest/api/3/issue/{issueIdOrKey}/comment` | write | — | http_status |
| `comments` | `comment_delete` | `DELETE /rest/api/3/issue/{issueIdOrKey}/comment/{id}` | write | — | http_status |
| `comments` | `comment_get` | `GET /rest/api/3/issue/{issueIdOrKey}/comment/{id}` | read | — | http_status |
| `comments` | `comment_list` | `GET /rest/api/3/issue/{issueIdOrKey}/comment` | read | offset_limit | http_status |
| `comments` | `comment_update` | `PUT /rest/api/3/issue/{issueIdOrKey}/comment/{id}` | write | — | http_status |
| `dashboards` | `dashboard_get` | `GET /rest/api/3/dashboard/{id}` | read | — | http_status |
| `dashboards` | `dashboard_item_property_delete` | `DELETE /rest/api/3/dashboard/{dashboardId}/items/{itemId}/properties/{propertyKey}` | write | — | http_status |
| `dashboards` | `dashboard_item_property_get` | `GET /rest/api/3/dashboard/{dashboardId}/items/{itemId}/properties/{propertyKey}` | read | — | http_status |
| `dashboards` | `dashboard_item_property_key_list` | `GET /rest/api/3/dashboard/{dashboardId}/items/{itemId}/properties` | read | — | http_status |
| `dashboards` | `dashboard_item_property_set` | `PUT /rest/api/3/dashboard/{dashboardId}/items/{itemId}/properties/{propertyKey}` | write | — | http_status |
| `dashboards` | `dashboard_list` | `GET /rest/api/3/dashboard` | read | offset_limit | http_status |
| `dashboards` | `dashboard_search` | `GET /rest/api/3/dashboard/search` | read | offset_limit | http_status |
| `fields` | `field_context_create` | `POST /rest/api/3/field/{fieldId}/context` | write | — | http_status |
| `fields` | `field_context_delete` | `DELETE /rest/api/3/field/{fieldId}/context/{contextId}` | write | — | http_status |
| `fields` | `field_context_issue_type_add` | `PUT /rest/api/3/field/{fieldId}/context/{contextId}/issuetype` | write | — | http_status |
| `fields` | `field_context_issue_type_list` | `GET /rest/api/3/field/{fieldId}/context/issuetypemapping` | read | offset_limit | http_status |
| `fields` | `field_context_issue_type_remove` | `POST /rest/api/3/field/{fieldId}/context/{contextId}/issuetype/remove` | write | — | http_status |
| `fields` | `field_context_list` | `GET /rest/api/3/field/{fieldId}/context` | read | offset_limit | http_status |
| `fields` | `field_context_match` | `POST /rest/api/3/field/{fieldId}/context/mapping` | read | offset_limit | http_status |
| `fields` | `field_context_option_create` | `POST /rest/api/3/field/{fieldId}/context/{contextId}/option` | write | — | http_status |
| `fields` | `field_context_option_delete` | `DELETE /rest/api/3/field/{fieldId}/context/{contextId}/option/{optionId}` | write | — | http_status |
| `fields` | `field_context_option_list` | `GET /rest/api/3/field/{fieldId}/context/{contextId}/option` | read | offset_limit | http_status |
| `fields` | `field_context_option_move` | `PUT /rest/api/3/field/{fieldId}/context/{contextId}/option/move` | write | — | http_status |
| `fields` | `field_context_option_replace` | `DELETE /rest/api/3/field/{fieldId}/context/{contextId}/option/{optionId}/issue` | write | — | http_status |
| `fields` | `field_context_option_update` | `PUT /rest/api/3/field/{fieldId}/context/{contextId}/option` | write | — | http_status |
| `fields` | `field_context_project_add` | `PUT /rest/api/3/field/{fieldId}/context/{contextId}/project` | write | — | http_status |
| `fields` | `field_context_project_list` | `GET /rest/api/3/field/{fieldId}/context/projectmapping` | read | offset_limit | http_status |
| `fields` | `field_context_project_remove` | `POST /rest/api/3/field/{fieldId}/context/{contextId}/project/remove` | write | — | http_status |
| `fields` | `field_context_update` | `PUT /rest/api/3/field/{fieldId}/context/{contextId}` | write | — | http_status |
| `fields` | `field_create` | `POST /rest/api/3/field` | write | — | http_status |
| `fields` | `field_delete` | `DELETE /rest/api/3/field/{id}` | write | — | http_status |
| `fields` | `field_list` | `GET /rest/api/3/field` | read | — | http_status |
| `fields` | `field_option_get` | `GET /rest/api/3/customFieldOption/{id}` | read | — | http_status |
| `fields` | `field_restore` | `POST /rest/api/3/field/{id}/restore` | write | — | http_status |
| `fields` | `field_search` | `GET /rest/api/3/field/search` | read | offset_limit | http_status |
| `fields` | `field_trash` | `POST /rest/api/3/field/{id}/trash` | write | — | http_status |
| `fields` | `field_trashed_list` | `GET /rest/api/3/field/search/trashed` | read | offset_limit | http_status |
| `fields` | `field_update` | `PUT /rest/api/3/field/{fieldId}` | write | — | http_status |
| `issues` | `changelog_batch_list` | `POST /rest/api/3/changelog/bulkfetch` | read | body_cursor | http_status |
| `issues` | `issue_assignee_set` | `PUT /rest/api/3/issue/{issueIdOrKey}/assignee` | write | — | http_status |
| `issues` | `issue_batch_get` | `POST /rest/api/3/issue/bulkfetch` | read | — | http_status |
| `issues` | `issue_bulk_create` | `POST /rest/api/3/issue/bulk` | write | — | http_status |
| `issues` | `issue_bulk_delete` | `POST /rest/api/3/bulk/issues/delete` | write | — | http_status |
| `issues` | `issue_bulk_edit` | `POST /rest/api/3/bulk/issues/fields` | write | — | http_status |
| `issues` | `issue_bulk_editable_field_list` | `GET /rest/api/3/bulk/issues/fields` | read | — | http_status |
| `issues` | `issue_bulk_move` | `POST /rest/api/3/bulk/issues/move` | write | — | http_status |
| `issues` | `issue_bulk_operation_get` | `GET /rest/api/3/bulk/queue/{taskId}` | read | — | http_status |
| `issues` | `issue_bulk_transition` | `POST /rest/api/3/bulk/issues/transition` | write | — | http_status |
| `issues` | `issue_bulk_transition_list` | `GET /rest/api/3/bulk/issues/transition` | read | — | http_status |
| `issues` | `issue_bulk_unwatch` | `POST /rest/api/3/bulk/issues/unwatch` | write | — | http_status |
| `issues` | `issue_bulk_watch` | `POST /rest/api/3/bulk/issues/watch` | write | — | http_status |
| `issues` | `issue_changelog_batch_get` | `POST /rest/api/3/issue/{issueIdOrKey}/changelog/list` | read | — | http_status |
| `issues` | `issue_changelog_list` | `GET /rest/api/3/issue/{issueIdOrKey}/changelog` | read | offset_limit | http_status |
| `issues` | `issue_create` | `POST /rest/api/3/issue` | write | — | http_status |
| `issues` | `issue_create_field_list` | `GET /rest/api/3/issue/createmeta/{projectIdOrKey}/issuetypes/{issueTypeId}` | read | offset_limit | http_status |
| `issues` | `issue_create_type_list` | `GET /rest/api/3/issue/createmeta/{projectIdOrKey}/issuetypes` | read | offset_limit | http_status |
| `issues` | `issue_delete` | `DELETE /rest/api/3/issue/{issueIdOrKey}` | write | — | http_status |
| `issues` | `issue_edit_field_list` | `GET /rest/api/3/issue/{issueIdOrKey}/editmeta` | read | — | http_status |
| `issues` | `issue_get` | `GET /rest/api/3/issue/{issueIdOrKey}` | read | — | http_status |
| `issues` | `issue_link_create` | `POST /rest/api/3/issueLink` | write | — | http_status |
| `issues` | `issue_link_delete` | `DELETE /rest/api/3/issueLink/{linkId}` | write | — | http_status |
| `issues` | `issue_link_get` | `GET /rest/api/3/issueLink/{linkId}` | read | — | http_status |
| `issues` | `issue_notify` | `POST /rest/api/3/issue/{issueIdOrKey}/notify` | write | — | http_status |
| `issues` | `issue_property_batch_delete` | `DELETE /rest/api/3/issue/properties/{propertyKey}` | write | — | http_status |
| `issues` | `issue_property_batch_set` | `POST /rest/api/3/issue/properties` | write | — | http_status |
| `issues` | `issue_property_bulk_set` | `PUT /rest/api/3/issue/properties/{propertyKey}` | write | — | http_status |
| `issues` | `issue_property_delete` | `DELETE /rest/api/3/issue/{issueIdOrKey}/properties/{propertyKey}` | write | — | http_status |
| `issues` | `issue_property_get` | `GET /rest/api/3/issue/{issueIdOrKey}/properties/{propertyKey}` | read | — | http_status |
| `issues` | `issue_property_key_list` | `GET /rest/api/3/issue/{issueIdOrKey}/properties` | read | — | http_status |
| `issues` | `issue_property_multi_set` | `POST /rest/api/3/issue/properties/multi` | write | — | http_status |
| `issues` | `issue_property_set` | `PUT /rest/api/3/issue/{issueIdOrKey}/properties/{propertyKey}` | write | — | http_status |
| `issues` | `issue_remote_link_delete` | `DELETE /rest/api/3/issue/{issueIdOrKey}/remotelink/{linkId}` | write | — | http_status |
| `issues` | `issue_remote_link_get` | `GET /rest/api/3/issue/{issueIdOrKey}/remotelink/{linkId}` | read | — | http_status |
| `issues` | `issue_remote_link_global_delete` | `DELETE /rest/api/3/issue/{issueIdOrKey}/remotelink` | write | — | http_status |
| `issues` | `issue_remote_link_list` | `GET /rest/api/3/issue/{issueIdOrKey}/remotelink` | read | — | http_status |
| `issues` | `issue_remote_link_set` | `POST /rest/api/3/issue/{issueIdOrKey}/remotelink` | write | — | http_status |
| `issues` | `issue_remote_link_update` | `PUT /rest/api/3/issue/{issueIdOrKey}/remotelink/{linkId}` | write | — | http_status |
| `issues` | `issue_transition` | `POST /rest/api/3/issue/{issueIdOrKey}/transitions` | write | — | http_status |
| `issues` | `issue_transition_list` | `GET /rest/api/3/issue/{issueIdOrKey}/transitions` | read | — | http_status |
| `issues` | `issue_update` | `PUT /rest/api/3/issue/{issueIdOrKey}` | write | — | http_status |
| `issues` | `issue_vote_add` | `POST /rest/api/3/issue/{issueIdOrKey}/votes` | write | — | http_status |
| `issues` | `issue_vote_get` | `GET /rest/api/3/issue/{issueIdOrKey}/votes` | read | — | http_status |
| `issues` | `issue_vote_remove` | `DELETE /rest/api/3/issue/{issueIdOrKey}/votes` | write | — | http_status |
| `issues` | `issue_watcher_add` | `POST /rest/api/3/issue/{issueIdOrKey}/watchers` | write | — | http_status |
| `issues` | `issue_watcher_list` | `GET /rest/api/3/issue/{issueIdOrKey}/watchers` | read | — | http_status |
| `issues` | `issue_watcher_remove` | `DELETE /rest/api/3/issue/{issueIdOrKey}/watchers` | write | — | http_status |
| `issues` | `issue_watching_get` | `POST /rest/api/3/issue/watching` | read | — | http_status |
| `issues` | `label_list` | `GET /rest/api/3/label` | read | offset_limit | http_status |
| `issues` | `task_get` | `GET /rest/api/3/task/{taskId}` | read | — | http_status |
| `projects` | `project_archive` | `POST /rest/api/3/project/{projectIdOrKey}/archive` | write | — | http_status |
| `projects` | `project_category_create` | `POST /rest/api/3/projectCategory` | write | — | http_status |
| `projects` | `project_category_delete` | `DELETE /rest/api/3/projectCategory/{id}` | write | — | http_status |
| `projects` | `project_category_get` | `GET /rest/api/3/projectCategory/{id}` | read | — | http_status |
| `projects` | `project_category_list` | `GET /rest/api/3/projectCategory` | read | — | http_status |
| `projects` | `project_category_update` | `PUT /rest/api/3/projectCategory/{id}` | write | — | http_status |
| `projects` | `project_create` | `POST /rest/api/3/project` | write | — | http_status |
| `projects` | `project_delete` | `DELETE /rest/api/3/project/{projectIdOrKey}` | write | — | http_status |
| `projects` | `project_feature_list` | `GET /rest/api/3/project/{projectIdOrKey}/features` | read | — | http_status |
| `projects` | `project_feature_set` | `PUT /rest/api/3/project/{projectIdOrKey}/features/{featureKey}` | write | — | http_status |
| `projects` | `project_get` | `GET /rest/api/3/project/{projectIdOrKey}` | read | — | http_status |
| `projects` | `project_hierarchy_get` | `GET /rest/api/3/project/{projectId}/hierarchy` | read | — | http_status |
| `projects` | `project_key_check` | `GET /rest/api/3/projectvalidate/key` | read | — | http_status |
| `projects` | `project_key_suggest` | `GET /rest/api/3/projectvalidate/validProjectKey` | read | — | http_status |
| `projects` | `project_list` | `GET /rest/api/3/project/search` | read | offset_limit | http_status |
| `projects` | `project_name_suggest` | `GET /rest/api/3/projectvalidate/validProjectName` | read | — | http_status |
| `projects` | `project_notification_scheme_get` | `GET /rest/api/3/project/{projectKeyOrId}/notificationscheme` | read | — | http_status |
| `projects` | `project_property_delete` | `DELETE /rest/api/3/project/{projectIdOrKey}/properties/{propertyKey}` | write | — | http_status |
| `projects` | `project_property_get` | `GET /rest/api/3/project/{projectIdOrKey}/properties/{propertyKey}` | read | — | http_status |
| `projects` | `project_property_key_list` | `GET /rest/api/3/project/{projectIdOrKey}/properties` | read | — | http_status |
| `projects` | `project_property_set` | `PUT /rest/api/3/project/{projectIdOrKey}/properties/{propertyKey}` | write | — | http_status |
| `projects` | `project_role_actor_add` | `POST /rest/api/3/project/{projectIdOrKey}/role/{id}` | write | — | http_status |
| `projects` | `project_role_actor_remove` | `DELETE /rest/api/3/project/{projectIdOrKey}/role/{id}` | write | — | http_status |
| `projects` | `project_role_actor_set` | `PUT /rest/api/3/project/{projectIdOrKey}/role/{id}` | write | — | http_status |
| `projects` | `project_role_detail_list` | `GET /rest/api/3/project/{projectIdOrKey}/roledetails` | read | — | http_status |
| `projects` | `project_role_get` | `GET /rest/api/3/project/{projectIdOrKey}/role/{id}` | read | — | http_status |
| `projects` | `project_role_list` | `GET /rest/api/3/project/{projectIdOrKey}/role` | read | — | http_status |
| `projects` | `project_status_list` | `GET /rest/api/3/project/{projectIdOrKey}/statuses` | read | — | http_status |
| `projects` | `project_type_accessible_get` | `GET /rest/api/3/project/type/{projectTypeKey}/accessible` | read | — | http_status |
| `projects` | `project_type_get` | `GET /rest/api/3/project/type/{projectTypeKey}` | read | — | http_status |
| `projects` | `project_type_licensed_list` | `GET /rest/api/3/project/type/accessible` | read | — | http_status |
| `projects` | `project_type_list` | `GET /rest/api/3/project/type` | read | — | http_status |
| `projects` | `project_update` | `PUT /rest/api/3/project/{projectIdOrKey}` | write | — | http_status |
| `projects` | `role_actor_add` | `POST /rest/api/3/role/{id}/actors` | write | — | http_status |
| `projects` | `role_actor_list` | `GET /rest/api/3/role/{id}/actors` | read | — | http_status |
| `projects` | `role_actor_remove` | `DELETE /rest/api/3/role/{id}/actors` | write | — | http_status |
| `projects` | `role_create` | `POST /rest/api/3/role` | write | — | http_status |
| `projects` | `role_delete` | `DELETE /rest/api/3/role/{id}` | write | — | http_status |
| `projects` | `role_get` | `GET /rest/api/3/role/{id}` | read | — | http_status |
| `projects` | `role_list` | `GET /rest/api/3/role` | read | — | http_status |
| `projects` | `role_replace` | `PUT /rest/api/3/role/{id}` | write | — | http_status |
| `projects` | `role_update` | `POST /rest/api/3/role/{id}` | write | — | http_status |
| `referentials` | `issue_link_type_create` | `POST /rest/api/3/issueLinkType` | write | — | http_status |
| `referentials` | `issue_link_type_delete` | `DELETE /rest/api/3/issueLinkType/{issueLinkTypeId}` | write | — | http_status |
| `referentials` | `issue_link_type_get` | `GET /rest/api/3/issueLinkType/{issueLinkTypeId}` | read | — | http_status |
| `referentials` | `issue_link_type_list` | `GET /rest/api/3/issueLinkType` | read | — | http_status |
| `referentials` | `issue_link_type_update` | `PUT /rest/api/3/issueLinkType/{issueLinkTypeId}` | write | — | http_status |
| `referentials` | `issue_type_alternative_list` | `GET /rest/api/3/issuetype/{id}/alternatives` | read | — | http_status |
| `referentials` | `issue_type_create` | `POST /rest/api/3/issuetype` | write | — | http_status |
| `referentials` | `issue_type_delete` | `DELETE /rest/api/3/issuetype/{id}` | write | — | http_status |
| `referentials` | `issue_type_get` | `GET /rest/api/3/issuetype/{id}` | read | — | http_status |
| `referentials` | `issue_type_list` | `GET /rest/api/3/issuetype` | read | — | http_status |
| `referentials` | `issue_type_project_list` | `GET /rest/api/3/issuetype/project` | read | — | http_status |
| `referentials` | `issue_type_update` | `PUT /rest/api/3/issuetype/{id}` | write | — | http_status |
| `referentials` | `priority_create` | `POST /rest/api/3/priority` | write | — | http_status |
| `referentials` | `priority_default_set` | `PUT /rest/api/3/priority/default` | write | — | http_status |
| `referentials` | `priority_delete` | `DELETE /rest/api/3/priority/{id}` | write | — | http_status |
| `referentials` | `priority_get` | `GET /rest/api/3/priority/{id}` | read | — | http_status |
| `referentials` | `priority_list` | `GET /rest/api/3/priority/search` | read | offset_limit | http_status |
| `referentials` | `priority_move` | `PUT /rest/api/3/priority/move` | write | — | http_status |
| `referentials` | `priority_update` | `PUT /rest/api/3/priority/{id}` | write | — | http_status |
| `referentials` | `resolution_get` | `GET /rest/api/3/resolution/{id}` | read | — | http_status |
| `referentials` | `resolution_list` | `GET /rest/api/3/resolution/search` | read | offset_limit | http_status |
| `referentials` | `security_level_get` | `GET /rest/api/3/securitylevel/{id}` | read | — | http_status |
| `referentials` | `security_scheme_member_list` | `GET /rest/api/3/issuesecurityschemes/{issueSecuritySchemeId}/members` | read | offset_limit | http_status |
| `referentials` | `status_batch_create` | `POST /rest/api/3/statuses` | write | — | http_status |
| `referentials` | `status_batch_delete` | `DELETE /rest/api/3/statuses` | write | — | http_status |
| `referentials` | `status_batch_get` | `GET /rest/api/3/statuses` | read | — | http_status |
| `referentials` | `status_batch_update` | `PUT /rest/api/3/statuses` | write | — | http_status |
| `referentials` | `status_category_get` | `GET /rest/api/3/statuscategory/{idOrKey}` | read | — | http_status |
| `referentials` | `status_category_list` | `GET /rest/api/3/statuscategory` | read | — | http_status |
| `referentials` | `status_get` | `GET /rest/api/3/status/{idOrName}` | read | — | http_status |
| `referentials` | `status_issue_type_usage_list` | `GET /rest/api/3/statuses/{statusId}/project/{projectId}/issueTypeUsages` | read | page_token | http_status |
| `referentials` | `status_list` | `GET /rest/api/3/status` | read | — | http_status |
| `referentials` | `status_name_batch_get` | `GET /rest/api/3/statuses/byNames` | read | — | http_status |
| `referentials` | `status_project_usage_list` | `GET /rest/api/3/statuses/{statusId}/projectUsages` | read | page_token | http_status |
| `referentials` | `status_search` | `GET /rest/api/3/statuses/search` | read | offset_limit | http_status |
| `referentials` | `status_workflow_usage_list` | `GET /rest/api/3/statuses/{statusId}/workflowUsages` | read | page_token | http_status |
| `search` | `filter_column_list` | `GET /rest/api/3/filter/{id}/columns` | read | — | http_status |
| `search` | `filter_column_reset` | `DELETE /rest/api/3/filter/{id}/columns` | write | — | http_status |
| `search` | `filter_create` | `POST /rest/api/3/filter` | write | — | http_status |
| `search` | `filter_default_share_scope_get` | `GET /rest/api/3/filter/defaultShareScope` | read | — | http_status |
| `search` | `filter_default_share_scope_set` | `PUT /rest/api/3/filter/defaultShareScope` | write | — | http_status |
| `search` | `filter_delete` | `DELETE /rest/api/3/filter/{id}` | write | — | http_status |
| `search` | `filter_favourite_add` | `PUT /rest/api/3/filter/{id}/favourite` | write | — | http_status |
| `search` | `filter_favourite_list` | `GET /rest/api/3/filter/favourite` | read | — | http_status |
| `search` | `filter_favourite_remove` | `DELETE /rest/api/3/filter/{id}/favourite` | write | — | http_status |
| `search` | `filter_get` | `GET /rest/api/3/filter/{id}` | read | — | http_status |
| `search` | `filter_mine_list` | `GET /rest/api/3/filter/my` | read | — | http_status |
| `search` | `filter_permission_create` | `POST /rest/api/3/filter/{id}/permission` | write | — | http_status |
| `search` | `filter_permission_delete` | `DELETE /rest/api/3/filter/{id}/permission/{permissionId}` | write | — | http_status |
| `search` | `filter_permission_get` | `GET /rest/api/3/filter/{id}/permission/{permissionId}` | read | — | http_status |
| `search` | `filter_permission_list` | `GET /rest/api/3/filter/{id}/permission` | read | — | http_status |
| `search` | `filter_search` | `GET /rest/api/3/filter/search` | read | offset_limit | http_status |
| `search` | `filter_update` | `PUT /rest/api/3/filter/{id}` | write | — | http_status |
| `search` | `issue_count` | `POST /rest/api/3/search/approximate-count` | read | — | http_status |
| `search` | `issue_search` | `POST /rest/api/3/search/jql` | read | body_cursor | http_status |
| `search` | `issue_search_get` | `GET /rest/api/3/search/jql` | read | page_token | http_status |
| `search` | `issue_suggest` | `GET /rest/api/3/issue/picker` | read | — | http_status |
| `search` | `jql_match` | `POST /rest/api/3/jql/match` | read | — | http_status |
| `search` | `jql_parse` | `POST /rest/api/3/jql/parse` | read | — | http_status |
| `search` | `jql_reference_get` | `GET /rest/api/3/jql/autocompletedata` | read | — | http_status |
| `search` | `jql_reference_search` | `POST /rest/api/3/jql/autocompletedata` | read | — | http_status |
| `search` | `jql_suggestion_list` | `GET /rest/api/3/jql/autocompletedata/suggestions` | read | — | http_status |
| `search` | `jql_user_convert` | `POST /rest/api/3/jql/pdcleaner` | read | — | http_status |
| `users` | `group_create` | `POST /rest/api/3/group` | write | — | http_status |
| `users` | `group_delete` | `DELETE /rest/api/3/group` | write | — | http_status |
| `users` | `group_list` | `GET /rest/api/3/group/bulk` | read | offset_limit | http_status |
| `users` | `group_member_add` | `POST /rest/api/3/group/user` | write | — | http_status |
| `users` | `group_member_list` | `GET /rest/api/3/group/member` | read | offset_limit | http_status |
| `users` | `group_member_remove` | `DELETE /rest/api/3/group/user` | write | — | http_status |
| `users` | `group_search` | `GET /rest/api/3/groups/picker` | read | — | http_status |
| `users` | `my_locale_get` | `GET /rest/api/3/mypreferences/locale` | read | — | http_status |
| `users` | `my_permission_list` | `GET /rest/api/3/mypermissions` | read | — | http_status |
| `users` | `my_preference_delete` | `DELETE /rest/api/3/mypreferences` | write | — | http_status |
| `users` | `my_preference_get` | `GET /rest/api/3/mypreferences` | read | — | http_status |
| `users` | `my_preference_set` | `PUT /rest/api/3/mypreferences` | write | — | http_status |
| `users` | `permission_check` | `POST /rest/api/3/permissions/check` | read | — | http_status |
| `users` | `permission_list` | `GET /rest/api/3/permissions` | read | — | http_status |
| `users` | `permission_project_list` | `POST /rest/api/3/permissions/project` | read | — | http_status |
| `users` | `server_info_get` | `GET /rest/api/3/serverInfo` | read | — | http_status |
| `users` | `user_assignable_project_search` | `GET /rest/api/3/user/assignable/multiProjectSearch` | read | — | http_status |
| `users` | `user_assignable_search` | `GET /rest/api/3/user/assignable/search` | read | — | http_status |
| `users` | `user_browse_search` | `GET /rest/api/3/user/viewissue/search` | read | — | http_status |
| `users` | `user_column_list` | `GET /rest/api/3/user/columns` | read | — | http_status |
| `users` | `user_column_reset` | `DELETE /rest/api/3/user/columns` | write | — | http_status |
| `users` | `user_create` | `POST /rest/api/3/user` | write | — | http_status |
| `users` | `user_default_list` | `GET /rest/api/3/users` | read | offset_limit | http_status |
| `users` | `user_delete` | `DELETE /rest/api/3/user` | write | — | http_status |
| `users` | `user_get` | `GET /rest/api/3/user` | read | — | http_status |
| `users` | `user_group_list` | `GET /rest/api/3/user/groups` | read | — | http_status |
| `users` | `user_group_search` | `GET /rest/api/3/groupuserpicker` | read | — | http_status |
| `users` | `user_list` | `GET /rest/api/3/users/search` | read | offset_limit | http_status |
| `users` | `user_permission_search` | `GET /rest/api/3/user/permission/search` | read | — | http_status |
| `users` | `user_query` | `GET /rest/api/3/user/search/query` | read | offset_limit | http_status |
| `users` | `user_query_key_list` | `GET /rest/api/3/user/search/query/key` | read | offset_limit | http_status |
| `users` | `user_search` | `GET /rest/api/3/user/search` | read | — | http_status |
| `users` | `user_suggest` | `GET /rest/api/3/user/picker` | read | — | http_status |
| `versions` | `component_create` | `POST /rest/api/3/component` | write | — | http_status |
| `versions` | `component_delete` | `DELETE /rest/api/3/component/{id}` | write | — | http_status |
| `versions` | `component_get` | `GET /rest/api/3/component/{id}` | read | — | http_status |
| `versions` | `component_issue_count_get` | `GET /rest/api/3/component/{id}/relatedIssueCounts` | read | — | http_status |
| `versions` | `component_list` | `GET /rest/api/3/component` | read | offset_limit | http_status |
| `versions` | `component_update` | `PUT /rest/api/3/component/{id}` | write | — | http_status |
| `versions` | `project_component_list` | `GET /rest/api/3/project/{projectIdOrKey}/components` | read | — | http_status |
| `versions` | `project_component_page_list` | `GET /rest/api/3/project/{projectIdOrKey}/component` | read | offset_limit | http_status |
| `versions` | `project_version_list` | `GET /rest/api/3/project/{projectIdOrKey}/versions` | read | — | http_status |
| `versions` | `project_version_page_list` | `GET /rest/api/3/project/{projectIdOrKey}/version` | read | offset_limit | http_status |
| `versions` | `version_create` | `POST /rest/api/3/version` | write | — | http_status |
| `versions` | `version_get` | `GET /rest/api/3/version/{id}` | read | — | http_status |
| `versions` | `version_issue_count_get` | `GET /rest/api/3/version/{id}/relatedIssueCounts` | read | — | http_status |
| `versions` | `version_merge` | `PUT /rest/api/3/version/{id}/mergeto/{moveIssuesTo}` | write | — | http_status |
| `versions` | `version_move` | `POST /rest/api/3/version/{id}/move` | write | — | http_status |
| `versions` | `version_related_work_create` | `POST /rest/api/3/version/{id}/relatedwork` | write | — | http_status |
| `versions` | `version_related_work_delete` | `DELETE /rest/api/3/version/{versionId}/relatedwork/{relatedWorkId}` | write | — | http_status |
| `versions` | `version_related_work_list` | `GET /rest/api/3/version/{id}/relatedwork` | read | — | http_status |
| `versions` | `version_related_work_update` | `PUT /rest/api/3/version/{id}/relatedwork` | write | — | http_status |
| `versions` | `version_replace` | `POST /rest/api/3/version/{id}/removeAndSwap` | write | — | http_status |
| `versions` | `version_unresolved_count_get` | `GET /rest/api/3/version/{id}/unresolvedIssueCount` | read | — | http_status |
| `versions` | `version_update` | `PUT /rest/api/3/version/{id}` | write | — | http_status |
| `worklogs` | `time_tracking_provider_get` | `GET /rest/api/3/configuration/timetracking` | read | — | http_status |
| `worklogs` | `time_tracking_provider_list` | `GET /rest/api/3/configuration/timetracking/list` | read | — | http_status |
| `worklogs` | `time_tracking_provider_set` | `PUT /rest/api/3/configuration/timetracking` | write | — | http_status |
| `worklogs` | `time_tracking_settings_get` | `GET /rest/api/3/configuration/timetracking/options` | read | — | http_status |
| `worklogs` | `time_tracking_settings_update` | `PUT /rest/api/3/configuration/timetracking/options` | write | — | http_status |
| `worklogs` | `worklog_batch_get` | `POST /rest/api/3/worklog/list` | read | — | http_status |
| `worklogs` | `worklog_create` | `POST /rest/api/3/issue/{issueIdOrKey}/worklog` | write | — | http_status |
| `worklogs` | `worklog_delete` | `DELETE /rest/api/3/issue/{issueIdOrKey}/worklog/{id}` | write | — | http_status |
| `worklogs` | `worklog_deleted_list` | `GET /rest/api/3/worklog/deleted` | read | — | http_status |
| `worklogs` | `worklog_get` | `GET /rest/api/3/issue/{issueIdOrKey}/worklog/{id}` | read | — | http_status |
| `worklogs` | `worklog_list` | `GET /rest/api/3/issue/{issueIdOrKey}/worklog` | read | offset_limit | http_status |
| `worklogs` | `worklog_update` | `PUT /rest/api/3/issue/{issueIdOrKey}/worklog/{id}` | write | — | http_status |
| `worklogs` | `worklog_updated_list` | `GET /rest/api/3/worklog/updated` | read | — | http_status |

Écrites à la main et gardées : `attachment_download`, `attachment_thumbnail_download`, `issue_attachment_upload`, `issue_changes`, `user_whoami`.

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `DELETE /rest/api/3/dashboard/{dashboardId}/gadget/{gadgetId}` | expérimentale : l'éditeur la modifie sans préavis | réglages |
| `DELETE /rest/api/3/dashboard/{id}` | expérimentale : l'éditeur la modifie sans préavis | réglages |
| `DELETE /rest/api/3/issue/{issueIdOrKey}/worklog` | expérimentale : l'éditeur la modifie sans préavis | réglages |
| `DELETE /rest/api/3/resolution/{id}` | expérimentale : l'éditeur la modifie sans préavis | réglages |
| `DELETE /rest/api/3/version/{id}` | dépréciée par la spécification | automatique |
| `GET /rest/api/3/attachment/content/{id}` | écrite à la main (contenu demandé sans redirection) : attachment_download | réglages |
| `GET /rest/api/3/attachment/thumbnail/{id}` | écrite à la main (contenu demandé sans redirection) : attachment_thumbnail_download | réglages |
| `GET /rest/api/3/attachment/{id}/expand/human` | expérimentale : l'éditeur la modifie sans préavis | réglages |
| `GET /rest/api/3/attachment/{id}/expand/raw` | expérimentale : l'éditeur la modifie sans préavis | réglages |
| `GET /rest/api/3/dashboard/gadgets` | expérimentale : l'éditeur la modifie sans préavis | réglages |
| `GET /rest/api/3/dashboard/{dashboardId}/gadget` | expérimentale : l'éditeur la modifie sans préavis | réglages |
| `GET /rest/api/3/events` | expérimentale : l'éditeur la modifie sans préavis | réglages |
| `GET /rest/api/3/field/{fieldId}/association/project` | expérimentale : l'éditeur la modifie sans préavis | réglages |
| `GET /rest/api/3/field/{fieldId}/context/defaultValue` | dépréciée par la spécification | automatique |
| `GET /rest/api/3/field/{fieldId}/context/defaultValues` | expérimentale : l'éditeur la modifie sans préavis | réglages |
| `GET /rest/api/3/field/{fieldId}/contexts` | dépréciée par la spécification | automatique |
| `GET /rest/api/3/group` | dépréciée par la spécification | automatique |
| `GET /rest/api/3/invalid-jqls-access-log` | expérimentale : l'éditeur la modifie sans préavis | réglages |
| `GET /rest/api/3/issue/createmeta` | dépréciée par la spécification | automatique |
| `GET /rest/api/3/issue/limit/adf/report` | expérimentale : l'éditeur la modifie sans préavis | réglages |
| `GET /rest/api/3/issue/limit/report` | expérimentale : l'éditeur la modifie sans préavis | réglages |
| `GET /rest/api/3/myself` | écrite à la main : user_whoami | réglages |
| `GET /rest/api/3/priority` | dépréciée par la spécification | automatique |
| `GET /rest/api/3/project` | dépréciée par la spécification | automatique |
| `GET /rest/api/3/project/recent` | expérimentale : l'éditeur la modifie sans préavis | réglages |
| `GET /rest/api/3/projects/fields` | expérimentale : l'éditeur la modifie sans préavis | réglages |
| `GET /rest/api/3/resolution` | dépréciée par la spécification | automatique |
| `GET /rest/api/3/search` | dépréciée par la spécification | automatique |
| `GET /rest/api/3/user/bulk` | expérimentale : l'éditeur la modifie sans préavis | réglages |
| `GET /rest/api/3/user/bulk/migration` | expérimentale : l'éditeur la modifie sans préavis | réglages |
| `GET /rest/api/3/user/email` | réservée aux applications approuvées par Atlassian | réglages |
| `GET /rest/api/3/user/email/bulk` | réservée aux applications approuvées par Atlassian | réglages |
| `POST /rest/api/3/dashboard` | expérimentale : l'éditeur la modifie sans préavis | réglages |
| `POST /rest/api/3/dashboard/{dashboardId}/gadget` | expérimentale : l'éditeur la modifie sans préavis | réglages |
| `POST /rest/api/3/dashboard/{id}/copy` | expérimentale : l'éditeur la modifie sans préavis | réglages |
| `POST /rest/api/3/issue/archive` | expérimentale : l'éditeur la modifie sans préavis | réglages |
| `POST /rest/api/3/issue/{issueIdOrKey}/attachments` | écrite à la main (en-tête X-Atlassian-Token exigé) : issue_attachment_upload | réglages |
| `POST /rest/api/3/issue/{issueIdOrKey}/worklog/move` | expérimentale : l'éditeur la modifie sans préavis | réglages |
| `POST /rest/api/3/issuetype/{id}/avatar2` | image envoyée brute dans le corps, avatar | réglages |
| `POST /rest/api/3/jql/sanitize` | expérimentale : l'éditeur la modifie sans préavis | réglages |
| `POST /rest/api/3/project/{projectIdOrKey}/delete` | expérimentale : l'éditeur la modifie sans préavis | réglages |
| `POST /rest/api/3/project/{projectIdOrKey}/restore` | expérimentale : l'éditeur la modifie sans préavis | réglages |
| `POST /rest/api/3/resolution` | expérimentale : l'éditeur la modifie sans préavis | réglages |
| `POST /rest/api/3/search` | dépréciée par la spécification | automatique |
| `POST /rest/api/3/task/{taskId}/cancel` | expérimentale : l'éditeur la modifie sans préavis | réglages |
| `PUT /rest/api/3/dashboard/bulk/edit` | expérimentale : l'éditeur la modifie sans préavis | réglages |
| `PUT /rest/api/3/dashboard/{dashboardId}/gadget/{gadgetId}` | expérimentale : l'éditeur la modifie sans préavis | réglages |
| `PUT /rest/api/3/dashboard/{id}` | expérimentale : l'éditeur la modifie sans préavis | réglages |
| `PUT /rest/api/3/field/{fieldId}/context/defaultValue` | dépréciée par la spécification | automatique |
| `PUT /rest/api/3/field/{fieldId}/context/defaultValues` | expérimentale : l'éditeur la modifie sans préavis | réglages |
| `PUT /rest/api/3/filter/{id}/columns` | colonnes d'affichage envoyées en formulaire ou multipart | réglages |
| `PUT /rest/api/3/filter/{id}/owner` | expérimentale : l'éditeur la modifie sans préavis | réglages |
| `PUT /rest/api/3/issue/archive` | expérimentale : l'éditeur la modifie sans préavis | réglages |
| `PUT /rest/api/3/issue/unarchive` | expérimentale : l'éditeur la modifie sans préavis | réglages |
| `PUT /rest/api/3/issues/archive/export` | expérimentale : l'éditeur la modifie sans préavis | réglages |
| `PUT /rest/api/3/mypreferences/locale` | dépréciée par la spécification | automatique |
| `PUT /rest/api/3/resolution/default` | expérimentale : l'éditeur la modifie sans préavis | réglages |
| `PUT /rest/api/3/resolution/move` | expérimentale : l'éditeur la modifie sans préavis | réglages |
| `PUT /rest/api/3/resolution/{id}` | expérimentale : l'éditeur la modifie sans préavis | réglages |
| `PUT /rest/api/3/user/columns` | colonnes d'affichage envoyées en formulaire ou multipart | réglages |

Hors du périmètre retenu (`[scope]` des réglages), par raison :

| Raison | Opérations |
| :--- | ---: |
| administration du site (écrans, processus, schémas de droits et de notifications, avatars) ou réservé aux applications Connect et Forge | 306 |

## Écarts depuis la génération précédente

Version `0.1.1` (spécification `1001.0.0-SNAPSHOT-3cc65813f68b3babcf3710fb6b80844f6193af74`) : ajouts ou modifications compatibles.
* Ajoutées : `attachment_delete`, `attachment_get`, `attachment_settings_get`, `changelog_batch_list`, `comment_batch_get`, `comment_create`, `comment_delete`, `comment_get`, `comment_list`, `comment_update`, `component_create`, `component_delete`, `component_get`, `component_issue_count_get`, `component_list`, `component_update`, `dashboard_get`, `dashboard_item_property_delete`, `dashboard_item_property_get`, `dashboard_item_property_key_list`, `dashboard_item_property_set`, `dashboard_list`, `dashboard_search`, `field_context_create`, `field_context_delete`, `field_context_issue_type_add`, `field_context_issue_type_list`, `field_context_issue_type_remove`, `field_context_list`, `field_context_match`, `field_context_option_create`, `field_context_option_delete`, `field_context_option_list`, `field_context_option_move`, `field_context_option_replace`, `field_context_option_update`, `field_context_project_add`, `field_context_project_list`, `field_context_project_remove`, `field_context_update`, `field_create`, `field_delete`, `field_list`, `field_option_get`, `field_restore`, `field_search`, `field_trash`, `field_trashed_list`, `field_update`, `filter_column_list`, `filter_column_reset`, `filter_create`, `filter_default_share_scope_get`, `filter_default_share_scope_set`, `filter_delete`, `filter_favourite_add`, `filter_favourite_list`, `filter_favourite_remove`, `filter_get`, `filter_mine_list`, `filter_permission_create`, `filter_permission_delete`, `filter_permission_get`, `filter_permission_list`, `filter_search`, `filter_update`, `group_create`, `group_delete`, `group_list`, `group_member_add`, `group_member_list`, `group_member_remove`, `group_search`, `issue_assignee_set`, `issue_batch_get`, `issue_bulk_create`, `issue_bulk_delete`, `issue_bulk_edit`, `issue_bulk_editable_field_list`, `issue_bulk_move`, `issue_bulk_operation_get`, `issue_bulk_transition`, `issue_bulk_transition_list`, `issue_bulk_unwatch`, `issue_bulk_watch`, `issue_changelog_batch_get`, `issue_changelog_list`, `issue_count`, `issue_create`, `issue_create_field_list`, `issue_create_type_list`, `issue_delete`, `issue_edit_field_list`, `issue_get`, `issue_link_create`, `issue_link_delete`, `issue_link_get`, `issue_link_type_create`, `issue_link_type_delete`, `issue_link_type_get`, `issue_link_type_list`, `issue_link_type_update`, `issue_notify`, `issue_property_batch_delete`, `issue_property_batch_set`, `issue_property_bulk_set`, `issue_property_delete`, `issue_property_get`, `issue_property_key_list`, `issue_property_multi_set`, `issue_property_set`, `issue_remote_link_delete`, `issue_remote_link_get`, `issue_remote_link_global_delete`, `issue_remote_link_list`, `issue_remote_link_set`, `issue_remote_link_update`, `issue_search`, `issue_search_get`, `issue_suggest`, `issue_transition`, `issue_transition_list`, `issue_type_alternative_list`, `issue_type_create`, `issue_type_delete`, `issue_type_get`, `issue_type_list`, `issue_type_project_list`, `issue_type_update`, `issue_update`, `issue_vote_add`, `issue_vote_get`, `issue_vote_remove`, `issue_watcher_add`, `issue_watcher_list`, `issue_watcher_remove`, `issue_watching_get`, `jql_match`, `jql_parse`, `jql_reference_get`, `jql_reference_search`, `jql_suggestion_list`, `jql_user_convert`, `label_list`, `my_locale_get`, `my_permission_list`, `my_preference_delete`, `my_preference_get`, `my_preference_set`, `permission_check`, `permission_list`, `permission_project_list`, `priority_create`, `priority_default_set`, `priority_delete`, `priority_get`, `priority_list`, `priority_move`, `priority_update`, `project_archive`, `project_category_create`, `project_category_delete`, `project_category_get`, `project_category_list`, `project_category_update`, `project_component_list`, `project_component_page_list`, `project_create`, `project_delete`, `project_feature_list`, `project_feature_set`, `project_get`, `project_hierarchy_get`, `project_key_check`, `project_key_suggest`, `project_list`, `project_name_suggest`, `project_notification_scheme_get`, `project_property_delete`, `project_property_get`, `project_property_key_list`, `project_property_set`, `project_role_actor_add`, `project_role_actor_remove`, `project_role_actor_set`, `project_role_detail_list`, `project_role_get`, `project_role_list`, `project_status_list`, `project_type_accessible_get`, `project_type_get`, `project_type_licensed_list`, `project_type_list`, `project_update`, `project_version_list`, `project_version_page_list`, `resolution_get`, `resolution_list`, `role_actor_add`, `role_actor_list`, `role_actor_remove`, `role_create`, `role_delete`, `role_get`, `role_list`, `role_replace`, `role_update`, `security_level_get`, `security_scheme_member_list`, `server_info_get`, `status_batch_create`, `status_batch_delete`, `status_batch_get`, `status_batch_update`, `status_category_get`, `status_category_list`, `status_get`, `status_issue_type_usage_list`, `status_list`, `status_name_batch_get`, `status_project_usage_list`, `status_search`, `status_workflow_usage_list`, `task_get`, `time_tracking_provider_get`, `time_tracking_provider_list`, `time_tracking_provider_set`, `time_tracking_settings_get`, `time_tracking_settings_update`, `user_assignable_project_search`, `user_assignable_search`, `user_browse_search`, `user_column_list`, `user_column_reset`, `user_create`, `user_default_list`, `user_delete`, `user_get`, `user_group_list`, `user_group_search`, `user_list`, `user_permission_search`, `user_query`, `user_query_key_list`, `user_search`, `user_suggest`, `version_create`, `version_get`, `version_issue_count_get`, `version_merge`, `version_move`, `version_related_work_create`, `version_related_work_delete`, `version_related_work_list`, `version_related_work_update`, `version_replace`, `version_unresolved_count_get`, `version_update`, `worklog_batch_get`, `worklog_create`, `worklog_delete`, `worklog_deleted_list`, `worklog_get`, `worklog_list`, `worklog_update`, `worklog_updated_list`

## Points à relire

- [x] `auth` : moyens basic, oauth2_code : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai user_whoami ; « qui suis-je » user_whoami
- [x] `cases` : changelog_batch_list : exemple de réponse d'une autre forme que le schéma : réponse synthétisée ; comment_list : exemple de réponse d'une autre forme que le schéma : réponse synthétisée ; component_list : exemple de réponse d'une autre forme que le schéma : réponse synthétisée ; dashboard_item_property_key_list : exemple de réponse d'une autre forme que le schéma : réponse synthétisée ; dashboard_list : exemple de réponse d'une autre forme que le schéma : réponse synthétisée ; dashboard_search : exemple de réponse d'une autre forme que le schéma : réponse synthétisée ; field_context_issue_type_list : exemple de réponse d'une autre forme que le schéma : réponse synthétisée ; field_context_list : exemple de réponse d'une autre forme que le schéma : réponse synthétisée ; field_context_match : exemple de réponse d'une autre forme que le schéma : réponse synthétisée ; field_context_option_list : exemple de réponse d'une autre forme que le schéma : réponse synthétisée ; field_context_project_list : exemple de réponse d'une autre forme que le schéma : réponse synthétisée ; field_search : exemple de réponse d'une autre forme que le schéma : réponse synthétisée ; field_trashed_list : exemple de réponse d'une autre forme que le schéma : réponse synthétisée ; filter_search : exemple de réponse d'une autre forme que le schéma : réponse synthétisée ; group_list : exemple de réponse d'une autre forme que le schéma : réponse synthétisée ; group_list : exemple du paramètre groupId contraire à son schéma, écarté ; group_member_list : exemple de réponse d'une autre forme que le schéma : réponse synthétisée ; issue_changelog_list : exemple de réponse d'une autre forme que le schéma : réponse synthétisée ; issue_create_field_list : exemple de réponse d'une autre forme que le schéma : réponse synthétisée ; issue_create_type_list : exemple de réponse d'une autre forme que le schéma : réponse synthétisée ; issue_link_type_list : exemple de réponse d'une autre forme que le schéma : réponse synthétisée ; issue_property_batch_delete : entrées du cas fixées par les réglages (current_value) ; issue_property_key_list : exemple de réponse d'une autre forme que le schéma : réponse synthétisée ; issue_search : exemple de réponse d'une autre forme que le schéma : réponse synthétisée ; issue_search_get : exemple de réponse d'une autre forme que le schéma : réponse synthétisée ; jql_match : exemple de réponse d'une autre forme que le schéma : réponse synthétisée ; jql_parse : exemple de réponse d'une autre forme que le schéma : réponse synthétisée ; jql_suggestion_list : exemple de réponse d'une autre forme que le schéma : réponse synthétisée ; label_list : exemple de réponse d'une autre forme que le schéma : réponse synthétisée ; priority_list : exemple de réponse d'une autre forme que le schéma : réponse synthétisée ; project_component_page_list : exemple de réponse d'une autre forme que le schéma : réponse synthétisée ; project_feature_list : exemple de réponse d'une autre forme que le schéma : réponse synthétisée ; project_list : exemple de réponse d'une autre forme que le schéma : réponse synthétisée ; project_property_key_list : exemple de réponse d'une autre forme que le schéma : réponse synthétisée ; project_version_page_list : exemple de réponse d'une autre forme que le schéma : réponse synthétisée ; resolution_list : exemple de réponse d'une autre forme que le schéma : réponse synthétisée ; security_scheme_member_list : exemple de réponse d'une autre forme que le schéma : réponse synthétisée ; status_issue_type_usage_list : exemple de réponse d'une autre forme que le schéma : réponse synthétisée ; status_project_usage_list : exemple de réponse d'une autre forme que le schéma : réponse synthétisée ; status_search : exemple de réponse d'une autre forme que le schéma : réponse synthétisée ; status_workflow_usage_list : exemple de réponse d'une autre forme que le schéma : réponse synthétisée ; worklog_list : exemple de réponse d'une autre forme que le schéma : réponse synthétisée
- [x] `effects` : POST /rest/api/3/changelog/bulkfetch : effet read imposé par les réglages ; POST /rest/api/3/comment/list : effet read imposé par les réglages ; POST /rest/api/3/field/{fieldId}/context/mapping : effet read imposé par les réglages ; POST /rest/api/3/issue/bulkfetch : effet read imposé par les réglages ; POST /rest/api/3/issue/watching : effet read imposé par les réglages ; POST /rest/api/3/issue/{issueIdOrKey}/changelog/list : effet read imposé par les réglages ; POST /rest/api/3/jql/autocompletedata : effet read imposé par les réglages ; POST /rest/api/3/jql/match : effet read imposé par les réglages ; POST /rest/api/3/jql/parse : effet read imposé par les réglages ; POST /rest/api/3/jql/pdcleaner : effet read imposé par les réglages ; POST /rest/api/3/permissions/check : effet read imposé par les réglages ; POST /rest/api/3/permissions/project : effet read imposé par les réglages ; POST /rest/api/3/search/approximate-count : effet read imposé par les réglages ; POST /rest/api/3/search/jql : effet read imposé par les réglages ; POST /rest/api/3/worklog/list : effet read imposé par les réglages
- [x] `excluded` : exclusions automatiques à confirmer (ou opérations à écrire à la main) : DELETE /rest/api/3/version/{id}, GET /rest/api/3/field/{fieldId}/context/defaultValue, GET /rest/api/3/field/{fieldId}/contexts, GET /rest/api/3/group, GET /rest/api/3/issue/createmeta, GET /rest/api/3/priority, GET /rest/api/3/project, GET /rest/api/3/resolution, GET /rest/api/3/search, POST /rest/api/3/search, PUT /rest/api/3/field/{fieldId}/context/defaultValue, PUT /rest/api/3/mypreferences/locale
- [x] `i18n` : clés lyxal_i18n connect.jira.name, connect.jira.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : comment_create.properties[] : objet de plus de 1 niveaux, taille sérialisée bornée ; comment_update.properties[] : objet de plus de 1 niveaux, taille sérialisée bornée ; field_context_match.mappings[] : objet de plus de 1 niveaux, taille sérialisée bornée ; field_context_option_create.options[] : objet de plus de 1 niveaux, taille sérialisée bornée ; field_context_option_update.options[] : objet de plus de 1 niveaux, taille sérialisée bornée ; filter_create.edit_permissions[] : objet de plus de 1 niveaux, taille sérialisée bornée ; filter_create.jql : longueur admise 20000 (réglages [inputs.text_lengths]) ; filter_create.share_permissions[] : objet de plus de 1 niveaux, taille sérialisée bornée ; filter_update.edit_permissions[] : objet de plus de 1 niveaux, taille sérialisée bornée ; filter_update.jql : longueur admise 20000 (réglages [inputs.text_lengths]) ; filter_update.share_permissions[] : objet de plus de 1 niveaux, taille sérialisée bornée ; issue_bulk_create.issue_updates[] : objet de plus de 1 niveaux, taille sérialisée bornée ; issue_bulk_edit.edited_fields_input.cascadingSelectFields[] : objet de plus de 1 niveaux, taille sérialisée bornée ; issue_bulk_edit.edited_fields_input.clearableNumberFields[] : objet de plus de 1 niveaux, taille sérialisée bornée ; issue_bulk_edit.edited_fields_input.colorFields[] : objet de plus de 1 niveaux, taille sérialisée bornée ; issue_bulk_edit.edited_fields_input.datePickerFields[] : objet de plus de 1 niveaux, taille sérialisée bornée ; issue_bulk_edit.edited_fields_input.dateTimePickerFields[] : objet de plus de 1 niveaux, taille sérialisée bornée ; issue_bulk_edit.edited_fields_input.issueType : objet de plus de 1 niveaux, taille sérialisée bornée ; issue_bulk_edit.edited_fields_input.labelsFields[] : objet de plus de 1 niveaux, taille sérialisée bornée ; issue_bulk_edit.edited_fields_input.multipleGroupPickerFields[] : objet de plus de 1 niveaux, taille sérialisée bornée ; issue_bulk_edit.edited_fields_input.multipleSelectClearableUserPickerFields[] : objet de plus de 1 niveaux, taille sérialisée bornée ; issue_bulk_edit.edited_fields_input.multipleSelectFields[] : objet de plus de 1 niveaux, taille sérialisée bornée ; issue_bulk_edit.edited_fields_input.multipleVersionPickerFields[] : objet de plus de 1 niveaux, taille sérialisée bornée ; issue_bulk_edit.edited_fields_input.multiselectComponents : objet de plus de 1 niveaux, taille sérialisée bornée ; issue_bulk_edit.edited_fields_input.originalEstimateField : objet de plus de 1 niveaux, taille sérialisée bornée ; issue_bulk_edit.edited_fields_input.priority : objet de plus de 1 niveaux, taille sérialisée bornée ; issue_bulk_edit.edited_fields_input.richTextFields[] : objet de plus de 1 niveaux, taille sérialisée bornée ; issue_bulk_edit.edited_fields_input.singleGroupPickerFields[] : objet de plus de 1 niveaux, taille sérialisée bornée ; issue_bulk_edit.edited_fields_input.singleLineTextFields[] : objet de plus de 1 niveaux, taille sérialisée bornée ; issue_bulk_edit.edited_fields_input.singleSelectClearableUserPickerFields[] : objet de plus de 1 niveaux, taille sérialisée bornée ; issue_bulk_edit.edited_fields_input.singleSelectFields[] : objet de plus de 1 niveaux, taille sérialisée bornée ; issue_bulk_edit.edited_fields_input.singleVersionPickerFields[] : objet de plus de 1 niveaux, taille sérialisée bornée ; issue_bulk_edit.edited_fields_input.status : objet de plus de 1 niveaux, taille sérialisée bornée ; issue_bulk_edit.edited_fields_input.timeTrackingField : objet de plus de 1 niveaux, taille sérialisée bornée ; issue_bulk_edit.edited_fields_input.urlFields[] : objet de plus de 1 niveaux, taille sérialisée bornée ; issue_bulk_transition.bulk_transition_inputs[] : objet de plus de 1 niveaux, taille sérialisée bornée ; issue_count.jql : longueur admise 20000 (réglages [inputs.text_lengths]) ; issue_create.history_metadata.actor : objet de plus de 1 niveaux, taille sérialisée bornée ; issue_create.history_metadata.cause : objet de plus de 1 niveaux, taille sérialisée bornée ; issue_create.history_metadata.generator : objet de plus de 1 niveaux, taille sérialisée bornée ; issue_create.properties[] : objet de plus de 1 niveaux, taille sérialisée bornée ; issue_link_create.comment.properties[] : objet de plus de 1 niveaux, taille sérialisée bornée ; issue_link_create.comment.visibility : objet de plus de 1 niveaux, taille sérialisée bornée ; issue_notify.restrict.groups[] : objet de plus de 1 niveaux, taille sérialisée bornée ; issue_notify.restrict.permissions[] : objet de plus de 1 niveaux, taille sérialisée bornée ; issue_notify.to.groups[] : objet de plus de 1 niveaux, taille sérialisée bornée ; issue_notify.to.users[] : objet de plus de 1 niveaux, taille sérialisée bornée ; issue_property_multi_set.issues[] : objet de plus de 1 niveaux, taille sérialisée bornée ; issue_remote_link_set.object.icon : objet de plus de 1 niveaux, taille sérialisée bornée ; issue_remote_link_set.object.status : objet de plus de 1 niveaux, taille sérialisée bornée ; issue_remote_link_update.object.icon : objet de plus de 1 niveaux, taille sérialisée bornée ; issue_remote_link_update.object.status : objet de plus de 1 niveaux, taille sérialisée bornée ; issue_search.jql : longueur admise 20000 (réglages [inputs.text_lengths]) ; issue_transition.history_metadata.actor : objet de plus de 1 niveaux, taille sérialisée bornée ; issue_transition.history_metadata.cause : objet de plus de 1 niveaux, taille sérialisée bornée ; issue_transition.history_metadata.generator : objet de plus de 1 niveaux, taille sérialisée bornée ; issue_transition.properties[] : objet de plus de 1 niveaux, taille sérialisée bornée ; issue_update.history_metadata.actor : objet de plus de 1 niveaux, taille sérialisée bornée ; issue_update.history_metadata.cause : objet de plus de 1 niveaux, taille sérialisée bornée ; issue_update.history_metadata.generator : objet de plus de 1 niveaux, taille sérialisée bornée ; issue_update.properties[] : objet de plus de 1 niveaux, taille sérialisée bornée ; permission_check.project_permissions[] : objet de plus de 1 niveaux, taille sérialisée bornée ; status_batch_create.scope.project : objet de plus de 1 niveaux, taille sérialisée bornée ; status_batch_create.statuses[] : objet de plus de 1 niveaux, taille sérialisée bornée ; status_batch_update.statuses[] : objet de plus de 1 niveaux, taille sérialisée bornée ; version_replace.custom_field_replacement_list[] : objet de plus de 1 niveaux, taille sérialisée bornée ; worklog_create.properties[] : objet de plus de 1 niveaux, taille sérialisée bornée ; worklog_create.started : format date-time écarté (réglages [inputs] plain) ; worklog_update.properties[] : objet de plus de 1 niveaux, taille sérialisée bornée ; worklog_update.started : format date-time écarté (réglages [inputs] plain)
- [x] `license` : licence de la spécification : Apache-2.0
- [x] `output` : 10 succès dont la description ne dit pas le contenu, rendus tels quels sauf une page HTML (output.format any) : field_context_option_replace, field_delete, group_delete, group_member_remove, issue_link_delete, issue_property_batch_delete, issue_property_batch_set, issue_property_bulk_set, issue_property_multi_set, priority_delete ; comment_batch_get : réponse entière (isLast, maxResults, self, startAt à côté de values) ; group_search : réponse entière (header à côté de groups) ; issue_bulk_editable_field_list : réponse entière (endingBefore, startingAfter à côté de fields) ; issue_bulk_transition_list : réponse entière (endingBefore, startingAfter à côté de availableTransitions) ; issue_changelog_batch_get : réponse entière (maxResults, startAt à côté de histories) ; issue_transition_list : réponse entière (expand à côté de transitions) ; issue_vote_get : réponse entière (hasVoted, self, votes à côté de voters) ; issue_watcher_list : réponse entière (isWatching, self, watchCount à côté de watchers) ; project_hierarchy_get : réponse entière (projectId à côté de hierarchy) ; project_key_check : réponse entière (errors, status à côté de errorMessages) ; role_actor_list : réponse entière (admin, currentUserRole, default, description, id, name… à côté de actors) ; user_suggest : réponse entière (header à côté de users) ; version_issue_count_get : réponse entière (issueCountWithCustomFieldsShowingVersion, issuesAffectedCount, issuesFixedCount, self à côté de customFieldUsage) ; worklog_deleted_list : réponse entière (self, since, until à côté de values) ; worklog_updated_list : réponse entière (self, since, until à côté de values)
- [x] `pagination` : dashboard_item_property_key_list : liste sans pagination reconnue (none) ; issue_link_type_list : liste sans pagination reconnue (none) ; issue_property_key_list : liste sans pagination reconnue (none) ; issue_suggest : liste sans pagination reconnue (none) ; jql_match : liste sans pagination reconnue (none) ; jql_parse : liste sans pagination reconnue (none) ; jql_suggestion_list : liste sans pagination reconnue (none) ; permission_project_list : liste sans pagination reconnue (none) ; project_feature_list : liste sans pagination reconnue (none) ; project_property_key_list : liste sans pagination reconnue (none)
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 10} (documentation du service) et limites des réponses (4 Mio)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : attachment_delete, comment_delete, component_delete, dashboard_item_property_delete, field_context_delete, field_context_issue_type_remove, field_context_option_delete, field_context_option_replace, field_context_project_remove, field_delete, field_trash, filter_column_reset, filter_default_share_scope_set, filter_delete, filter_favourite_remove, filter_permission_create, filter_permission_delete, group_create, group_delete, group_member_add, group_member_remove, issue_bulk_delete, issue_bulk_edit, issue_bulk_move, issue_bulk_transition, issue_delete, issue_link_delete, issue_link_type_delete, issue_notify, issue_property_batch_delete, issue_property_batch_set, issue_property_bulk_set, issue_property_delete, issue_property_multi_set, issue_remote_link_delete, issue_remote_link_global_delete, issue_type_delete, issue_vote_remove, issue_watcher_remove, my_preference_delete, priority_default_set, priority_delete, project_archive, project_category_delete, project_delete, project_property_delete, project_role_actor_add, project_role_actor_remove, project_role_actor_set, role_actor_add, role_actor_remove, role_delete, role_replace, status_batch_delete, status_batch_update, time_tracking_provider_set, time_tracking_settings_update, user_column_reset, user_create, user_delete, version_merge, version_related_work_delete, version_replace, worklog_delete
