# Couverture du connecteur `cloudbeds`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Cloudbeds API v2, version `v2` (OpenAPI 3.0.0)
* Empreinte de la spécification : `sha256:3eb6e12db6807de11252ebc3a09d3828c8d43442c8d7628ff82683f336e9f987`
* Source : https://developers.cloudbeds.com/reference (blocs OpenAPI de la référence, lus le 2026-12-30)
* Licence de la spécification : aucune : non recopiée dans le dépôt (empreinte dans coverage.md)
* Version du connecteur : `0.1.0`
* Opérations : 275 générées, 38 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `accounting` | `accounting_setting_get` | `GET /accounting/v1.0/settings` | read | — | success_code |
| `accounting` | `accounting_setting_update` | `PATCH /accounting/v1.0/settings` | write | — | success_code |
| `accounting` | `channel_commission_create` | `POST /accounting/v1.0/folios/transactions/channel-commission` | write | — | success_code |
| `accounting` | `channel_commission_void` | `DELETE /accounting/v1.0/folios/transactions/channel-commission/{transactionId}` | write | — | success_code |
| `accounting` | `deposit_balance_get` | `GET /accounting/v1.0/deposits/balance` | read | — | success_code |
| `accounting` | `deposit_transaction_list` | `GET /accounting/v1.0/deposits/transactions` | read | page_token | success_code |
| `accounting` | `deposit_transfer` | `POST /accounting/v1.0/deposits/transfer` | write | — | success_code |
| `accounting` | `folio_configuration_delete` | `DELETE /accounting/v1.0/folios/configurations/{id}` | write | — | success_code |
| `accounting` | `folio_configuration_get` | `GET /accounting/v1.0/folios/configurations/{id}` | read | — | success_code |
| `accounting` | `folio_configuration_list` | `GET /accounting/v1.0/folios/configurations` | read | — | success_code |
| `accounting` | `folio_configuration_save` | `PUT /accounting/v1.0/folios/configurations` | write | — | success_code |
| `accounting` | `folio_configuration_update` | `PATCH /accounting/v1.0/folios/configurations/{id}` | write | — | success_code |
| `accounting` | `folio_create` | `POST /accounting/v1.0/folios` | write | — | success_code |
| `accounting` | `folio_delete` | `DELETE /accounting/v1.0/folios/{id}` | write | — | success_code |
| `accounting` | `folio_list` | `GET /accounting/v1.0/folios` | read | — | success_code |
| `accounting` | `folio_rule_create` | `POST /accounting/v1.0/folios/rules` | write | — | success_code |
| `accounting` | `folio_rule_list` | `GET /accounting/v1.0/folios/rules` | read | — | success_code |
| `accounting` | `folio_rule_save` | `PUT /accounting/v1.0/folios/rules` | write | — | success_code |
| `accounting` | `folio_source_assign` | `PUT /accounting/v1.0/folios/configurations/sources` | write | — | success_code |
| `accounting` | `folio_source_get` | `GET /accounting/v1.0/folios/configurations/sources` | read | — | success_code |
| `accounting` | `folio_summary_get` | `GET /accounting/v1.0/folios/summary` | read | — | success_code |
| `accounting` | `folio_transaction_filter_get` | `GET /accounting/v1.0/folios/transactions/filters` | read | — | success_code |
| `accounting` | `folio_transaction_move` | `POST /accounting/v1.0/folios/transactions/move` | write | — | success_code |
| `accounting` | `folio_transaction_route` | `POST /accounting/v1.0/folios/transactions/route` | write | — | success_code |
| `accounting` | `folio_transaction_search` | `POST /accounting/v1.0/folios/transactions` | read | — | success_code |
| `accounting` | `folio_transaction_unroute` | `POST /accounting/v1.0/folios/transactions/unroute` | write | — | success_code |
| `accounting` | `folio_update` | `PUT /accounting/v1.0/folios/{id}` | write | — | success_code |
| `accounting` | `general_ledger_code_list` | `GET /accounting/v1.0/custom-general-ledger-codes` | read | — | success_code |
| `accounting` | `general_ledger_code_update` | `PUT /accounting/v1.0/custom-general-ledger-codes` | write | — | success_code |
| `accounting` | `general_ledger_mode_get` | `GET /accounting/v1.0/custom-general-ledger-codes/mode` | read | — | success_code |
| `accounting` | `general_ledger_mode_update` | `PUT /accounting/v1.0/custom-general-ledger-codes/mode` | write | — | success_code |
| `accounting` | `group_balance_transfer_create` | `POST /accounting/v1.0/accounts-receivable-ledgers/{accountsReceivableLedgerId}/group-profile/{groupProfileId}/balance-transfer` | write | — | success_code |
| `accounting` | `group_balance_transfer_get` | `GET /accounting/v1.0/accounts-receivable-ledgers/group-profile/{groupProfileId}/balance-transfer` | read | — | success_code |
| `accounting` | `internal_transaction_code_list` | `GET /accounting/v1.0/internal-transaction-codes` | read | — | success_code |
| `accounting` | `pending_transaction_search` | `POST /accounting/v1.0/pending-transactions` | read | — | success_code |
| `accounting` | `receivable_ledger_create` | `POST /accounting/v1.0/accounts-receivable-ledgers` | write | — | success_code |
| `accounting` | `receivable_ledger_get` | `GET /accounting/v1.0/accounts-receivable-ledgers/{accountsReceivableLedgerId}` | read | — | success_code |
| `accounting` | `receivable_ledger_list` | `GET /accounting/v1.0/accounts-receivable-ledgers` | read | page_token | success_code |
| `accounting` | `receivable_ledger_total_get` | `GET /accounting/v1.0/accounts-receivable-ledgers/totals` | read | — | success_code |
| `accounting` | `receivable_ledger_transaction_list` | `GET /accounting/v1.0/accounts-receivable-ledgers/{accountsReceivableLedgerId}/transactions` | read | page_token | success_code |
| `accounting` | `receivable_ledger_update` | `PATCH /accounting/v1.0/accounts-receivable-ledgers` | write | — | success_code |
| `accounting` | `reservation_balance_get` | `GET /accounting/v1.0/source-balances/snapshots/{reservationId}` | read | — | success_code |
| `accounting` | `reservation_balance_transfer_create` | `POST /accounting/v1.0/accounts-receivable-ledgers/{accountsReceivableLedgerId}/reservation/{reservationId}/balance-transfer` | write | — | success_code |
| `accounting` | `reservation_balance_transfer_get` | `GET /accounting/v1.0/accounts-receivable-ledgers/reservation/{reservationId}/balance-transfer` | read | — | success_code |
| `accounting` | `reservation_balance_transfer_reverse` | `DELETE /accounting/v1.0/accounts-receivable-ledgers/{accountsReceivableLedgerId}/reservation/{reservationId}/balance-transfer` | write | — | success_code |
| `accounting` | `source_balance_get` | `GET /accounting/v1.0/source-balances/{sourceKind}/{sourceId}` | read | — | success_code |
| `accounting` | `transaction_code_initialize` | `POST /accounting/v1.0/custom-transaction-codes/initialize` | write | — | success_code |
| `accounting` | `transaction_code_list` | `GET /accounting/v1.0/custom-transaction-codes` | read | — | success_code |
| `accounting` | `transaction_code_update` | `PUT /accounting/v1.0/custom-transaction-codes` | write | — | success_code |
| `accounting` | `transaction_search` | `POST /accounting/v1.0/transactions` | read | — | success_code |
| `accounting` | `trial_balance_calculate` | `POST /accounting/v1.0/trial-balance/configuration/calculate` | read | — | success_code |
| `accounting` | `trial_balance_configuration_create` | `POST /accounting/v1.0/trial-balance/configuration` | write | — | success_code |
| `accounting` | `trial_balance_configuration_get` | `GET /accounting/v1.0/trial-balance/configuration` | read | — | success_code |
| `accounting` | `trial_balance_get` | `GET /accounting/v1.0/trial-balance/report` | read | — | success_code |
| `accounting` | `trial_balance_status_get` | `GET /accounting/v1.0/trial-balance/configuration/status` | read | — | success_code |
| `fiscal_documents` | `credit_note_create` | `POST /fiscal-document/v1/fiscal-documents/credit-note` | write | — | success_code |
| `fiscal_documents` | `credit_note_preview` | `POST /fiscal-document/v1/fiscal-documents/credit-note/preview` | read | — | success_code |
| `fiscal_documents` | `fiscal_allocation_list` | `GET /fiscal-document/v1/fiscal-documents/allocations` | read | — | success_code |
| `fiscal_documents` | `fiscal_allocation_summary_get` | `GET /fiscal-document/v1/fiscal-documents/allocations/summary` | read | — | success_code |
| `fiscal_documents` | `fiscal_allocation_transaction_list` | `GET /fiscal-document/v1/fiscal-documents/allocations/transactions` | read | page_token | success_code |
| `fiscal_documents` | `fiscal_discrepancy_summary_get` | `GET /fiscal-document/v1/fiscal-documents/discrepancies/summary` | read | — | success_code |
| `fiscal_documents` | `fiscal_document_download` | `GET /fiscal-document/v1/fiscal-documents/{id}/download` | read | — | success_code |
| `fiscal_documents` | `fiscal_document_email` | `POST /fiscal-document/v1/fiscal-documents/{id}/email` | write | — | success_code |
| `fiscal_documents` | `fiscal_document_flag` | `PATCH /fiscal-document/v1/fiscal-documents/{id}/require-attention` | write | — | success_code |
| `fiscal_documents` | `fiscal_document_list` | `GET /fiscal-document/v1/fiscal-documents` | read | page_token | success_code |
| `fiscal_documents` | `fiscal_document_transaction_list` | `GET /fiscal-document/v1/fiscal-documents/{id}/transactions` | read | page_token | success_code |
| `fiscal_documents` | `fiscal_document_transaction_total_get` | `GET /fiscal-document/v1/fiscal-documents/{id}/transactions/summary` | read | — | success_code |
| `fiscal_documents` | `fiscal_document_update` | `PUT /fiscal-document/v1/fiscal-documents/{id}` | write | — | success_code |
| `fiscal_documents` | `fiscal_email_subject_get` | `GET /fiscal-document/v1/fiscal-documents/email-subject` | read | — | success_code |
| `fiscal_documents` | `fiscal_recipient_list` | `GET /fiscal-document/v1/fiscal-documents/{id}/recipients` | read | — | success_code |
| `fiscal_documents` | `fiscal_rule_list` | `GET /fiscal-document/v1/fiscal-documents/rules` | read | — | success_code |
| `fiscal_documents` | `fiscal_transaction_list` | `GET /fiscal-document/v1/fiscal-documents/transactions` | read | page_token | success_code |
| `fiscal_documents` | `fiscal_transaction_total_get` | `POST /fiscal-document/v1/fiscal-documents/transactions/summary` | read | — | success_code |
| `fiscal_documents` | `invoice_create` | `POST /fiscal-document/v1/fiscal-documents/invoice` | write | — | success_code |
| `fiscal_documents` | `invoice_preview` | `POST /fiscal-document/v1/fiscal-documents/invoice/preview` | read | — | success_code |
| `fiscal_documents` | `invoice_receipt_allocation_list` | `GET /fiscal-document/v1/invoices/{id}/receipts/allocations` | read | — | success_code |
| `fiscal_documents` | `pro_forma_create` | `POST /fiscal-document/v1/fiscal-documents/pro-forma-invoice` | write | — | success_code |
| `fiscal_documents` | `pro_forma_preview` | `POST /fiscal-document/v1/fiscal-documents/pro-forma-invoice/preview` | read | — | success_code |
| `fiscal_documents` | `pro_forma_status_update` | `PUT /fiscal-document/v1/fiscal-documents/pro-forma-invoice/{id}/status` | write | — | success_code |
| `fiscal_documents` | `receipt_allocation_check` | `POST /fiscal-document/v1/fiscal-documents/receipt/validate-allocations` | read | — | success_code |
| `fiscal_documents` | `receipt_apply` | `POST /fiscal-document/v1/fiscal-documents/receipts/{receiptId}/apply` | write | — | success_code |
| `fiscal_documents` | `receipt_create` | `POST /fiscal-document/v1/fiscal-documents/receipt` | write | — | success_code |
| `fiscal_documents` | `receipt_payment_allocate` | `POST /fiscal-document/v1/fiscal-documents/receipt/allocate-payment` | write | — | success_code |
| `fiscal_documents` | `receipt_void` | `POST /fiscal-document/v1/fiscal-documents/receipts/{receiptId}/void` | write | — | success_code |
| `fiscal_documents` | `rectified_invoice_create` | `POST /fiscal-document/v1/fiscal-documents/rectify-invoice` | write | — | success_code |
| `fiscal_documents` | `rectified_invoice_preview` | `POST /fiscal-document/v1/fiscal-documents/rectify-invoice/preview` | read | — | success_code |
| `fiscal_documents` | `settlement_invoice_create` | `POST /fiscal-document/v1/fiscal-documents/{advance_invoice_id}/settlement` | write | — | success_code |
| `fiscal_documents` | `simple_receipt_create` | `POST /fiscal-document/v1/fiscal-documents/simple-receipt` | write | — | success_code |
| `groups` | `allotment_block_create` | `POST /api/v1.3/createAllotmentBlock` | write | — | success_code |
| `groups` | `allotment_block_delete` | `POST /api/v1.3/deleteAllotmentBlock` | write | — | success_code |
| `groups` | `allotment_block_list` | `GET /api/v1.3/getAllotmentBlocks` | read | page_number | success_code |
| `groups` | `allotment_block_note_create` | `POST /api/v1.3/createAllotmentBlockNotes` | write | — | success_code |
| `groups` | `allotment_block_note_list` | `GET /api/v1.3/listAllotmentBlockNotes` | read | page_number | success_code |
| `groups` | `allotment_block_note_update` | `POST /api/v1.3/updateAllotmentBlockNotes` | write | — | success_code |
| `groups` | `allotment_block_update` | `POST /api/v1.3/updateAllotmentBlock` | write | — | success_code |
| `groups` | `contact_person_create` | `POST /group-profile/v1/contact-persons` | write | — | success_code |
| `groups` | `contact_person_delete` | `DELETE /group-profile/v1/contact-persons/{contactPersonId}` | write | — | success_code |
| `groups` | `contact_person_get` | `GET /group-profile/v1/contact-persons/{contactPersonId}` | read | — | success_code |
| `groups` | `contact_person_list` | `GET /group-profile/v1/contact-persons` | read | page_token | success_code |
| `groups` | `contact_person_update` | `PUT /group-profile/v1/contact-persons/{contactPersonId}` | write | — | success_code |
| `groups` | `event_create` | `POST /events/v2/events` | write | — | success_code |
| `groups` | `event_delete` | `DELETE /events/v2/events/{eventId}` | write | — | success_code |
| `groups` | `event_get` | `GET /events/v2/events/{eventId}` | read | — | success_code |
| `groups` | `event_list` | `GET /events/v2/events` | read | offset_limit | success_code |
| `groups` | `event_note_create` | `POST /events/v2/events/{eventId}/notes` | write | — | success_code |
| `groups` | `event_note_list` | `GET /events/v2/events/{eventId}/notes` | read | offset_limit | success_code |
| `groups` | `event_note_update` | `PATCH /events/v2/events/{eventId}/notes/{noteId}` | write | — | success_code |
| `groups` | `event_update` | `PATCH /events/v2/events/{eventId}` | write | — | success_code |
| `groups` | `group_create` | `POST /api/v1.3/putGroup` | write | — | success_code |
| `groups` | `group_list` | `GET /api/v1.3/getGroups` | read | page_number | success_code |
| `groups` | `group_note_create` | `POST /api/v1.3/postGroupNote` | write | — | success_code |
| `groups` | `group_note_list` | `GET /api/v1.3/getGroupNotes` | read | — | success_code |
| `groups` | `group_profile_create` | `POST /group-profile/v1/profiles` | write | — | success_code |
| `groups` | `group_profile_delete` | `DELETE /group-profile/v1/profiles/{profileId}` | write | — | success_code |
| `groups` | `group_profile_document_delete` | `DELETE /group-profile/v1/profiles/{profileId}/documents/{documentId}` | write | — | success_code |
| `groups` | `group_profile_document_get` | `GET /group-profile/v1/profiles/{profileId}/documents/{documentId}` | read | — | success_code |
| `groups` | `group_profile_document_list` | `GET /group-profile/v1/profiles/{profileId}/documents` | read | page_token | success_code |
| `groups` | `group_profile_get` | `GET /group-profile/v1/profiles/{profileId}` | read | — | success_code |
| `groups` | `group_profile_list` | `GET /group-profile/v1/profiles` | read | page_token | success_code |
| `groups` | `group_profile_note_archive` | `POST /group-profile/v1/profiles/{profileId}/notes/{noteId}/archive` | write | — | success_code |
| `groups` | `group_profile_note_create` | `POST /group-profile/v1/profiles/{profileId}/notes` | write | — | success_code |
| `groups` | `group_profile_note_delete` | `DELETE /group-profile/v1/profiles/{profileId}/notes/{noteId}` | write | — | success_code |
| `groups` | `group_profile_note_get` | `GET /group-profile/v1/profiles/{profileId}/notes/{noteId}` | read | — | success_code |
| `groups` | `group_profile_note_list` | `GET /group-profile/v1/profiles/{profileId}/notes` | read | page_token | success_code |
| `groups` | `group_profile_note_restore` | `POST /group-profile/v1/profiles/{profileId}/notes/{noteId}/restore` | write | — | success_code |
| `groups` | `group_profile_note_update` | `PUT /group-profile/v1/profiles/{profileId}/notes/{noteId}` | write | — | success_code |
| `groups` | `group_profile_person_create` | `POST /group-profile/v1/profiles/{profileId}/persons` | write | — | success_code |
| `groups` | `group_profile_person_list` | `GET /group-profile/v1/profiles/{profileId}/persons` | read | page_token | success_code |
| `groups` | `group_profile_person_remove` | `DELETE /group-profile/v1/profiles/{profileId}/persons/{personId}` | write | — | success_code |
| `groups` | `group_profile_tag_create` | `POST /group-profile/v1/profiles/{profileId}/tags` | write | — | success_code |
| `groups` | `group_profile_tag_list` | `GET /group-profile/v1/profiles/{profileId}/tags` | read | — | success_code |
| `groups` | `group_profile_tag_remove` | `DELETE /group-profile/v1/profiles/{profileId}/tags/{tagId}` | write | — | success_code |
| `groups` | `group_profile_update` | `PUT /group-profile/v1/profiles/{profileId}` | write | — | success_code |
| `groups` | `group_update` | `POST /api/v1.3/patchGroup` | write | — | success_code |
| `groups` | `person_profile_list` | `GET /group-profile/v1/profiles/persons/{personId}` | read | page_token | success_code |
| `guests` | `guest_create` | `POST /api/v1.3/postGuest` | write | — | success_code |
| `guests` | `guest_get` | `GET /api/v1.3/getGuest` | read | — | success_code |
| `guests` | `guest_list` | `GET /api/v1.3/getGuestList` | read | page_token | success_code |
| `guests` | `guest_note_create` | `POST /api/v1.3/postGuestNote` | write | — | success_code |
| `guests` | `guest_note_delete` | `DELETE /api/v1.3/deleteGuestNote` | write | — | success_code |
| `guests` | `guest_note_list` | `GET /api/v1.3/getGuestNotes` | read | — | success_code |
| `guests` | `guest_note_update` | `PUT /api/v1.3/putGuestNote` | write | — | success_code |
| `guests` | `guest_room_assign` | `POST /api/v1.3/postGuestsToRoom` | write | — | success_code |
| `guests` | `guest_status_list` | `GET /api/v1.3/getGuestsByStatus` | read | page_number | success_code |
| `guests` | `guest_update` | `PUT /api/v1.3/putGuest` | write | — | success_code |
| `guests` | `modified_guest_list` | `GET /api/v1.3/getGuestsModified` | read | page_number | success_code |
| `guests` | `room_guest_list` | `GET /api/v1.3/getGuestsByFilter` | read | — | success_code |
| `items` | `addon_list` | `GET /addons/v1/addons` | read | offset_limit | success_code |
| `items` | `custom_item_append` | `POST /api/v1.3/appendCustomItem` | write | — | success_code |
| `items` | `custom_item_catalog_list` | `GET /item/v1/custom-items` | read | offset_limit | success_code |
| `items` | `custom_item_create` | `POST /api/v1.3/postCustomItem` | write | — | success_code |
| `items` | `custom_item_get` | `GET /api/v1.3/getCustomItem` | read | — | success_code |
| `items` | `custom_item_list` | `GET /api/v1.3/getCustomItems` | read | page_token | success_code |
| `items` | `item_batch_charge` | `POST /item/v1/items` | write | — | success_code |
| `items` | `item_category_create` | `POST /api/v1.3/postItemCategory` | write | — | success_code |
| `items` | `item_category_list` | `GET /api/v1.3/getItemCategories` | read | — | success_code |
| `items` | `item_charge` | `POST /api/v1.3/postItem` | write | — | success_code |
| `items` | `item_charge_void` | `POST /api/v1.3/postVoidItem` | write | — | success_code |
| `items` | `item_create` | `POST /api/v1.3/postItemsToInventory` | write | — | success_code |
| `items` | `item_get` | `GET /api/v1.3/getItem` | read | — | success_code |
| `items` | `item_list` | `GET /api/v1.3/getItems` | read | — | success_code |
| `items` | `item_update` | `PUT /api/v1.3/putItemToInventory` | write | — | success_code |
| `items` | `reservation_addon_delete` | `DELETE /addons/v1/reservations/{reservationId}/addons/{soldAddonId}` | write | — | success_code |
| `marketing` | `marketing_performance_list` | `GET /digital-marketing/v1/daily-performance` | read | offset_limit | success_code |
| `marketing` | `segment_create` | `POST /market-segmentation/v1/segments` | write | — | success_code |
| `marketing` | `segment_default` | `POST /market-segmentation/v1/segments/{id}/default` | write | — | success_code |
| `marketing` | `segment_delete` | `DELETE /market-segmentation/v1/segments/{id}` | write | — | success_code |
| `marketing` | `segment_disable` | `POST /market-segmentation/v1/segments/{id}/disable` | write | — | success_code |
| `marketing` | `segment_enable` | `POST /market-segmentation/v1/segments/{id}/enable` | write | — | success_code |
| `marketing` | `segment_get` | `GET /market-segmentation/v1/segments/{id}` | read | — | success_code |
| `marketing` | `segment_group_create` | `POST /market-segmentation/v1/groups` | write | — | success_code |
| `marketing` | `segment_group_delete` | `DELETE /market-segmentation/v1/groups/{id}` | write | — | success_code |
| `marketing` | `segment_group_disable` | `POST /market-segmentation/v1/groups/{id}/disable` | write | — | success_code |
| `marketing` | `segment_group_enable` | `POST /market-segmentation/v1/groups/{id}/enable` | write | — | success_code |
| `marketing` | `segment_group_get` | `GET /market-segmentation/v1/groups/{id}` | read | — | success_code |
| `marketing` | `segment_group_list` | `GET /market-segmentation/v1/groups` | read | offset_limit | success_code |
| `marketing` | `segment_group_update` | `PATCH /market-segmentation/v1/groups/{id}` | write | — | success_code |
| `marketing` | `segment_list` | `GET /market-segmentation/v1/segments/{enabled}` | read | offset_limit | success_code |
| `marketing` | `segment_reservation_list` | `GET /market-segmentation/v1/segments/{id}/reservations/{active}` | read | offset_limit | success_code |
| `marketing` | `segment_update` | `PATCH /market-segmentation/v1/segments/{id}` | write | — | success_code |
| `payments` | `adjustment_create` | `POST /api/v1.3/postAdjustment` | write | — | success_code |
| `payments` | `adjustment_void` | `POST /api/v1.3/deleteAdjustment` | write | — | success_code |
| `payments` | `charge_create` | `POST /api/v1.3/postCharge` | write | — | success_code |
| `payments` | `check_create` | `POST /folio/v1/checks` | write | — | success_code |
| `payments` | `check_gratuity_create` | `POST /folio/v1/checks/{checkId}/gratuities` | write | — | success_code |
| `payments` | `check_void` | `DELETE /folio/v1/checks/{checkId}` | write | — | success_code |
| `payments` | `gratuity_create` | `POST /folio/v1/gratuities` | write | — | success_code |
| `payments` | `gratuity_void` | `DELETE /folio/v1/gratuities/{gratuityId}` | write | — | success_code |
| `payments` | `house_account_create` | `POST /api/v1.3/postNewHouseAccount` | write | — | success_code |
| `payments` | `house_account_list` | `GET /api/v1.3/getHouseAccountList` | read | — | success_code |
| `payments` | `house_account_status_update` | `PUT /api/v1.3/putHouseAccountStatus` | write | — | success_code |
| `payments` | `payment_capability_list` | `GET /api/v1.3/getPaymentsCapabilities` | read | — | success_code |
| `payments` | `payment_create` | `POST /payments/v1/payments` | write | — | success_code |
| `payments` | `payment_method_create` | `POST /api/v1.3/postCustomPaymentMethod` | write | — | success_code |
| `payments` | `payment_method_list` | `GET /api/v1.3/getPaymentMethods` | read | — | success_code |
| `payments` | `payment_record` | `POST /api/v1.3/postPayment` | write | — | success_code |
| `payments` | `payment_void` | `POST /api/v1.3/postVoidPayment` | write | — | success_code |
| `property` | `connected_application_list` | `GET /integration/v1/connected-applications` | read | — | success_code |
| `property` | `currency_get` | `GET /api/v1.3/getCurrencySettings` | read | — | success_code |
| `property` | `current_user_get` | `GET /api/v1.3/userinfo` | read | — | success_code |
| `property` | `custom_field_create` | `POST /api/v1.3/postCustomField` | write | — | success_code |
| `property` | `custom_field_list` | `GET /api/v1.3/getCustomFields` | read | — | success_code |
| `property` | `dashboard_get` | `GET /api/v1.3/getDashboard` | read | — | success_code |
| `property` | `file_list` | `GET /api/v1.3/getFiles` | read | page_number | success_code |
| `property` | `government_receipt_create` | `POST /api/v1.3/postGovernmentReceipt` | write | — | success_code |
| `property` | `property_get` | `GET /api/v1.3/getHotelDetails` | read | — | success_code |
| `property` | `property_list` | `GET /api/v1.3/getHotels` | read | page_number | success_code |
| `property` | `property_system_get` | `GET /property/v1/system` | read | — | success_code |
| `property` | `tax_list` | `GET /api/v1.3/getTaxesAndFees` | read | — | success_code |
| `property` | `user_list` | `GET /api/v1.3/getUsers` | read | — | success_code |
| `rates` | `availability_adjust` | `PATCH /availability/v1/amounts-for-sale` | write | — | success_code |
| `rates` | `availability_get` | `GET /availability/v1/amounts-for-sale` | read | — | success_code |
| `rates` | `availability_update` | `PUT /availability/v1/amounts-for-sale` | write | — | success_code |
| `rates` | `package_list` | `GET /api/v1.3/getPackages` | read | — | success_code |
| `rates` | `package_name_list` | `GET /api/v1.3/getPackageNames` | read | — | success_code |
| `rates` | `policy_eligible_rate_search` | `POST /smart-policies/v1/exceptions/eligible-rates/search` | read | — | success_code |
| `rates` | `policy_exception_create` | `POST /smart-policies/v1/exceptions` | write | — | success_code |
| `rates` | `policy_exception_delete` | `DELETE /smart-policies/v1/exceptions/{exceptionId}` | write | — | success_code |
| `rates` | `policy_exception_get` | `GET /smart-policies/v1/exceptions/{exceptionId}` | read | — | success_code |
| `rates` | `policy_exception_list` | `GET /smart-policies/v1/exceptions` | read | offset_limit | success_code |
| `rates` | `policy_exception_replace` | `PUT /smart-policies/v1/exceptions/{exceptionId}` | write | — | success_code |
| `rates` | `policy_exception_update` | `PATCH /smart-policies/v1/exceptions/{exceptionId}` | write | — | success_code |
| `rates` | `rate_get` | `GET /api/v1.3/getRate` | read | — | success_code |
| `rates` | `rate_job_list` | `GET /api/v1.3/getRateJobs` | read | — | success_code |
| `rates` | `rate_list` | `GET /api/v1.3/getRatePlans` | read | — | success_code |
| `rates` | `rate_patch` | `POST /api/v1.3/patchRate` | write | — | success_code |
| `rates` | `rate_plan_create` | `POST /rates/v1/rate-plans` | write | — | success_code |
| `rates` | `rate_plan_delete` | `DELETE /rates/v1/rate-plans/{id}` | write | — | success_code |
| `rates` | `rate_plan_get` | `GET /rates/v1/rate-plans/{id}` | read | — | success_code |
| `rates` | `rate_plan_list` | `GET /rates/v1/rate-plans` | read | offset_limit | success_code |
| `rates` | `rate_plan_status_update` | `POST /rates/v1/rate-plans/bulk-status` | write | — | success_code |
| `rates` | `rate_plan_update` | `PATCH /rates/v1/rate-plans/{id}` | write | — | success_code |
| `rates` | `rate_update` | `POST /api/v1.3/putRate` | write | — | success_code |
| `rates` | `reservation_policy_get` | `GET /smart-policies/v1/reservations/{reservationId}/policy-information` | read | — | success_code |
| `reservations` | `assignable_room_list` | `GET /booking-room/v1/{bookingRoomId}/assignable-rooms` | read | — | success_code |
| `reservations` | `reservation_assignment_list` | `GET /api/v1.3/getReservationAssignments` | read | — | success_code |
| `reservations` | `reservation_create` | `POST /api/v1.3/postReservation` | write | — | success_code |
| `reservations` | `reservation_get` | `GET /api/v1.3/getReservation` | read | — | success_code |
| `reservations` | `reservation_list` | `GET /api/v1.3/getReservations` | read | page_number | success_code |
| `reservations` | `reservation_note_create` | `POST /api/v1.3/postReservationNote` | write | — | success_code |
| `reservations` | `reservation_note_delete` | `DELETE /api/v1.3/deleteReservationNote` | write | — | success_code |
| `reservations` | `reservation_note_list` | `GET /api/v1.3/getReservationNotes` | read | — | success_code |
| `reservations` | `reservation_note_update` | `PUT /api/v1.3/putReservationNote` | write | — | success_code |
| `reservations` | `reservation_rate_list` | `GET /api/v1.3/getReservationsWithRateDetails` | read | page_number | success_code |
| `reservations` | `reservation_update` | `PUT /api/v1.3/putReservation` | write | — | success_code |
| `reservations` | `source_list` | `GET /api/v1.3/getSources` | read | — | success_code |
| `rooms` | `amenity_category_list` | `GET /amenities/v1/catalogs/categories` | read | — | success_code |
| `rooms` | `amenity_list` | `GET /amenities/v1/catalogs/amenities` | read | — | success_code |
| `rooms` | `available_room_type_list` | `GET /api/v1.3/getAvailableRoomTypes` | read | page_number | success_code |
| `rooms` | `housekeeper_create` | `POST /api/v1.3/postHousekeeper` | write | — | success_code |
| `rooms` | `housekeeper_list` | `GET /api/v1.3/getHousekeepers` | read | page_number | success_code |
| `rooms` | `housekeeper_update` | `PUT /api/v1.3/putHousekeeper` | write | — | success_code |
| `rooms` | `housekeeping_assign` | `POST /api/v1.3/postHousekeepingAssignment` | write | — | success_code |
| `rooms` | `housekeeping_inspection_list` | `GET /housekeeping/v1/inspections/{propertyId}` | read | offset_limit | success_code |
| `rooms` | `housekeeping_status_list` | `GET /api/v1.3/getHousekeepingStatus` | read | page_number | success_code |
| `rooms` | `housekeeping_status_update` | `POST /api/v1.3/postHousekeepingStatus` | write | — | success_code |
| `rooms` | `property_amenity_list` | `GET /amenities/v1/properties/{propertyId}/amenities` | read | — | success_code |
| `rooms` | `property_amenity_update` | `PUT /amenities/v1/properties/{propertyId}/amenities` | write | — | success_code |
| `rooms` | `reservation_room_get` | `GET /api/v1.3/getReservationRoomDetails` | read | — | success_code |
| `rooms` | `room_amenity_list` | `GET /amenities/v1/properties/{propertyId}/room-amenities` | read | — | success_code |
| `rooms` | `room_amenity_update` | `PUT /amenities/v1/properties/{propertyId}/room-amenities` | write | — | success_code |
| `rooms` | `room_assign` | `POST /api/v1.3/postRoomAssign` | write | — | success_code |
| `rooms` | `room_block_create` | `POST /api/v1.3/postRoomBlock` | write | — | success_code |
| `rooms` | `room_block_delete` | `POST /api/v1.3/deleteRoomBlock` | write | — | success_code |
| `rooms` | `room_block_list` | `GET /api/v1.3/getRoomBlocks` | read | page_number | success_code |
| `rooms` | `room_block_update` | `PUT /api/v1.3/putRoomBlock` | write | — | success_code |
| `rooms` | `room_check_in` | `POST /api/v1.3/postRoomCheckIn` | write | — | success_code |
| `rooms` | `room_check_out` | `POST /api/v1.3/postRoomCheckOut` | write | — | success_code |
| `rooms` | `room_label_list` | `GET /rooms/v1/labels` | read | — | success_code |
| `rooms` | `room_list` | `GET /api/v1.3/getRooms` | read | page_number | success_code |
| `rooms` | `room_tax_get` | `GET /api/v1.3/getRoomsFeesAndTaxes` | read | — | success_code |
| `rooms` | `room_type_amenity_list` | `GET /amenities/v1/properties/{propertyId}/rooms/{roomTypeId}/amenities` | read | — | success_code |
| `rooms` | `room_type_amenity_update` | `PUT /amenities/v1/properties/{propertyId}/rooms/{roomTypeId}/amenities` | write | — | success_code |
| `rooms` | `room_type_list` | `GET /api/v1.3/getRoomTypes` | read | page_number | success_code |
| `rooms` | `unassigned_room_list` | `GET /api/v1.3/getRoomsUnassigned` | read | — | success_code |

