# Couverture du connecteur `sendgrid`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : 27 descriptions OpenAPI, version `1.0.0` (OpenAPI en 27 fichiers)
* Empreinte de la spécification : `sha256:4a36544db644d07544b0e27f119a00385f5aad5dddb2d4adafec3af721deef75`
* Source : https://github.com/twilio/sendgrid-oai/tree/51a0dee5a218634f0775cdc589e3d728136674de/spec/json (27 fichiers, JSON resserré)
* Licence de la spécification : MIT (texte recopié : specs/sendgrid/LICENSE)
* Version du connecteur : `0.1.0`
* Opérations : 187 générées, 26 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `account` | `account_credit_get` | `GET /v3/user/credits` | read | — | http_status |
| `account` | `account_email_get` | `GET /v3/user/email` | read | — | http_status |
| `account` | `account_get` | `GET /v3/user/account` | read | — | http_status |
| `account` | `account_profile_get` | `GET /v3/user/profile` | read | — | http_status |
| `account` | `account_profile_update` | `PATCH /v3/user/profile` | write | — | http_status |
| `account` | `account_username_get` | `GET /v3/user/username` | read | — | http_status |
| `account` | `scope_list` | `GET /v3/scopes` | read | — | http_status |
| `contacts` | `contact_batch_get` | `POST /v3/marketing/contacts/batch` | read | — | http_status |
| `contacts` | `contact_count` | `GET /v3/marketing/contacts/count` | read | — | http_status |
| `contacts` | `contact_delete` | `DELETE /v3/marketing/contacts` | write | — | http_status |
| `contacts` | `contact_get` | `GET /v3/marketing/contacts/{id}` | read | — | http_status |
| `contacts` | `contact_identifier_delete` | `DELETE /v3/marketing/contacts/{contact_id}/identifiers` | write | — | http_status |
| `contacts` | `contact_import_get` | `GET /v3/marketing/contacts/imports/{id}` | read | — | http_status |
| `contacts` | `contact_sample_list` | `GET /v3/marketing/contacts` | read | — | http_status |
| `contacts` | `contact_search` | `POST /v3/marketing/contacts/search` | read | — | http_status |
| `contacts` | `contact_search_by_email` | `POST /v3/marketing/contacts/search/emails` | read | — | http_status |
| `contacts` | `contact_search_by_identifier` | `POST /v3/marketing/contacts/search/identifiers/{identifier_type}` | read | — | http_status |
| `contacts` | `contact_upsert` | `PUT /v3/marketing/contacts` | write | — | http_status |
| `contacts` | `custom_field_create` | `POST /v3/marketing/field_definitions` | write | — | http_status |
| `contacts` | `custom_field_delete` | `DELETE /v3/marketing/field_definitions/{custom_field_id}` | write | — | http_status |
| `contacts` | `custom_field_list` | `GET /v3/marketing/field_definitions` | read | — | http_status |
| `contacts` | `custom_field_update` | `PATCH /v3/marketing/field_definitions/{custom_field_id}` | write | — | http_status |
| `contacts` | `list_contact_count` | `GET /v3/marketing/lists/{id}/contacts/count` | read | — | http_status |
| `contacts` | `list_contact_remove` | `DELETE /v3/marketing/lists/{id}/contacts` | write | — | http_status |
| `contacts` | `list_create` | `POST /v3/marketing/lists` | write | — | http_status |
| `contacts` | `list_delete` | `DELETE /v3/marketing/lists/{id}` | write | — | http_status |
| `contacts` | `list_get` | `GET /v3/marketing/lists/{id}` | read | — | http_status |
| `contacts` | `list_list` | `GET /v3/marketing/lists` | read | next_url | http_status |
| `contacts` | `list_update` | `PATCH /v3/marketing/lists/{id}` | write | — | http_status |
| `contacts` | `segment_create` | `POST /v3/marketing/segments/2.0` | write | — | http_status |
| `contacts` | `segment_delete` | `DELETE /v3/marketing/segments/2.0/{segment_id}` | write | — | http_status |
| `contacts` | `segment_get` | `GET /v3/marketing/segments/2.0/{segment_id}` | read | — | http_status |
| `contacts` | `segment_list` | `GET /v3/marketing/segments/2.0` | read | — | http_status |
| `contacts` | `segment_refresh` | `POST /v3/marketing/segments/2.0/refresh/{segment_id}` | write | — | http_status |
| `contacts` | `segment_update` | `PATCH /v3/marketing/segments/2.0/{segment_id}` | write | — | http_status |
| `designs` | `design_create` | `POST /v3/designs` | write | — | http_status |
| `designs` | `design_delete` | `DELETE /v3/designs/{id}` | write | — | http_status |
| `designs` | `design_duplicate` | `POST /v3/designs/{id}` | write | — | http_status |
| `designs` | `design_get` | `GET /v3/designs/{id}` | read | — | http_status |
| `designs` | `design_list` | `GET /v3/designs` | read | next_url | http_status |
| `designs` | `design_update` | `PATCH /v3/designs/{id}` | write | — | http_status |
| `designs` | `prebuilt_design_duplicate` | `POST /v3/designs/pre-builts/{id}` | write | — | http_status |
| `designs` | `prebuilt_design_get` | `GET /v3/designs/pre-builts/{id}` | read | — | http_status |
| `designs` | `prebuilt_design_list` | `GET /v3/designs/pre-builts` | read | next_url | http_status |
| `domains` | `branded_link_create` | `POST /v3/whitelabel/links` | write | — | http_status |
| `domains` | `branded_link_default_get` | `GET /v3/whitelabel/links/default` | read | — | http_status |
| `domains` | `branded_link_delete` | `DELETE /v3/whitelabel/links/{id}` | write | — | http_status |
| `domains` | `branded_link_get` | `GET /v3/whitelabel/links/{id}` | read | — | http_status |
| `domains` | `branded_link_list` | `GET /v3/whitelabel/links` | read | — | http_status |
| `domains` | `branded_link_update` | `PATCH /v3/whitelabel/links/{id}` | write | — | http_status |
| `domains` | `branded_link_validate` | `POST /v3/whitelabel/links/{id}/validate` | write | — | http_status |
| `domains` | `domain_create` | `POST /v3/whitelabel/domains` | write | — | http_status |
| `domains` | `domain_default_get` | `GET /v3/whitelabel/domains/default` | read | — | http_status |
| `domains` | `domain_delete` | `DELETE /v3/whitelabel/domains/{domain_id}` | write | — | http_status |
| `domains` | `domain_get` | `GET /v3/whitelabel/domains/{domain_id}` | read | — | http_status |
| `domains` | `domain_list` | `GET /v3/whitelabel/domains` | read | offset_limit | http_status |
| `domains` | `domain_update` | `PATCH /v3/whitelabel/domains/{domain_id}` | write | — | http_status |
| `domains` | `domain_validate` | `POST /v3/whitelabel/domains/{id}/validate` | write | — | http_status |
| `mail` | `email_send` | `POST /v3/mail/send` | write | — | http_status |
| `mail` | `email_validate` | `POST /v3/validations/email` | write | — | http_status |
| `mail` | `email_validation_job_get` | `GET /v3/validations/email/jobs/{job_id}` | read | — | http_status |
| `mail` | `email_validation_job_list` | `GET /v3/validations/email/jobs` | read | — | http_status |
| `mail` | `log_get` | `GET /v3/logs/{sg_message_id}` | read | — | http_status |
| `mail` | `log_search` | `POST /v3/logs` | read | — | http_status |
| `mail` | `mail_batch_create` | `POST /v3/mail/batch` | write | — | http_status |
| `mail` | `mail_batch_get` | `GET /v3/mail/batch/{batch_id}` | read | — | http_status |
| `mail` | `message_get` | `GET /v3/messages/{msg_id}` | read | — | http_status |
| `mail` | `message_list` | `GET /v3/messages` | read | — | http_status |
| `mail` | `scheduled_send_create` | `POST /v3/user/scheduled_sends` | write | — | http_status |
| `mail` | `scheduled_send_delete` | `DELETE /v3/user/scheduled_sends/{batch_id}` | write | — | http_status |
| `mail` | `scheduled_send_get` | `GET /v3/user/scheduled_sends/{batch_id}` | read | — | http_status |
| `mail` | `scheduled_send_list` | `GET /v3/user/scheduled_sends` | read | — | http_status |
| `mail` | `scheduled_send_update` | `PATCH /v3/user/scheduled_sends/{batch_id}` | write | — | http_status |
| `senders` | `sender_create` | `POST /v3/marketing/senders` | write | — | http_status |
| `senders` | `sender_delete` | `DELETE /v3/marketing/senders/{id}` | write | — | http_status |
| `senders` | `sender_get` | `GET /v3/marketing/senders/{id}` | read | — | http_status |
| `senders` | `sender_list` | `GET /v3/marketing/senders` | read | — | http_status |
| `senders` | `sender_update` | `PATCH /v3/marketing/senders/{id}` | write | — | http_status |
| `senders` | `sender_verification_resend` | `POST /v3/marketing/senders/{id}/resend_verification` | write | — | http_status |
| `senders` | `verified_sender_create` | `POST /v3/verified_senders` | write | — | http_status |
| `senders` | `verified_sender_delete` | `DELETE /v3/verified_senders/{id}` | write | — | http_status |
| `senders` | `verified_sender_domain_list` | `GET /v3/verified_senders/domains` | read | — | http_status |
| `senders` | `verified_sender_list` | `GET /v3/verified_senders` | read | — | http_status |
| `senders` | `verified_sender_resend` | `POST /v3/verified_senders/resend/{id}` | write | — | http_status |
| `senders` | `verified_sender_step_get` | `GET /v3/verified_senders/steps_completed` | read | — | http_status |
| `senders` | `verified_sender_update` | `PATCH /v3/verified_senders/{id}` | write | — | http_status |
| `settings` | `alert_create` | `POST /v3/alerts` | write | — | http_status |
| `settings` | `alert_delete` | `DELETE /v3/alerts/{alert_id}` | write | — | http_status |
| `settings` | `alert_get` | `GET /v3/alerts/{alert_id}` | read | — | http_status |
| `settings` | `alert_list` | `GET /v3/alerts` | read | — | http_status |
| `settings` | `alert_update` | `PATCH /v3/alerts/{alert_id}` | write | — | http_status |
| `settings` | `mail_setting_address_allowlist_get` | `GET /v3/mail_settings/address_whitelist` | read | — | http_status |
| `settings` | `mail_setting_address_allowlist_update` | `PATCH /v3/mail_settings/address_whitelist` | write | — | http_status |
| `settings` | `mail_setting_bounce_purge_get` | `GET /v3/mail_settings/bounce_purge` | read | — | http_status |
| `settings` | `mail_setting_bounce_purge_update` | `PATCH /v3/mail_settings/bounce_purge` | write | — | http_status |
| `settings` | `mail_setting_footer_get` | `GET /v3/mail_settings/footer` | read | — | http_status |
| `settings` | `mail_setting_footer_update` | `PATCH /v3/mail_settings/footer` | write | — | http_status |
| `settings` | `mail_setting_forward_bounce_get` | `GET /v3/mail_settings/forward_bounce` | read | — | http_status |
| `settings` | `mail_setting_forward_bounce_update` | `PATCH /v3/mail_settings/forward_bounce` | write | — | http_status |
| `settings` | `mail_setting_forward_spam_get` | `GET /v3/mail_settings/forward_spam` | read | — | http_status |
| `settings` | `mail_setting_forward_spam_update` | `PATCH /v3/mail_settings/forward_spam` | write | — | http_status |
| `settings` | `mail_setting_list` | `GET /v3/mail_settings` | read | offset_limit | http_status |
| `settings` | `mail_setting_template_get` | `GET /v3/mail_settings/template` | read | — | http_status |
| `settings` | `mail_setting_template_update` | `PATCH /v3/mail_settings/template` | write | — | http_status |
| `settings` | `tracking_setting_click_get` | `GET /v3/tracking_settings/click` | read | — | http_status |
| `settings` | `tracking_setting_click_update` | `PATCH /v3/tracking_settings/click` | write | — | http_status |
| `settings` | `tracking_setting_google_analytics_get` | `GET /v3/tracking_settings/google_analytics` | read | — | http_status |
| `settings` | `tracking_setting_google_analytics_update` | `PATCH /v3/tracking_settings/google_analytics` | write | — | http_status |
| `settings` | `tracking_setting_list` | `GET /v3/tracking_settings` | read | — | http_status |
| `settings` | `tracking_setting_open_get` | `GET /v3/tracking_settings/open` | read | — | http_status |
| `settings` | `tracking_setting_open_update` | `PATCH /v3/tracking_settings/open` | write | — | http_status |
| `settings` | `tracking_setting_subscription_get` | `GET /v3/tracking_settings/subscription` | read | — | http_status |
| `settings` | `tracking_setting_subscription_update` | `PATCH /v3/tracking_settings/subscription` | write | — | http_status |
| `singlesends` | `automation_link_stat_list` | `GET /v3/marketing/stats/automations/{id}/links` | read | next_url | http_status |
| `singlesends` | `automation_stat_get` | `GET /v3/marketing/stats/automations/{id}` | read | next_url | http_status |
| `singlesends` | `automation_stat_list` | `GET /v3/marketing/stats/automations` | read | next_url | http_status |
| `singlesends` | `marketing_test_send` | `POST /v3/marketing/test/send_email` | write | — | http_status |
| `singlesends` | `singlesend_bulk_delete` | `DELETE /v3/marketing/singlesends` | write | — | http_status |
| `singlesends` | `singlesend_category_list` | `GET /v3/marketing/singlesends/categories` | read | — | http_status |
| `singlesends` | `singlesend_create` | `POST /v3/marketing/singlesends` | write | — | http_status |
| `singlesends` | `singlesend_delete` | `DELETE /v3/marketing/singlesends/{id}` | write | — | http_status |
| `singlesends` | `singlesend_duplicate` | `POST /v3/marketing/singlesends/{id}` | write | — | http_status |
| `singlesends` | `singlesend_get` | `GET /v3/marketing/singlesends/{id}` | read | — | http_status |
| `singlesends` | `singlesend_link_stat_list` | `GET /v3/marketing/stats/singlesends/{id}/links` | read | next_url | http_status |
| `singlesends` | `singlesend_list` | `GET /v3/marketing/singlesends` | read | next_url | http_status |
| `singlesends` | `singlesend_schedule` | `PUT /v3/marketing/singlesends/{id}/schedule` | write | — | http_status |
| `singlesends` | `singlesend_search` | `POST /v3/marketing/singlesends/search` | read | next_url | http_status |
| `singlesends` | `singlesend_stat_get` | `GET /v3/marketing/stats/singlesends/{id}` | read | next_url | http_status |
| `singlesends` | `singlesend_stat_list` | `GET /v3/marketing/stats/singlesends` | read | next_url | http_status |
| `singlesends` | `singlesend_unschedule` | `DELETE /v3/marketing/singlesends/{id}/schedule` | write | — | http_status |
| `singlesends` | `singlesend_update` | `PATCH /v3/marketing/singlesends/{id}` | write | — | http_status |
| `stats` | `browser_stat_list` | `GET /v3/browsers/stats` | read | — | http_status |
| `stats` | `category_list` | `GET /v3/categories` | read | offset_limit | http_status |
| `stats` | `category_stat_list` | `GET /v3/categories/stats` | read | — | http_status |
| `stats` | `category_stat_sum_list` | `GET /v3/categories/stats/sums` | read | offset_limit | http_status |
| `stats` | `client_stat_get` | `GET /v3/clients/{client_type}/stats` | read | — | http_status |
| `stats` | `client_stat_list` | `GET /v3/clients/stats` | read | — | http_status |
| `stats` | `device_stat_list` | `GET /v3/devices/stats` | read | — | http_status |
| `stats` | `engagement_score_list` | `GET /v3/engagementquality/scores` | read | — | http_status |
| `stats` | `geo_stat_list` | `GET /v3/geo/stats` | read | — | http_status |
| `stats` | `global_stat_list` | `GET /v3/stats` | read | — | http_status |
| `stats` | `mailbox_provider_stat_list` | `GET /v3/mailbox_providers/stats` | read | — | http_status |
| `suppressions` | `block_bulk_delete` | `DELETE /v3/suppression/blocks` | write | — | http_status |
| `suppressions` | `block_delete` | `DELETE /v3/suppression/blocks/{email}` | write | — | http_status |
| `suppressions` | `block_get` | `GET /v3/suppression/blocks/{email}` | read | — | http_status |
| `suppressions` | `block_list` | `GET /v3/suppression/blocks` | read | offset_limit | http_status |
| `suppressions` | `bounce_bulk_delete` | `DELETE /v3/suppression/bounces` | write | — | http_status |
| `suppressions` | `bounce_classification_get` | `GET /v3/suppression/bounces/classifications/{classification}` | read | — | http_status |
| `suppressions` | `bounce_classification_list` | `GET /v3/suppression/bounces/classifications` | read | — | http_status |
| `suppressions` | `bounce_delete` | `DELETE /v3/suppression/bounces/{email}` | write | — | http_status |
| `suppressions` | `bounce_get` | `GET /v3/suppression/bounces/{email}` | read | — | http_status |
| `suppressions` | `bounce_list` | `GET /v3/suppression/bounces` | read | offset_limit | http_status |
| `suppressions` | `global_unsubscribe_create` | `POST /v3/asm/suppressions/global` | write | — | http_status |
| `suppressions` | `global_unsubscribe_delete` | `DELETE /v3/asm/suppressions/global/{email}` | write | — | http_status |
| `suppressions` | `global_unsubscribe_get` | `GET /v3/asm/suppressions/global/{email}` | read | — | http_status |
| `suppressions` | `global_unsubscribe_list` | `GET /v3/suppression/unsubscribes` | read | offset_limit | http_status |
| `suppressions` | `invalid_email_bulk_delete` | `DELETE /v3/suppression/invalid_emails` | write | — | http_status |
| `suppressions` | `invalid_email_delete` | `DELETE /v3/suppression/invalid_emails/{email}` | write | — | http_status |
| `suppressions` | `invalid_email_get` | `GET /v3/suppression/invalid_emails/{email}` | read | — | http_status |
| `suppressions` | `invalid_email_list` | `GET /v3/suppression/invalid_emails` | read | offset_limit | http_status |
| `suppressions` | `recipient_erase` | `POST /v3/recipients/erasejob` | write | — | http_status |
| `suppressions` | `spam_report_bulk_delete` | `DELETE /v3/suppression/spam_reports` | write | — | http_status |
| `suppressions` | `spam_report_delete` | `DELETE /v3/suppression/spam_reports/{email}` | write | — | http_status |
| `suppressions` | `spam_report_get` | `GET /v3/suppression/spam_reports/{email}` | read | — | http_status |
| `suppressions` | `spam_report_list` | `GET /v3/suppression/spam_reports` | read | offset_limit | http_status |
| `suppressions` | `unsubscribe_get` | `GET /v3/asm/suppressions/{email}` | read | — | http_status |
| `suppressions` | `unsubscribe_group_address_add` | `POST /v3/asm/groups/{group_id}/suppressions` | write | — | http_status |
| `suppressions` | `unsubscribe_group_address_delete` | `DELETE /v3/asm/groups/{group_id}/suppressions/{email}` | write | — | http_status |
| `suppressions` | `unsubscribe_group_address_list` | `GET /v3/asm/groups/{group_id}/suppressions` | read | — | http_status |
| `suppressions` | `unsubscribe_group_address_search` | `POST /v3/asm/groups/{group_id}/suppressions/search` | read | — | http_status |
| `suppressions` | `unsubscribe_group_create` | `POST /v3/asm/groups` | write | — | http_status |
| `suppressions` | `unsubscribe_group_delete` | `DELETE /v3/asm/groups/{group_id}` | write | — | http_status |
| `suppressions` | `unsubscribe_group_get` | `GET /v3/asm/groups/{group_id}` | read | — | http_status |
| `suppressions` | `unsubscribe_group_list` | `GET /v3/asm/groups` | read | — | http_status |
| `suppressions` | `unsubscribe_group_update` | `PATCH /v3/asm/groups/{group_id}` | write | — | http_status |
| `suppressions` | `unsubscribe_list` | `GET /v3/asm/suppressions` | read | — | http_status |
| `templates` | `template_create` | `POST /v3/templates` | write | — | http_status |
| `templates` | `template_delete` | `DELETE /v3/templates/{template_id}` | write | — | http_status |
| `templates` | `template_duplicate` | `POST /v3/templates/{template_id}` | write | — | http_status |
| `templates` | `template_get` | `GET /v3/templates/{template_id}` | read | — | http_status |
| `templates` | `template_list` | `GET /v3/templates` | read | next_url | http_status |
| `templates` | `template_update` | `PATCH /v3/templates/{template_id}` | write | — | http_status |
| `templates` | `template_version_activate` | `POST /v3/templates/{template_id}/versions/{version_id}/activate` | write | — | http_status |
| `templates` | `template_version_create` | `POST /v3/templates/{template_id}/versions` | write | — | http_status |
| `templates` | `template_version_delete` | `DELETE /v3/templates/{template_id}/versions/{version_id}` | write | — | http_status |
| `templates` | `template_version_get` | `GET /v3/templates/{template_id}/versions/{version_id}` | read | — | http_status |
| `templates` | `template_version_update` | `PATCH /v3/templates/{template_id}/versions/{version_id}` | write | — | http_status |

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `DELETE /v3/whitelabel/domains/subuser` | réglage des sous-utilisateurs du compte (autre compte SendGrid) : hors du périmètre | réglages |
| `DELETE /v3/whitelabel/domains/{domain_id}/subuser` | réglage des sous-utilisateurs du compte (autre compte SendGrid) : hors du périmètre | réglages |
| `DELETE /v3/whitelabel/domains/{id}/ips/{ip}` | adresses IP d'envoi : infrastructure du compte, hors du périmètre | réglages |
| `DELETE /v3/whitelabel/links/subuser` | réglage des sous-utilisateurs du compte (autre compte SendGrid) : hors du périmètre | réglages |
| `GET /v3/engagementquality/subusers/scores` | réglage des sous-utilisateurs du compte (autre compte SendGrid) : hors du périmètre | réglages |
| `GET /v3/marketing/contacts/exports` | export par des adresses de téléchargement signées | réglages |
| `GET /v3/marketing/contacts/exports/{id}` | export par des adresses de téléchargement signées | réglages |
| `GET /v3/marketing/stats/automations/export` | export en texte CSV sans taille bornée : les statistiques se lisent par les autres opérations | réglages |
| `GET /v3/marketing/stats/singlesends/export` | export en texte CSV sans taille bornée : les statistiques se lisent par les autres opérations | réglages |
| `GET /v3/messages/download/{download_uuid}` | export par une adresse de téléchargement signée | réglages |
| `GET /v3/verified_senders/verify/{token}` | jeton de vérification reçu par courriel, en entrée | réglages |
| `GET /v3/whitelabel/domains/subuser` | réglage des sous-utilisateurs du compte (autre compte SendGrid) : hors du périmètre | réglages |
| `GET /v3/whitelabel/domains/subuser/all` | réglage des sous-utilisateurs du compte (autre compte SendGrid) : hors du périmètre | réglages |
| `GET /v3/whitelabel/links/subuser` | réglage des sous-utilisateurs du compte (autre compte SendGrid) : hors du périmètre | réglages |
| `POST /v3/marketing/contacts/exports` | export par des adresses de téléchargement signées | réglages |
| `POST /v3/messages/download` | export par une adresse de téléchargement signée | réglages |
| `POST /v3/whitelabel/dns/email` | envoie par courriel les enregistrements DNS à une adresse choisie : partage hors de Lyxal | réglages |
| `POST /v3/whitelabel/domains/{domain_id}/subuser` | réglage des sous-utilisateurs du compte (autre compte SendGrid) : hors du périmètre | réglages |
| `POST /v3/whitelabel/domains/{domain_id}/subuser:add` | réglage des sous-utilisateurs du compte (autre compte SendGrid) : hors du périmètre | réglages |
| `POST /v3/whitelabel/domains/{id}/ips` | adresses IP d'envoi : infrastructure du compte, hors du périmètre | réglages |
| `POST /v3/whitelabel/links/{link_id}/subuser` | réglage des sous-utilisateurs du compte (autre compte SendGrid) : hors du périmètre | réglages |
| `PUT /v3/marketing/contacts/imports` | dépôt d'un fichier par une adresse et des en-têtes signés | réglages |
| `PUT /v3/user/email` | identifiants de connexion au compte SendGrid (mot de passe en entrée ou identifiant de connexion) | réglages |
| `PUT /v3/user/password` | identifiants de connexion au compte SendGrid (mot de passe en entrée ou identifiant de connexion) | réglages |
| `PUT /v3/user/username` | identifiants de connexion au compte SendGrid (mot de passe en entrée ou identifiant de connexion) | réglages |
| `PUT /v3/validations/email/jobs` | rend une adresse et des en-têtes de dépôt signés, tout l'objet de l'opération | réglages |

