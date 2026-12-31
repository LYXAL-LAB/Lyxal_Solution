# Couverture du connecteur `smsmode`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : smsmode, version `sms v1.16, commons v1.15` (OpenAPI 3.0.3)
* Empreinte de la spécification : `sha256:c4cecbae5b4abcd1ce05f0aa53c003c5551042de04e88516683100edd53b21ab`
* Source : https://dev.smsmode.com/sms/openapi/rest-sms.yml (v1.16) et https://dev.smsmode.com/commons/openapi/rest-commons.yml (v1.15), lues le 2026-12-31
* Licence de la spécification : aucune : non recopiée dans le dépôt (empreinte dans coverage.md)
* Version du connecteur : `0.1.0`
* Opérations : 28 générées, 0 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `account` | `channel_create` | `POST /commons/v1/channels` | write | — | json_pointer |
| `account` | `channel_get` | `GET /commons/v1/channels/{channelId}` | read | — | json_pointer |
| `account` | `channel_list` | `GET /commons/v1/channels` | read | page_number | json_pointer |
| `account` | `channel_update` | `PATCH /commons/v1/channels/{channelId}` | write | — | json_pointer |
| `account` | `consumption_get` | `GET /commons/v1/consumptions/{consumptionId}` | read | — | json_pointer |
| `account` | `consumption_list` | `GET /commons/v1/consumptions` | read | page_number | json_pointer |
| `account` | `number_lookup` | `GET /commons/v1/lookup/{msisdn}` | read | — | json_pointer |
| `account` | `organisation_create` | `POST /commons/v1/organisations` | write | — | json_pointer |
| `account` | `organisation_get` | `GET /commons/v1/organisations/{organisationId}` | read | — | json_pointer |
| `account` | `organisation_list` | `GET /commons/v1/organisations` | read | page_number | json_pointer |
| `account` | `organisation_update` | `PATCH /commons/v1/organisations/{organisationId}` | write | — | json_pointer |
| `account` | `transfer_create` | `POST /commons/v1/transfers` | write | — | json_pointer |
| `account` | `transfer_get` | `GET /commons/v1/transfers/{transferId}` | read | — | json_pointer |
| `account` | `transfer_list` | `GET /commons/v1/transfers` | read | page_number | json_pointer |
| `campaigns` | `campaign_cancel` | `DELETE /sms/v1/campaigns/{campaignId}` | write | — | json_pointer |
| `campaigns` | `campaign_get` | `GET /sms/v1/campaigns/{campaignId}` | read | — | json_pointer |
| `campaigns` | `campaign_list` | `GET /sms/v1/campaigns` | read | page_number | json_pointer |
| `campaigns` | `campaign_send` | `POST /sms/v1/campaigns` | write | — | json_pointer |
| `campaigns` | `campaign_simulate` | `POST /sms/v1/campaigns/simulate` | read | — | json_pointer |
| `campaigns` | `campaign_update` | `PATCH /sms/v1/campaigns/{campaignId}` | write | — | json_pointer |
| `messages` | `campaign_message_list` | `GET /sms/v1/campaigns/{campaignId}/messages` | read | page_number | json_pointer |
| `messages` | `campaign_message_send` | `POST /sms/v1/campaigns/{campaignId}/messages` | write | — | json_pointer |
| `messages` | `message_cancel` | `DELETE /sms/v1/messages/{messageId}` | write | — | json_pointer |
| `messages` | `message_get` | `GET /sms/v1/messages/{messageId}` | read | — | json_pointer |
| `messages` | `message_list` | `GET /sms/v1/messages` | read | page_number | json_pointer |
| `messages` | `message_send` | `POST /sms/v1/messages` | write | — | json_pointer |
| `messages` | `message_simulate` | `POST /sms/v1/messages/simulate` | read | — | json_pointer |
| `messages` | `message_update` | `PATCH /sms/v1/messages/{messageId}` | write | — | json_pointer |

Écrites à la main et gardées : `reply_changes`.

## Opérations exclues

Aucune.

## Écarts depuis la génération précédente

Première génération (version `0.1.0`, spécification `sms v1.16, commons v1.15`).

## Points à relire

- [x] `auth` : moyens api_key_header : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai channel_list ; « qui suis-je » absent
- [x] `cases` : campaign_list : exemple du paramètre searchBy[encoding] contraire à son schéma, écarté ; campaign_list : exemple du paramètre searchBy[status] contraire à son schéma, écarté ; channel_list : exemple du paramètre page contraire à son schéma, écarté ; channel_list : exemple du paramètre pageSize contraire à son schéma, écarté ; consumption_list : exemple du paramètre page contraire à son schéma, écarté ; consumption_list : exemple du paramètre pageSize contraire à son schéma, écarté ; consumption_list : exemple du paramètre searchBy[periodType] contraire à son schéma, écarté ; consumption_list : exemple du paramètre searchBy[type] contraire à son schéma, écarté ; organisation_list : exemple du paramètre page contraire à son schéma, écarté ; organisation_list : exemple du paramètre pageSize contraire à son schéma, écarté ; transfer_list : exemple du paramètre page contraire à son schéma, écarté ; transfer_list : exemple du paramètre pageSize contraire à son schéma, écarté ; transfer_list : exemple du paramètre searchBy[type] contraire à son schéma, écarté
- [x] `core` : règle manquante du Core (signalée au CTO, non ajoutée) : uuid en texte (la règle uuid du Core n'accepte qu'un UUID natif) : remplacé par regex
- [x] `effects` : POST /sms/v1/campaigns/simulate : effet read imposé par les réglages ; POST /sms/v1/messages/simulate : effet read imposé par les réglages
- [x] `i18n` : clés lyxal_i18n connect.smsmode.name, connect.smsmode.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : campaign_list.page_size : valeur par défaut 100 (réglages [inputs.defaults]) ; campaign_message_list.page_size : valeur par défaut 100 (réglages [inputs.defaults]) ; channel_list.page_size : valeur par défaut 100 (réglages [inputs.defaults]) ; consumption_list.page_size : valeur par défaut 100 (réglages [inputs.defaults]) ; message_list.page_size : valeur par défaut 100 (réglages [inputs.defaults]) ; organisation_create.billing_contact.mobile : règle phone déduite du nom ; organisation_create.contact.mobile : règle phone déduite du nom ; organisation_list.page_size : valeur par défaut 100 (réglages [inputs.defaults]) ; organisation_update.billing_contact.mobile : règle phone déduite du nom ; organisation_update.contact.mobile : règle phone déduite du nom ; transfer_list.page_size : valeur par défaut 100 (réglages [inputs.defaults])
- [x] `license` : licence de la spécification : aucune : non recopiée dans le dépôt (empreinte dans coverage.md)
- [x] `rate_limit` : débit non déclaré (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs secrets retirés des réponses (output.redact) : callbackUrlMo (5), callbackUrlStatus (5), defaultCallbackUrlMo (4), defaultCallbackUrlStatus (4)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : campaign_cancel, campaign_message_send, campaign_send, campaign_update, message_cancel, message_send, message_update, organisation_create, transfer_create
