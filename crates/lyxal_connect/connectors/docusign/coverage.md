# Couverture du connecteur `docusign`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Docusign eSignature REST API v2.1, version `1` (OpenAPI 3.0.3)
* Empreinte de la spécification : `sha256:7d1b090b754b93696b615c29fd10915fcaa8814ab95fb5b7cb2853a7f9e78c3b`
* Source : description écrite par Lyxal d'après https://raw.githubusercontent.com/docusign/OpenAPI-Specifications/master/esignature.rest.swagger-v2.1.json (lue le 2027-01-01)
* Licence de la spécification : aucune recopie dans le dépôt (empreinte dans coverage.md)
* Version du connecteur : `0.1.0`
* Opérations : 54 générées, 0 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `account` | `account_custom_field_list` | `GET /custom_fields` | read | — | json_pointer |
| `account` | `brand_list` | `GET /brands` | read | — | json_pointer |
| `account` | `group_list` | `GET /groups` | read | offset_limit | json_pointer |
| `account` | `group_user_list` | `GET /groups/{groupId}/users` | read | offset_limit | json_pointer |
| `account` | `signing_group_get` | `GET /signing_groups/{signingGroupId}` | read | — | json_pointer |
| `account` | `signing_group_list` | `GET /signing_groups` | read | — | json_pointer |
| `account` | `user_list` | `GET /users` | read | offset_limit | json_pointer |
| `bulk_send` | `bulk_send_batch_envelope_list` | `GET /bulk_send_batch/{bulkSendBatchId}/envelopes` | read | offset_limit | json_pointer |
| `bulk_send` | `bulk_send_batch_get` | `GET /bulk_send_batch/{bulkSendBatchId}` | read | — | json_pointer |
| `bulk_send` | `bulk_send_batch_list` | `GET /bulk_send_batch` | read | offset_limit | json_pointer |
| `bulk_send` | `bulk_send_list_create` | `POST /bulk_send_lists` | write | — | json_pointer |
| `bulk_send` | `bulk_send_list_delete` | `DELETE /bulk_send_lists/{bulkSendListId}` | write | — | json_pointer |
| `bulk_send` | `bulk_send_list_get` | `GET /bulk_send_lists/{bulkSendListId}` | read | — | json_pointer |
| `bulk_send` | `bulk_send_list_list` | `GET /bulk_send_lists` | read | — | json_pointer |
| `bulk_send` | `bulk_send_list_replace` | `PUT /bulk_send_lists/{bulkSendListId}` | write | — | json_pointer |
| `bulk_send` | `bulk_send_list_send` | `POST /bulk_send_lists/{bulkSendListId}/send` | write | — | json_pointer |
| `bulk_send` | `bulk_send_list_test` | `POST /bulk_send_lists/{bulkSendListId}/test` | read | — | json_pointer |
| `documents` | `document_delete` | `DELETE /envelopes/{envelopeId}/documents` | write | — | json_pointer |
| `documents` | `document_download` | `GET /envelopes/{envelopeId}/documents/{documentId}` | read | — | json_pointer |
| `documents` | `document_field_list` | `GET /envelopes/{envelopeId}/documents/{documentId}/tabs` | read | — | json_pointer |
| `documents` | `document_list` | `GET /envelopes/{envelopeId}/documents` | read | — | json_pointer |
| `documents` | `document_replace` | `PUT /envelopes/{envelopeId}/documents` | write | — | json_pointer |
| `documents` | `envelope_comment_download` | `GET /envelopes/{envelopeId}/comments/transcript` | read | — | json_pointer |
| `envelopes` | `envelope_audit_event_list` | `GET /envelopes/{envelopeId}/audit_events` | read | — | json_pointer |
| `envelopes` | `envelope_create` | `POST /envelopes` | write | — | json_pointer |
| `envelopes` | `envelope_custom_field_add` | `POST /envelopes/{envelopeId}/custom_fields` | write | — | json_pointer |
| `envelopes` | `envelope_custom_field_delete` | `DELETE /envelopes/{envelopeId}/custom_fields` | write | — | json_pointer |
| `envelopes` | `envelope_custom_field_list` | `GET /envelopes/{envelopeId}/custom_fields` | read | — | json_pointer |
| `envelopes` | `envelope_custom_field_update` | `PUT /envelopes/{envelopeId}/custom_fields` | write | — | json_pointer |
| `envelopes` | `envelope_form_data_get` | `GET /envelopes/{envelopeId}/form_data` | read | — | json_pointer |
| `envelopes` | `envelope_generated_field_list` | `GET /envelopes/{envelopeId}/docGenFormFields` | read | — | json_pointer |
| `envelopes` | `envelope_generated_field_update` | `PUT /envelopes/{envelopeId}/docGenFormFields` | write | — | json_pointer |
| `envelopes` | `envelope_get` | `GET /envelopes/{envelopeId}` | read | — | json_pointer |
| `envelopes` | `envelope_list` | `GET /envelopes` | read | offset_limit | json_pointer |
| `envelopes` | `envelope_notification_get` | `GET /envelopes/{envelopeId}/notification` | read | — | json_pointer |
| `envelopes` | `envelope_notification_set` | `PUT /envelopes/{envelopeId}/notification` | write | — | json_pointer |
| `envelopes` | `envelope_update` | `PUT /envelopes/{envelopeId}` | write | — | json_pointer |
| `folders` | `envelope_move` | `PUT /folders/{folderId}` | write | — | json_pointer |
| `folders` | `folder_envelope_list` | `GET /folders/{folderId}` | read | offset_limit | json_pointer |
| `folders` | `folder_list` | `GET /folders` | read | offset_limit | json_pointer |
| `recipients` | `recipient_add` | `POST /envelopes/{envelopeId}/recipients` | write | — | json_pointer |
| `recipients` | `recipient_delete` | `DELETE /envelopes/{envelopeId}/recipients` | write | — | json_pointer |
| `recipients` | `recipient_field_add` | `POST /envelopes/{envelopeId}/recipients/{recipientId}/tabs` | write | — | json_pointer |
| `recipients` | `recipient_field_list` | `GET /envelopes/{envelopeId}/recipients/{recipientId}/tabs` | read | — | json_pointer |
| `recipients` | `recipient_list` | `GET /envelopes/{envelopeId}/recipients` | read | — | json_pointer |
| `recipients` | `recipient_update` | `PUT /envelopes/{envelopeId}/recipients` | write | — | json_pointer |
| `templates` | `envelope_template_apply` | `POST /envelopes/{envelopeId}/templates` | write | — | json_pointer |
| `templates` | `template_create` | `POST /templates` | write | — | json_pointer |
| `templates` | `template_custom_field_list` | `GET /templates/{templateId}/custom_fields` | read | — | json_pointer |
| `templates` | `template_document_download` | `GET /templates/{templateId}/documents/{documentId}` | read | — | json_pointer |
| `templates` | `template_document_list` | `GET /templates/{templateId}/documents` | read | — | json_pointer |
| `templates` | `template_get` | `GET /templates/{templateId}` | read | — | json_pointer |
| `templates` | `template_list` | `GET /templates` | read | offset_limit | json_pointer |
| `templates` | `template_recipient_list` | `GET /templates/{templateId}/recipients` | read | — | json_pointer |

