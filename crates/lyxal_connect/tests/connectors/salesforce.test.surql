-- lyxal-test: assertions
-- Connecteur salesforce (lot P2, API REST v67.0) : paquet écrit à la main, adresse de
-- l'organisation rendue par le point de jeton ; fonctions propres jouées sous l'identité sans
-- droits des fonctions de connecteurs (champs à secret refusés, SOQL en lecture seule, écritures).
-- connecteurs: salesforce
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : adresses, moyen, essai, effets, écritures sensibles
-- en tant que: runner
{
    LET $pkg = fn::test_connector_salesforce();
    LET $mode = $pkg.header.auth[0];
    RETURN $pkg.header.base_url = "https://{instance.*}.my.salesforce.com/services/data"
        AND $pkg.header.auth.kind == ["oauth2_code"] AND $mode.default_scopes == ["api", "refresh_token"] AND $mode.token_fields.account_id = "/id"
        AND $pkg.header.test.operation = "resource_list" AND array::len($pkg.operations) = 35
        AND fn::connect_address_urls($pkg.header.base_url, $pkg.header.address_labels) == ["https://x.my.salesforce.com/services/data"]
        AND fn::connect_address_check($pkg.header, ["instance"], "token", { instance: "acme--dev.sandbox" }).value == { instance: "acme--dev.sandbox" }
        AND !fn::connect_address_check($pkg.header, ["instance"], "token", { instance: "acme/x" }).valid
        AND fn::connect_address_check($pkg.header, ["environment"], "config", {}).value == { environment: "production" };
};

-- test: noms de champs : secrets refusés sous toutes leurs formes, champs courants admis
-- en tant que: runner
{
    LET $allowed = |$t: string| fn::connect_op_salesforce_v0_allowed([$t]);
    RETURN array::all(["Name", "Owner.Name", "Signature", "AccountNumber", "PhotoUrl", "VersionDataUrl", "Code__c", "ProfileUrl", "Files", "SELECT Id FROM Account WHERE Name = 'Token d\\'or'"], $allowed)
        AND array::all(["AccessToken", "accesstoken", "OauthToken", "SharedSecret", "ConsumerSecret", "ConsumerKey", "SecretValue", "Password", "Mot_Password__c", "TwoFactorInfo", "TwoFactorTempCode", "SessionKey", "PrivateKey", "Api_Key__c", "PartnerApiKey", "InputCardNumber", "AccessCode", "LogFile", "EventLogFile", "DistributionPublicUrl", "ContentDownloadUrl", "PdfDownloadUrl", "DownloadUrl", "InvitationLink", "DigitalSignatureUrl", "SessionRecordingUrl", "FileURL", "GatewayToken", "SELECT FIELDS(ALL) FROM Account LIMIT 200", "SELECT fields ( standard ) FROM Account", "Name = 'ouvert"], |$t: string| !$allowed($t));
};

-- test: record_query : lecture seule, champs à secret refusés, taille de page, page suivante
-- en tant que: runner
{
    LET $ask = |$q: string| fn::connect_op_salesforce_v0_record_query_request({ input: { query: $q } });
    LET $refused = |$q: string| array::last(($ask($q)).path) IS NONE;
    LET $first = fn::connect_op_salesforce_v0_record_query_request({ input: { query: "select Id from Account", batch_size: 500 } });
    LET $next = fn::connect_op_salesforce_v0_record_query_request({ input: { query: "select Id from Account", batch_size: 500 }, page: { url: "/services/data/v67.0/query/01g-500" } });
    RETURN $first == { method: "GET", path: ["v67.0", "query"], query: { q: "select Id from Account" }, headers: { "sforce-query-options": "batchSize=500" }, auth: "default" }
        AND $next == { method: "GET", url: "/services/data/v67.0/query/01g-500", headers: { "sforce-query-options": "batchSize=500" }, auth: "default" }
        AND !$refused("SELECT Id, (SELECT LastName FROM Contacts) FROM Account WHERE Name = 'for update'")
        AND $refused("SELECT Id FROM Account FOR UPDATE") AND $refused("SELECT Id FROM Account LIMIT 1 for  view") AND $refused("SELECT Id FROM Contact FOR REFERENCE")
        AND $refused("SELECT Title FROM FAQ__kav WHERE Id = 'x' UPDATE VIEWSTAT") AND $refused("DELETE FROM Account") AND $refused("FIND {x}")
        AND $refused("SELECT MAX(SharedSecret) x FROM TwoFactorInfo") AND $refused("SELECT Id FROM User WHERE Api_Key__c LIKE 'a%'") AND $refused("SELECT Id FROM Lead ORDER BY Token__c")
        AND $refused("SELECT Id, (SELECT AccessToken FROM Jetons__r) FROM User")
        AND fn::connect_op_salesforce_v0_record_query_all_request({ input: { query: "SELECT Id FROM Account" } }).path == ["v67.0", "queryAll"];
};

