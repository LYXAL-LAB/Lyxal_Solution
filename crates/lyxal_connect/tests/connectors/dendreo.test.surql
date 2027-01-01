-- lyxal-test: assertions
-- Connecteur dendreo (lot P7, formation) : opérations déclarées, interrogation des fiches
-- créées ou modifiées en fonctions propres.
-- connecteurs: dendreo
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : compte dans l'en-tête of avec la clé, liens personnels retirés, salle virtuelle sans lien saisi
-- en tant que: runner
{
    LET $pkg = fn::test_connector_dendreo();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.auth[0].kind = "composite_key" AND $pkg.header.auth[0].headers.name == ["authorization", "of"]
        AND $pkg.header.triggers.id == ["actions_de_formation_polled", "participants_polled"]
        AND array::len($pkg.operations) = 85
        AND "extranet_autologin_url" IN ($op("participant_get")).output.redact AND "url" IN ($op("tache_list")).output.redact
        AND ($op("salle_de_formation_create")).input.fields.url_connexion IS NONE AND ($op("tache_list")).input.fields.autologin IS NONE;
};

-- test: module_list : page suivante par l'adresse que le service rend, fin quand elle est nulle ; 100 par page au plus
-- en tant que: runner
{
    LET $op = array::find(fn::test_connector_dendreo().operations, |$o| $o.id = "module_list");
    LET $read = |$next: any| fn::connect_declared_response($op, { response: { status: 200, headers: {}, body: { data: [{ id: 1 }], links: { next: $next } } }, input: {}, language: "fr" });
    LET $end = $read(NULL);
    RETURN ($read("https://api.dendreo.com/v2/modules?page=2")).data.next != NONE AND $end.data.next IS NONE AND $end.data.output == { modules: [{ id: 1 }] }
        AND !(fn::connect_input_check({ per_page: 101 }, $op.input)).valid;
};

-- test: participant_changes : premier passage par la fiche la plus récente, puis deux heures avant le curseur
-- en tant que: runner
{
    LET $call = |$given: object, $page: any| (fn::connect_op_dendreo_v0_participant_changes_request({ input: $given, page: $page, config: {}, account: {}, language: "fr" })).query;
    RETURN $call({}, NONE) == { sort: "-updated_at", per_page: "1", page: "1" }
        AND $call({ cursor: "2024-03-01 01:00:00" }, { page: 3, top: "2024-03-02 08:00:00" }) == { sort: "-updated_at", per_page: "100", page: "3", "filter[updated_at]": ">=2024-02-29 23:00:00" };
};

-- test: participant_changes : rien signalé au premier passage, repère de la première page gardé, fiche modifiée entre-temps laissée à la passe d'après, aucune coordonnée
-- en tant que: runner
{
    LET $read = |$given: object, $page: any, $rows: any, $next: any| fn::connect_op_dendreo_v0_participant_changes_response({ response: { status: 200, headers: {}, body: { data: $rows, links: { next: $next } } }, input: $given, page: $page, language: "fr" });
    LET $row = { id: 7, nom: "Exemple", email: "personne@exemple.test", created_at: "2026-11-02 08:00:00", updated_at: "2026-12-01 10:00:00" };
    LET $given = { cursor: "2026-12-01 09:00:00" };
    LET $page = $read($given, NONE, [$row], "https://api.dendreo.com/v2/participants?page=2");
    RETURN ($read({}, NONE, [$row], "https://api.dendreo.com/v2/participants?page=2")).data == { output: { items: [], cursor: "2026-12-01 10:00:00" } }
        AND ($read({}, NONE, [], NONE)).data.output.cursor = "2000-01-01 00:00:00"
        AND $page.data.next == { page: 2, top: "2026-12-01 10:00:00" } AND $page.data.output.cursor IS NONE
        AND $page.data.output.items[0].key = "7|2026-12-01 10:00:00" AND $page.data.output.items[0].type = "participant.updated"
        AND $page.data.output.items[0].data.nom IS NONE AND $page.data.output.items[0].data.email IS NONE
        AND ($read($given, { page: 2, top: "2026-12-01 09:59:00" }, [$row], NONE)).data.output == { items: [], cursor: "2026-12-01 09:59:00" }
        -- Heure d'hiver : une date écrite avant le curseur est encore lue
        AND array::len(($read({ cursor: "2026-10-25 02:50:00" }, NONE, [object::extend($row, { updated_at: "2026-10-25 02:10:00" })], NONE)).data.output.items) = 1
        AND ($read($given, NONE, [{ id: 7 }], NONE)).error.code = "CONNECT_RESPONSE_INVALID";
};

-- test: action_de_formation_changes : même lecture que les participants, sans tarif ni coordonnée
-- en tant que: runner
{
    LET $given = { cursor: "2026-12-01 09:00:00" };
    LET $request = fn::connect_op_dendreo_v0_action_de_formation_changes_request({ input: $given, page: NONE, config: {}, account: {}, language: "fr" });
    LET $row = { id: 3, intitule: "Sécurité", prix: 900, created_at: "2026-12-01 10:00:00", updated_at: "2026-12-01 10:00:00" };
    LET $asked = { response: { status: 200, headers: {}, body: { data: [$row], links: { next: NULL } } }, input: $given, page: NONE, language: "fr" };
    LET $read = fn::connect_op_dendreo_v0_action_de_formation_changes_response($asked);
    RETURN $request.path == ["v2", "actions-de-formation"] AND $request.query == fn::connect_op_dendreo_v0_changes_query({ input: $given })
        AND fn::connect_op_dendreo_v0_changes_from("2026-01-01 01:30:00") = "2025-12-31 23:30:00"
        AND $read.data.output.items[0].type = "action_de_formation.created" AND $read.data.output.items[0].data.prix IS NONE
        AND $read.data == (fn::connect_op_dendreo_v0_changes_read($asked, "action_de_formation")).data;
};

