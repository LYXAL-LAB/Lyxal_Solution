-- ============================================================================
-- FONCTIONS : droits, appelant, visibilité, aides communes
-- MODULE    : lyxal_connect
-- ============================================================================
-- Contrôle unique des droits, utilisé par les PERMISSIONS des tables et par les fonctions
-- publiques. Session système de l'hôte : tout (fn::auth_session_valid). Les fonctions des
-- connecteurs (fn::connect_op_*) n'appellent aucune de ces fonctions (liste blanche, §7.5).

-- ----------------------------------------------------------------------------
-- fn::connect_can
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_can($params: object) -> bool {
    LET $check = fn::auth_session_valid({});
    IF $check.system { RETURN true; };
    IF !$check.valid OR !type::is_string($params.action) { RETURN false; };
    LET $installation = { installation: "connect.installation.manage", publish: "connect.definition.publish", worker: "connect.worker" }[$params.action];
    IF $installation IS NOT NONE { RETURN fn::auth_has_permission({ permission: $installation }); };
    LET $permission = {
        catalog_read: "connect.catalog.read",
        connection_read: "connect.connection.read",
        connection_create: "connect.connection.create",
        connection_use: "connect.connection.use",
        connection_manage: "connect.connection.manage",
        app_manage: "connect.app.manage",
        webhook_manage: "connect.webhook.manage",
        audit: "connect.audit.read",
        settings: "connect.settings.manage"
    }[$params.action];
    IF $permission IS NONE { RETURN false; };
    IF $params.tenant IS NONE {
        -- Portée de l'installation : applications, journal, réglages et webhooks d'application de l'installation
        IF $params.action IN ["app_manage", "audit", "settings", "webhook_manage"] { RETURN fn::auth_has_permission({ permission: "connect.installation.manage" }); };
        -- Catalogue (commun à l'installation) : lu dans l'organisation active de la session
        IF $params.action = "catalog_read" {
            LET $organization = (SELECT VALUE organization FROM ONLY $auth);
            RETURN $organization IS NOT NONE AND fn::auth_has_permission({ permission: $permission, tenant: $organization });
        };
        RETURN false;
    };
    RETURN fn::auth_has_permission({ permission: $permission, tenant: $params.tenant });
} COMMENT "Vrai si l'appelant peut effectuer l'action ({ action, tenant }) : installation (connect.installation.manage), publish (connect.definition.publish), worker (connect.worker) ; catalog_read, connection_read, connection_create, connection_use, connection_manage, app_manage, webhook_manage, audit, settings dans l'organisation tenant ; sans tenant : app_manage, audit, settings et webhook_manage de l'installation (connect.installation.manage), catalog_read dans l'organisation active. Session système : tout. Jamais d'erreur";

-- ----------------------------------------------------------------------------
-- fn::connect_caller (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_caller() -> object {
    LET $context = fn::auth_context({});
    IF !$context.ok {
        RETURN { valid: false, system: false, identity: NONE, application: NONE, session: NONE, organization: NONE, actor: "unknown" };
    };
    LET $c = $context.data;
    RETURN {
        valid: true,
        system: $c.system,
        identity: $c.identity,
        application: $c.application,
        session: $c.session,
        organization: $c.organization,
        actor: IF $c.system { "system" } ELSE IF $c.identity IS NOT NONE { <string> $c.identity } ELSE IF $c.application IS NOT NONE { <string> $c.application } ELSE { "unknown" }
    };
} COMMENT "Interne : appelant { valid, system, identity, application, session, organization, actor } d'après le contrat public fn::auth_context ; actor : system, identité ou application (texte), sinon unknown";

-- ----------------------------------------------------------------------------
-- fn::connect_roles (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_roles($identity: option<record<auth_identity>>, $tenant: option<record<auth_organization>>) -> array<string> {
    IF $identity IS NONE OR $tenant IS NONE { RETURN []; };
    LET $membership = (SELECT VALUE id FROM auth_member_of WHERE in = $identity AND out = $tenant AND state = "active" LIMIT 1)[0];
    IF $membership IS NONE { RETURN []; };
    RETURN array::distinct(SELECT VALUE record::id(out) FROM auth_has_role WHERE in = $membership);
} COMMENT "Interne : codes des rôles d'organisation d'une identité dans une organisation (adhésion active seulement), [] sinon";

-- ----------------------------------------------------------------------------
-- fn::connect_visible (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_visible($params: object) -> bool {
    LET $identity = $params.identity ?? fn::connect_caller().identity;
    IF $identity IS NONE { RETURN false; };
    IF $params.owner IS NOT NONE AND $params.owner = $identity { RETURN true; };
    IF $params.visibility = "organization" { RETURN true; };
    IF $params.visibility = "roles" {
        RETURN array::len(array::intersect($params.roles ?? [], fn::connect_roles($identity, $params.tenant))) > 0;
    };
    RETURN false;
} COMMENT "Interne : vrai si une connexion ({ owner, visibility, roles, tenant }) est visible de l'identité (identity, sinon l'identité de l'appelant) : propriétaire, visibilité organization, ou visibilité roles et l'un des rôles de l'identité dans l'organisation. Jamais d'erreur";

-- ----------------------------------------------------------------------------
-- fn::connect_changed_fields (interne, gardes des tables)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_changed_fields($old_row: any, $new_row: any) -> array<string> {
    LET $old = IF type::is_object($old_row) { $old_row } ELSE { {} };
    LET $new = IF type::is_object($new_row) { $new_row } ELSE { {} };
    RETURN array::filter(array::union(object::keys($old), object::keys($new)), |$k| $k != "updated_at" AND $old[$k] != $new[$k]);
} COMMENT "Interne (gardes des tables) : champs dont la valeur diffère entre deux états d'une ligne (updated_at, posé par la base, exclu)";

-- ----------------------------------------------------------------------------
-- fn::connect_language (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_language($params: any) -> option<string> {
    RETURN IF type::is_object($params) AND fn::validation_language_code($params.language, false, NONE).valid { $params.language } ELSE { NONE };
} COMMENT "Interne : langue d'une réponse d'erreur quand les paramètres sont refusés (la langue demandée si elle est valide, sinon celle de l'erreur)";

-- ----------------------------------------------------------------------------
-- fn::connect_invalid (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_invalid($params: any, $fields: any) -> object {
    RETURN fn::error_result("CONNECT_INVALID_PARAMETERS", fn::connect_language($params), { fields: $fields ?? {} });
} COMMENT "Interne : erreur CONNECT_INVALID_PARAMETERS avec le détail par champ du rapport de lyxal_core";

-- ----------------------------------------------------------------------------
-- fn::connect_clean (interne)
-- ----------------------------------------------------------------------------
-- Une valeur NONE disparaît d'un objet enregistré : l'empreinte d'une entrée du journal serait
-- calculée sur un objet différent de celui relu. Les NONE deviennent NULL, conservé tel quel.

DEFINE FUNCTION OVERWRITE fn::connect_clean($item: any) -> any {
    IF $item IS NONE { RETURN NULL; };
    IF type::is_record($item) { RETURN <string> $item; };
    IF type::is_object($item) { RETURN object::from_entries(array::map(object::entries($item), |$e| [$e[0], fn::connect_clean($e[1])])); };
    IF type::is_array($item) { RETURN array::map($item, |$v| fn::connect_clean($v)); };
    RETURN $item;
} COMMENT "Interne : remplace récursivement NONE par NULL et un identifiant d'enregistrement par son texte (contenu du journal identique avant et après enregistrement)";

-- ----------------------------------------------------------------------------
-- fn::connect_emit (interne, appelée par les événements)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_emit($event_type: string, $source: any, $payload: object) -> bool {
    LET $published = fn::event_publish({
        event_id: rand::uuid::v7(),
        event_type: $event_type,
        producer: "lyxal_connect",
        source: $source,
        payload: $payload,
        metadata: {}
    });
    IF !$published.ok { THROW $published.error.code; };
    RETURN true;
} COMMENT "Interne (événements du module) : publie un événement connect.* sur le bus (fn::event_publish vérifié) ; une publication refusée fait échouer la mutation. Charge : identifiants et codes seulement, jamais de secret, de corps, d'adresse ni de compte extérieur";

-- ----------------------------------------------------------------------------
-- fn::connect_tenant_text (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_tenant_text($tenant: option<record<auth_organization>>) -> option<string> {
    RETURN IF $tenant IS NONE { NONE } ELSE { <string> $tenant };
} COMMENT "Interne : organisation sous forme de texte (charges d'événements, appel d'une fonction publique dont les identifiants passent en texte ; NONE : installation)";

-- ----------------------------------------------------------------------------
-- fn::connect_new_key (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_new_key() -> string {
    RETURN "k" + string::replace(<string> rand::uuid::v7(), "-", "");
} COMMENT "Interne : clé d'enregistrement d'une application, d'une connexion ou d'un point d'arrivée (k + UUID v7 sans tirets) : lisible telle quelle dans table:clé et dans le chemin du secret ; jamais secrète";