-- test: lectures : champs nommés, champ à secret refusé avant l'envoi
-- en tant que: runner
{
    LET $id = "001Dn00000ExempAAA";
    LET $get = fn::connect_op_salesforce_v0_record_get_request({ input: { object: "Account", id: $id, fields: ["Id", "Owner.Name"] } });
    LET $many = fn::connect_op_salesforce_v0_records_get_request({ input: { object: "Account", ids: [$id], fields: ["Id"] } });
    LET $related = fn::connect_op_salesforce_v0_related_record_list_request({ input: { object: "Account", id: $id, relationship: "Contacts", fields: ["Name"] } });
    LET $more = fn::connect_op_salesforce_v0_related_record_list_request({ input: { object: "Account", id: $id, relationship: "Contacts", fields: ["Name"] }, page: { url: "/services/data/v67.0/query/01g-2000" } });
    LET $search = fn::connect_op_salesforce_v0_record_search_request({ input: { text: "Exemple", objects: [{ name: "Lead", fields: ["Id"], where: "Company = 'Secret SA'" }] } });
    LET $filter = fn::connect_op_salesforce_v0_record_search_request({ input: { text: "Exemple", objects: [{ name: "User", fields: ["Id"], where: "Api_Key__c LIKE 'a%'" }] } });
    RETURN $get.path == ["v67.0", "sobjects", "Account", $id] AND $get.query == { fields: "Id,Owner.Name" }
        AND $many.path == ["v67.0", "composite", "sobjects", "Account"] AND $many.body.json == { ids: [$id], fields: ["Id"] }
        AND $related.path == ["v67.0", "sobjects", "Account", $id, "Contacts"] AND $more.url = "/services/data/v67.0/query/01g-2000"
        AND $search.path == ["v67.0", "parameterizedSearch"] AND $search.body.json == { q: "Exemple", sobjects: [{ name: "Lead", fields: ["Id"], where: "Company = 'Secret SA'" }] }
        AND $filter.path == ["v67.0", NONE]
        AND fn::connect_op_salesforce_v0_record_get_request({ input: { object: "OauthToken", id: $id, fields: ["Id", "DeleteToken"] } }).path == ["v67.0", NONE]
        AND fn::connect_op_salesforce_v0_records_get_request({ input: { object: "User", ids: [$id], fields: ["Manager.Pwd_Password__c"] } }).path == ["v67.0", NONE]
        AND fn::connect_op_salesforce_v0_related_record_list_request({ input: { object: "User", id: $id, relationship: "OauthTokens", fields: ["Id"] } }).path == ["v67.0", NONE];
};

