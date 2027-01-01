-- Fonctions propres du connecteur buffer (CONNECTORS.md §8) :
--
--   * account_whoami : essai et « qui suis-je » ; la réponse du point de jeton ne porte aucun identifiant ;
--   * post_changes   : publications nouvellement créées d'une organisation (déclencheur par interrogation).
--
-- Documentation du fournisseur : https://developers.buffer.com/.
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- Aides : erreurs, dates
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_buffer_v0_error($p: object) -> object {
    LET $language = $p.language ?? "fr";
    LET $status = $p.response.status;
    LET $errors = $p.response.body.errors;
    LET $code = IF type::is_array($errors) AND array::len($errors) > 0 AND type::is_object($errors[0]) { $errors[0].extensions.code } ELSE { NONE };
    LET $details = IF fn::validation_required_string($code, 1, 64).valid { { status: $status, provider_code: $code } } ELSE { { status: $status } };
    IF $status = 429 OR $code = "RATE_LIMIT_EXCEEDED" {
        LET $wait = $p.response.headers["retry-after"];
        RETURN fn::error_result("CONNECT_REMOTE_RATE_LIMITED", $language, IF fn::validation_required_string($wait, 1, 12).valid { object::extend($details, { retry_after: $wait }) } ELSE { $details });
    };
    IF $status = 401 OR $code = "UNAUTHORIZED" { RETURN fn::error_result("CONNECT_REMOTE_AUTH_FAILED", $language, $details); };
    IF $status >= 500 { RETURN fn::error_result("CONNECT_REMOTE_UNAVAILABLE", $language, $details); };
    RETURN fn::error_result("CONNECT_REMOTE_REJECTED", $language, $details);
} COMMENT "Buffer : erreur d'une réponse hors 200 ou d'une réponse GraphQL à errors non vide (code de Buffer errors[0].extensions.code quand il est rendu : débit dépassé, identifiants refusés)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_buffer_v0_failed($p: object) -> bool {
    RETURN $p.response.status != 200 OR (type::is_array($p.response.body.errors) AND array::len($p.response.body.errors) > 0);
} COMMENT "Buffer : réponse hors 200, ou réponse GraphQL à errors non vide" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_buffer_v0_date($date: any) -> option<string> {
    RETURN IF fn::validation_iso8601($date, true).valid AND string::trim($date) = $date { time::format(<datetime> $date, "%Y-%m-%dT%H:%M:%SZ") } ELSE { NONE };
} COMMENT "Buffer : date reçue, en UTC à la seconde ; NONE si ce n'est pas une date" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- account_whoami : essai et « qui suis-je »
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_buffer_v0_account_whoami_request($p: object) -> object {
    RETURN {
        method: "POST",
        path: [],
        body: { json: { query: "query LyxalAccountWhoami { account { id name organizations { name } } }", variables: {} } },
        auth: "default"
    };
} COMMENT "Buffer POST / : construit la requête du compte (aucune entrée)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_buffer_v0_account_whoami_response($p: object) -> object {
    IF fn::connect_op_buffer_v0_failed($p) { RETURN fn::connect_op_buffer_v0_error($p); };
    LET $account = $p.response.body.data.account;
    IF !fn::validation_required_string($account.id, 1, 128).valid { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 }); };
    LET $name = fn::validation_required_string($account.name, 1, 200);
    LET $organization = fn::validation_required_string(IF type::is_array($account.organizations) { $account.organizations[0].name } ELSE { NONE }, 1, 200);
    RETURN fn::result_ok({ output: { account_id: $account.id, account_label: IF $name.valid { $name.value } ELSE IF $organization.valid { $organization.value } ELSE { $account.id } } });
} COMMENT "Buffer POST / : lit le compte (identifiant ; libellé : son nom, sinon celui de sa première organisation, sinon l'identifiant ; jamais l'adresse électronique)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- Publications créées (déclencheur posts_polled)
-- ----------------------------------------------------------------------------
-- Curseur : plus grande date de création vue. Filtre createdAt.start : bornes comprises (documenté). Cinq minutes
-- avant le curseur sont relues ; le moteur écarte les publications déjà vues par leur identifiant. Premier passage :
-- la dernière publication donne le départ, rien signalé ; aucune publication : départ au premier jour de 1970.

