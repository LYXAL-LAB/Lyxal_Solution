# Couverture du connecteur `mollie`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Mollie API, version `1.0.0` (OpenAPI 3.1.0)
* Empreinte de la spécification : `sha256:19bb118e40d7ee23cc1e91d2eab1480e06639a9fe0609d6d9b24df6a592ae4c9`
* Source : non notée
* Licence de la spécification : Creative Commons BY-NC-SA 4.0, usage non commercial seulement : non recopiée dans le dépôt (sha256 19bb118e40d7ee23cc1e91d2eab1480e06639a9fe0609d6d9b24df6a592ae4c9, relevée en décembre 2026), lue pour les noms, chemins et schémas
* Version du connecteur : `0.1.0`
* Opérations : 153 générées, 16 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `accounting` | `balance_get` | `GET /v2/balances/{balanceId}` | read | — | json_pointer |
| `accounting` | `balance_list` | `GET /v2/balances` | read | next_url | json_pointer |
| `accounting` | `balance_primary_get` | `GET /v2/balances/primary` | read | — | json_pointer |
| `accounting` | `balance_report_get` | `GET /v2/balances/{balanceId}/report` | read | — | json_pointer |
| `accounting` | `balance_transaction_list` | `GET /v2/balances/{balanceId}/transactions` | read | next_url | json_pointer |
| `accounting` | `invoice_get` | `GET /v2/invoices/{invoiceId}` | read | — | json_pointer |
| `accounting` | `invoice_list` | `GET /v2/invoices` | read | next_url | json_pointer |
| `accounting` | `payout_cancel` | `DELETE /v2/payouts/{payoutId}` | write | — | json_pointer |
| `accounting` | `payout_create` | `POST /v2/payouts` | write | — | json_pointer |
| `accounting` | `payout_get` | `GET /v2/payouts/{payoutId}` | read | — | json_pointer |
| `accounting` | `payout_list` | `GET /v2/payouts` | read | next_url | json_pointer |
| `accounting` | `sales_invoice_create` | `POST /v2/sales-invoices` | write | — | json_pointer |
| `accounting` | `sales_invoice_delete` | `DELETE /v2/sales-invoices/{salesInvoiceId}` | write | — | json_pointer |
| `accounting` | `sales_invoice_get` | `GET /v2/sales-invoices/{salesInvoiceId}` | read | — | json_pointer |
| `accounting` | `sales_invoice_list` | `GET /v2/sales-invoices` | read | next_url | json_pointer |
| `accounting` | `sales_invoice_update` | `PATCH /v2/sales-invoices/{salesInvoiceId}` | write | — | json_pointer |
| `accounting` | `settlement_capture_list` | `GET /v2/settlements/{settlementId}/captures` | read | next_url | json_pointer |
| `accounting` | `settlement_chargeback_list` | `GET /v2/settlements/{settlementId}/chargebacks` | read | next_url | json_pointer |
| `accounting` | `settlement_get` | `GET /v2/settlements/{settlementId}` | read | — | json_pointer |
| `accounting` | `settlement_list` | `GET /v2/settlements` | read | next_url | json_pointer |
| `accounting` | `settlement_next_get` | `GET /v2/settlements/next` | read | — | json_pointer |
| `accounting` | `settlement_open_get` | `GET /v2/settlements/open` | read | — | json_pointer |
| `accounting` | `settlement_payment_list` | `GET /v2/settlements/{settlementId}/payments` | read | next_url | json_pointer |
| `accounting` | `settlement_refund_list` | `GET /v2/settlements/{settlementId}/refunds` | read | next_url | json_pointer |
| `business_accounts` | `draft_transfer_cancel` | `DELETE /v2/business-accounts/draft-transfers/{draftTransferId}` | write | — | json_pointer |
| `business_accounts` | `draft_transfer_create` | `POST /v2/business-accounts/draft-transfers` | write | — | json_pointer |
| `business_accounts` | `draft_transfer_get` | `GET /v2/business-accounts/draft-transfers/{draftTransferId}` | read | — | json_pointer |
| `business_accounts` | `draft_transfer_list` | `GET /v2/business-accounts/draft-transfers` | read | next_url | json_pointer |
| `business_accounts` | `payee_verify` | `POST /v2/business-accounts/payee-verifications` | write | — | json_pointer |
| `business_accounts` | `transfer_get` | `GET /v2/business-accounts/transfers/{businessAccountsTransferId}` | read | — | json_pointer |
| `customers` | `customer_create` | `POST /v2/customers` | write | — | json_pointer |
| `customers` | `customer_delete` | `DELETE /v2/customers/{customerId}` | write | — | json_pointer |
| `customers` | `customer_get` | `GET /v2/customers/{customerId}` | read | — | json_pointer |
| `customers` | `customer_list` | `GET /v2/customers` | read | next_url | json_pointer |
| `customers` | `customer_mandate_create` | `POST /v2/customers/{customerId}/mandates` | write | — | json_pointer |
| `customers` | `customer_mandate_get` | `GET /v2/customers/{customerId}/mandates/{mandateId}` | read | — | json_pointer |
| `customers` | `customer_mandate_list` | `GET /v2/customers/{customerId}/mandates` | read | next_url | json_pointer |
| `customers` | `customer_mandate_revoke` | `DELETE /v2/customers/{customerId}/mandates/{mandateId}` | write | — | json_pointer |
| `customers` | `customer_payment_create` | `POST /v2/customers/{customerId}/payments` | write | — | json_pointer |
| `customers` | `customer_payment_list` | `GET /v2/customers/{customerId}/payments` | read | next_url | json_pointer |
| `customers` | `customer_subscription_cancel` | `DELETE /v2/customers/{customerId}/subscriptions/{subscriptionId}` | write | — | json_pointer |
| `customers` | `customer_subscription_create` | `POST /v2/customers/{customerId}/subscriptions` | write | — | json_pointer |
| `customers` | `customer_subscription_get` | `GET /v2/customers/{customerId}/subscriptions/{subscriptionId}` | read | — | json_pointer |
| `customers` | `customer_subscription_list` | `GET /v2/customers/{customerId}/subscriptions` | read | next_url | json_pointer |
| `customers` | `customer_subscription_payment_list` | `GET /v2/customers/{customerId}/subscriptions/{subscriptionId}/payments` | read | next_url | json_pointer |
| `customers` | `customer_subscription_update` | `PATCH /v2/customers/{customerId}/subscriptions/{subscriptionId}` | write | — | json_pointer |
| `customers` | `customer_update` | `PATCH /v2/customers/{customerId}` | write | — | json_pointer |
| `customers` | `subscription_list` | `GET /v2/subscriptions` | read | next_url | json_pointer |
| `organization` | `capability_list` | `GET /v2/capabilities` | read | — | json_pointer |
| `organization` | `onboarding_status_get` | `GET /v2/onboarding/me` | read | — | json_pointer |
| `organization` | `onboarding_submit` | `POST /v2/onboarding/me` | write | — | json_pointer |
| `organization` | `organization_current_get` | `GET /v2/organizations/me` | read | — | json_pointer |
| `organization` | `organization_get` | `GET /v2/organizations/{organizationId}` | read | — | json_pointer |
| `organization` | `partner_status_get` | `GET /v2/organizations/me/partner` | read | — | json_pointer |
| `organization` | `permission_get` | `GET /v2/permissions/{permissionId}` | read | — | json_pointer |
| `organization` | `permission_list` | `GET /v2/permissions` | read | — | json_pointer |
| `organization` | `profile_create` | `POST /v2/profiles` | write | — | json_pointer |
| `organization` | `profile_current_get` | `GET /v2/profiles/me` | read | — | json_pointer |
| `organization` | `profile_delete` | `DELETE /v2/profiles/{profileId}` | write | — | json_pointer |
| `organization` | `profile_get` | `GET /v2/profiles/{profileId}` | read | — | json_pointer |
| `organization` | `profile_list` | `GET /v2/profiles` | read | next_url | json_pointer |
| `organization` | `profile_update` | `PATCH /v2/profiles/{profileId}` | write | — | json_pointer |
| `organization` | `webhook_delete` | `DELETE /v2/webhooks/{webhookId}` | write | — | json_pointer |
| `organization` | `webhook_event_get` | `GET /v2/events/{webhookEventId}` | read | — | json_pointer |
| `organization` | `webhook_get` | `GET /v2/webhooks/{webhookId}` | read | — | json_pointer |
| `organization` | `webhook_list` | `GET /v2/webhooks` | read | next_url | json_pointer |
| `organization` | `webhook_test` | `POST /v2/webhooks/{webhookId}/ping` | write | — | json_pointer |
| `organization` | `webhook_update` | `PATCH /v2/webhooks/{webhookId}` | write | — | json_pointer |
| `partners` | `client_billing_configuration_get` | `GET /v2/clients/{organizationId}/billing-configuration` | read | — | json_pointer |
| `partners` | `client_billing_configuration_update` | `PATCH /v2/clients/{organizationId}/billing-configuration` | write | — | json_pointer |
| `partners` | `client_get` | `GET /v2/clients/{organizationId}` | read | — | json_pointer |
| `partners` | `client_link_create` | `POST /v2/client-links` | write | — | json_pointer |
| `partners` | `client_list` | `GET /v2/clients` | read | next_url | json_pointer |
| `partners` | `connect_balance_transfer_create` | `POST /v2/connect/balance-transfers` | write | — | json_pointer |
| `partners` | `connect_balance_transfer_get` | `GET /v2/connect/balance-transfers/{balanceTransferId}` | read | — | json_pointer |
| `partners` | `connect_balance_transfer_list` | `GET /v2/connect/balance-transfers` | read | next_url | json_pointer |
| `partners` | `invoice_template_create` | `POST /v2/connect/invoice-templates` | write | — | json_pointer |
| `partners` | `invoice_template_delete` | `DELETE /v2/connect/invoice-templates/{invoiceTemplateId}` | write | — | json_pointer |
| `partners` | `invoice_template_get` | `GET /v2/connect/invoice-templates/{invoiceTemplateId}` | read | — | json_pointer |
| `partners` | `invoice_template_list` | `GET /v2/connect/invoice-templates` | read | next_url | json_pointer |
| `partners` | `invoice_template_update` | `PATCH /v2/connect/invoice-templates/{invoiceTemplateId}` | write | — | json_pointer |
| `partners` | `partner_client_get` | `GET /v2/connect/clients/{organizationId}` | read | — | json_pointer |
| `partners` | `partner_client_list` | `GET /v2/connect/clients` | read | next_url | json_pointer |
| `partners` | `partner_client_pricing_rate_list` | `GET /v2/connect/clients/{organizationId}/pricing-rates` | read | next_url | json_pointer |
| `partners` | `partner_client_update` | `PATCH /v2/connect/clients/{organizationId}` | write | — | json_pointer |
| `partners` | `pricing_rate_delete` | `DELETE /v2/connect/pricing-rates` | write | — | json_pointer |
| `partners` | `pricing_rate_list` | `GET /v2/connect/pricing-rates` | read | next_url | json_pointer |
| `partners` | `pricing_rate_update` | `PATCH /v2/connect/pricing-rates` | write | — | json_pointer |
| `partners` | `pricing_segment_create` | `POST /v2/connect/pricing-segments` | write | — | json_pointer |
| `partners` | `pricing_segment_delete` | `DELETE /v2/connect/pricing-segments/{pricingSegmentId}` | write | — | json_pointer |
| `partners` | `pricing_segment_get` | `GET /v2/connect/pricing-segments/{pricingSegmentId}` | read | — | json_pointer |
| `partners` | `pricing_segment_list` | `GET /v2/connect/pricing-segments` | read | next_url | json_pointer |
| `partners` | `pricing_segment_update` | `PATCH /v2/connect/pricing-segments/{pricingSegmentId}` | write | — | json_pointer |
| `partners` | `segment_client_list` | `GET /v2/connect/pricing-segments/{pricingSegmentId}/clients` | read | next_url | json_pointer |
| `partners` | `segment_pricing_rate_delete` | `DELETE /v2/connect/pricing-segments/{pricingSegmentId}/rates` | write | — | json_pointer |
| `partners` | `segment_pricing_rate_list` | `GET /v2/connect/pricing-segments/{pricingSegmentId}/rates` | read | next_url | json_pointer |
| `partners` | `segment_pricing_rate_update` | `PATCH /v2/connect/pricing-segments/{pricingSegmentId}/rates` | write | — | json_pointer |
| `partners` | `tax_scheme_create` | `POST /v2/connect/tax-schemes` | write | — | json_pointer |
| `partners` | `tax_scheme_delete` | `DELETE /v2/connect/tax-schemes/{taxSchemeId}` | write | — | json_pointer |
| `partners` | `tax_scheme_get` | `GET /v2/connect/tax-schemes/{taxSchemeId}` | read | — | json_pointer |
| `partners` | `tax_scheme_list` | `GET /v2/connect/tax-schemes` | read | next_url | json_pointer |
| `partners` | `tax_scheme_update` | `PATCH /v2/connect/tax-schemes/{taxSchemeId}` | write | — | json_pointer |
| `payment_pages` | `method_all_list` | `GET /v2/methods/all` | read | — | json_pointer |
| `payment_pages` | `method_get` | `GET /v2/methods/{methodId}` | read | — | json_pointer |
| `payment_pages` | `method_list` | `GET /v2/methods` | read | — | json_pointer |
| `payment_pages` | `payment_link_create` | `POST /v2/payment-links` | write | — | json_pointer |
| `payment_pages` | `payment_link_delete` | `DELETE /v2/payment-links/{paymentLinkId}` | write | — | json_pointer |
| `payment_pages` | `payment_link_get` | `GET /v2/payment-links/{paymentLinkId}` | read | — | json_pointer |
| `payment_pages` | `payment_link_list` | `GET /v2/payment-links` | read | next_url | json_pointer |
| `payment_pages` | `payment_link_payment_list` | `GET /v2/payment-links/{paymentLinkId}/payments` | read | next_url | json_pointer |
| `payment_pages` | `payment_link_update` | `PATCH /v2/payment-links/{paymentLinkId}` | write | — | json_pointer |
| `payment_pages` | `profile_method_disable` | `DELETE /v2/profiles/{profileId}/methods/{methodId}` | write | — | json_pointer |
| `payment_pages` | `profile_method_enable` | `POST /v2/profiles/{profileId}/methods/{methodId}` | write | — | json_pointer |
| `payment_pages` | `profile_method_issuer_disable` | `DELETE /v2/profiles/{profileId}/methods/{methodId}/issuers/{issuerId}` | write | — | json_pointer |
| `payment_pages` | `profile_method_issuer_enable` | `POST /v2/profiles/{profileId}/methods/{methodId}/issuers/{issuerId}` | write | — | json_pointer |
| `payment_pages` | `session_create` | `POST /v2/sessions` | write | — | json_pointer |
| `payment_pages` | `session_get` | `GET /v2/sessions/{sessionId}` | read | — | json_pointer |
| `payment_pages` | `terminal_get` | `GET /v2/terminals/{terminalId}` | read | — | json_pointer |
| `payment_pages` | `terminal_list` | `GET /v2/terminals` | read | next_url | json_pointer |
| `payment_pages` | `terminal_pairing_code_revoke` | `DELETE /v2/terminals/pairing-codes/{pairingCodeId}` | write | — | json_pointer |
| `payments` | `chargeback_list` | `GET /v2/chargebacks` | read | next_url | json_pointer |
| `payments` | `dispute_defense_create` | `POST /v2/disputes/{disputeId}/defenses` | write | — | json_pointer |
| `payments` | `dispute_defense_get` | `GET /v2/disputes/{disputeId}/defenses/{defenseId}` | read | — | json_pointer |
| `payments` | `dispute_defense_list` | `GET /v2/disputes/{disputeId}/defenses` | read | next_url | json_pointer |
| `payments` | `dispute_get` | `GET /v2/disputes/{disputeId}` | read | — | json_pointer |
| `payments` | `dispute_list` | `GET /v2/disputes` | read | next_url | json_pointer |
| `payments` | `dispute_resolution_create` | `POST /v2/disputes/{disputeId}/resolutions` | write | — | json_pointer |
| `payments` | `file_get` | `GET /v2/files/{fileId}` | read | — | json_pointer |
| `payments` | `file_list` | `GET /v2/files` | read | next_url | json_pointer |
| `payments` | `payment_authorization_release` | `POST /v2/payments/{paymentId}/release-authorization` | write | — | json_pointer |
| `payments` | `payment_cancel` | `DELETE /v2/payments/{paymentId}` | write | — | json_pointer |
| `payments` | `payment_capture_create` | `POST /v2/payments/{paymentId}/captures` | write | — | json_pointer |
| `payments` | `payment_capture_get` | `GET /v2/payments/{paymentId}/captures/{captureId}` | read | — | json_pointer |
| `payments` | `payment_capture_list` | `GET /v2/payments/{paymentId}/captures` | read | next_url | json_pointer |
| `payments` | `payment_chargeback_get` | `GET /v2/payments/{paymentId}/chargebacks/{chargebackId}` | read | — | json_pointer |
| `payments` | `payment_chargeback_list` | `GET /v2/payments/{paymentId}/chargebacks` | read | next_url | json_pointer |
| `payments` | `payment_create` | `POST /v2/payments` | write | — | json_pointer |
| `payments` | `payment_dispute_list` | `GET /v2/payments/{paymentId}/disputes` | read | next_url | json_pointer |
| `payments` | `payment_get` | `GET /v2/payments/{paymentId}` | read | — | json_pointer |
| `payments` | `payment_list` | `GET /v2/payments` | read | next_url | json_pointer |
| `payments` | `payment_refund_cancel` | `DELETE /v2/payments/{paymentId}/refunds/{refundId}` | write | — | json_pointer |
| `payments` | `payment_refund_create` | `POST /v2/payments/{paymentId}/refunds` | write | — | json_pointer |
| `payments` | `payment_refund_get` | `GET /v2/payments/{paymentId}/refunds/{refundId}` | read | — | json_pointer |
| `payments` | `payment_refund_list` | `GET /v2/payments/{paymentId}/refunds` | read | next_url | json_pointer |
| `payments` | `payment_route_create` | `POST /v2/payments/{paymentId}/routes` | write | — | json_pointer |
| `payments` | `payment_route_get` | `GET /v2/payments/{paymentId}/routes/{routeId}` | read | — | json_pointer |
| `payments` | `payment_route_list` | `GET /v2/payments/{paymentId}/routes` | read | — | json_pointer |
| `payments` | `payment_update` | `PATCH /v2/payments/{paymentId}` | write | — | json_pointer |
| `payments` | `refund_list` | `GET /v2/refunds` | read | next_url | json_pointer |
| `payments` | `unmatched_credit_transfer_get` | `GET /v2/unmatched-credit-transfers/{unmatchedCreditTransferId}` | read | — | json_pointer |
| `payments` | `unmatched_credit_transfer_list` | `GET /v2/unmatched-credit-transfers` | read | next_url | json_pointer |
| `payments` | `unmatched_credit_transfer_match` | `POST /v2/unmatched-credit-transfers/{unmatchedCreditTransferId}/match` | write | — | json_pointer |
| `payments` | `unmatched_credit_transfer_return` | `POST /v2/unmatched-credit-transfers/{unmatchedCreditTransferId}/return` | write | — | json_pointer |

