# Couverture du connecteur `procore`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Procore Rest API Documentation, version `2.0` (OpenAPI 3.0.0)
* Empreinte de la spécification : `sha256:73e6dd7dd451f954fdd41175bfedf5008a25fefdc7299ae49d0279ccde073d7c`
* Source : https://developers.procore.com/api/v1/resource_groups/full_oas?version=1 (« Procore Rest API Documentation », téléchargée le 2026-12-23, non recopiée)
* Licence de la spécification : aucune licence déclarée par la description : non recopiée dans le dépôt, lue pour les noms, chemins et schémas
* Version du connecteur : `0.1.0`
* Opérations : 574 générées, 2889 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `account` | `me_get` | `GET /rest/v1.0/me` | read | — | http_status |
| `budget` | `budget_detail_filter_list` | `GET /rest/v1.0/budget_detail_filters` | read | — | http_status |
| `budget` | `budget_line_item_create` | `POST /rest/v1.1/budget_line_items` | write | — | http_status |
| `budget` | `budget_line_item_get` | `GET /rest/v1.1/budget_line_items/{id}` | read | — | http_status |
| `budget` | `budget_line_item_sync_create` | `POST /rest/v1.0/budget_line_items/sync` | write | — | http_status |
| `budget` | `budget_line_item_update` | `PATCH /rest/v1.1/budget_line_items/{id}` | write | — | http_status |
| `budget` | `budget_view_budget_detail_column_list` | `GET /rest/v1.0/budget_views/{budget_view_id}/budget_detail_columns` | read | — | http_status |
| `budget` | `budget_view_budget_detail_list` | `POST /rest/v1.0/budget_views/{budget_view_id}/budget_details` | read | — | http_status |
| `budget` | `budget_view_list` | `GET /rest/v1.0/budget_views` | read | link_header | http_status |
| `budget` | `budget_view_snapshot_create` | `POST /rest/v1.0/budget_view_snapshots` | write | — | http_status |
| `budget` | `budget_view_snapshot_list` | `GET /rest/v1.0/budget_view_snapshots` | read | link_header | http_status |
| `budget` | `company_budget_configuration_get` | `GET /rest/v2.0/companies/{company_id}/configurable_budgeting/company_budget_configuration` | read | — | http_status |
| `budget` | `company_budget_configuration_update` | `PATCH /rest/v2.0/companies/{company_id}/configurable_budgeting/company_budget_configuration` | write | — | http_status |
| `budget` | `company_budget_view_get` | `GET /rest/v2.0/companies/{company_id}/budget_views/{budget_view_id}` | read | — | http_status |
| `budget` | `company_budget_view_project_status_snapshot_list` | `GET /rest/v2.0/companies/{company_id}/budget_views/{budget_view_id}/project_status_snapshots` | read | link_header | http_status |
| `budget` | `company_budget_view_project_status_snapshot_summary_get` | `GET /rest/v2.0/companies/{company_id}/budget_views/{budget_view_id}/project_status_snapshots/summary` | read | — | http_status |
| `budget` | `company_financial_period_create` | `POST /rest/v2.0/companies/{company_id}/financial_periods` | write | — | http_status |
| `budget` | `company_financial_period_delete` | `DELETE /rest/v2.0/companies/{company_id}/financial_periods/{group_name}` | write | — | http_status |
| `budget` | `company_financial_period_list` | `GET /rest/v2.0/companies/{company_id}/financial_periods` | read | link_header | http_status |
| `budget` | `company_financial_period_period_update` | `PATCH /rest/v2.0/companies/{company_id}/financial_periods/periods/{id}` | write | — | http_status |
| `budget` | `company_financial_period_update` | `PATCH /rest/v2.0/companies/{company_id}/financial_periods/{group_name}` | write | — | http_status |
| `budget` | `company_financial_period_with_snapshot_list` | `GET /rest/v2.0/companies/{company_id}/financial_periods/with_project_status_snapshots` | read | link_header | http_status |
| `budget` | `company_project_advanced_forecasting_row_create` | `POST /rest/v2.0/companies/{company_id}/projects/{project_id}/advanced_forecastings/rows` | write | — | http_status |
| `budget` | `company_project_advanced_forecasting_row_list` | `GET /rest/v2.0/companies/{company_id}/projects/{project_id}/advanced_forecastings/rows` | read | link_header | http_status |
| `budget` | `company_project_budget_change_adjustment_line_item_list` | `GET /rest/v2.0/companies/{company_id}/projects/{project_id}/budget_changes/adjustment_line_items` | read | link_header | http_status |
| `budget` | `company_project_budget_column_direct_entry_delete` | `DELETE /rest/v2.0/companies/{company_id}/projects/{project_id}/budget_columns/{budget_column_id}/direct_entries/{wbs_code_id}` | write | — | http_status |
| `budget` | `company_project_budget_column_direct_entry_update` | `PUT /rest/v2.0/companies/{company_id}/projects/{project_id}/budget_columns/{budget_column_id}/direct_entries/{wbs_code_id}` | write | — | http_status |
| `budget` | `company_project_budget_column_select_option_delete` | `DELETE /rest/v2.0/companies/{company_id}/projects/{project_id}/budget_columns/{budget_column_id}/select_options/{wbs_code_id}` | write | — | http_status |
| `budget` | `company_project_budget_column_select_option_update` | `PUT /rest/v2.0/companies/{company_id}/projects/{project_id}/budget_columns/{budget_column_id}/select_options/{wbs_code_id}` | write | — | http_status |
| `budget` | `company_project_budget_line_item_delete` | `DELETE /rest/v2.0/companies/{company_id}/projects/{project_id}/budget_line_items/{id}` | write | — | http_status |
| `budget` | `company_project_budget_line_item_list` | `GET /rest/v2.0/companies/{company_id}/projects/{project_id}/budget_line_items` | read | link_header | http_status |
| `budget` | `company_project_budget_note_get` | `GET /rest/v2.0/companies/{company_id}/projects/{project_id}/budget_notes/{wbs_code_id}` | read | — | http_status |
| `budget` | `company_project_budget_note_update` | `POST /rest/v2.0/companies/{company_id}/projects/{project_id}/budget_notes/{wbs_code_id}` | write | — | http_status |
| `budget` | `company_project_budget_view_detail_row_list` | `GET /rest/v2.0/companies/{company_id}/projects/{project_id}/budget_views/{budget_view_id}/detail_rows` | read | link_header | http_status |
| `budget` | `company_project_budget_view_project_status_snapshot_list` | `GET /rest/v2.0/companies/{company_id}/projects/{project_id}/budget_views/{budget_view_id}/project_status_snapshots` | read | link_header | http_status |
| `budget` | `company_project_budget_view_summary_row_list` | `GET /rest/v2.0/companies/{company_id}/projects/{project_id}/budget_views/{budget_view_id}/summary_rows` | read | link_header | http_status |
| `budget` | `company_project_download_direct_entry_import_template_get` | `GET /rest/v2.0/companies/{company_id}/projects/{project_id}/download_direct_entry_import_template` | read | — | http_status |
| `budget` | `company_project_financial_period_open_get` | `GET /rest/v2.0/companies/{company_id}/projects/{project_id}/financial_periods/open` | read | — | http_status |
| `budget` | `company_project_monitored_resource_list` | `GET /rest/v2.0/companies/{company_id}/projects/{project_id}/monitored_resources` | read | link_header | http_status |
| `budget` | `company_project_project_status_snapshot_budget_view_list` | `GET /rest/v2.0/companies/{company_id}/projects/{project_id}/project_status_snapshots/budget_views` | read | link_header | http_status |
| `budget` | `company_project_status_snapshot_budget_view_list` | `GET /rest/v2.0/companies/{company_id}/project_status_snapshots/budget_views` | read | link_header | http_status |
| `budget` | `project_budget_change_create` | `POST /rest/v1.0/projects/{project_id}/budget_changes` | write | — | http_status |
| `budget` | `project_budget_change_delete` | `DELETE /rest/v1.0/projects/{project_id}/budget_changes/{id}` | write | — | http_status |
| `budget` | `project_budget_change_get` | `GET /rest/v1.0/projects/{project_id}/budget_changes/{id}` | read | — | http_status |
| `budget` | `project_budget_change_list` | `GET /rest/v1.0/projects/{project_id}/budget_changes` | read | — | http_status |
| `budget` | `project_budget_change_update` | `PATCH /rest/v1.0/projects/{project_id}/budget_changes/{id}` | write | — | http_status |
| `budget` | `project_budget_get` | `GET /rest/v1.0/projects/{project_id}/budget` | read | — | http_status |
| `budget` | `project_budget_lock_create` | `POST /rest/v1.0/projects/{project_id}/budget/lock` | write | — | http_status |
| `budget` | `project_budget_lock_delete` | `DELETE /rest/v1.0/projects/{project_id}/budget/lock` | write | — | http_status |
| `budget` | `project_budget_modification_get` | `GET /rest/v1.0/projects/{project_id}/budget_modifications/{id}` | read | — | http_status |
| `budget` | `project_budget_modification_list` | `GET /rest/v1.0/projects/{project_id}/budget_modifications` | read | link_header | http_status |
| `budget` | `project_budgeted_production_quantity_create` | `POST /rest/v1.0/projects/{project_id}/budgeted_production_quantities` | write | — | http_status |
| `budget` | `project_budgeted_production_quantity_delete` | `DELETE /rest/v1.0/projects/{project_id}/budgeted_production_quantities/{id}` | write | — | http_status |
| `budget` | `project_budgeted_production_quantity_get` | `GET /rest/v1.0/projects/{project_id}/budgeted_production_quantities/{id}` | read | — | http_status |
| `budget` | `project_budgeted_production_quantity_ids_list` | `GET /rest/v1.0/projects/{project_id}/budgeted_production_quantities/ids` | read | page_number | http_status |
| `budget` | `project_budgeted_production_quantity_list` | `GET /rest/v1.0/projects/{project_id}/budgeted_production_quantities` | read | link_header | http_status |
| `budget` | `project_budgeted_production_quantity_update` | `PATCH /rest/v1.0/projects/{project_id}/budgeted_production_quantities/{id}` | write | — | http_status |
| `budget` | `project_manual_forecast_line_item_create` | `POST /rest/v1.0/projects/{project_id}/manual_forecast_line_items` | write | — | http_status |
| `budget` | `project_manual_forecast_line_item_delete` | `DELETE /rest/v1.0/projects/{project_id}/manual_forecast_line_items/{id}` | write | — | http_status |
| `budget` | `project_manual_forecast_line_item_list` | `GET /rest/v1.0/projects/{project_id}/manual_forecast_line_items` | read | — | http_status |
| `budget` | `project_manual_forecast_line_item_update` | `PATCH /rest/v1.0/projects/{project_id}/manual_forecast_line_items/{id}` | write | — | http_status |
| `budget` | `project_monitoring_resource_create` | `POST /rest/v1.0/projects/{project_id}/monitoring_resources` | write | — | http_status |
| `budget` | `project_monitoring_resource_delete` | `DELETE /rest/v1.0/projects/{project_id}/monitoring_resources/{id}` | write | — | http_status |
| `budget` | `project_monitoring_resource_update` | `PATCH /rest/v1.0/projects/{project_id}/monitoring_resources/{id}` | write | — | http_status |
| `company` | `company_list` | `GET /rest/v1.0/companies` | read | link_header | http_status |
| `company` | `company_program_create` | `POST /rest/v1.0/companies/{company_id}/programs` | write | — | http_status |
| `company` | `company_program_delete` | `DELETE /rest/v1.0/companies/{company_id}/programs/{id}` | write | — | http_status |
| `company` | `company_program_get` | `GET /rest/v1.0/companies/{company_id}/programs/{id}` | read | — | http_status |
| `company` | `company_program_list` | `GET /rest/v1.0/companies/{company_id}/programs` | read | link_header | http_status |
| `company` | `company_program_update` | `PATCH /rest/v1.0/companies/{company_id}/programs/{id}` | write | — | http_status |
| `company` | `company_project_bid_type_create` | `POST /rest/v1.0/companies/{company_id}/project_bid_types` | write | — | http_status |
| `company` | `company_project_bid_type_delete` | `DELETE /rest/v1.0/companies/{company_id}/project_bid_types/{id}` | write | — | http_status |
| `company` | `company_project_bid_type_get` | `GET /rest/v1.0/companies/{company_id}/project_bid_types/{id}` | read | — | http_status |
| `company` | `company_project_bid_type_list` | `GET /rest/v1.0/companies/{company_id}/project_bid_types` | read | link_header | http_status |
| `company` | `company_project_bid_type_update` | `PATCH /rest/v1.0/companies/{company_id}/project_bid_types/{id}` | write | — | http_status |
| `company` | `company_project_owner_type_create` | `POST /rest/v1.0/companies/{company_id}/project_owner_types` | write | — | http_status |
| `company` | `company_project_owner_type_delete` | `DELETE /rest/v1.0/companies/{company_id}/project_owner_types/{id}` | write | — | http_status |
| `company` | `company_project_owner_type_get` | `GET /rest/v1.0/companies/{company_id}/project_owner_types/{id}` | read | — | http_status |
| `company` | `company_project_owner_type_list` | `GET /rest/v1.0/companies/{company_id}/project_owner_types` | read | link_header | http_status |
| `company` | `company_project_owner_type_update` | `PATCH /rest/v1.0/companies/{company_id}/project_owner_types/{id}` | write | — | http_status |
| `company` | `company_project_region_create` | `POST /rest/v1.0/companies/{company_id}/project_regions` | write | — | http_status |
| `company` | `company_project_region_delete` | `DELETE /rest/v1.0/companies/{company_id}/project_regions/{id}` | write | — | http_status |
| `company` | `company_project_region_get` | `GET /rest/v1.0/companies/{company_id}/project_regions/{id}` | read | — | http_status |
| `company` | `company_project_region_list` | `GET /rest/v1.0/companies/{company_id}/project_regions` | read | link_header | http_status |
| `company` | `company_project_region_update` | `PATCH /rest/v1.0/companies/{company_id}/project_regions/{id}` | write | — | http_status |
| `company` | `company_project_stage_create` | `POST /rest/v1.0/companies/{company_id}/project_stages` | write | — | http_status |
| `company` | `company_project_stage_delete` | `DELETE /rest/v1.0/companies/{company_id}/project_stages/{id}` | write | — | http_status |
| `company` | `company_project_stage_get` | `GET /rest/v1.0/companies/{company_id}/project_stages/{id}` | read | — | http_status |
| `company` | `company_project_stage_list` | `GET /rest/v1.0/companies/{company_id}/project_stages` | read | link_header | http_status |
| `company` | `company_project_stage_update` | `PATCH /rest/v1.0/companies/{company_id}/project_stages/{id}` | write | — | http_status |
| `company` | `company_project_type_create` | `POST /rest/v1.0/companies/{company_id}/project_types` | write | — | http_status |
| `company` | `company_project_type_delete` | `DELETE /rest/v1.0/companies/{company_id}/project_types/{id}` | write | — | http_status |
| `company` | `company_project_type_get` | `GET /rest/v1.0/companies/{company_id}/project_types/{id}` | read | — | http_status |
| `company` | `company_project_type_list` | `GET /rest/v1.0/companies/{company_id}/project_types` | read | link_header | http_status |
| `company` | `company_project_type_update` | `PATCH /rest/v1.0/companies/{company_id}/project_types/{id}` | write | — | http_status |
| `company` | `company_trade_create` | `POST /rest/v1.0/companies/{company_id}/trades` | write | — | http_status |
| `company` | `company_trade_get` | `GET /rest/v1.0/companies/{company_id}/trades/{id}` | read | — | http_status |
| `company` | `company_trade_list` | `GET /rest/v1.0/companies/{company_id}/trades` | read | link_header | http_status |
| `company` | `office_create` | `POST /rest/v1.0/offices` | write | — | http_status |
| `company` | `office_delete` | `DELETE /rest/v1.0/offices/{id}` | write | — | http_status |
| `company` | `office_get` | `GET /rest/v1.0/offices/{id}` | read | — | http_status |
| `company` | `office_list` | `GET /rest/v1.0/offices` | read | link_header | http_status |
| `company` | `office_update` | `PATCH /rest/v1.0/offices/{id}` | write | — | http_status |
| `company_directory` | `company_distribution_group_list` | `GET /rest/v1.0/companies/{company_id}/distribution_groups` | read | link_header | http_status |
| `company_directory` | `company_insurance_create` | `POST /rest/v1.0/companies/{company_id}/insurances` | write | — | http_status |
| `company_directory` | `company_insurance_delete` | `DELETE /rest/v1.0/companies/{company_id}/insurances/{id}` | write | — | http_status |
| `company_directory` | `company_insurance_get` | `GET /rest/v1.0/companies/{company_id}/insurances/{id}` | read | — | http_status |
| `company_directory` | `company_insurance_list` | `GET /rest/v1.0/companies/{company_id}/insurances` | read | link_header | http_status |
| `company_directory` | `company_insurance_sync_update` | `PATCH /rest/v1.0/companies/{company_id}/insurances/sync` | write | — | http_status |
| `company_directory` | `company_insurance_update` | `PATCH /rest/v1.0/companies/{company_id}/insurances/{id}` | write | — | http_status |
| `company_directory` | `company_me_get` | `GET /rest/v1.3/companies/{company_id}/me` | read | — | http_status |
| `company_directory` | `company_people_bulk_activate_create` | `POST /rest/v2.0/companies/{company_id}/people/bulk_activate` | write | — | http_status |
| `company_directory` | `company_people_bulk_deactivate_create` | `POST /rest/v2.0/companies/{company_id}/people/bulk_deactivate` | write | — | http_status |
| `company_directory` | `company_permission_template_create` | `POST /rest/v1.0/companies/{company_id}/permission_templates` | write | — | http_status |
| `company_directory` | `company_permission_template_get` | `GET /rest/v1.0/companies/{company_id}/permission_templates/{id}` | read | — | http_status |
| `company_directory` | `company_permission_template_list` | `GET /rest/v1.0/companies/{company_id}/permission_templates` | read | — | http_status |
| `company_directory` | `company_person_create` | `POST /rest/v1.0/companies/{company_id}/people` | write | — | http_status |
| `company_directory` | `company_person_inactive_list` | `GET /rest/v1.0/companies/{company_id}/people/inactive` | read | link_header | http_status |
| `company_directory` | `company_person_list` | `GET /rest/v1.0/companies/{company_id}/people` | read | link_header | http_status |
| `company_directory` | `company_person_update` | `PATCH /rest/v1.0/companies/{company_id}/people/{id}` | write | — | http_status |
| `company_directory` | `company_user_bulk_add_create` | `POST /rest/v2.0/companies/{company_id}/users/bulk_add` | write | — | http_status |
| `company_directory` | `company_user_bulk_remove_create` | `POST /rest/v2.0/companies/{company_id}/users/bulk_remove` | write | — | http_status |
| `company_directory` | `company_user_bulk_remove_project_detail_update` | `PATCH /rest/v2.0/companies/{company_id}/users/bulk_remove_project_details` | write | — | http_status |
| `company_directory` | `company_user_bulk_status_get` | `GET /rest/v2.0/companies/{company_id}/users/bulk/status/{id}` | read | — | http_status |
| `company_directory` | `company_user_bulk_update_project_detail_update` | `PATCH /rest/v2.0/companies/{company_id}/users/bulk_update_project_details` | write | — | http_status |
| `company_directory` | `company_user_create` | `POST /rest/v1.3/companies/{company_id}/users` | write | — | http_status |
| `company_directory` | `company_user_get` | `GET /rest/v1.3/companies/{company_id}/users/{id}` | read | — | http_status |
| `company_directory` | `company_user_inactive_list` | `GET /rest/v1.0/companies/{company_id}/users/inactive` | read | link_header | http_status |
| `company_directory` | `company_user_invite_send` | `PATCH /rest/v1.3/companies/{company_id}/users/{id}/invite` | write | — | http_status |
| `company_directory` | `company_user_list` | `GET /rest/v1.3/companies/{company_id}/users` | read | link_header | http_status |
| `company_directory` | `company_user_reactivate` | `PATCH /rest/v1.0/companies/{company_id}/users/inactive/{id}` | write | — | http_status |
| `company_directory` | `company_user_sync_update` | `PATCH /rest/v1.3/companies/{company_id}/users/sync` | write | — | http_status |
| `company_directory` | `company_user_update` | `PATCH /rest/v1.3/companies/{company_id}/users/{id}` | write | — | http_status |
| `company_directory` | `company_vendor_comment_list` | `GET /rest/v1.0/companies/{company_id}/vendors/{vendor_id}/comments` | read | link_header | http_status |
| `company_directory` | `company_vendor_inactive_list` | `GET /rest/v1.0/companies/{company_id}/vendors/inactive` | read | link_header | http_status |
| `company_directory` | `company_vendor_insurance_create` | `POST /rest/v1.0/companies/{company_id}/vendors/{vendor_id}/insurances` | write | — | http_status |
| `company_directory` | `company_vendor_insurance_delete` | `DELETE /rest/v1.0/companies/{company_id}/vendors/{vendor_id}/insurances/{id}` | write | — | http_status |
| `company_directory` | `company_vendor_insurance_get` | `GET /rest/v1.0/companies/{company_id}/vendors/{vendor_id}/insurances/{id}` | read | — | http_status |
| `company_directory` | `company_vendor_insurance_list` | `GET /rest/v1.0/companies/{company_id}/vendors/{vendor_id}/insurances` | read | link_header | http_status |
| `company_directory` | `company_vendor_insurance_sync_update` | `PATCH /rest/v1.0/companies/{company_id}/vendors/{vendor_id}/insurances/sync` | write | — | http_status |
| `company_directory` | `company_vendor_insurance_update` | `PATCH /rest/v1.0/companies/{company_id}/vendors/{vendor_id}/insurances/{id}` | write | — | http_status |
| `company_directory` | `company_vendor_reactivate` | `PATCH /rest/v1.0/companies/{company_id}/vendors/inactive/{id}` | write | — | http_status |
| `company_directory` | `department_create` | `POST /rest/v1.0/departments` | write | — | http_status |
| `company_directory` | `department_delete` | `DELETE /rest/v1.0/departments/{id}` | write | — | http_status |
| `company_directory` | `department_get` | `GET /rest/v1.0/departments/{id}` | read | — | http_status |
| `company_directory` | `department_list` | `GET /rest/v1.0/departments` | read | link_header | http_status |
| `company_directory` | `department_update` | `PATCH /rest/v1.0/departments/{id}` | write | — | http_status |
| `company_directory` | `insurance_sync_update` | `PATCH /rest/v1.0/insurances/sync` | write | — | http_status |
| `company_directory` | `vendor_business_register_create` | `POST /rest/v1.0/vendors/{id}/business_register` | write | — | http_status |
| `company_directory` | `vendor_business_register_update` | `PATCH /rest/v1.0/vendors/{id}/business_register` | write | — | http_status |
| `company_directory` | `vendor_create` | `POST /rest/v1.0/vendors` | write | — | http_status |
| `company_directory` | `vendor_get` | `GET /rest/v1.0/vendors/{id}` | read | — | http_status |
| `company_directory` | `vendor_list` | `GET /rest/v1.1/vendors` | read | link_header | http_status |
| `company_directory` | `vendor_sync_update` | `PATCH /rest/v1.0/vendors/sync` | write | — | http_status |
| `company_directory` | `vendor_update` | `PATCH /rest/v1.0/vendors/{id}` | write | — | http_status |
| `daily_logs` | `project_accident_log_create` | `POST /rest/v1.0/projects/{project_id}/accident_logs` | write | — | http_status |
| `daily_logs` | `project_accident_log_delete` | `DELETE /rest/v1.0/projects/{project_id}/accident_logs/{id}` | write | — | http_status |
| `daily_logs` | `project_accident_log_get` | `GET /rest/v1.0/projects/{project_id}/accident_logs/{id}` | read | — | http_status |
| `daily_logs` | `project_accident_log_list` | `GET /rest/v1.0/projects/{project_id}/accident_logs` | read | link_header | http_status |
| `daily_logs` | `project_accident_log_update` | `PATCH /rest/v1.0/projects/{project_id}/accident_logs/{id}` | write | — | http_status |
| `daily_logs` | `project_call_log_create` | `POST /rest/v1.0/projects/{project_id}/call_logs` | write | — | http_status |
| `daily_logs` | `project_call_log_delete` | `DELETE /rest/v1.0/projects/{project_id}/call_logs/{id}` | write | — | http_status |
| `daily_logs` | `project_call_log_get` | `GET /rest/v1.0/projects/{project_id}/call_logs/{id}` | read | — | http_status |
| `daily_logs` | `project_call_log_list` | `GET /rest/v1.0/projects/{project_id}/call_logs` | read | link_header | http_status |
| `daily_logs` | `project_call_log_update` | `PATCH /rest/v1.0/projects/{project_id}/call_logs/{id}` | write | — | http_status |
| `daily_logs` | `project_daily_construction_report_log_create` | `POST /rest/v1.0/projects/{project_id}/daily_construction_report_logs` | write | — | http_status |
| `daily_logs` | `project_daily_construction_report_log_delete` | `DELETE /rest/v1.0/projects/{project_id}/daily_construction_report_logs/{id}` | write | — | http_status |
| `daily_logs` | `project_daily_construction_report_log_get` | `GET /rest/v1.0/projects/{project_id}/daily_construction_report_logs/{id}` | read | — | http_status |
| `daily_logs` | `project_daily_construction_report_log_list` | `GET /rest/v1.0/projects/{project_id}/daily_construction_report_logs` | read | link_header | http_status |
| `daily_logs` | `project_daily_construction_report_log_update` | `PATCH /rest/v1.0/projects/{project_id}/daily_construction_report_logs/{id}` | write | — | http_status |
| `daily_logs` | `project_daily_construction_report_log_vendor_option_list` | `GET /rest/v1.0/projects/{project_id}/daily_construction_report_logs/vendor_options` | read | — | http_status |
| `daily_logs` | `project_daily_log_bulk_update` | `PATCH /rest/v1.0/projects/{project_id}/daily_logs/bulk_updates/bulk_update` | write | — | http_status |
| `daily_logs` | `project_daily_log_clone_create` | `POST /rest/v1.0/projects/{project_id}/daily_logs/clones` | write | — | http_status |
| `daily_logs` | `project_daily_log_count_list` | `GET /rest/v1.1/projects/{project_id}/daily_logs/counts` | read | link_header | http_status |
| `daily_logs` | `project_daily_log_delay_log_type_create` | `POST /rest/v1.0/projects/{project_id}/daily_logs/delay_log_types` | write | — | http_status |
| `daily_logs` | `project_daily_log_delay_log_type_list` | `GET /rest/v1.0/projects/{project_id}/daily_logs/delay_log_types` | read | link_header | http_status |
| `daily_logs` | `project_daily_log_delay_log_type_update` | `PATCH /rest/v1.0/projects/{project_id}/daily_logs/delay_log_types/{id}` | write | — | http_status |
| `daily_logs` | `project_daily_log_header_index_get` | `GET /rest/v1.0/projects/{project_id}/daily_log_headers/index` | read | link_header | http_status |
| `daily_logs` | `project_daily_log_header_list` | `GET /rest/v1.0/projects/{project_id}/daily_log_headers` | read | — | http_status |
| `daily_logs` | `project_daily_log_header_update` | `PATCH /rest/v1.0/projects/{project_id}/daily_log_headers` | write | — | http_status |
| `daily_logs` | `project_daily_log_weather_condition_list` | `GET /rest/v1.0/projects/{project_id}/daily_logs/weather_conditions` | read | — | http_status |
| `daily_logs` | `project_daily_log_weather_log_create` | `POST /rest/v1.1/projects/{project_id}/daily_logs/weather_logs` | write | — | http_status |
| `daily_logs` | `project_daily_log_weather_log_delete` | `DELETE /rest/v1.1/projects/{project_id}/daily_logs/weather_logs/{id}` | write | — | http_status |
| `daily_logs` | `project_daily_log_weather_log_get` | `GET /rest/v1.1/projects/{project_id}/daily_logs/weather_logs/{id}` | read | — | http_status |
| `daily_logs` | `project_daily_log_weather_log_list` | `GET /rest/v1.1/projects/{project_id}/daily_logs/weather_logs` | read | page_number | http_status |
| `daily_logs` | `project_daily_log_weather_log_update` | `PATCH /rest/v1.1/projects/{project_id}/daily_logs/weather_logs/{id}` | write | — | http_status |
| `daily_logs` | `project_delay_log_create` | `POST /rest/v1.0/projects/{project_id}/delay_logs` | write | — | http_status |
| `daily_logs` | `project_delay_log_delete` | `DELETE /rest/v1.0/projects/{project_id}/delay_logs/{id}` | write | — | http_status |
| `daily_logs` | `project_delay_log_get` | `GET /rest/v1.0/projects/{project_id}/delay_logs/{id}` | read | — | http_status |
| `daily_logs` | `project_delay_log_list` | `GET /rest/v1.0/projects/{project_id}/delay_logs` | read | link_header | http_status |
| `daily_logs` | `project_delay_log_update` | `PATCH /rest/v1.0/projects/{project_id}/delay_logs/{id}` | write | — | http_status |
| `daily_logs` | `project_delivery_log_create` | `POST /rest/v1.0/projects/{project_id}/delivery_logs` | write | — | http_status |
| `daily_logs` | `project_delivery_log_delete` | `DELETE /rest/v1.0/projects/{project_id}/delivery_logs/{id}` | write | — | http_status |
| `daily_logs` | `project_delivery_log_get` | `GET /rest/v1.0/projects/{project_id}/delivery_logs/{id}` | read | — | http_status |
| `daily_logs` | `project_delivery_log_list` | `GET /rest/v1.0/projects/{project_id}/delivery_logs` | read | link_header | http_status |
| `daily_logs` | `project_delivery_log_update` | `PATCH /rest/v1.0/projects/{project_id}/delivery_logs/{id}` | write | — | http_status |
| `daily_logs` | `project_dumpster_log_create` | `POST /rest/v1.0/projects/{project_id}/dumpster_logs` | write | — | http_status |
| `daily_logs` | `project_dumpster_log_delete` | `DELETE /rest/v1.0/projects/{project_id}/dumpster_logs/{id}` | write | — | http_status |
| `daily_logs` | `project_dumpster_log_get` | `GET /rest/v1.0/projects/{project_id}/dumpster_logs/{id}` | read | — | http_status |
| `daily_logs` | `project_dumpster_log_list` | `GET /rest/v1.0/projects/{project_id}/dumpster_logs` | read | link_header | http_status |
| `daily_logs` | `project_dumpster_log_update` | `PATCH /rest/v1.0/projects/{project_id}/dumpster_logs/{id}` | write | — | http_status |
| `daily_logs` | `project_equipment_log_create` | `POST /rest/v1.0/projects/{project_id}/equipment_logs` | write | — | http_status |
| `daily_logs` | `project_equipment_log_delete` | `DELETE /rest/v1.0/projects/{project_id}/equipment_logs/{id}` | write | — | http_status |
| `daily_logs` | `project_equipment_log_get` | `GET /rest/v1.0/projects/{project_id}/equipment_logs/{id}` | read | — | http_status |
| `daily_logs` | `project_equipment_log_list` | `GET /rest/v1.0/projects/{project_id}/equipment_logs` | read | link_header | http_status |
| `daily_logs` | `project_equipment_log_update` | `PATCH /rest/v1.0/projects/{project_id}/equipment_logs/{id}` | write | — | http_status |
| `daily_logs` | `project_inspection_log_create` | `POST /rest/v1.0/projects/{project_id}/inspection_logs` | write | — | http_status |
| `daily_logs` | `project_inspection_log_delete` | `DELETE /rest/v1.0/projects/{project_id}/inspection_logs/{id}` | write | — | http_status |
| `daily_logs` | `project_inspection_log_get` | `GET /rest/v1.0/projects/{project_id}/inspection_logs/{id}` | read | — | http_status |
| `daily_logs` | `project_inspection_log_list` | `GET /rest/v1.0/projects/{project_id}/inspection_logs` | read | link_header | http_status |
| `daily_logs` | `project_inspection_log_update` | `PATCH /rest/v1.0/projects/{project_id}/inspection_logs/{id}` | write | — | http_status |
| `daily_logs` | `project_instruction_create` | `POST /rest/v1.0/projects/{project_id}/instructions` | write | — | http_status |
| `daily_logs` | `project_instruction_delete` | `DELETE /rest/v1.0/projects/{project_id}/instructions/{id}` | write | — | http_status |
| `daily_logs` | `project_instruction_get` | `GET /rest/v1.0/projects/{project_id}/instructions/{id}` | read | — | http_status |
| `daily_logs` | `project_instruction_list` | `GET /rest/v1.0/projects/{project_id}/instructions` | read | link_header | http_status |
| `daily_logs` | `project_instruction_type_create` | `POST /rest/v1.0/projects/{project_id}/instruction_types` | write | — | http_status |
| `daily_logs` | `project_instruction_type_delete` | `DELETE /rest/v1.0/projects/{project_id}/instruction_types/{id}` | write | — | http_status |
| `daily_logs` | `project_instruction_type_get` | `GET /rest/v1.0/projects/{project_id}/instruction_types/{id}` | read | — | http_status |
| `daily_logs` | `project_instruction_type_list` | `GET /rest/v1.0/projects/{project_id}/instruction_types` | read | link_header | http_status |
| `daily_logs` | `project_instruction_type_update` | `PATCH /rest/v1.0/projects/{project_id}/instruction_types/{id}` | write | — | http_status |
| `daily_logs` | `project_instruction_update` | `PATCH /rest/v1.0/projects/{project_id}/instructions/{id}` | write | — | http_status |
| `daily_logs` | `project_manpower_log_contact_option_list` | `GET /rest/v1.0/projects/{project_id}/manpower_logs/contact_options` | read | link_header | http_status |
| `daily_logs` | `project_manpower_log_create` | `POST /rest/v1.0/projects/{project_id}/manpower_logs` | write | — | http_status |
| `daily_logs` | `project_manpower_log_daily_total_list` | `GET /rest/v1.0/projects/{project_id}/manpower_logs/daily_totals` | read | — | http_status |
| `daily_logs` | `project_manpower_log_delete` | `DELETE /rest/v1.0/projects/{project_id}/manpower_logs/{id}` | write | — | http_status |
| `daily_logs` | `project_manpower_log_get` | `GET /rest/v1.0/projects/{project_id}/manpower_logs/{id}` | read | — | http_status |
| `daily_logs` | `project_manpower_log_list` | `GET /rest/v1.0/projects/{project_id}/manpower_logs` | read | link_header | http_status |
| `daily_logs` | `project_manpower_log_update` | `PATCH /rest/v1.0/projects/{project_id}/manpower_logs/{id}` | write | — | http_status |
| `daily_logs` | `project_manpower_log_vendor_option_list` | `GET /rest/v1.0/projects/{project_id}/manpower_logs/vendor_options` | read | link_header | http_status |
| `daily_logs` | `project_notes_log_create` | `POST /rest/v1.0/projects/{project_id}/notes_logs` | write | — | http_status |
| `daily_logs` | `project_notes_log_delete` | `DELETE /rest/v1.0/projects/{project_id}/notes_logs/{id}` | write | — | http_status |
| `daily_logs` | `project_notes_log_get` | `GET /rest/v1.0/projects/{project_id}/notes_logs/{id}` | read | — | http_status |
| `daily_logs` | `project_notes_log_list` | `GET /rest/v1.0/projects/{project_id}/notes_logs` | read | link_header | http_status |
| `daily_logs` | `project_notes_log_update` | `PATCH /rest/v1.0/projects/{project_id}/notes_logs/{id}` | write | — | http_status |
| `daily_logs` | `project_plan_revision_log_create` | `POST /rest/v1.0/projects/{project_id}/plan_revision_logs` | write | — | http_status |
| `daily_logs` | `project_plan_revision_log_delete` | `DELETE /rest/v1.0/projects/{project_id}/plan_revision_logs/{id}` | write | — | http_status |
| `daily_logs` | `project_plan_revision_log_get` | `GET /rest/v1.0/projects/{project_id}/plan_revision_logs/{id}` | read | — | http_status |
| `daily_logs` | `project_plan_revision_log_list` | `GET /rest/v1.0/projects/{project_id}/plan_revision_logs` | read | link_header | http_status |
| `daily_logs` | `project_plan_revision_log_update` | `PATCH /rest/v1.0/projects/{project_id}/plan_revision_logs/{id}` | write | — | http_status |
| `daily_logs` | `project_productivity_log_create` | `POST /rest/v1.0/projects/{project_id}/productivity_logs` | write | — | http_status |
| `daily_logs` | `project_productivity_log_delete` | `DELETE /rest/v1.0/projects/{project_id}/productivity_logs/{id}` | write | — | http_status |
| `daily_logs` | `project_productivity_log_get` | `GET /rest/v1.0/projects/{project_id}/productivity_logs/{id}` | read | — | http_status |
| `daily_logs` | `project_productivity_log_list` | `GET /rest/v1.0/projects/{project_id}/productivity_logs` | read | link_header | http_status |
| `daily_logs` | `project_productivity_log_update` | `PATCH /rest/v1.0/projects/{project_id}/productivity_logs/{id}` | write | — | http_status |
| `daily_logs` | `project_quantity_log_create` | `POST /rest/v1.0/projects/{project_id}/quantity_logs` | write | — | http_status |
| `daily_logs` | `project_quantity_log_delete` | `DELETE /rest/v1.0/projects/{project_id}/quantity_logs/{id}` | write | — | http_status |
| `daily_logs` | `project_quantity_log_get` | `GET /rest/v1.0/projects/{project_id}/quantity_logs/{id}` | read | — | http_status |
| `daily_logs` | `project_quantity_log_list` | `GET /rest/v1.0/projects/{project_id}/quantity_logs` | read | link_header | http_status |
| `daily_logs` | `project_quantity_log_update` | `PATCH /rest/v1.0/projects/{project_id}/quantity_logs/{id}` | write | — | http_status |
| `daily_logs` | `project_safety_violation_log_create` | `POST /rest/v1.0/projects/{project_id}/safety_violation_logs` | write | — | http_status |
| `daily_logs` | `project_safety_violation_log_delete` | `DELETE /rest/v1.0/projects/{project_id}/safety_violation_logs/{id}` | write | — | http_status |
| `daily_logs` | `project_safety_violation_log_get` | `GET /rest/v1.0/projects/{project_id}/safety_violation_logs/{id}` | read | — | http_status |
| `daily_logs` | `project_safety_violation_log_list` | `GET /rest/v1.0/projects/{project_id}/safety_violation_logs` | read | link_header | http_status |
| `daily_logs` | `project_safety_violation_log_update` | `PATCH /rest/v1.0/projects/{project_id}/safety_violation_logs/{id}` | write | — | http_status |
| `daily_logs` | `project_visitor_log_create` | `POST /rest/v1.0/projects/{project_id}/visitor_logs` | write | — | http_status |
| `daily_logs` | `project_visitor_log_delete` | `DELETE /rest/v1.0/projects/{project_id}/visitor_logs/{id}` | write | — | http_status |
| `daily_logs` | `project_visitor_log_get` | `GET /rest/v1.0/projects/{project_id}/visitor_logs/{id}` | read | — | http_status |
| `daily_logs` | `project_visitor_log_list` | `GET /rest/v1.0/projects/{project_id}/visitor_logs` | read | link_header | http_status |
| `daily_logs` | `project_visitor_log_update` | `PATCH /rest/v1.0/projects/{project_id}/visitor_logs/{id}` | write | — | http_status |
| `daily_logs` | `project_waste_log_create` | `POST /rest/v1.0/projects/{project_id}/waste_logs` | write | — | http_status |
| `daily_logs` | `project_waste_log_delete` | `DELETE /rest/v1.0/projects/{project_id}/waste_logs/{id}` | write | — | http_status |
| `daily_logs` | `project_waste_log_get` | `GET /rest/v1.0/projects/{project_id}/waste_logs/{id}` | read | — | http_status |
| `daily_logs` | `project_waste_log_list` | `GET /rest/v1.0/projects/{project_id}/waste_logs` | read | link_header | http_status |
| `daily_logs` | `project_waste_log_update` | `PATCH /rest/v1.0/projects/{project_id}/waste_logs/{id}` | write | — | http_status |
| `daily_logs` | `project_work_log_create` | `POST /rest/v1.0/projects/{project_id}/work_logs` | write | — | http_status |
| `daily_logs` | `project_work_log_delete` | `DELETE /rest/v1.0/projects/{project_id}/work_logs/{id}` | write | — | http_status |
| `daily_logs` | `project_work_log_get` | `GET /rest/v1.0/projects/{project_id}/work_logs/{id}` | read | — | http_status |
| `daily_logs` | `project_work_log_list` | `GET /rest/v1.0/projects/{project_id}/work_logs` | read | link_header | http_status |
| `daily_logs` | `project_work_log_update` | `PATCH /rest/v1.0/projects/{project_id}/work_logs/{id}` | write | — | http_status |
| `documents` | `company_document_list` | `GET /rest/v2.0/companies/{company_id}/documents` | read | link_header | http_status |
| `documents` | `company_document_revision_list` | `GET /rest/v2.0/companies/{company_id}/documents/{document_id}/revisions` | read | link_header | http_status |
| `documents` | `company_file_delete` | `DELETE /rest/v1.0/companies/{company_id}/files/{id}` | write | — | http_status |
| `documents` | `company_file_get` | `GET /rest/v1.0/companies/{company_id}/files/{id}` | read | — | http_status |
| `documents` | `company_file_send_email` | `POST /rest/v1.0/companies/{company_id}/files/{id}/send_email` | write | — | http_status |
| `documents` | `company_file_update` | `PATCH /rest/v1.0/companies/{company_id}/files/{id}` | write | — | http_status |
| `documents` | `company_file_version_get` | `GET /rest/v1.0/companies/{company_id}/file_versions/{id}` | read | — | http_status |
| `documents` | `company_folder_blocking_summary_get` | `GET /rest/v2.0/companies/{company_id}/folders/{id}/blocking_summary` | read | — | http_status |
| `documents` | `company_folder_create` | `POST /rest/v1.0/companies/{company_id}/folders` | write | — | http_status |
| `documents` | `company_folder_delete` | `DELETE /rest/v1.0/companies/{company_id}/folders/{id}` | write | — | http_status |
| `documents` | `company_folder_get` | `GET /rest/v2.0/companies/{company_id}/folders/{id}` | read | link_header | http_status |
| `documents` | `company_folder_list` | `GET /rest/v2.0/companies/{company_id}/folders` | read | link_header | http_status |
| `documents` | `company_folder_update` | `PATCH /rest/v1.0/companies/{company_id}/folders/{id}` | write | — | http_status |
| `documents` | `company_pdf_template_config_create` | `POST /rest/v1.0/companies/{company_id}/pdf_template_configs` | write | — | http_status |
| `documents` | `company_pdf_template_config_delete` | `DELETE /rest/v1.0/companies/{company_id}/pdf_template_configs/{id}` | write | — | http_status |
| `documents` | `company_pdf_template_config_get` | `GET /rest/v1.0/companies/{company_id}/pdf_template_configs/{id}` | read | — | http_status |
| `documents` | `company_pdf_template_config_list` | `GET /rest/v1.0/companies/{company_id}/pdf_template_configs` | read | page_number | http_status |
| `documents` | `company_pdf_template_config_update` | `PATCH /rest/v1.0/companies/{company_id}/pdf_template_configs/{id}` | write | — | http_status |
| `documents` | `company_pdf_template_config_update_default_project_update` | `PATCH /rest/v1.0/companies/{company_id}/pdf_template_configs/{id}/update_default_project` | write | — | http_status |
| `documents` | `company_project_document_list` | `GET /rest/v2.0/companies/{company_id}/projects/{project_id}/documents` | read | link_header | http_status |
| `documents` | `company_project_document_revision_list` | `GET /rest/v2.0/companies/{company_id}/projects/{project_id}/documents/{document_id}/revisions` | read | link_header | http_status |
| `documents` | `company_project_folder_blocking_summary_get` | `GET /rest/v2.0/companies/{company_id}/projects/{project_id}/folders/{id}/blocking_summary` | read | — | http_status |
| `documents` | `company_project_folder_get` | `GET /rest/v2.0/companies/{company_id}/projects/{project_id}/folders/{id}` | read | link_header | http_status |
| `documents` | `company_project_folder_list` | `GET /rest/v2.0/companies/{company_id}/projects/{project_id}/folders` | read | link_header | http_status |
| `documents` | `company_project_root_folder_blocking_summary_get` | `GET /rest/v2.0/companies/{company_id}/projects/{project_id}/folders/blocking_summary` | read | — | http_status |
| `documents` | `company_root_folder_blocking_summary_get` | `GET /rest/v2.0/companies/{company_id}/folders/blocking_summary` | read | — | http_status |
| `documents` | `file_create` | `POST /rest/v1.0/files` | write | — | http_status |
| `documents` | `file_delete` | `DELETE /rest/v1.0/files/{id}` | write | — | http_status |
| `documents` | `file_get` | `GET /rest/v1.0/files/{id}` | read | — | http_status |
| `documents` | `file_update` | `PATCH /rest/v1.0/files/{id}` | write | — | http_status |
| `documents` | `file_version_create` | `POST /rest/v1.0/file_versions` | write | — | http_status |
| `documents` | `file_version_get` | `GET /rest/v1.0/file_versions/{id}` | read | — | http_status |
| `documents` | `folder_create` | `POST /rest/v1.0/folders` | write | — | http_status |
| `documents` | `folder_delete` | `DELETE /rest/v1.0/folders/{id}` | write | — | http_status |
| `documents` | `folder_get` | `GET /rest/v1.0/folders/{id}` | read | — | http_status |
| `documents` | `folder_list` | `GET /rest/v1.0/folders` | read | — | http_status |
| `documents` | `folder_update` | `PATCH /rest/v1.0/folders/{id}` | write | — | http_status |
| `documents` | `local_file_get` | `GET /rest/v1.0/local_files/{uuid}` | read | — | http_status |
| `documents` | `project_document_custom_tag_create` | `POST /rest/v1.0/projects/{project_id}/document_custom_tags` | write | — | http_status |
| `documents` | `project_document_custom_tag_delete` | `DELETE /rest/v1.0/projects/{project_id}/document_custom_tags/{id}` | write | — | http_status |
| `documents` | `project_document_custom_tag_list` | `GET /rest/v1.0/projects/{project_id}/document_custom_tags` | read | link_header | http_status |
| `documents` | `project_document_list` | `GET /rest/v2.0/projects/{project_id}/documents` | read | link_header | http_status |
| `drawings` | `drawing_area_drawing_create` | `POST /rest/v1.1/drawing_areas/{drawing_area_id}/drawings` | write | — | http_status |
| `drawings` | `drawing_area_drawing_list` | `GET /rest/v1.1/drawing_areas/{drawing_area_id}/drawings` | read | link_header | http_status |
| `drawings` | `drawing_area_drawing_update` | `PATCH /rest/v1.1/drawing_areas/{drawing_area_id}/drawings/{id}` | write | — | http_status |
| `drawings` | `project_drawing_area_create` | `POST /rest/v1.1/projects/{project_id}/drawing_areas` | write | — | http_status |
| `drawings` | `project_drawing_area_delete` | `DELETE /rest/v1.1/projects/{project_id}/drawing_areas/{id}` | write | — | http_status |
| `drawings` | `project_drawing_area_list` | `GET /rest/v1.1/projects/{project_id}/drawing_areas` | read | link_header | http_status |
| `drawings` | `project_drawing_area_update` | `PATCH /rest/v1.1/projects/{project_id}/drawing_areas/{id}` | write | — | http_status |
| `drawings` | `project_drawing_discipline_list` | `GET /rest/v1.1/projects/{project_id}/drawing_disciplines` | read | link_header | http_status |
| `drawings` | `project_drawing_discipline_update` | `PATCH /rest/v1.1/projects/{project_id}/drawing_disciplines/{id}` | write | — | http_status |
| `drawings` | `project_drawing_revision_drawing_tile_list` | `GET /rest/v1.0/projects/{project_id}/drawing_revisions/{drawing_revision_id}/drawing_tiles` | read | — | http_status |
| `drawings` | `project_drawing_revision_email_send_email` | `POST /rest/v1.0/projects/{project_id}/drawing_revision_emails/{id}/send_email` | write | — | http_status |
| `drawings` | `project_drawing_revision_get` | `GET /rest/v1.0/projects/{project_id}/drawing_revisions/{id}` | read | — | http_status |
| `drawings` | `project_drawing_revision_list` | `GET /rest/v1.0/projects/{project_id}/drawing_revisions` | read | link_header | http_status |
| `drawings` | `project_drawing_revision_publish_create` | `POST /rest/v1.0/projects/{project_id}/drawing_revisions/publish` | write | — | http_status |
| `drawings` | `project_drawing_revision_update` | `PATCH /rest/v1.0/projects/{project_id}/drawing_revisions/{id}` | write | — | http_status |
| `drawings` | `project_drawing_set_create` | `POST /rest/v1.0/projects/{project_id}/drawing_sets` | write | — | http_status |
| `drawings` | `project_drawing_set_delete` | `DELETE /rest/v1.0/projects/{project_id}/drawing_sets/{id}` | write | — | http_status |
| `drawings` | `project_drawing_set_list` | `GET /rest/v1.0/projects/{project_id}/drawing_sets` | read | link_header | http_status |
| `drawings` | `project_drawing_set_update` | `PATCH /rest/v1.0/projects/{project_id}/drawing_sets/{id}` | write | — | http_status |
| `drawings` | `project_drawing_upload_delete` | `DELETE /rest/v1.1/projects/{project_id}/drawing_uploads/{id}` | write | — | http_status |
| `drawings` | `project_drawing_upload_get` | `GET /rest/v1.1/projects/{project_id}/drawing_uploads/{id}` | read | — | http_status |
| `drawings` | `project_drawing_upload_list` | `GET /rest/v1.1/projects/{project_id}/drawing_uploads` | read | link_header | http_status |
| `observations` | `company_observation_template_bulk_update_update` | `PATCH /rest/v1.0/companies/{company_id}/observation_templates/bulk_update` | write | — | http_status |
| `observations` | `company_observation_type_list` | `GET /rest/v1.0/companies/{company_id}/observation_types` | read | link_header | http_status |
| `observations` | `observation_assignee_list` | `GET /rest/v1.0/observations/assignees` | read | link_header | http_status |
| `observations` | `observation_category_configurable_field_set_list` | `GET /rest/v1.0/observations/category_configurable_field_sets` | read | link_header | http_status |
| `observations` | `observation_default_distribution_get` | `GET /rest/v1.0/observations/default_distribution` | read | link_header | http_status |
| `observations` | `observation_item_create` | `POST /rest/v1.0/observations/items` | write | — | http_status |
| `observations` | `observation_item_get` | `GET /rest/v1.0/observations/items/{id}` | read | — | http_status |
| `observations` | `observation_item_list` | `GET /rest/v1.0/observations/items` | read | link_header | http_status |
| `observations` | `observation_item_next_available_number_get` | `GET /rest/v1.0/observations/items/next_available_number` | read | — | http_status |
| `observations` | `observation_item_response_log_create` | `POST /rest/v1.0/observations/items/{item_id}/response_logs` | write | — | http_status |
| `observations` | `observation_item_response_log_list` | `GET /rest/v1.0/observations/items/{item_id}/response_logs` | read | link_header | http_status |
| `observations` | `observation_item_send_email` | `POST /rest/v1.0/observations/items/{id}/send_email` | write | — | http_status |
| `observations` | `observation_item_send_unsent_create` | `POST /rest/v1.0/observations/items/send_unsent` | write | — | http_status |
| `observations` | `observation_item_update` | `PATCH /rest/v1.0/observations/items/{id}` | write | — | http_status |
| `observations` | `observation_potential_distribution_member_list` | `GET /rest/v1.0/observations/potential_distribution_members` | read | link_header | http_status |
| `observations` | `observation_type_list` | `GET /rest/v1.0/observations/types` | read | link_header | http_status |
| `observations` | `project_observation_item_delete` | `DELETE /rest/v1.0/projects/{project_id}/observations/items/{id}` | write | — | http_status |
| `observations` | `project_observation_item_status_list` | `GET /rest/v1.0/projects/{project_id}/observations/items/statuses` | read | — | http_status |
| `observations` | `project_observation_response_log_list` | `GET /rest/v1.0/projects/{project_id}/observations/response_logs` | read | link_header | http_status |
| `observations` | `project_observation_template_bulk_update_update` | `PATCH /rest/v1.0/projects/{project_id}/observation_templates/bulk_update` | write | — | http_status |
| `observations` | `project_observation_type_create` | `POST /rest/v1.0/projects/{project_id}/observation_types` | write | — | http_status |
| `observations` | `project_observation_type_delete` | `DELETE /rest/v1.0/projects/{project_id}/observation_types/{id}` | write | — | http_status |
| `observations` | `project_observation_type_list` | `GET /rest/v1.0/projects/{project_id}/observation_types` | read | link_header | http_status |
| `observations` | `project_observation_type_update` | `PATCH /rest/v1.0/projects/{project_id}/observation_types/{id}` | write | — | http_status |
| `observations` | `project_recycle_bin_observation_item_get` | `GET /rest/v1.0/projects/{project_id}/recycle_bin/observations/items/{id}` | read | — | http_status |
| `observations` | `project_recycle_bin_observation_item_list` | `GET /rest/v1.0/projects/{project_id}/recycle_bin/observations/items` | read | link_header | http_status |
| `observations` | `project_recycle_bin_observation_item_restore_update` | `PATCH /rest/v1.0/projects/{project_id}/recycle_bin/observations/items/{id}/restore` | write | — | http_status |
| `photos` | `image_category_create` | `POST /rest/v1.0/image_categories` | write | — | http_status |
| `photos` | `image_category_delete` | `DELETE /rest/v1.0/image_categories/{id}` | write | — | http_status |
| `photos` | `image_category_get` | `GET /rest/v1.0/image_categories/{id}` | read | — | http_status |
| `photos` | `image_category_ids_with_image_list` | `GET /rest/v1.0/image_categories/ids_with_images` | read | — | http_status |
| `photos` | `image_category_list` | `GET /rest/v1.0/image_categories` | read | link_header | http_status |
| `photos` | `image_category_update` | `PATCH /rest/v1.0/image_categories/{id}` | write | — | http_status |
| `photos` | `image_create` | `POST /rest/v1.0/images` | write | — | http_status |
| `photos` | `image_delete` | `DELETE /rest/v1.0/images/{id}` | write | — | http_status |
| `photos` | `image_get` | `GET /rest/v1.0/images/{id}` | read | — | http_status |
| `photos` | `image_list` | `GET /rest/v1.0/images` | read | link_header | http_status |
| `photos` | `image_update` | `PATCH /rest/v1.0/images/{id}` | write | — | http_status |
| `project_directory` | `company_project_project_membership_bulk_remove_delete` | `DELETE /rest/v2.0/companies/{company_id}/projects/{project_id}/project_memberships/bulk_remove` | write | — | http_status |
| `project_directory` | `company_user_assignment_permission_template_list` | `GET /rest/v1.0/companies/{company_id}/users/{user_id}/project_assignments/filter_options/permission_templates` | read | — | http_status |
| `project_directory` | `company_user_assignment_program_list` | `GET /rest/v1.0/companies/{company_id}/users/{user_id}/project_assignments/filter_options/programs` | read | — | http_status |
| `project_directory` | `company_user_assignment_project_number_list` | `GET /rest/v1.0/companies/{company_id}/users/{user_id}/project_assignments/filter_options/project_numbers` | read | — | http_status |
| `project_directory` | `company_user_assignment_project_type_list` | `GET /rest/v1.0/companies/{company_id}/users/{user_id}/project_assignments/filter_options/project_types` | read | — | http_status |
| `project_directory` | `company_user_project_assignment_filter_option_name_list` | `GET /rest/v1.0/companies/{company_id}/users/{user_id}/project_assignments/filter_options/names` | read | — | http_status |
| `project_directory` | `company_user_project_assignment_filter_option_region_list` | `GET /rest/v1.0/companies/{company_id}/users/{user_id}/project_assignments/filter_options/regions` | read | — | http_status |
| `project_directory` | `company_user_project_assignment_filter_option_role_list` | `GET /rest/v1.0/companies/{company_id}/users/{user_id}/project_assignments/filter_options/roles` | read | — | http_status |
| `project_directory` | `company_user_project_assignment_filter_option_stage_list` | `GET /rest/v1.0/companies/{company_id}/users/{user_id}/project_assignments/filter_options/stages` | read | — | http_status |
| `project_directory` | `project_assignable_user_list` | `GET /rest/v1.0/projects/{project_id}/assignable_users` | read | link_header | http_status |
| `project_directory` | `project_crew_create` | `POST /rest/v1.0/projects/{project_id}/crews` | write | — | http_status |
| `project_directory` | `project_crew_delete` | `DELETE /rest/v1.0/projects/{project_id}/crews/{id}` | write | — | http_status |
| `project_directory` | `project_crew_get` | `GET /rest/v1.0/projects/{project_id}/crews/{id}` | read | — | http_status |
| `project_directory` | `project_crew_ids_list` | `GET /rest/v1.0/projects/{project_id}/crews/ids` | read | page_number | http_status |
| `project_directory` | `project_crew_list` | `GET /rest/v1.0/projects/{project_id}/crews` | read | link_header | http_status |
| `project_directory` | `project_crew_update` | `PATCH /rest/v1.0/projects/{project_id}/crews/{id}` | write | — | http_status |
| `project_directory` | `project_directory_filter_option_cost_code_list` | `GET /rest/v1.0/projects/{project_id}/directory/filter_options/cost_codes` | read | — | http_status |
| `project_directory` | `project_directory_filter_option_country_code_list` | `GET /rest/v1.0/projects/{project_id}/directory/filter_options/country_codes` | read | — | http_status |
| `project_directory` | `project_directory_filter_option_job_title_list` | `GET /rest/v1.0/projects/{project_id}/directory/filter_options/job_titles` | read | — | http_status |
| `project_directory` | `project_directory_filter_option_permission_template_list` | `GET /rest/v1.0/projects/{project_id}/directory/filter_options/permission_templates` | read | — | http_status |
| `project_directory` | `project_directory_filter_option_state_code_list` | `GET /rest/v1.0/projects/{project_id}/directory/filter_options/state_codes` | read | — | http_status |
| `project_directory` | `project_directory_filter_option_trade_list` | `GET /rest/v1.0/projects/{project_id}/directory/filter_options/trades` | read | — | http_status |
| `project_directory` | `project_distribution_group_create` | `POST /rest/v1.0/projects/{project_id}/distribution_groups` | write | — | http_status |
| `project_directory` | `project_distribution_group_delete` | `DELETE /rest/v1.0/projects/{project_id}/distribution_groups/{distribution_group_id}` | write | — | http_status |
| `project_directory` | `project_distribution_group_get` | `GET /rest/v1.0/projects/{project_id}/distribution_groups/{distribution_group_id}` | read | — | http_status |
| `project_directory` | `project_distribution_group_list` | `GET /rest/v1.0/projects/{project_id}/distribution_groups` | read | link_header | http_status |
| `project_directory` | `project_distribution_group_update` | `PATCH /rest/v1.0/projects/{project_id}/distribution_groups/{distribution_group_id}` | write | — | http_status |
| `project_directory` | `project_distribution_groups_with_ancestor_get` | `GET /rest/v1.0/projects/{project_id}/distribution_groups_with_ancestors/{distribution_group_id}` | read | — | http_status |
| `project_directory` | `project_distribution_groups_with_ancestor_list` | `GET /rest/v1.0/projects/{project_id}/distribution_groups_with_ancestors` | read | link_header | http_status |
| `project_directory` | `project_insurance_create` | `POST /rest/v1.0/projects/{project_id}/insurances` | write | — | http_status |
| `project_directory` | `project_insurance_delete` | `DELETE /rest/v1.0/projects/{project_id}/insurances/{id}` | write | — | http_status |
| `project_directory` | `project_insurance_get` | `GET /rest/v1.0/projects/{project_id}/insurances/{id}` | read | — | http_status |
| `project_directory` | `project_insurance_list` | `GET /rest/v1.0/projects/{project_id}/insurances` | read | link_header | http_status |
| `project_directory` | `project_insurance_sync_update` | `PATCH /rest/v1.0/projects/{project_id}/insurances/sync` | write | — | http_status |
| `project_directory` | `project_insurance_update` | `PATCH /rest/v1.0/projects/{project_id}/insurances/{id}` | write | — | http_status |
| `project_directory` | `project_permission_template_assignment_update` | `PATCH /rest/v1.0/projects/{project_id}/permission_template_assignments` | write | — | http_status |
| `project_directory` | `project_permission_template_list` | `GET /rest/v1.0/projects/{project_id}/permission_templates` | read | — | http_status |
| `project_directory` | `project_person_create` | `POST /rest/v1.0/projects/{project_id}/people` | write | — | http_status |
| `project_directory` | `project_person_inactive_list` | `GET /rest/v1.0/projects/{project_id}/people/inactive` | read | link_header | http_status |
| `project_directory` | `project_person_list` | `GET /rest/v1.0/projects/{project_id}/people` | read | link_header | http_status |
| `project_directory` | `project_person_update` | `PATCH /rest/v1.0/projects/{project_id}/people/{id}` | write | — | http_status |
| `project_directory` | `project_project_membership_bulk_add_create` | `POST /rest/v1.0/projects/{project_id}/project_memberships/bulk_add` | write | — | http_status |
| `project_directory` | `project_project_membership_create` | `POST /rest/v1.0/projects/{project_id}/project_memberships` | write | — | http_status |
| `project_directory` | `project_project_membership_delete` | `DELETE /rest/v1.0/projects/{project_id}/project_memberships/{id}` | write | — | http_status |
| `project_directory` | `project_project_membership_list` | `GET /rest/v1.0/projects/{project_id}/project_memberships` | read | link_header | http_status |
| `project_directory` | `project_user_action_add_create` | `POST /rest/v1.0/projects/{project_id}/users/{id}/actions/add` | write | — | http_status |
| `project_directory` | `project_user_action_remove_delete` | `DELETE /rest/v1.0/projects/{project_id}/users/{id}/actions/remove` | write | — | http_status |
| `project_directory` | `project_user_create` | `POST /rest/v1.0/projects/{project_id}/users` | write | — | http_status |
| `project_directory` | `project_user_get` | `GET /rest/v1.0/projects/{project_id}/users/{id}` | read | — | http_status |
| `project_directory` | `project_user_inactive_list` | `GET /rest/v1.0/projects/{project_id}/users/inactive` | read | link_header | http_status |
| `project_directory` | `project_user_list` | `GET /rest/v1.0/projects/{project_id}/users` | read | link_header | http_status |
| `project_directory` | `project_user_pdf_create` | `POST /rest/v1.0/projects/{project_id}/users/pdf` | write | — | http_status |
| `project_directory` | `project_user_reactivate` | `PATCH /rest/v1.0/projects/{project_id}/users/inactive/{id}` | write | — | http_status |
| `project_directory` | `project_user_update` | `PATCH /rest/v1.0/projects/{project_id}/users/{id}` | write | — | http_status |
| `project_directory` | `project_vendor_action_add_create` | `POST /rest/v1.1/projects/{project_id}/vendors/{id}/actions/add` | write | — | http_status |
| `project_directory` | `project_vendor_action_remove_delete` | `DELETE /rest/v1.1/projects/{project_id}/vendors/{id}/actions/remove` | write | — | http_status |
| `project_directory` | `project_vendor_create` | `POST /rest/v1.1/projects/{project_id}/vendors` | write | — | http_status |
| `project_directory` | `project_vendor_get` | `GET /rest/v1.1/projects/{project_id}/vendors/{id}` | read | — | http_status |
| `project_directory` | `project_vendor_inactive_list` | `GET /rest/v1.0/projects/{project_id}/vendors/inactive` | read | link_header | http_status |
| `project_directory` | `project_vendor_insurance_create` | `POST /rest/v1.0/projects/{project_id}/vendors/{vendor_id}/insurances` | write | — | http_status |
| `project_directory` | `project_vendor_insurance_delete` | `DELETE /rest/v1.0/projects/{project_id}/vendors/{vendor_id}/insurances/{id}` | write | — | http_status |
| `project_directory` | `project_vendor_insurance_get` | `GET /rest/v1.0/projects/{project_id}/vendors/{vendor_id}/insurances/{id}` | read | — | http_status |
| `project_directory` | `project_vendor_insurance_list` | `GET /rest/v1.0/projects/{project_id}/vendors/{vendor_id}/insurances` | read | link_header | http_status |
| `project_directory` | `project_vendor_insurance_sync_update` | `PATCH /rest/v1.0/projects/{project_id}/vendors/{vendor_id}/insurances/sync` | write | — | http_status |
| `project_directory` | `project_vendor_insurance_update` | `PATCH /rest/v1.0/projects/{project_id}/vendors/{vendor_id}/insurances/{id}` | write | — | http_status |
| `project_directory` | `project_vendor_list` | `GET /rest/v1.1/projects/{project_id}/vendors` | read | link_header | http_status |
| `project_directory` | `project_vendor_reactivate` | `PATCH /rest/v1.0/projects/{project_id}/vendors/inactive/{id}` | write | — | http_status |
| `project_directory` | `project_vendor_update` | `PATCH /rest/v1.1/projects/{project_id}/vendors/{id}` | write | — | http_status |
| `projects` | `company_project_closeout_requirement_bulk_create_create` | `POST /rest/v2.0/companies/{company_id}/projects/{project_id}/closeout/requirements/bulk_create` | write | — | http_status |
| `projects` | `company_project_closeout_requirement_list` | `GET /rest/v2.0/companies/{company_id}/projects/{project_id}/closeout/requirements` | read | page_number | http_status |
| `projects` | `company_project_link_bulk_update_update` | `PATCH /rest/v2.0/companies/{company_id}/projects/{project_id}/links/bulk_update` | write | — | http_status |
| `projects` | `company_project_link_delete` | `DELETE /rest/v2.0/companies/{company_id}/projects/{project_id}/links/{id}` | write | — | http_status |
| `projects` | `company_project_link_list` | `GET /rest/v2.0/companies/{company_id}/projects/{project_id}/links` | read | link_header | http_status |
| `projects` | `company_project_project_date_list` | `GET /rest/v2.0/companies/{company_id}/projects/{project_id}/project_dates` | read | link_header | http_status |
| `projects` | `company_project_tool_list` | `GET /rest/v2.0/companies/{company_id}/project_tools/{engine_name}` | read | link_header | http_status |
| `projects` | `company_user_project_assignment_list` | `GET /rest/v1.0/companies/{company_id}/users/{user_id}/project_assignments` | read | link_header | http_status |
| `projects` | `delivery_method_list` | `GET /rest/v2.0/delivery_methods` | read | link_header | http_status |
| `projects` | `location_create` | `POST /rest/v1.0/locations` | write | — | http_status |
| `projects` | `project_create` | `POST /rest/v1.0/projects` | write | — | http_status |
| `projects` | `project_filter_get` | `GET /rest/v1.0/projects/{id}/filters/{filter_name}` | read | — | http_status |
| `projects` | `project_filter_list` | `GET /rest/v1.0/projects/{id}/filters` | read | — | http_status |
| `projects` | `project_get` | `GET /rest/v1.0/projects/{id}` | read | — | http_status |
| `projects` | `project_list` | `GET /rest/v1.1/projects` | read | link_header | http_status |
| `projects` | `project_location_create` | `POST /rest/v1.0/projects/{project_id}/locations` | write | — | http_status |
| `projects` | `project_location_delete` | `DELETE /rest/v1.1/projects/{project_id}/locations/{location_id}` | write | — | http_status |
| `projects` | `project_location_find_or_create_by_path_create` | `POST /rest/v1.0/projects/{project_id}/locations/find_or_create_by_path` | write | — | http_status |
| `projects` | `project_location_get` | `GET /rest/v1.0/projects/{project_id}/locations/{location_id}` | read | — | http_status |
| `projects` | `project_location_list` | `GET /rest/v1.0/projects/{project_id}/locations` | read | link_header | http_status |
| `projects` | `project_location_update` | `PATCH /rest/v1.0/projects/{project_id}/locations/{location_id}` | write | — | http_status |
| `projects` | `project_logo_create` | `POST /rest/v1.0/projects/{id}/logo` | write | — | http_status |
| `projects` | `project_logo_delete` | `DELETE /rest/v1.0/projects/{id}/logo` | write | — | http_status |
| `projects` | `project_project_date_create` | `POST /rest/v1.0/projects/{project_id}/project_dates` | write | — | http_status |
| `projects` | `project_project_date_get` | `GET /rest/v1.0/projects/{project_id}/project_dates/{id}` | read | — | http_status |
| `projects` | `project_project_date_list` | `GET /rest/v1.0/projects/{project_id}/project_dates` | read | link_header | http_status |
| `projects` | `project_recent_activity_get` | `GET /rest/v1.0/projects/{project_id}/recent_activity` | read | link_header | http_status |
| `projects` | `project_role_create` | `POST /rest/v1.0/project_roles` | write | — | http_status |
| `projects` | `project_role_delete` | `DELETE /rest/v1.0/project_roles/{id}` | write | — | http_status |
| `projects` | `project_role_list` | `GET /rest/v1.0/project_roles` | read | link_header | http_status |
| `projects` | `project_sync_update` | `PATCH /rest/v1.0/projects/sync` | write | — | http_status |
| `projects` | `project_template_list` | `GET /rest/v1.0/project_templates` | read | link_header | http_status |
| `projects` | `project_tool_list` | `GET /rest/v1.0/projects/{project_id}/tools` | read | link_header | http_status |
| `projects` | `project_tool_update` | `PATCH /rest/v1.0/projects/{project_id}/tools` | write | — | http_status |
| `projects` | `project_update` | `PATCH /rest/v1.0/projects/{id}` | write | — | http_status |
| `projects` | `project_user_project_role_update` | `PATCH /rest/v1.0/projects/{project_id}/user_project_roles/{id}` | write | — | http_status |
| `projects` | `project_vendor_project_role_update` | `PATCH /rest/v1.0/projects/{project_id}/vendor_project_roles/{id}` | write | — | http_status |
| `projects` | `work_scope_list` | `GET /rest/v2.0/work_scopes` | read | link_header | http_status |
| `punch_list` | `company_project_punch_list_assignee_company_list` | `GET /rest/v2.0/companies/{company_id}/projects/{project_id}/punch_list/assignee_companies` | read | link_header | http_status |
| `punch_list` | `company_project_punch_list_assignee_list` | `GET /rest/v2.0/companies/{company_id}/projects/{project_id}/punch_list/assignees` | read | link_header | http_status |
| `punch_list` | `company_project_punch_list_ball_in_court_get` | `GET /rest/v2.0/companies/{company_id}/projects/{project_id}/punch_list/ball_in_court` | read | link_header | http_status |
| `punch_list` | `company_project_punch_list_category_list` | `GET /rest/v2.0/companies/{company_id}/projects/{project_id}/punch_list/categories` | read | link_header | http_status |
| `punch_list` | `company_project_punch_list_closed_by_contact_list` | `GET /rest/v2.0/companies/{company_id}/projects/{project_id}/punch_list/closed_by_contacts` | read | link_header | http_status |
| `punch_list` | `company_project_punch_list_creator_list` | `GET /rest/v2.0/companies/{company_id}/projects/{project_id}/punch_list/creators` | read | link_header | http_status |
| `punch_list` | `company_project_punch_list_final_approver_list` | `GET /rest/v2.0/companies/{company_id}/projects/{project_id}/punch_list/final_approvers` | read | link_header | http_status |
| `punch_list` | `company_project_punch_list_location_list` | `GET /rest/v2.0/companies/{company_id}/projects/{project_id}/punch_list/locations` | read | link_header | http_status |
| `punch_list` | `company_project_punch_list_punch_item_manager_list` | `GET /rest/v2.0/companies/{company_id}/projects/{project_id}/punch_list/punch_item_managers` | read | link_header | http_status |
| `punch_list` | `company_project_punch_list_trade_list` | `GET /rest/v2.0/companies/{company_id}/projects/{project_id}/punch_list/trades` | read | link_header | http_status |
| `punch_list` | `company_project_punch_list_type_list` | `GET /rest/v2.0/companies/{company_id}/projects/{project_id}/punch_list/types` | read | link_header | http_status |
| `punch_list` | `project_available_punch_item_manager_list` | `GET /rest/v1.0/projects/{project_id}/available_punch_item_managers` | read | link_header | http_status |
| `punch_list` | `project_punch_item_assignment_get` | `GET /rest/v1.0/projects/{project_id}/punch_item_assignments/{id}` | read | — | http_status |
| `punch_list` | `project_punch_item_assignment_update` | `PATCH /rest/v1.0/projects/{project_id}/punch_item_assignments/{id}` | write | — | http_status |
| `punch_list` | `project_punch_item_template_list` | `GET /rest/v1.0/projects/{project_id}/punch_item_templates` | read | link_header | http_status |
| `punch_list` | `project_punch_list_assignee_list` | `GET /rest/v1.0/projects/{project_id}/punch_list/assignees` | read | link_header | http_status |
| `punch_list` | `project_punch_list_assignee_option_list` | `GET /rest/v1.0/projects/{project_id}/punch_list_assignee_options` | read | link_header | http_status |
| `punch_list` | `project_punch_list_available_final_approver_list` | `GET /rest/v1.0/projects/{project_id}/punch_list/available_final_approvers` | read | link_header | http_status |
| `punch_list` | `project_punch_list_read_user_option_list` | `GET /rest/v1.0/projects/{project_id}/punch_list_read_user_options` | read | link_header | http_status |
| `punch_list` | `project_punch_list_vendor_list` | `GET /rest/v1.0/projects/{project_id}/punch_list/vendors` | read | link_header | http_status |
| `punch_list` | `punch_item_activity_list` | `GET /rest/v1.0/punch_items/{id}/activities` | read | — | http_status |
| `punch_list` | `punch_item_comment_create` | `POST /rest/v1.0/punch_items/{id}/comments` | write | — | http_status |
| `punch_list` | `punch_item_create` | `POST /rest/v1.1/punch_items` | write | — | http_status |
| `punch_list` | `punch_item_delete` | `DELETE /rest/v1.1/punch_items/{id}` | write | — | http_status |
| `punch_list` | `punch_item_get` | `GET /rest/v1.1/punch_items/{id}` | read | — | http_status |
| `punch_list` | `punch_item_list` | `GET /rest/v1.1/punch_items` | read | link_header | http_status |
| `punch_list` | `punch_item_recycle_bin_get` | `GET /rest/v1.1/punch_items/recycle_bin` | read | link_header | http_status |
| `punch_list` | `punch_item_send_all_unsent_create` | `POST /rest/v1.1/punch_items/send_all_unsent` | write | — | http_status |
| `punch_list` | `punch_item_send_email` | `POST /rest/v1.1/punch_items/{id}/send_email` | write | — | http_status |
| `punch_list` | `punch_item_send_unsent_create` | `POST /rest/v1.1/punch_items/send_unsent` | write | — | http_status |
| `punch_list` | `punch_item_type_create` | `POST /rest/v1.0/punch_item_types` | write | — | http_status |
| `punch_list` | `punch_item_type_delete` | `DELETE /rest/v1.0/punch_item_types/{id}` | write | — | http_status |
| `punch_list` | `punch_item_type_get` | `GET /rest/v1.0/punch_item_types/{id}` | read | — | http_status |
| `punch_list` | `punch_item_type_list` | `GET /rest/v1.0/punch_item_types` | read | link_header | http_status |
| `punch_list` | `punch_item_type_update` | `PATCH /rest/v1.0/punch_item_types/{id}` | write | — | http_status |
| `punch_list` | `punch_item_update` | `PATCH /rest/v1.1/punch_items/{id}` | write | — | http_status |
| `punch_list` | `punch_list_default_distribution_get` | `GET /rest/v1.0/punch_list/default_distribution` | read | link_header | http_status |
| `rfis` | `external_rfi_advanced_export_list` | `GET /rest/v2.0/companies/{company_id}/projects/{project_id}/external_rfis/{external_rfi_id}/advanced_exports` | read | — | http_status |
| `rfis` | `external_rfi_filter_connection_status_list` | `GET /rest/v2.0/companies/{company_id}/projects/{project_id}/external_rfis/filter_options/connection_status` | read | — | http_status |
| `rfis` | `external_rfi_filter_current_revision_list` | `GET /rest/v2.0/companies/{company_id}/projects/{project_id}/external_rfis/filter_options/current_revision` | read | — | http_status |
| `rfis` | `external_rfi_filter_option_list` | `GET /rest/v2.0/companies/{company_id}/projects/{project_id}/external_rfis/filter_options` | read | — | http_status |
| `rfis` | `external_rfi_filter_option_status_list` | `GET /rest/v2.0/companies/{company_id}/projects/{project_id}/external_rfis/filter_options/status` | read | — | http_status |
| `rfis` | `external_rfi_filter_received_from_list` | `GET /rest/v2.0/companies/{company_id}/projects/{project_id}/external_rfis/filter_options/received_from_id` | read | link_header | http_status |
| `rfis` | `external_rfi_filter_responsible_contractor_list` | `GET /rest/v2.0/companies/{company_id}/projects/{project_id}/external_rfis/filter_options/responsible_contractor_id` | read | link_header | http_status |
| `rfis` | `external_rfi_filter_rfi_manager_list` | `GET /rest/v2.0/companies/{company_id}/projects/{project_id}/external_rfis/filter_options/rfi_manager_id` | read | link_header | http_status |
| `rfis` | `external_rfi_filter_sync_status_list` | `GET /rest/v2.0/companies/{company_id}/projects/{project_id}/external_rfis/filter_options/sync_status` | read | — | http_status |
| `rfis` | `external_rfi_get` | `GET /rest/v2.0/companies/{company_id}/projects/{project_id}/external_rfis/{id}` | read | — | http_status |
| `rfis` | `external_rfi_linked_local_rfis_update` | `PATCH /rest/v2.0/companies/{company_id}/projects/{project_id}/external_rfis/{id}/linked_local_rfis` | write | — | http_status |
| `rfis` | `external_rfi_list` | `GET /rest/v2.0/companies/{company_id}/projects/{project_id}/external_rfis` | read | link_header | http_status |
| `rfis` | `external_rfi_revision_list` | `GET /rest/v2.0/companies/{company_id}/projects/{project_id}/external_rfis/{id}/revisions` | read | link_header | http_status |
| `rfis` | `project_rfi_advance_ball_in_court_update` | `PATCH /rest/v1.1/projects/{project_id}/rfis/{id}/advance_ball_in_court` | write | — | http_status |
| `rfis` | `project_rfi_advanced_export_create` | `POST /rest/v1.0/projects/{project_id}/rfis/{id}/advanced_exports` | write | — | http_status |
| `rfis` | `project_rfi_advanced_export_list` | `GET /rest/v1.0/projects/{project_id}/rfis/{id}/advanced_exports` | read | — | http_status |
| `rfis` | `project_rfi_batch_update` | `PATCH /rest/v1.0/projects/{project_id}/rfis` | write | — | http_status |
| `rfis` | `project_rfi_create` | `POST /rest/v1.0/projects/{project_id}/rfis` | write | — | http_status |
| `rfis` | `project_rfi_default_distribution_get` | `GET /rest/v1.0/projects/{project_id}/rfis/default_distribution` | read | link_header | http_status |
| `rfis` | `project_rfi_export_get` | `GET /rest/v1.1/projects/{project_id}/rfis/export` | read | — | http_status |
| `rfis` | `project_rfi_filter_option_assigned_id_get` | `GET /rest/v1.0/projects/{project_id}/rfis/filter_options/assigned_id` | read | — | http_status |
| `rfis` | `project_rfi_filter_option_ball_in_court_id_get` | `GET /rest/v1.0/projects/{project_id}/rfis/filter_options/ball_in_court_id` | read | — | http_status |
| `rfis` | `project_rfi_filter_option_cost_code_id_get` | `GET /rest/v1.0/projects/{project_id}/rfis/filter_options/cost_code_id` | read | — | http_status |
| `rfis` | `project_rfi_filter_option_list` | `GET /rest/v1.0/projects/{project_id}/rfis/filter_options` | read | — | http_status |
| `rfis` | `project_rfi_filter_option_location_id_get` | `GET /rest/v1.0/projects/{project_id}/rfis/filter_options/location_id` | read | — | http_status |
| `rfis` | `project_rfi_filter_option_prefix_stage_id_get` | `GET /rest/v1.0/projects/{project_id}/rfis/filter_options/prefix_stage_id` | read | — | http_status |
| `rfis` | `project_rfi_filter_option_priority_get` | `GET /rest/v1.0/projects/{project_id}/rfis/filter_options/priority` | read | — | http_status |
| `rfis` | `project_rfi_filter_option_received_from_list` | `GET /rest/v1.0/projects/{project_id}/rfis/filter_options/received_from_login_information_id` | read | — | http_status |
| `rfis` | `project_rfi_filter_option_responsible_contractor_id_get` | `GET /rest/v1.0/projects/{project_id}/rfis/filter_options/responsible_contractor_id` | read | — | http_status |
| `rfis` | `project_rfi_filter_option_rfi_manager_id_get` | `GET /rest/v1.0/projects/{project_id}/rfis/filter_options/rfi_manager_id` | read | — | http_status |
| `rfis` | `project_rfi_filter_option_status_list` | `GET /rest/v1.0/projects/{project_id}/rfis/filter_options/status` | read | — | http_status |
| `rfis` | `project_rfi_filter_option_sub_job_id_get` | `GET /rest/v1.0/projects/{project_id}/rfis/filter_options/sub_job_id` | read | — | http_status |
| `rfis` | `project_rfi_forward_for_review_update` | `PATCH /rest/v1.1/projects/{project_id}/rfis/{id}/forward_for_review` | write | — | http_status |
| `rfis` | `project_rfi_get` | `GET /rest/v1.0/projects/{project_id}/rfis/{id}` | read | — | http_status |
| `rfis` | `project_rfi_list` | `GET /rest/v1.0/projects/{project_id}/rfis` | read | link_header | http_status |
| `rfis` | `project_rfi_potential_assignee_list` | `GET /rest/v1.0/projects/{project_id}/rfis/potential_assignees` | read | link_header | http_status |
| `rfis` | `project_rfi_potential_rfi_manager_list` | `GET /rest/v1.0/projects/{project_id}/rfis/potential_rfi_managers` | read | link_header | http_status |
| `rfis` | `project_rfi_recycle_bin_get` | `GET /rest/v1.0/projects/{project_id}/rfis/recycle_bin` | read | link_header | http_status |
| `rfis` | `project_rfi_recycle_update` | `PATCH /rest/v1.0/projects/{project_id}/rfis/{id}/recycle` | write | — | http_status |
| `rfis` | `project_rfi_reply_create` | `POST /rest/v1.0/projects/{project_id}/rfis/{rfi_id}/replies` | write | — | http_status |
| `rfis` | `project_rfi_reply_delete` | `DELETE /rest/v1.0/projects/{project_id}/rfis/{rfi_id}/replies/{id}` | write | — | http_status |
| `rfis` | `project_rfi_reply_get` | `GET /rest/v1.0/projects/{project_id}/rfis/{rfi_id}/replies/{id}` | read | — | http_status |
| `rfis` | `project_rfi_reply_list` | `GET /rest/v1.0/projects/{project_id}/rfis/{rfi_id}/replies` | read | link_header | http_status |
| `rfis` | `project_rfi_reply_update` | `PATCH /rest/v1.0/projects/{project_id}/rfis/{rfi_id}/replies/{id}` | write | — | http_status |
| `rfis` | `project_rfi_retrieve_update` | `PATCH /rest/v1.0/projects/{project_id}/rfis/{id}/retrieve` | write | — | http_status |
| `rfis` | `project_rfi_update` | `PATCH /rest/v1.0/projects/{project_id}/rfis/{id}` | write | — | http_status |
| `tasks` | `company_project_task_item_category_list` | `GET /rest/v1.0/companies/{company_id}/projects/{project_id}/task_item_categories` | read | link_header | http_status |
| `tasks` | `company_project_task_item_comment_create` | `POST /rest/v1.0/companies/{company_id}/projects/{project_id}/task_item_comments` | write | — | http_status |
| `tasks` | `company_project_task_item_comment_delete` | `DELETE /rest/v1.0/companies/{company_id}/projects/{project_id}/task_item_comments/{id}` | write | — | http_status |
| `tasks` | `company_project_task_item_comment_list` | `GET /rest/v1.0/companies/{company_id}/projects/{project_id}/task_item_comments` | read | link_header | http_status |
| `tasks` | `company_project_task_item_comment_update` | `PATCH /rest/v1.0/companies/{company_id}/projects/{project_id}/task_item_comments/{id}` | write | — | http_status |
| `tasks` | `company_project_task_item_distribution_default_list` | `GET /rest/v2.0/companies/{company_id}/projects/{project_id}/task_items_project_distribution_members/default` | read | — | http_status |
| `tasks` | `company_project_task_item_distribution_option_list` | `GET /rest/v2.0/companies/{company_id}/projects/{project_id}/task_items_project_distribution_members/options` | read | link_header | http_status |
| `tasks` | `task_item_assignee_current_get` | `GET /rest/v1.0/task_items/assignees/current` | read | link_header | http_status |
| `tasks` | `task_item_assignee_list` | `GET /rest/v1.0/task_items/assignees` | read | link_header | http_status |
| `tasks` | `task_item_create` | `POST /rest/v1.0/task_items` | write | — | http_status |
| `tasks` | `task_item_delete` | `DELETE /rest/v1.0/task_items/{id}` | write | — | http_status |
| `tasks` | `task_item_get` | `GET /rest/v1.0/task_items/{id}` | read | — | http_status |
| `tasks` | `task_item_list` | `GET /rest/v1.0/task_items` | read | link_header | http_status |
| `tasks` | `task_item_send_unsent_create` | `POST /rest/v1.0/task_items/send_unsent` | write | — | http_status |

