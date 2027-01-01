# Couverture du connecteur `goodflag`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Goodflag Workflow Manager, version `1.22` (OpenAPI 3.1.0)
* Empreinte de la spécification : `sha256:bb3622051629ee06d8b0bc25009fc3b40cab57aaca0dd51d09bf00c2a5cc707a`
* Source : https://docs.goodflag.com/wm (référence « Workflow Manager » v1.22, description OpenAPI publiée, lue le 2027-01-01)
* Licence de la spécification : aucune : non recopiée dans le dépôt (empreinte dans coverage.md)
* Version du connecteur : `0.1.0`
* Opérations : 49 générées, 24 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `contacts` | `contact_create` | `POST /api/users/{userId}/contacts` | write | — | json_pointer |
| `contacts` | `contact_delete` | `DELETE /api/contacts/{contactId}` | write | — | json_pointer |
| `contacts` | `contact_get` | `GET /api/contacts/{contactId}` | read | — | json_pointer |
| `contacts` | `contact_list` | `GET /api/contacts` | read | page_number | json_pointer |
| `contacts` | `contact_update` | `PATCH /api/contacts/{contactId}` | write | — | json_pointer |
| `documents` | `document_bulk_delete` | `POST /api/workflows/{workflowId}/documents/bulk` | write | — | json_pointer |
| `documents` | `document_create` | `POST /api/workflows/{workflowId}/documents` | write | — | json_pointer |
| `documents` | `document_delete` | `DELETE /api/documents/{documentId}` | write | — | json_pointer |
| `documents` | `document_download` | `GET /api/documents/{documentId}/parts` | read | — | json_pointer |
| `documents` | `document_get` | `GET /api/documents/{documentId}` | read | — | json_pointer |
| `documents` | `document_list` | `GET /api/documents` | read | page_number | json_pointer |
| `documents` | `document_part_download` | `GET /api/documents/{documentId}/parts/{partHash}` | read | — | json_pointer |
| `documents` | `document_update` | `PATCH /api/documents/{documentId}` | write | — | json_pointer |
| `documents` | `supporting_document_list` | `GET /api/documents/{workflowId}/supportingDocuments` | read | page_number | json_pointer |
| `organizations` | `organization_create` | `POST /api/tenants/{tenantId}/organizations` | write | — | json_pointer |
| `organizations` | `organization_delete` | `DELETE /api/organizations/{organizationId}` | write | — | json_pointer |
| `organizations` | `organization_get` | `GET /api/organizations/{organizationId}` | read | — | json_pointer |
| `organizations` | `organization_list` | `GET /api/organizations` | read | page_number | json_pointer |
| `organizations` | `organization_update` | `PATCH /api/organizations/{organizationId}` | write | — | json_pointer |
| `people` | `group_get` | `GET /api/groups/{groupId}` | read | — | json_pointer |
| `people` | `group_list` | `GET /api/groups` | read | page_number | json_pointer |
| `people` | `notification_list` | `GET /api/notifications` | read | page_number | json_pointer |
| `people` | `user_current_get` | `GET /api/users/me` | read | — | json_pointer |
| `people` | `user_get` | `GET /api/users/{userId}` | read | — | json_pointer |
| `people` | `user_list` | `GET /api/users` | read | page_number | json_pointer |
| `references` | `consent_page_get` | `GET /api/consentPages/{consentPageId}` | read | — | json_pointer |
| `references` | `consent_page_list` | `GET /api/consentPages` | read | page_number | json_pointer |
| `references` | `layout_get` | `GET /api/layouts/{layoutId}` | read | — | json_pointer |
| `references` | `layout_list` | `GET /api/layouts` | read | page_number | json_pointer |
| `references` | `signature_profile_get` | `GET /api/signatureProfiles/{signatureProfileId}` | read | — | json_pointer |
| `references` | `signature_profile_list` | `GET /api/signatureProfiles` | read | page_number | json_pointer |
| `templates` | `template_document_get` | `GET /api/templateDocuments/{templateDocumentId}` | read | — | json_pointer |
| `templates` | `template_document_list` | `GET /api/templateDocuments` | read | page_number | json_pointer |
| `templates` | `template_get` | `GET /api/templates/{templateId}` | read | — | json_pointer |
| `templates` | `template_list` | `GET /api/templates` | read | page_number | json_pointer |
| `workflows` | `workflow_archive` | `PATCH /api/workflows/{workflowId}/archive` | write | — | json_pointer |
| `workflows` | `workflow_comment_create` | `POST /api/workflows/{workflowId}/comments` | write | — | json_pointer |
| `workflows` | `workflow_comment_list` | `GET /api/workflows/{workflowId}/comments` | read | — | json_pointer |
| `workflows` | `workflow_copy` | `POST /api/workflows/{workflowId}/copy` | write | — | json_pointer |
| `workflows` | `workflow_create` | `POST /api/users/{userId}/workflows` | write | — | json_pointer |
| `workflows` | `workflow_delete` | `DELETE /api/workflows/{workflowId}` | write | — | json_pointer |
| `workflows` | `workflow_documents_download` | `GET /api/workflows/{workflowId}/downloadDocuments` | read | — | json_pointer |
| `workflows` | `workflow_evidence_certificate_download` | `GET /api/workflows/{workflowId}/downloadEvidenceCertificate` | read | — | json_pointer |
| `workflows` | `workflow_evidences_download` | `GET /api/workflows/{workflowId}/downloadEvidences` | read | — | json_pointer |
| `workflows` | `workflow_get` | `GET /api/workflows/{workflowId}` | read | — | json_pointer |
| `workflows` | `workflow_invite_send` | `POST /api/workflows/{workflowId}/sendInvite` | write | — | json_pointer |
| `workflows` | `workflow_list` | `GET /api/workflows` | read | page_number | json_pointer |
| `workflows` | `workflow_refusal_unlock` | `POST /api/workflows/{workflowId}/steps/{stepId}/refuseUnlock` | write | — | json_pointer |
| `workflows` | `workflow_update` | `PATCH /api/workflows/{workflowId}` | write | — | json_pointer |

