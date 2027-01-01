-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- TABLE  : contacts_card
-- MODULE : lyxal_contacts
-- RÔLE   : Contacts d'un carnet
-- ============================================================================
-- Ce qui sert à trouver, trier, compléter une adresse et synchroniser ; le texte entier est à part, chiffré
-- (contacts_body) : téléphone, adresse postale, naissance et note ne sont que là. Le nom, l'UID et les
-- valeurs d'une fiche sont ceux d'un tiers : jamais dans un événement ni un journal. Droit de lecture
-- par fiche : règle allégée, par le propriétaire du carnet, puis par ceux qui le lisent ; un transfert ne réécrit donc qu'une ligne.

DEFINE TABLE OVERWRITE contacts_card
    TYPE NORMAL
    SCHEMAFULL
    PERMISSIONS
        FOR select WHERE (type::is_record($auth, "auth_session") AND $auth.state = "active" AND $auth.expires_at > time::now() AND $auth.idle_expires_at > time::now()
            AND ((book.owner IS NOT NONE AND $auth.identity = book.owner AND $auth.organization = tenant AND $token.permissions CONTAINS "contacts.access") OR $token.permissions CONTAINS "contacts.worker")
            AND ($auth.identity ?? $auth.application).state = "active"
            AND (($auth.identity ?? $auth.application).not_before IS NONE OR $auth.created_at >= ($auth.identity ?? $auth.application).not_before)
            AND type::is_int($token.pv) AND $token.pv >= ($auth.identity ?? $auth.application).permissions_version)
            OR fn::contacts_can({ action: "read", book: book })
        FOR create, update, delete WHERE fn::contacts_can({ action: "access", tenant: tenant, owner: book.owner }) OR fn::contacts_can({ action: "write", book: book }) OR fn::contacts_can({ action: "worker" })
    COMMENT "Contacts d'un carnet";

DEFINE FIELD OVERWRITE tenant ON TABLE contacts_card
    TYPE record<auth_organization>
    REFERENCE ON DELETE CASCADE
    READONLY
    COMMENT "Organisation";

DEFINE FIELD OVERWRITE book ON TABLE contacts_card
    TYPE record<contacts_book>
    REFERENCE ON DELETE CASCADE
    COMMENT "Carnet";

DEFINE FIELD OVERWRITE name ON TABLE contacts_card
    TYPE string
    ASSERT string::len($value) >= 1 AND string::len($value) <= 255
    COMMENT "Nom de la ressource (dernier segment de l'adresse)";

DEFINE FIELD OVERWRITE uid ON TABLE contacts_card
    TYPE string
    ASSERT string::len($value) >= 1 AND string::len($value) <= 1024
    COMMENT "UID vCard : unique dans le carnet";

DEFINE FIELD OVERWRITE seq ON TABLE contacts_card
    TYPE int
    ASSERT $value >= 1
    COMMENT "Numéro de la dernière modification dans le carnet (ETag avec l'époque)";

DEFINE FIELD OVERWRITE create_seq ON TABLE contacts_card
    TYPE int
    DEFAULT $this.seq
    ASSERT $value >= 1 AND $value <= $this.seq
    COMMENT "Numéro de son arrivée dans le carnet actuel : ce qu'un client JMAP n'a pas encore reçu ; vérifié par la garde";

DEFINE FIELD OVERWRITE size ON TABLE contacts_card
    TYPE int
    ASSERT $value >= 1
    COMMENT "Taille du texte, en octets, avant chiffrement";

DEFINE FIELD OVERWRITE kind ON TABLE contacts_card
    TYPE string
    ASSERT $value IN ["individual", "group", "org", "location", "device", "application"]
    COMMENT "Sorte de fiche (RFC 9553 §2.1.4) ; toute autre est une personne (RFC 6350 §6.1.4)";

DEFINE FIELD OVERWRITE display_name ON TABLE contacts_card
    TYPE string
    ASSERT string::len($value) <= 255
    COMMENT "Nom affiché ; vide si la fiche n'en donne aucun";

DEFINE FIELD OVERWRITE given ON TABLE contacts_card
    TYPE option<string>
    ASSERT $value IS NONE OR string::len($value) <= 255
    COMMENT "Prénom, pour trier et chercher";

