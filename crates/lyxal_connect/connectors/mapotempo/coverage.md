# Couverture du connecteur `mapotempo`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : API, version `?` (Swagger 2.0 (converti))
* Empreinte de la spécification : `sha256:4fad7fc66f81a4b9c3806b10e928b02cc8d1de64452ca0a7aa0f421f94d11066`
* Source : https://app.mapotempo.com/api/0.1/swagger_doc
* Licence de la spécification : aucune : non recopiée dans le dépôt (empreinte dans coverage.md, relevée en décembre 2026), lue pour les noms, chemins et schémas
* Version du connecteur : `0.1.0`
* Opérations : 182 générées, 29 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `account` | `customer_get` | `GET /0.1/customers/{id}` | read | — | http_status |
| `account` | `customer_update` | `PUT /0.1/customers/{id}` | write | — | http_status |
| `account` | `deliverable_unit_create` | `POST /0.1/deliverable_units` | write | — | http_status |
| `account` | `deliverable_unit_delete` | `DELETE /0.1/deliverable_units/{id}` | write | — | http_status |
| `account` | `deliverable_unit_delete_many` | `DELETE /0.1/deliverable_units` | write | — | http_status |
| `account` | `deliverable_unit_get` | `GET /0.1/deliverable_units/{id}` | read | — | http_status |
| `account` | `deliverable_unit_list` | `GET /0.1/deliverable_units` | read | — | http_status |
| `account` | `deliverable_unit_update` | `PUT /0.1/deliverable_units/{id}` | write | — | http_status |
| `account` | `layer_list` | `GET /0.1/layers` | read | — | http_status |
| `account` | `tag_create` | `POST /0.1/tags` | write | — | http_status |
| `account` | `tag_delete` | `DELETE /0.1/tags/{id}` | write | — | http_status |
| `account` | `tag_delete_many` | `DELETE /0.1/tags` | write | — | http_status |
| `account` | `tag_get` | `GET /0.1/tags/{id}` | read | — | http_status |
| `account` | `tag_list` | `GET /0.1/tags` | read | — | http_status |
| `account` | `tag_update` | `PUT /0.1/tags/{id}` | write | — | http_status |
| `account` | `tag_visit_list` | `GET /0.1/tags/{id}/visits` | read | — | http_status |
| `account` | `user_get` | `GET /0.1/users/{id}` | read | — | http_status |
| `account` | `user_list` | `GET /0.1/users` | read | — | http_status |
| `account` | `user_update` | `PUT /0.1/users/{id}` | write | — | http_status |
| `destinations` | `connection_create` | `POST /0.1/connections` | write | — | http_status |
| `destinations` | `connection_delete` | `DELETE /0.1/connections/{id}` | write | — | http_status |
| `destinations` | `connection_delete_many` | `DELETE /0.1/connections` | write | — | http_status |
| `destinations` | `destination_create` | `POST /0.1/destinations` | write | — | http_status |
| `destinations` | `destination_delete` | `DELETE /0.1/destinations/{id}` | write | — | http_status |
| `destinations` | `destination_delete_many` | `DELETE /0.1/destinations` | write | — | http_status |
| `destinations` | `destination_geocode` | `GET /0.1/destinations/geocode` | read | — | http_status |
| `destinations` | `destination_geocode_complete` | `GET /0.1/destinations/geocode_complete` | read | — | http_status |
| `destinations` | `destination_geocode_reverse` | `GET /0.1/destinations/reverse` | read | — | http_status |
| `destinations` | `destination_get` | `GET /0.1/destinations/{id}` | read | — | http_status |
| `destinations` | `destination_import` | `PUT /0.1/destinations` | write | — | http_status |
| `destinations` | `destination_list` | `GET /0.1/destinations` | read | — | http_status |
| `destinations` | `destination_nearby_list` | `GET /0.1/destinations_by_time_and_distance` | read | — | http_status |
| `destinations` | `destination_update` | `PUT /0.1/destinations/{id}` | write | — | http_status |
| `destinations` | `relation_connection_list` | `GET /0.1/relations/{id}/connections` | read | — | http_status |
| `destinations` | `relation_delete` | `DELETE /0.1/relations/{id}` | write | — | http_status |
| `destinations` | `relation_delete_many` | `DELETE /0.1/relations` | write | — | http_status |
| `destinations` | `relation_get` | `GET /0.1/relations/{id}` | read | — | http_status |
| `destinations` | `relation_list` | `GET /0.1/relations` | read | — | http_status |
| `destinations` | `relation_visit_list` | `GET /0.1/relations/{id}/visits` | read | — | http_status |
| `destinations` | `visit_create` | `POST /0.1/destinations/{destination_id}/visits` | write | — | http_status |
| `destinations` | `visit_delete` | `DELETE /0.1/destinations/{destination_id}/visits/{id}` | write | — | http_status |
| `destinations` | `visit_delete_many` | `DELETE /0.1/visits` | write | — | http_status |
| `destinations` | `visit_get` | `GET /0.1/destinations/{destination_id}/visits/{id}` | read | — | http_status |
| `destinations` | `visit_import` | `PUT /0.1/visits/import` | write | — | http_status |
| `destinations` | `visit_list` | `GET /0.1/destinations/{destination_id}/visits` | read | — | http_status |
| `destinations` | `visit_list_all` | `GET /0.1/visits` | read | — | http_status |
| `destinations` | `visit_route_list` | `GET /0.1/destinations/{destination_id}/visits/{id}/routes` | read | — | http_status |
| `destinations` | `visit_route_suggest` | `GET /0.1/destinations/{destination_id}/visits/{id}/suggest_routes` | read | — | http_status |
| `destinations` | `visit_search` | `GET /0.1/visits/search` | read | offset_limit | http_status |
| `destinations` | `visit_stop_list` | `GET /0.1/destinations/{destination_id}/visits/{id}/stops` | read | — | http_status |
| `destinations` | `visit_update` | `PUT /0.1/destinations/{destination_id}/visits/{id}` | write | — | http_status |
| `destinations` | `visit_update_many` | `PUT /0.1/visits` | write | — | http_status |
| `devices` | `alyacom_planning_send` | `POST /0.1/devices/alyacom/send_multiple` | write | — | http_status |
| `devices` | `device_credentials_check` | `GET /0.1/devices/{device}/auth/{customer_id}` | read | — | http_status |
| `devices` | `device_demo_planning_clear` | `DELETE /0.1/devices/device_demo/clear_multiple` | write | — | http_status |
| `devices` | `device_demo_planning_send` | `POST /0.1/devices/device_demo/send_multiple` | write | — | http_status |
| `devices` | `device_demo_route_clear` | `DELETE /0.1/devices/device_demo/clear` | write | — | http_status |
| `devices` | `device_route_send` | `POST /0.1/devices/{device}/send` | write | — | http_status |
| `devices` | `fleet_device_list` | `GET /0.1/devices/fleet/devices` | read | — | http_status |
| `devices` | `fleet_form_list` | `GET /0.1/devices/fleet/reporting/forms` | read | — | http_status |
| `devices` | `fleet_planning_send` | `POST /0.1/devices/fleet/send_multiple` | write | — | http_status |
| `devices` | `fleet_public_form_list` | `GET /0.1/devices/fleet/reporting/public_forms` | read | — | http_status |
| `devices` | `fleet_report_list` | `GET /0.1/devices/fleet/reporting` | read | — | http_status |
| `devices` | `fleet_route_clear` | `DELETE /0.1/devices/fleet/clear` | write | — | http_status |
| `devices` | `fleet_route_list` | `GET /0.1/devices/fleet/fetch_routes` | read | — | http_status |
| `devices` | `fleet_vehicles_import` | `PATCH /0.1/devices/fleet/sync` | write | — | http_status |
| `devices` | `masternaut_planning_send` | `POST /0.1/devices/masternaut/send_multiple` | write | — | http_status |
| `devices` | `notico_planning_clear` | `DELETE /0.1/devices/notico/clear_multiple` | write | — | http_status |
| `devices` | `notico_planning_send` | `POST /0.1/devices/notico/send_multiple` | write | — | http_status |
| `devices` | `notico_route_clear` | `DELETE /0.1/devices/notico/clear` | write | — | http_status |
| `devices` | `orange_device_list` | `GET /0.1/devices/orange/devices` | read | — | http_status |
| `devices` | `orange_planning_clear` | `DELETE /0.1/devices/orange/clear_multiple` | write | — | http_status |
| `devices` | `orange_planning_send` | `POST /0.1/devices/orange/send_multiple` | write | — | http_status |
| `devices` | `orange_route_clear` | `DELETE /0.1/devices/orange/clear` | write | — | http_status |
| `devices` | `orange_vehicles_import` | `PATCH /0.1/devices/orange/sync` | write | — | http_status |
| `devices` | `praxedo_planning_clear` | `DELETE /0.1/devices/praxedo/clear_multiple` | write | — | http_status |
| `devices` | `praxedo_planning_send` | `POST /0.1/devices/praxedo/send_multiple` | write | — | http_status |
| `devices` | `praxedo_route_clear` | `DELETE /0.1/devices/praxedo/clear` | write | — | http_status |
| `devices` | `sopac_device_list` | `GET /0.1/devices/sopac/devices` | read | — | http_status |
| `devices` | `stg_device_list` | `GET /0.1/devices/stg/devices` | read | — | http_status |
| `devices` | `suivi_de_flotte_device_list` | `GET /0.1/devices/suivi_de_flotte/devices` | read | — | http_status |
| `devices` | `teksat_device_list` | `GET /0.1/devices/teksat/devices` | read | — | http_status |
| `devices` | `teksat_planning_clear` | `DELETE /0.1/devices/teksat/clear_multiple` | write | — | http_status |
| `devices` | `teksat_planning_send` | `POST /0.1/devices/teksat/send_multiple` | write | — | http_status |
| `devices` | `teksat_route_clear` | `DELETE /0.1/devices/teksat/clear` | write | — | http_status |
| `devices` | `teksat_vehicles_import` | `PATCH /0.1/devices/teksat/sync` | write | — | http_status |
| `devices` | `tomtom_device_list` | `GET /0.1/devices/tomtom/devices` | read | — | http_status |
| `devices` | `tomtom_planning_clear` | `DELETE /0.1/devices/tomtom/clear_multiple` | write | — | http_status |
| `devices` | `tomtom_planning_send` | `POST /0.1/devices/tomtom/send_multiple` | write | — | http_status |
| `devices` | `tomtom_route_clear` | `DELETE /0.1/devices/tomtom/clear` | write | — | http_status |
| `devices` | `tomtom_vehicles_import` | `PATCH /0.1/devices/tomtom/sync` | write | — | http_status |
| `plannings` | `job_cancel` | `DELETE /0.1/jobs/{id}` | write | — | http_status |
| `plannings` | `job_get` | `GET /0.1/jobs/{id}` | read | — | http_status |
| `plannings` | `job_list` | `GET /0.1/jobs` | read | — | http_status |
| `plannings` | `order_array_assign` | `PATCH /0.1/order_arrays/{id}` | write | — | http_status |
| `plannings` | `order_update` | `PUT /0.1/order_arrays/{order_array_id}/orders/{id}` | write | — | http_status |
| `plannings` | `planning_activation_set` | `PATCH /0.1/plannings/{id}/active/{active}` | write | — | http_status |
| `plannings` | `planning_create` | `POST /0.1/plannings` | write | — | http_status |
| `plannings` | `planning_delete` | `DELETE /0.1/plannings/{id}` | write | — | http_status |
| `plannings` | `planning_delete_many` | `DELETE /0.1/plannings` | write | — | http_status |
| `plannings` | `planning_duplicate` | `PATCH /0.1/plannings/{id}/duplicate` | write | — | http_status |
| `plannings` | `planning_get` | `GET /0.1/plannings/{id}` | read | — | http_status |
| `plannings` | `planning_get_by_route` | `GET /0.1/plannings/by_route/{id}` | read | — | http_status |
| `plannings` | `planning_list` | `GET /0.1/plannings` | read | — | http_status |
| `plannings` | `planning_optimize` | `PATCH /0.1/plannings/{id}/optimize` | write | — | http_status |
| `plannings` | `planning_orders_apply` | `PATCH /0.1/plannings/{id}/order_array` | write | — | http_status |
| `plannings` | `planning_refresh` | `PATCH /0.1/plannings/{id}/refresh` | write | — | http_status |
| `plannings` | `planning_sms_send` | `PATCH /0.1/plannings/{id}/send_sms` | write | — | http_status |
| `plannings` | `planning_stops_insert` | `PATCH /0.1/plannings/{id}/automatic_insert` | write | — | http_status |
| `plannings` | `planning_stops_status_refresh` | `PATCH /0.1/plannings/{id}/update_stops_status` | write | — | http_status |
| `plannings` | `planning_update` | `PUT /0.1/plannings/{id}` | write | — | http_status |
| `plannings` | `planning_vehicles_switch` | `PATCH /0.1/plannings/{id}/switch` | write | — | http_status |
| `plannings` | `planning_zonings_apply` | `PATCH /0.1/plannings/{id}/apply_zonings` | write | — | http_status |
| `plannings` | `planning_zoom_set` | `PUT /0.1/zooms` | write | — | http_status |
| `plannings` | `route_activation_set` | `PATCH /0.1/plannings/{planning_id}/routes/{id}/active/{active}` | write | — | http_status |
| `plannings` | `route_get` | `GET /0.1/plannings/{planning_id}/routes/{id}` | read | — | http_status |
| `plannings` | `route_get_by_vehicle` | `GET /0.1/plannings/{planning_id}/routes_by_vehicle/{id}` | read | — | http_status |
| `plannings` | `route_list` | `GET /0.1/plannings/{planning_id}/routes` | read | — | http_status |
| `plannings` | `route_optimize` | `PATCH /0.1/plannings/{planning_id}/routes/{id}/optimize` | write | — | http_status |
| `plannings` | `route_reverse` | `PATCH /0.1/plannings/{planning_id}/routes/{id}/reverse_order` | write | — | http_status |
| `plannings` | `route_sms_send` | `PATCH /0.1/plannings/{planning_id}/routes/{id}/send_sms` | write | — | http_status |
| `plannings` | `route_update` | `PUT /0.1/plannings/{planning_id}/routes/{id}` | write | — | http_status |
| `plannings` | `route_visits_move` | `PATCH /0.1/plannings/{planning_id}/routes/{id}/visits/moves` | write | — | http_status |
| `plannings` | `stop_get` | `GET /0.1/plannings/{planning_id}/routes/{route_id}/stops/{id}` | read | — | http_status |
| `plannings` | `stop_move` | `PATCH /0.1/plannings/{planning_id}/routes/{route_id}/stops/{id}/move/{index}` | write | — | http_status |
| `plannings` | `stop_update` | `PUT /0.1/plannings/{planning_id}/routes/{route_id}/stops/{id}` | write | — | http_status |
| `stores` | `address_geocode` | `GET /0.1/geocoder/search` | read | — | http_status |
| `stores` | `store_create` | `POST /0.1/stores` | write | — | http_status |
| `stores` | `store_delete` | `DELETE /0.1/stores/{id}` | write | — | http_status |
| `stores` | `store_delete_many` | `DELETE /0.1/stores` | write | — | http_status |
| `stores` | `store_geocode` | `GET /0.1/stores/geocode` | read | — | http_status |
| `stores` | `store_geocode_complete` | `GET /0.1/stores/geocode_complete` | read | — | http_status |
| `stores` | `store_geocode_reverse` | `GET /0.1/stores/reverse` | read | — | http_status |
| `stores` | `store_get` | `GET /0.1/stores/{id}` | read | — | http_status |
| `stores` | `store_import` | `PUT /0.1/stores` | write | — | http_status |
| `stores` | `store_list` | `GET /0.1/stores` | read | — | http_status |
| `stores` | `store_nearby_list` | `GET /0.1/stores_by_distance` | read | — | http_status |
| `stores` | `store_update` | `PUT /0.1/stores/{id}` | write | — | http_status |
| `vehicles` | `router_list` | `GET /0.1/routers` | read | — | http_status |
| `vehicles` | `vehicle_deliverable_unit_list` | `GET /0.1/vehicles/{id}/deliverable_units` | read | — | http_status |
| `vehicles` | `vehicle_get` | `GET /0.1/vehicles/{id}` | read | — | http_status |
| `vehicles` | `vehicle_list` | `GET /0.1/vehicles` | read | — | http_status |
| `vehicles` | `vehicle_position_list` | `GET /0.1/vehicles/current_position` | read | — | http_status |
| `vehicles` | `vehicle_temperature_list` | `GET /0.1/vehicles/temperature` | read | — | http_status |
| `vehicles` | `vehicle_update` | `PUT /0.1/vehicles/{id}` | write | — | http_status |
| `vehicles` | `vehicle_usage_get` | `GET /0.1/vehicle_usage_sets/{vehicle_usage_set_id}/vehicle_usages/{id}` | read | — | http_status |
| `vehicles` | `vehicle_usage_list` | `GET /0.1/vehicle_usage_sets/{vehicle_usage_set_id}/vehicle_usages` | read | — | http_status |
| `vehicles` | `vehicle_usage_set_create` | `POST /0.1/vehicle_usage_sets` | write | — | http_status |
| `vehicles` | `vehicle_usage_set_delete` | `DELETE /0.1/vehicle_usage_sets/{id}` | write | — | http_status |
| `vehicles` | `vehicle_usage_set_delete_many` | `DELETE /0.1/vehicle_usage_sets` | write | — | http_status |
| `vehicles` | `vehicle_usage_set_get` | `GET /0.1/vehicle_usage_sets/{id}` | read | — | http_status |
| `vehicles` | `vehicle_usage_set_import` | `PUT /0.1/vehicle_usage_sets` | write | — | http_status |
| `vehicles` | `vehicle_usage_set_list` | `GET /0.1/vehicle_usage_sets` | read | — | http_status |
| `vehicles` | `vehicle_usage_set_update` | `PUT /0.1/vehicle_usage_sets/{id}` | write | — | http_status |
| `vehicles` | `vehicle_usage_update` | `PUT /0.1/vehicle_usage_sets/{vehicle_usage_set_id}/vehicle_usages/{id}` | write | — | http_status |
| `zonings` | `administrative_area_list` | `GET /0.1/zonings/administrative_level` | read | — | http_status |
| `zonings` | `isochrone_get` | `GET /0.1/zonings/isochrone` | read | — | http_status |
| `zonings` | `isodistance_get` | `GET /0.1/zonings/isodistance` | read | — | http_status |
| `zonings` | `zone_create` | `POST /0.1/zonings/{id}/zones` | write | — | http_status |
| `zonings` | `zone_delete` | `DELETE /0.1/zonings/{id}/zones/{zone_id}` | write | — | http_status |
| `zonings` | `zone_delete_many` | `DELETE /0.1/zonings/{id}/zones` | write | — | http_status |
| `zonings` | `zone_destination_list` | `GET /0.1/zonings/{id}/zones/{zone_id}/destinations` | read | — | http_status |
| `zonings` | `zone_get` | `GET /0.1/zonings/{id}/zones/{zone_id}` | read | — | http_status |
| `zonings` | `zone_get_by_point` | `GET /0.1/zonings/{id}/polygon_by_point` | read | — | http_status |
| `zonings` | `zone_isochrone_generate` | `PATCH /0.1/zonings/{id}/vehicle_usage/{vehicle_usage_id}/isochrone` | write | — | http_status |
| `zonings` | `zone_isodistance_generate` | `PATCH /0.1/zonings/{id}/vehicle_usage/{vehicle_usage_id}/isodistance` | write | — | http_status |
| `zonings` | `zone_list` | `GET /0.1/zonings/{id}/zones` | read | — | http_status |
| `zonings` | `zone_update` | `PUT /0.1/zonings/{id}/zones/{zone_id}` | write | — | http_status |
| `zonings` | `zoning_administrative_generate` | `PATCH /0.1/zonings/{id}/administrative_level` | write | — | http_status |
| `zonings` | `zoning_automatic_generate` | `PATCH /0.1/zonings/{id}/automatic` | write | — | http_status |
| `zonings` | `zoning_create` | `POST /0.1/zonings` | write | — | http_status |
| `zonings` | `zoning_delete` | `DELETE /0.1/zonings/{id}` | write | — | http_status |
| `zonings` | `zoning_delete_many` | `DELETE /0.1/zonings` | write | — | http_status |
| `zonings` | `zoning_destination_list` | `GET /0.1/zonings/{id}/destinations` | read | — | http_status |
| `zonings` | `zoning_get` | `GET /0.1/zonings/{id}` | read | — | http_status |
| `zonings` | `zoning_import` | `PUT /0.1/zonings` | write | — | http_status |
| `zonings` | `zoning_isochrone_generate` | `PATCH /0.1/zonings/{id}/isochrone` | write | — | http_status |
| `zonings` | `zoning_isodistance_generate` | `PATCH /0.1/zonings/{id}/isodistance` | write | — | http_status |
| `zonings` | `zoning_list` | `GET /0.1/zonings` | read | — | http_status |
| `zonings` | `zoning_planning_generate` | `PATCH /0.1/zonings/{id}/from_planning/{planning_id}` | write | — | http_status |
| `zonings` | `zoning_update` | `PUT /0.1/zonings/{id}` | write | — | http_status |
| `zonings` | `zoning_zones_merge` | `PATCH /0.1/zonings/{id}/merge_zones` | write | — | http_status |

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `DELETE /0.1/customers` | réservée à la clé d'un administrateur de plateforme (revendeur), que ne possède pas une entreprise cliente | réglages |
| `DELETE /0.1/customers/{id}` | réservée à la clé d'un administrateur de plateforme (revendeur), que ne possède pas une entreprise cliente | réglages |
| `DELETE /0.1/devices/fleet/clear_multiple` | liste d'objets en paramètres de requête, non reprise | réglages |
| `DELETE /0.1/users` | réservée à la clé d'un administrateur de plateforme (revendeur), que ne possède pas une entreprise cliente | réglages |
| `DELETE /0.1/users/{id}` | réservée à la clé d'un administrateur de plateforme (revendeur), que ne possède pas une entreprise cliente | réglages |
| `DELETE /0.1/vehicles` | réservée à la clé d'un administrateur de plateforme (revendeur), que ne possède pas une entreprise cliente | réglages |
| `DELETE /0.1/vehicles/{id}` | réservée à la clé d'un administrateur de plateforme (revendeur), que ne possède pas une entreprise cliente | réglages |
| `DELETE /0.1/webhook_endpoints/{id}` | réservée à la clé d'un administrateur de plateforme (revendeur), que ne possède pas une entreprise cliente | réglages |
| `DELETE /0.1/webhook_endpoints/{webhook_endpoint_id}/webhook_events` | réservée à la clé d'un administrateur de plateforme (revendeur), que ne possède pas une entreprise cliente | réglages |
| `GET /0.1/customers` | réservée à la clé d'un administrateur de plateforme (revendeur), que ne possède pas une entreprise cliente | réglages |
| `GET /0.1/customers/search` | réservée à la clé d'un administrateur de plateforme (revendeur), que ne possède pas une entreprise cliente | réglages |
| `GET /0.1/customers/{id}/users` | réservée à la clé d'un administrateur de plateforme (revendeur), que ne possède pas une entreprise cliente | réglages |
| `GET /0.1/ftp_imports/{id}` | import depuis un serveur FTP configuré par l'éditeur | réglages |
| `GET /0.1/profiles` | réservée à la clé d'un administrateur de plateforme (revendeur), que ne possède pas une entreprise cliente | réglages |
| `GET /0.1/profiles/{id}/layers` | réservée à la clé d'un administrateur de plateforme (revendeur), que ne possède pas une entreprise cliente | réglages |
| `GET /0.1/profiles/{id}/routers` | réservée à la clé d'un administrateur de plateforme (revendeur), que ne possède pas une entreprise cliente | réglages |
| `GET /0.1/webhook_endpoints` | réservée à la clé d'un administrateur de plateforme (revendeur), que ne possède pas une entreprise cliente | réglages |
| `GET /0.1/webhook_endpoints/{id}` | réservée à la clé d'un administrateur de plateforme (revendeur), que ne possède pas une entreprise cliente | réglages |
| `PATCH /0.1/customers/{id}/duplicate` | réservée à la clé d'un administrateur de plateforme (revendeur), que ne possède pas une entreprise cliente | réglages |
| `PATCH /0.1/devices/fleet/create_company` | réservée à la clé d'un administrateur de plateforme (revendeur), que ne possède pas une entreprise cliente | réglages |
| `PATCH /0.1/devices/fleet/create_or_update_drivers` | réservée à la clé d'un administrateur de plateforme (revendeur), que ne possède pas une entreprise cliente | réglages |
| `PATCH /0.1/devices/fleet/update_company` | réservée à la clé d'un administrateur de plateforme (revendeur), que ne possède pas une entreprise cliente | réglages |
| `POST /0.1/customers` | réservée à la clé d'un administrateur de plateforme (revendeur), que ne possède pas une entreprise cliente | réglages |
| `POST /0.1/destinations_v2` | attend une adresse de fichier signée et une adresse de rappel | réglages |
| `POST /0.1/ftp_imports` | import depuis un serveur FTP configuré par l'éditeur | réglages |
| `POST /0.1/users` | réservée à la clé d'un administrateur de plateforme (revendeur), que ne possède pas une entreprise cliente | réglages |
| `POST /0.1/vehicles` | réservée à la clé d'un administrateur de plateforme (revendeur), que ne possède pas une entreprise cliente | réglages |
| `POST /0.1/webhook_endpoints` | réservée à la clé d'un administrateur de plateforme (revendeur), que ne possède pas une entreprise cliente | réglages |
| `POST /0.1/webhook_endpoints/{webhook_endpoint_id}/webhook_events` | réservée à la clé d'un administrateur de plateforme (revendeur), que ne possède pas une entreprise cliente | réglages |