Écrites à la main et gardées : `account_whoami`, `document_upload`.

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `DELETE /api/accessTokens/{accessTokenId}` | jetons d'accès de l'API | réglages |
| `DELETE /api/bulks/{bulkId}` | lots de parapheurs, créés seulement depuis Goodflag | réglages |
| `DELETE /api/users/{userId}/loginTokens` | jetons de connexion d'une personne | réglages |
| `DELETE /api/workflows/{workflowId}/blobs` | envoi d'un fichier en morceaux : document_upload suffit sous la limite de taille d'un appel | réglages |
| `GET /api/accessTokens` | jetons d'accès de l'API | réglages |
| `GET /api/accessTokens/{accessTokenId}` | jetons d'accès de l'API | réglages |
| `GET /api/bulks` | lots de parapheurs, créés seulement depuis Goodflag | réglages |
| `GET /api/bulks/{bulkId}` | lots de parapheurs, créés seulement depuis Goodflag | réglages |
| `GET /api/bulks/{bulkId}/bundle` | lots de parapheurs, créés seulement depuis Goodflag | réglages |
| `GET /api/bulks/{bulkId}/data` | lots de parapheurs, créés seulement depuis Goodflag | réglages |
| `GET /api/bulks/{bulkId}/data/{bulkDataId}` | rend une adresse de téléchargement ouverte | réglages |
| `GET /api/documents/{documentId}/supportingParts/{partHash}` | pièce justificative remise par un destinataire (pièce d'identité possible) | réglages |
| `GET /api/tenants/{tenantId}` | réglages de la plateforme, dont le secret du fournisseur d'identité | réglages |
| `PATCH /api/accessTokens/{accessTokenId}` | jetons d'accès de l'API | réglages |
| `POST /api/documents/{documentId}/viewer` | rend une adresse de lecture ouverte | réglages |
| `POST /api/users/{userId}/accessTokens` | rend un jeton d'accès | réglages |
| `POST /api/users/{userId}/loginTokens` | rend un jeton de connexion d'une personne | réglages |
| `POST /api/workflows/bulks` | lot de parapheurs : corps non décrit | réglages |
| `POST /api/workflows/{workflowId}/blobs` | envoi d'un fichier en morceaux : document_upload suffit sous la limite de taille d'un appel | réglages |
| `POST /api/workflows/{workflowId}/blobs/parts` | envoi d'un fichier en morceaux : document_upload suffit sous la limite de taille d'un appel | réglages |
| `POST /api/workflows/{workflowId}/faceToFace/viewer` | rend l'adresse de signature en face à face | réglages |
| `POST /api/workflows/{workflowId}/invite` | rend l'adresse d'invitation d'un destinataire, qui porte son jeton (workflow_invite_send l'envoie sans la rendre) | réglages |
| `POST /api/workflows/{workflowId}/parts` | écrite à la main (document_upload) : envoi d'un fichier en multipart/form-data | réglages |
| `POST /api/workflows/{workflowId}/refuse` | refuse à la place d'une personne | réglages |

