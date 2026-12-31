# Couverture du connecteur `wedof`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : API Wedof / CertiPlace, version `0.2.0` (OpenAPI 3.0.0)
* Empreinte de la spécification : `sha256:c8a44bb433dfc3648617bb9d8d5206f33c6c06fe6e29c7fc3e77a2ea45e9720d`
* Source : https://www.wedof.fr/api/doc.json
* Licence de la spécification : aucune : non recopiée dans le dépôt (empreinte dans coverage.md, lue le 2026-12-30), lue pour les noms, chemins et schémas
* Version du connecteur : `0.1.0`
* Opérations : 223 générées, 20 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `account` | `connection_list` | `GET /connections` | read | — | http_status |
| `account` | `dashboard_catalog_get` | `GET /dashboards/catalog` | read | — | http_status |
| `account` | `dashboard_create` | `POST /dashboards` | write | — | http_status |
| `account` | `dashboard_delete` | `DELETE /dashboards/{id}` | write | — | http_status |
| `account` | `dashboard_get` | `GET /dashboards/{id}` | read | — | http_status |
| `account` | `dashboard_list` | `GET /dashboards` | read | — | http_status |
| `account` | `dashboard_update` | `PUT /dashboards/{id}` | write | — | http_status |
| `account` | `organism_collective_procedure_list` | `GET /organisms/{siret}/collectiveProcedures` | read | — | http_status |
| `account` | `organism_cpf_catalog_export` | `POST /organisms/{siret}/exportCpfCatalogXml` | write | — | http_status |
| `account` | `organism_cpf_catalog_export_cancel` | `POST /organisms/{siret}/cancelExportCpfCatalogXml` | write | — | http_status |
| `account` | `organism_cpf_catalog_status_get` | `GET /organisms/{siret}/cpfCatalogUploadStatus` | read | — | http_status |
| `account` | `organism_current_get` | `GET /organisms/me` | read | — | http_status |
| `account` | `organism_get` | `GET /organisms/{siret}` | read | — | http_status |
| `account` | `organism_list` | `GET /organisms` | read | page_number | http_status |
| `account` | `organism_subcontractor_add` | `POST /organisms/{siret}/subcontractors` | write | — | http_status |
| `account` | `organism_subcontractor_export` | `GET /organisms/{siret}/subcontractors/export` | read | — | http_status |
| `account` | `organism_subcontractor_get` | `GET /organisms/{siret}/subcontractors/{subcontractorSiret}` | read | — | http_status |
| `account` | `organism_subcontractor_list` | `GET /organisms/{siret}/subcontractors` | read | page_number | http_status |
| `account` | `organism_subcontractor_remove` | `DELETE /organisms/{siret}/subcontractors/{subcontractorSiret}` | write | — | http_status |
| `account` | `organism_subcontractor_statistic_get` | `GET /organisms/{siret}/subcontractors/stats` | read | — | http_status |
| `account` | `organism_subcontractor_year_update` | `PUT /organisms/{siret}/subcontractors/{subcontractorSiret}/years` | write | — | http_status |
| `account` | `organism_update` | `PUT /organisms/{siret}` | write | — | http_status |
| `account` | `subscription_get` | `GET /subscriptions/me` | read | — | http_status |
| `account` | `webhook_create` | `POST /webhooks` | write | — | http_status |
| `account` | `webhook_delete` | `DELETE /webhooks/{id}` | write | — | http_status |
| `account` | `webhook_delivery_list` | `GET /webhooks/{id}/deliveries` | read | page_number | http_status |
| `account` | `webhook_delivery_retry` | `POST /webhooks/{id}/delivery/{idDelivery}/retry` | write | — | http_status |
| `account` | `webhook_disable` | `POST /webhooks/{id}/disable` | write | — | http_status |
| `account` | `webhook_enable` | `POST /webhooks/{id}/enable` | write | — | http_status |
| `account` | `webhook_event_list` | `GET /webhooks-events` | read | — | http_status |
| `account` | `webhook_get` | `GET /webhooks/{id}` | read | — | http_status |
| `account` | `webhook_list` | `GET /webhooks` | read | page_number | http_status |
| `account` | `webhook_update` | `PUT /webhooks/{id}` | write | — | http_status |
| `attendees` | `attendance_slot_delete` | `DELETE /attendanceSlots/{id}` | write | — | http_status |
| `attendees` | `attendance_slot_update` | `PUT /attendanceSlots/{id}` | write | — | http_status |
| `attendees` | `attendee_create` | `POST /attendees` | write | — | http_status |
| `attendees` | `attendee_experience_create` | `POST /attendees/{id}/experiences` | write | — | http_status |
| `attendees` | `attendee_experience_list` | `GET /attendees/{id}/experiences` | read | page_number | http_status |
| `attendees` | `attendee_get` | `GET /attendees/{id}` | read | — | http_status |
| `attendees` | `attendee_list` | `GET /attendees` | read | page_number | http_status |
| `attendees` | `attendee_update` | `PUT /attendees/{id}` | write | — | http_status |
| `attendees` | `attendee_update_identification_data` | `POST /attendees/{entityClass}/{entityId}/updateIdentificationData` | write | — | http_status |
| `attendees` | `registration_folder_attendance_declare` | `POST /registrationFolders/{externalId}/attendances/{attendanceSlotId}/declare` | write | — | http_status |
| `attendees` | `registration_folder_attendance_list` | `GET /registrationFolders/{externalId}/attendances` | read | — | http_status |
| `attendees` | `registration_folder_attendance_proof_get` | `GET /registrationFolders/{externalId}/attendances/{attendanceSlotId}/proof` | read | — | http_status |
| `attendees` | `registration_folder_attendance_slot_create` | `POST /registrationFolders/{externalId}/attendanceSlots` | write | — | http_status |
| `attendees` | `registration_folder_attendance_summary_get` | `GET /registrationFolders/{externalId}/attendances/summary` | read | — | http_status |
| `attendees` | `session_attendance_export` | `GET /sessions/{externalId}/attendances/export` | read | — | http_status |
| `attendees` | `session_attendance_list` | `GET /sessions/{externalId}/attendances` | read | — | http_status |
| `attendees` | `session_attendance_slot_create` | `POST /sessions/{externalId}/attendanceSlots` | write | — | http_status |
| `attendees` | `session_attendance_slot_list` | `GET /sessions/{externalId}/attendanceSlots` | read | — | http_status |
| `billing` | `invoice_by_entity_list` | `GET /invoices/{entityClass}/{entityId}` | read | page_number | http_status |
| `billing` | `invoice_cancel` | `POST /invoices/{id}/canceled` | write | — | http_status |
| `billing` | `invoice_create` | `POST /invoices` | write | — | http_status |
| `billing` | `invoice_delete` | `DELETE /invoices/{id}` | write | — | http_status |
| `billing` | `invoice_for_entity_create` | `POST /invoices/{entityClass}/{entityId}` | write | — | http_status |
| `billing` | `invoice_get` | `GET /invoices/{id}` | read | — | http_status |
| `billing` | `invoice_mark_paid` | `POST /invoices/{id}/paid` | write | — | http_status |
| `billing` | `invoice_mark_waiting` | `POST /invoices/{id}/waitingPayment` | write | — | http_status |
| `billing` | `invoice_update` | `POST /invoices/{id}` | write | — | http_status |
| `billing` | `partner_invoice_generate` | `POST /applications/{appId}/generatePartnerInvoices` | write | — | http_status |
| `billing` | `payment_get` | `GET /payments/{id}` | read | — | http_status |
| `billing` | `payment_list` | `GET /payments` | read | page_number | http_status |
| `certification_folders` | `certification_folder_abort` | `POST /certificationFolders/{externalId}/abort` | write | — | http_status |
| `certification_folders` | `certification_folder_control` | `POST /certificationFolders/{externalId}/control` | write | — | http_status |
| `certification_folders` | `certification_folder_create` | `POST /certificationFolders` | write | — | http_status |
| `certification_folders` | `certification_folder_external_id_get` | `GET /certificationFolders/{id}/getExternalId` | read | — | http_status |
| `certification_folders` | `certification_folder_fail` | `POST /certificationFolders/{externalId}/fail` | write | — | http_status |
| `certification_folders` | `certification_folder_file_download_all` | `GET /certificationFolders/{externalId}/files/download` | read | — | http_status |
| `certification_folders` | `certification_folder_file_get` | `GET /certificationFolders/{externalId}/files/{certificationFolderFileId}` | read | — | http_status |
| `certification_folders` | `certification_folder_file_list` | `GET /certificationFolders/{externalId}/files` | read | — | http_status |
| `certification_folders` | `certification_folder_get` | `GET /certificationFolders/{externalId}` | read | — | http_status |
| `certification_folders` | `certification_folder_grade_bulk_update` | `POST /certificationFolders/{externalId}/grades/batchUpdate` | write | — | http_status |
| `certification_folders` | `certification_folder_grade_create` | `POST /certificationFolders/{externalId}/grades` | write | — | http_status |
| `certification_folders` | `certification_folder_grade_delete` | `DELETE /certificationFolders/{externalId}/grades/{gradeId}` | write | — | http_status |
| `certification_folders` | `certification_folder_grade_get` | `GET /certificationFolders/{externalId}/grades/{gradeId}` | read | — | http_status |
| `certification_folders` | `certification_folder_grade_list` | `GET /certificationFolders/{externalId}/grades` | read | page_number | http_status |
| `certification_folders` | `certification_folder_grade_update` | `PUT /certificationFolders/{externalId}/grades/{gradeId}` | write | — | http_status |
| `certification_folders` | `certification_folder_list` | `GET /certificationFolders` | read | page_number | http_status |
| `certification_folders` | `certification_folder_price_bulk_update` | `POST /certificationFolders/updateAsync` | write | — | http_status |
| `certification_folders` | `certification_folder_refuse` | `POST /certificationFolders/{externalId}/refuse` | write | — | http_status |
| `certification_folders` | `certification_folder_register` | `POST /certificationFolders/{externalId}/register` | write | — | http_status |
| `certification_folders` | `certification_folder_retake` | `POST /certificationFolders/{externalId}/retake` | write | — | http_status |
| `certification_folders` | `certification_folder_success` | `POST /certificationFolders/{externalId}/success` | write | — | http_status |
| `certification_folders` | `certification_folder_tag_bulk_update` | `POST /certificationFolders/tagBatch` | write | — | http_status |
| `certification_folders` | `certification_folder_take` | `POST /certificationFolders/{externalId}/take` | write | — | http_status |
| `certification_folders` | `certification_folder_to_register` | `POST /certificationFolders/{externalId}/toRegister` | write | — | http_status |
| `certification_folders` | `certification_folder_update` | `PUT /certificationFolders/{externalId}` | write | — | http_status |
| `certification_folders` | `certification_folder_with_training_create` | `POST /certificationFolders/createWithRegistrationFolder` | write | — | http_status |
| `certification_folders` | `skill_create` | `POST /skills` | write | — | http_status |
| `certification_folders` | `skill_delete` | `DELETE /skills/{id}` | write | — | http_status |
| `certification_folders` | `skill_get` | `GET /skills/{id}` | read | — | http_status |
| `certification_folders` | `skill_list` | `GET /skills` | read | page_number | http_status |
| `certification_folders` | `skill_update` | `PUT /skills/{id}` | write | — | http_status |
| `certification_folders` | `survey_answer` | `PUT /surveys/{certificationFolderExternalId}` | write | — | http_status |
| `certification_folders` | `survey_get` | `GET /surveys/{certificationFolderExternalId}` | read | — | http_status |
| `certification_folders` | `survey_list` | `GET /surveys` | read | page_number | http_status |
| `certification_folders` | `survey_statistic_get` | `GET /surveys/details/{certifInfo}` | read | — | http_status |
| `certifications` | `certification_file_download_all` | `GET /certifications/{id}/files/download` | read | — | http_status |
| `certifications` | `certification_file_get` | `GET /certifications/{id}/files/{certificationFileId}` | read | — | http_status |
| `certifications` | `certification_get` | `GET /certifications/{certifInfo}` | read | — | http_status |
| `certifications` | `certification_list` | `GET /certifications` | read | page_number | http_status |
| `certifications` | `certification_partner_audit_bulk_create` | `POST /certifications/{certifInfo}/partners/audits` | write | — | http_status |
| `certifications` | `certification_partner_audit_complete` | `POST /certifications/{certifInfo}/partners/{siret}/audits/{id}/complete` | write | — | http_status |
| `certifications` | `certification_partner_audit_create` | `POST /certifications/{certifInfo}/partners/{siret}/audits` | write | — | http_status |
| `certifications` | `certification_partner_audit_file_get` | `GET /certifications/{certifInfo}/partners/{siret}/audits/{id}/files/{idFile}` | read | — | http_status |
| `certifications` | `certification_partner_audit_generate_report` | `POST /certifications/{certifInfo}/partners/{siret}/audits/{id}/generateReport` | write | — | http_status |
| `certifications` | `certification_partner_audit_get` | `GET /certifications/{certifInfo}/partners/{siret}/audits/{id}` | read | — | http_status |
| `certifications` | `certification_partner_audit_list` | `GET /certifications/{certifInfo}/partners/{siret}/audits` | read | page_number | http_status |
| `certifications` | `certification_partner_audit_report_list` | `GET /certifications/{certifInfo}/partners/audits/{templateId}/report` | read | — | http_status |
| `certifications` | `certification_partner_audit_rerun` | `PUT /certifications/{certifInfo}/partners/{siret}/audits/{id}` | write | — | http_status |
| `certifications` | `certification_partner_audit_template_delete` | `DELETE /certificationPartnerAuditTemplates/{id}` | write | — | http_status |
| `certifications` | `certification_partner_audit_template_duplicate` | `POST /certificationPartnerAuditTemplates/duplicateTemplate/{id}` | write | — | http_status |
| `certifications` | `certification_partner_audit_template_get` | `GET /certificationPartnerAuditTemplates/{id}` | read | — | http_status |
| `certifications` | `certification_partner_audit_template_list` | `GET /certificationPartnerAuditTemplates` | read | page_number | http_status |
| `certifications` | `certification_partner_create` | `POST /certifications/partners/{siret}` | write | — | http_status |
| `certifications` | `certification_partner_delete` | `DELETE /certifications/{certifInfo}/partners/{siret}` | write | — | http_status |
| `certifications` | `certification_partner_get` | `GET /certifications/{certifInfo}/partners/{siret}` | read | — | http_status |
| `certifications` | `certification_partner_list` | `GET /certifications/{certifInfo}/partners` | read | page_number | http_status |
| `certifications` | `certification_partner_reinitialize` | `POST /certifications/{certifInfo}/partners/{siret}/reinitialize` | write | — | http_status |
| `certifications` | `certification_partner_statistic_get` | `GET /certifications/{certifInfo}/partners/{siret}/details` | read | — | http_status |
| `certifications` | `certification_partner_statistic_list` | `GET /certifications/{certifInfo}/partners/details` | read | page_number | http_status |
| `certifications` | `certification_partner_update` | `PUT /certifications/{certifInfo}/partners/{siret}` | write | — | http_status |
| `certifications` | `certification_partner_watch_link_create` | `POST /certifications/{certifInfo}/partners/{siret}/watchLinks` | write | — | http_status |
| `certifications` | `certification_partner_watch_link_delete` | `DELETE /certifications/{certifInfo}/partners/{siret}/watchLinks/{id}` | write | — | http_status |
| `certifications` | `certification_partner_watch_link_force` | `POST /certifications/{certifInfo}/partners/{siret}/watchLinks/{id}/force` | write | — | http_status |
| `certifications` | `certification_partner_watch_link_get` | `GET /certifications/{certifInfo}/partners/{siret}/watchLinks/{id}` | read | — | http_status |
| `certifications` | `certification_partner_watch_link_update` | `POST /certifications/{certifInfo}/partners/{siret}/watchLinks/{id}` | write | — | http_status |
| `contracts` | `working_contract_create` | `POST /workingContracts` | write | — | http_status |
| `contracts` | `working_contract_delete` | `DELETE /workingContracts/{id}` | write | — | http_status |
| `contracts` | `working_contract_get` | `GET /workingContracts/{id}` | read | — | http_status |
| `contracts` | `working_contract_list` | `GET /workingContracts` | read | page_number | http_status |
| `contracts` | `working_contract_raw_get` | `GET /workingContracts/{id}/raw` | read | — | http_status |
| `juries` | `jury_session_cancel` | `POST /jurySessions/{externalId}/cancelled` | write | — | http_status |
| `juries` | `jury_session_certification_folder_add` | `POST /jurySessions/{externalId}/certificationFolders/{certificationFolderExternalId}` | write | — | http_status |
| `juries` | `jury_session_certification_folder_bulk_add` | `POST /jurySessions/{externalId}/certificationFolders` | write | — | http_status |
| `juries` | `jury_session_certification_folder_list` | `GET /jurySessions/{externalId}/certificationFolders` | read | — | http_status |
| `juries` | `jury_session_certification_folder_remove` | `DELETE /jurySessions/{externalId}/certificationFolders/{certificationFolderExternalId}` | write | — | http_status |
| `juries` | `jury_session_create` | `POST /jurySessions` | write | — | http_status |
| `juries` | `jury_session_delete` | `DELETE /jurySessions/{externalId}` | write | — | http_status |
| `juries` | `jury_session_file_get` | `GET /jurySessions/{externalId}/files/{fileId}` | read | — | http_status |
| `juries` | `jury_session_get` | `GET /jurySessions/{externalId}` | read | — | http_status |
| `juries` | `jury_session_list` | `GET /jurySessions` | read | page_number | http_status |
| `juries` | `jury_session_member_add` | `POST /jurySessionMembers/{jurySessionExternalId}/add/{jurySessionMemberExternalId}` | write | — | http_status |
| `juries` | `jury_session_member_create` | `POST /jurySessionMembers` | write | — | http_status |
| `juries` | `jury_session_member_list` | `GET /jurySessionMembers/{jurySessionExternalId}` | read | — | http_status |
| `juries` | `jury_session_member_remove` | `DELETE /jurySessionMembers/{jurySessionExternalId}/{jurySessionMemberExternalId}` | write | — | http_status |
| `juries` | `jury_session_member_update` | `PUT /jurySessionMembers/{jurySessionMemberExternalId}` | write | — | http_status |
| `juries` | `jury_session_minutes_regenerate` | `POST /jurySessions/{externalId}/groupedMinutes/regenerate` | write | — | http_status |
| `juries` | `jury_session_minutes_template_preview` | `GET /jurySessions/{externalId}/individualMinutesTemplate/preview` | read | — | http_status |
| `juries` | `jury_session_schedule` | `POST /jurySessions/{externalId}/scheduled` | write | — | http_status |
| `juries` | `jury_session_signature_request` | `POST /jurySessions/{externalId}/requestSignatures` | write | — | http_status |
| `juries` | `jury_session_signature_request_cancel` | `POST /jurySessions/{externalId}/cancelSignatureRequest` | write | — | http_status |
| `juries` | `jury_session_start` | `POST /jurySessions/{externalId}/inProgress` | write | — | http_status |
| `juries` | `jury_session_terminate` | `POST /jurySessions/{externalId}/terminated` | write | — | http_status |
| `juries` | `jury_session_update` | `PUT /jurySessions/{externalId}` | write | — | http_status |
| `messages` | `activity_create` | `POST /activities/{entityClass}/{entityId}` | write | — | http_status |
| `messages` | `activity_delete` | `DELETE /activities/{id}` | write | — | http_status |
| `messages` | `activity_list` | `GET /activities/{entityClass}/{entityId}` | read | page_number | http_status |
| `messages` | `activity_move` | `POST /activities/{id}/move` | write | — | http_status |
| `messages` | `activity_update` | `PUT /activities/{id}` | write | — | http_status |
| `messages` | `message_send` | `POST /messages` | write | — | http_status |
| `messages` | `message_template_create` | `POST /messageTemplates` | write | — | http_status |
| `messages` | `message_template_delete` | `DELETE /messageTemplates/{id}` | write | — | http_status |
| `messages` | `message_template_disable` | `POST /messageTemplates/{id}/inactive` | write | — | http_status |
| `messages` | `message_template_duplicate` | `POST /messageTemplates/{id}/duplicate` | write | — | http_status |
| `messages` | `message_template_enable` | `POST /messageTemplates/{id}/active` | write | — | http_status |
| `messages` | `message_template_get` | `GET /messageTemplates/{id}` | read | — | http_status |
| `messages` | `message_template_list` | `GET /messageTemplates` | read | page_number | http_status |
| `messages` | `message_template_update` | `PUT /messageTemplates/{id}` | write | — | http_status |
| `registration_folders` | `evaluation_list` | `GET /evaluations` | read | page_number | http_status |
| `registration_folders` | `proposal_activate` | `POST /proposals/{code}/active` | write | — | http_status |
| `registration_folders` | `proposal_create` | `POST /proposals` | write | — | http_status |
| `registration_folders` | `proposal_delete` | `DELETE /proposals/{code}` | write | — | http_status |
| `registration_folders` | `proposal_get` | `GET /proposals/{code}` | read | — | http_status |
| `registration_folders` | `proposal_list` | `GET /proposals` | read | page_number | http_status |
| `registration_folders` | `proposal_mark_viewed` | `POST /proposals/{code}/viewed` | write | — | http_status |
| `registration_folders` | `proposal_refuse` | `POST /proposals/{code}/refused` | write | — | http_status |
| `registration_folders` | `proposal_revert_draft` | `POST /proposals/{code}/draft` | write | — | http_status |
| `registration_folders` | `proposal_update` | `PUT /proposals/{code}` | write | — | http_status |
| `registration_folders` | `registration_folder_accept` | `POST /registrationFolders/{externalId}/accept` | write | — | http_status |
| `registration_folders` | `registration_folder_attendee_cancel` | `POST /registrationFolders/{externalId}/attendeeCancel` | write | — | http_status |
| `registration_folders` | `registration_folder_attendee_refuse` | `POST /registrationFolders/{externalId}/attendeeRefuse` | write | — | http_status |
| `registration_folders` | `registration_folder_bill` | `POST /registrationFolders/{externalId}/billing` | write | — | http_status |
| `registration_folders` | `registration_folder_cancel` | `POST /registrationFolders/{externalId}/cancel` | write | — | http_status |
| `registration_folders` | `registration_folder_create` | `POST /registrationFolders` | write | — | http_status |
| `registration_folders` | `registration_folder_declare_service_done` | `POST /registrationFolders/{externalId}/serviceDone` | write | — | http_status |
| `registration_folders` | `registration_folder_delete` | `DELETE /registrationFolders/{externalId}` | write | — | http_status |
| `registration_folders` | `registration_folder_file_download_all` | `GET /registrationFolders/{externalId}/files/download` | read | — | http_status |
| `registration_folders` | `registration_folder_file_get` | `GET /registrationFolders/{externalId}/files/{registrationFolderFileId}` | read | — | http_status |
| `registration_folders` | `registration_folder_file_list` | `GET /registrationFolders/{externalId}/files` | read | — | http_status |
| `registration_folders` | `registration_folder_get` | `GET /registrationFolders/{externalId}` | read | — | http_status |
| `registration_folders` | `registration_folder_list` | `GET /registrationFolders` | read | page_number | http_status |
| `registration_folders` | `registration_folder_mark_paid` | `POST /registrationFolders/{externalId}/paid` | write | — | http_status |
| `registration_folders` | `registration_folder_reason_list` | `GET /registrationFoldersReasons` | read | — | http_status |
| `registration_folders` | `registration_folder_refresh` | `POST /registrationFolders/refreshAsync` | write | — | http_status |
| `registration_folders` | `registration_folder_refuse` | `POST /registrationFolders/{externalId}/refuse` | write | — | http_status |
| `registration_folders` | `registration_folder_reject` | `POST /registrationFolders/{externalId}/reject` | write | — | http_status |
| `registration_folders` | `registration_folder_session_min_date_get` | `GET /registrationFolders/utils/sessionMinDates` | read | — | http_status |
| `registration_folders` | `registration_folder_start_training` | `POST /registrationFolders/{externalId}/inTraining` | write | — | http_status |
| `registration_folders` | `registration_folder_terminate` | `POST /registrationFolders/{externalId}/terminate` | write | — | http_status |
| `registration_folders` | `registration_folder_update` | `PUT /registrationFolders/{externalId}` | write | — | http_status |
| `registration_folders` | `registration_folder_validate` | `POST /registrationFolders/{externalId}/validate` | write | — | http_status |
| `registration_folders` | `registration_folder_wait` | `POST /registrationFolders/{externalId}/wait` | write | — | http_status |
| `trainings` | `session_create` | `POST /sessions` | write | — | http_status |
| `trainings` | `session_delete` | `DELETE /sessions/{id}` | write | — | http_status |
| `trainings` | `session_get` | `GET /sessions/{externalId}` | read | — | http_status |
| `trainings` | `session_list` | `GET /sessions` | read | page_number | http_status |
| `trainings` | `training_action_by_provider_get` | `GET /trainingActions/{externalId}/{dataProvider}` | read | — | http_status |
| `trainings` | `training_action_create` | `POST /trainingActions` | write | — | http_status |
| `trainings` | `training_action_delete` | `DELETE /trainingActions/{id}` | write | — | http_status |
| `trainings` | `training_action_get` | `GET /trainingActions/{externalId}` | read | — | http_status |
| `trainings` | `training_action_list` | `GET /trainingActions` | read | page_number | http_status |
| `trainings` | `training_by_provider_get` | `GET /trainings/{externalId}/{dataProvider}` | read | — | http_status |
| `trainings` | `training_create` | `POST /trainings` | write | — | http_status |
| `trainings` | `training_delete` | `DELETE /trainings/{id}` | write | — | http_status |
| `trainings` | `training_formacode_search` | `GET /trainings/referentials/formacodes` | read | — | http_status |
| `trainings` | `training_get` | `GET /trainings/{externalId}` | read | — | http_status |
| `trainings` | `training_list` | `GET /trainings` | read | page_number | http_status |
| `trainings` | `training_nsf_code_search` | `GET /trainings/referentials/codesNsf` | read | — | http_status |
| `trainings` | `training_rome_job_search` | `GET /trainings/referentials/metiersRome` | read | — | http_status |
| `trainings` | `training_rome_skill_search` | `GET /trainings/referentials/competencesRome` | read | — | http_status |
| `trainings` | `training_update` | `PUT /trainings/{externalId}` | write | — | http_status |

