# Couverture du connecteur `grist`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Grist API, version `1.0.1` (OpenAPI 3.0.0)
* Empreinte de la spécification : `sha256:f6d1d48fd1a001a4ea70b8e4edb9c3f5aa5a544ce517d8a1bcf6d67cbf344df2`
* Source : non notée
* Licence de la spécification : CC BY-SA 4.0 (README du dépôt gristlabs/grist-help ; la description n'en déclare aucune) : partage à l'identique, non recopiée dans le dépôt, lue pour les noms, chemins et schémas
* Version du connecteur : `0.1.0`
* Opérations : 49 générées, 84 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `attachments` | `attachment_download` | `GET /docs/{docId}/attachments/{attachmentId}/download` | read | — | http_status |
| `attachments` | `attachment_get` | `GET /docs/{docId}/attachments/{attachmentId}` | read | — | http_status |
| `attachments` | `attachment_list` | `GET /docs/{docId}/attachments` | read | — | http_status |
| `documents` | `document_access_get` | `GET /docs/{docId}/access` | read | — | http_status |
| `documents` | `document_copy` | `POST /docs/{docId}/copy` | write | — | http_status |
| `documents` | `document_download` | `GET /docs/{docId}/download` | read | — | http_status |
| `documents` | `document_export_xlsx` | `GET /docs/{docId}/download/xlsx` | read | — | http_status |
| `documents` | `document_get` | `GET /docs/{docId}` | read | — | http_status |
| `documents` | `document_move` | `PATCH /docs/{docId}/move` | write | — | http_status |
| `documents` | `document_pin` | `PATCH /docs/{docId}/pin` | write | — | http_status |
| `documents` | `document_restore` | `POST /docs/{docId}/unremove` | write | — | http_status |
| `documents` | `document_snapshot_list` | `GET /docs/{docId}/snapshots` | read | — | http_status |
| `documents` | `document_state_list` | `GET /docs/{docId}/states` | read | — | http_status |
| `documents` | `document_trash` | `POST /docs/{docId}/remove` | write | — | http_status |
| `documents` | `document_unpin` | `PATCH /docs/{docId}/unpin` | write | — | http_status |
| `documents` | `document_update` | `PATCH /docs/{docId}` | write | — | http_status |
| `documents` | `workspace_document_create` | `POST /workspaces/{workspaceId}/docs` | write | — | http_status |
| `records` | `record_create` | `POST /docs/{docId}/tables/{tableId}/records` | write | — | http_status |
| `records` | `record_delete` | `POST /docs/{docId}/tables/{tableId}/records/delete` | write | — | http_status |
| `records` | `record_list` | `GET /docs/{docId}/tables/{tableId}/records` | read | — | http_status |
| `records` | `record_update` | `PATCH /docs/{docId}/tables/{tableId}/records` | write | — | http_status |
| `records` | `record_upsert` | `PUT /docs/{docId}/tables/{tableId}/records` | write | — | http_status |
| `records` | `sql_query` | `POST /docs/{docId}/sql` | read | — | http_status |
| `tables` | `column_create` | `POST /docs/{docId}/tables/{tableId}/columns` | write | — | http_status |
| `tables` | `column_delete` | `DELETE /docs/{docId}/tables/{tableId}/columns/{colId}` | write | — | http_status |
| `tables` | `column_list` | `GET /docs/{docId}/tables/{tableId}/columns` | read | — | http_status |
| `tables` | `column_update` | `PATCH /docs/{docId}/tables/{tableId}/columns` | write | — | http_status |
| `tables` | `column_upsert` | `PUT /docs/{docId}/tables/{tableId}/columns` | write | — | http_status |
| `tables` | `table_create` | `POST /docs/{docId}/tables` | write | — | http_status |
| `tables` | `table_export_csv` | `GET /docs/{docId}/download/csv` | read | — | http_status |
| `tables` | `table_export_dsv` | `GET /docs/{docId}/download/dsv` | read | — | http_status |
| `tables` | `table_export_tsv` | `GET /docs/{docId}/download/tsv` | read | — | http_status |
| `tables` | `table_list` | `GET /docs/{docId}/tables` | read | — | http_status |
| `tables` | `table_update` | `PATCH /docs/{docId}/tables` | write | — | http_status |
| `webhooks` | `webhook_delete` | `DELETE /docs/{docId}/webhooks/{webhookId}` | write | — | http_status |
| `webhooks` | `webhook_list` | `GET /docs/{docId}/webhooks` | read | — | http_status |
| `webhooks` | `webhook_queue_clear` | `DELETE /docs/{docId}/webhooks/queue` | write | — | http_status |
| `webhooks` | `webhook_queue_item_clear` | `DELETE /docs/{docId}/webhooks/queue/{webhookId}` | write | — | http_status |
| `workspaces` | `organization_access_get` | `GET /orgs/{orgId}/access` | read | — | http_status |
| `workspaces` | `organization_get` | `GET /orgs/{orgId}` | read | — | http_status |
| `workspaces` | `organization_list` | `GET /orgs` | read | — | http_status |
| `workspaces` | `organization_usage_get` | `GET /orgs/{orgId}/usage` | read | — | http_status |
| `workspaces` | `workspace_access_get` | `GET /workspaces/{workspaceId}/access` | read | — | http_status |
| `workspaces` | `workspace_create` | `POST /orgs/{orgId}/workspaces` | write | — | http_status |
| `workspaces` | `workspace_get` | `GET /workspaces/{workspaceId}` | read | — | http_status |
| `workspaces` | `workspace_list` | `GET /orgs/{orgId}/workspaces` | read | — | http_status |
| `workspaces` | `workspace_restore` | `POST /workspaces/{workspaceId}/unremove` | write | — | http_status |
| `workspaces` | `workspace_trash` | `POST /workspaces/{workspaceId}/remove` | write | — | http_status |
| `workspaces` | `workspace_update` | `PATCH /workspaces/{workspaceId}` | write | — | http_status |

Écrites à la main et gardées : `user_whoami`.

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `* /scim/v2/Bulk` | gestion des comptes et des groupes par SCIM : administration de l'installation (décrite dans un autre fichier) | réglages |
| `* /scim/v2/Groups` | gestion des comptes et des groupes par SCIM : administration de l'installation (décrite dans un autre fichier) | réglages |
| `* /scim/v2/Groups/.search` | gestion des comptes et des groupes par SCIM : administration de l'installation (décrite dans un autre fichier) | réglages |
| `* /scim/v2/Groups/{groupId}` | gestion des comptes et des groupes par SCIM : administration de l'installation (décrite dans un autre fichier) | réglages |
| `* /scim/v2/Me` | gestion des comptes et des groupes par SCIM : administration de l'installation (décrite dans un autre fichier) | réglages |
| `* /scim/v2/ResourceTypes` | gestion des comptes et des groupes par SCIM : administration de l'installation (décrite dans un autre fichier) | réglages |
| `* /scim/v2/Roles` | gestion des comptes et des groupes par SCIM : administration de l'installation (décrite dans un autre fichier) | réglages |
| `* /scim/v2/Roles/{roleId}` | gestion des comptes et des groupes par SCIM : administration de l'installation (décrite dans un autre fichier) | réglages |
| `* /scim/v2/Schemas` | gestion des comptes et des groupes par SCIM : administration de l'installation (décrite dans un autre fichier) | réglages |
| `* /scim/v2/ServiceProviderConfig` | gestion des comptes et des groupes par SCIM : administration de l'installation (décrite dans un autre fichier) | réglages |
| `* /scim/v2/Users` | gestion des comptes et des groupes par SCIM : administration de l'installation (décrite dans un autre fichier) | réglages |
| `* /scim/v2/Users/.search` | gestion des comptes et des groupes par SCIM : administration de l'installation (décrite dans un autre fichier) | réglages |
| `* /scim/v2/Users/{userId}` | gestion des comptes et des groupes par SCIM : administration de l'installation (décrite dans un autre fichier) | réglages |
| `DELETE /docs/{docId}` | suppression définitive, sans corbeille (document_trash et workspace_trash déplacent dans la corbeille) | réglages |
| `DELETE /orgs/{orgId}/{name}` | réglage ou suppression de l'équipe : administration, dans Grist | réglages |
| `DELETE /profile/apikey` | rend, crée ou supprime la clé d'API de la personne | réglages |
| `DELETE /service-accounts/{saId}` | comptes de service et leurs clés d'API : administration, dans Grist | réglages |
| `DELETE /service-accounts/{saId}/apikey` | comptes de service et leurs clés d'API : administration, dans Grist | réglages |
| `DELETE /users/{userId}` | suppression ou désactivation d'un compte : administration de l'installation | réglages |
| `DELETE /workspaces/{workspaceId}` | suppression définitive, sans corbeille (document_trash et workspace_trash déplacent dans la corbeille) | réglages |
| `GET /docs/{docId}/attachments/archive` | archive entière, stockage externe ou entretien des pièces jointes : administration du document | réglages |
| `GET /docs/{docId}/attachments/store` | archive entière, stockage externe ou entretien des pièces jointes : administration du document | réglages |
| `GET /docs/{docId}/attachments/stores` | archive entière, stockage externe ou entretien des pièces jointes : administration du document | réglages |
| `GET /docs/{docId}/attachments/transferStatus` | archive entière, stockage externe ou entretien des pièces jointes : administration du document | réglages |
| `GET /docs/{docId}/compare` | brouillons, propositions, comparaisons et vues de l'interface de Grist | réglages |
| `GET /docs/{docId}/compare/{docId2}` | brouillons, propositions, comparaisons et vues de l'interface de Grist | réglages |
| `GET /docs/{docId}/download/table-schema` | réponse décrite par un schéma extérieur (frictionlessdata.io) que la description ne contient pas ; column_list rend les colonnes | réglages |
| `GET /docs/{docId}/forms/{viewSectionId}` | brouillons, propositions, comparaisons et vues de l'interface de Grist | réglages |
| `GET /docs/{docId}/proposals` | brouillons, propositions, comparaisons et vues de l'interface de Grist | réglages |
| `GET /docs/{docId}/sql` | même requête par sql_query (POST), avec paramètres | réglages |
| `GET /docs/{docId}/tables/{tableId}/data` | dépréciée par Grist au profit de .../records | réglages |
| `GET /docs/{docId}/timing` | entretien technique du document | réglages |
| `GET /docs/{docId}/usersForViewAs` | brouillons, propositions, comparaisons et vues de l'interface de Grist | réglages |
| `GET /profile/apikey` | rend, crée ou supprime la clé d'API de la personne | réglages |
| `GET /profile/user` | écrite à la main (user_whoami) : seuls l'identifiant et le nom de la personne sont rendus | réglages |
| `GET /service-accounts` | comptes de service et leurs clés d'API : administration, dans Grist | réglages |
| `GET /service-accounts/{saId}` | comptes de service et leurs clés d'API : administration, dans Grist | réglages |
| `GET /session/access/active` | session du navigateur, sans objet avec une clé ou un jeton | réglages |
| `GET /session/access/all` | session du navigateur, sans objet avec une clé ou un jeton | réglages |
| `GET /templates` | catalogue public de Grist, sans donnée du compte | réglages |
| `GET /templates/{templateId}` | catalogue public de Grist, sans donnée du compte | réglages |
| `GET /widgets` | catalogue public de Grist, sans donnée du compte | réglages |
| `PATCH /docs/{docId}/access` | modifie les droits d'accès des personnes : à faire dans Grist | réglages |
| `PATCH /docs/{docId}/tables/{tableId}/data` | dépréciée par Grist au profit de .../records | réglages |
| `PATCH /docs/{docId}/webhooks/{webhookId}` | reçoit l'adresse de rappel et l'en-tête d'autorisation du webhook, rend sa clé de désabonnement | réglages |
| `PATCH /orgs/{orgId}` | réglage ou suppression de l'équipe : administration, dans Grist | réglages |
| `PATCH /orgs/{orgId}/access` | modifie les droits d'accès des personnes : à faire dans Grist | réglages |
| `PATCH /service-accounts/{saId}` | comptes de service et leurs clés d'API : administration, dans Grist | réglages |
| `PATCH /workspaces/{workspaceId}/access` | modifie les droits d'accès des personnes : à faire dans Grist | réglages |
| `POST /docs` | sans espace de travail, crée un document temporaire ; workspace_document_create le range dans un espace | réglages |
| `POST /docs/{docId}/apply` | liste libre d'actions internes (structure, règles d'accès) : tables, colonnes et lignes ont leurs opérations | réglages |
| `POST /docs/{docId}/assign` | entretien technique du document | réglages |
| `POST /docs/{docId}/attachments` | envoi de fichier en multipart/form-data | réglages |
| `POST /docs/{docId}/attachments/archive` | archive entière, stockage externe ou entretien des pièces jointes : administration du document | réglages |
| `POST /docs/{docId}/attachments/removeUnused` | archive entière, stockage externe ou entretien des pièces jointes : administration du document | réglages |
| `POST /docs/{docId}/attachments/store` | archive entière, stockage externe ou entretien des pièces jointes : administration du document | réglages |
| `POST /docs/{docId}/attachments/transferAll` | archive entière, stockage externe ou entretien des pièces jointes : administration du document | réglages |
| `POST /docs/{docId}/attachments/updateUsed` | archive entière, stockage externe ou entretien des pièces jointes : administration du document | réglages |
| `POST /docs/{docId}/attachments/verifyFiles` | archive entière, stockage externe ou entretien des pièces jointes : administration du document | réglages |
| `POST /docs/{docId}/disable` | administration de l'installation | réglages |
| `POST /docs/{docId}/enable` | administration de l'installation | réglages |
| `POST /docs/{docId}/flush` | entretien technique du document | réglages |
| `POST /docs/{docId}/force-reload` | entretien technique du document | réglages |
| `POST /docs/{docId}/fork` | brouillons, propositions, comparaisons et vues de l'interface de Grist | réglages |
| `POST /docs/{docId}/proposals/{proposalId}/apply` | brouillons, propositions, comparaisons et vues de l'interface de Grist | réglages |
| `POST /docs/{docId}/propose` | brouillons, propositions, comparaisons et vues de l'interface de Grist | réglages |
| `POST /docs/{docId}/recover` | entretien technique du document | réglages |
| `POST /docs/{docId}/replace` | remplace le contenu ou efface l'historique du document, sans retour possible | réglages |
| `POST /docs/{docId}/snapshots/remove` | remplace le contenu ou efface l'historique du document, sans retour possible | réglages |
| `POST /docs/{docId}/states/remove` | remplace le contenu ou efface l'historique du document, sans retour possible | réglages |
| `POST /docs/{docId}/tables/{tableId}/data` | dépréciée par Grist au profit de .../records | réglages |
| `POST /docs/{docId}/tables/{tableId}/data/delete` | dépréciée par Grist au profit de .../records | réglages |
| `POST /docs/{docId}/timing/start` | entretien technique du document | réglages |
| `POST /docs/{docId}/timing/stop` | entretien technique du document | réglages |
| `POST /docs/{docId}/webhooks` | reçoit l'adresse de rappel et l'en-tête d'autorisation du webhook, rend sa clé de désabonnement | réglages |
| `POST /profile/apikey` | rend, crée ou supprime la clé d'API de la personne | réglages |
| `POST /profile/user/locale` | réglage du compte de la personne connectée | réglages |
| `POST /profile/user/name` | réglage du compte de la personne connectée | réglages |
| `POST /service-accounts` | comptes de service et leurs clés d'API : administration, dans Grist | réglages |
| `POST /service-accounts/{saId}/apikey` | comptes de service et leurs clés d'API : administration, dans Grist | réglages |
| `POST /session/access/active` | session du navigateur, sans objet avec une clé ou un jeton | réglages |
| `POST /users/{userId}/disable` | suppression ou désactivation d'un compte : administration de l'installation | réglages |
| `POST /users/{userId}/enable` | suppression ou désactivation d'un compte : administration de l'installation | réglages |
| `POST /workspaces/{workspaceId}/import` | envoi de fichier en multipart/form-data | réglages |

