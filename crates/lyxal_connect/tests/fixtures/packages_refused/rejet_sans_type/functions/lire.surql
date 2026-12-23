-- Paquet refusé : l'opération déclarée « fermer » (services/echo.json) lit le membre rendu d'une
-- union GraphQL (errors.rejection, lot F2) alors que son document ne sélectionne pas
-- __typename : aucun rejet typé ne serait reconnu, un rejet passerait pour une réponse illisible.
-- refus attendu : declaration

DEFINE FUNCTION OVERWRITE fn::connect_op_rejet_sans_type_v0_lire_request($p: object) -> object {
    RETURN { method: "GET", path: ["items", "un"], auth: "default" };
} COMMENT "rejet_sans_type lire : requête" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_rejet_sans_type_v0_lire_response($p: object) -> object {
    RETURN fn::result_ok({ output: $p.response.body });
} COMMENT "rejet_sans_type lire : réponse" PERMISSIONS FULL;
