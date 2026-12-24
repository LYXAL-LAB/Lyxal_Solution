# Couverture du connecteur `swan`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Swan Partner API, version `2026-12-18` (GraphQL (schéma SDL))
* Empreinte de la spécification : `sha256:282ac343a0605ce96c0548ca4586d74527bea14a5a5acf44ff1e812808829801`
* Source : https://github.com/swan-io/swan-partner-frontend (scripts/graphql/dist/partner-schema.gql, révision b0f199b2978e4124a1037750bac73b96f852bed1 du 2026-12-18, lue le 2026-12-22, recopiée sans modification)
* Licence de la spécification : MIT (LICENSE du dépôt swan-io/swan-partner-frontend, « Copyright (c) 2022 Swan »), recopiée avec le texte de la licence dans crates/lyxal_connect/specs/swan/LICENSE
* Version du connecteur : `0.1.1`
* Opérations : 165 générées, 50 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `account_holders` | `account_holder_available_pricing_policies_get` | `query accountHolderAvailablePricingPolicies` | read | — | graphql_errors |
| `account_holders` | `account_holder_get` | `query accountHolder` | read | — | graphql_errors |
| `account_holders` | `account_holder_list` | `query accountHolders` | read | graphql_cursor | graphql_errors |
| `account_holders` | `update_account_holder` | `mutation updateAccountHolder` | write | — | graphql_errors |
| `account_holders` | `update_account_holder_pricing_policy` | `mutation updateAccountHolderPricingPolicy` | write | — | graphql_errors |
| `account_holders` | `update_account_holder_risk_info` | `mutation updateAccountHolderRiskInfo` | write | — | graphql_errors |
| `accounts` | `account_get` | `query account` | read | — | graphql_errors |
| `accounts` | `account_invoice_get` | `query accountInvoice` | read | — | graphql_errors |
| `accounts` | `account_list` | `query accounts` | read | graphql_cursor | graphql_errors |
| `accounts` | `account_statement_get` | `query accountStatement` | read | — | graphql_errors |
| `accounts` | `add_external_account` | `mutation addExternalAccount` | write | — | graphql_errors |
| `accounts` | `add_or_update_external_account_balance` | `mutation addOrUpdateExternalAccountBalance` | write | — | graphql_errors |
| `accounts` | `add_virtual_iban_entry` | `mutation addVirtualIbanEntry` | write | — | graphql_errors |
| `accounts` | `allow_sdd` | `mutation allowSdd` | write | — | graphql_errors |
| `accounts` | `allow_sdd_virtual_iban_entry` | `mutation allowSddVirtualIbanEntry` | write | — | graphql_errors |
| `accounts` | `cancel_virtual_iban_entry` | `mutation cancelVirtualIbanEntry` | write | — | graphql_errors |
| `accounts` | `close_account` | `mutation closeAccount` | write | — | graphql_errors |
| `accounts` | `deny_sdd` | `mutation denySdd` | write | — | graphql_errors |
| `accounts` | `deny_sdd_virtual_iban_entry` | `mutation denySddVirtualIbanEntry` | write | — | graphql_errors |
| `accounts` | `generate_account_statement` | `mutation generateAccountStatement` | write | — | graphql_errors |
| `accounts` | `iban_validation_get` | `query ibanValidation` | read | — | graphql_errors |
| `accounts` | `open_account` | `mutation openAccount` | write | — | graphql_errors |
| `accounts` | `update_account` | `mutation updateAccount` | write | — | graphql_errors |
| `accounts` | `update_account_settings` | `mutation updateAccountSettings` | write | — | graphql_errors |
| `capital_deposit` | `cancel_capital_deposit_case` | `mutation cancelCapitalDepositCase` | write | — | graphql_errors |
| `capital_deposit` | `capital_deposit_case_get` | `query capitalDepositCase` | read | — | graphql_errors |
| `capital_deposit` | `capital_deposit_case_list` | `query capitalDepositCases` | read | graphql_cursor | graphql_errors |
| `capital_deposit` | `capital_deposit_document_get` | `query capitalDepositDocument` | read | — | graphql_errors |
| `capital_deposit` | `create_capital_deposit` | `mutation createCapitalDeposit` | write | — | graphql_errors |
| `capital_deposit` | `create_capital_deposit_case` | `mutation createCapitalDepositCase` | write | — | graphql_errors |
| `capital_deposit` | `shareholder_get` | `query shareholder` | read | — | graphql_errors |
| `capital_deposit` | `update_capital_deposit_case_company` | `mutation updateCapitalDepositCaseCompany` | write | — | graphql_errors |
| `capital_deposit` | `update_capital_deposit_shareholder_amount` | `mutation updateCapitalDepositShareholderAmount` | write | — | graphql_errors |
| `cards` | `activate_digital_card` | `mutation activateDigitalCard` | write | — | graphql_errors |
| `cards` | `activate_physical_card` | `mutation activatePhysicalCard` | write | — | graphql_errors |
| `cards` | `add_card` | `mutation addCard` | write | — | graphql_errors |
| `cards` | `add_cards` | `mutation addCards` | write | — | graphql_errors |
| `cards` | `add_cards_with_group_delivery` | `mutation addCardsWithGroupDelivery` | write | — | graphql_errors |
| `cards` | `add_digital_card` | `mutation addDigitalCard` | write | — | graphql_errors |
| `cards` | `add_digital_cards` | `mutation addDigitalCards` | write | — | graphql_errors |
| `cards` | `add_single_use_virtual_card` | `mutation addSingleUseVirtualCard` | write | — | graphql_errors |
| `cards` | `add_single_use_virtual_cards` | `mutation addSingleUseVirtualCards` | write | — | graphql_errors |
| `cards` | `cancel_card` | `mutation cancelCard` | write | — | graphql_errors |
| `cards` | `cancel_digital_card` | `mutation cancelDigitalCard` | write | — | graphql_errors |
| `cards` | `cancel_physical_card` | `mutation cancelPhysicalCard` | write | — | graphql_errors |
| `cards` | `cancel_physical_card_renewal` | `mutation cancelPhysicalCardRenewal` | write | — | graphql_errors |
| `cards` | `card_get` | `query card` | read | — | graphql_errors |
| `cards` | `card_list` | `query cards` | read | graphql_cursor | graphql_errors |
| `cards` | `confirm_physical_card_renewal` | `mutation confirmPhysicalCardRenewal` | write | — | graphql_errors |
| `cards` | `digital_card_get` | `query digitalCard` | read | — | graphql_errors |
| `cards` | `print_physical_card` | `mutation printPhysicalCard` | write | — | graphql_errors |
| `cards` | `resume_physical_card` | `mutation resumePhysicalCard` | write | — | graphql_errors |
| `cards` | `suspend_physical_card` | `mutation suspendPhysicalCard` | write | — | graphql_errors |
| `cards` | `update_card` | `mutation updateCard` | write | — | graphql_errors |
| `credit` | `credit_statement_get` | `query creditStatement` | read | — | graphql_errors |
| `credit` | `generate_credit_statement` | `mutation generateCreditStatement` | write | — | graphql_errors |
| `credit` | `request_credit_limit_settings` | `mutation requestCreditLimitSettings` | write | — | graphql_errors |
| `exports` | `delete_export_file` | `mutation deleteExportFile` | write | — | graphql_errors |
| `exports` | `export_account_data` | `mutation exportAccountData` | write | — | graphql_errors |
| `exports` | `export_account_holder_data` | `mutation exportAccountHolderData` | write | — | graphql_errors |
| `exports` | `export_account_membership_data` | `mutation exportAccountMembershipData` | write | — | graphql_errors |
| `exports` | `export_card_data` | `mutation exportCardData` | write | — | graphql_errors |
| `exports` | `export_list` | `query exports` | read | graphql_cursor | graphql_errors |
| `exports` | `export_onboarding_data` | `mutation exportOnboardingData` | write | — | graphql_errors |
| `exports` | `export_transaction_data` | `mutation exportTransactionData` | write | — | graphql_errors |
| `exports` | `export_user_data` | `mutation exportUserData` | write | — | graphql_errors |
| `mandates` | `add_internal_direct_debit_payment_mandate` | `mutation addInternalDirectDebitPaymentMandate` | write | — | graphql_errors |
| `mandates` | `add_received_internal_direct_debit_b2b_mandate` | `mutation addReceivedInternalDirectDebitB2bMandate` | write | — | graphql_errors |
| `mandates` | `add_received_sepa_direct_debit_b2b_mandate` | `mutation addReceivedSepaDirectDebitB2bMandate` | write | — | graphql_errors |
| `mandates` | `add_sepa_direct_debit_payment_mandate` | `mutation addSepaDirectDebitPaymentMandate` | write | — | graphql_errors |
| `mandates` | `enable_received_direct_debit_mandate` | `mutation enableReceivedDirectDebitMandate` | write | — | graphql_errors |
| `mandates` | `payment_mandate_get` | `query paymentMandate` | read | — | graphql_errors |
| `mandates` | `received_direct_debit_mandate_get` | `query receivedDirectDebitMandate` | read | — | graphql_errors |
| `mandates` | `suspend_received_direct_debit_mandate` | `mutation suspendReceivedDirectDebitMandate` | write | — | graphql_errors |
| `mandates` | `update_received_sepa_direct_debit_b2b_mandate` | `mutation updateReceivedSepaDirectDebitB2bMandate` | write | — | graphql_errors |
| `memberships` | `account_membership_get` | `query accountMembership` | read | — | graphql_errors |
| `memberships` | `account_membership_list` | `query accountMemberships` | read | graphql_cursor | graphql_errors |
| `memberships` | `add_account_membership` | `mutation addAccountMembership` | write | — | graphql_errors |
| `memberships` | `add_account_memberships` | `mutation addAccountMemberships` | write | — | graphql_errors |
| `memberships` | `bind_account_membership` | `mutation bindAccountMembership` | write | — | graphql_errors |
| `memberships` | `disable_account_membership` | `mutation disableAccountMembership` | write | — | graphql_errors |
| `memberships` | `resume_account_membership` | `mutation resumeAccountMembership` | write | — | graphql_errors |
| `memberships` | `send_account_membership_invite_notification` | `mutation sendAccountMembershipInviteNotification` | write | — | graphql_errors |
| `memberships` | `suspend_account_membership` | `mutation suspendAccountMembership` | write | — | graphql_errors |
| `memberships` | `update_account_membership` | `mutation updateAccountMembership` | write | — | graphql_errors |
| `merchant` | `cancel_merchant_payment` | `mutation cancelMerchantPayment` | write | — | graphql_errors |
| `merchant` | `cancel_merchant_payment_method_update_request` | `mutation cancelMerchantPaymentMethodUpdateRequest` | write | — | graphql_errors |
| `merchant` | `cancel_merchant_profile_update_request` | `mutation cancelMerchantProfileUpdateRequest` | write | — | graphql_errors |
| `merchant` | `create_merchant_payment_link` | `mutation createMerchantPaymentLink` | write | — | graphql_errors |
| `merchant` | `disable_merchant_payment_method` | `mutation disableMerchantPaymentMethod` | write | — | graphql_errors |
| `merchant` | `disable_merchant_profile` | `mutation disableMerchantProfile` | write | — | graphql_errors |
| `merchant` | `initiate_check_merchant_payment` | `mutation initiateCheckMerchantPayment` | write | — | graphql_errors |
| `merchant` | `initiate_merchant_payment_collection` | `mutation initiateMerchantPaymentCollection` | write | — | graphql_errors |
| `merchant` | `initiate_sepa_direct_debit_merchant_payment` | `mutation initiateSepaDirectDebitMerchantPayment` | write | — | graphql_errors |
| `merchant` | `merchant_payment_get` | `query merchantPayment` | read | — | graphql_errors |
| `merchant` | `merchant_payment_link_get` | `query merchantPaymentLink` | read | — | graphql_errors |
| `merchant` | `merchant_payment_list` | `query merchantPayments` | read | graphql_cursor | graphql_errors |
| `merchant` | `merchant_payment_method_get` | `query merchantPaymentMethod` | read | — | graphql_errors |
| `merchant` | `merchant_payment_method_list` | `query merchantPaymentMethods` | read | graphql_cursor | graphql_errors |
| `merchant` | `merchant_payment_method_update_request_get` | `query merchantPaymentMethodUpdateRequest` | read | — | graphql_errors |
| `merchant` | `merchant_profile_get` | `query merchantProfile` | read | — | graphql_errors |
| `merchant` | `merchant_profile_list` | `query merchantProfiles` | read | graphql_cursor | graphql_errors |
| `merchant` | `merchant_profile_update_request_get` | `query merchantProfileUpdateRequest` | read | — | graphql_errors |
| `merchant` | `request_merchant_payment_methods` | `mutation requestMerchantPaymentMethods` | write | — | graphql_errors |
| `merchant` | `request_merchant_payment_methods_update` | `mutation requestMerchantPaymentMethodsUpdate` | write | — | graphql_errors |
| `merchant` | `request_merchant_profile` | `mutation requestMerchantProfile` | write | — | graphql_errors |
| `merchant` | `request_merchant_profile_update` | `mutation requestMerchantProfileUpdate` | write | — | graphql_errors |
| `merchant` | `update_merchant_payment_method_rolling_reserve` | `mutation updateMerchantPaymentMethodRollingReserve` | write | — | graphql_errors |
| `onboarding` | `account_holder_onboarding_get` | `query accountHolderOnboarding` | read | — | graphql_errors |
| `onboarding` | `account_holder_onboarding_list` | `query accountHolderOnboardings` | read | graphql_cursor | graphql_errors |
| `onboarding` | `company_info_registry_data_get` | `query companyInfoRegistryData` | read | — | graphql_errors |
| `onboarding` | `create_company_account_holder_onboarding` | `mutation createCompanyAccountHolderOnboarding` | write | — | graphql_errors |
| `onboarding` | `create_individual_account_holder_onboarding` | `mutation createIndividualAccountHolderOnboarding` | write | — | graphql_errors |
| `onboarding` | `finalize_account_holder_onboarding` | `mutation finalizeAccountHolderOnboarding` | write | — | graphql_errors |
| `onboarding` | `legal_form_list` | `query legalForms` | read | — | graphql_errors |
| `onboarding` | `update_company_account_holder_onboarding` | `mutation updateCompanyAccountHolderOnboarding` | write | — | graphql_errors |
| `onboarding` | `update_individual_account_holder_onboarding` | `mutation updateIndividualAccountHolderOnboarding` | write | — | graphql_errors |
| `project` | `notification_reminder_plannings_get` | `query notificationReminderPlannings` | read | — | graphql_errors |
| `project` | `project_info_get` | `query projectInfo` | read | — | graphql_errors |
| `supporting_documents` | `delete_supporting_document` | `mutation deleteSupportingDocument` | write | — | graphql_errors |
| `supporting_documents` | `request_supporting_document_collection_review` | `mutation requestSupportingDocumentCollectionReview` | write | — | graphql_errors |
| `supporting_documents` | `supporting_document_collection_get` | `query supportingDocumentCollection` | read | — | graphql_errors |
| `supporting_documents` | `supporting_document_collection_list` | `query supportingDocumentCollections` | read | graphql_cursor | graphql_errors |
| `supporting_documents` | `update_supporting_document` | `mutation updateSupportingDocument` | write | — | graphql_errors |
| `transactions` | `cancel_transaction` | `mutation cancelTransaction` | write | — | graphql_errors |
| `transactions` | `generate_transaction_statement` | `mutation generateTransactionStatement` | write | — | graphql_errors |
| `transactions` | `payment_get` | `query payment` | read | — | graphql_errors |
| `transactions` | `payment_list` | `query payments` | read | graphql_cursor | graphql_errors |
| `transactions` | `refund` | `mutation refund` | write | — | graphql_errors |
| `transactions` | `return_transaction` | `mutation returnTransaction` | write | — | graphql_errors |
| `transactions` | `transaction_get` | `query transaction` | read | — | graphql_errors |
| `transactions` | `transaction_list` | `query transactions` | read | graphql_cursor | graphql_errors |
| `transactions` | `transaction_statement_get` | `query transactionStatement` | read | — | graphql_errors |
| `transfers` | `add_direct_debit_funding_source` | `mutation addDirectDebitFundingSource` | write | — | graphql_errors |
| `transfers` | `add_trusted_international_beneficiary` | `mutation addTrustedInternationalBeneficiary` | write | — | graphql_errors |
| `transfers` | `add_trusted_sepa_beneficiaries` | `mutation addTrustedSepaBeneficiaries` | write | — | graphql_errors |
| `transfers` | `add_trusted_sepa_beneficiary` | `mutation addTrustedSepaBeneficiary` | write | — | graphql_errors |
| `transfers` | `cancel_funding_source` | `mutation cancelFundingSource` | write | — | graphql_errors |
| `transfers` | `cancel_standing_order` | `mutation cancelStandingOrder` | write | — | graphql_errors |
| `transfers` | `funding_source_get` | `query fundingSource` | read | — | graphql_errors |
| `transfers` | `initiate_credit_transfers` | `mutation initiateCreditTransfers` | write | — | graphql_errors |
| `transfers` | `initiate_funding_request` | `mutation initiateFundingRequest` | write | — | graphql_errors |
| `transfers` | `initiate_international_credit_transfer` | `mutation initiateInternationalCreditTransfer` | write | — | graphql_errors |
| `transfers` | `international_beneficiary_dynamic_forms_get` | `query internationalBeneficiaryDynamicForms` | read | — | graphql_errors |
| `transfers` | `international_credit_transfer_details_dynamic_form_get` | `query internationalCreditTransferTransactionDetailsDynamicForm` | read | — | graphql_errors |
| `transfers` | `international_credit_transfer_quote_get` | `query internationalCreditTransferQuote` | read | — | graphql_errors |
| `transfers` | `schedule_standing_order` | `mutation scheduleStandingOrder` | write | — | graphql_errors |
| `transfers` | `standing_order_get` | `query standingOrder` | read | — | graphql_errors |
| `transfers` | `trusted_beneficiary_get` | `query trustedBeneficiary` | read | — | graphql_errors |
| `users` | `add_external_identification` | `mutation addExternalIdentification` | write | — | graphql_errors |
| `users` | `cancel_consent` | `mutation cancelConsent` | write | — | graphql_errors |
| `users` | `consent_get` | `query consent` | read | — | graphql_errors |
| `users` | `consent_list` | `query consents` | read | graphql_cursor | graphql_errors |
| `users` | `create_multi_consent` | `mutation createMultiConsent` | write | — | graphql_errors |
| `users` | `deactivate_user` | `mutation deactivateUser` | write | — | graphql_errors |
| `users` | `update_user_consent_settings` | `mutation updateUserConsentSettings` | write | — | graphql_errors |
| `users` | `user_get` | `query user` | read | — | graphql_errors |
| `users` | `user_list` | `query users` | read | graphql_cursor | graphql_errors |
| `webhooks` | `remove_webhook_subscription` | `mutation removeWebhookSubscription` | write | — | graphql_errors |
| `webhooks` | `replay_webhook_event` | `mutation replayWebhookEvent` | write | — | graphql_errors |
| `webhooks` | `webhook_event_log_get` | `query webhookEventLog` | read | — | graphql_errors |
| `webhooks` | `webhook_event_log_list` | `query webhookEventLogs` | read | graphql_cursor | graphql_errors |
| `webhooks` | `webhook_event_type_list` | `query webhookEventTypes` | read | — | graphql_errors |
| `webhooks` | `webhook_subscription_get` | `query webhookSubscription` | read | — | graphql_errors |
| `webhooks` | `webhook_subscription_list` | `query webhookSubscriptions` | read | graphql_cursor | graphql_errors |

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `mutation acceptConsent` | annoncée « Coming soon » par le schéma : pas encore servie | réglages |
| `mutation addExternalAccountBalance` | dépréciée par la spécification | automatique |
| `mutation addWebhookSubscription` | porte en entrée le secret partagé des webhooks : abonnement à tenir en Rust avec le secret rangé dans lyxal_secrets (réception des webhooks reportée, ROADMAP) | réglages |
| `mutation completeUserCreation` | annoncée « Coming soon » par le schéma : pas encore servie | réglages |
| `mutation createInPersonPaymentIntent` | annoncée « Coming soon » par le schéma : pas encore servie ; l'intention de paiement rendue porte un secret | réglages |
| `mutation createPublicCompanyAccountHolderOnboarding` | accès sans jeton du parcours hébergé par Swan (navigateur de la personne) : le connecteur pose toujours le jeton de la connexion | réglages |
| `mutation createPublicIndividualAccountHolderOnboarding` | accès sans jeton du parcours hébergé par Swan (navigateur de la personne) : le connecteur pose toujours le jeton de la connexion | réglages |
| `mutation deletePublicOnboardingSupportingDocument` | accès sans jeton du parcours hébergé par Swan (navigateur de la personne) : le connecteur pose toujours le jeton de la connexion | réglages |
| `mutation deletePublicPortalSupportingDocument` | accès sans jeton du parcours hébergé par Swan (navigateur de la personne) : le connecteur pose toujours le jeton de la connexion | réglages |
| `mutation draftFraudDisputeCase` | annoncée « Coming soon » par le schéma : pas encore servie | réglages |
| `mutation finalizeOnboarding` | dépréciée par la spécification | automatique |
| `mutation finalizeVerificationRenewal` | marquée « Internal Beta - do not use » par le schéma | réglages |
| `mutation generateCapitalDepositDocumentUploadUrl` | téléversement par adresse signée : le fichier est envoyé à un autre hôte par l'adresse rendue, hors des hôtes déclarés du connecteur | réglages |
| `mutation generateExportDownloadLink` | adresse signée à durée courte, seul contenu utile de la réponse : un secret ne passe jamais par une opération déclarée (téléchargement ou téléversement par Rust à venir) | réglages |
| `mutation generateIdentificationDocumentUploadUrl` | téléversement par adresse signée : le fichier est envoyé à un autre hôte par l'adresse rendue, hors des hôtes déclarés du connecteur | réglages |
| `mutation generatePublicOnboardingSupportingDocumentUploadUrl` | accès sans jeton du parcours hébergé par Swan (navigateur de la personne) : le connecteur pose toujours le jeton de la connexion | réglages |
| `mutation generatePublicPortalSupportingDocumentUploadUrl` | accès sans jeton du parcours hébergé par Swan (navigateur de la personne) : le connecteur pose toujours le jeton de la connexion | réglages |
| `mutation generateSupportingDocumentUploadUrl` | téléversement par adresse signée : le fichier est envoyé à un autre hôte par l'adresse rendue, hors des hôtes déclarés du connecteur | réglages |
| `mutation generateTransactionSupportingDocumentUploadUrl` | téléversement par adresse signée : le fichier est envoyé à un autre hôte par l'adresse rendue, hors des hôtes déclarés du connecteur | réglages |
| `mutation grantConsentWithServerSignature` | consentement accordé par la signature du serveur du partenaire à la place de la personne : la signature se fait avec la clé privée du partenaire, hors d'un connecteur ; décision de produit soumise au CTO | réglages |
| `mutation onboardCompanyAccountHolder` | dépréciée par la spécification | automatique |
| `mutation onboardIndividualAccountHolder` | dépréciée par la spécification | automatique |
| `mutation probeWebhookEndpoint` | porte en entrée le secret partagé du point d'arrivée sondé (une entrée d'opération n'est pas un secret) | réglages |
| `mutation publicFinalizeAccountAdminChange` | accès sans jeton du parcours hébergé par Swan (navigateur de la personne) : le connecteur pose toujours le jeton de la connexion | réglages |
| `mutation publicUpdateAccountAdminChange` | accès sans jeton du parcours hébergé par Swan (navigateur de la personne) : le connecteur pose toujours le jeton de la connexion | réglages |
| `mutation requestPublicPortalSupportingDocumentCollectionReview` | accès sans jeton du parcours hébergé par Swan (navigateur de la personne) : le connecteur pose toujours le jeton de la connexion | réglages |
| `mutation requestTerminalConnectionToken` | annoncée « Coming soon » par le schéma : pas encore servie ; rend un jeton de connexion du terminal (une opération ne rend jamais de secret) | réglages |
| `mutation startUserCreation` | annoncée « Coming soon » par le schéma : pas encore servie | réglages |
| `mutation submitDisputeCase` | annoncée « Coming soon » par le schéma : pas encore servie | réglages |
| `mutation updateCompanyOnboarding` | dépréciée par la spécification | automatique |
| `mutation updateCompanyVerificationRenewal` | marquée « Internal Beta - do not use » par le schéma | réglages |
| `mutation updateDraftFraudDisputeCase` | annoncée « Coming soon » par le schéma : pas encore servie | réglages |
| `mutation updateIndividualOnboarding` | dépréciée par la spécification | automatique |
| `mutation updateIndividualVerificationRenewal` | marquée « Internal Beta - do not use » par le schéma | réglages |
| `mutation updatePublicCompanyAccountHolderOnboarding` | accès sans jeton du parcours hébergé par Swan (navigateur de la personne) : le connecteur pose toujours le jeton de la connexion | réglages |
| `mutation updatePublicIndividualAccountHolderOnboarding` | accès sans jeton du parcours hébergé par Swan (navigateur de la personne) : le connecteur pose toujours le jeton de la connexion | réglages |
| `mutation updateWebhookSubscription` | porte en entrée le secret partagé des webhooks : abonnement à tenir en Rust avec le secret rangé dans lyxal_secrets (réception des webhooks reportée, ROADMAP) | réglages |
| `mutation verifyBeneficiary` | annoncée en cours de développement par le schéma ; son succès rend un jeton de vérification du bénéficiaire à remettre au virement (une opération ne rend jamais de jeton : à décider avec le CTO quand Swan la sert) | réglages |
| `mutation viewCardNumbers` | affichage des numéros ou du code de la carte : jamais par un connecteur (données de carte, PCI DSS) | réglages |
| `mutation viewCardNumbersWithConsent` | affichage des numéros ou du code de la carte : jamais par un connecteur (données de carte, PCI DSS) | réglages |
| `mutation viewPhysicalCardNumbers` | affichage des numéros ou du code de la carte : jamais par un connecteur (données de carte, PCI DSS) | réglages |
| `mutation viewPhysicalCardPin` | affichage des numéros ou du code de la carte : jamais par un connecteur (données de carte, PCI DSS) | réglages |
| `query disputeCase` | annoncée « Coming soon » par le schéma : pas encore servie | réglages |
| `query onboarding` | dépréciée par la spécification | automatique |
| `query onboardings` | dépréciée par la spécification | automatique |
| `query publicAccountAdminChange` | accès sans jeton du parcours hébergé par Swan (navigateur de la personne) : le connecteur pose toujours le jeton de la connexion | réglages |
| `query publicAccountHolderOnboarding` | accès sans jeton du parcours hébergé par Swan (navigateur de la personne) : le connecteur pose toujours le jeton de la connexion | réglages |
| `query publicCompanyInfoRegistryData` | accès sans jeton du parcours hébergé par Swan (navigateur de la personne) : le connecteur pose toujours le jeton de la connexion | réglages |
| `query publicSupportingDocumentCollection` | accès sans jeton du parcours hébergé par Swan (navigateur de la personne) : le connecteur pose toujours le jeton de la connexion | réglages |
| `query verificationRenewal` | marquée « Internal Beta - do not use » par le schéma | réglages |

