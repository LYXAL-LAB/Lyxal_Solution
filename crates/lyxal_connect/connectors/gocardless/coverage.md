# Couverture du connecteur `gocardless`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : GoCardless API, version `2015-07-06` (OpenAPI 3.0.0)
* Empreinte de la spécification : `sha256:f7a45a03815b298698b015beec64864331f6eaec112ed7dc8badc7692a6b2616`
* Source : non notée
* Licence de la spécification : aucune licence déclarée par la description : non recopiée dans le dépôt (sha256 f7a45a03815b298698b015beec64864331f6eaec112ed7dc8badc7692a6b2616, relevée en décembre 2026), lue pour les noms, chemins et schémas
* Version du connecteur : `0.1.0`
* Opérations : 118 générées, 21 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `billing_requests` | `bank_authorisation_get` | `GET /bank_authorisations/{bank_authorisation_id}` | read | — | json_pointer |
| `billing_requests` | `billing_request_cancel` | `POST /billing_requests/{billing_request_id}/actions/cancel` | write | — | json_pointer |
| `billing_requests` | `billing_request_choose_currency` | `POST /billing_requests/{billing_request_id}/actions/choose_currency` | write | — | json_pointer |
| `billing_requests` | `billing_request_collect_bank_account` | `POST /billing_requests/{billing_request_id}/actions/collect_bank_account` | write | — | json_pointer |
| `billing_requests` | `billing_request_collect_customer_details` | `POST /billing_requests/{billing_request_id}/actions/collect_customer_details` | write | — | json_pointer |
| `billing_requests` | `billing_request_confirm_payer_details` | `POST /billing_requests/{billing_request_id}/actions/confirm_payer_details` | write | — | json_pointer |
| `billing_requests` | `billing_request_create` | `POST /billing_requests` | write | — | json_pointer |
| `billing_requests` | `billing_request_create_with_actions` | `POST /billing_requests/create_with_actions` | write | — | json_pointer |
| `billing_requests` | `billing_request_fallback` | `POST /billing_requests/{billing_request_id}/actions/fallback` | write | — | json_pointer |
| `billing_requests` | `billing_request_flow_create` | `POST /billing_request_flows` | write | — | json_pointer |
| `billing_requests` | `billing_request_fulfil` | `POST /billing_requests/{billing_request_id}/actions/fulfil` | write | — | json_pointer |
| `billing_requests` | `billing_request_get` | `GET /billing_requests/{billing_request_id}` | read | — | json_pointer |
| `billing_requests` | `billing_request_institution_list` | `GET /billing_requests/{billing_request_id}/institutions` | read | — | json_pointer |
| `billing_requests` | `billing_request_list` | `GET /billing_requests` | read | cursor_param | json_pointer |
| `billing_requests` | `billing_request_notify` | `POST /billing_requests/{billing_request_id}/actions/notify` | write | — | json_pointer |
| `billing_requests` | `billing_request_select_institution` | `POST /billing_requests/{billing_request_id}/actions/select_institution` | write | — | json_pointer |
| `billing_requests` | `billing_request_template_create` | `POST /billing_request_templates` | write | — | json_pointer |
| `billing_requests` | `billing_request_template_get` | `GET /billing_request_templates/{billing_request_template_id}` | read | — | json_pointer |
| `billing_requests` | `billing_request_template_list` | `GET /billing_request_templates` | read | cursor_param | json_pointer |
| `billing_requests` | `billing_request_template_update` | `PUT /billing_request_templates/{billing_request_template_id}` | write | — | json_pointer |
| `billing_requests` | `institution_list` | `GET /institutions` | read | — | json_pointer |
| `creditors` | `creditor_bank_account_create` | `POST /creditor_bank_accounts` | write | — | json_pointer |
| `creditors` | `creditor_bank_account_disable` | `POST /creditor_bank_accounts/{creditor_bank_account_id}/actions/disable` | write | — | json_pointer |
| `creditors` | `creditor_bank_account_get` | `GET /creditor_bank_accounts/{creditor_bank_account_id}` | read | — | json_pointer |
| `creditors` | `creditor_bank_account_list` | `GET /creditor_bank_accounts` | read | cursor_param | json_pointer |
| `creditors` | `creditor_create` | `POST /creditors` | write | — | json_pointer |
| `creditors` | `creditor_get` | `GET /creditors/{creditor_id}` | read | — | json_pointer |
| `creditors` | `creditor_list` | `GET /creditors` | read | cursor_param | json_pointer |
| `creditors` | `creditor_logo_create` | `POST /branding/logos` | write | — | json_pointer |
| `creditors` | `creditor_payer_theme_create` | `POST /branding/payer_themes` | write | — | json_pointer |
| `creditors` | `creditor_update` | `PUT /creditors/{creditor_id}` | write | — | json_pointer |
| `creditors` | `negative_balance_limit_list` | `GET /negative_balance_limits` | read | cursor_param | json_pointer |
| `creditors` | `scheme_identifier_create` | `POST /scheme_identifiers` | write | — | json_pointer |
| `creditors` | `scheme_identifier_get` | `GET /scheme_identifiers/{scheme_identifier_id}` | read | — | json_pointer |
| `creditors` | `scheme_identifier_list` | `GET /scheme_identifiers` | read | cursor_param | json_pointer |
| `creditors` | `verification_detail_create` | `POST /verification_details` | write | — | json_pointer |
| `creditors` | `verification_detail_list` | `GET /verification_details` | read | cursor_param | json_pointer |
| `creditors` | `webhook_get` | `GET /webhooks/{webhook_id}` | read | — | json_pointer |
| `creditors` | `webhook_list` | `GET /webhooks` | read | cursor_param | json_pointer |
| `creditors` | `webhook_retry` | `POST /webhooks/{webhook_id}/actions/retry` | write | — | json_pointer |
| `customers` | `bank_account_holder_verification_create` | `POST /bank_account_holder_verifications` | write | — | json_pointer |
| `customers` | `bank_account_holder_verification_get` | `GET /bank_account_holder_verifications/{bank_account_holder_verification_id}` | read | — | json_pointer |
| `customers` | `bank_details_lookup` | `POST /bank_details_lookups` | write | — | json_pointer |
| `customers` | `block_create` | `POST /blocks` | write | — | json_pointer |
| `customers` | `block_create_by_reference` | `POST /blocks/block_by_ref` | write | — | json_pointer |
| `customers` | `block_disable` | `POST /blocks/{block_id}/actions/disable` | write | — | json_pointer |
| `customers` | `block_enable` | `POST /blocks/{block_id}/actions/enable` | write | — | json_pointer |
| `customers` | `block_get` | `GET /blocks/{block_id}` | read | — | json_pointer |
| `customers` | `block_list` | `GET /blocks` | read | cursor_param | json_pointer |
| `customers` | `customer_bank_account_create` | `POST /customer_bank_accounts` | write | — | json_pointer |
| `customers` | `customer_bank_account_disable` | `POST /customer_bank_accounts/{customer_bank_account_id}/actions/disable` | write | — | json_pointer |
| `customers` | `customer_bank_account_get` | `GET /customer_bank_accounts/{customer_bank_account_id}` | read | — | json_pointer |
| `customers` | `customer_bank_account_list` | `GET /customer_bank_accounts` | read | cursor_param | json_pointer |
| `customers` | `customer_bank_account_update` | `PUT /customer_bank_accounts/{customer_bank_account_id}` | write | — | json_pointer |
| `customers` | `customer_create` | `POST /customers` | write | — | json_pointer |
| `customers` | `customer_date_of_birth_submit` | `POST /customers/{customer_id}/date_of_birth` | write | — | json_pointer |
| `customers` | `customer_delete` | `DELETE /customers/{customer_id}` | write | — | json_pointer |
| `customers` | `customer_get` | `GET /customers/{customer_id}` | read | — | json_pointer |
| `customers` | `customer_list` | `GET /customers` | read | cursor_param | json_pointer |
| `customers` | `customer_notification_handle` | `POST /customer_notifications/{customer_notification_id}/actions/handle` | write | — | json_pointer |
| `customers` | `customer_update` | `PUT /customers/{customer_id}` | write | — | json_pointer |
| `customers` | `transferred_mandate_get` | `GET /transferred_mandates/{mandate_id}` | read | — | json_pointer |
| `mandates` | `funds_availability_get` | `GET /funds_availability/{mandate_id}` | read | — | json_pointer |
| `mandates` | `mandate_cancel` | `POST /mandates/{mandate_id}/actions/cancel` | write | — | json_pointer |
| `mandates` | `mandate_create` | `POST /mandates` | write | — | json_pointer |
| `mandates` | `mandate_get` | `GET /mandates/{mandate_id}` | read | — | json_pointer |
| `mandates` | `mandate_import_cancel` | `POST /mandate_imports/{mandate_import_id}/actions/cancel` | write | — | json_pointer |
| `mandates` | `mandate_import_create` | `POST /mandate_imports` | write | — | json_pointer |
| `mandates` | `mandate_import_entry_create` | `POST /mandate_import_entries` | write | — | json_pointer |
| `mandates` | `mandate_import_entry_list` | `GET /mandate_import_entries` | read | cursor_param | json_pointer |
| `mandates` | `mandate_import_get` | `GET /mandate_imports/{mandate_import_id}` | read | — | json_pointer |
| `mandates` | `mandate_import_submit` | `POST /mandate_imports/{mandate_import_id}/actions/submit` | write | — | json_pointer |
| `mandates` | `mandate_list` | `GET /mandates` | read | cursor_param | json_pointer |
| `mandates` | `mandate_reinstate` | `POST /mandates/{mandate_id}/actions/reinstate` | write | — | json_pointer |
| `mandates` | `mandate_update` | `PUT /mandates/{mandate_id}` | write | — | json_pointer |
| `outbound_payments` | `outbound_payment_get` | `GET /outbound_payments/{outbound_payment_id}` | read | — | json_pointer |
| `outbound_payments` | `outbound_payment_import_entry_list` | `GET /outbound_payment_import_entries` | read | cursor_param | json_pointer |
| `outbound_payments` | `outbound_payment_import_get` | `GET /outbound_payment_imports/{outbound_payment_import_id}` | read | — | json_pointer |
| `outbound_payments` | `outbound_payment_import_list` | `GET /outbound_payment_imports` | read | cursor_param | json_pointer |
| `outbound_payments` | `outbound_payment_list` | `GET /outbound_payments` | read | cursor_param | json_pointer |
| `outbound_payments` | `outbound_payment_stats` | `GET /outbound_payments/stats` | read | — | json_pointer |
| `outbound_payments` | `payment_account_get` | `GET /payment_accounts/{payment_account_id}` | read | — | json_pointer |
| `outbound_payments` | `payment_account_list` | `GET /payment_accounts` | read | cursor_param | json_pointer |
| `outbound_payments` | `payment_account_transaction_get` | `GET /payment_account_transactions/{payment_account_transaction_id}` | read | — | json_pointer |
| `outbound_payments` | `payment_account_transaction_list` | `GET /payment_accounts/{payment_account_transaction_id}/transactions` | read | cursor_param | json_pointer |
| `payments` | `event_get` | `GET /events/{event_id}` | read | — | json_pointer |
| `payments` | `event_list` | `GET /events` | read | cursor_param | json_pointer |
| `payments` | `payment_cancel` | `POST /payments/{payment_id}/actions/cancel` | write | — | json_pointer |
| `payments` | `payment_create` | `POST /payments` | write | — | json_pointer |
| `payments` | `payment_get` | `GET /payments/{payment_id}` | read | — | json_pointer |
| `payments` | `payment_list` | `GET /payments` | read | cursor_param | json_pointer |
| `payments` | `payment_retry` | `POST /payments/{payment_id}/actions/retry` | write | — | json_pointer |
| `payments` | `payment_update` | `PUT /payments/{payment_id}` | write | — | json_pointer |
| `payments` | `refund_create` | `POST /refunds` | write | — | json_pointer |
| `payments` | `refund_get` | `GET /refunds/{refund_id}` | read | — | json_pointer |
| `payments` | `refund_list` | `GET /refunds` | read | cursor_param | json_pointer |
| `payments` | `refund_update` | `PUT /refunds/{refund_id}` | write | — | json_pointer |
| `payouts` | `balance_list` | `GET /balances` | read | cursor_param | json_pointer |
| `payouts` | `currency_exchange_rate_list` | `GET /currency_exchange_rates` | read | cursor_param | json_pointer |
| `payouts` | `payout_get` | `GET /payouts/{payout_id}` | read | — | json_pointer |
| `payouts` | `payout_item_list` | `GET /payout_items` | read | cursor_param | json_pointer |
| `payouts` | `payout_list` | `GET /payouts` | read | cursor_param | json_pointer |
| `payouts` | `payout_update` | `PUT /payouts/{payout_id}` | write | — | json_pointer |
| `payouts` | `tax_rate_get` | `GET /tax_rates/{tax_rate_id}` | read | — | json_pointer |
| `payouts` | `tax_rate_list` | `GET /tax_rates` | read | cursor_param | json_pointer |
| `subscriptions` | `instalment_schedule_cancel` | `POST /instalment_schedules/{instalment_schedule_id}/actions/cancel` | write | — | json_pointer |
| `subscriptions` | `instalment_schedule_create_with_dates` | `POST /instalment_schedules/create_with_dates` | write | — | json_pointer |
| `subscriptions` | `instalment_schedule_create_with_schedule` | `POST /instalment_schedules/create_with_schedule` | write | — | json_pointer |
| `subscriptions` | `instalment_schedule_get` | `GET /instalment_schedules/{instalment_schedule_id}` | read | — | json_pointer |
| `subscriptions` | `instalment_schedule_list` | `GET /instalment_schedules` | read | cursor_param | json_pointer |
| `subscriptions` | `instalment_schedule_update` | `PUT /instalment_schedules/{instalment_schedule_id}` | write | — | json_pointer |
| `subscriptions` | `subscription_cancel` | `POST /subscriptions/{subscription_id}/actions/cancel` | write | — | json_pointer |
| `subscriptions` | `subscription_create` | `POST /subscriptions` | write | — | json_pointer |
| `subscriptions` | `subscription_get` | `GET /subscriptions/{subscription_id}` | read | — | json_pointer |
| `subscriptions` | `subscription_list` | `GET /subscriptions` | read | cursor_param | json_pointer |
| `subscriptions` | `subscription_pause` | `POST /subscriptions/{subscription_id}/actions/pause` | write | — | json_pointer |
| `subscriptions` | `subscription_resume` | `POST /subscriptions/{subscription_id}/actions/resume` | write | — | json_pointer |
| `subscriptions` | `subscription_update` | `PUT /subscriptions/{subscription_id}` | write | — | json_pointer |

