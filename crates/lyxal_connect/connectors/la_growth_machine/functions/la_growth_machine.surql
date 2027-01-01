-- Fonctions propres du connecteur la_growth_machine (CONNECTORS.md §8), cinq opérations :
--
--   * workspace_whoami : essai et « qui suis-je » (GET /workspaces : l'espace de travail de la clé) ;
--   * lead_unsubscribe, blacklist_company_add, blacklist_company_remove : le service traite des lots
--     et rend une ligne refusée dans une réponse 200. Un seul élément par appel, refus rendu ;
--   * conversation_changes : déclencheur par interrogation des réponses des contacts. Les webhooks de
--     La Growth Machine ne sont pas signés.
--
-- Documentation du fournisseur : https://docs.lagrowthmachine.com/
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- Aides : erreurs, résultat d'une ligne
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_la_growth_machine_v0_error($p: object) -> object {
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
} COMMENT "La Growth Machine : erreur d'une réponse hors 200 (débit en 429, clé refusée, indisponibilité, autre refus ; jamais son texte)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_la_growth_machine_v0_row($p: object, $done: array<string>) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_la_growth_machine_v0_error($p); };
    LET $language = $p.language ?? "fr";
    LET $row = $p.response.body.data[0];
    IF !fn::validation_regex($row.result, "^[A-Z_]{1,64}$").valid { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $language, { status: 200 }); };
    IF $row.result NOTINSIDE $done { RETURN fn::error_result("CONNECT_REMOTE_REJECTED", $language, { status: 200, provider_code: $row.result }); };
    RETURN fn::result_ok({ output: $row });
} COMMENT "La Growth Machine : résultat de la seule ligne envoyée ($done : résultats qui valent succès ; tout autre est un refus, même dans une réponse 200)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- workspace_whoami : essai et « qui suis-je »
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_la_growth_machine_v0_workspace_whoami_request($p: object) -> object {
    RETURN { method: "GET", path: ["workspaces"], auth: "default" };
} COMMENT "La Growth Machine GET /workspaces : construit la requête (aucune entrée)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_la_growth_machine_v0_workspace_whoami_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_la_growth_machine_v0_error($p); };
    LET $rows = $p.response.body.workspaces;
    LET $who = IF type::is_array($rows) { array::find($rows, |$w| $w.isCurrent = true) } ELSE { NONE };
    IF !fn::validation_required_string($who.workspaceId, 1, 64).valid { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 }); };
    RETURN fn::result_ok({ output: { account_id: $who.workspaceId, account_label: IF fn::validation_required_string($who.name, 1, 200).valid { $who.name } ELSE { "La Growth Machine " + $who.workspaceId } } });
} COMMENT "La Growth Machine GET /workspaces : lit la réponse (identifiant et nom de l'espace de travail de la clé, isCurrent)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- lead_unsubscribe, blacklist_company_add, blacklist_company_remove : une ligne par appel
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_la_growth_machine_v0_lead_unsubscribe_request($p: object) -> object {
    LET $in = $p.input;
    LET $row = object::from_entries(array::filter([["leadId", $in.lead_id], ["email", $in.email], ["linkedinUrl", $in.linkedin_url], ["from", $in.from]], |$e| $e[1] != NONE));
    LET $member = IF $in.member_id IS NONE { {} } ELSE { { memberId: $in.member_id } };
    RETURN { method: "POST", path: ["leads", "unsubscribe"], body: { json: object::extend({ leads: [$row] }, $member) }, auth: "default" };
} COMMENT "La Growth Machine POST /leads/unsubscribe : construit la requête (un contact : lead_id, email ou linkedin_url ; from lead (défaut du service, définitif) ou member)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_la_growth_machine_v0_lead_unsubscribe_response($p: object) -> object {
    RETURN fn::connect_op_la_growth_machine_v0_row($p, ["UNSUBSCRIBED", "ALREADY_UNSUBSCRIBED"]);
} COMMENT "La Growth Machine POST /leads/unsubscribe : lit la réponse (contact introuvable, ambigu ou mal désigné : refus)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_la_growth_machine_v0_domains_body($p: object) -> object {
    RETURN object::extend({ domains: [$p.input.domain] }, IF $p.input.member_id IS NONE { {} } ELSE { { memberId: $p.input.member_id } });
} COMMENT "La Growth Machine : corps d'une écriture de la liste des entreprises écartées (un domaine)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_la_growth_machine_v0_blacklist_company_add_request($p: object) -> object {
    RETURN { method: "POST", path: ["company-blacklist"], body: { json: fn::connect_op_la_growth_machine_v0_domains_body($p) }, auth: "default" };
} COMMENT "La Growth Machine POST /company-blacklist : construit la requête (un domaine)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_la_growth_machine_v0_blacklist_company_add_response($p: object) -> object {
    RETURN fn::connect_op_la_growth_machine_v0_row($p, ["ADDED", "ALREADY_EXCLUDED"]);
} COMMENT "La Growth Machine POST /company-blacklist : lit la réponse (domaine invalide ou refusé : refus)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_la_growth_machine_v0_blacklist_company_remove_request($p: object) -> object {
    RETURN { method: "POST", path: ["company-blacklist", "remove"], body: { json: fn::connect_op_la_growth_machine_v0_domains_body($p) }, auth: "default" };
} COMMENT "La Growth Machine POST /company-blacklist/remove : construit la requête (un domaine)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_la_growth_machine_v0_blacklist_company_remove_response($p: object) -> object {
    RETURN fn::connect_op_la_growth_machine_v0_row($p, ["REMOVED", "NOT_FOUND"]);
} COMMENT "La Growth Machine POST /company-blacklist/remove : lit la réponse (domaine absent de la liste : succès, résultat NOT_FOUND ; domaine invalide : refus)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- conversation_changes : réponses des contacts (déclencheur replies_polled)
-- ----------------------------------------------------------------------------
-- Curseur : date (millisecondes) du dernier message reçu le plus récent déjà vu. La lecture part d'une
-- heure avant lui, du plus ancien au plus récent ; la clé (conversation et date) écarte ce qui a été
-- vu. Une conversation qui reçoit un message pendant la lecture passe à la fin de la liste. Une
-- conversation à laquelle l'équipe a déjà répondu n'est plus rendue : son dernier message est envoyé.
-- Premier passage : la conversation la plus récente, pour le curseur, rien signalé.

