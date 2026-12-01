-- Paquet refusé (voir lire.surql) : impair appelle pair, défini dans l'autre fichier.

DEFINE FUNCTION OVERWRITE fn::connect_op_essai_v0_impair($n: int) -> bool {
    RETURN IF $n = 0 { false } ELSE { fn::connect_op_essai_v0_pair($n - 1) };
} COMMENT "essai : impair" PERMISSIONS FULL;
