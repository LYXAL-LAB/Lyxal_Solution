-- Fichier de connecteur refusé : Fonction du connecteur qui s'appelle elle-même (décision L32).
-- refus attendu : loop

DEFINE FUNCTION OVERWRITE fn::connect_op_essai_v0_lire_request($p: object) -> object {
    IF $p.input.n > 0 {
        RETURN fn::connect_op_essai_v0_lire_request({ input: { n: $p.input.n - 1 } });
    };
    RETURN { method: "GET", path: ["items"], auth: "default" };
} COMMENT "essai lire : requête" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_essai_v0_lire_response($p: object) -> object {
    RETURN fn::result_ok({ output: $p.response.body });
} COMMENT "essai lire : réponse" PERMISSIONS FULL;