Écrites à la main et gardées : `creditor_whoami`.

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `GET /bank_account_details/{customer_bank_account_id}` | coordonnées bancaires chiffrées pour une clé propre à l'organisation (JSON Web Encryption), offre réservée | réglages |
| `GET /exports` | fichiers rendus par une adresse de téléchargement signée, offre GoCardless Embed | réglages |
| `GET /exports/{export_id}` | fichiers rendus par une adresse de téléchargement signée, offre GoCardless Embed | réglages |
| `GET /payer_authorisations/{payer_authorisation_id}` | dépréciée par la spécification | automatique |
| `GET /redirect_flows/{redirect_flow_id}` | dépréciée par la spécification | automatique |
| `POST /bank_authorisations` | réservé aux parcours de paiement agréés (procédure de conformité) ; passer par une demande et sa page | réglages |
| `POST /billing_request_flows/{billing_request_flow_id}/actions/initialise` | rend un jeton de session, pour la page JavaScript de GoCardless seulement | réglages |
| `POST /mandate_pdfs` | fichier rendu par une adresse de téléchargement temporaire | réglages |
| `POST /outbound_payment_imports` | virement sortant : requête signée exigée (ECDSA P-521, RFC 9421), signature non offerte | réglages |
| `POST /outbound_payments` | virement sortant : requête signée exigée (ECDSA P-521, RFC 9421), signature non offerte | réglages |
| `POST /outbound_payments/withdrawal` | virement sortant : requête signée exigée (ECDSA P-521, RFC 9421), signature non offerte | réglages |
| `POST /outbound_payments/{outbound_payment_id}/actions/approve` | virement sortant : requête signée exigée (ECDSA P-521, RFC 9421), signature non offerte | réglages |
| `POST /outbound_payments/{outbound_payment_id}/actions/cancel` | virement sortant : requête signée exigée (ECDSA P-521, RFC 9421), signature non offerte | réglages |
| `POST /payer_authorisations` | dépréciée par la spécification | automatique |
| `POST /payer_authorisations/{payer_authorisation_id}/actions/confirm` | dépréciée par la spécification | automatique |
| `POST /payer_authorisations/{payer_authorisation_id}/actions/submit` | dépréciée par la spécification | automatique |
| `POST /redirect_flows` | dépréciée par la spécification | automatique |
| `POST /redirect_flows/{redirect_flow_id}/actions/complete` | dépréciée par la spécification | automatique |
| `POST /scenario_simulators/{scenario_simulator_id}/actions/run` | simulateur du bac à sable, sans effet en production | réglages |
| `PUT /outbound_payments/{outbound_payment_id}` | virement sortant : requête signée exigée (ECDSA P-521, RFC 9421), signature non offerte | réglages |
| `PUT /payer_authorisations/{payer_authorisation_id}` | dépréciée par la spécification | automatique |

