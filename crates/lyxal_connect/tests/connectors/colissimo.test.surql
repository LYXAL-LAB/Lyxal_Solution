-- lyxal-test: assertions
-- Connecteur colissimo (lot P11, expédition) : lecture des messages et des fichiers rendus.
-- connecteurs: colissimo
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : étiquette et enlèvement en écritures, contrôles lus comme des lectures, aucun champ de compte ni jeton
-- en tant que: runner
{
    LET $pkg = fn::test_connector_colissimo();
    LET $op = |$id: string| array::first(array::filter($pkg.operations, |$o| $o.id = $id));
    RETURN ($op("label_create")).effect = "write" AND ($op("mailbox_pickup_plan")).effect = "write"
        AND ($op("label_create")).output == { format: "multipart", redact: ["pdfUrl"] }
        AND ($op("label_check")).effect = "read" AND ($op("label_get")).effect = "read"
        AND !string::contains(<string> $pkg.operations, "contractNumber") AND !string::contains(<string> $pkg.operations, "password")
        AND !string::contains(<string> $pkg.operations, "generateToken");
};

-- test: refus : message ERROR lu à tout statut, dans une réponse simple ou en plusieurs parties, sans la phrase du service
-- en tant que: runner
{
    LET $refused = [{ id: "7", type: "WARNING", messageContent: "phrase du service" }, { id: "30204", type: "ERROR", messageContent: "phrase du service" }];
    LET $read = |$status: int, $body: any| fn::connect_op_colissimo_v0_label_create_response({ response: { status: $status, headers: {}, body: $body }, input: {}, language: "fr" }).error;
    LET $answers = [$read(200, { messages: $refused }), $read(400, { messages: $refused }), $read(200, { jsonInfos: { messages: $refused } }), $read(400, { jsonInfos: { messages: $refused } })];
    LET $key = $read(400, { messages: [{ id: "30000", type: "ERROR" }] });
    LET $down = $read(500, { jsonInfos: { messages: [{ id: "10", type: "ERROR" }] } });
    RETURN array::all($answers, |$e| $e.code = "CONNECT_REMOTE_REJECTED" AND $e.details.provider_code = "30204")
        AND !string::contains(<string> $answers, "phrase du service")
        AND $key.code = "CONNECT_REMOTE_AUTH_FAILED" AND ($read(403, "refus")).code = "CONNECT_REMOTE_AUTH_FAILED"
        AND $down.code = "CONNECT_REMOTE_UNAVAILABLE" AND $down.details.provider_code = "10"
        AND ($read(404, NONE)).code = "CONNECT_REMOTE_REJECTED" AND ($read(429, NONE)).code = "CONNECT_REMOTE_RATE_LIMITED";
};

-- test: étiquette : numéro lu aux deux places documentées, étiquette exigée, avertissements rendus par leur numéro
-- en tant que: runner
{
    LET $file = { size: 4, content_type: "application/octet-stream", content_base64: "JVBERg==" };
    LET $messages = [{ id: "0", type: "INFOS" }, { id: "12", type: "WARNING" }];
    LET $read = |$body: object| fn::connect_op_colissimo_v0_label_create_response({ response: { status: 200, headers: {}, body: $body }, input: {}, language: "fr" });
    LET $nested = $read({ jsonInfos: { messages: $messages, labelV2Response: { parcelNumber: "6A1", parcelNumberPartner: "p" } }, label: $file, cn23: $file });
    LET $root = $read({ jsonInfos: { messages: $messages, parcelNumber: "6A2" }, label: $file });
    LET $invalid = [
        $read({ jsonInfos: { messages: $messages, parcelNumber: "6A2" } }),
        $read({ jsonInfos: { messages: $messages, parcelNumber: "6A2" }, cn23: $file }),
        $read({ jsonInfos: { messages: $messages, parcelNumber: "6A2" }, label: object::extend($file, { size: 0, content_base64: "" }) }),
        $read({ jsonInfos: { messages: $messages }, label: $file }),
        $read({ jsonInfos: { parcelNumber: "6A2" }, label: $file }),
        $read({ label: $file })
    ];
    RETURN $nested.data.output == { parcel_number: "6A1", partner_parcel_number: "p", documents: { label: $file, cn23: $file }, warnings: ["12"] }
        AND $root.data.output.parcel_number = "6A2" AND $root.data.output.partner_parcel_number IS NULL
        AND array::all($invalid, |$r| $r.error.code = "CONNECT_RESPONSE_INVALID");
};

