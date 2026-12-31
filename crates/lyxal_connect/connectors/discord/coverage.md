# Couverture du connecteur `discord`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Discord HTTP API (Preview), version `10` (OpenAPI 3.1.0)
* Empreinte de la spécification : `sha256:151e5dccfa5e3d111fe869c8f13859f17366c40513e7322106357cf38765ead3`
* Source : https://github.com/discord/discord-api-spec (specs/openapi.json, API v10, lue le 2026-12-24)
* Licence de la spécification : MIT (Copyright 2023 Discord), recopiée dans specs/discord/LICENSE
* Version du connecteur : `0.1.0`
* Opérations : 180 générées, 70 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `application` | `activity_instance_get` | `GET /applications/{application_id}/activity-instances/{instance_id}` | read | — | json_pointer |
| `application` | `application_emoji_delete` | `DELETE /applications/{application_id}/emojis/{emoji_id}` | write | — | json_pointer |
| `application` | `application_emoji_get` | `GET /applications/{application_id}/emojis/{emoji_id}` | read | — | json_pointer |
| `application` | `application_emoji_list` | `GET /applications/{application_id}/emojis` | read | — | json_pointer |
| `application` | `application_emoji_update` | `PATCH /applications/{application_id}/emojis/{emoji_id}` | write | — | json_pointer |
| `application` | `application_get` | `GET /applications/{application_id}` | read | — | json_pointer |
| `application` | `application_update` | `PATCH /applications/{application_id}` | write | — | json_pointer |
| `application` | `entitlement_consume` | `POST /applications/{application_id}/entitlements/{entitlement_id}/consume` | write | — | json_pointer |
| `application` | `entitlement_get` | `GET /applications/{application_id}/entitlements/{entitlement_id}` | read | — | json_pointer |
| `application` | `entitlement_list` | `GET /applications/{application_id}/entitlements` | read | — | json_pointer |
| `application` | `my_application_get` | `GET /applications/@me` | read | — | json_pointer |
| `application` | `my_application_update` | `PATCH /applications/@me` | write | — | json_pointer |
| `application` | `my_oauth2_application_get` | `GET /oauth2/applications/@me` | read | — | json_pointer |
| `application` | `role_connection_metadata_list` | `GET /applications/{application_id}/role-connections/metadata` | read | — | json_pointer |
| `application` | `role_connection_metadata_replace` | `PUT /applications/{application_id}/role-connections/metadata` | write | — | json_pointer |
| `application` | `sku_subscription_get` | `GET /skus/{sku_id}/subscriptions/{subscription_id}` | read | — | json_pointer |
| `application` | `sku_subscription_list` | `GET /skus/{sku_id}/subscriptions` | read | — | json_pointer |
| `application` | `test_entitlement_create` | `POST /applications/{application_id}/entitlements` | write | — | json_pointer |
| `application` | `test_entitlement_delete` | `DELETE /applications/{application_id}/entitlements/{entitlement_id}` | write | — | json_pointer |
| `channels` | `channel_delete` | `DELETE /channels/{channel_id}` | write | — | json_pointer |
| `channels` | `channel_follow` | `POST /channels/{channel_id}/followers` | write | — | json_pointer |
| `channels` | `channel_get` | `GET /channels/{channel_id}` | read | — | json_pointer |
| `channels` | `channel_member_permission_get` | `GET /channels/{channel_id}/permissions/member/{user_id}` | read | — | json_pointer |
| `channels` | `channel_permission_delete` | `DELETE /channels/{channel_id}/permissions/{overwrite_id}` | write | — | json_pointer |
| `channels` | `channel_permission_set` | `PUT /channels/{channel_id}/permissions/{overwrite_id}` | write | — | json_pointer |
| `channels` | `channel_role_permission_get` | `GET /channels/{channel_id}/permissions/role/{role_id}` | read | — | json_pointer |
| `channels` | `channel_update` | `PATCH /channels/{channel_id}` | write | — | json_pointer |
| `channels` | `guild_channel_create` | `POST /guilds/{guild_id}/channels` | write | — | json_pointer |
| `channels` | `guild_channel_list` | `GET /guilds/{guild_id}/channels` | read | — | json_pointer |
| `channels` | `guild_channel_reorder` | `PATCH /guilds/{guild_id}/channels` | write | — | json_pointer |
| `channels` | `voice_channel_status_update` | `PUT /channels/{channel_id}/voice-status` | write | — | json_pointer |
| `channels` | `voice_region_list` | `GET /voice/regions` | read | — | json_pointer |
| `commands` | `command_create` | `POST /applications/{application_id}/commands` | write | — | json_pointer |
| `commands` | `command_delete` | `DELETE /applications/{application_id}/commands/{command_id}` | write | — | json_pointer |
| `commands` | `command_get` | `GET /applications/{application_id}/commands/{command_id}` | read | — | json_pointer |
| `commands` | `command_list` | `GET /applications/{application_id}/commands` | read | — | json_pointer |
| `commands` | `command_replace_all` | `PUT /applications/{application_id}/commands` | write | — | json_pointer |
| `commands` | `command_update` | `PATCH /applications/{application_id}/commands/{command_id}` | write | — | json_pointer |
| `commands` | `guild_command_create` | `POST /applications/{application_id}/guilds/{guild_id}/commands` | write | — | json_pointer |
| `commands` | `guild_command_delete` | `DELETE /applications/{application_id}/guilds/{guild_id}/commands/{command_id}` | write | — | json_pointer |
| `commands` | `guild_command_get` | `GET /applications/{application_id}/guilds/{guild_id}/commands/{command_id}` | read | — | json_pointer |
| `commands` | `guild_command_list` | `GET /applications/{application_id}/guilds/{guild_id}/commands` | read | — | json_pointer |
| `commands` | `guild_command_permission_get` | `GET /applications/{application_id}/guilds/{guild_id}/commands/{command_id}/permissions` | read | — | json_pointer |
| `commands` | `guild_command_permission_list` | `GET /applications/{application_id}/guilds/{guild_id}/commands/permissions` | read | — | json_pointer |
| `commands` | `guild_command_permission_set` | `PUT /applications/{application_id}/guilds/{guild_id}/commands/{command_id}/permissions` | write | — | json_pointer |
| `commands` | `guild_command_replace_all` | `PUT /applications/{application_id}/guilds/{guild_id}/commands` | write | — | json_pointer |
| `commands` | `guild_command_update` | `PATCH /applications/{application_id}/guilds/{guild_id}/commands/{command_id}` | write | — | json_pointer |
| `events` | `scheduled_event_create` | `POST /guilds/{guild_id}/scheduled-events` | write | — | json_pointer |
| `events` | `scheduled_event_delete` | `DELETE /guilds/{guild_id}/scheduled-events/{guild_scheduled_event_id}` | write | — | json_pointer |
| `events` | `scheduled_event_exception_create` | `POST /guilds/{guild_id}/scheduled-events/{guild_scheduled_event_id}/exceptions` | write | — | json_pointer |
| `events` | `scheduled_event_exception_delete` | `DELETE /guilds/{guild_id}/scheduled-events/{guild_scheduled_event_id}/exceptions/{exception_id}` | write | — | json_pointer |
| `events` | `scheduled_event_exception_update` | `PATCH /guilds/{guild_id}/scheduled-events/{guild_scheduled_event_id}/exceptions/{exception_id}` | write | — | json_pointer |
| `events` | `scheduled_event_exception_user_list` | `GET /guilds/{guild_id}/scheduled-events/{guild_scheduled_event_id}/{guild_scheduled_event_exception_id}/users` | read | — | json_pointer |
| `events` | `scheduled_event_get` | `GET /guilds/{guild_id}/scheduled-events/{guild_scheduled_event_id}` | read | — | json_pointer |
| `events` | `scheduled_event_list` | `GET /guilds/{guild_id}/scheduled-events` | read | — | json_pointer |
| `events` | `scheduled_event_update` | `PATCH /guilds/{guild_id}/scheduled-events/{guild_scheduled_event_id}` | write | — | json_pointer |
| `events` | `scheduled_event_user_count` | `GET /guilds/{guild_id}/scheduled-events/{guild_scheduled_event_id}/users/counts` | read | — | json_pointer |
| `events` | `scheduled_event_user_list` | `GET /guilds/{guild_id}/scheduled-events/{guild_scheduled_event_id}/users` | read | cursor_param | json_pointer |
| `events` | `stage_instance_create` | `POST /stage-instances` | write | — | json_pointer |
| `events` | `stage_instance_delete` | `DELETE /stage-instances/{channel_id}` | write | — | json_pointer |
| `events` | `stage_instance_get` | `GET /stage-instances/{channel_id}` | read | — | json_pointer |
| `events` | `stage_instance_update` | `PATCH /stage-instances/{channel_id}` | write | — | json_pointer |
| `expressions` | `channel_sound_play` | `POST /channels/{channel_id}/send-soundboard-sound` | write | — | json_pointer |
| `expressions` | `guild_emoji_delete` | `DELETE /guilds/{guild_id}/emojis/{emoji_id}` | write | — | json_pointer |
| `expressions` | `guild_emoji_get` | `GET /guilds/{guild_id}/emojis/{emoji_id}` | read | — | json_pointer |
| `expressions` | `guild_emoji_list` | `GET /guilds/{guild_id}/emojis` | read | — | json_pointer |
| `expressions` | `guild_emoji_update` | `PATCH /guilds/{guild_id}/emojis/{emoji_id}` | write | — | json_pointer |
| `expressions` | `guild_sound_delete` | `DELETE /guilds/{guild_id}/soundboard-sounds/{sound_id}` | write | — | json_pointer |
| `expressions` | `guild_sound_get` | `GET /guilds/{guild_id}/soundboard-sounds/{sound_id}` | read | — | json_pointer |
| `expressions` | `guild_sound_list` | `GET /guilds/{guild_id}/soundboard-sounds` | read | — | json_pointer |
| `expressions` | `guild_sound_update` | `PATCH /guilds/{guild_id}/soundboard-sounds/{sound_id}` | write | — | json_pointer |
| `expressions` | `guild_sticker_delete` | `DELETE /guilds/{guild_id}/stickers/{sticker_id}` | write | — | json_pointer |
| `expressions` | `guild_sticker_get` | `GET /guilds/{guild_id}/stickers/{sticker_id}` | read | — | json_pointer |
| `expressions` | `guild_sticker_list` | `GET /guilds/{guild_id}/stickers` | read | — | json_pointer |
| `expressions` | `guild_sticker_update` | `PATCH /guilds/{guild_id}/stickers/{sticker_id}` | write | — | json_pointer |
| `expressions` | `soundboard_default_sound_list` | `GET /soundboard-default-sounds` | read | — | json_pointer |
| `expressions` | `sticker_get` | `GET /stickers/{sticker_id}` | read | — | json_pointer |
| `expressions` | `sticker_pack_get` | `GET /sticker-packs/{pack_id}` | read | — | json_pointer |
| `expressions` | `sticker_pack_list` | `GET /sticker-packs` | read | — | json_pointer |
| `guilds` | `guild_get` | `GET /guilds/{guild_id}` | read | — | json_pointer |
| `guilds` | `guild_integration_delete` | `DELETE /guilds/{guild_id}/integrations/{integration_id}` | write | — | json_pointer |
| `guilds` | `guild_integration_list` | `GET /guilds/{guild_id}/integrations` | read | — | json_pointer |
| `guilds` | `guild_new_member_welcome_get` | `GET /guilds/{guild_id}/new-member-welcome` | read | — | json_pointer |
| `guilds` | `guild_onboarding_get` | `GET /guilds/{guild_id}/onboarding` | read | — | json_pointer |
| `guilds` | `guild_onboarding_replace` | `PUT /guilds/{guild_id}/onboarding` | write | — | json_pointer |
| `guilds` | `guild_preview_get` | `GET /guilds/{guild_id}/preview` | read | — | json_pointer |
| `guilds` | `guild_update` | `PATCH /guilds/{guild_id}` | write | — | json_pointer |
| `guilds` | `guild_voice_region_list` | `GET /guilds/{guild_id}/regions` | read | — | json_pointer |
| `guilds` | `guild_welcome_screen_get` | `GET /guilds/{guild_id}/welcome-screen` | read | — | json_pointer |
| `guilds` | `guild_welcome_screen_update` | `PATCH /guilds/{guild_id}/welcome-screen` | write | — | json_pointer |
| `guilds` | `guild_widget_get` | `GET /guilds/{guild_id}/widget.json` | read | — | json_pointer |
| `guilds` | `guild_widget_setting_get` | `GET /guilds/{guild_id}/widget` | read | — | json_pointer |
| `guilds` | `guild_widget_setting_update` | `PATCH /guilds/{guild_id}/widget` | write | — | json_pointer |
| `guilds` | `my_guild_leave` | `DELETE /users/@me/guilds/{guild_id}` | write | — | json_pointer |
| `guilds` | `my_guild_list` | `GET /users/@me/guilds` | read | — | json_pointer |
| `members` | `guild_ban_create` | `PUT /guilds/{guild_id}/bans/{user_id}` | write | — | json_pointer |
| `members` | `guild_ban_delete` | `DELETE /guilds/{guild_id}/bans/{user_id}` | write | — | json_pointer |
| `members` | `guild_ban_get` | `GET /guilds/{guild_id}/bans/{user_id}` | read | — | json_pointer |
| `members` | `guild_ban_list` | `GET /guilds/{guild_id}/bans` | read | — | json_pointer |
| `members` | `guild_join_request_decide` | `PATCH /guilds/{guild_id}/requests/{request_id}` | write | — | json_pointer |
| `members` | `guild_join_request_list` | `GET /guilds/{guild_id}/requests` | read | — | json_pointer |
| `members` | `guild_member_get` | `GET /guilds/{guild_id}/members/{user_id}` | read | — | json_pointer |
| `members` | `guild_member_kick` | `DELETE /guilds/{guild_id}/members/{user_id}` | write | — | json_pointer |
| `members` | `guild_member_list` | `GET /guilds/{guild_id}/members` | read | cursor_param | json_pointer |
| `members` | `guild_member_permission_get` | `GET /guilds/{guild_id}/permissions/member/{user_id}` | read | — | json_pointer |
| `members` | `guild_member_role_add` | `PUT /guilds/{guild_id}/members/{user_id}/roles/{role_id}` | write | — | json_pointer |
| `members` | `guild_member_role_remove` | `DELETE /guilds/{guild_id}/members/{user_id}/roles/{role_id}` | write | — | json_pointer |
| `members` | `guild_member_search` | `GET /guilds/{guild_id}/members/search` | read | — | json_pointer |
| `members` | `guild_member_update` | `PATCH /guilds/{guild_id}/members/{user_id}` | write | — | json_pointer |
| `members` | `guild_prune` | `POST /guilds/{guild_id}/prune` | write | — | json_pointer |
| `members` | `guild_prune_preview` | `GET /guilds/{guild_id}/prune` | read | — | json_pointer |
| `members` | `my_guild_member_get` | `GET /users/@me/guilds/{guild_id}/member` | read | — | json_pointer |
| `members` | `my_guild_member_update` | `PATCH /guilds/{guild_id}/members/@me` | write | — | json_pointer |
| `members` | `my_voice_state_get` | `GET /guilds/{guild_id}/voice-states/@me` | read | — | json_pointer |
| `members` | `my_voice_state_update` | `PATCH /guilds/{guild_id}/voice-states/@me` | write | — | json_pointer |
| `members` | `voice_state_get` | `GET /guilds/{guild_id}/voice-states/{user_id}` | read | — | json_pointer |
| `members` | `voice_state_update` | `PATCH /guilds/{guild_id}/voice-states/{user_id}` | write | — | json_pointer |
| `messages` | `channel_message_bulk_delete` | `POST /channels/{channel_id}/messages/bulk-delete` | write | — | json_pointer |
| `messages` | `channel_message_crosspost` | `POST /channels/{channel_id}/messages/{message_id}/crosspost` | write | — | json_pointer |
| `messages` | `channel_message_delete` | `DELETE /channels/{channel_id}/messages/{message_id}` | write | — | json_pointer |
| `messages` | `channel_message_get` | `GET /channels/{channel_id}/messages/{message_id}` | read | — | json_pointer |
| `messages` | `channel_message_list` | `GET /channels/{channel_id}/messages` | read | — | json_pointer |
| `messages` | `channel_message_send` | `POST /channels/{channel_id}/messages` | write | — | json_pointer |
| `messages` | `channel_message_update` | `PATCH /channels/{channel_id}/messages/{message_id}` | write | — | json_pointer |
| `messages` | `channel_pin_add` | `PUT /channels/{channel_id}/messages/pins/{message_id}` | write | — | json_pointer |
| `messages` | `channel_pin_list` | `GET /channels/{channel_id}/messages/pins` | read | cursor_param | json_pointer |
| `messages` | `channel_pin_remove` | `DELETE /channels/{channel_id}/messages/pins/{message_id}` | write | — | json_pointer |
| `messages` | `channel_typing_start` | `POST /channels/{channel_id}/typing` | write | — | json_pointer |
| `messages` | `direct_message_channel_open` | `POST /users/@me/channels` | write | — | json_pointer |
| `messages` | `guild_message_search` | `GET /guilds/{guild_id}/messages/search` | read | — | json_pointer |
| `messages` | `message_emoji_reaction_clear` | `DELETE /channels/{channel_id}/messages/{message_id}/reactions/{emoji_name}` | write | — | json_pointer |
| `messages` | `message_reaction_add` | `PUT /channels/{channel_id}/messages/{message_id}/reactions/{emoji_name}/@me` | write | — | json_pointer |
| `messages` | `message_reaction_clear` | `DELETE /channels/{channel_id}/messages/{message_id}/reactions` | write | — | json_pointer |
| `messages` | `message_reaction_remove` | `DELETE /channels/{channel_id}/messages/{message_id}/reactions/{emoji_name}/@me` | write | — | json_pointer |
| `messages` | `message_reaction_user_list` | `GET /channels/{channel_id}/messages/{message_id}/reactions/{emoji_name}` | read | cursor_param | json_pointer |
| `messages` | `message_user_reaction_remove` | `DELETE /channels/{channel_id}/messages/{message_id}/reactions/{emoji_name}/{user_id}` | write | — | json_pointer |
| `messages` | `poll_answer_voter_list` | `GET /channels/{channel_id}/polls/{message_id}/answers/{answer_id}` | read | cursor_param | json_pointer |
| `messages` | `poll_expire` | `POST /channels/{channel_id}/polls/{message_id}/expire` | write | — | json_pointer |
| `moderation` | `auto_moderation_rule_create` | `POST /guilds/{guild_id}/auto-moderation/rules` | write | — | json_pointer |
| `moderation` | `auto_moderation_rule_delete` | `DELETE /guilds/{guild_id}/auto-moderation/rules/{rule_id}` | write | — | json_pointer |
| `moderation` | `auto_moderation_rule_get` | `GET /guilds/{guild_id}/auto-moderation/rules/{rule_id}` | read | — | json_pointer |
| `moderation` | `auto_moderation_rule_list` | `GET /guilds/{guild_id}/auto-moderation/rules` | read | — | json_pointer |
| `moderation` | `auto_moderation_rule_update` | `PATCH /guilds/{guild_id}/auto-moderation/rules/{rule_id}` | write | — | json_pointer |
| `moderation` | `guild_audit_log_get` | `GET /guilds/{guild_id}/audit-logs` | read | — | json_pointer |
| `moderation` | `guild_incident_action_update` | `PUT /guilds/{guild_id}/incident-actions` | write | — | json_pointer |
| `roles` | `guild_role_create` | `POST /guilds/{guild_id}/roles` | write | — | json_pointer |
| `roles` | `guild_role_delete` | `DELETE /guilds/{guild_id}/roles/{role_id}` | write | — | json_pointer |
| `roles` | `guild_role_get` | `GET /guilds/{guild_id}/roles/{role_id}` | read | — | json_pointer |
| `roles` | `guild_role_list` | `GET /guilds/{guild_id}/roles` | read | — | json_pointer |
| `roles` | `guild_role_member_count_get` | `GET /guilds/{guild_id}/roles/member-counts` | read | — | json_pointer |
| `roles` | `guild_role_permission_get` | `GET /guilds/{guild_id}/permissions/role/{role_id}` | read | — | json_pointer |
| `roles` | `guild_role_reorder` | `PATCH /guilds/{guild_id}/roles` | write | — | json_pointer |
| `roles` | `guild_role_update` | `PATCH /guilds/{guild_id}/roles/{role_id}` | write | — | json_pointer |
| `threads` | `channel_thread_create` | `POST /channels/{channel_id}/threads` | write | — | json_pointer |
| `threads` | `channel_thread_search` | `GET /channels/{channel_id}/threads/search` | read | — | json_pointer |
| `threads` | `guild_active_thread_list` | `GET /guilds/{guild_id}/threads/active` | read | — | json_pointer |
| `threads` | `message_thread_create` | `POST /channels/{channel_id}/messages/{message_id}/threads` | write | — | json_pointer |
| `threads` | `my_private_archived_thread_list` | `GET /channels/{channel_id}/users/@me/threads/archived/private` | read | cursor_param | json_pointer |
| `threads` | `private_archived_thread_list` | `GET /channels/{channel_id}/threads/archived/private` | read | cursor_param | json_pointer |
| `threads` | `public_archived_thread_list` | `GET /channels/{channel_id}/threads/archived/public` | read | cursor_param | json_pointer |
| `threads` | `thread_join` | `PUT /channels/{channel_id}/thread-members/@me` | write | — | json_pointer |
| `threads` | `thread_leave` | `DELETE /channels/{channel_id}/thread-members/@me` | write | — | json_pointer |
| `threads` | `thread_member_add` | `PUT /channels/{channel_id}/thread-members/{user_id}` | write | — | json_pointer |
| `threads` | `thread_member_get` | `GET /channels/{channel_id}/thread-members/{user_id}` | read | — | json_pointer |
| `threads` | `thread_member_list` | `GET /channels/{channel_id}/thread-members` | read | — | json_pointer |
| `threads` | `thread_member_remove` | `DELETE /channels/{channel_id}/thread-members/{user_id}` | write | — | json_pointer |
| `users` | `my_authorization_get` | `GET /oauth2/@me` | read | — | json_pointer |
| `users` | `my_connection_list` | `GET /users/@me/connections` | read | — | json_pointer |
| `users` | `my_entitlement_list` | `GET /users/@me/applications/{application_id}/entitlements` | read | — | json_pointer |
| `users` | `my_openid_profile_get` | `GET /oauth2/userinfo` | read | — | json_pointer |
| `users` | `my_role_connection_delete` | `DELETE /users/@me/applications/{application_id}/role-connection` | write | — | json_pointer |
| `users` | `my_role_connection_get` | `GET /users/@me/applications/{application_id}/role-connection` | read | — | json_pointer |
| `users` | `my_role_connection_update` | `PUT /users/@me/applications/{application_id}/role-connection` | write | — | json_pointer |
| `users` | `my_user_update` | `PATCH /users/@me` | write | — | json_pointer |
| `users` | `user_get` | `GET /users/{user_id}` | read | — | json_pointer |
| `webhooks` | `channel_webhook_list` | `GET /channels/{channel_id}/webhooks` | read | — | json_pointer |
| `webhooks` | `guild_webhook_list` | `GET /guilds/{guild_id}/webhooks` | read | — | json_pointer |
| `webhooks` | `webhook_delete` | `DELETE /webhooks/{webhook_id}` | write | — | json_pointer |
| `webhooks` | `webhook_get` | `GET /webhooks/{webhook_id}` | read | — | json_pointer |
| `webhooks` | `webhook_update` | `PATCH /webhooks/{webhook_id}` | write | — | json_pointer |

