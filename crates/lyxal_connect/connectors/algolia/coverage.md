# Couverture du connecteur `algolia`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : 2 descriptions OpenAPI, version `1.0.0` (OpenAPI en 2 fichiers)
* Empreinte de la spécification : `sha256:f4a99618603073a43433fb2630ef23062f7b2da541db180c048e32323678f4ca`
* Source : https://github.com/algolia/api-clients-automation (specs/bundled/search.yml et specs/bundled/recommend.yml de la branche main, téléchargées le 2026-12-24, recopiées sans modification)
* Licence de la spécification : MIT (LICENSE.md du dépôt algolia/api-clients-automation), recopiées avec le texte de la licence dans crates/lyxal_connect/specs/algolia/LICENSE
* Version du connecteur : `0.1.0`
* Opérations : 44 générées, 40 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `dictionaries` | `dictionary_entry_batch` | `POST /1/dictionaries/{dictionaryName}/batch` | write | — | http_status |
| `dictionaries` | `dictionary_entry_search` | `POST /1/dictionaries/{dictionaryName}/search` | read | — | http_status |
| `dictionaries` | `dictionary_language_list` | `GET /1/dictionaries/*/languages` | read | — | http_status |
| `dictionaries` | `dictionary_settings_get` | `GET /1/dictionaries/*/settings` | read | — | http_status |
| `dictionaries` | `dictionary_settings_update` | `PUT /1/dictionaries/*/settings` | write | — | http_status |
| `indices` | `app_task_get` | `GET /1/task/{taskID}` | read | — | http_status |
| `indices` | `index_clear` | `POST /1/indexes/{indexName}/clear` | write | — | http_status |
| `indices` | `index_copy_move` | `POST /1/indexes/{indexName}/operation` | write | — | http_status |
| `indices` | `index_delete` | `DELETE /1/indexes/{indexName}` | write | — | http_status |
| `indices` | `index_list` | `GET /1/indexes` | read | — | http_status |
| `indices` | `index_settings_get` | `GET /1/indexes/{indexName}/settings` | read | — | http_status |
| `indices` | `index_settings_update` | `PUT /1/indexes/{indexName}/settings` | write | — | http_status |
| `indices` | `index_task_get` | `GET /1/indexes/{indexName}/task/{taskID}` | read | — | http_status |
| `recommend` | `recommend_rule_batch_save` | `POST /1/indexes/{indexName}/{model}/recommend/rules/batch` | write | — | http_status |
| `recommend` | `recommend_rule_delete` | `DELETE /1/indexes/{indexName}/{model}/recommend/rules/{objectID}` | write | — | http_status |
| `recommend` | `recommend_rule_get` | `GET /1/indexes/{indexName}/{model}/recommend/rules/{objectID}` | read | — | http_status |
| `recommend` | `recommend_rule_search` | `POST /1/indexes/{indexName}/{model}/recommend/rules/search` | read | — | http_status |
| `recommend` | `recommend_task_get` | `GET /1/indexes/{indexName}/{model}/task/{taskID}` | read | — | http_status |
| `recommend` | `recommendation_get` | `POST /1/indexes/*/recommendations` | read | — | http_status |
| `records` | `record_batch` | `POST /1/indexes/{indexName}/batch` | write | — | http_status |
| `records` | `record_create` | `POST /1/indexes/{indexName}` | write | — | http_status |
| `records` | `record_delete` | `DELETE /1/indexes/{indexName}/{objectID}` | write | — | http_status |
| `records` | `record_delete_by_filter` | `POST /1/indexes/{indexName}/deleteByQuery` | write | — | http_status |
| `records` | `record_get` | `GET /1/indexes/{indexName}/{objectID}` | read | — | http_status |
| `records` | `record_multi_batch` | `POST /1/indexes/*/batch` | write | — | http_status |
| `records` | `record_multi_get` | `POST /1/indexes/*/objects` | read | — | http_status |
| `records` | `record_partial_update` | `POST /1/indexes/{indexName}/{objectID}/partial` | write | — | http_status |
| `records` | `record_save` | `PUT /1/indexes/{indexName}/{objectID}` | write | — | http_status |
| `rules` | `rule_batch_save` | `POST /1/indexes/{indexName}/rules/batch` | write | — | http_status |
| `rules` | `rule_clear` | `POST /1/indexes/{indexName}/rules/clear` | write | — | http_status |
| `rules` | `rule_delete` | `DELETE /1/indexes/{indexName}/rules/{objectID}` | write | — | http_status |
| `rules` | `rule_get` | `GET /1/indexes/{indexName}/rules/{objectID}` | read | — | http_status |
| `rules` | `rule_save` | `PUT /1/indexes/{indexName}/rules/{objectID}` | write | — | http_status |
| `rules` | `rule_search` | `POST /1/indexes/{indexName}/rules/search` | read | — | http_status |
| `search` | `facet_value_search` | `POST /1/indexes/{indexName}/facets/{facetName}/query` | read | — | http_status |
| `search` | `index_browse` | `POST /1/indexes/{indexName}/browse` | read | — | http_status |
| `search` | `index_search` | `POST /1/indexes/{indexName}/query` | read | — | http_status |
| `search` | `multi_search` | `POST /1/indexes/*/queries` | read | — | http_status |
| `synonyms` | `synonym_batch_save` | `POST /1/indexes/{indexName}/synonyms/batch` | write | — | http_status |
| `synonyms` | `synonym_clear` | `POST /1/indexes/{indexName}/synonyms/clear` | write | — | http_status |
| `synonyms` | `synonym_delete` | `DELETE /1/indexes/{indexName}/synonyms/{objectID}` | write | — | http_status |
| `synonyms` | `synonym_get` | `GET /1/indexes/{indexName}/synonyms/{objectID}` | read | — | http_status |
| `synonyms` | `synonym_save` | `PUT /1/indexes/{indexName}/synonyms/{objectID}` | write | — | http_status |
| `synonyms` | `synonym_search` | `POST /1/indexes/{indexName}/synonyms/search` | read | — | http_status |

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `DELETE /1/clusters/mapping/{userID}` | dépréciée par la spécification | automatique |
| `DELETE /1/keys/{key}` | reçoit une clé d'API dans le chemin | réglages |
| `DELETE /1/security/sources/{source}` | adresses IP autorisées à appeler l'application (sécurité du compte, droit admin) : hors du périmètre | réglages |
| `DELETE /{path}` | requête libre des bibliothèques clientes (customDelete) : pas un point de l'API | réglages |
| `GET /1/clusters` | dépréciée par la spécification | automatique |
| `GET /1/clusters/mapping` | dépréciée par la spécification | automatique |
| `GET /1/clusters/mapping/pending` | dépréciée par la spécification | automatique |
| `GET /1/clusters/mapping/top` | dépréciée par la spécification | automatique |
| `GET /1/clusters/mapping/{userID}` | dépréciée par la spécification | automatique |
| `GET /1/keys` | rend les clés d'API de l'application (value) : un secret ne passe jamais par une opération | réglages |
| `GET /1/keys/{key}` | reçoit une clé d'API dans le chemin et la rend (value) | réglages |
| `GET /1/logs` | rend le journal des requêtes de l'application : en-têtes (clé d'API partiellement masquée), corps et adresses IP des appelants | réglages |
| `GET /1/security/sources` | adresses IP autorisées à appeler l'application (sécurité du compte, droit admin) : hors du périmètre | réglages |
| `GET /accountCopyIndex` | méthode des bibliothèques clientes (x-helper) : pas un point de l'API | réglages |
| `GET /browseObjects` | méthode des bibliothèques clientes (x-helper) : pas un point de l'API (index_browse) | réglages |
| `GET /chunkedBatch` | méthode des bibliothèques clientes (x-helper) : pas un point de l'API (record_batch) | réglages |
| `GET /generateSecuredApiKey` | méthode des bibliothèques clientes (x-helper), qui rend une clé d'API sécurisée : pas un point de l'API | réglages |
| `GET /indexExists` | méthode des bibliothèques clientes (x-helper) : pas un point de l'API (index_settings_get) | réglages |
| `GET /replaceAllObjects` | méthode des bibliothèques clientes (x-helper) : pas un point de l'API | réglages |
| `GET /replaceAllObjectsWithTransformation` | méthode des bibliothèques clientes (x-helper) : pas un point de l'API | réglages |
| `GET /saveObjects` | méthode des bibliothèques clientes (x-helper) : pas un point de l'API (record_batch) | réglages |
| `GET /saveObjectsWithTransformation` | méthode des bibliothèques clientes (x-helper) : pas un point de l'API | réglages |
| `GET /setClientApiKey` | méthode des bibliothèques clientes (x-helper), qui reçoit une clé d'API : pas un point de l'API | réglages |
| `GET /waitForApiKey` | méthode des bibliothèques clientes (x-helper), qui reçoit une clé d'API : pas un point de l'API | réglages |
| `GET /waitForAppTask` | méthode des bibliothèques clientes (x-helper) : pas un point de l'API (app_task_get) | réglages |
| `GET /waitForTask` | méthode des bibliothèques clientes (x-helper) : pas un point de l'API (index_task_get) | réglages |
| `GET /{path}` | requête libre des bibliothèques clientes (customGet) : pas un point de l'API | réglages |
| `POST /1/clusters/mapping` | dépréciée par la spécification | automatique |
| `POST /1/clusters/mapping/batch` | dépréciée par la spécification | automatique |
| `POST /1/clusters/mapping/search` | dépréciée par la spécification | automatique |
| `POST /1/keys` | rend la clé d'API créée (key) : un secret ne passe jamais par une opération | réglages |
| `POST /1/keys/{key}/restore` | reçoit une clé d'API dans le chemin et la rend (key) | réglages |
| `POST /1/security/sources/append` | adresses IP autorisées à appeler l'application (sécurité du compte, droit admin) : une erreur coupe l'accès à l'application | réglages |
| `POST /deleteObjects` | méthode des bibliothèques clientes (x-helper) : pas un point de l'API (record_batch) | réglages |
| `POST /partialUpdateObjects` | méthode des bibliothèques clientes (x-helper) : pas un point de l'API (record_batch) | réglages |
| `POST /partialUpdateObjectsWithTransformation` | méthode des bibliothèques clientes (x-helper) : pas un point de l'API | réglages |
| `POST /{path}` | requête libre des bibliothèques clientes (customPost) : pas un point de l'API | réglages |
| `PUT /1/keys/{key}` | reçoit une clé d'API dans le chemin et la rend (key) | réglages |
| `PUT /1/security/sources` | adresses IP autorisées à appeler l'application (sécurité du compte, droit admin) : une erreur coupe l'accès à l'application | réglages |
| `PUT /{path}` | requête libre des bibliothèques clientes (customPut) : pas un point de l'API | réglages |

