# Couverture du connecteur `beds24`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : API V2, version `3.0.0` (OpenAPI 3.0.0)
* Empreinte de la spécification : `sha256:722988b381b65b25bf0889180933599d6e5ad42682403697d7576dd01d6e0a9e`
* Source : https://api.beds24.com/v2/apiV2.yaml
* Licence de la spécification : aucune : non recopiée dans le dépôt (empreinte dans coverage.md, téléchargée le 2026-12-30), lue pour les noms, chemins et schémas
* Version du connecteur : `0.1.0`
* Opérations : 24 générées, 14 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `account` | `account_list` | `GET /accounts` | read | — | success_code |
| `bookings` | `booking_invoice_list` | `GET /bookings/invoices` | read | page_number | success_code |
| `bookings` | `booking_list` | `GET /bookings` | read | page_number | success_code |
| `bookings` | `booking_message_list` | `GET /bookings/messages` | read | page_number | success_code |
| `bookings` | `booking_message_mark` | `PATCH /bookings/messages` | write | — | success_code |
| `bookings` | `booking_message_save` | `POST /bookings/messages` | write | — | success_code |
| `bookings` | `booking_save` | `POST /bookings` | write | — | success_code |
| `channels` | `airbnb_listing_connect` | `POST /channels/airbnb` | write | — | success_code |
| `channels` | `airbnb_listing_list` | `GET /channels/airbnb/listings` | read | — | success_code |
| `channels` | `airbnb_review_list` | `GET /channels/airbnb/reviews` | read | — | success_code |
| `channels` | `airbnb_user_list` | `GET /channels/airbnb/users` | read | — | success_code |
| `channels` | `booking_com_report` | `POST /channels/booking` | write | — | success_code |
| `channels` | `booking_com_review_list` | `GET /channels/booking/reviews` | read | — | success_code |
| `inventory` | `availability_list` | `GET /inventory/rooms/availability` | read | page_number | success_code |
| `inventory` | `calendar_list` | `GET /inventory/rooms/calendar` | read | page_number | success_code |
| `inventory` | `calendar_update` | `POST /inventory/rooms/calendar` | write | — | success_code |
| `inventory` | `fixed_price_list` | `GET /inventory/fixedPrices` | read | page_number | success_code |
| `inventory` | `fixed_price_save` | `POST /inventory/fixedPrices` | write | — | success_code |
| `inventory` | `offer_list` | `GET /inventory/rooms/offers` | read | page_number | success_code |
| `inventory` | `unit_booking_list` | `GET /inventory/rooms/unitBookings` | read | page_number | success_code |
| `payments` | `stripe_charge_list` | `GET /channels/stripe/charges` | read | — | success_code |
| `payments` | `stripe_payment_method_list` | `GET /channels/stripe/paymentMethods` | read | — | success_code |
| `properties` | `property_list` | `GET /properties` | read | page_number | success_code |
| `properties` | `property_save` | `POST /properties` | write | — | success_code |

Écrites à la main et gardées : `account_whoami`, `booking_changes`.

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `DELETE /authentication/token` | reçoit le jeton d'actualisation ; il se révoque dans Beds24 | réglages |
| `DELETE /bookings` | suppression définitive de plusieurs réservations, résultat par élément ; annuler passe par booking_save (status = cancelled) | réglages |
| `DELETE /properties` | annoncée, pas encore servie (« Coming soon ») | réglages |
| `DELETE /properties/rooms` | annoncée, pas encore servie (« Coming soon ») | réglages |
| `GET /authentication/details` | adresses IP du nœud et de la liste blanche ; lu par account_whoami | réglages |
| `GET /authentication/setup` | échange du code d'invitation contre un jeton d'actualisation : un secret ne passe pas par une opération déclarée | réglages |
| `GET /authentication/token` | appel de connexion, tenu par lyxal_connect | réglages |
| `GET /channels/settings` | rend les adresses privées des calendriers iCal ; version alpha | réglages |
| `GET /organizations/users` | annoncée, pas encore servie (« Coming soon ») | réglages |
| `GET /properties/rooms` | annoncée, pas encore servie (« Coming soon ») ; logements rendus avec leur établissement (includeAllRooms) | réglages |
| `POST /accounts` | solde, menus et pages du tableau de bord ; version alpha | réglages |
| `POST /channels/settings` | réglages d'un canal de vente, formes multiples ; version alpha | réglages |
| `POST /channels/stripe` | une même requête admet le numéro et le code d'une carte bancaire ; actions en version alpha | réglages |
| `POST Webhooks - bookings` | forme de l'alerte envoyée par Beds24, pas une opération | réglages |

