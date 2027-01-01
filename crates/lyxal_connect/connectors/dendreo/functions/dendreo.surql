-- Fonctions propres du connecteur dendreo (CONNECTORS.md §8), deux opérations :
--
--   * action_de_formation_changes, participant_changes : déclencheurs par interrogation des actions
--     de formation et des participants créés ou modifiés. Dendreo envoie des webhooks signés, mais sa
--     documentation ne dit pas comment la signature se calcule.
--
-- Documentation du fournisseur : https://api.dendreo.com/docs-api/v2/ (« Filtres », « Tri »,
-- « Dates et fuseau horaire »).
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- Aide : erreurs
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_dendreo_v0_error($p: object) -> object {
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
} COMMENT "Dendreo : erreur d'une réponse hors 200 (débit en 429, clé refusée, indisponibilité, autre refus ; jamais son texte)" PERMISSIONS FULL;

-- Interrogation. Curseur : date de modification la plus récente déjà vue, « AAAA-MM-JJ HH:MM:SS »,
-- en heure de Paris (documentation), jamais comparée à l'heure de la passe. La lecture part de deux
-- heures avant lui : au passage à l'heure d'hiver, la même heure revient et une date plus récente
-- peut s'écrire plus petite. La clé (fiche et date) écarte ce qui a déjà été vu. `top`, date la plus
-- récente de la première page, est gardé de page en page, même quand la suite est lue à une passe
-- suivante : une fiche modifiée entre-temps remonte en tête, et la passe d'après la lit. Premier
-- passage : la seule fiche la plus récente, pour le curseur, rien signalé.

DEFINE FUNCTION OVERWRITE fn::connect_op_dendreo_v0_changes_from($cursor: string) -> string {
    RETURN time::format(<datetime> (string::replace($cursor, " ", "T") + "Z") - 2h, "%Y-%m-%d %H:%M:%S");
} COMMENT "Dendreo : date de départ d'une passe, deux heures avant le curseur (fuseau jamais interprété)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_dendreo_v0_changes_query($p: object) -> object {
    LET $cursor = $p.input.cursor;
    LET $query = { sort: "-updated_at", per_page: IF $cursor IS NONE { "1" } ELSE { "100" }, page: <string> ($p.page.page ?? 1) };
    RETURN IF $cursor IS NONE { $query } ELSE { object::extend($query, { "filter[updated_at]": ">=" + fn::connect_op_dendreo_v0_changes_from($cursor) }) };
} COMMENT "Dendreo : paramètres d'une page de fiches, de la plus récemment modifiée à la plus ancienne, depuis le curseur" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_dendreo_v0_changes_read($p: object, $kind: string) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_dendreo_v0_error($p); };
    LET $rows = $p.response.body.data;
    IF !type::is_array($rows) OR !array::all($rows, |$r| type::is_int($r.id) AND fn::validation_regex($r.updated_at, "^[0-9]{4}-[0-9]{2}-[0-9]{2} [0-9]{2}:[0-9]{2}:[0-9]{2}$").valid AND string::trim($r.updated_at) = $r.updated_at AND fn::validation_iso8601(string::replace($r.updated_at, " ", "T") + "Z", false).valid) {
        RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 });
    };
    LET $first = $p.input.cursor IS NONE;
    LET $known = $p.input.cursor ?? "2000-01-01 00:00:00";
    LET $top = $p.page.top ?? array::max(array::concat([$known], $rows.updated_at));
    -- Aucune fiche plus récente que le repère n'est laissée de côté sur la première page
    LET $kept = IF $first { [] } ELSE { array::filter($rows, |$r| $r.updated_at <= $top) };
    -- La marge de deux heures sert à lire, jamais à dire « créé » : date de création postérieure au
    -- curseur lui-même, ou fiche jamais modifiée (dont celles de l'heure répétée en octobre)
    LET $items = array::map($kept, |$r| {
        key: <string> $r.id + "|" + $r.updated_at,
        type: $kind + IF type::is_string($r.created_at) AND ($r.created_at > $known OR $r.created_at = $r.updated_at) { ".created" } ELSE { ".updated" },
        data: IF $kind = "participant" { { id: $r.id, id_externe: $r.id_externe, id_entreprise: $r.id_entreprise, statut_bpf: $r.statut_bpf, created_at: $r.created_at, updated_at: $r.updated_at } }
            ELSE { { id: $r.id, numero_complet: $r.numero_complet, intitule: $r.intitule, id_externe: $r.id_externe, id_entreprise: $r.id_entreprise, id_etape_process: $r.id_etape_process, date_debut: $r.date_debut, date_fin: $r.date_fin, created_at: $r.created_at, updated_at: $r.updated_at } }
    });
    IF !$first AND fn::validation_required_string($p.response.body.links.next, 1, 4096).valid {
        RETURN fn::result_ok({ output: { items: $items }, next: { page: ($p.page.page ?? 1) + 1, top: $top } });
    };
    RETURN fn::result_ok({ output: { items: $items, cursor: $top } });
} COMMENT "Dendreo : lit une page de fiches modifiées (clé = fiche et date de modification, type $kind.created ou $kind.updated, dates en heure de Paris, aucune coordonnée ; page suivante = { page, top } tant que links.next est rendu ; curseur = date la plus récente de la première page, rendue sur la dernière ; premier passage : curseur seul)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_dendreo_v0_action_de_formation_changes_request($p: object) -> object {
    RETURN { method: "GET", path: ["v2", "actions-de-formation"], query: fn::connect_op_dendreo_v0_changes_query($p), auth: "default" };
} COMMENT "Dendreo GET /v2/actions-de-formation : construit la requête ({ input : cursor (absent : premier passage) ; page : { page, top } })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_dendreo_v0_action_de_formation_changes_response($p: object) -> object {
    RETURN fn::connect_op_dendreo_v0_changes_read($p, "action_de_formation");
} COMMENT "Dendreo GET /v2/actions-de-formation : lit les fiches créées ou modifiées" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_dendreo_v0_participant_changes_request($p: object) -> object {
    RETURN { method: "GET", path: ["v2", "participants"], query: fn::connect_op_dendreo_v0_changes_query($p), auth: "default" };
} COMMENT "Dendreo GET /v2/participants : construit la requête ({ input : cursor (absent : premier passage) ; page : { page, top } })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_dendreo_v0_participant_changes_response($p: object) -> object {
    RETURN fn::connect_op_dendreo_v0_changes_read($p, "participant");
} COMMENT "Dendreo GET /v2/participants : lit les fiches créées ou modifiées" PERMISSIONS FULL;