Écrites à la main et gardées : `certification_folder_changes`, `certification_folder_file_create`, `organism_whoami`, `registration_folder_changes`, `registration_folder_file_create`.

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `GET /attendees/{email}` | dépréciée par la spécification | automatique |
| `GET /attendees/{phoneNumber}` | dépréciée par la spécification | automatique |
| `GET /certifications/certifInfos/{type}{code}` | deux valeurs collées dans un segment du chemin ; recherche par GET /certifications | réglages |
| `GET /jurySessions/{externalId}/signatureForm` | signature personnelle d'un membre de jury | réglages |
| `GET /proposals/{id}` | même lecture que GET /proposals/{code} | réglages |
| `GET /users/me` | rend les clés d'API du compte ; « qui suis-je » lu par GET /organisms/me | réglages |
| `POST /attendees/{id}` | même modification que PUT /attendees/{id} | réglages |
| `POST /certificationFolders/{externalId}/files` | corps multipart/form-data : écrite à la main (certification_folder_file_create) | réglages |
| `POST /certificationFolders/{externalId}/generateAttendeeMagicLink` | rend un lien de connexion d'un apprenant | réglages |
| `POST /jurySessions/{externalId}/signature` | signature personnelle d'un membre de jury | réglages |
| `POST /organisms/{siret}/importCpfCatalogXml` | catalogue entier en multipart/form-data : import dans Wedof | réglages |
| `POST /proposals/{code}` | même modification que PUT /proposals/{code} | réglages |
| `POST /proposals/{id}` | même modification que PUT /proposals/{code} | réglages |
| `POST /registrationFolders/{externalId}/files` | corps multipart/form-data : écrite à la main (registration_folder_file_create) | réglages |
| `POST /registrationFolders/{externalId}/generateAttendeeMagicLink` | rend un lien de connexion d'un apprenant | réglages |
| `POST /workingContracts/cerfa/import` | BETA, fichiers en multipart/form-data : import dans Wedof | réglages |
| `POST /workingContracts/{id}/convention` | dépréciée par la spécification | automatique |
| `POST /workingContracts/{id}/submit` | BETA, fichiers en multipart/form-data : envoi dans Wedof | réglages |
| `PUT /connections/{dataProvider}` | reçoit la clé d'API d'un autre service | réglages |
| `PUT /proposals/{id}` | même modification que PUT /proposals/{code} | réglages |

