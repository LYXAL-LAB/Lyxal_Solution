# Couverture du connecteur `data_laposte`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : API Data Fair, version `6.25.0` (OpenAPI 3.1.0)
* Empreinte de la spécification : `sha256:24e6207d6a1de2e03f596b8f9c7578ca4aa3997fcb3c26641be976001a9d3a34`
* Source : https://data.laposte.fr/data-fair/api/v1/api-docs.json (version 6.25.0, téléchargée le 2026-12-25, non recopiée)
* Licence de la spécification : aucune licence déclarée par la description : non recopiée dans le dépôt, lue pour les noms, chemins et schémas
* Version du connecteur : `0.1.0`
* Opérations : 17 générées, 62 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `catalog` | `catalog_dataset_list` | `GET /catalog/datasets` | read | page_number | http_status |
| `catalog` | `dataset_list` | `GET /datasets` | read | page_number | http_status |
| `catalog` | `projection_list` | `GET /projections` | read | — | http_status |
| `catalog` | `vocabulary_get` | `GET /vocabulary` | read | — | http_status |
| `datasets` | `dataset_data_file_list` | `GET /datasets/{id}/data-files` | read | — | http_status |
| `datasets` | `dataset_get` | `GET /datasets/{id}` | read | — | http_status |
| `datasets` | `dataset_safe_schema_get` | `GET /datasets/{id}/safe-schema` | read | — | http_status |
| `datasets` | `dataset_schema_get` | `GET /datasets/{id}/schema` | read | — | http_status |
| `lines` | `geo_aggregate` | `GET /datasets/{id}/geo_agg` | read | — | http_status |
| `lines` | `line_get` | `GET /datasets/{id}/lines/{lineId}` | read | — | http_status |
| `lines` | `line_list` | `GET /datasets/{id}/lines` | read | next_url | http_status |
| `lines` | `metric_aggregate` | `GET /datasets/{id}/metric_agg` | read | — | http_status |
| `lines` | `simple_metrics_aggregate` | `GET /datasets/{id}/simple_metrics_agg` | read | — | http_status |
| `lines` | `value_label_list` | `GET /datasets/{id}/values-labels/{field}` | read | — | http_status |
| `lines` | `value_list` | `GET /datasets/{id}/values/{field}` | read | — | http_status |
| `lines` | `values_aggregate` | `GET /datasets/{id}/values_agg` | read | — | http_status |
| `lines` | `words_aggregate` | `GET /datasets/{id}/words_agg` | read | — | http_status |

## Opérations exclues

Hors du périmètre retenu (`[scope]` des réglages), par raison :

| Raison | Opérations |
| :--- | ---: |
| écriture d'un jeu de données : clé d'API ou jeton d'un compte Data Fair (hors du lot C2, sans compte) | 22 |
| administration de l'instance, applications ou compte Data Fair (clé d'API, session ou OAuth 2.0 d'un compte : hors du lot C2, sans compte) | 17 |
| historique, droits, clé de lecture ou lignes propres d'un compte : compte Data Fair (hors du lot C2, sans compte) | 10 |
| fichier entier ou image (au-delà de la taille de réponse permise, 4 Mio) : lignes lues par pages par line_list | 7 |
| description de l'API ou sonde de l'instance : sans usage pour un appelant | 4 |
| recherches des données de référence : opérations modèles de la description (paramètre de chemin singleSearchId ou bulkSearchId non déclaré ; recherche en masse en NDJSON ou CSV) ; mêmes données par line_list | 2 |

## Écarts depuis la génération précédente

Version `0.1.1` (spécification `6.25.0`) : ajouts ou modifications compatibles.
* Modifiées : `catalog_dataset_list`, `dataset_list`, `dataset_safe_schema_get`, `dataset_schema_get`, `geo_aggregate`, `line_list`, `metric_aggregate`, `simple_metrics_aggregate`, `value_label_list`, `value_list`, `values_aggregate`, `words_aggregate`

## Points à relire