Écrites à la main et gardées : `user_whoami`.

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `DELETE /rest/v1.0/locations/{id}` | dépréciée par la spécification | automatique |
| `DELETE /rest/v1.0/projects/{project_id}/budget_modifications/{id}` | dépréciée par la spécification | automatique |
| `DELETE /rest/v1.0/projects/{project_id}/drawing_areas/{id}` | version antérieure de la même opération : la version v1.1 est retenue | réglages |
| `DELETE /rest/v1.0/projects/{project_id}/drawing_uploads/{id}` | version antérieure de la même opération : la version v1.1 est retenue | réglages |
| `DELETE /rest/v1.0/projects/{project_id}/locations/{location_id}` | version antérieure de la même opération : la version v1.1 est retenue | réglages |
| `DELETE /rest/v1.0/projects/{project_id}/vendors/{id}/actions/remove` | version antérieure de la même opération : la version v1.1 est retenue | réglages |
| `DELETE /rest/v1.0/projects/{project_id}/weather_logs/{id}` | dépréciée par la spécification | automatique |
| `DELETE /rest/v1.0/punch_items/{id}` | version antérieure de la même opération : la version v1.1 est retenue | réglages |
| `GET /rest/v1.0/budget_line_items/{id}` | dépréciée par la spécification | automatique |
| `GET /rest/v1.0/budget_view_snapshots/{budget_view_snapshot_id}/detail_rows` | dépréciée par la spécification | automatique |
| `GET /rest/v1.0/budget_view_snapshots/{budget_view_snapshot_id}/summary_rows` | dépréciée par la spécification | automatique |
| `GET /rest/v1.0/budget_views/{budget_view_id}/detail_rows` | dépréciée par la spécification | automatique |
| `GET /rest/v1.0/budget_views/{budget_view_id}/summary_rows` | dépréciée par la spécification | automatique |
| `GET /rest/v1.0/companies/{company_id}/documents` | dépréciée par la spécification | automatique |
| `GET /rest/v1.0/companies/{company_id}/folders` | version antérieure de la même opération : la version v2.0 est retenue | réglages |
| `GET /rest/v1.0/companies/{company_id}/folders/{id}` | version antérieure de la même opération : la version v2.0 est retenue | réglages |
| `GET /rest/v1.0/companies/{company_id}/me` | version antérieure de la même opération : la version v1.3 est retenue | réglages |
| `GET /rest/v1.0/companies/{company_id}/users` | version antérieure de la même opération : la version v1.3 est retenue | réglages |
| `GET /rest/v1.0/companies/{company_id}/users/{id}` | version antérieure de la même opération : la version v1.3 est retenue | réglages |
| `GET /rest/v1.0/drawing_areas/{drawing_area_id}/drawings` | version antérieure de la même opération : la version v1.1 est retenue | réglages |
| `GET /rest/v1.0/equipment` | dépréciée par la spécification | automatique |
| `GET /rest/v1.0/locations` | dépréciée par la spécification | automatique |
| `GET /rest/v1.0/locations/{id}` | dépréciée par la spécification | automatique |
| `GET /rest/v1.0/observations/items/{id}/pdf` | adresse signée à durée courte, seul contenu utile de la réponse : un secret ne passe jamais par une opération déclarée (téléchargement ou téléversement par Rust à venir) | réglages |
| `GET /rest/v1.0/project_dates` | dépréciée par la spécification | automatique |
| `GET /rest/v1.0/project_dates/{id}` | dépréciée par la spécification | automatique |
| `GET /rest/v1.0/projects` | version antérieure de la même opération : la version v1.1 est retenue | réglages |
| `GET /rest/v1.0/projects/{project_id}/daily_logs/count` | dépréciée par la spécification | automatique |
| `GET /rest/v1.0/projects/{project_id}/documents` | dépréciée par la spécification | automatique |
| `GET /rest/v1.0/projects/{project_id}/drawing_areas` | version antérieure de la même opération : la version v1.1 est retenue | réglages |
| `GET /rest/v1.0/projects/{project_id}/drawing_disciplines` | version antérieure de la même opération : la version v1.1 est retenue | réglages |
| `GET /rest/v1.0/projects/{project_id}/drawing_uploads` | version antérieure de la même opération : la version v1.1 est retenue | réglages |
| `GET /rest/v1.0/projects/{project_id}/monitoring_resources` | dépréciée par la spécification | automatique |
| `GET /rest/v1.0/projects/{project_id}/rfis/export` | version antérieure de la même opération : la version v1.1 est retenue | réglages |
| `GET /rest/v1.0/projects/{project_id}/rfis/{id}.pdf` | réponse 302 vers une adresse signée de téléchargement : aucune redirection n'est suivie par le transport | réglages |
| `GET /rest/v1.0/projects/{project_id}/vendors` | version antérieure de la même opération : la version v1.1 est retenue | réglages |
| `GET /rest/v1.0/projects/{project_id}/vendors/{id}` | version antérieure de la même opération : la version v1.1 est retenue | réglages |
| `GET /rest/v1.0/projects/{project_id}/weather_logs` | dépréciée par la spécification | automatique |
| `GET /rest/v1.0/projects/{project_id}/weather_logs/conditions` | dépréciée par la spécification | automatique |
| `GET /rest/v1.0/projects/{project_id}/weather_logs/{id}` | dépréciée par la spécification | automatique |
| `GET /rest/v1.0/punch_items` | version antérieure de la même opération : la version v1.1 est retenue | réglages |
| `GET /rest/v1.0/punch_items/recycle_bin` | version antérieure de la même opération : la version v1.1 est retenue | réglages |
| `GET /rest/v1.0/punch_items/{id}` | version antérieure de la même opération : la version v1.1 est retenue | réglages |
| `GET /rest/v1.0/tools` | dépréciée par la spécification | automatique |
| `GET /rest/v1.0/users` | dépréciée par la spécification | automatique |
| `GET /rest/v1.0/users/{id}` | dépréciée par la spécification | automatique |
| `GET /rest/v1.0/vendors` | version antérieure de la même opération : la version v1.1 est retenue | réglages |
| `GET /rest/v1.1/companies/{company_id}/me` | version antérieure de la même opération : la version v1.3 est retenue | réglages |
| `GET /rest/v1.1/companies/{company_id}/users` | version antérieure de la même opération : la version v1.3 est retenue | réglages |
| `GET /rest/v1.1/companies/{company_id}/users/{id}` | version antérieure de la même opération : la version v1.3 est retenue | réglages |
| `GET /rest/v1.1/users` | dépréciée par la spécification | automatique |
| `GET /rest/v1.1/users/{id}` | dépréciée par la spécification | automatique |
| `GET /rest/v1.2/companies/{company_id}/me` | version antérieure de la même opération : la version v1.3 est retenue | réglages |
| `GET /rest/v1.2/companies/{company_id}/users` | version antérieure de la même opération : la version v1.3 est retenue | réglages |
| `GET /rest/v1.2/companies/{company_id}/users/{id}` | version antérieure de la même opération : la version v1.3 est retenue | réglages |
| `GET /rest/v1.2/users` | dépréciée par la spécification | automatique |
| `GET /rest/v1.3/users` | dépréciée par la spécification | automatique |
| `GET /rest/v1.3/users/{id}` | dépréciée par la spécification | automatique |
| `GET /rest/v2.0/companies/{company_id}/projects/{project_id}/budget_change_history` | corps de requête sur GET | automatique |
| `GET /rest/v2.0/companies/{company_id}/projects/{project_id}/external_rfis/{external_rfi_id}/external_rfi_pdf_exports/{id}/download` | réponse 302 vers une adresse signée de téléchargement : aucune redirection n'est suivie par le transport | réglages |
| `GET /rest/v2.0/companies/{company_id}/projects/{project_id}/external_rfis/{id}/download_external_rfi_and_responses_attachments` | réponse 302 vers une adresse signée de téléchargement : aucune redirection n'est suivie par le transport | réglages |
| `PATCH /rest/v1.0/budget_line_items/{id}` | dépréciée par la spécification | automatique |
| `PATCH /rest/v1.0/companies/{company_id}/users/sync` | version antérieure de la même opération : la version v1.3 est retenue | réglages |
| `PATCH /rest/v1.0/companies/{company_id}/users/{id}` | version antérieure de la même opération : la version v1.3 est retenue | réglages |
| `PATCH /rest/v1.0/companies/{company_id}/users/{id}/invite` | version antérieure de la même opération : la version v1.3 est retenue | réglages |
| `PATCH /rest/v1.0/drawing_areas/{drawing_area_id}/drawings/{id}` | version antérieure de la même opération : la version v1.1 est retenue | réglages |
| `PATCH /rest/v1.0/locations/{id}` | dépréciée par la spécification | automatique |
| `PATCH /rest/v1.0/projects/{project_id}/budget_modifications/{id}` | dépréciée par la spécification | automatique |
| `PATCH /rest/v1.0/projects/{project_id}/drawing_areas/{id}` | version antérieure de la même opération : la version v1.1 est retenue | réglages |
| `PATCH /rest/v1.0/projects/{project_id}/drawing_disciplines/{id}` | version antérieure de la même opération : la version v1.1 est retenue | réglages |
| `PATCH /rest/v1.0/projects/{project_id}/rfis/{id}/advance_ball_in_court` | version antérieure de la même opération : la version v1.1 est retenue | réglages |
| `PATCH /rest/v1.0/projects/{project_id}/rfis/{id}/forward_for_review` | version antérieure de la même opération : la version v1.1 est retenue | réglages |
| `PATCH /rest/v1.0/projects/{project_id}/vendors/{id}` | version antérieure de la même opération : la version v1.1 est retenue | réglages |
| `PATCH /rest/v1.0/projects/{project_id}/weather_logs/{id}` | dépréciée par la spécification | automatique |
| `PATCH /rest/v1.0/punch_items/{id}` | version antérieure de la même opération : la version v1.1 est retenue | réglages |
| `PATCH /rest/v1.0/task_items/{id}` | corps multipart/form-data : fonction propre ou encodeur à écrire à la main | automatique |
| `PATCH /rest/v1.1/companies/{company_id}/users/sync` | version antérieure de la même opération : la version v1.3 est retenue | réglages |
| `PATCH /rest/v1.1/companies/{company_id}/users/{id}` | version antérieure de la même opération : la version v1.3 est retenue | réglages |
| `PATCH /rest/v1.1/companies/{company_id}/users/{id}/invite` | version antérieure de la même opération : la version v1.3 est retenue | réglages |
| `PATCH /rest/v1.2/companies/{company_id}/users/sync` | version antérieure de la même opération : la version v1.3 est retenue | réglages |
| `PATCH /rest/v1.2/companies/{company_id}/users/{id}` | version antérieure de la même opération : la version v1.3 est retenue | réglages |
| `PATCH /rest/v1.2/companies/{company_id}/users/{id}/invite` | version antérieure de la même opération : la version v1.3 est retenue | réglages |
| `POST /rest/v1.0/budget_line_items` | dépréciée par la spécification | automatique |
| `POST /rest/v1.0/companies/{company_id}/file_versions` | corps multipart/form-data : fonction propre ou encodeur à écrire à la main | automatique |
| `POST /rest/v1.0/companies/{company_id}/files` | corps multipart/form-data : fonction propre ou encodeur à écrire à la main | automatique |
| `POST /rest/v1.0/companies/{company_id}/users` | version antérieure de la même opération : la version v1.3 est retenue | réglages |
| `POST /rest/v1.0/projects/{project_id}/budget_modifications` | dépréciée par la spécification | automatique |
| `POST /rest/v1.0/projects/{project_id}/drawing_areas` | version antérieure de la même opération : la version v1.1 est retenue | réglages |
| `POST /rest/v1.0/projects/{project_id}/drawing_uploads` | corps multipart/form-data : fonction propre ou encodeur à écrire à la main | automatique |
| `POST /rest/v1.0/projects/{project_id}/vendors` | version antérieure de la même opération : la version v1.1 est retenue | réglages |
| `POST /rest/v1.0/projects/{project_id}/vendors/{id}/actions/add` | version antérieure de la même opération : la version v1.1 est retenue | réglages |
| `POST /rest/v1.0/projects/{project_id}/weather_logs` | dépréciée par la spécification | automatique |
| `POST /rest/v1.0/punch_items` | version antérieure de la même opération : la version v1.1 est retenue | réglages |
| `POST /rest/v1.0/punch_items/add_punch_item_attachments` | corps multipart/form-data : fonction propre ou encodeur à écrire à la main | automatique |
| `POST /rest/v1.0/punch_items/send_all_unsent` | version antérieure de la même opération : la version v1.1 est retenue | réglages |
| `POST /rest/v1.0/punch_items/send_unsent` | version antérieure de la même opération : la version v1.1 est retenue | réglages |
| `POST /rest/v1.0/punch_items/{id}/send_email` | version antérieure de la même opération : la version v1.1 est retenue | réglages |
| `POST /rest/v1.0/users` | dépréciée par la spécification | automatique |
| `POST /rest/v1.1/companies/{company_id}/users` | version antérieure de la même opération : la version v1.3 est retenue | réglages |
| `POST /rest/v1.1/companies/{company_id}/users/bulk_add` | version antérieure de la même opération : la version v2.0 est retenue | réglages |
| `POST /rest/v1.1/companies/{company_id}/users/bulk_remove` | version antérieure de la même opération : la version v2.0 est retenue | réglages |
| `POST /rest/v1.1/projects/{project_id}/drawing_uploads` | corps multipart/form-data : fonction propre ou encodeur à écrire à la main | automatique |
| `POST /rest/v1.1/punch_items/add_punch_item_attachments` | corps multipart/form-data : fonction propre ou encodeur à écrire à la main | automatique |
| `POST /rest/v1.2/companies/{company_id}/users` | version antérieure de la même opération : la version v1.3 est retenue | réglages |
| `POST /rest/v1.2/companies/{company_id}/users/bulk_add` | version antérieure de la même opération : la version v2.0 est retenue | réglages |
| `POST /rest/v1.2/companies/{company_id}/users/bulk_remove` | version antérieure de la même opération : la version v2.0 est retenue | réglages |
| `POST /rest/v1.3/companies/{company_id}/users/bulk_add` | version antérieure de la même opération : la version v2.0 est retenue | réglages |
| `POST /rest/v1.3/companies/{company_id}/users/bulk_remove` | version antérieure de la même opération : la version v2.0 est retenue | réglages |
| `POST /rest/v2.0/companies/{company_id}/projects/{project_id}/import_direct_entry_column` | corps multipart/form-data : fonction propre ou encodeur à écrire à la main | automatique |
| `PUT /rest/v1.0/projects/{project_id}/drawing_disciplines/{id}` | dépréciée par la spécification | automatique |