Écrites à la main et gardées : `user_whoami`.

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `DELETE /channels/{channel_id}/pins/{message_id}` | dépréciée (deprecated_delete_pin) : remplacée par /messages/pins | réglages |
| `DELETE /channels/{channel_id}/recipients/{user_id}` | groupe de messages privés : ouvert par le seul jeton d'accès de ses membres, sans usage par un robot | réglages |
| `DELETE /guilds/{guild_id}/templates/{code}` | porte le code d'un modèle dans le chemin : qui le détient recopie la structure du serveur | réglages |
| `DELETE /invites/{code}` | porte un code d'invitation dans le chemin | réglages |
| `DELETE /invites/{code}/target-users/{user_id}` | porte un code d'invitation dans le chemin | réglages |
| `DELETE /lobbies/{lobby_id}` | salons de jeu (Social SDK) : hors du périmètre | réglages |
| `DELETE /lobbies/{lobby_id}/members/@me` | salons de jeu (Social SDK) : hors du périmètre | réglages |
| `DELETE /lobbies/{lobby_id}/members/{user_id}` | salons de jeu (Social SDK) : hors du périmètre | réglages |
| `DELETE /webhooks/{webhook_id}/{webhook_token}` | porte le jeton du webhook dans le chemin | réglages |
| `DELETE /webhooks/{webhook_id}/{webhook_token}/messages/@original` | porte le jeton du webhook ou de l'interaction dans le chemin | réglages |
| `DELETE /webhooks/{webhook_id}/{webhook_token}/messages/{message_id}` | porte le jeton du webhook ou de l'interaction dans le chemin | réglages |
| `GET /channels/{channel_id}/invites` | rend des codes d'invitation : qui en détient un entre dans le serveur | réglages |
| `GET /channels/{channel_id}/pins` | dépréciée (deprecated_list_pins) : remplacée par /messages/pins | réglages |
| `GET /gateway` | adresse du flux WebSocket (Gateway) : sans usage par une opération | réglages |
| `GET /gateway/bot` | adresse du flux WebSocket (Gateway) : sans usage par une opération | réglages |
| `GET /guilds/templates/{code}` | porte le code d'un modèle dans le chemin : qui le détient recopie la structure du serveur | réglages |
| `GET /guilds/{guild_id}/invites` | rend des codes d'invitation : qui en détient un entre dans le serveur | réglages |
| `GET /guilds/{guild_id}/templates` | rend les codes des modèles du serveur : qui en détient un recopie sa structure | réglages |
| `GET /guilds/{guild_id}/vanity-url` | rend le code d'invitation personnalisé du serveur | réglages |
| `GET /guilds/{guild_id}/widget.png` | image publique du widget : son adresse suffit, sans appel authentifié | réglages |
| `GET /invites/{code}` | porte un code d'invitation dans le chemin | réglages |
| `GET /invites/{code}/target-users` | porte un code d'invitation dans le chemin | réglages |
| `GET /invites/{code}/target-users/job-status` | porte un code d'invitation dans le chemin | réglages |
| `GET /lobbies/{lobby_id}` | salons de jeu (Social SDK) : hors du périmètre | réglages |
| `GET /lobbies/{lobby_id}/messages` | salons de jeu (Social SDK) : hors du périmètre | réglages |
| `GET /oauth2/keys` | clés publiques OpenID : sans usage par une opération | réglages |
| `GET /users/@me` | écrite à la main (user_whoami) : seuls l'identifiant et le nom du compte sont rendus | réglages |
| `GET /webhooks/{webhook_id}/{webhook_token}` | porte le jeton du webhook dans le chemin | réglages |
| `GET /webhooks/{webhook_id}/{webhook_token}/messages/@original` | porte le jeton du webhook ou de l'interaction dans le chemin | réglages |
| `GET /webhooks/{webhook_id}/{webhook_token}/messages/{message_id}` | porte le jeton du webhook ou de l'interaction dans le chemin | réglages |
| `PATCH /guilds/{guild_id}/templates/{code}` | porte le code d'un modèle dans le chemin : qui le détient recopie la structure du serveur | réglages |
| `PATCH /lobbies/{lobby_id}` | salons de jeu (Social SDK) : hors du périmètre | réglages |
| `PATCH /lobbies/{lobby_id}/channel-linking` | salons de jeu (Social SDK) : hors du périmètre | réglages |
| `PATCH /webhooks/{webhook_id}/{webhook_token}` | porte le jeton du webhook dans le chemin | réglages |
| `PATCH /webhooks/{webhook_id}/{webhook_token}/messages/@original` | porte le jeton du webhook ou de l'interaction dans le chemin | réglages |
| `PATCH /webhooks/{webhook_id}/{webhook_token}/messages/{message_id}` | porte le jeton du webhook ou de l'interaction dans le chemin | réglages |
| `POST /applications/{application_id}/attachment` | envoi de fichier (multipart) | réglages |
| `POST /applications/{application_id}/emojis` | image exigée en adresse data: dans le corps JSON : aucune règle du Core ne la contrôle | réglages |
| `POST /channels/{channel_id}/invites` | rend un code d'invitation : qui le détient entre dans le serveur | réglages |
| `POST /channels/{channel_id}/webhooks` | rend le jeton du webhook créé : tout son objet est un secret | réglages |
| `POST /guilds/{guild_id}/bulk-ban` | résultat rendu personne par personne (banned_users, failed_users) dans un 200 : un refus passerait pour un succès | réglages |
| `POST /guilds/{guild_id}/emojis` | image exigée en adresse data: dans le corps JSON : aucune règle du Core ne la contrôle | réglages |
| `POST /guilds/{guild_id}/soundboard-sounds` | son exigé en adresse data: dans le corps JSON : aucune règle du Core ne la contrôle | réglages |
| `POST /guilds/{guild_id}/stickers` | envoi de fichier (multipart) | réglages |
| `POST /guilds/{guild_id}/templates` | rend le code d'un modèle du serveur : qui le détient recopie sa structure | réglages |
| `POST /interactions/{interaction_id}/{interaction_token}/callback` | porte le jeton d'une interaction dans le chemin | réglages |
| `POST /invites/{code}/target-users/bulk-add` | porte un code d'invitation dans le chemin | réglages |
| `POST /invites/{code}/target-users/bulk-delete` | porte un code d'invitation dans le chemin | réglages |
| `POST /lobbies` | salons de jeu (Social SDK) : hors du périmètre | réglages |
| `POST /lobbies/{lobby_id}/members/@me/invites` | rend un code d'invitation : qui le détient entre dans le serveur | réglages |
| `POST /lobbies/{lobby_id}/members/bulk` | salons de jeu (Social SDK) : hors du périmètre | réglages |
| `POST /lobbies/{lobby_id}/members/{user_id}/invites` | rend un code d'invitation : qui le détient entre dans le serveur | réglages |
| `POST /lobbies/{lobby_id}/messages` | salons de jeu (Social SDK) : hors du périmètre | réglages |
| `POST /partner-sdk/provisional-accounts/unmerge` | reçoit un jeton extérieur et le secret de l'application | réglages |
| `POST /partner-sdk/provisional-accounts/unmerge/bot` | comptes provisoires des jeux (Social SDK) : hors du périmètre | réglages |
| `POST /partner-sdk/token` | échange un jeton extérieur contre des jetons d'accès | réglages |
| `POST /partner-sdk/token/bot` | rend des jetons d'accès | réglages |
| `POST /webhooks/{webhook_id}/{webhook_token}` | porte le jeton du webhook ou de l'interaction dans le chemin | réglages |
| `POST /webhooks/{webhook_id}/{webhook_token}/github` | porte le jeton du webhook dans le chemin | réglages |
| `POST /webhooks/{webhook_id}/{webhook_token}/slack` | porte le jeton du webhook dans le chemin | réglages |
| `PUT /channels/{channel_id}/pins/{message_id}` | dépréciée (deprecated_create_pin) : remplacée par /messages/pins | réglages |
| `PUT /channels/{channel_id}/recipients/{user_id}` | reçoit le jeton d'accès OAuth 2.0 de la personne ajoutée | réglages |
| `PUT /guilds/{guild_id}/members/{user_id}` | reçoit le jeton d'accès OAuth 2.0 de la personne ajoutée | réglages |
| `PUT /guilds/{guild_id}/templates/{code}` | porte le code d'un modèle dans le chemin : qui le détient recopie la structure du serveur | réglages |
| `PUT /invites/{code}/target-users` | porte un code d'invitation dans le chemin | réglages |
| `PUT /invites/{code}/target-users/{user_id}` | porte un code d'invitation dans le chemin | réglages |
| `PUT /lobbies` | reçoit le secret du salon de jeu (Social SDK) | réglages |
| `PUT /lobbies/{lobby_id}/members/{user_id}` | salons de jeu (Social SDK) : hors du périmètre | réglages |
| `PUT /lobbies/{lobby_id}/messages/{message_id}/moderation-metadata` | salons de jeu (Social SDK) : hors du périmètre | réglages |
| `PUT /partner-sdk/dms/{user_id_1}/{user_id_2}/messages/{message_id}/moderation-metadata` | messages privés des jeux (Social SDK) : hors du périmètre | réglages |