- [x] `auth` : moyens none : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai catalog_dataset_list ; « qui suis-je » absent
- [x] `errors` : catalog_dataset_list : aucune forme d'erreur reconnue (http_status) ; dataset_data_file_list : aucune forme d'erreur reconnue (http_status) ; dataset_get : aucune forme d'erreur reconnue (http_status) ; dataset_list : aucune forme d'erreur reconnue (http_status) ; dataset_safe_schema_get : aucune forme d'erreur reconnue (http_status) ; dataset_schema_get : aucune forme d'erreur reconnue (http_status) ; geo_aggregate : aucune forme d'erreur reconnue (http_status) ; line_get : aucune forme d'erreur reconnue (http_status) ; line_list : aucune forme d'erreur reconnue (http_status) ; metric_aggregate : aucune forme d'erreur reconnue (http_status) ; projection_list : aucune forme d'erreur reconnue (http_status) ; simple_metrics_aggregate : aucune forme d'erreur reconnue (http_status) ; value_label_list : aucune forme d'erreur reconnue (http_status) ; value_list : aucune forme d'erreur reconnue (http_status) ; values_aggregate : aucune forme d'erreur reconnue (http_status) ; vocabulary_get : aucune forme d'erreur reconnue (http_status) ; words_aggregate : aucune forme d'erreur reconnue (http_status)
- [x] `i18n` : clés lyxal_i18n connect.data_laposte.name, connect.data_laposte.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : catalog_dataset_list.select : liste sans explode lue comme un texte à virgules ; dataset_list.concepts : liste sans explode lue comme un texte à virgules ; dataset_list.field-format : liste sans explode lue comme un texte à virgules ; dataset_list.field-type : liste sans explode lue comme un texte à virgules ; dataset_list.filename : liste sans explode lue comme un texte à virgules ; dataset_list.ids : liste sans explode lue comme un texte à virgules ; dataset_list.owner : liste sans explode lue comme un texte à virgules ; dataset_list.publicationSites : liste sans explode lue comme un texte à virgules ; dataset_list.select : liste sans explode lue comme un texte à virgules ; dataset_list.topics : liste sans explode lue comme un texte à virgules ; dataset_list.visibility : liste sans explode lue comme un texte à virgules ; dataset_safe_schema_get.format : liste sans explode lue comme un texte à virgules ; dataset_safe_schema_get.type : liste sans explode lue comme un texte à virgules ; dataset_schema_get.format : liste sans explode lue comme un texte à virgules ; dataset_schema_get.type : liste sans explode lue comme un texte à virgules ; geo_aggregate : paramètre objet filters (deepObject) non repris ; geo_aggregate.highlight : liste sans explode lue comme un texte à virgules ; geo_aggregate.q_fields : liste sans explode lue comme un texte à virgules ; geo_aggregate.select : liste sans explode lue comme un texte à virgules ; geo_aggregate.sort : liste sans explode lue comme un texte à virgules ; line_list : paramètre objet filters (deepObject) non repris ; line_list.highlight : liste sans explode lue comme un texte à virgules ; line_list.q_fields : liste sans explode lue comme un texte à virgules ; line_list.select : liste sans explode lue comme un texte à virgules ; line_list.sort : liste sans explode lue comme un texte à virgules ; metric_aggregate : paramètre objet filters (deepObject) non repris ; metric_aggregate.q_fields : liste sans explode lue comme un texte à virgules ; simple_metrics_aggregate : paramètre objet filters (deepObject) non repris ; simple_metrics_aggregate.fields : liste sans explode lue comme un texte à virgules ; simple_metrics_aggregate.q_fields : liste sans explode lue comme un texte à virgules ; value_label_list : paramètre objet filters (deepObject) non repris ; value_label_list.q_fields : liste sans explode lue comme un texte à virgules ; value_list : paramètre objet filters (deepObject) non repris ; value_list.q_fields : liste sans explode lue comme un texte à virgules ; values_aggregate : paramètre objet filters (deepObject) non repris ; values_aggregate.agg_size : liste sans explode lue comme un texte à virgules ; values_aggregate.field : liste sans explode lue comme un texte à virgules ; values_aggregate.highlight : liste sans explode lue comme un texte à virgules ; values_aggregate.interval : liste sans explode lue comme un texte à virgules ; values_aggregate.missing : liste sans explode lue comme un texte à virgules ; values_aggregate.q_fields : liste sans explode lue comme un texte à virgules ; values_aggregate.select : liste sans explode lue comme un texte à virgules ; values_aggregate.sort : liste sans explode lue comme un texte à virgules ; words_aggregate : paramètre objet filters (deepObject) non repris ; words_aggregate.q_fields : liste sans explode lue comme un texte à virgules
- [x] `license` : licence de la spécification : aucune licence déclarée par la description : non recopiée dans le dépôt, lue pour les noms, chemins et schémas
- [x] `output` : 1 succès dont la description ne dit pas le contenu, rendus tels quels sauf une page HTML (output.format any) : geo_aggregate
- [x] `rate_limit` : débit non déclaré (documentation du service) et limites des réponses (4 Mio)
- [x] `scopes` : GET /catalog/datasets : 7 exigences alternatives, portées communes seules exigées ; GET /datasets : 7 exigences alternatives, portées communes seules exigées ; GET /datasets/{id} : 7 exigences alternatives, portées communes seules exigées ; GET /datasets/{id}/data-files : 7 exigences alternatives, portées communes seules exigées ; GET /datasets/{id}/geo_agg : 7 exigences alternatives, portées communes seules exigées ; GET /datasets/{id}/lines : 7 exigences alternatives, portées communes seules exigées ; GET /datasets/{id}/lines/{lineId} : 7 exigences alternatives, portées communes seules exigées ; GET /datasets/{id}/metric_agg : 7 exigences alternatives, portées communes seules exigées ; GET /datasets/{id}/safe-schema : 7 exigences alternatives, portées communes seules exigées ; GET /datasets/{id}/schema : 7 exigences alternatives, portées communes seules exigées ; GET /datasets/{id}/simple_metrics_agg : 7 exigences alternatives, portées communes seules exigées ; GET /datasets/{id}/values-labels/{field} : 7 exigences alternatives, portées communes seules exigées ; GET /datasets/{id}/values/{field} : 7 exigences alternatives, portées communes seules exigées ; GET /datasets/{id}/values_agg : 7 exigences alternatives, portées communes seules exigées ; GET /datasets/{id}/words_agg : 7 exigences alternatives, portées communes seules exigées
