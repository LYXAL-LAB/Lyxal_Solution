# Couverture du connecteur `baserow`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Baserow API spec (extrait), version `3.0.2` (OpenAPI 3.0.3)
* Empreinte de la spécification : `sha256:40a8506b81f72806becad3983f056ee212202a5333b3c0fa742350f09ac1c7c4`
* Source : https://api.baserow.io/api/schema.json
* Licence de la spécification : MIT (déclarée par la description et par le dépôt baserow/baserow ; specs/baserow/LICENSE) : extrait recopié
* Version du connecteur : `0.1.0`
* Opérations : 11 générées, 6 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `rows` | `row_create` | `POST /api/database/rows/table/{table_id}/` | write | — | json_pointer |
| `rows` | `row_create_many` | `POST /api/database/rows/table/{table_id}/batch/` | write | — | json_pointer |
| `rows` | `row_delete` | `DELETE /api/database/rows/table/{table_id}/{row_id}/` | write | — | json_pointer |
| `rows` | `row_delete_many` | `POST /api/database/rows/table/{table_id}/batch-delete/` | write | — | json_pointer |
| `rows` | `row_get` | `GET /api/database/rows/table/{table_id}/{row_id}/` | read | — | json_pointer |
| `rows` | `row_list` | `GET /api/database/rows/table/{table_id}/` | read | page_number | json_pointer |
| `rows` | `row_move` | `PATCH /api/database/rows/table/{table_id}/{row_id}/move/` | write | — | json_pointer |
| `rows` | `row_update` | `PATCH /api/database/rows/table/{table_id}/{row_id}/` | write | — | json_pointer |
| `rows` | `row_update_many` | `PATCH /api/database/rows/table/{table_id}/batch/` | write | — | json_pointer |
| `tables` | `field_list` | `GET /api/database/fields/table/{table_id}/` | read | — | json_pointer |
| `tables` | `table_list` | `GET /api/database/tables/all-tables/` | read | — | json_pointer |

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `GET /api/database/rows/names/` | nom du paramètre composé de l'identifiant de la table (table__<id>) : row_get rend la ligne | réglages |
| `GET /api/database/tokens/check/` | vérification du jeton, sans autre renseignement : table_list sert d'essai | réglages |
| `POST /api/database/fields/password-authentication/` | reçoit un mot de passe | réglages |
| `POST /api/database/fields/table/{table_id}/` | structure de la table : à modifier dans Baserow | réglages |
| `POST /api/user-files/upload-file/` | envoi de fichier en multipart/form-data | réglages |
| `POST /api/user-files/upload-via-url/` | reçoit l'adresse d'un fichier (souvent signée) | réglages |

## Écarts depuis la génération précédente

Première génération (version `0.1.0`, spécification `3.0.2`).

## Points à relire

- [x] `auth` : moyens bearer : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai table_list ; « qui suis-je » absent
- [x] `cases` : row_create : entrées du cas fixées par les réglages (body, table_id) ; row_create_many : entrées du cas fixées par les réglages (items, table_id) ; row_list : entrées du cas fixées par les réglages (filters, size, table_id) ; row_update : entrées du cas fixées par les réglages (body, row_id, table_id) ; row_update_many : entrées du cas fixées par les réglages (items, table_id)
- [x] `i18n` : clés lyxal_i18n connect.baserow.name, connect.baserow.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : paramètre include_metadata non repris (réglages [inputs] query_omitted) ; paramètre send_webhook_events non repris (réglages [inputs] query_omitted) ; paramètre view non repris (réglages [inputs] query_omitted) ; row_list.size : valeur par défaut 100 (réglages [inputs.defaults])
- [x] `license` : licence de la spécification : MIT (déclarée par la description et par le dépôt baserow/baserow ; specs/baserow/LICENSE) : extrait recopié
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 5} (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs secrets retirés des réponses (output.redact) : /*/*/*/thumbnails (4), /*/*/*/url (4), /*/*/thumbnails (4), /*/*/url (4), /items/*/*/*/*/thumbnails (2), /items/*/*/*/*/url (2), /items/*/*/*/thumbnails (2), /items/*/*/*/url (2), /results/*/*/*/*/thumbnails (1), /results/*/*/*/*/url (1), /results/*/*/*/thumbnails (1), /results/*/*/*/url (1)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : row_delete, row_delete_many, row_update_many
