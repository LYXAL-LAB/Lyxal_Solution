# Couverture du connecteur `mailerlite`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : MailerLite API (description minimale), version `2026-12-24` (OpenAPI 3.0.3)
* Empreinte de la spécification : `sha256:25f362e94498a993b94f4aebc9dd697fc865f1b92ac5ddcf3d002292383d5564`
* Source : https://developers.mailerlite.com/docs/ (documentation publique lue le 2026-12-24 : description écrite d'après elle)
* Licence de la spécification : description écrite pour Lyxal d'après la documentation publique (faits seulement), sous la licence du crate
* Version du connecteur : `0.1.0`
* Opérations : 61 générées, 9 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `automations` | `automation_copy` | `POST /automations/{automation_id}/copy` | write | — | http_status |
| `automations` | `automation_create` | `POST /automations` | write | — | http_status |
| `automations` | `automation_delay_skip` | `POST /automations/{automation_id}/activity/skip-delay` | write | — | http_status |
| `automations` | `automation_delete` | `DELETE /automations/{automation_id}` | write | — | http_status |
| `automations` | `automation_disable` | `POST /automations/{automation_id}/disable` | write | — | http_status |
| `automations` | `automation_email_report_get` | `GET /automations/{automation_id}/emails/{email_id}/report-stats` | read | — | http_status |
| `automations` | `automation_enable` | `POST /automations/{automation_id}/enable` | write | — | http_status |
| `automations` | `automation_get` | `GET /automations/{automation_id}` | read | — | http_status |
| `automations` | `automation_list` | `GET /automations` | read | page_number | http_status |
| `automations` | `automation_run_cancel` | `POST /automations/{automation_id}/activity/cancel-automation` | write | — | http_status |
| `automations` | `automation_run_group_copy` | `POST /automations/{automation_id}/activity/add-to-group` | write | — | http_status |
| `automations` | `automation_run_list` | `GET /automations/{automation_id}/activity` | read | page_number | http_status |
| `automations` | `automation_run_restart` | `POST /automations/{automation_id}/readd` | write | — | http_status |
| `automations` | `automation_step_count_list` | `GET /automations/{automation_id}/steps/run-counts` | read | — | http_status |
| `automations` | `automation_subscriber_add` | `POST /automations/{automation_id}/add-subscribers` | write | — | http_status |
| `automations` | `automation_update` | `PUT /automations/{automation_id}` | write | — | http_status |
| `campaigns` | `campaign_cancel` | `POST /campaigns/{campaign_id}/cancel` | write | — | http_status |
| `campaigns` | `campaign_create` | `POST /campaigns` | write | — | http_status |
| `campaigns` | `campaign_delete` | `DELETE /campaigns/{campaign_id}` | write | — | http_status |
| `campaigns` | `campaign_get` | `GET /campaigns/{campaign_id}` | read | — | http_status |
| `campaigns` | `campaign_language_list` | `GET /campaigns/languages` | read | — | http_status |
| `campaigns` | `campaign_list` | `GET /campaigns` | read | page_number | http_status |
| `campaigns` | `campaign_recipient_list` | `GET /campaigns/{campaign_id}/reports/subscriber-activity` | read | page_number | http_status |
| `campaigns` | `campaign_schedule` | `POST /campaigns/{campaign_id}/schedule` | write | — | http_status |
| `campaigns` | `campaign_shop_order_list` | `GET /campaigns/{campaign_id}/reports/ecommerce/orders` | read | page_number | http_status |
| `campaigns` | `campaign_shop_report_get` | `GET /campaigns/{campaign_id}/reports/ecommerce` | read | — | http_status |
| `campaigns` | `campaign_update` | `PUT /campaigns/{campaign_id}` | write | — | http_status |
| `campaigns` | `timezone_list` | `GET /timezones` | read | — | http_status |
| `forms` | `embedded_form_list` | `GET /forms/embedded` | read | page_number | http_status |
| `forms` | `field_create` | `POST /fields` | write | — | http_status |
| `forms` | `field_delete` | `DELETE /fields/{field_id}` | write | — | http_status |
| `forms` | `field_list` | `GET /fields` | read | page_number | http_status |
| `forms` | `field_update` | `PUT /fields/{field_id}` | write | — | http_status |
| `forms` | `form_delete` | `DELETE /forms/{form_id}` | write | — | http_status |
| `forms` | `form_get` | `GET /forms/{form_id}` | read | — | http_status |
| `forms` | `form_subscriber_list` | `GET /forms/{form_id}/subscribers` | read | cursor_param | http_status |
| `forms` | `form_update` | `PUT /forms/{form_id}` | write | — | http_status |
| `forms` | `popup_form_list` | `GET /forms/popup` | read | page_number | http_status |
| `forms` | `promotion_form_list` | `GET /forms/promotion` | read | page_number | http_status |
| `groups` | `group_create` | `POST /groups` | write | — | http_status |
| `groups` | `group_delete` | `DELETE /groups/{group_id}` | write | — | http_status |
| `groups` | `group_list` | `GET /groups` | read | page_number | http_status |
| `groups` | `group_subscriber_add` | `POST /subscribers/{subscriber_id}/groups/{group_id}` | write | — | http_status |
| `groups` | `group_subscriber_import` | `POST /groups/{group_id}/import-subscribers` | write | — | http_status |
| `groups` | `group_subscriber_list` | `GET /groups/{group_id}/subscribers` | read | cursor_param | http_status |
| `groups` | `group_subscriber_remove` | `DELETE /subscribers/{subscriber_id}/groups/{group_id}` | write | — | http_status |
| `groups` | `group_update` | `PUT /groups/{group_id}` | write | — | http_status |
| `groups` | `segment_delete` | `DELETE /segments/{segment_id}` | write | — | http_status |
| `groups` | `segment_list` | `GET /segments` | read | page_number | http_status |
| `groups` | `segment_subscriber_list` | `GET /segments/{segment_id}/subscribers` | read | cursor_param | http_status |
| `groups` | `segment_update` | `PUT /segments/{segment_id}` | write | — | http_status |
| `subscribers` | `subscriber_activity_list` | `GET /subscribers/{subscriber_id}/activity-log` | read | page_number | http_status |
| `subscribers` | `subscriber_delete` | `DELETE /subscribers/{subscriber_id}` | write | — | http_status |
| `subscribers` | `subscriber_forget` | `POST /subscribers/{subscriber_id}/forget` | write | — | http_status |
| `subscribers` | `subscriber_get` | `GET /subscribers/{subscriber_id}` | read | — | http_status |
| `subscribers` | `subscriber_import_get` | `GET /subscribers/import/{import_id}` | read | — | http_status |
| `subscribers` | `subscriber_list` | `GET /subscribers` | read | cursor_param | http_status |
| `subscribers` | `subscriber_shop_order_list` | `GET /subscribers/{subscriber_id}/reports/ecommerce/orders` | read | page_number | http_status |
| `subscribers` | `subscriber_shop_report_get` | `GET /subscribers/{subscriber_id}/reports/ecommerce` | read | — | http_status |
| `subscribers` | `subscriber_update` | `PUT /subscribers/{subscriber_id}` | write | — | http_status |
| `subscribers` | `subscriber_upsert` | `POST /subscribers` | write | — | http_status |

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `DELETE /webhooks/{webhook_id}` | webhooks tenus dans MailerLite, hors du connecteur | réglages |
| `GET /webhooks` | rend le secret de signature et l'adresse de rappel de chaque webhook | réglages |
| `GET /webhooks/{webhook_id}` | rend le secret de signature et l'adresse de rappel | réglages |
| `POST /automations/{automation_id}/steps` | étape à configuration libre : une étape webhook porte une adresse de rappel et son secret | réglages |
| `POST /automations/{automation_id}/test` | envoi d'essai : seulement vers une adresse vérifiée du compte, à faire dans MailerLite | réglages |
| `POST /batch` | lot de requêtes quelconques : contourne le contrôle par opération et rend des refus dans un 200 | réglages |
| `POST /webhooks` | rend le secret de signature du webhook créé : à créer dans MailerLite, secret saisi au point d'arrivée | réglages |
| `PUT /automations/{automation_id}/steps/{step_id}` | étape à configuration libre : une étape webhook porte une adresse de rappel et son secret | réglages |
| `PUT /webhooks/{webhook_id}` | rend le secret de signature et l'adresse de rappel | réglages |

