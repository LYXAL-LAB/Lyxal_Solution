# Couverture du connecteur `inqom`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Fred Api, version `v1` (OpenAPI 3.0.4)
* Empreinte de la spécification : `sha256:242383341df7e2242dc87b3281ff374287bb0e77f7b756e173c2acbf03fc9874`
* Source : https://api.inqom.com/api/documentation (« Fred Api », version v1, description extraite de la page le 2026-12-23, non recopiée)
* Licence de la spécification : aucune licence déclarée par la description : non recopiée dans le dépôt, lue pour les noms, chemins et schémas
* Version du connecteur : `0.1.0`
* Opérations : 69 générées, 817 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `accounting` | `dossier_account_create` | `POST /v1/dossiers/{dossierId}/accounts` | write | — | http_status |
| `accounting` | `dossier_account_get_or_create` | `POST /v1/dossiers/{dossierId}/accounts/get-or-create` | write | — | http_status |
| `accounting` | `dossier_account_list` | `GET /v1/dossiers/{dossierId}/accounts` | read | — | http_status |
| `accounting` | `dossier_accounting_period_list` | `GET /v1/dossiers/{dossierId}/accounting-periods` | read | — | http_status |
| `accounting` | `dossier_balance_list` | `GET /v1/dossiers/{dossierId}/balances` | read | — | http_status |
| `accounting` | `dossier_journal_list` | `GET /v1/dossiers/{dossierId}/journals` | read | — | http_status |
| `assignments` | `company_folder_assign` | `POST /provisioning/companies/{companyId}/accounting-folders/assign` | write | — | http_status |
| `assignments` | `company_folder_unassign` | `POST /provisioning/companies/{companyId}/accounting-folders/unassign` | write | — | http_status |
| `assignments` | `company_folder_user_list` | `GET /provisioning/companies/{companyId}/accounting-folders/{accountingFolderId}/users` | read | — | http_status |
| `assignments` | `company_user_assign` | `POST /provisioning/companies/{companyId}/assign` | write | — | http_status |
| `assignments` | `company_user_unassign` | `POST /provisioning/companies/{companyId}/unassign` | write | — | http_status |
| `assignments` | `user_folder_list` | `GET /provisioning/users/{userId}/accounting-folders` | read | — | http_status |
| `assignments` | `user_internal_access_list` | `GET /provisioning/users/internal-access` | read | — | http_status |
| `companies` | `company_bulk_import_template_column_list` | `GET /provisioning/companies/{companyId}/bulk-import/templates/{template}/columns` | read | — | http_status |
| `companies` | `company_create` | `POST /provisioning/companies` | write | — | http_status |
| `companies` | `company_folder_accounting_type_bulk_update` | `POST /provisioning/companies/{companyId}/accounting-folders/bulk-change-accounting-type` | write | — | http_status |
| `companies` | `company_folder_bulk_import` | `POST /provisioning/companies/{companyId}/accounting-folders/bulk-import` | write | — | http_status |
| `companies` | `company_folder_bulk_move` | `POST /provisioning/companies/{companyId}/bulk-migrate` | write | — | http_status |
| `companies` | `company_folder_create` | `POST /provisioning/companies/{companyId}/accounting-folders` | write | — | http_status |
| `companies` | `company_folder_import` | `POST /provisioning/companies/{companyId}/accounting-folders/import` | write | — | http_status |
| `companies` | `company_folder_list` | `GET /provisioning/companies/{companyId}/accounting-folders` | read | — | http_status |
| `companies` | `company_folder_migrate` | `POST /provisioning/companies/{companyId}/accounting-folders/migrate` | write | — | http_status |
| `companies` | `company_folder_move` | `POST /provisioning/companies/{companyId}/migrate` | write | — | http_status |
| `companies` | `company_folder_search` | `GET /provisioning/companies/{companyId}/accounting-folders/search` | read | page_number | http_status |
| `companies` | `company_natural_person_delete` | `DELETE /provisioning/companies/{companyId}/natural-persons/{naturalPersonId}` | write | — | http_status |
| `companies` | `company_natural_person_list` | `GET /provisioning/companies/{companyId}/natural-persons` | read | — | http_status |
| `companies` | `company_participation_bulk_import` | `POST /provisioning/companies/{companyId}/participations/bulk-import` | write | — | http_status |
| `companies` | `company_participation_import` | `POST /provisioning/companies/{companyId}/participations/import` | write | — | http_status |
| `companies` | `company_shareholder_bulk_import` | `POST /provisioning/companies/{companyId}/shareholders/bulk-import` | write | — | http_status |
| `companies` | `company_shareholder_import` | `POST /provisioning/companies/{companyId}/shareholders/import` | write | — | http_status |
| `companies` | `company_update` | `PUT /provisioning/companies/{companyId}` | write | — | http_status |
| `companies` | `company_user_bulk_create` | `POST /provisioning/companies/{companyId}/users/many` | write | — | http_status |
| `companies` | `company_user_create` | `POST /provisioning/companies/{companyId}/users` | write | — | http_status |
| `companies` | `company_user_disable` | `PUT /provisioning/companies/{companyId}/users/{userId}/disable` | write | — | http_status |
| `companies` | `company_user_list` | `GET /provisioning/companies/{companyId}/users` | read | — | http_status |
| `documents` | `dossier_accounting_document_get` | `GET /v1/dossiers/{dossierId}/accounting-documents/{documentId}` | read | — | http_status |
| `entries` | `dossier_entry_bulk_create` | `POST /v1/dossiers/{dossierId}/entries` | write | — | http_status |
| `entries` | `dossier_entry_bulk_update` | `PUT /v1/dossiers/{dossierId}/entries` | write | — | http_status |
| `entries` | `dossier_entry_line_analytics_add` | `POST /v1/dossiers/{dossierId}/analytics/entrylines/add` | write | — | http_status |
| `entries` | `dossier_entry_line_change_count_get` | `GET /v1/dossiers/{dossierId}/entry-lines/changes/count` | read | — | http_status |
| `entries` | `dossier_entry_line_change_list` | `GET /v1/dossiers/{dossierId}/entry-lines/changes` | read | — | http_status |
| `entries` | `dossier_entry_line_change_with_analytics_list` | `GET /v1/dossiers/{dossierId}/entry-lines/changes-with-analytics` | read | — | http_status |
| `entries` | `dossier_entry_line_count_get` | `GET /v1/dossiers/{dossierId}/entry-lines/count` | read | — | http_status |
| `entries` | `dossier_entry_line_list` | `GET /v1/dossiers/{dossierId}/entry-lines` | read | — | http_status |
| `entries` | `dossier_lettering_create` | `POST /v1/dossiers/{dossierId}/letterings` | write | — | http_status |
| `entries` | `dossier_lettering_delete` | `DELETE /v1/dossiers/{dossierId}/letterings` | write | — | http_status |
| `entries` | `dossier_virtual_opening_entry_get` | `POST /v1/dossier/{dossierId}/anouveaux/virtual` | read | — | http_status |
| `folders` | `folder_accounting_period_create` | `POST /provisioning/accounting-folders/{accountingFolderId}/accounting-periods` | write | — | http_status |
| `folders` | `folder_activate` | `POST /provisioning/accounting-folders/{accountingFolderId}/active` | write | — | http_status |
| `folders` | `folder_archive` | `POST /provisioning/accounting-folders/{accountingFolderId}/archive` | write | — | http_status |
| `folders` | `folder_archived_delete` | `GET /provisioning/accounting-folders/{accountingFolderId}/delete-archived-folder` | write | — | http_status |
| `folders` | `folder_by_external_id_list` | `GET /provisioning/accounting-folders/by-external-id` | read | — | http_status |
| `folders` | `folder_client_invite` | `POST /provisioning/accounting-folders/{accountingFolderId}/client-invitation` | write | — | http_status |
| `folders` | `folder_client_list` | `GET /provisioning/accounting-folders/{accountingFolderId}/client-listing` | read | — | http_status |
| `folders` | `folder_client_remove` | `POST /provisioning/accounting-folders/{accountingFolderId}/client-remove` | write | — | http_status |
| `folders` | `folder_delete` | `DELETE /provisioning/accounting-folders/{accountingFolderId}` | write | — | http_status |
| `folders` | `folder_permanent_file_fiscal_get` | `GET /provisioning/accounting-folders/{accountingFolderId}/permanent-file/fiscal` | read | — | http_status |
| `folders` | `folder_permanent_file_fiscal_update` | `PUT /v1/accounting-folders/{accountingFolderId}/permanent-file/fiscal` | write | — | http_status |
| `folders` | `folder_permanent_file_general_get` | `GET /provisioning/accounting-folders/{accountingFolderId}/permanent-file/general` | read | — | http_status |
| `folders` | `folder_permanent_file_general_update` | `PUT /provisioning/accounting-folders/{accountingFolderId}/permanent-file/general` | write | — | http_status |
| `folders` | `folder_permanent_file_legal_get` | `GET /provisioning/accounting-folders/{accountingFolderId}/permanent-file/legal` | read | — | http_status |
| `folders` | `folder_permanent_file_legal_update` | `PUT /v1/accounting-folders/{accountingFolderId}/permanent-file/legal` | write | — | http_status |
| `folders` | `folder_permanent_file_social_get` | `GET /provisioning/accounting-folders/{accountingFolderId}/permanent-file/social` | read | — | http_status |
| `folders` | `folder_permanent_file_update` | `PATCH /provisioning/accounting-folders/{accountingFolderId}/permanent-file` | write | — | http_status |
| `folders` | `folder_unarchive` | `GET /provisioning/accounting-folders/{accountingFolderId}/unarchive` | write | — | http_status |
| `references` | `reference_legal_form_list` | `GET /provisioning/references/legal-forms` | read | — | http_status |
| `references` | `reference_naf_code_list` | `GET /provisioning/references/naf-codes` | read | — | http_status |
| `references` | `reference_tax_system_list` | `GET /provisioning/references/tax-system` | read | — | http_status |
| `references` | `reference_vat_system_list` | `GET /provisioning/references/vats` | read | — | http_status |

