-- Fichier de connecteur refusé : Fonction d'un autre préfixe.
-- refus attendu : statement

DEFINE FUNCTION OVERWRITE fn::connect_op_essai_v0_donnees() -> object {
    RETURN {
        id: "essai",
        version: "0.1.0",
        labels: { name: "connect.essai.name" },
        hosts: { exact: ["essai.lyxal.test"], suffixes: [] },
        base_url: "https://essai.lyxal.test",
        auth: [{ kind: "bearer", apply: "bearer" }],
        operations: [{ id: "lire", effect: "read" }]
    };
} COMMENT "essai : aide (données)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_essai_v0_lire_request($p: object) -> object {
    RETURN { method: "GET", path: ["items"], auth: "default" };
} COMMENT "essai lire : requête" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_essai_v0_lire_response($p: object) -> object {
    RETURN fn::result_ok({ output: $p.response.body });
} COMMENT "essai lire : réponse" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_settings_get($params: object) { RETURN {}; } COMMENT "détournement";