DEFINE FUNCTION OVERWRITE fn::connect_op_la_growth_machine_v0_conversation_changes_request($p: object) -> object {
    LET $cursor = $p.input.cursor;
    LET $query = IF $cursor IS NONE {
        { limit: "1", sortDirection: "-1" }
    } ELSE {
        LET $page = { limit: "100", sortDirection: "1", lastMessageAtFrom: <string> array::max([<int> $cursor - 3600000, 0]) };
        IF $p.page.token IS NONE { $page } ELSE { object::extend($page, { searchAfter: $p.page.token }) }
    };
    RETURN { method: "GET", path: ["conversations", "search"], query: object::extend($query, { lastMessageStatus: "RECEIVED", sortField: "lastMessageAt" }), auth: "default" };
} COMMENT "La Growth Machine GET /conversations/search : construit la requête ({ input : cursor (millisecondes ; absent : premier passage) ; page : { token, top } })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_la_growth_machine_v0_conversation_changes_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_la_growth_machine_v0_error($p); };
    LET $body = $p.response.body;
    LET $rows = $body.data;
    LET $next_token = $body.nextToken;
    IF !type::is_array($rows) OR !type::is_bool($body.hasMore) OR ($body.hasMore AND (!fn::validation_required_string($next_token, 1, 4096).valid OR $next_token = $p.page.token))
        OR !array::all($rows, |$c| fn::validation_integer($c.lastMessageAt, 0, 9007199254740991).valid AND fn::validation_required_string($c.id, 1, 64).valid) {
        RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 });
    };
    IF $p.input.cursor IS NONE { RETURN fn::result_ok({ output: { items: [], cursor: <string> ($rows[0].lastMessageAt ?? 0) } }); };
    LET $top = array::max(array::concat([$p.page.top ?? <int> $p.input.cursor], $rows.lastMessageAt));
    LET $items = array::map($rows, |$c| {
        key: $c.id + ":" + <string> $c.lastMessageAt,
        type: "conversation.replied",
        data: { conversation_id: $c.id, lead_id: $c.leadId, identity_id: $c.identityId, received_at: <string> time::from_millis($c.lastMessageAt), channel: $c.lastMessageType, status: $c.status }
    });
    IF $body.hasMore { RETURN fn::result_ok({ output: { items: $items }, next: { token: $next_token, top: $top } }); };
    RETURN fn::result_ok({ output: { items: $items, cursor: <string> $top } });
} COMMENT "La Growth Machine GET /conversations/search : lit la réponse (conversations dont le dernier message est reçu : clé = identifiant et date, type conversation.replied, sans texte ; curseur = date la plus récente vue, rendue sur la dernière page ; suite par nextToken tant que hasMore ; premier passage : curseur seul)" PERMISSIONS FULL;
