-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- TABLE  : calendar_alarm
-- MODULE : lyxal_calendar
-- RÔLE   : Quand relire les alarmes d'un objet
-- ============================================================================
-- Même clé que la fiche de l'objet ; tenue par sa garde (fn::calendar_alarm_follow) et par le worker des
-- rappels. Ni titre ni heure d'événement : le worker lit le texte.

DEFINE TABLE OVERWRITE calendar_alarm
    TYPE NORMAL
    SCHEMAFULL
    PERMISSIONS FOR select, create, update, delete WHERE fn::calendar_can({ action: "worker" })
    COMMENT "Prochain examen des alarmes d'un objet";

DEFINE FIELD OVERWRITE tenant ON TABLE calendar_alarm
    TYPE record<auth_organization>
    REFERENCE ON DELETE CASCADE
    READONLY
    COMMENT "Organisation";

DEFINE FIELD OVERWRITE object ON TABLE calendar_alarm
    TYPE record<calendar_object>
    REFERENCE ON DELETE CASCADE
    READONLY
    ASSERT record::id($value) = record::id($this.id)
    COMMENT "Objet";

DEFINE FIELD OVERWRITE collection ON TABLE calendar_alarm
    TYPE record<calendar_collection>
    REFERENCE ON DELETE CASCADE
    COMMENT "Agenda, recopié de l'objet";

DEFINE FIELD OVERWRITE since ON TABLE calendar_alarm
    TYPE datetime
    COMMENT "Les alarmes d'avant sont traitées";

DEFINE FIELD OVERWRITE due_at ON TABLE calendar_alarm
    TYPE datetime
    COMMENT "Prochain examen, ou fin du bail d'un examen en cours ; an 9999 : personne n'a allumé les rappels de l'agenda";

DEFINE FIELD OVERWRITE generation ON TABLE calendar_alarm
    TYPE int
    ASSERT $value >= 1
    COMMENT "Change à chaque réservation et à chaque écriture de l'objet : une conclusion périmée est refusée. Part de l'heure en microsecondes : jamais reprise après un effacement";

DEFINE FIELD OVERWRITE served ON TABLE calendar_alarm
    TYPE option<record<auth_identity>>
    COMMENT "Examen en cours : dernière personne servie, dans l'ordre des identifiants";

DEFINE FIELD OVERWRITE pass_at ON TABLE calendar_alarm
    TYPE option<datetime>
    COMMENT "Examen en cours : son instant ; repris par un autre nœud, il est refait à cet instant";

DEFINE FIELD OVERWRITE attempts ON TABLE calendar_alarm
    TYPE int
    DEFAULT 0
    ASSERT $value >= 0
    COMMENT "Échecs de suite";

DEFINE FIELD OVERWRITE created_at ON TABLE calendar_alarm
    TYPE datetime
    DEFAULT time::now()
    READONLY
    COMMENT "Création";

DEFINE INDEX OVERWRITE calendar_alarm_due ON TABLE calendar_alarm FIELDS due_at;
DEFINE INDEX OVERWRITE calendar_alarm_collection ON TABLE calendar_alarm FIELDS collection;
