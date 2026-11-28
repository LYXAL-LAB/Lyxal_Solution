-- ============================================================================
-- TABLE  : infra_ip
-- MODULE : lyxal_infra
-- RÔLE   : Adresses IP du compte chez l'hébergeur (inventaire) et nom inverse (PTR) voulu
-- ============================================================================
-- Une ligne par adresse IP publique lue chez l'hébergeur par la tâche infra.inventory : clé opaque
-- infra_ip:⟨<32 premiers chiffres hexadécimaux du BLAKE3 du compte et de l'identifiant du
-- fournisseur>⟩ (fn::infra__inventory_key), jamais l'adresse. Le nom inverse voulu (reverse) est
-- déclaré par un propriétaire (owner, subject) par fn::infra_ip_reverse_declare. Lyxal ne
-- remplace le nom inverse chez l'hébergeur que s'il est celui par défaut de l'hébergeur ou celui
-- qu'il a lui-même écrit (reverse_applied) : il n'y a pas de champ de commentaire, la propriété
-- est prouvée par cette valeur et par le journal.

DEFINE TABLE OVERWRITE infra_ip
    TYPE NORMAL
    SCHEMAFULL
    PERMISSIONS
        FOR select WHERE fn::infra_can({ action: "read" }) OR fn::infra_can({ action: "declare" }) OR fn::infra_can({ action: "worker" })
        FOR create WHERE fn::infra_can({ action: "worker" })
        FOR update WHERE fn::infra_can({ action: "worker" }) OR fn::infra_can({ action: "manage" }) OR fn::infra_can({ action: "declare" })
        FOR delete WHERE fn::infra_can({ action: "worker" }) OR fn::infra_can({ action: "manage" })
    COMMENT "Adresses IP lues chez l'hébergeur (inventaire) et nom inverse voulu : propriétaire, état, écriture de Lyxal";

DEFINE FIELD OVERWRITE account ON TABLE infra_ip
    TYPE record<infra_account>
    REFERENCE ON DELETE CASCADE
    READONLY
    COMMENT "Compte d'hébergeur qui porte l'adresse";

DEFINE FIELD OVERWRITE provider_id ON TABLE infra_ip
    TYPE string
    READONLY
    ASSERT string::len($value) >= 1 AND string::len($value) <= 128
    COMMENT "Identifiant de l'adresse chez le fournisseur";

DEFINE FIELD OVERWRITE address ON TABLE infra_ip
    TYPE string
    ASSERT fn::validation_ip($value, NONE).value == $value
    COMMENT "Adresse en forme canonique (IPv4 pointée ; IPv6 compressée en minuscules), lue sous les permissions de la table, jamais publiée dans un événement ni un journal";

DEFINE FIELD OVERWRITE version ON TABLE infra_ip
    TYPE string
    ASSERT $value IN ["v4", "v6"]
    COMMENT "Famille : v4 ou v6";

DEFINE FIELD OVERWRITE provider_zone ON TABLE infra_ip
    TYPE option<string>
    ASSERT $value IS NONE OR string::len($value) <= 32
    COMMENT "Scaleway : zone de disponibilité d'une adresse IPv4 (API Instance)";

DEFINE FIELD OVERWRITE region ON TABLE infra_ip
    TYPE option<string>
    ASSERT $value IS NONE OR string::len($value) <= 32
    COMMENT "Scaleway : région d'une adresse IPv6 (API IPAM)";

DEFINE FIELD OVERWRITE server ON TABLE infra_ip
    TYPE option<record<infra_server>>
    COMMENT "Serveur qui porte l'adresse (NONE : aucun)";

DEFINE FIELD OVERWRITE missing ON TABLE infra_ip
    TYPE bool
    DEFAULT false
    COMMENT "Adresse absente du dernier inventaire alors qu'un nom inverse y est voulu ou écrit (état failed, INFRA_IP_NOT_FOUND)";

DEFINE FIELD OVERWRITE reverse_observed ON TABLE infra_ip
    TYPE option<string>
    ASSERT $value IS NONE OR string::len($value) <= 255
    COMMENT "Nom inverse lu chez l'hébergeur (minuscules, sans point final) ; NONE : nom par défaut de l'hébergeur";

