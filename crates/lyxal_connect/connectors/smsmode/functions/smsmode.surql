-- Fonctions propres du connecteur smsmode (CONNECTORS.md §8), une opération :
--
--   * reply_changes : déclencheur par interrogation des réponses reçues. Les notifications de
--     smsmode ne sont pas signées.
--
-- Documentation du fournisseur : https://dev.smsmode.com/sms/v1/ (« Messages List »).
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- Aide : erreurs
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_smsmode_v0_error($p: object) -> object {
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
} COMMENT "smsmode : erreur d'une réponse hors 200 (débit en 429, clé refusée, indisponibilité, autre refus ; jamais son texte)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- reply_changes : réponses reçues (déclencheur replies_polled)
-- ----------------------------------------------------------------------------
-- Curseur : date du SMS reçu le plus récent déjà vu, telle que le service l'écrit, sans fuseau : elle
-- n'est jamais comparée à l'heure de la passe. La lecture part d'une heure avant elle, du plus ancien
-- au plus récent ; l'identifiant du message écarte ce qui a déjà été vu. Une réponse reçue pendant la
-- lecture s'ajoute à la fin de la liste. Premier passage : le seul message le plus récent, pour le
-- curseur, rien signalé ; aucun message : le début de la période que le service dit avoir lue.

DEFINE FUNCTION OVERWRITE fn::connect_op_smsmode_v0_stamp($date: any) -> option<string> {
    RETURN IF fn::validation_regex($date, "^[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9]{2}:[0-9]{2}:[0-9]{2}").valid AND fn::validation_iso8601(string::slice($date, 0, 19) + "Z", false).valid { string::slice($date, 0, 19) } ELSE { NONE };
} COMMENT "smsmode : date « AAAA-MM-JJTHH:MM:SS » d'une réponse (fuseau jamais interprété) ; NONE pour toute autre forme" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_smsmode_v0_reply_changes_request($p: object) -> object {
    LET $cursor = $p.input.cursor;
    LET $query = IF $cursor IS NONE {
        { "page": "1", "pageSize": "1", "sortBy[sentDate]": "DESC" }
    } ELSE {
        { "page": <string> ($p.page.page ?? 1), "pageSize": "100", "sortBy[sentDate]": "ASC", "startDate": time::format(<datetime> ($cursor + "Z") - 1h, "%Y-%m-%dT%H:%M:%S") }
    };
    RETURN { method: "GET", path: ["sms", "v1", "messages"], query: object::extend($query, { "searchBy[direction]": "MO" }), auth: "default" };
} COMMENT "smsmode GET /sms/v1/messages : construit la requête ({ input : cursor (date du SMS reçu le plus récent vu ; absent : premier passage) ; page : { page, top } })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_smsmode_v0_reply_changes_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_smsmode_v0_error($p); };
    LET $body = $p.response.body;
    LET $rows = $body.items;
    LET $replies = IF type::is_array($rows) { array::map($rows, |$m| { message: $m, at: fn::connect_op_smsmode_v0_stamp($m.sentDate) }) } ELSE { NONE };
    LET $start = $p.page.top ?? $p.input.cursor ?? fn::connect_op_smsmode_v0_stamp($body.startDate);
    IF $replies IS NONE OR ($start IS NONE AND array::is_empty($replies)) OR !type::is_int($body.totalCount) OR !array::all($replies, |$m| $m.at != NONE AND fn::validation_required_string($m.message.messageId, 1, 64).valid) {
        RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 });
    };
    IF $p.input.cursor IS NONE { RETURN fn::result_ok({ output: { items: [], cursor: array::first($replies).at ?? $start } }); };
    LET $top = array::max(array::concat([$start], $replies.at));
    LET $items = array::map($replies, |$m| {
        key: $m.message.messageId,
        type: "message.received",
        data: { message_id: $m.message.messageId, origin_message_id: $m.message.originMessageId, received_at: $m.at, from: $m.message.from, to: $m.message.recipient.to, text: $m.message.body.text, channel_id: $m.message.channel.channelId, ref_client: $m.message.refClient ?? NULL }
    });
    -- Le total du service finit la liste, une page peut être courte
    LET $page = $p.page.page ?? 1;
    IF !array::is_empty($replies) AND $page * 100 < $body.totalCount { RETURN fn::result_ok({ output: { items: $items }, next: { page: $page + 1, top: $top } }); };
    RETURN fn::result_ok({ output: { items: $items, cursor: $top } });
} COMMENT "smsmode GET /sms/v1/messages : lit la réponse (SMS reçus depuis le curseur : clé = identifiant du message, type message.received ; curseur = date la plus récente vue, rendue sur la dernière page ; page suivante = { page, top } tant que totalCount n'est pas atteint ; premier passage : curseur seul)" PERMISSIONS FULL;
