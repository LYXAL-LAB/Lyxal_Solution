# Couverture du connecteur `octopush`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Octopush API, version `v1` (OpenAPI 3.0.0)
* Empreinte de la spécification : `sha256:2c11d46cad6293e832422cde433f3318c9d3dc340b45e78acc7ef88bb7f68f34`
* Source : https://octopush-api.readme.io/llms.txt (55 pages, lues le 2026-12-31)
* Licence de la spécification : aucune : non recopiée dans le dépôt (empreinte dans coverage.md)
* Version du connecteur : `0.1.0`
* Opérations : 47 générées, 8 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `agents` | `agent_list` | `GET /v1/public/agents/list` | read | — | json_pointer |
| `contacts` | `contact_add` | `POST /v1/public/contact/create` | write | — | json_pointer |
| `contacts` | `contact_delete` | `DELETE /v1/public/contact/delete` | write | — | json_pointer |
| `contacts` | `contact_get` | `GET /v1/public/contact/info` | read | — | json_pointer |
| `contacts` | `contact_list_create` | `POST /v1/public/contact-list/create` | write | — | json_pointer |
| `contacts` | `contact_list_delete` | `DELETE /v1/public/contact-list/delete` | write | — | json_pointer |
| `contacts` | `contact_list_empty` | `POST /v1/public/contact-list/empty` | write | — | json_pointer |
| `contacts` | `contact_list_list` | `GET /v1/public/contact-list` | read | — | json_pointer |
| `contacts` | `contact_optout` | `POST /v1/public/contact/optout` | write | — | json_pointer |
| `contacts` | `contact_unoptout` | `POST /v1/public/contact/unoptout` | write | — | json_pointer |
| `contacts` | `number_hlr_lookup` | `POST /v2/public/contact/hlr-request` | write | — | json_pointer |
| `contacts` | `number_mnp_lookup` | `POST /v2/public/contact/mnp-request` | write | — | json_pointer |
| `conversation` | `conversation_agent_update` | `PUT /v1/public/conversation/set-agent` | write | — | json_pointer |
| `conversation` | `conversation_create` | `POST /v1/public/conversation/create` | write | — | json_pointer |
| `conversation` | `conversation_list` | `GET /v1/public/conversations/list` | read | page_number | json_pointer |
| `conversation` | `conversation_message_list` | `GET /v1/public/conversations/messages/list` | read | page_number | json_pointer |
| `credit_management` | `account_balance_get` | `GET /v1/public/wallet/check-balance` | read | — | json_pointer |
| `credit_management` | `account_credits_get` | `GET /v1/public/wallet/check-credits` | read | — | json_pointer |
| `credit_management` | `consumption_get` | `POST /v1/public/monthly-consumption` | read | — | json_pointer |
| `credit_management` | `reload_settings_get` | `GET /v1/public/billing/settings` | read | — | json_pointer |
| `credit_management` | `reload_settings_update` | `POST /v1/public/billing/settings/edit` | write | — | json_pointer |
| `email_api` | `email_send` | `POST /v1/public/email-campaign/send` | write | — | json_pointer |
| `email_api` | `email_template_create` | `POST /v1/public/email-templates` | write | — | json_pointer |
| `features_services` | `service_check` | `GET /v1/public/service/health-check` | read | — | json_pointer |
| `general_settings` | `account_settings_get` | `GET /v1/public/campaign/parameters` | read | — | json_pointer |
| `general_settings` | `account_settings_update` | `POST /v1/public/campaign/parameters/edit` | write | — | json_pointer |
| `landing_pages_short_links` | `short_link_list` | `GET /v1/public/short-link/list` | read | — | json_pointer |
| `multichannel` | `message_cancel` | `DELETE /v1/public/multi-channel/cancel` | write | — | json_pointer |
| `multichannel` | `message_send` | `POST /v1/public/multi-channel/send` | write | — | json_pointer |
| `sms` | `sms_cancel` | `DELETE /v1/public/sms-campaign/cancel` | write | — | json_pointer |
| `sms` | `sms_draft_get` | `GET /v1/public/sms-campaign/draft` | read | — | json_pointer |
| `sms` | `sms_list_campaign_cancel` | `DELETE /v1/public/sms-campaign-on-list/cancel` | write | — | json_pointer |
| `sms` | `sms_list_campaign_confirm` | `POST /v1/public/sms-campaign-on-list/send` | write | — | json_pointer |
| `sms` | `sms_list_campaign_create` | `POST /v1/public/sms-campaign-on-list/create` | write | — | json_pointer |
| `sms` | `sms_list_campaign_status_get` | `GET /v1/public/sms-campaign-on-list/status` | read | — | json_pointer |
| `sms` | `sms_send` | `POST /v1/public/sms-campaign/send` | write | — | json_pointer |
| `subaccounts` | `subaccount_delete` | `DELETE /v1/public/subaccount/{email}/delete` | write | — | json_pointer |
| `subaccounts` | `subaccount_get` | `GET /v1/public/subaccount/{email}` | read | — | json_pointer |
| `subaccounts` | `subaccount_update` | `PATCH /v1/public/subaccount/{email}/edit` | write | — | json_pointer |
| `virtual_numbers` | `virtual_number_list` | `GET /v1/public/virtual-number/list` | read | — | json_pointer |
| `vms` | `voice_cancel` | `DELETE /v1/public/voice-campaign/cancel` | write | — | json_pointer |
| `vms` | `voice_draft_get` | `GET /v1/public/voice-campaign/draft` | read | — | json_pointer |
| `vms` | `voice_list_campaign_cancel` | `DELETE /v1/public/voice-campaign-on-list/cancel` | write | — | json_pointer |
| `vms` | `voice_list_campaign_confirm` | `POST /v1/public/voice-campaign-on-list/send` | write | — | json_pointer |
| `vms` | `voice_list_campaign_create` | `POST /v1/public/voice-campaign-on-list/create` | write | — | json_pointer |
| `vms` | `voice_list_campaign_status_get` | `GET /v1/public/voice-campaign-on-list/status` | read | — | json_pointer |
| `vms` | `voice_send` | `POST /v1/public/voice-campaign/send` | write | — | json_pointer |

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `POST /v1/public/contact/evr-request` | facturée, résultat remis seulement à une adresse de rappel non signée | réglages |
| `POST /v1/public/contact/rcs-compatibility` | facturée, résultat remis seulement à une adresse de rappel non signée | réglages |
| `POST /v1/public/service/otp/generate` | envoie un code à usage unique et rend le jeton de sa demande | réglages |
| `POST /v1/public/short-link/attached-file/create` | envoi d'un fichier en multipart, sans corps décrit | réglages |
| `POST /v1/public/subaccount/create` | reçoit un mot de passe et rend une clé d'API | réglages |
| `POST /v1/public/subaccount/credit-transfer/token` | rend un jeton de transfert de crédit | réglages |
| `POST /v1/public/subaccount/credit-transfer/transfer` | reçoit un jeton de transfert de crédit | réglages |
| `PUT /v1/public/service/otp/validate` | reçoit un code à usage unique | réglages |

