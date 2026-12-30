# Couverture du connecteur `myunisoft`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : MyUnisoft, version `1` (OpenAPI 3.0.3)
* Empreinte de la spécification : `sha256:f9efdb6fa749cc32803135a5bcbd57de6a165d0129e906b8f84c2d4756fdd56d`
* Source : https://docs.api.myunisoft.fr/ et https://github.com/MyUnisoft/api-partenaires (documentation publique lue le 2026-12-30 : description écrite d'après elle)
* Licence de la spécification : description écrite pour Lyxal d'après la documentation publique (faits seulement), sous la licence du crate
* Version du connecteur : `0.1.0`
* Opérations : 151 générées, 25 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `accounts` | `account_contact_update` | `PUT /api/v1/account/contact` | write | — | json_pointer |
| `accounts` | `account_detail_list` | `GET /api/v1/account/v2` | read | — | json_pointer |
| `accounts` | `account_entry_list` | `GET /api/v1/account/entries` | read | — | json_pointer |
| `accounts` | `account_find_or_create` | `POST /api/v1/account` | write | — | json_pointer |
| `accounts` | `account_list` | `GET /api/v1/account` | read | — | json_pointer |
| `accounts` | `account_update` | `PUT /api/v1/account` | write | — | json_pointer |
| `accounts` | `balance_detail_get` | `GET /api/v1/balance_dynamique/v2` | read | — | json_pointer |
| `accounts` | `balance_get` | `GET /api/v1/balance_dynamique` | read | — | json_pointer |
| `accounts` | `general_ledger_download` | `GET /api/v1/grand_livre` | read | — | json_pointer |
| `accounts` | `lettering_set` | `PUT /api/v1/entry/lettering` | write | — | json_pointer |
| `accounts` | `next_lettering_get` | `GET /api/v1/account/next_lettering` | read | — | json_pointer |
| `accounts` | `payment_type_list` | `GET /api/v1/payment_type` | read | — | json_pointer |
| `accounts` | `vat_parameter_list` | `GET /api/v1/vat_param` | read | — | json_pointer |
| `analytics` | `axis_create` | `POST /api/v1/analytics/axes` | write | — | json_pointer |
| `analytics` | `axis_delete` | `DELETE /api/v1/analytics/axes/{id_axe}` | write | — | json_pointer |
| `analytics` | `axis_get` | `GET /api/v1/analytics/axes/{id_axe}` | read | — | json_pointer |
| `analytics` | `axis_list` | `GET /api/v1/analytics/axes` | read | — | json_pointer |
| `analytics` | `axis_update` | `PUT /api/v1/analytics/axes/{id_axe}` | write | — | json_pointer |
| `analytics` | `default_repartition_list` | `GET /api/v1/analytics/repartitions` | read | — | json_pointer |
| `analytics` | `default_section_get` | `GET /api/v1/analytics/axes/{id_axe}/defaultsection` | read | — | json_pointer |
| `analytics` | `entry_line_repartition_list` | `GET /api/v1/analytics/line_entries/{id_line_entry}/repartitions` | read | — | json_pointer |
| `analytics` | `repartition_key_create` | `POST /api/v1/analytics/axes/{id_axe}/repartition_keys` | write | — | json_pointer |
| `analytics` | `repartition_key_delete` | `DELETE /api/v1/analytics/axes/{id_axe}/repartition_keys/{id_repartition_key}` | write | — | json_pointer |
| `analytics` | `repartition_key_get` | `GET /api/v1/analytics/axes/{id_axe}/repartition_keys/{id_repartition_key}` | read | — | json_pointer |
| `analytics` | `repartition_key_list` | `GET /api/v1/analytics/axes/{id_axe}/repartition_keys` | read | — | json_pointer |
| `analytics` | `repartition_key_update` | `PUT /api/v1/analytics/axes/{id_axe}/repartition_keys/{id_repartition_key}` | write | — | json_pointer |
| `analytics` | `repartition_rate_list` | `GET /api/v1/analytics/repartition_keys/{id_repartition_key}/repartition` | read | — | json_pointer |
| `analytics` | `repartition_rate_set` | `POST /api/v1/analytics/repartition_keys/{id_repartition_key}/repartition` | write | — | json_pointer |
| `analytics` | `section_create` | `POST /api/v1/analytics/axes/{id_axe}/sections` | write | — | json_pointer |
| `analytics` | `section_delete` | `DELETE /api/v1/analytics/sections/{id_section}` | write | — | json_pointer |
| `analytics` | `section_get` | `GET /api/v1/analytics/sections/{id_section}` | read | — | json_pointer |
| `analytics` | `section_list` | `GET /api/v1/analytics/axes/{id_axe}/sections` | read | — | json_pointer |
| `analytics` | `section_update` | `PUT /api/v1/analytics/sections/{id_section}` | write | — | json_pointer |
| `dashboards` | `dashboard_get` | `GET /api/v1/dashboard` | read | — | json_pointer |
| `dashboards` | `progression_get` | `GET /api/v1/dashboard/society/progression` | read | — | json_pointer |
| `dashboards` | `waiting_account_get` | `GET /api/v1/customer_waiting_account/widget` | read | — | json_pointer |
| `documents` | `document_download` | `GET /api/v1/document/{documentId}/file` | read | — | json_pointer |
| `documents` | `document_follow_up_list` | `POST /api/v1/document_follow_up` | read | offset_limit | json_pointer |
| `documents` | `document_get` | `GET /api/v1/document/{documentId}/data` | read | — | json_pointer |
| `documents` | `document_list` | `GET /api/v1/documents/data` | read | — | json_pointer |
| `documents` | `pending_document_list` | `GET /api/v1/document/pending` | read | offset_limit | json_pointer |
| `documents` | `various_document_list` | `GET /api/v1/variousDocuments` | read | — | json_pointer |
| `entries` | `edi_file_download` | `GET /api/v1/accounting/export/edi` | read | — | json_pointer |
| `entries` | `entry_batch_create` | `POST /api/v1/entry/batch` | write | — | json_pointer |
| `entries` | `entry_batch_get` | `GET /api/v1/entry/batch/{batch_id}` | read | — | json_pointer |
| `entries` | `entry_batch_update` | `PUT /api/v1/entry/batch` | write | — | json_pointer |
| `entries` | `entry_comment_create` | `POST /api/v1/entry/comment` | write | — | json_pointer |
| `entries` | `entry_comment_delete` | `DELETE /api/v1/entry/comment/{comment_id}` | write | — | json_pointer |
| `entries` | `entry_comment_update` | `PUT /api/v1/entry/comment/{comment_id}` | write | — | json_pointer |
| `entries` | `entry_create` | `POST /api/v1/entry` | write | — | json_pointer |
| `entries` | `entry_delete` | `DELETE /api/v1/entry/{entry_id}` | write | — | json_pointer |
| `entries` | `entry_draft_create` | `POST /api/v1/entry/temp` | write | — | json_pointer |
| `entries` | `entry_line_get` | `GET /api/v1/entry/line_entry` | read | — | json_pointer |
| `entries` | `entry_origin_get` | `GET /api/v1/entry/id` | read | — | json_pointer |
| `entries` | `entry_search` | `POST /api/v1/entries` | read | — | json_pointer |
| `entries` | `fec_export` | `POST /api/v1/export/fec` | read | — | json_pointer |
| `entries` | `flag_request_list` | `GET /api/v1/flags/comment_attach_doc` | read | — | json_pointer |
| `entries` | `flag_set` | `PUT /api/v1/flags` | write | — | json_pointer |
| `entries` | `flag_type_list` | `GET /api/v1/flags` | read | — | json_pointer |
| `entries` | `yooz_reference_export` | `GET /api/v1/accounting/export/yooz` | read | — | json_pointer |
| `firm` | `account_model_account_list` | `GET /api/v1/model/account/{id}/detail` | read | — | json_pointer |
| `firm` | `account_model_journal_list` | `GET /api/v1/model/account/{id}/diary` | read | — | json_pointer |
| `firm` | `account_model_list` | `GET /api/v1/model/account` | read | — | json_pointer |
| `firm` | `account_model_vat_list` | `GET /api/v1/model/account/{id}/vat_param` | read | — | json_pointer |
| `firm` | `edi_account_list` | `GET /api/v1/society/compte_edi` | read | — | json_pointer |
| `firm` | `firm_list` | `GET /api/v1/member` | read | — | json_pointer |
| `firm` | `folder_module_list` | `GET /api/v1/dashboard/modules` | read | — | json_pointer |
| `firm` | `management_center_list` | `GET /api/v1/society/gestion_center` | read | — | json_pointer |
| `firm` | `person_list` | `GET /api/v1/pers_physique` | read | — | json_pointer |
| `firm` | `profile_list` | `GET /api/v1/profils` | read | — | json_pointer |
| `firm` | `profile_type_list` | `GET /api/v1/profils/type` | read | — | json_pointer |
| `firm` | `third_party_statistic_list` | `GET /api/v1/core/statistic/thirdParty` | read | — | json_pointer |
| `firm` | `user_create` | `POST /api/v1/user` | write | — | json_pointer |
| `firm` | `user_delete` | `DELETE /api/v1/user` | write | — | json_pointer |
| `firm` | `user_folder_list` | `GET /api/v1/accounting/access` | read | — | json_pointer |
| `firm` | `user_list` | `GET /api/v1/users_v2` | read | — | json_pointer |
| `firm` | `user_update` | `PUT /api/v1/user` | write | — | json_pointer |
| `firm` | `wallet_list` | `GET /api/v1/wallet` | read | — | json_pointer |
| `folders` | `accounting_parameters_get` | `GET /api/v1/society/accountingParameters` | read | — | json_pointer |
| `folders` | `associate_company_set` | `POST /api/v1/associate/legal_entity` | write | — | json_pointer |
| `folders` | `associate_list` | `GET /api/v1/society/{id_society}/associate` | read | — | json_pointer |
| `folders` | `associate_person_set` | `POST /api/v1/associate/natural_person` | write | — | json_pointer |
| `folders` | `building_create` | `POST /api/v1/building` | write | — | json_pointer |
| `folders` | `building_delete` | `DELETE /api/v1/building` | write | — | json_pointer |
| `folders` | `building_list` | `GET /api/v1/building` | read | — | json_pointer |
| `folders` | `building_update` | `PUT /api/v1/building` | write | — | json_pointer |
| `folders` | `capital_update` | `POST /api/v1/society/capital` | write | — | json_pointer |
| `folders` | `company_public_data_get` | `GET /api/v1/society/data_gouv_fields` | read | — | json_pointer |
| `folders` | `establishment_close` | `PUT /api/v1/society/establishment/close` | write | — | json_pointer |
| `folders` | `establishment_create` | `POST /api/v1/society/establishment` | write | — | json_pointer |
| `folders` | `fiscal_year_close` | `PUT /api/v1/society/closeExercice` | write | — | json_pointer |
| `folders` | `fiscal_year_create` | `POST /api/v1/society/exercice` | write | — | json_pointer |
| `folders` | `fiscal_year_list` | `GET /api/v1/society/exercice` | read | — | json_pointer |
| `folders` | `fiscal_year_update` | `PUT /api/v1/society/exercice` | write | — | json_pointer |
| `folders` | `folder_archive` | `DELETE /api/v1/society` | write | — | json_pointer |
| `folders` | `folder_create` | `POST /api/v1/society` | write | — | json_pointer |
| `folders` | `folder_disable` | `PUT /api/v1/disable_accounting_folder` | write | — | json_pointer |
| `folders` | `folder_get` | `GET /api/v1/society` | read | — | json_pointer |
| `folders` | `folder_search` | `GET /api/v1/society/search` | read | — | json_pointer |
| `folders` | `folder_update` | `PUT /api/v1/society/{id_society}` | write | — | json_pointer |
| `folders` | `subsidiary_list` | `GET /api/v1/society/filiale_associate` | read | — | json_pointer |
| `folders` | `subsidiary_set` | `POST /api/v1/society/filiale_associate` | write | — | json_pointer |
| `folders` | `tax_file_get` | `GET /api/v1/society/fiscal_file` | read | — | json_pointer |
| `folders` | `tax_file_update` | `POST /api/v1/society/fiscal_file` | write | — | json_pointer |
| `journals` | `bank_account_create` | `POST /api/v1/rib` | write | — | json_pointer |
| `journals` | `bank_account_delete` | `DELETE /api/v1/rib` | write | — | json_pointer |
| `journals` | `bank_account_list` | `GET /api/v1/rib` | read | — | json_pointer |
| `journals` | `bank_account_update` | `PUT /api/v1/rib/{id}` | write | — | json_pointer |
| `journals` | `journal_create` | `POST /api/v1/diary` | write | — | json_pointer |
| `journals` | `journal_delete` | `DELETE /api/v1/diary` | write | — | json_pointer |
| `journals` | `journal_list` | `GET /api/v1/diary` | read | — | json_pointer |
| `journals` | `journal_update` | `PUT /api/v1/diary` | write | — | json_pointer |
| `mad` | `mad_account_list` | `GET /api/v1/mad/accounts` | read | — | json_pointer |
| `mad` | `mad_analytic_list` | `GET /api/v1/mad/analytics` | read | — | json_pointer |
| `mad` | `mad_associate_list` | `GET /api/v1/mad/associates` | read | — | json_pointer |
| `mad` | `mad_balance_get` | `GET /api/v1/mad/balance` | read | — | json_pointer |
| `mad` | `mad_bank_list` | `GET /api/v1/mad/banks` | read | — | json_pointer |
| `mad` | `mad_comment_list` | `GET /api/v1/mad/comments` | read | — | json_pointer |
| `mad` | `mad_entry_get` | `GET /api/v1/mad/entry` | read | — | json_pointer |
| `mad` | `mad_entry_list` | `GET /api/v1/mad/entries` | read | — | json_pointer |
| `mad` | `mad_export_start` | `GET /api/v1/mad/all` | write | — | json_pointer |
| `mad` | `mad_export_status` | `GET /api/v1/mad/all/status` | read | — | json_pointer |
| `mad` | `mad_firm_get` | `GET /api/v1/mad/accountingFirm` | read | — | json_pointer |
| `mad` | `mad_fiscal_year_list` | `GET /api/v1/mad/exercices` | read | — | json_pointer |
| `mad` | `mad_folder_get` | `GET /api/v1/mad/accountingFolder` | read | — | json_pointer |
| `mad` | `mad_journal_list` | `GET /api/v1/mad/journals` | read | — | json_pointer |
| `mad` | `mad_movement_list` | `GET /api/v1/mad/movements` | read | — | json_pointer |
| `mad` | `mad_payment_list` | `GET /api/v1/mad/payments` | read | — | json_pointer |
| `mad` | `mad_vat_list` | `GET /api/v1/mad/vats` | read | — | json_pointer |
| `references` | `activity_code_list` | `GET /api/v1/society/ape` | read | — | json_pointer |
| `references` | `country_list` | `GET /api/v1/country` | read | — | json_pointer |
| `references` | `currency_list` | `GET /api/v1/currencies` | read | — | json_pointer |
| `references` | `health_get` | `GET /api/partners/health` | read | — | json_pointer |
| `references` | `legal_form_list` | `GET /api/v1/legal_form` | read | — | json_pointer |
| `review` | `analytic_review_get` | `GET /api/v1/dadp/analytic_review` | read | — | json_pointer |
| `review` | `fixed_asset_list` | `GET /api/v1/immo` | read | — | json_pointer |
| `review` | `lease_list` | `GET /api/v1/leasings` | read | — | json_pointer |
| `review` | `loan_list` | `GET /api/v1/loans` | read | — | json_pointer |
| `review` | `review_cycle_list` | `GET /api/v1/dadp/cycle` | read | — | json_pointer |
| `review` | `review_list` | `GET /api/v1/dadp/dossier_revision_list` | read | — | json_pointer |
| `review` | `review_model_list` | `GET /api/v1/dadp/dossier_revision/models` | read | — | json_pointer |
| `review` | `review_task_list` | `GET /api/v1/dadp/work_program` | read | — | json_pointer |
| `review` | `vehicle_list` | `GET /api/v1/vehicles` | read | — | json_pointer |
| `webhooks` | `global_webhook_delete` | `DELETE /api/webhook/global/{id}` | write | — | json_pointer |
| `webhooks` | `global_webhook_event_list` | `GET /api/webhook/global/event/{name}` | read | — | json_pointer |
| `webhooks` | `global_webhook_get` | `GET /api/webhook/global/{id}` | read | — | json_pointer |
| `webhooks` | `global_webhook_list` | `GET /api/webhook/global` | read | — | json_pointer |
| `webhooks` | `webhook_delete` | `DELETE /api/v1/webhook/{webhookId}` | write | — | json_pointer |
| `webhooks` | `webhook_event_list` | `GET /api/v1/webhook/event/{name}/{accountingFolderId}` | read | — | json_pointer |
| `webhooks` | `webhook_get` | `GET /api/v1/webhook/{webhookId}` | read | — | json_pointer |
| `webhooks` | `webhook_list` | `GET /api/v1/webhook` | read | — | json_pointer |

