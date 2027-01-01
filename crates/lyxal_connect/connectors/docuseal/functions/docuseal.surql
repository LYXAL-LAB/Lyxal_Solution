-- Fonctions propres du connecteur docuseal (CONNECTORS.md §8) :
--
--   * submitter_list, submitter_get : signataires et leurs réponses, sans image de signature ni fichier joint ;
--   * submitter_changes : signataires qui ont terminé (déclencheur submitters_completed) ;
--
-- Documentation du fournisseur : https://www.docuseal.com/docs/api
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- Aides : erreurs, dates, réponses d'un signataire
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_docuseal_v0_error($p: object) -> object {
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
} COMMENT "DocuSeal : erreur d'une réponse hors 200 (débit en 429 avec l'attente quand elle est rendue, jeton refusé, indisponibilité, autre refus ; jamais son texte)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_docuseal_v0_date($date: any) -> option<string> {
    RETURN IF fn::validation_iso8601($date, true).valid AND string::trim($date) = $date { time::format(<datetime> $date, "%Y-%m-%dT%H:%M:%S%.3fZ") } ELSE { NONE };
} COMMENT "DocuSeal : date reçue, en UTC à la milliseconde ; NONE si ce n'est pas une date" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_docuseal_v0_withheld($value: any) -> bool {
    LET $values = IF type::is_array($value) { $value } ELSE { [$value] };
    RETURN array::any($values, |$v: any| type::is_string($v) AND string::contains($v, "://") AND string::contains(string::lowercase($v), "docuseal"));
} COMMENT "DocuSeal : vrai si la valeur d'un champ est l'adresse d'un fichier gardé par DocuSeal (image d'une signature, fichier joint)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_docuseal_v0_submitter($row: object) -> object {
    RETURN object::extend(object::remove($row, ["slug", "embed_src", "documents", "values"]), {
        document_names: array::map($row.documents ?? [], |$d: any| $d.name),
        values: array::map($row.values ?? [], |$v: any| IF fn::connect_op_docuseal_v0_withheld($v.value) { { field: $v.field, value_withheld: true } } ELSE { { field: $v.field, value: $v.value } })
    });
} COMMENT "DocuSeal : signataire sans lien de signature (slug, embed_src) ni adresse de document ; réponse qui porte l'adresse d'une signature ou d'un fichier joint remplacée par value_withheld" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_docuseal_v0_page($p: object, $output: object, $kept: object) -> object {
    LET $next = $p.response.body.pagination.next;
    IF $next IS NONE OR $next IS NULL OR array::is_empty($p.response.body.data) { RETURN fn::result_ok({ output: $output }); };
    IF !type::is_int($next) OR <string> $next = $p.page.after { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 }); };
    RETURN fn::result_ok({ output: $output, next: object::extend($kept, { after: <string> $next }) });
} COMMENT "DocuSeal : page suivante lue dans pagination.next (identifiant) ; aucune à la fin ; la même page rendue de nouveau est une réponse illisible" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- Signataires
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_docuseal_v0_submitter_get_request($p: object) -> object {
    RETURN { method: "GET", path: ["submitters", <string> $p.input.submitter_id], auth: "default" };
} COMMENT "DocuSeal GET /submitters/{id} : construit la requête" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_docuseal_v0_submitter_get_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_docuseal_v0_error($p); };
    IF !type::is_object($p.response.body) { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 }); };
    RETURN fn::result_ok({ output: fn::connect_op_docuseal_v0_submitter($p.response.body) });
} COMMENT "DocuSeal GET /submitters/{id} : lit la réponse (signataire et ses réponses, sans lien de signature ni adresse de fichier)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_docuseal_v0_submitter_list_request($p: object) -> object {
    LET $given = $p.input;
    LET $query = {
        submission_id: IF $given.submission_id IS NONE { NONE } ELSE { <string> $given.submission_id },
        q: $given.q, external_id: $given.external_id,
        completed_after: $given.completed_after, completed_before: $given.completed_before,
        limit: <string> ($given.limit ?? 100),
        after: $p.page.after
    };
    RETURN { method: "GET", path: ["submitters"], query: object::from_entries(array::filter(object::entries($query), |$e| $e[1] IS NOT NONE)), auth: "default" };
} COMMENT "DocuSeal GET /submitters : construit la requête (filtres de la personne ; page : { after })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_docuseal_v0_submitter_list_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_docuseal_v0_error($p); };
    LET $rows = $p.response.body.data;
    IF !type::is_array($rows) OR !array::all($rows, |$r: any| type::is_object($r)) { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 }); };
    LET $output = { submitters: array::map($rows, |$r: any| fn::connect_op_docuseal_v0_submitter($r)) };
    RETURN fn::connect_op_docuseal_v0_page($p, $output, {});
} COMMENT "DocuSeal GET /submitters : lit la réponse (signataires sans lien de signature ni adresse de fichier ; page suivante { after })" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- submitter_changes (déclencheur submitters_completed)
-- ----------------------------------------------------------------------------
-- Curseur : date de fin la plus récente déjà vue, à la milliseconde. Relecture une minute avant lui ; la clé
-- (identifiant du signataire) écarte ce qui a déjà été vu. Premier passage : signataires qui ont terminé
-- depuis la veille, pour le curseur, rien signalé. Page : { after, top }.

