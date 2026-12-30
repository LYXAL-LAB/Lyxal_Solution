# Couverture du connecteur `slack`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Slack Web API (documentation docs.slack.dev et slack-api-specs), version `2026-12-20` (OpenAPI 3.0.3)
* Empreinte de la spécification : `sha256:6c11ea2e89d66555aa56e60e465ae8e215aeab3f3cdf2bc9870fee650282f692`
* Source : https://docs.slack.dev/reference/methods (fiches Markdown des 384 méthodes, lues le 2026-12-20 ; non recopiées) et https://github.com/slackapi/slack-api-specs (web-api/slack_web_openapi_v2.json, version 1.7.0, exemples de réponse seulement)
* Licence de la spécification : documentation de Slack : aucune licence déclarée, non recopiée, lue pour les noms, méthodes HTTP, arguments, portées et exemples ; slack-api-specs : MIT (Copyright (c) 2017 SlackAPI), non recopiée (seuls ses exemples de réponse sont repris dans la description construite) ; chaînes à l'allure de jetons (xox…-, xapp-) remplacées par « jeton-exemple »
* Version du connecteur : `0.1.1`
* Opérations : 303 générées, 81 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `admin_analytics` | `admin_analytics_channels_activity` | `GET /admin.analytics.channels.activity` | read | cursor_param | slack_ok |
| `admin_analytics` | `admin_analytics_channels_metadata` | `GET /admin.analytics.channels.metadata` | read | cursor_param | slack_ok |
| `admin_analytics` | `admin_analytics_members_activity` | `GET /admin.analytics.members.activity` | read | cursor_param | slack_ok |
| `admin_analytics` | `admin_analytics_members_metadata` | `GET /admin.analytics.members.metadata` | read | cursor_param | slack_ok |
| `admin_analytics` | `admin_analytics_messages_activity` | `GET /admin.analytics.messages.activity` | read | cursor_param | slack_ok |
| `admin_analytics` | `admin_analytics_messages_metadata` | `GET /admin.analytics.messages.metadata` | read | cursor_param | slack_ok |
| `admin_analytics` | `admin_analytics_slackbot_skills` | `GET /admin.analytics.slackbot.skills` | read | cursor_param | slack_ok |
| `admin_analytics` | `admin_analytics_slackbot_tools` | `GET /admin.analytics.slackbot.tools` | read | cursor_param | slack_ok |
| `admin_apps` | `admin_apps_activities_list` | `POST /admin.apps.activities.list` | read | cursor_param | slack_ok |
| `admin_apps` | `admin_apps_approve` | `POST /admin.apps.approve` | write | — | slack_ok |
| `admin_apps` | `admin_apps_approved_list` | `GET /admin.apps.approved.list` | read | cursor_param | slack_ok |
| `admin_apps` | `admin_apps_clear_resolution` | `POST /admin.apps.clearResolution` | write | — | slack_ok |
| `admin_apps` | `admin_apps_config_lookup` | `POST /admin.apps.config.lookup` | read | — | slack_ok |
| `admin_apps` | `admin_apps_config_set` | `POST /admin.apps.config.set` | write | — | slack_ok |
| `admin_apps` | `admin_apps_mcp_servers_list` | `POST /admin.apps.mcp.servers.list` | read | cursor_param | slack_ok |
| `admin_apps` | `admin_apps_mcp_servers_permissions_list` | `POST /admin.apps.mcp.servers.permissions.list` | read | — | slack_ok |
| `admin_apps` | `admin_apps_mcp_servers_permissions_set` | `POST /admin.apps.mcp.servers.permissions.set` | write | — | slack_ok |
| `admin_apps` | `admin_apps_permissions_add` | `POST /admin.apps.permissions.add` | write | — | slack_ok |
| `admin_apps` | `admin_apps_permissions_list` | `POST /admin.apps.permissions.list` | read | — | slack_ok |
| `admin_apps` | `admin_apps_permissions_remove` | `POST /admin.apps.permissions.remove` | write | — | slack_ok |
| `admin_apps` | `admin_apps_permissions_set` | `POST /admin.apps.permissions.set` | write | — | slack_ok |
| `admin_apps` | `admin_apps_requests_cancel` | `POST /admin.apps.requests.cancel` | write | — | slack_ok |
| `admin_apps` | `admin_apps_requests_list` | `GET /admin.apps.requests.list` | read | cursor_param | slack_ok |
| `admin_apps` | `admin_apps_restrict` | `POST /admin.apps.restrict` | write | — | slack_ok |
| `admin_apps` | `admin_apps_restricted_list` | `GET /admin.apps.restricted.list` | read | cursor_param | slack_ok |
| `admin_apps` | `admin_apps_uninstall` | `POST /admin.apps.uninstall` | write | — | slack_ok |
| `admin_audit` | `admin_audit_anomaly_allow_get_item` | `POST /admin.audit.anomaly.allow.getItem` | read | — | slack_ok |
| `admin_audit` | `admin_audit_anomaly_allow_update_item` | `POST /admin.audit.anomaly.allow.updateItem` | write | — | slack_ok |
| `admin_auth` | `admin_auth_policy_assign_entities` | `POST /admin.auth.policy.assignEntities` | write | — | slack_ok |
| `admin_auth` | `admin_auth_policy_get_entities` | `POST /admin.auth.policy.getEntities` | read | cursor_param | slack_ok |
| `admin_auth` | `admin_auth_policy_remove_entities` | `POST /admin.auth.policy.removeEntities` | write | — | slack_ok |
| `admin_barriers` | `admin_barriers_create` | `POST /admin.barriers.create` | write | — | slack_ok |
| `admin_barriers` | `admin_barriers_delete` | `POST /admin.barriers.delete` | write | — | slack_ok |
| `admin_barriers` | `admin_barriers_list` | `GET /admin.barriers.list` | read | cursor_param | slack_ok |
| `admin_barriers` | `admin_barriers_update` | `POST /admin.barriers.update` | write | — | slack_ok |
| `admin_conversations` | `admin_conversations_archive` | `POST /admin.conversations.archive` | write | — | slack_ok |
| `admin_conversations` | `admin_conversations_bulk_archive` | `POST /admin.conversations.bulkArchive` | write | — | slack_ok |
| `admin_conversations` | `admin_conversations_bulk_delete` | `POST /admin.conversations.bulkDelete` | write | — | slack_ok |
| `admin_conversations` | `admin_conversations_bulk_move` | `POST /admin.conversations.bulkMove` | write | — | slack_ok |
| `admin_conversations` | `admin_conversations_bulk_set_exclude_from_slack_ai` | `GET /admin.conversations.bulkSetExcludeFromSlackAi` | write | — | slack_ok |
| `admin_conversations` | `admin_conversations_bulk_set_properties` | `POST /admin.conversations.bulkSetProperties` | write | — | slack_ok |
| `admin_conversations` | `admin_conversations_convert_to_private` | `POST /admin.conversations.convertToPrivate` | write | — | slack_ok |
| `admin_conversations` | `admin_conversations_convert_to_public` | `POST /admin.conversations.convertToPublic` | write | — | slack_ok |
| `admin_conversations` | `admin_conversations_create` | `POST /admin.conversations.create` | write | — | slack_ok |
| `admin_conversations` | `admin_conversations_create_for_objects` | `POST /admin.conversations.createForObjects` | write | — | slack_ok |
| `admin_conversations` | `admin_conversations_delete` | `POST /admin.conversations.delete` | write | — | slack_ok |
| `admin_conversations` | `admin_conversations_disconnect_shared` | `POST /admin.conversations.disconnectShared` | write | — | slack_ok |
| `admin_conversations` | `admin_conversations_ekm_list_original_connected_channel_info` | `POST /admin.conversations.ekm.listOriginalConnectedChannelInfo` | read | cursor_param | slack_ok |
| `admin_conversations` | `admin_conversations_get_conversation_prefs` | `POST /admin.conversations.getConversationPrefs` | read | — | slack_ok |
| `admin_conversations` | `admin_conversations_get_custom_retention` | `POST /admin.conversations.getCustomRetention` | read | — | slack_ok |
| `admin_conversations` | `admin_conversations_get_teams` | `POST /admin.conversations.getTeams` | read | cursor_param | slack_ok |
| `admin_conversations` | `admin_conversations_invite` | `POST /admin.conversations.invite` | write | — | slack_ok |
| `admin_conversations` | `admin_conversations_kick` | `POST /admin.conversations.kick` | write | — | slack_ok |
| `admin_conversations` | `admin_conversations_link_objects` | `POST /admin.conversations.linkObjects` | write | — | slack_ok |
| `admin_conversations` | `admin_conversations_lookup` | `POST /admin.conversations.lookup` | read | cursor_param | slack_ok |
| `admin_conversations` | `admin_conversations_remove_custom_retention` | `POST /admin.conversations.removeCustomRetention` | write | — | slack_ok |
| `admin_conversations` | `admin_conversations_rename` | `POST /admin.conversations.rename` | write | — | slack_ok |
| `admin_conversations` | `admin_conversations_restrict_access_add_group` | `GET /admin.conversations.restrictAccess.addGroup` | write | — | slack_ok |
| `admin_conversations` | `admin_conversations_restrict_access_list_groups` | `GET /admin.conversations.restrictAccess.listGroups` | read | — | slack_ok |
| `admin_conversations` | `admin_conversations_restrict_access_remove_group` | `GET /admin.conversations.restrictAccess.removeGroup` | write | — | slack_ok |
| `admin_conversations` | `admin_conversations_search` | `POST /admin.conversations.search` | read | cursor_param | slack_ok |
| `admin_conversations` | `admin_conversations_set_conversation_prefs` | `POST /admin.conversations.setConversationPrefs` | write | — | slack_ok |
| `admin_conversations` | `admin_conversations_set_custom_retention` | `POST /admin.conversations.setCustomRetention` | write | — | slack_ok |
| `admin_conversations` | `admin_conversations_set_teams` | `POST /admin.conversations.setTeams` | write | — | slack_ok |
| `admin_conversations` | `admin_conversations_unarchive` | `POST /admin.conversations.unarchive` | write | — | slack_ok |
| `admin_conversations` | `admin_conversations_unlink_objects` | `POST /admin.conversations.unlinkObjects` | write | — | slack_ok |
| `admin_emoji` | `admin_emoji_add` | `GET /admin.emoji.add` | write | — | slack_ok |
| `admin_emoji` | `admin_emoji_add_alias` | `GET /admin.emoji.addAlias` | write | — | slack_ok |
| `admin_emoji` | `admin_emoji_list` | `GET /admin.emoji.list` | read | cursor_param | slack_ok |
| `admin_emoji` | `admin_emoji_remove` | `GET /admin.emoji.remove` | write | — | slack_ok |
| `admin_emoji` | `admin_emoji_rename` | `GET /admin.emoji.rename` | write | — | slack_ok |
| `admin_functions` | `admin_functions_list` | `POST /admin.functions.list` | read | cursor_param | slack_ok |
| `admin_functions` | `admin_functions_permissions_lookup` | `POST /admin.functions.permissions.lookup` | read | — | slack_ok |
| `admin_functions` | `admin_functions_permissions_set` | `POST /admin.functions.permissions.set` | write | — | slack_ok |
| `admin_invite_requests` | `admin_invite_requests_approve` | `POST /admin.inviteRequests.approve` | write | — | slack_ok |
| `admin_invite_requests` | `admin_invite_requests_approved_list` | `POST /admin.inviteRequests.approved.list` | read | cursor_param | slack_ok |
| `admin_invite_requests` | `admin_invite_requests_denied_list` | `POST /admin.inviteRequests.denied.list` | read | cursor_param | slack_ok |
| `admin_invite_requests` | `admin_invite_requests_deny` | `POST /admin.inviteRequests.deny` | write | — | slack_ok |
| `admin_invite_requests` | `admin_invite_requests_list` | `POST /admin.inviteRequests.list` | read | cursor_param | slack_ok |
| `admin_roles` | `admin_roles_add_assignments` | `POST /admin.roles.addAssignments` | write | — | slack_ok |
| `admin_roles` | `admin_roles_list_assignments` | `GET /admin.roles.listAssignments` | read | cursor_param | slack_ok |
| `admin_roles` | `admin_roles_remove_assignments` | `POST /admin.roles.removeAssignments` | write | — | slack_ok |
| `admin_slackbot` | `admin_slackbot_skills_list` | `POST /admin.slackbot.skills.list` | read | cursor_param | slack_ok |
| `admin_slackbot` | `admin_slackbot_skills_publish` | `POST /admin.slackbot.skills.publish` | write | — | slack_ok |
| `admin_slackbot` | `admin_slackbot_skills_set_auto_enabled` | `POST /admin.slackbot.skills.setAutoEnabled` | write | — | slack_ok |
| `admin_slackbot` | `admin_slackbot_skills_unpublish` | `POST /admin.slackbot.skills.unpublish` | write | — | slack_ok |
| `admin_teams` | `admin_teams_admins_list` | `GET /admin.teams.admins.list` | read | cursor_param | slack_ok |
| `admin_teams` | `admin_teams_create` | `POST /admin.teams.create` | write | — | slack_ok |
| `admin_teams` | `admin_teams_list` | `POST /admin.teams.list` | read | cursor_param | slack_ok |
| `admin_teams` | `admin_teams_owners_list` | `GET /admin.teams.owners.list` | read | cursor_param | slack_ok |
| `admin_teams` | `admin_teams_settings_info` | `POST /admin.teams.settings.info` | read | — | slack_ok |
| `admin_teams` | `admin_teams_settings_set_default_channels` | `GET /admin.teams.settings.setDefaultChannels` | write | — | slack_ok |
| `admin_teams` | `admin_teams_settings_set_description` | `POST /admin.teams.settings.setDescription` | write | — | slack_ok |
| `admin_teams` | `admin_teams_settings_set_discoverability` | `POST /admin.teams.settings.setDiscoverability` | write | — | slack_ok |
| `admin_teams` | `admin_teams_settings_set_icon` | `GET /admin.teams.settings.setIcon` | write | — | slack_ok |
| `admin_teams` | `admin_teams_settings_set_name` | `POST /admin.teams.settings.setName` | write | — | slack_ok |
| `admin_usergroups` | `admin_usergroups_add_channels` | `POST /admin.usergroups.addChannels` | write | — | slack_ok |
| `admin_usergroups` | `admin_usergroups_add_teams` | `POST /admin.usergroups.addTeams` | write | — | slack_ok |
| `admin_usergroups` | `admin_usergroups_add_users` | `POST /admin.usergroups.addUsers` | write | — | slack_ok |
| `admin_usergroups` | `admin_usergroups_create` | `POST /admin.usergroups.create` | write | — | slack_ok |
| `admin_usergroups` | `admin_usergroups_fetch` | `POST /admin.usergroups.fetch` | read | — | slack_ok |
| `admin_usergroups` | `admin_usergroups_list_channels` | `POST /admin.usergroups.listChannels` | read | — | slack_ok |
| `admin_usergroups` | `admin_usergroups_remove_channels` | `POST /admin.usergroups.removeChannels` | write | — | slack_ok |
| `admin_usergroups` | `admin_usergroups_remove_teams` | `POST /admin.usergroups.removeTeams` | write | — | slack_ok |
| `admin_usergroups` | `admin_usergroups_remove_users` | `POST /admin.usergroups.removeUsers` | write | — | slack_ok |
| `admin_usergroups` | `admin_usergroups_update` | `POST /admin.usergroups.update` | write | — | slack_ok |
| `admin_users` | `admin_users_access_pause` | `POST /admin.users.access.pause` | write | — | slack_ok |
| `admin_users` | `admin_users_access_resume` | `POST /admin.users.access.resume` | write | — | slack_ok |
| `admin_users` | `admin_users_assign` | `POST /admin.users.assign` | write | — | slack_ok |
| `admin_users` | `admin_users_deactivate` | `POST /admin.users.deactivate` | write | — | slack_ok |
| `admin_users` | `admin_users_get_expiration` | `GET /admin.users.getExpiration` | read | — | slack_ok |
| `admin_users` | `admin_users_invite` | `POST /admin.users.invite` | write | — | slack_ok |
| `admin_users` | `admin_users_list` | `POST /admin.users.list` | read | cursor_param | slack_ok |
| `admin_users` | `admin_users_remove` | `POST /admin.users.remove` | write | — | slack_ok |
| `admin_users` | `admin_users_session_clear_settings` | `POST /admin.users.session.clearSettings` | write | — | slack_ok |
| `admin_users` | `admin_users_session_get_settings` | `POST /admin.users.session.getSettings` | read | — | slack_ok |
| `admin_users` | `admin_users_session_invalidate` | `POST /admin.users.session.invalidate` | write | — | slack_ok |
| `admin_users` | `admin_users_session_list` | `POST /admin.users.session.list` | read | cursor_param | slack_ok |
| `admin_users` | `admin_users_session_reset` | `POST /admin.users.session.reset` | write | — | slack_ok |
| `admin_users` | `admin_users_session_reset_bulk` | `POST /admin.users.session.resetBulk` | write | — | slack_ok |
| `admin_users` | `admin_users_session_set_settings` | `POST /admin.users.session.setSettings` | write | — | slack_ok |
| `admin_users` | `admin_users_set_admin` | `POST /admin.users.setAdmin` | write | — | slack_ok |
| `admin_users` | `admin_users_set_expiration` | `POST /admin.users.setExpiration` | write | — | slack_ok |
| `admin_users` | `admin_users_set_owner` | `POST /admin.users.setOwner` | write | — | slack_ok |
| `admin_users` | `admin_users_set_regular` | `POST /admin.users.setRegular` | write | — | slack_ok |
| `admin_users` | `admin_users_unsupported_versions_export` | `POST /admin.users.unsupportedVersions.export` | write | — | slack_ok |
| `admin_workflows` | `admin_workflows_collaborators_add` | `POST /admin.workflows.collaborators.add` | write | — | slack_ok |
| `admin_workflows` | `admin_workflows_collaborators_remove` | `POST /admin.workflows.collaborators.remove` | write | — | slack_ok |
| `admin_workflows` | `admin_workflows_permissions_lookup` | `POST /admin.workflows.permissions.lookup` | read | — | slack_ok |
| `admin_workflows` | `admin_workflows_search` | `POST /admin.workflows.search` | read | cursor_param | slack_ok |
| `admin_workflows` | `admin_workflows_unpublish` | `POST /admin.workflows.unpublish` | write | — | slack_ok |
| `assistant` | `agents_sessions_rename` | `POST /agents.sessions.rename` | write | — | slack_ok |
| `assistant` | `agents_sessions_set_status` | `POST /agents.sessions.setStatus` | write | — | slack_ok |
| `assistant` | `assistant_search_context` | `POST /assistant.search.context` | read | cursor_param | slack_ok |
| `assistant` | `assistant_search_info` | `POST /assistant.search.info` | read | — | slack_ok |
| `assistant` | `assistant_threads_set_status` | `POST /assistant.threads.setStatus` | write | — | slack_ok |
| `assistant` | `assistant_threads_set_suggested_prompts` | `POST /assistant.threads.setSuggestedPrompts` | write | — | slack_ok |
| `assistant` | `assistant_threads_set_title` | `POST /assistant.threads.setTitle` | write | — | slack_ok |
| `auth` | `api_test` | `POST /api.test` | read | — | slack_ok |
| `auth` | `apps_event_authorizations_list` | `POST /apps.event.authorizations.list` | read | cursor_param | slack_ok |
| `auth` | `auth_teams_list` | `POST /auth.teams.list` | read | cursor_param | slack_ok |
| `auth` | `openid_connect_user_info` | `POST /openid.connect.userInfo` | read | — | slack_ok |
| `bookmarks` | `bookmarks_add` | `POST /bookmarks.add` | write | — | slack_ok |
| `bookmarks` | `bookmarks_edit` | `POST /bookmarks.edit` | write | — | slack_ok |
| `bookmarks` | `bookmarks_list` | `POST /bookmarks.list` | read | — | slack_ok |
| `bookmarks` | `bookmarks_remove` | `POST /bookmarks.remove` | write | — | slack_ok |
| `calls` | `calls_add` | `POST /calls.add` | write | — | slack_ok |
| `calls` | `calls_end` | `POST /calls.end` | write | — | slack_ok |
| `calls` | `calls_info` | `POST /calls.info` | read | — | slack_ok |
| `calls` | `calls_participants_add` | `POST /calls.participants.add` | write | — | slack_ok |
| `calls` | `calls_participants_remove` | `POST /calls.participants.remove` | write | — | slack_ok |
| `calls` | `calls_update` | `POST /calls.update` | write | — | slack_ok |
| `canvases` | `canvases_access_delete` | `POST /canvases.access.delete` | write | — | slack_ok |
| `canvases` | `canvases_access_set` | `POST /canvases.access.set` | write | — | slack_ok |
| `canvases` | `canvases_create` | `POST /canvases.create` | write | — | slack_ok |
| `canvases` | `canvases_delete` | `POST /canvases.delete` | write | — | slack_ok |
| `canvases` | `canvases_edit` | `POST /canvases.edit` | write | — | slack_ok |
| `canvases` | `canvases_get_content` | `POST /canvases.getContent` | read | — | slack_ok |
| `canvases` | `canvases_sections_lookup` | `POST /canvases.sections.lookup` | read | — | slack_ok |
| `chat` | `blocks_validate` | `POST /blocks.validate` | read | — | slack_ok |
| `chat` | `chat_append_stream` | `POST /chat.appendStream` | write | — | slack_ok |
| `chat` | `chat_delete` | `POST /chat.delete` | write | — | slack_ok |
| `chat` | `chat_delete_scheduled_message` | `POST /chat.deleteScheduledMessage` | write | — | slack_ok |
| `chat` | `chat_get_permalink` | `GET /chat.getPermalink` | read | — | slack_ok |
| `chat` | `chat_me_message` | `POST /chat.meMessage` | write | — | slack_ok |
| `chat` | `chat_post_ephemeral` | `POST /chat.postEphemeral` | write | — | slack_ok |
| `chat` | `chat_post_message` | `POST /chat.postMessage` | write | — | slack_ok |
| `chat` | `chat_schedule_message` | `POST /chat.scheduleMessage` | write | — | slack_ok |
| `chat` | `chat_scheduled_messages_list` | `POST /chat.scheduledMessages.list` | read | cursor_param | slack_ok |
| `chat` | `chat_start_stream` | `POST /chat.startStream` | write | — | slack_ok |
| `chat` | `chat_stop_stream` | `POST /chat.stopStream` | write | — | slack_ok |
| `chat` | `chat_unfurl` | `POST /chat.unfurl` | write | — | slack_ok |
| `chat` | `chat_update` | `POST /chat.update` | write | — | slack_ok |
| `chat` | `entity_acknowledge_comment_action` | `POST /entity.acknowledgeCommentAction` | write | — | slack_ok |
| `chat` | `entity_present_comments` | `POST /entity.presentComments` | write | cursor_param | slack_ok |
| `chat` | `entity_present_details` | `POST /entity.presentDetails` | write | — | slack_ok |
| `conversations` | `conversations_accept_shared_invite` | `POST /conversations.acceptSharedInvite` | write | — | slack_ok |
| `conversations` | `conversations_approve_shared_invite` | `POST /conversations.approveSharedInvite` | write | — | slack_ok |
| `conversations` | `conversations_archive` | `POST /conversations.archive` | write | — | slack_ok |
| `conversations` | `conversations_canvases_create` | `POST /conversations.canvases.create` | write | — | slack_ok |
| `conversations` | `conversations_close` | `POST /conversations.close` | write | — | slack_ok |
| `conversations` | `conversations_create` | `POST /conversations.create` | write | — | slack_ok |
| `conversations` | `conversations_decline_shared_invite` | `GET /conversations.declineSharedInvite` | write | — | slack_ok |
| `conversations` | `conversations_external_invite_permissions_set` | `POST /conversations.externalInvitePermissions.set` | write | — | slack_ok |
| `conversations` | `conversations_history` | `GET /conversations.history` | read | cursor_param | slack_ok |
| `conversations` | `conversations_info` | `GET /conversations.info` | read | — | slack_ok |
| `conversations` | `conversations_invite` | `POST /conversations.invite` | write | — | slack_ok |
| `conversations` | `conversations_invite_shared` | `POST /conversations.inviteShared` | write | — | slack_ok |
| `conversations` | `conversations_join` | `POST /conversations.join` | write | — | slack_ok |
| `conversations` | `conversations_kick` | `POST /conversations.kick` | write | — | slack_ok |
| `conversations` | `conversations_leave` | `POST /conversations.leave` | write | — | slack_ok |
| `conversations` | `conversations_list` | `GET /conversations.list` | read | cursor_param | slack_ok |
| `conversations` | `conversations_list_connect_invites` | `POST /conversations.listConnectInvites` | read | cursor_param | slack_ok |
| `conversations` | `conversations_mark` | `POST /conversations.mark` | write | — | slack_ok |
| `conversations` | `conversations_members` | `GET /conversations.members` | read | cursor_param | slack_ok |
| `conversations` | `conversations_open` | `POST /conversations.open` | write | — | slack_ok |
| `conversations` | `conversations_rename` | `POST /conversations.rename` | write | — | slack_ok |
| `conversations` | `conversations_replies` | `GET /conversations.replies` | read | cursor_param | slack_ok |
| `conversations` | `conversations_request_shared_invite_approve` | `POST /conversations.requestSharedInvite.approve` | write | — | slack_ok |
| `conversations` | `conversations_request_shared_invite_deny` | `POST /conversations.requestSharedInvite.deny` | write | — | slack_ok |
| `conversations` | `conversations_request_shared_invite_list` | `POST /conversations.requestSharedInvite.list` | read | cursor_param | slack_ok |
| `conversations` | `conversations_set_purpose` | `POST /conversations.setPurpose` | write | — | slack_ok |
| `conversations` | `conversations_set_topic` | `POST /conversations.setTopic` | write | — | slack_ok |
| `conversations` | `conversations_unarchive` | `POST /conversations.unarchive` | write | — | slack_ok |
| `dnd` | `dnd_end_dnd` | `POST /dnd.endDnd` | write | — | slack_ok |
| `dnd` | `dnd_end_snooze` | `POST /dnd.endSnooze` | write | — | slack_ok |
| `dnd` | `dnd_info` | `GET /dnd.info` | read | — | slack_ok |
| `dnd` | `dnd_set_snooze` | `POST /dnd.setSnooze` | write | — | slack_ok |
| `dnd` | `dnd_team_info` | `GET /dnd.teamInfo` | read | — | slack_ok |
| `files` | `files_comments_delete` | `POST /files.comments.delete` | write | — | slack_ok |
| `files` | `files_delete` | `POST /files.delete` | write | — | slack_ok |
| `files` | `files_info` | `GET /files.info` | read | cursor_param | slack_ok |
| `files` | `files_list` | `GET /files.list` | read | page_number | slack_ok |
| `files` | `files_remote_add` | `POST /files.remote.add` | write | — | slack_ok |
| `files` | `files_remote_info` | `GET /files.remote.info` | read | — | slack_ok |
| `files` | `files_remote_list` | `GET /files.remote.list` | read | cursor_param | slack_ok |
| `files` | `files_remote_remove` | `POST /files.remote.remove` | write | — | slack_ok |
| `files` | `files_remote_share` | `GET /files.remote.share` | write | — | slack_ok |
| `files` | `files_remote_update` | `POST /files.remote.update` | write | — | slack_ok |
| `files` | `files_revoke_public_url` | `POST /files.revokePublicURL` | write | — | slack_ok |
| `files` | `files_shared_public_url` | `POST /files.sharedPublicURL` | write | — | slack_ok |
| `pins` | `pins_add` | `POST /pins.add` | write | — | slack_ok |
| `pins` | `pins_list` | `GET /pins.list` | read | — | slack_ok |
| `pins` | `pins_remove` | `POST /pins.remove` | write | — | slack_ok |
| `reactions` | `reactions_add` | `POST /reactions.add` | write | — | slack_ok |
| `reactions` | `reactions_get` | `GET /reactions.get` | read | — | slack_ok |
| `reactions` | `reactions_list` | `GET /reactions.list` | read | cursor_param | slack_ok |
| `reactions` | `reactions_remove` | `POST /reactions.remove` | write | — | slack_ok |
| `search` | `search_all` | `GET /search.all` | read | — | slack_ok |
| `search` | `search_files` | `GET /search.files` | read | page_number | slack_ok |
| `search` | `search_messages` | `GET /search.messages` | read | page_number | slack_ok |
| `slack_lists` | `slack_lists_access_delete` | `POST /slackLists.access.delete` | write | — | slack_ok |
| `slack_lists` | `slack_lists_access_set` | `POST /slackLists.access.set` | write | — | slack_ok |
| `slack_lists` | `slack_lists_create` | `POST /slackLists.create` | write | — | slack_ok |
| `slack_lists` | `slack_lists_download_get` | `POST /slackLists.download.get` | read | — | slack_ok |
| `slack_lists` | `slack_lists_download_start` | `POST /slackLists.download.start` | write | — | slack_ok |
| `slack_lists` | `slack_lists_items_create` | `POST /slackLists.items.create` | write | — | slack_ok |
| `slack_lists` | `slack_lists_items_delete` | `POST /slackLists.items.delete` | write | — | slack_ok |
| `slack_lists` | `slack_lists_items_delete_multiple` | `POST /slackLists.items.deleteMultiple` | write | — | slack_ok |
| `slack_lists` | `slack_lists_items_info` | `POST /slackLists.items.info` | read | — | slack_ok |
| `slack_lists` | `slack_lists_items_list` | `POST /slackLists.items.list` | read | cursor_param | slack_ok |
| `slack_lists` | `slack_lists_items_update` | `POST /slackLists.items.update` | write | — | slack_ok |
| `slack_lists` | `slack_lists_update` | `POST /slackLists.update` | write | — | slack_ok |
| `slackbot` | `slackbot_feedback_list` | `POST /slackbot.feedback.list` | read | cursor_param | slack_ok |
| `slackbot` | `slackbot_skill_sets_create` | `POST /slackbot.skillSets.create` | write | — | slack_ok |
| `slackbot` | `slackbot_skill_sets_delete` | `POST /slackbot.skillSets.delete` | write | — | slack_ok |
| `slackbot` | `slackbot_skill_sets_info` | `POST /slackbot.skillSets.info` | read | — | slack_ok |
| `slackbot` | `slackbot_skill_sets_items_add` | `POST /slackbot.skillSets.items.add` | write | — | slack_ok |
| `slackbot` | `slackbot_skill_sets_items_remove` | `POST /slackbot.skillSets.items.remove` | write | — | slack_ok |
| `slackbot` | `slackbot_skill_sets_library_add` | `POST /slackbot.skillSets.library.add` | write | — | slack_ok |
| `slackbot` | `slackbot_skill_sets_library_remove` | `POST /slackbot.skillSets.library.remove` | write | — | slack_ok |
| `slackbot` | `slackbot_skill_sets_list` | `POST /slackbot.skillSets.list` | read | cursor_param | slack_ok |
| `slackbot` | `slackbot_skill_sets_update` | `POST /slackbot.skillSets.update` | write | — | slack_ok |
| `slackbot` | `slackbot_skills_create` | `POST /slackbot.skills.create` | write | — | slack_ok |
| `slackbot` | `slackbot_skills_delete` | `POST /slackbot.skills.delete` | write | — | slack_ok |
| `slackbot` | `slackbot_skills_info` | `POST /slackbot.skills.info` | read | — | slack_ok |
| `slackbot` | `slackbot_skills_library_add` | `POST /slackbot.skills.library.add` | write | — | slack_ok |
| `slackbot` | `slackbot_skills_library_remove` | `POST /slackbot.skills.library.remove` | write | — | slack_ok |
| `slackbot` | `slackbot_skills_list` | `POST /slackbot.skills.list` | read | cursor_param | slack_ok |
| `slackbot` | `slackbot_skills_update` | `POST /slackbot.skills.update` | write | — | slack_ok |
| `slackbot` | `slackbot_traces_list` | `POST /slackbot.traces.list` | read | cursor_param | slack_ok |
| `team` | `emoji_list` | `GET /emoji.list` | read | — | slack_ok |
| `team` | `team_access_logs` | `GET /team.accessLogs` | read | cursor_param | slack_ok |
| `team` | `team_billable_info` | `GET /team.billableInfo` | read | cursor_param | slack_ok |
| `team` | `team_billing_info` | `POST /team.billing.info` | read | — | slack_ok |
| `team` | `team_external_teams_disconnect` | `POST /team.externalTeams.disconnect` | write | — | slack_ok |
| `team` | `team_external_teams_list` | `GET /team.externalTeams.list` | read | cursor_param | slack_ok |
| `team` | `team_info` | `GET /team.info` | read | — | slack_ok |
| `team` | `team_integration_logs` | `GET /team.integrationLogs` | read | page_number | slack_ok |
| `team` | `team_preferences_list` | `POST /team.preferences.list` | read | — | slack_ok |
| `team` | `team_profile_get` | `GET /team.profile.get` | read | — | slack_ok |
| `todos` | `todos_create` | `POST /todos.create` | write | — | slack_ok |
| `todos` | `todos_list` | `POST /todos.list` | read | cursor_param | slack_ok |
| `todos` | `todos_update` | `POST /todos.update` | write | — | slack_ok |
| `usergroups` | `usergroups_create` | `POST /usergroups.create` | write | — | slack_ok |
| `usergroups` | `usergroups_disable` | `POST /usergroups.disable` | write | — | slack_ok |
| `usergroups` | `usergroups_enable` | `POST /usergroups.enable` | write | — | slack_ok |
| `usergroups` | `usergroups_list` | `GET /usergroups.list` | read | — | slack_ok |
| `usergroups` | `usergroups_update` | `POST /usergroups.update` | write | — | slack_ok |
| `usergroups` | `usergroups_users_list` | `GET /usergroups.users.list` | read | — | slack_ok |
| `usergroups` | `usergroups_users_update` | `POST /usergroups.users.update` | write | — | slack_ok |
| `users` | `bots_info` | `GET /bots.info` | read | — | slack_ok |
| `users` | `migration_exchange` | `GET /migration.exchange` | read | — | slack_ok |
| `users` | `users_conversations` | `GET /users.conversations` | read | cursor_param | slack_ok |
| `users` | `users_delete_photo` | `GET /users.deletePhoto` | write | — | slack_ok |
| `users` | `users_discoverable_contacts_lookup` | `POST /users.discoverableContacts.lookup` | read | — | slack_ok |
| `users` | `users_get_presence` | `GET /users.getPresence` | read | — | slack_ok |
| `users` | `users_identity` | `GET /users.identity` | read | — | slack_ok |
| `users` | `users_info` | `GET /users.info` | read | — | slack_ok |
| `users` | `users_list` | `GET /users.list` | read | cursor_param | slack_ok |
| `users` | `users_lookup_by_email` | `GET /users.lookupByEmail` | read | — | slack_ok |
| `users` | `users_profile_get` | `GET /users.profile.get` | read | — | slack_ok |
| `users` | `users_profile_set` | `POST /users.profile.set` | write | — | slack_ok |
| `users` | `users_set_presence` | `POST /users.setPresence` | write | — | slack_ok |
| `views` | `dialog_open` | `POST /dialog.open` | write | — | slack_ok |
| `views` | `views_open` | `POST /views.open` | write | — | slack_ok |
| `views` | `views_publish` | `POST /views.publish` | write | — | slack_ok |
| `views` | `views_push` | `POST /views.push` | write | — | slack_ok |
| `views` | `views_update` | `POST /views.update` | write | — | slack_ok |
| `workflows` | `workflows_featured_add` | `POST /workflows.featured.add` | write | — | slack_ok |
| `workflows` | `workflows_featured_list` | `POST /workflows.featured.list` | read | — | slack_ok |
| `workflows` | `workflows_featured_remove` | `POST /workflows.featured.remove` | write | — | slack_ok |
| `workflows` | `workflows_featured_set` | `POST /workflows.featured.set` | write | — | slack_ok |

