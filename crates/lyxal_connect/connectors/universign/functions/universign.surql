-- Fonctions propres du connecteur universign (CONNECTORS.md §8) :
--
--   * file_upload : envoi d'un fichier ;
--   * transaction_create_from_template : transaction créée depuis un modèle ;
--   * transaction_changes : transactions terminées (déclencheur transactions_closed) ;
--
-- Documentation du fournisseur : https://apps.universign.com/docs/api
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- Aides : erreurs, dates
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_universign_v0_error($p: object) -> object {
    LET $language = $p.language ?? "fr";
    LET $status = $p.response.status;
    LET $code = $p.response.body.error;
    LET $details = IF fn::validation_required_string($code, 1, 128).valid { { status: $status, provider_code: $code } } ELSE { { status: $status } };
    IF $status = 429 {
        LET $wait = $p.response.headers["retry-after"];
        RETURN fn::error_result("CONNECT_REMOTE_RATE_LIMITED", $language, IF fn::validation_required_string($wait, 1, 12).valid { object::extend($details, { retry_after: $wait }) } ELSE { $details });
    };
    IF $status = 401 { RETURN fn::error_result("CONNECT_REMOTE_AUTH_FAILED", $language, $details); };
    IF $status >= 500 { RETURN fn::error_result("CONNECT_REMOTE_UNAVAILABLE", $language, $details); };
    RETURN fn::error_result("CONNECT_REMOTE_REJECTED", $language, $details);
} COMMENT "Universign : erreur d'une réponse hors 200 (code au pointeur /error, débit en 429 avec l'attente quand elle est rendue, jeton refusé, indisponibilité, autre refus ; jamais son texte)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_universign_v0_date($date: any) -> option<string> {
    RETURN IF fn::validation_iso8601($date, true).valid AND string::trim($date) = $date { time::format(<datetime> $date, "%Y-%m-%dT%H:%M:%S%.3fZ") } ELSE { NONE };
} COMMENT "Universign : date reçue, en UTC à la milliseconde ; NONE si ce n'est pas une date" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- file_upload
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_universign_v0_file_upload_request($p: object) -> object {
    LET $i = $p.input;
    RETURN { method: "POST", path: ["v1", "files"], body: { encoder: "multipart_form_data", value: { fields: {}, file: { field: "file", filename: $i.filename, content_type: $i.content_type, content_base64: $i.content_base64 } } }, auth: "default" };
} COMMENT "Universign POST /v1/files : construit la requête (un fichier, partie file)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_universign_v0_file_upload_response($p: object) -> object {
    IF !($p.response.status IN [200, 201]) { RETURN fn::connect_op_universign_v0_error($p); };
    LET $id = $p.response.body.id;
    IF !fn::validation_required_string($id, 1, 128).valid { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: $p.response.status }); };
    RETURN fn::result_ok({ output: { id: $id } });
} COMMENT "Universign POST /v1/files : lit la réponse (identifiant du fichier, à donner à document_add) ou l'erreur" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- transaction_create_from_template
-- ----------------------------------------------------------------------------
-- Participants, documents et champs du modèle s'écrivent « participants[<id>].email » : un champ de formulaire chacun.

