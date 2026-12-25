# Couverture du connecteur `test_discovery`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Agenda API (essai), version `20261201` (Google Discovery agenda:v1)
* Empreinte de la spécification : `sha256:e3af4bfc7c3d40379bf64e41a4bad6702a2a6fd2ff720c546a5c53ea61578605`
* Source : crates/lyxal_connect/tests/fixtures/discovery/test_discovery.json (écrit pour les essais)
* Licence de la spécification : écrit pour Lyxal (essais), MIT OR Apache-2.0
* Version du connecteur : `0.1.0`
* Opérations : 9 générées, 2 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `calendar` | `calendar_event_delete` | `DELETE /agenda/v1/calendars/{calendarId}/events/{eventId}` | write | — | google |
| `calendar` | `calendar_event_get` | `GET /agenda/v1/calendars/{calendarId}/events/{eventId}` | read | — | google |
| `calendar` | `calendar_event_insert` | `POST /agenda/v1/calendars/{calendarId}/events` | write | — | google |
| `calendar` | `calendar_event_list` | `GET /agenda/v1/calendars/{calendarId}/events` | read | page_token | google |
| `calendar` | `calendar_event_patch` | `PATCH /agenda/v1/calendars/{calendarId}/events/{eventId}` | write | — | google |
| `calendar` | `calendar_get` | `GET /agenda/v1/calendars/{calendarId}` | read | — | google |
| `calendar` | `calendar_insert` | `POST /agenda/v1/calendars` | write | — | google |
| `calendar` | `calendar_list` | `GET /agenda/v1/calendars` | read | page_token | google |
| `operations` | `operation_get` | `GET /agenda/v1/operations/{operationsId}` | read | — | google |

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `POST /agenda/v1/calendars/{calendarId}/clear` | dépréciée par la spécification | automatique |
| `POST /agenda/v1/{name}:cancel` | chemin à expansion réservée {+…} sans flatPath : fonction propre à écrire | automatique |

## Écarts depuis la génération précédente

Version `0.1.0` (spécification `20261201`) : ajouts ou modifications compatibles.
* Modifiées : `calendar_event_list`, `calendar_list`

## Points à relire

- [x] `auth` : Discovery ne donne pas les adresses d'autorisation ni de jeton : moyens à écrire dans [auth] entries ; moyens bearer, oauth2_code : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai calendar_list ; « qui suis-je » absent
- [x] `excluded` : exclusions automatiques à confirmer (ou opérations à écrire à la main) : POST /agenda/v1/calendars/{calendarId}/clear, POST /agenda/v1/{name}:cancel
- [x] `i18n` : clés lyxal_i18n connect.test_discovery.name, connect.test_discovery.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : envoi ou téléchargement de fichier (mediaUpload, supportsMediaDownload) non repris, seules les métadonnées le sont : agenda.calendars.events.insert ; paramètres communs de Google (alt, fields, prettyPrint, quotaUser) non repris
- [x] `license` : licence de la spécification : écrit pour Lyxal (essais), MIT OR Apache-2.0
- [x] `paths` : chemins à expansion réservée {+…} remplacés par flatPath (paramètres de chemin ajoutés) : agenda.operations.get
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 10} (documentation du service) et limites des réponses (4 Mio)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : calendar_event_delete
