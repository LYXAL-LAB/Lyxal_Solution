-- Fonctions propres du connecteur bitbucket (CONNECTORS.md §8), deux opérations :
--
--   * user_whoami : essai et « qui suis-je » (GET /user).
--   * repo_file_commit : un fichier par commit ; Bitbucket prend le chemin du fichier comme nom du
--     champ multipart, ce qu'une opération déclarée ne sait pas écrire.
--
-- Documentation du fournisseur : https://developer.atlassian.com/cloud/bitbucket/rest/intro/
-- (« Get current user », « Create a commit by uploading a file »).
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- user_whoami : essai et « qui suis-je »
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_bitbucket_v0_user_whoami_response($p: object) -> object {
    LET $language = $p.language ?? "fr";
    LET $status = $p.response.status;
    IF $status = 429 {
        LET $wait = $p.response.headers["retry-after"];
        RETURN fn::error_result("CONNECT_REMOTE_RATE_LIMITED", $language, IF fn::validation_required_string($wait, 1, 12).valid { { status: 429, retry_after: $wait } } ELSE { { status: 429 } });
    };
    IF $status = 401 { RETURN fn::error_result("CONNECT_REMOTE_AUTH_FAILED", $language, { status: 401 }); };
    IF $status >= 500 { RETURN fn::error_result("CONNECT_REMOTE_UNAVAILABLE", $language, { status: $status }); };
    IF $status != 200 { RETURN fn::error_result("CONNECT_REMOTE_REJECTED", $language, { status: $status }); };
    LET $who = $p.response.body;
    IF !fn::validation_required_string($who.uuid, 1, 64).valid { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $language, { status: 200 }); };
    RETURN fn::result_ok({ output: { account_id: $who.uuid, account_label: IF fn::validation_required_string($who.display_name, 1, 200).valid { $who.display_name } ELSE { $who.uuid } } });
} COMMENT "Bitbucket GET /user : lit la réponse (identifiant de la personne ; libellé : son nom affiché, sinon son identifiant) ou l'erreur (débit, jeton refusé, indisponibilité, autre refus ; jamais le texte du fournisseur)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- repo_file_commit : crée ou remplace un fichier
-- ----------------------------------------------------------------------------
-- Le chemin est donné avec une barre oblique de tête : sans elle, un fichier nommé « message » ou
-- « branch » serait lu comme un champ du commit.

DEFINE FUNCTION OVERWRITE fn::connect_op_bitbucket_v0_repo_file_commit_request($p: object) -> object {
    LET $i = $p.input;
    LET $fields = object::from_entries(array::filter([["message", $i.message], ["branch", $i.branch], ["author", $i.author], ["parents", $i.parents]], |$f| $f[1] IS NOT NONE AND $f[1] IS NOT NULL));
    RETURN {
        method: "POST",
        path: ["repositories", $i.workspace, $i.repo_slug, "src"],
        body: { encoder: "multipart_form_data", value: { fields: $fields, file: { field: "/" + $i.path, filename: array::last(string::split($i.path, "/")), content_type: $i.content_type, content_base64: $i.content_base64 } } },
        auth: "default"
    };
} COMMENT "Bitbucket POST /repositories/{workspace}/{repo_slug}/src : construit la requête (un fichier sous son chemin, message, et au besoin branche, auteur et commit parent)" PERMISSIONS FULL;
