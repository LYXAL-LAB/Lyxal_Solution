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
