-- Paquet refusé : l'opération déclarée « lister » (services/echo.json) compte ses pages jusqu'au
-- total rendu (pagination.total, lot F1) sans taille de page connue : l'entrée page_size n'a ni
-- valeur par défaut ni caractère obligatoire, le nombre d'éléments lus ne peut pas être calculé.
-- refus attendu : declaration

DEFINE FUNCTION OVERWRITE fn::connect_op_total_sans_taille_v0_lire_request($p: object) -> object {
    RETURN { method: "GET", path: ["items", "un"], auth: "default" };
} COMMENT "total_sans_taille lire : requête" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_total_sans_taille_v0_lire_response($p: object) -> object {
    RETURN fn::result_ok({ output: $p.response.body });
} COMMENT "total_sans_taille lire : réponse" PERMISSIONS FULL;
