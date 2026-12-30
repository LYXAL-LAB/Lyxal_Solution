# Couverture du connecteur `dropbox`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Dropbox API v2, version `2026-12-03` (Dropbox Stone)
* Empreinte de la spécification : `sha256:5928bf795c4483de21d64ba09231a80f5013d8de7c488acca8794a29fa2c5218`
* Source : https://github.com/dropbox/dropbox-api-spec (commit 505b07fc116f37a48dc78dba0aa64c09a5b17c85 du 2026-12-03, lu le 2026-12-05)
* Licence de la spécification : MIT (Copyright (c) 2020 Dropbox Inc.), recopiée avec sa licence dans crates/lyxal_connect/specs/dropbox/LICENSE ; seule modification : exemple de jeton de auth.stone (TokenFromOAuth1Result) remplacé par jeton-exemple, refusé par la protection des envois de GitHub ; l empreinte notée diffère donc de celle de l archive
* Version du connecteur : `0.1.0`
* Opérations : 191 générées, 93 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `account` | `account_delete_profile_photo` | `POST /account/delete_profile_photo` | write | — | json_pointer |
| `account` | `account_set_profile_photo` | `POST /account/set_profile_photo` | write | — | json_pointer |
| `auth` | `auth_token_revoke` | `POST /auth/token/revoke` | write | — | json_pointer |
| `contacts` | `contacts_delete_manual_contacts` | `POST /contacts/delete_manual_contacts` | write | — | json_pointer |
| `contacts` | `contacts_delete_manual_contacts_batch` | `POST /contacts/delete_manual_contacts_batch` | write | — | json_pointer |
| `file_properties` | `file_properties_properties_add` | `POST /file_properties/properties/add` | write | — | json_pointer |
| `file_properties` | `file_properties_properties_overwrite` | `POST /file_properties/properties/overwrite` | write | — | json_pointer |
| `file_properties` | `file_properties_properties_remove` | `POST /file_properties/properties/remove` | write | — | json_pointer |
| `file_properties` | `file_properties_properties_search` | `POST /file_properties/properties/search` | read | continue_operation | json_pointer |
| `file_properties` | `file_properties_properties_search_continue` | `POST /file_properties/properties/search/continue` | read | continue_operation | json_pointer |
| `file_properties` | `file_properties_properties_update` | `POST /file_properties/properties/update` | write | — | json_pointer |
| `file_properties` | `file_properties_templates_add_for_team` | `POST /file_properties/templates/add_for_team` | write | — | json_pointer |
| `file_properties` | `file_properties_templates_add_for_user` | `POST /file_properties/templates/add_for_user` | write | — | json_pointer |
| `file_properties` | `file_properties_templates_get_for_team` | `POST /file_properties/templates/get_for_team` | write | — | json_pointer |
| `file_properties` | `file_properties_templates_get_for_user` | `POST /file_properties/templates/get_for_user` | read | — | json_pointer |
| `file_properties` | `file_properties_templates_list_for_team` | `POST /file_properties/templates/list_for_team` | write | — | json_pointer |
| `file_properties` | `file_properties_templates_list_for_user` | `POST /file_properties/templates/list_for_user` | read | — | json_pointer |
| `file_properties` | `file_properties_templates_remove_for_team` | `POST /file_properties/templates/remove_for_team` | write | — | json_pointer |
| `file_properties` | `file_properties_templates_remove_for_user` | `POST /file_properties/templates/remove_for_user` | write | — | json_pointer |
| `file_properties` | `file_properties_templates_update_for_team` | `POST /file_properties/templates/update_for_team` | write | — | json_pointer |
| `file_properties` | `file_properties_templates_update_for_user` | `POST /file_properties/templates/update_for_user` | write | — | json_pointer |
| `file_requests` | `file_requests_count` | `POST /file_requests/count` | read | — | json_pointer |
| `file_requests` | `file_requests_create` | `POST /file_requests/create` | write | — | json_pointer |
| `file_requests` | `file_requests_delete` | `POST /file_requests/delete` | write | — | json_pointer |
| `file_requests` | `file_requests_delete_all_closed` | `POST /file_requests/delete_all_closed` | write | — | json_pointer |
| `file_requests` | `file_requests_get` | `POST /file_requests/get` | read | — | json_pointer |
| `file_requests` | `file_requests_list` | `POST /file_requests/list` | read | — | json_pointer |
| `file_requests` | `file_requests_list_continue` | `POST /file_requests/list/continue` | read | continue_operation | json_pointer |
| `file_requests` | `file_requests_list_v2` | `POST /file_requests/list_v2` | read | continue_operation | json_pointer |
| `file_requests` | `file_requests_update` | `POST /file_requests/update` | write | — | json_pointer |
| `files` | `files_copy_batch_check_v2` | `POST /files/copy_batch/check_v2` | write | — | json_pointer |
| `files` | `files_copy_batch_v2` | `POST /files/copy_batch_v2` | write | — | json_pointer |
| `files` | `files_copy_reference_get` | `POST /files/copy_reference/get` | write | — | json_pointer |
| `files` | `files_copy_reference_save` | `POST /files/copy_reference/save` | write | — | json_pointer |
| `files` | `files_copy_v2` | `POST /files/copy_v2` | write | — | json_pointer |
| `files` | `files_create_folder_batch` | `POST /files/create_folder_batch` | write | — | json_pointer |
| `files` | `files_create_folder_batch_check` | `POST /files/create_folder_batch/check` | write | — | json_pointer |
| `files` | `files_create_folder_v2` | `POST /files/create_folder_v2` | write | — | json_pointer |
| `files` | `files_delete_batch` | `POST /files/delete_batch` | write | — | json_pointer |
| `files` | `files_delete_batch_check` | `POST /files/delete_batch/check` | write | — | json_pointer |
| `files` | `files_delete_v2` | `POST /files/delete_v2` | write | — | json_pointer |
| `files` | `files_get_file_lock_batch` | `POST /files/get_file_lock_batch` | read | — | json_pointer |
| `files` | `files_get_metadata` | `POST /files/get_metadata` | read | — | json_pointer |
| `files` | `files_list_folder` | `POST /files/list_folder` | read | continue_operation | json_pointer |
| `files` | `files_list_folder_continue` | `POST /files/list_folder/continue` | read | continue_operation | json_pointer |
| `files` | `files_list_folder_get_latest_cursor` | `POST /files/list_folder/get_latest_cursor` | read | — | json_pointer |
| `files` | `files_list_revisions` | `POST /files/list_revisions` | read | — | json_pointer |
| `files` | `files_lock_file_batch` | `POST /files/lock_file_batch` | write | — | json_pointer |
| `files` | `files_move_batch_check_v2` | `POST /files/move_batch/check_v2` | write | — | json_pointer |
| `files` | `files_move_batch_v2` | `POST /files/move_batch_v2` | write | — | json_pointer |
| `files` | `files_move_v2` | `POST /files/move_v2` | write | — | json_pointer |
| `files` | `files_permanently_delete` | `POST /files/permanently_delete` | write | — | json_pointer |
| `files` | `files_restore` | `POST /files/restore` | write | — | json_pointer |
| `files` | `files_save_url` | `POST /files/save_url` | write | — | json_pointer |
| `files` | `files_save_url_check_job_status` | `POST /files/save_url/check_job_status` | write | — | json_pointer |
| `files` | `files_search_continue_v2` | `POST /files/search/continue_v2` | read | continue_operation | json_pointer |
| `files` | `files_search_v2` | `POST /files/search_v2` | read | continue_operation | json_pointer |
| `files` | `files_unlock_file_batch` | `POST /files/unlock_file_batch` | write | — | json_pointer |
| `files` | `files_upload_session_finish_batch_check` | `POST /files/upload_session/finish_batch/check` | write | — | json_pointer |
| `files` | `files_upload_session_finish_batch_v2` | `POST /files/upload_session/finish_batch_v2` | write | — | json_pointer |
| `files` | `files_upload_session_start_batch` | `POST /files/upload_session/start_batch` | write | — | json_pointer |
| `paper` | `paper_docs_get_metadata` | `POST /paper/docs/get_metadata` | read | — | json_pointer |
| `sharing` | `sharing_add_file_member` | `POST /sharing/add_file_member` | write | — | json_pointer |
| `sharing` | `sharing_add_folder_member` | `POST /sharing/add_folder_member` | write | — | json_pointer |
| `sharing` | `sharing_check_job_status` | `POST /sharing/check_job_status` | write | — | json_pointer |
| `sharing` | `sharing_check_remove_member_job_status` | `POST /sharing/check_remove_member_job_status` | write | — | json_pointer |
| `sharing` | `sharing_check_share_job_status` | `POST /sharing/check_share_job_status` | write | — | json_pointer |
| `sharing` | `sharing_create_shared_link_with_settings` | `POST /sharing/create_shared_link_with_settings` | write | — | json_pointer |
| `sharing` | `sharing_get_file_metadata` | `POST /sharing/get_file_metadata` | read | — | json_pointer |
| `sharing` | `sharing_get_file_metadata_batch` | `POST /sharing/get_file_metadata/batch` | read | — | json_pointer |
| `sharing` | `sharing_get_folder_metadata` | `POST /sharing/get_folder_metadata` | read | — | json_pointer |
| `sharing` | `sharing_get_shared_link_metadata` | `POST /sharing/get_shared_link_metadata` | read | — | json_pointer |
| `sharing` | `sharing_list_file_members` | `POST /sharing/list_file_members` | read | — | json_pointer |
| `sharing` | `sharing_list_file_members_batch` | `POST /sharing/list_file_members/batch` | read | — | json_pointer |
| `sharing` | `sharing_list_file_members_continue` | `POST /sharing/list_file_members/continue` | read | — | json_pointer |
| `sharing` | `sharing_list_folder_members` | `POST /sharing/list_folder_members` | read | — | json_pointer |
| `sharing` | `sharing_list_folder_members_continue` | `POST /sharing/list_folder_members/continue` | read | — | json_pointer |
| `sharing` | `sharing_list_folders` | `POST /sharing/list_folders` | read | continue_operation | json_pointer |
| `sharing` | `sharing_list_folders_continue` | `POST /sharing/list_folders/continue` | read | continue_operation | json_pointer |
| `sharing` | `sharing_list_mountable_folders` | `POST /sharing/list_mountable_folders` | read | continue_operation | json_pointer |
| `sharing` | `sharing_list_mountable_folders_continue` | `POST /sharing/list_mountable_folders/continue` | read | continue_operation | json_pointer |
| `sharing` | `sharing_list_received_files` | `POST /sharing/list_received_files` | read | continue_operation | json_pointer |
| `sharing` | `sharing_list_received_files_continue` | `POST /sharing/list_received_files/continue` | read | continue_operation | json_pointer |
| `sharing` | `sharing_list_shared_links` | `POST /sharing/list_shared_links` | read | body_cursor | json_pointer |
| `sharing` | `sharing_modify_shared_link_settings` | `POST /sharing/modify_shared_link_settings` | write | — | json_pointer |
| `sharing` | `sharing_mount_folder` | `POST /sharing/mount_folder` | write | — | json_pointer |
| `sharing` | `sharing_relinquish_access` | `POST /sharing/relinquish_access` | write | — | json_pointer |
| `sharing` | `sharing_relinquish_file_membership` | `POST /sharing/relinquish_file_membership` | write | — | json_pointer |
| `sharing` | `sharing_relinquish_folder_membership` | `POST /sharing/relinquish_folder_membership` | write | — | json_pointer |
| `sharing` | `sharing_remove_file_member` | `POST /sharing/remove_file_member_2` | write | — | json_pointer |
| `sharing` | `sharing_remove_folder_member` | `POST /sharing/remove_folder_member` | write | — | json_pointer |
| `sharing` | `sharing_revoke_shared_link` | `POST /sharing/revoke_shared_link` | write | — | json_pointer |
| `sharing` | `sharing_set_access_inheritance` | `POST /sharing/set_access_inheritance` | write | — | json_pointer |
| `sharing` | `sharing_share_folder` | `POST /sharing/share_folder` | write | — | json_pointer |
| `sharing` | `sharing_transfer_folder` | `POST /sharing/transfer_folder` | write | — | json_pointer |
| `sharing` | `sharing_unmount_folder` | `POST /sharing/unmount_folder` | write | — | json_pointer |
| `sharing` | `sharing_unshare_file` | `POST /sharing/unshare_file` | write | — | json_pointer |
| `sharing` | `sharing_unshare_folder` | `POST /sharing/unshare_folder` | write | — | json_pointer |
| `sharing` | `sharing_update_file_member` | `POST /sharing/update_file_member` | write | — | json_pointer |
| `sharing` | `sharing_update_file_policy` | `POST /sharing/update_file_policy` | write | — | json_pointer |
| `sharing` | `sharing_update_folder_member` | `POST /sharing/update_folder_member` | write | — | json_pointer |
| `sharing` | `sharing_update_folder_policy` | `POST /sharing/update_folder_policy` | write | — | json_pointer |
| `team` | `team_devices_list_member_devices` | `POST /team/devices/list_member_devices` | write | — | json_pointer |
| `team` | `team_devices_list_members_devices` | `POST /team/devices/list_members_devices` | write | — | json_pointer |
| `team` | `team_devices_revoke_device_session` | `POST /team/devices/revoke_device_session` | write | — | json_pointer |
| `team` | `team_devices_revoke_device_session_batch` | `POST /team/devices/revoke_device_session_batch` | write | — | json_pointer |
| `team` | `team_features_get_values` | `POST /team/features/get_values` | read | — | json_pointer |
| `team` | `team_get_info` | `POST /team/get_info` | read | — | json_pointer |
| `team` | `team_groups_create` | `POST /team/groups/create` | write | — | json_pointer |
| `team` | `team_groups_delete` | `POST /team/groups/delete` | write | — | json_pointer |
| `team` | `team_groups_get_info` | `POST /team/groups/get_info` | read | — | json_pointer |
| `team` | `team_groups_job_status_get` | `POST /team/groups/job_status/get` | write | — | json_pointer |
| `team` | `team_groups_list` | `POST /team/groups/list` | read | continue_operation | json_pointer |
| `team` | `team_groups_list_continue` | `POST /team/groups/list/continue` | read | continue_operation | json_pointer |
| `team` | `team_groups_members_add` | `POST /team/groups/members/add` | write | — | json_pointer |
| `team` | `team_groups_members_list` | `POST /team/groups/members/list` | read | continue_operation | json_pointer |
| `team` | `team_groups_members_list_continue` | `POST /team/groups/members/list/continue` | read | continue_operation | json_pointer |
| `team` | `team_groups_members_remove` | `POST /team/groups/members/remove` | write | — | json_pointer |
| `team` | `team_groups_members_set_access_type` | `POST /team/groups/members/set_access_type` | write | — | json_pointer |
| `team` | `team_groups_update` | `POST /team/groups/update` | write | — | json_pointer |
| `team` | `team_legal_holds_create_policy` | `POST /team/legal_holds/create_policy` | write | — | json_pointer |
| `team` | `team_legal_holds_get_policy` | `POST /team/legal_holds/get_policy` | write | — | json_pointer |
| `team` | `team_legal_holds_list_held_revisions` | `POST /team/legal_holds/list_held_revisions` | write | — | json_pointer |
| `team` | `team_legal_holds_list_held_revisions_continue` | `POST /team/legal_holds/list_held_revisions_continue` | write | — | json_pointer |
| `team` | `team_legal_holds_list_policies` | `POST /team/legal_holds/list_policies` | write | — | json_pointer |
| `team` | `team_legal_holds_release_policy` | `POST /team/legal_holds/release_policy` | write | — | json_pointer |
| `team` | `team_legal_holds_update_policy` | `POST /team/legal_holds/update_policy` | write | — | json_pointer |
| `team` | `team_linked_apps_list_member_linked_apps` | `POST /team/linked_apps/list_member_linked_apps` | write | — | json_pointer |
| `team` | `team_linked_apps_list_members_linked_apps` | `POST /team/linked_apps/list_members_linked_apps` | write | — | json_pointer |
| `team` | `team_linked_apps_revoke_linked_app` | `POST /team/linked_apps/revoke_linked_app` | write | — | json_pointer |
| `team` | `team_linked_apps_revoke_linked_app_batch` | `POST /team/linked_apps/revoke_linked_app_batch` | write | — | json_pointer |
| `team` | `team_member_space_limits_excluded_users_add` | `POST /team/member_space_limits/excluded_users/add` | write | — | json_pointer |
| `team` | `team_member_space_limits_excluded_users_list` | `POST /team/member_space_limits/excluded_users/list` | read | continue_operation | json_pointer |
| `team` | `team_member_space_limits_excluded_users_list_continue` | `POST /team/member_space_limits/excluded_users/list/continue` | read | continue_operation | json_pointer |
| `team` | `team_member_space_limits_excluded_users_remove` | `POST /team/member_space_limits/excluded_users/remove` | write | — | json_pointer |
| `team` | `team_member_space_limits_get_custom_quota` | `POST /team/member_space_limits/get_custom_quota` | read | — | json_pointer |
| `team` | `team_member_space_limits_remove_custom_quota` | `POST /team/member_space_limits/remove_custom_quota` | write | — | json_pointer |
| `team` | `team_member_space_limits_set_custom_quota` | `POST /team/member_space_limits/set_custom_quota` | read | — | json_pointer |
| `team` | `team_members_add` | `POST /team/members/add` | write | — | json_pointer |
| `team` | `team_members_add_job_status_get` | `POST /team/members/add/job_status/get` | write | — | json_pointer |
| `team` | `team_members_add_job_status_get_v2` | `POST /team/members/add/job_status/get_v2` | write | — | json_pointer |
| `team` | `team_members_add_v2` | `POST /team/members/add_v2` | write | — | json_pointer |
| `team` | `team_members_delete_former_member_files` | `POST /team/members/delete_former_member_files` | write | — | json_pointer |
| `team` | `team_members_delete_profile_photo` | `POST /team/members/delete_profile_photo` | write | — | json_pointer |
| `team` | `team_members_delete_profile_photo_v2` | `POST /team/members/delete_profile_photo_v2` | write | — | json_pointer |
| `team` | `team_members_get_available_team_member_roles` | `POST /team/members/get_available_team_member_roles` | read | — | json_pointer |
| `team` | `team_members_get_info` | `POST /team/members/get_info` | read | — | json_pointer |
| `team` | `team_members_get_info_v2` | `POST /team/members/get_info_v2` | read | — | json_pointer |
| `team` | `team_members_list` | `POST /team/members/list` | read | continue_operation | json_pointer |
| `team` | `team_members_list_continue` | `POST /team/members/list/continue` | read | continue_operation | json_pointer |
| `team` | `team_members_list_continue_v2` | `POST /team/members/list/continue_v2` | read | continue_operation | json_pointer |
| `team` | `team_members_list_v2` | `POST /team/members/list_v2` | read | continue_operation | json_pointer |
| `team` | `team_members_move_former_member_files` | `POST /team/members/move_former_member_files` | write | — | json_pointer |
| `team` | `team_members_move_former_member_files_job_status_check` | `POST /team/members/move_former_member_files/job_status/check` | write | — | json_pointer |
| `team` | `team_members_recover` | `POST /team/members/recover` | write | — | json_pointer |
| `team` | `team_members_remove` | `POST /team/members/remove` | write | — | json_pointer |
| `team` | `team_members_remove_job_status_get` | `POST /team/members/remove/job_status/get` | write | — | json_pointer |
| `team` | `team_members_secondary_emails_add` | `POST /team/members/secondary_emails/add` | write | — | json_pointer |
| `team` | `team_members_secondary_emails_delete` | `POST /team/members/secondary_emails/delete` | write | — | json_pointer |
| `team` | `team_members_secondary_emails_resend_verification_emails` | `POST /team/members/secondary_emails/resend_verification_emails` | write | — | json_pointer |
| `team` | `team_members_send_welcome_email` | `POST /team/members/send_welcome_email` | write | — | json_pointer |
| `team` | `team_members_set_admin_permissions` | `POST /team/members/set_admin_permissions` | write | — | json_pointer |
| `team` | `team_members_set_admin_permissions_v2` | `POST /team/members/set_admin_permissions_v2` | write | — | json_pointer |
| `team` | `team_members_set_profile` | `POST /team/members/set_profile` | write | — | json_pointer |
| `team` | `team_members_set_profile_photo` | `POST /team/members/set_profile_photo` | write | — | json_pointer |
| `team` | `team_members_set_profile_photo_v2` | `POST /team/members/set_profile_photo_v2` | write | — | json_pointer |
| `team` | `team_members_set_profile_v2` | `POST /team/members/set_profile_v2` | write | — | json_pointer |
| `team` | `team_members_suspend` | `POST /team/members/suspend` | write | — | json_pointer |
| `team` | `team_members_suspend_batch` | `POST /team/members/suspend_batch` | write | — | json_pointer |
| `team` | `team_members_suspend_batch_job_status_check` | `POST /team/members/suspend_batch/job_status/check` | write | — | json_pointer |
| `team` | `team_members_unsuspend` | `POST /team/members/unsuspend` | write | — | json_pointer |
| `team` | `team_namespaces_list` | `POST /team/namespaces/list` | read | continue_operation | json_pointer |
| `team` | `team_namespaces_list_continue` | `POST /team/namespaces/list/continue` | read | continue_operation | json_pointer |
| `team` | `team_team_folder_activate` | `POST /team/team_folder/activate` | write | — | json_pointer |
| `team` | `team_team_folder_archive` | `POST /team/team_folder/archive` | write | — | json_pointer |
| `team` | `team_team_folder_archive_check` | `POST /team/team_folder/archive/check` | write | — | json_pointer |
| `team` | `team_team_folder_create` | `POST /team/team_folder/create` | write | — | json_pointer |
| `team` | `team_team_folder_get_info` | `POST /team/team_folder/get_info` | read | — | json_pointer |
| `team` | `team_team_folder_list` | `POST /team/team_folder/list` | read | continue_operation | json_pointer |
| `team` | `team_team_folder_list_continue` | `POST /team/team_folder/list/continue` | read | continue_operation | json_pointer |
| `team` | `team_team_folder_permanently_delete` | `POST /team/team_folder/permanently_delete` | write | — | json_pointer |
| `team` | `team_team_folder_rename` | `POST /team/team_folder/rename` | write | — | json_pointer |
| `team` | `team_team_folder_update_sync_settings` | `POST /team/team_folder/update_sync_settings` | write | — | json_pointer |
| `team` | `team_token_get_authenticated_admin` | `POST /team/token/get_authenticated_admin` | read | — | json_pointer |
| `team_log` | `team_log_get_events` | `POST /team_log/get_events` | read | continue_operation | json_pointer |
| `team_log` | `team_log_get_events_continue` | `POST /team_log/get_events/continue` | read | continue_operation | json_pointer |
| `users` | `users_features_get_values` | `POST /users/features/get_values` | read | — | json_pointer |
| `users` | `users_get_account` | `POST /users/get_account` | read | — | json_pointer |
| `users` | `users_get_account_batch` | `POST /users/get_account_batch` | read | — | json_pointer |
| `users` | `users_get_current_account` | `POST /users/get_current_account` | read | — | json_pointer |
| `users` | `users_get_space_usage` | `POST /users/get_space_usage` | read | — | json_pointer |