-- test: écritures : fiche, fiche liée, tout ou rien, secret ou valeur trop profonde refusés
-- en tant que: runner
{
    LET $id = "001Dn00000ExempAAA";
    LET $create = |$record: object| fn::connect_op_salesforce_v0_record_create_request({ input: { object: "Contact", record: $record } });
    LET $linked = $create({ LastName: "Exemple", Account: { Code__c: "C42" }, Birthdate: NULL });
    LET $update = fn::connect_op_salesforce_v0_record_update_request({ input: { object: "Contact", id: $id, record: { LastName: "Essai" } } });
    LET $upsert = |$field: string, $only: any| fn::connect_op_salesforce_v0_record_upsert_request({ input: { object: "Contact", external_id_field: $field, external_id: "7", record: { LastName: "Essai" }, update_only: $only } });
    LET $two = [{ id: $id, LastName: "A" }, { id: $id, LastName: "B" }];
    LET $all = { allOrNone: true, records: [{ attributes: { type: "Contact" }, id: $id, LastName: "A" }, { attributes: { type: "Contact" }, id: $id, LastName: "B" }] };
    LET $made = fn::connect_op_salesforce_v0_records_create_request({ input: { object: "Contact", records: $two } });
    LET $changed = fn::connect_op_salesforce_v0_records_update_request({ input: { object: "Contact", records: $two } });
    LET $merged = |$field: string| fn::connect_op_salesforce_v0_records_upsert_request({ input: { object: "Contact", external_id_field: $field, records: $two } });
    LET $merge = $merged("Code__c");
    RETURN $linked.method = "POST" AND $linked.path == ["v67.0", "sobjects", "Contact"] AND $linked.body.json == { LastName: "Exemple", Account: { Code__c: "C42" }, Birthdate: NULL }
        AND $update.method = "PATCH" AND $update.path == ["v67.0", "sobjects", "Contact", $id]
        AND ($upsert("Code__c", true)).query == { updateOnly: "true" } AND ($upsert("Code__c", NONE)).query IS NONE AND ($upsert("Code__c", NONE)).path == ["v67.0", "sobjects", "Contact", "Code__c", "7"]
        AND ($upsert("Token__c", NONE)).path == ["v67.0", NONE]
        AND $made.method = "POST" AND $made.path == ["v67.0", "composite", "sobjects"] AND $made.body.json == $all
        AND $changed.method = "PATCH" AND $changed.path == ["v67.0", "composite", "sobjects"] AND $changed.body.json == $all
        AND $merge.path == ["v67.0", "composite", "sobjects", "Contact", "Code__c"] AND ($merged("Token__c")).path == ["v67.0", NONE]
        AND ($create({ Password__c: "x" })).path == ["v67.0", NONE] AND ($create({ Account: { Api_Key__c: "x" } })).path == ["v67.0", NONE]
        AND ($create({ Account: { Owner: { Name: "x" } } })).path == ["v67.0", NONE] AND ($create({ Liste: [1] })).path == ["v67.0", NONE];
};

-- test: une écriture n'atteint que la fiche nommée : objets, fiches enfants et liées
-- en tant que: runner
{
    LET $pkg = fn::test_connector_salesforce();
    LET $writes = array::filter($pkg.operations, |$o| $o.effect = "write" AND $o.service = "records");
    LET $rule = |$o: object, $name: string| fn::validation_object_execute({ object: $name }, { fields: { object: $o.input.fields.object }, unknown_keys: "reject" }, 20).valid;
    LET $flat = |$record: object| fn::connect_op_salesforce_v0_flat($record);
    RETURN array::len($writes) = 8
        AND array::all($writes, |$o| $rule($o, "Account") AND $rule($o, "ns__Chantier__c"))
        AND array::all($writes, |$o| array::all(["User", "PermissionSetAssignment", "ApexClass", "NamedCredential", "ContentDistribution", "AccountShare", "Chantier__e", "account"], |$n| !$rule($o, $n)))
        AND $flat({ LastName: "A", Account: { Code__c: "C42" }, Owner: { Username: "a@example.com" }, Phone: NULL })
        AND array::all([
            { attributes: { type: "User" } },
            { Attributes: "User" },
            { Contacts: { records: [{ LastName: "B" }] } },
            { Contacts: { records: "x" } },
            { Contacts: [{ LastName: "B" }] },
            { Account: { Code__c: "C42", Name: "Changé" } },
            { Account: { attributes: { type: "User" } } },
            { Account: { Attributes: "User" } },
            { Account: { Owner: { Username: "a@example.com" } } },
            { Account: {} }
        ], |$r| !$flat($r));
};