## Écarts depuis la génération précédente

Première génération (version `0.1.0`, spécification `10`).

## Points à relire

- [x] `auth` : moyens bearer, oauth2_code : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai user_whoami ; « qui suis-je » user_whoami
- [x] `i18n` : clés lyxal_i18n connect.discord.name, connect.discord.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : PATCH /applications/@me : propriétés du corps non reprises (réglages [inputs.body_omitted]) : cover_image, event_webhooks_url, icon, interactions_endpoint_url, role_connections_verification_url ; PATCH /applications/{application_id} : propriétés du corps non reprises (réglages [inputs.body_omitted]) : cover_image, event_webhooks_url, icon, interactions_endpoint_url, role_connections_verification_url ; PATCH /guilds/{guild_id} : propriétés du corps non reprises (réglages [inputs.body_omitted]) : banner, discovery_splash, home_header, icon, splash ; PATCH /guilds/{guild_id}/members/@me : propriétés du corps non reprises (réglages [inputs.body_omitted]) : avatar, banner ; PATCH /guilds/{guild_id}/roles/{role_id} : propriétés du corps non reprises (réglages [inputs.body_omitted]) : icon ; PATCH /users/@me : propriétés du corps non reprises (réglages [inputs.body_omitted]) : avatar, banner ; PATCH /webhooks/{webhook_id} : propriétés du corps non reprises (réglages [inputs.body_omitted]) : avatar ; POST /channels/{channel_id}/messages : propriétés du corps non reprises (réglages [inputs.body_omitted]) : attachments ; POST /guilds/{guild_id}/roles : propriétés du corps non reprises (réglages [inputs.body_omitted]) : icon ; POST /users/@me/channels : propriétés du corps non reprises (réglages [inputs.body_omitted]) : access_tokens, nicks ; channel_message_send.nonce : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; channel_message_send.poll.answers[].poll_media.emoji : objet de plus de 4 niveaux, taille sérialisée bornée ; channel_thread_search.tag : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; entitlement_list.sku_ids : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; guild_prune.include_roles : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; guild_prune_preview.include_roles : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; my_entitlement_list.sku_ids : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; scheduled_event_user_list.before : non repris, contraire au curseur de la pagination
- [x] `license` : licence de la spécification : MIT (Copyright 2023 Discord), recopiée dans specs/discord/LICENSE
- [x] `output` : guild_command_permission_get : réponse entière (application_id, guild_id, id à côté de permissions) ; guild_welcome_screen_get : réponse entière (description à côté de welcome_channels) ; my_authorization_get : réponse entière (application, expires, user à côté de scopes) ; my_guild_member_get : réponse entière (avatar, avatar_decoration_data, banner, collectibles, communication_disabled_until, deaf… à côté de roles)
- [x] `pagination` : application_emoji_list : liste sans pagination reconnue (none) ; guild_join_request_list : liste sans pagination reconnue (none) ; guild_sound_list : liste sans pagination reconnue (none) ; sticker_pack_list : liste sans pagination reconnue (none)
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 50} (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs au nom secret acceptés avec leur raison ([secrets.exceptions]) : last_pin_timestamp ; champs secrets retirés des réponses (output.redact) : /**/attachments/*/url (13), /**/embeds/*/audio/url (13), /**/embeds/*/author/icon_url (13), /**/embeds/*/footer/icon_url (13), /**/embeds/*/image/url (13), /**/embeds/*/thumbnail/url (13), /**/embeds/*/video/url (13), /**/file/url (13), /**/media/url (13), /audit_log_entries/*/changes (1), /webhooks/*/url (1), event_webhooks_url (5), instant_invite (1), interactions_endpoint_url (5), proxy_icon_url (13), proxy_url (13), role_connections_verification_url (5), session_id (2), token (5), url (4), vanity_url_code (2)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : application_emoji_delete, auto_moderation_rule_delete, channel_delete, channel_message_bulk_delete, channel_message_delete, channel_permission_delete, channel_permission_set, channel_pin_remove, command_delete, command_replace_all, guild_ban_create, guild_ban_delete, guild_command_delete, guild_command_replace_all, guild_emoji_delete, guild_integration_delete, guild_member_kick, guild_member_role_add, guild_member_role_remove, guild_prune, guild_role_delete, guild_sound_delete, guild_sticker_delete, guild_update, message_emoji_reaction_clear, message_reaction_clear, message_reaction_remove, message_user_reaction_remove, my_guild_leave, my_role_connection_delete, scheduled_event_delete, scheduled_event_exception_delete, stage_instance_delete, test_entitlement_delete, thread_leave, thread_member_remove, webhook_delete
