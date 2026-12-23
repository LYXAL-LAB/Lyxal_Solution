-- lyxal-test: assertions
-- Connecteur chorus_pro (lot CM2, factures adressées au secteur public) : application PISTE
-- (client_credentials) et en-tête secret cpro-account du compte technique, joint au jeton
-- (« identifiant:mot de passe » en Base64) ; environnement de PISTE en étiquettes d'adresse ;
-- recherches et consultations en POST lues comme des lectures ; refus du service rendu dans une
-- réponse 200 par un codeRetour différent de 0 (style d'erreur déclaré success_code, lot F1) ;
-- contenus de fichier en Base64 bornés par le corps d'une requête.
-- connecteurs: chorus_pro
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, adresses à étiquettes, moyen client_credentials à en-tête joint, essai, opérations
-- en tant que: runner
{
    LET $pkg = fn::test_connector_chorus_pro();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    LET $means = $pkg.header.auth[0];
    RETURN $pkg.header.id = "chorus_pro" AND $pkg.header.base_url = "https://{environment}.piste.gouv.fr/cpro/factures"
        AND $pkg.header.hosts == { exact: [], suffixes: ["piste.gouv.fr"] }
        AND $pkg.header.address_labels.environment == { source: "config", pipeline: [{ rule: "enum", options: { allowed: ["api", "sandbox-api"], case_sensitive: true } }] }
        AND $pkg.header.address_labels.oauth_environment == { source: "config", pipeline: [{ rule: "enum", options: { allowed: ["oauth", "sandbox-oauth"], case_sensitive: true } }] }
        AND $pkg.header.auth.kind == ["oauth2_client_credentials"] AND $means.apply = "bearer"
        AND $means.token_url = "https://{oauth_environment}.piste.gouv.fr/api/oauth/token"
        AND $means.client_auth = "client_secret_post" AND $means.default_scopes == ["openid"]
        AND $means.parts == ["login", "password"]
        AND $means.headers == [{ name: "cpro-account", template: "{login}:{password}", encoding: "base64" }]
        AND $pkg.header.test.operation = "invoice_supplier_search" AND $pkg.header.whoami IS NONE
        AND array::len($pkg.operations) = 22
        AND array::all($pkg.operations, |$o| $o.http.method = "POST" AND $o.functions IS NONE AND $o.errors == { style: "success_code", code: "/codeRetour", success: 0 } AND $o.output IS NONE AND $o.pagination IS NONE AND $o.http.base_url IS NONE)
        AND array::all($pkg.operations, |$o| $o.input.fields["cpro_account"] IS NONE AND $o.http.headers IS NONE)
        AND array::sort(array::filter($pkg.operations, |$o| $o.effect = "read").id) == array::sort(["invoice_supplier_search", "invoice_supplier_pending_search", "invoice_supplier_get", "invoice_recipient_search", "invoice_recipient_pending_search", "invoice_recipient_get", "invoice_validator_search", "invoice_validator_pending_search", "invoice_validator_get", "invoice_validator_status_list", "invoice_history_get", "payment_request_search"])
        AND ($op("invoice_submit")).effect = "write" AND ($op("invoice_download")).effect = "write";
};

-- test: recherche des factures émises et soumission d'une facture : requêtes déclarées, entrées
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_chorus_pro().operations, |$o| $o.id = $id);
    LET $search = $op("invoice_supplier_search");
    LET $criteria = { numero_facture: "F-2026-0001", type_facture: "FACTURE", recherche_facture_par_fournisseur: { pageResultatDemandee: 1, nbResultatsParPage: 10 } };
    LET $request = fn::connect_declared_request($search, { input: $criteria, config: { environment: "sandbox-api" }, account: {}, language: "fr" });
    LET $submit = $op("invoice_submit");
    LET $invoice = { mode_depot: "SAISIE_API", numero_facture_saisi: "F-2026-0001", destinataire: { codeDestinataire: "00000000000000" } };
    LET $submitted = fn::connect_declared_request($submit, { input: $invoice, config: {}, account: {}, language: "fr" });
    RETURN $request.method = "POST" AND $request.path == ["v1", "rechercher", "fournisseur"] AND $request.auth = "default"
        AND $request.body.json == { numeroFacture: "F-2026-0001", typeFacture: "FACTURE", rechercheFactureParFournisseur: { pageResultatDemandee: 1, nbResultatsParPage: 10 } }
        AND fn::connect_input_check($criteria, $search.input).valid
        AND fn::connect_input_check({}, $search.input).valid
        AND !fn::connect_input_check({ type_facture: "INCONNU" }, $search.input).valid
        AND !fn::connect_input_check({ cpro_account: "bG9naW46bW90" }, $search.input).valid
        AND $submitted.path == ["v1", "soumettre"]
        AND $submitted.body.json == { modeDepot: "SAISIE_API", numeroFactureSaisi: "F-2026-0001", destinataire: { codeDestinataire: "00000000000000" } }
        AND !fn::connect_input_check({ mode_depot: "INCONNU" }, $submit.input).valid;
};

