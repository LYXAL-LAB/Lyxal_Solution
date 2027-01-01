-- Fonctions propres du connecteur sage_active (CONNECTORS.md §8), trois opérations :
--
--   * user_whoami : essai et « qui suis-je ». L'autorisation est donnée par une personne, qui peut
--     avoir accès à plusieurs entreprises : le compte extérieur est cette personne (userProfile) ;
--     l'entreprise de chaque appel se choisit par l'entrée organization_id.
--   * record_changes : déclencheur par interrogation des fiches et documents nouveaux ou modifiés.
--     La documentation de Sage Active ne décrit aucune alerte (webhook).
--   * sales_document_email : envoi d'un document par courriel. Sage l'offre comme une requête
--     GraphQL (query) alors qu'elle a un effet ; un corps déclaré n'admet une query que pour une
--     lecture. L'opération garde l'effet write, et sa requête est donc construite ici.
--
-- Documentation du fournisseur : https://developer.sage.com/active/ (« User profile », « Paging »,
-- « Filtering », « Sorting », « Errors »).
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- Aide : erreurs
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_sage_active_v0_error($p: object) -> object {
    LET $language = $p.language ?? "fr";
    LET $status = $p.response.status;
    LET $listed = IF type::is_object($p.response.body) { $p.response.body.errors } ELSE { NONE };
    LET $code = IF type::is_array($listed) AND array::len($listed) > 0 AND type::is_object($listed[0]) { $listed[0].extensions.code } ELSE { NONE };
    LET $details = IF fn::validation_required_string($code, 1, 64).valid { { status: $status, provider_code: $code } } ELSE { { status: $status } };
    IF $status = 429 {
        LET $wait = $p.response.headers["retry-after"];
        RETURN fn::error_result("CONNECT_REMOTE_RATE_LIMITED", $language, IF fn::validation_required_string($wait, 1, 12).valid { object::extend($details, { retry_after: $wait }) } ELSE { $details });
    };
    IF $status = 401 { RETURN fn::error_result("CONNECT_REMOTE_AUTH_FAILED", $language, $details); };
    IF $status >= 500 { RETURN fn::error_result("CONNECT_REMOTE_UNAVAILABLE", $language, $details); };
    RETURN fn::error_result("CONNECT_REMOTE_REJECTED", $language, $details);
} COMMENT "Sage Active : erreur d'une réponse (débit en 429 avec l'attente de Retry-After, jeton refusé, indisponibilité, autre refus ou errors d'un 200 ; code du fournisseur extensions.code, jamais son texte)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_sage_active_v0_refused($p: object) -> bool {
    RETURN $p.response.status != 200 OR (type::is_array($p.response.body.errors) AND array::len($p.response.body.errors) > 0);
} COMMENT "Sage Active : vrai quand la réponse GraphQL est un refus (statut autre que 200, ou liste errors remplie)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- user_whoami : essai et « qui suis-je »
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_sage_active_v0_user_whoami_response($p: object) -> object {
    IF fn::connect_op_sage_active_v0_refused($p) { RETURN fn::connect_op_sage_active_v0_error($p); };
    LET $who = $p.response.body.data.userProfile;
    LET $id = fn::validation_required_string($who.id, 1, 128);
    IF !$id.valid { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 }); };
    LET $name = fn::validation_required_string($who.fullName, 1, 200);
    RETURN fn::result_ok({ output: { account_id: $id.value, account_label: IF $name.valid { $name.value } ELSE { $id.value } } });
} COMMENT "Sage Active userProfile : lit la réponse (identifiant de la personne, texte de 1 à 128 caractères ; libellé : son nom, sinon son identifiant ; jamais son adresse électronique)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- record_changes : fiches et documents nouveaux ou modifiés (déclencheur records_polled)
-- ----------------------------------------------------------------------------
-- Chaque ressource porte modificationDate. Curseur : plus grande date vue, à la seconde (UTC).
-- Premier passage : la fiche modifiée le plus récemment, que le moteur note sans la signaler ;
-- curseur = sa date, sinon l'heure de la passe. Passes suivantes : pages de 100 depuis le curseur
-- (borne comprise) tant que pageInfo.hasNextPage est vrai ; la clé (identifiant et date de
-- modification) écarte ce qui a déjà été vu. Résumé sans nom, adresse ni montant : la fiche se
-- relit par son opération _get. Le nom de la ressource vient d'une liste fermée de l'entrée.