-- test: erreurs : classées, texte du service jamais recopié
-- en tant que: runner
{
    LET $err = |$status: int| fn::connect_op_dendreo_v0_error({ response: { status: $status, headers: { "retry-after": "2" }, body: { message: "personne@exemple.test" } }, language: "fr" }).error;
    RETURN ($err(429)).code = "CONNECT_REMOTE_RATE_LIMITED" AND ($err(429)).details.retry_after = "2"
        AND ($err(401)).code = "CONNECT_REMOTE_AUTH_FAILED" AND ($err(503)).code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($err(403)).code = "CONNECT_REMOTE_REJECTED" AND ($err(403)).details == { status: 403 };
};

-- test: participant_changes : une création dite une seule fois : jamais « créé » pour une fiche déjà vue puis modifiée, « créé » pour une création modifiée entre deux passes
-- en tant que: runner
{
    LET $row = |$id: any, $made: any, $changed: any| { id: $id, created_at: $made, updated_at: $changed };
    LET $read = fn::connect_op_dendreo_v0_participant_changes_response({ response: { status: 200, headers: {}, body: { data: [$row(1, "2026-12-01 09:00:00", "2026-12-01 10:05:00"), $row(2, "2026-12-01 10:01:00", "2026-12-01 10:05:00"), $row(3, "2026-12-01 10:00:00", "2026-12-01 10:05:00"), $row(4, "2026-12-01 10:02:00", "2026-12-01 10:02:00")], links: { next: NULL } } }, input: { cursor: "2026-12-01 10:00:00" }, page: NONE, language: "fr" });
    LET $types = object::from_entries(array::map($read.data.output.items, |$i| [string::split($i.key, "|")[0], array::last(string::split($i.type, "."))]));
    -- 1 et 3 : créées avant le curseur ou à sa date ; 2 : créée après, modifiée depuis ; 4 : jamais modifiée
    RETURN $types == { "1": "updated", "2": "created", "3": "updated", "4": "created" };
};

-- test: participant_changes : heure répétée d'octobre (02:50 d'été au curseur, 02:10 et 02:20 d'hiver ensuite) : rien de perdu ni dit deux fois ; création modifiée dans la même heure dite « modifiée »
-- en tant que: runner
{
    LET $read = |$cursor: string, $id: int, $made: string, $changed: string| (fn::connect_op_dendreo_v0_participant_changes_response({
        response: { status: 200, headers: {}, body: { data: [{ id: $id, created_at: "2026-10-25 " + $made, updated_at: "2026-10-25 " + $changed }], links: { next: NULL } } },
        input: { cursor: "2026-10-25 " + $cursor }, page: NONE, language: "fr" })).data.output;
    LET $made = $read("02:50:00", 7, "02:10:00", "02:10:00");
    RETURN $made.items[0].type = "participant.created" AND $made.cursor = "2026-10-25 02:50:00"
        AND ($read("02:50:00", 7, "02:10:00", "02:20:00")).items[0].type = "participant.updated"
        AND ($read("02:50:00", 8, "02:10:00", "02:20:00")).items[0].type = "participant.updated";
};

-- test: action_de_formation_changes : une date impossible (mois 13) ou entourée d'espaces est une réponse refusée, jamais une erreur de la base
-- en tant que: runner
{
    LET $read = |$date: string| fn::connect_op_dendreo_v0_action_de_formation_changes_response({
        response: { status: 200, headers: {}, body: { data: [{ id: 7, id_externe: "EXT-7", id_entreprise: 3, created_at: "2026-11-02 08:00:00", updated_at: $date, numero_complet: "ADF_2026007", intitule: "Formation exemple", id_etape_process: 2, date_debut: "2026-12-10 09:00:00", date_fin: "2026-12-11 17:00:00" }], links: { first: NULL, last: NULL, prev: NULL, next: NULL } } },
        input: { cursor: "2026-12-01 09:30:00" }, page: {}, language: "fr"
    });
    RETURN ($read("2026-12-01 10:00:00")).ok
        AND ($read("2026-13-01 10:00:00")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read(" 2026-12-01 10:00:00")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read("2026-12-01 10:00:00 ")).error.code = "CONNECT_RESPONSE_INVALID";
};

-- test: participant_changes : une date impossible (mois 13) ou entourée d'espaces est une réponse refusée, jamais une erreur de la base
-- en tant que: runner
{
    LET $read = |$date: string| fn::connect_op_dendreo_v0_participant_changes_response({
        response: { status: 200, headers: {}, body: { data: [{ id: 7, id_externe: "EXT-7", id_entreprise: 3, created_at: "2026-11-02 08:00:00", updated_at: $date, statut_bpf: "salarie", nom: "Exemple" }], links: { first: NULL, last: NULL, prev: NULL, next: NULL } } },
        input: { cursor: "2026-12-01 09:30:00" }, page: {}, language: "fr"
    });
    RETURN ($read("2026-12-01 10:00:00")).ok
        AND ($read("2026-13-01 10:00:00")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read(" 2026-12-01 10:00:00")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read("2026-12-01 10:00:00 ")).error.code = "CONNECT_RESPONSE_INVALID";
};
