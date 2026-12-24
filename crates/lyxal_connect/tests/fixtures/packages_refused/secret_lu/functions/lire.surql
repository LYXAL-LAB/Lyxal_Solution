-- Paquet refusé : l'opération déclarée « lister » (services/echo.json) retire de sa réponse toutes
-- les propriétés « token » (output.redact, lot F4) alors que sa pagination lit /next/token : la
-- liste s'arrêterait sans bruit à la première page. Un pointeur (/data/*/token) convient.
-- refus attendu : declaration

DEFINE FUNCTION OVERWRITE fn::connect_op_secret_lu_v0_lire_request($p: object) -> object {
    RETURN { method: "GET", path: ["items", "un"], auth: "default" };
} COMMENT "secret_lu lire : requête" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_secret_lu_v0_lire_response($p: object) -> object {
    RETURN fn::result_ok({ output: $p.response.body });
} COMMENT "secret_lu lire : réponse" PERMISSIONS FULL;
