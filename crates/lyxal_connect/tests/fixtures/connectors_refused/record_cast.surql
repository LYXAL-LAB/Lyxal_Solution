-- Fichier de connecteur refusé : Conversion en enregistrement.
-- refus attendu : record_type

DEFINE FUNCTION OVERWRITE fn::connect_op_essai_v0_lire_request($p: object) -> object {
    LET $row = <record> $p.input.id;
    RETURN { method: "GET", path: ["items"], auth: "default" };
} COMMENT "essai lire : requête" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_essai_v0_lire_response($p: object) -> object {
    RETURN fn::result_ok({ output: $p.response.body });
} COMMENT "essai lire : réponse" PERMISSIONS FULL;
