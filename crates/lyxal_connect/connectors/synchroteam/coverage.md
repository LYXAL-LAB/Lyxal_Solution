# Couverture du connecteur `synchroteam`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Synchroteam, version `2026-12-30` (OpenAPI 3.1.0)
* Empreinte de la spécification : `sha256:fc35ca0bd49d865c35dbba8388bee37a59fe9b3cabe735ea4049ee75129f82b1`
* Source : https://api.synchroteam.com/ (documentation publique lue le 2026-12-30 : description écrite d'après elle)
* Licence de la spécification : description écrite pour Lyxal d'après la documentation publique (faits seulement), sous la licence du crate
* Version du connecteur : `0.1.0`
* Opérations : 106 générées, 0 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `activities` | `activity_delete` | `DELETE /activity/delete` | write | — | http_status |
| `activities` | `activity_get` | `GET /activity/details` | read | — | http_status |
| `activities` | `activity_list` | `GET /activity/list` | read | page_number | http_status |
| `activities` | `activity_type_list` | `GET /activityType/list` | read | page_number | http_status |
| `activities` | `activity_upsert` | `POST /activity/send` | write | — | http_status |
| `attachments` | `attachment_create` | `POST /attachment/create` | write | — | http_status |
| `attachments` | `attachment_delete` | `DELETE /attachment/delete` | write | — | http_status |
| `attachments` | `attachment_get` | `GET /attachment/details` | read | — | http_status |
| `attachments` | `attachment_list` | `GET /attachment/list` | read | page_number | http_status |
| `contracts` | `contract_get` | `GET /contract/details` | read | — | http_status |
| `contracts` | `contract_list` | `GET /contract/list` | read | page_number | http_status |
| `contracts` | `contract_upsert` | `POST /contract/send` | write | — | http_status |
| `customers` | `customer_activate` | `POST /customer/activate` | write | — | http_status |
| `customers` | `customer_deactivate` | `POST /customer/desactivate` | write | — | http_status |
| `customers` | `customer_delete` | `DELETE /customer/delete` | write | — | http_status |
| `customers` | `customer_get` | `GET /customer/details` | read | — | http_status |
| `customers` | `customer_list` | `GET /customer/list` | read | page_number | http_status |
| `customers` | `customer_restore` | `POST /customer/undelete` | write | — | http_status |
| `customers` | `customer_upsert` | `POST /customer/send` | write | — | http_status |
| `equipment` | `equipment_activate` | `POST /equipment/activate` | write | — | http_status |
| `equipment` | `equipment_deactivate` | `POST /equipment/desactivate` | write | — | http_status |
| `equipment` | `equipment_delete` | `DELETE /equipment/delete` | write | — | http_status |
| `equipment` | `equipment_get` | `GET /equipment/details` | read | — | http_status |
| `equipment` | `equipment_list` | `GET /equipment/list` | read | page_number | http_status |
| `equipment` | `equipment_restore` | `POST /equipment/undelete` | write | — | http_status |
| `equipment` | `equipment_transfer` | `POST /equipment/transfer` | write | — | http_status |
| `equipment` | `equipment_upsert` | `POST /equipment/send` | write | — | http_status |
| `invoices` | `credit_note_get` | `GET /creditnote/details` | read | — | http_status |
| `invoices` | `credit_note_list` | `GET /creditnote/list` | read | page_number | http_status |
| `invoices` | `invoice_cancel` | `POST /invoice/cancel` | write | — | http_status |
| `invoices` | `invoice_duplicate` | `POST /invoice/duplicate` | write | — | http_status |
| `invoices` | `invoice_get` | `GET /invoice/details` | read | — | http_status |
| `invoices` | `invoice_list` | `GET /invoice/list` | read | page_number | http_status |
| `invoices` | `invoice_upsert` | `POST /invoice/send` | write | — | http_status |
| `invoices` | `quotation_cancel` | `POST /quotation/cancel` | write | — | http_status |
| `invoices` | `quotation_duplicate` | `POST /quotation/duplicate` | write | — | http_status |
| `invoices` | `quotation_get` | `GET /quotation/details` | read | — | http_status |
| `invoices` | `quotation_list` | `GET /quotation/list` | read | page_number | http_status |
| `invoices` | `quotation_upsert` | `POST /quotation/send` | write | — | http_status |
| `jobs` | `job_cancel` | `POST /job/cancel` | write | — | http_status |
| `jobs` | `job_complete` | `POST /job/complete` | write | — | http_status |
| `jobs` | `job_confirm` | `POST /job/confirm` | write | — | http_status |
| `jobs` | `job_custom_field_set` | `POST /customfield/send` | write | — | http_status |
| `jobs` | `job_delete` | `DELETE /job/delete` | write | — | http_status |
| `jobs` | `job_get` | `GET /job/details` | read | — | http_status |
| `jobs` | `job_list` | `GET /job/list` | read | page_number | http_status |
| `jobs` | `job_part_add` | `POST /job/parts/send` | write | — | http_status |
| `jobs` | `job_pause` | `POST /job/pause` | write | — | http_status |
| `jobs` | `job_photo_list` | `GET /job/photos` | read | — | http_status |
| `jobs` | `job_schedule` | `POST /job/schedule` | write | — | http_status |
| `jobs` | `job_start` | `POST /job/start` | write | — | http_status |
| `jobs` | `job_type_get` | `GET /jobtype/details` | read | — | http_status |
| `jobs` | `job_type_list` | `GET /jobtype/list` | read | page_number | http_status |
| `jobs` | `job_type_upsert` | `POST /jobtype/send` | write | — | http_status |
| `jobs` | `job_unschedule` | `POST /job/unschedule` | write | — | http_status |
| `jobs` | `job_upsert` | `POST /job/send` | write | — | http_status |
| `jobs` | `job_validate` | `POST /job/validate` | write | — | http_status |
| `jobs` | `scheduling_window_list` | `GET /jobschedulingwindow/list` | read | page_number | http_status |
| `parts` | `depot_get` | `GET /depot/details` | read | — | http_status |
| `parts` | `depot_list` | `GET /depot/list` | read | page_number | http_status |
| `parts` | `depot_quantity_set` | `POST /depot/quantities` | write | — | http_status |
| `parts` | `part_delete` | `DELETE /part/delete` | write | — | http_status |
| `parts` | `part_get` | `GET /part/details` | read | — | http_status |
| `parts` | `part_list` | `GET /part/list` | read | page_number | http_status |
| `parts` | `part_move` | `POST /partmovement/do` | write | — | http_status |
| `parts` | `part_price_set` | `POST /part/prices` | write | — | http_status |
| `parts` | `part_request_fulfill` | `POST /partrequest/fulfill` | write | — | http_status |
| `parts` | `part_request_get` | `GET /partrequest/details` | read | — | http_status |
| `parts` | `part_request_list` | `GET /partrequest/list` | read | page_number | http_status |
| `parts` | `part_request_upsert` | `POST /partrequest/send` | write | — | http_status |
| `parts` | `part_upsert` | `POST /part/send` | write | — | http_status |
| `projects` | `project_delete` | `DELETE /project/delete` | write | — | http_status |
| `projects` | `project_get` | `GET /project/details` | read | — | http_status |
| `projects` | `project_job_link` | `POST /project/linkjobs` | write | — | http_status |
| `projects` | `project_list` | `GET /project/list` | read | page_number | http_status |
| `projects` | `project_upsert` | `POST /project/send` | write | — | http_status |
| `recurrences` | `recurrence_close` | `PUT /recurrence/close` | write | — | http_status |
| `recurrences` | `recurrence_delete` | `DELETE /recurrence/delete` | write | — | http_status |
| `recurrences` | `recurrence_get` | `GET /recurrence/details` | read | — | http_status |
| `recurrences` | `recurrence_list` | `GET /recurrence/list` | read | page_number | http_status |
| `recurrences` | `recurrence_upsert` | `POST /recurrence/send` | write | — | http_status |
| `reports` | `job_report_get` | `GET /jobReport/details` | read | — | http_status |
| `reports` | `report_block_get` | `GET /block/details` | read | — | http_status |
| `reports` | `report_block_list` | `GET /block/list` | read | page_number | http_status |
| `reports` | `report_template_get` | `GET /jobReportTemplate/details` | read | — | http_status |
| `reports` | `report_template_list` | `GET /jobReportTemplate/list` | read | page_number | http_status |
| `settings` | `custom_field_list` | `GET /customfield/list` | read | page_number | http_status |
| `settings` | `tax_list` | `GET /tax/list` | read | page_number | http_status |
| `sites` | `site_activate` | `POST /site/activate` | write | — | http_status |
| `sites` | `site_deactivate` | `POST /site/desactivate` | write | — | http_status |
| `sites` | `site_delete` | `DELETE /site/delete` | write | — | http_status |
| `sites` | `site_get` | `GET /site/details` | read | — | http_status |
| `sites` | `site_list` | `GET /site/list` | read | page_number | http_status |
| `sites` | `site_restore` | `POST /site/undelete` | write | — | http_status |
| `sites` | `site_transfer` | `POST /site/transfer` | write | — | http_status |
| `sites` | `site_upsert` | `POST /site/send` | write | — | http_status |
| `timeline` | `task_create` | `POST /tasks/send` | write | — | http_status |
| `timeline` | `task_list` | `GET /tasks/list` | read | — | http_status |
| `timeline` | `timeline_create` | `POST /timeline/send` | write | — | http_status |
| `timeline` | `timeline_list` | `GET /timeline/list` | read | — | http_status |
| `users` | `message_send` | `POST /message/send` | write | — | http_status |
| `users` | `team_list` | `GET /team/list` | read | page_number | http_status |
| `users` | `user_delete` | `DELETE /user/delete` | write | — | http_status |
| `users` | `user_get` | `GET /user/details` | read | — | http_status |
| `users` | `user_list` | `GET /user/list` | read | page_number | http_status |
| `users` | `user_update` | `POST /user/send` | write | — | http_status |

