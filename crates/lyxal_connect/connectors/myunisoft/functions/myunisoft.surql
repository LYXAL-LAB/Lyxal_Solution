-- Fonctions propres du connecteur myunisoft (CONNECTORS.md §8), deux opérations :
--
--   * key_whoami : essai et « qui suis-je ». Le premier appel active aussi une clé neuve : MyUnisoft
--     l'exige avant tout autre. Compte extérieur : schéma (cabinet) et, pour une clé de dossier,
--     dossier.
--   * entry_changes : déclencheur par interrogation des écritures enregistrées dans MyUnisoft.
--
-- Documentation du fournisseur : https://github.com/MyUnisoft/api-partenaires (guides) et
-- https://docs.api.myunisoft.fr/ (collection).
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- Aide : erreurs
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_myunisoft_v0_error($p: object) -> object {
    LET $language = $p.language ?? "fr";
    LET $status = $p.response.status;
    LET $code = $p.response.body.error.code;
    LET $details = IF fn::validation_required_string($code, 1, 64).valid { { status: $status, provider_code: $code } } ELSE { { status: $status } };
    IF $status = 429 {
        LET $wait = $p.response.headers["retry-after"];
        RETURN fn::error_result("CONNECT_REMOTE_RATE_LIMITED", $language, IF fn::validation_required_string($wait, 1, 12).valid { object::extend($details, { retry_after: $wait }) } ELSE { $details });
    };
    IF $status = 401 { RETURN fn::error_result("CONNECT_REMOTE_AUTH_FAILED", $language, $details); };
    IF $status >= 500 { RETURN fn::error_result("CONNECT_REMOTE_UNAVAILABLE", $language, $details); };
    RETURN fn::error_result("CONNECT_REMOTE_REJECTED", $language, $details);
} COMMENT "MyUnisoft : erreur d'une réponse hors 200 (statut HTTP et code de error.code ; débit en 429 avec l'attente de Retry-After, clé refusée, indisponibilité, autre refus ; le message n'est pas lu)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- key_whoami : essai et « qui suis-je »
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_myunisoft_v0_key_whoami_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_myunisoft_v0_error($p); };
    LET $target = $p.response.body.target;
    IF !type::is_int($target.schemaId) { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 }); };
    LET $schema = <string> $target.schemaId;
    IF $target.type = "firm" OR !type::is_int($target.societyId) {
        RETURN fn::result_ok({ output: { account_id: $schema, account_label: "Cabinet " + $schema } });
    };
    LET $folder = <string> $target.societyId;
    RETURN fn::result_ok({ output: { account_id: $schema + ":" + $folder, account_label: "Cabinet " + $schema + ", dossier " + $folder } });
} COMMENT "MyUnisoft GET /api/v1/key/info : lit la réponse (identifiant : schéma du cabinet, suivi du dossier pour une clé de dossier ; aucun nom n'est rendu par MyUnisoft)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- entry_changes : écritures enregistrées dans MyUnisoft (déclencheur entries_polled)
-- ----------------------------------------------------------------------------
-- Premier passage : aucune écriture n'est lue ; les exercices du dossier vérifient l'accès et le
-- curseur prend l'heure du passage. Ensuite : écritures dont l'enregistrement date de la veille du
-- curseur ou après (dateFilter myunisoft, au jour près), gardées depuis le curseur par
-- additionalProducerProperties.createdAt (secondes). La clé écarte ce qui a déjà été vu.
-- Une écriture modifiée après son enregistrement n'est pas signalée. Résumé sans libellé ni montant.

DEFINE FUNCTION OVERWRITE fn::connect_op_myunisoft_v0_entry_changes_request($p: object) -> object {
    LET $headers = IF $p.input.society_id IS NONE { {} } ELSE { { "society-id": <string> $p.input.society_id } };
    IF $p.input.cursor IS NONE {
        RETURN { method: "GET", path: ["api", "v1", "mad", "exercices"], query: { version: "1.0.0" }, headers: $headers, auth: "default" };
    };
    RETURN {
        method: "GET",
        path: ["api", "v1", "mad", "entries"],
        query: { version: "1.0.0", dateFilter: "myunisoft", startDate: time::format(<datetime> $p.input.cursor - 1d, "%Y-%m-%d") },
        headers: $headers,
        auth: "default"
    };
} COMMENT "MyUnisoft GET /api/v1/mad/entries : construit la requête ({ input : society_id (dossier, avec un accès cabinet), cursor (plus grande date d'enregistrement déjà vue ; absent : premier passage, exercices seulement) })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_myunisoft_v0_entry_changes_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_myunisoft_v0_error($p); };
    LET $rows = $p.response.body;
    IF !type::is_array($rows) { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 }); };
    IF $p.input.cursor IS NONE {
        RETURN fn::result_ok({ output: { items: [], cursor: time::format(time::now(), "%Y-%m-%dT%H:%M:%SZ") } });
    };
    IF !array::all($rows, |$e| type::is_string($e.producerId) AND type::is_int($e.additionalProducerProperties.createdAt)) {
        RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 });
    };
    LET $since = time::unix(<datetime> $p.input.cursor);
    LET $recent = array::filter($rows, |$e| $e.additionalProducerProperties.createdAt >= $since);
    LET $items = array::map($recent, |$e| {
        key: $e.producerId,
        at: time::format(time::from_unix($e.additionalProducerProperties.createdAt), "%Y-%m-%dT%H:%M:%SZ"),
        type: "entry",
        data: object::from_entries(array::filter([
            ["id", $e.producerId],
            ["created_at", time::format(time::from_unix($e.additionalProducerProperties.createdAt), "%Y-%m-%dT%H:%M:%SZ")],
            ["date", IF fn::validation_required_string($e.date, 1, 40).valid { $e.date } ELSE { NONE }],
            ["journal", IF fn::validation_required_string($e.journal.customerReferenceCode, 1, 64).valid { $e.journal.customerReferenceCode } ELSE { NONE }],
            ["source", IF fn::validation_required_string($e.additionalProducerProperties.source.name, 1, 64).valid { $e.additionalProducerProperties.source.name } ELSE { NONE }]
        ], |$x| $x[1] IS NOT NONE))
    });
    LET $top = array::max(array::concat([$since], array::map($recent, |$e| $e.additionalProducerProperties.createdAt)));
    RETURN fn::result_ok({ output: { items: $items, cursor: time::format(time::from_unix($top), "%Y-%m-%dT%H:%M:%SZ") } });
} COMMENT "MyUnisoft GET /api/v1/mad/entries : lit la réponse (clé = identifiant de l'écriture, type entry, résumé sans libellé ni montant ; curseur = plus grande date d'enregistrement ; premier passage : heure du passage, rien n'est signalé)" PERMISSIONS FULL;
