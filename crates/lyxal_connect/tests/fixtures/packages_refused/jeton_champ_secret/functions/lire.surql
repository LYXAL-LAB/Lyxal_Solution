-- Paquet refusé : le moyen oauth2_client_credentials (connector.json) ajoute à sa demande de jeton
-- un champ de formulaire tiré du secret client (token_params, lot CM3). La source d'un champ
-- supplémentaire est de liste fermée (client_id, l'identifiant du client de l'application) : un
-- secret ou une valeur libre n'y passe jamais.
-- refus attendu : declaration

DEFINE FUNCTION OVERWRITE fn::connect_op_jeton_champ_secret_v0_lire_request($p: object) -> object {
    RETURN { method: "GET", path: ["items", "un"], auth: "default" };
} COMMENT "jeton_champ_secret lire : requête" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_jeton_champ_secret_v0_lire_response($p: object) -> object {
    RETURN fn::result_ok({ output: $p.response.body });
} COMMENT "jeton_champ_secret lire : réponse" PERMISSIONS FULL;
