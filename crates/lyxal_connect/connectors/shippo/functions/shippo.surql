-- Fonctions propres du connecteur shippo (CONNECTORS.md §8) : réponses des écritures dont l'échec est
-- rendu dans un succès, et transaction_changes, déclencheur par interrogation.
--
-- Documentation du fournisseur : https://docs.goshippo.com/shippoapi/public-api/ (« Transactions »,
-- « Refunds », « Pickups », « Manifests »).
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

DEFINE FUNCTION OVERWRITE fn::connect_op_shippo_v0_error($p: object) -> object {
    LET $language = $p.language ?? "fr";
    LET $status = $p.response.status;
    LET $details = { status: $status };
    IF $status = 429 { RETURN fn::error_result("CONNECT_REMOTE_RATE_LIMITED", $language, $details); };
    IF $status = 401 { RETURN fn::error_result("CONNECT_REMOTE_AUTH_FAILED", $language, $details); };
    IF $status >= 500 { RETURN fn::error_result("CONNECT_REMOTE_UNAVAILABLE", $language, $details); };
    RETURN fn::error_result("CONNECT_REMOTE_REJECTED", $language, $details);
} COMMENT "Shippo : erreur d'une réponse refusée, lue dans le statut (débit en 429, jeton refusé en 401, indisponibilité, autre refus) ; phrase du service jamais recopiée" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- Écritures traitées par le transporteur : statut ERROR rendu dans un 201
-- ----------------------------------------------------------------------------
-- QUEUED, WAITING et PENDING ne sont pas des échecs : l'opération de lecture dit la suite.

DEFINE FUNCTION OVERWRITE fn::connect_op_shippo_v0_settled($p: object) -> object {
    LET $status = $p.response.status;
    IF $status < 200 OR $status > 299 { RETURN fn::connect_op_shippo_v0_error($p); };
    LET $body = $p.response.body;
    IF !type::is_string($body.object_id) OR !type::is_string($body.status) { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: $status }); };
    IF $body.status = "ERROR" { RETURN fn::error_result("CONNECT_REMOTE_REJECTED", $p.language ?? "fr", { status: $status, provider_code: "ERROR" }); };
    RETURN fn::result_ok({ output: $body });
} COMMENT "Shippo : réponse d'une écriture confiée au transporteur (étiquette, remboursement, enlèvement, bordereau) ; un statut ERROR rendu dans un succès est un refus" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_shippo_v0_transaction_create_response($p: object) -> object {
    RETURN fn::connect_op_shippo_v0_settled($p);
} COMMENT "Shippo POST /transactions : lit la réponse (étiquette achetée ou en cours ; achat refusé par le transporteur : refus)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_shippo_v0_refund_create_response($p: object) -> object {
    RETURN fn::connect_op_shippo_v0_settled($p);
} COMMENT "Shippo POST /refunds : lit la réponse (demande acceptée ou en cours ; demande refusée : refus)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_shippo_v0_pickup_create_response($p: object) -> object {
    RETURN fn::connect_op_shippo_v0_settled($p);
} COMMENT "Shippo POST /pickups : lit la réponse (enlèvement confirmé ou en attente ; demande refusée : refus)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_shippo_v0_manifest_create_response($p: object) -> object {
    RETURN fn::connect_op_shippo_v0_settled($p);
} COMMENT "Shippo POST /manifests : lit la réponse (bordereau prêt ou en cours ; bordereau refusé : refus)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- transaction_changes (déclencheur labels_polled)
-- ----------------------------------------------------------------------------
-- Curseur : date de création (object_created) la plus récente déjà vue. Relecture une heure avant lui :
-- une étiquette achetée « en cours » change d'état peu après ; la clé (étiquette et état) écarte celles
-- déjà signalées. Premier passage : les étiquettes de la veille, pour le curseur, rien signalé.
-- Page : { number, top } ; une page au-delà de la dernière est refusée par le service, « next » nul
-- finit donc la liste.

DEFINE FUNCTION OVERWRITE fn::connect_op_shippo_v0_transaction_changes_request($p: object) -> object {
    LET $from = IF $p.input.cursor IS NONE { time::floor(time::now(), 1h) - 1d } ELSE { <datetime> $p.input.cursor - 1h };
    RETURN {
        method: "GET", path: ["transactions"],
        query: { object_created_gte: time::format($from, "%Y-%m-%dT%H:%M:%SZ"), results: "100", page: <string> ($p.page.number ?? 1) },
        headers: { "shippo-api-version": "2018-02-08" }, auth: "default"
    };
} COMMENT "Shippo GET /transactions : construit la requête ({ input : cursor (object_created le plus récent vu ; absent : premier passage) ; page : { number, top } })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_shippo_v0_transaction_changes_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_shippo_v0_error($p); };
    LET $rows = $p.response.body.results;
    IF !type::is_array($rows) OR !array::all($rows, |$r| type::is_string($r.object_id) AND type::is_string($r.status) AND type::is_string($r.object_created) AND fn::validation_iso8601($r.object_created, true).value = $r.object_created AND string::ends_with($r.object_created, "Z")) {
        RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 });
    };
    LET $known = $p.page.top ?? $p.input.cursor;
    LET $dates = array::concat(IF $known IS NONE { [] } ELSE { [<datetime> $known] }, array::map($rows, |$r| <datetime> $r.object_created));
    LET $top = IF array::is_empty($dates) { NONE } ELSE { time::format(array::max($dates), "%Y-%m-%dT%H:%M:%S%.3fZ") };
    LET $items = IF $p.input.cursor IS NONE { [] } ELSE { array::map($rows, |$r| {
        key: $r.object_id + "|" + $r.status,
        type: "label." + string::lowercase($r.status),
        data: { transaction_id: $r.object_id, status: $r.status, tracking_number: $r.tracking_number, tracking_status: $r.tracking_status, parcel_id: IF type::is_string($r.parcel) { $r.parcel } ELSE { NONE }, test: $r.test, created_at: $r.object_created }
    }) };
    LET $following = $p.response.body.next;
    IF type::is_string($following) AND $following != "" AND !array::is_empty($rows) {
        RETURN fn::result_ok({ output: { items: $items }, next: { number: ($p.page.number ?? 1) + 1, top: $top } });
    };
    RETURN fn::result_ok({ output: { items: $items, cursor: $top ?? time::format(time::now() - 1d, "%Y-%m-%dT%H:%M:%SZ") } });
} COMMENT "Shippo GET /transactions : lit la réponse (clé = étiquette et état ; identifiants, état, suivi et dates, ni adresse, ni lien de l'étiquette ; page suivante { number, top } ; curseur = object_created le plus récent, à la dernière page)" PERMISSIONS FULL;
