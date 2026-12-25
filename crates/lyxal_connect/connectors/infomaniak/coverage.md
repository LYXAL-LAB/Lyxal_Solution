# Couverture du connecteur `infomaniak`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : API Reference - Developer tools, version `1.0.0` (OpenAPI 3.1.0)
* Empreinte de la spécification : `sha256:72ebff8b45fda691c1caf07082b8e7378553442f18bf7a8242022941e4eb97de`
* Source : https://developer.infomaniak.com/openapi.json (« API Reference - Developer tools », version 1.0.0, téléchargée le 2026-12-23, non recopiée)
* Licence de la spécification : « MIT License » déclarée par la description, texte de licence introuvable à l'adresse donnée (404) : non recopiée dans le dépôt, lue pour les noms, chemins et schémas
* Version du connecteur : `0.1.0`
* Opérations : 225 générées, 1436 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `account` | `account_basic_team_list` | `GET /1/accounts/{account_id}/basic/teams` | read | — | json_pointer |
| `account` | `account_current_product_list` | `GET /1/accounts/current/products` | read | — | json_pointer |
| `account` | `account_get` | `GET /1/accounts/{account_id}` | read | — | json_pointer |
| `account` | `account_list` | `GET /1/accounts` | read | — | json_pointer |
| `account` | `account_product_assignment_search` | `POST /1/accounts/{account}/products/assignments` | read | — | json_pointer |
| `account` | `account_product_get` | `GET /1/accounts/{account}/products/{product}` | read | — | json_pointer |
| `account` | `account_product_list` | `GET /1/accounts/{account_id}/products` | read | — | json_pointer |
| `account` | `account_service_list` | `GET /1/accounts/{account_id}/services` | read | — | json_pointer |
| `account` | `account_tag_create` | `POST /1/accounts/{account}/tags` | write | — | json_pointer |
| `account` | `account_tag_delete` | `DELETE /1/accounts/{account}/tags/{tag}` | write | — | json_pointer |
| `account` | `account_tag_list` | `GET /1/accounts/{account_id}/tags` | read | — | json_pointer |
| `account` | `account_tag_update` | `PUT /1/accounts/{account}/tags/{tag}` | write | — | json_pointer |
| `account` | `account_team_assignment_add` | `POST /1/accounts/{account}/teams/{team}/assignments` | write | — | json_pointer |
| `account` | `account_team_assignment_remove` | `DELETE /1/accounts/{account}/teams/{team}/assignments` | write | — | json_pointer |
| `account` | `account_team_create` | `POST /1/accounts/{account}/teams` | write | — | json_pointer |
| `account` | `account_team_delete` | `DELETE /1/accounts/{account}/teams/{team}` | write | — | json_pointer |
| `account` | `account_team_get` | `GET /1/accounts/{account}/teams/{team}` | read | — | json_pointer |
| `account` | `account_team_list` | `GET /1/accounts/{account}/teams` | read | page_number | json_pointer |
| `account` | `account_team_role_list` | `GET /1/accounts/{account}/ksuite/teams/users-teams` | read | — | json_pointer |
| `account` | `account_team_update` | `PATCH /1/accounts/{account}/teams/{team}` | write | — | json_pointer |
| `account` | `account_team_user_add` | `POST /1/accounts/{account}/teams/{team}/users` | write | — | json_pointer |
| `account` | `account_team_user_list` | `GET /1/accounts/{account}/teams/{team}/users` | read | page_number | json_pointer |
| `account` | `account_team_user_remove` | `DELETE /1/accounts/{account}/teams/{team}/users` | write | — | json_pointer |
| `account` | `account_user_app_access_list` | `GET /2/accounts/{account}/users/{user}/app_accesses` | read | — | json_pointer |
| `account` | `account_user_list` | `GET /2/accounts/{account}/users` | read | page_number | json_pointer |
| `account` | `profile_avatar_delete` | `DELETE /2/profile/avatar` | write | — | json_pointer |
| `account` | `profile_email_delete` | `DELETE /2/profile/emails/{email_type}/{email_id}` | write | — | json_pointer |
| `account` | `profile_email_get` | `GET /2/profile/emails/{email_type}/{email_id}` | read | — | json_pointer |
| `account` | `profile_email_list` | `GET /2/profile/emails` | read | — | json_pointer |
| `account` | `profile_get` | `GET /2/profile` | read | — | json_pointer |
| `account` | `profile_mailbox_list` | `GET /2/profile/ksuites/mailboxes` | read | — | json_pointer |
| `account` | `profile_mailbox_set_primary` | `PUT /2/profile/ksuites/mailboxes/{mailbox_id}/set_primary` | write | — | json_pointer |
| `account` | `profile_mailbox_unlink` | `DELETE /2/profile/ksuites/mailboxes/{mailbox_id}` | write | — | json_pointer |
| `account` | `profile_phone_delete` | `DELETE /2/profile/phones/{phone_id}` | write | — | json_pointer |
| `account` | `profile_phone_get` | `GET /2/profile/phones/{phone_id}` | read | — | json_pointer |
| `account` | `profile_phone_list` | `GET /2/profile/phones` | read | — | json_pointer |
| `dns` | `zone_create` | `POST /2/zones/{zone}` | write | — | json_pointer |
| `dns` | `zone_delete` | `DELETE /2/zones/{zone}` | write | — | json_pointer |
| `dns` | `zone_exists` | `GET /2/zones/{zone}/exists` | read | — | json_pointer |
| `dns` | `zone_flatify` | `POST /2/zones/{zone}/flatify` | write | — | json_pointer |
| `dns` | `zone_get` | `GET /2/zones/{zone}` | read | — | json_pointer |
| `dns` | `zone_record_check` | `GET /2/zones/{zone}/records/{record}/check` | read | — | json_pointer |
| `dns` | `zone_record_create` | `POST /2/zones/{zone}/records` | write | — | json_pointer |
| `dns` | `zone_record_delete` | `DELETE /2/zones/{zone}/records/{record}` | write | — | json_pointer |
| `dns` | `zone_record_get` | `GET /2/zones/{zone}/records/{record}` | read | — | json_pointer |
| `dns` | `zone_record_list` | `GET /2/zones/{zone}/records` | read | page_number | json_pointer |
| `dns` | `zone_record_update` | `PUT /2/zones/{zone}/records/{record}` | write | — | json_pointer |
| `dns` | `zone_update` | `PUT /2/zones/{zone}` | write | — | json_pointer |
| `domains` | `domain_check` | `POST /2/domains/accounts/{account}/check` | read | — | json_pointer |
| `domains` | `domain_contact_create` | `POST /2/domains/accounts/{account}/contacts` | write | — | json_pointer |
| `domains` | `domain_contact_email_verification_create` | `POST /2/domains/accounts/{account}/contacts/emails/verifications` | write | — | json_pointer |
| `domains` | `domain_contact_email_verification_resend` | `POST /2/domains/accounts/{account}/contacts/emails/verifications/{uuid}/resend` | write | — | json_pointer |
| `domains` | `domain_contact_list` | `GET /2/domains/accounts/{account}/contacts` | read | — | json_pointer |
| `domains` | `domain_contact_phone_verification_create` | `POST /2/domains/accounts/{account}/contacts/phones/verifications` | write | — | json_pointer |
| `domains` | `domain_contact_update` | `PUT /2/domains/accounts/{account}/contacts/{contact}` | write | — | json_pointer |
| `domains` | `domain_dnssec_check` | `GET /2/domains/domains/{domain}/dnssec/check` | read | — | json_pointer |
| `domains` | `domain_dnssec_disable` | `POST /2/domains/domains/{domain}/dnssec/disable` | write | — | json_pointer |
| `domains` | `domain_dnssec_enable` | `POST /2/domains/domains/{domain}/dnssec/enable` | write | — | json_pointer |
| `domains` | `domain_document_get` | `GET /2/domains/accounts/{account}/documents/{document_id}` | read | — | json_pointer |
| `domains` | `domain_document_list` | `GET /2/domains/accounts/{account}/documents` | read | page_number | json_pointer |
| `domains` | `domain_get` | `GET /2/domains/domains/{domain}` | read | — | json_pointer |
| `domains` | `domain_list` | `GET /2/domains/domains` | read | page_number | json_pointer |
| `domains` | `domain_nameserver_update` | `PUT /2/domains/domains/{domain}/nameservers` | write | — | json_pointer |
| `domains` | `domain_zone_list` | `GET /2/domains/domains/{domain}/zones` | read | page_number | json_pointer |
| `domains` | `tld_get` | `GET /2/tld/{tld}` | read | — | json_pointer |
| `domains` | `tld_list` | `GET /2/tld` | read | — | json_pointer |
| `mail` | `auto_reply_create` | `POST /1/mail_hostings/{mail_hosting_id}/auto_replies` | write | — | json_pointer |
| `mail` | `auto_reply_delete` | `DELETE /1/mail_hostings/{mail_hosting_id}/auto_replies/{auto_reply_id}` | write | — | json_pointer |
| `mail` | `auto_reply_get` | `GET /1/mail_hostings/{mail_hosting_id}/auto_replies/{auto_reply_id}` | read | — | json_pointer |
| `mail` | `auto_reply_list` | `GET /1/mail_hostings/{mail_hosting_id}/auto_replies` | read | — | json_pointer |
| `mail` | `auto_reply_update` | `PATCH /1/mail_hostings/{mail_hosting_id}/auto_replies/{auto_reply_id}` | write | — | json_pointer |
| `mail` | `mail_account_list` | `GET /1/mail_hostings/{service_mail}/accounts` | read | — | json_pointer |
| `mail` | `mail_address_list` | `GET /1/mail_hostings/{service_mail}/addresses` | read | — | json_pointer |
| `mail` | `mail_dns_status_get` | `GET /2/mail_hostings/{service_mail}/dns-status` | read | — | json_pointer |
| `mail` | `mail_hosting_list` | `GET /2/mail_hostings` | read | page_number | json_pointer |
| `mail` | `mail_preference_get` | `GET /1/mail_hostings/{service_mail}/preferences` | read | — | json_pointer |
| `mail` | `mail_preference_update` | `PATCH /1/mail_hostings/{service_mail}/preferences` | write | — | json_pointer |
| `mail` | `mailbox_alias_create` | `POST /2/mail_hostings/{service_mail}/mailboxes/{mailbox}/aliases` | write | — | json_pointer |
| `mail` | `mailbox_alias_delete` | `DELETE /2/mail_hostings/{service_mail}/mailboxes/{mailbox}/aliases/{alias}` | write | — | json_pointer |
| `mail` | `mailbox_alias_list` | `GET /2/mail_hostings/{service_mail}/mailboxes/{mailbox}/aliases` | read | page_number | json_pointer |
| `mail` | `mailbox_auto_reply_model_create` | `POST /1/mail_hostings/{mail_hosting_id}/mailboxes/{mailbox_name}/auto_reply/model` | write | — | json_pointer |
| `mail` | `mailbox_auto_reply_model_delete` | `DELETE /1/mail_hostings/{mail_hosting_id}/mailboxes/{mailbox_name}/auto_reply/model/{model_id}` | write | — | json_pointer |
| `mail` | `mailbox_auto_reply_model_get` | `GET /1/mail_hostings/{mail_hosting_id}/mailboxes/{mailbox_name}/auto_reply/model/{model_id}` | read | — | json_pointer |
| `mail` | `mailbox_auto_reply_model_list` | `GET /1/mail_hostings/{mail_hosting_id}/mailboxes/{mailbox_name}/auto_reply/model` | read | — | json_pointer |
| `mail` | `mailbox_auto_reply_model_update` | `PATCH /1/mail_hostings/{mail_hosting_id}/mailboxes/{mailbox_name}/auto_reply/model/{model_id}` | write | — | json_pointer |
| `mail` | `mailbox_auto_reply_reset` | `PUT /1/mail_hostings/{mail_hosting_id}/mailboxes/{mailbox_name}/auto_reply/reset` | write | — | json_pointer |
| `mail` | `mailbox_create` | `POST /1/mail_hostings/{service_mail}/mailboxes` | write | — | json_pointer |
| `mail` | `mailbox_delete` | `DELETE /1/mail_hostings/{mail_hosting_id}/mailboxes/{mailbox_name}` | write | — | json_pointer |
| `mail` | `mailbox_forwarding_add` | `POST /1/mail_hostings/{mail_hosting_id}/mailboxes/{mailbox_name}/forwarding_addresses` | write | — | json_pointer |
| `mail` | `mailbox_forwarding_delete` | `DELETE /1/mail_hostings/{mail_hosting_id}/mailboxes/{mailbox_name}/forwarding_addresses/{redirect_addresses}` | write | — | json_pointer |
| `mail` | `mailbox_forwarding_delete_all` | `DELETE /1/mail_hostings/{mail_hosting_id}/mailboxes/{mailbox_name}/forwarding_addresses` | write | — | json_pointer |
| `mail` | `mailbox_forwarding_list` | `GET /1/mail_hostings/{mail_hosting_id}/mailboxes/{mailbox_name}/forwarding_addresses` | read | — | json_pointer |
| `mail` | `mailbox_forwarding_update` | `PUT /1/mail_hostings/{mail_hosting_id}/mailboxes/{mailbox_name}/forwarding_addresses` | write | — | json_pointer |
| `mail` | `mailbox_get` | `GET /1/mail_hostings/{mail_hosting_id}/mailboxes/{mailbox_name}` | read | — | json_pointer |
| `mail` | `mailbox_list` | `GET /1/mail_hostings/{mail_hosting_id}/mailboxes` | read | page_number | json_pointer |
| `mail` | `mailbox_update` | `PATCH /1/mail_hostings/{service_mail}/mailboxes/{mailbox}` | write | — | json_pointer |
| `mail` | `mailing_list_create` | `POST /1/mail_hostings/{mail_hosting_id}/mailing_lists` | write | — | json_pointer |
| `mail` | `mailing_list_delete` | `DELETE /1/mail_hostings/{mail_hosting_id}/mailing_lists/{mailing_list_name}` | write | — | json_pointer |
| `mail` | `mailing_list_form_generate` | `PUT /1/mail_hostings/{mail_hosting_id}/mailing_lists/{mailing_list_name}/form` | write | — | json_pointer |
| `mail` | `mailing_list_get` | `GET /1/mail_hostings/{mail_hosting_id}/mailing_lists/{mailing_list_name}` | read | — | json_pointer |
| `mail` | `mailing_list_list` | `GET /1/mail_hostings/{mail_hosting_id}/mailing_lists` | read | — | json_pointer |
| `mail` | `mailing_list_send` | `PUT /1/mail_hostings/{mail_hosting_id}/mailing_lists/{mailing_list_name}/send` | write | — | json_pointer |
| `mail` | `mailing_list_subscriber_add` | `POST /1/mail_hostings/{mail_hosting_id}/mailing_lists/{mailing_list_name}/subscribers` | write | — | json_pointer |
| `mail` | `mailing_list_subscriber_import` | `POST /1/mail_hostings/{mail_hosting_id}/mailing_lists/{mailing_list_name}/subscribers/import` | write | — | json_pointer |
| `mail` | `mailing_list_subscriber_list` | `GET /1/mail_hostings/{mail_hosting_id}/mailing_lists/{mailing_list_name}/subscribers` | read | page_number | json_pointer |
| `mail` | `mailing_list_subscriber_remove` | `DELETE /1/mail_hostings/{mail_hosting_id}/mailing_lists/{mailing_list_name}/subscribers` | write | — | json_pointer |
| `mail` | `mailing_list_subscriber_update` | `PATCH /1/mail_hostings/{mail_hosting_id}/mailing_lists/{mailing_list_name}/subscribers` | write | — | json_pointer |
| `mail` | `mailing_list_update` | `PATCH /1/mail_hostings/{mail_hosting_id}/mailing_lists/{mailing_list_name}` | write | — | json_pointer |
| `mail` | `redirection_confirmation_send` | `PUT /1/mail_hostings/{service_mail}/redirections/{redirection_id}/send-confirmation-requests` | write | — | json_pointer |
| `mail` | `redirection_create` | `POST /1/mail_hostings/{service_mail}/redirections` | write | — | json_pointer |
| `mail` | `redirection_delete` | `DELETE /1/mail_hostings/{service_mail}/redirections/{redirection_id}` | write | — | json_pointer |
| `mail` | `redirection_enable` | `PUT /1/mail_hostings/{service_mail}/redirections/{redirection_id}/enable` | write | — | json_pointer |
| `mail` | `redirection_get` | `GET /1/mail_hostings/{service_mail}/redirections/{redirection_id}` | read | — | json_pointer |
| `mail` | `redirection_list` | `GET /1/mail_hostings/{service_mail}/redirections` | read | page_number | json_pointer |
| `mail` | `redirection_target_add` | `POST /1/mail_hostings/{service_mail}/redirections/{redirection_id}/targets` | write | — | json_pointer |
| `mail` | `redirection_target_confirmation_resend` | `PUT /1/mail_hostings/{service_mail}/redirections/{redirection_id}/targets/{target_id}/resend-confirmation-request` | write | — | json_pointer |
| `mail` | `redirection_target_list` | `GET /1/mail_hostings/{service_mail}/redirections/{redirection_id}/targets` | read | — | json_pointer |
| `mail` | `redirection_target_remove` | `DELETE /1/mail_hostings/{service_mail}/redirections/{redirection_id}/targets/{redirection_target_id}` | write | — | json_pointer |
| `mail` | `redirection_update` | `PUT /1/mail_hostings/{service_mail}/redirections/{redirection_id}` | write | — | json_pointer |
| `public_cloud` | `cloud_access_list` | `GET /1/public_clouds/accesses` | read | — | json_pointer |
| `public_cloud` | `cloud_config_get` | `GET /1/public_clouds/config` | read | — | json_pointer |
| `public_cloud` | `cloud_credential_delete` | `DELETE /1/public_clouds/{public_cloud_id}/projects/{public_cloud_project_id}/credentials/{access_id}` | write | — | json_pointer |
| `public_cloud` | `cloud_get` | `GET /1/public_clouds/{public_cloud_id}` | read | — | json_pointer |
| `public_cloud` | `cloud_list` | `GET /1/public_clouds` | read | page_number | json_pointer |
| `public_cloud` | `cloud_project_create_with_invitation` | `POST /1/public_clouds/{public_cloud_id}/projects/invite` | write | — | json_pointer |
| `public_cloud` | `cloud_project_delete` | `DELETE /1/public_clouds/{public_cloud_id}/projects/{public_cloud_project_id}` | write | — | json_pointer |
| `public_cloud` | `cloud_project_get` | `GET /1/public_clouds/{public_cloud_id}/projects/{public_cloud_project_id}` | read | — | json_pointer |
| `public_cloud` | `cloud_project_list` | `GET /1/public_clouds/{public_cloud_id}/projects` | read | page_number | json_pointer |
| `public_cloud` | `cloud_project_list_all` | `GET /1/public_clouds/projects` | read | page_number | json_pointer |
| `public_cloud` | `cloud_project_update` | `PATCH /1/public_clouds/{public_cloud_id}/projects/{public_cloud_project_id}` | write | — | json_pointer |
| `public_cloud` | `cloud_update` | `PATCH /1/public_clouds/{public_cloud_id}` | write | — | json_pointer |
| `public_cloud` | `cloud_user_delete` | `DELETE /1/public_clouds/{public_cloud_id}/projects/{public_cloud_project_id}/users/{public_cloud_user_id}` | write | — | json_pointer |
| `public_cloud` | `cloud_user_get` | `GET /1/public_clouds/{public_cloud_id}/projects/{public_cloud_project_id}/users/{public_cloud_user_id}` | read | — | json_pointer |
| `public_cloud` | `cloud_user_invite` | `POST /1/public_clouds/{public_cloud_id}/projects/{public_cloud_project_id}/users/invite` | write | — | json_pointer |
| `public_cloud` | `cloud_user_list` | `GET /1/public_clouds/{public_cloud_id}/projects/{public_cloud_project_id}/users` | read | page_number | json_pointer |
| `public_cloud` | `cloud_user_reinvite` | `POST /1/public_clouds/{public_cloud_id}/projects/{public_cloud_project_id}/users/{public_cloud_user_id}/invite` | write | — | json_pointer |
| `public_cloud` | `database_backup_delete` | `DELETE /1/public_clouds/{public_cloud_id}/projects/{public_cloud_project_id}/dbaas/{dbaas_id}/backups/{backup_id}` | write | — | json_pointer |
| `public_cloud` | `database_backup_get` | `GET /1/public_clouds/{public_cloud_id}/projects/{public_cloud_project_id}/dbaas/{dbaas_id}/backups/{backup_id}` | read | — | json_pointer |
| `public_cloud` | `database_backup_list` | `GET /1/public_clouds/{public_cloud_id}/projects/{public_cloud_project_id}/dbaas/{dbaas_id}/backups` | read | — | json_pointer |
| `public_cloud` | `database_backup_schedule_create` | `POST /1/public_clouds/{public_cloud_id}/projects/{public_cloud_project_id}/dbaas/{dbaas_id}/backup_schedules` | write | — | json_pointer |
| `public_cloud` | `database_backup_schedule_delete` | `DELETE /1/public_clouds/{public_cloud_id}/projects/{public_cloud_project_id}/dbaas/{dbaas_id}/backup_schedules/{backup_schedule_id}` | write | — | json_pointer |
| `public_cloud` | `database_backup_schedule_get` | `GET /1/public_clouds/{public_cloud_id}/projects/{public_cloud_project_id}/dbaas/{dbaas_id}/backup_schedules/{backup_schedule_id}` | read | — | json_pointer |
| `public_cloud` | `database_backup_schedule_list` | `GET /1/public_clouds/{public_cloud_id}/projects/{public_cloud_project_id}/dbaas/{dbaas_id}/backup_schedules` | read | — | json_pointer |
| `public_cloud` | `database_backup_schedule_update` | `PATCH /1/public_clouds/{public_cloud_id}/projects/{public_cloud_project_id}/dbaas/{dbaas_id}/backup_schedules/{backup_schedule_id}` | write | — | json_pointer |
| `public_cloud` | `database_configuration_list` | `GET /1/public_clouds/{public_cloud_id}/projects/{public_cloud_project_id}/dbaas/{dbaas_id}/configurations` | read | — | json_pointer |
| `public_cloud` | `database_configuration_reference_get` | `GET /1/public_clouds/dbaas/configurations` | read | — | json_pointer |
| `public_cloud` | `database_configuration_remove` | `DELETE /1/public_clouds/{public_cloud_id}/projects/{public_cloud_project_id}/dbaas/{dbaas_id}/configurations` | write | — | json_pointer |
| `public_cloud` | `database_configuration_set` | `PUT /1/public_clouds/{public_cloud_id}/projects/{public_cloud_project_id}/dbaas/{dbaas_id}/configurations` | write | — | json_pointer |
| `public_cloud` | `database_delete` | `DELETE /1/public_clouds/{public_cloud_id}/projects/{public_cloud_project_id}/dbaas/{dbaas_id}` | write | — | json_pointer |
| `public_cloud` | `database_get` | `GET /1/public_clouds/{public_cloud_id}/projects/{public_cloud_project_id}/dbaas/{dbaas_id}` | read | — | json_pointer |
| `public_cloud` | `database_ip_filter_list` | `GET /1/public_clouds/{public_cloud_id}/projects/{public_cloud_project_id}/dbaas/{dbaas_id}/ip_filters` | read | — | json_pointer |
| `public_cloud` | `database_ip_filter_remove` | `DELETE /1/public_clouds/{public_cloud_id}/projects/{public_cloud_project_id}/dbaas/{dbaas_id}/ip_filters` | write | — | json_pointer |
| `public_cloud` | `database_ip_filter_set` | `PUT /1/public_clouds/{public_cloud_id}/projects/{public_cloud_project_id}/dbaas/{dbaas_id}/ip_filters` | write | — | json_pointer |
| `public_cloud` | `database_list` | `GET /1/public_clouds/{public_cloud_id}/projects/{public_cloud_project_id}/dbaas` | read | page_number | json_pointer |
| `public_cloud` | `database_list_all` | `GET /1/public_clouds/dbaas` | read | page_number | json_pointer |
| `public_cloud` | `database_log_list` | `GET /1/public_clouds/{public_cloud_id}/projects/{public_cloud_project_id}/dbaas/{dbaas_id}/logs` | read | page_number | json_pointer |
| `public_cloud` | `database_pack_filter_list` | `GET /1/public_clouds/dbaas/packs/filters` | read | — | json_pointer |
| `public_cloud` | `database_pack_list` | `GET /1/public_clouds/dbaas/packs` | read | page_number | json_pointer |
| `public_cloud` | `database_region_list` | `GET /1/public_clouds/dbaas/regions` | read | — | json_pointer |
| `public_cloud` | `database_restore_create` | `POST /1/public_clouds/{public_cloud_id}/projects/{public_cloud_project_id}/dbaas/{dbaas_id}/restores` | write | — | json_pointer |
| `public_cloud` | `database_restore_get` | `GET /1/public_clouds/{public_cloud_id}/projects/{public_cloud_project_id}/dbaas/{dbaas_id}/restores/{restore_id}` | read | — | json_pointer |
| `public_cloud` | `database_slow_log_toggle` | `POST /1/public_clouds/{public_cloud_id}/projects/{public_cloud_project_id}/dbaas/{dbaas_id}/toggle_slow_logs` | write | — | json_pointer |
| `public_cloud` | `database_type_list` | `GET /1/public_clouds/dbaas/types` | read | — | json_pointer |
| `public_cloud` | `database_update` | `PATCH /1/public_clouds/{public_cloud_id}/projects/{public_cloud_project_id}/dbaas/{dbaas_id}` | write | — | json_pointer |
| `public_cloud` | `kubernetes_apiserver_get` | `GET /1/public_clouds/{public_cloud_id}/projects/{public_cloud_project_id}/kaas/{kaas_id}/apiserver` | read | — | json_pointer |
| `public_cloud` | `kubernetes_apiserver_update` | `PATCH /1/public_clouds/{public_cloud_id}/projects/{public_cloud_project_id}/kaas/{kaas_id}/apiserver` | write | — | json_pointer |
| `public_cloud` | `kubernetes_availability_zone_list` | `GET /1/public_clouds/kaas/availability_zones` | read | — | json_pointer |
| `public_cloud` | `kubernetes_create` | `POST /1/public_clouds/{public_cloud_id}/projects/{public_cloud_project_id}/kaas` | write | — | json_pointer |
| `public_cloud` | `kubernetes_delete` | `DELETE /1/public_clouds/{public_cloud_id}/projects/{public_cloud_project_id}/kaas/{kaas_id}` | write | — | json_pointer |
| `public_cloud` | `kubernetes_flavor_filter_list` | `GET /1/public_clouds/{public_cloud_id}/projects/{public_cloud_project_id}/kaas/flavors/filters` | read | — | json_pointer |
| `public_cloud` | `kubernetes_flavor_list` | `GET /1/public_clouds/{public_cloud_id}/projects/{public_cloud_project_id}/kaas/flavors` | read | page_number | json_pointer |
| `public_cloud` | `kubernetes_get` | `GET /1/public_clouds/{public_cloud_id}/projects/{public_cloud_project_id}/kaas/{kaas_id}` | read | — | json_pointer |
| `public_cloud` | `kubernetes_ip_filter_list` | `GET /1/public_clouds/{public_cloud_id}/projects/{public_cloud_project_id}/kaas/{kaas_id}/ip_filters` | read | — | json_pointer |
| `public_cloud` | `kubernetes_ip_filter_remove` | `DELETE /1/public_clouds/{public_cloud_id}/projects/{public_cloud_project_id}/kaas/{kaas_id}/ip_filters` | write | — | json_pointer |
| `public_cloud` | `kubernetes_ip_filter_set` | `PUT /1/public_clouds/{public_cloud_id}/projects/{public_cloud_project_id}/kaas/{kaas_id}/ip_filters` | write | — | json_pointer |
| `public_cloud` | `kubernetes_list` | `GET /1/public_clouds/{public_cloud_id}/projects/{public_cloud_project_id}/kaas` | read | page_number | json_pointer |
| `public_cloud` | `kubernetes_list_all` | `GET /1/public_clouds/kaas` | read | page_number | json_pointer |
| `public_cloud` | `kubernetes_pack_list` | `GET /1/public_clouds/kaas/packs` | read | — | json_pointer |
| `public_cloud` | `kubernetes_pool_create` | `POST /1/public_clouds/{public_cloud_id}/projects/{public_cloud_project_id}/kaas/{kaas_id}/instance_pools` | write | — | json_pointer |
| `public_cloud` | `kubernetes_pool_delete` | `DELETE /1/public_clouds/{public_cloud_id}/projects/{public_cloud_project_id}/kaas/{kaas_id}/instance_pools/{kaas_worker_pool_id}` | write | — | json_pointer |
| `public_cloud` | `kubernetes_pool_get` | `GET /1/public_clouds/{public_cloud_id}/projects/{public_cloud_project_id}/kaas/{kaas_id}/instance_pools/{kaas_worker_pool_id}` | read | — | json_pointer |
| `public_cloud` | `kubernetes_pool_list` | `GET /1/public_clouds/{public_cloud_id}/projects/{public_cloud_project_id}/kaas/{kaas_id}/instance_pools` | read | page_number | json_pointer |
| `public_cloud` | `kubernetes_pool_update` | `PATCH /1/public_clouds/{public_cloud_id}/projects/{public_cloud_project_id}/kaas/{kaas_id}/instance_pools/{kaas_worker_pool_id}` | write | — | json_pointer |
| `public_cloud` | `kubernetes_region_list` | `GET /1/public_clouds/kaas/regions` | read | — | json_pointer |
| `public_cloud` | `kubernetes_update` | `PATCH /1/public_clouds/{public_cloud_id}/projects/{public_cloud_project_id}/kaas/{kaas_id}` | write | — | json_pointer |
| `public_cloud` | `kubernetes_version_list` | `GET /1/public_clouds/kaas/versions` | read | — | json_pointer |
| `public_cloud` | `object_storage_create` | `POST /1/public_clouds/{public_cloud_id}/projects/{public_cloud_project_id}/s3aas` | write | — | json_pointer |
| `public_cloud` | `object_storage_delete` | `DELETE /1/public_clouds/{public_cloud_id}/projects/{public_cloud_project_id}/s3aas/{s3aas_id}` | write | — | json_pointer |
| `public_cloud` | `object_storage_get` | `GET /1/public_clouds/{public_cloud_id}/projects/{public_cloud_project_id}/s3aas/{s3aas_id}` | read | — | json_pointer |
| `public_cloud` | `object_storage_list` | `GET /1/public_clouds/{public_cloud_id}/projects/{public_cloud_project_id}/s3aas` | read | page_number | json_pointer |
| `public_cloud` | `object_storage_list_all` | `GET /1/public_clouds/s3aas` | read | page_number | json_pointer |
| `public_cloud` | `object_storage_price_list` | `GET /1/public_clouds/s3aas/prices` | read | — | json_pointer |
| `public_cloud` | `object_storage_region_list` | `GET /1/public_clouds/s3aas/regions` | read | — | json_pointer |
| `public_cloud` | `object_storage_update` | `PATCH /1/public_clouds/{public_cloud_id}/projects/{public_cloud_project_id}/s3aas/{s3aas_id}` | write | — | json_pointer |
| `reference` | `action_get` | `GET /1/actions/{action_id}` | read | — | json_pointer |
| `reference` | `action_list` | `GET /1/actions` | read | — | json_pointer |
| `reference` | `country_get` | `GET /1/countries/{country_id}` | read | — | json_pointer |
| `reference` | `country_list` | `GET /1/countries` | read | page_number | json_pointer |
| `reference` | `event_get` | `GET /2/events/{event_id}` | read | — | json_pointer |
| `reference` | `event_list` | `GET /2/events` | read | — | json_pointer |
| `reference` | `event_public_cloud_status_list` | `GET /2/events/public-cloud-status` | read | — | json_pointer |
| `reference` | `language_get` | `GET /1/languages/{language_id}` | read | — | json_pointer |
| `reference` | `language_list` | `GET /1/languages` | read | page_number | json_pointer |
| `reference` | `product_list` | `GET /1/products` | read | page_number | json_pointer |
| `reference` | `task_get` | `GET /1/async/tasks/{task_uuid}` | read | — | json_pointer |
| `reference` | `task_list` | `GET /1/async/tasks` | read | page_number | json_pointer |
| `reference` | `timezone_get` | `GET /1/timezones/{timezone_id}` | read | — | json_pointer |
| `reference` | `timezone_list` | `GET /1/timezones` | read | page_number | json_pointer |
| `swiss_backup` | `swiss_backup_acronis_get` | `GET /1/swiss_backups/{swiss_backup_id}/acronis_informations` | read | — | json_pointer |
| `swiss_backup` | `swiss_backup_admin_create` | `POST /1/swiss_backups/{swiss_backup_id}/admin` | write | — | json_pointer |
| `swiss_backup` | `swiss_backup_admin_update` | `PUT /1/swiss_backups/{swiss_backup_id}/admin` | write | — | json_pointer |
| `swiss_backup` | `swiss_backup_get` | `GET /1/swiss_backups/{swiss_backup_id}` | read | — | json_pointer |
| `swiss_backup` | `swiss_backup_list` | `GET /1/swiss_backups` | read | page_number | json_pointer |
| `swiss_backup` | `swiss_backup_price_calculate` | `GET /1/swiss_backups/calculate` | read | — | json_pointer |
| `swiss_backup` | `swiss_backup_pricing_list` | `GET /1/swiss_backups/pricing` | read | — | json_pointer |
| `swiss_backup` | `swiss_backup_slot_create` | `POST /1/swiss_backups/{swiss_backup_id}/slots` | write | — | json_pointer |
| `swiss_backup` | `swiss_backup_slot_delete` | `DELETE /1/swiss_backups/{swiss_backup_id}/slots/{slot_id}` | write | — | json_pointer |
| `swiss_backup` | `swiss_backup_slot_disable` | `POST /1/swiss_backups/{swiss_backup_id}/slots/{slot_id}/disable` | write | — | json_pointer |
| `swiss_backup` | `swiss_backup_slot_enable` | `POST /1/swiss_backups/{swiss_backup_id}/slots/{slot_id}/enable` | write | — | json_pointer |
| `swiss_backup` | `swiss_backup_slot_get` | `GET /1/swiss_backups/{swiss_backup_id}/slots/{slot_id}` | read | — | json_pointer |
| `swiss_backup` | `swiss_backup_slot_list` | `GET /1/swiss_backups/{swiss_backup_id}/slots` | read | — | json_pointer |
| `swiss_backup` | `swiss_backup_slot_update` | `PUT /1/swiss_backups/{swiss_backup_id}/slots/{slot_id}` | write | — | json_pointer |
| `swiss_backup` | `swiss_backup_update` | `PUT /1/swiss_backups/{swiss_backup_id}` | write | — | json_pointer |
| `web_hosting` | `web_hosting_get` | `GET /1/web_hostings/{web_hosting_id}` | read | — | json_pointer |
| `web_hosting` | `web_hosting_site_get` | `GET /1/web_hostings/{web_hosting_id}/sites/{site_id}` | read | — | json_pointer |

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `DELETE /1/web_hostings/{web_hosting_id}/sites/{site_id}` | rend un mot de passe (mqtt.password) dans sa réponse | réglages |
| `GET /1/public_clouds/{public_cloud_id}/projects/{public_cloud_project_id}/credentials` | rend les identifiants S3 du projet (secret) | réglages |
| `GET /1/public_clouds/{public_cloud_id}/projects/{public_cloud_project_id}/dbaas/{dbaas_id}/logs/download` | journaux de la base rendus en bloc (contenu ou adresse de téléchargement, forme non décrite) | réglages |
| `GET /1/public_clouds/{public_cloud_id}/projects/{public_cloud_project_id}/kaas/{kaas_id}/kube_config` | rend le kubeconfig d'administration du cluster | réglages |
| `GET /1/public_clouds/{public_cloud_id}/projects/{public_cloud_project_id}/users/{public_cloud_user_id}/authentication/{type}` | rend le fichier d'authentification OpenStack de l'utilisateur (binaire, identifiants) | réglages |
| `GET /1/public_clouds/{public_cloud_id}/projects/{public_cloud_project_id}/users/{public_cloud_user_id}/openrc` | rend le fichier d'authentification OpenStack de l'utilisateur (binaire, identifiants) | réglages |
| `GET /1/swiss_backups/{swiss_backup_id}/slots/{slot_id}/rclone` | rend la configuration rclone de l'espace en texte (accès au stockage, forme non décrite) | réglages |
| `GET /1/web_hostings/sites` | rend le mot de passe de la base de données des applications de chaque site | réglages |
| `GET /2/domains/{domain}/dnssec/check` | dépréciée par la spécification | automatique |
| `GET /2/domains/{domain}/zones` | dépréciée par la spécification | automatique |
| `GET /2/profile/applications/passwords` | mots de passe d'application de l'utilisateur : hors d'un connecteur | réglages |
| `GET /2/profile/applications/passwords/{password_id}` | mots de passe d'application de l'utilisateur : hors d'un connecteur | réglages |
| `PATCH /1/public_clouds/{public_cloud_id}/projects/{public_cloud_project_id}/users/{public_cloud_user_id}` | reçoit le mot de passe de l'utilisateur OpenStack ; mise à jour par invitation gardée | réglages |
| `PATCH /1/web_hostings/{web_hosting_id}/sites/{site_id}` | rend le mot de passe de la base de données des applications du site | réglages |
| `PATCH /2/profile` | reçoit le mot de passe actuel et le nouveau mot de passe de l'utilisateur | réglages |
| `POST /1/public_clouds/{public_cloud_id}/projects` | reçoit le mot de passe du premier utilisateur OpenStack (user_password) ; création par invitation gardée | réglages |
| `POST /1/public_clouds/{public_cloud_id}/projects/{public_cloud_project_id}/credentials` | rend les identifiants S3 créés (secret) | réglages |
| `POST /1/public_clouds/{public_cloud_id}/projects/{public_cloud_project_id}/dbaas` | rend le mot de passe de l'administrateur de la base (admin_password) | réglages |
| `POST /1/public_clouds/{public_cloud_id}/projects/{public_cloud_project_id}/dbaas/{dbaas_id}/reset_password` | rend le nouveau mot de passe de la base | réglages |
| `POST /1/public_clouds/{public_cloud_id}/projects/{public_cloud_project_id}/users` | reçoit le mot de passe de l'utilisateur OpenStack ; invitation gardée | réglages |
| `POST /1/swiss_backups/{swiss_backup_id}/admin/request_password` | rend un jeton de réinitialisation du mot de passe de l'administrateur Acronis | réglages |
| `POST /1/swiss_backups/{swiss_backup_id}/slots/{slot_id}/request_password` | rend un jeton de réinitialisation du mot de passe de l'espace de sauvegarde | réglages |
| `POST /2/domains/accounts/{account}/contacts/emails/verifications/{uuid}/verify` | reçoit le jeton de vérification envoyé au contact | réglages |
| `POST /2/domains/accounts/{account}/create` | achat d'un nom de domaine (commande facturée) | réglages |
| `POST /2/domains/accounts/{account}/create/{domain}` | achat d'un nom de domaine (commande facturée, nouvelle tentative) | réglages |
| `POST /2/domains/accounts/{account}/documents` | téléversement d'une pièce justificative (document d'identité encodé dans le corps) | réglages |
| `POST /2/domains/accounts/{account}/transfer` | transfert d'un nom de domaine (commande facturée, code d'autorisation du domaine en entrée) | réglages |
| `POST /2/domains/accounts/{account}/transfer/{domain}` | transfert d'un nom de domaine (commande facturée, nouvelle tentative) | réglages |
| `POST /2/domains/{domain}/dnssec/disable` | dépréciée par la spécification | automatique |
| `POST /2/domains/{domain}/dnssec/enable` | dépréciée par la spécification | automatique |
| `POST /2/profile/applications/passwords` | rend le mot de passe d'application créé | réglages |
| `POST /2/profile/avatar` | téléversement d'une image encodée dans le corps : hors du périmètre | réglages |
| `POST /2/profile/ksuites/mailboxes` | reçoit le mot de passe de la boîte à rattacher | réglages |
| `PUT /1/mail_hostings/{service_mail}/mailboxes/{mailbox}` | même mise à jour que PATCH (mailbox_update) | réglages |
| `PUT /2/domains/{domain}/nameservers` | dépréciée par la spécification | automatique |
| `PUT /2/profile/ksuites/mailboxes/{mailbox_id}/update_password` | reçoit le mot de passe de la boîte | réglages |