Écrites à la main et gardées : `account_whoami`, `organization_whoami`.

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `DELETE /oauth2/tokens` | révocation d'un jeton par un appel DELETE authentifié par l'application | réglages |
| `GET /v2/business-accounts/accounts` | requête signée par la clé de l'organisation exigée (en-tête X-Client-Signature), signature non offerte | réglages |
| `GET /v2/business-accounts/accounts/{businessAccountId}` | requête signée par la clé de l'organisation exigée (en-tête X-Client-Signature), signature non offerte | réglages |
| `GET /v2/business-accounts/accounts/{businessAccountId}/transactions` | requête signée par la clé de l'organisation exigée (en-tête X-Client-Signature), signature non offerte | réglages |
| `GET /v2/business-accounts/accounts/{businessAccountId}/transactions/{transactionId}` | requête signée par la clé de l'organisation exigée (en-tête X-Client-Signature), signature non offerte | réglages |
| `GET /v2/reports/{reportId}` | adresse de téléchargement signée dans la réponse | réglages |
| `GET /v2/terminals/pairing-codes` | rend des codes d'appairage secrets | réglages |
| `GET /v2/terminals/pairing-codes/{pairingCodeId}` | rend un code d'appairage secret | réglages |
| `POST /oauth2/tokens` | point de jeton, appelé par lyxal_connect | réglages |
| `POST /v2/business-accounts/accounts` | requête signée par la clé de l'organisation exigée (en-tête X-Client-Signature), signature non offerte | réglages |
| `POST /v2/business-accounts/transfers` | requête signée par la clé de l'organisation exigée (en-tête X-Client-Signature), signature non offerte | réglages |
| `POST /v2/files` | corps multipart/form-data : fonction propre ou encodeur à écrire à la main | automatique |
| `POST /v2/reports` | rapport rendu par une adresse de téléchargement signée | réglages |
| `POST /v2/terminals/pairing-codes` | rend un code d'appairage secret | réglages |
| `POST /v2/wallets/applepay/sessions` | rend une session de paiement Apple Pay, à usage de la page de paiement | réglages |
| `POST /v2/webhooks` | rend le secret de signature de l'alerte ; la créer dans l'espace Mollie | réglages |

