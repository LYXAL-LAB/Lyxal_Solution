# Couverture du connecteur `agorapulse`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Agorapulse API, version `1.0` (OpenAPI 3.1.0)
* Empreinte de la spécification : `sha256:bb0d8e418bc22f9665e97def87204a556baaec95bd8291e57ac32f1c7a72625c`
* Source : https://api.agorapulse.com/docs/open-api.yml (« Agorapulse API », version 1.0, téléchargée le 2026-12-23, non recopiée)
* Licence de la spécification : aucune licence déclarée par la description : non recopiée dans le dépôt, lue pour les noms, chemins et schémas
* Version du connecteur : `0.1.0`
* Opérations : 43 générées, 3 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `core` | `health_get` | `GET /v1.0/report/health` | read | — | http_status |
| `core` | `organization_list` | `GET /v1.0/core/organizations` | read | — | http_status |
| `core` | `profile_list` | `GET /v1.0/core/organizations/{organizationId}/workspaces/{workspaceId}/profiles` | read | — | http_status |
| `core` | `workspace_group_list` | `GET /v1.0/core/organizations/{organizationId}/workspaces/{workspaceId}/menugroups` | read | — | http_status |
| `core` | `workspace_list` | `GET /v1.0/core/organizations/{organizationId}/workspaces` | read | — | http_status |
| `inbox` | `inbox_conversation_message_list` | `GET /v1.0/inbox/organizations/{organizationId}/workspaces/{workspaceId}/profiles/{profileUid}/conversations/{conversationId}/messages` | read | cursor_param | http_status |
| `inbox` | `inbox_item_assign` | `POST /v1.0/inbox/organizations/{organizationId}/workspaces/{workspaceId}/profiles/{profileUid}/items:assign` | write | — | http_status |
| `inbox` | `inbox_item_delete` | `POST /v1.0/inbox/organizations/{organizationId}/workspaces/{workspaceId}/profiles/{profileUid}/items/{itemId}:delete` | write | — | http_status |
| `inbox` | `inbox_item_get` | `GET /v1.0/inbox/organizations/{organizationId}/workspaces/{workspaceId}/profiles/{profileUid}/items/{itemId}` | read | — | http_status |
| `inbox` | `inbox_item_hide` | `POST /v1.0/inbox/organizations/{organizationId}/workspaces/{workspaceId}/profiles/{profileUid}/items/{itemId}:hide` | write | — | http_status |
| `inbox` | `inbox_item_label_add` | `POST /v1.0/inbox/organizations/{organizationId}/workspaces/{workspaceId}/profiles/{profileUid}/items:addLabels` | write | — | http_status |
| `inbox` | `inbox_item_label_remove` | `POST /v1.0/inbox/organizations/{organizationId}/workspaces/{workspaceId}/profiles/{profileUid}/items:removeLabels` | write | — | http_status |
| `inbox` | `inbox_item_like` | `POST /v1.0/inbox/organizations/{organizationId}/workspaces/{workspaceId}/profiles/{profileUid}/items/{itemId}:like` | write | — | http_status |
| `inbox` | `inbox_item_list` | `GET /v1.0/inbox/organizations/{organizationId}/workspaces/{workspaceId}/items` | read | cursor_param | http_status |
| `inbox` | `inbox_item_review` | `POST /v1.0/inbox/organizations/{organizationId}/workspaces/{workspaceId}/profiles/{profileUid}/items:review` | write | — | http_status |
| `inbox` | `inbox_item_sentiment_set` | `POST /v1.0/inbox/organizations/{organizationId}/workspaces/{workspaceId}/profiles/{profileUid}/items:setSentiment` | write | — | http_status |
| `inbox` | `inbox_item_unassign` | `POST /v1.0/inbox/organizations/{organizationId}/workspaces/{workspaceId}/profiles/{profileUid}/items:unassign` | write | — | http_status |
| `inbox` | `inbox_item_unhide` | `POST /v1.0/inbox/organizations/{organizationId}/workspaces/{workspaceId}/profiles/{profileUid}/items/{itemId}:unhide` | write | — | http_status |
| `inbox` | `inbox_item_unlike` | `POST /v1.0/inbox/organizations/{organizationId}/workspaces/{workspaceId}/profiles/{profileUid}/items/{itemId}:unlike` | write | — | http_status |
| `inbox` | `inbox_item_unreview` | `POST /v1.0/inbox/organizations/{organizationId}/workspaces/{workspaceId}/profiles/{profileUid}/items:unreview` | write | — | http_status |
| `inbox` | `inbox_moderation_rule_delete` | `DELETE /v1.0/inbox/organizations/{organizationId}/workspaces/{workspaceId}/moderation-rules/{ruleId}` | write | — | http_status |
| `inbox` | `inbox_moderation_rule_disable` | `POST /v1.0/inbox/organizations/{organizationId}/workspaces/{workspaceId}/moderation-rules/{ruleId}:disable` | write | — | http_status |
| `inbox` | `inbox_moderation_rule_enable` | `POST /v1.0/inbox/organizations/{organizationId}/workspaces/{workspaceId}/moderation-rules/{ruleId}:enable` | write | — | http_status |
| `inbox` | `inbox_moderation_rule_list` | `GET /v1.0/inbox/organizations/{organizationId}/workspaces/{workspaceId}/moderation-rules` | read | — | http_status |
| `inbox` | `inbox_reply_create` | `POST /v1.0/inbox/organizations/{organizationId}/workspaces/{workspaceId}/profiles/{profileUid}/reply` | write | — | http_status |
| `listening` | `listening_mention_list` | `GET /v1.0/listening/organizations/{organizationId}/workspaces/{workspaceId}/searches/{searchId}/items` | read | cursor_param | http_status |
| `listening` | `listening_search_engagement_get` | `GET /v1.0/listening/organizations/{organizationId}/workspaces/{workspaceId}/searches/{searchId}/engagements` | read | — | http_status |
| `listening` | `listening_search_keyword_get` | `GET /v1.0/listening/organizations/{organizationId}/workspaces/{workspaceId}/searches/{searchId}/keywords` | read | — | http_status |
| `listening` | `listening_search_list` | `GET /v1.0/listening/organizations/{organizationId}/workspaces/{workspaceId}/searches` | read | — | http_status |
| `listening` | `listening_search_sentiment_get` | `GET /v1.0/listening/organizations/{organizationId}/workspaces/{workspaceId}/searches/{searchId}/sentiments` | read | — | http_status |
| `listening` | `listening_search_volume_get` | `GET /v1.0/listening/organizations/{organizationId}/workspaces/{workspaceId}/searches/{searchId}/volumes` | read | — | http_status |
| `publishing` | `calendar_note_create` | `POST /v1.0/publishing/organizations/{organizationId}/workspaces/{workspaceId}/notes` | write | — | http_status |
| `publishing` | `calendar_note_delete` | `DELETE /v1.0/publishing/organizations/{organizationId}/workspaces/{workspaceId}/notes/{uid}` | write | — | http_status |
| `publishing` | `calendar_note_list` | `GET /v1.0/publishing/organizations/{organizationId}/workspaces/{workspaceId}/notes` | read | — | http_status |
| `publishing` | `calendar_note_update` | `PUT /v1.0/publishing/organizations/{organizationId}/workspaces/{workspaceId}/notes/{uid}` | write | — | http_status |
| `publishing` | `pinterest_board_list` | `GET /v1.0/publishing/organizations/{organizationId}/workspaces/{workspaceId}/profiles/{profileUid}/pinterest/boards` | read | — | http_status |
| `reports` | `report_audience_get` | `GET /v1.0/report/organizations/{organizationId}/workspaces/{workspaceId}/profiles/{profileUid}/insights/audience` | read | — | http_status |
| `reports` | `report_community_management_get` | `GET /v1.0/report/organizations/{organizationId}/workspaces/{workspaceId}/profiles/{profileUid}/insights/communitymanagement` | read | — | http_status |
| `reports` | `report_competitor_insight_get` | `GET /v1.0/report/organizations/{organizationId}/workspaces/{workspaceId}/profiles/{profileUid}/competitors/insights` | read | — | http_status |
| `reports` | `report_competitor_list` | `GET /v1.0/report/organizations/{organizationId}/workspaces/{workspaceId}/profiles/{profileUid}/competitors` | read | — | http_status |
| `reports` | `report_content_get` | `GET /v1.0/report/organizations/{organizationId}/workspaces/{workspaceId}/profiles/{profileUid}/insights/content` | read | — | http_status |
| `reports` | `report_metric_set_compute` | `POST /v1.0/report/organizations/{organizationId}/workspaces/{workspaceId}/report/metric-sets/compute` | read | — | http_status |
| `reports` | `report_metric_set_list` | `GET /v1.0/report/organizations/{organizationId}/workspaces/{workspaceId}/report/metric-sets` | read | — | http_status |

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `GET /v1.0/publishing/organizations/{organizationId}/workspaces/{workspaceId}/media/{mediaUid}` | état d'un média téléversé par adresse signée, que le connecteur ne crée pas | réglages |
| `POST /v1.0/publishing/organizations/{organizationId}/workspaces/{workspaceId}/media` | rend une adresse de téléversement signée (uploadUrl) et ses en-têtes : jamais par la sortie d'une opération | réglages |
| `POST /v1.0/publishing/organizations/{organizationId}/workspaces/{workspaceId}/simple-drafts` | dépréciée par la spécification | automatique |

