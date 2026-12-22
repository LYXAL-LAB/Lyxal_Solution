# Couverture du connecteur `alma`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : 17 descriptions OpenAPI, version `1.0` (OpenAPI en 17 fichiers)
* Empreinte de la spécification : `sha256:5ef739fde73ee6f316af1a89541caea0ca34bd6bed79e7bd19f78740a96cfe8d`
* Source : https://docs.almapay.com/reference (blocs OpenAPI des pages de la référence, extraits le 2026-12-22 ; non recopiés)
* Licence de la spécification : aucune licence déclarée par la référence : non recopiée dans le dépôt, lue pour les noms, chemins et schémas
* Version du connecteur : `0.1.0`
* Opérations : 16 générées, 1 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `balance_transactions` | `balance_transaction_list` | `GET /v1/balance-transactions` | read | cursor_param | json_pointer |
| `orders` | `order_shipment_send` | `POST /v2/orders/{order_id}/shipment` | write | — | json_pointer |
| `payments` | `payment_cancel` | `POST /v1/payments/{payment_id}/cancel` | write | — | json_pointer |
| `payments` | `payment_capture_create` | `POST /v1/payments/{payment_id}/captures` | write | — | json_pointer |
| `payments` | `payment_create` | `POST /v1/payments` | write | — | json_pointer |
| `payments` | `payment_eligibility_check` | `POST /v2/payments/eligibility` | read | — | json_pointer |
| `payments` | `payment_eligibility_check_v1` | `POST /v1/payments/eligibility` | read | — | json_pointer |
| `payments` | `payment_get` | `GET /v1/payments/{payment_id}` | read | — | json_pointer |
| `payments` | `payment_link_email_send` | `POST /v1/payments/{payment_id}/send-email` | write | — | json_pointer |
| `payments` | `payment_link_sms_send` | `POST /v1/payments/{payment_id}/send-sms` | write | — | json_pointer |
| `payments` | `payment_list` | `GET /v1/payments` | read | cursor_param | json_pointer |
| `payments` | `payment_order_create` | `POST /v1/payments/{payment_id}/orders` | write | — | json_pointer |
| `payments` | `payment_order_shipment_send` | `POST /v1/payments/{payment_external_id}/orders/{merchant_order_reference}/shipment` | write | — | json_pointer |
| `payments` | `payment_order_status_send` | `POST /v1/payments/{payment_external_id}/orders/{merchant_order_reference}/status` | write | — | json_pointer |
| `payments` | `payment_refund_create` | `POST /v1/payments/{payment_id}/refunds` | write | — | json_pointer |
| `payments` | `payment_update` | `POST /v1/payments/{payment_id}` | write | — | json_pointer |

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `POST /v2/orders/{order_id}/status` | dépréciée par sa page de référence (remplacée par l'envoi du statut d'une commande d'un paiement, payment_order_status_send) | réglages |

## Écarts depuis la génération précédente

Première génération (version `0.1.0`, spécification `1.0`).

## Points à relire

- [x] `auth` : moyens bearer : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai payment_list ; « qui suis-je » absent
- [x] `effects` : POST /v1/payments/eligibility : effet read imposé par les réglages ; POST /v2/payments/eligibility : effet read imposé par les réglages
- [x] `i18n` : clés lyxal_i18n connect.alma.name, connect.alma.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : payment_create.customer.addresses[].country : règle country_code_iso2 déduite du nom ; payment_create.payment.billing_address.country : règle country_code_iso2 déduite du nom ; payment_create.payment.shipping_address.country : règle country_code_iso2 déduite du nom ; payment_eligibility_check.billing_address.country : règle country_code_iso2 déduite du nom ; payment_eligibility_check.shipping_address.country : règle country_code_iso2 déduite du nom ; payment_update.customer.addresses[].country : règle country_code_iso2 déduite du nom
- [x] `license` : licence de la spécification : aucune licence déclarée par la référence : non recopiée dans le dépôt, lue pour les noms, chemins et schémas
- [x] `pagination` : payment_eligibility_check_v1 : liste sans pagination reconnue (none)
- [x] `polling` : déclencheurs polling proposés (opération de liste à réponse propre { items, cursor }, CONNECTORS.md §15) : payment_list (created_after)
- [x] `rate_limit` : débit non déclaré (documentation du service) et limites des réponses (4 Mio)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : payment_cancel, payment_capture_create, payment_create, payment_link_email_send, payment_link_sms_send, payment_order_create, payment_order_shipment_send, payment_order_status_send, payment_refund_create, payment_update
