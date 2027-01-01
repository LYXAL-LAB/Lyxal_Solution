-- Fonctions propres du connecteur kizeo_forms (CONNECTORS.md §8), deux opérations :
--
--   * user_whoami : essai et « qui suis-je », utilisateur auquel le jeton appartient ;
--   * form_data_changes : déclencheur par interrogation des saisies nouvelles ou modifiées d'un
--     formulaire.
--
-- Documentation du fournisseur :
-- https://kizeo.github.io/kizeo-forms-documentations/docs/en/restv3 (« Users », « Data »).
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- Aide : erreurs
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_kizeo_forms_v0_error($p: object) -> object {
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
} COMMENT "Kizeo Forms : erreur d'une réponse hors 200 (débit en 429, jeton refusé, indisponibilité, autre refus ; jamais son texte)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- user_whoami : utilisateur du jeton (is_current_user dans la liste des utilisateurs)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_kizeo_forms_v0_user_whoami_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_kizeo_forms_v0_error($p); };
    LET $users = $p.response.body.data.users;
    LET $me = IF type::is_array($users) { array::find($users, |$u| $u.is_current_user = true) } ELSE { NONE };
    LET $id = <string> ($me.id ?? "");
    IF !fn::validation_required_string($id, 1, 64).valid { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 }); };
    LET $names = array::filter([$me.first_name, $me.last_name], |$n| fn::validation_required_string($n, 1, 128).valid);
    RETURN fn::result_ok({ output: { account_id: $id, account_label: IF array::is_empty($names) { $id } ELSE { array::join($names, " ") } } });
} COMMENT "Kizeo Forms GET /v3/users : lit la réponse (utilisateur du jeton : account_id, account_label)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- form_data_changes : saisies nouvelles ou modifiées (déclencheur form_data_polled)
-- ----------------------------------------------------------------------------
-- Curseur : date de modification la plus récente déjà vue, telle que le service l'écrit (fuseau non
-- documenté : jamais convertie). Premier passage : modifications depuis la veille, pour le curseur
-- seul ; aucune : la veille. La recherche n'a pas de pages : toute la réponse est
-- lue, les plus anciennes d'abord (une coupe bloquerait le curseur sur des saisies de même date).
-- Clé : saisie et date de modification.

DEFINE FUNCTION OVERWRITE fn::connect_op_kizeo_forms_v0_form_data_changes_request($p: object) -> object {
    RETURN {
        method: "POST",
        path: ["v3", "forms", <string> $p.input.form_id, "data", "advanced"],
        query: { format: "simple" },
        body: { json: { global_filters: "", filters: [{ field: "_update_time", operator: ">=", type: "simple", val: $p.input.cursor ?? time::format(time::now() - 1d, "%Y-%m-%d %H:%M:%S") }], order: [] } },
        auth: "default"
    };
} COMMENT "Kizeo Forms POST /v3/forms/{form_id}/data/advanced : construit la requête ({ input : form_id, cursor (date de modification la plus récente vue ; absent : premier passage) })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_kizeo_forms_v0_form_data_changes_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_kizeo_forms_v0_error($p); };
    LET $body = $p.response.body;
    LET $rows = IF type::is_array($body) { $body } ELSE { $body.data };
    IF !type::is_array($rows) OR !array::all($rows, |$r| $r._id != NONE AND fn::validation_regex($r._update_time, "^[0-9]{4}-[0-9]{2}-[0-9]{2} [0-9]{2}:[0-9]{2}:[0-9]{2}$").valid AND string::trim($r._update_time) = $r._update_time AND fn::validation_iso8601(string::replace($r._update_time, " ", "T") + "Z", false).valid) {
        RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 });
    };
    LET $sorted = array::map(array::sort(array::map($rows, |$r| [$r._update_time, $r])), |$pair| $pair[1]);
    LET $since = $p.input.cursor ?? time::format(time::now() - 1d, "%Y-%m-%d %H:%M:%S");
    LET $items = array::map($sorted, |$r| {
        key: <string> $r._id + "|" + $r._update_time,
        type: IF $r._create_time = $r._update_time OR (type::is_string($r._create_time) AND $r._create_time > $since) { "form_data.created" } ELSE { "form_data.updated" },
        data: { id: $r._id, form_id: $r._form_id, record_number: $r._record_number, user_id: $r._user_id, recipient_id: $r._recipient_id, direction: $r._direction, created_at: $r._create_time, updated_at: $r._update_time, answered_at: $r._answer_time }
    });
    RETURN fn::result_ok({ output: { items: $items, cursor: array::max(array::concat([$since], $sorted._update_time)) } });
} COMMENT "Kizeo Forms POST /v3/forms/{form_id}/data/advanced : lit la réponse (saisies modifiées depuis le curseur : clé = saisie et date de modification, type form_data.created ou form_data.updated ; curseur = date la plus récente rendue ; réponses du formulaire jamais gardées)" PERMISSIONS FULL;
