# Couverture du connecteur `dashdoc`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Dashdoc public API, version `4.0` (OpenAPI 3.0.0)
* Empreinte de la spécification : `sha256:bc9b264d915ef33aeeb174a92aa8f064e0c8f89098c6da66207bee3294912ec8`
* Source : https://api.dashdoc.com/files-static/api-documentation/v4.e39081313a99.json
* Licence de la spécification : aucune : non recopiée dans le dépôt (empreinte dans coverage.md, relevée en décembre 2026), lue pour les noms, chemins et schémas
* Version du connecteur : `0.1.0`
* Opérations : 169 générées, 7 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `docks` | `dock_activity_list` | `GET /dock-activities/` | read | next_url | http_status |
| `docks` | `dock_activity_mark_loaded_by_dock` | `POST /dock-activities/{uid}/mark-loaded-by-dock/` | write | — | http_status |
| `docks` | `dock_activity_mark_unloaded_by_dock` | `POST /dock-activities/{uid}/mark-unloaded-by-dock/` | write | — | http_status |
| `docks` | `flow_company_create` | `POST /flow/sites/{site-slug}/companies/` | write | — | http_status |
| `docks` | `flow_slot_arrival_cancel` | `POST /flow/sites/{site-slug}/slots/{slot-uid}/cancel-arrival/` | write | — | http_status |
| `docks` | `flow_slot_arrival_confirm` | `POST /flow/sites/{site-slug}/slots/{slot-uid}/confirm-arrival/` | write | — | http_status |
| `docks` | `flow_slot_cancel` | `POST /flow/sites/{site-slug}/slots/{slot-uid}/cancel/` | write | — | http_status |
| `docks` | `flow_slot_complete` | `POST /flow/sites/{site-slug}/slots/{slot-uid}/complete/` | write | — | http_status |
| `docks` | `flow_slot_completion_cancel` | `POST /flow/sites/{site-slug}/slots/{slot-uid}/cancel-completion/` | write | — | http_status |
| `docks` | `flow_slot_document_delete` | `DELETE /flow/sites/{site-slug}/slots/{slot-uid}/documents/{doc-uid}/` | write | — | http_status |
| `docks` | `flow_slot_document_list` | `GET /flow/sites/{site-slug}/slots/{slot-uid}/documents/` | read | — | http_status |
| `docks` | `flow_slot_document_rename` | `POST /flow/sites/{site-slug}/slots/{slot-uid}/documents/{doc-uid}/rename/` | write | — | http_status |
| `docks` | `flow_slot_draft_create` | `POST /flow/sites/{site-slug}/slots/draft/` | write | — | http_status |
| `docks` | `flow_slot_handling_cancel` | `POST /flow/sites/{site-slug}/slots/{slot-uid}/cancel-handling/` | write | — | http_status |
| `docks` | `flow_slot_handling_confirm` | `POST /flow/sites/{site-slug}/slots/{slot-uid}/confirm-handling/` | write | — | http_status |
| `docks` | `flow_slot_list` | `GET /flow/sites/{site-slug}/slots/` | read | next_url | http_status |
| `docks` | `flow_slot_planned_create` | `POST /flow/sites/{site-slug}/slots/planned/` | write | — | http_status |
| `docks` | `flow_slot_reassign` | `POST /flow/sites/{site-slug}/slots/{slot-uid}/reassign/` | write | — | http_status |
| `docks` | `flow_slot_references_update` | `POST /flow/sites/{site-slug}/slots/{slot-uid}/update-references/` | write | — | http_status |
| `fleet` | `telematics_trace_create` | `POST /telematics/traces/{vendor}/` | write | — | http_status |
| `fleet` | `trailer_create` | `POST /trailers/` | write | — | http_status |
| `fleet` | `trailer_delete` | `DELETE /trailers/{pk_or_remote_id}/` | write | — | http_status |
| `fleet` | `trailer_get` | `GET /trailers/{pk_or_remote_id}/` | read | — | http_status |
| `fleet` | `trailer_list` | `GET /trailers/` | read | next_url | http_status |
| `fleet` | `trailer_unavailability_create` | `POST /trailers/{pk}/unavailability/` | write | — | http_status |
| `fleet` | `trailer_unavailability_delete` | `DELETE /trailers/{pk}/unavailability/{pk_unavailability}/` | write | — | http_status |
| `fleet` | `trailer_unavailability_update` | `PATCH /trailers/{pk}/unavailability/{pk_unavailability}/` | write | — | http_status |
| `fleet` | `trailer_update` | `PATCH /trailers/{pk_or_remote_id}/` | write | — | http_status |
| `fleet` | `trucker_create` | `POST /manager-truckers/` | write | — | http_status |
| `fleet` | `trucker_delete` | `DELETE /manager-truckers/{pk_or_remote_id}/` | write | — | http_status |
| `fleet` | `trucker_get` | `GET /manager-truckers/{pk_or_remote_id}/` | read | — | http_status |
| `fleet` | `trucker_lease` | `POST /manager-truckers/{pk}/lease/` | write | — | http_status |
| `fleet` | `trucker_list` | `GET /manager-truckers/` | read | next_url | http_status |
| `fleet` | `trucker_unavailability_create` | `POST /manager-truckers/{pk}/unavailability/` | write | — | http_status |
| `fleet` | `trucker_unavailability_delete` | `DELETE /manager-truckers/{pk}/unavailability/{pk_unavailability}/` | write | — | http_status |
| `fleet` | `trucker_unavailability_update` | `PATCH /manager-truckers/{pk}/unavailability/{pk_unavailability}/` | write | — | http_status |
| `fleet` | `trucker_update` | `PATCH /manager-truckers/{pk_or_remote_id}/` | write | — | http_status |
| `fleet` | `vehicle_create` | `POST /vehicles/` | write | — | http_status |
| `fleet` | `vehicle_delete` | `DELETE /vehicles/{pk_or_remote_id}/` | write | — | http_status |
| `fleet` | `vehicle_get` | `GET /vehicles/{pk_or_remote_id}/` | read | — | http_status |
| `fleet` | `vehicle_list` | `GET /vehicles/` | read | next_url | http_status |
| `fleet` | `vehicle_unavailability_create` | `POST /vehicles/{pk}/unavailability/` | write | — | http_status |
| `fleet` | `vehicle_unavailability_delete` | `DELETE /vehicles/{pk}/unavailability/{pk_unavailability}/` | write | — | http_status |
| `fleet` | `vehicle_unavailability_update` | `PATCH /vehicles/{pk}/unavailability/{pk_unavailability}/` | write | — | http_status |
| `fleet` | `vehicle_update` | `PATCH /vehicles/{pk_or_remote_id}/` | write | — | http_status |
| `partners` | `address_create` | `POST /addresses/` | write | — | http_status |
| `partners` | `address_delete` | `DELETE /addresses/{pk_or_remote_id}/` | write | — | http_status |
| `partners` | `address_get` | `GET /addresses/{pk_or_remote_id}/` | read | — | http_status |
| `partners` | `address_list` | `GET /addresses/` | read | next_url | http_status |
| `partners` | `address_security_protocol_get` | `GET /addresses/{pk_or_remote_id}/security-protocol/` | read | — | http_status |
| `partners` | `address_update` | `PATCH /addresses/{pk_or_remote_id}/` | write | — | http_status |
| `partners` | `company_create` | `POST /companies/` | write | — | http_status |
| `partners` | `company_get` | `GET /companies/{pk_or_remote_id}/` | read | — | http_status |
| `partners` | `company_list` | `GET /companies/` | read | next_url | http_status |
| `partners` | `company_update` | `PATCH /companies/{pk_or_remote_id}/` | write | — | http_status |
| `partners` | `contact_create` | `POST /contacts/` | write | — | http_status |
| `partners` | `contact_delete` | `DELETE /contacts/{uid_or_remote_id}/` | write | — | http_status |
| `partners` | `contact_get` | `GET /contacts/{uid_or_remote_id}/` | read | — | http_status |
| `partners` | `contact_invite` | `POST /contacts/{uid}/invite/` | write | — | http_status |
| `partners` | `contact_list` | `GET /contacts/` | read | next_url | http_status |
| `partners` | `contact_update` | `PATCH /contacts/{uid_or_remote_id}/` | write | — | http_status |
| `partners` | `manager_company_set` | `POST /managers/set-company/` | write | — | http_status |
| `partners` | `manager_delete` | `DELETE /managers/{pk}/` | write | — | http_status |
| `partners` | `manager_get` | `GET /managers/{pk}/` | read | — | http_status |
| `partners` | `manager_invite` | `POST /managers/invite/` | write | — | http_status |
| `partners` | `manager_update` | `PATCH /managers/{pk}/` | write | — | http_status |
| `partners` | `security_protocol_create` | `POST /security-protocols/` | write | — | http_status |
| `partners` | `security_protocol_update` | `PATCH /security-protocols/{pk}/` | write | — | http_status |
| `planning` | `delivery_cmr_list` | `GET /deliveries/{uid_or_remote_id}/cmrs/` | read | — | http_status |
| `planning` | `delivery_get` | `GET /deliveries/{uid_or_remote_id}/` | read | — | http_status |
| `planning` | `delivery_list` | `GET /deliveries/` | read | next_url | http_status |
| `planning` | `delivery_round_add` | `POST /deliveries/{uid}/add-round/` | write | — | http_status |
| `planning` | `delivery_update` | `PATCH /deliveries/{uid_or_remote_id}/` | write | — | http_status |
| `planning` | `segment_assign` | `POST /segments/{uid}/assign/` | write | — | http_status |
| `planning` | `segment_break` | `POST /segments/{uid_or_remote_id}/break/` | write | — | http_status |
| `planning` | `segment_charter` | `POST /segments/charter/` | write | — | http_status |
| `planning` | `segment_update` | `PATCH /segments/{uid_or_remote_id}/` | write | — | http_status |
| `planning` | `site_eta_enable` | `POST /sites/{uid}/enable-eta/` | write | — | http_status |
| `planning` | `site_get` | `GET /sites/{uid_or_remote_id}/` | read | — | http_status |
| `planning` | `site_mark_done` | `POST /sites/{uid_or_remote_id}/mark-done/` | write | — | http_status |
| `planning` | `site_update` | `PATCH /sites/{uid_or_remote_id}/` | write | — | http_status |
| `planning` | `transport_charter` | `POST /transports/{uid}/charter/` | write | — | http_status |
| `planning` | `trip_name_set` | `POST /scheduler/trips/{uid}/set-name/` | write | — | http_status |
| `references` | `adr_un_code_list` | `GET /adr-un-codes/` | read | next_url | http_status |
| `references` | `category_list` | `GET /carbon-footprint/transport-operation-categories/` | read | next_url | http_status |
| `references` | `support_type_create` | `POST /support-types/` | write | — | http_status |
| `references` | `support_type_delete` | `DELETE /support-types/{uid_or_remote_id}/` | write | — | http_status |
| `references` | `support_type_get` | `GET /support-types/{uid_or_remote_id}/` | read | — | http_status |
| `references` | `support_type_list` | `GET /support-types/` | read | next_url | http_status |
| `references` | `supports_exchange_create` | `POST /supports-exchanges/` | write | — | http_status |
| `references` | `supports_exchange_get` | `GET /supports-exchanges/{uid_or_remote_id}/` | read | — | http_status |
| `references` | `supports_exchange_update` | `PATCH /supports-exchanges/{uid_or_remote_id}/` | write | — | http_status |
| `references` | `tag_list` | `GET /tags/` | read | next_url | http_status |
| `references` | `transport_template_list` | `GET /transport-templates/` | read | next_url | http_status |
| `sales` | `dashdoc_invoice_item_list` | `GET /dashdoc-invoice-items/` | read | next_url | http_status |
| `sales` | `invoice_create` | `POST /invoices/` | write | — | http_status |
| `sales` | `invoice_get` | `GET /invoices/{uid}/` | read | — | http_status |
| `sales` | `invoice_item_create` | `POST /invoices/items/` | write | — | http_status |
| `sales` | `invoice_item_delete` | `DELETE /invoices/items/{uid_or_remote_id}/` | write | — | http_status |
| `sales` | `invoice_item_list` | `GET /invoices/items/` | read | next_url | http_status |
| `sales` | `invoice_item_update` | `PATCH /invoices/items/{uid_or_remote_id}/` | write | — | http_status |
| `sales` | `invoice_line_add` | `POST /invoices/{uid}/lines/` | write | — | http_status |
| `sales` | `invoice_list` | `GET /invoices/` | read | next_url | http_status |
| `sales` | `invoice_mark_not_paid` | `POST /invoices/{uid}/mark-not-paid/` | write | — | http_status |
| `sales` | `invoice_mark_paid` | `POST /invoices/{uid}/mark-paid/` | write | — | http_status |
| `sales` | `invoice_update` | `PATCH /invoices/{uid}/` | write | — | http_status |
| `sales` | `quote_create` | `POST /quotes/` | write | — | http_status |
| `sales` | `quote_get` | `GET /quotes/{uid}/` | read | — | http_status |
| `sales` | `quote_line_add` | `POST /quotes/{uid}/lines/` | write | — | http_status |
| `sales` | `quote_line_delete` | `DELETE /quotes/{uid}/lines/{line_uid}/` | write | — | http_status |
| `sales` | `quote_line_update` | `PATCH /quotes/{uid}/lines/{line_uid}/` | write | — | http_status |
| `sales` | `quote_list` | `GET /quotes/` | read | next_url | http_status |
| `sales` | `quote_update` | `PATCH /quotes/{uid}/` | write | — | http_status |
| `transports` | `loading_plan_list` | `GET /transport-loading-plans/` | read | — | http_status |
| `transports` | `price_line_list` | `GET /transports/{uid}/effective-price-lines/` | read | — | http_status |
| `transports` | `revenue_split_get` | `GET /transports/{uid}/revenue-split/` | read | — | http_status |
| `transports` | `tracking_file_create` | `POST /tracking-files/` | write | — | http_status |
| `transports` | `tracking_file_delete` | `DELETE /tracking-files/{uid}/` | write | — | http_status |
| `transports` | `tracking_file_get` | `GET /tracking-files/{uid}/` | read | — | http_status |
| `transports` | `tracking_file_list` | `GET /tracking-files/` | read | next_url | http_status |
| `transports` | `tracking_file_transports_add` | `POST /tracking-files/{uid}/add-transports/` | write | — | http_status |
| `transports` | `tracking_file_transports_remove` | `POST /tracking-files/{uid}/remove-transports/` | write | — | http_status |
| `transports` | `tracking_file_update` | `PATCH /tracking-files/{uid}/` | write | — | http_status |
| `transports` | `transport_archive` | `POST /transports/archive/` | write | — | http_status |
| `transports` | `transport_assign` | `POST /transports/assign/` | write | — | http_status |
| `transports` | `transport_cancel` | `POST /transports/{uid}/cancel/` | write | — | http_status |
| `transports` | `transport_cmr_list` | `GET /transports/{uid_or_remote_id}/cmrs/` | read | — | http_status |
| `transports` | `transport_confirm` | `POST /transports/{uid}/confirm/` | write | — | http_status |
| `transports` | `transport_create` | `POST /transports/` | write | — | http_status |
| `transports` | `transport_decline` | `POST /transports/{uid}/decline/` | write | — | http_status |
| `transports` | `transport_delete` | `DELETE /transports/{uid_or_remote_id}/` | write | — | http_status |
| `transports` | `transport_get` | `GET /transports/{uid_or_remote_id}/` | read | — | http_status |
| `transports` | `transport_list` | `GET /transports/` | read | next_url | http_status |
| `transports` | `transport_loads_constraints_add` | `POST /transports/{uid_or_remote_id}/loads-constraints/` | write | — | http_status |
| `transports` | `transport_mark_done` | `POST /transports/mark-done/` | write | — | http_status |
| `transports` | `transport_mark_invoiced` | `POST /transports/{uid_or_remote_id}/mark-invoiced/` | write | — | http_status |
| `transports` | `transport_mark_paid` | `POST /transports/mark-paid/` | write | — | http_status |
| `transports` | `transport_merge_to_trip` | `POST /transports/merge-to-trip/` | write | — | http_status |
| `transports` | `transport_message_create` | `POST /transport-messages/` | write | — | http_status |
| `transports` | `transport_message_delete` | `DELETE /transport-messages/{uid}/` | write | — | http_status |
| `transports` | `transport_message_get` | `GET /transport-messages/{uid}/` | read | — | http_status |
| `transports` | `transport_message_update` | `PATCH /transport-messages/{uid}/` | write | — | http_status |
| `transports` | `transport_status_create` | `POST /transport-status/` | write | — | http_status |
| `transports` | `transport_tag_add` | `POST /transports/{uid}/tags/add/` | write | — | http_status |
| `transports` | `transport_update` | `PATCH /transports/{uid_or_remote_id}/` | write | — | http_status |
| `waste` | `track_dechet_create` | `POST /track-dechets/` | write | — | http_status |
| `waste` | `track_dechet_delete` | `DELETE /track-dechets/{uid_or_readable_id}/` | write | — | http_status |
| `waste` | `track_dechet_get` | `GET /track-dechets/{uid_or_readable_id}/` | read | — | http_status |
| `waste` | `track_dechet_list` | `GET /track-dechets/` | read | next_url | http_status |
| `waste` | `wam_company_details_delete` | `DELETE /wam/companies/{company-id}/details/` | write | — | http_status |
| `waste` | `wam_company_details_get` | `GET /wam/companies/{company-id}/details/` | read | — | http_status |
| `waste` | `wam_company_details_set` | `POST /wam/companies/{company-id}/details/` | write | — | http_status |
| `waste` | `wam_contact_create` | `POST /wam/contacts/` | write | — | http_status |
| `waste` | `wam_contact_delete` | `DELETE /wam/contacts/{uid}/` | write | — | http_status |
| `waste` | `wam_contact_get` | `GET /wam/contacts/{uid}/` | read | — | http_status |
| `waste` | `wam_contact_list` | `GET /wam/contacts/` | read | next_url | http_status |
| `waste` | `wam_contact_update` | `PATCH /wam/contacts/{uid}/` | write | — | http_status |
| `waste` | `wam_form_create` | `POST /wam/forms/` | write | — | http_status |
| `waste` | `wam_form_delete` | `DELETE /wam/forms/{uid}/` | write | — | http_status |
| `waste` | `wam_form_get` | `GET /wam/forms/{uid}/` | read | — | http_status |
| `waste` | `wam_form_list` | `GET /wam/forms/` | read | next_url | http_status |
| `waste` | `wam_form_load_create` | `POST /wam/forms/{form-uid}/loads/` | write | — | http_status |
| `waste` | `wam_form_load_delete` | `DELETE /wam/forms/{form-uid}/loads/{uid}/` | write | — | http_status |
| `waste` | `wam_form_load_get` | `GET /wam/forms/{form-uid}/loads/{uid}/` | read | — | http_status |
| `waste` | `wam_form_load_list` | `GET /wam/forms/{form-uid}/loads/` | read | next_url | http_status |
| `waste` | `wam_form_load_update` | `PATCH /wam/forms/{form-uid}/loads/{uid}/` | write | — | http_status |
| `waste` | `wam_form_sign_as_organizer` | `POST /wam/forms/{uid}/sign-as-organizer/` | write | — | http_status |
| `waste` | `wam_form_transport_create` | `POST /wam/forms/{uid}/create-transport/` | write | — | http_status |
| `waste` | `wam_form_update` | `PATCH /wam/forms/{uid}/` | write | — | http_status |

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `GET /delivery-documents/{uid}/` | redirection vers le fichier, jamais suivie | réglages |
| `GET /managers/me/` | dépréciée par la spécification | automatique |
| `PATCH /managers/me/` | dépréciée par la spécification | automatique |
| `POST /flow/sites/{site-slug}/slots/{slot-uid}/documents/` | envoi de fichier en multipart/form-data | réglages |
| `POST /manager-truckers/{pk}/generate-invite-code/` | rend le code d'invitation du chauffeur, un secret | réglages |
| `POST /telematics/vehicles/` | dépréciée par la spécification | automatique |
| `POST /transports/mark-invoiced/` | dépréciée par la spécification | automatique |