## Écarts depuis la génération précédente

Version `0.1.1` (spécification `2026-12-18`) : ajouts ou modifications compatibles.
* Ajoutées : `update_account_settings`
* Modifiées : `activate_digital_card`, `activate_physical_card`, `add_account_membership`, `add_account_memberships`, `add_card`, `add_cards`, `add_cards_with_group_delivery`, `add_digital_card`, `add_digital_cards`, `add_direct_debit_funding_source`, `add_external_account`, `add_external_identification`, `add_internal_direct_debit_payment_mandate`, `add_or_update_external_account_balance`, `add_received_internal_direct_debit_b2b_mandate`, `add_received_sepa_direct_debit_b2b_mandate`, `add_sepa_direct_debit_payment_mandate`, `add_single_use_virtual_card`, `add_single_use_virtual_cards`, `add_trusted_international_beneficiary`, `add_trusted_sepa_beneficiaries`, `add_trusted_sepa_beneficiary`, `add_virtual_iban_entry`, `allow_sdd`, `allow_sdd_virtual_iban_entry`, `bind_account_membership`, `cancel_capital_deposit_case`, `cancel_card`, `cancel_consent`, `cancel_digital_card`, `cancel_funding_source`, `cancel_merchant_payment`, `cancel_merchant_payment_method_update_request`, `cancel_merchant_profile_update_request`, `cancel_physical_card`, `cancel_physical_card_renewal`, `cancel_standing_order`, `cancel_transaction`, `cancel_virtual_iban_entry`, `close_account`, `confirm_physical_card_renewal`, `create_capital_deposit`, `create_capital_deposit_case`, `create_merchant_payment_link`, `create_multi_consent`, `deactivate_user`, `delete_export_file`, `delete_supporting_document`, `deny_sdd`, `deny_sdd_virtual_iban_entry`, `disable_account_membership`, `disable_merchant_payment_method`, `disable_merchant_profile`, `enable_received_direct_debit_mandate`, `export_account_data`, `export_account_holder_data`, `export_account_membership_data`, `export_card_data`, `export_onboarding_data`, `export_transaction_data`, `export_user_data`, `finalize_account_holder_onboarding`, `generate_credit_statement`, `generate_export_download_link`, `generate_transaction_statement`, `initiate_check_merchant_payment`, `initiate_credit_transfers`, `initiate_funding_request`, `initiate_international_credit_transfer`, `initiate_merchant_payment_collection`, `initiate_sepa_direct_debit_merchant_payment`, `open_account`, `print_physical_card`, `refund`, `remove_webhook_subscription`, `replay_webhook_event`, `request_credit_limit_settings`, `request_merchant_payment_methods`, `request_merchant_payment_methods_update`, `request_merchant_profile`, `request_merchant_profile_update`, `request_supporting_document_collection_review`, `resume_account_membership`, `resume_physical_card`, `return_transaction`, `schedule_standing_order`, `send_account_membership_invite_notification`, `suspend_account_membership`, `suspend_physical_card`, `suspend_received_direct_debit_mandate`, `update_account`, `update_account_holder`, `update_account_holder_pricing_policy`, `update_account_holder_risk_info`, `update_account_membership`, `update_capital_deposit_case_company`, `update_capital_deposit_shareholder_amount`, `update_card`, `update_company_account_holder_onboarding`, `update_individual_account_holder_onboarding`, `update_merchant_payment_method_rolling_reserve`, `update_received_sepa_direct_debit_b2b_mandate`, `update_supporting_document`, `update_user_consent_settings`

