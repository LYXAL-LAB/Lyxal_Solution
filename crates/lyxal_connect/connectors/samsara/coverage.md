# Couverture du connecteur `samsara`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Samsara API, version `2026-11-19` (OpenAPI 3.0.1)
* Empreinte de la spécification : `sha256:bcec879719240aac81e6a59f7b012330c5ff2006a0c4e73d4d825e492848cf3a`
* Source : https://developers.samsara.com/openapi/samsara-api.json
* Licence de la spécification : aucune : non recopiée dans le dépôt (empreinte dans coverage.md, relevée en décembre 2026), lue pour les noms, chemins et schémas
* Version du connecteur : `0.1.0`
* Opérations : 265 générées, 184 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `documents` | `document_create` | `POST /fleet/documents` | write | — | http_status |
| `documents` | `document_delete` | `DELETE /fleet/documents/{id}` | write | — | http_status |
| `documents` | `document_get` | `GET /fleet/documents/{id}` | read | — | http_status |
| `documents` | `document_list` | `GET /fleet/documents` | read | cursor_param | http_status |
| `documents` | `document_type_list` | `GET /fleet/document-types` | read | cursor_param | http_status |
| `documents` | `form_submission_create` | `POST /form-submissions` | write | — | http_status |
| `documents` | `form_submission_list` | `GET /form-submissions` | read | — | http_status |
| `documents` | `form_submission_stream` | `GET /form-submissions/stream` | read | cursor_param | http_status |
| `documents` | `form_submission_update` | `PATCH /form-submissions` | write | — | http_status |
| `documents` | `form_template_list` | `GET /form-templates` | read | cursor_param | http_status |
| `documents` | `issue_create` | `POST /issues` | write | — | http_status |
| `documents` | `issue_list` | `GET /issues` | read | — | http_status |
| `documents` | `issue_stream` | `GET /issues/stream` | read | cursor_param | http_status |
| `documents` | `issue_update` | `PATCH /issues` | write | — | http_status |
| `drivers` | `carrier_proposed_assignment_create` | `POST /fleet/carrier-proposed-assignments` | write | — | http_status |
| `drivers` | `carrier_proposed_assignment_delete` | `DELETE /fleet/carrier-proposed-assignments/{id}` | write | — | http_status |
| `drivers` | `carrier_proposed_assignment_list` | `GET /fleet/carrier-proposed-assignments` | read | cursor_param | http_status |
| `drivers` | `driver_daily_log_update` | `PATCH /hos/daily-logs/log-meta-data` | write | — | http_status |
| `drivers` | `driver_duty_status_set` | `POST /v1/fleet/drivers/{driver_id}/hos/duty_status` | write | — | http_status |
| `drivers` | `driver_get` | `GET /fleet/drivers/{id}` | read | — | http_status |
| `drivers` | `driver_list` | `GET /fleet/drivers` | read | cursor_param | http_status |
| `drivers` | `driver_message_list` | `GET /v1/fleet/messages` | read | — | http_status |
| `drivers` | `driver_message_send` | `POST /v1/fleet/messages` | write | — | http_status |
| `drivers` | `driver_qr_code_revoke` | `DELETE /drivers/qr-codes` | write | — | http_status |
| `drivers` | `driver_sign_out` | `POST /fleet/drivers/remote-sign-out` | write | — | http_status |
| `drivers` | `driver_tachograph_activity_history` | `GET /fleet/drivers/tachograph-activity/history` | read | cursor_param | http_status |
| `drivers` | `driver_trailer_assignment_create` | `POST /driver-trailer-assignments` | write | — | http_status |
| `drivers` | `driver_trailer_assignment_list` | `GET /driver-trailer-assignments` | read | cursor_param | http_status |
| `drivers` | `driver_trailer_assignment_update` | `PATCH /driver-trailer-assignments` | write | — | http_status |
| `drivers` | `driver_update` | `PATCH /fleet/drivers/{id}` | write | — | http_status |
| `drivers` | `driver_vehicle_assignment_create` | `POST /fleet/driver-vehicle-assignments` | write | — | http_status |
| `drivers` | `driver_vehicle_assignment_delete` | `DELETE /fleet/driver-vehicle-assignments` | write | — | http_status |
| `drivers` | `driver_vehicle_assignment_list` | `GET /fleet/driver-vehicle-assignments` | read | cursor_param | http_status |
| `drivers` | `driver_vehicle_assignment_update` | `PATCH /fleet/driver-vehicle-assignments` | write | — | http_status |
| `drivers` | `hos_authentication_log_list` | `GET /v1/fleet/hos_authentication_logs` | read | — | http_status |
| `drivers` | `hos_clock_list` | `GET /fleet/hos/clocks` | read | cursor_param | http_status |
| `drivers` | `hos_daily_log_list` | `GET /fleet/hos/daily-logs` | read | cursor_param | http_status |
| `drivers` | `hos_log_list` | `GET /fleet/hos/logs` | read | cursor_param | http_status |
| `drivers` | `hos_violation_list` | `GET /fleet/hos/violations` | read | cursor_param | http_status |
| `fleet` | `asset_create` | `POST /assets` | write | — | http_status |
| `fleet` | `asset_delete` | `DELETE /assets` | write | — | http_status |
| `fleet` | `asset_list` | `GET /assets` | read | cursor_param | http_status |
| `fleet` | `asset_location_and_speed_stream` | `GET /assets/location-and-speed/stream` | read | cursor_param | http_status |
| `fleet` | `asset_location_history` | `GET /v1/fleet/assets/{assetId}/locations` | read | — | http_status |
| `fleet` | `asset_location_list` | `GET /v1/fleet/assets/locations` | read | cursor_param | http_status |
| `fleet` | `asset_reefer_get` | `GET /v1/fleet/assets/{assetId}/reefer` | read | — | http_status |
| `fleet` | `asset_reefer_list` | `GET /v1/fleet/assets/reefers` | read | cursor_param | http_status |
| `fleet` | `asset_update` | `PATCH /assets` | write | — | http_status |
| `fleet` | `carb_ctc_vehicle_history` | `GET /fleet/carb-ctc/vehicles/history` | read | cursor_param | http_status |
| `fleet` | `carb_ctc_vehicle_list` | `GET /fleet/carb-ctc/vehicles` | read | cursor_param | http_status |
| `fleet` | `equipment_get` | `GET /fleet/equipment/{id}` | read | — | http_status |
| `fleet` | `equipment_list` | `GET /fleet/equipment` | read | cursor_param | http_status |
| `fleet` | `equipment_location_feed` | `GET /fleet/equipment/locations/feed` | read | cursor_param | http_status |
| `fleet` | `equipment_location_history` | `GET /fleet/equipment/locations/history` | read | cursor_param | http_status |
| `fleet` | `equipment_location_list` | `GET /fleet/equipment/locations` | read | cursor_param | http_status |
| `fleet` | `equipment_stat_feed` | `GET /fleet/equipment/stats/feed` | read | cursor_param | http_status |
| `fleet` | `equipment_stat_history` | `GET /fleet/equipment/stats/history` | read | cursor_param | http_status |
| `fleet` | `equipment_stat_list` | `GET /fleet/equipment/stats` | read | cursor_param | http_status |
| `fleet` | `gateway_create` | `POST /gateways` | write | — | http_status |
| `fleet` | `gateway_delete` | `DELETE /gateways/{id}` | write | — | http_status |
| `fleet` | `gateway_list` | `GET /gateways` | read | cursor_param | http_status |
| `fleet` | `idling_event_list` | `GET /idling/events` | read | cursor_param | http_status |
| `fleet` | `speeding_interval_stream` | `GET /speeding-intervals/stream` | read | cursor_param | http_status |
| `fleet` | `trailer_assignment_get` | `GET /v1/fleet/trailers/{trailerId}/assignments` | read | — | http_status |
| `fleet` | `trailer_assignment_list` | `GET /v1/fleet/trailers/assignments` | read | cursor_param | http_status |
| `fleet` | `trailer_create` | `POST /fleet/trailers` | write | — | http_status |
| `fleet` | `trailer_delete` | `DELETE /fleet/trailers/{id}` | write | — | http_status |
| `fleet` | `trailer_get` | `GET /fleet/trailers/{id}` | read | — | http_status |
| `fleet` | `trailer_list` | `GET /fleet/trailers` | read | cursor_param | http_status |
| `fleet` | `trailer_stat_feed` | `GET /fleet/trailers/stats/feed` | read | cursor_param | http_status |
| `fleet` | `trailer_stat_history` | `GET /fleet/trailers/stats/history` | read | cursor_param | http_status |
| `fleet` | `trailer_stat_list` | `GET /fleet/trailers/stats` | read | cursor_param | http_status |
| `fleet` | `trailer_update` | `PATCH /fleet/trailers/{id}` | write | — | http_status |
| `fleet` | `trip_stream` | `GET /trips/stream` | read | cursor_param | http_status |
| `fleet` | `vehicle_get` | `GET /fleet/vehicles/{id}` | read | — | http_status |
| `fleet` | `vehicle_list` | `GET /fleet/vehicles` | read | cursor_param | http_status |
| `fleet` | `vehicle_location_feed` | `GET /fleet/vehicles/locations/feed` | read | cursor_param | http_status |
| `fleet` | `vehicle_location_history` | `GET /fleet/vehicles/locations/history` | read | cursor_param | http_status |
| `fleet` | `vehicle_location_list` | `GET /fleet/vehicles/locations` | read | cursor_param | http_status |
| `fleet` | `vehicle_location_list_v1` | `GET /v1/fleet/locations` | read | cursor_param | http_status |
| `fleet` | `vehicle_stat_feed` | `GET /fleet/vehicles/stats/feed` | read | cursor_param | http_status |
| `fleet` | `vehicle_stat_history` | `GET /fleet/vehicles/stats/history` | read | cursor_param | http_status |
| `fleet` | `vehicle_stat_list` | `GET /fleet/vehicles/stats` | read | cursor_param | http_status |
| `fleet` | `vehicle_trip_list` | `GET /v1/fleet/trips` | read | — | http_status |
| `fleet` | `vehicle_update` | `PATCH /fleet/vehicles/{id}` | write | — | http_status |
| `fuel` | `driver_fuel_energy_report` | `GET /fleet/reports/drivers/fuel-energy` | read | cursor_param | http_status |
| `fuel` | `fuel_purchase_create` | `POST /fuel-purchase` | write | — | http_status |
| `fuel` | `ifta_jurisdiction_report` | `GET /fleet/reports/ifta/jurisdiction` | read | — | http_status |
| `fuel` | `ifta_vehicle_report` | `GET /fleet/reports/ifta/vehicle` | read | cursor_param | http_status |
| `fuel` | `preferred_station_create` | `POST /preferred-stations` | write | — | http_status |
| `fuel` | `preferred_station_delete` | `DELETE /preferred-stations` | write | — | http_status |
| `fuel` | `preferred_station_get` | `GET /preferred-stations/{id}` | read | — | http_status |
| `fuel` | `preferred_station_list` | `GET /preferred-stations` | read | cursor_param | http_status |
| `fuel` | `preferred_station_update` | `PATCH /preferred-stations` | write | — | http_status |
| `fuel` | `vehicle_fuel_energy_report` | `GET /fleet/reports/vehicles/fuel-energy` | read | cursor_param | http_status |
| `maintenance` | `defect_get` | `GET /defects/{id}` | read | — | http_status |
| `maintenance` | `defect_stream` | `GET /defects/stream` | read | cursor_param | http_status |
| `maintenance` | `defect_type_list` | `GET /defect-types` | read | cursor_param | http_status |
| `maintenance` | `defect_update` | `PATCH /fleet/defects/{id}` | write | — | http_status |
| `maintenance` | `dvir_create` | `POST /fleet/dvirs` | write | — | http_status |
| `maintenance` | `dvir_get` | `GET /dvirs/{id}` | read | — | http_status |
| `maintenance` | `dvir_resolve` | `PATCH /fleet/dvirs/{id}` | write | — | http_status |
| `maintenance` | `dvir_stream` | `GET /dvirs/stream` | read | cursor_param | http_status |
| `maintenance` | `maintenance_invoice_scan_create` | `POST /maintenance/invoice-scans` | write | — | http_status |
| `maintenance` | `maintenance_part_create` | `POST /maintenance/parts` | write | — | http_status |
| `maintenance` | `maintenance_part_delete` | `DELETE /maintenance/parts` | write | — | http_status |
| `maintenance` | `maintenance_part_inventory_location_create` | `POST /maintenance/parts/inventory-location` | write | — | http_status |
| `maintenance` | `maintenance_part_inventory_location_list` | `GET /maintenance/parts/inventory-location` | read | cursor_param | http_status |
| `maintenance` | `maintenance_part_inventory_location_update` | `PATCH /maintenance/parts/inventory-location` | write | — | http_status |
| `maintenance` | `maintenance_part_list` | `GET /maintenance/parts` | read | cursor_param | http_status |
| `maintenance` | `maintenance_part_stock_movement_create` | `POST /maintenance/parts/stock-movements` | write | — | http_status |
| `maintenance` | `maintenance_part_transaction_list` | `GET /maintenance/parts/transactions` | read | cursor_param | http_status |
| `maintenance` | `maintenance_part_update` | `PATCH /maintenance/parts` | write | — | http_status |
| `maintenance` | `maintenance_preventive_resolve` | `POST /maintenance/preventive/resolve` | write | — | http_status |
| `maintenance` | `maintenance_preventive_schedule_create` | `POST /maintenance/preventive/schedules` | write | — | http_status |
| `maintenance` | `maintenance_preventive_schedule_list` | `GET /maintenance/preventive/schedules` | read | cursor_param | http_status |
| `maintenance` | `maintenance_preventive_schedule_update` | `PATCH /maintenance/preventive/schedules` | write | — | http_status |
| `maintenance` | `maintenance_preventive_upcoming_list` | `GET /maintenance/preventive/upcoming` | read | cursor_param | http_status |
| `maintenance` | `maintenance_preventive_upcoming_update` | `PATCH /maintenance/preventive/upcoming` | write | — | http_status |
| `maintenance` | `maintenance_purchase_order_create` | `POST /maintenance/purchase-orders` | write | — | http_status |
| `maintenance` | `maintenance_purchase_order_delete` | `DELETE /maintenance/purchase-orders` | write | — | http_status |
| `maintenance` | `maintenance_purchase_order_list` | `GET /maintenance/purchase-orders` | read | cursor_param | http_status |
| `maintenance` | `maintenance_purchase_order_update` | `PATCH /maintenance/purchase-orders` | write | — | http_status |
| `maintenance` | `maintenance_service_task_list` | `GET /maintenance/service-tasks` | read | cursor_param | http_status |
| `maintenance` | `maintenance_site_create` | `POST /maintenance/sites` | write | — | http_status |
| `maintenance` | `maintenance_site_list` | `GET /maintenance/sites` | read | cursor_param | http_status |
| `maintenance` | `maintenance_site_update` | `PATCH /maintenance/sites` | write | — | http_status |
| `maintenance` | `maintenance_technician_shift_create` | `POST /maintenance/technician-shifts` | write | — | http_status |
| `maintenance` | `maintenance_technician_shift_list` | `GET /maintenance/technician-shifts` | read | cursor_param | http_status |
| `maintenance` | `maintenance_technician_shift_update` | `PATCH /maintenance/technician-shifts` | write | — | http_status |
| `maintenance` | `maintenance_time_entry_stream` | `GET /maintenance/time-entries/stream` | read | cursor_param | http_status |
| `maintenance` | `maintenance_warranty_asset_list` | `GET /maintenance/warranties/assets` | read | cursor_param | http_status |
| `maintenance` | `maintenance_warranty_asset_replace` | `POST /maintenance/warranties/assets/replace` | write | — | http_status |
| `maintenance` | `maintenance_warranty_claim_create` | `POST /maintenance/warranty-claims` | write | — | http_status |
| `maintenance` | `maintenance_warranty_claim_delete` | `DELETE /maintenance/warranty-claims` | write | — | http_status |
| `maintenance` | `maintenance_warranty_claim_list` | `GET /maintenance/warranty-claims` | read | cursor_param | http_status |
| `maintenance` | `maintenance_warranty_claim_update` | `PATCH /maintenance/warranty-claims` | write | — | http_status |
| `maintenance` | `maintenance_warranty_create` | `POST /maintenance/warranties` | write | — | http_status |
| `maintenance` | `maintenance_warranty_delete` | `DELETE /maintenance/warranties` | write | — | http_status |
| `maintenance` | `maintenance_warranty_list` | `GET /maintenance/warranties` | read | cursor_param | http_status |
| `maintenance` | `maintenance_warranty_update` | `PATCH /maintenance/warranties` | write | — | http_status |
| `maintenance` | `maintenance_work_order_create` | `POST /maintenance/work-orders` | write | — | http_status |
| `maintenance` | `maintenance_work_order_delete` | `DELETE /maintenance/work-orders` | write | — | http_status |
| `maintenance` | `maintenance_work_order_list` | `GET /maintenance/work-orders` | read | cursor_param | http_status |
| `maintenance` | `maintenance_work_order_stream` | `GET /maintenance/work-orders/stream` | read | cursor_param | http_status |
| `maintenance` | `maintenance_work_order_update` | `PATCH /maintenance/work-orders` | write | — | http_status |
| `maintenance` | `vehicle_fault_list` | `GET /v1/fleet/maintenance/list` | read | — | http_status |
| `maintenance` | `vendor_category_list` | `GET /fleet/maintenance/vendor-categories` | read | cursor_param | http_status |
| `maintenance` | `vendor_create` | `POST /fleet/maintenance/vendors` | write | — | http_status |
| `maintenance` | `vendor_delete` | `DELETE /fleet/maintenance/vendors` | write | — | http_status |
| `maintenance` | `vendor_list` | `GET /fleet/maintenance/vendors` | read | cursor_param | http_status |
| `maintenance` | `vendor_location_create` | `POST /fleet/maintenance/vendor-locations` | write | — | http_status |
| `maintenance` | `vendor_location_delete` | `DELETE /fleet/maintenance/vendor-locations` | write | — | http_status |
| `maintenance` | `vendor_location_list` | `GET /fleet/maintenance/vendor-locations` | read | cursor_param | http_status |
| `maintenance` | `vendor_location_update` | `PATCH /fleet/maintenance/vendor-locations` | write | — | http_status |
| `maintenance` | `vendor_update` | `PATCH /fleet/maintenance/vendors` | write | — | http_status |
| `organization` | `attribute_create` | `POST /attributes` | write | — | http_status |
| `organization` | `attribute_delete` | `DELETE /attributes/{id}` | write | — | http_status |
| `organization` | `attribute_get` | `GET /attributes/{id}` | read | — | http_status |
| `organization` | `attribute_list` | `GET /attributes` | read | cursor_param | http_status |
| `organization` | `attribute_update` | `PATCH /attributes/{id}` | write | — | http_status |
| `organization` | `contact_create` | `POST /contacts` | write | — | http_status |
| `organization` | `contact_delete` | `DELETE /contacts/{id}` | write | — | http_status |
| `organization` | `contact_get` | `GET /contacts/{id}` | read | — | http_status |
| `organization` | `contact_list` | `GET /contacts` | read | cursor_param | http_status |
| `organization` | `contact_update` | `PATCH /contacts/{id}` | write | — | http_status |
| `organization` | `organization_get` | `GET /me` | read | — | http_status |
| `organization` | `setting_compliance_get` | `GET /fleet/settings/compliance` | read | — | http_status |
| `organization` | `setting_compliance_update` | `PATCH /fleet/settings/compliance` | write | — | http_status |
| `organization` | `setting_driver_app_get` | `GET /fleet/settings/driver-app` | read | — | http_status |
| `organization` | `setting_driver_app_update` | `PATCH /fleet/settings/driver-app` | write | — | http_status |
| `organization` | `setting_safety_get` | `GET /fleet/settings/safety` | read | — | http_status |
| `organization` | `tag_create` | `POST /tags` | write | — | http_status |
| `organization` | `tag_delete` | `DELETE /tags/{id}` | write | — | http_status |
| `organization` | `tag_get` | `GET /tags/{id}` | read | — | http_status |
| `organization` | `tag_list` | `GET /tags` | read | cursor_param | http_status |
| `organization` | `tag_replace` | `PUT /tags/{id}` | write | — | http_status |
| `organization` | `tag_update` | `PATCH /tags/{id}` | write | — | http_status |
| `organization` | `user_create` | `POST /users` | write | — | http_status |
| `organization` | `user_delete` | `DELETE /users/{id}` | write | — | http_status |
| `organization` | `user_get` | `GET /users/{id}` | read | — | http_status |
| `organization` | `user_list` | `GET /users` | read | cursor_param | http_status |
| `organization` | `user_role_list` | `GET /user-roles` | read | cursor_param | http_status |
| `organization` | `user_update` | `PATCH /users/{id}` | write | — | http_status |
| `organization` | `webhook_delete` | `DELETE /webhooks/{id}` | write | — | http_status |
| `organization` | `webhook_get` | `GET /webhooks/{id}` | read | — | http_status |
| `organization` | `webhook_list` | `GET /webhooks` | read | cursor_param | http_status |
| `routes` | `address_create` | `POST /addresses` | write | — | http_status |
| `routes` | `address_delete` | `DELETE /addresses/{id}` | write | — | http_status |
| `routes` | `address_get` | `GET /addresses/{id}` | read | — | http_status |
| `routes` | `address_list` | `GET /addresses` | read | cursor_param | http_status |
| `routes` | `address_update` | `PATCH /addresses/{id}` | write | — | http_status |
| `routes` | `dispatch_route_delete` | `DELETE /v1/fleet/dispatch/routes/{route_id_or_external_id}` | write | — | http_status |
| `routes` | `hub_capacity_list` | `GET /hub/capacities` | read | cursor_param | http_status |
| `routes` | `hub_custom_property_list` | `GET /hub/customProperties` | read | cursor_param | http_status |
| `routes` | `hub_list` | `GET /hubs` | read | cursor_param | http_status |
| `routes` | `hub_location_create` | `POST /hub/locations` | write | — | http_status |
| `routes` | `hub_location_list` | `GET /hub/locations` | read | cursor_param | http_status |
| `routes` | `hub_location_update` | `PATCH /hub/location/{id}` | write | — | http_status |
| `routes` | `hub_plan_create` | `POST /hub/plan` | write | — | http_status |
| `routes` | `hub_plan_list` | `GET /hub/plans` | read | cursor_param | http_status |
| `routes` | `hub_plan_order_create` | `POST /hub/plan/orders` | write | — | http_status |
| `routes` | `hub_plan_route_list` | `GET /hub/plan/routes` | read | cursor_param | http_status |
| `routes` | `hub_skill_list` | `GET /hub/skills` | read | cursor_param | http_status |
| `routes` | `live_share_delete` | `DELETE /live-shares` | write | — | http_status |
| `routes` | `live_share_list` | `GET /live-shares` | read | cursor_param | http_status |
| `routes` | `live_share_update` | `PATCH /live-shares` | write | — | http_status |
| `routes` | `route_create` | `POST /fleet/routes` | write | — | http_status |
| `routes` | `route_delete` | `DELETE /fleet/routes/{id}` | write | — | http_status |
| `routes` | `route_event_stream` | `GET /route-events/stream` | read | cursor_param | http_status |
| `routes` | `route_get` | `GET /fleet/routes/{id}` | read | — | http_status |
| `routes` | `route_list` | `GET /fleet/routes` | read | cursor_param | http_status |
| `routes` | `route_update` | `PATCH /fleet/routes/{id}` | write | — | http_status |
| `routes` | `route_update_feed` | `GET /fleet/routes/audit-logs/feed` | read | cursor_param | http_status |
| `safety` | `alert_configuration_create` | `POST /alerts/configurations` | write | — | http_status |
| `safety` | `alert_configuration_delete` | `DELETE /alerts/configurations` | write | — | http_status |
| `safety` | `alert_configuration_list` | `GET /alerts/configurations` | read | cursor_param | http_status |
| `safety` | `alert_configuration_update` | `PATCH /alerts/configurations` | write | — | http_status |
| `safety` | `alert_incident_stream` | `GET /alerts/incidents/stream` | read | cursor_param | http_status |
| `safety` | `camera_media_list` | `GET /cameras/media` | read | cursor_param | http_status |
| `safety` | `camera_media_retrieval_create` | `POST /cameras/media/retrieval` | write | — | http_status |
| `safety` | `camera_media_retrieval_get` | `GET /cameras/media/retrieval` | read | — | http_status |
| `safety` | `coaching_driver_coach_assignment_list` | `GET /coaching/driver-coach-assignments` | read | cursor_param | http_status |
| `safety` | `coaching_driver_coach_assignment_set` | `PUT /coaching/driver-coach-assignments` | write | — | http_status |
| `safety` | `coaching_session_stream` | `GET /coaching/sessions/stream` | read | cursor_param | http_status |
| `safety` | `driver_safety_score_get` | `GET /v1/fleet/drivers/{driverId}/safety/score` | read | — | http_status |
| `safety` | `safety_event_list` | `GET /safety-events` | read | cursor_param | http_status |
| `safety` | `safety_event_stream` | `GET /safety-events/stream` | read | cursor_param | http_status |
| `safety` | `safety_score_driver_list` | `GET /safety-scores/drivers` | read | cursor_param | http_status |
| `safety` | `safety_score_tag_group_get` | `GET /safety-scores/tag-group` | read | — | http_status |
| `safety` | `safety_score_tag_list` | `GET /safety-scores/tags` | read | cursor_param | http_status |
| `safety` | `safety_score_vehicle_list` | `GET /safety-scores/vehicles` | read | cursor_param | http_status |
| `safety` | `training_assignment_create` | `POST /training-assignments` | write | — | http_status |
| `safety` | `training_assignment_delete` | `DELETE /training-assignments` | write | — | http_status |
| `safety` | `training_assignment_stream` | `GET /training-assignments/stream` | read | cursor_param | http_status |
| `safety` | `training_assignment_update` | `PATCH /training-assignments` | write | — | http_status |
| `safety` | `training_course_list` | `GET /training-courses` | read | cursor_param | http_status |
| `safety` | `vehicle_safety_score_get` | `GET /v1/fleet/vehicles/{vehicleId}/safety/score` | read | — | http_status |
| `sensors` | `industrial_asset_create` | `POST /industrial/assets` | write | — | http_status |
| `sensors` | `industrial_asset_data_output_write` | `PATCH /industrial/assets/{id}/data-outputs` | write | — | http_status |
| `sensors` | `industrial_asset_delete` | `DELETE /industrial/assets/{id}` | write | — | http_status |
| `sensors` | `industrial_asset_list` | `GET /industrial/assets` | read | cursor_param | http_status |
| `sensors` | `industrial_asset_update` | `PATCH /industrial/assets/{id}` | write | — | http_status |
| `sensors` | `industrial_data_input_data_point_feed` | `GET /industrial/data-inputs/data-points/feed` | read | cursor_param | http_status |
| `sensors` | `industrial_data_input_data_point_history` | `GET /industrial/data-inputs/data-points/history` | read | cursor_param | http_status |
| `sensors` | `industrial_data_input_data_point_list` | `GET /industrial/data-inputs/data-points` | read | cursor_param | http_status |
| `sensors` | `industrial_data_input_list` | `GET /industrial/data-inputs` | read | cursor_param | http_status |
| `sensors` | `industrial_vision_camera_list` | `GET /v1/industrial/vision/cameras` | read | — | http_status |
| `sensors` | `industrial_vision_camera_program_list` | `GET /v1/industrial/vision/cameras/{camera_id}/programs` | read | — | http_status |
| `sensors` | `industrial_vision_camera_run_list` | `GET /v1/industrial/vision/runs/{camera_id}` | read | — | http_status |
| `sensors` | `industrial_vision_run_get` | `GET /v1/industrial/vision/runs/{camera_id}/{program_id}/{started_at_ms}` | read | — | http_status |
| `sensors` | `industrial_vision_run_latest` | `GET /v1/industrial/vision/run/camera/{camera_id}` | read | — | http_status |
| `sensors` | `industrial_vision_run_list` | `GET /v1/industrial/vision/runs` | read | — | http_status |
| `sensors` | `machine_history_get` | `POST /v1/machines/history` | read | — | http_status |
| `sensors` | `machine_list` | `POST /v1/machines/list` | read | — | http_status |
| `sensors` | `reading_definition_list` | `GET /readings/definitions` | read | cursor_param | http_status |
| `sensors` | `reading_history` | `GET /readings/history` | read | cursor_param | http_status |
| `sensors` | `reading_ingest` | `POST /readings` | write | — | http_status |
| `sensors` | `reading_latest_list` | `GET /readings/latest` | read | cursor_param | http_status |
| `sensors` | `sensor_cargo_get` | `POST /v1/sensors/cargo` | read | — | http_status |
| `sensors` | `sensor_door_get` | `POST /v1/sensors/door` | read | — | http_status |
| `sensors` | `sensor_history_get` | `POST /v1/sensors/history` | read | — | http_status |
| `sensors` | `sensor_humidity_get` | `POST /v1/sensors/humidity` | read | — | http_status |
| `sensors` | `sensor_list` | `POST /v1/sensors/list` | read | — | http_status |
| `sensors` | `sensor_temperature_get` | `POST /v1/sensors/temperature` | read | — | http_status |

