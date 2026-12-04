-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- TABLE  : mail_sieve_script
-- MODULE : lyxal_mail
-- RÔLE   : Scripts Sieve d'un compte (filtres à la réception), un actif au plus
-- ============================================================================
-- Lot 10 (plan du lot 10, §8.1, décisions V5, V10, V12). Une fiche par script, d'identifiant
-- mail_sieve_script:s<UUID v7 en hexadécimal>. Le texte (content) est rangé en base, lisible du
-- seul titulaire et du service de remise (V10, question Q5) : jamais de l'administrateur de
-- l'organisation (décision M11). Le texte est compilé en Rust (lyxal_mail_proto::sieve) avant
-- toute écriture ; son résumé (summary : extensions demandées, redirection, réponse d'absence,
-- refus, editheader, inclusion), remis par Rust, est gardé avec lui. version avance à chaque
-- écriture du texte : c'est la clé du cache des scripts compilés des nœuds (la résolution d'un
-- destinataire la rend, aucune requête en direct). Un script actif par compte au plus : champ
-- calculé active_account (le compte, ou NONE) sous un index unique (vérifié sur surreal 3.3.4 :
-- plusieurs NONE admis, un second actif refusé, bascule dans une transaction acceptée). Noms
-- comparés sans la casse (name_key, index unique avec le compte), comme Stalwart.
--
-- Lecture par la règle allégée commune aux tables des messages (même texte que mail_message :
-- titulaire dans son organisation avec mail.mailbox.access, ou compte de service) ; l'administrateur
-- de l'organisation (mail.domain.manage) voit en plus les scripts actifs qui redirigent (question
-- Q2, fn::mail_sieve_redirect_list), sans leur nom ni leur texte (permissions des champs name, name_key et content :
-- titulaire et compte de service seulement). Création et
-- suppression par le titulaire (fn::mail_can, action sieve) ; suppression aussi par le compte de
-- service pour un compte en cours de purge (deleting, fn::mail_account_purge_step) ; mise à jour par le titulaire ou le
-- compte de service (script cassé noté par la remise). Garde (fn::mail_sieve_script_refusal) :
-- organisation, compte et titulaire immuables, version qui ne fait qu'avancer, texte et résumé
-- changés ensemble, nombre et volume des scripts du compte sous les limites de l'organisation
-- (une écriture directe ne les contourne pas), compte actif.

DEFINE TABLE OVERWRITE mail_sieve_script
    TYPE NORMAL
    SCHEMAFULL
    PERMISSIONS
        FOR select WHERE type::is_record($auth, "auth_session") AND $auth.state = "active" AND $auth.expires_at > time::now() AND $auth.idle_expires_at > time::now()
            AND ((owner IS NOT NONE AND $auth.identity = owner AND $auth.organization = tenant AND $token.permissions CONTAINS "mail.mailbox.access") OR $token.permissions CONTAINS "mail.worker"
                OR (active AND (summary.redirect OR summary.redirect_dynamic) AND $auth.organization = tenant AND $token.permissions CONTAINS "mail.domain.manage"))
            AND ($auth.identity ?? $auth.application).state = "active"
            AND (($auth.identity ?? $auth.application).not_before IS NONE OR $auth.created_at >= ($auth.identity ?? $auth.application).not_before)
            AND type::is_int($token.pv) AND $token.pv >= ($auth.identity ?? $auth.application).permissions_version
        FOR create WHERE fn::mail_can({ action: "sieve", tenant: tenant, account: account })
        FOR delete WHERE fn::mail_can({ action: "sieve", tenant: tenant, account: account }) OR (fn::mail_can({ action: "worker" }) AND account.state = "deleting")
        FOR update WHERE fn::mail_can({ action: "sieve", tenant: tenant, account: account }) OR fn::mail_can({ action: "worker" })
    COMMENT "Scripts Sieve d'un compte (filtres à la réception) : texte, version, résumé, un actif au plus";

DEFINE FIELD OVERWRITE tenant ON TABLE mail_sieve_script
    TYPE record<auth_organization>
    REFERENCE ON DELETE CASCADE
    READONLY
    COMMENT "Organisation du compte";

DEFINE FIELD OVERWRITE account ON TABLE mail_sieve_script
    TYPE record<mail_account>
    REFERENCE ON DELETE CASCADE
    READONLY
    COMMENT "Compte dont le script filtre le courrier reçu";

DEFINE FIELD OVERWRITE owner ON TABLE mail_sieve_script
    TYPE option<record<auth_identity>>
    READONLY
    COMMENT "Titulaire du compte à la création, recopié de mail_account.identity (garde) : clé de la règle de lecture par fiche";