-- test: lecture d'une réponse : corps entier, refus par codeRetour dans une réponse 200, statuts d'erreur
-- en tant que: runner
{
    LET $op = array::find(fn::test_connector_chorus_pro().operations, |$o| $o.id = "invoice_supplier_search");
    LET $read = |$status: int, $headers: object, $body: any| fn::connect_declared_response($op, { response: { status: $status, headers: $headers, body: $body }, input: {}, language: "fr" });
    LET $found = $read(200, {}, { codeRetour: 0, libelle: "TRA_MSG_00.000", listeFactures: [{ idFacture: 1001 }], parametresRetour: { pageCourante: 1, pages: 1, total: 1 } });
    LET $refused = $read(200, {}, { codeRetour: 20000, libelle: "Erreur d'essai" });
    LET $bare = $read(200, {}, { numeroFacture: "F-2026-0001", pieceJointeId: 12 });
    RETURN $found.ok AND $found.data.output == { codeRetour: 0, libelle: "TRA_MSG_00.000", listeFactures: [{ idFacture: 1001 }], parametresRetour: { pageCourante: 1, pages: 1, total: 1 } } AND $found.data.next IS NONE
        AND !$refused.ok AND $refused.error.code = "CONNECT_REMOTE_REJECTED" AND $refused.error.details == { status: 200, provider_code: "20000" }
        AND $bare.ok AND $bare.data.output == { numeroFacture: "F-2026-0001", pieceJointeId: 12 }
        AND ($read(401, {}, {})).error.code = "CONNECT_REMOTE_AUTH_FAILED"
        AND ($read(429, { "retry-after": "60" }, {})).error.code = "CONNECT_REMOTE_RATE_LIMITED" AND ($read(429, { "retry-after": "60" }, {})).error.details.retry_after = "60"
        AND ($read(429, {}, {})).error.details == { status: 429 }
        AND ($read(503, {}, {})).error.code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($read(413, {}, {})).error.code = "CONNECT_REMOTE_REJECTED" AND ($read(413, {}, {})).error.details == { status: 413 }
        AND ($read(400, {}, { codeRetour: 20000 })).error.details == { status: 400, provider_code: "20000" };
};

-- test: chaque opération rend le corps entier et lit le refus par codeRetour
-- en tant que: runner
{
    LET $ok = { response: { status: 200, headers: {}, body: { codeRetour: 0, libelle: "TRA_MSG_00.000" } }, input: {}, language: "fr" };
    LET $ko = { response: { status: 200, headers: {}, body: { codeRetour: 20000, libelle: "Erreur d'essai" } }, input: {}, language: "fr" };
    RETURN array::all(fn::test_connector_chorus_pro().operations, |$o| fn::connect_declared_response($o, $ok).data.output == $ok.response.body
        AND fn::connect_declared_response($o, $ko).error.code = "CONNECT_REMOTE_REJECTED" AND fn::connect_declared_response($o, $ko).error.details == { status: 200, provider_code: "20000" });
};

-- test: contenus de fichier en Base64 (dépôt d'un PDF, dépôt d'un flux) : bornés par le corps d'une requête, jamais par la longueur d'un texte
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_chorus_pro().operations, |$o| $o.id = $id);
    LET $pdf = $op("invoice_pdf_deposit");
    LET $flow = $op("invoice_flow_deposit");
    LET $big = string::repeat("JVBERi0x", 50000);
    -- string::repeat rend 1 Mio au plus : la limite est composée de quatre blocs d'un million de caractères
    LET $million = string::repeat("JVBERi0x", 125000);
    LET $max = $million + $million + $million + $million;
    LET $flow_input = |$content: string| { fichier_flux: $content, nom_fichier: "facture-exemple.xml", syntaxe_flux: "IN_DP_E1_UBL_INVOICE" };
    RETURN $pdf.input.fields.fichier_facture.pipeline == [{ rule: "max_length", options: { max_length: 4000000 } }, { rule: "base64", options: { url_safe: false, require_padding: true } }]
        AND $flow.input.fields.fichier_flux.pipeline == $pdf.input.fields.fichier_facture.pipeline
        -- 400 000 caractères (un fichier de 300 000 octets) : acceptés et envoyés tels quels
        AND fn::connect_input_check({ fichier_facture: $big, nom_fichier: "facture-exemple.pdf" }, $pdf.input).valid
        AND fn::connect_declared_request($pdf, { input: { fichier_facture: $big, nom_fichier: "facture-exemple.pdf" }, config: {}, account: {}, language: "fr" }).body.json == { fichierFacture: $big, nomFichier: "facture-exemple.pdf" }
        AND fn::connect_input_check($flow_input($big), $flow.input).valid
        -- Limite : 4 000 000 de caractères acceptés, un bloc de plus refusé ; texte hors Base64 refusé
        AND fn::connect_input_check({ fichier_facture: $max }, $pdf.input).valid
        AND !fn::connect_input_check({ fichier_facture: $max + "JVBE" }, $pdf.input).valid
        AND !fn::connect_input_check({ fichier_facture: "pas du base64 !" }, $pdf.input).valid
        AND !fn::connect_input_check($flow_input("pas du base64 !"), $flow.input).valid;
};
