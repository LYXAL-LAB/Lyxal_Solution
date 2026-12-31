-- Fonctions propres du connecteur colissimo (CONNECTORS.md §8) : requêtes et réponses.
--
-- Documentation du fournisseur : https://www.colissimo.fr/doc-colissimo/redoc-sls/fr (« Web Service
-- d'affranchissement », version REST 3.1).
--
-- Toute réponse porte `messages` ({ id, type : INFOS, WARNING ou ERROR, messageContent }) : un seul
-- message ERROR est un refus, quel que soit le statut. Une étiquette, une déclaration douanière et un
-- bordereau reviennent en plusieurs parties : `jsonInfos` (le document JSON), puis les fichiers.
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- Environnement de la connexion : config.environment, "production" (par défaut) ou "sandbox"
-- (étiquettes marquées « DEMO », numéro factice, aucune annonce ni déplacement). Toute autre valeur :
-- segment absent, requête refusée par Rust en CONNECT_REQUEST_INVALID, rien n'est envoyé.
DEFINE FUNCTION OVERWRITE fn::connect_op_colissimo_v0_post($p: object, $method: string, $fields: object) -> object {
    LET $chosen = $p.config.environment ?? "production";
    LET $root = IF $chosen = "production" { ["sls-ws"] } ELSE IF $chosen = "sandbox" { ["sandbox", "sls-ws"] } ELSE { [NONE] };
    RETURN {
        method: "POST", path: array::concat($root, ["SlsServiceWSRest", "3.1", $method]),
        body: { json: object::from_entries(array::filter(object::entries($fields), |$e| $e[1] IS NOT NONE)) },
        auth: "default"
    };
} COMMENT "Colissimo : requête d'une méthode du service, en production ou dans l'environnement d'essai choisi à la création de la connexion ; champs absents omis" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_colissimo_v0_codes($messages: array, $type: string) -> array {
    RETURN array::filter(array::map(array::filter($messages, |$m| $m.type = $type), |$m| <string> ($m.id ?? "")), |$id| fn::validation_required_string($id, 1, 64).valid);
} COMMENT "Colissimo : numéros des messages d'un type (INFOS, WARNING, ERROR)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_colissimo_v0_read($p: object) -> object {
    LET $language = $p.language ?? "fr";
    LET $status = $p.response.status;
    LET $body = $p.response.body;
    LET $infos = IF type::is_object($body.jsonInfos) { $body.jsonInfos } ELSE { $body };
    LET $messages = IF type::is_array($infos.messages) { array::filter($infos.messages, |$m| type::is_object($m)) } ELSE { [] };
    LET $refusals = fn::connect_op_colissimo_v0_codes($messages, "ERROR");
    LET $details = IF array::is_empty($refusals) { { status: $status } } ELSE { { status: $status, provider_code: $refusals[0] } };
    IF $status = 429 { RETURN fn::error_result("CONNECT_REMOTE_RATE_LIMITED", $language, $details); };
    -- 30000 et 30013 : identification refusée, aussi rendus dans un 400
    IF $status IN [401, 403] OR $refusals[0] IN ["30000", "30013"] { RETURN fn::error_result("CONNECT_REMOTE_AUTH_FAILED", $language, $details); };
    IF $status >= 500 { RETURN fn::error_result("CONNECT_REMOTE_UNAVAILABLE", $language, $details); };
    IF $status < 200 OR $status > 299 OR array::any($messages, |$m| $m.type = "ERROR") { RETURN fn::error_result("CONNECT_REMOTE_REJECTED", $language, $details); };
    IF array::is_empty($messages) { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $language, $details); };
    RETURN fn::result_ok({ infos: $infos, warnings: fn::connect_op_colissimo_v0_codes($messages, "WARNING") });
} COMMENT "Colissimo : messages d'une réponse (un message ERROR est un refus, avec son numéro ; phrase du service jamais recopiée ; réponse sans message : invalide) ; rend le document et les numéros des avertissements" PERMISSIONS FULL;