DEFINE FIELD OVERWRITE surname ON TABLE contacts_card
    TYPE option<string>
    ASSERT $value IS NONE OR string::len($value) <= 255
    COMMENT "Nom de famille, pour trier et chercher";

DEFINE FIELD OVERWRITE alone ON TABLE contacts_card
    TYPE option<bool>
    COMMENT "Vrai : écrite en exigeant un UID seul chez le propriétaire. À l'arrivée dans un carnet, la garde prend alors le tour de celui-ci";

DEFINE FIELD OVERWRITE card_created ON TABLE contacts_card
    TYPE option<datetime>
    COMMENT "Création dite par la fiche (CREATED), pour trier et chercher";

DEFINE FIELD OVERWRITE card_updated ON TABLE contacts_card
    TYPE option<datetime>
    COMMENT "Dernière modification dite par la fiche (REV), pour trier et chercher";

DEFINE FIELD OVERWRITE organization ON TABLE contacts_card
    TYPE option<string>
    ASSERT $value IS NONE OR string::len($value) <= 255
    COMMENT "Organisation";

DEFINE FIELD OVERWRITE emails ON TABLE contacts_card
    TYPE array<string>
    DEFAULT []
    ASSERT array::len($value) <= 50
    COMMENT "Adresses électroniques, dans l'ordre de la fiche";

DEFINE FIELD OVERWRITE members ON TABLE contacts_card
    TYPE array<string>
    DEFAULT []
    ASSERT array::len($value) <= 5000 AND ($this.kind = "group" OR array::is_empty($value))
    COMMENT "Groupe : UID des membres, tels qu'écrits ; un membre peut arriver après son groupe, ou jamais";

DEFINE FIELD OVERWRITE search ON TABLE contacts_card
    TYPE option<string>
    VALUE IF $this.kind = "group" OR array::len($this.emails) > 0 { array::join(array::concat([string::slice(<string> record::id($this.book), 0, 12), $this.display_name, $this.organization ?? ""], $this.emails), " ") } ELSE { NONE }
    COMMENT "Texte de la complétion (groupe, ou personne qui a une adresse) : 12 premiers signes de la clé du carnet, nom, organisation, adresses ; la clé du carnet restreint la recherche dans l'index même, sans quoi les fiches de toutes les organisations seraient lues";

DEFINE FIELD OVERWRITE clear_bytes ON TABLE contacts_card
    TYPE int
    VALUE bytes::len(<bytes> string::concat($this.uid, $this.display_name, $this.given ?? "", $this.surname ?? "", $this.organization ?? "", array::join($this.emails ?? [], ""), array::join($this.members ?? [], "")))
        + 64 * (array::len($this.emails ?? []) + array::len($this.members ?? []))
    COMMENT "Octets de ce qui se lit en clair, 64 de plus par adresse et par membre : borne une page de fiches légères";

DEFINE FIELD OVERWRITE created_at ON TABLE contacts_card
    TYPE datetime
    DEFAULT time::now()
    READONLY
    COMMENT "Création";

DEFINE FIELD OVERWRITE updated_at ON TABLE contacts_card
    TYPE datetime
    VALUE time::now()
    COMMENT "Dernière modification";

DEFINE INDEX OVERWRITE contacts_card_name ON TABLE contacts_card FIELDS book, name UNIQUE;
DEFINE INDEX OVERWRITE contacts_card_uid ON TABLE contacts_card FIELDS book, uid UNIQUE;
DEFINE INDEX OVERWRITE contacts_card_seq ON TABLE contacts_card FIELDS book, seq;
-- Contact semblable à un contact importé
DEFINE INDEX OVERWRITE contacts_card_display_name ON TABLE contacts_card FIELDS book, display_name;

-- Débuts de mots de 2 à 12 lettres, sans accent ni casse : « elo » trouve « Élodie »
DEFINE ANALYZER OVERWRITE contacts_words TOKENIZERS blank, punct FILTERS lowercase, ascii, edgengram(2, 12);
DEFINE INDEX OVERWRITE contacts_card_search ON TABLE contacts_card FIELDS search FULLTEXT ANALYZER contacts_words;