## Écarts depuis la génération précédente

Version `0.1.1` (spécification `3.0.0`) : ajouts ou modifications compatibles.
* Modifiées : `property_save`

## Points à relire

- [x] `auth` : moyens session, api_key_header : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai account_whoami ; « qui suis-je » account_whoami
- [x] `cases` : booking_save : entrées du cas fixées par les réglages (address, city, country, email, first_name, last_name, mobile, postcode, state) ; property_save : entrées du cas fixées par les réglages (country)
- [x] `i18n` : clés lyxal_i18n connect.beds24.name, connect.beds24.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : POST /bookings : liste ramenée à un seul élément par appel (réglages [inputs] single_root) ; POST /bookings : propriétés du corps non reprises (réglages [inputs.body_omitted]) : pcibookingToken, stripeToken ; POST /bookings/messages : liste ramenée à un seul élément par appel (réglages [inputs] single_root) ; POST /channels/airbnb : liste ramenée à un seul élément par appel (réglages [inputs] single_root) ; POST /channels/booking : liste ramenée à un seul élément par appel (réglages [inputs] single_root) ; POST /inventory/fixedPrices : liste ramenée à un seul élément par appel (réglages [inputs] single_root) ; POST /inventory/rooms/calendar : liste ramenée à un seul élément par appel (réglages [inputs] single_root) ; POST /properties : liste ramenée à un seul élément par appel (réglages [inputs] single_root) ; POST /properties : propriétés du corps non reprises (réglages [inputs.body_omitted]) : cardSettings, paymentGateways, webhooks ; booking_list.bookingTimeFrom : motif remplacé par les réglages ([inputs.patterns]) ; booking_list.bookingTimeTo : motif remplacé par les réglages ([inputs.patterns]) ; booking_list.modifiedFrom : motif remplacé par les réglages ([inputs.patterns]) ; booking_list.modifiedTo : motif remplacé par les réglages ([inputs.patterns]) ; property_save.country : règle country_code_iso2 déduite du nom ; property_save.currency : règle currency_code déduite du nom ; property_save.room_types[].offers[].allowCancellation : objet de plus de 4 niveaux, taille sérialisée bornée ; property_save.room_types[].offers[].minimumStay : objet de plus de 4 niveaux, taille sérialisée bornée ; property_save.room_types[].priceRules[].bookingPage : objet de plus de 4 niveaux, taille sérialisée bornée ; property_save.room_types[].priceRules[].channels : objet de plus de 4 niveaux, taille sérialisée bornée ; property_save.room_types[].priceRules[].priceFor : objet de plus de 4 niveaux, taille sérialisée bornée ; property_save.room_types[].priceRules[].priceLinking : objet de plus de 4 niveaux, taille sérialisée bornée ; property_save.room_types[].priceRules[].upsellItems[] : objet de plus de 4 niveaux, taille sérialisée bornée ; property_save.room_types[].priceRules[].voucherCodes[] : objet de plus de 4 niveaux, taille sérialisée bornée
- [x] `license` : licence de la spécification : aucune : non recopiée dans le dépôt (empreinte dans coverage.md, téléchargée le 2026-12-30), lue pour les noms, chemins et schémas
- [x] `output` : 1 succès dont la description ne dit pas le contenu, rendus tels quels sauf une page HTML (output.format any) : booking_message_mark ; account_list : réponse entière (pages, type à côté de data) ; airbnb_listing_list : réponse entière (pages, type à côté de data) ; airbnb_review_list : réponse entière (pages, type à côté de data) ; airbnb_user_list : réponse entière (pages, type à côté de data) ; booking_com_review_list : réponse entière (pages, type à côté de data) ; stripe_charge_list : réponse entière (pages, type à côté de data) ; stripe_payment_method_list : réponse entière (pages, type à côté de data)
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 1} (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs secrets retirés des réponses (output.redact) : pcibookingToken (1), stripeToken (1), webhooks (1)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : airbnb_listing_connect, booking_com_report, booking_message_save, booking_save, calendar_update, fixed_price_save, property_save
