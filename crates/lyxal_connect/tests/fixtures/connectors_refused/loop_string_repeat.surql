-- Fichier de connecteur refusé : Chaîne répétée un nombre non littéral de fois (décision L32).
-- refus attendu : loop

DEFINE FUNCTION OVERWRITE fn::connect_op_essai_v0_lire_request($p: object) -> object {
    LET $texte = string::repeat("x", $p.input.count);
    RETURN { method: "GET", path: ["items"], auth: "default" };
} COMMENT "essai lire : requête" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_essai_v0_lire_response($p: object) -> object {
    RETURN fn::result_ok({ output: $p.response.body });
} COMMENT "essai lire : réponse" PERMISSIONS FULL;
