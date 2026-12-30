-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- TABLE  : calendar_import
-- MODULE : lyxal_calendar
-- RÔLE   : Suivi des fichiers importés
-- ============================================================================
-- Écrit par l'hôte à chaque lot, lu par la personne qui a remis le fichier. Jamais le fichier, son nom, un
-- titre ni un nom : des comptes, et le rang des 100 premiers éléments à signaler avec leur code. Effacé
-- après 30 jours.

DEFINE TABLE OVERWRITE calendar_import
    TYPE NORMAL
    SCHEMAFULL
    PERMISSIONS
        FOR select WHERE fn::calendar_can({ action: "access", tenant: tenant, owner: identity }) OR fn::calendar_can({ action: "worker" })
        FOR create, update, delete WHERE fn::calendar_can({ action: "worker" })
    COMMENT "Suivi des fichiers importés";

DEFINE FIELD OVERWRITE tenant ON TABLE calendar_import
    TYPE record<auth_organization>
    REFERENCE ON DELETE CASCADE
    READONLY
    COMMENT "Organisation";

DEFINE FIELD OVERWRITE identity ON TABLE calendar_import
    TYPE record<auth_identity>
    REFERENCE ON DELETE CASCADE
    READONLY
    COMMENT "Personne qui a remis le fichier";

DEFINE FIELD OVERWRITE calendar ON TABLE calendar_import
    TYPE string
    READONLY
    COMMENT "Clé d'adresse de l'agenda chez cette personne";

DEFINE FIELD OVERWRITE state ON TABLE calendar_import
    TYPE string
    DEFAULT "running"
    ASSERT $value IN ["running", "done", "interrupted", "failed"]
    COMMENT "En cours ; fini ; interrompu (hôte arrêté, base ou clés indisponibles : remettre le fichier suffit) ; en échec (voir error)";

DEFINE FIELD OVERWRITE running_for ON TABLE calendar_import
    TYPE option<string>
    VALUE IF $this.state = "running" { <string> $this.identity } ELSE { NONE }
    COMMENT "Personne d'un import en cours : un seul à la fois, par l'index unique";

DEFINE FIELD OVERWRITE error ON TABLE calendar_import
    TYPE option<string>
    COMMENT "Code de l'arrêt : fichier refusé, limite ou quota atteint, droit retiré";

DEFINE FIELD OVERWRITE size ON TABLE calendar_import
    TYPE int
    READONLY
    ASSERT $value >= 1
    COMMENT "Taille du fichier, en octets";

DEFINE FIELD OVERWRITE options ON TABLE calendar_import
    TYPE object
    READONLY
    COMMENT "Choix de la personne";

DEFINE FIELD OVERWRITE options.on_duplicate ON TABLE calendar_import
    TYPE string
    ASSERT $value IN ["skip", "replace"]
    COMMENT "Élément déjà là, au texte différent : garder l'existant, ou le remplacer";

DEFINE FIELD OVERWRITE options.elsewhere ON TABLE calendar_import
    TYPE string
    ASSERT $value IN ["skip", "import"]
    COMMENT "Élément déjà dans un autre agenda du même propriétaire : ignoré, ou importé si ce n'est pas une réunion";

DEFINE FIELD OVERWRITE total ON TABLE calendar_import
    TYPE int
    DEFAULT 0
    ASSERT $value >= 0
    COMMENT "Éléments du fichier";

DEFINE FIELD OVERWRITE counts ON TABLE calendar_import
    TYPE object
    DEFAULT { created: 0, replaced: 0, unchanged: 0, skipped: 0, elsewhere: 0, refused: 0 }
    COMMENT "Éléments traités, par issue";

DEFINE FIELD OVERWRITE counts.* ON TABLE calendar_import
    TYPE int
    ASSERT $value >= 0;

DEFINE FIELD OVERWRITE issues ON TABLE calendar_import
    TYPE array<object>
    DEFAULT []
    ASSERT array::len($value) <= 100
    COMMENT "Premiers éléments à signaler";

DEFINE FIELD OVERWRITE issues.*.rank ON TABLE calendar_import
    TYPE int
    ASSERT $value >= 1
    COMMENT "Place dans le fichier, à partir de 1";

DEFINE FIELD OVERWRITE issues.*.code ON TABLE calendar_import
    TYPE string
    COMMENT "Code d'erreur du module";

DEFINE FIELD OVERWRITE heartbeat_at ON TABLE calendar_import
    TYPE datetime
    DEFAULT time::now()
    COMMENT "Dernier signe de vie : au-delà de 2 minutes, un import en cours est interrompu";

DEFINE FIELD OVERWRITE created_at ON TABLE calendar_import
    TYPE datetime
    DEFAULT time::now()
    READONLY
    COMMENT "Début";

DEFINE FIELD OVERWRITE finished_at ON TABLE calendar_import
    TYPE option<datetime>
    VALUE IF $this.state = "running" { NONE } ELSE { $value ?? time::now() }
    COMMENT "Fin";

DEFINE INDEX OVERWRITE calendar_import_running ON TABLE calendar_import FIELDS running_for UNIQUE;
DEFINE INDEX OVERWRITE calendar_import_heartbeat ON TABLE calendar_import FIELDS state, heartbeat_at;
DEFINE INDEX OVERWRITE calendar_import_created ON TABLE calendar_import FIELDS created_at;