## Écarts depuis la génération précédente

Version `0.1.1` (spécification `1.0.0`) : ajouts ou modifications compatibles.
* Modifiées : `category_list`, `category_stat_sum_list`, `domain_list`, `email_send`, `mail_setting_list`, `segment_delete`

## Points à relire

- [x] `auth` : moyens bearer : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai scope_list ; « qui suis-je » absent
- [x] `cases` : segment_list : entrées du cas fixées par les réglages (ids, no_parent_list_id) ; singlesend_search : entrées du cas fixées par les réglages (categories, name, page_size, status) ; textes d'exemple remplacés par des textes fictifs ([cases.replace]) : 3
- [x] `core` : règle manquante du Core (signalée au CTO, non ajoutée) : uuid en texte (la règle uuid du Core n'accepte qu'un UUID natif) : remplacé par regex
- [x] `effects` : POST /v3/asm/groups/{group_id}/suppressions/search : effet read imposé par les réglages ; POST /v3/logs : effet read imposé par les réglages ; POST /v3/marketing/contacts/batch : effet read imposé par les réglages ; POST /v3/marketing/contacts/search : effet read imposé par les réglages ; POST /v3/marketing/contacts/search/emails : effet read imposé par les réglages ; POST /v3/marketing/contacts/search/identifiers/{identifier_type} : effet read imposé par les réglages ; POST /v3/marketing/singlesends/search : effet read imposé par les réglages
- [x] `i18n` : clés lyxal_i18n connect.sendgrid.name, connect.sendgrid.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : automation_link_stat_list.group_by : liste sans explode lue comme un texte à virgules ; automation_link_stat_list.step_ids : liste sans explode lue comme un texte à virgules ; automation_stat_get.group_by : liste sans explode lue comme un texte à virgules ; automation_stat_get.step_ids : liste sans explode lue comme un texte à virgules ; automation_stat_list.automation_ids : liste sans explode lue comme un texte à virgules ; contact_upsert.contacts[].custom_fields : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; email_send.attachments[].content : contenu de fichier en Base64, 4000000 caractères au plus (réglages [inputs] base64_content) ; email_send.content[].value : longueur admise 1000000 (réglages [inputs.text_lengths]) ; en-tête Accept non repris (réglages [inputs] headers_omitted) ; en-tête Content-Encoding non repris (réglages [inputs] headers_omitted) ; en-tête on-behalf-of non repris (réglages [inputs] headers_omitted) ; mail_setting_footer_update.html_content : longueur admise 1000000 (réglages [inputs.text_lengths]) ; mail_setting_footer_update.plain_content : longueur admise 1000000 (réglages [inputs.text_lengths]) ; mail_setting_template_update.html_content : longueur admise 1000000 (réglages [inputs.text_lengths]) ; segment_create.query_dsl : longueur admise 65536 (réglages [inputs.text_lengths]) ; segment_update.query_dsl : longueur admise 65536 (réglages [inputs.text_lengths]) ; singlesend_bulk_delete.ids : liste sans explode lue comme un texte à virgules ; singlesend_create.email_config.html_content : longueur admise 1000000 (réglages [inputs.text_lengths]) ; singlesend_create.email_config.plain_content : longueur admise 1000000 (réglages [inputs.text_lengths]) ; singlesend_link_stat_list.group_by : liste sans explode lue comme un texte à virgules ; singlesend_stat_get.group_by : liste sans explode lue comme un texte à virgules ; singlesend_stat_list.singlesend_ids : liste sans explode lue comme un texte à virgules ; singlesend_update.email_config.html_content : longueur admise 1000000 (réglages [inputs.text_lengths]) ; singlesend_update.email_config.plain_content : longueur admise 1000000 (réglages [inputs.text_lengths]) ; template_version_create.test_data : longueur admise 65536 (réglages [inputs.text_lengths]) ; template_version_update.test_data : longueur admise 65536 (réglages [inputs.text_lengths]) ; texte vide accepté dans les champs facultatifs des corps d'écriture (réglages [inputs] empty_strings) ; tracking_setting_subscription_update.html_content : longueur admise 1000000 (réglages [inputs.text_lengths]) ; tracking_setting_subscription_update.plain_content : longueur admise 1000000 (réglages [inputs.text_lengths])
- [x] `license` : licence de la spécification : MIT (texte recopié : specs/sendgrid/LICENSE)
- [x] `output` : 2 succès dont la description ne dit pas le contenu, rendus tels quels sauf une page HTML (output.format any) : email_send, segment_delete ; contact_sample_list : réponse entière (_metadata, contact_count à côté de result) ; contact_search : réponse entière (_metadata, contact_count à côté de result) ; mail_setting_address_allowlist_get : réponse entière (enabled à côté de list) ; segment_list : réponse entière (_metadata, contacts_count, created_at, id, name, next_sample_update… à côté de parent_list_ids)
- [x] `pagination` : 4 listes sans maximum connu de taille de page, terminées sur une page vide : category_list, category_stat_sum_list, domain_list, mail_setting_list ; bounce_classification_list : liste sans pagination reconnue (none) ; contact_batch_get : liste sans pagination reconnue (none) ; email_validation_job_list : liste sans pagination reconnue (none) ; engagement_score_list : liste sans pagination reconnue (none) ; log_search : liste sans pagination reconnue (none) ; message_list : liste sans pagination reconnue (none) ; scope_list : liste sans pagination reconnue (none) ; sender_list : liste sans pagination reconnue (none) ; singlesend_category_list : liste sans pagination reconnue (none) ; tracking_setting_list : liste sans pagination reconnue (none) ; verified_sender_list : liste sans pagination reconnue (none)
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 5, "wait": {"header": "x-ratelimit-reset", "unit": "unix_seconds"}} (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs secrets retirés des réponses (output.redact) : errors_url (1)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : alert_delete, block_bulk_delete, block_delete, bounce_bulk_delete, bounce_delete, branded_link_delete, contact_delete, contact_identifier_delete, custom_field_delete, design_delete, domain_delete, global_unsubscribe_delete, invalid_email_bulk_delete, invalid_email_delete, list_contact_remove, list_delete, recipient_erase, scheduled_send_delete, segment_delete, sender_delete, singlesend_bulk_delete, singlesend_delete, singlesend_schedule, singlesend_unschedule, spam_report_bulk_delete, spam_report_delete, template_delete, template_version_delete, unsubscribe_group_address_delete, unsubscribe_group_delete, verified_sender_delete
