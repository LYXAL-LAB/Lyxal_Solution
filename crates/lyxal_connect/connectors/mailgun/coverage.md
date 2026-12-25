# Couverture du connecteur `mailgun`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Mailgun API, version `3.0.0` (OpenAPI 3.1.0)
* Empreinte de la spécification : `sha256:96bab585919a85fca71ec913476198c46873ee6c810115881ae227de77b94fbd`
* Source : https://documentation.mailgun.com/docs/mailgun/api-reference/send/mailgun (description OpenAPI 3.1 « Mailgun API », téléchargée le 2026-12-25)
* Licence de la spécification : aucune licence déclarée par la description : non recopiée dans le dépôt, lue pour les noms, chemins et schémas
* Version du connecteur : `0.1.0`
* Opérations : 118 générées, 149 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `analytics` | `metric_query` | `POST /v1/analytics/metrics` | read | — | http_status |
| `analytics` | `tag_delete` | `DELETE /v1/analytics/tags` | write | — | http_status |
| `analytics` | `tag_limit_get` | `GET /v1/analytics/tags/limits` | read | — | http_status |
| `analytics` | `tag_search` | `POST /v1/analytics/tags` | read | — | http_status |
| `analytics` | `tag_update` | `PUT /v1/analytics/tags` | write | — | http_status |
| `analytics` | `usage_metric_query` | `POST /v1/analytics/usage/metrics` | read | — | http_status |
| `dkim` | `dkim_authority_update` | `PUT /v3/domains/{name}/dkim_authority` | write | — | http_status |
| `dkim` | `dkim_key_activate` | `PUT /v4/domains/{authority_name}/keys/{selector}/activate` | write | — | http_status |
| `dkim` | `dkim_key_create` | `POST /v1/dkim/keys` | write | — | http_status |
| `dkim` | `dkim_key_deactivate` | `PUT /v4/domains/{authority_name}/keys/{selector}/deactivate` | write | — | http_status |
| `dkim` | `dkim_key_delete` | `DELETE /v1/dkim/keys` | write | — | http_status |
| `dkim` | `dkim_key_list` | `GET /v4/domains/{authority_name}/keys` | read | — | http_status |
| `dkim` | `dkim_key_rotate` | `POST /v1/dkim_management/domains/{name}/rotate` | write | — | http_status |
| `dkim` | `dkim_rotation_update` | `PUT /v1/dkim_management/domains/{name}/rotation` | write | — | http_status |
| `dkim` | `dkim_selector_update` | `PUT /v3/domains/{name}/dkim_selector` | write | — | http_status |
| `domains` | `domain_click_tracking_update` | `PUT /v3/domains/{name}/tracking/click` | write | — | http_status |
| `domains` | `domain_create` | `POST /v4/domains` | write | — | http_status |
| `domains` | `domain_delete` | `DELETE /v3/domains/{name}` | write | — | http_status |
| `domains` | `domain_get` | `GET /v4/domains/{name}` | read | — | http_status |
| `domains` | `domain_ip_remove` | `DELETE /v3/domains/{name}/ips/{ip}` | write | — | http_status |
| `domains` | `domain_list` | `GET /v4/domains` | read | offset_limit | http_status |
| `domains` | `domain_open_tracking_update` | `PUT /v3/domains/{name}/tracking/open` | write | — | http_status |
| `domains` | `domain_tracking_get` | `GET /v3/domains/{name}/tracking` | read | — | http_status |
| `domains` | `domain_unsubscribe_tracking_update` | `PUT /v3/domains/{name}/tracking/unsubscribe` | write | — | http_status |
| `domains` | `domain_update` | `PUT /v4/domains/{name}` | write | — | http_status |
| `domains` | `domain_verify` | `PUT /v4/domains/{name}/verify` | write | — | http_status |
| `domains` | `ip_domain_assign_all` | `POST /v3/ips/{ip}/domains` | write | — | http_status |
| `domains` | `ip_domain_list` | `GET /v3/ips/{ip}/domains` | read | offset_limit | http_status |
| `domains` | `ip_domain_remove_all` | `DELETE /v3/ips/{ip}/domains` | write | — | http_status |
| `domains` | `ip_get` | `GET /v3/ips/{ip}` | read | — | http_status |
| `domains` | `ip_list` | `GET /v3/ips` | read | — | http_status |
| `domains` | `sandbox_recipient_create` | `POST /v5/sandbox/auth_recipients` | write | — | http_status |
| `domains` | `sandbox_recipient_delete` | `DELETE /v5/sandbox/auth_recipients/{email}` | write | — | http_status |
| `domains` | `sandbox_recipient_list` | `GET /v5/sandbox/auth_recipients` | read | — | http_status |
| `domains` | `tracking_certificate_create` | `POST /v2/x509/{domain}` | write | — | http_status |
| `domains` | `tracking_certificate_get` | `GET /v2/x509/{domain}/status` | read | — | http_status |
| `domains` | `tracking_certificate_renew` | `PUT /v2/x509/{domain}` | write | — | http_status |
| `events` | `bounce_classification_metric_query` | `POST /v2/bounce-classification/metrics` | read | — | http_status |
| `events` | `event_list` | `GET /v3/{domain_name}/events` | read | next_url | http_status |
| `events` | `log_search` | `POST /v1/analytics/logs` | read | — | http_status |
| `limits` | `account_sending_enable` | `PUT /v5/accounts/limit/custom/enable` | write | — | http_status |
| `limits` | `account_threshold_create` | `POST /v2/thresholds/limits-primary` | write | — | http_status |
| `limits` | `account_threshold_delete` | `DELETE /v2/thresholds/limits-primary` | write | — | http_status |
| `limits` | `account_threshold_get` | `GET /v2/thresholds/limits-primary` | read | — | http_status |
| `limits` | `account_threshold_update` | `PUT /v2/thresholds/limits-primary` | write | — | http_status |
| `limits` | `monthly_limit_delete` | `DELETE /v5/accounts/limit/custom/monthly` | write | — | http_status |
| `limits` | `monthly_limit_get` | `GET /v5/accounts/limit/custom/monthly` | read | — | http_status |
| `limits` | `monthly_limit_update` | `PUT /v5/accounts/limit/custom/monthly` | write | — | http_status |
| `limits` | `send_alert_create` | `POST /v1/thresholds/alerts/send` | write | — | http_status |
| `limits` | `send_alert_delete` | `DELETE /v1/thresholds/alerts/send/{name}` | write | — | http_status |
| `limits` | `send_alert_get` | `GET /v1/thresholds/alerts/send/{name}` | read | — | http_status |
| `limits` | `send_alert_list` | `GET /v1/thresholds/alerts/send` | read | — | http_status |
| `limits` | `send_alert_update` | `PUT /v1/thresholds/alerts/send/{name}` | write | — | http_status |
| `limits` | `threshold_hit_list` | `GET /v1/thresholds/hits` | read | — | http_status |
| `limits` | `threshold_limit_create` | `POST /v1/thresholds/limits` | write | — | http_status |
| `limits` | `threshold_limit_delete` | `DELETE /v1/thresholds/limits/{name}` | write | — | http_status |
| `limits` | `threshold_limit_get` | `GET /v1/thresholds/limits/{name}` | read | — | http_status |
| `limits` | `threshold_limit_list` | `GET /v1/thresholds/limits` | read | — | http_status |
| `limits` | `threshold_limit_update` | `PUT /v1/thresholds/limits/{name}` | write | — | http_status |
| `mailing_lists` | `mailing_list_create` | `POST /v3/lists` | write | — | http_status |
| `mailing_lists` | `mailing_list_delete` | `DELETE /v3/lists/{list_address}` | write | — | http_status |
| `mailing_lists` | `mailing_list_get` | `GET /v3/lists/{list_address}` | read | — | http_status |
| `mailing_lists` | `mailing_list_list` | `GET /v3/lists/pages` | read | next_url | http_status |
| `mailing_lists` | `mailing_list_member_create` | `POST /v3/lists/{list_address}/members` | write | — | http_status |
| `mailing_lists` | `mailing_list_member_delete` | `DELETE /v3/lists/{list_address}/members/{member_address}` | write | — | http_status |
| `mailing_lists` | `mailing_list_member_get` | `GET /v3/lists/{list_address}/members/{member_address}` | read | — | http_status |
| `mailing_lists` | `mailing_list_member_list` | `GET /v3/lists/{list_address}/members/pages` | read | next_url | http_status |
| `mailing_lists` | `mailing_list_member_update` | `PUT /v3/lists/{list_address}/members/{member_address}` | write | — | http_status |
| `mailing_lists` | `mailing_list_update` | `PUT /v3/lists/{list_address}` | write | — | http_status |
| `messages` | `message_send` | `POST /v3/{domain_name}/messages` | write | — | http_status |
| `messages` | `scheduled_message_delete_all` | `DELETE /v3/{domain_name}/envelopes` | write | — | http_status |
| `messages` | `sending_queue_get` | `GET /v3/domains/{name}/sending_queues` | read | — | http_status |
| `suppressions` | `allowlist_entry_create` | `POST /v3/{domain_name}/whitelists` | write | — | http_status |
| `suppressions` | `allowlist_entry_delete` | `DELETE /v3/{domain_name}/whitelists/{value}` | write | — | http_status |
| `suppressions` | `allowlist_entry_delete_all` | `DELETE /v3/{domain_name}/whitelists` | write | — | http_status |
| `suppressions` | `allowlist_entry_get` | `GET /v3/{domain_name}/whitelists/{value}` | read | — | http_status |
| `suppressions` | `allowlist_entry_list` | `GET /v3/{domain_name}/whitelists` | read | next_url | http_status |
| `suppressions` | `bounce_create` | `POST /v3/{domain_name}/bounces` | write | — | http_status |
| `suppressions` | `bounce_delete` | `DELETE /v3/{domain_name}/bounces/{address}` | write | — | http_status |
| `suppressions` | `bounce_delete_all` | `DELETE /v3/{domain_name}/bounces` | write | — | http_status |
| `suppressions` | `bounce_get` | `GET /v3/{domain_name}/bounces/{address}` | read | — | http_status |
| `suppressions` | `bounce_list` | `GET /v3/{domain_name}/bounces` | read | next_url | http_status |
| `suppressions` | `complaint_create` | `POST /v3/{domain_name}/complaints` | write | — | http_status |
| `suppressions` | `complaint_delete` | `DELETE /v3/{domain_name}/complaints/{address}` | write | — | http_status |
| `suppressions` | `complaint_delete_all` | `DELETE /v3/{domain_name}/complaints` | write | — | http_status |
| `suppressions` | `complaint_get` | `GET /v3/{domain_name}/complaints/{address}` | read | — | http_status |
| `suppressions` | `complaint_list` | `GET /v3/{domain_name}/complaints` | read | next_url | http_status |
| `suppressions` | `unsubscribe_create` | `POST /v3/{domain_name}/unsubscribes` | write | — | http_status |
| `suppressions` | `unsubscribe_delete` | `DELETE /v3/{domain_name}/unsubscribes/{address}` | write | — | http_status |
| `suppressions` | `unsubscribe_delete_all` | `DELETE /v3/{domain_name}/unsubscribes` | write | — | http_status |
| `suppressions` | `unsubscribe_get` | `GET /v3/{domain_name}/unsubscribes/{address}` | read | — | http_status |
| `suppressions` | `unsubscribe_list` | `GET /v3/{domain_name}/unsubscribes` | read | next_url | http_status |
| `templates` | `account_template_create` | `POST /v4/templates` | write | — | http_status |
| `templates` | `account_template_delete` | `DELETE /v4/templates/{template_name}` | write | — | http_status |
| `templates` | `account_template_delete_all` | `DELETE /v4/templates` | write | — | http_status |
| `templates` | `account_template_get` | `GET /v4/templates/{template_name}` | read | — | http_status |
| `templates` | `account_template_list` | `GET /v4/templates` | read | next_url | http_status |
| `templates` | `account_template_rename` | `PUT /v4/templates/{template_name}/rename/{new_template_name}` | write | — | http_status |
| `templates` | `account_template_update` | `PUT /v4/templates/{template_name}` | write | — | http_status |
| `templates` | `account_template_version_copy` | `PUT /v4/templates/{template_name}/versions/{version_name}/copy/{new_version_name}` | write | — | http_status |
| `templates` | `account_template_version_create` | `POST /v4/templates/{template_name}/versions` | write | — | http_status |
| `templates` | `account_template_version_delete` | `DELETE /v4/templates/{template_name}/versions/{version_name}` | write | — | http_status |
| `templates` | `account_template_version_get` | `GET /v4/templates/{template_name}/versions/{version_name}` | read | — | http_status |
| `templates` | `account_template_version_list` | `GET /v4/templates/{template_name}/versions` | read | next_url | http_status |
| `templates` | `account_template_version_update` | `PUT /v4/templates/{template_name}/versions/{version_name}` | write | — | http_status |
| `templates` | `template_create` | `POST /v3/{domain_name}/templates` | write | — | http_status |
| `templates` | `template_delete` | `DELETE /v3/{domain_name}/templates/{template_name}` | write | — | http_status |
| `templates` | `template_delete_all` | `DELETE /v3/{domain_name}/templates` | write | — | http_status |
| `templates` | `template_get` | `GET /v3/{domain_name}/templates/{template_name}` | read | — | http_status |
| `templates` | `template_list` | `GET /v3/{domain_name}/templates` | read | next_url | http_status |
| `templates` | `template_rename` | `PUT /v3/{domain_name}/templates/{template_name}/rename/{new_template_name}` | write | — | http_status |
| `templates` | `template_update` | `PUT /v3/{domain_name}/templates/{template_name}` | write | — | http_status |
| `templates` | `template_version_copy` | `PUT /v3/{domain_name}/templates/{template_name}/versions/{version_name}/copy/{new_version_name}` | write | — | http_status |
| `templates` | `template_version_create` | `POST /v3/{domain_name}/templates/{template_name}/versions` | write | — | http_status |
| `templates` | `template_version_delete` | `DELETE /v3/{domain_name}/templates/{template_name}/versions/{version_name}` | write | — | http_status |
| `templates` | `template_version_get` | `GET /v3/{domain_name}/templates/{template_name}/versions/{version_name}` | read | — | http_status |
| `templates` | `template_version_list` | `GET /v3/{domain_name}/templates/{template_name}/versions` | read | next_url | http_status |
| `templates` | `template_version_update` | `PUT /v3/{domain_name}/templates/{template_name}/versions/{version_name}` | write | — | http_status |

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `DELETE /v1/alerts/settings/events/{id}` | réglage des alertes du compte : adresses de rappel, jeton Slack et clé de signature | réglages |
| `DELETE /v1/alerts/settings/slack` | réglage des alertes du compte : adresses de rappel, jeton Slack et clé de signature | réglages |
| `DELETE /v1/alerts/slack/oauth` | réglage des alertes du compte : adresses de rappel, jeton Slack et clé de signature | réglages |
| `DELETE /v1/dynamic_pools/domains/{name}/override` | exploitation des adresses IP dédiées (groupes, montée en charge, achat) : hors du périmètre | réglages |
| `DELETE /v1/keys/{key_id}` | clés d'API du compte | réglages |
| `DELETE /v1/webhooks` | webhooks : adresses de rappel, qui peuvent porter des identifiants, et clé de signature | réglages |
| `DELETE /v1/webhooks/{webhook_id}` | webhooks : adresses de rappel, qui peuvent porter des identifiants, et clé de signature | réglages |
| `DELETE /v2/ip_whitelist` | adresses IP admises pour l'API : réglage de sécurité du compte | réglages |
| `DELETE /v2/thresholds/limits/{metric}` | plafonds de sous-comptes : administration | réglages |
| `DELETE /v3/domains/{domain_name}/credentials` | identifiants SMTP d'un domaine (mots de passe) | réglages |
| `DELETE /v3/domains/{domain_name}/credentials/{spec}` | identifiants SMTP d'un domaine (mots de passe) | réglages |
| `DELETE /v3/domains/{domain_name}/webhooks/{webhook_name}` | webhooks : adresses de rappel, qui peuvent porter des identifiants, et clé de signature | réglages |
| `DELETE /v3/domains/{name}/dynamic_pools` | exploitation des adresses IP dédiées (groupes, montée en charge, achat) : hors du périmètre | réglages |
| `DELETE /v3/domains/{name}/pool/{ip}` | exploitation des adresses IP dédiées (groupes, montée en charge, achat) : hors du périmètre | réglages |
| `DELETE /v3/dynamic_pools/all` | exploitation des adresses IP dédiées (groupes, montée en charge, achat) : hors du périmètre | réglages |
| `DELETE /v3/forwards/{id}` | réacheminement des messages reçus : ses actions portent des adresses de rappel, qui peuvent contenir des identifiants, et se répètent dans le formulaire | réglages |
| `DELETE /v3/ip_pools/{pool_id}` | exploitation des adresses IP dédiées (groupes, montée en charge, achat) : hors du périmètre | réglages |
| `DELETE /v3/ip_pools/{pool_id}/delegate` | exploitation des adresses IP dédiées (groupes, montée en charge, achat) : hors du périmètre | réglages |
| `DELETE /v3/ip_pools/{pool_id}/ips/{ip}` | exploitation des adresses IP dédiées (groupes, montée en charge, achat) : hors du périmètre | réglages |
| `DELETE /v3/ip_warmups/{addr}` | exploitation des adresses IP dédiées (groupes, montée en charge, achat) : hors du périmètre | réglages |
| `DELETE /v3/routes/{id}` | réacheminement des messages reçus : ses actions portent des adresses de rappel, qui peuvent contenir des identifiants, et se répètent dans le formulaire | réglages |
| `DELETE /v3/{domain}/tag` | dépréciée par la spécification | automatique |
| `DELETE /v4/domains/{domain}/webhooks` | webhooks : adresses de rappel, qui peuvent porter des identifiants, et clé de signature | réglages |
| `DELETE /v5/accounts/subaccounts` | compte et sous-comptes : administration | réglages |
| `DELETE /v5/accounts/subaccounts/{subaccountId}/ip_pool` | dépréciée par la spécification | automatique |
| `DELETE /v5/accounts/subaccounts/{subaccount_id}/limit/custom/monthly` | compte et sous-comptes : administration | réglages |
| `GET /v1/alerts/events` | réglage des alertes du compte : adresses de rappel, jeton Slack et clé de signature | réglages |
| `GET /v1/alerts/settings` | réglage des alertes du compte : adresses de rappel, jeton Slack et clé de signature | réglages |
| `GET /v1/alerts/slack/channels` | réglage des alertes du compte : adresses de rappel, jeton Slack et clé de signature | réglages |
| `GET /v1/alerts/slack/channels/{id}` | réglage des alertes du compte : adresses de rappel, jeton Slack et clé de signature | réglages |
| `GET /v1/dkim/keys` | corps de requête sur GET | automatique |
| `GET /v1/dynamic_pools/domains` | exploitation des adresses IP dédiées (groupes, montée en charge, achat) : hors du périmètre | réglages |
| `GET /v1/dynamic_pools/domains/{name}/history` | exploitation des adresses IP dédiées (groupes, montée en charge, achat) : hors du périmètre | réglages |
| `GET /v1/dynamic_pools/domains/{name}/preview` | exploitation des adresses IP dédiées (groupes, montée en charge, achat) : hors du périmètre | réglages |
| `GET /v1/dynamic_pools/history` | exploitation des adresses IP dédiées (groupes, montée en charge, achat) : hors du périmètre | réglages |
| `GET /v1/keys` | clés d'API du compte | réglages |
| `GET /v1/webhooks` | webhooks : adresses de rappel, qui peuvent porter des identifiants, et clé de signature | réglages |
| `GET /v1/webhooks/{webhook_id}` | webhooks : adresses de rappel, qui peuvent porter des identifiants, et clé de signature | réglages |
| `GET /v2/ip_whitelist` | adresses IP admises pour l'API : réglage de sécurité du compte | réglages |
| `GET /v2/thresholds/limits` | plafonds de sous-comptes : administration | réglages |
| `GET /v2/thresholds/limits/{metric}` | plafonds de sous-comptes : administration | réglages |
| `GET /v3/domains/dynamic_pools/assignable` | exploitation des adresses IP dédiées (groupes, montée en charge, achat) : hors du périmètre | réglages |
| `GET /v3/domains/{domain_name}/credentials` | identifiants SMTP d'un domaine (mots de passe) | réglages |
| `GET /v3/domains/{domain_name}/messages/{storage_key}` | message conservé : son contenu entier, avec les adresses de téléchargement de ses pièces jointes | réglages |
| `GET /v3/domains/{domain_name}/webhooks/{webhook_name}` | webhooks : adresses de rappel, qui peuvent porter des identifiants, et clé de signature | réglages |
| `GET /v3/domains/{domain}/limits/tag` | dépréciée par la spécification | automatique |
| `GET /v3/domains/{domain}/tag/countries` | dépréciée par la spécification | automatique |
| `GET /v3/domains/{domain}/tag/devices` | dépréciée par la spécification | automatique |
| `GET /v3/domains/{domain}/tag/providers` | dépréciée par la spécification | automatique |
| `GET /v3/domains/{domain}/webhooks` | webhooks : adresses de rappel, qui peuvent porter des identifiants, et clé de signature | réglages |
| `GET /v3/dynamic_pools` | exploitation des adresses IP dédiées (groupes, montée en charge, achat) : hors du périmètre | réglages |
| `GET /v3/forwards` | réacheminement des messages reçus : ses actions portent des adresses de rappel, qui peuvent contenir des identifiants, et se répètent dans le formulaire | réglages |
| `GET /v3/forwards/{id}` | réacheminement des messages reçus : ses actions portent des adresses de rappel, qui peuvent contenir des identifiants, et se répètent dans le formulaire | réglages |
| `GET /v3/ip_pools` | exploitation des adresses IP dédiées (groupes, montée en charge, achat) : hors du périmètre | réglages |
| `GET /v3/ip_pools/{pool_id}` | exploitation des adresses IP dédiées (groupes, montée en charge, achat) : hors du périmètre | réglages |
| `GET /v3/ip_pools/{pool_id}/domains` | exploitation des adresses IP dédiées (groupes, montée en charge, achat) : hors du périmètre | réglages |
| `GET /v3/ip_warmups` | exploitation des adresses IP dédiées (groupes, montée en charge, achat) : hors du périmètre | réglages |
| `GET /v3/ip_warmups/{addr}` | exploitation des adresses IP dédiées (groupes, montée en charge, achat) : hors du périmètre | réglages |
| `GET /v3/ips/account/settings` | exploitation des adresses IP dédiées (groupes, montée en charge, achat) : hors du périmètre | réglages |
| `GET /v3/ips/details/all` | exploitation des adresses IP dédiées (groupes, montée en charge, achat) : hors du périmètre | réglages |
| `GET /v3/ips/domain/{name}` | exploitation des adresses IP dédiées (groupes, montée en charge, achat) : hors du périmètre | réglages |
| `GET /v3/ips/request/new` | exploitation des adresses IP dédiées (groupes, montée en charge, achat) : hors du périmètre | réglages |
| `GET /v3/lists` | même liste que GET /v3/lists/pages, sans fin de liste sûre (total du compte ou de la page : non dit) | réglages |
| `GET /v3/lists/{list_address}/members` | même liste que GET /v3/lists/{list_address}/members/pages, sans fin de liste sûre | réglages |
| `GET /v3/routes` | réacheminement des messages reçus : ses actions portent des adresses de rappel, qui peuvent contenir des identifiants, et se répètent dans le formulaire | réglages |
| `GET /v3/routes/match` | réacheminement des messages reçus : ses actions portent des adresses de rappel, qui peuvent contenir des identifiants, et se répètent dans le formulaire | réglages |
| `GET /v3/routes/{id}` | réacheminement des messages reçus : ses actions portent des adresses de rappel, qui peuvent contenir des identifiants, et se répètent dans le formulaire | réglages |
| `GET /v3/stats/filter` | dépréciée par la spécification | automatique |
| `GET /v3/stats/total` | dépréciée par la spécification | automatique |
| `GET /v3/stats/total/domains` | dépréciée par la spécification | automatique |
| `GET /v3/{domain}/aggregates/countries` | dépréciée par la spécification | automatique |
| `GET /v3/{domain}/aggregates/devices` | dépréciée par la spécification | automatique |
| `GET /v3/{domain}/aggregates/providers` | dépréciée par la spécification | automatique |
| `GET /v3/{domain}/stats/total` | dépréciée par la spécification | automatique |
| `GET /v3/{domain}/tag` | dépréciée par la spécification | automatique |
| `GET /v3/{domain}/tag/stats` | dépréciée par la spécification | automatique |
| `GET /v3/{domain}/tag/stats/aggregates` | dépréciée par la spécification | automatique |
| `GET /v3/{domain}/tags` | dépréciée par la spécification | automatique |
| `GET /v5/accounts/http_signing_key` | clé de signature des webhooks | réglages |
| `GET /v5/accounts/subaccounts` | compte et sous-comptes : administration | réglages |
| `GET /v5/accounts/subaccounts/ip_pools/all` | compte et sous-comptes : administration | réglages |
| `GET /v5/accounts/subaccounts/{subaccount_id}` | compte et sous-comptes : administration | réglages |
| `GET /v5/accounts/subaccounts/{subaccount_id}/limit/custom/monthly` | compte et sous-comptes : administration | réglages |
| `GET /v5/users` | utilisateurs du compte Mailgun : administration | réglages |
| `GET /v5/users/me` | utilisateurs du compte Mailgun : administration | réglages |
| `GET /v5/users/{user_id}` | utilisateurs du compte Mailgun : administration | réglages |
| `PATCH /v3/dynamic_pools/{pool_name}` | exploitation des adresses IP dédiées (groupes, montée en charge, achat) : hors du périmètre | réglages |
| `PATCH /v3/ip_pools/{pool_id}` | exploitation des adresses IP dédiées (groupes, montée en charge, achat) : hors du périmètre | réglages |
| `PATCH /v3/ips/account/settings` | exploitation des adresses IP dédiées (groupes, montée en charge, achat) : hors du périmètre | réglages |
| `PATCH /v3/ips/domain/{name}` | exploitation des adresses IP dédiées (groupes, montée en charge, achat) : hors du périmètre | réglages |
| `PATCH /v3/ips/subaccounts` | compte et sous-comptes : administration | réglages |
| `POST /v1/alerts/email/test` | réglage des alertes du compte : adresses de rappel, jeton Slack et clé de signature | réglages |
| `POST /v1/alerts/settings/events` | réglage des alertes du compte : adresses de rappel, jeton Slack et clé de signature | réglages |
| `POST /v1/alerts/slack/test` | réglage des alertes du compte : adresses de rappel, jeton Slack et clé de signature | réglages |
| `POST /v1/alerts/webhooks/test` | webhooks : adresses de rappel, qui peuvent porter des identifiants, et clé de signature | réglages |
| `POST /v1/keys` | clés d'API du compte | réglages |
| `POST /v1/keys/public` | clés d'API du compte | réglages |
| `POST /v1/webhooks` | webhooks : adresses de rappel, qui peuvent porter des identifiants, et clé de signature | réglages |
| `POST /v2/ip_whitelist` | adresses IP admises pour l'API : réglage de sécurité du compte | réglages |
| `POST /v2/thresholds/limits` | plafonds de sous-comptes : administration | réglages |
| `POST /v3/domains/all/dynamic_pools/enroll` | exploitation des adresses IP dédiées (groupes, montée en charge, achat) : hors du périmètre | réglages |
| `POST /v3/domains/{domain_name}/credentials` | identifiants SMTP d'un domaine (mots de passe) | réglages |
| `POST /v3/domains/{domain_name}/messages/{storage_key}` | message conservé : son contenu entier, avec les adresses de téléchargement de ses pièces jointes | réglages |
| `POST /v3/domains/{domain}/webhooks` | webhooks : adresses de rappel, qui peuvent porter des identifiants, et clé de signature | réglages |
| `POST /v3/domains/{name}/dynamic_pools` | exploitation des adresses IP dédiées (groupes, montée en charge, achat) : hors du périmètre | réglages |
| `POST /v3/dynamic_pools/all` | exploitation des adresses IP dédiées (groupes, montée en charge, achat) : hors du périmètre | réglages |
| `POST /v3/dynamic_pools/{pool_name}/{ip}` | exploitation des adresses IP dédiées (groupes, montée en charge, achat) : hors du périmètre | réglages |
| `POST /v3/forwards` | réacheminement des messages reçus : ses actions portent des adresses de rappel, qui peuvent contenir des identifiants, et se répètent dans le formulaire | réglages |
| `POST /v3/ip_pools` | exploitation des adresses IP dédiées (groupes, montée en charge, achat) : hors du périmètre | réglages |
| `POST /v3/ip_pools/{pool_id}/ips.json` | exploitation des adresses IP dédiées (groupes, montée en charge, achat) : hors du périmètre | réglages |
| `POST /v3/ip_warmups/{addr}` | exploitation des adresses IP dédiées (groupes, montée en charge, achat) : hors du périmètre | réglages |
| `POST /v3/ips/request/new` | exploitation des adresses IP dédiées (groupes, montée en charge, achat) : hors du périmètre | réglages |
| `POST /v3/ips/{addr}/ip_band` | exploitation des adresses IP dédiées (groupes, montée en charge, achat) : hors du périmètre | réglages |
| `POST /v3/lists/{list_address}/members.csv` | import par fichier CSV | réglages |
| `POST /v3/lists/{list_address}/members.json` | import groupé dont les membres passent dans l'adresse ; un membre à la fois par mailing_list_member_create | réglages |
| `POST /v3/routes` | réacheminement des messages reçus : ses actions portent des adresses de rappel, qui peuvent contenir des identifiants, et se répètent dans le formulaire | réglages |
| `POST /v3/{domain_name}/bounces/import` | import par fichier CSV | réglages |
| `POST /v3/{domain_name}/complaints/import` | import par fichier CSV | réglages |
| `POST /v3/{domain_name}/messages.mime` | message MIME tout fait en fichier (partie binaire exigée) | réglages |
| `POST /v3/{domain_name}/unsubscribes/import` | import par fichier CSV | réglages |
| `POST /v3/{domain_name}/whitelists/import` | import par fichier CSV | réglages |
| `POST /v4/domains/{domain}/webhooks` | webhooks : adresses de rappel, qui peuvent porter des identifiants, et clé de signature | réglages |
| `POST /v5/accounts/http_signing_key` | clé de signature des webhooks | réglages |
| `POST /v5/accounts/resend_activation_email` | compte et sous-comptes : administration | réglages |
| `POST /v5/accounts/subaccounts` | compte et sous-comptes : administration | réglages |
| `POST /v5/accounts/subaccounts/{subaccount_id}/disable` | compte et sous-comptes : administration | réglages |
| `POST /v5/accounts/subaccounts/{subaccount_id}/enable` | compte et sous-comptes : administration | réglages |
| `PUT /v1/alerts/settings/events/{id}` | réglage des alertes du compte : adresses de rappel, jeton Slack et clé de signature | réglages |
| `PUT /v1/alerts/settings/slack` | réglage des alertes du compte : adresses de rappel, jeton Slack et clé de signature | réglages |
| `PUT /v1/alerts/settings/webhooks/signing_key` | webhooks : adresses de rappel, qui peuvent porter des identifiants, et clé de signature | réglages |
| `PUT /v1/dynamic_pools/domains/{name}/override` | exploitation des adresses IP dédiées (groupes, montée en charge, achat) : hors du périmètre | réglages |
| `PUT /v1/webhooks/{webhook_id}` | webhooks : adresses de rappel, qui peuvent porter des identifiants, et clé de signature | réglages |
| `PUT /v2/ip_whitelist` | adresses IP admises pour l'API : réglage de sécurité du compte | réglages |
| `PUT /v2/thresholds/limits/{metric}` | plafonds de sous-comptes : administration | réglages |
| `PUT /v3/domains/{domain_name}/credentials/{spec}` | identifiants SMTP d'un domaine (mots de passe) | réglages |
| `PUT /v3/domains/{domain_name}/webhooks/{webhook_name}` | webhooks : adresses de rappel, qui peuvent porter des identifiants, et clé de signature | réglages |
| `PUT /v3/forwards/{id}` | réacheminement des messages reçus : ses actions portent des adresses de rappel, qui peuvent contenir des identifiants, et se répètent dans le formulaire | réglages |
| `PUT /v3/ip_pools/{pool_id}/delegate` | exploitation des adresses IP dédiées (groupes, montée en charge, achat) : hors du périmètre | réglages |
| `PUT /v3/ip_pools/{pool_id}/ips/{ip}` | exploitation des adresses IP dédiées (groupes, montée en charge, achat) : hors du périmètre | réglages |
| `PUT /v3/routes/{id}` | réacheminement des messages reçus : ses actions portent des adresses de rappel, qui peuvent contenir des identifiants, et se répètent dans le formulaire | réglages |
| `PUT /v3/{domain_name}/templates/{template_name}/copy` | copie de modèles entre comptes, à résultat par élément dans une réponse 200 | réglages |
| `PUT /v3/{domain}/tag` | dépréciée par la spécification | automatique |
| `PUT /v4/domains/{domain}/webhooks` | webhooks : adresses de rappel, qui peuvent porter des identifiants, et clé de signature | réglages |
| `PUT /v4/templates/{template_name}/copy` | copie de modèles entre comptes, à résultat par élément dans une réponse 200 | réglages |
| `PUT /v5/accounts` | compte et sous-comptes : administration | réglages |
| `PUT /v5/accounts/features` | compte et sous-comptes : administration | réglages |
| `PUT /v5/accounts/subaccounts/{subaccountId}/ip_pool` | dépréciée par la spécification | automatique |
| `PUT /v5/accounts/subaccounts/{subaccount_id}/features` | compte et sous-comptes : administration | réglages |
| `PUT /v5/accounts/subaccounts/{subaccount_id}/limit/custom/monthly` | compte et sous-comptes : administration | réglages |

