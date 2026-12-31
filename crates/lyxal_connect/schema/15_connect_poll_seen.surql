-- ============================================================================
-- TABLE  : connect_poll_seen
-- MODULE : lyxal_connect
-- RÔLE   : Éléments déjà vus par un abonnement d'interrogation (déduplication, décision L21)
-- ============================================================================
-- Une ligne par abonnement et par clé d'élément, premier passage compris (rien n'y est signalé,
-- mais tout y est noté) : autant de lignes que d'éléments, sans plafond qui en ferait oublier, et
-- la fiche de l'abonnement garde sa taille. Identifiant [clé de l'abonnement, clé de l'élément] :
-- lecture directe, aucun index à parcourir. Écrite par fn::connect_poll_commit dans la transaction
-- de la page ; seen_at rafraîchi une fois par jour au plus tant que le fournisseur rend encore
-- l'élément. Purge (fn::connect_purge_due) : élément plus rendu pendant 7 jours de passes réussies,
-- ou abonnement supprimé ; un abonnement à l'arrêt garde les siens. Aucune donnée de l'élément.

DEFINE TABLE OVERWRITE connect_poll_seen
    TYPE NORMAL
    SCHEMAFULL
    PERMISSIONS NONE
    COMMENT "Éléments déjà vus par les abonnements d'interrogation (déduplication)";

DEFINE FIELD OVERWRITE poll ON TABLE connect_poll_seen TYPE record<connect_poll_state> READONLY COMMENT "Abonnement d'interrogation";
DEFINE FIELD OVERWRITE seen_at ON TABLE connect_poll_seen TYPE datetime COMMENT "Dernière fois que le fournisseur a rendu l'élément (à un jour près)";

-- Purge par date (fn::connect_purge_due)
DEFINE INDEX OVERWRITE connect_poll_seen_at ON TABLE connect_poll_seen FIELDS seen_at;
