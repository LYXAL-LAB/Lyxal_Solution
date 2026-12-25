# Couverture du connecteur `yousign`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Public Api v3, version `3.0` (OpenAPI 3.0.0)
* Empreinte de la spécification : `sha256:5b106f1651ae94ff50001e68f58b62243ecdf54839ce36447809964554873585`
* Source : https://developers.youtrust.com/openapi/public-api-v3.json (version 3.0, téléchargée le 2026-12-21, non recopiée)
* Licence de la spécification : propriétaire (conditions de Yousign, https://youtrust.com/terms) : non recopiée dans le dépôt, lue pour les noms, chemins et schémas
* Version du connecteur : `0.1.0`
* Opérations : 161 générées, 17 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `archives` | `archive_download` | `GET /archives/{archivedFileId}/download` | read | — | json_pointer |
| `contacts` | `contact_create` | `POST /contacts` | write | — | json_pointer |
| `contacts` | `contact_delete` | `DELETE /contacts/{contactId}` | write | — | json_pointer |
| `contacts` | `contact_get` | `GET /contacts/{contactId}` | read | — | json_pointer |
| `contacts` | `contact_list` | `GET /contacts` | read | page_token | json_pointer |
| `contacts` | `contact_update` | `PATCH /contacts/{contactId}` | write | — | json_pointer |
| `electronic_seals` | `electronic_seal_audit_trail_download` | `GET /electronic_seals/{electronicSealId}/audit_trails/download` | read | — | json_pointer |
| `electronic_seals` | `electronic_seal_audit_trail_list` | `GET /electronic_seals/{electronicSealId}/audit_trails` | read | — | json_pointer |
| `electronic_seals` | `electronic_seal_create` | `POST /electronic_seals` | write | — | json_pointer |
| `electronic_seals` | `electronic_seal_document_create` | `POST /electronic_seal_documents` | write | — | json_pointer |
| `electronic_seals` | `electronic_seal_document_delete` | `DELETE /electronic_seal_documents/{electronicSealDocumentId}` | write | — | json_pointer |
| `electronic_seals` | `electronic_seal_document_download` | `GET /electronic_seal_documents/{electronicSealDocumentId}/download` | read | — | json_pointer |
| `electronic_seals` | `electronic_seal_get` | `GET /electronic_seals/{electronicSealId}` | read | — | json_pointer |
| `electronic_seals` | `electronic_seal_image_delete` | `DELETE /electronic_seal_images/{electronicSealImageId}` | write | — | json_pointer |
| `electronic_seals` | `electronic_seal_image_download` | `GET /electronic_seal_images/{electronicSealImageId}/download` | read | — | json_pointer |
| `electronic_seals` | `electronic_seal_image_list` | `GET /electronic_seal_images` | read | page_token | json_pointer |
| `electronic_seals` | `electronic_seal_image_preview_create` | `POST /electronic_seal_images/preview` | write | — | json_pointer |
| `signature_requests` | `signature_request_activate` | `POST /signature_requests/{signatureRequestId}/activate` | write | — | json_pointer |
| `signature_requests` | `signature_request_approver_create` | `POST /signature_requests/{signatureRequestId}/approvers` | write | — | json_pointer |
| `signature_requests` | `signature_request_approver_delete` | `DELETE /signature_requests/{signatureRequestId}/approvers/{approverId}` | write | — | json_pointer |
| `signature_requests` | `signature_request_approver_get` | `GET /signature_requests/{signatureRequestId}/approvers/{approverId}` | read | — | json_pointer |
| `signature_requests` | `signature_request_approver_list` | `GET /signature_requests/{signatureRequestId}/approvers` | read | — | json_pointer |
| `signature_requests` | `signature_request_approver_send_reminder` | `POST /signature_requests/{signatureRequestId}/approvers/{approverId}/send_reminder` | write | — | json_pointer |
| `signature_requests` | `signature_request_approver_update` | `PATCH /signature_requests/{signatureRequestId}/approvers/{approverId}` | write | — | json_pointer |
| `signature_requests` | `signature_request_audit_trail_download` | `GET /signature_requests/{signatureRequestId}/audit_trails/download` | read | — | json_pointer |
| `signature_requests` | `signature_request_cancel` | `POST /signature_requests/{signatureRequestId}/cancel` | write | — | json_pointer |
| `signature_requests` | `signature_request_consent_request_create` | `POST /signature_requests/{signatureRequestId}/consent_requests` | write | — | json_pointer |
| `signature_requests` | `signature_request_consent_request_delete` | `DELETE /signature_requests/{signatureRequestId}/consent_requests/{consentRequestId}` | write | — | json_pointer |
| `signature_requests` | `signature_request_consent_request_list` | `GET /signature_requests/{signatureRequestId}/consent_requests` | read | — | json_pointer |
| `signature_requests` | `signature_request_consent_request_signer_delete` | `DELETE /signature_requests/{signatureRequestId}/consent_requests/{consentRequestId}/signers/{signerId}` | write | — | json_pointer |
| `signature_requests` | `signature_request_consent_request_signer_update` | `PUT /signature_requests/{signatureRequestId}/consent_requests/{consentRequestId}/signers/{signerId}` | write | — | json_pointer |
| `signature_requests` | `signature_request_consent_request_update` | `PATCH /signature_requests/{signatureRequestId}/consent_requests/{consentRequestId}` | write | — | json_pointer |
| `signature_requests` | `signature_request_create` | `POST /signature_requests` | write | — | json_pointer |
| `signature_requests` | `signature_request_delete` | `DELETE /signature_requests/{signatureRequestId}` | write | — | json_pointer |
| `signature_requests` | `signature_request_document_create` | `POST /signature_requests/{signatureRequestId}/documents` | write | — | json_pointer |
| `signature_requests` | `signature_request_document_delete` | `DELETE /signature_requests/{signatureRequestId}/documents/{documentId}` | write | — | json_pointer |
| `signature_requests` | `signature_request_document_download` | `GET /signature_requests/{signatureRequestId}/documents/{documentId}/download` | read | — | json_pointer |
| `signature_requests` | `signature_request_document_field_answer` | `POST /signature_requests/{signatureRequestId}/documents/{documentId}/fields/{fieldId}/answer` | write | — | json_pointer |
| `signature_requests` | `signature_request_document_field_create` | `POST /signature_requests/{signatureRequestId}/documents/{documentId}/fields` | write | — | json_pointer |
| `signature_requests` | `signature_request_document_field_delete` | `DELETE /signature_requests/{signatureRequestId}/documents/{documentId}/fields/{fieldId}` | write | — | json_pointer |
| `signature_requests` | `signature_request_document_field_list` | `GET /signature_requests/{signatureRequestId}/documents/{documentId}/fields` | read | page_token | json_pointer |
| `signature_requests` | `signature_request_document_field_update` | `PATCH /signature_requests/{signatureRequestId}/documents/{documentId}/fields/{fieldId}` | write | — | json_pointer |
| `signature_requests` | `signature_request_document_get` | `GET /signature_requests/{signatureRequestId}/documents/{documentId}` | read | — | json_pointer |
| `signature_requests` | `signature_request_document_list` | `GET /signature_requests/{signatureRequestId}/documents` | read | — | json_pointer |
| `signature_requests` | `signature_request_document_request_create` | `POST /signature_requests/{signatureRequestId}/document_requests` | write | — | json_pointer |
| `signature_requests` | `signature_request_document_request_delete` | `DELETE /signature_requests/{signatureRequestId}/document_requests/{documentRequestId}` | write | — | json_pointer |
| `signature_requests` | `signature_request_document_request_list` | `GET /signature_requests/{signatureRequestId}/document_requests` | read | — | json_pointer |
| `signature_requests` | `signature_request_document_request_signer_delete` | `DELETE /signature_requests/{signatureRequestId}/document_requests/{documentRequestId}/signers/{signerId}` | write | — | json_pointer |
| `signature_requests` | `signature_request_document_request_signer_update` | `PUT /signature_requests/{signatureRequestId}/document_requests/{documentRequestId}/signers/{signerId}` | write | — | json_pointer |
| `signature_requests` | `signature_request_document_request_update` | `PATCH /signature_requests/{signatureRequestId}/document_requests/{documentRequestId}` | write | — | json_pointer |
| `signature_requests` | `signature_request_document_update` | `PATCH /signature_requests/{signatureRequestId}/documents/{documentId}` | write | — | json_pointer |
| `signature_requests` | `signature_request_documents_download` | `GET /signature_requests/{signatureRequestId}/documents/download` | read | — | json_pointer |
| `signature_requests` | `signature_request_follower_create` | `POST /signature_requests/{signatureRequestId}/followers` | write | — | json_pointer |
| `signature_requests` | `signature_request_follower_list` | `GET /signature_requests/{signatureRequestId}/followers` | read | — | json_pointer |
| `signature_requests` | `signature_request_get` | `GET /signature_requests/{signatureRequestId}` | read | — | json_pointer |
| `signature_requests` | `signature_request_list` | `GET /signature_requests` | read | page_token | json_pointer |
| `signature_requests` | `signature_request_metadata_create` | `POST /signature_requests/{signatureRequestId}/metadata` | write | — | json_pointer |
| `signature_requests` | `signature_request_metadata_delete` | `DELETE /signature_requests/{signatureRequestId}/metadata` | write | — | json_pointer |
| `signature_requests` | `signature_request_metadata_get` | `GET /signature_requests/{signatureRequestId}/metadata` | read | — | json_pointer |
| `signature_requests` | `signature_request_metadata_update` | `PUT /signature_requests/{signatureRequestId}/metadata` | write | — | json_pointer |
| `signature_requests` | `signature_request_pause` | `POST /signature_requests/{signatureRequestId}/pause` | write | — | json_pointer |
| `signature_requests` | `signature_request_reactivate` | `POST /signature_requests/{signatureRequestId}/reactivate` | write | — | json_pointer |
| `signature_requests` | `signature_request_resume` | `POST /signature_requests/{signatureRequestId}/resume` | write | — | json_pointer |
| `signature_requests` | `signature_request_signer_audit_trail_download` | `GET /signature_requests/{signatureRequestId}/signers/{signerId}/audit_trails/download` | read | — | json_pointer |
| `signature_requests` | `signature_request_signer_audit_trail_list` | `GET /signature_requests/{signatureRequestId}/signers/{signerId}/audit_trails` | read | — | json_pointer |
| `signature_requests` | `signature_request_signer_create` | `POST /signature_requests/{signatureRequestId}/signers` | write | — | json_pointer |
| `signature_requests` | `signature_request_signer_delete` | `DELETE /signature_requests/{signatureRequestId}/signers/{signerId}` | write | — | json_pointer |
| `signature_requests` | `signature_request_signer_document_delete` | `DELETE /signature_requests/{signatureRequestId}/signers/{signerId}/documents` | write | — | json_pointer |
| `signature_requests` | `signature_request_signer_document_download` | `GET /signature_requests/{signatureRequestId}/signers/{signerId}/documents/{signerDocumentId}/download` | read | — | json_pointer |
| `signature_requests` | `signature_request_signer_document_list` | `GET /signature_requests/{signatureRequestId}/signers/{signerId}/documents` | read | — | json_pointer |
| `signature_requests` | `signature_request_signer_get` | `GET /signature_requests/{signatureRequestId}/signers/{signerId}` | read | — | json_pointer |
| `signature_requests` | `signature_request_signer_list` | `GET /signature_requests/{signatureRequestId}/signers` | read | — | json_pointer |
| `signature_requests` | `signature_request_signer_send_otp` | `POST /signature_requests/{signatureRequestId}/signers/{signerId}/send_otp` | write | — | json_pointer |
| `signature_requests` | `signature_request_signer_send_reminder` | `POST /signature_requests/{signatureRequestId}/signers/{signerId}/send_reminder` | write | — | json_pointer |
| `signature_requests` | `signature_request_signer_sign` | `POST /signature_requests/{signatureRequestId}/signers/{signerId}/sign` | write | — | json_pointer |
| `signature_requests` | `signature_request_signer_unblock_identification` | `POST /signature_requests/{signatureRequestId}/signers/{signerId}/unblock_identification` | write | — | json_pointer |
| `signature_requests` | `signature_request_signer_update` | `PATCH /signature_requests/{signatureRequestId}/signers/{signerId}` | write | — | json_pointer |
| `signature_requests` | `signature_request_signer_verified_identity_proof_download` | `GET /signature_requests/{signatureRequestId}/signers/{signerId}/verified_identity_proof/download` | read | — | json_pointer |
| `signature_requests` | `signature_request_smart_anchor_list` | `GET /signature_requests/{signatureRequestId}/smart_anchors` | read | — | json_pointer |
| `signature_requests` | `signature_request_update` | `PATCH /signature_requests/{signatureRequestId}` | write | — | json_pointer |
| `templates` | `template_get` | `GET /templates/{templateId}` | read | — | json_pointer |
| `templates` | `template_list` | `GET /templates` | read | page_token | json_pointer |
| `templates` | `workflow_session_create` | `POST /workflow_sessions` | write | — | json_pointer |
| `templates` | `workflow_session_get` | `GET /workflow_sessions/{workflowSessionId}` | read | — | json_pointer |
| `templates` | `workflow_session_link_list` | `GET /workflow_sessions/{workflowSessionId}/links` | read | — | json_pointer |
| `templates` | `workflow_session_list` | `GET /workflow_sessions` | read | — | json_pointer |
| `templates` | `workflow_session_resolve_action` | `POST /workflow_sessions/{workflowSessionId}/resolve_action` | write | — | json_pointer |
| `templates` | `workflow_template_list` | `GET /workflow_templates` | read | — | json_pointer |
| `verifications` | `document_analyse_create` | `POST /document_analyses` | write | — | json_pointer |
| `verifications` | `document_analyse_get` | `GET /document_analyses/{documentAnalysisId}` | read | — | json_pointer |
| `verifications` | `document_analyse_list` | `GET /document_analyses` | read | page_token | json_pointer |
| `verifications` | `monitoring_natural_person_cancel` | `POST /monitorings/natural_persons/{naturalPersonMonitoringId}/cancel` | write | — | json_pointer |
| `verifications` | `monitoring_natural_person_create` | `POST /monitorings/natural_persons` | write | — | json_pointer |
| `verifications` | `monitoring_natural_person_list` | `GET /monitorings/natural_persons` | read | page_token | json_pointer |
| `verifications` | `verification_audit_trail_get` | `GET /verifications/{verificationType}/{verificationId}/audit_trail` | read | — | json_pointer |
| `verifications` | `verification_bank_account_lookup_create` | `POST /verifications/bank_account_lookups` | write | — | json_pointer |
| `verifications` | `verification_bank_account_lookup_get` | `GET /verifications/bank_account_lookups/{bankAccountLookupVerificationId}` | read | — | json_pointer |
| `verifications` | `verification_bank_account_lookup_list` | `GET /verifications/bank_account_lookups` | read | page_token | json_pointer |
| `verifications` | `verification_company_create` | `POST /verifications/companies` | write | — | json_pointer |
| `verifications` | `verification_company_get` | `GET /verifications/companies/{companyVerificationId}` | read | — | json_pointer |
| `verifications` | `verification_company_list` | `GET /verifications/companies` | read | page_token | json_pointer |
| `verifications` | `verification_identity_document_create` | `POST /verifications/identity_documents` | write | — | json_pointer |
| `verifications` | `verification_identity_document_get` | `GET /verifications/identity_documents/{identityDocumentVerificationId}` | read | — | json_pointer |
| `verifications` | `verification_identity_document_list` | `GET /verifications/identity_documents` | read | page_token | json_pointer |
| `verifications` | `verification_identity_video_create` | `POST /verifications/identity_videos` | write | — | json_pointer |
| `verifications` | `verification_identity_video_get` | `GET /verifications/identity_videos/{identityVideoVerificationId}` | read | — | json_pointer |
| `verifications` | `verification_identity_video_list` | `GET /verifications/identity_videos` | read | page_token | json_pointer |
| `verifications` | `verification_proofs_of_address_create` | `POST /verifications/proofs_of_address` | write | — | json_pointer |
| `verifications` | `verification_proofs_of_address_get` | `GET /verifications/proofs_of_address/{proofOfAddressVerificationId}` | read | — | json_pointer |
| `verifications` | `verification_proofs_of_address_list` | `GET /verifications/proofs_of_address` | read | page_token | json_pointer |
| `verifications` | `verification_signatures_seal_get` | `GET /verifications/signatures_seals/{signatureSealVerificationId}` | read | — | json_pointer |
| `verifications` | `verification_signatures_seal_list` | `GET /verifications/signatures_seals` | read | page_token | json_pointer |
| `verifications` | `verification_watchlist_create` | `POST /verifications/watchlists` | write | — | json_pointer |
| `verifications` | `verification_watchlist_get` | `GET /verifications/watchlists/{watchlistVerificationId}` | read | — | json_pointer |
| `verifications` | `verification_watchlist_list` | `GET /verifications/watchlists` | read | page_token | json_pointer |
| `verifications` | `workflow_session_applicant_create` | `POST /workflow_sessions/{workflowSessionId}/applicants` | write | — | json_pointer |
| `verifications` | `workflow_session_applicant_get` | `GET /workflow_sessions/{workflowSessionId}/applicants/{applicantId}` | read | — | json_pointer |
| `verifications` | `workflow_session_applicant_list` | `GET /workflow_sessions/{workflowSessionId}/applicants` | read | page_token | json_pointer |
| `verifications` | `workflow_session_applicant_update` | `PATCH /workflow_sessions/{workflowSessionId}/applicants/{applicantId}` | write | — | json_pointer |
| `workspace` | `consumption_addon_list` | `GET /consumptions/addons` | read | — | json_pointer |
| `workspace` | `consumption_detail_get` | `GET /consumptions/detail` | read | page_token | json_pointer |
| `workspace` | `consumption_record_electronic_seal_list` | `GET /consumptions/records/electronic_seals` | read | page_token | json_pointer |
| `workspace` | `consumption_record_identification_list` | `GET /consumptions/records/identifications` | read | page_token | json_pointer |
| `workspace` | `consumption_record_invited_signer_list` | `GET /consumptions/records/invited_signers` | read | page_token | json_pointer |
| `workspace` | `custom_experience_create` | `POST /custom_experiences` | write | — | json_pointer |
| `workspace` | `custom_experience_delete` | `DELETE /custom_experiences/{customExperienceId}` | write | — | json_pointer |
| `workspace` | `custom_experience_get` | `GET /custom_experiences/{customExperienceId}` | read | — | json_pointer |
| `workspace` | `custom_experience_list` | `GET /custom_experiences` | read | page_token | json_pointer |
| `workspace` | `custom_experience_logo_delete` | `DELETE /custom_experiences/{customExperienceId}/logo` | write | — | json_pointer |
| `workspace` | `custom_experience_update` | `PATCH /custom_experiences/{customExperienceId}` | write | — | json_pointer |
| `workspace` | `custom_property_create` | `POST /custom_properties` | write | — | json_pointer |
| `workspace` | `custom_property_delete` | `DELETE /custom_properties/{customPropertyId}` | write | — | json_pointer |
| `workspace` | `custom_property_get` | `GET /custom_properties/{customPropertyId}` | read | — | json_pointer |
| `workspace` | `custom_property_list` | `GET /custom_properties` | read | page_token | json_pointer |
| `workspace` | `custom_property_update` | `PATCH /custom_properties/{customPropertyId}` | write | — | json_pointer |
| `workspace` | `label_create` | `POST /labels` | write | — | json_pointer |
| `workspace` | `label_delete` | `DELETE /labels/{labelId}` | write | — | json_pointer |
| `workspace` | `label_get` | `GET /labels/{labelId}` | read | — | json_pointer |
| `workspace` | `label_list` | `GET /labels` | read | page_token | json_pointer |
| `workspace` | `label_update` | `PATCH /labels/{labelId}` | write | — | json_pointer |
| `workspace` | `signature_request_label_delete` | `DELETE /signature_requests/{signatureRequestId}/labels/{labelId}` | write | — | json_pointer |
| `workspace` | `signature_request_label_list` | `GET /signature_requests/{signatureRequestId}/labels` | read | — | json_pointer |
| `workspace` | `signature_request_label_update` | `PUT /signature_requests/{signatureRequestId}/labels/{labelId}` | write | — | json_pointer |
| `workspace` | `user_create` | `POST /users` | write | — | json_pointer |
| `workspace` | `user_delete` | `DELETE /users/{userId}` | write | — | json_pointer |
| `workspace` | `user_get` | `GET /users/{userId}` | read | — | json_pointer |
| `workspace` | `user_invitation_get` | `GET /users/invitations/{invitationId}` | read | — | json_pointer |
| `workspace` | `user_invitation_list` | `GET /users/invitations` | read | page_token | json_pointer |
| `workspace` | `user_invitation_of_user_get` | `GET /users/{userId}/invitation` | read | — | json_pointer |
| `workspace` | `user_list` | `GET /users` | read | page_token | json_pointer |
| `workspace` | `user_update` | `PATCH /users/{userId}` | write | — | json_pointer |
| `workspace` | `webhook_delete` | `DELETE /webhooks/{webhookId}` | write | — | json_pointer |
| `workspace` | `workspace_create` | `POST /workspaces` | write | — | json_pointer |
| `workspace` | `workspace_default_create` | `POST /workspaces/default` | write | — | json_pointer |
| `workspace` | `workspace_default_get` | `GET /workspaces/default` | read | — | json_pointer |
| `workspace` | `workspace_delete` | `DELETE /workspaces/{workspaceId}` | write | — | json_pointer |
| `workspace` | `workspace_get` | `GET /workspaces/{workspaceId}` | read | — | json_pointer |
| `workspace` | `workspace_list` | `GET /workspaces` | read | page_token | json_pointer |
| `workspace` | `workspace_update` | `PATCH /workspaces/{workspaceId}` | write | — | json_pointer |
| `workspace` | `workspace_user_delete` | `DELETE /workspaces/{workspaceId}/users/{userId}` | write | — | json_pointer |
| `workspace` | `workspace_user_update` | `PUT /workspaces/{workspaceId}/users/{userId}` | write | — | json_pointer |

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `GET /consumptions` | dépréciée par la spécification | automatique |
| `GET /consumptions/export` | dépréciée par la spécification | automatique |
| `GET /signature_requests/{signatureRequestId}/embedded_preparation_link` | rend une adresse qui ouvre une session sans connexion, seul objet de l'opération : jamais par la sortie d'une opération | réglages |
| `GET /verifications/bank_accounts` | dépréciée par la spécification | automatique |
| `GET /verifications/bank_accounts/{bankAccountVerificationId}` | dépréciée par la spécification | automatique |
| `GET /webhooks` | rend le secret de signature des abonnements (secret_key) : jamais par la sortie d'une opération | réglages |
| `GET /webhooks/{webhookId}` | rend le secret de signature de l'abonnement (secret_key) : jamais par la sortie d'une opération | réglages |
| `PATCH /webhooks/{webhookId}` | rend le secret de signature de l'abonnement (secret_key) : jamais par la sortie d'une opération | réglages |
| `POST /archives` | corps multipart/form-data : fonction propre ou encodeur à écrire à la main | automatique |
| `POST /custom_experiences/{customExperienceId}/logo` | corps multipart/form-data : fonction propre ou encodeur à écrire à la main | automatique |
| `POST /documents` | dépréciée par la spécification | automatique |
| `POST /electronic_seal_images` | corps multipart/form-data : fonction propre ou encodeur à écrire à la main | automatique |
| `POST /signature_requests/{signatureRequestId}/documents/{documentId}/replace` | corps multipart/form-data : fonction propre ou encodeur à écrire à la main | automatique |
| `POST /signature_requests/{signatureRequestId}/signers/{signerId}/identity_verification` | corps multipart/form-data : fonction propre ou encodeur à écrire à la main | automatique |
| `POST /verifications/bank_accounts` | dépréciée par la spécification | automatique |
| `POST /verifications/signatures_seals` | corps multipart/form-data : fonction propre ou encodeur à écrire à la main | automatique |
| `POST /webhooks` | rend le secret de signature de l'abonnement (secret_key) : abonnement tenu en Rust à venir (ROADMAP) | réglages |

## Écarts depuis la génération précédente

Version `0.1.1` (spécification `3.0`) : ajouts ou modifications compatibles.
* Modifiées : `archive_download`, `electronic_seal_audit_trail_download`, `electronic_seal_document_download`, `electronic_seal_image_download`, `electronic_seal_image_preview_create`, `signature_request_approver_send_reminder`, `signature_request_audit_trail_download`, `signature_request_document_download`, `signature_request_documents_download`, `signature_request_signer_audit_trail_download`, `signature_request_signer_document_download`, `signature_request_signer_send_reminder`, `signature_request_signer_verified_identity_proof_download`, `verification_audit_trail_get`

## Points à relire

- [x] `auth` : moyens bearer : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai workspace_list ; « qui suis-je » absent
- [x] `cases` : textes d'exemple remplacés par des textes fictifs ([cases.replace]) : 9
- [x] `core` : règle manquante du Core (signalée au CTO, non ajoutée) : uuid en texte (la règle uuid du Core n'accepte qu'un UUID natif) : remplacé par regex
- [x] `excluded` : exclusions automatiques à confirmer (ou opérations à écrire à la main) : GET /consumptions, GET /consumptions/export, GET /verifications/bank_accounts, GET /verifications/bank_accounts/{bankAccountVerificationId}, POST /archives, POST /custom_experiences/{customExperienceId}/logo, POST /documents, POST /electronic_seal_images, POST /signature_requests/{signatureRequestId}/documents/{documentId}/replace, POST /signature_requests/{signatureRequestId}/signers/{signerId}/identity_verification, POST /verifications/bank_accounts, POST /verifications/signatures_seals
- [x] `i18n` : clés lyxal_i18n connect.yousign.name, connect.yousign.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : consumption_record_electronic_seal_list : paramètre objet created_at (deepObject) non repris ; consumption_record_identification_list : paramètre objet created_at (deepObject) non repris ; consumption_record_invited_signer_list : paramètre objet created_at (deepObject) non repris ; contact_create.first_name : motif sans espace en tête ni en fin réécrit sans anticipation (refusée par SurrealDB) ; contact_create.last_name : motif sans espace en tête ni en fin réécrit sans anticipation (refusée par SurrealDB) ; contact_create.phone_number : règle phone déduite du nom ; contact_update.first_name : motif sans espace en tête ni en fin réécrit sans anticipation (refusée par SurrealDB) ; contact_update.last_name : motif sans espace en tête ni en fin réécrit sans anticipation (refusée par SurrealDB) ; contact_update.phone_number : règle phone déduite du nom ; document_analyse_list : paramètre objet status (deepObject) non repris ; document_analyse_list : paramètre objet type (deepObject) non repris ; document_analyse_list : paramètre objet workflow_session_id (deepObject) non repris ; document_analyse_list : paramètre objet workspace_id (deepObject) non repris ; label_list : paramètre objet name (deepObject) non repris ; monitoring_natural_person_list : paramètre objet status (deepObject) non repris ; monitoring_natural_person_list : paramètre objet workspace_id (deepObject) non repris ; signature_request_approver_update.identity_pool[].phone_number : règle phone déduite du nom ; signature_request_approver_update.info.phone_number : règle phone déduite du nom ; signature_request_document_create.name : motif sans espace en tête ni en fin réécrit sans anticipation (refusée par SurrealDB) ; signature_request_document_field_answer.value : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; signature_request_document_field_list : paramètre objet name (deepObject) non repris ; signature_request_document_field_list : paramètre objet signer_id (deepObject) non repris ; signature_request_document_field_list : paramètre objet type (deepObject) non repris ; signature_request_document_list : paramètre objet nature (deepObject) non repris ; signature_request_document_update.name : motif sans espace en tête ni en fin réécrit sans anticipation (refusée par SurrealDB) ; signature_request_list : paramètre objet activated_at (deepObject) non repris ; signature_request_list : paramètre objet approved_at (deepObject) non repris ; signature_request_list : paramètre objet completed_at (deepObject) non repris ; signature_request_list : paramètre objet created_at (deepObject) non repris ; signature_request_list : paramètre objet declined_at (deepObject) non repris ; signature_request_list : paramètre objet external_id (deepObject) non repris ; signature_request_list : paramètre objet label.name (deepObject) non repris ; signature_request_list : paramètre objet rejected_at (deepObject) non repris ; signature_request_list : paramètre objet source (deepObject) non repris ; signature_request_list : paramètre objet status (deepObject) non repris ; signature_request_list : paramètre objet workspace_id (deepObject) non repris ; signature_request_signer_sign.ip_address : oneOf : première forme retenue ; signature_request_signer_update.identity_pool[].phone_number : règle phone déduite du nom ; signature_request_signer_update.info.first_name : motif sans espace en tête ni en fin réécrit sans anticipation (refusée par SurrealDB) ; signature_request_signer_update.info.last_name : motif sans espace en tête ni en fin réécrit sans anticipation (refusée par SurrealDB) ; signature_request_signer_update.info.phone_number : règle phone déduite du nom ; user_create.first_name : motif sans espace en tête ni en fin réécrit sans anticipation (refusée par SurrealDB) ; user_create.last_name : motif sans espace en tête ni en fin réécrit sans anticipation (refusée par SurrealDB) ; user_create.phone_number : règle phone déduite du nom ; user_invitation_list : paramètre objet email (deepObject) non repris ; user_list : paramètre objet email (deepObject) non repris ; verification_bank_account_lookup_list : paramètre objet status (deepObject) non repris ; verification_bank_account_lookup_list : paramètre objet workspace_id (deepObject) non repris ; verification_company_list : paramètre objet status (deepObject) non repris ; verification_company_list : paramètre objet workspace_id (deepObject) non repris ; verification_identity_document_list : paramètre objet status (deepObject) non repris ; verification_identity_document_list : paramètre objet workspace_id (deepObject) non repris ; verification_identity_video_create.first_name : motif sans espace en tête ni en fin réécrit sans anticipation (refusée par SurrealDB) ; verification_identity_video_create.last_name : motif sans espace en tête ni en fin réécrit sans anticipation (refusée par SurrealDB) ; verification_identity_video_create.pre_selected_document_issuing_country_code : règle country_code_iso2 déduite du nom ; verification_identity_video_create.pre_selected_residence_country_code : règle country_code_iso2 déduite du nom ; verification_identity_video_list : paramètre objet face_recognition (deepObject) non repris ; verification_identity_video_list : paramètre objet pvid (deepObject) non repris ; verification_identity_video_list : paramètre objet status (deepObject) non repris ; verification_identity_video_list : paramètre objet workspace_id (deepObject) non repris ; verification_proofs_of_address_list : paramètre objet status (deepObject) non repris ; verification_proofs_of_address_list : paramètre objet workspace_id (deepObject) non repris ; verification_signatures_seal_list : paramètre objet created_at (deepObject) non repris ; verification_signatures_seal_list : paramètre objet status (deepObject) non repris ; verification_signatures_seal_list : paramètre objet workspace_id (deepObject) non repris ; verification_watchlist_list : paramètre objet status (deepObject) non repris ; verification_watchlist_list : paramètre objet workspace_id (deepObject) non repris ; workflow_session_applicant_update.legal_person.bank_account.bic : règle bic déduite du nom ; workflow_session_applicant_update.legal_person.bank_account.iban : règle iban déduite du nom ; workflow_session_applicant_update.natural_person.bank_account.bic : règle bic déduite du nom ; workflow_session_applicant_update.natural_person.bank_account.iban : règle iban déduite du nom
- [x] `license` : licence de la spécification : propriétaire (conditions de Yousign, https://youtrust.com/terms) : non recopiée dans le dépôt, lue pour les noms, chemins et schémas
- [x] `output` : 2 succès dont la description ne dit pas le contenu, rendus tels quels sauf une page HTML (output.format any) : signature_request_approver_send_reminder, signature_request_signer_send_reminder ; archive_download : réponse binaire, rendue { size, content_type, content_base64 } ; electronic_seal_audit_trail_download : réponse binaire, rendue { size, content_type, content_base64 } ; electronic_seal_document_download : réponse binaire, rendue { size, content_type, content_base64 } ; electronic_seal_image_download : réponse binaire, rendue { size, content_type, content_base64 } ; electronic_seal_image_preview_create : réponse binaire, rendue { size, content_type, content_base64 } ; signature_request_audit_trail_download : réponse binaire, rendue { size, content_type, content_base64 } ; signature_request_document_download : réponse binaire, rendue { size, content_type, content_base64 } ; signature_request_documents_download : réponse binaire, rendue { size, content_type, content_base64 } ; signature_request_signer_audit_trail_download : réponse binaire, rendue { size, content_type, content_base64 } ; signature_request_signer_document_download : réponse binaire, rendue { size, content_type, content_base64 } ; signature_request_signer_verified_identity_proof_download : réponse binaire, rendue { size, content_type, content_base64 } ; verification_audit_trail_get : réponse binaire, rendue { size, content_type, content_base64 }
- [x] `pagination` : consumption_addon_list : liste sans pagination reconnue (none) ; signature_request_consent_request_list : liste sans pagination reconnue (none) ; signature_request_document_request_list : liste sans pagination reconnue (none) ; signature_request_follower_list : liste sans pagination reconnue (none) ; signature_request_label_list : liste sans pagination reconnue (none) ; signature_request_signer_document_list : liste sans pagination reconnue (none) ; workflow_session_link_list : liste sans pagination reconnue (none) ; workflow_session_list : liste sans pagination reconnue (none) ; workflow_template_list : liste sans pagination reconnue (none)
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 3} (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs au nom secret acceptés avec leur raison ([secrets.exceptions]) : authentication_key, signature_link ; champs secrets retirés des réponses (output.redact) : document_back_image_url (2), document_front_image_url (2), face_image_url (2)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : contact_delete, custom_experience_delete, custom_experience_logo_delete, custom_property_delete, electronic_seal_document_delete, electronic_seal_image_delete, label_delete, signature_request_approver_delete, signature_request_consent_request_delete, signature_request_consent_request_signer_delete, signature_request_delete, signature_request_document_delete, signature_request_document_field_delete, signature_request_document_request_delete, signature_request_document_request_signer_delete, signature_request_label_delete, signature_request_metadata_delete, signature_request_signer_delete, signature_request_signer_document_delete, user_delete, webhook_delete, workspace_delete, workspace_user_delete
