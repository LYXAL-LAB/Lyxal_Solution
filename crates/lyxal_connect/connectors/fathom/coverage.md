# Couverture du connecteur `fathom`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Fathom External API, version `1.0.0` (OpenAPI 3.1.1)
* Empreinte de la spécification : `sha256:acb2fb1e3af8c8d5223911a44078ac2d3cb08a69c802f43843edebbe8b948735`
* Source : non notée
* Licence de la spécification : aucune licence déclarée : non recopiée dans le dépôt, lue pour les noms, chemins et schémas
* Version du connecteur : `0.1.0`
* Opérations : 8 générées, 3 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `meetings` | `meeting_list` | `GET /meetings` | read | cursor_param | http_status |
| `meetings` | `meeting_type_list` | `GET /meeting_types` | read | cursor_param | http_status |
| `recordings` | `recording_summary_get` | `GET /recordings/{recording_id}/summary` | read | — | http_status |
| `recordings` | `recording_transcript_get` | `GET /recordings/{recording_id}/transcript` | read | — | http_status |
| `teams` | `team_list` | `GET /teams` | read | cursor_param | http_status |
| `teams` | `team_member_list` | `GET /team_members` | read | cursor_param | http_status |
| `teams` | `user_list` | `GET /users` | read | cursor_param | http_status |
| `webhooks` | `webhook_delete` | `DELETE /webhooks/{id}` | write | — | http_status |

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `GET /recordings/{recording_id}/downloads/{download_id}` | rend les adresses signées de la vidéo et du son | réglages |
| `POST /recordings/{recording_id}/download` | prépare un fichier rendu par une adresse signée | réglages |
| `POST /webhooks` | rend le secret de signature du webhook : à créer dans les réglages de Fathom, puis à saisir au point d'arrivée | réglages |

## Écarts depuis la génération précédente

Première génération (version `0.1.0`, spécification `1.0.0`).

## Points à relire

- [x] `auth` : moyens api_key_header : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai team_list ; « qui suis-je » absent
- [x] `cases` : textes d'exemple remplacés par des textes fictifs ([cases.replace]) : 5
- [x] `i18n` : clés lyxal_i18n connect.fathom.name, connect.fathom.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : paramètre destination_url non repris (réglages [inputs] query_omitted)
- [x] `license` : licence de la spécification : aucune licence déclarée : non recopiée dans le dépôt, lue pour les noms, chemins et schémas
- [x] `polling` : déclencheurs polling proposés (opération de liste à réponse propre { items, cursor }, CONNECTORS.md §15) : meeting_list (created_after)
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 1} (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs secrets retirés des réponses (output.redact) : meeting_url (1), share_url (1)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : webhook_delete
- [x] `webhooks` : webhooks lus (vérification, poignée de main et cycle de vie à écrire à la main, CONNECTORS.md §14) : newMeeting