## Écarts depuis la génération précédente

Première génération (version `0.1.0`, spécification `1.0.0`).

## Points à relire

- [x] `auth` : moyens bearer, oauth2_code : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai account_whoami ; « qui suis-je » account_whoami
- [x] `cases` : client_link_create : entrées du cas fixées par les réglages (registration_number) ; invoice_list : exemple du paramètre year contraire à son schéma, écarté
- [x] `excluded` : exclusions automatiques à confirmer (ou opérations à écrire à la main) : POST /v2/files
- [x] `i18n` : clés lyxal_i18n connect.mollie.name, connect.mollie.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : POST /v2/customers/{customerId}/mandates : propriétés du corps non reprises (réglages [inputs.body_omitted]) : id ; POST /v2/customers/{customerId}/payments : propriétés du corps non reprises (réglages [inputs.body_omitted]) : applePayPaymentToken, cardToken, customerId, googlePayPaymentToken, voucherNumber, voucherPin ; POST /v2/payments : propriétés du corps non reprises (réglages [inputs.body_omitted]) : applePayPaymentToken, cardToken, googlePayPaymentToken, voucherNumber, voucherPin ; balance_list.currency : règle currency_code déduite du nom ; client_link_create.address.country : règle country_code_iso2 déduite du nom ; connect_balance_transfer_create.amount.currency : règle currency_code déduite du nom ; customer_create.metadata : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; customer_payment_create.amount.currency : règle currency_code déduite du nom ; customer_payment_create.application_fee.amount.currency : règle currency_code déduite du nom ; customer_payment_create.billing_address.country : règle country_code_iso2 déduite du nom ; customer_payment_create.lines[].discountAmount.currency : règle currency_code déduite du nom ; customer_payment_create.lines[].recurring.amount.currency : règle currency_code déduite du nom ; customer_payment_create.lines[].totalAmount.currency : règle currency_code déduite du nom ; customer_payment_create.lines[].unitPrice.currency : règle currency_code déduite du nom ; customer_payment_create.lines[].vatAmount.currency : règle currency_code déduite du nom ; customer_payment_create.metadata : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; customer_payment_create.method : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; customer_payment_create.routing[].amount.currency : règle currency_code déduite du nom ; customer_payment_create.shipping_address.country : règle country_code_iso2 déduite du nom ; customer_subscription_create.amount.currency : règle currency_code déduite du nom ; customer_subscription_create.application_fee.amount.currency : règle currency_code déduite du nom ; customer_subscription_create.metadata : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; customer_subscription_update.amount.currency : règle currency_code déduite du nom ; customer_subscription_update.metadata : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; customer_update.metadata : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; draft_transfer_create.amount.currency : règle currency_code déduite du nom ; draft_transfer_create.creditor.account.iban : règle iban déduite du nom ; en-tête Idempotency-Key non repris (réglages [inputs] headers_omitted) ; en-tête X-Client-Signature non repris (réglages [inputs] headers_omitted) ; en-tête X-Client-Signed-At non repris (réglages [inputs] headers_omitted) ; en-tête idempotency-key non repris (réglages [inputs] headers_omitted) ; method_all_list : paramètre objet amount (deepObject) non repris ; method_get.currency : règle currency_code déduite du nom ; method_list : paramètre objet amount (deepObject) non repris ; method_list.billing_country : règle country_code_iso2 déduite du nom ; method_list.includeWallets : liste sans explode lue comme un texte à virgules ; method_list.orderLineCategories : liste sans explode lue comme un texte à virgules ; onboarding_submit.organization.address.country : règle country_code_iso2 déduite du nom ; payment_capture_create.amount.currency : règle currency_code déduite du nom ; payment_capture_create.metadata : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; payment_create.amount.currency : règle currency_code déduite du nom ; payment_create.application_fee.amount.currency : règle currency_code déduite du nom ; payment_create.billing_address.country : règle country_code_iso2 déduite du nom ; payment_create.lines[].discountAmount.currency : règle currency_code déduite du nom ; payment_create.lines[].recurring.amount.currency : règle currency_code déduite du nom ; payment_create.lines[].totalAmount.currency : règle currency_code déduite du nom ; payment_create.lines[].unitPrice.currency : règle currency_code déduite du nom ; payment_create.lines[].vatAmount.currency : règle currency_code déduite du nom ; payment_create.metadata : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; payment_create.method : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; payment_create.routing[].amount.currency : règle currency_code déduite du nom ; payment_create.shipping_address.country : règle country_code_iso2 déduite du nom ; payment_link_create.amount.currency : règle currency_code déduite du nom ; payment_link_create.application_fee.amount.currency : règle currency_code déduite du nom ; payment_link_create.billing_address.country : règle country_code_iso2 déduite du nom ; payment_link_create.lines[].discountAmount.currency : règle currency_code déduite du nom ; payment_link_create.lines[].totalAmount.currency : règle currency_code déduite du nom ; payment_link_create.lines[].unitPrice.currency : règle currency_code déduite du nom ; payment_link_create.lines[].vatAmount.currency : règle currency_code déduite du nom ; payment_link_create.minimum_amount.currency : règle currency_code déduite du nom ; payment_link_create.shipping_address.country : règle country_code_iso2 déduite du nom ; payment_link_update.billing_address.country : règle country_code_iso2 déduite du nom ; payment_link_update.lines[].discountAmount.currency : règle currency_code déduite du nom ; payment_link_update.lines[].totalAmount.currency : règle currency_code déduite du nom ; payment_link_update.lines[].unitPrice.currency : règle currency_code déduite du nom ; payment_link_update.lines[].vatAmount.currency : règle currency_code déduite du nom ; payment_link_update.minimum_amount.currency : règle currency_code déduite du nom ; payment_link_update.shipping_address.country : règle country_code_iso2 déduite du nom ; payment_refund_create.amount.currency : règle currency_code déduite du nom ; payment_refund_create.metadata : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; payment_refund_create.routing_reversals[].amount.currency : règle currency_code déduite du nom ; payment_route_create.amount.currency : règle currency_code déduite du nom ; payment_update.billing_address.country : règle country_code_iso2 déduite du nom ; payment_update.metadata : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; payment_update.method : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; payment_update.shipping_address.country : règle country_code_iso2 déduite du nom ; payout_create.amount.currency : règle currency_code déduite du nom ; pricing_rate_update.fixed_rate.currency : règle currency_code déduite du nom ; sales_invoice_create.lines[].unitPrice.currency : règle currency_code déduite du nom ; sales_invoice_create.recipient.country : règle country_code_iso2 déduite du nom ; sales_invoice_update.lines[].unitPrice.currency : règle currency_code déduite du nom ; sales_invoice_update.recipient.country : règle country_code_iso2 déduite du nom ; segment_pricing_rate_update.fixed_rate.currency : règle currency_code déduite du nom ; session_create.amount.currency : règle currency_code déduite du nom ; session_create.billing_address.country : règle country_code_iso2 déduite du nom ; session_create.lines[].discountAmount.currency : règle currency_code déduite du nom ; session_create.lines[].totalAmount.currency : règle currency_code déduite du nom ; session_create.lines[].unitPrice.currency : règle currency_code déduite du nom ; session_create.lines[].vatAmount.currency : règle currency_code déduite du nom ; session_create.shipping : oneOf : forme la plus large (taille sérialisée bornée) ; session_create.shipping_address.country : règle country_code_iso2 déduite du nom ; webhook_update.event_types : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée)
- [x] `license` : licence de la spécification : Creative Commons BY-NC-SA 4.0, usage non commercial seulement : non recopiée dans le dépôt (sha256 19bb118e40d7ee23cc1e91d2eab1480e06639a9fe0609d6d9b24df6a592ae4c9, relevée en décembre 2026), lue pour les noms, chemins et schémas
- [x] `output` : 2 succès dont la description ne dit pas le contenu, rendus tels quels sauf une page HTML (output.format any) : payment_authorization_release, webhook_test ; partner_status_get : réponse entière (isCommissionPartner, partnerContractExpiresAt, partnerContractSignedAt, partnerContractUpdateAvailable, partnerType, resource à côté de userAgentTokens) ; profile_current_get : réponse entière (businessCategory, createdAt, description, email, id, mode… à côté de countriesOfActivity)
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 5} (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs au nom secret acceptés avec leur raison ([secrets.exceptions]) : href ; champs secrets retirés des réponses (output.redact) : /**/_links/download (2), cardToken (4), clientAccessToken (2), payment_token (3), token (1)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : connect_balance_transfer_create, customer_delete, customer_mandate_create, customer_mandate_revoke, customer_payment_create, customer_subscription_cancel, customer_subscription_create, customer_subscription_update, draft_transfer_cancel, draft_transfer_create, invoice_template_delete, payee_verify, payment_authorization_release, payment_cancel, payment_capture_create, payment_create, payment_link_create, payment_link_delete, payment_link_update, payment_refund_cancel, payment_refund_create, payment_route_create, payment_update, payout_cancel, payout_create, pricing_rate_delete, pricing_segment_delete, profile_delete, profile_method_disable, profile_method_issuer_disable, sales_invoice_delete, segment_pricing_rate_delete, tax_scheme_delete, terminal_pairing_code_revoke, unmatched_credit_transfer_match, unmatched_credit_transfer_return, webhook_delete