Écrites à la main et gardées : `form_submission_changes`, `organization_whoami`, `route_changes`.

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `GET /drivers/qr-codes` | rend le code de connexion d'un chauffeur | réglages |
| `GET /fleet/documents/pdfs/{id}` | rend l'adresse signée d'un fichier | réglages |
| `GET /fleet/drivers/tachograph-files/history` | rend l'adresse signée d'un fichier | réglages |
| `GET /fleet/vehicles/tachograph-files/history` | rend l'adresse signée d'un fichier | réglages |
| `GET /form-submissions/pdf-exports` | rend l'adresse signée d'un fichier | réglages |
| `GET /ifta-detail/csv/{id}` | rend l'adresse signée d'un fichier | réglages |
| `GET /v1/fleet/assets/{asset_id}/locations` | même opération que /v1/fleet/assets/{assetId}/locations | réglages |
| `GET /v1/fleet/assets/{asset_id}/reefer` | même opération que /v1/fleet/assets/{assetId}/reefer | réglages |
| `PATCH /webhooks/{id}` | rend la clé de signature du webhook | réglages |
| `POST /drivers/qr-codes` | rend le code de connexion d'un chauffeur | réglages |
| `POST /fleet/documents/pdfs` | prépare un fichier rendu par une adresse signée | réglages |
| `POST /fleet/drivers` | exige le mot de passe du chauffeur : création dans Samsara | réglages |
| `POST /fleet/drivers/auth-token` | rend un jeton de connexion d'un chauffeur | réglages |
| `POST /form-submissions/pdf-exports` | rend l'adresse signée d'un fichier | réglages |
| `POST /ifta-detail/csv` | prépare un fichier rendu par une adresse signée | réglages |
| `POST /live-shares` | rend un lien public de suivi d'un véhicule | réglages |
| `POST /webhooks` | rend la clé de signature du webhook | réglages |

