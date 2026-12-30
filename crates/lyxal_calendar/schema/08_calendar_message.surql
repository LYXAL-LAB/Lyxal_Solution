-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- TABLE  : calendar_message
-- MODULE : lyxal_calendar
-- RÔLE   : Invitations, réponses, annulations et contre-propositions à remettre ; boîte d'arrivée
-- ============================================================================
-- Écrit avec l'événement qui le cause, ou à la réception d'un courrier (by_mail). Pour un collègue (recipient) : appliqué par le worker à son agenda
-- (pending → delivered), puis visible dans sa boîte jusqu'à ce que son logiciel l'efface. Pour une personne
-- d'ailleurs (author, guest) : courrier confié à lyxal_mail (pending → sent) ; un échec (failed) est noté
-- dans l'événement, puis soldé (refused). L'hôte seul écrit : une session de personne ne peut pas forger une invitation. Pas de relation : l'annulation doit
-- survivre à l'événement supprimé. Une contre-proposition remise (COUNTER) attend dans la boîte la décision de
-- l'organisateur : une par invité et par occurrence, retirée quand il change la date, annule ou refuse.

DEFINE TABLE OVERWRITE calendar_message
    TYPE NORMAL
    SCHEMAFULL
    PERMISSIONS
        FOR select, delete WHERE (state = "delivered" AND fn::calendar_can({ action: "access", tenant: tenant, owner: recipient })) OR fn::calendar_can({ action: "worker" })
        FOR create, update WHERE fn::calendar_can({ action: "worker" })
    COMMENT "Messages d'invitation, entre collègues et par courrier";

DEFINE FIELD OVERWRITE tenant ON TABLE calendar_message
    TYPE record<auth_organization>
    REFERENCE ON DELETE CASCADE
    READONLY
    COMMENT "Organisation";

DEFINE FIELD OVERWRITE recipient ON TABLE calendar_message
    TYPE option<record<auth_identity>>
    REFERENCE ON DELETE CASCADE
    READONLY
    COMMENT "Personne à qui l'appliquer ; NONE pour un courrier à envoyer";

DEFINE FIELD OVERWRITE author ON TABLE calendar_message
    TYPE option<record<auth_identity>>
    REFERENCE ON DELETE CASCADE
    READONLY
    COMMENT "Courrier : propriétaire de l'agenda, au nom de qui il part";

DEFINE FIELD OVERWRITE by_mail ON TABLE calendar_message
    TYPE bool
    DEFAULT false
    ASSERT !$value OR $this.recipient IS NOT NONE
    READONLY
    COMMENT "Reçu par courrier, d'un expéditeur vérifié : n'ajoute un événement que s'il est connu du destinataire";

DEFINE FIELD OVERWRITE object ON TABLE calendar_message
    TYPE option<record<calendar_object>>
    COMMENT "Courrier : événement où noter un échec ; NONE s'il est supprimé, ou si un message plus récent est parti au même invité. Contre-proposition remise : réunion visée";

DEFINE FIELD OVERWRITE instance ON TABLE calendar_message
    TYPE option<datetime>
    COMMENT "Contre-proposition remise : date d'origine de l'occurrence visée ; NONE : la réunion entière";

DEFINE FIELD OVERWRITE guest ON TABLE calendar_message
    TYPE option<string>
    ASSERT $value IS NONE OR string::len($value) = 64
    READONLY
    COMMENT "Courrier : empreinte de l'invité dans cet événement (BLAKE3) ; son adresse n'est que dans le texte chiffré";

DEFINE FIELD OVERWRITE method ON TABLE calendar_message
    TYPE string
    ASSERT $value IN ["REQUEST", "REPLY", "CANCEL", "COUNTER", "DECLINECOUNTER"]
    READONLY
    COMMENT "Méthode iTIP";

DEFINE FIELD OVERWRITE sender ON TABLE calendar_message
    TYPE string
    ASSERT string::len($value) >= 1 AND string::len($value) <= 1024
    READONLY
    COMMENT "Adresse au nom de laquelle il est envoyé : jamais dans un événement ni un journal";

DEFINE FIELD OVERWRITE size ON TABLE calendar_message
    TYPE int
    ASSERT $value >= 1
    READONLY
    COMMENT "Taille du texte, en octets, avant chiffrement";

DEFINE FIELD OVERWRITE content ON TABLE calendar_message
    TYPE bytes
    ASSERT bytes::len($value) >= 1 AND bytes::len($value) <= 1114112
    READONLY
    COMMENT "Texte chiffré";

DEFINE FIELD OVERWRITE sealed_key ON TABLE calendar_message
    TYPE string
    ASSERT string::starts_with($value, "enc:v2:") AND string::len($value) <= 1024
    COMMENT "Clé du texte, scellée (enc:v2)";

DEFINE FIELD OVERWRITE key_id ON TABLE calendar_message
    TYPE option<string>
    VALUE string::split($this.sealed_key, ":")[2]
    COMMENT "Clé « fichiers » que nomme l'enveloppe";

DEFINE FIELD OVERWRITE state ON TABLE calendar_message
    TYPE string
    DEFAULT "pending"
    ASSERT $value IN ["pending", "delivered", "sent", "failed", "refused"]
    COMMENT "pending : à remettre ; delivered : appliqué, dans la boîte d'arrivée ; sent : confié à lyxal_mail ; failed : échec à noter dans l'événement ; refused : abandonné (reason)";

DEFINE FIELD OVERWRITE status ON TABLE calendar_message
    TYPE option<string>
    ASSERT $value IS NONE OR $value IN ["3.7", "3.8", "5.1", "5.2"]
    COMMENT "Courrier en échec : SCHEDULE-STATUS à noter (RFC 6638 §3.2.9)";

DEFINE FIELD OVERWRITE reason ON TABLE calendar_message
    TYPE option<string>
    ASSERT $value IS NONE OR string::len($value) <= 128
    COMMENT "Code de la dernière erreur";

DEFINE FIELD OVERWRITE attempts ON TABLE calendar_message
    TYPE int
    DEFAULT 0
    COMMENT "Essais commencés ; repart de zéro pour un échec à noter";

DEFINE FIELD OVERWRITE due_at ON TABLE calendar_message
    TYPE datetime
    DEFAULT time::now()
    COMMENT "Prochain essai (remise, ou échec à noter), ou fin du bail de l'essai en cours";

DEFINE FIELD OVERWRITE lease ON TABLE calendar_message
    TYPE option<string>
    COMMENT "Bail de l'essai en cours : seul son porteur peut conclure";

DEFINE FIELD OVERWRITE created_at ON TABLE calendar_message
    TYPE datetime
    DEFAULT time::now()
    READONLY
    COMMENT "Création";

DEFINE FIELD OVERWRITE updated_at ON TABLE calendar_message
    TYPE datetime
    VALUE time::now()
    COMMENT "Dernière modification";

DEFINE INDEX OVERWRITE calendar_message_due ON TABLE calendar_message FIELDS state, due_at;
DEFINE INDEX OVERWRITE calendar_message_inbox ON TABLE calendar_message FIELDS recipient, state;
DEFINE INDEX OVERWRITE calendar_message_guest ON TABLE calendar_message FIELDS object, guest;
DEFINE INDEX OVERWRITE calendar_message_age ON TABLE calendar_message FIELDS created_at;
DEFINE INDEX OVERWRITE calendar_message_key ON TABLE calendar_message FIELDS tenant, key_id;