## Écarts depuis la génération précédente

Première génération (version `0.1.0`, spécification `1.22`).

## Points à relire

- [x] `auth` : moyens bearer : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai account_whoami ; « qui suis-je » absent
- [x] `i18n` : clés lyxal_i18n connect.goodflag.name, connect.goodflag.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : consent_page_list.items_per_page : valeur par défaut 50 (réglages [inputs.defaults]) ; contact_create.country : règle country_code_iso2 déduite du nom ; contact_list.items_country : règle country_code_iso2 déduite du nom ; contact_list.items_per_page : valeur par défaut 50 (réglages [inputs.defaults]) ; contact_list.items_phone_number : règle phone déduite du nom ; contact_update.country : règle country_code_iso2 déduite du nom ; document_list.items_per_page : valeur par défaut 50 (réglages [inputs.defaults]) ; group_list.items_per_page : valeur par défaut 50 (réglages [inputs.defaults]) ; layout_list.items_per_page : valeur par défaut 50 (réglages [inputs.defaults]) ; notification_list.items_per_page : valeur par défaut 50 (réglages [inputs.defaults]) ; organization_list.items_per_page : valeur par défaut 50 (réglages [inputs.defaults]) ; signature_profile_list.items_per_page : valeur par défaut 50 (réglages [inputs.defaults]) ; supporting_document_list.items_per_page : valeur par défaut 50 (réglages [inputs.defaults]) ; template_document_list.items_per_page : valeur par défaut 50 (réglages [inputs.defaults]) ; template_list.items_per_page : valeur par défaut 50 (réglages [inputs.defaults]) ; user_list.items_country : règle country_code_iso2 déduite du nom ; user_list.items_per_page : valeur par défaut 50 (réglages [inputs.defaults]) ; workflow_copy.steps[].recipients[].country : règle country_code_iso2 déduite du nom ; workflow_create.steps[].recipients[].country : règle country_code_iso2 déduite du nom ; workflow_list.items_per_page : valeur par défaut 50 (réglages [inputs.defaults]) ; workflow_update.steps[].recipients[].country : règle country_code_iso2 déduite du nom
- [x] `license` : licence de la spécification : aucune : non recopiée dans le dépôt (empreinte dans coverage.md)
- [x] `output` : document_download : réponse binaire, rendue { size, content_type, content_base64 } ; document_part_download : réponse binaire, rendue { size, content_type, content_base64 } ; workflow_documents_download : réponse binaire, rendue { size, content_type, content_base64 } ; workflow_evidence_certificate_download : réponse binaire, rendue { size, content_type, content_base64 } ; workflow_evidences_download : réponse binaire, rendue { size, content_type, content_base64 }
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 3} (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs secrets retirés des réponses (output.redact) : inviteUrl (1), sharedPassphrase (2)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : contact_delete, document_bulk_delete, document_delete, organization_delete, workflow_archive, workflow_copy, workflow_create, workflow_delete, workflow_invite_send, workflow_refusal_unlock, workflow_update
