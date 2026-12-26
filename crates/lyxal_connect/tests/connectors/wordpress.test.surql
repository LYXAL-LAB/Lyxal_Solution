-- lyxal-test: assertions
-- Connecteur wordpress (lot P1) : opérations générées (services/*.json), jouées sous l'identité sans
-- droits des fonctions de connecteurs : article créé, liste suivie par l'en-tête Link, mot de passe
-- d'un article jamais reçu ni rendu.
-- connecteurs: wordpress
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, adresse saisie, moyen, essai, champs retirés, opérations hors de portée
-- en tant que: runner
{
    LET $pkg = fn::test_connector_wordpress();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "wordpress" AND $pkg.header.destination = "user_chosen" AND $pkg.header.base_url IS NONE
        AND $pkg.header.auth == [{ kind: "basic", apply: "basic" }] AND $pkg.header.test.operation = "current_user_get" AND $pkg.header.whoami IS NONE
        AND array::all(["post_list", "post_get", "post_create", "post_update", "post_delete", "page_get"], |$id| ($op($id)).output.redact CONTAINSALL ["password", "meta"])
        AND array::all($pkg.operations, |$o| object::keys($o.input.fields) CONTAINSNONE ["password", "meta"])
        AND $pkg.operations.id CONTAINSNONE ["user_create", "user_update", "setting_get"];
};

-- test: post_list et post_create : requêtes, page suivante, dernière page, entrées et refus
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_wordpress().operations, |$o| $o.id = $id);
    LET $ask = |$o: object, $given: object, $page: any| fn::connect_declared_request($o, { input: $given, config: {}, account: {}, page: $page, language: "fr" });
    LET $read = |$o: object, $status: int, $headers: object, $body: any| fn::connect_declared_response($o, { response: { status: $status, headers: $headers, body: $body }, input: {}, language: "fr" });
    LET $list = $op("post_list");
    LET $create = $op("post_create");
    RETURN ($ask($list, { status: "publish,draft", categories: "3,4", per_page: 20 }, NONE)).query == { status: "publish,draft", categories: "3,4", per_page: "20" }
        AND ($read($list, 200, { link: '<https://site.example/wp-json/wp/v2/posts?page=2>; rel="next"' }, [{ id: 7 }])).data == { output: [{ id: 7 }], next: { url: "https://site.example/wp-json/wp/v2/posts?page=2" } }
        AND ($read($list, 200, { link: '<https://site.example/wp-json/wp/v2/posts?page=1>; rel="prev"' }, [{ id: 8 }])).data.next IS NONE
        AND ($read($list, 200, {}, [])).data == { output: [] }
        AND ($ask($create, { title: "Titre", content: "<p>Texte</p>", status: "draft" }, NONE)).body.json == { title: "Titre", content: "<p>Texte</p>", status: "draft" }
        AND ($ask($create, { title: "Titre" }, NONE)).path == ["wp-json", "wp", "v2", "posts"]
        AND !fn::connect_input_check({ title: "Titre", password: "x" }, $create.input).valid
        AND !fn::connect_input_check({ id: 3 }, ($op("category_delete")).input).valid
        AND !fn::connect_input_check({ id: "../1" }, ($op("post_get")).input).valid
        AND ($read($create, 400, {}, { code: "rest_invalid_param", message: "personne@exemple.test" })).error.details == { status: 400, provider_code: "rest_invalid_param" }
        AND ($read($create, 401, {}, { code: "incorrect_password" })).error.code = "CONNECT_REMOTE_AUTH_FAILED";
};
