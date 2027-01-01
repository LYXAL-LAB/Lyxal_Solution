-- lyxal-test: assertions
-- Connecteur docuseal (lot P14) : lectures des signataires sans lien de signature, signataires qui ont terminé.
-- connecteurs: docuseal
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : aucun lien de signature rendu, aucune signature automatique demandée, envois sensibles décrits en écriture
-- en tant que: runner
{
    LET $pkg = fn::test_connector_docuseal();
    LET $ops = $pkg.operations;
    RETURN $pkg.header.auth.kind == ["api_key_header"]
        AND array::all(array::filter($ops, |$o| !$o.functions.response), |$o| "slug" IN ($o.output.redact ?? []) OR $o.id IN ["submission_archive", "template_archive", "template_update"])
        AND array::all(array::filter($ops, |$o| string::starts_with($o.id, "submission_create")), |$o| "embed_src" IN $o.output.redact AND "values" IN $o.output.redact)
        AND !string::contains(<string> $ops.input, " completed:") AND !string::contains(<string> $ops.input, "shared_link") AND !string::contains(<string> $ops.input, "slug");
};

-- test: signataire : lien de signature et adresses de fichiers retirés, réponses gardées, signature et pièces jointes dites retenues
-- en tant que: runner
{
    LET $row = { id: 31, slug: "lien-exemple", embed_src: "https://docuseal.eu/s/lien-exemple", email: "personne@exemple.test", documents: [{ name: "contrat", url: "https://docuseal.eu/file/a/contrat.pdf" }],
        values: [{ field: "Site", value: "https://exemple.test" }, { field: "Signature", value: "https://cdn.DocuSeal.eu/file/a/signature.png" }, { field: "Pièces", value: ["a", "https://docuseal.com/file/b.pdf"] }, { field: "Montant", value: 12 }, { field: "Vide", value: NULL }] };
    RETURN fn::connect_op_docuseal_v0_submitter($row) == { id: 31, email: "personne@exemple.test", document_names: ["contrat"], values: [{ field: "Site", value: "https://exemple.test" }, { field: "Signature", value_withheld: true }, { field: "Pièces", value_withheld: true }, { field: "Montant", value: 12 }, { field: "Vide", value: NULL }] }
        AND fn::connect_op_docuseal_v0_submitter({ id: 1 }) == { id: 1, document_names: [], values: [] }
        AND fn::connect_op_docuseal_v0_withheld("https://docuseal.eu/file/a") AND fn::connect_op_docuseal_v0_withheld(["x", "https://docuseal.eu/file/a"])
        AND array::all([NONE, NULL, "docuseal", "https://exemple.test", 3, true, []], |$v: any| !fn::connect_op_docuseal_v0_withheld($v));
};

-- test: submitter_get et submitter_list : requêtes, réponse illisible refusée
-- en tant que: runner
{
    LET $list = |$body: any, $page: any| fn::connect_op_docuseal_v0_submitter_list_response({ response: { status: 200, headers: {}, body: $body }, input: { limit: 2 }, page: $page, language: "fr" });
    RETURN fn::connect_op_docuseal_v0_submitter_get_request({ input: { submitter_id: 31 } }) == { method: "GET", path: ["submitters", "31"], auth: "default" }
        AND (fn::connect_op_docuseal_v0_submitter_get_response({ response: { status: 200, headers: {}, body: [] }, language: "fr" })).error.code = "CONNECT_RESPONSE_INVALID"
        AND (fn::connect_op_docuseal_v0_submitter_get_response({ response: { status: 401, headers: {}, body: {} }, language: "fr" })).error.code = "CONNECT_REMOTE_AUTH_FAILED"
        AND (fn::connect_op_docuseal_v0_submitter_list_request({ input: { submission_id: 12, limit: 2 }, page: { after: "31" } })).query == { submission_id: "12", limit: "2", after: "31" }
        AND ($list({ data: [{ id: 31 }], pagination: { next: 31 } }, NONE)).data.next == { after: "31" }
        AND ($list({ data: [], pagination: { next: NULL } }, { after: "31" })).data == { output: { submitters: [] } }
        AND array::all([{}, { data: [1] }, { data: NULL }], |$b: any| ($list($b, NONE)).error.code = "CONNECT_RESPONSE_INVALID");
};

-- test: page : suite, fin, et même page rendue de nouveau refusée
-- en tant que: runner
{
    LET $page = |$pagination: any, $data: array, $asked: any| fn::connect_op_docuseal_v0_page({ response: { status: 200, body: { data: $data, pagination: $pagination } }, page: $asked, language: "fr" }, { rows: [] }, { top: "t" });
    RETURN ($page({ next: 30 }, [1], NONE)).data == { output: { rows: [] }, next: { top: "t", after: "30" } }
        AND array::all([NONE, NULL, {}, { next: NULL }], |$p: any| ($page($p, [1], NONE)).data == { output: { rows: [] } })
        AND ($page({ next: 30 }, [], NONE)).data == { output: { rows: [] } }
        AND ($page({ next: 30 }, [1], { after: "30" })).error.code = "CONNECT_RESPONSE_INVALID" AND ($page({ next: "a" }, [1], NONE)).error.code = "CONNECT_RESPONSE_INVALID";
};