Écrites à la main et gardées : `account_whoami`, `reservation_changes`.

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `DELETE /api/v1.3/deleteWebhook` | les webhooks se règlent dans Cloudbeds ; leur secret ne passe pas par une opération | réglages |
| `DELETE /doorlock/v1/keys` | codes et clés des serrures | réglages |
| `DELETE /doorlock/v1/keys/{id}` | codes et clés des serrures | réglages |
| `DELETE /doorlock/v1/settings/{propertyId}` | codes et clés des serrures | réglages |
| `GET /api/v1.3/getAppPropertySettings` | propre aux applications partenaires de la place de marché de Cloudbeds | réglages |
| `GET /api/v1.3/getAppSettings` | propre aux applications partenaires de la place de marché de Cloudbeds | réglages |
| `GET /api/v1.3/getAppState` | propre aux applications partenaires de la place de marché de Cloudbeds | réglages |
| `GET /api/v1.3/getEmailSchedule` | propre aux applications partenaires de la place de marché de Cloudbeds | réglages |
| `GET /api/v1.3/getEmailTemplates` | propre aux applications partenaires de la place de marché de Cloudbeds | réglages |
| `GET /api/v1.3/getWebhooks` | les webhooks se règlent dans Cloudbeds ; leur secret ne passe pas par une opération | réglages |
| `GET /api/v1.3/oauth/metadata` | adresse de l'API selon la région, propre à la demande de jeton | réglages |
| `GET /doorlock/v1/keys/{propertyId}` | codes et clés des serrures | réglages |
| `GET /doorlock/v1/settings/{propertyId}` | codes et clés des serrures | réglages |
| `GET /fiscal-document/v1/fiscal-documents/transactions/summary` | dépréciée par la spécification | automatique |
| `GET /group-profile/v1/profiles/{profileId}/documents/{documentId}/download` | rend une adresse de téléchargement signée | réglages |
| `GET /integration/v1/events` | propre aux applications partenaires de la place de marché de Cloudbeds | réglages |
| `PATCH /doorlock/v1/keys/{id}` | codes et clés des serrures | réglages |
| `PATCH /integration/v1/events/{id}` | propre aux applications partenaires de la place de marché de Cloudbeds | réglages |
| `POST /api/v1.3/access_token` | demande de jeton, tenue par lyxal_connect | réglages |
| `POST /api/v1.3/deleteAppPropertySettings` | propre aux applications partenaires de la place de marché de Cloudbeds | réglages |
| `POST /api/v1.3/postAppError` | propre aux applications partenaires de la place de marché de Cloudbeds | réglages |
| `POST /api/v1.3/postAppPropertySettings` | propre aux applications partenaires de la place de marché de Cloudbeds | réglages |
| `POST /api/v1.3/postAppState` | propre aux applications partenaires de la place de marché de Cloudbeds | réglages |
| `POST /api/v1.3/postCreditCard` | reçoit le jeton d'une carte bancaire | réglages |
| `POST /api/v1.3/postEmailSchedule` | propre aux applications partenaires de la place de marché de Cloudbeds | réglages |
| `POST /api/v1.3/postEmailTemplate` | propre aux applications partenaires de la place de marché de Cloudbeds | réglages |
| `POST /api/v1.3/postFile` | fichier envoyé en multipart/form-data dont la forme n'est pas décrite par la documentation | réglages |
| `POST /api/v1.3/postGuestDocument` | fichier envoyé en multipart/form-data dont la forme n'est pas décrite par la documentation | réglages |
| `POST /api/v1.3/postGuestPhoto` | fichier envoyé en multipart/form-data dont la forme n'est pas décrite par la documentation | réglages |
| `POST /api/v1.3/postReservationDocument` | fichier envoyé en multipart/form-data dont la forme n'est pas décrite par la documentation | réglages |
| `POST /api/v1.3/postWebhook` | les webhooks se règlent dans Cloudbeds ; leur secret ne passe pas par une opération | réglages |
| `POST /api/v1.3/putAppPropertySettings` | propre aux applications partenaires de la place de marché de Cloudbeds | réglages |
| `POST /doorlock/v1/keys` | codes et clés des serrures | réglages |
| `POST /doorlock/v1/keys/{id}/reveal` | codes et clés des serrures | réglages |
| `POST /group-profile/v1/profiles/{profileId}/documents` | fichier envoyé en multipart/form-data | réglages |
| `POST /integration/v1/events` | propre aux applications partenaires de la place de marché de Cloudbeds | réglages |
| `POST /integration/v1/events/{id}/retry` | propre aux applications partenaires de la place de marché de Cloudbeds | réglages |
| `PUT /doorlock/v1/settings/{propertyId}` | codes et clés des serrures | réglages |