Écrites à la main et gardées : `entry_changes`, `key_whoami`.

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `GET /api/v1/key/info` | servie par key_whoami, écrite à la main | réglages |
| `PATCH /api/v1/webhook/{webhookId}` | reçoit l'adresse de réception, secrète | réglages |
| `PATCH /api/webhook/global/{id}` | reçoit l'adresse de réception, secrète | réglages |
| `POST /api/authenticate` | appel de connexion d'une personne : rend ses jetons | réglages |
| `POST /api/authenticate/firm` | appel de connexion du moyen session | réglages |
| `POST /api/v1/TRA/partial` | fichier envoyé en corps binaire brut (application/octet-stream), hors du format de paquet | réglages |
| `POST /api/v1/accounting/import/fixed-assets` | fichier envoyé en corps binaire brut (application/octet-stream), hors du format de paquet | réglages |
| `POST /api/v1/accounting/import/loans` | fichier envoyé en corps binaire brut (application/octet-stream), hors du format de paquet | réglages |
| `POST /api/v1/csv` | fichier envoyé en corps binaire brut (application/octet-stream), hors du format de paquet | réglages |
| `POST /api/v1/document/add_all_types` | fichier envoyé en corps binaire brut (application/octet-stream), hors du format de paquet | réglages |
| `POST /api/v1/document/upload` | fichier envoyé en corps binaire brut (application/octet-stream), hors du format de paquet | réglages |
| `POST /api/v1/edi_account` | reçoit un mot de passe en entrée | réglages |
| `POST /api/v1/fec` | fichier envoyé en corps binaire brut (application/octet-stream), hors du format de paquet | réglages |
| `POST /api/v1/immo_import` | fichier envoyé en corps binaire brut (application/octet-stream), hors du format de paquet | réglages |
| `POST /api/v1/invoice` | fichier envoyé en corps binaire brut (application/octet-stream), hors du format de paquet | réglages |
| `POST /api/v1/leasings/import` | envoi de fichier multipart (15 Mo ou plus, formes exactes non décrites) | réglages |
| `POST /api/v1/loans/excel` | fichier envoyé en corps binaire brut (application/octet-stream), hors du format de paquet | réglages |
| `POST /api/v1/releve_bancaire` | fichier envoyé en corps binaire brut (application/octet-stream), hors du format de paquet | réglages |
| `POST /api/v1/society/accountingParameters` | objet complet dont la forme n'est décrite que par un exemple partiel | réglages |
| `POST /api/v1/variousDocuments` | envoi de fichier multipart attribué à une personne physique | réglages |
| `POST /api/v1/vehicles_import` | fichier envoyé en corps binaire brut (application/octet-stream), hors du format de paquet | réglages |
| `POST /api/v1/webhook` | reçoit l'adresse de réception, secrète ; à créer avec MyUnisoft ou par la collection publiée | réglages |
| `POST /api/webhook/global` | reçoit l'adresse de réception et un secret de signature | réglages |
| `PUT /api/v1/edi_account/{id}` | reçoit un mot de passe en entrée | réglages |
| `PUT /api/v1/entry/line_entry/label/line_id` | chemin ambigu : line_id est écrit en toutes lettres dans la documentation, sans dire comment désigner la ligne | réglages |