-- test: submitter_changes : relecture une minute avant le curseur, plus grande date gardée d'une page à l'autre, premier passage sans rien signaler
-- en tant que: runner
{
    LET $read = |$rows: any, $cursor: any, $page: any, $next: any| fn::connect_op_docuseal_v0_submitter_changes_response({ response: { status: 200, headers: {}, body: { data: $rows, pagination: { next: $next } } }, input: { cursor: $cursor }, page: $page, language: "fr" });
    LET $row = |$id: int, $at: any| { id: $id, submission_id: 12, completed_at: $at, email: "personne@exemple.test", slug: "lien-exemple", template: NULL };
    LET $first = fn::connect_op_docuseal_v0_submitter_changes_request({ input: {} });
    LET $one = $read([$row(31, "2026-12-30T10:12:47.579Z")], "2026-12-30T10:00:00.000Z", NONE, 31);
    LET $two = $read([$row(30, "2026-12-30T10:05:00Z")], "2026-12-30T10:00:00.000Z", $one.data.next, NULL);
    RETURN (fn::connect_op_docuseal_v0_submitter_changes_request({ input: { cursor: "2026-12-30T10:00:00.000Z" }, page: { after: "31" } })).query == { completed_after: "2026-12-30T09:59:00Z", limit: "100", after: "31" }
        AND fn::validation_iso8601($first.query.completed_after, true).valid AND $first.query.after IS NONE
        AND $one.data.next == { after: "31", top: "2026-12-30T10:12:47.579Z" } AND $one.data.output.cursor IS NONE AND $one.data.output.items.key == ["31"]
        AND $two.data.output.cursor = "2026-12-30T10:12:47.579Z" AND $two.data.next IS NONE AND $two.data.output.items[0].data.template_id IS NULL
        AND !string::contains(<string> [$one, $two], "exemple")
        AND ($read([$row(31, "2026-12-30T10:12:47.579Z")], NONE, NONE, NULL)).data == { output: { items: [], cursor: "2026-12-30T10:12:47.579Z" } }
        AND fn::validation_iso8601(($read([], NONE, NONE, NULL)).data.output.cursor, true).valid
        AND ($read([], "2026-12-30T10:00:00.000Z", NONE, NULL)).data.output == { items: [], cursor: "2026-12-30T10:00:00.000Z" }
        AND array::all([{}, [$row(31, NULL)], [$row(31, " 2026-12-30T10:12:47Z")], [{ id: "a", submission_id: 1, completed_at: "2026-12-30T10:12:47Z" }]], |$r: any| ($read($r, "2026-12-30T10:00:00.000Z", NONE, NULL)).error.code = "CONNECT_RESPONSE_INVALID");
};

-- test: erreurs : débit dépassé avec et sans attente, identifiants refusés, panne, autre refus ; jamais le texte du service
-- en tant que: runner
{
    LET $read = |$status: int, $headers: object, $body: any| {
        LET $result = fn::connect_op_docuseal_v0_error({ response: { status: $status, headers: $headers, body: $body }, language: "fr" });
        RETURN { code: $result.error.code, details: $result.error.details };
    };
    RETURN $read(401, {}, {}) == { code: "CONNECT_REMOTE_AUTH_FAILED", details: { status: 401 } }
        AND $read(429, { "retry-after": "60" }, {}) == { code: "CONNECT_REMOTE_RATE_LIMITED", details: { status: 429, retry_after: "60" } }
        AND array::all([{}, { "retry-after": "" }, { "retry-after": "1234567890123" }], |$h| $read(429, $h, {}) == { code: "CONNECT_REMOTE_RATE_LIMITED", details: { status: 429 } })
        AND array::all([500, 502, 503], |$s| $read($s, {}, NONE) == { code: "CONNECT_REMOTE_UNAVAILABLE", details: { status: $s } })
        AND array::all([400, 403, 404, 422], |$s| $read($s, {}, { detail_text: "texte du service" }) == { code: "CONNECT_REMOTE_REJECTED", details: { status: $s } })
        AND fn::connect_op_docuseal_v0_error({ response: { status: 404, headers: {}, body: {} } }) == fn::connect_op_docuseal_v0_error({ response: { status: 404, headers: {}, body: {} }, language: "fr" });
};

-- test: dates : fuseau ramené en UTC, fraction, espace et texte refusés
-- en tant que: runner
{
    RETURN fn::connect_op_docuseal_v0_date("2026-12-30T10:00:00Z") = "2026-12-30T10:00:00.000Z"
        AND fn::connect_op_docuseal_v0_date("2027-01-01T00:30:00+02:00") = "2026-12-31T22:30:00.000Z" AND fn::connect_op_docuseal_v0_date("2026-12-31T20:30:00-05:00") = "2027-01-01T01:30:00.000Z"
        AND fn::connect_op_docuseal_v0_date("2017-08-01T19:15:54.256+02:00") = "2017-08-01T17:15:54.256Z"
        AND array::all([NONE, NULL, "", " ", "hier", 1798624800, "2026-13-01T00:00:00Z", "2026-02-30T00:00:00Z", " 2026-12-30T10:00:00Z", "2026-12-30T10:00:00Z ", "2026-12-30T10:00:00Z\n"], |$d| fn::connect_op_docuseal_v0_date($d) IS NONE);
};