DEFINE FUNCTION OVERWRITE fn::connect_op_buffer_v0_post_changes_request($p: object) -> object {
    LET $since = $p.input.cursor;
    LET $channels = IF $p.input.channel_id IS NONE { {} } ELSE { { channelIds: [$p.input.channel_id] } };
    LET $filter = IF $since IS NONE { $channels } ELSE { object::extend($channels, { createdAt: { start: time::format(<datetime> $since - 5m, "%Y-%m-%dT%H:%M:%SZ") } }) };
    LET $base = { first: IF $since IS NONE { 1 } ELSE { 100 }, input: { organizationId: $p.input.organization_id, filter: $filter, sort: [{ field: "createdAt", direction: IF $since IS NONE { "desc" } ELSE { "asc" } }] } };
    RETURN {
        method: "POST",
        path: [],
        body: { json: {
            query: "query LyxalPostChanges($after: String, $first: Int, $input: PostsInput!) { posts(after: $after, first: $first, input: $input) { edges { node { id text status channelId channelService dueAt sentAt externalLink createdAt } } pageInfo { hasNextPage endCursor } } }",
            variables: IF $p.page.after IS NONE { $base } ELSE { object::extend($base, { after: $p.page.after }) }
        } },
        auth: "default"
    };
} COMMENT "Buffer POST / : construit la requête des publications créées ({ input : organization_id, channel_id (facultatif), cursor (plus grande date de création vue ; absent : premier passage) ; page : { after } })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_buffer_v0_post_changes_response($p: object) -> object {
    IF fn::connect_op_buffer_v0_failed($p) { RETURN fn::connect_op_buffer_v0_error($p); };
    LET $language = $p.language ?? "fr";
    LET $posts = $p.response.body.data.posts;
    IF !type::is_array($posts.edges) OR !type::is_bool($posts.pageInfo.hasNextPage) { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $language, { status: 200 }); };
    LET $rows = array::map($posts.edges, |$e| { post: $e.node, created: fn::connect_op_buffer_v0_date($e.node.createdAt) });
    IF !array::all($rows, |$r| $r.created IS NOT NONE AND fn::validation_required_string($r.post.id, 1, 128).valid) { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $language, { status: 200 }); };
    LET $known = $p.page.top ?? $p.input.cursor ?? "1970-01-01T00:00:00Z";
    LET $top = array::max(array::concat([$known], $rows.created));
    IF $p.input.cursor IS NONE { RETURN fn::result_ok({ output: { items: [], cursor: $top } }); };
    LET $items = array::map($rows, |$r| {
        key: $r.post.id,
        at: $r.created,
        type: "post.created",
        data: {
            post_id: $r.post.id, channel_id: $r.post.channelId ?? NULL, service: $r.post.channelService ?? NULL, status: $r.post.status ?? NULL, text: $r.post.text ?? NULL,
            due_at: fn::connect_op_buffer_v0_date($r.post.dueAt) ?? NULL, sent_at: fn::connect_op_buffer_v0_date($r.post.sentAt) ?? NULL,
            url: $r.post.externalLink ?? NULL, created_at: $r.created
        }
    });
    IF !$posts.pageInfo.hasNextPage { RETURN fn::result_ok({ output: { items: $items, cursor: $top } }); };
    LET $next = $posts.pageInfo.endCursor;
    IF !fn::validation_required_string($next, 1, 2048).valid OR $next = $p.page.after { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $language, { status: 200 }); };
    RETURN fn::result_ok({ output: { items: $items }, next: { after: $next, top: $top } });
} COMMENT "Buffer POST / : lit les publications créées (clé = identifiant ; curseur = plus grande date de création de toutes les pages, sur la dernière page ; page suivante = { after, top } ; suite annoncée sans curseur nouveau : refusée ; premier passage : curseur seul)" PERMISSIONS FULL;
