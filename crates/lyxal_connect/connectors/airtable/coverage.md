# Couverture du connecteur `airtable`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Airtable API, version `0` (OpenAPI 3.1.0)
* Empreinte de la spécification : `sha256:fabc36e0dd3f6a5172804b8f18a510f84539921c04cd9da83a4eda0915aaee05`
* Source : https://airtable.com/developers/web/api/introduction (description OpenAPI 3.1 des données de la page, lue le 2026-12-24)
* Licence de la spécification : aucune licence déclarée par la description : non recopiée dans le dépôt, lue pour les noms, chemins et schémas
* Version du connecteur : `0.1.0`
* Opérations : 54 générées, 55 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `bases` | `base_create` | `POST /v0/meta/bases` | write | — | json_pointer |
| `bases` | `base_delete` | `DELETE /v0/meta/bases/{baseId}` | write | — | json_pointer |
| `bases` | `base_list` | `GET /v0/meta/bases` | read | cursor_param | json_pointer |
| `bases` | `base_schema_get` | `GET /v0/meta/bases/{baseId}/tables` | read | — | json_pointer |
| `bases` | `extension_delete` | `DELETE /v0/meta/bases/{baseId}/blockInstallations/{blockInstallationId}` | write | — | json_pointer |
| `bases` | `extension_list` | `GET /v0/meta/bases/{baseId}/blockInstallations` | read | — | json_pointer |
| `bases` | `extension_update` | `PATCH /v0/meta/bases/{baseId}/blockInstallations/{blockInstallationId}` | write | — | json_pointer |
| `bases` | `field_create` | `POST /v0/meta/bases/{baseId}/tables/{tableId}/fields` | write | — | json_pointer |
| `bases` | `field_update` | `PATCH /v0/meta/bases/{baseId}/tables/{tableId}/fields/{columnId}` | write | — | json_pointer |
| `bases` | `table_create` | `POST /v0/meta/bases/{baseId}/tables` | write | — | json_pointer |
| `bases` | `table_update` | `PATCH /v0/meta/bases/{baseId}/tables/{tableIdOrName}` | write | — | json_pointer |
| `bases` | `view_delete` | `DELETE /v0/meta/bases/{baseId}/views/{viewId}` | write | — | json_pointer |
| `bases` | `view_get` | `GET /v0/meta/bases/{baseId}/views/{viewId}` | read | — | json_pointer |
| `bases` | `view_list` | `GET /v0/meta/bases/{baseId}/views` | read | — | json_pointer |
| `collaborators` | `base_collaborator_add` | `POST /v0/meta/bases/{baseId}/collaborators` | write | — | json_pointer |
| `collaborators` | `base_collaborator_get` | `GET /v0/meta/bases/{baseId}` | read | — | json_pointer |
| `collaborators` | `base_collaborator_remove` | `DELETE /v0/meta/bases/{baseId}/collaborators/{userOrGroupId}` | write | — | json_pointer |
| `collaborators` | `base_collaborator_update` | `PATCH /v0/meta/bases/{baseId}/collaborators/{userOrGroupId}` | write | — | json_pointer |
| `collaborators` | `base_invite_delete` | `DELETE /v0/meta/bases/{baseId}/invites/{inviteId}` | write | — | json_pointer |
| `collaborators` | `base_portal_collaborator_list` | `GET /v0/meta/bases/{baseId}/portalCollaborators` | read | — | json_pointer |
| `collaborators` | `base_portal_collaborator_remove` | `DELETE /v0/meta/bases/{baseId}/portalCollaborators/{collaboratorId}` | write | — | json_pointer |
| `collaborators` | `interface_collaborator_add` | `POST /v0/meta/bases/{baseId}/interfaces/{pageBundleId}/collaborators` | write | — | json_pointer |
| `collaborators` | `interface_collaborator_remove` | `DELETE /v0/meta/bases/{baseId}/interfaces/{pageBundleId}/collaborators/{userOrGroupId}` | write | — | json_pointer |
| `collaborators` | `interface_collaborator_update` | `PATCH /v0/meta/bases/{baseId}/interfaces/{pageBundleId}/collaborators/{userOrGroupId}` | write | — | json_pointer |
| `collaborators` | `interface_get` | `GET /v0/meta/bases/{baseId}/interfaces/{pageBundleId}` | read | — | json_pointer |
| `collaborators` | `interface_invite_delete` | `DELETE /v0/meta/bases/{baseId}/interfaces/{pageBundleId}/invites/{inviteId}` | write | — | json_pointer |
| `collaborators` | `portal_collaborator_add` | `POST /v0/meta/bases/{baseId}/interfaces/{pageBundleId}/portalCollaborators` | write | — | json_pointer |
| `collaborators` | `portal_collaborator_remove` | `DELETE /v0/meta/bases/{baseId}/interfaces/{pageBundleId}/portalCollaborators/{collaboratorId}` | write | — | json_pointer |
| `collaborators` | `portal_collaborator_update` | `PATCH /v0/meta/bases/{baseId}/interfaces/{pageBundleId}/portalCollaborators/{collaboratorId}` | write | — | json_pointer |
| `comments` | `comment_create` | `POST /v0/{baseId}/{tableIdOrName}/{recordId}/comments` | write | — | json_pointer |
| `comments` | `comment_delete` | `DELETE /v0/{baseId}/{tableIdOrName}/{recordId}/comments/{rowCommentId}` | write | — | json_pointer |
| `comments` | `comment_list` | `GET /v0/{baseId}/{tableIdOrName}/{recordId}/comments` | read | cursor_param | json_pointer |
| `comments` | `comment_update` | `PATCH /v0/{baseId}/{tableIdOrName}/{recordId}/comments/{rowCommentId}` | write | — | json_pointer |
| `records` | `record_bulk_delete` | `DELETE /v0/{baseId}/{tableIdOrName}` | write | — | json_pointer |
| `records` | `record_bulk_update` | `PATCH /v0/{baseId}/{tableIdOrName}` | write | — | json_pointer |
| `records` | `record_create` | `POST /v0/{baseId}/{tableIdOrName}` | write | — | json_pointer |
| `records` | `record_date_dependency_update` | `PATCH /v0/{baseId}/{tableIdOrName}/{recordId}/dateDependencyMetadata` | write | — | json_pointer |
| `records` | `record_delete` | `DELETE /v0/{baseId}/{tableIdOrName}/{recordId}` | write | — | json_pointer |
| `records` | `record_get` | `GET /v0/{baseId}/{tableIdOrName}/{recordId}` | read | — | json_pointer |
| `records` | `record_update` | `PATCH /v0/{baseId}/{tableIdOrName}/{recordId}` | write | — | json_pointer |
| `webhooks` | `webhook_delete` | `DELETE /v0/bases/{baseId}/webhooks/{webhookId}` | write | — | json_pointer |
| `webhooks` | `webhook_list` | `GET /v0/bases/{baseId}/webhooks` | read | — | json_pointer |
| `webhooks` | `webhook_notification_set` | `POST /v0/bases/{baseId}/webhooks/{webhookId}/enableNotifications` | write | — | json_pointer |
| `webhooks` | `webhook_payload_list` | `GET /v0/bases/{baseId}/webhooks/{webhookId}/payloads` | read | — | json_pointer |
| `webhooks` | `webhook_refresh` | `POST /v0/bases/{baseId}/webhooks/{webhookId}/refresh` | write | — | json_pointer |
| `workspaces` | `workspace_base_move` | `POST /v0/meta/workspaces/{workspaceId}/moveBase` | write | — | json_pointer |
| `workspaces` | `workspace_collaborator_add` | `POST /v0/meta/workspaces/{workspaceId}/collaborators` | write | — | json_pointer |
| `workspaces` | `workspace_collaborator_remove` | `DELETE /v0/meta/workspaces/{workspaceId}/collaborators/{userOrGroupId}` | write | — | json_pointer |
| `workspaces` | `workspace_collaborator_update` | `PATCH /v0/meta/workspaces/{workspaceId}/collaborators/{userOrGroupId}` | write | — | json_pointer |
| `workspaces` | `workspace_create` | `POST /v0/meta/workspaces` | write | — | json_pointer |
| `workspaces` | `workspace_delete` | `DELETE /v0/meta/workspaces/{workspaceId}` | write | — | json_pointer |
| `workspaces` | `workspace_get` | `GET /v0/meta/workspaces/{workspaceId}` | read | — | json_pointer |
| `workspaces` | `workspace_invite_delete` | `DELETE /v0/meta/workspaces/{workspaceId}/invites/{inviteId}` | write | — | json_pointer |
| `workspaces` | `workspace_restriction_update` | `POST /v0/meta/workspaces/{workspaceId}/updateRestrictions` | write | — | json_pointer |