## Écarts depuis la génération précédente

Première génération (version `0.1.0`, spécification `3.0.0`).

## Points à relire

- [x] `auth` : moyens basic : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai domain_list ; « qui suis-je » absent
- [x] `cases` : bounce_list : entrées du cas fixées par les réglages (domain_name, limit) ; domain_list : entrées du cas fixées par les réglages (limit) ; ip_domain_list : entrées du cas fixées par les réglages (ip, limit, skip) ; log_search : entrées du cas fixées par les réglages (duration, end) ; message_send : entrées du cas fixées par les réglages (domain_name, from, html, o_tag, subject, to) ; textes d'exemple remplacés par des textes fictifs ([cases.replace]) : 11
- [x] `effects` : POST /v1/analytics/logs : effet read imposé par les réglages ; POST /v1/analytics/metrics : effet read imposé par les réglages ; POST /v1/analytics/tags : effet read imposé par les réglages ; POST /v1/analytics/usage/metrics : effet read imposé par les réglages ; POST /v2/bounce-classification/metrics : effet read imposé par les réglages
- [x] `excluded` : exclusions automatiques à confirmer (ou opérations à écrire à la main) : DELETE /v3/{domain}/tag, DELETE /v5/accounts/subaccounts/{subaccountId}/ip_pool, GET /v1/dkim/keys, GET /v3/domains/{domain}/limits/tag, GET /v3/domains/{domain}/tag/countries, GET /v3/domains/{domain}/tag/devices, GET /v3/domains/{domain}/tag/providers, GET /v3/stats/filter, GET /v3/stats/total, GET /v3/stats/total/domains, GET /v3/{domain}/aggregates/countries, GET /v3/{domain}/aggregates/devices, GET /v3/{domain}/aggregates/providers, GET /v3/{domain}/stats/total, GET /v3/{domain}/tag, GET /v3/{domain}/tag/stats, GET /v3/{domain}/tag/stats/aggregates, GET /v3/{domain}/tags, PUT /v3/{domain}/tag, PUT /v5/accounts/subaccounts/{subaccountId}/ip_pool
- [x] `i18n` : clés lyxal_i18n connect.mailgun.name, connect.mailgun.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : POST /v1/dkim/keys : propriétés du corps non reprises (réglages [inputs.body_omitted]) : pem ; POST /v2/bounce-classification/metrics : propriétés du corps non reprises (réglages [inputs.body_omitted]) : end, start ; POST /v3/lists/{list_address}/members : vars donné en un seul texte (réglages [inputs] form_texts) ; POST /v3/{domain_name}/messages : bcc donné en un seul texte (réglages [inputs] form_texts) ; POST /v3/{domain_name}/messages : cc donné en un seul texte (réglages [inputs] form_texts) ; POST /v3/{domain_name}/messages : o:tag donné en un seul texte (réglages [inputs] form_texts) ; POST /v3/{domain_name}/messages : propriétés du corps non reprises (réglages [inputs.body_omitted]) : h:X-My-Header, o:archive-to, v:my-var ; POST /v3/{domain_name}/messages : to donné en un seul texte (réglages [inputs] form_texts) ; POST /v3/{domain_name}/whitelists : propriétés du corps non reprises (réglages [inputs.body_omitted]) : domain ; POST /v4/domains : propriétés du corps non reprises (réglages [inputs.body_omitted]) : archive_to, smtp_password ; PUT /v3/lists/{list_address}/members/{member_address} : vars donné en un seul texte (réglages [inputs] form_texts) ; PUT /v4/domains/{name} : propriétés du corps non reprises (réglages [inputs.body_omitted]) : archive_to, smtp_password ; account_template_create.template : longueur admise 1000000 (réglages [inputs.text_lengths]) ; account_template_version_create.template : longueur admise 1000000 (réglages [inputs.text_lengths]) ; account_template_version_update.template : longueur admise 1000000 (réglages [inputs.text_lengths]) ; bounce_classification_metric_query.filter.AND[].values[] : objet de plus de 4 niveaux, taille sérialisée bornée ; bounce_create : en-tête Content-Type non repris (réservé ou nom refusé) ; bounce_list.limit : valeur par défaut 100 (réglages [inputs.defaults]) ; complaint_create : en-tête Content-Type non repris (réservé ou nom refusé) ; domain_list.limit : valeur par défaut 100 (réglages [inputs.defaults]) ; domain_unsubscribe_tracking_update.html_footer : longueur admise 65536 (réglages [inputs.text_lengths]) ; domain_unsubscribe_tracking_update.text_footer : longueur admise 65536 (réglages [inputs.text_lengths]) ; ip_domain_list.limit : valeur par défaut 10 (réglages [inputs.defaults]) ; ip_domain_list.skip : valeur par défaut 0 (réglages [inputs.defaults]) ; log_search.filter.AND[].values[] : objet de plus de 4 niveaux, taille sérialisée bornée ; message_send.amp_html : longueur admise 1000000 (réglages [inputs.text_lengths]) ; message_send.bcc : longueur admise 200000 (réglages [inputs.text_lengths]) ; message_send.cc : longueur admise 200000 (réglages [inputs.text_lengths]) ; message_send.html : longueur admise 1000000 (réglages [inputs.text_lengths]) ; message_send.recipient_variables : longueur admise 1000000 (réglages [inputs.text_lengths]) ; message_send.t_variables : longueur admise 16384 (réglages [inputs.text_lengths]) ; message_send.template : longueur admise 1000000 (réglages [inputs.text_lengths]) ; message_send.text : longueur admise 1000000 (réglages [inputs.text_lengths]) ; message_send.to : longueur admise 200000 (réglages [inputs.text_lengths]) ; metric_query.filter.AND[].values[] : objet de plus de 4 niveaux, taille sérialisée bornée ; paramètre address non repris (réglages [inputs] query_omitted) ; paramètre p non repris (réglages [inputs] query_omitted) ; paramètre page non repris (réglages [inputs] query_omitted) ; paramètre term non repris (réglages [inputs] query_omitted) ; template_create.template : longueur admise 1000000 (réglages [inputs.text_lengths]) ; template_version_create.template : longueur admise 1000000 (réglages [inputs.text_lengths]) ; template_version_update.template : longueur admise 1000000 (réglages [inputs.text_lengths]) ; unsubscribe_create : en-tête Content-Type non repris (réservé ou nom refusé) ; usage_metric_query.filter.AND[].values[] : objet de plus de 4 niveaux, taille sérialisée bornée
- [x] `license` : licence de la spécification : aucune licence déclarée par la description : non recopiée dans le dépôt, lue pour les noms, chemins et schémas
- [x] `output` : bounce_classification_metric_query : réponse entière (dimensions, duration, end, resolution, start à côté de items) ; ip_list : réponse entière (assignable_to_pools, details à côté de items) ; log_search : réponse entière (aggregates, end, start à côté de items) ; metric_query : réponse entière (aggregates, dimensions, duration, end, resolution, start à côté de items) ; usage_metric_query : réponse entière (aggregates, dimensions, duration, end, resolution, start à côté de items)
- [x] `pagination` : tag_search : liste sans pagination reconnue (none)
- [x] `rate_limit` : débit non déclaré (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs secrets retirés des réponses (output.redact) : archive_to (5), smtp_password (5), url (2)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : account_sending_enable, account_template_delete, account_template_delete_all, account_template_version_delete, account_threshold_delete, allowlist_entry_delete, allowlist_entry_delete_all, bounce_delete, bounce_delete_all, complaint_delete, complaint_delete_all, dkim_authority_update, dkim_key_activate, dkim_key_deactivate, dkim_key_delete, dkim_key_rotate, dkim_selector_update, domain_delete, domain_ip_remove, ip_domain_assign_all, ip_domain_remove_all, mailing_list_delete, mailing_list_member_delete, message_send, monthly_limit_delete, monthly_limit_update, sandbox_recipient_delete, scheduled_message_delete_all, send_alert_delete, tag_delete, template_delete, template_delete_all, template_version_delete, threshold_limit_delete, unsubscribe_delete, unsubscribe_delete_all