-- test: retours : jour d'enlèvement à l'heure de Paris, été comme hiver ; valeur illisible écartée
-- en tant que: runner
{
    LET $read = fn::connect_op_colissimo_v0_mailbox_pickup_date_list_response({ response: { status: 200, headers: {}, body: { messages: [{ id: "0", type: "INFOS" }], mailBoxPickingDates: [1491602400000, 1767308400000, "2026-01-05", "x", -1, NULL] } }, input: {}, language: "fr" });
    RETURN $read.data.output.dates == ["2017-04-08", "2026-01-02", "2026-01-05"];
};

-- test: environnement : production par défaut, essai choisi à la création, toute autre valeur refusée avant l'envoi ; champs absents omis
-- en tant que: runner
{
    LET $path = |$config: object| fn::connect_op_colissimo_v0_label_create_request({ input: { letter: { parcel: { weight: 1 } } }, config: $config, account: {}, language: "fr" });
    RETURN ($path({})).path == ["sls-ws", "SlsServiceWSRest", "3.1", "generateLabel"]
        AND ($path({ environment: "sandbox" })).path == ["sandbox", "sls-ws", "SlsServiceWSRest", "3.1", "generateLabel"]
        AND ($path({ environment: "essai" })).path[0] IS NONE
        AND ($path({})).body == { json: { letter: { parcel: { weight: 1 } } } };
};

-- test: messages et fichiers : numéros d'un type, document de la réponse, fichier vide écarté, fichier attendu exigé
-- en tant que: runner
{
    LET $file = { size: 4, content_type: "application/pdf", content_base64: "JVBERg==" };
    LET $messages = [{ id: 12, type: "WARNING" }, { id: "", type: "WARNING" }, { id: "0", type: "INFOS" }];
    LET $given = { response: { status: 200, headers: {}, body: { jsonInfos: { messages: $messages }, label: $file, cn23: object::extend($file, { size: 0 }) } }, language: "fr" };
    RETURN fn::connect_op_colissimo_v0_codes($messages, "WARNING") == ["12"]
        AND (fn::connect_op_colissimo_v0_read($given)).data == { infos: { messages: $messages }, warnings: ["12"] }
        AND (fn::connect_op_colissimo_v0_documents($given)).data.documents == { label: $file }
        AND (fn::connect_op_colissimo_v0_documents(object::extend($given, { expected: "cn23" }))).error.code = "CONNECT_RESPONSE_INVALID";
};

-- test: requêtes : chaque méthode du service et ses champs, jamais ceux que l'appelant n'a pas donnés
-- en tant que: runner
{
    LET $p = |$input: object| { input: $input, config: {}, account: {}, language: "fr" };
    LET $letter = { service: { productCode: "DOM" } };
    LET $sender = { countryCode: "FR" };
    LET $direct = fn::connect_op_colissimo_v0_post($p({}), "getLabel", { parcelNumber: "6A1", outputPrintingType: NONE });
    LET $made = [
        fn::connect_op_colissimo_v0_label_check_request($p({ letter: $letter })),
        fn::connect_op_colissimo_v0_label_get_request($p({ parcel_number: "6A1" })),
        fn::connect_op_colissimo_v0_customs_document_create_request($p({ letter: $letter })),
        fn::connect_op_colissimo_v0_handover_sheet_create_request($p({ parcel_numbers: ["6A1"] })),
        fn::connect_op_colissimo_v0_international_product_get_request($p({ product_code: "COLI", country_code: "BE" })),
        fn::connect_op_colissimo_v0_mailbox_pickup_date_list_request($p({ sender: $sender })),
        fn::connect_op_colissimo_v0_mailbox_pickup_plan_request($p({ parcel_number: "6A1", mail_box_picking_date: "2026-01-02", sender: $sender }))
    ];
    RETURN array::all($made, |$r| $r.method = "POST" AND $r.auth = "default")
        AND $made.map(|$r| $r.path[3]) == ["checkGenerateLabel", "getLabel", "generateCN23", "generateBordereauByParcelsNumbers", "getProductInter", "getListMailBoxPickingDates", "planPickup"]
        AND $made.map(|$r| $r.body.json) == [
            { letter: $letter }, { parcelNumber: "6A1" }, { letter: $letter }, { generateBordereauParcelNumberList: { parcelsNumbers: ["6A1"] } },
            { productCode: "COLI", countryCode: "BE" }, { sender: $sender }, { parcelNumber: "6A1", mailBoxPickingDate: "2026-01-02", sender: $sender }
        ]
        AND $direct == $made[1];
};