## Écarts depuis la génération précédente

Première génération (version `0.1.0`, spécification `2015-07-06`).

## Points à relire

- [x] `auth` : moyens bearer, oauth2_code : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai creditor_whoami ; « qui suis-je » creditor_whoami
- [x] `excluded` : exclusions automatiques à confirmer (ou opérations à écrire à la main) : GET /payer_authorisations/{payer_authorisation_id}, GET /redirect_flows/{redirect_flow_id}, POST /payer_authorisations, POST /payer_authorisations/{payer_authorisation_id}/actions/confirm, POST /payer_authorisations/{payer_authorisation_id}/actions/submit, POST /redirect_flows, POST /redirect_flows/{redirect_flow_id}/actions/complete, PUT /payer_authorisations/{payer_authorisation_id}
- [x] `i18n` : clés lyxal_i18n connect.gocardless.name, connect.gocardless.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : DELETE /customers/{customer_id} : propriétés du corps non reprises (réglages [inputs.body_omitted]) : customers ; balance_list.limit : texte de la spécification lu comme un entier (réglages [inputs] integers) ; bank_details_lookup.bank_details_lookups.country_code : règle country_code_iso2 déduite du nom ; bank_details_lookup.bank_details_lookups.iban : règle iban déduite du nom ; billing_request_choose_currency.billing_requests.currency : règle currency_code déduite du nom ; billing_request_collect_bank_account.billing_requests.country_code : règle country_code_iso2 déduite du nom ; billing_request_collect_bank_account.billing_requests.currency : règle currency_code déduite du nom ; billing_request_collect_bank_account.billing_requests.iban : règle iban déduite du nom ; billing_request_collect_customer_details.billing_requests.customer_billing_detail.country_code : règle country_code_iso2 déduite du nom ; billing_request_create.billing_requests.account_information_request.country_code : règle country_code_iso2 déduite du nom ; billing_request_create.billing_requests.instalment_schedule_request.app_fee : oneOf : integer ou texte, forme typée seule admise ; billing_request_create.billing_requests.instalment_schedule_request.currency : règle currency_code déduite du nom ; billing_request_create.billing_requests.instalment_schedule_request.instalments_with_dates[].amount : oneOf : integer ou texte, forme typée seule admise ; billing_request_create.billing_requests.instalment_schedule_request.total_amount : oneOf : integer ou texte, forme typée seule admise ; billing_request_create.billing_requests.mandate_request.constraints.periodic_limits[] : objet de plus de 4 niveaux, taille sérialisée bornée ; billing_request_create.billing_requests.mandate_request.currency : règle currency_code déduite du nom ; billing_request_create.billing_requests.payment_request.amount : oneOf : integer ou texte, forme typée seule admise ; billing_request_create.billing_requests.payment_request.app_fee : oneOf : integer ou texte, forme typée seule admise ; billing_request_create.billing_requests.payment_request.currency : règle currency_code déduite du nom ; billing_request_create.billing_requests.subscription_request.amount : oneOf : integer ou texte, forme typée seule admise ; billing_request_create.billing_requests.subscription_request.app_fee : oneOf : integer ou texte, forme typée seule admise ; billing_request_create.billing_requests.subscription_request.count : oneOf : integer ou texte, forme typée seule admise ; billing_request_create.billing_requests.subscription_request.currency : règle currency_code déduite du nom ; billing_request_create.billing_requests.subscription_request.day_of_month : oneOf : integer ou texte, forme typée seule admise ; billing_request_create.billing_requests.subscription_request.interval : oneOf : integer ou texte, forme typée seule admise ; billing_request_create_with_actions.billing_request_with_actions.actions.collect_bank_account.country_code : règle country_code_iso2 déduite du nom ; billing_request_create_with_actions.billing_request_with_actions.actions.collect_bank_account.currency : règle currency_code déduite du nom ; billing_request_create_with_actions.billing_request_with_actions.actions.collect_bank_account.iban : règle iban déduite du nom ; billing_request_create_with_actions.billing_request_with_actions.actions.collect_customer_details.customer_billing_detail.country_code : règle country_code_iso2 déduite du nom ; billing_request_create_with_actions.billing_request_with_actions.actions.select_institution.country_code : règle country_code_iso2 déduite du nom ; billing_request_create_with_actions.billing_request_with_actions.mandate_request.constraints.periodic_limits[] : objet de plus de 4 niveaux, taille sérialisée bornée ; billing_request_create_with_actions.billing_request_with_actions.mandate_request.currency : règle currency_code déduite du nom ; billing_request_create_with_actions.billing_request_with_actions.payment_request.amount : oneOf : integer ou texte, forme typée seule admise ; billing_request_create_with_actions.billing_request_with_actions.payment_request.app_fee : oneOf : integer ou texte, forme typée seule admise ; billing_request_create_with_actions.billing_request_with_actions.payment_request.currency : règle currency_code déduite du nom ; billing_request_flow_create.billing_request_flows.prefilled_customer.country_code : règle country_code_iso2 déduite du nom ; billing_request_institution_list.country_code : règle country_code_iso2 déduite du nom ; billing_request_institution_list.ids : oneOf : texte ou liste, texte seul admis ; billing_request_list.limit : texte de la spécification lu comme un entier (réglages [inputs] integers) ; billing_request_select_institution.billing_requests.country_code : règle country_code_iso2 déduite du nom ; billing_request_template_create.billing_request_templates.mandate_request_currency : règle currency_code déduite du nom ; billing_request_template_create.billing_request_templates.payment_request_currency : règle currency_code déduite du nom ; billing_request_template_list.limit : texte de la spécification lu comme un entier (réglages [inputs] integers) ; billing_request_template_update.billing_request_templates.mandate_request_currency : règle currency_code déduite du nom ; billing_request_template_update.billing_request_templates.payment_request_currency : règle currency_code déduite du nom ; block_list.limit : texte de la spécification lu comme un entier (réglages [inputs] integers) ; creditor_bank_account_create.creditor_bank_accounts.country_code : règle country_code_iso2 déduite du nom ; creditor_bank_account_create.creditor_bank_accounts.currency : règle currency_code déduite du nom ; creditor_bank_account_create.creditor_bank_accounts.iban : règle iban déduite du nom ; creditor_bank_account_list.enabled : anyOf : boolean ou texte, forme typée seule admise ; creditor_bank_account_list.limit : texte de la spécification lu comme un entier (réglages [inputs] integers) ; creditor_create.creditors.country_code : règle country_code_iso2 déduite du nom ; creditor_list.limit : texte de la spécification lu comme un entier (réglages [inputs] integers) ; creditor_update.creditors.country_code : règle country_code_iso2 déduite du nom ; currency_exchange_rate_list.limit : texte de la spécification lu comme un entier (réglages [inputs] integers) ; customer_bank_account_create.customer_bank_accounts.country_code : règle country_code_iso2 déduite du nom ; customer_bank_account_create.customer_bank_accounts.currency : règle currency_code déduite du nom ; customer_bank_account_create.customer_bank_accounts.iban : règle iban déduite du nom ; customer_bank_account_list.enabled : anyOf : boolean ou texte, forme typée seule admise ; customer_bank_account_list.limit : texte de la spécification lu comme un entier (réglages [inputs] integers) ; customer_create.customers.country_code : règle country_code_iso2 déduite du nom ; customer_list.limit : texte de la spécification lu comme un entier (réglages [inputs] integers) ; customer_update.customers.country_code : règle country_code_iso2 déduite du nom ; event_list.limit : texte de la spécification lu comme un entier (réglages [inputs] integers) ; instalment_schedule_create_with_dates.instalment_schedules.app_fee : oneOf : integer ou texte, forme typée seule admise ; instalment_schedule_create_with_dates.instalment_schedules.instalments[].amount : oneOf : integer ou texte, forme typée seule admise ; instalment_schedule_create_with_dates.instalment_schedules.total_amount : oneOf : integer ou texte, forme typée seule admise ; instalment_schedule_create_with_schedule.instalment_schedules.app_fee : oneOf : integer ou texte, forme typée seule admise ; instalment_schedule_create_with_schedule.instalment_schedules.total_amount : oneOf : integer ou texte, forme typée seule admise ; instalment_schedule_list.limit : texte de la spécification lu comme un entier (réglages [inputs] integers) ; instalment_schedule_list.status : oneOf : texte ou liste, texte seul admis ; institution_list.country_code : règle country_code_iso2 déduite du nom ; mandate_import_entry_create.mandate_import_entries.bank_account.country_code : règle country_code_iso2 déduite du nom ; mandate_import_entry_create.mandate_import_entries.bank_account.iban : règle iban déduite du nom ; mandate_import_entry_create.mandate_import_entries.customer.country_code : règle country_code_iso2 déduite du nom ; mandate_import_entry_list.limit : texte de la spécification lu comme un entier (réglages [inputs] integers) ; mandate_list.include : oneOf : texte ou liste, texte seul admis ; mandate_list.limit : texte de la spécification lu comme un entier (réglages [inputs] integers) ; mandate_list.scheme : oneOf : texte ou liste, texte seul admis ; mandate_list.status : oneOf : texte ou liste, texte seul admis ; negative_balance_limit_list.limit : texte de la spécification lu comme un entier (réglages [inputs] integers) ; outbound_payment_import_entry_list.limit : texte de la spécification lu comme un entier (réglages [inputs] integers) ; outbound_payment_import_list.limit : texte de la spécification lu comme un entier (réglages [inputs] integers) ; outbound_payment_list.limit : texte de la spécification lu comme un entier (réglages [inputs] integers) ; paramètre before non repris (réglages [inputs] query_omitted) ; payment_account_list.limit : texte de la spécification lu comme un entier (réglages [inputs] integers) ; payment_account_transaction_list.limit : texte de la spécification lu comme un entier (réglages [inputs] integers) ; payment_create.payments.amount : oneOf : integer ou texte, forme typée seule admise ; payment_create.payments.app_fee : oneOf : integer ou texte, forme typée seule admise ; payment_list.include : oneOf : texte ou liste, texte seul admis ; payment_list.limit : texte de la spécification lu comme un entier (réglages [inputs] integers) ; payout_item_list.limit : texte de la spécification lu comme un entier (réglages [inputs] integers) ; payout_list : paramètre objet metadata (deepObject) non repris ; payout_list.limit : texte de la spécification lu comme un entier (réglages [inputs] integers) ; refund_create.refunds.amount : oneOf : integer ou texte, forme typée seule admise ; refund_create.refunds.total_amount_confirmation : oneOf : integer ou texte, forme typée seule admise ; refund_list.limit : texte de la spécification lu comme un entier (réglages [inputs] integers) ; scheme_identifier_list.limit : texte de la spécification lu comme un entier (réglages [inputs] integers) ; subscription_create.subscriptions.amount : oneOf : integer ou texte, forme typée seule admise ; subscription_create.subscriptions.app_fee : oneOf : integer ou texte, forme typée seule admise ; subscription_create.subscriptions.count : oneOf : integer ou texte, forme typée seule admise ; subscription_create.subscriptions.currency : règle currency_code déduite du nom ; subscription_create.subscriptions.day_of_month : oneOf : integer ou texte, forme typée seule admise ; subscription_create.subscriptions.interval : oneOf : integer ou texte, forme typée seule admise ; subscription_list.limit : texte de la spécification lu comme un entier (réglages [inputs] integers) ; subscription_list.status : oneOf : texte ou liste, texte seul admis ; subscription_update.subscriptions.amount : oneOf : integer ou texte, forme typée seule admise ; subscription_update.subscriptions.app_fee : oneOf : integer ou texte, forme typée seule admise ; tax_rate_list.limit : texte de la spécification lu comme un entier (réglages [inputs] integers) ; verification_detail_create.verification_details.directors[].country_code : règle country_code_iso2 déduite du nom ; verification_detail_list.limit : texte de la spécification lu comme un entier (réglages [inputs] integers) ; webhook_list.is_test : anyOf : boolean ou texte, forme typée seule admise ; webhook_list.limit : texte de la spécification lu comme un entier (réglages [inputs] integers) ; webhook_list.successful : anyOf : boolean ou texte, forme typée seule admise
- [x] `license` : licence de la spécification : aucune licence déclarée par la description : non recopiée dans le dépôt (sha256 f7a45a03815b298698b015beec64864331f6eaec112ed7dc8badc7692a6b2616, relevée en décembre 2026), lue pour les noms, chemins et schémas
- [x] `polling` : déclencheurs polling proposés (opération de liste à réponse propre { items, cursor }, CONNECTORS.md §15) : outbound_payment_list (created_from)
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 20} (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs secrets retirés des réponses (output.redact) : bank_account_token (18), session_token (1) ; entrées au nom secret acceptées avec leur raison ([secrets.inputs]) : customer_bank_account_token
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : billing_request_collect_bank_account, billing_request_confirm_payer_details, billing_request_create_with_actions, billing_request_fallback, billing_request_fulfil, creditor_bank_account_create, creditor_bank_account_disable, creditor_payer_theme_create, customer_bank_account_create, customer_bank_account_disable, customer_delete, instalment_schedule_cancel, instalment_schedule_create_with_dates, instalment_schedule_create_with_schedule, mandate_cancel, mandate_create, mandate_import_submit, mandate_reinstate, payment_cancel, payment_create, payment_retry, payment_update, payout_update, refund_create, refund_update, subscription_cancel, subscription_create, subscription_pause, subscription_resume, subscription_update
