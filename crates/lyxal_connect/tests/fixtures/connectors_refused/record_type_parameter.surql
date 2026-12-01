-- Fichier de connecteur refusé : Paramètre typé enregistrement (conversion d'une chaîne en enregistrement).
-- refus attendu : record_type

DEFINE FUNCTION OVERWRITE fn::connect_op_essai_v0_lire_request($p: record<connect_app>) -> object {
    RETURN { method: "GET", path: [$p.client_id], auth: "default" };
} COMMENT "essai lire : requête" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_essai_v0_lire_response($p: object) -> object {
    RETURN fn::result_ok({ output: $p.response.body });
} COMMENT "essai lire : réponse" PERMISSIONS FULL;
