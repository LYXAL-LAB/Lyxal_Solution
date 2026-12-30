# Couverture du connecteur `stancer`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Stancer API, version `v2` (OpenAPI 3.1.0)
* Empreinte de la spécification : `sha256:2df509c38ebd9c18007840b2da27350009e45ce34f7f2ea531fb2a8329331bb8`
* Source : non notée
* Licence de la spécification : aucune licence déclarée : non recopiée dans le dépôt (sha256 2df509c38ebd9c18007840b2da27350009e45ce34f7f2ea531fb2a8329331bb8, relevée en décembre 2026), lue pour les noms, chemins et schémas
* Version du connecteur : `0.1.0`
* Opérations : 65 générées, 13 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `account` | `payout_create` | `POST /v2/payouts/` | write | — | http_status |
| `account` | `payout_dispute_list` | `GET /v2/payouts/{id}/disputes` | read | offset_limit | http_status |
| `account` | `payout_get` | `GET /v2/payouts/{id}` | read | — | http_status |
| `account` | `payout_list` | `GET /v2/payouts/` | read | offset_limit | http_status |
| `account` | `payout_payment_list` | `GET /v2/payouts/{id}/payments` | read | offset_limit | http_status |
| `account` | `payout_refund_list` | `GET /v2/payouts/{id}/refunds` | read | offset_limit | http_status |
| `account` | `webhook_delete` | `DELETE /v2/webhooks/{id}` | write | — | http_status |
| `account` | `webhook_get` | `GET /v2/webhooks/{id}` | read | — | http_status |
| `account` | `webhook_list` | `GET /v2/webhooks/` | read | offset_limit | http_status |
| `account` | `webhook_update` | `PATCH /v2/webhooks/{id}` | write | — | http_status |
| `api` | `service_check` | `GET /v2/ping` | read | — | http_status |
| `customers` | `address_create` | `POST /v2/addresses/` | write | — | http_status |
| `customers` | `address_delete` | `DELETE /v2/addresses/{id}` | write | — | http_status |
| `customers` | `address_get` | `GET /v2/addresses/{id}` | read | — | http_status |
| `customers` | `address_list` | `GET /v2/addresses/` | read | offset_limit | http_status |
| `customers` | `card_delete` | `DELETE /v2/cards/{id}` | write | — | http_status |
| `customers` | `card_get` | `GET /v2/cards/{id}` | read | — | http_status |
| `customers` | `card_list` | `GET /v2/cards/` | read | offset_limit | http_status |
| `customers` | `card_update` | `PATCH /v2/cards/{id}` | write | — | http_status |
| `customers` | `customer_create` | `POST /v2/customers/` | write | — | http_status |
| `customers` | `customer_delete` | `DELETE /v2/customers/{id}` | write | — | http_status |
| `customers` | `customer_get` | `GET /v2/customers/{id}` | read | — | http_status |
| `customers` | `customer_list` | `GET /v2/customers/` | read | offset_limit | http_status |
| `customers` | `customer_payment_intent_list` | `GET /v2/customers/{id}/payment_intents` | read | offset_limit | http_status |
| `customers` | `customer_subscription_list` | `GET /v2/customers/{id}/subscriptions` | read | offset_limit | http_status |
| `customers` | `customer_update` | `PATCH /v2/customers/{id}` | write | — | http_status |
| `customers` | `mandate_create` | `POST /v2/mandates/` | write | — | http_status |
| `customers` | `mandate_delete` | `DELETE /v2/mandates/{id}` | write | — | http_status |
| `customers` | `mandate_get` | `GET /v2/mandates/{id}` | read | — | http_status |
| `customers` | `mandate_list` | `GET /v2/mandates/` | read | offset_limit | http_status |
| `customers` | `mandate_pdf_download` | `GET /v2/mandates/{id}.pdf` | read | — | http_status |
| `customers` | `mandate_update` | `PATCH /v2/mandates/{id}` | write | — | http_status |
| `customers` | `sepa_check_create` | `POST /v2/sepa/check/` | write | — | http_status |
| `customers` | `sepa_check_get` | `GET /v2/sepa/check/{id}` | read | — | http_status |
| `customers` | `sepa_create` | `POST /v2/sepa/` | write | — | http_status |
| `customers` | `sepa_delete` | `DELETE /v2/sepa/{id}` | write | — | http_status |
| `customers` | `sepa_get` | `GET /v2/sepa/{id}` | read | — | http_status |
| `customers` | `sepa_list` | `GET /v2/sepa/` | read | offset_limit | http_status |
| `customers` | `sepa_update` | `PATCH /v2/sepa/{id}` | write | — | http_status |
| `payments` | `disbursement_create` | `POST /v2/disbursements/` | write | — | http_status |
| `payments` | `disbursement_get` | `GET /v2/disbursements/{id}` | read | — | http_status |
| `payments` | `disbursement_list` | `GET /v2/disbursements/` | read | offset_limit | http_status |
| `payments` | `dispute_get` | `GET /v2/disputes/{id}` | read | — | http_status |
| `payments` | `dispute_list` | `GET /v2/disputes/` | read | offset_limit | http_status |
| `payments` | `payment_capture` | `POST /v2/payments/{id}/capture` | write | — | http_status |
| `payments` | `payment_create` | `POST /v2/payments/` | write | — | http_status |
| `payments` | `payment_dispute_list` | `GET /v2/payments/{id}/disputes` | read | — | http_status |
| `payments` | `payment_get` | `GET /v2/payments/{id}` | read | — | http_status |
| `payments` | `payment_intent_cancel` | `DELETE /v2/payment_intents/{id}` | write | — | http_status |
| `payments` | `payment_intent_capture` | `POST /v2/payment_intents/{id}/capture` | write | — | http_status |
| `payments` | `payment_intent_create` | `POST /v2/payment_intents/` | write | — | http_status |
| `payments` | `payment_intent_dispute_list` | `GET /v2/payment_intents/{id}/disputes` | read | offset_limit | http_status |
| `payments` | `payment_intent_get` | `GET /v2/payment_intents/{id}` | read | — | http_status |
| `payments` | `payment_intent_list` | `GET /v2/payment_intents/` | read | offset_limit | http_status |
| `payments` | `payment_intent_payment_list` | `GET /v2/payment_intents/{id}/payments` | read | offset_limit | http_status |
| `payments` | `payment_intent_refund` | `POST /v2/payment_intents/{id}/refund` | write | — | http_status |
| `payments` | `payment_intent_refund_list` | `GET /v2/payment_intents/{id}/refunds` | read | offset_limit | http_status |
| `payments` | `payment_intent_update` | `PATCH /v2/payment_intents/{id}` | write | — | http_status |
| `payments` | `payment_list` | `GET /v2/payments/` | read | offset_limit | http_status |
| `payments` | `payment_refund` | `POST /v2/payments/{id}/refund` | write | — | http_status |
| `payments` | `payment_refund_list` | `GET /v2/payments/{id}/refunds` | read | — | http_status |
| `payments` | `payment_update` | `PATCH /v2/payments/{id}` | write | — | http_status |
| `payments` | `refund_create` | `POST /v2/refunds/` | write | — | http_status |
| `payments` | `refund_get` | `GET /v2/refunds/{id}` | read | — | http_status |
| `payments` | `refund_list` | `GET /v2/refunds/` | read | offset_limit | http_status |

