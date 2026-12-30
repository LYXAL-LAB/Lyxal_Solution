# Couverture du connecteur `sumup`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : SumUp REST API, version `1.0.0` (OpenAPI 3.0.3)
* Empreinte de la spécification : `sha256:8bdd3eed04b338540a88ed47ee55e3730b78458dc039db436ced59e0d793270f`
* Source : https://developer.sumup.com/openapi.json (version 1.0.0, téléchargée le 2026-12-22, recopiée sans modification)
* Licence de la spécification : Apache 2.0 (info.license de la description), recopiée avec le texte de la licence dans crates/lyxal_connect/specs/sumup/LICENSE
* Version du connecteur : `0.1.0`
* Opérations : 43 générées, 5 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `checkouts` | `checkout_create` | `POST /v0.1/checkouts` | write | — | http_status |
| `checkouts` | `checkout_deactivate` | `DELETE /v0.1/checkouts/{checkout_id}` | write | — | http_status |
| `checkouts` | `checkout_get` | `GET /v0.1/checkouts/{checkout_id}` | read | — | http_status |
| `checkouts` | `checkout_list` | `GET /v0.1/checkouts` | read | — | http_status |
| `checkouts` | `checkout_update` | `PATCH /v0.1/checkouts/{checkout_id}` | write | — | http_status |
| `checkouts` | `payment_method_list` | `GET /v0.1/merchants/{merchant_code}/payment-methods` | read | — | http_status |
| `customers` | `customer_create` | `POST /v0.1/customers` | write | — | http_status |
| `customers` | `customer_get` | `GET /v0.1/customers/{customer_id}` | read | — | http_status |
| `customers` | `customer_payment_instrument_deactivate` | `DELETE /v0.1/customers/{customer_id}/payment-instruments/{token}` | write | — | http_status |
| `customers` | `customer_payment_instrument_list` | `GET /v0.1/customers/{customer_id}/payment-instruments` | read | — | http_status |
| `customers` | `customer_update` | `PUT /v0.1/customers/{customer_id}` | write | — | http_status |
| `members` | `member_create` | `POST /v0.1/merchants/{merchant_code}/members` | write | — | http_status |
| `members` | `member_delete` | `DELETE /v0.1/merchants/{merchant_code}/members/{member_id}` | write | — | http_status |
| `members` | `member_get` | `GET /v0.1/merchants/{merchant_code}/members/{member_id}` | read | — | http_status |
| `members` | `member_list` | `GET /v0.1/merchants/{merchant_code}/members` | read | offset_limit | http_status |
| `members` | `member_update` | `PUT /v0.1/merchants/{merchant_code}/members/{member_id}` | write | — | http_status |
| `members` | `membership_list` | `GET /v0.1/memberships` | read | offset_limit | http_status |
| `merchants` | `merchant_get` | `GET /v1/merchants/{merchant_code}` | read | — | http_status |
| `merchants` | `merchant_person_get` | `GET /v1/merchants/{merchant_code}/persons/{person_id}` | read | — | http_status |
| `merchants` | `merchant_person_list` | `GET /v1/merchants/{merchant_code}/persons` | read | — | http_status |
| `payouts` | `payout_list` | `GET /v1.0/merchants/{merchant_code}/payouts` | read | — | http_status |
| `readers` | `reader_checkout_create` | `POST /v0.1/merchants/{merchant_code}/readers/{reader_id}/checkout` | write | — | http_status |
| `readers` | `reader_checkout_get` | `GET /v0.1/merchants/{merchant_code}/readers/{reader_id}/checkout/{checkout_id}` | read | — | http_status |
| `readers` | `reader_checkout_terminate` | `POST /v0.1/merchants/{merchant_code}/readers/{reader_id}/terminate` | write | — | http_status |
| `readers` | `reader_delete` | `DELETE /v0.1/merchants/{merchant_code}/readers/{reader_id}` | write | — | http_status |
| `readers` | `reader_get` | `GET /v0.1/merchants/{merchant_code}/readers/{reader_id}` | read | — | http_status |
| `readers` | `reader_go_checkout_create` | `POST /v0/merchants/{merchant_code}/readers/{reader_id}/go-checkout` | write | — | http_status |
| `readers` | `reader_list` | `GET /v0.1/merchants/{merchant_code}/readers` | read | — | http_status |
| `readers` | `reader_setting_get` | `GET /v0.1/merchants/{merchant_code}/readers/{reader_id}/settings` | read | — | http_status |
| `readers` | `reader_status_get` | `GET /v0.1/merchants/{merchant_code}/readers/{reader_id}/status` | read | — | http_status |
| `readers` | `reader_update` | `PATCH /v0.1/merchants/{merchant_code}/readers/{reader_id}` | write | — | http_status |
| `receipts` | `receipt_get` | `GET /v1.1/receipts/{transaction_id}` | read | — | http_status |
| `roles` | `role_create` | `POST /v0.1/merchants/{merchant_code}/roles` | write | — | http_status |
| `roles` | `role_delete` | `DELETE /v0.1/merchants/{merchant_code}/roles/{role_id}` | write | — | http_status |
| `roles` | `role_get` | `GET /v0.1/merchants/{merchant_code}/roles/{role_id}` | read | — | http_status |
| `roles` | `role_list` | `GET /v0.1/merchants/{merchant_code}/roles` | read | — | http_status |
| `roles` | `role_update` | `PATCH /v0.1/merchants/{merchant_code}/roles/{role_id}` | write | — | http_status |
| `sales` | `sale_get` | `GET /v1.0/merchants/{merchant_code}/sales/{sale_id}` | read | — | http_status |
| `sales` | `sale_list` | `GET /v1.0/merchants/{merchant_code}/sales` | read | cursor_param | http_status |
| `sales` | `sale_search` | `POST /v1.0/merchants/{merchant_code}/sales/search` | read | — | http_status |
| `transactions` | `transaction_get` | `GET /v2.1/merchants/{merchant_code}/transactions` | read | — | http_status |
| `transactions` | `transaction_list` | `GET /v2.1/merchants/{merchant_code}/transactions/history` | read | — | http_status |
| `transactions` | `transaction_refund` | `POST /v1.0/merchants/{merchant_code}/payments/{transaction_id}/refunds` | write | — | http_status |