DEFINE FIELD OVERWRITE reverse ON TABLE infra_ip
    TYPE option<string>
    ASSERT $value IS NONE OR fn::validation_dns_name($value, false, false, NONE).value == $value
    COMMENT "Nom inverse voulu (NONE : aucun, ou retrait demandé)";

DEFINE FIELD OVERWRITE owner ON TABLE infra_ip
    TYPE option<string>
    ASSERT $value IS NONE OR fn::validation_snake_case_name($value, 1, 64).value == $value
    COMMENT "Propriétaire du nom inverse voulu : identifiant de module ou manual (administrateur)";

DEFINE FIELD OVERWRITE subject ON TABLE infra_ip
    TYPE option<string>
    ASSERT $value IS NONE OR (string::len($value) >= 1 AND string::len($value) <= 128)
    COMMENT "Sujet : clé opaque choisie par le propriétaire, sans nom ni adresse";

DEFINE FIELD OVERWRITE mail_host ON TABLE infra_ip
    TYPE bool
    DEFAULT false
    COMMENT "Adresse qui porte un nœud lyxal-groupware (déclarée par l'administrateur) : la sonde signale un blocage SMTP de son serveur";

DEFINE FIELD OVERWRITE reverse_applied ON TABLE infra_ip
    TYPE option<string>
    COMMENT "Nom inverse écrit par Lyxal (preuve de propriété : une autre valeur que celle-ci ou celle par défaut est humaine)";

DEFINE FIELD OVERWRITE reverse_sent ON TABLE infra_ip
    TYPE bool
    DEFAULT false
    COMMENT "Écriture du nom inverse par Lyxal d'issue inconnue (entrée reverse_set restée sent au journal) : preuve de propriété, comme reverse_applied, jusqu'à la clôture de l'entrée par un constat de l'inventaire ou une écriture suivante";

DEFINE FIELD OVERWRITE state ON TABLE infra_ip
    TYPE string
    DEFAULT "unmanaged"
    ASSERT $value IN ["unmanaged", "pending", "waiting_forward", "written", "published", "conflict", "yielded", "failed"]
    COMMENT "unmanaged (aucun nom voulu), pending (à écrire ou à remettre par défaut), waiting_forward (le nom voulu ne résout pas encore vers l'adresse), written, published (le DNS inverse le sert), conflict, yielded (valeur humaine laissée), failed";

DEFINE FIELD OVERWRITE conflict ON TABLE infra_ip
    TYPE option<object>
    COMMENT "Conflit en cours : { reason, observed, at }";
DEFINE FIELD OVERWRITE conflict.reason ON TABLE infra_ip
    TYPE string
    ASSERT $value IN ["foreign_value", "drift_modified"]
    COMMENT "foreign_value (nom humain), drift_modified (nom écrit par Lyxal modifié par une personne)";
DEFINE FIELD OVERWRITE conflict.observed ON TABLE infra_ip TYPE option<string> COMMENT "Nom inverse observé en cause";
DEFINE FIELD OVERWRITE conflict.at ON TABLE infra_ip TYPE datetime COMMENT "Date d'entrée en conflit";

DEFINE FIELD OVERWRITE resolution ON TABLE infra_ip
    TYPE option<object>
    COMMENT "Décision humaine sur le dernier conflit : { action, actor, at, applied_at }";
DEFINE FIELD OVERWRITE resolution.action ON TABLE infra_ip
    TYPE string
    ASSERT $value IN ["take_over", "yield"]
    COMMENT "take_over : remplacer le nom humain ; yield : le laisser";
DEFINE FIELD OVERWRITE resolution.actor ON TABLE infra_ip TYPE string COMMENT "Auteur de la décision";
DEFINE FIELD OVERWRITE resolution.at ON TABLE infra_ip TYPE datetime COMMENT "Date de la décision";
DEFINE FIELD OVERWRITE resolution.applied_at ON TABLE infra_ip TYPE option<datetime> COMMENT "take_over : date de l'écriture (la décision ne vaut qu'une fois)";