Écrites à la main et gardées : `user_whoami`.

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `GET /provisioning/companies/{companyId}/bulk-import/templates/{template}/file` | fichier du gabarit d'import : contenu binaire déclaré en application/json, forme de la réponse à confirmer | réglages |
| `GET /provisioning/companies/{companyId}/users/{userId}/accounting-folders` | dépréciée par la spécification | automatique |
| `GET /v1/accounting-firms/{cabinetId}/dossiers` | dépréciée par la spécification | automatique |
| `GET /v1/accounting-firms/{cabinetId}/dossiers/{dossierId}/unarchive` | dépréciée par la spécification | automatique |
| `GET /v1/dossiers/{dossierId}/dossier-permanent/fiscal` | dépréciée par la spécification | automatique |
| `GET /v1/dossiers/{dossierId}/dossier-permanent/general` | dépréciée par la spécification | automatique |
| `GET /v1/dossiers/{dossierId}/dossier-permanent/legal` | dépréciée par la spécification | automatique |
| `GET /v1/dossiers/{dossierId}/dossier-permanent/social` | dépréciée par la spécification | automatique |
| `GET /v1/dossiers/{dossierId}/users` | dépréciée par la spécification | automatique |
| `POST /provisioning/companies/{companyId}/bulk-import` | corps multipart/form-data : fonction propre ou encodeur à écrire à la main | automatique |
| `POST /v1/accounting-firms/{cabinetId}/dossiers` | dépréciée par la spécification | automatique |
| `POST /v1/accounting-firms/{cabinetId}/dossiers/{dossierId}/accounting-periods` | dépréciée par la spécification | automatique |
| `POST /v1/accounting-firms/{cabinetId}/dossiers/{dossierId}/archive` | dépréciée par la spécification | automatique |
| `POST /v1/accounting-firms/{cabinetId}/users` | dépréciée par la spécification | automatique |
| `POST /v1/accounting-firms/{id}/migrate` | dépréciée par la spécification | automatique |
| `POST /v1/dossiers/{dossierId}/accounting-documents` | corps multipart/form-data : fonction propre ou encodeur à écrire à la main | automatique |
| `PUT /v1/accounting-firms/{cabinetId}/dossiers/{dossierId}/general` | dépréciée par la spécification | automatique |

