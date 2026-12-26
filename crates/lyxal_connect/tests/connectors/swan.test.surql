-- lyxal-test: assertions
-- Connecteur swan (banque, API GraphQL « Partner ») : en-tête (environnement en étiquette
-- d'adresse, jeton de projet et jeton d'utilisateur, hôtes de l'API et du point de jeton) ;
-- opérations déclarées GraphQL jouées sous l'identité sans droits des fonctions de connecteurs :
-- document et variables, page suivante d'une connexion Relay (arêtes), résultat en union d'une
-- mutation (succès pointé, rejet typé rendu dans un 200 jamais pris pour un succès), adresse de
-- consentement rendue à l'appelant, erreurs GraphQL et HTTP, contrôle des entrées.
-- connecteurs: swan
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, environnements, moyens, essai, services et exclusions
-- en tant que: runner
{
    LET $pkg = fn::test_connector_swan();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "swan" AND $pkg.header.base_url = "https://api.swan.io/{environment}"
        AND $pkg.header.hosts == { exact: ["api.swan.io", "oauth.swan.io"], suffixes: [] }
        AND $pkg.header.categories == ["banking"]
        AND $pkg.header.address_labels.environment.source = "config"
        AND $pkg.header.address_labels.environment.pipeline[0].options.allowed == ["live-partner", "sandbox-partner"]
        AND $pkg.header.auth.kind == ["oauth2_client_credentials", "oauth2_code"]
        AND $pkg.header.auth.apply == ["bearer", "bearer"]
        AND $pkg.header.auth[0].token_url = "https://oauth.swan.io/oauth2/token" AND $pkg.header.auth[0].client_auth = "client_secret_post"
        AND $pkg.header.auth[1].authorize_url = "https://oauth.swan.io/oauth2/auth" AND $pkg.header.auth[1].token_url = "https://oauth.swan.io/oauth2/token"
        AND $pkg.header.auth[1].pkce = "none" AND $pkg.header.auth[1].client_auth = "client_secret_post"
        AND $pkg.header.auth[1].default_scopes == ["openid", "offline"] AND $pkg.header.auth[1].test.operation = "user_whoami" AND $pkg.header.auth[1].whoami.operation = "user_whoami"
        AND $pkg.header.test.operation = "project_whoami" AND $pkg.header.whoami.operation = "project_whoami"
        AND $pkg.header.triggers == [{ id: "events", kind: "webhook_manual", verification: "shared_token", signature: { header: "x-swan-secret" }, secret: "supplied", event_id: "/eventId", event_type: "/eventType", labels: { name: "connect.swan.events" } }]
        AND fn::connect_trigger_problems($pkg.header.triggers[0]) == []
        AND array::len($pkg.operations) = 167
        AND array::len(array::distinct($pkg.operations.service)) = 16
        AND $pkg.operations.id CONTAINSALL ["project_info_get", "account_list", "transaction_list", "initiate_credit_transfers", "close_account", "add_card", "iban_validation_get"]
        -- Numéros de carte, secrets des webhooks, consentement par signature du serveur, parcours sans jeton : exclus
        AND $pkg.operations.id CONTAINSNONE ["view_card_numbers", "view_physical_card_pin", "add_webhook_subscription", "update_webhook_subscription", "probe_webhook_endpoint", "grant_consent_with_server_signature", "request_terminal_connection_token", "verify_beneficiary", "generate_supporting_document_upload_url"]
        -- Mutations à résultat en union : rejets typés lus par leur type, jamais sélectionnés
        AND array::len($pkg.operations[WHERE errors.rejection IS NOT NONE]) = 104
        AND array::len($pkg.operations[WHERE errors.rejection IS NOT NONE AND (effect != "write" OR !string::starts_with(errors.rejection.pointer, "/data/") OR !string::contains(http.body.graphql.query, "__typename") OR string::contains(http.body.graphql.query, "Rejection"))]) = 0
        AND array::len($pkg.operations[WHERE functions IS NONE AND errors.style != "graphql_errors"]) = 0
        AND array::len($pkg.operations[WHERE http.method != "POST" OR http.path != ["graphql"]]) = 0
        -- Aucun champ de secret dans un document
        AND array::len($pkg.operations[WHERE string::contains(http.body.graphql.query, "secret") OR string::contains(http.body.graphql.query, "inAppProvisioningData") OR string::contains(http.body.graphql.query, "confidential")]) = 0
        AND ($op("account_list")).effect = "read" AND ($op("initiate_credit_transfers")).effect = "write";
};

-- test: liste paginée : document, variables, arêtes, page suivante et dernière page
-- en tant que: runner
{
    LET $pkg = fn::test_connector_swan();
    LET $list = array::find($pkg.operations, |$o| $o.id = "account_list");
    LET $request = fn::connect_declared_request($list, { input: { first: 20 }, config: { environment: "sandbox-partner" }, account: {}, language: "fr" });
    LET $next = fn::connect_declared_request($list, { input: { first: 20 }, config: { environment: "sandbox-partner" }, account: {}, page: { after: "c2" }, language: "fr" });
    LET $more = fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: { data: { accounts: { totalCount: 3, pageInfo: { hasNextPage: true, endCursor: "c2" }, edges: [{ cursor: "c1", node: { id: "compte-1" } }, { cursor: "c2", node: { id: "compte-2" } }] } } } }, input: {}, language: "fr" });
    LET $last = fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: { data: { accounts: { totalCount: 3, pageInfo: { hasNextPage: false, endCursor: "c3" }, edges: [{ cursor: "c3", node: { id: "compte-3" } }] } } } }, input: {}, language: "fr" });
    RETURN $list.pagination == { style: "graphql_cursor", field: "after", next: "/data/accounts/pageInfo/endCursor", has_more: "/data/accounts/pageInfo/hasNextPage" }
        AND $request.method = "POST" AND $request.path == ["graphql"]
        AND string::starts_with($request.body.json.query, "query Accounts(") AND $request.body.json.operationName = "Accounts"
        AND string::contains($request.body.json.query, "edges { cursor node { id number name")
        AND $request.body.json.variables.first = 20 AND $request.body.json.variables.after IS NONE
        AND $next.body.json.variables.after = "c2"
        AND $more.data.output.accounts.node.id == ["compte-1", "compte-2"] AND $more.data.next == { after: "c2" }
        AND $last.data.output.accounts.node.id == ["compte-3"] AND $last.data.next IS NONE;
};

