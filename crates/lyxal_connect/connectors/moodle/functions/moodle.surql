-- ============================================================================
-- CONNECTEUR : moodle, fonctions propres (cas particuliers et aides)
-- MODULE     : lyxal_connect
-- ============================================================================
-- Services web REST de Moodle, à l'adresse saisie par la personne : une seule adresse
-- (webservice/rest/server.php), le nom de la fonction dans wsfunction, les paramètres en formulaire à
-- crochets dans le corps, la réponse en JSON. Aucune description lisible par machine : services/*.json
-- est écrit à la main d'après la documentation et les paramètres que Moodle 4.5 déclare. Un refus est
-- rendu dans un 200, avec errorcode. Un booléen s'écrit 0 ou 1 (« true » est refusé). Ici :
--   * site_whoami : essai et « qui suis-je » ; la réponse porte la clé privée de la personne
--     (userprivateaccesskey), jamais rendue ;
--   * submission_changes : déclencheur par interrogation des remises de devoirs. Moodle n'a pas de
--     webhook.
-- Jeton (wstoken) : lu par Moodle dans l'adresse ou dans le corps, jamais dans un en-tête ; posé par
-- Rust dans le corps du formulaire (moyen body_key), pour ne pas rester dans un journal d'accès du
-- site ; aucune opération ne le voit. Une fonction sans paramètre envoie un formulaire vide.
--
-- Documentation du fournisseur : https://docs.moodle.org/en/Web_services et
-- https://moodledev.io/docs/apis/subsystems/external.
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- Aides
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_moodle_v0_refused($p: object) -> bool {
    RETURN $p.response.status < 200 OR $p.response.status > 299 OR fn::validation_required_string($p.response.body.errorcode, 1, 128).valid;
} COMMENT "Moodle : vrai si la réponse est un refus (statut hors 2xx, ou errorcode dans un 200)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_moodle_v0_error($p: object) -> object {
    LET $language = $p.language ?? "fr";
    LET $status = $p.response.status;
    -- Code de Moodle seulement : ni message, ni trace
    LET $code = fn::validation_required_string($p.response.body.errorcode, 1, 128);
    LET $details = IF $code.valid { { status: $status, provider_code: $code.value } } ELSE { { status: $status } };
    IF $status = 429 {
        LET $wait = $p.response.headers["retry-after"];
        RETURN fn::error_result("CONNECT_REMOTE_RATE_LIMITED", $language, IF fn::validation_required_string($wait, 1, 12).valid { object::extend($details, { retry_after: $wait }) } ELSE { $details });
    };
    IF $status = 401 OR $code.value = "invalidtoken" { RETURN fn::error_result("CONNECT_REMOTE_AUTH_FAILED", $language, $details); };
    IF $status >= 500 { RETURN fn::error_result("CONNECT_REMOTE_UNAVAILABLE", $language, $details); };
    RETURN fn::error_result("CONNECT_REMOTE_REJECTED", $language, $details);
} COMMENT "Moodle : erreur d'une réponse refusée (code de Moodle ; ni message ni trace ; jeton refusé, débit, indisponibilité, autre refus)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_moodle_v0_call($name: string, $fields: object) -> object {
    RETURN { method: "POST", path: ["webservice", "rest", "server.php"], query: { wsfunction: $name, moodlewsrestformat: "json" }, auth: "default", body: { encoder: "form_brackets", value: $fields } };
} COMMENT "Moodle : requête d'une fonction des services web ($name) avec ses paramètres en formulaire à crochets" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- site_whoami : essai et « qui suis-je »
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_moodle_v0_site_whoami_request($p: object) -> object {
    RETURN fn::connect_op_moodle_v0_call("core_webservice_get_site_info", {});
} COMMENT "Moodle core_webservice_get_site_info : construit la requête (aucune entrée)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_moodle_v0_site_whoami_response($p: object) -> object {
    IF fn::connect_op_moodle_v0_refused($p) { RETURN fn::connect_op_moodle_v0_error($p); };
    LET $site = $p.response.body;
    IF !type::is_int($site.userid) OR !fn::validation_required_string($site.siteurl, 1, 300).valid {
        RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: $p.response.status });
    };
    LET $name = fn::validation_required_string($site.sitename, 1, 200);
    RETURN fn::result_ok({ output: { account_id: $site.siteurl + "|" + <string> $site.userid, account_label: IF $name.valid { $name.value } ELSE { $site.siteurl } } });
} COMMENT "Moodle core_webservice_get_site_info : lit la réponse (compte extérieur : adresse du site et numéro de la personne du jeton ; libellé : nom du site, sinon son adresse ; aucun autre renseignement)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- submission_changes : remises de devoirs nouvelles ou modifiées (déclencheur submissions_polled)
-- ----------------------------------------------------------------------------
-- Curseur : date de modification la plus récente déjà vue, en secondes, jamais comparée à l'heure de
-- la passe. Moodle rend toutes les remises modifiées à cette date ou après, sans page. La clé (remise
-- et date) écarte ce qui a déjà été vu. Premier passage : curseur seul, rien signalé.

DEFINE FUNCTION OVERWRITE fn::connect_op_moodle_v0_submission_changes_request($p: object) -> object {
    LET $devoirs = { assignmentids: $p.input.assignment_ids };
    RETURN fn::connect_op_moodle_v0_call("mod_assign_get_submissions", IF $p.input.cursor IS NONE { $devoirs } ELSE { object::extend($devoirs, { since: $p.input.cursor }) });
} COMMENT "Moodle mod_assign_get_submissions : construit la requête ({ input : assignment_ids, cursor (absent : premier passage) })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_moodle_v0_submission_changes_response($p: object) -> object {
    IF fn::connect_op_moodle_v0_refused($p) { RETURN fn::connect_op_moodle_v0_error($p); };
    LET $devoirs = $p.response.body.assignments;
    IF !type::is_array($devoirs) OR !array::all($devoirs, |$d| type::is_int($d.assignmentid) AND type::is_array($d.submissions) AND array::all($d.submissions, |$s| type::is_int($s.id) AND type::is_int($s.timemodified))) {
        RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: $p.response.status });
    };
    LET $since = <int> ($p.input.cursor ?? "0");
    LET $rows = array::flatten(array::map($devoirs, |$d| array::map($d.submissions, |$s| {
        key: <string> $s.id + "|" + <string> $s.timemodified,
        at: time::format(time::from_unix($s.timemodified), "%Y-%m-%dT%H:%M:%SZ"),
        type: IF $s.timecreated > $since OR $s.timecreated = $s.timemodified { "submission.created" } ELSE { "submission.updated" },
        data: { id: $s.id, assignment_id: $d.assignmentid, user_id: $s.userid, status: $s.status, attempt_number: $s.attemptnumber, created_at: $s.timecreated, updated_at: $s.timemodified }
    })));
    LET $items = IF $p.input.cursor IS NONE { [] } ELSE { $rows };
    RETURN fn::result_ok({ output: { items: $items, cursor: <string> array::max(array::concat([$since], $rows.data.updated_at)) } });
} COMMENT "Moodle mod_assign_get_submissions : lit la réponse (remises modifiées depuis le curseur : clé = remise et date de modification, type submission.created ou submission.updated, sans contenu ni nom ; curseur = date la plus récente vue ; premier passage : curseur seul)" PERMISSIONS FULL;
