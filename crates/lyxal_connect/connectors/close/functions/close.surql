-- ============================================================================
-- CONNECTEUR : close, fonctions propres (corps à champs personnalisés)
-- MODULE     : lyxal_connect
-- ============================================================================
-- Un champ personnalisé se donne à la racine du corps, sous « custom.<identifiant> » : aucune
-- entrée déclarée ne peut le nommer d'avance (une tâche a deux formes, au choix). Le corps est donc libre à l'entrée et contrôlé ici.
-- Une fiche de « contacts » qui porte un id modifierait un autre contact, déjà présent : seul
-- l'ajout est permis, contact_update modifie. Pièces jointes refusées (adresse signée).
--
-- Documentation du fournisseur : https://developer.close.com/ (Leads, Contacts, Opportunities,
-- Custom Activities, Custom Objects, Custom Fields).
--
-- Fonctions pures seulement (liste blanche de ConnectorChecker, CONNECTORS.md).

DEFINE FUNCTION OVERWRITE fn::connect_op_close_v0_plain($record: object, $names: array) -> bool {
    RETURN array::all(object::entries($record), |$e| $e[0] IN $names AND !type::is_array($e[1]) AND !type::is_object($e[1]));
} COMMENT "Close : vrai si l'objet n'a que des champs de $names, à valeur simple" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_close_v0_items($values: any, $names: array) -> bool {
    RETURN type::is_none($values) OR type::is_null($values) OR (type::is_array($values) AND array::all($values, |$v| type::is_object($v) AND fn::connect_op_close_v0_plain($v, $names)));
} COMMENT "Close : vrai si la valeur est absente, nulle ou une liste d'objets aux champs $names, à valeur simple" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_close_v0_person($contact: any) -> bool {
    RETURN type::is_object($contact)
        AND fn::connect_op_close_v0_items($contact.emails, ["email", "type"]) AND fn::connect_op_close_v0_items($contact.phones, ["phone", "type"]) AND fn::connect_op_close_v0_items($contact.urls, ["type", "url"]);
} COMMENT "Close : vrai si les listes d'un contact (courriels, téléphones, adresses web) sont bien formées" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_close_v0_sound($body: object, $names: array, $lists: array) -> bool {
    LET $reach = ["emails", "phones", "urls"];
    LET $contact = ["name", "timezone", "title"];
    RETURN array::all(object::entries($body), |$e| $e[0] IN $lists OR (IF string::starts_with($e[0], "custom.") AND type::is_array($e[1]) {
            array::all($e[1], |$v| !type::is_array($v) AND !type::is_object($v))
        } ELSE {
            ($e[0] IN $names OR string::starts_with($e[0], "custom.")) AND !type::is_array($e[1]) AND !type::is_object($e[1])
        }))
        AND fn::connect_op_close_v0_person($body)
        AND fn::connect_op_close_v0_items($body.addresses, ["address_1", "address_2", "city", "country", "label", "state", "zipcode"])
        AND (type::is_none($body.contacts) OR type::is_null($body.contacts) OR (type::is_array($body.contacts)
            AND array::all($body.contacts, |$c| fn::connect_op_close_v0_person($c) AND fn::connect_op_close_v0_plain(object::remove($c, $reach), $contact))));
} COMMENT "Close : vrai si le corps n'a que les champs de $names et des champs personnalisés, à valeurs simples, et des listes de $lists bien formées (contacts à ajouter, sans id)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_close_v0_write($p: object, $method: string, $path: array, $names: array, $lists: array) -> object {
    LET $sound = fn::connect_op_close_v0_sound($p.input.body, $names, $lists);
    LET $fields = $p.input.fields;
    RETURN {
        method: $method,
        -- Champ refusé : segment absent, requête refusée par Rust (CONNECT_REQUEST_INVALID)
        path: IF $sound { $path } ELSE { [NONE] },
        trailing_slash: true,
        query: IF $fields IS NONE { {} } ELSE { { _fields: $fields } },
        body: { json: $p.input.body },
        auth: "default"
    };
} COMMENT "Close : écriture d'une fiche à champs personnalisés" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_close_v0_lead_create_request($p: object) -> object {
    RETURN fn::connect_op_close_v0_write($p, "POST", ["lead"], ["description", "name", "status", "status_id", "url"], ["addresses", "contacts"]);
} COMMENT "Close POST lead : construit la requête" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_close_v0_lead_update_request($p: object) -> object {
    RETURN fn::connect_op_close_v0_write($p, "PUT", ["lead", $p.input.id], ["description", "name", "status", "status_id", "url"], ["addresses", "contacts"]);
} COMMENT "Close PUT lead/<id> : construit la requête" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_close_v0_contact_create_request($p: object) -> object {
    RETURN fn::connect_op_close_v0_write($p, "POST", ["contact"], ["created_by", "date_created", "lead_id", "name", "timezone", "title"], ["emails", "phones", "urls"]);
} COMMENT "Close POST contact : construit la requête" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_close_v0_contact_update_request($p: object) -> object {
    RETURN fn::connect_op_close_v0_write($p, "PUT", ["contact", $p.input.id], ["created_by", "date_created", "lead_id", "name", "timezone", "title"], ["emails", "phones", "urls"]);
} COMMENT "Close PUT contact/<id> : construit la requête" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_close_v0_opportunity_create_request($p: object) -> object {
    RETURN fn::connect_op_close_v0_write($p, "POST", ["opportunity"], ["confidence", "contact_id", "created_by", "date_created", "date_won", "lead_id", "note", "note_html", "pipeline_id", "status_id", "user_id", "value", "value_period"], []);
} COMMENT "Close POST opportunity : construit la requête" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_close_v0_opportunity_update_request($p: object) -> object {
    RETURN fn::connect_op_close_v0_write($p, "PUT", ["opportunity", $p.input.id], ["confidence", "contact_id", "created_by", "date_created", "date_won", "lead_id", "note", "note_html", "pipeline_id", "status_id", "user_id", "value", "value_period"], []);
} COMMENT "Close PUT opportunity/<id> : construit la requête" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_close_v0_activity_custom_create_request($p: object) -> object {
    RETURN fn::connect_op_close_v0_write($p, "POST", ["activity", "custom"], ["activity_at", "contact_id", "created_by", "custom_activity_type_id", "date_created", "lead_id", "organization_id", "pinned", "status", "user_id"], []);
} COMMENT "Close POST activity/custom : construit la requête" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_close_v0_activity_custom_update_request($p: object) -> object {
    RETURN fn::connect_op_close_v0_write($p, "PUT", ["activity", "custom", $p.input.id], ["activity_at", "contact_id", "created_by", "custom_activity_type_id", "date_created", "lead_id", "organization_id", "pinned", "status", "user_id"], []);
} COMMENT "Close PUT activity/custom/<id> : construit la requête" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_close_v0_custom_object_create_request($p: object) -> object {
    RETURN fn::connect_op_close_v0_write($p, "POST", ["custom_object"], ["custom_object_type_id", "lead_id", "name"], []);
} COMMENT "Close POST custom_object : construit la requête" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_close_v0_custom_object_update_request($p: object) -> object {
    RETURN fn::connect_op_close_v0_write($p, "PUT", ["custom_object", $p.input.id], ["name"], []);
} COMMENT "Close PUT custom_object/<id> : construit la requête" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_close_v0_task_create_request($p: object) -> object {
    RETURN fn::connect_op_close_v0_write($p, "POST", ["task"], ["_type", "agent_config_id", "assigned_to", "contact_id", "created_by", "date", "date_created", "disable_notification", "due_date", "is_complete", "is_dateless", "lead_id", "priority", "text"], []);
} COMMENT "Close POST task : construit la requête (tâche d'une personne ou d'un agent)" PERMISSIONS FULL;