Écrites à la main et gardées : `job_changes`.

## Opérations exclues

Aucune.

## Écarts depuis la génération précédente

Version `0.1.1` (spécification `2026-12-30`) : ajouts ou modifications compatibles.
* Modifiées : `activity_delete`, `activity_get`, `activity_list`, `activity_type_list`, `activity_upsert`, `attachment_create`, `attachment_delete`, `attachment_get`, `attachment_list`, `contract_get`, `contract_list`, `contract_upsert`, `credit_note_get`, `credit_note_list`, `custom_field_list`, `customer_activate`, `customer_deactivate`, `customer_delete`, `customer_get`, `customer_list`, `customer_restore`, `customer_upsert`, `depot_get`, `depot_list`, `depot_quantity_set`, `equipment_activate`, `equipment_deactivate`, `equipment_delete`, `equipment_get`, `equipment_list`, `equipment_restore`, `equipment_transfer`, `equipment_upsert`, `invoice_cancel`, `invoice_duplicate`, `invoice_get`, `invoice_list`, `invoice_upsert`, `job_cancel`, `job_complete`, `job_confirm`, `job_custom_field_set`, `job_delete`, `job_get`, `job_list`, `job_part_add`, `job_pause`, `job_photo_list`, `job_report_get`, `job_schedule`, `job_start`, `job_type_get`, `job_type_list`, `job_type_upsert`, `job_unschedule`, `job_upsert`, `job_validate`, `message_send`, `part_delete`, `part_get`, `part_list`, `part_move`, `part_price_set`, `part_request_fulfill`, `part_request_get`, `part_request_list`, `part_request_upsert`, `part_upsert`, `project_delete`, `project_get`, `project_job_link`, `project_list`, `project_upsert`, `quotation_cancel`, `quotation_duplicate`, `quotation_get`, `quotation_list`, `quotation_upsert`, `recurrence_close`, `recurrence_delete`, `recurrence_get`, `recurrence_list`, `recurrence_upsert`, `report_block_get`, `report_block_list`, `report_template_get`, `report_template_list`, `scheduling_window_list`, `site_activate`, `site_deactivate`, `site_delete`, `site_get`, `site_list`, `site_restore`, `site_transfer`, `site_upsert`, `task_create`, `task_list`, `tax_list`, `team_list`, `timeline_create`, `timeline_list`, `user_delete`, `user_get`, `user_list`, `user_update`
* En-tête modifié (`connector.json`).