Hors du périmètre retenu (`[scope]` des réglages), par raison :

| Raison | Opérations |
| :--- | ---: |
| hors du périmètre retenu au lot C7 (cœur d'un chantier ; le reste de l'API de Procore : ROADMAP) | 2775 |
| points OAuth 2.0 (autorisation, jeton, révocation, lecture du jeton) : parcours tenu par lyxal_connect, jamais une opération | 4 |

## Écarts depuis la génération précédente

Version `0.1.0` (spécification `2.0`) : ajouts ou modifications compatibles.
* En-tête modifié (`connector.json`).

## Points à relire

- [x] `auth` : moyens oauth2_code, oauth2_client_credentials : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai user_whoami ; « qui suis-je » user_whoami
- [x] `cases` : budget_line_item_create : entrées du cas fixées par les réglages (budget_line_item) ; budget_line_item_sync_create : entrées du cas fixées par les réglages (budget_line_items) ; budget_line_item_update : entrées du cas fixées par les réglages (budget_line_item) ; company_program_create : entrées du cas fixées par les réglages (program) ; company_program_update : entrées du cas fixées par les réglages (program) ; company_user_create : entrées du cas fixées par les réglages (user) ; company_user_sync_update : entrées du cas fixées par les réglages (updates) ; company_user_update : entrées du cas fixées par les réglages (user) ; observation_item_update : entrées du cas fixées par les réglages (observation) ; project_daily_log_weather_log_create : entrées du cas fixées par les réglages (weather_log) ; project_daily_log_weather_log_update : entrées du cas fixées par les réglages (weather_log) ; project_instruction_create : entrées du cas fixées par les réglages (instruction) ; project_instruction_update : entrées du cas fixées par les réglages (instruction) ; project_plan_revision_log_create : entrées du cas fixées par les réglages (plan_revision_log) ; project_plan_revision_log_update : entrées du cas fixées par les réglages (plan_revision_log) ; project_productivity_log_create : entrées du cas fixées par les réglages (productivity_log) ; project_productivity_log_update : entrées du cas fixées par les réglages (productivity_log) ; project_punch_item_assignment_update : entrées du cas fixées par les réglages (send_emails) ; project_rfi_batch_update : entrées du cas fixées par les réglages (data) ; project_rfi_update : entrées du cas fixées par les réglages (rfi) ; textes d'exemple remplacés par des textes fictifs ([cases.replace]) : 10
- [x] `core` : règle manquante du Core (signalée au CTO, non ajoutée) : uuid en texte (la règle uuid du Core n'accepte qu'un UUID natif) : remplacé par regex
- [x] `effects` : POST /rest/v1.0/budget_views/{budget_view_id}/budget_details : effet read imposé par les réglages
- [x] `excluded` : exclusions automatiques à confirmer (ou opérations à écrire à la main) : DELETE /rest/v1.0/locations/{id}, DELETE /rest/v1.0/projects/{project_id}/budget_modifications/{id}, DELETE /rest/v1.0/projects/{project_id}/weather_logs/{id}, GET /rest/v1.0/budget_line_items/{id}, GET /rest/v1.0/budget_view_snapshots/{budget_view_snapshot_id}/detail_rows, GET /rest/v1.0/budget_view_snapshots/{budget_view_snapshot_id}/summary_rows, GET /rest/v1.0/budget_views/{budget_view_id}/detail_rows, GET /rest/v1.0/budget_views/{budget_view_id}/summary_rows, GET /rest/v1.0/companies/{company_id}/documents, GET /rest/v1.0/equipment, GET /rest/v1.0/locations, GET /rest/v1.0/locations/{id}, GET /rest/v1.0/project_dates, GET /rest/v1.0/project_dates/{id}, GET /rest/v1.0/projects/{project_id}/daily_logs/count, GET /rest/v1.0/projects/{project_id}/documents, GET /rest/v1.0/projects/{project_id}/monitoring_resources, GET /rest/v1.0/projects/{project_id}/weather_logs, GET /rest/v1.0/projects/{project_id}/weather_logs/conditions, GET /rest/v1.0/projects/{project_id}/weather_logs/{id}, GET /rest/v1.0/tools, GET /rest/v1.0/users, GET /rest/v1.0/users/{id}, GET /rest/v1.1/users, GET /rest/v1.1/users/{id}, GET /rest/v1.2/users, GET /rest/v1.3/users, GET /rest/v1.3/users/{id}, GET /rest/v2.0/companies/{company_id}/projects/{project_id}/budget_change_history, PATCH /rest/v1.0/budget_line_items/{id}, PATCH /rest/v1.0/locations/{id}, PATCH /rest/v1.0/projects/{project_id}/budget_modifications/{id}, PATCH /rest/v1.0/projects/{project_id}/weather_logs/{id}, PATCH /rest/v1.0/task_items/{id}, POST /rest/v1.0/budget_line_items, POST /rest/v1.0/companies/{company_id}/file_versions, POST /rest/v1.0/companies/{company_id}/files, POST /rest/v1.0/projects/{project_id}/budget_modifications, POST /rest/v1.0/projects/{project_id}/drawing_uploads, POST /rest/v1.0/projects/{project_id}/weather_logs, POST /rest/v1.0/punch_items/add_punch_item_attachments, POST /rest/v1.0/users, POST /rest/v1.1/projects/{project_id}/drawing_uploads, POST /rest/v1.1/punch_items/add_punch_item_attachments, POST /rest/v2.0/companies/{company_id}/projects/{project_id}/import_direct_entry_column, PUT /rest/v1.0/projects/{project_id}/drawing_disciplines/{id}
- [x] `i18n` : clés lyxal_i18n connect.procore.name, connect.procore.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : budget_line_item_create.budget_line_item.uom : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; budget_line_item_sync_create.budget_line_items[].uom : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; budget_line_item_update.budget_line_item.uom : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; company_distribution_group_list : paramètre objet with_domain_users (deepObject) non repris ; company_document_list.filters_created_at : format date écarté (réglages [inputs] plain) ; company_document_list.filters_updated_at : format date écarté (réglages [inputs] plain) ; company_file_update.file.custom_field_%{custom_field_definition_id} : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; company_folder_blocking_summary_get.filters_created_at : format date écarté (réglages [inputs] plain) ; company_folder_blocking_summary_get.filters_updated_at : format date écarté (réglages [inputs] plain) ; company_folder_create.folder.custom_field_%{custom_field_definition_id} : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; company_folder_get.filters_created_at : format date écarté (réglages [inputs] plain) ; company_folder_get.filters_updated_at : format date écarté (réglages [inputs] plain) ; company_folder_list.filters_created_at : format date écarté (réglages [inputs] plain) ; company_folder_list.filters_updated_at : format date écarté (réglages [inputs] plain) ; company_folder_update.folder.custom_field_%{custom_field_definition_id} : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; company_project_budget_view_detail_row_list : paramètre objet comparison (deepObject) non repris ; company_project_budget_view_summary_row_list : paramètre objet comparison (deepObject) non repris ; company_project_document_list.filters_created_at : format date écarté (réglages [inputs] plain) ; company_project_document_list.filters_updated_at : format date écarté (réglages [inputs] plain) ; company_project_folder_blocking_summary_get.filters_created_at : format date écarté (réglages [inputs] plain) ; company_project_folder_blocking_summary_get.filters_updated_at : format date écarté (réglages [inputs] plain) ; company_project_folder_get.filters_created_at : format date écarté (réglages [inputs] plain) ; company_project_folder_get.filters_updated_at : format date écarté (réglages [inputs] plain) ; company_project_folder_list.filters_created_at : format date écarté (réglages [inputs] plain) ; company_project_folder_list.filters_updated_at : format date écarté (réglages [inputs] plain) ; company_project_root_folder_blocking_summary_get.filters_created_at : format date écarté (réglages [inputs] plain) ; company_project_root_folder_blocking_summary_get.filters_updated_at : format date écarté (réglages [inputs] plain) ; company_root_folder_blocking_summary_get.filters_created_at : format date écarté (réglages [inputs] plain) ; company_root_folder_blocking_summary_get.filters_updated_at : format date écarté (réglages [inputs] plain) ; company_trade_list.filters_updated_at : format date écarté (réglages [inputs] plain) ; company_user_create.user.country_code : règle country_code_iso2 déduite du nom ; company_user_list.filters_created_at : format date écarté (réglages [inputs] plain) ; company_user_list.filters_updated_at : format date écarté (réglages [inputs] plain) ; company_user_project_assignment_list.filters_by_program : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; company_user_project_assignment_list.filters_by_region : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; company_user_project_assignment_list.filters_by_stage : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; company_user_project_assignment_list.filters_by_type : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; company_user_sync_update.updates[].country_code : règle country_code_iso2 déduite du nom ; company_user_update.user.country_code : règle country_code_iso2 déduite du nom ; external_rfi_list.filters_updated_at : format date écarté (réglages [inputs] plain) ; file_create.file.custom_field_%{custom_field_definition_id} : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; file_update.file.custom_field_%{custom_field_definition_id} : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; folder_create.folder.custom_field_%{custom_field_definition_id} : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; folder_update.folder.custom_field_%{custom_field_definition_id} : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; image_list.filters_created_at : format date écarté (réglages [inputs] plain) ; image_list.filters_log_date : format date écarté (réglages [inputs] plain) ; image_list.filters_updated_at : format date écarté (réglages [inputs] plain) ; observation_item_create.observation.custom_field_%{custom_field_definition_id} : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; observation_item_list : paramètre objet filters[custom_fields] (deepObject) non repris ; observation_item_list.filters_created_at[] : format date écarté (réglages [inputs] plain) ; observation_item_list.filters_updated_at : format date écarté (réglages [inputs] plain) ; observation_item_update.observation.custom_field_%{custom_field_definition_id} : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; office_create.office.country_code : règle country_code_iso2 déduite du nom ; office_update.office.country_code : règle country_code_iso2 déduite du nom ; paramètre filter_groups non repris (réglages [inputs] query_omitted) ; paramètre filters non repris (réglages [inputs] query_omitted) ; paramètre group_by non repris (réglages [inputs] query_omitted) ; project_budgeted_production_quantity_create.budgeted_production_quantity.components[].scheme.steps[] : objet de plus de 4 niveaux, taille sérialisée bornée ; project_budgeted_production_quantity_create.budgeted_production_quantity.unit_of_measure : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; project_budgeted_production_quantity_delete.budgeted_production_quantity.components[].scheme.steps[] : objet de plus de 4 niveaux, taille sérialisée bornée ; project_budgeted_production_quantity_delete.budgeted_production_quantity.unit_of_measure : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; project_budgeted_production_quantity_ids_list.filters_updated_at : format date écarté (réglages [inputs] plain) ; project_budgeted_production_quantity_list.filters_updated_at : format date écarté (réglages [inputs] plain) ; project_budgeted_production_quantity_update.budgeted_production_quantity.components[].scheme.steps[] : objet de plus de 4 niveaux, taille sérialisée bornée ; project_budgeted_production_quantity_update.budgeted_production_quantity.unit_of_measure : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; project_create.project.country_code : règle country_code_iso2 déduite du nom ; project_crew_ids_list.filters_updated_at : format date écarté (réglages [inputs] plain) ; project_crew_list.filters_updated_at : format date écarté (réglages [inputs] plain) ; project_daily_construction_report_log_create.daily_construction_report_log.custom_field_%{custom_field_definition_id} : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; project_daily_construction_report_log_update.daily_construction_report_log.custom_field_%{custom_field_definition_id} : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; project_directory_filter_option_state_code_list.country_code : règle country_code_iso2 déduite du nom ; project_document_list.filters_created_at : format date écarté (réglages [inputs] plain) ; project_document_list.filters_updated_at : format date écarté (réglages [inputs] plain) ; project_drawing_revision_list.filters_updated_at : format date écarté (réglages [inputs] plain) ; project_drawing_revision_update.drawing_revision.custom_field_%{custom_field_definition_id} : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; project_list : paramètre objet filters[custom_fields] (deepObject) non repris ; project_list.filters_by_bid_type : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; project_list.filters_by_department : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; project_list.filters_by_office : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; project_list.filters_by_owner_type : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; project_list.filters_by_program : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; project_list.filters_by_region : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; project_list.filters_by_stage : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; project_list.filters_by_type : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; project_list.filters_created_at : format date écarté (réglages [inputs] plain) ; project_list.filters_updated_at : format date écarté (réglages [inputs] plain) ; project_location_list.filters_updated_at : format date écarté (réglages [inputs] plain) ; project_manpower_log_create.manpower_log.custom_field_%{custom_field_definition_id} : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; project_manpower_log_update.manpower_log.custom_field_%{custom_field_definition_id} : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; project_monitoring_resource_create.monitoring_resource.unit_of_measure : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; project_monitoring_resource_update.monitoring_resource.unit_of_measure : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; project_notes_log_create.notes_log.custom_field_%{custom_field_definition_id} : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; project_notes_log_update.notes_log.custom_field_%{custom_field_definition_id} : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; project_observation_response_log_list.filters_updated_at : format date écarté (réglages [inputs] plain) ; project_person_inactive_list.filters_country_code : règle country_code_iso2 déduite du nom ; project_person_list.filters_country_code : règle country_code_iso2 déduite du nom ; project_recycle_bin_observation_item_list.filters_updated_at : format date écarté (réglages [inputs] plain) ; project_rfi_create.rfi.custom_field_%{custom_field_definition_id} : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; project_rfi_create.rfi.question.attachments[] : format binary lu comme un texte ; project_rfi_export_get : paramètre objet table_config (deepObject) non repris ; project_rfi_list.filters_assigned_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; project_rfi_list.filters_ball_in_court_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; project_rfi_list.filters_cost_code_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; project_rfi_list.filters_created_at : format date écarté (réglages [inputs] plain) ; project_rfi_list.filters_current_revision : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; project_rfi_list.filters_for_location_id_with_sublocations : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; project_rfi_list.filters_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; project_rfi_list.filters_location_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; project_rfi_list.filters_number : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; project_rfi_list.filters_overdue : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; project_rfi_list.filters_prefix_stage_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; project_rfi_list.filters_priority : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; project_rfi_list.filters_received_from_login_information_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; project_rfi_list.filters_responsible_contractor_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; project_rfi_list.filters_rfi_manager_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; project_rfi_list.filters_status : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; project_rfi_list.filters_sub_job_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; project_rfi_list.filters_updated_at : format date écarté (réglages [inputs] plain) ; project_rfi_recycle_bin_get.filters_updated_at : format date écarté (réglages [inputs] plain) ; project_rfi_update.rfi.custom_field_%{custom_field_definition_id} : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; project_role_list.filters_created_at : format date-time écarté (réglages [inputs] plain) ; project_sync_update.updates[].country_code : règle country_code_iso2 déduite du nom ; project_update.project.country_code : règle country_code_iso2 déduite du nom ; project_update.project.custom_field_%{custom_field_definition_id} : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; project_user_create.user.country_code : règle country_code_iso2 déduite du nom ; project_user_list.filters_created_at : format date écarté (réglages [inputs] plain) ; project_user_list.filters_updated_at : format date écarté (réglages [inputs] plain) ; project_user_update.user.country_code : règle country_code_iso2 déduite du nom ; project_vendor_create.vendor.country_code : règle country_code_iso2 déduite du nom ; project_vendor_list.filters_updated_at : format date-time écarté (réglages [inputs] plain) ; project_vendor_update.vendor.country_code : règle country_code_iso2 déduite du nom ; project_visitor_log_create.visitor_log.custom_field_%{custom_field_definition_id} : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; project_visitor_log_update.visitor_log.custom_field_%{custom_field_definition_id} : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; punch_item_create.punch_item.custom_field_%{custom_field_definition_id} : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; punch_item_list.filters_created_at[] : format date écarté (réglages [inputs] plain) ; punch_item_list.filters_error_category : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; punch_item_list.filters_updated_at : format date écarté (réglages [inputs] plain) ; punch_item_update.punch_item.custom_field_%{custom_field_definition_id} : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; task_item_list.filters_created_at : format date écarté (réglages [inputs] plain) ; vendor_create.vendor.country_code : règle country_code_iso2 déduite du nom ; vendor_list.filters_created_at : format date-time écarté (réglages [inputs] plain) ; vendor_list.filters_updated_at : format date-time écarté (réglages [inputs] plain) ; vendor_sync_update.updates[].country_code : règle country_code_iso2 déduite du nom ; vendor_update.vendor.country_code : règle country_code_iso2 déduite du nom
- [x] `license` : licence de la spécification : aucune licence déclarée par la description : non recopiée dans le dépôt, lue pour les noms, chemins et schémas
- [x] `output` : GET /rest/v2.0/companies/{company_id}/projects/{project_id}/download_direct_entry_import_template : réponse binaire, rendue { size, content_type, content_base64 }
- [x] `pagination` : company_project_task_item_distribution_default_list : liste sans pagination reconnue (none) ; external_rfi_advanced_export_list : liste sans pagination reconnue (none) ; external_rfi_filter_connection_status_list : liste sans pagination reconnue (none) ; external_rfi_filter_current_revision_list : liste sans pagination reconnue (none) ; external_rfi_filter_option_list : liste sans pagination reconnue (none) ; external_rfi_filter_option_status_list : liste sans pagination reconnue (none) ; external_rfi_filter_sync_status_list : liste sans pagination reconnue (none) ; project_budget_change_list : liste sans pagination reconnue (none)
- [x] `rate_limit` : débit déclaré : {"burst": 10, "level": "app", "per_second": 1} (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs secrets retirés des réponses (output.redact) : /**/attachments/*/url (122), /**/snapshot/url (3), /*/url (1), /url (3), avatar (19), avatar_url (1), imageUrl (7), latest_revision_url (8), logo_url (14), photo_url (5), thumbnail_url (15)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : budget_line_item_sync_create, company_file_delete, company_financial_period_delete, company_financial_period_period_update, company_folder_delete, company_insurance_delete, company_insurance_sync_update, company_observation_template_bulk_update_update, company_pdf_template_config_delete, company_people_bulk_deactivate_create, company_program_delete, company_project_bid_type_delete, company_project_budget_column_direct_entry_delete, company_project_budget_column_select_option_delete, company_project_budget_line_item_delete, company_project_link_bulk_update_update, company_project_link_delete, company_project_owner_type_delete, company_project_project_membership_bulk_remove_delete, company_project_region_delete, company_project_stage_delete, company_project_task_item_comment_delete, company_project_type_delete, company_user_bulk_remove_create, company_user_bulk_remove_project_detail_update, company_user_bulk_update_project_detail_update, company_user_invite_send, company_user_sync_update, company_vendor_insurance_delete, company_vendor_insurance_sync_update, department_delete, file_delete, folder_delete, image_category_delete, image_delete, insurance_sync_update, observation_item_send_unsent_create, office_delete, project_accident_log_delete, project_budget_change_delete, project_budget_lock_create, project_budget_lock_delete, project_budgeted_production_quantity_delete, project_call_log_delete, project_crew_delete, project_daily_construction_report_log_delete, project_daily_log_bulk_update, project_daily_log_weather_log_delete, project_delay_log_delete, project_delivery_log_delete, project_distribution_group_delete, project_document_custom_tag_delete, project_drawing_area_delete, project_drawing_set_delete, project_drawing_upload_delete, project_dumpster_log_delete, project_equipment_log_delete, project_inspection_log_delete, project_instruction_delete, project_instruction_type_delete, project_insurance_delete, project_insurance_sync_update, project_location_delete, project_logo_delete, project_manpower_log_delete, project_manual_forecast_line_item_delete, project_monitoring_resource_delete, project_notes_log_delete, project_observation_item_delete, project_observation_template_bulk_update_update, project_observation_type_delete, project_plan_revision_log_delete, project_productivity_log_delete, project_project_membership_delete, project_quantity_log_delete, project_rfi_batch_update, project_rfi_recycle_update, project_rfi_reply_delete, project_role_delete, project_safety_violation_log_delete, project_sync_update, project_user_action_remove_delete, project_vendor_action_remove_delete, project_vendor_insurance_delete, project_vendor_insurance_sync_update, project_visitor_log_delete, project_waste_log_delete, project_work_log_delete, punch_item_delete, punch_item_send_all_unsent_create, punch_item_send_unsent_create, punch_item_type_delete, task_item_delete, task_item_send_unsent_create, vendor_sync_update