-- test: mutation à résultat en union : succès pointé avec l'adresse de consentement, rejet typé rendu dans un 200 en refus du service avec le nom de son type
-- en tant que: runner
{
    LET $pkg = fn::test_connector_swan();
    LET $close = array::find($pkg.operations, |$o| $o.id = "close_account");
    LET $transfer = array::find($pkg.operations, |$o| $o.id = "initiate_credit_transfers");
    LET $respond = |$operation: object, $body: any| fn::connect_declared_response($operation, { response: { status: 200, headers: {}, body: $body }, input: {}, language: "fr" });
    LET $consent = { id: "consentement-1", status: "Created", consentUrl: "https://identity.swan.io/consent?consentId=consentement-1" };
    LET $closed = $respond($close, { data: { closeAccount: { __typename: "CloseAccountSuccessPayload", consent: $consent } } });
    -- Rejet typé de Swan : 200, membre de rejet de l'union ; le document ne sélectionne que le
    -- succès, le type rendu est lu (errors.rejection), jamais un libellé
    LET $rejected = $respond($close, { data: { closeAccount: { __typename: "AccountNotFoundRejection" } } });
    -- Plusieurs succès sans champ commun : membre de succès rendu entier
    LET $settings = array::find($pkg.operations, |$o| $o.id = "update_account_settings");
    LET $pending = $respond($settings, { data: { updateAccountSettings: { __typename: "UpdateAccountSettingsConsentPending", consent: $consent } } });
    LET $ineligible = $respond($settings, { data: { updateAccountSettings: { __typename: "AccountTypeNotEligibleRejection" } } });
    LET $empty = $respond($close, { data: { closeAccount: {} } });
    LET $sent = $respond($transfer, { data: { initiateCreditTransfers: { __typename: "InitiateCreditTransfersSuccessPayload", payment: { id: "paiement-1", statusInfo: { status: "ConsentPending", __typename: "PaymentConsentPending", consent: $consent } } } } });
    LET $refused = $respond($transfer, { data: { initiateCreditTransfers: { __typename: "ForbiddenRejection" } } });
    -- Succès dont le champ est nul (remboursement sans consentement à donner) : rendu tel quel
    LET $refund = array::find($pkg.operations, |$o| $o.id = "refund");
    LET $refunded = $respond($refund, { data: { refund: { __typename: "RefundSuccessPayload", consent: NULL } } });
    LET $funding = array::find($pkg.operations, |$o| $o.id = "add_direct_debit_funding_source");
    RETURN $close.output.pointer = "/data/closeAccount/consent"
        AND string::contains($close.http.body.graphql.query, "__typename\n    ... on CloseAccountSuccessPayload { consent {")
        AND string::contains($close.http.body.graphql.query, "consentUrl")
        AND !string::contains($close.http.body.graphql.query, "Rejection")
        AND $closed.ok AND $closed.data.output.consent.consentUrl = "https://identity.swan.io/consent?consentId=consentement-1"
        AND $close.errors == { style: "graphql_errors", rejection: { pointer: "/data/closeAccount", success: ["CloseAccountSuccessPayload"] } }
        AND !$rejected.ok AND $rejected.error.code = "CONNECT_REMOTE_REJECTED" AND $rejected.error.details == { status: 200, provider_code: "AccountNotFoundRejection" }
        AND $settings.output.pointer = "/data/updateAccountSettings"
        AND $settings.errors.rejection.success == ["UpdateAccountSettingsSuccess", "UpdateAccountSettingsConsentPending"]
        AND !string::contains($settings.http.body.graphql.query, "Rejection")
        AND $pending.ok AND $pending.data.output.update_account_settings.consent.consentUrl = "https://identity.swan.io/consent?consentId=consentement-1"
        AND !$ineligible.ok AND $ineligible.error.code = "CONNECT_REMOTE_REJECTED" AND $ineligible.error.details.provider_code = "AccountTypeNotEligibleRejection"
        AND !$empty.ok AND $empty.error.code = "CONNECT_RESPONSE_INVALID"
        AND $transfer.output.pointer = "/data/initiateCreditTransfers/payment"
        AND string::contains($transfer.http.body.graphql.query, "... on PaymentConsentPending { consent {")
        AND $sent.ok AND $sent.data.output.payment.statusInfo.consent.consentUrl = "https://identity.swan.io/consent?consentId=consentement-1"
        AND !$refused.ok AND $refused.error.code = "CONNECT_REMOTE_REJECTED" AND $refused.error.details.provider_code = "ForbiddenRejection"
        AND $refunded.ok AND $refunded.data.output == { consent: NULL }
        -- Consentement d'un mandat créé avec une source d'alimentation : état du mandat développé
        AND string::contains($funding.http.body.graphql.query, "... on PaymentMandateConsentPendingStatusInfo { consent {");
};