Hors du périmètre retenu (`[scope]` des réglages), par raison :

| Raison | Opérations |
| :--- | ---: |
| API interne de l'application web d'Inqom (/api/app et chemins voisins) : hors des chemins destinés aux intégrations | 800 |

## Écarts depuis la génération précédente

Version `0.1.0` (spécification `v1`) : ajouts ou modifications compatibles.
* En-tête modifié (`connector.json`).

## Points à relire

- [x] `auth` : moyens oauth2_code : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai user_internal_access_list ; « qui suis-je » user_whoami
- [x] `effects` : GET /provisioning/accounting-folders/{accountingFolderId}/delete-archived-folder : effet write imposé par les réglages ; GET /provisioning/accounting-folders/{accountingFolderId}/unarchive : effet write imposé par les réglages ; POST /v1/dossier/{dossierId}/anouveaux/virtual : effet read imposé par les réglages
- [x] `excluded` : exclusions automatiques à confirmer (ou opérations à écrire à la main) : GET /provisioning/companies/{companyId}/users/{userId}/accounting-folders, GET /v1/accounting-firms/{cabinetId}/dossiers, GET /v1/accounting-firms/{cabinetId}/dossiers/{dossierId}/unarchive, GET /v1/dossiers/{dossierId}/dossier-permanent/fiscal, GET /v1/dossiers/{dossierId}/dossier-permanent/general, GET /v1/dossiers/{dossierId}/dossier-permanent/legal, GET /v1/dossiers/{dossierId}/dossier-permanent/social, GET /v1/dossiers/{dossierId}/users, POST /provisioning/companies/{companyId}/bulk-import, POST /v1/accounting-firms/{cabinetId}/dossiers, POST /v1/accounting-firms/{cabinetId}/dossiers/{dossierId}/accounting-periods, POST /v1/accounting-firms/{cabinetId}/dossiers/{dossierId}/archive, POST /v1/accounting-firms/{cabinetId}/users, POST /v1/accounting-firms/{id}/migrate, POST /v1/dossiers/{dossierId}/accounting-documents, PUT /v1/accounting-firms/{cabinetId}/dossiers/{dossierId}/general
- [x] `i18n` : clés lyxal_i18n connect.inqom.name, connect.inqom.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : company_create.siren : règle siren déduite du nom ; company_folder_bulk_import.accounting_folders[].Siren : règle siren déduite du nom ; company_folder_create.siren : règle siren déduite du nom ; company_folder_import.accounting_folder.Siren : règle siren déduite du nom ; company_update.siren : règle siren déduite du nom ; dossier_balance_list.end_date : format date-time écarté (réglages [inputs] plain) ; dossier_balance_list.start_date : format date-time écarté (réglages [inputs] plain) ; dossier_entry_bulk_create.body[].Lines[].Analytics[] : objet de plus de 4 niveaux, taille sérialisée bornée ; dossier_entry_bulk_create.body[].Lines[].Quantities[] : objet de plus de 4 niveaux, taille sérialisée bornée ; dossier_entry_bulk_update.body[].Lines[].Quantities[] : objet de plus de 4 niveaux, taille sérialisée bornée ; dossier_entry_line_analytics_add.entry_lines_analytics[].Axises[].Tags[] : objet de plus de 4 niveaux, taille sérialisée bornée ; dossier_entry_line_change_count_get.changed_after : format date-time écarté (réglages [inputs] plain) ; dossier_entry_line_change_count_get.end_date : format date-time écarté (réglages [inputs] plain) ; dossier_entry_line_change_count_get.start_date : format date-time écarté (réglages [inputs] plain) ; dossier_entry_line_change_list.changed_after : format date-time écarté (réglages [inputs] plain) ; dossier_entry_line_change_list.changed_before : format date-time écarté (réglages [inputs] plain) ; dossier_entry_line_change_list.end_date : format date-time écarté (réglages [inputs] plain) ; dossier_entry_line_change_list.start_date : format date-time écarté (réglages [inputs] plain) ; dossier_entry_line_change_with_analytics_list.changed_after : format date-time écarté (réglages [inputs] plain) ; dossier_entry_line_change_with_analytics_list.changed_before : format date-time écarté (réglages [inputs] plain) ; dossier_entry_line_change_with_analytics_list.end_date : format date-time écarté (réglages [inputs] plain) ; dossier_entry_line_change_with_analytics_list.start_date : format date-time écarté (réglages [inputs] plain) ; dossier_entry_line_count_get.end_date : format date-time écarté (réglages [inputs] plain) ; dossier_entry_line_count_get.start_date : format date-time écarté (réglages [inputs] plain) ; dossier_entry_line_list.end_date : format date-time écarté (réglages [inputs] plain) ; dossier_entry_line_list.start_date : format date-time écarté (réglages [inputs] plain) ; dossier_virtual_opening_entry_get.begin_date : format date-time écarté (réglages [inputs] plain) ; folder_permanent_file_general_update.siren : règle siren déduite du nom ; folder_permanent_file_update.siren : règle siren déduite du nom
- [x] `license` : licence de la spécification : aucune licence déclarée par la description : non recopiée dans le dépôt, lue pour les noms, chemins et schémas
- [x] `output` : company_bulk_import_template_column_list : réponse entière (SheetName, Template à côté de Columns) ; dossier_virtual_opening_entry_get : réponse entière (BankManaged, Conf, Date, DocDate, DocRef, DueDate… à côté de Lines) ; folder_permanent_file_general_get : réponse entière (AcceptProviderEmails, AccountingFolderTypology, AccountingMode, AccountingType, Activity, Address… à côté de Addresses)
- [x] `pagination` : dossier_entry_line_change_list : liste sans pagination reconnue (none) ; dossier_entry_line_change_with_analytics_list : liste sans pagination reconnue (none) ; dossier_entry_line_list : liste sans pagination reconnue (none)
- [x] `rate_limit` : débit déclaré : {"burst": 5, "level": "app", "per_second": 2} (documentation du service) et limites des réponses (4 Mio)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : company_folder_accounting_type_bulk_update, company_folder_bulk_move, company_folder_migrate, company_folder_move, company_natural_person_delete, company_user_disable, company_user_unassign, dossier_entry_bulk_create, dossier_entry_bulk_update, dossier_lettering_delete, folder_archive, folder_archived_delete, folder_client_remove, folder_delete