DEFINE FIELD OVERWRITE name ON TABLE mail_sieve_script
    TYPE string
    ASSERT string::len($value) >= 1 AND string::len($value) <= 128
    PERMISSIONS
        FOR select WHERE (owner IS NOT NONE AND $auth.identity = owner) OR $token.permissions CONTAINS "mail.worker"
    COMMENT "Nom (1 à 128 caractères, forme NFC posée en Rust, sans caractère de contrôle ; vacation réservé, quelle que soit la casse, au lot 12)";

DEFINE FIELD OVERWRITE name_key ON TABLE mail_sieve_script
    TYPE string
    VALUE fn::sanitize_lowercase($this.name)
    PERMISSIONS
        FOR select WHERE (owner IS NOT NONE AND $auth.identity = owner) OR $token.permissions CONTAINS "mail.worker"
    COMMENT "Nom en minuscules : unicité sans la casse dans le compte (index mail_sieve_script_name)";

DEFINE FIELD OVERWRITE content ON TABLE mail_sieve_script
    TYPE string
    PERMISSIONS
        FOR select WHERE (owner IS NOT NONE AND $auth.identity = owner) OR $token.permissions CONTAINS "mail.worker"
    COMMENT "Texte du script (Sieve, UTF-8), lisible du seul titulaire et du service de remise ; taille en octets sous sieve_max_script_bytes de l'organisation (garde)";

DEFINE FIELD OVERWRITE size ON TABLE mail_sieve_script
    TYPE int
    VALUE array::len(<array><bytes>$this.content)
    COMMENT "Taille du texte en octets (UTF-8), calculée";

DEFINE FIELD OVERWRITE version ON TABLE mail_sieve_script
    TYPE int
    DEFAULT 1
    ASSERT $value >= 1
    COMMENT "Version du texte : 1 à la création, +1 à chaque écriture du texte (garde) ; clé du cache des scripts compilés des nœuds";

DEFINE FIELD OVERWRITE summary ON TABLE mail_sieve_script
    TYPE { requires: array<string>, redirect: bool, redirect_dynamic: bool, vacation: bool, reject: bool, editheader: bool, include: bool }
    ASSERT array::len($value.requires) <= 64 AND array::all($value.requires, |$r| string::len($r) >= 1 AND string::len($r) <= 64)
    COMMENT "Résumé du script compilé, remis par Rust avec le texte : extensions demandées (require, 64 au plus), redirection (cible écrite ; redirect_dynamic : cible tirée d'une variable), réponse d'absence, refus (reject, ereject), editheader, inclusion";

DEFINE FIELD OVERWRITE active ON TABLE mail_sieve_script
    TYPE bool
    DEFAULT false
    COMMENT "Script actif du compte (un seul : index mail_sieve_script_active)";

DEFINE FIELD OVERWRITE active_account ON TABLE mail_sieve_script
    TYPE option<record<mail_account>>
    VALUE IF $this.active { $this.account } ELSE { NONE }
    COMMENT "Compte si le script est actif, sinon NONE (calculé) : index unique, un script actif par compte ; lu par la résolution d'un destinataire";

DEFINE FIELD OVERWRITE activated_at ON TABLE mail_sieve_script
    TYPE option<datetime>
    COMMENT "Dernière activation (NONE pour un script inactif) : date montrée à l'administrateur pour une redirection (question Q2)";

DEFINE FIELD OVERWRITE broken ON TABLE mail_sieve_script
    TYPE option<{ version: int, at: datetime }>
    COMMENT "Texte qui ne compile plus, noté par la remise (version du texte, date) ; effacé à la réécriture ; un script cassé ne s'active pas et n'est pas exécuté";

DEFINE FIELD OVERWRITE created_at ON TABLE mail_sieve_script
    TYPE datetime
    DEFAULT time::now()
    READONLY
    COMMENT "Création";

DEFINE FIELD OVERWRITE updated_at ON TABLE mail_sieve_script
    TYPE datetime
    VALUE time::now()
    COMMENT "Dernière modification";

DEFINE INDEX OVERWRITE mail_sieve_script_name ON TABLE mail_sieve_script FIELDS account, name_key UNIQUE;
DEFINE INDEX OVERWRITE mail_sieve_script_active ON TABLE mail_sieve_script FIELDS active_account UNIQUE;
DEFINE INDEX OVERWRITE mail_sieve_script_tenant ON TABLE mail_sieve_script FIELDS tenant, active;