DEFINE FUNCTION OVERWRITE fn::connect_op_docuseal_v0_submitter_changes_request($p: object) -> object {
    LET $from = IF $p.input.cursor IS NONE { time::floor(time::now(), 1h) - 1d } ELSE { <datetime> $p.input.cursor - 1m };
    LET $query = { completed_after: time::format($from, "%Y-%m-%dT%H:%M:%SZ"), limit: "100" };
    RETURN { method: "GET", path: ["submitters"], query: IF $p.page.after IS NONE { $query } ELSE { object::extend($query, { after: $p.page.after }) }, auth: "default" };
} COMMENT "DocuSeal GET /submitters : construit la requête du déclencheur ({ input : cursor (date de fin la plus récente vue ; absent : premier passage) ; page : { after, top } })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_docuseal_v0_submitter_changes_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_docuseal_v0_error($p); };
    LET $language = $p.language ?? "fr";
    LET $list = $p.response.body.data;
    IF !type::is_array($list) { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $language, { status: 200 }); };
    LET $rows = array::map($list, |$r: any| { row: $r, at: fn::connect_op_docuseal_v0_date($r.completed_at) });
    IF !array::all($rows, |$r| $r.at IS NOT NONE AND type::is_int($r.row.id) AND type::is_int($r.row.submission_id)) { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $language, { status: 200 }); };
    LET $known = $p.page.top ?? $p.input.cursor;
    LET $top = array::max(array::concat(IF $known IS NONE { [] } ELSE { [$known] }, $rows.at));
    LET $items = IF $p.input.cursor IS NONE { [] } ELSE { array::map($rows, |$r| {
        key: <string> $r.row.id, at: $r.at, type: "submitter.completed",
        data: { submitter_id: $r.row.id, submission_id: $r.row.submission_id, template_id: $r.row.template.id ?? NULL, external_id: $r.row.external_id ?? NULL, role: $r.row.role ?? NULL, completed_at: $r.at }
    }) };
    LET $page = fn::connect_op_docuseal_v0_page($p, { items: $items }, IF $top IS NONE { {} } ELSE { { top: $top } });
    IF !$page.ok OR $page.data.next IS NOT NONE { RETURN $page; };
    RETURN fn::result_ok({ output: { items: $items, cursor: $top ?? time::format(time::floor(time::now(), 1h) - 1d, "%Y-%m-%dT%H:%M:%S%.3fZ") } });
} COMMENT "DocuSeal GET /submitters : lit la réponse du déclencheur (clé = identifiant du signataire ; identifiants, rôle et date, ni nom, ni adresse, ni réponse, ni lien de signature ; curseur = date de fin la plus récente, à la dernière page)" PERMISSIONS FULL;
