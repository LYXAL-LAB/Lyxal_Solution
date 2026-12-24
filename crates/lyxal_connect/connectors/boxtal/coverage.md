# Couverture du connecteur `boxtal`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : API v3, version `3.1.0` (OpenAPI 3.0.1)
* Empreinte de la spécification : `sha256:5b641e57a9dca5ae560da98a53d52acaad5ffc3550292124c7810d509b71e760`
* Source : https://developer.boxtal.com/fr/fr/api-v3 (description « API v3 » 3.1.0 lue dans la réponse de https://private-gateway.boxtal.com/cms/open-api-specification?slug=api-v3 que charge la page, extraite le 2026-12-23 ; non recopiée)
* Licence de la spécification : aucune licence déclarée par la description : non recopiée dans le dépôt, lue pour les noms, chemins et schémas
* Version du connecteur : `0.1.0`
* Opérations : 7 générées, 7 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `parcel_points` | `parcel_point_list_by_network` | `GET /shipping/v3.2/parcel-point-by-network` | read | — | json_pointer |
| `parcel_points` | `parcel_point_list_by_offer` | `GET /shipping/v3.2/parcel-point-by-shipping-offer` | read | — | json_pointer |
| `shipping_orders` | `content_category_list` | `GET /shipping/v3.1/content-category` | read | — | json_pointer |
| `shipping_orders` | `shipping_order_cancel` | `DELETE /shipping/v3.1/shipping-order/{id}` | write | — | json_pointer |
| `shipping_orders` | `shipping_order_create` | `POST /shipping/v3.1/shipping-order` | write | — | json_pointer |
| `shipping_orders` | `shipping_order_get` | `GET /shipping/v3.1/shipping-order/{id}` | read | — | json_pointer |
| `shipping_orders` | `shipping_order_tracking_list` | `GET /shipping/v3.1/shipping-order/{id}/tracking` | read | — | json_pointer |

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `DELETE /shipping/v3.1/subscription/{id}` | souscription aux webhooks : cycle de vie tenu en Rust à venir (ROADMAP), jamais par une opération seule | réglages |
| `GET /shipping/v3.1/parcel-point` | dépréciée par la spécification | automatique |
| `GET /shipping/v3.1/shipping-order/{id}/shipping-document` | adresse signée à durée courte, seul contenu utile de la réponse : un secret ne passe jamais par une opération déclarée (téléchargement ou téléversement par Rust à venir) | réglages |
| `GET /shipping/v3.1/subscription` | rend la clé de validation des webhooks de chaque souscription (webhookSecret) : jamais par la sortie d'une opération | réglages |
| `POST /iam/account-app/token` | la réponse porte un jeton d'accès (une opération ne rend jamais de secret) ; la connexion s'authentifie en Basic | réglages |
| `POST /shipping/v3.1/subscription` | clé de validation des webhooks en entrée et en sortie (webhookSecret) : abonnement tenu en Rust à venir (ROADMAP) | réglages |
| `PUT /shipping/v3.1/subscription/{id}` | clé de validation des webhooks en entrée et en sortie (webhookSecret) : abonnement tenu en Rust à venir (ROADMAP) | réglages |

## Écarts depuis la génération précédente

Première génération (version `0.1.0`, spécification `3.1.0`).

## Points à relire

- [x] `auth` : moyens basic : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai content_category_list ; « qui suis-je » absent
- [x] `cases` : parcel_point_list_by_network : exemple du paramètre number contraire à son schéma, écarté ; parcel_point_list_by_network : exemple du paramètre postalCode contraire à son schéma, écarté ; parcel_point_list_by_offer : exemple du paramètre number contraire à son schéma, écarté ; parcel_point_list_by_offer : exemple du paramètre postalCode contraire à son schéma, écarté
- [x] `excluded` : exclusions automatiques à confirmer (ou opérations à écrire à la main) : GET /shipping/v3.1/parcel-point
- [x] `i18n` : clés lyxal_i18n connect.boxtal.name, connect.boxtal.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : shipping_order_create.shipment.customsDeclaration.articles[].unitValue : objet de plus de 4 niveaux, taille sérialisée bornée
- [x] `license` : licence de la spécification : aucune licence déclarée par la description : non recopiée dans le dépôt, lue pour les noms, chemins et schémas
- [x] `pagination` : content_category_list : liste sans pagination reconnue (none) ; parcel_point_list_by_network : liste sans pagination reconnue (none) ; parcel_point_list_by_offer : liste sans pagination reconnue (none) ; shipping_order_tracking_list : liste sans pagination reconnue (none)
- [x] `rate_limit` : débit non déclaré (documentation du service) et limites des réponses (4 Mio)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : shipping_order_cancel, shipping_order_create
- [x] `webhooks` : webhooks lus (vérification, poignée de main et cycle de vie à écrire à la main, CONNECTORS.md §14) : rappel Génération de document, rappel Notification de suivi