## Écarts depuis la génération précédente

Version `0.1.1` (spécification `v2`) : ajouts ou modifications compatibles.
* Modifiées : `allotment_block_list`, `allotment_block_note_list`, `available_room_type_list`, `file_list`, `guest_status_list`, `housekeeping_status_list`, `modified_guest_list`, `property_list`, `reservation_list`, `reservation_rate_list`, `room_list`, `room_type_list`

## Points à relire

- [x] `auth` : moyens api_key_header : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai account_whoami ; « qui suis-je » account_whoami
- [x] `cases` : addon_list : exemple du paramètre limit contraire à son schéma, écarté ; addon_list : exemple du paramètre offset contraire à son schéma, écarté ; connected_application_list : exemple du paramètre scopes contraire à son schéma, écarté ; contact_person_list : entrées du cas fixées par les réglages (page_token) ; contact_person_list : exemple du paramètre ids contraire à son schéma, écarté ; custom_item_catalog_list : exemple du paramètre limit contraire à son schéma, écarté ; custom_item_catalog_list : exemple du paramètre offset contraire à son schéma, écarté ; group_profile_create : entrées du cas fixées par les réglages (attributes) ; group_profile_document_list : entrées du cas fixées par les réglages (page_token) ; group_profile_list : entrées du cas fixées par les réglages (page_token) ; group_profile_note_list : entrées du cas fixées par les réglages (page_token) ; group_profile_person_list : entrées du cas fixées par les réglages (page_token) ; group_profile_person_list : exemple du paramètre roles contraire à son schéma, écarté ; group_profile_update : entrées du cas fixées par les réglages (code) ; housekeeping_inspection_list : exemple du paramètre limit contraire à son schéma, écarté ; housekeeping_inspection_list : exemple du paramètre offset contraire à son schéma, écarté ; invoice_create : entrées du cas fixées par les réglages (transaction_ids) ; marketing_performance_list : exemple du paramètre limit contraire à son schéma, écarté ; marketing_performance_list : exemple du paramètre offset contraire à son schéma, écarté ; person_profile_list : entrées du cas fixées par les réglages (page_token) ; policy_exception_list : exemple du paramètre limit contraire à son schéma, écarté ; policy_exception_list : exemple du paramètre offset contraire à son schéma, écarté ; rate_plan_list : exemple du paramètre limit contraire à son schéma, écarté ; rate_plan_list : exemple du paramètre offset contraire à son schéma, écarté ; segment_group_list : exemple du paramètre limit contraire à son schéma, écarté ; segment_group_list : exemple du paramètre offset contraire à son schéma, écarté ; segment_list : entrées du cas fixées par les réglages (enabled) ; segment_list : exemple du paramètre limit contraire à son schéma, écarté ; segment_list : exemple du paramètre offset contraire à son schéma, écarté ; segment_reservation_list : entrées du cas fixées par les réglages (active) ; segment_reservation_list : exemple du paramètre limit contraire à son schéma, écarté ; segment_reservation_list : exemple du paramètre offset contraire à son schéma, écarté
- [x] `core` : règle manquante du Core (signalée au CTO, non ajoutée) : uuid en texte (la règle uuid du Core n'accepte qu'un UUID natif) : remplacé par regex
- [x] `effects` : POST /accounting/v1.0/folios/transactions : effet read imposé par les réglages ; POST /accounting/v1.0/pending-transactions : effet read imposé par les réglages ; POST /accounting/v1.0/transactions : effet read imposé par les réglages ; POST /accounting/v1.0/trial-balance/configuration/calculate : effet read imposé par les réglages ; POST /fiscal-document/v1/fiscal-documents/credit-note/preview : effet read imposé par les réglages ; POST /fiscal-document/v1/fiscal-documents/invoice/preview : effet read imposé par les réglages ; POST /fiscal-document/v1/fiscal-documents/pro-forma-invoice/preview : effet read imposé par les réglages ; POST /fiscal-document/v1/fiscal-documents/receipt/validate-allocations : effet read imposé par les réglages ; POST /fiscal-document/v1/fiscal-documents/rectify-invoice/preview : effet read imposé par les réglages ; POST /fiscal-document/v1/fiscal-documents/transactions/summary : effet read imposé par les réglages ; POST /smart-policies/v1/exceptions/eligible-rates/search : effet read imposé par les réglages
- [x] `excluded` : exclusions automatiques à confirmer (ou opérations à écrire à la main) : GET /fiscal-document/v1/fiscal-documents/transactions/summary
- [x] `i18n` : clés lyxal_i18n connect.cloudbeds.name, connect.cloudbeds.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : POST /api/v1.3/postCharge : propriétés du corps non reprises (réglages [inputs.body_omitted]) : cardToken ; POST /api/v1.3/postReservation : propriétés du corps non reprises (réglages [inputs.body_omitted]) : cardToken ; POST /payments/v1/payments : propriétés du corps non reprises (réglages [inputs.body_omitted]) : paymentMethod/sdkToken ; allotment_block_create.allotment_intervals[].availability[].guestPricing : objet de plus de 4 niveaux, taille sérialisée bornée ; allotment_block_create.allotment_intervals[].availability[].restrictions : objet de plus de 4 niveaux, taille sérialisée bornée ; allotment_block_list.page_size : valeur par défaut 100 (réglages [inputs.defaults]) ; allotment_block_note_list.page_size : valeur par défaut 100 (réglages [inputs.defaults]) ; allotment_block_update.allotment_intervals[].availability[].guestPricing : objet de plus de 4 niveaux, taille sérialisée bornée ; allotment_block_update.allotment_intervals[].availability[].restrictions : objet de plus de 4 niveaux, taille sérialisée bornée ; available_room_type_list.ages : liste sans explode lue comme un texte à virgules ; available_room_type_list.page_size : valeur par défaut 20 (réglages [inputs.defaults]) ; charge_create.currency : règle currency_code déduite du nom ; connected_application_list.scopes : liste sans explode lue comme un texte à virgules ; contact_person_create.phones[].phone : règle phone déduite du nom ; contact_person_list.ids : liste sans explode lue comme un texte à virgules ; contact_person_update.phones[].phone : règle phone déduite du nom ; deposit_transaction_list : membre reservationStatuses de l'objet filter non simple non repris ; deposit_transaction_list : membre transactionStates de l'objet filter non simple non repris ; deposit_transaction_list : membre userId de l'objet filter non simple non repris ; deposit_transaction_list : objet filter éclaté en paramètres de requête (réglages [inputs] form_objects) ; file_list.page_size : valeur par défaut 100 (réglages [inputs.defaults]) ; fiscal_document_list : membre ids de l'objet filters non simple non repris ; fiscal_document_list : membre kinds de l'objet filters non simple non repris ; fiscal_document_list : membre origins de l'objet filters non simple non repris ; fiscal_document_list : membre sourceIdentifiers de l'objet filters non simple non repris ; fiscal_document_list : membre sourceIds de l'objet filters non simple non repris ; fiscal_document_list : membre sourceKinds de l'objet filters non simple non repris ; fiscal_document_list : membre statuses de l'objet filters non simple non repris ; fiscal_document_list : objet filters éclaté en paramètres de requête (réglages [inputs] form_objects) ; fiscal_document_transaction_list.currency : règle currency_code déduite du nom ; fiscal_transaction_list.currency : règle currency_code déduite du nom ; fiscal_transaction_total_get.currency : règle currency_code déduite du nom ; group_profile_list.profileIds : liste sans explode lue comme un texte à virgules ; group_profile_list.profileType : liste sans explode lue comme un texte à virgules ; group_profile_list.status : liste sans explode lue comme un texte à virgules ; group_profile_person_list.roles : liste sans explode lue comme un texte à virgules ; guest_list.guest_cell_phone : règle phone déduite du nom ; guest_list.guest_phone : règle phone déduite du nom ; guest_list.page_number : non repris, contraire au curseur de la pagination ; guest_status_list.page_size : valeur par défaut 20 (réglages [inputs.defaults]) ; housekeeping_status_list.page_size : valeur par défaut 100 (réglages [inputs.defaults]) ; invoice_create.currency : règle currency_code déduite du nom ; invoice_create.manual_recipient.address.country : règle country_code_iso2 déduite du nom ; invoice_create.manual_recipient.phone : règle phone déduite du nom ; invoice_preview.currency : règle currency_code déduite du nom ; invoice_preview.manual_recipient.address.country : règle country_code_iso2 déduite du nom ; invoice_preview.manual_recipient.phone : règle phone déduite du nom ; modified_guest_list.page_size : valeur par défaut 100 (réglages [inputs.defaults]) ; pending_transaction_search.filters : oneOf : forme la plus large (taille sérialisée bornée) ; property_list.page_size : valeur par défaut 20 (réglages [inputs.defaults]) ; rate_get.ages : liste sans explode lue comme un texte à virgules ; rate_list.ages : liste sans explode lue comme un texte à virgules ; receipt_create.manual_recipient.address.country : règle country_code_iso2 déduite du nom ; receipt_create.manual_recipient.phone : règle phone déduite du nom ; receivable_ledger_list : membre status de l'objet filter non simple non repris ; receivable_ledger_list : objet filter éclaté en paramètres de requête (réglages [inputs] form_objects) ; receivable_ledger_total_get : membre status de l'objet filter non simple non repris ; receivable_ledger_total_get : objet filter éclaté en paramètres de requête (réglages [inputs] form_objects) ; receivable_ledger_transaction_list : membre transactionStates de l'objet filter non simple non repris ; receivable_ledger_transaction_list : membre transactionType de l'objet filter non simple non repris ; receivable_ledger_transaction_list : membre userId de l'objet filter non simple non repris ; receivable_ledger_transaction_list : objet filter éclaté en paramètres de requête (réglages [inputs] form_objects) ; reservation_list.page_size : valeur par défaut 100 (réglages [inputs.defaults]) ; reservation_rate_list.page_size : valeur par défaut 100 (réglages [inputs.defaults]) ; room_block_create.phone : règle phone déduite du nom ; room_block_update.phone : règle phone déduite du nom ; room_list.page_size : valeur par défaut 20 (réglages [inputs.defaults]) ; room_type_list.ages : liste sans explode lue comme un texte à virgules ; room_type_list.page_size : valeur par défaut 20 (réglages [inputs.defaults]) ; settlement_invoice_create.manual_recipient.address.country : règle country_code_iso2 déduite du nom ; settlement_invoice_create.manual_recipient.phone : règle phone déduite du nom ; simple_receipt_create.manual_recipient.address.country : règle country_code_iso2 déduite du nom ; simple_receipt_create.manual_recipient.phone : règle phone déduite du nom ; transaction_search.filters : oneOf : forme la plus large (taille sérialisée bornée)
- [x] `license` : licence de la spécification : aucune : non recopiée dans le dépôt (empreinte dans coverage.md)
- [x] `output` : 10 succès dont la description ne dit pas le contenu, rendus tels quels sauf une page HTML (output.format any) : fiscal_document_email, folio_transaction_move, folio_transaction_route, folio_transaction_unroute, general_ledger_code_update, general_ledger_mode_update, receipt_apply, transaction_code_initialize, transaction_code_update, trial_balance_configuration_create ; credit_note_preview : réponse binaire, rendue { size, content_type, content_base64 } ; custom_field_list : réponse entière (message à côté de data) ; fiscal_document_download : réponse binaire, rendue { size, content_type, content_base64 } ; guest_note_list : réponse entière (message à côté de data) ; invoice_preview : réponse binaire, rendue { size, content_type, content_base64 } ; item_category_list : réponse entière (message à côté de data) ; item_list : réponse entière (message à côté de data) ; pro_forma_preview : réponse binaire, rendue { size, content_type, content_base64 } ; rate_list : réponse entière (message à côté de data) ; rectified_invoice_preview : réponse binaire, rendue { size, content_type, content_base64 } ; reservation_assignment_list : réponse entière (message à côté de data) ; reservation_note_list : réponse entière (message à côté de data) ; reservation_policy_get : réponse entière (policyText, policyTextSource, stayChange à côté de scheduledPayments) ; room_guest_list : réponse entière (message à côté de data) ; source_list : réponse entière (message à côté de data) ; tax_list : réponse entière (message à côté de data) ; unassigned_room_list : réponse entière (message à côté de data)
- [x] `pagination` : amenity_category_list : liste sans pagination reconnue (none) ; amenity_list : liste sans pagination reconnue (none) ; availability_get : liste sans pagination reconnue (none) ; connected_application_list : liste sans pagination reconnue (none) ; group_balance_transfer_get : liste sans pagination reconnue (none) ; group_profile_tag_list : liste sans pagination reconnue (none) ; house_account_list : liste sans pagination reconnue (none) ; internal_transaction_code_list : liste sans pagination reconnue (none) ; invoice_receipt_allocation_list : liste sans pagination reconnue (none) ; payment_capability_list : liste sans pagination reconnue (none) ; pending_transaction_search : liste sans pagination reconnue (none) ; policy_eligible_rate_search : liste sans pagination reconnue (none) ; property_system_get : liste sans pagination reconnue (none) ; rate_job_list : liste sans pagination reconnue (none) ; room_amenity_list : liste sans pagination reconnue (none) ; room_label_list : liste sans pagination reconnue (none) ; transaction_search : liste sans pagination reconnue (none)
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 10} (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs au nom secret acceptés avec leur raison ([secrets.exceptions]) : cardCode
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : accounting_setting_update, adjustment_create, adjustment_void, allotment_block_create, allotment_block_delete, allotment_block_update, availability_adjust, availability_update, channel_commission_create, channel_commission_void, charge_create, check_create, check_gratuity_create, check_void, contact_person_delete, credit_note_create, custom_item_append, custom_item_create, deposit_transfer, event_delete, fiscal_document_email, fiscal_document_update, folio_configuration_delete, folio_delete, folio_transaction_move, folio_transaction_route, folio_transaction_unroute, general_ledger_code_update, general_ledger_mode_update, government_receipt_create, gratuity_create, gratuity_void, group_balance_transfer_create, group_profile_delete, group_profile_document_delete, group_profile_note_delete, group_profile_person_remove, group_profile_tag_remove, group_update, guest_note_delete, house_account_status_update, invoice_create, item_batch_charge, item_charge, item_charge_void, payment_create, payment_method_create, payment_record, payment_void, policy_exception_create, policy_exception_delete, policy_exception_replace, policy_exception_update, pro_forma_create, pro_forma_status_update, rate_patch, rate_plan_create, rate_plan_delete, rate_plan_status_update, rate_plan_update, rate_update, receipt_apply, receipt_create, receipt_payment_allocate, receipt_void, receivable_ledger_update, rectified_invoice_create, reservation_addon_delete, reservation_balance_transfer_create, reservation_balance_transfer_reverse, reservation_create, reservation_note_delete, reservation_update, room_block_create, room_block_delete, room_block_update, room_check_in, room_check_out, segment_delete, segment_group_delete, settlement_invoice_create, simple_receipt_create, transaction_code_update, trial_balance_configuration_create