-- test: réponses : contrôle, réimpression, douane, bordereau, produits et enlèvement ; ni société ni adresse rendue
-- en tant que: runner
{
    LET $file = { size: 4, content_type: "application/pdf", content_base64: "JVBERg==" };
    LET $ok = [{ id: "0", type: "INFOS" }];
    LET $p = |$body: any| { response: { status: 200, headers: {}, body: $body }, input: {}, language: "fr" };
    LET $sheet = fn::connect_op_colissimo_v0_handover_sheet_create_response($p({ jsonInfos: { messages: $ok, bordereauHeader: { bordereauNumber: 7, numberOfParcels: 2, company: "Société Exemple", address: "rue de l'Essai" } }, bordereau: $file }));
    LET $products = fn::connect_op_colissimo_v0_international_product_get_response($p({ messages: $ok, product: ["COLI", "", 3], partnerType: "DPD", returnTypeChoice: NULL }));
    LET $refused = $p({ messages: [{ id: "30204", type: "ERROR" }] });
    RETURN (fn::connect_op_colissimo_v0_label_check_response($p({ messages: $ok }))).data.output == { accepted: true, warnings: [] }
        AND (fn::connect_op_colissimo_v0_label_get_response($p({ jsonInfos: { messages: $ok }, label: $file }))).data.output == { documents: { label: $file }, warnings: [] }
        AND (fn::connect_op_colissimo_v0_customs_document_create_response($p({ jsonInfos: { messages: $ok }, cn23: $file }))).data.output == { documents: { cn23: $file }, warnings: [] }
        AND $sheet.data.output == { number: 7, parcel_count: 2, documents: { bordereau: $file }, warnings: [] }
        AND $products.data.output == { product_codes: ["COLI"], partner_type: "DPD", return_choices: [], warnings: [] }
        AND (fn::connect_op_colissimo_v0_mailbox_pickup_plan_response($p({ messages: $ok }))).data.output == { planned: true, warnings: [] }
        AND array::all([
            fn::connect_op_colissimo_v0_label_check_response($refused), fn::connect_op_colissimo_v0_label_get_response($refused),
            fn::connect_op_colissimo_v0_customs_document_create_response($refused), fn::connect_op_colissimo_v0_handover_sheet_create_response($refused),
            fn::connect_op_colissimo_v0_international_product_get_response($refused), fn::connect_op_colissimo_v0_mailbox_pickup_plan_response($refused)
        ], |$r| $r.error.details.provider_code = "30204");
};

-- test: essai de connexion : question fixe qui ne crée rien ; clé acceptée ou refusée
-- en tant que: runner
{
    LET $read = |$id: string, $type: string| fn::connect_op_colissimo_v0_service_check_response({ response: { status: 200, headers: {}, body: { messages: [{ id: $id, type: $type }] } }, input: {}, language: "fr" });
    LET $asked = fn::connect_op_colissimo_v0_service_check_request({ input: {}, config: {}, account: {}, language: "fr" });
    RETURN $asked.path[3] = "getProductInter" AND $asked.body.json == { productCode: "COLI", countryCode: "DZ" }
        AND ($read("0", "INFOS")).data.output == { reachable: true } AND ($read("30000", "ERROR")).error.code = "CONNECT_REMOTE_AUTH_FAILED";
};