Écrites à la main et gardées : `merchant_whoami`.

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `PATCH /v0.1/merchants/{merchant_code}/readers/{reader_id}/settings` | ne règle que le code de verrouillage du terminal : un secret ne passe jamais par une opération | réglages |
| `POST /v0.1/merchants/{merchant_code}/readers` | demande le code d'appairage affiché par le terminal : à appairer depuis l'application SumUp, jamais par une opération | réglages |
| `POST /v0.1/merchants/{merchant_code}/tokens` | la réponse porte un jeton d'accès du compte marchand (une opération ne rend jamais de secret) | réglages |
| `PUT /v0.1/checkouts/{checkout_id}` | traitement d'un paiement avec les données de la carte (numéro, cryptogramme) dans le corps : données de carte jamais reçues ni transmises par Lyxal (PCI DSS) ; le payeur règle par le widget ou la page de paiement de SumUp | réglages |
| `PUT /v0.2/checkouts/{checkout_id}/apple-pay-session` | session Apple Pay demandée par le navigateur du payeur pendant le paiement, jamais par un serveur tiers | réglages |

## Écarts depuis la génération précédente

Version `0.1.0` (spécification `1.0.0`) : rupture (opération retirée ou entrée obligatoire ajoutée).
* Retirées : `reader_create`, `reader_setting_update`
* Modifiées : `member_create`, `member_update`

## Points à relire