Écrites à la main et gardées : `payment_changes`.

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `GET /v2/checkout/` | point d'accès déprécié, remplacé par /v2/payments | réglages |
| `GET /v2/checkout/{id}` | point d'accès déprécié, remplacé par /v2/payments | réglages |
| `GET /v2/checkout/{id}/disputes` | point d'accès déprécié, remplacé par /v2/payments | réglages |
| `GET /v2/checkout/{id}/refunds` | point d'accès déprécié, remplacé par /v2/payments | réglages |
| `GET /v2/sepa/ibanonly/{id}` | point d'accès déprécié | réglages |
| `PATCH /v2/checkout/{id}` | point d'accès déprécié, remplacé par /v2/payments | réglages |
| `POST /v2/cards/` | numéro et code de sécurité d'une carte en entrée | réglages |
| `POST /v2/checkout/` | point d'accès déprécié, remplacé par /v2/payments | réglages |
| `POST /v2/checkout/{id}/capture` | point d'accès déprécié, remplacé par /v2/payments | réglages |
| `POST /v2/checkout/{id}/refund` | point d'accès déprécié, remplacé par /v2/payments | réglages |
| `POST /v2/sepa/check/generate` | produit un IBAN d'essai, mode test seulement | réglages |
| `POST /v2/sepa/ibanonly` | point d'accès déprécié | réglages |
| `POST /v2/webhooks/` | rend le secret de signature de l'alerte, à usage d'une vérification non offerte (clé en hexadécimal) | réglages |