## Écarts depuis la génération précédente

Version `0.1.1` (spécification `1`) : ajouts ou modifications compatibles.
* Modifiées : `document_follow_up_list`, `entry_search`, `fec_export`, `mad_export_start`
* En-tête modifié (`connector.json`).

## Points à relire

- [x] `auth` : moyens composite_key, session : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai key_whoami ; « qui suis-je » key_whoami
- [x] `effects` : GET /api/v1/mad/all : effet write imposé par les réglages ; POST /api/v1/document_follow_up : effet read imposé par les réglages ; POST /api/v1/entries : effet read imposé par les réglages ; POST /api/v1/export/fec : effet read imposé par les réglages
- [x] `i18n` : clés lyxal_i18n connect.myunisoft.name, connect.myunisoft.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : account_update.complementary_info.iban_list[].bic : règle bic déduite du nom ; account_update.complementary_info.iban_list[].iban : règle iban déduite du nom ; account_update.complementary_info.siren : règle siren déduite du nom ; bank_account_create.bic : règle bic déduite du nom ; bank_account_create.iban : règle iban déduite du nom ; bank_account_update.bic : règle bic déduite du nom ; bank_account_update.iban : règle iban déduite du nom ; company_public_data_get.siren : règle siren déduite du nom ; entry_batch_create.entries[].entry_list[].analytique[] : objet de plus de 4 niveaux, taille sérialisée bornée ; entry_batch_create.entries[].entry_list[].currency : règle currency_code déduite du nom ; entry_batch_create.entries[].entry_list[].pj_list[] : objet de plus de 4 niveaux, taille sérialisée bornée ; entry_batch_update.entries[].entry_list[].analytique[] : objet de plus de 4 niveaux, taille sérialisée bornée ; entry_batch_update.entries[].entry_list[].currency : règle currency_code déduite du nom ; entry_batch_update.entries[].entry_list[].pj_list[] : objet de plus de 4 niveaux, taille sérialisée bornée ; entry_create.entry_list[].analytique[].repartition[] : objet de plus de 4 niveaux, taille sérialisée bornée ; entry_create.entry_list[].currency : règle currency_code déduite du nom ; entry_draft_create.entry_list[].analytique[].repartition[] : objet de plus de 4 niveaux, taille sérialisée bornée ; entry_draft_create.entry_list[].currency : règle currency_code déduite du nom ; establishment_create.siret : règle luhn déduite du nom ; folder_create.siret : règle luhn déduite du nom ; folder_get.siret : règle luhn déduite du nom ; folder_update.siret : règle luhn déduite du nom ; tax_file_update.adv_phone_number : règle phone déduite du nom ; tax_file_update.ecf_siren : règle siren déduite du nom ; tax_file_update.siren_assujetti_unique : règle siren déduite du nom ; tax_file_update.tva_intraco : règle vat_number_fr déduite du nom ; user_create.access_list[].siret : règle luhn déduite du nom ; user_update.access_list[].siret : règle luhn déduite du nom
- [x] `license` : licence de la spécification : description écrite pour Lyxal d'après la documentation publique (faits seulement), sous la licence du crate
- [x] `output` : account_entry_list : réponse entière (thisAccount, total_credit, total_debit à côté de list_entries_line) ; balance_detail_get : réponse entière (end_date, start_date à côté de accounts) ; currency_list : réponse entière (base, date_rate à côté de array_rates) ; dashboard_get : réponse entière (id_config_user_dashboard à côté de cards_list) ; document_download : réponse binaire, rendue { size, content_type, content_base64 } ; document_get : réponse entière (accountingFirm, accountingFolder, createdAt, id, name, revisionFolder… à côté de folderPath) ; edi_file_download : réponse binaire, rendue { size, content_type, content_base64 } ; entry_search : réponse entière (credit_total, debit_total, type à côté de entry_array) ; fec_export : réponse en texte (output.format) ; general_ledger_download : réponse binaire, rendue { size, content_type, content_base64 } ; mad_entry_get : réponse entière (attachments, currency, date, dueDate, journal, producerId à côté de movements) ; progression_get : réponse entière (period à côté de data) ; user_list : réponse entière (bdelete à côté de user_array)
- [x] `pagination` : 2 listes sans maximum connu de taille de page, terminées sur une page vide : document_follow_up_list, pending_document_list ; account_model_list : liste sans pagination reconnue (none) ; flag_type_list : liste sans pagination reconnue (none) ; person_list : liste sans pagination reconnue (none) ; review_list : liste sans pagination reconnue (none) ; review_model_list : liste sans pagination reconnue (none) ; subsidiary_list : liste sans pagination reconnue (none)
- [x] `rate_limit` : débit déclaré : {"burst": 10, "level": "connection", "per_second": 2} (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs secrets retirés des réponses (output.redact) : download (2), link (3), pw_silae_secured (1), pw_ws_silae_secured (1), thumbnail (3), token (3)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : account_update, associate_company_set, associate_person_set, axis_delete, bank_account_create, bank_account_delete, bank_account_update, building_delete, capital_update, entry_batch_create, entry_batch_update, entry_comment_delete, entry_create, entry_delete, entry_draft_create, establishment_close, fiscal_year_close, fiscal_year_create, fiscal_year_update, folder_archive, folder_create, folder_disable, folder_update, global_webhook_delete, journal_delete, lettering_set, repartition_key_delete, section_delete, subsidiary_set, tax_file_update, user_create, user_delete, user_update, webhook_delete
