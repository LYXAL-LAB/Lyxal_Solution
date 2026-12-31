# Couverture du connecteur `thefork`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : TheFork B2B API, version `1` (OpenAPI 3.0.3)
* Empreinte de la spécification : `sha256:49e7f6b802c5fbfbee8feb252335df8eb2eb532a1bcf44d557dd7839d888e648`
* Source : https://docs.thefork.io/B2B-API/introduction (pages de la référence lues le 2026-12-31 et réunies ; sans la méthode QUERY)
* Licence de la spécification : aucune : non recopiée dans le dépôt (empreinte dans coverage.md)
* Version du connecteur : `0.1.0`
* Opérations : 15 générées, 6 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `customers` | `customer_get` | `GET /manager/v1/customers/{id}` | read | — | json_pointer |
| `customers` | `customer_list` | `GET /manager/v1/customers` | read | page_number | json_pointer |
| `reservations` | `reservation_cancel` | `PATCH /manager/v1/reservations/{id}/cancel` | write | — | json_pointer |
| `reservations` | `reservation_create` | `POST /manager/v1/restaurants/{id}/reservations` | write | — | json_pointer |
| `reservations` | `reservation_get` | `GET /manager/v1/reservations/{id}` | read | — | json_pointer |
| `reservations` | `reservation_list` | `GET /manager/v1/reservations` | read | page_number | json_pointer |
| `reservations` | `reservation_update` | `PATCH /manager/v1/reservations/{id}` | write | — | json_pointer |
| `restaurants` | `availability_override` | `PUT /manager/v1/restaurants/{id}/availabilities/override` | write | — | json_pointer |
| `restaurants` | `available_date_list` | `GET /manager/v1/restaurants/{id}/availabilities` | read | — | json_pointer |
| `restaurants` | `offer_list` | `GET /manager/v1/restaurants/{id}/offers` | read | — | json_pointer |
| `restaurants` | `party_size_list` | `GET /manager/v1/restaurants/{id}/partySizes` | read | — | json_pointer |
| `restaurants` | `timeslot_list` | `GET /manager/v1/restaurants/{id}/timeslots` | read | — | json_pointer |
| `reviews` | `review_get` | `GET /manager/v1/reviews/{id}` | read | — | json_pointer |
| `reviews` | `review_list` | `GET /manager/v1/reviews` | read | page_number | json_pointer |
| `reviews` | `review_reply_set` | `PUT /manager/v1/reviews/{id}/reply` | write | — | json_pointer |

Écrites à la main et gardées : `reservation_changes`, `service_check`.

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `GET /manager/v1/restaurants/{id}/customers/phone/{phoneNumber}` | dépréciée ; mettrait un numéro de téléphone dans l'adresse | réglages |
| `PATCH /manager/v1/integrationStatus` | suivi d'installation réservé aux partenaires de téléphonie ; donne un accès durable au groupe | réglages |
| `POST /manager/v1/callCenter/callRecognitions` | réservée aux partenaires de téléphonie | réglages |
| `POST /pos/v1/create` | API des éditeurs de caisse, à clé propre : reçoit des secrets | réglages |
| `PUT /pos/v1/orders/{orderUuid}` | API des éditeurs de caisse, à clé propre | réglages |
| `PUT /pos/v1/{posUuid}/logo` | API des éditeurs de caisse, à clé propre | réglages |

## Écarts depuis la génération précédente

Version `0.1.1` (spécification `1`) : ajouts ou modifications compatibles.
* Modifiées : `customer_list`, `reservation_list`

## Points à relire

- [x] `auth` : moyens oauth2_client_credentials : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai service_check ; « qui suis-je » absent
- [x] `core` : règle manquante du Core (signalée au CTO, non ajoutée) : uuid en texte (la règle uuid du Core n'accepte qu'un UUID natif) : remplacé par regex
- [x] `i18n` : clés lyxal_i18n connect.thefork.name, connect.thefork.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : customer_list.limit : valeur par défaut 100 (réglages [inputs.defaults]) ; reservation_list.limit : valeur par défaut 100 (réglages [inputs.defaults])
- [x] `license` : licence de la spécification : aucune : non recopiée dans le dépôt (empreinte dans coverage.md)
- [x] `rate_limit` : débit non déclaré (documentation du service) et limites des réponses (4 Mio)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : availability_override, reservation_cancel, reservation_create, reservation_update, review_reply_set