Hors du périmètre retenu (`[scope]` des réglages), par raison :

| Raison | Opérations |
| :--- | ---: |
| hors du périmètre retenu au lot C7 quater (hébergement : compte, domaines, DNS, courrier, hébergement web, Public Cloud, Swiss Backup ; le reste de l'API d'Infomaniak : ROADMAP) | 1342 |
| conversion de médias du Public Cloud : hors du périmètre retenu au lot C7 quater (ROADMAP) | 40 |
| invitations d'utilisateurs et leurs accès aux produits : hors du périmètre retenu au lot C7 quater (ROADMAP) | 18 |

## Écarts depuis la génération précédente

Version `0.1.1` (spécification `1.0.0`) : ajouts ou modifications compatibles.
* Modifiées : `account_team_list`, `account_team_user_list`, `account_user_list`, `cloud_list`, `cloud_project_list`, `cloud_project_list_all`, `cloud_user_list`, `country_list`, `database_list`, `database_list_all`, `database_pack_list`, `domain_document_list`, `domain_list`, `domain_zone_list`, `kubernetes_flavor_list`, `kubernetes_list`, `kubernetes_list_all`, `kubernetes_pool_list`, `language_list`, `mail_hosting_list`, `mailbox_alias_list`, `mailbox_list`, `mailing_list_subscriber_list`, `object_storage_list`, `object_storage_list_all`, `product_list`, `redirection_list`, `swiss_backup_list`, `task_list`, `timezone_list`, `zone_record_list`