Écrites à la main et gardées : `record_list`, `user_whoami`.

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `DELETE /scim/v2/Groups/{groupId}` | provisionnement SCIM d'une offre Entreprise : comptes et mots de passe | réglages |
| `DELETE /scim/v2/Users/{userId}` | provisionnement SCIM d'une offre Entreprise : comptes et mots de passe | réglages |
| `DELETE /v0/meta/bases/{baseId}/shares/{shareId}` | reçoit l'identifiant d'un lien de partage, qui ouvre la base ou la vue sans connexion | réglages |
| `DELETE /v0/meta/enterpriseAccounts/{enterpriseAccountId}/users` | administration d'une offre Entreprise | réglages |
| `DELETE /v0/meta/enterpriseAccounts/{enterpriseAccountId}/users/{userId}` | administration d'une offre Entreprise | réglages |
| `GET /scim/v2/Groups` | provisionnement SCIM d'une offre Entreprise : comptes et mots de passe | réglages |
| `GET /scim/v2/Groups/{groupId}` | provisionnement SCIM d'une offre Entreprise : comptes et mots de passe | réglages |
| `GET /scim/v2/Users` | provisionnement SCIM d'une offre Entreprise : comptes et mots de passe | réglages |
| `GET /scim/v2/Users/{userId}` | provisionnement SCIM d'une offre Entreprise : comptes et mots de passe | réglages |
| `GET /v0/meta/bases/{baseId}/shares` | rend les liens de partage, qui ouvrent la base ou la vue sans connexion | réglages |
| `GET /v0/meta/enterpriseAccounts/{enterpriseAccountId}` | administration d'une offre Entreprise | réglages |
| `GET /v0/meta/enterpriseAccounts/{enterpriseAccountId}/auditLogEvents` | administration d'une offre Entreprise | réglages |
| `GET /v0/meta/enterpriseAccounts/{enterpriseAccountId}/auditLogs` | administration d'une offre Entreprise | réglages |
| `GET /v0/meta/enterpriseAccounts/{enterpriseAccountId}/auditLogs/{enterpriseAuditLogTaskId}` | administration d'une offre Entreprise | réglages |
| `GET /v0/meta/enterpriseAccounts/{enterpriseAccountId}/changeEvents` | administration d'une offre Entreprise | réglages |
| `GET /v0/meta/enterpriseAccounts/{enterpriseAccountId}/exports` | administration d'une offre Entreprise | réglages |
| `GET /v0/meta/enterpriseAccounts/{enterpriseAccountId}/exports/{enterpriseTaskId}` | administration d'une offre Entreprise | réglages |
| `GET /v0/meta/enterpriseAccounts/{enterpriseAccountId}/packages` | administration d'une offre Entreprise | réglages |
| `GET /v0/meta/enterpriseAccounts/{enterpriseAccountId}/personalAccessTokens` | administration d'une offre Entreprise | réglages |
| `GET /v0/meta/enterpriseAccounts/{enterpriseAccountId}/users` | administration d'une offre Entreprise | réglages |
| `GET /v0/meta/enterpriseAccounts/{enterpriseAccountId}/users/{userId}` | administration d'une offre Entreprise | réglages |
| `GET /v0/meta/groups/{groupId}` | administration d'une offre Entreprise | réglages |
| `GET /v0/meta/whoami` | écrite à la main (user_whoami) : seul l'identifiant est rendu | réglages |
| `GET /v0/{baseId}/{tableIdOrName}` | écrite à la main (record_list) par POST …/listRecords, sans limite de longueur d'adresse | réglages |
| `PATCH /scim/v2/Groups/{groupId}` | provisionnement SCIM d'une offre Entreprise : comptes et mots de passe | réglages |
| `PATCH /scim/v2/Users/{userId}` | provisionnement SCIM d'une offre Entreprise : comptes et mots de passe | réglages |
| `PATCH /v0/meta/bases/{baseId}/shares/{shareId}` | reçoit l'identifiant d'un lien de partage, qui ouvre la base ou la vue sans connexion | réglages |
| `PATCH /v0/meta/enterpriseAccounts/{enterpriseAccountId}/users` | administration d'une offre Entreprise | réglages |
| `PATCH /v0/meta/enterpriseAccounts/{enterpriseAccountId}/users/{userId}` | administration d'une offre Entreprise | réglages |
| `POST /scim/v2/Groups` | provisionnement SCIM d'une offre Entreprise : comptes et mots de passe | réglages |
| `POST /scim/v2/Users` | provisionnement SCIM d'une offre Entreprise : comptes et mots de passe | réglages |
| `POST /v0/bases/{baseId}/webhooks` | rend le secret MAC du webhook | réglages |
| `POST /v0/meta/enterpriseAccounts/{enterpriseAccountId}/auditLogs` | administration d'une offre Entreprise | réglages |
| `POST /v0/meta/enterpriseAccounts/{enterpriseAccountId}/descendants` | administration d'une offre Entreprise | réglages |
| `POST /v0/meta/enterpriseAccounts/{enterpriseAccountId}/exports` | administration d'une offre Entreprise | réglages |
| `POST /v0/meta/enterpriseAccounts/{enterpriseAccountId}/moveGroups` | administration d'une offre Entreprise | réglages |
| `POST /v0/meta/enterpriseAccounts/{enterpriseAccountId}/moveWorkspaces` | administration d'une offre Entreprise | réglages |
| `POST /v0/meta/enterpriseAccounts/{enterpriseAccountId}/packages/{packageId}/install` | administration d'une offre Entreprise | réglages |
| `POST /v0/meta/enterpriseAccounts/{enterpriseAccountId}/personalAccessTokens/revoke` | administration d'une offre Entreprise | réglages |
| `POST /v0/meta/enterpriseAccounts/{enterpriseAccountId}/users/claim` | administration d'une offre Entreprise | réglages |
| `POST /v0/meta/enterpriseAccounts/{enterpriseAccountId}/users/grantAdminAccess` | administration d'une offre Entreprise | réglages |
| `POST /v0/meta/enterpriseAccounts/{enterpriseAccountId}/users/revokeAdminAccess` | administration d'une offre Entreprise | réglages |
| `POST /v0/meta/enterpriseAccounts/{enterpriseAccountId}/users/{userId}/logout` | administration d'une offre Entreprise | réglages |
| `POST /v0/meta/enterpriseAccounts/{enterpriseAccountId}/users/{userId}/remove` | administration d'une offre Entreprise | réglages |
| `POST /v0/meta/enterpriseAccounts/{enterpriseAccountId}/workspaceAiAllowlist` | administration d'une offre Entreprise | réglages |
| `POST /v0/meta/revoke` | révoque le jeton de la connexion | réglages |
| `POST /v0/{baseId}/{recordId}/{attachmentFieldIdOrName}/uploadAttachment` | servie par un autre hôte (content.airtable.com) que la description ne déclare pas (téléversement par Rust à venir) | réglages |
| `POST /v0/{baseId}/{tableIdOrName}/sync/{apiEndpointSyncId}` | corps CSV | réglages |
| `POST /v0/{enterpriseAccountId}/{dataTableId}/deleteRecords` | administration d'une offre Entreprise | réglages |
| `POST /v0/{enterpriseAccountId}/{dataTableId}/getRecords` | administration d'une offre Entreprise | réglages |
| `PUT /scim/v2/Groups/{groupId}` | provisionnement SCIM d'une offre Entreprise : comptes et mots de passe | réglages |
| `PUT /scim/v2/Users/{userId}` | provisionnement SCIM d'une offre Entreprise : comptes et mots de passe | réglages |
| `PUT /v0/{baseId}/{tableIdOrName}` | variante de la modification qui efface les champs absents ; hors de la référence publiée | réglages |
| `PUT /v0/{baseId}/{tableIdOrName}/{recordId}` | variante de la modification qui efface les champs absents ; hors de la référence publiée | réglages |
| `PUT /v0/{enterpriseAccountId}/{dataTableId}/upsertRecords` | administration d'une offre Entreprise | réglages |

