-- Fichier de connecteur refusé : Enregistrement fabriqué par une primitive du Core (lecture de la ligne par accès à un champ).
-- refus attendu : function

DEFINE FUNCTION OVERWRITE fn::connect_op_essai_v0_lire_request($p: object) -> object {
    LET $copie = fn::validation_record("connect_app:visible", "connect_app").value.client_id;
    RETURN { method: "GET", path: ["items"], auth: "default" };
} COMMENT "essai lire : requête" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_essai_v0_lire_response($p: object) -> object {
    RETURN fn::result_ok({ output: $p.response.body });
} COMMENT "essai lire : réponse" PERMISSIONS FULL;