## Écarts depuis la génération précédente

Première génération (version `0.1.0`, spécification `1.0.0`).

## Points à relire

- [x] `auth` : moyens composite_key : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai index_list ; « qui suis-je » absent
- [x] `cases` : textes d'exemple remplacés par des textes fictifs ([cases.replace]) : 7
- [x] `effects` : POST /1/dictionaries/{dictionaryName}/search : effet read imposé par les réglages ; POST /1/indexes/*/objects : effet read imposé par les réglages ; POST /1/indexes/*/queries : effet read imposé par les réglages ; POST /1/indexes/*/recommendations : effet read imposé par les réglages ; POST /1/indexes/{indexName}/browse : effet read imposé par les réglages ; POST /1/indexes/{indexName}/facets/{facetName}/query : effet read imposé par les réglages ; POST /1/indexes/{indexName}/query : effet read imposé par les réglages ; POST /1/indexes/{indexName}/rules/search : effet read imposé par les réglages ; POST /1/indexes/{indexName}/synonyms/search : effet read imposé par les réglages ; POST /1/indexes/{indexName}/{model}/recommend/rules/search : effet read imposé par les réglages
- [x] `excluded` : exclusions automatiques à confirmer (ou opérations à écrire à la main) : DELETE /1/clusters/mapping/{userID}, GET /1/clusters, GET /1/clusters/mapping, GET /1/clusters/mapping/pending, GET /1/clusters/mapping/top, GET /1/clusters/mapping/{userID}, POST /1/clusters/mapping, POST /1/clusters/mapping/batch, POST /1/clusters/mapping/search
- [x] `i18n` : clés lyxal_i18n connect.algolia.name, connect.algolia.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : index_settings_update.distinct : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; index_settings_update.ignore_plurals : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; index_settings_update.optional_words : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; index_settings_update.remove_stop_words : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; index_settings_update.rendering_content.widgets.banners[].image : objet de plus de 4 niveaux, taille sérialisée bornée ; index_settings_update.rendering_content.widgets.banners[].link : objet de plus de 4 niveaux, taille sérialisée bornée ; index_settings_update.typo_tolerance : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; recommend_rule_batch_save.body[].condition.requestScope : oneOf : forme la plus large (taille sérialisée bornée) ; recommend_rule_batch_save.body[].consequence.hide[] : objet de plus de 4 niveaux, taille sérialisée bornée ; recommend_rule_batch_save.body[].consequence.params.automaticFacetFilters[] : objet de plus de 4 niveaux, taille sérialisée bornée ; recommend_rule_batch_save.body[].consequence.promote[] : objet de plus de 4 niveaux, taille sérialisée bornée ; record_delete_by_filter.around_radius : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; record_delete_by_filter.facet_filters : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; record_delete_by_filter.inside_bounding_box : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; record_delete_by_filter.numeric_filters : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; record_delete_by_filter.tag_filters : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; rule_batch_save.body[].consequence.hide[] : objet de plus de 4 niveaux, taille sérialisée bornée ; rule_batch_save.body[].consequence.params.aroundPrecision : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; rule_batch_save.body[].consequence.params.aroundRadius : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; rule_batch_save.body[].consequence.params.automaticFacetFilters : oneOf : première forme retenue ; rule_batch_save.body[].consequence.params.automaticFacetFilters[] : objet de plus de 4 niveaux, taille sérialisée bornée ; rule_batch_save.body[].consequence.params.automaticOptionalFacetFilters : oneOf : première forme retenue ; rule_batch_save.body[].consequence.params.automaticOptionalFacetFilters[] : objet de plus de 4 niveaux, taille sérialisée bornée ; rule_batch_save.body[].consequence.params.distinct : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; rule_batch_save.body[].consequence.params.facetFilters : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; rule_batch_save.body[].consequence.params.ignorePlurals : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; rule_batch_save.body[].consequence.params.insideBoundingBox : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; rule_batch_save.body[].consequence.params.numericFilters : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; rule_batch_save.body[].consequence.params.optionalFilters : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; rule_batch_save.body[].consequence.params.optionalWords : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; rule_batch_save.body[].consequence.params.query : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; rule_batch_save.body[].consequence.params.removeStopWords : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; rule_batch_save.body[].consequence.params.renderingContent : objet de plus de 4 niveaux, taille sérialisée bornée ; rule_batch_save.body[].consequence.params.semanticSearch : objet de plus de 4 niveaux, taille sérialisée bornée ; rule_batch_save.body[].consequence.params.tagFilters : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; rule_batch_save.body[].consequence.params.typoTolerance : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; rule_save.consequence.params.aroundPrecision : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; rule_save.consequence.params.aroundRadius : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; rule_save.consequence.params.automaticFacetFilters : oneOf : première forme retenue ; rule_save.consequence.params.automaticOptionalFacetFilters : oneOf : première forme retenue ; rule_save.consequence.params.distinct : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; rule_save.consequence.params.facetFilters : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; rule_save.consequence.params.ignorePlurals : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; rule_save.consequence.params.insideBoundingBox : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; rule_save.consequence.params.numericFilters : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; rule_save.consequence.params.optionalFilters : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; rule_save.consequence.params.optionalWords : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; rule_save.consequence.params.query : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; rule_save.consequence.params.removeStopWords : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; rule_save.consequence.params.renderingContent.facetOrdering.facets : objet de plus de 4 niveaux, taille sérialisée bornée ; rule_save.consequence.params.renderingContent.widgets.banners[] : objet de plus de 4 niveaux, taille sérialisée bornée ; rule_save.consequence.params.renderingContent.widgets.resultCard : objet de plus de 4 niveaux, taille sérialisée bornée ; rule_save.consequence.params.tagFilters : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; rule_save.consequence.params.typoTolerance : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée)
- [x] `license` : licence de la spécification : MIT (LICENSE.md du dépôt algolia/api-clients-automation), recopiées avec le texte de la licence dans crates/lyxal_connect/specs/algolia/LICENSE
- [x] `merge` : DELETE /{path} : aussi décrite par search.yml, gardée de recommend.yml ; GET /setClientApiKey : aussi décrite par search.yml, gardée de recommend.yml ; GET /{path} : aussi décrite par search.yml, gardée de recommend.yml ; POST /{path} : aussi décrite par search.yml, gardée de recommend.yml ; PUT /{path} : aussi décrite par search.yml, gardée de recommend.yml
- [x] `output` : dictionary_entry_search : réponse entière (nbHits, nbPages à côté de hits) ; facet_value_search : réponse entière (exhaustiveFacetsCount, processingTimeMS à côté de facetHits) ; index_list : réponse entière (nbPages à côté de items) ; recommend_rule_search : réponse entière (nbHits, nbPages à côté de hits) ; record_multi_get : réponse entière (message à côté de results) ; rule_search : réponse entière (nbHits, nbPages à côté de hits) ; synonym_search : réponse entière (nbHits à côté de hits)
- [x] `pagination` : multi_search : liste sans pagination reconnue (none) ; recommendation_get : liste sans pagination reconnue (none)
- [x] `rate_limit` : débit non déclaré (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs au nom secret acceptés avec leur raison ([secrets.exceptions]) : userToken ; entrées au nom secret acceptées avec leur raison ([secrets.inputs]) : userToken
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : dictionary_entry_batch, index_clear, index_copy_move, index_delete, index_settings_update, recommend_rule_batch_save, recommend_rule_delete, record_batch, record_delete, record_delete_by_filter, record_multi_batch, rule_batch_save, rule_clear, rule_delete, synonym_batch_save, synonym_clear, synonym_delete