DEFINE FUNCTION OVERWRITE fn::connect_op_universign_v0_transaction_create_from_template_request($p: object) -> object {
    LET $i = $p.input;
    LET $text = |$v: any| IF type::is_bool($v) { IF $v { "true" } ELSE { "false" } } ELSE { <string> $v };
    LET $simple = array::map(["template_id", "name", "expires_at", "folder_id", "autostart"], |$n| [$n, $i[$n]]);
    LET $rows = array::flatten(array::map([
        ["participants", ["email", "full_name", "phone_number", "remove"]],
        ["documents", ["file", "name", "remove"]],
        ["fields", ["page", "x", "y", "height", "width", "value"]]
    ], |$group| array::flatten(array::map($i[$group[0]] ?? [], |$row| array::map($group[1], |$n| [$group[0] + "[" + $row.id + "]." + $n, $row[$n]])))));
    LET $metadata = array::map($i.metadata ?? [], |$m| ["metadata[" + $m.key + "]", $m.value]);
    LET $all = array::filter(array::concat($simple, $rows, $metadata), |$e| $e[1] IS NOT NONE AND $e[1] IS NOT NULL);
    RETURN { method: "POST", path: ["v1", "transactions", "template"], body: { form: object::from_entries(array::map($all, |$e| [$e[0], $text($e[1])])) }, auth: "default" };
} COMMENT "Universign POST /v1/transactions/template : construit la requête (modèle, nom, échéance, dossier, envoi immédiat ; participants, documents, champs et métadonnées du modèle en « groupe[identifiant].champ » ; champs absents omis)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_universign_v0_transaction_create_from_template_response($p: object) -> object {
    IF !($p.response.status IN [200, 201]) { RETURN fn::connect_op_universign_v0_error($p); };
    LET $body = $p.response.body;
    IF !type::is_object($body) OR !fn::validation_required_string($body.id, 1, 128).valid { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: $p.response.status }); };
    RETURN fn::result_ok({ output: $body });
} COMMENT "Universign POST /v1/transactions/template : lit la réponse (transaction créée ; adresses d'action des participants déjà retirées) ou l'erreur" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- transaction_changes (déclencheur transactions_closed)
-- ----------------------------------------------------------------------------
-- Curseur : date de fin la plus récente déjà vue, à la milliseconde. Une transaction n'est archivée que quelques secondes
-- ou minutes après sa fin : relecture une heure avant le curseur, la clé (identifiant : une fin par transaction) écarte
-- ce qui a déjà été vu. Ordre de la liste non documenté : toutes les pages sont lues. Premier passage : transactions
-- finies depuis la veille, pour le curseur, rien signalé. Page : { after, top }.

DEFINE FUNCTION OVERWRITE fn::connect_op_universign_v0_transaction_changes_request($p: object) -> object {
    LET $from = IF $p.input.cursor IS NONE { time::floor(time::now(), 1h) - 1d } ELSE { <datetime> $p.input.cursor - 1h };
    LET $query = { size: "100", closed_at_gt: time::format($from, "%Y-%m-%dT%H:%M:%S%.3fZ") };
    RETURN { method: "GET", path: ["v1", "archives"], query: IF $p.page.after IS NONE { $query } ELSE { object::extend($query, { starting_after: $p.page.after }) }, auth: "default" };
} COMMENT "Universign GET /v1/archives : construit la requête du déclencheur ({ input : cursor (date de fin la plus récente vue ; absent : premier passage) ; page : { after, top } })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_universign_v0_transaction_changes_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_universign_v0_error($p); };
    LET $list = $p.response.body.content;
    LET $invalid = fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 });
    IF !type::is_array($list) { RETURN $invalid; };
    LET $rows = array::map($list, |$r: any| { row: $r, at: fn::connect_op_universign_v0_date($r.closed_at) });
    IF !array::all($rows, |$r| $r.at IS NOT NONE AND fn::validation_required_string($r.row.id, 1, 128).valid AND fn::validation_required_string($r.row.state, 1, 64).valid) { RETURN $invalid; };
    LET $more = $p.response.body.has_more = true;
    LET $last = array::last($rows).row.id;
    -- Suite annoncée sans élément, ou qui n'avance pas : jamais relue sans fin
    IF $more AND ($last IS NONE OR $last = $p.page.after) { RETURN $invalid; };
    LET $known = $p.page.top ?? $p.input.cursor;
    LET $top = array::max(array::concat(IF $known IS NONE { [] } ELSE { [$known] }, $rows.at));
    LET $items = IF $p.input.cursor IS NONE { [] } ELSE { array::map($rows, |$r| {
        key: $r.row.id, at: $r.at, type: "transaction." + $r.row.state,
        data: { transaction_id: $r.row.id, state: $r.row.state, name: $r.row.name ?? NULL, folder_id: $r.row.folder_id ?? NULL, closed_at: $r.at }
    }) };
    IF $more { RETURN fn::result_ok({ output: { items: $items }, next: { after: $last, top: $top } }); };
    RETURN fn::result_ok({ output: { items: $items, cursor: $top ?? time::format(time::floor(time::now(), 1h) - 1d, "%Y-%m-%dT%H:%M:%S%.3fZ") } });
} COMMENT "Universign GET /v1/archives : lit la réponse du déclencheur (transactions signées, annulées ou expirées ; clé = transaction ; identifiant, état, nom, dossier et date de fin, aucun participant ; curseur = date de fin la plus récente, à la dernière page)" PERMISSIONS FULL;
