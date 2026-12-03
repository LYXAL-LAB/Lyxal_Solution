-- ============================================================================
-- TABLE  : connect_usage_batch
-- MODULE : lyxal_connect
-- RÔLE   : Lots de compteurs déjà ajoutés (écriture rejouable sans double compte)
-- ============================================================================
-- Plan §5.6 bis (PR A6). Chaque lot écrit par fn::connect_usage_flush porte un identifiant tiré
-- par le nœud (UUID v7) et gardé tant que la base n'a pas confirmé le lot. La fonction inscrit
-- l'identifiant ici dans la même transaction que les ajouts aux compteurs : un lot renvoyé après
-- une réponse perdue (écriture faite, réponse jamais reçue) est reconnu et n'ajoute rien. Une
-- ligne par lot, sans contenu ; purgée après 7 jours par fn::connect_purge_due (un nœud réessaie
-- un lot chaque minute : un lot non confirmé plus de 7 jours, base injoignable, est perdu avec la
-- mémoire du nœud bien avant). Aucun accès d'un utilisateur : session système seulement.

DEFINE TABLE OVERWRITE connect_usage_batch
    TYPE NORMAL
    SCHEMAFULL
    PERMISSIONS NONE
    COMMENT "Lots de compteurs d'utilisation déjà ajoutés (déduplication des réécritures, 7 jours)";

DEFINE FIELD OVERWRITE at ON TABLE connect_usage_batch TYPE datetime READONLY COMMENT "Écriture du lot";
DEFINE FIELD OVERWRITE items ON TABLE connect_usage_batch TYPE int READONLY ASSERT $value >= 0 COMMENT "Cumuls du lot";

-- Purge par date (fn::connect_purge_due)
DEFINE INDEX OVERWRITE connect_usage_batch_at ON TABLE connect_usage_batch FIELDS at;
