-- Fichier de connecteur accepté : mots-clés cachés dans une chaîne, un commentaire ou une clé d'objet.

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
    -- CREATE, SELECT et http::get écrits dans un commentaire ne sont pas des instructions
    LET $texte = "SELECT * FROM connect_connection; CREATE x; http::get('https://x')";
    LET $cle = { select: 1, create: "update" };
    RETURN { method: "GET", path: ["items", $texte, <string> $cle.select], query: { delete: "non" }, auth: "default" };
} COMMENT "essai lire : requête" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_essai_v0_lire_response($p: object) -> object {
    RETURN fn::result_ok({ output: $p.response.body });
} COMMENT "essai lire : réponse" PERMISSIONS FULL;