## Écarts depuis la génération précédente

Première génération (version `0.1.0`, spécification `0`).

## Points à relire

- [x] `auth` : moyens bearer, oauth2_code : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai user_whoami ; « qui suis-je » user_whoami
- [x] `cases` : base_collaborator_add : entrées du cas fixées par les réglages (base_id) ; base_collaborator_get : entrées du cas fixées par les réglages (base_id) ; base_collaborator_remove : entrées du cas fixées par les réglages (base_id, user_or_group_id) ; base_collaborator_update : entrées du cas fixées par les réglages (base_id, user_or_group_id) ; base_delete : entrées du cas fixées par les réglages (base_id) ; base_invite_delete : entrées du cas fixées par les réglages (base_id, invite_id) ; base_portal_collaborator_list : entrées du cas fixées par les réglages (base_id) ; base_portal_collaborator_remove : entrées du cas fixées par les réglages (base_id, collaborator_id) ; base_schema_get : entrées du cas fixées par les réglages (base_id) ; comment_create : entrées du cas fixées par les réglages (base_id, record_id) ; comment_delete : entrées du cas fixées par les réglages (base_id, record_id, row_comment_id) ; comment_list : entrées du cas fixées par les réglages (base_id, record_id) ; comment_update : entrées du cas fixées par les réglages (base_id, record_id, row_comment_id) ; extension_delete : entrées du cas fixées par les réglages (base_id, block_installation_id) ; extension_list : entrées du cas fixées par les réglages (base_id) ; extension_update : entrées du cas fixées par les réglages (base_id, block_installation_id) ; field_create : entrées du cas fixées par les réglages (base_id, table_id) ; field_update : entrées du cas fixées par les réglages (base_id, column_id, table_id) ; interface_collaborator_add : entrées du cas fixées par les réglages (base_id, page_bundle_id) ; interface_collaborator_remove : entrées du cas fixées par les réglages (base_id, page_bundle_id, user_or_group_id) ; interface_collaborator_update : entrées du cas fixées par les réglages (base_id, page_bundle_id, user_or_group_id) ; interface_get : entrées du cas fixées par les réglages (base_id, page_bundle_id) ; interface_invite_delete : entrées du cas fixées par les réglages (base_id, invite_id, page_bundle_id) ; portal_collaborator_add : entrées du cas fixées par les réglages (base_id, page_bundle_id) ; portal_collaborator_remove : entrées du cas fixées par les réglages (base_id, collaborator_id, page_bundle_id) ; portal_collaborator_update : entrées du cas fixées par les réglages (base_id, collaborator_id, page_bundle_id) ; record_bulk_delete : entrées du cas fixées par les réglages (base_id) ; record_bulk_update : entrées du cas fixées par les réglages (base_id) ; record_create : entrées du cas fixées par les réglages (base_id) ; record_date_dependency_update : entrées du cas fixées par les réglages (base_id, record_id) ; record_delete : entrées du cas fixées par les réglages (base_id, record_id) ; record_get : entrées du cas fixées par les réglages (base_id, record_id) ; record_update : entrées du cas fixées par les réglages (base_id, record_id) ; table_create : entrées du cas fixées par les réglages (base_id) ; table_update : entrées du cas fixées par les réglages (base_id) ; textes d'exemple remplacés par des textes fictifs ([cases.replace]) : 6 ; view_delete : entrées du cas fixées par les réglages (base_id, view_id) ; view_get : entrées du cas fixées par les réglages (base_id, view_id) ; view_list : entrées du cas fixées par les réglages (base_id) ; webhook_delete : entrées du cas fixées par les réglages (base_id, webhook_id) ; webhook_list : entrées du cas fixées par les réglages (base_id) ; webhook_notification_set : entrées du cas fixées par les réglages (base_id, webhook_id) ; webhook_payload_list : entrées du cas fixées par les réglages (base_id, webhook_id) ; webhook_refresh : entrées du cas fixées par les réglages (base_id, webhook_id) ; workspace_base_move : entrées du cas fixées par les réglages (workspace_id) ; workspace_collaborator_add : entrées du cas fixées par les réglages (workspace_id) ; workspace_collaborator_remove : entrées du cas fixées par les réglages (user_or_group_id, workspace_id) ; workspace_collaborator_update : entrées du cas fixées par les réglages (user_or_group_id, workspace_id) ; workspace_delete : entrées du cas fixées par les réglages (workspace_id) ; workspace_get : entrées du cas fixées par les réglages (workspace_id) ; workspace_invite_delete : entrées du cas fixées par les réglages (invite_id, workspace_id) ; workspace_restriction_update : entrées du cas fixées par les réglages (workspace_id)
- [x] `i18n` : clés lyxal_i18n connect.airtable.name, connect.airtable.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : listes de requête écrites à crochets (réglages [inputs] bracket_lists) : include[], records[] ; paramètre cellFormat non repris (réglages [inputs] query_omitted) ; record_bulk_update.records[].fields : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; record_create.fields : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; record_create.records[].fields : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; record_update.fields : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; workspace_collaborator_update.permission_level : anyOf : première forme retenue
- [x] `license` : licence de la spécification : aucune licence déclarée par la description : non recopiée dans le dépôt, lue pour les noms, chemins et schémas
- [x] `pagination` : base_schema_get : liste sans pagination reconnue (none) ; view_list : liste sans pagination reconnue (none) ; webhook_list : liste sans pagination reconnue (none)
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 5} (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs secrets retirés des réponses (output.redact) : /**/attachments/*/url (3), /**/cellValuesByFieldId/*/*/url (1), /**/thumbnails/*/url (8), /**/valuesByLinkedRecordId/*/*/url (1), /fields/*/*/url (3), /records/*/fields/*/*/url (2), notificationUrl (1), profilePicUrl (6)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : base_collaborator_remove, base_delete, base_invite_delete, base_portal_collaborator_remove, comment_delete, extension_delete, interface_collaborator_remove, interface_invite_delete, portal_collaborator_remove, record_bulk_delete, record_delete, view_delete, webhook_delete, workspace_collaborator_remove, workspace_delete, workspace_invite_delete, workspace_restriction_update