Écrites à la main et gardées : `envelope_changes`, `user_whoami`.

## Opérations exclues

Aucune.

## Écarts depuis la génération précédente

Première génération (version `0.1.0`, spécification `1`).

## Points à relire

- [x] `auth` : moyens oauth2_code : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai folder_list ; « qui suis-je » user_whoami
- [x] `cases` : aucun moyen rejouable par les cas enregistrés (bearer, clé, OAuth, session) : cas à écrire à la main
- [x] `effects` : POST /bulk_send_lists/{bulkSendListId}/test : effet read imposé par les réglages
- [x] `i18n` : clés lyxal_i18n connect.docusign.name, connect.docusign.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : bulk_send_list_create.bulk_copies[].recipients[].tabs[] : objet de plus de 4 niveaux, taille sérialisée bornée ; bulk_send_list_replace.bulk_copies[].recipients[].tabs[] : objet de plus de 4 niveaux, taille sérialisée bornée ; document_replace.documents[].documentBase64 : contenu de fichier en Base64, 4000000 caractères au plus (réglages [inputs] base64_content) ; envelope_create.documents[].documentBase64 : contenu de fichier en Base64, 4000000 caractères au plus (réglages [inputs] base64_content) ; envelope_create.recipients.signers[].tabs.checkboxTabs[] : objet de plus de 4 niveaux, taille sérialisée bornée ; envelope_create.recipients.signers[].tabs.companyTabs[] : objet de plus de 4 niveaux, taille sérialisée bornée ; envelope_create.recipients.signers[].tabs.dateSignedTabs[] : objet de plus de 4 niveaux, taille sérialisée bornée ; envelope_create.recipients.signers[].tabs.dateTabs[] : objet de plus de 4 niveaux, taille sérialisée bornée ; envelope_create.recipients.signers[].tabs.emailTabs[] : objet de plus de 4 niveaux, taille sérialisée bornée ; envelope_create.recipients.signers[].tabs.fullNameTabs[] : objet de plus de 4 niveaux, taille sérialisée bornée ; envelope_create.recipients.signers[].tabs.initialHereTabs[] : objet de plus de 4 niveaux, taille sérialisée bornée ; envelope_create.recipients.signers[].tabs.listTabs[] : objet de plus de 4 niveaux, taille sérialisée bornée ; envelope_create.recipients.signers[].tabs.numberTabs[] : objet de plus de 4 niveaux, taille sérialisée bornée ; envelope_create.recipients.signers[].tabs.radioGroupTabs[] : objet de plus de 4 niveaux, taille sérialisée bornée ; envelope_create.recipients.signers[].tabs.signHereTabs[] : objet de plus de 4 niveaux, taille sérialisée bornée ; envelope_create.recipients.signers[].tabs.textTabs[] : objet de plus de 4 niveaux, taille sérialisée bornée ; envelope_create.recipients.signers[].tabs.titleTabs[] : objet de plus de 4 niveaux, taille sérialisée bornée ; envelope_create.template_roles[].tabs.checkboxTabs[] : objet de plus de 4 niveaux, taille sérialisée bornée ; envelope_create.template_roles[].tabs.companyTabs[] : objet de plus de 4 niveaux, taille sérialisée bornée ; envelope_create.template_roles[].tabs.dateSignedTabs[] : objet de plus de 4 niveaux, taille sérialisée bornée ; envelope_create.template_roles[].tabs.dateTabs[] : objet de plus de 4 niveaux, taille sérialisée bornée ; envelope_create.template_roles[].tabs.emailTabs[] : objet de plus de 4 niveaux, taille sérialisée bornée ; envelope_create.template_roles[].tabs.fullNameTabs[] : objet de plus de 4 niveaux, taille sérialisée bornée ; envelope_create.template_roles[].tabs.initialHereTabs[] : objet de plus de 4 niveaux, taille sérialisée bornée ; envelope_create.template_roles[].tabs.listTabs[] : objet de plus de 4 niveaux, taille sérialisée bornée ; envelope_create.template_roles[].tabs.numberTabs[] : objet de plus de 4 niveaux, taille sérialisée bornée ; envelope_create.template_roles[].tabs.radioGroupTabs[] : objet de plus de 4 niveaux, taille sérialisée bornée ; envelope_create.template_roles[].tabs.signHereTabs[] : objet de plus de 4 niveaux, taille sérialisée bornée ; envelope_create.template_roles[].tabs.textTabs[] : objet de plus de 4 niveaux, taille sérialisée bornée ; envelope_create.template_roles[].tabs.titleTabs[] : objet de plus de 4 niveaux, taille sérialisée bornée ; recipient_add.signers[].tabs.checkboxTabs[] : objet de plus de 4 niveaux, taille sérialisée bornée ; recipient_add.signers[].tabs.companyTabs[] : objet de plus de 4 niveaux, taille sérialisée bornée ; recipient_add.signers[].tabs.dateSignedTabs[] : objet de plus de 4 niveaux, taille sérialisée bornée ; recipient_add.signers[].tabs.dateTabs[] : objet de plus de 4 niveaux, taille sérialisée bornée ; recipient_add.signers[].tabs.emailTabs[] : objet de plus de 4 niveaux, taille sérialisée bornée ; recipient_add.signers[].tabs.fullNameTabs[] : objet de plus de 4 niveaux, taille sérialisée bornée ; recipient_add.signers[].tabs.initialHereTabs[] : objet de plus de 4 niveaux, taille sérialisée bornée ; recipient_add.signers[].tabs.listTabs[] : objet de plus de 4 niveaux, taille sérialisée bornée ; recipient_add.signers[].tabs.numberTabs[] : objet de plus de 4 niveaux, taille sérialisée bornée ; recipient_add.signers[].tabs.radioGroupTabs[] : objet de plus de 4 niveaux, taille sérialisée bornée ; recipient_add.signers[].tabs.signHereTabs[] : objet de plus de 4 niveaux, taille sérialisée bornée ; recipient_add.signers[].tabs.textTabs[] : objet de plus de 4 niveaux, taille sérialisée bornée ; recipient_add.signers[].tabs.titleTabs[] : objet de plus de 4 niveaux, taille sérialisée bornée ; recipient_update.signers[].tabs.checkboxTabs[] : objet de plus de 4 niveaux, taille sérialisée bornée ; recipient_update.signers[].tabs.companyTabs[] : objet de plus de 4 niveaux, taille sérialisée bornée ; recipient_update.signers[].tabs.dateSignedTabs[] : objet de plus de 4 niveaux, taille sérialisée bornée ; recipient_update.signers[].tabs.dateTabs[] : objet de plus de 4 niveaux, taille sérialisée bornée ; recipient_update.signers[].tabs.emailTabs[] : objet de plus de 4 niveaux, taille sérialisée bornée ; recipient_update.signers[].tabs.fullNameTabs[] : objet de plus de 4 niveaux, taille sérialisée bornée ; recipient_update.signers[].tabs.initialHereTabs[] : objet de plus de 4 niveaux, taille sérialisée bornée ; recipient_update.signers[].tabs.listTabs[] : objet de plus de 4 niveaux, taille sérialisée bornée ; recipient_update.signers[].tabs.numberTabs[] : objet de plus de 4 niveaux, taille sérialisée bornée ; recipient_update.signers[].tabs.radioGroupTabs[] : objet de plus de 4 niveaux, taille sérialisée bornée ; recipient_update.signers[].tabs.signHereTabs[] : objet de plus de 4 niveaux, taille sérialisée bornée ; recipient_update.signers[].tabs.textTabs[] : objet de plus de 4 niveaux, taille sérialisée bornée ; recipient_update.signers[].tabs.titleTabs[] : objet de plus de 4 niveaux, taille sérialisée bornée ; template_create.documents[].documentBase64 : contenu de fichier en Base64, 4000000 caractères au plus (réglages [inputs] base64_content) ; template_create.recipients.signers[].tabs.checkboxTabs[] : objet de plus de 4 niveaux, taille sérialisée bornée ; template_create.recipients.signers[].tabs.companyTabs[] : objet de plus de 4 niveaux, taille sérialisée bornée ; template_create.recipients.signers[].tabs.dateSignedTabs[] : objet de plus de 4 niveaux, taille sérialisée bornée ; template_create.recipients.signers[].tabs.dateTabs[] : objet de plus de 4 niveaux, taille sérialisée bornée ; template_create.recipients.signers[].tabs.emailTabs[] : objet de plus de 4 niveaux, taille sérialisée bornée ; template_create.recipients.signers[].tabs.fullNameTabs[] : objet de plus de 4 niveaux, taille sérialisée bornée ; template_create.recipients.signers[].tabs.initialHereTabs[] : objet de plus de 4 niveaux, taille sérialisée bornée ; template_create.recipients.signers[].tabs.listTabs[] : objet de plus de 4 niveaux, taille sérialisée bornée ; template_create.recipients.signers[].tabs.numberTabs[] : objet de plus de 4 niveaux, taille sérialisée bornée ; template_create.recipients.signers[].tabs.radioGroupTabs[] : objet de plus de 4 niveaux, taille sérialisée bornée ; template_create.recipients.signers[].tabs.signHereTabs[] : objet de plus de 4 niveaux, taille sérialisée bornée ; template_create.recipients.signers[].tabs.textTabs[] : objet de plus de 4 niveaux, taille sérialisée bornée ; template_create.recipients.signers[].tabs.titleTabs[] : objet de plus de 4 niveaux, taille sérialisée bornée
- [x] `license` : licence de la spécification : aucune recopie dans le dépôt (empreinte dans coverage.md)
- [x] `output` : brand_list : réponse entière (senderBrandIdDefault à côté de brands) ; bulk_send_list_test : réponse entière (canBeSent à côté de validationErrors) ; document_download : réponse binaire, rendue { size, content_type, content_base64 } ; document_list : réponse entière (envelopeId à côté de envelopeDocuments) ; envelope_comment_download : réponse binaire, rendue { size, content_type, content_base64 } ; template_document_download : réponse binaire, rendue { size, content_type, content_base64 } ; template_document_list : réponse entière (templateId à côté de templateDocuments) ; template_recipient_list : réponse entière (recipientCount à côté de signers)
- [x] `pagination` : bulk_send_list_list : liste sans pagination reconnue (none) ; envelope_audit_event_list : liste sans pagination reconnue (none) ; signing_group_list : liste sans pagination reconnue (none)
- [x] `polling` : déclencheurs polling proposés (opération de liste à réponse propre { items, cursor }, CONNECTORS.md §15) : template_list (modified_from_date)
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 1, "wait": {"header": "x-ratelimit-reset", "unit": "unix_seconds"}} (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs secrets retirés des réponses (output.redact) : accessCode (30), embeddedRecipientStartURL (30), lockToken (30), powerFormUrl (30), recipientSigningUri (30)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : bulk_send_list_delete, bulk_send_list_send, document_delete, document_replace, envelope_create, envelope_custom_field_delete, envelope_move, envelope_notification_set, envelope_update, recipient_add, recipient_delete, recipient_update