- [x] `auth` : moyens bearer, oauth2_code : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai membership_list ; « qui suis-je » absent
- [x] `cases` : textes d'exemple remplacés par des textes fictifs ([cases.replace]) : 5
- [x] `core` : règle manquante du Core (signalée au CTO, non ajoutée) : uuid en texte (la règle uuid du Core n'accepte qu'un UUID natif) : remplacé par regex
- [x] `effects` : POST /v1.0/merchants/{merchant_code}/sales/search : effet read imposé par les réglages
- [x] `i18n` : clés lyxal_i18n connect.sumup.name, connect.sumup.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : POST /v0.1/merchants/{merchant_code}/members : propriétés du corps non reprises (réglages [inputs.body_omitted]) : password ; PUT /v0.1/merchants/{merchant_code}/members/{member_id} : propriétés du corps non reprises (réglages [inputs.body_omitted]) : user/password ; customer_create.personal_details.address.country : règle country_code_iso2 déduite du nom ; customer_create.personal_details.phone : règle phone déduite du nom ; customer_update.personal_details.address.country : règle country_code_iso2 déduite du nom ; customer_update.personal_details.phone : règle phone déduite du nom ; en-tête If-Modified-Since non repris (réglages [inputs] headers_omitted) ; paramètre format non repris (réglages [inputs] query_omitted) ; payment_method_list.currency : règle currency_code déduite du nom ; reader_checkout_create.total_amount.currency : règle currency_code déduite du nom ; reader_go_checkout_create.total_amount.currency : règle currency_code déduite du nom
- [x] `license` : licence de la spécification : Apache 2.0 (info.license de la description), recopiée avec le texte de la licence dans crates/lyxal_connect/specs/sumup/LICENSE
- [x] `output` : 4 succès dont la description ne dit pas le contenu, rendus tels quels sauf une page HTML (output.format any) : member_delete, reader_checkout_terminate, reader_delete, role_delete ; sale_search : réponse entière (pagination_token à côté de items)
- [x] `rate_limit` : débit non déclaré (documentation du service) et limites des réponses (4 Mio)
- [x] `scopes` : DELETE /v0.1/checkouts/{checkout_id} : 2 exigences alternatives, portées communes seules exigées ; DELETE /v0.1/customers/{customer_id}/payment-instruments/{token} : 2 exigences alternatives, portées communes seules exigées ; DELETE /v0.1/merchants/{merchant_code}/members/{member_id} : 2 exigences alternatives, portées communes seules exigées ; DELETE /v0.1/merchants/{merchant_code}/readers/{reader_id} : 2 exigences alternatives, portées communes seules exigées ; DELETE /v0.1/merchants/{merchant_code}/roles/{role_id} : 2 exigences alternatives, portées communes seules exigées ; GET /v0.1/checkouts : 2 exigences alternatives, portées communes seules exigées ; GET /v0.1/checkouts/{checkout_id} : 2 exigences alternatives, portées communes seules exigées ; GET /v0.1/customers/{customer_id} : 2 exigences alternatives, portées communes seules exigées ; GET /v0.1/customers/{customer_id}/payment-instruments : 2 exigences alternatives, portées communes seules exigées ; GET /v0.1/memberships : 3 exigences alternatives, portées communes seules exigées ; GET /v0.1/merchants/{merchant_code}/members : 2 exigences alternatives, portées communes seules exigées ; GET /v0.1/merchants/{merchant_code}/members/{member_id} : 2 exigences alternatives, portées communes seules exigées ; GET /v0.1/merchants/{merchant_code}/readers : 2 exigences alternatives, portées communes seules exigées ; GET /v0.1/merchants/{merchant_code}/readers/{reader_id} : 2 exigences alternatives, portées communes seules exigées ; GET /v0.1/merchants/{merchant_code}/roles : 2 exigences alternatives, portées communes seules exigées ; GET /v0.1/merchants/{merchant_code}/roles/{role_id} : 2 exigences alternatives, portées communes seules exigées ; GET /v1.0/merchants/{merchant_code}/payouts : 3 exigences alternatives, portées communes seules exigées ; GET /v1.1/receipts/{transaction_id} : 2 exigences alternatives, portées communes seules exigées ; GET /v1/merchants/{merchant_code} : 3 exigences alternatives, portées communes seules exigées ; GET /v1/merchants/{merchant_code}/persons : 3 exigences alternatives, portées communes seules exigées ; GET /v1/merchants/{merchant_code}/persons/{person_id} : 3 exigences alternatives, portées communes seules exigées ; GET /v2.1/merchants/{merchant_code}/transactions : 2 exigences alternatives, portées communes seules exigées ; GET /v2.1/merchants/{merchant_code}/transactions/history : 2 exigences alternatives, portées communes seules exigées ; PATCH /v0.1/checkouts/{checkout_id} : 2 exigences alternatives, portées communes seules exigées ; PATCH /v0.1/merchants/{merchant_code}/readers/{reader_id} : 2 exigences alternatives, portées communes seules exigées ; PATCH /v0.1/merchants/{merchant_code}/roles/{role_id} : 2 exigences alternatives, portées communes seules exigées ; POST /v0.1/checkouts : 2 exigences alternatives, portées communes seules exigées ; POST /v0.1/customers : 2 exigences alternatives, portées communes seules exigées ; POST /v0.1/merchants/{merchant_code}/members : 2 exigences alternatives, portées communes seules exigées ; POST /v0.1/merchants/{merchant_code}/roles : 2 exigences alternatives, portées communes seules exigées ; POST /v0/merchants/{merchant_code}/readers/{reader_id}/go-checkout : 2 exigences alternatives, portées communes seules exigées ; POST /v1.0/merchants/{merchant_code}/payments/{transaction_id}/refunds : 2 exigences alternatives, portées communes seules exigées ; PUT /v0.1/customers/{customer_id} : 2 exigences alternatives, portées communes seules exigées ; PUT /v0.1/merchants/{merchant_code}/members/{member_id} : 2 exigences alternatives, portées communes seules exigées ; moyen oauth2_code : 20 portées offertes à l'autorisation (offered_scopes), exigées par aucune opération
- [x] `secrets` : champs au nom secret acceptés avec leur raison ([secrets.exceptions]) : token ; champs secrets retirés des réponses (output.redact) : passcode (1) ; entrées au nom secret acceptées avec leur raison ([secrets.inputs]) : customer_payment_instrument_deactivate:token
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : checkout_deactivate, customer_payment_instrument_deactivate, member_create, member_delete, member_update, reader_checkout_create, reader_delete, reader_go_checkout_create, role_create, role_delete, role_update, transaction_refund
- [x] `webhooks` : webhooks lus (vérification, poignée de main et cycle de vie à écrire à la main, CONNECTORS.md §14) : rappel ReaderCheckoutStatusChange