## Écarts depuis la génération précédente

Première génération (version `0.1.0`, spécification `v2`).

## Points à relire

- [x] `auth` : moyens basic : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai service_check ; « qui suis-je » absent
- [x] `i18n` : clés lyxal_i18n connect.stancer.name, connect.stancer.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : PATCH /v2/mandates/{id} : propriétés du corps non reprises (réglages [inputs.body_omitted]) : pdf ; PATCH /v2/payments/{id} : card, customer, sepa (réglages [inputs.added]) ; PATCH /v2/payments/{id} : propriétés du corps non reprises (réglages [inputs.body_omitted]) : card, customer, sepa, wallet ; POST /v2/disbursements/ : propriétés du corps non reprises (réglages [inputs.body_omitted]) : cvc ; POST /v2/payments/ : card, customer, order_id, sepa (réglages [inputs.added]) ; POST /v2/payments/ : propriétés du corps non reprises (réglages [inputs.body_omitted]) : card, customer, order_id, sepa, wallet ; address_create.country : règle country_code_iso2 déduite du nom ; customer_create.country : règle country_code_iso2 déduite du nom ; customer_list.country : règle country_code_iso2 déduite du nom ; customer_update.country : règle country_code_iso2 déduite du nom ; disbursement_create.currency : règle currency_code déduite du nom ; payment_create.auth : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; payment_create.unique_id : format binary lu comme un texte ; payment_intent_create.order_id : format binary lu comme un texte ; payment_intent_create.unique_id : format binary lu comme un texte ; payment_intent_list.order_id : format binary lu comme un texte ; payment_intent_update.order_id : format binary lu comme un texte ; payment_list.order_id : format binary lu comme un texte ; payment_list.unique_id : format binary lu comme un texte ; payment_update.auth : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; payment_update.order_id : format binary lu comme un texte ; sepa_check_create.iban : règle iban déduite du nom ; sepa_create.body_bic : règle bic déduite du nom ; sepa_create.iban : règle iban déduite du nom
- [x] `license` : licence de la spécification : aucune licence déclarée : non recopiée dans le dépôt (sha256 2df509c38ebd9c18007840b2da27350009e45ce34f7f2ea531fb2a8329331bb8, relevée en décembre 2026), lue pour les noms, chemins et schémas
- [x] `output` : 1 succès dont la description ne dit pas le contenu, rendus tels quels sauf une page HTML (output.format any) : mandate_pdf_download
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 5} (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs secrets retirés des réponses (output.redact) : secret (3), upload_url (5)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : address_delete, card_delete, customer_delete, disbursement_create, mandate_create, mandate_delete, mandate_update, payment_capture, payment_create, payment_intent_cancel, payment_intent_capture, payment_intent_create, payment_intent_refund, payment_intent_update, payment_refund, payment_update, payout_create, refund_create, sepa_create, sepa_delete, webhook_delete
