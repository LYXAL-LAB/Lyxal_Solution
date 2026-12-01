-- Fichier de connecteur refusé : Plage non littérale parcourue (décision L32).
-- refus attendu : loop

DEFINE FUNCTION OVERWRITE fn::connect_op_essai_v0_lire_request($p: object) -> object {
    LET $pages = (0..$p.input.count).map(|$i| $i * 2);
    RETURN { method: "GET", path: ["items"], auth: "default" };
} COMMENT "essai lire : requête" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_essai_v0_lire_response($p: object) -> object {
    RETURN fn::result_ok({ output: $p.response.body });
} COMMENT "essai lire : réponse" PERMISSIONS FULL;