-- test: réponses : tout ou rien refusé, approbation refusée dans un 200, page suivante, dernière page
-- en tant que: runner
{
    LET $pkg = fn::test_connector_salesforce();
    LET $read = |$id: string, $body: any| fn::connect_declared_response(array::find($pkg.operations, |$o| $o.id = $id), { response: { status: 200, headers: {}, body: $body }, input: {}, language: "fr" });
    LET $refused = [{ success: false, errors: [{ statusCode: "ALL_OR_NONE_OPERATION_ROLLED_BACK" }] }, { success: false, errors: [{ statusCode: "REQUIRED_FIELD_MISSING" }] }];
    LET $page = $read("record_query", { totalSize: 3, done: false, nextRecordsUrl: "/services/data/v67.0/query/01g-2", records: [{ Id: "1" }, { Id: "2" }] });
    LET $last = $read("record_query", { totalSize: 3, done: true, records: [{ Id: "3" }] });
    RETURN ($read("records_create", $refused)).error.code = "CONNECT_REMOTE_REJECTED" AND ($read("approval_submit", [{ success: false }])).error.code = "CONNECT_REMOTE_REJECTED"
        AND ($read("process_rule_trigger", { success: false })).error.code = "CONNECT_REMOTE_REJECTED"
        AND $page.data.output == { records: [{ Id: "1" }, { Id: "2" }], total_size: 3 } AND $page.data.next == { url: "/services/data/v67.0/query/01g-2" }
        AND $last.ok AND $last.data.next IS NONE
        AND ($read("related_record_list", { Name: "Atelier" })).data.next IS NONE;
};

-- test: aides : champs absents retirés, noms écrits, requête refusée sans chemin, écriture et lot, requête SOQL
-- en tant que: runner
{
    LET $refused = ["v67.0", NONE];
    RETURN fn::connect_op_salesforce_v0_compact({ a: 1, b: NONE }) == { a: 1 }
        AND array::sort(fn::connect_op_salesforce_v0_names({ Name: "A", Owner: { "Code__c": "7" } })) == ["Code__c", "Name", "Owner"]
        AND fn::connect_op_salesforce_v0_request("GET", ["limits"], true, { query: NONE }) == { method: "GET", path: ["v67.0", "limits"], auth: "default" }
        AND (fn::connect_op_salesforce_v0_record_count_list_request({ input: { objects: ["Account", "Contact"] } })).query == { sObjects: "Account,Contact" }
        AND (fn::connect_op_salesforce_v0_request("GET", ["limits"], false, {})).path == $refused
        AND (fn::connect_op_salesforce_v0_write({ input: { record: { Name: "A" } } }, "POST", ["sobjects"], NONE)).body == { json: { Name: "A" } }
        AND (fn::connect_op_salesforce_v0_write({ input: { record: { Contacts: { records: [] } } } }, "POST", ["sobjects"], NONE)).path == $refused
        AND (fn::connect_op_salesforce_v0_collection({ input: { object: "Account", records: [{ Name: "A" }] } }, "POST", ["composite", "sobjects"])).body.json
            == { allOrNone: true, records: [{ Name: "A", attributes: { type: "Account" } }] }
        AND (fn::connect_op_salesforce_v0_soql({ input: { query: "SELECT Id FROM Account", batch_size: 200 } }, "query")).headers == { "sforce-query-options": "batchSize=200" }
        AND (fn::connect_op_salesforce_v0_soql({ input: { query: "DELETE FROM Account" } }, "query")).path == $refused;
};