## Points à relire

- [x] `auth` : moyens oauth2_client_credentials, oauth2_code : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai project_info_get ; « qui suis-je » absent
- [x] `excluded` : exclusions automatiques à confirmer (ou opérations à écrire à la main) : mutation addExternalAccountBalance, mutation finalizeOnboarding, mutation onboardCompanyAccountHolder, mutation onboardIndividualAccountHolder, mutation updateCompanyOnboarding, mutation updateIndividualOnboarding, query onboarding, query onboardings
- [x] `graphql` : champs jamais sélectionnés ([graphql] omit_fields) : PaymentIntent.secret, PendingDigitalCard.inAppProvisioningData, SEPABeneficiary.id, WebhookSubscription.secret ; champs écartés d'un fragment (même nom et autre forme que dans un fragment de la même sélection, que GraphQL refuse) : AccountNotFoundRejection.id, SEPAPaymentDirectDebitMandate.scheme, SEPAPaymentMandateCreditor.identifier, SEPAPaymentMandateDebtor.email ; connexions imbriquées non sélectionnées ([graphql] skip_connections) : 25 types, à lire par leur propre requête ; documents GraphQL générés (champs scalaires et identifiants des objets liés, profondeur 2) : sélection à relire, champs à arguments obligatoires omis ; implémentations d'interface sélectionnées par fragment ([graphql] implementations) : AccountMembershipConsentPendingStatusInfo, CardConsentPendingStatusInfo, DigitalCardConsentPendingStatusInfo, DirectDebitFundingSource, InternalPaymentDirectDebitMandate, PaymentConsentPending, PaymentMandateConsentPendingStatusInfo, PhysicalCardConsentPendingStatusInfo, ReceivedDirectDebitMandateStatusInfoConsentPending, SEPAPaymentDirectDebitMandate, StandingOrderConsentPendingStatusInfo, TrustedBeneficiaryConsentPendingStatusInfo ; mutations à résultat en union ([graphql] union_results) : 104 dont les rejets typés sont lus par errors.rejection (membre rendu hors des succès : CONNECT_REMOTE_REJECTED, nom du type en provider_code ; rien d'un rejet n'est sélectionné) ; 103 dont la sortie pointe le champ du succès ; mutations à résultat en union sans champ de succès unique (membre de succès rendu entier, avec __typename ; un champ se choisit par [graphql.results]) : updateAccountSettings ; nœuds des arêtes des connexions sélectionnés comme des objets de premier niveau ([graphql] edge_nodes) ; types toujours développés ([graphql] expand) : Consent, PaymentMandateStatusInfo ; unions GraphQL non développées (fragments à écrire à la main) : AccountHolder.accountHolderOnboarding, AccountHolderOnboardingEdge.node, CompanyInfo.relatedIndividuals, MerchantProfile.additionalInformation, RepaymentSettings.repaymentCycleLength, RepaymentSettings.repaymentMethod, RequestMerchantProfileUpdate.additionalInformation, Shareholder.info, SpendingLimit.mode, VerificationRenewal.info
- [x] `i18n` : clés lyxal_i18n connect.swan.name, connect.swan.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : add_card.input.spendingLimit.amount.currency : règle currency_code déduite du nom ; add_card.input.spendingLimit.mode.calendar.daily : objet de plus de 4 niveaux, taille sérialisée bornée ; add_card.input.spendingLimit.mode.calendar.monthly : objet de plus de 4 niveaux, taille sérialisée bornée ; add_card.input.spendingLimit.mode.calendar.weekly : objet de plus de 4 niveaux, taille sérialisée bornée ; add_cards.input.cards[].physicalCard.deliveryAddress : objet de plus de 4 niveaux, taille sérialisée bornée ; add_cards.input.cards[].physicalCard.physicalCardCustomOptions : objet de plus de 4 niveaux, taille sérialisée bornée ; add_cards.input.cards[].spendingLimit.amount : objet de plus de 4 niveaux, taille sérialisée bornée ; add_cards.input.cards[].spendingLimit.mode : objet de plus de 4 niveaux, taille sérialisée bornée ; add_cards_with_group_delivery.input.cards[].spendingLimit.amount : objet de plus de 4 niveaux, taille sérialisée bornée ; add_cards_with_group_delivery.input.cards[].spendingLimit.mode : objet de plus de 4 niveaux, taille sérialisée bornée ; add_direct_debit_funding_source.input.iban : règle iban déduite du nom ; add_external_account.input.BIC : règle bic déduite du nom ; add_external_account.input.IBAN : règle iban déduite du nom ; add_external_account.input.balances[].amount.currency : règle currency_code déduite du nom ; add_external_account.input.currency : règle currency_code déduite du nom ; add_or_update_external_account_balance.input.amount.currency : règle currency_code déduite du nom ; add_received_sepa_direct_debit_b2b_mandate.input.iban : règle iban déduite du nom ; add_sepa_direct_debit_payment_mandate.input.debtor.IBAN : règle iban déduite du nom ; add_single_use_virtual_card.input.spendingLimit.amount.currency : règle currency_code déduite du nom ; add_single_use_virtual_card.input.spendingLimit.mode.calendar.daily : objet de plus de 4 niveaux, taille sérialisée bornée ; add_single_use_virtual_card.input.spendingLimit.mode.calendar.monthly : objet de plus de 4 niveaux, taille sérialisée bornée ; add_single_use_virtual_card.input.spendingLimit.mode.calendar.weekly : objet de plus de 4 niveaux, taille sérialisée bornée ; add_single_use_virtual_cards.input.cards[].spendingLimit.amount : objet de plus de 4 niveaux, taille sérialisée bornée ; add_single_use_virtual_cards.input.cards[].spendingLimit.mode : objet de plus de 4 niveaux, taille sérialisée bornée ; add_trusted_international_beneficiary.input.currency : règle currency_code déduite du nom ; add_trusted_sepa_beneficiaries.input.sepaBeneficiaries[].iban : règle iban déduite du nom ; add_trusted_sepa_beneficiary.input.iban : règle iban déduite du nom ; cancel_merchant_payment.input.amount.currency : règle currency_code déduite du nom ; create_capital_deposit.input.mainCompany.accountAdmin.userDeviceInfo.geoloc : objet de plus de 4 niveaux, taille sérialisée bornée ; create_capital_deposit.input.mainCompany.company.relatedCompanies[] : objet de plus de 4 niveaux, taille sérialisée bornée ; create_capital_deposit.input.mainCompany.company.relatedIndividuals[] : objet de plus de 4 niveaux, taille sérialisée bornée ; create_capital_deposit.input.shareholders[].company.accountAdmin : objet de plus de 4 niveaux, taille sérialisée bornée ; create_capital_deposit.input.shareholders[].company.accountInfo : objet de plus de 4 niveaux, taille sérialisée bornée ; create_capital_deposit.input.shareholders[].company.capitalDepositAmount : objet de plus de 4 niveaux, taille sérialisée bornée ; create_capital_deposit.input.shareholders[].company.company : objet de plus de 4 niveaux, taille sérialisée bornée ; create_capital_deposit.input.shareholders[].company.oAuthRedirectParameters : objet de plus de 4 niveaux, taille sérialisée bornée ; create_capital_deposit.input.shareholders[].individual.accountAdmin : objet de plus de 4 niveaux, taille sérialisée bornée ; create_capital_deposit.input.shareholders[].individual.accountInfo : objet de plus de 4 niveaux, taille sérialisée bornée ; create_capital_deposit.input.shareholders[].individual.capitalDepositAmount : objet de plus de 4 niveaux, taille sérialisée bornée ; create_capital_deposit.input.shareholders[].individual.oAuthRedirectParameters : objet de plus de 4 niveaux, taille sérialisée bornée ; create_capital_deposit_case.input.companyShareholders[].capitalDepositAmount.currency : règle currency_code déduite du nom ; create_capital_deposit_case.input.companyShareholders[].onboardingInfo.individualUltimateBeneficialOwners[] : objet de plus de 4 niveaux, taille sérialisée bornée ; create_capital_deposit_case.input.companyShareholders[].onboardingInfo.legalRepresentativePersonalAddress : objet de plus de 4 niveaux, taille sérialisée bornée ; create_capital_deposit_case.input.companyShareholders[].onboardingInfo.oAuthRedirectParameters : objet de plus de 4 niveaux, taille sérialisée bornée ; create_capital_deposit_case.input.companyShareholders[].onboardingInfo.representatives[] : objet de plus de 4 niveaux, taille sérialisée bornée ; create_capital_deposit_case.input.companyShareholders[].onboardingInfo.residencyAddress : objet de plus de 4 niveaux, taille sérialisée bornée ; create_capital_deposit_case.input.individualShareholders[].capitalDepositAmount.currency : règle currency_code déduite du nom ; create_capital_deposit_case.input.individualShareholders[].onboardingInfo.oAuthRedirectParameters : objet de plus de 4 niveaux, taille sérialisée bornée ; create_capital_deposit_case.input.individualShareholders[].onboardingInfo.residencyAddress : objet de plus de 4 niveaux, taille sérialisée bornée ; create_capital_deposit_case.input.onboardingCapitalDepositCompany.individualUltimateBeneficialOwners[].identityDocumentDetails : objet de plus de 4 niveaux, taille sérialisée bornée ; create_capital_deposit_case.input.onboardingCapitalDepositCompany.individualUltimateBeneficialOwners[].residencyAddress : objet de plus de 4 niveaux, taille sérialisée bornée ; create_capital_deposit_case.input.onboardingCapitalDepositCompany.representatives[].residencyAddress : objet de plus de 4 niveaux, taille sérialisée bornée ; create_company_account_holder_onboarding.input.company.relatedIndividuals[].address : objet de plus de 4 niveaux, taille sérialisée bornée ; create_company_account_holder_onboarding.input.company.relatedIndividuals[].birthInfo : objet de plus de 4 niveaux, taille sérialisée bornée ; create_company_account_holder_onboarding.input.company.relatedIndividuals[].legalRepresentative : objet de plus de 4 niveaux, taille sérialisée bornée ; create_company_account_holder_onboarding.input.company.relatedIndividuals[].ultimateBeneficialOwner : objet de plus de 4 niveaux, taille sérialisée bornée ; create_company_account_holder_onboarding.input.company.relatedIndividuals[].unitedStatesTaxInfo : objet de plus de 4 niveaux, taille sérialisée bornée ; create_merchant_payment_link.input.amount.currency : règle currency_code déduite du nom ; create_merchant_payment_link.input.customer.iban : règle iban déduite du nom ; iban_validation_get.input.iban : règle iban déduite du nom ; initiate_check_merchant_payment.input.amount.currency : règle currency_code déduite du nom ; initiate_credit_transfers.input.creditTransfers[].amount.currency : règle currency_code déduite du nom ; initiate_credit_transfers.input.creditTransfers[].sepaBeneficiary.address : objet de plus de 4 niveaux, taille sérialisée bornée ; initiate_credit_transfers.input.creditTransfers[].sepaBeneficiary.iban : règle iban déduite du nom ; initiate_funding_request.input.amount.currency : règle currency_code déduite du nom ; initiate_international_credit_transfer.input.internationalBeneficiary.currency : règle currency_code déduite du nom ; initiate_international_credit_transfer.input.targetAmount.currency : règle currency_code déduite du nom ; initiate_merchant_payment_collection.input.amount.currency : règle currency_code déduite du nom ; initiate_sepa_direct_debit_merchant_payment.input.amount.currency : règle currency_code déduite du nom ; international_beneficiary_dynamic_forms_get.amount.currency : règle currency_code déduite du nom ; international_credit_transfer_details_dynamic_form_get.international_beneficiary.currency : règle currency_code déduite du nom ; international_credit_transfer_details_dynamic_form_get.target_amount.currency : règle currency_code déduite du nom ; international_credit_transfer_quote_get.target_amount.currency : règle currency_code déduite du nom ; refund.input.refundTransactions[].amount.currency : règle currency_code déduite du nom ; request_credit_limit_settings.input.creditLimitSettings.amount.currency : règle currency_code déduite du nom ; request_credit_limit_settings.input.repaymentSettings.repaymentMethod.sepaDirectDebitB2B.IBAN : règle iban déduite du nom ; request_credit_limit_settings.input.repaymentSettings.repaymentMethod.sepaDirectDebitB2B.address : objet de plus de 4 niveaux, taille sérialisée bornée ; request_merchant_profile.input.expectedAverageBasket.currency : règle currency_code déduite du nom ; request_merchant_profile.input.expectedMonthlyPaymentVolume.currency : règle currency_code déduite du nom ; request_merchant_profile_update.input.expectedAverageBasket.currency : règle currency_code déduite du nom ; request_merchant_profile_update.input.expectedMonthlyPaymentVolume.currency : règle currency_code déduite du nom ; scalaires propres au schéma typés par [graphql.scalars] : AccountNumber (string), AmountValue (string), BIC (string), CCA3 (string), Currency (string), IBAN (string), PhoneNumber (string) ; schedule_standing_order.input.amount.currency : règle currency_code déduite du nom ; schedule_standing_order.input.sepaBeneficiary.iban : règle iban déduite du nom ; schedule_standing_order.input.targetAvailableBalance.currency : règle currency_code déduite du nom ; update_account_membership.input.spendingLimit.amount.currency : règle currency_code déduite du nom ; update_account_membership.input.spendingLimit.mode.calendar.daily : objet de plus de 4 niveaux, taille sérialisée bornée ; update_account_membership.input.spendingLimit.mode.calendar.monthly : objet de plus de 4 niveaux, taille sérialisée bornée ; update_account_membership.input.spendingLimit.mode.calendar.weekly : objet de plus de 4 niveaux, taille sérialisée bornée ; update_capital_deposit_shareholder_amount.input.shareholderAmount.currency : règle currency_code déduite du nom ; update_card.input.spendingLimit.amount.currency : règle currency_code déduite du nom ; update_card.input.spendingLimit.mode.calendar.daily : objet de plus de 4 niveaux, taille sérialisée bornée ; update_card.input.spendingLimit.mode.calendar.monthly : objet de plus de 4 niveaux, taille sérialisée bornée ; update_card.input.spendingLimit.mode.calendar.weekly : objet de plus de 4 niveaux, taille sérialisée bornée ; update_company_account_holder_onboarding.input.company.relatedIndividuals[].address : objet de plus de 4 niveaux, taille sérialisée bornée ; update_company_account_holder_onboarding.input.company.relatedIndividuals[].birthInfo : objet de plus de 4 niveaux, taille sérialisée bornée ; update_company_account_holder_onboarding.input.company.relatedIndividuals[].legalRepresentative : objet de plus de 4 niveaux, taille sérialisée bornée ; update_company_account_holder_onboarding.input.company.relatedIndividuals[].ultimateBeneficialOwner : objet de plus de 4 niveaux, taille sérialisée bornée ; update_company_account_holder_onboarding.input.company.relatedIndividuals[].unitedStatesTaxInfo : objet de plus de 4 niveaux, taille sérialisée bornée ; update_received_sepa_direct_debit_b2b_mandate.input.iban : règle iban déduite du nom
- [x] `license` : licence de la spécification : MIT (LICENSE du dépôt swan-io/swan-partner-frontend, « Copyright (c) 2022 Swan »), recopiée avec le texte de la licence dans crates/lyxal_connect/specs/swan/LICENSE
- [x] `rate_limit` : débit déclaré : {"burst": 10, "level": "connection", "per_second": 5} (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs secrets retirés des réponses (output.redact) : downloadUrl (9), mandateDocumentUrl (6), url (1)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : activate_digital_card, activate_physical_card, add_account_membership, add_account_memberships, add_card, add_cards, add_cards_with_group_delivery, add_digital_card, add_digital_cards, add_direct_debit_funding_source, add_external_account, add_external_identification, add_internal_direct_debit_payment_mandate, add_or_update_external_account_balance, add_received_internal_direct_debit_b2b_mandate, add_received_sepa_direct_debit_b2b_mandate, add_sepa_direct_debit_payment_mandate, add_single_use_virtual_card, add_single_use_virtual_cards, add_trusted_international_beneficiary, add_trusted_sepa_beneficiaries, add_trusted_sepa_beneficiary, add_virtual_iban_entry, allow_sdd, allow_sdd_virtual_iban_entry, bind_account_membership, cancel_capital_deposit_case, cancel_card, cancel_consent, cancel_digital_card, cancel_funding_source, cancel_merchant_payment, cancel_merchant_payment_method_update_request, cancel_merchant_profile_update_request, cancel_physical_card, cancel_physical_card_renewal, cancel_standing_order, cancel_transaction, cancel_virtual_iban_entry, close_account, confirm_physical_card_renewal, create_capital_deposit, create_capital_deposit_case, create_merchant_payment_link, create_multi_consent, deactivate_user, delete_export_file, delete_supporting_document, deny_sdd, deny_sdd_virtual_iban_entry, disable_account_membership, disable_merchant_payment_method, disable_merchant_profile, enable_received_direct_debit_mandate, export_account_data, export_account_holder_data, export_account_membership_data, export_card_data, export_onboarding_data, export_transaction_data, export_user_data, finalize_account_holder_onboarding, initiate_check_merchant_payment, initiate_credit_transfers, initiate_funding_request, initiate_international_credit_transfer, initiate_merchant_payment_collection, initiate_sepa_direct_debit_merchant_payment, open_account, print_physical_card, refund, remove_webhook_subscription, replay_webhook_event, request_credit_limit_settings, request_merchant_payment_methods, request_merchant_payment_methods_update, request_merchant_profile, request_merchant_profile_update, resume_account_membership, resume_physical_card, return_transaction, schedule_standing_order, suspend_account_membership, suspend_physical_card, suspend_received_direct_debit_mandate, update_account, update_account_holder, update_account_holder_pricing_policy, update_account_holder_risk_info, update_account_membership, update_account_settings, update_capital_deposit_case_company, update_capital_deposit_shareholder_amount, update_card, update_merchant_payment_method_rolling_reserve, update_received_sepa_direct_debit_b2b_mandate