## Écarts depuis la génération précédente

Version `0.1.1` (spécification `0.2.0`) : ajouts ou modifications compatibles.
* Modifiées : `certification_folder_list`, `certification_folder_update`, `certification_list`, `certification_partner_audit_complete`, `certification_partner_audit_create`, `certification_partner_audit_file_get`, `certification_partner_audit_generate_report`, `certification_partner_audit_get`, `certification_partner_audit_list`, `certification_partner_audit_rerun`, `certification_partner_create`, `certification_partner_delete`, `certification_partner_get`, `certification_partner_reinitialize`, `certification_partner_statistic_get`, `certification_partner_update`, `certification_partner_watch_link_create`, `certification_partner_watch_link_delete`, `certification_partner_watch_link_force`, `certification_partner_watch_link_get`, `certification_partner_watch_link_update`, `connection_list`, `evaluation_list`, `jury_session_list`, `message_template_create`, `organism_collective_procedure_list`, `organism_cpf_catalog_export`, `organism_cpf_catalog_export_cancel`, `organism_cpf_catalog_status_get`, `organism_get`, `organism_subcontractor_add`, `organism_subcontractor_export`, `organism_subcontractor_get`, `organism_subcontractor_list`, `organism_subcontractor_remove`, `organism_subcontractor_statistic_get`, `organism_subcontractor_year_update`, `organism_update`, `payment_list`, `registration_folder_attendance_declare`, `registration_folder_cancel`, `registration_folder_list`, `registration_folder_refuse`, `session_list`, `training_action_list`, `training_list`, `webhook_create`, `webhook_list`, `working_contract_list`

