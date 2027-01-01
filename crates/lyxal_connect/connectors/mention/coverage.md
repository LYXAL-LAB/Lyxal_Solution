# Couverture du connecteur `mention`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Mention, version `1.21` (OpenAPI 3.0.3)
* Empreinte de la spécification : `sha256:bb0dce3396ae19f18fd999a406823efde91711213893c5e188333644d4ca58ce`
* Source : https://dev.mention.com/current/ (pages de référence lues le 2027-01-01, version 1.21 du journal des changements)
* Licence de la spécification : aucune : non recopiée dans le dépôt (empreinte dans coverage.md)
* Version du connecteur : `0.1.0`
* Opérations : 33 générées, 0 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `account` | `account_get` | `GET /api/accounts/{account_id}` | read | — | http_status |
| `account` | `account_me_get` | `GET /api/accounts/me` | read | — | http_status |
| `account` | `account_update` | `PUT /api/accounts/{account_id}` | write | — | http_status |
| `account` | `app_data_get` | `GET /api/app/data` | read | — | http_status |
| `account` | `stats_get` | `GET /api/accounts/{account_id}/stats` | read | — | http_status |
| `alerts` | `alert_create` | `POST /api/accounts/{account_id}/alerts` | write | — | http_status |
| `alerts` | `alert_get` | `GET /api/accounts/{account_id}/alerts/{alert_id}` | read | — | http_status |
| `alerts` | `alert_list` | `GET /api/accounts/{account_id}/alerts` | read | next_url | http_status |
| `alerts` | `alert_pause` | `POST /api/accounts/{account_id}/alerts/{alert_id}/pause` | write | — | http_status |
| `alerts` | `alert_preference_get` | `GET /api/accounts/{account_id}/alerts/{alert_id}/preferences` | read | — | http_status |
| `alerts` | `alert_preference_update` | `PUT /api/accounts/{account_id}/alerts/{alert_id}/preferences` | write | — | http_status |
| `alerts` | `alert_resume` | `POST /api/accounts/{account_id}/alerts/{alert_id}/unpause` | write | — | http_status |
| `alerts` | `alert_update` | `PUT /api/accounts/{account_id}/alerts/{alert_id}` | write | — | http_status |
| `alerts` | `author_list` | `GET /api/accounts/{account_id}/alerts/{alert_id}/authors` | read | — | http_status |
| `alerts` | `share_create` | `POST /api/accounts/{account_id}/alerts/{alert_id}/shares` | write | — | http_status |
| `alerts` | `share_delete` | `DELETE /api/accounts/{account_id}/alerts/{alert_id}/shares/{share_id}` | write | — | http_status |
| `alerts` | `share_get` | `GET /api/accounts/{account_id}/alerts/{alert_id}/shares/{share_id}` | read | — | http_status |
| `alerts` | `share_list` | `GET /api/accounts/{account_id}/alerts/{alert_id}/shares` | read | — | http_status |
| `alerts` | `share_update` | `PUT /api/accounts/{account_id}/alerts/{alert_id}/shares/{share_id}` | write | — | http_status |
| `alerts` | `tag_create` | `POST /api/accounts/{account_id}/alerts/{alert_id}/tags` | write | — | http_status |
| `alerts` | `tag_delete` | `DELETE /api/accounts/{account_id}/alerts/{alert_id}/tag/{tag_id}` | write | — | http_status |
| `alerts` | `tag_list` | `GET /api/accounts/{account_id}/alerts/{alert_id}/tags` | read | — | http_status |
| `alerts` | `tag_update` | `PUT /api/accounts/{account_id}/alerts/{alert_id}/tags/{tag_id}` | write | — | http_status |
| `mentions` | `mention_child_list` | `GET /api/accounts/{account_id}/alerts/{alert_id}/mentions/{mention_id}/children` | read | next_url | http_status |
| `mentions` | `mention_get` | `GET /api/accounts/{account_id}/alerts/{alert_id}/mentions/{mention_id}` | read | — | http_status |
| `mentions` | `mention_list` | `GET /api/accounts/{account_id}/alerts/{alert_id}/mentions` | read | next_url | http_status |
| `mentions` | `mention_read_all` | `POST /api/accounts/{account_id}/alerts/{alert_id}/mentions/markallread` | write | — | http_status |
| `mentions` | `mention_update` | `PUT /api/accounts/{account_id}/alerts/{alert_id}/mentions/{mention_id}` | write | — | http_status |
| `mentions` | `task_create` | `POST /api/accounts/{account_id}/alerts/{alert_id}/mentions/{mention_id}/tasks` | write | — | http_status |
| `mentions` | `task_delete` | `DELETE /api/accounts/{account_id}/alerts/{alert_id}/mentions/{mention_id}/tasks/{task_id}` | write | — | http_status |
| `mentions` | `task_get` | `GET /api/accounts/{account_id}/alerts/{alert_id}/mentions/{mention_id}/tasks/{task_id}` | read | — | http_status |
| `mentions` | `task_list` | `GET /api/accounts/{account_id}/alerts/{alert_id}/tasks` | read | next_url | http_status |
| `mentions` | `task_update` | `PUT /api/accounts/{account_id}/alerts/{alert_id}/mentions/{mention_id}/tasks/{task_id}` | write | — | http_status |

Écrites à la main et gardées : `account_whoami`, `mention_changes`.

## Opérations exclues

Aucune.

## Écarts depuis la génération précédente

Première génération (version `0.1.0`, spécification `1.21`).

## Points à relire

- [x] `auth` : moyens bearer, oauth2_code : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai account_whoami ; « qui suis-je » account_whoami
- [x] `i18n` : clés lyxal_i18n connect.mention.name, connect.mention.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `license` : licence de la spécification : aucune : non recopiée dans le dépôt (empreinte dans coverage.md)
- [x] `output` : 7 succès dont la description ne dit pas le contenu, rendus tels quels sauf une page HTML (output.format any) : account_update, alert_pause, alert_resume, mention_read_all, share_delete, tag_delete, task_delete
- [x] `pagination` : author_list : liste sans pagination reconnue (none) ; share_list : liste sans pagination reconnue (none) ; tag_list : liste sans pagination reconnue (none)
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 2} (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs secrets retirés des réponses (output.redact) : clickable_url (5)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : alert_create, share_delete, tag_delete, task_delete