Hors du périmètre retenu (`[scope]` des réglages), par raison :

| Raison | Opérations |
| :--- | ---: |
| version d'essai, que Samsara peut changer sans préavis | 148 |
| ancienne version, remplacée | 11 |
| aperçu, réservé aux organisations invitées | 8 |

## Écarts depuis la génération précédente

Version `0.1.1` (spécification `2026-11-19`) : ajouts ou modifications compatibles.
* Modifiées : `contact_create`, `contact_update`, `driver_update`, `reading_ingest`

## Points à relire

- [x] `auth` : moyens bearer, oauth2_code : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai organization_whoami ; « qui suis-je » organization_whoami
- [x] `cases` : gateway_delete : entrées du cas fixées par les réglages (id) ; industrial_asset_data_output_write : entrées du cas fixées par les réglages (values) ; industrial_asset_update : entrées du cas fixées par les réglages (parent_id) ; maintenance_work_order_create : entrées du cas fixées par les réglages (priority) ; maintenance_work_order_update : entrées du cas fixées par les réglages (priority) ; textes d'exemple remplacés par des textes fictifs ([cases.replace]) : 18
- [x] `core` : règle manquante du Core (signalée au CTO, non ajoutée) : uuid en texte (la règle uuid du Core n'accepte qu'un UUID natif) : remplacé par regex
- [x] `effects` : POST /v1/machines/history : effet read imposé par les réglages ; POST /v1/machines/list : effet read imposé par les réglages ; POST /v1/sensors/cargo : effet read imposé par les réglages ; POST /v1/sensors/door : effet read imposé par les réglages ; POST /v1/sensors/history : effet read imposé par les réglages ; POST /v1/sensors/humidity : effet read imposé par les réglages ; POST /v1/sensors/list : effet read imposé par les réglages ; POST /v1/sensors/temperature : effet read imposé par les réglages
- [x] `i18n` : clés lyxal_i18n connect.samsara.name, connect.samsara.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : PATCH /fleet/drivers/{id} : propriétés du corps non reprises (réglages [inputs.body_omitted]) : currentIdCardCode, password ; address_list.parentTagIds : liste sans explode lue comme un texte à virgules ; address_list.tagIds : liste sans explode lue comme un texte à virgules ; alert_configuration_create.actions[].actionParams.driverAppNotification.inAppNotificationOptions : objet de plus de 4 niveaux, taille sérialisée bornée ; alert_configuration_create.actions[].actionParams.driverAppNotification.pushNotificationOptions : objet de plus de 4 niveaux, taille sérialisée bornée ; alert_configuration_create.actions[].actionParams.recipients[] : objet de plus de 4 niveaux, taille sérialisée bornée ; alert_configuration_create.triggers[].triggerParams.geofenceEntry.location : objet de plus de 4 niveaux, taille sérialisée bornée ; alert_configuration_create.triggers[].triggerParams.geofenceExit.location : objet de plus de 4 niveaux, taille sérialisée bornée ; alert_configuration_create.triggers[].triggerParams.insideGeofence.location : objet de plus de 4 niveaux, taille sérialisée bornée ; alert_configuration_create.triggers[].triggerParams.outsideGeofence.location : objet de plus de 4 niveaux, taille sérialisée bornée ; alert_configuration_create.triggers[].triggerParams.reading.continuousThreshold : objet de plus de 4 niveaux, taille sérialisée bornée ; alert_configuration_create.triggers[].triggerParams.reading.enumThreshold : objet de plus de 4 niveaux, taille sérialisée bornée ; alert_configuration_create.triggers[].triggerParams.routeStopEstimatedArrival.location : objet de plus de 4 niveaux, taille sérialisée bornée ; alert_configuration_create.triggers[].triggerParams.safetyBehavior.behaviorCount : objet de plus de 4 niveaux, taille sérialisée bornée ; alert_configuration_create.triggers[].triggerParams.safetyBehavior.drivers : objet de plus de 4 niveaux, taille sérialisée bornée ; alert_configuration_create.triggers[].triggerParams.safetyBehavior.safetyScore : objet de plus de 4 niveaux, taille sérialisée bornée ; alert_configuration_create.triggers[].triggerParams.trainingAssignmentNearDueDate.assignmentGroups[] : objet de plus de 4 niveaux, taille sérialisée bornée ; alert_configuration_create.triggers[].triggerParams.vehicleFaultCode.specificFaultCodes[] : objet de plus de 4 niveaux, taille sérialisée bornée ; alert_configuration_update.actions[].actionParams.driverAppNotification.inAppNotificationOptions : objet de plus de 4 niveaux, taille sérialisée bornée ; alert_configuration_update.actions[].actionParams.driverAppNotification.pushNotificationOptions : objet de plus de 4 niveaux, taille sérialisée bornée ; alert_configuration_update.actions[].actionParams.recipients[] : objet de plus de 4 niveaux, taille sérialisée bornée ; alert_configuration_update.triggers[].triggerParams.geofenceEntry.location : objet de plus de 4 niveaux, taille sérialisée bornée ; alert_configuration_update.triggers[].triggerParams.geofenceExit.location : objet de plus de 4 niveaux, taille sérialisée bornée ; alert_configuration_update.triggers[].triggerParams.insideGeofence.location : objet de plus de 4 niveaux, taille sérialisée bornée ; alert_configuration_update.triggers[].triggerParams.outsideGeofence.location : objet de plus de 4 niveaux, taille sérialisée bornée ; alert_configuration_update.triggers[].triggerParams.reading.continuousThreshold : objet de plus de 4 niveaux, taille sérialisée bornée ; alert_configuration_update.triggers[].triggerParams.reading.enumThreshold : objet de plus de 4 niveaux, taille sérialisée bornée ; alert_configuration_update.triggers[].triggerParams.routeStopEstimatedArrival.location : objet de plus de 4 niveaux, taille sérialisée bornée ; alert_configuration_update.triggers[].triggerParams.safetyBehavior.behaviorCount : objet de plus de 4 niveaux, taille sérialisée bornée ; alert_configuration_update.triggers[].triggerParams.safetyBehavior.drivers : objet de plus de 4 niveaux, taille sérialisée bornée ; alert_configuration_update.triggers[].triggerParams.safetyBehavior.safetyScore : objet de plus de 4 niveaux, taille sérialisée bornée ; alert_configuration_update.triggers[].triggerParams.trainingAssignmentNearDueDate.assignmentGroups[] : objet de plus de 4 niveaux, taille sérialisée bornée ; alert_configuration_update.triggers[].triggerParams.vehicleFaultCode.specificFaultCodes[] : objet de plus de 4 niveaux, taille sérialisée bornée ; asset_list.externalIds : liste sans explode lue comme un texte à virgules ; asset_list.ids : liste sans explode lue comme un texte à virgules ; asset_location_and_speed_stream.ids : liste sans explode lue comme un texte à virgules ; asset_location_list.ending_before : non repris, contraire au curseur de la pagination ; asset_reefer_list.ending_before : non repris, contraire au curseur de la pagination ; carrier_proposed_assignment_list.driverIds : liste sans explode lue comme un texte à virgules ; coaching_driver_coach_assignment_list.coachIds : liste sans explode lue comme un texte à virgules ; coaching_driver_coach_assignment_list.driverIds : liste sans explode lue comme un texte à virgules ; coaching_session_stream.coachIds : liste sans explode lue comme un texte à virgules ; coaching_session_stream.driverIds : liste sans explode lue comme un texte à virgules ; coaching_session_stream.sessionStatuses : liste sans explode lue comme un texte à virgules ; defect_type_list.ids : liste sans explode lue comme un texte à virgules ; document_create.fields[].value.barcodeValue[] : objet de plus de 4 niveaux, taille sérialisée bornée ; document_create.fields[].value.multipleChoiceValue[] : objet de plus de 4 niveaux, taille sérialisée bornée ; document_create.fields[].value.photoValue[] : objet de plus de 4 niveaux, taille sérialisée bornée ; document_create.fields[].value.scannedDocumentValue[] : objet de plus de 4 niveaux, taille sérialisée bornée ; driver_fuel_energy_report.driverIds : liste sans explode lue comme un texte à virgules ; driver_list.attributeValueIds : liste sans explode lue comme un texte à virgules ; driver_list.attributes : liste sans explode lue comme un texte à virgules ; driver_list.parentTagIds : liste sans explode lue comme un texte à virgules ; driver_list.tagIds : liste sans explode lue comme un texte à virgules ; driver_tachograph_activity_history.driverIds : liste sans explode lue comme un texte à virgules ; driver_tachograph_activity_history.parentTagIds : liste sans explode lue comme un texte à virgules ; driver_tachograph_activity_history.tagIds : liste sans explode lue comme un texte à virgules ; driver_trailer_assignment_list.driverIds : liste sans explode lue comme un texte à virgules ; driver_vehicle_assignment_list.driverIds : liste sans explode lue comme un texte à virgules ; driver_vehicle_assignment_list.vehicleIds : liste sans explode lue comme un texte à virgules ; equipment_list.parentTagIds : liste sans explode lue comme un texte à virgules ; equipment_list.tagIds : liste sans explode lue comme un texte à virgules ; equipment_location_feed.equipmentIds : liste sans explode lue comme un texte à virgules ; equipment_location_feed.parentTagIds : liste sans explode lue comme un texte à virgules ; equipment_location_feed.tagIds : liste sans explode lue comme un texte à virgules ; equipment_location_history.equipmentIds : liste sans explode lue comme un texte à virgules ; equipment_location_history.parentTagIds : liste sans explode lue comme un texte à virgules ; equipment_location_history.tagIds : liste sans explode lue comme un texte à virgules ; equipment_location_list.equipmentIds : liste sans explode lue comme un texte à virgules ; equipment_location_list.parentTagIds : liste sans explode lue comme un texte à virgules ; equipment_location_list.tagIds : liste sans explode lue comme un texte à virgules ; equipment_stat_feed.equipmentIds : liste sans explode lue comme un texte à virgules ; equipment_stat_feed.parentTagIds : liste sans explode lue comme un texte à virgules ; equipment_stat_feed.tagIds : liste sans explode lue comme un texte à virgules ; equipment_stat_feed.types : liste sans explode lue comme un texte à virgules ; equipment_stat_history.equipmentIds : liste sans explode lue comme un texte à virgules ; equipment_stat_history.parentTagIds : liste sans explode lue comme un texte à virgules ; equipment_stat_history.tagIds : liste sans explode lue comme un texte à virgules ; equipment_stat_history.types : liste sans explode lue comme un texte à virgules ; equipment_stat_list.equipmentIds : liste sans explode lue comme un texte à virgules ; equipment_stat_list.parentTagIds : liste sans explode lue comme un texte à virgules ; equipment_stat_list.tagIds : liste sans explode lue comme un texte à virgules ; equipment_stat_list.types : liste sans explode lue comme un texte à virgules ; form_submission_create.fields[].barcodeValue.barcodes[] : objet de plus de 4 niveaux, taille sérialisée bornée ; form_submission_create.fields[].mediaValue.mediaList[] : objet de plus de 4 niveaux, taille sérialisée bornée ; form_submission_create.fields[].tableValue.rows[] : objet de plus de 4 niveaux, taille sérialisée bornée ; form_submission_list.ids : liste sans explode lue comme un texte à virgules ; form_submission_list.include : liste sans explode lue comme un texte à virgules ; form_submission_stream.assignedToRouteStopIds : liste sans explode lue comme un texte à virgules ; form_submission_stream.driverIds : liste sans explode lue comme un texte à virgules ; form_submission_stream.formTemplateIds : liste sans explode lue comme un texte à virgules ; form_submission_stream.include : liste sans explode lue comme un texte à virgules ; form_submission_stream.userIds : liste sans explode lue comme un texte à virgules ; form_submission_update.fields[].barcodeValue.barcodes[] : objet de plus de 4 niveaux, taille sérialisée bornée ; form_submission_update.fields[].mediaValue.mediaList[] : objet de plus de 4 niveaux, taille sérialisée bornée ; form_submission_update.fields[].tableValue.rows[] : objet de plus de 4 niveaux, taille sérialisée bornée ; form_template_list.ids : liste sans explode lue comme un texte à virgules ; gateway_list.models : liste sans explode lue comme un texte à virgules ; hos_clock_list.driverIds : liste sans explode lue comme un texte à virgules ; hos_clock_list.parentTagIds : liste sans explode lue comme un texte à virgules ; hos_clock_list.tagIds : liste sans explode lue comme un texte à virgules ; hos_daily_log_list.driverIds : liste sans explode lue comme un texte à virgules ; hos_log_list.driverIds : liste sans explode lue comme un texte à virgules ; hos_log_list.parentTagIds : liste sans explode lue comme un texte à virgules ; hos_log_list.tagIds : liste sans explode lue comme un texte à virgules ; hos_violation_list.driverIds : liste sans explode lue comme un texte à virgules ; hos_violation_list.types : liste sans explode lue comme un texte à virgules ; idling_event_list.assetIds : liste sans explode lue comme un texte à virgules ; idling_event_list.operatorIds : liste sans explode lue comme un texte à virgules ; idling_event_list.parentTagIds : liste sans explode lue comme un texte à virgules ; idling_event_list.tagIds : liste sans explode lue comme un texte à virgules ; industrial_asset_list.assetIds : liste sans explode lue comme un texte à virgules ; industrial_asset_list.parentTagIds : liste sans explode lue comme un texte à virgules ; industrial_asset_list.tagIds : liste sans explode lue comme un texte à virgules ; industrial_data_input_data_point_feed.assetIds : liste sans explode lue comme un texte à virgules ; industrial_data_input_data_point_feed.dataInputIds : liste sans explode lue comme un texte à virgules ; industrial_data_input_data_point_feed.parentTagIds : liste sans explode lue comme un texte à virgules ; industrial_data_input_data_point_feed.tagIds : liste sans explode lue comme un texte à virgules ; industrial_data_input_data_point_history.assetIds : liste sans explode lue comme un texte à virgules ; industrial_data_input_data_point_history.dataInputIds : liste sans explode lue comme un texte à virgules ; industrial_data_input_data_point_history.parentTagIds : liste sans explode lue comme un texte à virgules ; industrial_data_input_data_point_history.tagIds : liste sans explode lue comme un texte à virgules ; industrial_data_input_data_point_list.assetIds : liste sans explode lue comme un texte à virgules ; industrial_data_input_data_point_list.dataInputIds : liste sans explode lue comme un texte à virgules ; industrial_data_input_data_point_list.parentTagIds : liste sans explode lue comme un texte à virgules ; industrial_data_input_data_point_list.tagIds : liste sans explode lue comme un texte à virgules ; industrial_data_input_list.assetIds : liste sans explode lue comme un texte à virgules ; industrial_data_input_list.parentTagIds : liste sans explode lue comme un texte à virgules ; industrial_data_input_list.tagIds : liste sans explode lue comme un texte à virgules ; issue_list.ids : liste sans explode lue comme un texte à virgules ; issue_list.include : liste sans explode lue comme un texte à virgules ; issue_stream.assetExternalIds : liste sans explode lue comme un texte à virgules ; issue_stream.assetIds : liste sans explode lue comme un texte à virgules ; issue_stream.assignedToRouteStopIds : liste sans explode lue comme un texte à virgules ; issue_stream.include : liste sans explode lue comme un texte à virgules ; issue_stream.status : liste sans explode lue comme un texte à virgules ; live_share_list.ids : liste sans explode lue comme un texte à virgules ; maintenance_purchase_order_create.other_cost.currency : règle currency_code déduite du nom ; maintenance_purchase_order_create.parts[].unitCost.currency : règle currency_code déduite du nom ; maintenance_purchase_order_update.other_cost.currency : règle currency_code déduite du nom ; maintenance_purchase_order_update.parts[].unitCost.currency : règle currency_code déduite du nom ; preferred_station_create.address.country : règle country_code_iso2 déduite du nom ; reading_ingest.data[].value : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; route_create.stops[].orders[].customerProperties[] : objet de plus de 4 niveaux, taille sérialisée bornée ; route_create.stops[].orders[].tasks[] : objet de plus de 4 niveaux, taille sérialisée bornée ; route_get.include : liste sans explode lue comme un texte à virgules ; route_list.include : liste sans explode lue comme un texte à virgules ; route_update.stops[].orders[].customerProperties[] : objet de plus de 4 niveaux, taille sérialisée bornée ; route_update.stops[].orders[].tasks[] : objet de plus de 4 niveaux, taille sérialisée bornée ; safety_event_list.safetyEventIds : liste sans explode lue comme un texte à virgules ; safety_event_stream.assetIds : liste sans explode lue comme un texte à virgules ; safety_event_stream.assignedCoaches : liste sans explode lue comme un texte à virgules ; safety_event_stream.behaviorLabels : liste sans explode lue comme un texte à virgules ; safety_event_stream.driverIds : liste sans explode lue comme un texte à virgules ; safety_event_stream.eventStates : liste sans explode lue comme un texte à virgules ; safety_event_stream.tagIds : liste sans explode lue comme un texte à virgules ; safety_score_driver_list.driverIds : liste sans explode lue comme un texte à virgules ; safety_score_tag_group_get.tagIds : liste sans explode lue comme un texte à virgules ; safety_score_tag_list.tagIds : liste sans explode lue comme un texte à virgules ; safety_score_vehicle_list.vehicleIds : liste sans explode lue comme un texte à virgules ; speeding_interval_stream.assetIds : liste sans explode lue comme un texte à virgules ; speeding_interval_stream.severityLevels : liste sans explode lue comme un texte à virgules ; trailer_assignment_list.ending_before : non repris, contraire au curseur de la pagination ; training_assignment_create.learnerIds : liste sans explode lue comme un texte à virgules ; training_assignment_delete.ids : liste sans explode lue comme un texte à virgules ; training_assignment_stream.categoryIds : liste sans explode lue comme un texte à virgules ; training_assignment_stream.courseIds : liste sans explode lue comme un texte à virgules ; training_assignment_stream.learnerIds : liste sans explode lue comme un texte à virgules ; training_assignment_stream.status : liste sans explode lue comme un texte à virgules ; training_assignment_update.ids : liste sans explode lue comme un texte à virgules ; training_course_list.categoryIds : liste sans explode lue comme un texte à virgules ; training_course_list.courseIds : liste sans explode lue comme un texte à virgules ; training_course_list.status : liste sans explode lue comme un texte à virgules ; trip_stream.ids : liste sans explode lue comme un texte à virgules ; vehicle_location_feed.parentTagIds : liste sans explode lue comme un texte à virgules ; vehicle_location_feed.tagIds : liste sans explode lue comme un texte à virgules ; vehicle_location_feed.vehicleIds : liste sans explode lue comme un texte à virgules ; vehicle_location_history.parentTagIds : liste sans explode lue comme un texte à virgules ; vehicle_location_history.tagIds : liste sans explode lue comme un texte à virgules ; vehicle_location_history.vehicleIds : liste sans explode lue comme un texte à virgules ; vehicle_location_list.parentTagIds : liste sans explode lue comme un texte à virgules ; vehicle_location_list.tagIds : liste sans explode lue comme un texte à virgules ; vehicle_location_list.vehicleIds : liste sans explode lue comme un texte à virgules ; vehicle_location_list_v1.tagIds : liste sans explode lue comme un texte à virgules ; vehicle_location_list_v1.vehicleIds : liste sans explode lue comme un texte à virgules ; vehicle_stat_feed.decorations : liste sans explode lue comme un texte à virgules ; vehicle_stat_feed.parentTagIds : liste sans explode lue comme un texte à virgules ; vehicle_stat_feed.tagIds : liste sans explode lue comme un texte à virgules ; vehicle_stat_feed.types : liste sans explode lue comme un texte à virgules ; vehicle_stat_feed.vehicleIds : liste sans explode lue comme un texte à virgules ; vehicle_stat_history.decorations : liste sans explode lue comme un texte à virgules ; vehicle_stat_history.parentTagIds : liste sans explode lue comme un texte à virgules ; vehicle_stat_history.tagIds : liste sans explode lue comme un texte à virgules ; vehicle_stat_history.types : liste sans explode lue comme un texte à virgules ; vehicle_stat_history.vehicleIds : liste sans explode lue comme un texte à virgules ; vehicle_stat_list.parentTagIds : liste sans explode lue comme un texte à virgules ; vehicle_stat_list.tagIds : liste sans explode lue comme un texte à virgules ; vehicle_stat_list.types : liste sans explode lue comme un texte à virgules ; vehicle_stat_list.vehicleIds : liste sans explode lue comme un texte à virgules ; vendor_location_list.externalIds : liste sans explode lue comme un texte à virgules ; vendor_location_list.ids : liste sans explode lue comme un texte à virgules
- [x] `license` : licence de la spécification : aucune : non recopiée dans le dépôt (empreinte dans coverage.md, relevée en décembre 2026), lue pour les noms, chemins et schémas
- [x] `output` : 3 succès dont la description ne dit pas le contenu, rendus tels quels sauf une page HTML (output.format any) : dispatch_route_delete, driver_duty_status_set, reading_ingest ; driver_safety_score_get : réponse entière (crashCount, driverId, harshAccelCount, harshBrakingCount, harshTurningCount, safetyScore… à côté de harshEvents) ; sensor_cargo_get : réponse entière (groupId à côté de sensors) ; sensor_door_get : réponse entière (groupId à côté de sensors) ; sensor_humidity_get : réponse entière (groupId à côté de sensors) ; sensor_temperature_get : réponse entière (groupId à côté de sensors) ; trailer_assignment_get : réponse entière (id, name à côté de trailerAssignments) ; vehicle_safety_score_get : réponse entière (crashCount, harshAccelCount, harshBrakingCount, harshTurningCount, safetyScore, safetyScoreRank… à côté de harshEvents)
- [x] `pagination` : asset_location_history : liste sans pagination reconnue (none) ; driver_message_list : liste sans pagination reconnue (none) ; form_submission_list : liste sans pagination reconnue (none) ; hos_authentication_log_list : liste sans pagination reconnue (none) ; industrial_vision_run_list : liste sans pagination reconnue (none) ; issue_list : liste sans pagination reconnue (none) ; machine_history_get : liste sans pagination reconnue (none) ; machine_list : liste sans pagination reconnue (none) ; sensor_history_get : liste sans pagination reconnue (none) ; sensor_list : liste sans pagination reconnue (none) ; setting_safety_get : liste sans pagination reconnue (none) ; vehicle_fault_list : liste sans pagination reconnue (none) ; vehicle_trip_list : liste sans pagination reconnue (none)
- [x] `polling` : déclencheurs polling proposés (opération de liste à réponse propre { items, cursor }, CONNECTORS.md §15) : address_list (createdAfterTime); asset_list (updatedAfterTime); driver_list (updatedAfterTime, createdAfterTime); vehicle_list (updatedAfterTime, createdAfterTime)
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 5} (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs secrets retirés des réponses (output.redact) : currentIdCardCode (3), downloadUrl (3), downloadUrlExpiresAtTime (3), liveSharingUrl (8), secretKey (2), url (26), urlExpiresAt (13), urlExpiryTime (2)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : address_delete, alert_configuration_delete, asset_delete, attribute_delete, carrier_proposed_assignment_delete, contact_delete, dispatch_route_delete, document_delete, driver_duty_status_set, driver_qr_code_revoke, driver_vehicle_assignment_delete, gateway_delete, industrial_asset_data_output_write, industrial_asset_delete, live_share_delete, maintenance_part_delete, maintenance_purchase_order_delete, maintenance_warranty_claim_delete, maintenance_warranty_delete, maintenance_work_order_delete, preferred_station_delete, route_delete, setting_compliance_update, tag_delete, trailer_delete, training_assignment_delete, user_delete, vendor_delete, vendor_location_delete, webhook_delete