## Points à relire

- [x] `auth` : moyens api_key_header : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai organism_whoami ; « qui suis-je » organism_whoami
- [x] `cases` : certification_partner_audit_complete : entrées du cas fixées par les réglages (siret) ; certification_partner_audit_create : entrées du cas fixées par les réglages (siret) ; certification_partner_audit_file_get : entrées du cas fixées par les réglages (siret) ; certification_partner_audit_generate_report : entrées du cas fixées par les réglages (siret) ; certification_partner_audit_get : entrées du cas fixées par les réglages (siret) ; certification_partner_audit_list : entrées du cas fixées par les réglages (siret) ; certification_partner_audit_rerun : entrées du cas fixées par les réglages (siret) ; certification_partner_create : entrées du cas fixées par les réglages (siret) ; certification_partner_delete : entrées du cas fixées par les réglages (siret) ; certification_partner_get : entrées du cas fixées par les réglages (siret) ; certification_partner_reinitialize : entrées du cas fixées par les réglages (siret) ; certification_partner_statistic_get : entrées du cas fixées par les réglages (siret) ; certification_partner_update : entrées du cas fixées par les réglages (siret) ; certification_partner_watch_link_create : entrées du cas fixées par les réglages (siret, url) ; certification_partner_watch_link_delete : entrées du cas fixées par les réglages (siret) ; certification_partner_watch_link_force : entrées du cas fixées par les réglages (siret) ; certification_partner_watch_link_get : entrées du cas fixées par les réglages (siret) ; certification_partner_watch_link_update : entrées du cas fixées par les réglages (siret) ; organism_collective_procedure_list : entrées du cas fixées par les réglages (siret) ; organism_cpf_catalog_export : entrées du cas fixées par les réglages (siret) ; organism_cpf_catalog_export_cancel : entrées du cas fixées par les réglages (siret) ; organism_cpf_catalog_status_get : entrées du cas fixées par les réglages (siret) ; organism_get : entrées du cas fixées par les réglages (siret) ; organism_subcontractor_add : entrées du cas fixées par les réglages (siret) ; organism_subcontractor_export : entrées du cas fixées par les réglages (siret) ; organism_subcontractor_get : entrées du cas fixées par les réglages (siret) ; organism_subcontractor_list : entrées du cas fixées par les réglages (siret) ; organism_subcontractor_remove : entrées du cas fixées par les réglages (siret) ; organism_subcontractor_statistic_get : entrées du cas fixées par les réglages (siret) ; organism_subcontractor_year_update : entrées du cas fixées par les réglages (siret) ; organism_update : entrées du cas fixées par les réglages (siret) ; registration_folder_bill : entrées du cas fixées par les réglages (vat_rate) ; registration_folder_cancel : entrées du cas fixées par les réglages (description) ; registration_folder_refuse : entrées du cas fixées par les réglages (description) ; registration_folder_validate : entrées du cas fixées par les réglages (indicative_duration, weekly_duration)
- [x] `excluded` : exclusions automatiques à confirmer (ou opérations à écrire à la main) : GET /attendees/{email}, GET /attendees/{phoneNumber}, POST /workingContracts/{id}/convention
- [x] `i18n` : clés lyxal_i18n connect.wedof.name, connect.wedof.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : POST /registrationFolders/{externalId}/attendances/{attendanceSlotId}/declare : propriétés du corps non reprises (réglages [inputs.body_omitted]) : proof ; POST /webhooks : propriétés du corps non reprises (réglages [inputs.body_omitted]) : secret ; PUT /certificationFolders/{externalId} : propriétés du corps non reprises (réglages [inputs.body_omitted]) : certificate ; PUT /organisms/{siret} : propriétés du corps non reprises (réglages [inputs.body_omitted]) : logo ; PUT /webhooks/{id} : propriétés du corps non reprises (réglages [inputs.body_omitted]) : secret ; activity_list.limit : texte de la spécification lu comme un entier (réglages [inputs] integers) ; activity_list.page : texte de la spécification lu comme un entier (réglages [inputs] integers) ; attendee_experience_list.limit : texte de la spécification lu comme un entier (réglages [inputs] integers) ; attendee_experience_list.page : texte de la spécification lu comme un entier (réglages [inputs] integers) ; attendee_list.limit : texte de la spécification lu comme un entier (réglages [inputs] integers) ; attendee_list.page : texte de la spécification lu comme un entier (réglages [inputs] integers) ; certification_folder_grade_list.limit : texte de la spécification lu comme un entier (réglages [inputs] integers) ; certification_folder_grade_list.page : texte de la spécification lu comme un entier (réglages [inputs] integers) ; certification_folder_list.limit : texte de la spécification lu comme un entier (réglages [inputs] integers) ; certification_folder_list.page : texte de la spécification lu comme un entier (réglages [inputs] integers) ; certification_folder_list.siret : motif remplacé par les réglages ([inputs.patterns]) ; certification_list.limit : texte de la spécification lu comme un entier (réglages [inputs] integers) ; certification_list.page : texte de la spécification lu comme un entier (réglages [inputs] integers) ; certification_list.siret : motif remplacé par les réglages ([inputs.patterns]) ; certification_partner_audit_complete.siret : motif remplacé par les réglages ([inputs.patterns]) ; certification_partner_audit_create.siret : motif remplacé par les réglages ([inputs.patterns]) ; certification_partner_audit_file_get.siret : motif remplacé par les réglages ([inputs.patterns]) ; certification_partner_audit_generate_report.siret : motif remplacé par les réglages ([inputs.patterns]) ; certification_partner_audit_get.siret : motif remplacé par les réglages ([inputs.patterns]) ; certification_partner_audit_list.limit : texte de la spécification lu comme un entier (réglages [inputs] integers) ; certification_partner_audit_list.page : texte de la spécification lu comme un entier (réglages [inputs] integers) ; certification_partner_audit_list.siret : motif remplacé par les réglages ([inputs.patterns]) ; certification_partner_audit_rerun.siret : motif remplacé par les réglages ([inputs.patterns]) ; certification_partner_audit_template_list.limit : texte de la spécification lu comme un entier (réglages [inputs] integers) ; certification_partner_audit_template_list.page : texte de la spécification lu comme un entier (réglages [inputs] integers) ; certification_partner_create.siret : motif remplacé par les réglages ([inputs.patterns]) ; certification_partner_delete.siret : motif remplacé par les réglages ([inputs.patterns]) ; certification_partner_get.siret : motif remplacé par les réglages ([inputs.patterns]) ; certification_partner_list.limit : texte de la spécification lu comme un entier (réglages [inputs] integers) ; certification_partner_list.page : texte de la spécification lu comme un entier (réglages [inputs] integers) ; certification_partner_reinitialize.siret : motif remplacé par les réglages ([inputs.patterns]) ; certification_partner_statistic_get.siret : motif remplacé par les réglages ([inputs.patterns]) ; certification_partner_statistic_list.limit : texte de la spécification lu comme un entier (réglages [inputs] integers) ; certification_partner_statistic_list.page : texte de la spécification lu comme un entier (réglages [inputs] integers) ; certification_partner_update.siret : motif remplacé par les réglages ([inputs.patterns]) ; certification_partner_watch_link_create.siret : motif remplacé par les réglages ([inputs.patterns]) ; certification_partner_watch_link_delete.siret : motif remplacé par les réglages ([inputs.patterns]) ; certification_partner_watch_link_force.siret : motif remplacé par les réglages ([inputs.patterns]) ; certification_partner_watch_link_get.siret : motif remplacé par les réglages ([inputs.patterns]) ; certification_partner_watch_link_update.siret : motif remplacé par les réglages ([inputs.patterns]) ; connection_list.siret : motif remplacé par les réglages ([inputs.patterns]) ; evaluation_list.limit : texte de la spécification lu comme un entier (réglages [inputs] integers) ; evaluation_list.page : texte de la spécification lu comme un entier (réglages [inputs] integers) ; evaluation_list.siret : motif remplacé par les réglages ([inputs.patterns]) ; invoice_by_entity_list.limit : texte de la spécification lu comme un entier (réglages [inputs] integers) ; invoice_by_entity_list.page : texte de la spécification lu comme un entier (réglages [inputs] integers) ; jury_session_list.limit : texte de la spécification lu comme un entier (réglages [inputs] integers) ; jury_session_list.page : texte de la spécification lu comme un entier (réglages [inputs] integers) ; jury_session_list.siret : motif remplacé par les réglages ([inputs.patterns]) ; message_template_create.siret : motif remplacé par les réglages ([inputs.patterns]) ; message_template_list.limit : texte de la spécification lu comme un entier (réglages [inputs] integers) ; message_template_list.page : texte de la spécification lu comme un entier (réglages [inputs] integers) ; organism_collective_procedure_list.siret : motif remplacé par les réglages ([inputs.patterns]) ; organism_cpf_catalog_export.siret : motif remplacé par les réglages ([inputs.patterns]) ; organism_cpf_catalog_export_cancel.siret : motif remplacé par les réglages ([inputs.patterns]) ; organism_cpf_catalog_status_get.siret : motif remplacé par les réglages ([inputs.patterns]) ; organism_get.siret : motif remplacé par les réglages ([inputs.patterns]) ; organism_list.limit : texte de la spécification lu comme un entier (réglages [inputs] integers) ; organism_list.page : texte de la spécification lu comme un entier (réglages [inputs] integers) ; organism_list.partner_certifier_siret : règle luhn déduite du nom ; organism_subcontractor_add.siret : motif remplacé par les réglages ([inputs.patterns]) ; organism_subcontractor_export.siret : motif remplacé par les réglages ([inputs.patterns]) ; organism_subcontractor_get.siret : motif remplacé par les réglages ([inputs.patterns]) ; organism_subcontractor_get.subcontractor_siret : règle luhn déduite du nom ; organism_subcontractor_list.limit : texte de la spécification lu comme un entier (réglages [inputs] integers) ; organism_subcontractor_list.page : texte de la spécification lu comme un entier (réglages [inputs] integers) ; organism_subcontractor_list.siret : motif remplacé par les réglages ([inputs.patterns]) ; organism_subcontractor_remove.siret : motif remplacé par les réglages ([inputs.patterns]) ; organism_subcontractor_remove.subcontractor_siret : règle luhn déduite du nom ; organism_subcontractor_statistic_get.siret : motif remplacé par les réglages ([inputs.patterns]) ; organism_subcontractor_year_update.siret : motif remplacé par les réglages ([inputs.patterns]) ; organism_subcontractor_year_update.subcontractor_siret : règle luhn déduite du nom ; organism_update.siret : motif remplacé par les réglages ([inputs.patterns]) ; payment_list.limit : texte de la spécification lu comme un entier (réglages [inputs] integers) ; payment_list.page : texte de la spécification lu comme un entier (réglages [inputs] integers) ; payment_list.siret : motif remplacé par les réglages ([inputs.patterns]) ; proposal_list.limit : texte de la spécification lu comme un entier (réglages [inputs] integers) ; proposal_list.page : texte de la spécification lu comme un entier (réglages [inputs] integers) ; registration_folder_list.limit : texte de la spécification lu comme un entier (réglages [inputs] integers) ; registration_folder_list.page : texte de la spécification lu comme un entier (réglages [inputs] integers) ; registration_folder_list.siret : motif remplacé par les réglages ([inputs.patterns]) ; session_list.limit : texte de la spécification lu comme un entier (réglages [inputs] integers) ; session_list.page : texte de la spécification lu comme un entier (réglages [inputs] integers) ; session_list.siret : motif remplacé par les réglages ([inputs.patterns]) ; skill_list.limit : texte de la spécification lu comme un entier (réglages [inputs] integers) ; skill_list.page : texte de la spécification lu comme un entier (réglages [inputs] integers) ; survey_list.limit : texte de la spécification lu comme un entier (réglages [inputs] integers) ; survey_list.page : texte de la spécification lu comme un entier (réglages [inputs] integers) ; training_action_list.limit : texte de la spécification lu comme un entier (réglages [inputs] integers) ; training_action_list.page : texte de la spécification lu comme un entier (réglages [inputs] integers) ; training_action_list.siret : motif remplacé par les réglages ([inputs.patterns]) ; training_list.limit : texte de la spécification lu comme un entier (réglages [inputs] integers) ; training_list.page : texte de la spécification lu comme un entier (réglages [inputs] integers) ; training_list.siret : motif remplacé par les réglages ([inputs.patterns]) ; webhook_create.siret : motif remplacé par les réglages ([inputs.patterns]) ; webhook_delivery_list.limit : texte de la spécification lu comme un entier (réglages [inputs] integers) ; webhook_delivery_list.page : texte de la spécification lu comme un entier (réglages [inputs] integers) ; webhook_list.limit : texte de la spécification lu comme un entier (réglages [inputs] integers) ; webhook_list.page : texte de la spécification lu comme un entier (réglages [inputs] integers) ; webhook_list.siret : motif remplacé par les réglages ([inputs.patterns]) ; working_contract_list.limit : texte de la spécification lu comme un entier (réglages [inputs] integers) ; working_contract_list.page : texte de la spécification lu comme un entier (réglages [inputs] integers) ; working_contract_list.siret : motif remplacé par les réglages ([inputs.patterns])
- [x] `license` : licence de la spécification : aucune : non recopiée dans le dépôt (empreinte dans coverage.md, lue le 2026-12-30), lue pour les noms, chemins et schémas
- [x] `output` : 13 succès dont la description ne dit pas le contenu, rendus tels quels sauf une page HTML (output.format any) : certification_file_get, certification_folder_external_id_get, certification_folder_file_get, certification_partner_audit_file_get, certification_partner_audit_report_list, jury_session_file_get, registration_folder_attendance_proof_get, registration_folder_file_get, training_formacode_search, training_nsf_code_search, training_rome_job_search, training_rome_skill_search, webhook_event_list ; certification_file_download_all : réponse binaire, rendue { size, content_type, content_base64 } ; certification_folder_file_download_all : réponse binaire, rendue { size, content_type, content_base64 } ; dashboard_catalog_get : réponse entière (filters à côté de cards) ; jury_session_minutes_template_preview : réponse binaire, rendue { size, content_type, content_base64 } ; organism_cpf_catalog_status_get : réponse entière (endDate, fileName, reportFileName, startDate, state à côté de report) ; organism_subcontractor_export : réponse en texte (output.format) ; registration_folder_attendance_summary_get : réponse en texte (output.format) ; registration_folder_file_download_all : réponse binaire, rendue { size, content_type, content_base64 } ; session_attendance_export : réponse en texte (output.format)
- [x] `pagination` : 27 listes sans maximum connu de taille de page, terminées sur une page vide : activity_list, attendee_experience_list, attendee_list, certification_folder_grade_list, certification_folder_list, certification_list, certification_partner_audit_list, certification_partner_audit_template_list, certification_partner_list, certification_partner_statistic_list, evaluation_list, invoice_by_entity_list, jury_session_list, message_template_list, organism_list, organism_subcontractor_list, payment_list, proposal_list, registration_folder_list, session_list, skill_list, survey_list, training_action_list, training_list, webhook_delivery_list, webhook_list, working_contract_list
- [x] `rate_limit` : débit non déclaré (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs au nom secret acceptés avec leur raison ([secrets.exceptions]) : credentialLink ; champs secrets retirés des réponses (output.redact) : addToPassportLink (32), attendeeLink (32), jurySessionMemberLink (4), secret (6), surveyLink (32)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : activity_delete, attendance_slot_delete, attendance_slot_update, certification_folder_abort, certification_folder_control, certification_folder_fail, certification_folder_grade_bulk_update, certification_folder_grade_create, certification_folder_grade_delete, certification_folder_grade_update, certification_folder_price_bulk_update, certification_folder_refuse, certification_folder_register, certification_folder_retake, certification_folder_success, certification_folder_take, certification_folder_to_register, certification_partner_audit_template_delete, certification_partner_delete, certification_partner_reinitialize, certification_partner_update, certification_partner_watch_link_delete, dashboard_delete, invoice_delete, invoice_mark_waiting, jury_session_cancel, jury_session_certification_folder_remove, jury_session_delete, jury_session_member_remove, jury_session_schedule, jury_session_signature_request, jury_session_signature_request_cancel, jury_session_start, jury_session_terminate, message_send, message_template_create, message_template_delete, message_template_enable, message_template_update, organism_subcontractor_remove, partner_invoice_generate, proposal_delete, registration_folder_accept, registration_folder_attendance_declare, registration_folder_attendee_cancel, registration_folder_attendee_refuse, registration_folder_bill, registration_folder_cancel, registration_folder_declare_service_done, registration_folder_delete, registration_folder_mark_paid, registration_folder_refuse, registration_folder_reject, registration_folder_start_training, registration_folder_terminate, registration_folder_update, registration_folder_validate, registration_folder_wait, session_delete, skill_delete, training_action_delete, training_delete, webhook_create, webhook_delete, webhook_delivery_retry, webhook_enable, webhook_update, working_contract_delete