-- test: requête à résultat en union (IBAN valide ou invalide) rendue entière ; erreurs GraphQL et HTTP
-- en tant que: runner
{
    LET $pkg = fn::test_connector_swan();
    LET $iban = array::find($pkg.operations, |$o| $o.id = "iban_validation_get");
    LET $project = array::find($pkg.operations, |$o| $o.id = "project_info_get");
    LET $respond = |$operation: object, $status: int, $headers: object, $body: any| fn::connect_declared_response($operation, { response: { status: $status, headers: $headers, body: $body }, input: {}, language: "fr" });
    LET $request = fn::connect_declared_request($iban, { input: { input: { iban: "FR7630006000011234567890189" } }, config: { environment: "live-partner" }, account: {}, language: "fr" });
    LET $invalid = $respond($iban, 200, {}, { data: { ibanValidation: { __typename: "InvalidIban", iban: "FR00", code: "InvalidLength", message: "Invalid length" } } });
    RETURN $request.body.json.variables.input.iban = "FR7630006000011234567890189"
        AND string::contains($request.body.json.query, "... on ValidIban {") AND string::contains($request.body.json.query, "... on InvalidIban { iban code message }")
        AND $invalid.ok AND $invalid.data.output.iban_validation.__typename = "InvalidIban" AND $invalid.data.output.iban_validation.code = "InvalidLength"
        AND ($respond($project, 200, {}, { data: { projectInfo: { id: "projet-1", name: "Atelier" } } })).data.output.project_info.id = "projet-1"
        AND ($respond($project, 200, {}, { errors: [{ message: "Unexpected error" }], data: NULL })).error.code = "CONNECT_REMOTE_REJECTED"
        AND ($respond($project, 401, {}, { errors: [{ message: "Unauthenticated" }] })).error.code = "CONNECT_REMOTE_AUTH_FAILED"
        AND ($respond($project, 403, {}, {})).error.details == { status: 403 }
        AND ($respond($project, 429, { "retry-after": "3" }, {})).error.details == { status: 429, retry_after: "3" }
        AND ($respond($project, 503, {}, "")).error.code = "CONNECT_REMOTE_UNAVAILABLE";
};

