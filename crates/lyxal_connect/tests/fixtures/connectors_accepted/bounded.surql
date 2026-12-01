-- Fichier de connecteur accepté : fermetures, plage littérale, tranche d'un tableau, appel non récursif (décision L32).

DEFINE FUNCTION OVERWRITE fn::connect_op_essai_v0_lire_request($p: object) -> object {
    -- Fermetures sur un tableau reçu, plage littérale, tranche d'un tableau, appel non récursif
    LET $noms = array::map($p.input.items, |$item: object, $rang| string::concat(<string> $rang, $item.nom));
    LET $fixes = (0..3).map(|$i| $i * 2);
    LET $premiers = $noms[0..$p.input.limit];
    LET $ou = $p.a || $p.b;
    RETURN { method: "GET", path: array::concat(["items"], $premiers, <array<string>> $fixes), auth: "default", record: fn::connect_op_essai_v0_lire_response({ response: { body: $ou } }) };
} COMMENT "essai lire : requête" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_essai_v0_lire_response($p: object) -> object {
    RETURN fn::result_ok({ output: $p.response.body });
} COMMENT "essai lire : réponse" PERMISSIONS FULL;