## Écarts depuis la génération précédente

Version `0.1.1` (spécification `?`) : ajouts ou modifications compatibles.
* Modifiées : `visit_search`

## Points à relire

- [x] `auth` : moyens bearer : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai store_list ; « qui suis-je » absent
- [x] `cases` : destination_create : entrées du cas fixées par les réglages (city, country, name, postalcode, street, visits) ; destination_import : entrées du cas fixées par les réglages (destinations, planning, replace) ; visit_update : entrées du cas fixées par les réglages (destination_id, duration, id, quantities)
- [x] `i18n` : clés lyxal_i18n connect.mapotempo.name, connect.mapotempo.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : PUT /0.1/users/{id} : propriétés du corps non reprises (réglages [inputs.body_omitted]) : api_key ; destination_create.country_code : règle country_code_iso2 déduite du nom ; destination_create.phone_number : règle phone déduite du nom ; destination_import.destinations[].country_code : règle country_code_iso2 déduite du nom ; destination_import.destinations[].phone_number : règle phone déduite du nom ; destination_import.destinations[].visits[].quantities[] : objet de plus de 4 niveaux, taille sérialisée bornée ; destination_import.destinations[].visits[].relations[] : objet de plus de 4 niveaux, taille sérialisée bornée ; destination_import.destinations[].visits[].tags[] : objet de plus de 4 niveaux, taille sérialisée bornée ; destination_update.country_code : règle country_code_iso2 déduite du nom ; destination_update.phone_number : règle phone déduite du nom ; vehicle_update.phone_number : règle phone déduite du nom ; visit_import.visits[].destination.country_code : règle country_code_iso2 déduite du nom ; visit_import.visits[].destination.phone_number : règle phone déduite du nom ; zoning_import.zonings[].features[].features[] : objet de plus de 4 niveaux, taille sérialisée bornée
- [x] `license` : licence de la spécification : aucune : non recopiée dans le dépôt (empreinte dans coverage.md, relevée en décembre 2026), lue pour les noms, chemins et schémas
- [x] `output` : 6 succès dont la description ne dit pas le contenu, rendus tels quels sauf une page HTML (output.format any) : address_geocode, fleet_route_list, planning_sms_send, planning_zoom_set, route_sms_send, store_geocode_complete ; isochrone_get : réponse entière (custom_attributes, id, name, ref à côté de zones) ; isodistance_get : réponse entière (custom_attributes, id, name, ref à côté de zones) ; zone_destination_list : réponse entière (id, name, polygon, speed_multiplicator, speed_multiplier, vehicle_id à côté de destinations) ; zoning_destination_list : réponse entière (custom_attributes, id, name, ref à côté de zones)
- [x] `pagination` : 1 listes sans maximum connu de taille de page, terminées sur une page vide : visit_search ; administrative_area_list : liste sans pagination reconnue (none)
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 2} (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs secrets retirés des réponses (output.redact) : api_key (3)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : connection_delete, connection_delete_many, deliverable_unit_delete, deliverable_unit_delete_many, destination_delete, destination_delete_many, device_demo_planning_clear, device_demo_route_clear, fleet_route_clear, job_cancel, notico_planning_clear, notico_route_clear, orange_planning_clear, orange_route_clear, planning_delete, planning_delete_many, praxedo_planning_clear, praxedo_route_clear, relation_delete, relation_delete_many, store_delete, store_delete_many, tag_delete, tag_delete_many, teksat_planning_clear, teksat_route_clear, tomtom_planning_clear, tomtom_route_clear, vehicle_usage_set_delete, vehicle_usage_set_delete_many, visit_delete, visit_delete_many, zone_delete, zone_delete_many, zoning_delete, zoning_delete_many