-- Fichiers rendus à côté du document, par nom de partie ; `$p.expected` : fichier exigé.
DEFINE FUNCTION OVERWRITE fn::connect_op_colissimo_v0_documents($p: object) -> object {
    LET $read = fn::connect_op_colissimo_v0_read($p);
    IF !$read.ok { RETURN $read; };
    LET $files = object::from_entries(array::filter(object::entries($p.response.body), |$e| type::is_object($e[1]) AND type::is_string($e[1].content_base64) AND $e[1].size > 0));
    IF object::is_empty($files) OR ($p.expected IS NOT NONE AND $files[$p.expected] IS NONE) {
        RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: $p.response.status });
    };
    RETURN fn::result_ok({ infos: $read.data.infos, warnings: $read.data.warnings, documents: $files });
} COMMENT "Colissimo : réponse en plusieurs parties (document lu, puis fichiers { size, content_type, content_base64 } par nom) ; succès sans fichier, ou sans le fichier attendu : invalide" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_colissimo_v0_service_check_request($p: object) -> object {
    RETURN fn::connect_op_colissimo_v0_post($p, "getProductInter", { productCode: "COLI", countryCode: "DZ" });
} COMMENT "Colissimo POST /getProductInter : construit la requête (essai de connexion : options d'un envoi fixe, rien n'est créé)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_colissimo_v0_service_check_response($p: object) -> object {
    LET $read = fn::connect_op_colissimo_v0_read($p);
    IF !$read.ok { RETURN $read; };
    RETURN fn::result_ok({ output: { reachable: true } });
} COMMENT "Colissimo POST /getProductInter : lit la réponse de l'essai de connexion (clé acceptée)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_colissimo_v0_label_check_request($p: object) -> object {
    RETURN fn::connect_op_colissimo_v0_post($p, "checkGenerateLabel", { letter: $p.input.letter, outputFormat: $p.input.output_format, fields: $p.input.fields, customizationFields: $p.input.customization_fields });
} COMMENT "Colissimo POST /checkGenerateLabel : construit la requête" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_colissimo_v0_label_check_response($p: object) -> object {
    LET $read = fn::connect_op_colissimo_v0_read($p);
    IF !$read.ok { RETURN $read; };
    RETURN fn::result_ok({ output: { accepted: true, warnings: $read.data.warnings } });
} COMMENT "Colissimo POST /checkGenerateLabel : lit la réponse (données acceptées, avertissements ; donnée refusée : refus avec son numéro)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_colissimo_v0_label_create_request($p: object) -> object {
    RETURN fn::connect_op_colissimo_v0_post($p, "generateLabel", { outputFormat: $p.input.output_format, letter: $p.input.letter, fields: $p.input.fields, customizationFields: $p.input.customization_fields });
} COMMENT "Colissimo POST /generateLabel : construit la requête" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_colissimo_v0_label_create_response($p: object) -> object {
    LET $read = fn::connect_op_colissimo_v0_documents(object::extend($p, { expected: "label" }));
    IF !$read.ok { RETURN $read; };
    -- Numéro sous labelV2Response d'après la description, à la racine d'après les exemples
    LET $made = IF type::is_object($read.data.infos.labelV2Response) { $read.data.infos.labelV2Response } ELSE { $read.data.infos };
    LET $number = fn::validation_required_string($made.parcelNumber, 1, 64);
    IF !$number.valid { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: $p.response.status }); };
    LET $partner = fn::validation_required_string($made.parcelNumberPartner, 1, 128);
    RETURN fn::result_ok({ output: { parcel_number: $number.value, partner_parcel_number: IF $partner.valid { $partner.value } ELSE { NULL }, documents: $read.data.documents, warnings: $read.data.warnings } });
} COMMENT "Colissimo POST /generateLabel : lit la réponse (numéro du colis, étiquette exigée, déclaration douanière et facture s'il y en a, par nom)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_colissimo_v0_label_get_request($p: object) -> object {
    RETURN fn::connect_op_colissimo_v0_post($p, "getLabel", { parcelNumber: $p.input.parcel_number, outputPrintingType: $p.input.output_printing_type });
} COMMENT "Colissimo POST /getLabel : construit la requête" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_colissimo_v0_label_get_response($p: object) -> object {
    LET $read = fn::connect_op_colissimo_v0_documents($p);
    IF !$read.ok { RETURN $read; };
    RETURN fn::result_ok({ output: { documents: $read.data.documents, warnings: $read.data.warnings } });
} COMMENT "Colissimo POST /getLabel : lit la réponse (étiquette déjà créée et documents joints, par nom)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_colissimo_v0_customs_document_create_request($p: object) -> object {
    RETURN fn::connect_op_colissimo_v0_post($p, "generateCN23", { letter: $p.input.letter, fields: $p.input.fields });
} COMMENT "Colissimo POST /generateCN23 : construit la requête" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_colissimo_v0_customs_document_create_response($p: object) -> object {
    LET $read = fn::connect_op_colissimo_v0_documents($p);
    IF !$read.ok { RETURN $read; };
    RETURN fn::result_ok({ output: { documents: $read.data.documents, warnings: $read.data.warnings } });
} COMMENT "Colissimo POST /generateCN23 : lit la réponse (déclaration douanière, par nom)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_colissimo_v0_handover_sheet_create_request($p: object) -> object {
    RETURN fn::connect_op_colissimo_v0_post($p, "generateBordereauByParcelsNumbers", { generateBordereauParcelNumberList: { parcelsNumbers: $p.input.parcel_numbers } });
} COMMENT "Colissimo POST /generateBordereauByParcelsNumbers : construit la requête" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_colissimo_v0_handover_sheet_create_response($p: object) -> object {
    LET $read = fn::connect_op_colissimo_v0_documents($p);
    IF !$read.ok { RETURN $read; };
    LET $header = $read.data.infos.bordereauHeader;
    RETURN fn::result_ok({ output: { number: IF type::is_int($header.bordereauNumber) { $header.bordereauNumber } ELSE { NULL }, parcel_count: IF type::is_int($header.numberOfParcels) { $header.numberOfParcels } ELSE { NULL }, documents: $read.data.documents, warnings: $read.data.warnings } });
} COMMENT "Colissimo POST /generateBordereauByParcelsNumbers : lit la réponse (numéro du bordereau, nombre de colis, document ; ni société ni adresse)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_colissimo_v0_international_product_get_request($p: object) -> object {
    RETURN fn::connect_op_colissimo_v0_post($p, "getProductInter", { productCode: $p.input.product_code, insurance: $p.input.insurance, nonMachinable: $p.input.non_machinable, returnReceipt: $p.input.return_receipt, countryCode: $p.input.country_code, zipCode: $p.input.zip_code });
} COMMENT "Colissimo POST /getProductInter : construit la requête" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_colissimo_v0_international_product_get_response($p: object) -> object {
    LET $read = fn::connect_op_colissimo_v0_read($p);
    IF !$read.ok { RETURN $read; };
    LET $infos = $read.data.infos;
    LET $products = IF type::is_array($infos.product) { $infos.product } ELSE { [] };
    LET $choices = IF type::is_array($infos.returnTypeChoice) { $infos.returnTypeChoice } ELSE { [] };
    RETURN fn::result_ok({ output: { product_codes: array::filter($products, |$t| fn::validation_required_string($t, 1, 64).valid), partner_type: $infos.partnerType, return_choices: array::filter($choices, |$t| fn::validation_required_string($t, 1, 64).valid), warnings: $read.data.warnings } });
} COMMENT "Colissimo POST /getProductInter : lit la réponse (codes produit et choix de retour offerts vers la destination)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_colissimo_v0_mailbox_pickup_date_list_request($p: object) -> object {
    RETURN fn::connect_op_colissimo_v0_post($p, "getListMailBoxPickingDates", { sender: $p.input.sender });
} COMMENT "Colissimo POST /getListMailBoxPickingDates : construit la requête" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_colissimo_v0_mailbox_pickup_date_list_response($p: object) -> object {
    LET $read = fn::connect_op_colissimo_v0_read($p);
    IF !$read.ok { RETURN $read; };
    LET $infos = $read.data.infos;
    -- Dates rendues en millisecondes depuis 1970, à minuit heure de Paris (exemple de la documentation :
    -- deux heures ajoutées pour rester dans le bon jour), ou en texte (description)
    LET $dates = IF type::is_array($infos.mailBoxPickingDates) { array::map($infos.mailBoxPickingDates, |$d| IF type::is_int($d) AND $d > 0 AND $d < 32503680000000 { time::format(time::from_millis($d) + 2h, "%Y-%m-%d") } ELSE IF fn::validation_date_string($d).valid { $d } ELSE { NONE }) } ELSE { [] };
    RETURN fn::result_ok({ output: { dates: array::filter($dates, |$d| $d IS NOT NONE), latest_hour: $infos.mailBoxPickingDateMaxHour, valid_until: $infos.validityTime, warnings: $read.data.warnings } });
} COMMENT "Colissimo POST /getListMailBoxPickingDates : lit la réponse (dates d'enlèvement possibles, heure limite de dépôt, heure de fin de validité)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_colissimo_v0_mailbox_pickup_plan_request($p: object) -> object {
    RETURN fn::connect_op_colissimo_v0_post($p, "planPickup", { parcelNumber: $p.input.parcel_number, mailBoxPickingDate: $p.input.mail_box_picking_date, sender: $p.input.sender });
} COMMENT "Colissimo POST /planPickup : construit la requête" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_colissimo_v0_mailbox_pickup_plan_response($p: object) -> object {
    LET $read = fn::connect_op_colissimo_v0_read($p);
    IF !$read.ok { RETURN $read; };
    RETURN fn::result_ok({ output: { planned: true, warnings: $read.data.warnings } });
} COMMENT "Colissimo POST /planPickup : lit la réponse (enlèvement demandé ; demande refusée : refus avec son numéro)" PERMISSIONS FULL;