-- test: entrées : montant en texte, devise, IBAN, énumérations, clés inconnues refusées
-- en tant que: runner
{
    LET $pkg = fn::test_connector_swan();
    LET $transfer = array::find($pkg.operations, |$o| $o.id = "initiate_credit_transfers");
    LET $check = |$input: object| fn::connect_input_check($input, $transfer.input);
    LET $one = { amount: { value: "120.50", currency: "EUR" }, sepaBeneficiary: { iban: "FR7630006000011234567890189", name: "Atelier Exemple", save: false } };
    RETURN ($check({ input: { consentRedirectUrl: "https://app.exemple.test/retour", creditTransfers: [$one], idempotencyKey: "cle-1" } })).valid
        AND !($check({ input: { creditTransfers: [$one] } })).valid
        AND !($check({ input: { consentRedirectUrl: "https://app.exemple.test/retour", creditTransfers: [{ amount: { value: 120.5, currency: "EUR" } }] } })).valid
        AND !($check({ input: { consentRedirectUrl: "https://app.exemple.test/retour", creditTransfers: [{ amount: { value: "120.50", currency: "EURO" } }] } })).valid
        AND !($check({ input: { consentRedirectUrl: "https://app.exemple.test/retour", creditTransfers: [{ amount: { value: "1", currency: "EUR" }, sepaBeneficiary: { iban: "FR00", name: "x" } }] } })).valid
        AND !($check({ input: { consentRedirectUrl: "https://app.exemple.test/retour", creditTransfers: [{ amount: { value: "1", currency: "EUR" }, mode: "Rapide" }] } })).valid
        AND !($check({ input: { consentRedirectUrl: "https://app.exemple.test/retour", creditTransfers: [$one], inconnu: true } })).valid;
};

-- test: user_whoami : requête, compte, libellé de repli, réponses et erreurs sans contenu recopié
-- en tant que: runner
{
    LET $call = |$status: int, $headers: object, $body: any| fn::connect_op_swan_v0_user_whoami_response({ response: { status: $status, headers: $headers, body: $body }, input: {}, config: {}, language: "fr" });
    LET $doc = |$id: any, $name: any| { data: { user: { id: $id, fullName: $name } } };
    LET $whoami = array::find(fn::test_connector_swan().operations, |$o| $o.id = "user_whoami");
    LET $asked = fn::connect_declared_request($whoami, { input: {}, config: {}, account: {}, language: "fr" });
    RETURN $whoami.effect = "read" AND $whoami.input == { fields: {}, unknown_keys: "reject" } AND $whoami.functions == { response: true }
        AND string::contains($whoami.http.body.graphql.query, "{ user { id fullName } }")
        AND ($call(200, {}, $doc("id-1", "Atelier"))).data == { output: { account_id: "id-1", account_label: "Atelier" } }
        AND ($call(200, {}, $doc("id-1", NONE))).data.output.account_label = "id-1"
        AND ($call(200, {}, $doc("id-1", string::repeat("x", 201)))).data.output.account_label = "id-1"
        AND ($call(200, {}, $doc(NONE, "Atelier"))).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(200, {}, $doc(string::repeat("c", 129), "Atelier"))).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(200, {}, "")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(401, {}, {})).error.code = "CONNECT_REMOTE_AUTH_FAILED" AND ($call(401, {}, {})).error.details == { status: 401 }
        AND ($call(403, {}, { message: "personne@exemple.test" })).error.details == { status: 403 }
        AND ($call(429, { "retry-after": "2" }, {})).error.details == { status: 429, retry_after: "2" }
        AND ($call(429, { "retry-after": "une attente trop longue" }, {})).error.details == { status: 429 }
        AND ($call(502, {}, "")).error.code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($call(200, {}, { errors: [{ message: "personne@exemple.test", extensions: { code: "UNAUTHENTICATED" } }] })).error.code = "CONNECT_REMOTE_AUTH_FAILED"
        AND ($call(200, {}, { errors: [{ message: "personne@exemple.test" }], data: { user: { id: "id-1" } } })).error.details == { status: 200 };
};

