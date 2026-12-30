# Couverture du connecteur `payplug`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : PayPlug API (description écrite pour le connecteur), version `2019-08-06` (OpenAPI 3.1.0)
* Empreinte de la spécification : `sha256:b4d4008ce8dd714aeb12afd25e0a0d12982de0f6462b1fc3e958879b41398ee7`
* Source : https://docs.payplug.com/api/apiref.html (documentation publique lue le 2026-12-29 : description écrite d'après elle)
* Licence de la spécification : description écrite pour Lyxal d'après la documentation publique (faits seulement), sous la licence du crate
* Version du connecteur : `0.1.0`
* Opérations : 11 générées, 2 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `installment_plans` | `installment_plan_create` | `POST /v1/installment_plans` | write | — | http_status |
| `installment_plans` | `installment_plan_get` | `GET /v1/installment_plans/{installment_plan_id}` | read | — | http_status |
| `installment_plans` | `oney_simulation_get` | `POST /v1/oney_payment_simulations` | read | — | http_status |
| `payments` | `card_delete` | `DELETE /v1/cards/{card_id}` | write | — | http_status |
| `payments` | `payment_create` | `POST /v1/payments` | write | — | http_status |
| `payments` | `payment_get` | `GET /v1/payments/{payment_id}` | read | — | http_status |
| `payments` | `payment_list` | `GET /v1/payments` | read | page_number | http_status |
| `payments` | `payment_update` | `PATCH /v1/payments/{payment_id}` | write | — | http_status |
| `payments` | `refund_create` | `POST /v1/payments/{payment_id}/refunds` | write | — | http_status |
| `payments` | `refund_get` | `GET /v1/payments/{payment_id}/refunds/{refund_id}` | read | — | http_status |
| `payments` | `refund_list` | `GET /v1/payments/{payment_id}/refunds` | read | page_number | http_status |

Écrites à la main et gardées : `installment_plan_abort`, `payment_abort`, `payment_capture`, `payment_changes`, `service_check`.

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `GET /v1/accounting_reports/{accounting_report_id}` | rend l'adresse temporaire du relevé, lisible sans authentification | réglages |
| `POST /v1/accounting_reports` | le relevé ne se lit que par une adresse de téléchargement temporaire et sans authentification, jamais rendue | réglages |

## Écarts depuis la génération précédente

Première génération (version `0.1.0`, spécification `2019-08-06`).

## Points à relire

- [x] `auth` : moyens bearer : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai service_check ; « qui suis-je » absent
- [x] `effects` : POST /v1/oney_payment_simulations : effet read imposé par les réglages
- [x] `i18n` : clés lyxal_i18n connect.payplug.name, connect.payplug.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : installment_plan_create.billing.country : règle country_code_iso2 déduite du nom ; installment_plan_create.metadata : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; installment_plan_create.shipping.country : règle country_code_iso2 déduite du nom ; payment_create.billing.country : règle country_code_iso2 déduite du nom ; payment_create.metadata : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; payment_create.shipping.country : règle country_code_iso2 déduite du nom ; payment_update.metadata : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; refund_create.metadata : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects)
- [x] `license` : licence de la spécification : description écrite pour Lyxal d'après la documentation publique (faits seulement), sous la licence du crate
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 5} (documentation du service) et limites des réponses (4 Mio)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : card_delete, installment_plan_create, payment_create, payment_update, refund_create