## Points à relire

- [x] `auth` : moyens bearer : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai profile_get ; « qui suis-je » absent
- [x] `cases` : account_list : exemple du paramètre order_by contraire à son schéma, écarté ; account_product_assignment_search : entrées du cas fixées par les réglages (assignments) ; account_team_assignment_add : entrées du cas fixées par les réglages (team_assignment_type) ; account_team_assignment_remove : entrées du cas fixées par les réglages (team_assignment_type) ; account_team_list : exemple du paramètre order_by contraire à son schéma, écarté ; account_team_user_list : exemple du paramètre order_by contraire à son schéma, écarté ; account_user_list : exemple de réponse dont /data n'est pas une liste : mis en liste dans le cas ([output.operations]) ; account_user_list : exemple du paramètre order_by contraire à son schéma, écarté ; auto_reply_create : entrées du cas fixées par les réglages (dont_reply_to) ; auto_reply_update : entrées du cas fixées par les réglages (dont_reply_to) ; cloud_list : exemple du paramètre order_by contraire à son schéma, écarté ; cloud_project_list : exemple du paramètre order_by contraire à son schéma, écarté ; cloud_project_list_all : exemple du paramètre order_by contraire à son schéma, écarté ; cloud_project_list_all : exemple du paramètre public_cloud_id contraire à son schéma, écarté ; cloud_user_list : exemple du paramètre order_by contraire à son schéma, écarté ; database_backup_list : exemple du paramètre order_by contraire à son schéma, écarté ; database_backup_schedule_create : entrées du cas fixées par les réglages (is_pitr_enabled, retention) ; database_backup_schedule_update : entrées du cas fixées par les réglages (is_pitr_enabled, retention) ; database_delete : exemple du paramètre keep_backup_files contraire à son schéma, écarté ; database_list : exemple du paramètre order_by contraire à son schéma, écarté ; database_list_all : exemple du paramètre order_by contraire à son schéma, écarté ; database_log_list : exemple du paramètre from_date contraire à son schéma, écarté ; database_log_list : exemple du paramètre page contraire à son schéma, écarté ; database_log_list : exemple du paramètre per_page contraire à son schéma, écarté ; database_log_list : exemple du paramètre to_date contraire à son schéma, écarté ; domain_contact_create : entrées du cas fixées par les réglages (type) ; domain_list : exemple du paramètre account_id contraire à son schéma, écarté ; domain_list : exemple du paramètre expires_after contraire à son schéma, écarté ; domain_list : exemple du paramètre expires_before contraire à son schéma, écarté ; domain_nameserver_update : entrées du cas fixées par les réglages (use_infomaniak_ns) ; domain_zone_list : exemple de réponse sans /data : liste vide ajoutée au cas ; kubernetes_list : exemple du paramètre order_by contraire à son schéma, écarté ; kubernetes_list_all : exemple du paramètre order_by contraire à son schéma, écarté ; kubernetes_list_all : exemple du paramètre public_cloud_id contraire à son schéma, écarté ; kubernetes_pool_create : entrées du cas fixées par les réglages (maximum_instances, minimum_instances) ; kubernetes_pool_list : exemple du paramètre order_by contraire à son schéma, écarté ; kubernetes_pool_update : entrées du cas fixées par les réglages (maximum_instances, minimum_instances) ; mail_hosting_list : exemple de réponse dont /data n'est pas une liste : mis en liste dans le cas ([output.operations]) ; mailbox_auto_reply_model_create : entrées du cas fixées par les réglages (dont_reply_to) ; mailbox_auto_reply_model_update : entrées du cas fixées par les réglages (dont_reply_to) ; mailbox_list : exemple du paramètre order_by contraire à son schéma, écarté ; mailing_list_subscriber_list : exemple du paramètre order_by contraire à son schéma, écarté ; object_storage_list : exemple du paramètre order_by contraire à son schéma, écarté ; object_storage_list_all : exemple du paramètre order_by contraire à son schéma, écarté ; product_list : exemple du paramètre account_id contraire à son schéma, écarté ; product_list : exemple du paramètre product_id contraire à son schéma, écarté ; product_list : exemple du paramètre service_id contraire à son schéma, écarté ; swiss_backup_list : exemple du paramètre order_by contraire à son schéma, écarté ; swiss_backup_price_calculate : entrées du cas fixées par les réglages (size) ; swiss_backup_price_calculate : exemple du paramètre is_demo contraire à son schéma, écarté ; swiss_backup_slot_create : entrées du cas fixées par les réglages (lang, size) ; swiss_backup_slot_update : entrées du cas fixées par les réglages (activate_notifications, lang, size) ; swiss_backup_update : entrées du cas fixées par les réglages (storage_reserved_acronis) ; textes d'exemple remplacés par des textes fictifs ([cases.replace]) : 20 ; zone_flatify : entrées du cas fixées par les réglages (sub_zones) ; zone_record_create : entrées du cas fixées par les réglages (ttl) ; zone_record_update : entrées du cas fixées par les réglages (ttl)
- [x] `effects` : POST /1/accounts/{account}/products/assignments : effet read imposé par les réglages ; POST /2/domains/accounts/{account}/check : effet read imposé par les réglages
- [x] `excluded` : exclusions automatiques à confirmer (ou opérations à écrire à la main) : GET /2/domains/{domain}/dnssec/check, GET /2/domains/{domain}/zones, POST /2/domains/{domain}/dnssec/disable, POST /2/domains/{domain}/dnssec/enable, PUT /2/domains/{domain}/nameservers
- [x] `i18n` : clés lyxal_i18n connect.infomaniak.name, connect.infomaniak.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : account_current_product_list : paramètre objet filter (deepObject) non repris ; account_list.order_by : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; account_product_assignment_search.assignments[].assignment_type : valeurs admises écrites entre guillemets, guillemets retirés ; account_product_list : paramètre objet filter (deepObject) non repris ; account_tag_list.order_by : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; account_team_assignment_add.team_assignment_type : valeurs admises écrites entre guillemets, guillemets retirés ; account_team_assignment_remove.team_assignment_type : valeurs admises écrites entre guillemets, guillemets retirés ; account_team_create.app_accesses.mail.mailboxes[].permissions : objet de plus de 4 niveaux, taille sérialisée bornée ; account_team_list : paramètre objet filter (deepObject) non repris ; account_team_list.order_by : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; account_team_user_list.order_by : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; account_user_list : paramètre objet filter (deepObject) non repris ; account_user_list.order_by : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; cloud_list : paramètre objet filter (deepObject) non repris ; cloud_list.order_by : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; cloud_project_list : paramètre objet filter (deepObject) non repris ; cloud_project_list.order_by : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; cloud_project_list_all : paramètre objet filter (deepObject) non repris ; cloud_project_list_all.order_by : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; cloud_user_list : paramètre objet filter (deepObject) non repris ; cloud_user_list.order_by : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; country_list.order_by : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; database_backup_list : paramètre objet filter (deepObject) non repris ; database_backup_list.order_by : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; database_configuration_reference_get : paramètre objet filter (deepObject) non repris ; database_get : paramètre objet filter (deepObject) non repris ; database_list : paramètre objet filter (deepObject) non repris ; database_list.order_by : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; database_list_all : paramètre objet filter (deepObject) non repris ; database_list_all.order_by : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; database_log_list : paramètre objet filter (deepObject) non repris ; database_pack_filter_list : paramètre objet filter (deepObject) non repris ; database_pack_list : paramètre objet filter (deepObject) non repris ; database_restore_create.new_service.pack_id : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; database_restore_create.new_service.region : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; database_restore_create.new_service.version : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; database_update.pack_id : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; domain_contact_create.country_code : règle country_code_iso2 déduite du nom ; domain_contact_create.type : valeurs admises écrites entre guillemets, guillemets retirés ; domain_contact_update.country_code : règle country_code_iso2 déduite du nom ; domain_list.resale_status : valeurs admises écrites entre guillemets, guillemets retirés ; kubernetes_availability_zone_list.region : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; kubernetes_create.region : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; kubernetes_flavor_filter_list.region : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; kubernetes_flavor_list : paramètre objet filter (deepObject) non repris ; kubernetes_flavor_list.region : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; kubernetes_list : paramètre objet filter (deepObject) non repris ; kubernetes_list.order_by : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; kubernetes_list_all : paramètre objet filter (deepObject) non repris ; kubernetes_list_all.order_by : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; kubernetes_pool_create.flavor : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; kubernetes_pool_list : paramètre objet filter (deepObject) non repris ; kubernetes_pool_list.order_by : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; language_list.order_by : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; mail_address_list : paramètre objet filters (deepObject) non repris ; mail_hosting_list : paramètre objet filter (deepObject) non repris ; mail_hosting_list.order_by : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; mailbox_alias_list.order_by : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; mailbox_list : paramètre objet filter (deepObject) non repris ; mailbox_list.order_by : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; mailing_list_send.message : longueur admise 1000000 (réglages [inputs.text_lengths]) ; mailing_list_subscriber_list.order_by : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; object_storage_create.region : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; object_storage_list : paramètre objet filter (deepObject) non repris ; object_storage_list.order_by : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; object_storage_list_all : paramètre objet filter (deepObject) non repris ; object_storage_list_all.order_by : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; object_storage_price_list : paramètre objet filter (deepObject) non repris ; paramètre limit non repris (réglages [inputs] query_omitted) ; paramètre order_for non repris (réglages [inputs] query_omitted) ; paramètre return non repris (réglages [inputs] query_omitted) ; paramètre skip non repris (réglages [inputs] query_omitted) ; product_list.order_by : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; redirection_list.order_by : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; swiss_backup_list.order_by : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; task_list.order_by : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; timezone_list.order_by : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; zone_record_create.source : motif remplacé par les réglages ([inputs.body_patterns]) ; zone_record_list : paramètre objet filter (deepObject) non repris ; zone_record_list.order_by : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée)
- [x] `license` : licence de la spécification : « MIT License » déclarée par la description, texte de licence introuvable à l'adresse donnée (404) : non recopiée dans le dépôt, lue pour les noms, chemins et schémas
- [x] `pagination` : 31 listes sans maximum connu de taille de page, terminées sur une page vide : account_team_list, account_team_user_list, account_user_list, cloud_list, cloud_project_list, cloud_project_list_all, cloud_user_list, country_list, database_list, database_list_all, database_pack_list, domain_document_list, domain_list, domain_zone_list, kubernetes_flavor_list, kubernetes_list, kubernetes_list_all, kubernetes_pool_list, language_list, mail_hosting_list, mailbox_alias_list, mailbox_list, mailing_list_subscriber_list, object_storage_list, object_storage_list_all, product_list, redirection_list, swiss_backup_list, task_list, timezone_list, zone_record_list ; account_list : liste sans pagination reconnue (none) ; account_service_list : liste sans pagination reconnue (none) ; action_list : liste sans pagination reconnue (none) ; auto_reply_list : liste sans pagination reconnue (none) ; cloud_access_list : liste sans pagination reconnue (none) ; database_backup_list : liste sans pagination reconnue (none) ; database_backup_schedule_list : liste sans pagination reconnue (none) ; database_configuration_list : liste sans pagination reconnue (none) ; database_configuration_reference_get : liste sans pagination reconnue (none) ; database_ip_filter_list : liste sans pagination reconnue (none) ; database_pack_filter_list : liste sans pagination reconnue (none) ; database_region_list : liste sans pagination reconnue (none) ; database_type_list : liste sans pagination reconnue (none) ; domain_contact_list : liste sans pagination reconnue (none) ; event_list : liste sans pagination reconnue (none) ; kubernetes_apiserver_get : liste sans pagination reconnue (none) ; kubernetes_availability_zone_list : liste sans pagination reconnue (none) ; kubernetes_ip_filter_list : liste sans pagination reconnue (none) ; kubernetes_pack_list : liste sans pagination reconnue (none) ; kubernetes_region_list : liste sans pagination reconnue (none) ; kubernetes_version_list : liste sans pagination reconnue (none) ; mail_address_list : liste sans pagination reconnue (none) ; mailbox_auto_reply_model_list : liste sans pagination reconnue (none) ; object_storage_price_list : liste sans pagination reconnue (none) ; object_storage_region_list : liste sans pagination reconnue (none) ; profile_email_list : liste sans pagination reconnue (none) ; profile_phone_list : liste sans pagination reconnue (none) ; redirection_target_list : liste sans pagination reconnue (none) ; swiss_backup_slot_list : liste sans pagination reconnue (none) ; tld_list : liste sans pagination reconnue (none)
- [x] `rate_limit` : débit déclaré : {"per_second": 1} (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs secrets retirés des réponses (output.redact) : filestash_url (3)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : account_tag_delete, account_team_assignment_remove, account_team_delete, account_team_user_remove, auto_reply_delete, cloud_credential_delete, cloud_project_create_with_invitation, cloud_project_delete, cloud_user_delete, cloud_user_reinvite, database_backup_delete, database_backup_schedule_delete, database_configuration_remove, database_configuration_set, database_delete, database_ip_filter_remove, database_ip_filter_set, database_restore_create, domain_dnssec_disable, domain_nameserver_update, kubernetes_apiserver_update, kubernetes_create, kubernetes_delete, kubernetes_ip_filter_remove, kubernetes_ip_filter_set, kubernetes_pool_create, kubernetes_pool_delete, kubernetes_pool_update, mailbox_alias_delete, mailbox_auto_reply_model_delete, mailbox_delete, mailbox_forwarding_add, mailbox_forwarding_delete, mailbox_forwarding_delete_all, mailbox_forwarding_update, mailing_list_delete, mailing_list_send, mailing_list_subscriber_remove, object_storage_create, object_storage_delete, object_storage_update, profile_avatar_delete, profile_email_delete, profile_mailbox_unlink, profile_phone_delete, redirection_create, redirection_delete, redirection_enable, redirection_target_add, redirection_target_remove, redirection_update, swiss_backup_slot_delete, swiss_backup_slot_disable, swiss_backup_update, zone_delete, zone_flatify, zone_record_delete, zone_record_update, zone_update