## Points à relire

- [x] `auth` : moyens basic : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai team_list ; « qui suis-je » absent
- [x] `cases` : aucun moyen rejouable par les cas enregistrés (bearer, clé, OAuth, session) : cas à écrire à la main
- [x] `i18n` : clés lyxal_i18n connect.synchroteam.name, connect.synchroteam.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : POST /user/send : propriétés du corps non reprises (réglages [inputs.body_omitted]) : password ; attachment_create.file_data : contenu de fichier en Base64, 4000000 caractères au plus (réglages [inputs] base64_content)
- [x] `license` : licence de la spécification : description écrite pour Lyxal d'après la documentation publique (faits seulement), sous la licence du crate
- [x] `output` : job_photo_list : réponse entière (job à côté de photos) ; job_type_get : réponse entière (defaultJobReport, duration, id, isDefault, name, priority à côté de skills) ; report_block_get : réponse entière (id, isPublished, isShared, name à côté de items) ; report_template_get : réponse entière (id, isDefault, isPublished, name à côté de blocks)
- [x] `polling` : déclencheurs polling proposés (opération de liste à réponse propre { items, cursor }, CONNECTORS.md §15) : credit_note_list (createdSince); invoice_list (createdSince); job_list (createdSince); part_request_list (createdSince); quotation_list (createdSince)
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 10} (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs secrets retirés des réponses (output.redact) : publicLink (12)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : activity_delete, attachment_delete, customer_delete, equipment_delete, equipment_transfer, invoice_cancel, job_cancel, job_delete, message_send, part_delete, project_delete, quotation_cancel, recurrence_delete, site_delete, site_transfer, user_delete