## Écarts depuis la génération précédente

Version `0.1.1` (spécification `1.0.1`) : ajouts ou modifications compatibles.
* Modifiées : `attachment_download`, `column_delete`, `column_update`, `column_upsert`, `document_download`, `document_export_xlsx`, `document_move`, `document_pin`, `document_restore`, `document_trash`, `document_unpin`, `document_update`, `record_delete`, `record_update`, `record_upsert`, `table_export_csv`, `table_export_dsv`, `table_export_tsv`, `table_update`, `webhook_queue_clear`, `workspace_restore`, `workspace_trash`, `workspace_update`

## Points à relire

- [x] `auth` : moyens bearer, oauth2_code : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai user_whoami ; « qui suis-je » user_whoami
- [x] `cases` : attachment_list : exemple du paramètre limit contraire à son schéma, écarté ; record_list : exemple du paramètre limit contraire à son schéma, écarté ; textes d'exemple remplacés par des textes fictifs ([cases.replace]) : 2
- [x] `effects` : POST /docs/{docId}/sql : effet read imposé par les réglages
- [x] `i18n` : clés lyxal_i18n connect.grist.name, connect.grist.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : column_create.columns[].fields.type : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; column_create.tableId : motif remplacé par les réglages ([inputs.patterns]) ; column_delete.tableId : motif remplacé par les réglages ([inputs.patterns]) ; column_list.tableId : motif remplacé par les réglages ([inputs.patterns]) ; column_update.columns[].fields.type : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; column_update.tableId : motif remplacé par les réglages ([inputs.patterns]) ; column_upsert.columns[].fields.type : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; column_upsert.tableId : motif remplacé par les réglages ([inputs.patterns]) ; document_export_xlsx.tableId : motif remplacé par les réglages ([inputs.patterns]) ; en-tête X-Limit non repris (réglages [inputs] headers_omitted) ; en-tête X-Sort non repris (réglages [inputs] headers_omitted) ; organization_access_get.org_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; organization_get.org_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; organization_usage_get.org_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; paramètre allow_empty_require non repris (réglages [inputs] query_omitted) ; paramètre permanent non repris (réglages [inputs] query_omitted) ; paramètre replaceall non repris (réglages [inputs] query_omitted) ; record_create.tableId : motif remplacé par les réglages ([inputs.patterns]) ; record_delete.tableId : motif remplacé par les réglages ([inputs.patterns]) ; record_list.tableId : motif remplacé par les réglages ([inputs.patterns]) ; record_update.tableId : motif remplacé par les réglages ([inputs.patterns]) ; record_upsert.tableId : motif remplacé par les réglages ([inputs.patterns]) ; table_export_csv.tableId : motif remplacé par les réglages ([inputs.patterns]) ; table_export_dsv.tableId : motif remplacé par les réglages ([inputs.patterns]) ; table_export_tsv.tableId : motif remplacé par les réglages ([inputs.patterns]) ; workspace_create.org_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; workspace_list.org_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée)
- [x] `license` : licence de la spécification : CC BY-SA 4.0 (README du dépôt gristlabs/grist-help ; la description n'en déclare aucune) : partage à l'identique, non recopiée dans le dépôt, lue pour les noms, chemins et schémas
- [x] `output` : 18 succès dont la description ne dit pas le contenu, rendus tels quels sauf une page HTML (output.format any) : attachment_download, column_delete, column_update, column_upsert, document_move, document_pin, document_restore, document_trash, document_unpin, document_update, record_delete, record_update, record_upsert, table_update, webhook_queue_clear, workspace_restore, workspace_trash, workspace_update ; document_access_get : réponse entière (maxInheritedRole à côté de users) ; document_download : réponse binaire, rendue { size, content_type, content_base64 } ; document_export_xlsx : réponse binaire, rendue { size, content_type, content_base64 } ; sql_query : réponse entière (statement à côté de records) ; table_export_csv : réponse en texte (output.format) ; table_export_dsv : réponse en texte (output.format) ; table_export_tsv : réponse en texte (output.format) ; workspace_access_get : réponse entière (maxInheritedRole à côté de users)
- [x] `pagination` : attachment_list : liste sans pagination reconnue (none) ; column_list : liste sans pagination reconnue (none) ; document_snapshot_list : liste sans pagination reconnue (none) ; document_state_list : liste sans pagination reconnue (none) ; record_list : liste sans pagination reconnue (none) ; table_list : liste sans pagination reconnue (none) ; webhook_list : liste sans pagination reconnue (none)
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 5} (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs secrets retirés des réponses (output.redact) : authorization (1), unsubscribeKey (1), url (1)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : column_delete, document_trash, record_delete, webhook_delete, webhook_queue_clear, webhook_queue_item_clear, workspace_trash