## Écarts depuis la génération précédente

Première génération (version `0.1.0`, spécification `v1`).

## Points à relire

- [x] `auth` : moyens composite_key : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai account_balance_get ; « qui suis-je » absent
- [x] `cases` : textes d'exemple remplacés par des textes fictifs ([cases.replace]) : 3
- [x] `effects` : POST /v1/public/monthly-consumption : effet read imposé par les réglages
- [x] `i18n` : clés lyxal_i18n connect.octopush.name, connect.octopush.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : account_settings_update.campaign_parameters.phone_number_for_test_sms : règle phone déduite du nom ; account_settings_update.sms_campaign_alert_parameters.alert_phone_number_to : règle phone déduite du nom ; contact_delete.phone_numbers[] : règle phone déduite du nom ; contact_optout.phone_numbers[] : règle phone déduite du nom ; contact_unoptout.phone_numbers[] : règle phone déduite du nom ; email_send.attachments[].content : contenu de fichier en Base64, 4000000 caractères au plus (réglages [inputs] base64_content) ; email_template_create.css_content : longueur admise 1000000 (réglages [inputs.text_lengths]) ; email_template_create.html_content : longueur admise 1000000 (réglages [inputs.text_lengths]) ; email_template_create.json_design : longueur admise 1000000 (réglages [inputs.text_lengths]) ; message_send.metadata.attachments[].content : contenu de fichier en Base64, 4000000 caractères au plus (réglages [inputs] base64_content) ; message_send.metadata.cards[].actions[] : objet de plus de 4 niveaux, taille sérialisée bornée ; number_hlr_lookup.phone_numbers[] : règle phone déduite du nom ; number_mnp_lookup.phone_numbers[] : règle phone déduite du nom ; reload_settings_update.country_code : règle country_code_iso2 déduite du nom
- [x] `license` : licence de la spécification : aucune : non recopiée dans le dépôt (empreinte dans coverage.md)
- [x] `output` : 4 succès dont la description ne dit pas le contenu, rendus tels quels sauf une page HTML (output.format any) : contact_list_create, contact_list_empty, conversation_agent_update, service_check ; account_balance_get : réponse entière (unit à côté de wallet_packs) ; consumption_get : réponse entière (cost, month, number_of_sendings, year à côté de consumption_by_agent)
- [x] `pagination` : 2 listes sans maximum connu de taille de page, terminées sur une page vide : conversation_list, conversation_message_list
- [x] `rate_limit` : débit non déclaré (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs secrets retirés des réponses (output.redact) : api_key (2), callbacks (4)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : contact_delete, contact_list_delete, contact_unoptout, email_send, message_cancel, message_send, number_hlr_lookup, number_mnp_lookup, reload_settings_update, sms_cancel, sms_list_campaign_cancel, sms_list_campaign_confirm, sms_send, subaccount_delete, voice_cancel, voice_list_campaign_cancel, voice_list_campaign_confirm, voice_send
