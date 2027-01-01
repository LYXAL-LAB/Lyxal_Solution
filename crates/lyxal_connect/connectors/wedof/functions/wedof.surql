-- Fonctions propres du connecteur wedof (CONNECTORS.md §8), trois opérations :
--
--   * organism_whoami : essai et « qui suis-je » (GET /organisms/me). GET /users/me rendrait les
--     clés d'API du compte : jamais appelé ;
--   * registration_folder_changes, certification_folder_changes : déclencheurs par interrogation des
--     dossiers modifiés. Wedof envoie des webhooks, mais sa documentation ne dit pas comment leur
--     signature se calcule.
--
-- Documentation du fournisseur : https://www.wedof.fr/api/doc/ (Organism, Registration Folder,
-- Certification Folder).
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- Aides
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_wedof_v0_error($p: object) -> object {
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
} COMMENT "Wedof : erreur d'une réponse hors 200 (débit en 429, clé refusée, indisponibilité, autre refus ; jamais son texte)" PERMISSIONS FULL;

-- Interrogation. Curseur : date de modification la plus récente déjà vue (UTC, à la seconde), jamais
-- comparée à l'heure de la passe. Lecture depuis le curseur, de la plus récente à la plus ancienne.
-- `top`, date la plus récente de la première page, est gardé de page en page, même quand la suite est
-- lue à une passe suivante : un dossier modifié entre-temps remonte en tête, plus récent que `top`, et
-- la passe d'après le lit. La clé (dossier et date) écarte ce qui a déjà été vu. Premier passage : le
-- seul dossier le plus récent, pour le curseur, rien signalé. Aucun nombre de pages n'est rendu : la
-- lecture finit à la page vide ou au premier dossier plus ancien que le curseur.

DEFINE FUNCTION OVERWRITE fn::connect_op_wedof_v0_changes_query($p: object, $by: string) -> object {
    LET $first = $p.input.cursor IS NONE;
    LET $query = { sort: $by, order: "desc", limit: IF $first { "1" } ELSE { "100" }, page: <string> ($p.page.page ?? 1) };
    RETURN IF $first { $query } ELSE { object::extend($query, { filterOnStateDate: $by, since: $p.input.cursor }) };
} COMMENT "Wedof : paramètres d'une page de dossiers triés par la date $by, du plus récent au plus ancien, depuis le curseur" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_wedof_v0_changes_read($p: object, $by: string, $kind: string) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_wedof_v0_error($p); };
    LET $folders = $p.response.body;
    IF !type::is_array($folders) OR !array::all($folders, |$f| fn::validation_required_string($f.externalId, 1, 128).valid AND fn::validation_iso8601($f[$by], true).valid AND string::trim($f[$by]) = $f[$by]) {
        RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 });
    };
    LET $first = $p.input.cursor IS NONE;
    LET $since = <datetime> ($p.input.cursor ?? "2000-01-01T00:00:00Z");
    LET $fresh = IF $first { [] } ELSE { array::filter($folders, |$f| <datetime> $f[$by] >= $since) };
    LET $top = $p.page.top ?? time::format(array::max(array::concat([$since], array::map($folders, |$f| <datetime> $f[$by]))), "%Y-%m-%dT%H:%M:%SZ");
    LET $kept = IF $p.page.top IS NONE { $fresh } ELSE { array::filter($fresh, |$f| <datetime> $f[$by] < <datetime> $top + 1s) };
    LET $items = array::map($kept, |$f| {
        key: $f.externalId + "|" + $f[$by],
        at: time::format(<datetime> $f[$by], "%Y-%m-%dT%H:%M:%SZ"),
        type: $kind,
        data: { external_id: $f.externalId, state: $f.state, type: $f.type, billing_state: $f.billingState, created_on: $f.createdOn, updated_on: $f[$by] }
    });
    IF !array::is_empty($fresh) AND array::len($fresh) = array::len($folders) {
        RETURN fn::result_ok({ output: { items: $items }, next: { page: ($p.page.page ?? 1) + 1, top: $top } });
    };
    RETURN fn::result_ok({ output: { items: $items, cursor: $top } });
} COMMENT "Wedof : lit une page de dossiers (modifiés depuis le curseur : clé = identifiant externe et date $by, type $kind, sans nom ni coordonnée ; page suivante = { page, top } tant que toute la page est nouvelle ; curseur = date la plus récente de la première page, rendue sur la dernière ; premier passage : curseur seul)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- organism_whoami : essai et « qui suis-je »
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_wedof_v0_organism_whoami_request($p: object) -> object {
    RETURN { method: "GET", path: ["organisms", "me"], auth: "default" };
} COMMENT "Wedof GET /organisms/me : construit la requête (aucune entrée)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_wedof_v0_organism_whoami_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_wedof_v0_error($p); };
    LET $organism = $p.response.body;
    IF !fn::validation_required_string($organism.siret, 1, 128).valid {
        RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 });
    };
    LET $name = fn::validation_required_string($organism.name, 1, 200);
    RETURN fn::result_ok({ output: { account_id: $organism.siret, account_label: IF $name.valid { $name.value } ELSE { $organism.siret } } });
} COMMENT "Wedof GET /organisms/me : lit la réponse (compte extérieur : SIRET de l'organisme de la clé ; libellé : son nom, sinon le SIRET ; aucun autre renseignement)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- registration_folder_changes : dossiers de formation modifiés
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_wedof_v0_registration_folder_changes_request($p: object) -> object {
    RETURN { method: "GET", path: ["registrationFolders"], query: fn::connect_op_wedof_v0_changes_query($p, "lastUpdate"), auth: "default" };
} COMMENT "Wedof GET /registrationFolders : construit la requête ({ input : cursor (absent : premier passage) ; page : { page, top } })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_wedof_v0_registration_folder_changes_response($p: object) -> object {
    RETURN fn::connect_op_wedof_v0_changes_read($p, "lastUpdate", "registration_folder.updated");
} COMMENT "Wedof GET /registrationFolders : lit les dossiers de formation modifiés (date lastUpdate)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- certification_folder_changes : dossiers de certification passés à un autre état
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_wedof_v0_certification_folder_changes_request($p: object) -> object {
    RETURN { method: "GET", path: ["certificationFolders"], query: fn::connect_op_wedof_v0_changes_query($p, "stateLastUpdate"), auth: "default" };
} COMMENT "Wedof GET /certificationFolders : construit la requête ({ input : cursor (absent : premier passage) ; page : { page, top } })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_wedof_v0_certification_folder_changes_response($p: object) -> object {
    RETURN fn::connect_op_wedof_v0_changes_read($p, "stateLastUpdate", "certification_folder.state_changed");
} COMMENT "Wedof GET /certificationFolders : lit les dossiers de certification dont l'état a changé (date stateLastUpdate)" PERMISSIONS FULL;