DEFINE FUNCTION OVERWRITE fn::connect_op_sage_active_v0_record_changes_request($p: object) -> object {
    LET $resource = $p.input.resource;
    LET $fields = "{ edges { node { id creationDate modificationDate } } pageInfo { hasNextPage endCursor } } }";
    LET $body = IF $p.input.cursor IS NONE {
        {
            query: "query LyxalRecordChanges { " + $resource + "(order: { modificationDate: DESC }, first: 1) " + $fields,
            variables: {},
            operationName: "LyxalRecordChanges"
        }
    } ELSE {
        {
            query: "query LyxalRecordChanges($since: DateTime!, $after: String) { " + $resource + "(where: { modificationDate: { gte: $since } }, order: { modificationDate: ASC }, first: 100, after: $after) " + $fields,
            variables: IF $p.page.after IS NONE { { since: $p.input.cursor } } ELSE { { since: $p.input.cursor, after: $p.page.after } },
            operationName: "LyxalRecordChanges"
        }
    };
    RETURN {
        method: "POST",
        path: ["graphql"],
        headers: { "x-organizationid": $p.input.organization_id },
        body: { json: $body },
        auth: "default"
    };
} COMMENT "Sage Active {ressource} : construit la requête ({ input : organization_id, resource, cursor (plus grande modificationDate déjà vue ; absent : premier passage) ; page : { after, top } })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_sage_active_v0_record_changes_response($p: object) -> object {
    IF fn::connect_op_sage_active_v0_refused($p) { RETURN fn::connect_op_sage_active_v0_error($p); };
    LET $resource = $p.input.resource;
    LET $found = $p.response.body.data[$resource];
    LET $rows = $found.edges;
    IF !type::is_array($rows) OR !array::all($rows, |$e| fn::validation_required_string($e.node.id, 1, 128).valid AND fn::validation_iso8601($e.node.modificationDate, true).valid AND string::trim($e.node.modificationDate) = $e.node.modificationDate) {
        RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 });
    };
    LET $items = array::map($rows, |$e| {
        key: $e.node.id + "|" + $e.node.modificationDate,
        at: $e.node.modificationDate,
        type: $resource,
        data: IF fn::validation_iso8601($e.node.creationDate, true).valid AND string::trim($e.node.creationDate) = $e.node.creationDate {
            { id: $e.node.id, resource: $resource, created_at: $e.node.creationDate, updated_at: $e.node.modificationDate }
        } ELSE {
            { id: $e.node.id, resource: $resource, updated_at: $e.node.modificationDate }
        }
    });
    LET $stamps = array::concat(
        array::map($rows, |$e| <datetime> $e.node.modificationDate),
        array::map(array::filter([$p.page.top, $p.input.cursor], |$v| type::is_string($v)), |$v| <datetime> $v)
    );
    LET $top = time::format(IF array::is_empty($stamps) { time::now() } ELSE { array::max($stamps) }, "%Y-%m-%dT%H:%M:%SZ");
    LET $next = fn::validation_required_string($found.pageInfo.endCursor, 1, 4096);
    IF $p.input.cursor IS NOT NONE AND !array::is_empty($rows) AND $found.pageInfo.hasNextPage = true {
        IF !$next.valid { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 }); };
        RETURN fn::result_ok({ output: { items: $items }, next: { after: $next.value, top: $top } });
    };
    RETURN fn::result_ok({ output: { items: $items, cursor: $top } });
} COMMENT "Sage Active {ressource} : lit la réponse (edges : clé = identifiant et date de modification, type = ressource, résumé sans nom ni montant ; curseur = plus grande modificationDate à la seconde, sur la dernière page ; page suivante par pageInfo.endCursor)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- sales_document_email : envoi d'un document de vente par courriel
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_sage_active_v0_sales_document_email_request($p: object) -> object {
    LET $sent = [
        ["type", $p.input.type],
        ["id", $p.input.id],
        ["emailFrom", $p.input.email_from],
        ["emailTo", $p.input.email_to],
        ["emailCc", $p.input.email_cc],
        ["emailBcc", $p.input.email_bcc],
        ["sendEmailCopy", $p.input.send_email_copy],
        ["emailSubject", $p.input.email_subject],
        ["emailMessage", $p.input.email_message],
        ["numberOfCopies", $p.input.number_of_copies]
    ];
    RETURN {
        method: "POST",
        path: ["graphql"],
        headers: { "x-organizationid": $p.input.organization_id },
        body: {
            json: {
                query: "query LyxalSalesDocumentEmail($input: DocumentPdfEmailGLDtoInput!) {\n  documentPdfEmail(input: $input) {\n    type\n    id\n  }\n}",
                variables: { input: object::from_entries(array::filter($sent, |$x| $x[1] IS NOT NONE)) },
                operationName: "LyxalSalesDocumentEmail"
            }
        },
        auth: "default"
    };
} COMMENT "Sage Active documentPdfEmail : construit la requête ({ input : organization_id, type, id, email_from, email_to, email_cc, email_bcc, send_email_copy, email_subject, email_message, number_of_copies }, les entrées absentes ne sont pas envoyées)" PERMISSIONS FULL;
