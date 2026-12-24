-- ============================================================================
-- CONNECTEUR : jotform, fonctions propres (cas particuliers et aides)
-- MODULE     : lyxal_connect
-- ============================================================================
-- API de Jotform (https://{region}.jotform.com) : le service est déclaré (services/*.json, généré depuis
-- la description du fournisseur). Ici, ce qui ne se déclare pas :
--   * user_whoami : essai et « qui suis-je » (GET /user) ;
--     la réponse porte aussi l'adresse électronique et les réglages du compte : seuls le nom
--     d'utilisateur et le nom affiché sont rendus. ;
--   * form_submission_list, submission_list, submission_get : les fichiers et les signatures des
--     répondants (adresses de dépôt, images) sont retirés selon le type de la question ou la
--     valeur, ce qu'aucun pointeur de retrait (output.redact) ne sait exprimer.
--
-- Documentation du fournisseur : https://www.jotform.com/developers/api/ (Get User, Authentication, Troubleshooting).
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- Aide : erreurs
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_jotform_v0_error($p: object) -> object {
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
} COMMENT "Jotform : erreur d'une réponse hors 200, lue dans le statut HTTP (débit en 429 avec l'attente de Retry-After quand elle est rendue, jeton refusé, indisponibilité, autre refus ; le corps n'est pas lu)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- user_whoami : essai et « qui suis-je »
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_jotform_v0_user_whoami_request($p: object) -> object {
    RETURN { method: "GET", path: ["user"], auth: "default" };
} COMMENT "Jotform GET /user : construit la requête (aucune entrée)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_jotform_v0_user_whoami_response($p: object) -> object {
    IF $p.response.status != 200 OR $p.response.body.responseCode != 200 { RETURN fn::connect_op_jotform_v0_error($p); };
    LET $who = $p.response.body.content;
    LET $id = fn::validation_required_string($who.username, 1, 128);
    IF !$id.valid { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 }); };
    LET $name = fn::validation_required_string($who.name, 1, 200);
    RETURN fn::result_ok({ output: { account_id: $id.value, account_label: IF $name.valid { $name.value } ELSE { $id.value } } });
} COMMENT "Jotform GET /user : lit la réponse (identifiant du compte connecté, son nom d'utilisateur, 1 à 128 caractères ; libellé : name (texte de 1 à 200 caractères), sinon l'identifiant ; aucun autre renseignement)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- Réponses d'un formulaire : fichiers et signatures des répondants retirés
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_jotform_v0_submission_clean($submission: object) -> object {
    IF !type::is_object($submission.answers) { RETURN $submission; };
    LET $answers = object::from_entries(array::map(object::entries($submission.answers), |$entry| {
        LET $question = $entry[1];
        RETURN IF type::is_object($question) AND ($question.type IN ["control_fileupload", "control_signature"] OR string::contains(<string> { a: $question.answer, p: $question.prettyFormat }, "uploads/")) {
            [$entry[0], object::extend(object::from_entries(array::filter(object::entries($question), |$e| $e[0] NOT IN ["answer", "prettyFormat"])), { answer_withheld: true })]
        } ELSE {
            $entry
        };
    }));
    RETURN object::extend($submission, { answers: $answers });
} COMMENT "Jotform : réponse d'un formulaire sans les fichiers ni les signatures des répondants (question de type fichier ou signature, ou valeur qui porte une adresse de dépôt « uploads/ » : answer et prettyFormat retirés, answer_withheld posé)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_jotform_v0_submissions_request($p: object, $path: array) -> object {
    LET $query = {
        limit: <string> ($p.input.limit ?? 100),
        offset: <string> ($p.page.offset ?? $p.input.offset ?? 0),
        filter: $p.input.filter,
        orderby: $p.input.orderby
    };
    RETURN {
        method: "GET",
        path: $path,
        query: object::from_entries(array::filter(object::entries($query), |$e| $e[1] IS NOT NONE)),
        auth: "default"
    };
} COMMENT "Jotform : requête d'une liste de réponses (limit, offset de la page, filter, orderby ; paramètres absents omis)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_jotform_v0_submissions_response($p: object) -> object {
    LET $body = $p.response.body;
    IF $p.response.status != 200 OR $body.responseCode != 200 { RETURN fn::connect_op_jotform_v0_error($p); };
    LET $items = $body.content;
    IF !type::is_array($items) OR array::any($items, |$item| !type::is_object($item)) {
        RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 });
    };
    LET $output = { submissions: array::map($items, |$item| fn::connect_op_jotform_v0_submission_clean($item)) };
    LET $count = array::len($items);
    IF $count < ($p.input.limit ?? 100) { RETURN fn::result_ok({ output: $output }); };
    RETURN fn::result_ok({ output: $output, next: { offset: ($p.page.offset ?? $p.input.offset ?? 0) + $count } });
} COMMENT "Jotform : réponse d'une liste de réponses (fichiers et signatures retirés ; page suivante au décalage suivant quand la page est pleine)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_jotform_v0_form_submission_list_request($p: object) -> object {
    RETURN fn::connect_op_jotform_v0_submissions_request($p, ["form", $p.input.form_id, "submissions"]);
} COMMENT "Jotform : lister les réponses d'un formulaire, requête GET /form/{formID}/submissions" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_jotform_v0_form_submission_list_response($p: object) -> object {
    RETURN fn::connect_op_jotform_v0_submissions_response($p);
} COMMENT "Jotform : lister les réponses d'un formulaire, réponse { submissions }" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_jotform_v0_submission_list_request($p: object) -> object {
    RETURN fn::connect_op_jotform_v0_submissions_request($p, ["user", "submissions"]);
} COMMENT "Jotform : lister les réponses du compte, requête GET /user/submissions" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_jotform_v0_submission_list_response($p: object) -> object {
    RETURN fn::connect_op_jotform_v0_submissions_response($p);
} COMMENT "Jotform : lister les réponses du compte, réponse { submissions }" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_jotform_v0_submission_get_request($p: object) -> object {
    RETURN { method: "GET", path: ["submission", $p.input.submission_id], auth: "default" };
} COMMENT "Jotform : lire une réponse, requête GET /submission/{submissionID}" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_jotform_v0_submission_get_response($p: object) -> object {
    LET $body = $p.response.body;
    IF $p.response.status != 200 OR $body.responseCode != 200 { RETURN fn::connect_op_jotform_v0_error($p); };
    IF !type::is_object($body.content) {
        RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 });
    };
    RETURN fn::result_ok({ output: fn::connect_op_jotform_v0_submission_clean($body.content) });
} COMMENT "Jotform : lire une réponse, sans les fichiers ni les signatures du répondant" PERMISSIONS FULL;
