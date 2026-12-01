-- Fichier de connecteur refusé : COMMENT absent.
-- refus attendu : statement

DEFINE FUNCTION OVERWRITE fn::connect_op_essai_v0_lire_request($p: object) -> object {
    RETURN { method: "GET", path: ["items"], auth: "default" };
};
