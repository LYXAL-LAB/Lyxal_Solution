-- Fonctions propres du connecteur pdfmonkey (CONNECTORS.md §8) :
--
--   * account_whoami : essai et « qui suis-je » ;
--   * document_changes : documents produits ou en échec (déclencheur documents_generated) ;
--
-- Documentation du fournisseur : https://pdfmonkey.io/docs/api
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- Aides : erreurs, dates
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_pdfmonkey_v0_error($p: object) -> object {
    LET $language = $p.language ?? "fr";
    LET $status = $p.response.status;
    LET $details = { status: $status };
    IF $status = 429 {
        LET $wait = $p.response.headers["retry-after"];
        RETURN fn::error_result("CONNECT_REMOTE_RATE_LIMITED", $language, IF fn::validation_required_string($wait, 1, 12).valid { object::extend($details, { retry_after: $wait }) } ELSE { $details });
    };
    IF $status = 401 { RETURN fn::error_result("CONNECT_REMOTE_AUTH_FAILED", $language, $details); };
    IF $status >= 500 { RETURN fn::error_result("CONNECT_REMOTE_UNAVAILABLE", $language, $details); };
    RETURN fn::error_result("CONNECT_REMOTE_REJECTED", $language, $details);
} COMMENT "PDFMonkey : erreur d'une réponse hors 200 (débit en 429 avec l'attente quand elle est rendue, jeton refusé, indisponibilité, autre refus ; jamais son texte)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_pdfmonkey_v0_date($date: any) -> option<string> {
    RETURN IF fn::validation_iso8601($date, true).valid AND string::trim($date) = $date { time::format(<datetime> $date, "%Y-%m-%dT%H:%M:%S%.3fZ") } ELSE { NONE };
} COMMENT "PDFMonkey : date reçue, en UTC à la milliseconde ; NONE si ce n'est pas une date" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- account_whoami : essai et « qui suis-je »
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_pdfmonkey_v0_account_whoami_request($p: object) -> object {
    RETURN { method: "GET", path: ["current_user"], auth: "default" };
} COMMENT "PDFMonkey GET /current_user : construit la requête (aucune entrée)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_pdfmonkey_v0_account_whoami_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_pdfmonkey_v0_error($p); };
    LET $who = $p.response.body.current_user;
    IF !type::is_object($who) OR !fn::validation_required_string($who.id, 1, 128).valid { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 }); };
    LET $name = fn::validation_required_string($who.desired_name, 1, 200);
    RETURN fn::result_ok({ output: { account_id: $who.id, account_label: IF $name.valid { $name.value } ELSE { $who.id } } });
} COMMENT "PDFMonkey GET /current_user : lit la réponse (identifiant du compte ; libellé : son nom, sinon l'identifiant ; jamais l'adresse électronique ni le jeton)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- document_changes (déclencheur documents_generated)
-- ----------------------------------------------------------------------------
-- Curseur : date de modification la plus récente déjà vue, à la milliseconde. Relecture dix minutes avant lui ; la clé
-- (document, état et date) écarte ce qui a déjà été vu. L'ordre de la liste n'est pas documenté : toutes les pages sont
-- lues. Premier passage : documents modifiés depuis la veille, pour le curseur, rien signalé. Page : { number, top }.

DEFINE FUNCTION OVERWRITE fn::connect_op_pdfmonkey_v0_document_changes_request($p: object) -> object {
    LET $from = IF $p.input.cursor IS NONE { time::floor(time::now(), 1h) - 1d } ELSE { <datetime> $p.input.cursor - 10m };
    RETURN { method: "GET", path: ["document_cards"], query: { "q[updated_since]": time::format($from, "%Y-%m-%dT%H:%M:%SZ"), "page[number]": <string> ($p.page.number ?? 1) }, auth: "default" };
} COMMENT "PDFMonkey GET /document_cards : construit la requête du déclencheur ({ input : cursor (date de modification la plus récente vue ; absent : premier passage) ; page : { number, top } })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_pdfmonkey_v0_document_changes_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_pdfmonkey_v0_error($p); };
    LET $language = $p.language ?? "fr";
    LET $list = $p.response.body.document_cards;
    LET $invalid = fn::error_result("CONNECT_RESPONSE_INVALID", $language, { status: 200 });
    IF !type::is_array($list) { RETURN $invalid; };
    LET $rows = array::map($list, |$r: any| { row: $r, at: fn::connect_op_pdfmonkey_v0_date($r.updated_at) });
    IF !array::all($rows, |$r| $r.at IS NOT NONE AND type::is_string($r.row.id) AND type::is_string($r.row.status)) { RETURN $invalid; };
    LET $number = $p.page.number ?? 1;
    LET $following = $p.response.body.meta.next_page;
    IF $following IS NOT NONE AND $following IS NOT NULL AND (!type::is_int($following) OR $following <= $number) { RETURN $invalid; };
    LET $known = $p.page.top ?? $p.input.cursor;
    LET $top = array::max(array::concat(IF $known IS NONE { [] } ELSE { [$known] }, $rows.at));
    LET $items = IF $p.input.cursor IS NONE { [] } ELSE { array::map(array::filter($rows, |$r| $r.row.status IN ["success", "failure"]), |$r| {
        key: $r.row.id + "|" + $r.row.status + "|" + $r.at, at: $r.at, type: "document." + $r.row.status,
        data: { document_id: $r.row.id, status: $r.row.status, workspace_id: $r.row.app_id ?? NULL, template_id: $r.row.document_template_id ?? NULL, filename: $r.row.filename ?? NULL, output_type: $r.row.output_type ?? NULL, updated_at: $r.at }
    }) };
    IF type::is_int($following) { RETURN fn::result_ok({ output: { items: $items }, next: IF $top IS NONE { { number: $following } } ELSE { { number: $following, top: $top } } }); };
    RETURN fn::result_ok({ output: { items: $items, cursor: $top ?? time::format(time::floor(time::now(), 1h) - 1d, "%Y-%m-%dT%H:%M:%S%.3fZ") } });
} COMMENT "PDFMonkey GET /document_cards : lit la réponse du déclencheur (documents produits ou en échec ; clé = document, état et date ; identifiants, nom du fichier et date, ni adresse de téléchargement, ni données ; curseur = date de modification la plus récente, à la dernière page)" PERMISSIONS FULL;