## Écarts depuis la génération précédente

Première génération (version `0.1.0`, spécification `1.0`).

## Points à relire

- [x] `auth` : moyens api_key_header : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai organization_list ; « qui suis-je » absent
- [x] `cases` : inbox_item_delete : exemple du paramètre itemId contraire à son schéma, écarté ; inbox_item_hide : exemple du paramètre itemId contraire à son schéma, écarté ; inbox_item_like : exemple du paramètre itemId contraire à son schéma, écarté ; inbox_item_unhide : exemple du paramètre itemId contraire à son schéma, écarté ; inbox_item_unlike : exemple du paramètre itemId contraire à son schéma, écarté
- [x] `effects` : POST /v1.0/report/organizations/{organizationId}/workspaces/{workspaceId}/report/metric-sets/compute : effet read imposé par les réglages
- [x] `excluded` : exclusions automatiques à confirmer (ou opérations à écrire à la main) : POST /v1.0/publishing/organizations/{organizationId}/workspaces/{workspaceId}/simple-drafts
- [x] `i18n` : clés lyxal_i18n connect.agorapulse.name, connect.agorapulse.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : GET /v1.0/publishing/organizations/{organizationId}/workspaces/{workspaceId}/profiles/{profileUid}/pinterest/boards : paramètre de chemin profileUid sans schéma, lu comme un texte ; calendar_note_create.end_date : format date contredit par l'exemple, écarté ; calendar_note_create.start_date : format date contredit par l'exemple, écarté ; calendar_note_update.end_date : format date contredit par l'exemple, écarté ; calendar_note_update.start_date : format date contredit par l'exemple, écarté ; paramètre v non repris (réglages [inputs] query_omitted) ; report_metric_set_list : paramètre objet accountUids (deepObject) non repris
- [x] `license` : licence de la spécification : aucune licence déclarée par la description : non recopiée dans le dépôt, lue pour les noms, chemins et schémas
- [x] `output` : listening_search_engagement_get : réponse entière (commentCount, granularity, groupBy, reactionCount, shareCount à côté de groups) ; listening_search_sentiment_get : réponse entière (granularity, groupBy, negativeCount, neutralCount, positiveCount, score… à côté de groups) ; listening_search_volume_get : réponse entière (granularity, groupBy à côté de groups)
- [x] `pagination` : calendar_note_list : liste sans pagination reconnue (none) ; inbox_moderation_rule_list : liste sans pagination reconnue (none) ; listening_search_keyword_get : liste sans pagination reconnue (none) ; listening_search_list : liste sans pagination reconnue (none) ; organization_list : liste sans pagination reconnue (none) ; pinterest_board_list : liste sans pagination reconnue (none) ; profile_list : liste sans pagination reconnue (none) ; report_audience_get : liste sans pagination reconnue (none) ; report_community_management_get : liste sans pagination reconnue (none) ; report_competitor_list : liste sans pagination reconnue (none) ; report_content_get : liste sans pagination reconnue (none) ; report_metric_set_list : liste sans pagination reconnue (none) ; workspace_group_list : liste sans pagination reconnue (none) ; workspace_list : liste sans pagination reconnue (none)
- [x] `polling` : déclencheurs polling proposés (opération de liste à réponse propre { items, cursor }, CONNECTORS.md §15) : inbox_item_list (since); inbox_conversation_message_list (since); listening_mention_list (since); listening_search_keyword_get (since); calendar_note_list (since); report_audience_get (since); report_community_management_get (since); report_content_get (since)
- [x] `rate_limit` : débit non déclaré (documentation du service) et limites des réponses (4 Mio)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : calendar_note_delete, inbox_item_delete, inbox_item_hide, inbox_moderation_rule_delete, inbox_moderation_rule_disable, inbox_moderation_rule_enable, inbox_reply_create
- [x] `webhooks` : webhooks lus (vérification, poignée de main et cycle de vie à écrire à la main, CONNECTORS.md §14) : INBOX_ITEM, PUBLISHING_POST
