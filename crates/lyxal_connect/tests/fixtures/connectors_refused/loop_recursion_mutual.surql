-- Fichier de connecteur refusé : Fonctions du connecteur qui s'appellent l'une l'autre (décision L32).
-- refus attendu : loop

DEFINE FUNCTION OVERWRITE fn::connect_op_essai_v0_lire_request($p: object) -> object {
    LET $chemin = fn::connect_op_essai_v0_pair($p.input.n);
    RETURN { method: "GET", path: ["items", <string> $chemin], auth: "default" };
} COMMENT "essai lire : requête" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_essai_v0_pair($n: int) -> bool {
    RETURN IF $n = 0 { true } ELSE { fn::connect_op_essai_v0_impair($n - 1) };
} COMMENT "essai : pair" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_essai_v0_impair($n: int) -> bool {
    RETURN IF $n = 0 { false } ELSE { fn::connect_op_essai_v0_pair($n - 1) };
} COMMENT "essai : impair" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_essai_v0_lire_response($p: object) -> object {
    RETURN fn::result_ok({ output: $p.response.body });
} COMMENT "essai lire : réponse" PERMISSIONS FULL;
