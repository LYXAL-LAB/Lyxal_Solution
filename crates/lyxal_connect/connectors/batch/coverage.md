# Couverture du connecteur `batch`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Batch - REST API, version `2.14` (OpenAPI 3.1.0)
* Empreinte de la spécification : `sha256:c0128920e551bf110b2894a5fddae855eb694cd51a8d3cf5db3ea3ff83a15499`
* Source : https://doc.batch.com/developer/api/cep (description OpenAPI 2.14, lue le 2026-12-31)
* Licence de la spécification : aucune : non recopiée dans le dépôt (empreinte dans coverage.md)
* Version du connecteur : `0.1.0`
* Opérations : 28 générées, 2 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `audiences` | `audience_create` | `POST /audiences/create` | write | — | json_pointer |
| `audiences` | `audience_get` | `GET /audiences/view` | read | — | json_pointer |
| `audiences` | `audience_list` | `GET /audiences/list` | read | cursor_param | json_pointer |
| `audiences` | `audience_remove` | `POST /audiences/remove` | write | — | json_pointer |
| `audiences` | `audience_replace` | `POST /audiences/replace` | write | — | json_pointer |
| `audiences` | `audience_update` | `POST /audiences/update` | write | — | json_pointer |
| `business_events` | `business_event_send` | `POST /projects/business-events` | write | — | json_pointer |
| `campaigns` | `campaign_create` | `POST /campaigns/create` | write | — | json_pointer |
| `campaigns` | `campaign_delete` | `POST /campaigns/delete` | write | — | json_pointer |
| `campaigns` | `campaign_update` | `POST /campaigns/update` | write | — | json_pointer |
| `catalogs` | `catalog_create` | `POST /catalogs/create` | write | — | json_pointer |
| `catalogs` | `catalog_get` | `GET /catalogs/view` | read | — | json_pointer |
| `catalogs` | `catalog_item_update` | `POST /catalogs/items/edit` | write | — | json_pointer |
| `catalogs` | `catalog_list` | `GET /catalogs/list` | read | cursor_param | json_pointer |
| `catalogs` | `catalog_remove` | `POST /catalogs/remove` | write | — | json_pointer |
| `catalogs` | `catalog_replace_cancel` | `POST /catalogs/replace/cancel` | write | — | json_pointer |
| `catalogs` | `catalog_replace_complete` | `POST /catalogs/replace/complete` | write | — | json_pointer |
| `catalogs` | `catalog_replace_item_add` | `POST /catalogs/replace/items` | write | — | json_pointer |
| `catalogs` | `catalog_replace_start` | `POST /catalogs/replace/start` | write | — | json_pointer |
| `catalogs` | `catalog_update` | `POST /catalogs/update` | write | — | json_pointer |
| `exports` | `export_get` | `GET /exports/view` | read | — | json_pointer |
| `exports` | `export_list` | `GET /exports/list` | read | cursor_param | json_pointer |
| `orchestrations` | `orchestration_get` | `GET /orchestrations/view` | read | — | json_pointer |
| `orchestrations` | `orchestration_list` | `GET /orchestrations/list` | read | cursor_param | json_pointer |
| `orchestrations` | `orchestration_statistics_get` | `GET /orchestrations/stats` | read | — | json_pointer |
| `profiles` | `profile_export` | `POST /profiles/export` | write | — | json_pointer |
| `profiles` | `profile_update` | `POST /profiles/update` | write | — | json_pointer |
| `segments` | `segment_list` | `GET /segments/list` | read | cursor_param | json_pointer |

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `GET /exports/download` | fichier servi par une redirection vers un hôte non documenté : fichiers à prendre depuis Batch | réglages |
| `POST /profiles/mass-update` | lot de 10 000 profiles aux refus rendus dans un succès : profile_update, un profil à la fois | réglages |

## Écarts depuis la génération précédente

Première génération (version `0.1.0`, spécification `2.14`).

## Points à relire

- [x] `auth` : moyens composite_key : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai segment_list ; « qui suis-je » absent
- [x] `cases` : textes d'exemple remplacés par des textes fictifs ([cases.replace]) : 2
- [x] `i18n` : clés lyxal_i18n connect.batch.name, connect.batch.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : POST /profiles/update : liste ramenée à un seul élément par appel (réglages [inputs] single_root) ; campaign_create.messages[].html : longueur admise 1000000 (réglages [inputs.text_lengths]) ; campaign_create.messages[].languages[].android : objet de plus de 4 niveaux, taille sérialisée bornée ; campaign_create.messages[].languages[].html : longueur admise 1000000 (réglages [inputs.text_lengths]) ; campaign_create.messages[].languages[].ios : objet de plus de 4 niveaux, taille sérialisée bornée ; campaign_create.messages[].languages[].media : objet de plus de 4 niveaux, taille sérialisée bornée ; campaign_create.messages[].languages[].reply_to : objet de plus de 4 niveaux, taille sérialisée bornée ; campaign_create.messages[].languages[].web : objet de plus de 4 niveaux, taille sérialisée bornée ; campaign_update.campaign.messages[].android.collapse_key : objet de plus de 4 niveaux, taille sérialisée bornée ; campaign_update.campaign.messages[].android.media : objet de plus de 4 niveaux, taille sérialisée bornée ; campaign_update.campaign.messages[].html : longueur admise 1000000 (réglages [inputs.text_lengths]) ; campaign_update.campaign.messages[].languages[] : objet de plus de 4 niveaux, taille sérialisée bornée ; campaign_update.campaign.messages[].web.media : objet de plus de 4 niveaux, taille sérialisée bornée ; en-tête X-Batch-Project non repris (réglages [inputs] headers_omitted) ; profile_update.attributes.$topic_preferences : oneOf : forme la plus large (taille sérialisée bornée)
- [x] `license` : licence de la spécification : aucune : non recopiée dans le dépôt (empreinte dans coverage.md)
- [x] `output` : catalog_get : réponse entière (created, indexing_state, items, name, pending_replace, size… à côté de fields) ; export_get : réponse entière (completion_date, id, request, request_date, scope, start_date… à côté de files) ; orchestration_statistics_get : réponse entière (id à côté de details)
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 1} (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs au nom secret acceptés avec leur raison ([secrets.exceptions]) : indexing_token, replace_token ; entrées au nom secret acceptées avec leur raison ([secrets.inputs]) : indexing_token, replace_token
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : audience_remove, audience_replace, business_event_send, campaign_create, campaign_delete, campaign_update, catalog_remove, catalog_replace_complete
