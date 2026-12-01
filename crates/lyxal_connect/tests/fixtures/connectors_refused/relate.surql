-- Fichier de connecteur refusé : Relation de graphe.
-- refus attendu : keyword

DEFINE FUNCTION OVERWRITE fn::connect_op_essai_v0_lire_request($p: object) -> object {
    LET $a = $p.a;
    LET $b = $p.b;
    RELATE $a->lien->$b;
    RETURN { method: "GET", path: ["items"], auth: "default" };
} COMMENT "essai lire : requête" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_essai_v0_lire_response($p: object) -> object {
    RETURN fn::result_ok({ output: $p.response.body });
} COMMENT "essai lire : réponse" PERMISSIONS FULL;