## Écarts depuis la génération précédente

Version `0.1.1` (spécification `4.0`) : ajouts ou modifications compatibles.
* En-tête modifié (`connector.json`).

## Points à relire

- [x] `auth` : moyens bearer : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai transport_list ; « qui suis-je » absent
- [x] `cases` : delivery_update : entrées du cas fixées par les réglages (destination, origin) ; segment_charter : entrées du cas fixées par les réglages (carrier) ; site_update : entrées du cas fixées par les réglages (action) ; textes d'exemple remplacés par des textes fictifs ([cases.replace]) : 11 ; tracking_file_list : exemple du paramètre status__in contraire à son schéma, écarté ; transport_charter : entrées du cas fixées par les réglages (carrier) ; transport_create : entrées du cas fixées par les réglages (deliveries, remote_id, segments) ; transport_message_create : entrées du cas fixées par les réglages (readable_by_company_ids) ; transport_message_update : entrées du cas fixées par les réglages (readable_by_company_ids) ; transport_update : entrées du cas fixées par les réglages (deliveries, remote_id, segments)
- [x] `core` : règle manquante du Core (signalée au CTO, non ajoutée) : uuid en texte (la règle uuid du Core n'accepte qu'un UUID natif) : remplacé par regex
- [x] `excluded` : exclusions automatiques à confirmer (ou opérations à écrire à la main) : GET /managers/me/, PATCH /managers/me/, POST /telematics/vehicles/, POST /transports/mark-invoiced/
- [x] `i18n` : clés lyxal_i18n connect.dashdoc.name, connect.dashdoc.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : address_create.country : règle country_code_iso2 déduite du nom ; address_delete.pk_or_remote_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; address_get.pk_or_remote_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; address_security_protocol_get.pk_or_remote_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; address_update.country : règle country_code_iso2 déduite du nom ; address_update.pk_or_remote_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; company_create.country : règle country_code_iso2 déduite du nom ; company_create.phone_number : règle phone déduite du nom ; company_create.primary_address.country : règle country_code_iso2 déduite du nom ; company_create.siren : règle siren déduite du nom ; company_get.pk_or_remote_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; company_update.country : règle country_code_iso2 déduite du nom ; company_update.phone_number : règle phone déduite du nom ; company_update.pk_or_remote_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; company_update.primary_address.country : règle country_code_iso2 déduite du nom ; company_update.siren : règle siren déduite du nom ; contact_create.company.country : règle country_code_iso2 déduite du nom ; contact_create.phone_number : règle phone déduite du nom ; contact_delete.uid_or_remote_id : motif remplacé par les réglages ([inputs.patterns]) ; contact_get.uid_or_remote_id : motif remplacé par les réglages ([inputs.patterns]) ; contact_update.company.country : règle country_code_iso2 déduite du nom ; contact_update.phone_number : règle phone déduite du nom ; contact_update.uid_or_remote_id : motif remplacé par les réglages ([inputs.patterns]) ; delivery_cmr_list.uid_or_remote_id : motif remplacé par les réglages ([inputs.patterns]) ; delivery_get.uid_or_remote_id : motif remplacé par les réglages ([inputs.patterns]) ; delivery_update.destination.address.country : règle country_code_iso2 déduite du nom ; delivery_update.origin.address.country : règle country_code_iso2 déduite du nom ; delivery_update.shipper_address.company.country : règle country_code_iso2 déduite du nom ; delivery_update.shipper_address.country : règle country_code_iso2 déduite du nom ; delivery_update.tracking_contacts[].contact.company.country : règle country_code_iso2 déduite du nom ; delivery_update.tracking_contacts[].contact.phone_number : règle phone déduite du nom ; delivery_update.uid_or_remote_id : motif remplacé par les réglages ([inputs.patterns]) ; flow_company_create.address.country : règle country_code_iso2 déduite du nom ; flow_slot_draft_create.company : oneOf : forme la plus large (taille sérialisée bornée) ; flow_slot_planned_create.company : oneOf : forme la plus large (taille sérialisée bornée) ; flow_slot_reassign.company : oneOf : forme la plus large (taille sérialisée bornée) ; invoice_item_delete.uid_or_remote_id : motif remplacé par les réglages ([inputs.patterns]) ; invoice_item_update.uid_or_remote_id : motif remplacé par les réglages ([inputs.patterns]) ; quote_create.customer : oneOf : forme la plus large (taille sérialisée bornée) ; quote_update.customer : oneOf : forme la plus large (taille sérialisée bornée) ; segment_break.uid_or_remote_id : motif remplacé par les réglages ([inputs.patterns]) ; segment_update.uid_or_remote_id : motif remplacé par les réglages ([inputs.patterns]) ; site_get.uid_or_remote_id : motif remplacé par les réglages ([inputs.patterns]) ; site_mark_done.uid_or_remote_id : motif remplacé par les réglages ([inputs.patterns]) ; site_update.address.country : règle country_code_iso2 déduite du nom ; site_update.uid_or_remote_id : motif remplacé par les réglages ([inputs.patterns]) ; support_type_delete.uid_or_remote_id : motif remplacé par les réglages ([inputs.patterns]) ; support_type_get.uid_or_remote_id : motif remplacé par les réglages ([inputs.patterns]) ; supports_exchange_get.uid_or_remote_id : motif remplacé par les réglages ([inputs.patterns]) ; supports_exchange_update.uid_or_remote_id : motif remplacé par les réglages ([inputs.patterns]) ; telematics_trace_create.country : règle country_code_iso2 déduite du nom ; track_dechet_delete.uid_or_readable_id : motif remplacé par les réglages ([inputs.patterns]) ; track_dechet_get.uid_or_readable_id : motif remplacé par les réglages ([inputs.patterns]) ; tracking_file_list.status_in : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; trailer_delete.pk_or_remote_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; trailer_get.pk_or_remote_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; trailer_update.pk_or_remote_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; transport_cmr_list.uid_or_remote_id : motif remplacé par les réglages ([inputs.patterns]) ; transport_create.carrier_address.company.country : règle country_code_iso2 déduite du nom ; transport_create.carrier_address.country : règle country_code_iso2 déduite du nom ; transport_create.deliveries[].destination.address.company : objet de plus de 4 niveaux, taille sérialisée bornée ; transport_create.deliveries[].destination.address.country : règle country_code_iso2 déduite du nom ; transport_create.deliveries[].destination.slots[] : objet de plus de 4 niveaux, taille sérialisée bornée ; transport_create.deliveries[].destination.supports_exchanges.site : objet de plus de 4 niveaux, taille sérialisée bornée ; transport_create.deliveries[].destination.supports_exchanges.support_type : objet de plus de 4 niveaux, taille sérialisée bornée ; transport_create.deliveries[].origin.address.company : objet de plus de 4 niveaux, taille sérialisée bornée ; transport_create.deliveries[].origin.address.country : règle country_code_iso2 déduite du nom ; transport_create.deliveries[].origin.slots[] : objet de plus de 4 niveaux, taille sérialisée bornée ; transport_create.deliveries[].origin.supports_exchanges.site : objet de plus de 4 niveaux, taille sérialisée bornée ; transport_create.deliveries[].origin.supports_exchanges.support_type : objet de plus de 4 niveaux, taille sérialisée bornée ; transport_create.deliveries[].planned_loads[].create_good : objet de plus de 4 niveaux, taille sérialisée bornée ; transport_create.deliveries[].planned_loads[].create_handling_unit : objet de plus de 4 niveaux, taille sérialisée bornée ; transport_create.deliveries[].shipper_address.company.country : règle country_code_iso2 déduite du nom ; transport_create.deliveries[].shipper_address.country : règle country_code_iso2 déduite du nom ; transport_create.deliveries[].tracking_contacts[].contact : objet de plus de 4 niveaux, taille sérialisée bornée ; transport_create.segments[].destination.address.company : objet de plus de 4 niveaux, taille sérialisée bornée ; transport_create.segments[].destination.address.country : règle country_code_iso2 déduite du nom ; transport_create.segments[].destination.slots[] : objet de plus de 4 niveaux, taille sérialisée bornée ; transport_create.segments[].destination.supports_exchanges.site : objet de plus de 4 niveaux, taille sérialisée bornée ; transport_create.segments[].destination.supports_exchanges.support_type : objet de plus de 4 niveaux, taille sérialisée bornée ; transport_create.segments[].origin.address.company : objet de plus de 4 niveaux, taille sérialisée bornée ; transport_create.segments[].origin.address.country : règle country_code_iso2 déduite du nom ; transport_create.segments[].origin.slots[] : objet de plus de 4 niveaux, taille sérialisée bornée ; transport_create.segments[].origin.supports_exchanges.site : objet de plus de 4 niveaux, taille sérialisée bornée ; transport_create.segments[].origin.supports_exchanges.support_type : objet de plus de 4 niveaux, taille sérialisée bornée ; transport_create.segments[].trailers[].tags[] : objet de plus de 4 niveaux, taille sérialisée bornée ; transport_create.segments[].vehicle.tags[] : objet de plus de 4 niveaux, taille sérialisée bornée ; transport_delete.uid_or_remote_id : motif remplacé par les réglages ([inputs.patterns]) ; transport_get.uid_or_remote_id : motif remplacé par les réglages ([inputs.patterns]) ; transport_list.status_in : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; transport_loads_constraints_add.uid_or_remote_id : motif remplacé par les réglages ([inputs.patterns]) ; transport_mark_invoiced.uid_or_remote_id : motif remplacé par les réglages ([inputs.patterns]) ; transport_status_create.update_details.loads.replace_with_delivery_uid[].create_good : objet de plus de 4 niveaux, taille sérialisée bornée ; transport_status_create.update_details.loads.replace_with_delivery_uid[].create_handling_unit : objet de plus de 4 niveaux, taille sérialisée bornée ; transport_update.carrier_address.company.country : règle country_code_iso2 déduite du nom ; transport_update.carrier_address.country : règle country_code_iso2 déduite du nom ; transport_update.deliveries[].destination.address.company : objet de plus de 4 niveaux, taille sérialisée bornée ; transport_update.deliveries[].destination.address.country : règle country_code_iso2 déduite du nom ; transport_update.deliveries[].destination.slots[] : objet de plus de 4 niveaux, taille sérialisée bornée ; transport_update.deliveries[].destination.supports_exchanges.site : objet de plus de 4 niveaux, taille sérialisée bornée ; transport_update.deliveries[].destination.supports_exchanges.support_type : objet de plus de 4 niveaux, taille sérialisée bornée ; transport_update.deliveries[].origin.address.company : objet de plus de 4 niveaux, taille sérialisée bornée ; transport_update.deliveries[].origin.address.country : règle country_code_iso2 déduite du nom ; transport_update.deliveries[].origin.slots[] : objet de plus de 4 niveaux, taille sérialisée bornée ; transport_update.deliveries[].origin.supports_exchanges.site : objet de plus de 4 niveaux, taille sérialisée bornée ; transport_update.deliveries[].origin.supports_exchanges.support_type : objet de plus de 4 niveaux, taille sérialisée bornée ; transport_update.deliveries[].planned_loads[].create_good : objet de plus de 4 niveaux, taille sérialisée bornée ; transport_update.deliveries[].planned_loads[].create_handling_unit : objet de plus de 4 niveaux, taille sérialisée bornée ; transport_update.deliveries[].shipper_address.company.country : règle country_code_iso2 déduite du nom ; transport_update.deliveries[].shipper_address.country : règle country_code_iso2 déduite du nom ; transport_update.deliveries[].tracking_contacts[].contact : objet de plus de 4 niveaux, taille sérialisée bornée ; transport_update.segments[].destination.address.company : objet de plus de 4 niveaux, taille sérialisée bornée ; transport_update.segments[].destination.address.country : règle country_code_iso2 déduite du nom ; transport_update.segments[].destination.slots[] : objet de plus de 4 niveaux, taille sérialisée bornée ; transport_update.segments[].destination.supports_exchanges.site : objet de plus de 4 niveaux, taille sérialisée bornée ; transport_update.segments[].destination.supports_exchanges.support_type : objet de plus de 4 niveaux, taille sérialisée bornée ; transport_update.segments[].origin.address.company : objet de plus de 4 niveaux, taille sérialisée bornée ; transport_update.segments[].origin.address.country : règle country_code_iso2 déduite du nom ; transport_update.segments[].origin.slots[] : objet de plus de 4 niveaux, taille sérialisée bornée ; transport_update.segments[].origin.supports_exchanges.site : objet de plus de 4 niveaux, taille sérialisée bornée ; transport_update.segments[].origin.supports_exchanges.support_type : objet de plus de 4 niveaux, taille sérialisée bornée ; transport_update.segments[].trailers[].tags[] : objet de plus de 4 niveaux, taille sérialisée bornée ; transport_update.segments[].vehicle.tags[] : objet de plus de 4 niveaux, taille sérialisée bornée ; transport_update.uid_or_remote_id : motif remplacé par les réglages ([inputs.patterns]) ; trucker_create.phone_number : règle phone déduite du nom ; trucker_delete.pk_or_remote_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; trucker_get.pk_or_remote_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; trucker_update.phone_number : règle phone déduite du nom ; trucker_update.pk_or_remote_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; vehicle_delete.pk_or_remote_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; vehicle_get.pk_or_remote_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; vehicle_update.pk_or_remote_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée)
- [x] `license` : licence de la spécification : aucune : non recopiée dans le dépôt (empreinte dans coverage.md, relevée en décembre 2026), lue pour les noms, chemins et schémas
- [x] `output` : 5 succès dont la description ne dit pas le contenu, rendus tels quels sauf une page HTML (output.format any) : dock_activity_mark_loaded_by_dock, dock_activity_mark_unloaded_by_dock, site_eta_enable, trucker_lease, wam_form_delete ; loading_plan_list : réponse entière (created, created_device, transport, uid à côté de compartments)
- [x] `polling` : déclencheurs polling proposés (opération de liste à réponse propre { items, cursor }, CONNECTORS.md §15) : flow_slot_list (updated_since)
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 8} (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs secrets retirés des réponses (output.redact) : invitation_link (9), invite_code (17)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : address_delete, contact_delete, flow_slot_document_delete, invoice_item_delete, manager_delete, quote_line_delete, support_type_delete, track_dechet_delete, tracking_file_delete, trailer_delete, trailer_unavailability_delete, transport_delete, transport_message_delete, trucker_delete, trucker_unavailability_delete, vehicle_delete, vehicle_unavailability_delete, wam_company_details_delete, wam_contact_delete, wam_form_delete, wam_form_load_delete
