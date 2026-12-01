-- Fichier de connecteur refusé : Fonction d'un autre préfixe.
-- refus attendu : statement

DEFINE FUNCTION OVERWRITE fn::connect_op_essai_v0_lire_request($p: object) -> object {
    RETURN { method: "GET", path: ["items"], auth: "default" };
} COMMENT "essai lire : requête" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_essai_v0_lire_response($p: object) -> object {
    RETURN fn::result_ok({ output: $p.response.body });
} COMMENT "essai lire : réponse" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_settings_get($params: object) { RETURN {}; } COMMENT "détournement";
