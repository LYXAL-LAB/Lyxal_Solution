-- lyxal-test: assertions
-- Connecteur d'essai test_auth (PR A7, lots M1 et M2) : authentifications du catalogue
-- (installation d'application GitHub, clé composée, signature AWS SigV4, jeton fixe à gabarit
-- d'en-tête, jeton de session à en-tête joint, connexion d'application à en-tête joint encodé)
-- sur l'hôte api.auth.lyxal.test ;
-- opérations déclarées jouées sous l'identité sans droits des fonctions de connecteurs (aucune
-- ne voit d'identifiant : Rust les applique).
-- connecteurs: test_auth
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : étiquettes, huit moyens du catalogue, opérations
-- en tant que: runner
{
    LET $pkg = fn::test_connector_test_auth();
    RETURN $pkg.connector = "test_auth" AND $pkg.functions == []
        AND $pkg.header.auth.kind == ["github_app_installation", "composite_key", "aws_sigv4", "bearer", "session", "oauth2_client_credentials", "oauth2_code", "api_key_form"]
        AND $pkg.header.auth.apply == ["bearer", "composite_key", "aws_sigv4", "bearer", "bearer", "bearer", "bearer", "api_key_form"]
        AND $pkg.header.auth[6].request_signature.scheme = "http_signature_rsa_sha256"
        AND array::sort(object::keys($pkg.header.address_labels)) == ["installation_id", "region"]
        AND $pkg.operations.id == ["me_get", "note_create", "form_note_create"];
};

-- test: me_get : lecture, paramètres littéraux (encodés et signés par Rust)
-- en tant que: runner
{
    LET $op = array::find(fn::test_connector_test_auth().operations, |$o| $o.id = "me_get");
    RETURN fn::connect_declared_request($op, { input: {}, config: {}, account: {}, language: "fr" })
            == { method: "GET", path: ["me"], query: { prefix: "x/y z", view: "full" }, headers: {}, auth: "default" }
        AND fn::connect_declared_response($op, { response: { status: 200, headers: {}, body: { id: 7 } }, input: {}, language: "fr" }).data
            == { output: { account: { id: 7 } } };
};

-- test: form_note_create : écriture par formulaire, champ secret du moyen jamais vu de la requête
-- en tant que: runner
{
    LET $op = array::find(fn::test_connector_test_auth().operations, |$o| $o.id = "form_note_create");
    RETURN fn::connect_declared_request($op, { input: { text: "Devis" }, config: {}, account: {}, language: "fr" })
        == { method: "POST", path: ["forms"], query: { function: "note_create" }, headers: {}, auth: "api_key_form", body: { form: { text: "Devis" } } };
};

-- test: note_create : écriture, corps JSON lié à l'entrée
-- en tant que: runner
{
    LET $op = array::find(fn::test_connector_test_auth().operations, |$o| $o.id = "note_create");
    RETURN fn::connect_declared_request($op, { input: { text: "Devis" }, config: {}, account: {}, language: "fr" })
            == { method: "POST", path: ["notes"], query: {}, headers: {}, auth: "default", body: { json: { text: "Devis" } } }
        AND fn::connect_declared_response($op, { response: { status: 200, headers: {}, body: { id: "n1" } }, input: {}, language: "fr" }).data
            == { output: { note: { id: "n1" } } };
};