Écrites à la main et gardées : `auth_test`.

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `GET /admin.analytics.getFile` | réponse en fichier compressé gzip (données d'analyse) : fonction propre à écrire | réglages |
| `GET /auth.revoke` | révocation du jeton de la connexion tenue par lyxal_connect (suppression de la connexion) : jamais une opération | réglages |
| `GET /reminders.info` | dépréciée en mars 2023 : méthodes dégradées ou sans effet selon Slack (déclencheurs planifiés de la plateforme à la place) | réglages |
| `GET /reminders.list` | dépréciée en mars 2023 : méthodes dégradées ou sans effet selon Slack (déclencheurs planifiés de la plateforme à la place) | réglages |
| `GET /rtm.connect` | API Real Time Messaging en WebSocket : hors du modèle HTTP des connecteurs (Events API par webhook à la place) | réglages |
| `GET /rtm.start` | API Real Time Messaging en WebSocket : hors du modèle HTTP des connecteurs (Events API par webhook à la place) | réglages |
| `GET /stars.list` | dépréciée en mars 2023 (« Later » remplace les favoris, aucun effet visible) : remplacée par todos_create | réglages |
| `POST /admin.usergroups.uploadUsers` | envoi de fichier en multipart/form-data : encodeur et fonction propre à écrire | réglages |
| `POST /admin.workflows.triggers.types.permissions.lookup` | portée client des anciennes applications, plus attribuable à une application Slack | réglages |
| `POST /admin.workflows.triggers.types.permissions.set` | portée client des anciennes applications, plus attribuable à une application Slack | réglages |
| `POST /agents.conversations.archive` | préversion : méthode HTTP non documentée par Slack, contrat instable | réglages |
| `POST /agents.conversations.create` | préversion : méthode HTTP non documentée par Slack, contrat instable | réglages |
| `POST /agents.conversations.getCanvas` | préversion : méthode HTTP non documentée par Slack, contrat instable | réglages |
| `POST /agents.conversations.listViews` | préversion : méthode HTTP non documentée par Slack, contrat instable | réglages |
| `POST /agents.conversations.removeView` | préversion : méthode HTTP non documentée par Slack, contrat instable | réglages |
| `POST /agents.conversations.setCanvasContent` | préversion : méthode HTTP non documentée par Slack, contrat instable | réglages |
| `POST /agents.conversations.setCommands` | préversion : méthode HTTP non documentée par Slack, contrat instable | réglages |
| `POST /agents.conversations.setProperties` | préversion : méthode HTTP non documentée par Slack, contrat instable | réglages |
| `POST /agents.conversations.setView` | préversion : méthode HTTP non documentée par Slack, contrat instable | réglages |
| `POST /apps.activities.list` | application hébergée par Slack (plateforme Deno, « Run on Slack ») : inaccessible au jeton d'une application extérieure | réglages |
| `POST /apps.auth.external.delete` | application hébergée par Slack (plateforme Deno, « Run on Slack ») : inaccessible au jeton d'une application extérieure | réglages |
| `POST /apps.auth.external.get` | application hébergée par Slack (plateforme Deno, « Run on Slack ») : inaccessible au jeton d'une application extérieure | réglages |
| `POST /apps.collaborators.add` | jeton de configuration d'application (xoxe-, renouvelé toutes les 12 h par tooling.tokens.rotate) : moyen d'authentification absent des connexions | réglages |
| `POST /apps.collaborators.list` | jeton de configuration d'application (xoxe-, renouvelé toutes les 12 h par tooling.tokens.rotate) : moyen d'authentification absent des connexions | réglages |
| `POST /apps.collaborators.remove` | jeton de configuration d'application (xoxe-, renouvelé toutes les 12 h par tooling.tokens.rotate) : moyen d'authentification absent des connexions | réglages |
| `POST /apps.connectManager` | jeton de configuration d'application (xoxe-, renouvelé toutes les 12 h par tooling.tokens.rotate) : moyen d'authentification absent des connexions | réglages |
| `POST /apps.connections.open` | Socket Mode (WebSocket) par jeton d'application xapp- : hors du modèle HTTP des connecteurs | réglages |
| `POST /apps.datastore.bulkDelete` | application hébergée par Slack (plateforme Deno, « Run on Slack ») : inaccessible au jeton d'une application extérieure | réglages |
| `POST /apps.datastore.bulkGet` | application hébergée par Slack (plateforme Deno, « Run on Slack ») : inaccessible au jeton d'une application extérieure | réglages |
| `POST /apps.datastore.bulkPut` | application hébergée par Slack (plateforme Deno, « Run on Slack ») : inaccessible au jeton d'une application extérieure | réglages |
| `POST /apps.datastore.count` | application hébergée par Slack (plateforme Deno, « Run on Slack ») : inaccessible au jeton d'une application extérieure | réglages |
| `POST /apps.datastore.delete` | application hébergée par Slack (plateforme Deno, « Run on Slack ») : inaccessible au jeton d'une application extérieure | réglages |
| `POST /apps.datastore.get` | application hébergée par Slack (plateforme Deno, « Run on Slack ») : inaccessible au jeton d'une application extérieure | réglages |
| `POST /apps.datastore.put` | application hébergée par Slack (plateforme Deno, « Run on Slack ») : inaccessible au jeton d'une application extérieure | réglages |
| `POST /apps.datastore.query` | application hébergée par Slack (plateforme Deno, « Run on Slack ») : inaccessible au jeton d'une application extérieure | réglages |
| `POST /apps.datastore.update` | application hébergée par Slack (plateforme Deno, « Run on Slack ») : inaccessible au jeton d'une application extérieure | réglages |
| `POST /apps.disconnectManager` | jeton de configuration d'application (xoxe-, renouvelé toutes les 12 h par tooling.tokens.rotate) : moyen d'authentification absent des connexions | réglages |
| `POST /apps.icon.set` | jeton de configuration d'application (xoxe-, renouvelé toutes les 12 h par tooling.tokens.rotate) : moyen d'authentification absent des connexions | réglages |
| `POST /apps.managed.permissions.set` | jeton de configuration d'application (xoxe-, renouvelé toutes les 12 h par tooling.tokens.rotate) : moyen d'authentification absent des connexions | réglages |
| `POST /apps.managed.teamAccess.revoke` | jeton de configuration d'application (xoxe-, renouvelé toutes les 12 h par tooling.tokens.rotate) : moyen d'authentification absent des connexions | réglages |
| `POST /apps.managedInstall` | jeton de configuration d'application (xoxe-, renouvelé toutes les 12 h par tooling.tokens.rotate) : moyen d'authentification absent des connexions | réglages |
| `POST /apps.manifest.create` | jeton de configuration d'application (xoxe-, renouvelé toutes les 12 h par tooling.tokens.rotate) : moyen d'authentification absent des connexions | réglages |
| `POST /apps.manifest.delete` | jeton de configuration d'application (xoxe-, renouvelé toutes les 12 h par tooling.tokens.rotate) : moyen d'authentification absent des connexions | réglages |
| `POST /apps.manifest.export` | jeton de configuration d'application (xoxe-, renouvelé toutes les 12 h par tooling.tokens.rotate) : moyen d'authentification absent des connexions | réglages |
| `POST /apps.manifest.update` | jeton de configuration d'application (xoxe-, renouvelé toutes les 12 h par tooling.tokens.rotate) : moyen d'authentification absent des connexions | réglages |
| `POST /apps.manifest.validate` | jeton de configuration d'application (xoxe-, renouvelé toutes les 12 h par tooling.tokens.rotate) : moyen d'authentification absent des connexions | réglages |
| `POST /apps.uninstall` | exige client_id et client_secret de l'application en entrée (secret) : désinstallation par la console de Slack | réglages |
| `POST /apps.user.connection.bulkUpdate` | préversion : méthode HTTP non documentée par Slack, contrat instable | réglages |
| `POST /apps.user.connection.requestAuth` | préversion : méthode HTTP non documentée par Slack, contrat instable | réglages |
| `POST /apps.user.connection.update` | préversion : méthode HTTP non documentée par Slack, contrat instable | réglages |
| `POST /auth.test` | écrite à la main (keep : essai et « qui suis-je », réponse propre) | réglages |
| `POST /files.completeUploadExternal` | termine un téléversement ouvert par files.getUploadURLExternal, exclue : sans objet sans elle (téléversement par Rust à venir) | réglages |
| `POST /files.getUploadURLExternal` | adresse signée à durée courte, seul contenu utile de la réponse : un secret ne passe jamais par une opération déclarée (téléchargement ou téléversement par Rust à venir) | réglages |
| `POST /files.upload` | dépréciée en avril 2024, arrêtée le 12 novembre 2025 : remplacée par files_get_upload_url_external et files_complete_upload_external | réglages |
| `POST /functions.completeError` | jeton d'exécution de fonction remis par l'événement function_executed (xwfp-), jamais celui d'une connexion | réglages |
| `POST /functions.completeSuccess` | jeton d'exécution de fonction remis par l'événement function_executed (xwfp-), jamais celui d'une connexion | réglages |
| `POST /functions.distributions.permissions.add` | application hébergée par Slack (plateforme Deno, « Run on Slack ») : inaccessible au jeton d'une application extérieure | réglages |
| `POST /functions.distributions.permissions.list` | application hébergée par Slack (plateforme Deno, « Run on Slack ») : inaccessible au jeton d'une application extérieure | réglages |
| `POST /functions.distributions.permissions.remove` | application hébergée par Slack (plateforme Deno, « Run on Slack ») : inaccessible au jeton d'une application extérieure | réglages |
| `POST /functions.distributions.permissions.set` | application hébergée par Slack (plateforme Deno, « Run on Slack ») : inaccessible au jeton d'une application extérieure | réglages |
| `POST /functions.workflows.steps.list` | application hébergée par Slack (plateforme Deno, « Run on Slack ») : inaccessible au jeton d'une application extérieure | réglages |
| `POST /functions.workflows.steps.responses.export` | application hébergée par Slack (plateforme Deno, « Run on Slack ») : inaccessible au jeton d'une application extérieure | réglages |
| `POST /oauth.access` | parcours OAuth 2.0 tenu par lyxal_connect (fn::connect_oauth_begin, échange et renouvellement par lyxal_outbound) ; la réponse rend un jeton ou exige le secret client : jamais une opération | réglages |
| `POST /oauth.v2.access` | parcours OAuth 2.0 tenu par lyxal_connect (fn::connect_oauth_begin, échange et renouvellement par lyxal_outbound) ; la réponse rend un jeton ou exige le secret client : jamais une opération | réglages |
| `POST /oauth.v2.beginShortTokenRotation` | parcours OAuth 2.0 tenu par lyxal_connect (fn::connect_oauth_begin, échange et renouvellement par lyxal_outbound) ; la réponse rend un jeton ou exige le secret client : jamais une opération | réglages |
| `POST /oauth.v2.completeShortTokenRotation` | parcours OAuth 2.0 tenu par lyxal_connect (fn::connect_oauth_begin, échange et renouvellement par lyxal_outbound) ; la réponse rend un jeton ou exige le secret client : jamais une opération | réglages |
| `POST /oauth.v2.exchange` | parcours OAuth 2.0 tenu par lyxal_connect (fn::connect_oauth_begin, échange et renouvellement par lyxal_outbound) ; la réponse rend un jeton ou exige le secret client : jamais une opération | réglages |
| `POST /oauth.v2.user.access` | parcours OAuth 2.0 tenu par lyxal_connect (fn::connect_oauth_begin, échange et renouvellement par lyxal_outbound) ; la réponse rend un jeton ou exige le secret client : jamais une opération | réglages |
| `POST /openid.connect.token` | parcours OAuth 2.0 tenu par lyxal_connect (fn::connect_oauth_begin, échange et renouvellement par lyxal_outbound) ; la réponse rend un jeton ou exige le secret client : jamais une opération | réglages |
| `POST /reminders.add` | dépréciée en mars 2023 : méthodes dégradées ou sans effet selon Slack (déclencheurs planifiés de la plateforme à la place) | réglages |
| `POST /reminders.complete` | dépréciée en mars 2023 : méthodes dégradées ou sans effet selon Slack (déclencheurs planifiés de la plateforme à la place) | réglages |
| `POST /reminders.delete` | dépréciée en mars 2023 : méthodes dégradées ou sans effet selon Slack (déclencheurs planifiés de la plateforme à la place) | réglages |
| `POST /stars.add` | dépréciée en mars 2023 (« Later » remplace les favoris, aucun effet visible) : remplacée par todos_create | réglages |
| `POST /stars.remove` | dépréciée en mars 2023 (« Later » remplace les favoris, aucun effet visible) : remplacée par todos_create | réglages |
| `POST /tooling.tokens.rotate` | jeton de configuration d'application (xoxe-, renouvelé toutes les 12 h par tooling.tokens.rotate) : moyen d'authentification absent des connexions | réglages |
| `POST /users.setActive` | dépréciée en janvier 2018, sans effet : remplacée par users_set_presence | réglages |
| `POST /users.setPhoto` | envoi de fichier en multipart/form-data : encodeur et fonction propre à écrire | réglages |
| `POST /workflows.triggers.permissions.add` | application hébergée par Slack (plateforme Deno, « Run on Slack ») : inaccessible au jeton d'une application extérieure | réglages |
| `POST /workflows.triggers.permissions.list` | application hébergée par Slack (plateforme Deno, « Run on Slack ») : inaccessible au jeton d'une application extérieure | réglages |
| `POST /workflows.triggers.permissions.remove` | application hébergée par Slack (plateforme Deno, « Run on Slack ») : inaccessible au jeton d'une application extérieure | réglages |
| `POST /workflows.triggers.permissions.set` | application hébergée par Slack (plateforme Deno, « Run on Slack ») : inaccessible au jeton d'une application extérieure | réglages |

## Écarts depuis la génération précédente

Version `0.1.1` (spécification `2026-12-20`) : ajouts ou modifications compatibles.
* Ajoutées : `admin_analytics_channels_activity`, `admin_analytics_channels_metadata`, `admin_analytics_members_activity`, `admin_analytics_members_metadata`, `admin_analytics_messages_activity`, `admin_analytics_messages_metadata`, `admin_analytics_slackbot_skills`, `admin_analytics_slackbot_tools`, `admin_apps_activities_list`, `admin_apps_approve`, `admin_apps_approved_list`, `admin_apps_clear_resolution`, `admin_apps_config_lookup`, `admin_apps_config_set`, `admin_apps_mcp_servers_list`, `admin_apps_mcp_servers_permissions_list`, `admin_apps_mcp_servers_permissions_set`, `admin_apps_permissions_add`, `admin_apps_permissions_list`, `admin_apps_permissions_remove`, `admin_apps_permissions_set`, `admin_apps_requests_cancel`, `admin_apps_requests_list`, `admin_apps_restrict`, `admin_apps_restricted_list`, `admin_apps_uninstall`, `admin_audit_anomaly_allow_get_item`, `admin_audit_anomaly_allow_update_item`, `admin_auth_policy_assign_entities`, `admin_auth_policy_get_entities`, `admin_auth_policy_remove_entities`, `admin_barriers_create`, `admin_barriers_delete`, `admin_barriers_list`, `admin_barriers_update`, `admin_conversations_archive`, `admin_conversations_bulk_archive`, `admin_conversations_bulk_delete`, `admin_conversations_bulk_move`, `admin_conversations_bulk_set_exclude_from_slack_ai`, `admin_conversations_bulk_set_properties`, `admin_conversations_convert_to_private`, `admin_conversations_convert_to_public`, `admin_conversations_create`, `admin_conversations_create_for_objects`, `admin_conversations_delete`, `admin_conversations_disconnect_shared`, `admin_conversations_ekm_list_original_connected_channel_info`, `admin_conversations_get_conversation_prefs`, `admin_conversations_get_custom_retention`, `admin_conversations_get_teams`, `admin_conversations_invite`, `admin_conversations_kick`, `admin_conversations_link_objects`, `admin_conversations_lookup`, `admin_conversations_remove_custom_retention`, `admin_conversations_rename`, `admin_conversations_restrict_access_add_group`, `admin_conversations_restrict_access_list_groups`, `admin_conversations_restrict_access_remove_group`, `admin_conversations_search`, `admin_conversations_set_conversation_prefs`, `admin_conversations_set_custom_retention`, `admin_conversations_set_teams`, `admin_conversations_unarchive`, `admin_conversations_unlink_objects`, `admin_emoji_add`, `admin_emoji_add_alias`, `admin_emoji_list`, `admin_emoji_remove`, `admin_emoji_rename`, `admin_functions_list`, `admin_functions_permissions_lookup`, `admin_functions_permissions_set`, `admin_invite_requests_approve`, `admin_invite_requests_approved_list`, `admin_invite_requests_denied_list`, `admin_invite_requests_deny`, `admin_invite_requests_list`, `admin_roles_add_assignments`, `admin_roles_list_assignments`, `admin_roles_remove_assignments`, `admin_slackbot_skills_list`, `admin_slackbot_skills_publish`, `admin_slackbot_skills_set_auto_enabled`, `admin_slackbot_skills_unpublish`, `admin_teams_admins_list`, `admin_teams_create`, `admin_teams_list`, `admin_teams_owners_list`, `admin_teams_settings_info`, `admin_teams_settings_set_default_channels`, `admin_teams_settings_set_description`, `admin_teams_settings_set_discoverability`, `admin_teams_settings_set_icon`, `admin_teams_settings_set_name`, `admin_usergroups_add_channels`, `admin_usergroups_add_teams`, `admin_usergroups_add_users`, `admin_usergroups_create`, `admin_usergroups_fetch`, `admin_usergroups_list_channels`, `admin_usergroups_remove_channels`, `admin_usergroups_remove_teams`, `admin_usergroups_remove_users`, `admin_usergroups_update`, `admin_users_access_pause`, `admin_users_access_resume`, `admin_users_assign`, `admin_users_deactivate`, `admin_users_get_expiration`, `admin_users_invite`, `admin_users_list`, `admin_users_remove`, `admin_users_session_clear_settings`, `admin_users_session_get_settings`, `admin_users_session_invalidate`, `admin_users_session_list`, `admin_users_session_reset`, `admin_users_session_reset_bulk`, `admin_users_session_set_settings`, `admin_users_set_admin`, `admin_users_set_expiration`, `admin_users_set_owner`, `admin_users_set_regular`, `admin_users_unsupported_versions_export`, `admin_workflows_collaborators_add`, `admin_workflows_collaborators_remove`, `admin_workflows_permissions_lookup`, `admin_workflows_search`, `admin_workflows_unpublish`, `agents_sessions_rename`, `agents_sessions_set_status`, `api_test`, `apps_event_authorizations_list`, `assistant_search_context`, `assistant_search_info`, `assistant_threads_set_status`, `assistant_threads_set_suggested_prompts`, `assistant_threads_set_title`, `auth_teams_list`, `blocks_validate`, `bookmarks_add`, `bookmarks_edit`, `bookmarks_list`, `bookmarks_remove`, `bots_info`, `calls_add`, `calls_end`, `calls_info`, `calls_participants_add`, `calls_participants_remove`, `calls_update`, `canvases_access_delete`, `canvases_access_set`, `canvases_create`, `canvases_delete`, `canvases_edit`, `canvases_get_content`, `canvases_sections_lookup`, `chat_append_stream`, `chat_delete`, `chat_delete_scheduled_message`, `chat_get_permalink`, `chat_me_message`, `chat_post_ephemeral`, `chat_post_message`, `chat_schedule_message`, `chat_scheduled_messages_list`, `chat_start_stream`, `chat_stop_stream`, `chat_unfurl`, `chat_update`, `conversations_accept_shared_invite`, `conversations_approve_shared_invite`, `conversations_archive`, `conversations_canvases_create`, `conversations_close`, `conversations_create`, `conversations_decline_shared_invite`, `conversations_external_invite_permissions_set`, `conversations_history`, `conversations_info`, `conversations_invite`, `conversations_invite_shared`, `conversations_join`, `conversations_kick`, `conversations_leave`, `conversations_list`, `conversations_list_connect_invites`, `conversations_mark`, `conversations_members`, `conversations_open`, `conversations_rename`, `conversations_replies`, `conversations_request_shared_invite_approve`, `conversations_request_shared_invite_deny`, `conversations_request_shared_invite_list`, `conversations_set_purpose`, `conversations_set_topic`, `conversations_unarchive`, `dialog_open`, `dnd_end_dnd`, `dnd_end_snooze`, `dnd_info`, `dnd_set_snooze`, `dnd_team_info`, `emoji_list`, `entity_acknowledge_comment_action`, `entity_present_comments`, `entity_present_details`, `files_comments_delete`, `files_complete_upload_external`, `files_delete`, `files_get_upload_url_external`, `files_info`, `files_list`, `files_remote_add`, `files_remote_info`, `files_remote_list`, `files_remote_remove`, `files_remote_share`, `files_remote_update`, `files_revoke_public_url`, `files_shared_public_url`, `migration_exchange`, `openid_connect_user_info`, `pins_add`, `pins_list`, `pins_remove`, `reactions_add`, `reactions_get`, `reactions_list`, `reactions_remove`, `search_all`, `search_files`, `search_messages`, `slack_lists_access_delete`, `slack_lists_access_set`, `slack_lists_create`, `slack_lists_download_get`, `slack_lists_download_start`, `slack_lists_items_create`, `slack_lists_items_delete`, `slack_lists_items_delete_multiple`, `slack_lists_items_info`, `slack_lists_items_list`, `slack_lists_items_update`, `slack_lists_update`, `slackbot_feedback_list`, `slackbot_skill_sets_create`, `slackbot_skill_sets_delete`, `slackbot_skill_sets_info`, `slackbot_skill_sets_items_add`, `slackbot_skill_sets_items_remove`, `slackbot_skill_sets_library_add`, `slackbot_skill_sets_library_remove`, `slackbot_skill_sets_list`, `slackbot_skill_sets_update`, `slackbot_skills_create`, `slackbot_skills_delete`, `slackbot_skills_info`, `slackbot_skills_library_add`, `slackbot_skills_library_remove`, `slackbot_skills_list`, `slackbot_skills_update`, `slackbot_traces_list`, `team_access_logs`, `team_billable_info`, `team_billing_info`, `team_external_teams_disconnect`, `team_external_teams_list`, `team_info`, `team_integration_logs`, `team_preferences_list`, `team_profile_get`, `todos_create`, `todos_list`, `todos_update`, `usergroups_create`, `usergroups_disable`, `usergroups_enable`, `usergroups_list`, `usergroups_update`, `usergroups_users_list`, `usergroups_users_update`, `users_conversations`, `users_delete_photo`, `users_discoverable_contacts_lookup`, `users_get_presence`, `users_identity`, `users_info`, `users_list`, `users_lookup_by_email`, `users_profile_get`, `users_profile_set`, `users_set_presence`, `views_open`, `views_publish`, `views_push`, `views_update`, `workflows_featured_add`, `workflows_featured_list`, `workflows_featured_remove`, `workflows_featured_set`
* En-tête modifié (`connector.json`).

## Points à relire

- [x] `auth` : moyens oauth2_code, bearer : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai auth_test ; « qui suis-je » auth_test
- [x] `cases` : team_integration_logs : exemple de réponse sans /logs : liste vide ajoutée au cas
- [x] `effects` : GET /admin.conversations.bulkSetExcludeFromSlackAi : effet write imposé par les réglages ; GET /admin.conversations.restrictAccess.addGroup : effet write imposé par les réglages ; GET /admin.conversations.restrictAccess.removeGroup : effet write imposé par les réglages ; GET /admin.emoji.add : effet write imposé par les réglages ; GET /admin.emoji.addAlias : effet write imposé par les réglages ; GET /admin.emoji.remove : effet write imposé par les réglages ; GET /admin.emoji.rename : effet write imposé par les réglages ; GET /admin.teams.settings.setDefaultChannels : effet write imposé par les réglages ; GET /admin.teams.settings.setIcon : effet write imposé par les réglages ; GET /conversations.declineSharedInvite : effet write imposé par les réglages ; GET /files.remote.share : effet write imposé par les réglages ; GET /users.deletePhoto : effet write imposé par les réglages ; POST /admin.apps.activities.list : effet read imposé par les réglages ; POST /admin.apps.config.lookup : effet read imposé par les réglages ; POST /admin.apps.mcp.servers.list : effet read imposé par les réglages ; POST /admin.apps.mcp.servers.permissions.list : effet read imposé par les réglages ; POST /admin.apps.permissions.list : effet read imposé par les réglages ; POST /admin.audit.anomaly.allow.getItem : effet read imposé par les réglages ; POST /admin.auth.policy.getEntities : effet read imposé par les réglages ; POST /admin.conversations.ekm.listOriginalConnectedChannelInfo : effet read imposé par les réglages ; POST /admin.conversations.getConversationPrefs : effet read imposé par les réglages ; POST /admin.conversations.getCustomRetention : effet read imposé par les réglages ; POST /admin.conversations.getTeams : effet read imposé par les réglages ; POST /admin.conversations.lookup : effet read imposé par les réglages ; POST /admin.conversations.search : effet read imposé par les réglages ; POST /admin.functions.list : effet read imposé par les réglages ; POST /admin.functions.permissions.lookup : effet read imposé par les réglages ; POST /admin.inviteRequests.approved.list : effet read imposé par les réglages ; POST /admin.inviteRequests.denied.list : effet read imposé par les réglages ; POST /admin.inviteRequests.list : effet read imposé par les réglages ; POST /admin.slackbot.skills.list : effet read imposé par les réglages ; POST /admin.teams.list : effet read imposé par les réglages ; POST /admin.teams.settings.info : effet read imposé par les réglages ; POST /admin.usergroups.fetch : effet read imposé par les réglages ; POST /admin.usergroups.listChannels : effet read imposé par les réglages ; POST /admin.users.list : effet read imposé par les réglages ; POST /admin.users.session.getSettings : effet read imposé par les réglages ; POST /admin.users.session.list : effet read imposé par les réglages ; POST /admin.workflows.permissions.lookup : effet read imposé par les réglages ; POST /admin.workflows.search : effet read imposé par les réglages ; POST /api.test : effet read imposé par les réglages ; POST /apps.event.authorizations.list : effet read imposé par les réglages ; POST /assistant.search.context : effet read imposé par les réglages ; POST /assistant.search.info : effet read imposé par les réglages ; POST /auth.teams.list : effet read imposé par les réglages ; POST /blocks.validate : effet read imposé par les réglages ; POST /bookmarks.list : effet read imposé par les réglages ; POST /calls.info : effet read imposé par les réglages ; POST /canvases.getContent : effet read imposé par les réglages ; POST /canvases.sections.lookup : effet read imposé par les réglages ; POST /chat.scheduledMessages.list : effet read imposé par les réglages ; POST /conversations.listConnectInvites : effet read imposé par les réglages ; POST /conversations.requestSharedInvite.list : effet read imposé par les réglages ; POST /openid.connect.userInfo : effet read imposé par les réglages ; POST /slackLists.download.get : effet read imposé par les réglages ; POST /slackLists.items.info : effet read imposé par les réglages ; POST /slackLists.items.list : effet read imposé par les réglages ; POST /slackbot.feedback.list : effet read imposé par les réglages ; POST /slackbot.skillSets.info : effet read imposé par les réglages ; POST /slackbot.skillSets.list : effet read imposé par les réglages ; POST /slackbot.skills.info : effet read imposé par les réglages ; POST /slackbot.skills.list : effet read imposé par les réglages ; POST /slackbot.traces.list : effet read imposé par les réglages ; POST /team.billing.info : effet read imposé par les réglages ; POST /team.preferences.list : effet read imposé par les réglages ; POST /todos.list : effet read imposé par les réglages ; POST /users.discoverableContacts.lookup : effet read imposé par les réglages ; POST /workflows.featured.list : effet read imposé par les réglages
- [x] `i18n` : clés lyxal_i18n connect.slack.name, connect.slack.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `license` : licence de la spécification : documentation de Slack : aucune licence déclarée, non recopiée, lue pour les noms, méthodes HTTP, arguments, portées et exemples ; slack-api-specs : MIT (Copyright (c) 2017 SlackAPI), non recopiée (seuls ses exemples de réponse sont repris dans la description construite) ; chaînes à l'allure de jetons (xox…-, xapp-) remplacées par « jeton-exemple »
- [x] `pagination` : admin_apps_config_lookup : liste sans pagination reconnue (none) ; admin_conversations_restrict_access_list_groups : liste sans pagination reconnue (none) ; admin_usergroups_list_channels : liste sans pagination reconnue (none) ; bookmarks_list : liste sans pagination reconnue (none) ; canvases_sections_lookup : liste sans pagination reconnue (none) ; pins_list : liste sans pagination reconnue (none) ; usergroups_list : liste sans pagination reconnue (none) ; usergroups_users_list : liste sans pagination reconnue (none) ; workflows_featured_list : liste sans pagination reconnue (none) ; corrigé à la main au lot C9 a (paquet non régénérable à l'identique) : page et count non repris par files_info, reactions_list et team_access_logs (curseur) ; search_messages par numéro de page sous le total rendu
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 1} (documentation du service) et limites des réponses (4 Mio)
- [x] `scopes` : GET /conversations.history : 4 exigences alternatives, portées communes seules exigées ; GET /conversations.info : 4 exigences alternatives, portées communes seules exigées ; GET /conversations.list : 4 exigences alternatives, portées communes seules exigées ; GET /conversations.members : 4 exigences alternatives, portées communes seules exigées ; GET /conversations.replies : 4 exigences alternatives, portées communes seules exigées ; GET /team.externalTeams.list : 2 exigences alternatives, portées communes seules exigées ; GET /users.conversations : 4 exigences alternatives, portées communes seules exigées ; POST /assistant.search.context : 3 exigences alternatives, portées communes seules exigées ; POST /conversations.archive : 5 exigences alternatives, portées communes seules exigées ; POST /conversations.close : 5 exigences alternatives, portées communes seules exigées ; POST /conversations.create : 5 exigences alternatives, portées communes seules exigées ; POST /conversations.invite : 6 exigences alternatives, portées communes seules exigées ; POST /conversations.kick : 2 exigences alternatives, portées communes seules exigées ; POST /conversations.leave : 5 exigences alternatives, portées communes seules exigées ; POST /conversations.mark : 5 exigences alternatives, portées communes seules exigées ; POST /conversations.open : 4 exigences alternatives, portées communes seules exigées ; POST /conversations.rename : 5 exigences alternatives, portées communes seules exigées ; POST /conversations.setPurpose : 8 exigences alternatives, portées communes seules exigées ; POST /conversations.setTopic : 8 exigences alternatives, portées communes seules exigées ; POST /conversations.unarchive : 5 exigences alternatives, portées communes seules exigées ; POST /users.discoverableContacts.lookup : 2 exigences alternatives, portées communes seules exigées ; moyen oauth2_code : 20 portées offertes à l'autorisation (offered_scopes), exigées par aucune opération
- [x] `secrets` : champs au nom secret acceptés avec leur raison ([secrets.exceptions]) : download_url, list_csv_download_url ; entrées au nom secret acceptées avec leur raison ([secrets.inputs]) : assistant_search_context:action_token
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : admin_apps_permissions_remove, admin_auth_policy_remove_entities, admin_barriers_delete, admin_conversations_bulk_delete, admin_conversations_delete, admin_conversations_remove_custom_retention, admin_conversations_restrict_access_remove_group, admin_emoji_remove, admin_roles_remove_assignments, admin_usergroups_remove_channels, admin_usergroups_remove_teams, admin_usergroups_remove_users, admin_users_remove, admin_workflows_collaborators_remove, bookmarks_remove, calls_participants_remove, canvases_access_delete, canvases_delete, chat_delete, chat_delete_scheduled_message, files_comments_delete, files_delete, files_remote_remove, pins_remove, reactions_remove, slack_lists_access_delete, slack_lists_items_delete, slack_lists_items_delete_multiple, slackbot_skill_sets_delete, slackbot_skill_sets_items_remove, slackbot_skill_sets_library_remove, slackbot_skills_delete, slackbot_skills_library_remove, users_delete_photo, workflows_featured_remove