DEFINE FIELD OVERWRITE error ON TABLE infra_ip
    TYPE option<object>
    COMMENT "Dernière erreur : { code, at }";
DEFINE FIELD OVERWRITE error.code ON TABLE infra_ip TYPE string COMMENT "Code INFRA_*";
DEFINE FIELD OVERWRITE error.at ON TABLE infra_ip TYPE datetime COMMENT "Date";

DEFINE FIELD OVERWRITE written_at ON TABLE infra_ip TYPE option<datetime> COMMENT "Écriture (ou constat) du nom voulu chez l'hébergeur";
DEFINE FIELD OVERWRITE published_at ON TABLE infra_ip TYPE option<datetime> COMMENT "Nom inverse servi par le DNS";
DEFINE FIELD OVERWRITE declared_at ON TABLE infra_ip TYPE option<datetime> COMMENT "Dernière déclaration qui l'a changé";

DEFINE FIELD OVERWRITE seen_at ON TABLE infra_ip
    TYPE datetime
    DEFAULT time::now()
    COMMENT "Dernier inventaire qui l'a vue";

DEFINE FIELD OVERWRITE updated_at ON TABLE infra_ip
    TYPE datetime
    VALUE time::now()
    COMMENT "Dernière modification";

DEFINE INDEX OVERWRITE infra_ip_provider ON TABLE infra_ip FIELDS account, provider_id UNIQUE;
DEFINE INDEX OVERWRITE infra_ip_address ON TABLE infra_ip FIELDS address;
DEFINE INDEX OVERWRITE infra_ip_state ON TABLE infra_ip FIELDS account, state;

-- Garde : la permission infra.records.declare ouvre l'écriture de la table au contrat public
-- (fn::infra_ip_reverse_declare), jamais aux preuves de propriété ni aux états du worker. Hors du
-- worker et de l'administrateur, une écriture ne fait que ce que fait le contrat : nom voulu,
-- propriétaire et sujet (ceux en place, ou aucun ; jamais manual), état pending ou unmanaged,
-- conflit, décision, erreur et dates d'écriture effacés ; les observations de l'inventaire et le
-- nom écrit par Lyxal ne changent pas. Sinon un nom humain passerait pour celui de Lyxal et serait
-- remplacé sans take_over.
DEFINE EVENT OVERWRITE infra_ip_guard ON TABLE infra_ip
WHEN $event = "UPDATE"
THEN {
    IF !fn::infra_can({ action: "worker" }) AND !fn::infra_can({ action: "manage" }) {
        IF $before.missing
            OR $before.{ address, version, provider_zone, region, server, missing, reverse_observed, mail_host, reverse_applied, reverse_sent, seen_at }
                != $after.{ address, version, provider_zone, region, server, missing, reverse_observed, mail_host, reverse_applied, reverse_sent, seen_at }
            OR $after.state NOT IN ["pending", "unmanaged"]
            OR ($after.state = "pending") != ($after.owner IS NOT NONE)
            OR ($after.state = "unmanaged" AND $after.reverse IS NOT NONE)
            OR ($after.conflict IS NOT NONE AND $after.conflict != $before.conflict)
            OR ($after.resolution IS NOT NONE AND $after.resolution != $before.resolution)
            OR ($after.error IS NOT NONE AND $after.error != $before.error)
            OR ($after.written_at IS NOT NONE AND $after.written_at != $before.written_at)
            OR ($after.published_at IS NOT NONE AND $after.published_at != $before.published_at)
            OR $before.owner = "manual" OR $after.owner = "manual"
            OR ($before.owner IS NOT NONE AND $after.owner IS NOT NONE AND ($after.owner != $before.owner OR $after.subject != $before.subject))
            OR ($before.owner IS NOT NONE AND $after.owner IS NONE AND ($before.reverse_applied IS NOT NONE OR $before.reverse_sent)) {
            THROW "INFRA_WRITE_FORBIDDEN";
        };
    };
};