## Écarts depuis la génération précédente

Première génération (version `0.1.0`, spécification `2026-12-24`).

## Points à relire

- [x] `auth` : moyens bearer : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai group_list ; « qui suis-je » absent
- [x] `i18n` : clés lyxal_i18n connect.mailerlite.name, connect.mailerlite.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : automation_list.limit : valeur par défaut 10 (réglages [inputs.defaults]) ; automation_run_list.limit : valeur par défaut 50 (réglages [inputs.defaults]) ; campaign_create.emails[].content : longueur admise 1000000 (réglages [inputs.text_lengths]) ; campaign_list.limit : valeur par défaut 25 (réglages [inputs.defaults]) ; campaign_recipient_list.limit : valeur par défaut 100 (réglages [inputs.defaults]) ; campaign_shop_order_list.limit : valeur par défaut 10 (réglages [inputs.defaults]) ; campaign_update.emails[].content : longueur admise 1000000 (réglages [inputs.text_lengths]) ; embedded_form_list.limit : valeur par défaut 25 (réglages [inputs.defaults]) ; field_list.limit : valeur par défaut 200 (réglages [inputs.defaults]) ; group_list.limit : valeur par défaut 1000 (réglages [inputs.defaults]) ; paramètre cursor non repris (réglages [inputs] query_omitted) ; paramètre page non repris (réglages [inputs] query_omitted) ; popup_form_list.limit : valeur par défaut 25 (réglages [inputs.defaults]) ; promotion_form_list.limit : valeur par défaut 25 (réglages [inputs.defaults]) ; segment_list.limit : valeur par défaut 250 (réglages [inputs.defaults]) ; subscriber_activity_list.limit : valeur par défaut 100 (réglages [inputs.defaults]) ; subscriber_shop_order_list.limit : valeur par défaut 10 (réglages [inputs.defaults])
- [x] `license` : licence de la spécification : description écrite pour Lyxal d'après la documentation publique (faits seulement), sous la licence du crate
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 2} (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs secrets retirés des réponses (output.redact) : file_path (1), first_email_screenshot_url (7), preview_url (17), report_preview_url (16), screenshot_url (21), secret (8), url (8)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : automation_delay_skip, automation_delete, automation_disable, automation_enable, automation_run_cancel, automation_run_group_copy, automation_run_restart, automation_subscriber_add, automation_update, campaign_cancel, campaign_delete, campaign_schedule, field_delete, form_delete, group_delete, group_subscriber_add, group_subscriber_import, group_subscriber_remove, segment_delete, subscriber_delete, subscriber_forget, subscriber_update, subscriber_upsert