Écrites à la main et gardées : `account_whoami`, `files_changes`, `files_download`, `files_get_thumbnail`, `files_upload`.

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `POST /account/get_photo` | photo du profil en réponse binaire : sans usage prévu dans Lyxal, non écrite | réglages |
| `POST /auth/token/from_oauth1` | dépréciée par la spécification | automatique |
| `POST /check/app` | route en aperçu (is_preview) : contrat instable | automatique |
| `POST /check/user` | route en aperçu (is_preview) : contrat instable | automatique |
| `POST /files/alpha/get_metadata` | route en aperçu (is_preview) : contrat instable | automatique |
| `POST /files/alpha/upload` | route en aperçu (alpha) sur l'hôte de contenu : contrat instable | réglages |
| `POST /files/copy` | dépréciée par la spécification | automatique |
| `POST /files/copy_batch` | dépréciée par la spécification | automatique |
| `POST /files/copy_batch/check` | dépréciée par la spécification | automatique |
| `POST /files/create_folder` | dépréciée par la spécification | automatique |
| `POST /files/delete` | dépréciée par la spécification | automatique |
| `POST /files/download` | écrite à la main (files_download) : hôte de contenu, métadonnées dans Dropbox-API-Result, réponse binaire | réglages |
| `POST /files/download_zip` | archive zip d'un dossier (jusqu'à 20 Go) au-delà des 4 Mio des réponses : en flux vers lyxal_storage, à venir | réglages |
| `POST /files/export` | route en aperçu (is_preview) sur l'hôte de contenu : contrat instable | réglages |
| `POST /files/get_preview` | aperçu PDF ou HTML d'un document, réponse binaire de taille non bornée : en flux vers lyxal_storage, à venir | réglages |
| `POST /files/get_temporary_link` | adresse signée à durée courte, seul contenu utile de la réponse : un secret ne passe jamais par une opération déclarée (téléchargement ou téléversement par Rust à venir) | réglages |
| `POST /files/get_temporary_upload_link` | adresse signée à durée courte, seul contenu utile de la réponse : un secret ne passe jamais par une opération déclarée (téléchargement ou téléversement par Rust à venir) | réglages |
| `POST /files/get_thumbnail` | écrite à la main (files_get_thumbnail) : hôte de contenu, réponse binaire | réglages |
| `POST /files/get_thumbnail_batch` | vignettes de 25 fichiers en base64 dans une réponse qui dépasse les 4 Mio des réponses : files_get_thumbnail par fichier | réglages |
| `POST /files/get_thumbnail_v2` | doublon de files_get_thumbnail (même vignette ; seule la désignation par lien partagé s'ajoute) | réglages |
| `POST /files/list_folder/longpoll` | attente longue (jusqu'à 480 s) sur notify.dropboxapi.com : remplacée par le déclencheur files (files_changes) et le webhook changes | réglages |
| `POST /files/move` | dépréciée par la spécification | automatique |
| `POST /files/move_batch` | dépréciée par la spécification | automatique |
| `POST /files/move_batch/check` | dépréciée par la spécification | automatique |
| `POST /files/paper/create` | document Paper envoyé en corps binaire avec Dropbox-API-Arg : non écrit en B1 (signalé) | réglages |
| `POST /files/paper/update` | document Paper envoyé en corps binaire avec Dropbox-API-Arg : non écrit en B1 (signalé) | réglages |
| `POST /files/properties/add` | dépréciée par la spécification | automatique |
| `POST /files/properties/overwrite` | dépréciée par la spécification | automatique |
| `POST /files/properties/update` | dépréciée par la spécification | automatique |
| `POST /files/search` | dépréciée par la spécification | automatique |
| `POST /files/tags/add` | route en aperçu (is_preview) : contrat instable | automatique |
| `POST /files/tags/get` | route en aperçu (is_preview) : contrat instable | automatique |
| `POST /files/tags/remove` | route en aperçu (is_preview) : contrat instable | automatique |
| `POST /files/upload` | écrite à la main (files_upload) : hôte de contenu, argument dans Dropbox-API-Arg, corps binaire | réglages |
| `POST /files/upload_session/append` | session de téléversement des fichiers de plus de 150 Mio : corps de 4 Mio au plus dans lyxal_connect ; en flux vers lyxal_storage, à venir | réglages |
| `POST /files/upload_session/append_batch` | session de téléversement des fichiers de plus de 150 Mio : corps de 4 Mio au plus dans lyxal_connect ; en flux vers lyxal_storage, à venir | réglages |
| `POST /files/upload_session/append_v2` | session de téléversement des fichiers de plus de 150 Mio : corps de 4 Mio au plus dans lyxal_connect ; en flux vers lyxal_storage, à venir | réglages |
| `POST /files/upload_session/finish` | session de téléversement des fichiers de plus de 150 Mio : corps de 4 Mio au plus dans lyxal_connect ; en flux vers lyxal_storage, à venir | réglages |
| `POST /files/upload_session/finish_batch` | dépréciée par la spécification | automatique |
| `POST /files/upload_session/start` | session de téléversement des fichiers de plus de 150 Mio : corps de 4 Mio au plus dans lyxal_connect ; en flux vers lyxal_storage, à venir | réglages |
| `POST /openid/userinfo` | route en aperçu (is_preview) : contrat instable | automatique |
| `POST /paper/docs/archive` | dépréciée par la spécification | automatique |
| `POST /paper/docs/create` | ancienne API Paper (documents Paper rangés comme fichiers, routes files/*) : corps binaire, non écrite | réglages |
| `POST /paper/docs/download` | ancienne API Paper (documents Paper rangés comme fichiers, routes files/*) : réponse binaire, non écrite | réglages |
| `POST /paper/docs/folder_users/list` | dépréciée par la spécification | automatique |
| `POST /paper/docs/folder_users/list/continue` | dépréciée par la spécification | automatique |
| `POST /paper/docs/get_folder_info` | dépréciée par la spécification | automatique |
| `POST /paper/docs/list` | dépréciée par la spécification | automatique |
| `POST /paper/docs/list/continue` | dépréciée par la spécification | automatique |
| `POST /paper/docs/permanently_delete` | dépréciée par la spécification | automatique |
| `POST /paper/docs/sharing_policy/get` | dépréciée par la spécification | automatique |
| `POST /paper/docs/sharing_policy/set` | dépréciée par la spécification | automatique |
| `POST /paper/docs/update` | ancienne API Paper (documents Paper rangés comme fichiers, routes files/*) : corps binaire, non écrite | réglages |
| `POST /paper/docs/users/add` | dépréciée par la spécification | automatique |
| `POST /paper/docs/users/list` | dépréciée par la spécification | automatique |
| `POST /paper/docs/users/list/continue` | dépréciée par la spécification | automatique |
| `POST /paper/docs/users/remove` | dépréciée par la spécification | automatique |
| `POST /paper/folders/create` | dépréciée par la spécification | automatique |
| `POST /riviera/download_transform_output` | route en aperçu (is_preview) sur l'hôte de contenu : contrat instable | réglages |
| `POST /riviera/extract_async` | route en aperçu (is_preview) : contrat instable | automatique |
| `POST /riviera/extract_async/check` | route en aperçu (is_preview) : contrat instable | automatique |
| `POST /riviera/get_keyframes_async` | route en aperçu (is_preview) : contrat instable | automatique |
| `POST /riviera/get_keyframes_async/check` | route en aperçu (is_preview) : contrat instable | automatique |
| `POST /riviera/get_markdown_async` | route en aperçu (is_preview) : contrat instable | automatique |
| `POST /riviera/get_markdown_async/check` | route en aperçu (is_preview) : contrat instable | automatique |
| `POST /riviera/get_metadata_async` | route en aperçu (is_preview) : contrat instable | automatique |
| `POST /riviera/get_metadata_async/check` | route en aperçu (is_preview) : contrat instable | automatique |
| `POST /riviera/get_ocr_async` | route en aperçu (is_preview) : contrat instable | automatique |
| `POST /riviera/get_ocr_async/check` | route en aperçu (is_preview) : contrat instable | automatique |
| `POST /riviera/get_text_async` | route en aperçu (is_preview) : contrat instable | automatique |
| `POST /riviera/get_text_async/check` | route en aperçu (is_preview) : contrat instable | automatique |
| `POST /riviera/get_transcript_async` | route en aperçu (is_preview) : contrat instable | automatique |
| `POST /riviera/get_transcript_async/check` | route en aperçu (is_preview) : contrat instable | automatique |
| `POST /riviera/get_transform_async` | route en aperçu (is_preview) : contrat instable | automatique |
| `POST /riviera/get_transform_async/check` | route en aperçu (is_preview) : contrat instable | automatique |
| `POST /sharing/create_shared_link` | dépréciée par la spécification | automatique |
| `POST /sharing/get_shared_link_file` | téléchargement par lien partagé (réponse binaire) : files_get_temporary_link ou files_download une fois le fichier ajouté ; non écrit en B1 (signalé) | réglages |
| `POST /sharing/get_shared_links` | dépréciée par la spécification | automatique |
| `POST /team/devices/list_team_devices` | dépréciée par la spécification | automatique |
| `POST /team/linked_apps/list_team_linked_apps` | dépréciée par la spécification | automatique |
| `POST /team/properties/template/add` | dépréciée par la spécification | automatique |
| `POST /team/properties/template/get` | dépréciée par la spécification | automatique |
| `POST /team/reports/get_activity` | dépréciée par la spécification | automatique |
| `POST /team/reports/get_devices` | dépréciée par la spécification | automatique |
| `POST /team/reports/get_membership` | dépréciée par la spécification | automatique |
| `POST /team/reports/get_storage` | dépréciée par la spécification | automatique |
| `POST /team/sharing_allowlist/add` | route en aperçu (is_preview) : contrat instable | automatique |
| `POST /team/sharing_allowlist/list` | route en aperçu (is_preview) : contrat instable | automatique |
| `POST /team/sharing_allowlist/list/continue` | route en aperçu (is_preview) : contrat instable | automatique |
| `POST /team/sharing_allowlist/remove` | route en aperçu (is_preview) : contrat instable | automatique |
| `POST /team/team_folder/restore` | route en aperçu (is_preview) : contrat instable | automatique |
| `POST /team/team_folder/space_limit/get` | route en aperçu (is_preview) : contrat instable | automatique |
| `POST /team/team_folder/space_limit/set` | route en aperçu (is_preview) : contrat instable | automatique |

## Écarts depuis la génération précédente

Version `0.1.0` (spécification `2026-12-03`) : ajouts ou modifications compatibles.
* Modifiées : `files_list_folder`, `files_list_folder_get_latest_cursor`, `sharing_create_shared_link_with_settings`, `sharing_get_shared_link_metadata`, `sharing_modify_shared_link_settings`, `sharing_share_folder`, `sharing_update_file_policy`, `sharing_update_folder_policy`

## Points à relire

- [x] `auth` : Stone ne donne pas les adresses d'autorisation ni de jeton : moyens à écrire dans [auth] entries ; auth/token/from_oauth1 : authentification app (compte d'équipe ou d'application) à relire ; check/app : authentification app (compte d'équipe ou d'application) à relire ; file_properties/templates/add_for_team : authentification team (compte d'équipe ou d'application) à relire ; file_properties/templates/get_for_team : authentification team (compte d'équipe ou d'application) à relire ; file_properties/templates/list_for_team : authentification team (compte d'équipe ou d'application) à relire ; file_properties/templates/remove_for_team : authentification team (compte d'équipe ou d'application) à relire ; file_properties/templates/update_for_team : authentification team (compte d'équipe ou d'application) à relire ; files/get_thumbnail : authentification app, user (compte d'équipe ou d'application) à relire ; files/list_folder : authentification app, user (compte d'équipe ou d'application) à relire ; files/list_folder/continue : authentification app, user (compte d'équipe ou d'application) à relire ; moyens oauth2_code, bearer : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai account_whoami ; « qui suis-je » account_whoami ; riviera/download_transform_output : authentification app, user (compte d'équipe ou d'application) à relire ; riviera/extract_async : authentification app, user (compte d'équipe ou d'application) à relire ; riviera/extract_async/check : authentification app, user (compte d'équipe ou d'application) à relire ; riviera/get_keyframes_async : authentification app, user (compte d'équipe ou d'application) à relire ; riviera/get_keyframes_async/check : authentification app, user (compte d'équipe ou d'application) à relire ; riviera/get_markdown_async : authentification app, user (compte d'équipe ou d'application) à relire ; riviera/get_markdown_async/check : authentification app, user (compte d'équipe ou d'application) à relire ; riviera/get_metadata_async : authentification app, user (compte d'équipe ou d'application) à relire ; riviera/get_metadata_async/check : authentification app, user (compte d'équipe ou d'application) à relire ; riviera/get_ocr_async : authentification app, user (compte d'équipe ou d'application) à relire ; riviera/get_ocr_async/check : authentification app, user (compte d'équipe ou d'application) à relire ; riviera/get_text_async : authentification app, user (compte d'équipe ou d'application) à relire ; riviera/get_text_async/check : authentification app, user (compte d'équipe ou d'application) à relire ; riviera/get_transcript_async : authentification app, user (compte d'équipe ou d'application) à relire ; riviera/get_transcript_async/check : authentification app, user (compte d'équipe ou d'application) à relire ; riviera/get_transform_async : authentification app, user (compte d'équipe ou d'application) à relire ; riviera/get_transform_async/check : authentification app, user (compte d'équipe ou d'application) à relire ; sharing/get_shared_link_file : authentification app, user (compte d'équipe ou d'application) à relire ; sharing/get_shared_link_metadata : authentification app, user (compte d'équipe ou d'application) à relire ; team/devices/list_member_devices : authentification team (compte d'équipe ou d'application) à relire ; team/devices/list_members_devices : authentification team (compte d'équipe ou d'application) à relire ; team/devices/list_team_devices : authentification team (compte d'équipe ou d'application) à relire ; team/devices/revoke_device_session : authentification team (compte d'équipe ou d'application) à relire ; team/devices/revoke_device_session_batch : authentification team (compte d'équipe ou d'application) à relire ; team/features/get_values : authentification team (compte d'équipe ou d'application) à relire ; team/get_info : authentification team (compte d'équipe ou d'application) à relire ; team/groups/create : authentification team (compte d'équipe ou d'application) à relire ; team/groups/delete : authentification team (compte d'équipe ou d'application) à relire ; team/groups/get_info : authentification team (compte d'équipe ou d'application) à relire ; team/groups/job_status/get : authentification team (compte d'équipe ou d'application) à relire ; team/groups/list : authentification team (compte d'équipe ou d'application) à relire ; team/groups/list/continue : authentification team (compte d'équipe ou d'application) à relire ; team/groups/members/add : authentification team (compte d'équipe ou d'application) à relire ; team/groups/members/list : authentification team (compte d'équipe ou d'application) à relire ; team/groups/members/list/continue : authentification team (compte d'équipe ou d'application) à relire ; team/groups/members/remove : authentification team (compte d'équipe ou d'application) à relire ; team/groups/members/set_access_type : authentification team (compte d'équipe ou d'application) à relire ; team/groups/update : authentification team (compte d'équipe ou d'application) à relire ; team/legal_holds/create_policy : authentification team (compte d'équipe ou d'application) à relire ; team/legal_holds/get_policy : authentification team (compte d'équipe ou d'application) à relire ; team/legal_holds/list_held_revisions : authentification team (compte d'équipe ou d'application) à relire ; team/legal_holds/list_held_revisions_continue : authentification team (compte d'équipe ou d'application) à relire ; team/legal_holds/list_policies : authentification team (compte d'équipe ou d'application) à relire ; team/legal_holds/release_policy : authentification team (compte d'équipe ou d'application) à relire ; team/legal_holds/update_policy : authentification team (compte d'équipe ou d'application) à relire ; team/linked_apps/list_member_linked_apps : authentification team (compte d'équipe ou d'application) à relire ; team/linked_apps/list_members_linked_apps : authentification team (compte d'équipe ou d'application) à relire ; team/linked_apps/list_team_linked_apps : authentification team (compte d'équipe ou d'application) à relire ; team/linked_apps/revoke_linked_app : authentification team (compte d'équipe ou d'application) à relire ; team/linked_apps/revoke_linked_app_batch : authentification team (compte d'équipe ou d'application) à relire ; team/member_space_limits/excluded_users/add : authentification team (compte d'équipe ou d'application) à relire ; team/member_space_limits/excluded_users/list : authentification team (compte d'équipe ou d'application) à relire ; team/member_space_limits/excluded_users/list/continue : authentification team (compte d'équipe ou d'application) à relire ; team/member_space_limits/excluded_users/remove : authentification team (compte d'équipe ou d'application) à relire ; team/member_space_limits/get_custom_quota : authentification team (compte d'équipe ou d'application) à relire ; team/member_space_limits/remove_custom_quota : authentification team (compte d'équipe ou d'application) à relire ; team/member_space_limits/set_custom_quota : authentification team (compte d'équipe ou d'application) à relire ; team/members/add : authentification team (compte d'équipe ou d'application) à relire ; team/members/add/job_status/get : authentification team (compte d'équipe ou d'application) à relire ; team/members/delete_former_member_files : authentification team (compte d'équipe ou d'application) à relire ; team/members/delete_profile_photo : authentification team (compte d'équipe ou d'application) à relire ; team/members/get_available_team_member_roles : authentification team (compte d'équipe ou d'application) à relire ; team/members/get_info : authentification team (compte d'équipe ou d'application) à relire ; team/members/list : authentification team (compte d'équipe ou d'application) à relire ; team/members/list/continue : authentification team (compte d'équipe ou d'application) à relire ; team/members/move_former_member_files : authentification team (compte d'équipe ou d'application) à relire ; team/members/move_former_member_files/job_status/check : authentification team (compte d'équipe ou d'application) à relire ; team/members/recover : authentification team (compte d'équipe ou d'application) à relire ; team/members/remove : authentification team (compte d'équipe ou d'application) à relire ; team/members/remove/job_status/get : authentification team (compte d'équipe ou d'application) à relire ; team/members/secondary_emails/add : authentification team (compte d'équipe ou d'application) à relire ; team/members/secondary_emails/delete : authentification team (compte d'équipe ou d'application) à relire ; team/members/secondary_emails/resend_verification_emails : authentification team (compte d'équipe ou d'application) à relire ; team/members/send_welcome_email : authentification team (compte d'équipe ou d'application) à relire ; team/members/set_admin_permissions : authentification team (compte d'équipe ou d'application) à relire ; team/members/set_profile : authentification team (compte d'équipe ou d'application) à relire ; team/members/set_profile_photo : authentification team (compte d'équipe ou d'application) à relire ; team/members/suspend : authentification team (compte d'équipe ou d'application) à relire ; team/members/suspend_batch : authentification team (compte d'équipe ou d'application) à relire ; team/members/suspend_batch/job_status/check : authentification team (compte d'équipe ou d'application) à relire ; team/members/unsuspend : authentification team (compte d'équipe ou d'application) à relire ; team/namespaces/list : authentification team (compte d'équipe ou d'application) à relire ; team/namespaces/list/continue : authentification team (compte d'équipe ou d'application) à relire ; team/properties/template/add : authentification team (compte d'équipe ou d'application) à relire ; team/properties/template/get : authentification team (compte d'équipe ou d'application) à relire ; team/reports/get_activity : authentification team (compte d'équipe ou d'application) à relire ; team/reports/get_devices : authentification team (compte d'équipe ou d'application) à relire ; team/reports/get_membership : authentification team (compte d'équipe ou d'application) à relire ; team/reports/get_storage : authentification team (compte d'équipe ou d'application) à relire ; team/sharing_allowlist/add : authentification team (compte d'équipe ou d'application) à relire ; team/sharing_allowlist/list : authentification team (compte d'équipe ou d'application) à relire ; team/sharing_allowlist/list/continue : authentification team (compte d'équipe ou d'application) à relire ; team/sharing_allowlist/remove : authentification team (compte d'équipe ou d'application) à relire ; team/team_folder/activate : authentification team (compte d'équipe ou d'application) à relire ; team/team_folder/archive : authentification team (compte d'équipe ou d'application) à relire ; team/team_folder/archive/check : authentification team (compte d'équipe ou d'application) à relire ; team/team_folder/create : authentification team (compte d'équipe ou d'application) à relire ; team/team_folder/get_info : authentification team (compte d'équipe ou d'application) à relire ; team/team_folder/list : authentification team (compte d'équipe ou d'application) à relire ; team/team_folder/list/continue : authentification team (compte d'équipe ou d'application) à relire ; team/team_folder/permanently_delete : authentification team (compte d'équipe ou d'application) à relire ; team/team_folder/rename : authentification team (compte d'équipe ou d'application) à relire ; team/team_folder/restore : authentification team (compte d'équipe ou d'application) à relire ; team/team_folder/space_limit/get : authentification team (compte d'équipe ou d'application) à relire ; team/team_folder/space_limit/set : authentification team (compte d'équipe ou d'application) à relire ; team/team_folder/update_sync_settings : authentification team (compte d'équipe ou d'application) à relire ; team/token/get_authenticated_admin : authentification team (compte d'équipe ou d'application) à relire ; team_log/get_events : authentification team (compte d'équipe ou d'application) à relire ; team_log/get_events/continue : authentification team (compte d'équipe ou d'application) à relire
- [x] `effects` : POST /team/namespaces/list : effet read imposé par les réglages ; POST /team/namespaces/list/continue : effet read imposé par les réglages
- [x] `excluded` : exclusions automatiques à confirmer (ou opérations à écrire à la main) : POST /auth/token/from_oauth1, POST /check/app, POST /check/user, POST /files/alpha/get_metadata, POST /files/copy, POST /files/copy_batch, POST /files/copy_batch/check, POST /files/create_folder, POST /files/delete, POST /files/move, POST /files/move_batch, POST /files/move_batch/check, POST /files/properties/add, POST /files/properties/overwrite, POST /files/properties/update, POST /files/search, POST /files/tags/add, POST /files/tags/get, POST /files/tags/remove, POST /files/upload_session/finish_batch, POST /openid/userinfo, POST /paper/docs/archive, POST /paper/docs/folder_users/list, POST /paper/docs/folder_users/list/continue, POST /paper/docs/get_folder_info, POST /paper/docs/list, POST /paper/docs/list/continue, POST /paper/docs/permanently_delete, POST /paper/docs/sharing_policy/get, POST /paper/docs/sharing_policy/set, POST /paper/docs/users/add, POST /paper/docs/users/list, POST /paper/docs/users/list/continue, POST /paper/docs/users/remove, POST /paper/folders/create, POST /riviera/extract_async, POST /riviera/extract_async/check, POST /riviera/get_keyframes_async, POST /riviera/get_keyframes_async/check, POST /riviera/get_markdown_async, POST /riviera/get_markdown_async/check, POST /riviera/get_metadata_async, POST /riviera/get_metadata_async/check, POST /riviera/get_ocr_async, POST /riviera/get_ocr_async/check, POST /riviera/get_text_async, POST /riviera/get_text_async/check, POST /riviera/get_transcript_async, POST /riviera/get_transcript_async/check, POST /riviera/get_transform_async, POST /riviera/get_transform_async/check, POST /sharing/create_shared_link, POST /sharing/get_shared_links, POST /team/devices/list_team_devices, POST /team/linked_apps/list_team_linked_apps, POST /team/properties/template/add, POST /team/properties/template/get, POST /team/reports/get_activity, POST /team/reports/get_devices, POST /team/reports/get_membership, POST /team/reports/get_storage, POST /team/sharing_allowlist/add, POST /team/sharing_allowlist/list, POST /team/sharing_allowlist/list/continue, POST /team/sharing_allowlist/remove, POST /team/team_folder/restore, POST /team/team_folder/space_limit/get, POST /team/team_folder/space_limit/set
- [x] `i18n` : clés lyxal_i18n connect.dropbox.name, connect.dropbox.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : POST /files/list_folder : propriétés du corps non reprises (réglages [inputs.body_omitted]) : shared_link/password ; POST /files/list_folder/get_latest_cursor : propriétés du corps non reprises (réglages [inputs.body_omitted]) : shared_link/password ; POST /sharing/create_shared_link_with_settings : propriétés du corps non reprises (réglages [inputs.body_omitted]) : settings/link_password ; POST /sharing/get_shared_link_metadata : propriétés du corps non reprises (réglages [inputs.body_omitted]) : link_password ; POST /sharing/modify_shared_link_settings : propriétés du corps non reprises (réglages [inputs.body_omitted]) : settings/link_password ; POST /sharing/share_folder : propriétés du corps non reprises (réglages [inputs.body_omitted]) : link_settings/password ; POST /sharing/update_file_policy : propriétés du corps non reprises (réglages [inputs.body_omitted]) : link_settings/password ; POST /sharing/update_folder_policy : propriétés du corps non reprises (réglages [inputs.body_omitted]) : link_settings/password ; common.RootInfo : sous-types énumérés lus par les seuls champs du type de base ; files.MediaMetadata : sous-types énumérés lus par les seuls champs du type de base ; files.Metadata : sous-types énumérés lus par les seuls champs du type de base ; files_upload_session_finish_batch_v2.entries[].commit.property_groups[] : objet de plus de 4 niveaux, taille sérialisée bornée ; horodatage Stone au format %Y-%m-%d lu comme un texte ; sharing.LinkMetadata : sous-types énumérés lus par les seuls champs du type de base ; sharing.SharedLinkMetadata : sous-types énumérés lus par les seuls champs du type de base ; team_log.AppLogInfo : sous-types énumérés lus par les seuls champs du type de base ; team_log.DeviceSessionLogInfo : sous-types énumérés lus par les seuls champs du type de base ; team_log.SessionLogInfo : sous-types énumérés lus par les seuls champs du type de base ; team_log.UserLogInfo : sous-types énumérés lus par les seuls champs du type de base
- [x] `license` : licence de la spécification : MIT (Copyright (c) 2020 Dropbox Inc.), recopiée avec sa licence dans crates/lyxal_connect/specs/dropbox/LICENSE ; seule modification : exemple de jeton de auth.stone (TokenFromOAuth1Result) remplacé par jeton-exemple, refusé par la protection des envois de GitHub ; l empreinte notée diffère donc de celle de l archive
- [x] `output` : file_properties_templates_get_for_user : réponse entière (description, name à côté de fields) ; files_list_revisions : réponse entière (is_deleted, server_deleted à côté de entries)
- [x] `pagination` : file_properties_templates_list_for_user : liste sans pagination reconnue (none) ; file_requests_list : liste sans pagination reconnue (none) ; files_get_file_lock_batch : liste sans pagination reconnue (none) ; team_features_get_values : liste sans pagination reconnue (none) ; team_members_get_available_team_member_roles : liste sans pagination reconnue (none) ; team_members_get_info_v2 : liste sans pagination reconnue (none) ; users_features_get_values : liste sans pagination reconnue (none)
- [x] `rate_limit` : débit déclaré : {"burst": 20, "level": "connection", "per_second": 5} (documentation du service) et limites des réponses (4 Mio)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : account_delete_profile_photo, contacts_delete_manual_contacts, contacts_delete_manual_contacts_batch, file_properties_properties_remove, file_properties_templates_remove_for_team, file_properties_templates_remove_for_user, file_requests_delete, file_requests_delete_all_closed, files_delete_batch, files_delete_batch_check, files_delete_v2, files_permanently_delete, sharing_check_remove_member_job_status, sharing_remove_file_member, sharing_remove_folder_member, sharing_transfer_folder, team_groups_delete, team_groups_members_remove, team_member_space_limits_excluded_users_remove, team_member_space_limits_remove_custom_quota, team_members_delete_former_member_files, team_members_delete_profile_photo, team_members_delete_profile_photo_v2, team_members_remove, team_members_remove_job_status_get, team_members_secondary_emails_delete, team_team_folder_permanently_delete
