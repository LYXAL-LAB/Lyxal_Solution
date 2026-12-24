# Couverture du connecteur `acuity`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Acuity Scheduling API (description minimale), version `2026-12-24` (OpenAPI 3.0.3)
* Empreinte de la spécification : `sha256:b393c5944e6aff8ea0100aac847dc4f7b2d1feb282aca722e7e2d72e9e69d9ad`
* Source : https://developers.acuityscheduling.com/reference (documentation publique lue le 2026-12-24 : description écrite d'après elle)
* Licence de la spécification : description écrite pour Lyxal d'après la documentation publique (faits seulement), sous la licence du crate
* Version du connecteur : `0.1.0`
* Opérations : 29 générées, 7 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `appointments` | `appointment_cancel` | `PUT /appointments/{appointment_id}/cancel` | write | — | json_pointer |
| `appointments` | `appointment_create` | `POST /appointments` | write | — | json_pointer |
| `appointments` | `appointment_get` | `GET /appointments/{appointment_id}` | read | — | json_pointer |
| `appointments` | `appointment_list` | `GET /appointments` | read | — | json_pointer |
| `appointments` | `appointment_payment_list` | `GET /appointments/{appointment_id}/payments` | read | — | json_pointer |
| `appointments` | `appointment_reschedule` | `PUT /appointments/{appointment_id}/reschedule` | write | — | json_pointer |
| `appointments` | `appointment_update` | `PUT /appointments/{appointment_id}` | write | — | json_pointer |
| `availability` | `available_class_list` | `GET /availability/classes` | read | — | json_pointer |
| `availability` | `available_date_list` | `GET /availability/dates` | read | — | json_pointer |
| `availability` | `available_time_check` | `POST /availability/check-times` | read | — | json_pointer |
| `availability` | `available_time_list` | `GET /availability/times` | read | — | json_pointer |
| `availability` | `block_create` | `POST /blocks` | write | — | json_pointer |
| `availability` | `block_delete` | `DELETE /blocks/{block_id}` | write | — | json_pointer |
| `availability` | `block_get` | `GET /blocks/{block_id}` | read | — | json_pointer |
| `availability` | `block_list` | `GET /blocks` | read | — | json_pointer |
| `clients` | `client_create` | `POST /clients` | write | — | json_pointer |
| `clients` | `client_delete` | `DELETE /clients` | write | — | json_pointer |
| `clients` | `client_list` | `GET /clients` | read | — | json_pointer |
| `clients` | `client_update` | `PUT /clients` | write | — | json_pointer |
| `sales` | `certificate_delete` | `DELETE /certificates/{certificate_id}` | write | — | json_pointer |
| `sales` | `certificate_list` | `GET /certificates` | read | — | json_pointer |
| `sales` | `order_get` | `GET /orders/{order_id}` | read | — | json_pointer |
| `sales` | `order_list` | `GET /orders` | read | — | json_pointer |
| `sales` | `product_list` | `GET /products` | read | — | json_pointer |
| `settings` | `appointment_addon_list` | `GET /appointment-addons` | read | — | json_pointer |
| `settings` | `appointment_type_list` | `GET /appointment-types` | read | — | json_pointer |
| `settings` | `calendar_list` | `GET /calendars` | read | — | json_pointer |
| `settings` | `form_list` | `GET /forms` | read | — | json_pointer |
| `settings` | `label_list` | `GET /labels` | read | — | json_pointer |

Écrites à la main et gardées : `user_whoami`.

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `DELETE /webhooks/{webhook_id}` | webhooks tenus dans Acuity, hors du connecteur | réglages |
| `GET /certificates/check` | le code de forfait ou de bon d'achat est l'entrée exigée | réglages |
| `GET /me` | écrite à la main (user_whoami) : seuls l'identifiant et l'adresse du compte sont rendus | réglages |
| `GET /meta` | réglages techniques d'Acuity (réseaux d'où partent les webhooks), sans donnée du compte | réglages |
| `GET /webhooks` | adresses de rappel des points d'arrivée, qui portent leur clé | réglages |
| `POST /certificates` | rend un code de forfait ou de bon d'achat à valeur d'usage, tout l'objet de l'opération | réglages |
| `POST /webhooks` | reçoit l'adresse de rappel d'un point d'arrivée, qui porte sa clé : le webhook se crée dans Acuity | réglages |

## Écarts depuis la génération précédente

Première génération (version `0.1.0`, spécification `2026-12-24`).

## Points à relire

- [x] `auth` : moyens basic, oauth2_code : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai user_whoami ; « qui suis-je » user_whoami
- [x] `cases` : appointment_update : entrées du cas fixées par les réglages (admin, appointment_id, fields, labels, no_email, notes, phone) ; available_time_list : entrées du cas fixées par les réglages (addon_ids, appointment_type_id, date, ignore_appointment_ids)
- [x] `effects` : POST /availability/check-times : effet read imposé par les réglages
- [x] `i18n` : clés lyxal_i18n connect.acuity.name, connect.acuity.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : appointment_cancel.cancel_note : longueur admise 200000 (réglages [inputs.text_lengths]) ; appointment_create.fields[].value : longueur admise 200000 (réglages [inputs.text_lengths]) ; appointment_create.notes : longueur admise 200000 (réglages [inputs.text_lengths]) ; appointment_update.fields[].value : longueur admise 200000 (réglages [inputs.text_lengths]) ; appointment_update.notes : longueur admise 200000 (réglages [inputs.text_lengths]) ; block_create.notes : longueur admise 200000 (réglages [inputs.text_lengths]) ; client_create.notes : longueur admise 200000 (réglages [inputs.text_lengths]) ; client_update.notes : longueur admise 200000 (réglages [inputs.text_lengths])
- [x] `license` : licence de la spécification : description écrite pour Lyxal d'après la documentation publique (faits seulement), sous la licence du crate
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 10} (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs secrets retirés des réponses (output.redact) : certificate (7), confirmationPage (6), location (7)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : appointment_cancel, block_delete, certificate_delete, client_delete
