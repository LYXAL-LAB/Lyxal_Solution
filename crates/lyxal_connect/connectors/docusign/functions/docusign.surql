-- Fonctions propres du connecteur docusign (CONNECTORS.md §8) :
--
--   * user_whoami : « qui suis-je » ;
--   * envelope_changes : enveloppes dont l'état a changé (déclencheur envelopes_polled) ;
--
-- Documentation du fournisseur : https://developers.docusign.com/docs/esign-rest-api/
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- Aides : erreurs, dates
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_docusign_v0_error($p: object) -> object {
    LET $language = $p.language ?? "fr";
    LET $status = $p.response.status;
    LET $code = $p.response.body.errorCode;
    LET $details = IF fn::validation_required_string($code, 1, 128).valid { { status: $status, provider_code: $code } } ELSE { { status: $status } };
    IF $status = 429 {
        LET $wait = $p.response.headers["retry-after"];
        RETURN fn::error_result("CONNECT_REMOTE_RATE_LIMITED", $language, IF fn::validation_required_string($wait, 1, 12).valid { object::extend($details, { retry_after: $wait }) } ELSE { $details });
    };
    IF $status = 401 { RETURN fn::error_result("CONNECT_REMOTE_AUTH_FAILED", $language, $details); };
    IF $status >= 500 { RETURN fn::error_result("CONNECT_REMOTE_UNAVAILABLE", $language, $details); };
    RETURN fn::error_result("CONNECT_REMOTE_REJECTED", $language, $details);
} COMMENT "Docusign : erreur d'une réponse hors 200 (code au pointeur /errorCode, débit en 429 avec l'attente quand elle est rendue, jeton refusé, indisponibilité, autre refus ; jamais son texte)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_docusign_v0_date($date: any) -> option<string> {
    RETURN IF fn::validation_iso8601($date, true).valid AND string::trim($date) = $date { time::format(<datetime> $date, "%Y-%m-%dT%H:%M:%S%.3fZ") } ELSE { NONE };
} COMMENT "Docusign : date reçue, en UTC à la milliseconde ; NONE si ce n'est pas une date" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- user_whoami : « qui suis-je »
-- ----------------------------------------------------------------------------
-- Compte extérieur : la personne connectée (le compte Docusign et son serveur sont les étiquettes d'adresse de la connexion).

DEFINE FUNCTION OVERWRITE fn::connect_op_docusign_v0_user_whoami_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_docusign_v0_error($p); };
    LET $who = $p.response.body;
    IF !type::is_object($who) OR !fn::validation_required_string($who.sub, 1, 128).valid { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 }); };
    LET $name = fn::validation_required_string($who.name, 1, 200);
    RETURN fn::result_ok({ output: { account_id: $who.sub, account_label: IF $name.valid { $name.value } ELSE { $who.sub } } });
} COMMENT "Docusign GET /oauth/userinfo : lit la réponse (identifiant et nom de la personne connectée ; ni son adresse électronique ni ses comptes)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- envelope_changes (déclencheur envelopes_polled)
-- ----------------------------------------------------------------------------
-- Curseur : changement d'état le plus récent déjà vu, à la milliseconde. Relecture une minute avant lui ; la clé (enveloppe et
-- date du changement telle que Docusign l'écrit) écarte ce qui a déjà été vu. Une enveloppe qui change d'état pendant la
-- lecture quitte son rang : une page recouvre la précédente de dix enveloppes. Premier passage : la dernière
-- enveloppe changée, pour le curseur, rien signalé. Page : { start, top }.

DEFINE FUNCTION OVERWRITE fn::connect_op_docusign_v0_envelope_changes_request($p: object) -> object {
    LET $cursor = $p.input.cursor;
    LET $query = IF $cursor IS NONE { { from_date: "2003-01-01T00:00:00.000Z", order: "desc", count: "1" } } ELSE { { from_date: time::format(<datetime> $cursor - 1m, "%Y-%m-%dT%H:%M:%S%.3fZ"), order: "asc", count: "100" } };
    LET $start = $p.page.start ?? 0;
    RETURN { method: "GET", path: ["envelopes"], query: object::extend($query, object::extend({ from_to_status: "Changed", order_by: "status_changed" }, IF $start > 0 { { start_position: <string> $start } } ELSE { {} })), auth: "default" };
} COMMENT "Docusign GET /envelopes : construit la requête du déclencheur ({ input : cursor (changement le plus récent vu ; absent : premier passage) ; page : { start, top } })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_docusign_v0_envelope_changes_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_docusign_v0_error($p); };
    LET $invalid = fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 });
    LET $body = $p.response.body;
    IF !type::is_object($body) { RETURN $invalid; };
    -- Liste omise quand rien ne correspond : reconnue à son compte
    LET $list = $body.envelopes ?? IF $body.resultSetSize = "0" { [] } ELSE { NONE };
    IF !type::is_array($list) { RETURN $invalid; };
    LET $rows = array::map($list, |$r: any| { row: $r, at: fn::connect_op_docusign_v0_date($r.statusChangedDateTime) });
    IF !array::all($rows, |$r| $r.at IS NOT NONE AND fn::validation_required_string($r.row.envelopeId, 1, 64).valid AND fn::validation_required_string($r.row.status, 1, 64).valid) { RETURN $invalid; };
    LET $known = $p.page.top ?? $p.input.cursor;
    LET $top = array::max(array::concat(IF $known IS NONE { [] } ELSE { [$known] }, $rows.at));
    IF $p.input.cursor IS NONE { RETURN fn::result_ok({ output: { items: [], cursor: $top ?? "2003-01-01T00:00:00.000Z" } }); };
    LET $items = array::map($rows, |$r| {
        key: $r.row.envelopeId + "|" + $r.row.statusChangedDateTime, at: $r.at, type: "envelope." + $r.row.status,
        data: { envelope_id: $r.row.envelopeId, status: $r.row.status, subject: $r.row.emailSubject ?? NULL, changed_at: $r.at }
    });
    -- Dernière page : vide, ou qui ne dépasse pas le recouvrement de la précédente
    IF array::len($rows) <= 10 { RETURN fn::result_ok({ output: { items: $items, cursor: $top } }); };
    RETURN fn::result_ok({ output: { items: $items }, next: { start: ($p.page.start ?? 0) + array::len($rows) - 10, top: $top } });
} COMMENT "Docusign GET /envelopes : lit la réponse du déclencheur (enveloppes dont l'état a changé ; clé = enveloppe et date du changement ; identifiant, état, objet et date, aucun destinataire ; curseur = changement le plus récent, à la dernière page)" PERMISSIONS FULL;