-- test: project_whoami : requête, compte, libellé de repli, réponses et erreurs sans contenu recopié
-- en tant que: runner
{
    LET $call = |$status: int, $headers: object, $body: any| fn::connect_op_swan_v0_project_whoami_response({ response: { status: $status, headers: $headers, body: $body }, input: {}, config: {}, language: "fr" });
    LET $doc = |$id: any, $name: any| { data: { projectInfo: { id: $id, name: $name } } };
    LET $whoami = array::find(fn::test_connector_swan().operations, |$o| $o.id = "project_whoami");
    LET $asked = fn::connect_declared_request($whoami, { input: {}, config: {}, account: {}, language: "fr" });
    RETURN $whoami.effect = "read" AND $whoami.input == { fields: {}, unknown_keys: "reject" } AND $whoami.functions == { response: true }
        AND string::contains($whoami.http.body.graphql.query, "{ projectInfo { id name } }")
        AND ($call(200, {}, $doc("id-1", "Atelier"))).data == { output: { account_id: "id-1", account_label: "Atelier" } }
        AND ($call(200, {}, $doc("id-1", NONE))).data.output.account_label = "id-1"
        AND ($call(200, {}, $doc("id-1", string::repeat("x", 201)))).data.output.account_label = "id-1"
        AND ($call(200, {}, $doc(NONE, "Atelier"))).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(200, {}, $doc(string::repeat("c", 129), "Atelier"))).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(200, {}, "")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(401, {}, {})).error.code = "CONNECT_REMOTE_AUTH_FAILED" AND ($call(401, {}, {})).error.details == { status: 401 }
        AND ($call(403, {}, { message: "personne@exemple.test" })).error.details == { status: 403 }
        AND ($call(429, { "retry-after": "2" }, {})).error.details == { status: 429, retry_after: "2" }
        AND ($call(429, { "retry-after": "une attente trop longue" }, {})).error.details == { status: 429 }
        AND ($call(502, {}, "")).error.code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($call(200, {}, { errors: [{ message: "personne@exemple.test", extensions: { code: "UNAUTHENTICATED" } }] })).error.code = "CONNECT_REMOTE_AUTH_FAILED"
        AND ($call(200, {}, { errors: [{ message: "personne@exemple.test" }], data: { projectInfo: { id: "id-1" } } })).error.details == { status: 200 };
};

-- test: erreurs : classe et détails lus dans le statut, corps jamais recopié
-- en tant que: runner
{
    LET $err = |$status: int| fn::connect_op_swan_v0_error({ response: { status: $status, headers: {}, body: { message: "personne@exemple.test" } }, language: "fr" }).error;
    RETURN ($err(429)).code = "CONNECT_REMOTE_RATE_LIMITED" AND ($err(429)).details == { status: 429 }
        AND ($err(401)).code = "CONNECT_REMOTE_AUTH_FAILED"
        AND ($err(503)).code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($err(422)).code = "CONNECT_REMOTE_REJECTED" AND ($err(422)).details == { status: 422 };
};
