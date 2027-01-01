# Couverture du connecteur `avis_verifies`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Verified Reviews API, version `2.0.0` (OpenAPI 3.1.1)
* Empreinte de la spécification : `sha256:d7d95b73a84698edb086591dafeb2385f77534fbff4e9e0a0990c0d347e4a6ae`
* Source : https://developers.skeepers.io/ (fichier verified-reviews-api.yaml du portail, version 2.0.0, lue le 2027-01-01)
* Licence de la spécification : aucune : non recopiée dans le dépôt (empreinte dans coverage.md)
* Version du connecteur : `0.1.0`
* Opérations : 6 générées, 0 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `brand` | `brand_rating_list` | `GET /v2/published/brands` | read | link_header | json_pointer |
| `brand` | `brand_review_list` | `GET /v2/published/brands/reviews` | read | link_header | json_pointer |
| `products` | `product_list` | `GET /v2/published/products` | read | link_header | json_pointer |
| `products` | `product_rating_list` | `GET /v2/published/products/ratings` | read | link_header | json_pointer |
| `products` | `product_review_list` | `GET /v2/published/products/reviews` | read | link_header | json_pointer |
| `purchases` | `purchase_send` | `POST /v2/purchase-events/bulk` | write | — | success_code |

Écrites à la main et gardées : `brand_review_changes`, `product_review_changes`.

## Opérations exclues

Aucune.

## Écarts depuis la génération précédente

Première génération (version `0.1.0`, spécification `2.0.0`).

## Points à relire

- [x] `auth` : moyens oauth2_client_credentials : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai brand_rating_list ; « qui suis-je » absent
- [x] `cases` : textes d'exemple remplacés par des textes fictifs ([cases.replace]) : 1
- [x] `core` : règle manquante du Core (signalée au CTO, non ajoutée) : uuid en texte (la règle uuid du Core n'accepte qu'un UUID natif) : remplacé par regex
- [x] `i18n` : clés lyxal_i18n connect.avis_verifies.name, connect.avis_verifies.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : POST /v2/purchase-events/bulk : liste ramenée à un seul élément par appel (réglages [inputs] single_root) ; purchase_send : paramètre de chemin website_id absent du chemin, non repris
- [x] `license` : licence de la spécification : aucune : non recopiée dans le dépôt (empreinte dans coverage.md)
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 1} (documentation du service) et limites des réponses (4 Mio)
- [x] `scopes` : GET /v2/published/brands : 3 exigences alternatives, portées communes seules exigées ; GET /v2/published/brands/reviews : 3 exigences alternatives, portées communes seules exigées ; GET /v2/published/products : 3 exigences alternatives, portées communes seules exigées ; GET /v2/published/products/ratings : 3 exigences alternatives, portées communes seules exigées ; GET /v2/published/products/reviews : 3 exigences alternatives, portées communes seules exigées ; POST /v2/purchase-events/bulk : 2 exigences alternatives, portées communes seules exigées ; moyen oauth2_client_credentials : 5 portées offertes à l'autorisation (offered_scopes), exigées par aucune opération
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : purchase_send
