# Lyxal Auth

Module du Noyau Technique de Lyxal OS : **identités, organisations, rôles, permissions,
invitations, contrôle des droits, connexion, sessions, jetons, double facteur et mots de passe
d'application**. Toutes les règles vivent dans
SurrealDB (fonctions `fn::auth_*`) ; le crate Rust fournit les appels typés et ce qui relève du
système (aléa, mots de passe, signature des jetons, empreintes, scellement, DNS). Modèle repris de Logto, Kratos, Keycloak, Rauthy et Kanidm
([`MODELE_SOURCES.md`](MODELE_SOURCES.md)).

État : lots 2 (fondations), 3 (connexion, sessions, jetons, parcours, applications) et 4 (double
facteur, niveau d'assurance) du programme `lyxal_auth` V1 ; lot 1 du programme courrier, agendas
et contacts (mots de passe d'application, §3 ter). Suite : [`ROADMAP.md`](ROADMAP.md).

## 1. Modèle (SurrealDB multi-modèle)

| Table | Type | Contenu |
| :--- | :--- | :--- |
| `auth_organization` | document | organisation cliente, **locataire** des données métier (`tenant`) ; état `active` / `suspended` / `deleted` |
| `auth_organization_domain` | document | domaine e-mail, vérifié par DNS TXT (`_lyxal-challenge.<domaine>`) lu par l'hôte sur sa session système (seule à changer l'état et à lire l'empreinte du défi), rattachement automatique |
| `auth_identity_schema` | document | schéma des traits (moteur `lyxal_core`), versionné |
| `auth_identity` | document | identité : traits, état, `not_before`, `permissions_version` |
| `auth_credential_identifier` | document | identifiant de connexion normalisé, **unique pour l'installation** (un e-mail = une identité) |
| `auth_address` | document | adresses de vérification et de récupération |
| `auth_permission` | document | permission déclarée par un module (identifiant = code, une seule portée) ; niveau d'assurance minimal ; `app_password` : utilisable par un mot de passe d'application (portée organisation et AAL 1 seulement), posé par le module propriétaire |
| `auth_role` | document | rôle de l'installation ou propre à une organisation ; portée `installation` / `organization` |
| `auth_organization_invitation` | document | invitation expirante ; seule l'empreinte BLAKE3 du jeton est conservée, illisible hors session système |
| `auth_invitation_claim` | document | demande d'acceptation (empreinte du jeton présenté) vérifiée par un événement de la base, qui crée l'adhésion et écrit l'issue |
| `auth_code_issuance` | document | journal des émissions de codes (plafond d'envoi par adresse et usage), purgé après un jour |
| `auth_policy` | document | politique (mots de passe, verrouillage, sessions, codes, renouvellement, double facteur — exigé, méthodes, rôles qui l'exigent, essais, nombre de codes de secours, ancienneté d'une action sensible —, invitations, inscription, mots de passe d'application) de l'installation et surcharges par organisation |
| `auth_session` | document | session relue à chaque contrôle des droits : sujet identité **ou** application, nature (`interactive`, `service`, `api_key`, `app_password`), organisation active, appareil (`client`), emplacement de la clé du jeton, expirations absolue et d'inactivité, niveau d'assurance (`aal`), méthodes (`amr`), dernière authentification (`authenticated_at`) |
| `auth_credential` | document | moyens d'authentification : mot de passe (empreinte Argon2id scellée, historique), TOTP (secret scellé, en attente puis actif, dernier pas utilisé), passkeys (clé publique sérialisée par `webauthn-rs`, nom, identifiant WebAuthn unique pour l'installation) ; partie secrète illisible hors session système |
| `auth_recovery_code` | document | codes de secours (empreinte HMAC illisible), une génération à la fois, usage unique |
| `auth_required_action` | document | action imposée avant toute session (`verify_email`, `update_password`, `accept_terms`) |
| `auth_flow` | document | parcours persisté (connexion — dont `mfa_required` —, inscription, vérification, récupération, changement d'adresse, connexion par passkey, enrôlement, réauthentification), machine d'état par type, expiration courte, état scellé d'une cérémonie passkey lu une seule fois |
| `auth_one_time_code` | document | code à 6 chiffres (HMAC-SHA256 avec la clé `code_pepper`) et lien (BLAKE3), tentatives limitées, usage unique |
| `auth_pending_address_change` | document | changement d'adresse en attente de confirmation |
| `auth_refresh_token` | document | jeton de renouvellement (empreinte BLAKE3), famille, usage unique, réutilisation détectée |
| `auth_login_failure` | document | échecs de connexion par identifiant et par adresse IP (empreintes), verrouillage temporaire ; compteurs séparés pour les mots de passe d'application (`app_password_ip`, `app_password_identifier`) |
| `auth_signing_key` | document | clés de signature des jetons (emplacements `a` / `b`) et clé `code_pepper`, scellées, garde de réutilisation d'un emplacement |
| `auth_application` | document | application (`spa`, `native`, `machine`) de l'installation ou d'une organisation, `client_id`, durées des jetons |
| `auth_application_secret` | document | secret client (empreinte), plusieurs par application (rotation sans coupure) |
| `auth_api_key` | document | clé d'API personnelle (empreinte), permissions limitées à celles du propriétaire |
| `auth_app_password` | document | mot de passe d'application (empreinte HMAC illisible) : titulaire, organisation, nom de l'appareil, permissions et protocoles choisis (non modifiables), expiration, dernier usage, révocation définitive (motif, auteur) ; écriture par la session système seulement |
| `auth_app_password_use` | document | journal regroupé des connexions : une ligne par mot de passe, protocole et adresse IP (logiciel, première et dernière tentative, connexions acceptées, refus de protocole et dernier refus) |
| `auth_member_of` | **relation** identité → organisation | adhésion |
| `auth_has_role` | **relation** identité, adhésion ou application → rôle | rôle d'installation (identité, application sans organisation) ou d'organisation (adhésion, supprimé avec elle ; application de l'organisation) |
| `auth_role_includes` | **relation** rôle → rôle | rôles composites, sans cycle |
| `auth_role_grants` | **relation** rôle → permission | permissions d'un rôle (même portée) |

Unicité « par installation ou par organisation » : champ `scope_key` (`installation` ou clé de
l'organisation), un index unique ignorant les valeurs absentes.

## 2. Contrôle des droits (pour tous les modules)

* `fn::auth_context({})` : `{ system, identity, application, session, organization, permissions, aal }`.
* `fn::auth_has_permission({ permission, tenant })` : booléen, jamais d'erreur, utilisable dans
  une clause `PERMISSIONS`. Permission d'installation : portée par le jeton. Permission
  d'organisation : portée par le jeton **et** `tenant` = organisation active de la session.
* La session (`$auth`) est relue à chaque appel : révoquée, expirée (absolue ou inactivité),
  antérieure au `not_before` de l'identité, identité inactive, ou version des droits du jeton
  (`pv`) dépassée → aucun droit, même sur une connexion WebSocket restée ouverte.
* Session d'application (compte de service) : application active, session postérieure à son
  `not_before`, version des droits à jour ; mêmes codes `AUTH_SESSION_*`.
* Session issue d'une clé d'API ou d'un mot de passe d'application (décision P5) : révoquée dans
  la même transaction que ce moyen (motif `api_key_revoked` ou `app_password_revoked`, événement
  `auth.session.revoked` ; `AUTH_SESSION_REVOKED` dès l'opération suivante, même sur une
  connexion restée ouverte), supprimée avec lui ou avec son titulaire (référence en cascade), et
  jamais plus longue que lui : son expiration est bornée à la création par celle du moyen, qui ne
  change plus ensuite (`AUTH_SESSION_EXPIRED`). La session seule dit donc si le moyen est encore
  valide : `fn::auth_session_valid` et `fn::auth_session_check` ne relisent ni la clé ni le mot
  de passe.
* **Règles reprises par `lyxal_mail` (décision P6).** La règle de lecture par fiche de
  `lyxal_mail` (`mail_message`, `mail_tombstone`) recopie, pour son coût,
  les règles de validité d'une session au lieu d'appeler `fn::auth_session_valid` : état de la
  session et expirations (absolue et d'inactivité), sujet actif (identité ou application),
  session postérieure au `not_before` du sujet, version des droits du jeton (`pv`) à jour,
  permission portée par le jeton. Écart accepté ; toute évolution de ces règles dans
  `lyxal_auth` met à jour la règle de `lyxal_mail` dans le même changement.
* Session système (root de l'hôte) : tous les droits.
* Tout retrait de droit (adhésion supprimée ou suspendue, rôle retiré, permission ou inclusion
  retirée d'un rôle) incrémente `permissions_version` des identités concernées par un événement
  de la base, après l'écriture : l'appelant qui retire ses propres droits n'est pas bloqué.
* Organisation suspendue ou supprimée : sessions ouvertes sur elle révoquées avec leurs jetons de
  renouvellement, droits de ses membres périmés (événement de la base).
* **Administrateur d'organisation** (`auth.member.manage`) : il ne gère qu'un membre de sa seule
  organisation sans rôle d'installation (`fn::auth_org_admin_can_manage`, compteurs
  `membership_count` et `installation_role_count` tenus par les événements de la base). Il ne
  modifie ni identifiant ni adresse (le premier de chaque type seulement, à la création), ni les
  champs de sécurité (`state`, `available_aal`, `not_before`, `permissions_version`,
  `last_login_at`, `schema`), réservés à `auth.identity.manage` et aux événements de la base.
* Les règles des tables s'appliquent aussi aux écritures directes (connexion SurrealDB avec le
  jeton d'accès) : invitation acceptée seulement avec son jeton, clé d'API créée aux conditions
  de `fn::auth_api_key_create` et jamais réactivée.

Permissions du socle (une portée par code) :

| Installation | Organisation |
| :--- | :--- |
| `auth.organization.manage`, `auth.identity.manage`, `auth.identity.read`, `auth.role.manage`, `auth.policy.manage`, `auth.application.manage`, `auth.self.manage` (accordée à toute identité : ses sessions, clés d'API, adresses) | `auth.organization.settings.manage`, `auth.member.manage`, `auth.member.read`, `auth.organization.role.manage`, `auth.organization.policy.manage`, `auth.organization.application.manage`, `auth.session.manage` |

Rôles du socle : `platform_admin` (installation), `organization_admin` et `organization_member`
(organisation ; `organization_member` attribué par défaut).

Modules branchés sur ce contrôle : `lyxal_catalogue` (`catalogue.item.read`,
`catalogue.item.manage`, `catalogue.master.write`, rôle `catalogue_sync`) et
`lyxal_pipeline_ingestion` (`ingestion.*`, rôles `ingestion_operator`, `ingestion_qualifier`,
`ingestion_steward`, compte de service `lyxal-catalogue-sync`) ; voir leurs `README.md`.

Un module déclare ses permissions dans son seed, de façon rejouable et non destructive :

```surql
IF !record::exists(auth_permission:⟨notification.read⟩) THEN (
    CREATE auth_permission:⟨notification.read⟩ CONTENT { code: "notification.read", module: "lyxal_notification", scope: "organization", description: { fr: "…", en: "…" } }
) END;
```

Une permission que les logiciels de courrier, d'agenda ou de contacts doivent pouvoir exercer
par un mot de passe d'application (§3 ter) est déclarée avec `app_password: true` (portée
organisation, AAL 1 ; `fn::auth_permission_register` le contrôle).

## 3. Connexion, sessions et jetons

* **Mots de passe** : Argon2id (`lyxal_crypto::password`), empreinte scellée par identité ;
  politique (longueur 12 à 128, classes, historique) contrôlée avant toute écriture ; mots de
  passe divulgués refusés (`AUTH_PASSWORD_COMPROMISED`, liste embarquée `data/`, voir
  `data/README.md`) ; empreinte réhachée si ses paramètres sont dépassés.
* **Aucune énumération des comptes** : identifiant inconnu → même erreur
  (`AUTH_CREDENTIALS_INVALID`) après vérification contre une empreinte factice ; récupération :
  code factice (même travail, même plafond d'envoi, aucun message) pour une adresse inconnue ou
  un compte inactif.
* **Anti-force-brute** : échecs comptés par identifiant (même inconnu) et par adresse IP ; au
  seuil de la politique, verrouillage temporaire (`AUTH_TOO_MANY_ATTEMPTS`) ; une connexion
  réussie remet le compteur de l'identifiant à zéro. La vérification du mot de passe actuel
  (changement de mot de passe ou d'adresse) est comptée de même. Derrière un proxy inverse,
  l'adresse du client vient de `X-Forwarded-For` seulement depuis un proxy de confiance
  (configuration `server.trusted_proxies` de l'hôte).
* **Actions imposées** : une action en attente met le parcours de connexion en
  `action_required`, **après** le second facteur si l'identité en a un ; aucune session avant
  qu'elles soient faites.
* **Parcours** : inscription sur invitation ou par lien d'installation (premier administrateur,
  refusé s'il en existe déjà un), vérification d'adresse (rattachement automatique par domaine
  vérifié), récupération (toutes les sessions révoquées), changement d'adresse (mot de passe
  actuel exigé, code envoyé à la nouvelle adresse, événement vers l'ancienne).
* **Codes et liens** : code à 6 chiffres et lien de 32 octets (`OsRng`), stockés en empreinte ;
  chaque code présenté est compté avant la comparaison (5 essais) ; au plus 1 code par minute,
  3 par heure et 10 par jour pour une adresse et un usage (journal `auth_code_issuance`) ; au
  plus 30 parcours non authentifiés par minute et par adresse IP ; jeton des liens dans le
  fragment (`#token=`), jamais envoyé au serveur par le navigateur ;
  le secret `{ action_url, code }` voyage scellé dans `auth.verification.requested` /
  `auth.recovery.requested` sous le contexte
  `with_tenant("lyxal_installation", "lyxal_auth", <type d'événement, « . » → « _ »>, <event_id>, "secret")`,
  par le champ transitoire `delivery` (jamais enregistré, même chiffré).
* **Jeton d'accès** : JWT HS256 de 15 min (politique), signé par `lyxal_crypto::hmac` avec la
  clé de l'emplacement actif ; claims `ac` (`lyxal_auth_a|b`), `ns`, `db`, `id` (session),
  `sub`, `tenant`, `permissions`, `pv`, `aal`, `iss` (`lyxal_auth`), `aud` (`lyxal`), `jti`,
  `iat`, `exp`, tous vérifiés par l'hôte. SurrealDB l'accepte par
  `DEFINE ACCESS lyxal_auth_a|b … TYPE RECORD WITH JWT ALGORITHM HS256 … AUTHENTICATE` (session
  contrôlée par `fn::auth_session_valid`), puis contrôle la session à chaque opération.
* **Renouvellement** : jeton opaque à usage unique (famille) ; un jeton déjà utilisé révoque la
  session (`AUTH_REFRESH_REUSED`, événement `auth.refresh.reused`). L'expiration d'inactivité
  est repoussée, jamais l'expiration absolue. Défauts (OWASP ASVS niveau 2) : inactivité
  30 min, absolue et renouvellement 12 h ; une organisation peut les raccourcir, jamais les
  allonger au-delà de l'installation.
* **Rotation des clés** : deux accès en alternance ; la nouvelle clé va dans l'emplacement
  inactif, refusé (`AUTH_SIGNING_KEY_ROTATION_TOO_SOON`) tant que des jetons signés par
  l'ancienne clé de cet emplacement peuvent être valides (désactivation + cache de 30 s +
  durée maximale d'un jeton) ; `force` écrase une clé compromise.
* **Applications** : secret client → session `service` sans renouvellement
  (`client_credentials`) ; révoquer un secret invalide les sessions de service antérieures ;
  clé d'API → session `api_key` aux permissions de la clé, bornées par celles du propriétaire,
  durée d'un jeton d'accès sans dépasser l'expiration de la clé ; révoquer la clé révoque ses
  sessions.
* **Purge** (`AuthPurge::run`, par paquets, interrompue entre deux paquets à l'arrêt ; rend son
  bilan ; l'hôte la fait exécuter toutes les 15 min par `lyxal_scheduler`, tâche `auth.purge`
  qu'il déclare lui-même, `lyxal_auth` ne dépendant pas du planificateur) : parcours,
  codes, sessions et jetons expirés, compteurs d'échecs, invitations expirées, TOTP jamais
  confirmés, demandes d'acceptation et journal d'émission des codes de plus d'un jour, mots de
  passe d'application révoqués ou expirés depuis plus de 30 jours, journal de leurs connexions
  plus vieux que `app_password.log_days`.
* **Purge des supprimés** : une organisation ou une identité passée à l'état `deleted` reçoit
  `deleted_at` (posé par la base) ; après la durée de conservation de l'installation
  (`retention.deleted_days`, 30 jours par défaut, de 1 à 365), la purge publie
  `auth.organization.purged` / `auth.identity.purged` (identifiant seulement) puis la supprime
  physiquement. Ses données suivent par les références déclarées : `CASCADE` (identifiants,
  adresses, moyens d'authentification, sessions, adhésions, rôles, invitations, applications,
  politique, données des modules sur leurs champs `tenant`) ou `UNSET` (traces : `inviter`,
  `accepted_by`, `invited_by`, `granted_by`, la trace reste sans désigner la personne).
* **Langue des messages** : l'hôte résout toute erreur, y compris une erreur métier renvoyée par
  SurrealQL, dans la langue choisie par `fn::i18n_locale_resolve` (`lyxal_i18n`) parmi le trait
  `locale` de l'identité du jeton, la langue de son organisation active (`auth_organization.locale`,
  étiquette BCP 47) et `Accept-Language` (par poids) ; langue par défaut de l'installation sinon.

## 3 bis. Double facteur et niveau d'assurance

* **Niveau d'assurance** (Kratos) : `auth_identity.available_aal` recalculé à chaque changement
  de moyen (2 dès qu'un TOTP ou une passkey actif existe) ; la session porte `aal`, calculé
  depuis ses méthodes (`amr`) : 2 dès qu'un second facteur y figure.
* **Connexion en deux temps** : mot de passe juste et second facteur actif → parcours
  `mfa_required` (méthodes utilisables), aucune session avant le second facteur. La base refuse
  d'ailleurs toute session interactive sur le seul mot de passe à une identité qui a un second
  facteur ou à qui il est exigé (`AUTH_MFA_REQUIRED`).
* **TOTP** (`lyxal_crypto::totp`) : secret de 20 octets scellé sur l'identifiant du moyen, URI
  `otpauth://` affichée une fois, actif après un premier code juste, fenêtre ±1 pas,
  **anti-rejeu** par pas (mise à jour conditionnelle).
* **Passkeys** (`webauthn-rs` 0.6) : second facteur, ou **connexion sans mot de passe** (clé
  découvrable, vérification de l'utilisateur exigée) qui vaut AAL2. Partie de confiance tirée
  de l'adresse publique (`passkey_rp_id` pour la surcharger). État de cérémonie scellé dans le
  parcours, lu une seule fois ; compteur et indicateurs de sauvegarde mis à jour ; clé dont le
  compteur recule refusée et signalée (`auth.passkey.clone_detected`).
* **Codes de secours** : 10 codes (politique) de 10 caractères sans caractères ambigus (`OsRng`),
  affichés une fois, empreinte HMAC, consommation atomique ; ils complètent un second facteur.
* **Tentatives** : `mfa.max_attempts` essais par parcours (puis parcours échoué) ; échecs comptés
  par identité et verrouillés comme le mot de passe (`AUTH_TOO_MANY_ATTEMPTS`) ; message unique
  `AUTH_MFA_INVALID`.
* **Double facteur exigé** : politique (`mfa.required`), organisation (`mfa_required`, à
  l'entrée dans l'organisation), rôle (`mfa.required_roles`, `platform_admin` à l'installation)
  → action `configure_mfa` ; l'enrôlement se fait depuis le parcours de connexion, puis la
  session s'ouvre en AAL2.
* **Actions sensibles** (`fn::auth_assurance_check`, utilisable par tout module) : AAL la plus
  haute disponible et authentification de moins de `mfa.privileged_max_age_seconds` (15 min) —
  gestion des facteurs, mot de passe, adresse, clés d'API, révocation d'une autre session ;
  sinon `AUTH_AAL_INSUFFICIENT` / `AUTH_REAUTHENTICATION_REQUIRED`, résolus par la
  **réauthentification** (second facteur si l'identité en a un, mot de passe sinon), seule à
  mettre à jour `authenticated_at`.
* **Niveau minimal par permission** : `auth_permission.min_aal` (1 par défaut) ; une
  permission d'AAL2 n'est accordée qu'à une session AAL2, relue en base à chaque contrôle.
* **Dernier facteur** protégé quand le double facteur est exigé (`AUTH_MFA_LAST_FACTOR`) ;
  **remise à zéro** par un administrateur (`auth.identity.manage`, ou `auth.member.manage` de
  son organisation) : facteurs et codes supprimés, sessions révoquées, `configure_mfa` posée.
* **Alertes de sécurité** : chaque ajout ou retrait de facteur, génération ou utilisation de
  code de secours, changement de mot de passe et clé clonée publie un événement adressé au
  titulaire, envoyé par `lyxal_notification`.

## 3 ter. Mots de passe d'application

Un logiciel de courrier, d'agenda ou de contacts (Thunderbird, Apple Mail, Outlook, DAVx⁵…)
envoie un identifiant et un mot de passe à chaque connexion et ne sait pas répondre à un second
facteur. L'utilisateur crée donc, depuis son compte, un mot de passe propre à chaque appareil,
limité à quelques droits d'une organisation et aux protocoles du logiciel qu'il configure,
révocable à tout moment. Modèle (comportement
seulement) : Stalwart et RustiCal ([`MODELE_SOURCES.md`](MODELE_SOURCES.md)). Ce module fournit
la création, la gestion et la vérification ; les serveurs des protocoles (`lyxal-groupware`,
lots 3 et suivants du programme courrier) appellent la vérification sous la clé applicative
partagée avec `lyxal-server` : dépôt authentifié des ports 587 et 465 (`AppProtocol::Smtp`,
permission `mail.send` déclarée par `lyxal_mail`), IMAP, POP3 et ManageSieve
(`AppProtocol::Imap`, `Pop3`, `ManageSieve`, permission `mail.mailbox.access`).

* **Protocoles** : liste fermée, une seule source en SurrealQL
  (`fn::auth_app_password_protocols` : `dav` pour CalDAV et CardDAV, `imap`, `jmap`,
  `managesieve`, `pop3`, `smtp` pour le dépôt authentifié — le port 25 n'accepte jamais de mot
  de passe d'application), qui borne les champs et les entrées ; pendant Rust `AppProtocol`
  (`AppProtocol::ALL`, comparé à la base par un essai). `dav` et `jmap` peuvent être choisis
  avant d'être servis.

* **Mot de passe** : 20 signes tirés par `OsRng` dans un alphabet sans ambiguïté
  (`23456789abcdefghjkmnpqrstuvwxyz`, environ 99 bits), affichés en 4 groupes de 5
  (`7kq2m-x9tab-hc4wp-3nrfe`), rendus **une seule fois**. À la saisie, majuscules, espaces et
  tirets sont ignorés ; tout autre caractère ou une longueur fausse est refusé sans recherche en
  base (l'échec est compté). Empreinte : HMAC-SHA256 (clé `code_pepper`) de
  `lyxal_auth.app_password:` suivi de la forme normalisée, cherchée par son index unique ; pas
  d'Argon2id (un tirage de 99 bits ne se devine pas, et chaque requête d'agenda le vérifierait).
* **Identifiant** : l'adresse e-mail de connexion du compte ; elle doit désigner le titulaire du
  mot de passe (pas d'emprunt d'identité).
* **Création** (action sensible) : session **interactive**, AAL la plus haute disponible et
  authentification de moins de 15 min ; organisation active exigée
  (`AUTH_APP_PASSWORD_ORGANIZATION_REQUIRED`) ; permissions non vides, détenues dans cette
  organisation (droits recalculés en base) **et** déclarées utilisables par leur module
  (`auth_permission.app_password`), donc jamais `auth.*` ni une permission d'AAL 2
  (`AUTH_APP_PASSWORD_PERMISSION_NOT_ALLOWED`, liste dans les détails) ; **protocoles**
  choisis, au moins un, sans doublon, de la liste fermée (sinon `AUTH_INVALID_PARAMETERS`,
  `fields.protocols`, rapport de `lyxal_core`), sans valeur par défaut ; permissions et
  protocoles rangés triés et **non modifiables** (`READONLY` : en changer, c'est créer un autre
  mot de passe et révoquer l'ancien) ; nombre maximal de
  mots de passe actifs par personne et par organisation (`AUTH_APP_PASSWORD_LIMIT_REACHED`) ;
  expiration facultative, au plus la durée maximale de la politique, qui s'applique si aucune
  n'est donnée (`AUTH_APP_PASSWORD_EXPIRY_TOO_LONG`). Alerte au titulaire.
* **Connexion** (hôte des protocoles, session système) : connexion chiffrée exigée
  (`AUTH_APP_PASSWORD_INSECURE_TRANSPORT`, avant tout calcul) ; adresse IP bloquée refusée
  (`AUTH_TOO_MANY_ATTEMPTS`) ; mot de passe inconnu ou présenté avec l'identifiant d'une autre
  identité : échec compté (`AUTH_APP_PASSWORD_INVALID`) ; mot de passe révoqué ou expiré :
  refusé **sans** compter (un ancien appareil ne bloque pas l'adresse d'un bureau) ; protocole
  absent de ceux du mot de passe : `AUTH_APP_PASSWORD_PROTOCOL_NOT_ALLOWED`, refusé **sans**
  compter (Thunderbird mal réglé qui présente en SMTP le mot de passe d'IMAP ne bloque pas
  l'adresse), aucune session ni jeton, refus noté au journal, aucun événement ; l'hôte répond
  au logiciel comme pour un mauvais mot de passe (rien n'est confirmé à un voleur) ;
  désactivés par la politique (`AUTH_APP_PASSWORD_DISABLED`) ; identité ou organisation
  inactive, adhésion suspendue : refus sans révocation. Droits = permissions du mot de passe ∩
  permissions déclarées utilisables ∩ permissions encore détenues ; aucune :
  `AUTH_APP_PASSWORD_NO_PERMISSION` (le mot de passe est gardé, le droit peut revenir).
* **Session `app_password`** : AAL 1, `amr` `[app_password]`, sans jeton de renouvellement,
  **une par mot de passe**, partagée par ses connexions (reprise s'il lui reste plus de 5 min,
  sinon nouvelle ; durée `app_password.session_seconds`, 12 h par défaut, jamais au-delà de
  l'expiration du mot de passe) ; jeton d'accès de
  15 min, accepté par l'accès SurrealDB `lyxal_auth_a|b` : l'hôte ouvre une connexion
  SurrealDB au nom de l'utilisateur, le logiciel n'envoie que son mot de passe.
  **Renouvellement** sans le mot de passe pour une connexion longue (IMAP en veille), droits
  recalculés, sans contrôle du protocole (la session n'a été ouverte que par un protocole
  permis, et les protocoles ne changent jamais) ; session expirée : `AUTH_SESSION_EXPIRED`, le
  logiciel se reconnecte. Le mot de
  passe n'ouvre ni la console, ni l'API de `lyxal-server`, ni la gestion du compte.
* **Essais** : par adresse IP (empreinte), au-delà de `app_password.ip_max_failures` (20)
  échecs dans la fenêtre `lockout.window_seconds`, adresse bloquée `lockout.lock_seconds` pour
  les mots de passe d'application seulement (événement `auth.app_password.ip_locked`) ; par
  identifiant, compté **sans jamais bloquer** (sinon un tiers couperait la messagerie de
  quelqu'un), événement `auth.app_password.failed` au seuil `identifier_alert_failures` (50), une
  fois par fenêtre. Ces compteurs sont séparés de ceux de la console.
* **Journal** : une ligne par mot de passe, protocole et adresse IP (adresse en clair, logiciel,
  première et dernière tentative, connexions acceptées, refus de protocole et date du dernier),
  créée à la première tentative acceptée ou refusée pour son protocole, gardée
  `app_password.log_days` (90 jours) ; un refus ne change pas le dernier usage du mot de passe ;
  aucun événement par connexion.
* **Révocation** (définitive, garde de la base) : par le titulaire (pas une action sensible), par
  un administrateur (`auth.identity.manage`, ou `auth.member.manage` pour les mots de passe de
  son organisation active ; action sensible) ; d'office à la récupération du compte, à la remise
  à zéro du double facteur et à la sortie de l'organisation — pas au changement volontaire du
  mot de passe principal. Ses sessions sont révoquées dans la même transaction. Alerte au
  titulaire sauf quand il l'a faite lui-même.
* **Politique** (thème `app_password`) : `enabled` (oui), `max_per_identity` (20),
  `max_lifetime_days` (aucune), `session_seconds` (12 h) : une organisation ne peut que
  restreindre (activés si l'installation **et** l'organisation les activent, plafonds au plus
  petit) ; `ip_max_failures`, `identifier_alert_failures`, `log_days` : installation seulement.
  Les désactiver révoque les sessions `app_password` de leur portée et garde les mots de passe.
* **Mémoire courte** (`AppPasswordService`) : une vérification réussie est gardée jusqu'à une
  minute avant l'expiration de son jeton, par empreinte, identifiant, protocole et adresse IP
  (10 000 entrées au plus, les plus anciennes sortent ; aucun échec gardé), pour HTTP Basic qui
  renvoie le mot de passe à chaque requête. La révocation reste effective à l'opération suivante
  (la base relit la session) ; une révocation par le service oublie aussitôt ses entrées.

## 4. Fonctions publiques

| Domaine | Fonctions |
| :--- | :--- |
| Contexte | `auth_context`, `auth_has_permission`, `auth_session_valid`, `auth_shares_organization`, `auth_org_admin_can_manage`, `auth_org_admin_first_identifier`, `auth_org_admin_first_address` |
| Organisations | `auth_organization_create` (avec administrateur), `_get`, `_list`, `_update`, `_set_state` |
| Domaines | `auth_organization_domain_add`, `_get`, `_verify` (session système), `_update`, `_remove`, `_list` |
| Membres | `auth_organization_member_add`, `_remove`, `_set_state`, `_list`, `_check` (contrat d'adhésion des autres modules : `{ member, state }`, droits contrôlés avant la lecture : session système, `auth.organization.manage`, `auth.member.read` dans l'organisation ou l'identité elle-même), `_roles` (contrat des rôles d'une adhésion pour les autres modules : `{ member, roles }`, codes des rôles de l'adhésion active, mêmes droits), `auth_member_addresses` (adresses vérifiées d'un membre actif), `auth_address_members` (membres actifs à qui sont des adresses), `auth_members_permitted` (membres qui ont une permission), `auth_member_names` (noms affichés de membres actifs, par identifiant ; inconnu, suspendu ou d'une autre organisation : absent), les quatre pour la session système des autres modules, `auth_membership_create`, `auth_is_last_admin` |
| Identités | `auth_identity_schema_save`, `_get`, `auth_identity_create`, `_get`, `_list`, `_update_traits`, `_set_state`, `auth_identity_derive`, `auth_locale_candidates` (langues de la personne puis de l'organisation, pour les autres modules) |
| Permissions | `auth_permission_register` (création seule), `_update`, `_list` |
| Rôles | `auth_role_create`, `_update`, `_list`, `_permission_set`, `_permission_grant`, `_include_set`, `auth_role_assign`, `_unassign`, `auth_role_can_manage`, `auth_role_target`, `auth_role_holders`, `auth_identity_permissions` |
| Invitations | `auth_invitation_create`, `_accept`, `_revoke`, `_list` |
| Politique | `auth_policy_get` (effective), `auth_policy_save`, `auth_policy_value` |
| Mots de passe, actions imposées | `auth_password_credential_get`, `auth_password_set`, `auth_required_action_add`, `_list`, `_complete` |
| Parcours | `auth_flow_start`, `_load`, `_get`, `_submit`, `auth_flow_states`, `auth_code_issue`, `auth_code_verify`, `auth_registration_start`, `_complete`, `auth_setup_start`, `auth_address_verify`, `auth_address_change_request`, `_confirm`, `auth_domain_auto_join` |
| Sessions | `auth_session_open`, `_create`, `_refresh`, `_revoke`, `_revoke_all`, `_switch_organization`, `_list`, `_check`, `auth_subject_permissions`, `auth_login_failure_status`, `_check`, `_record`, `_reset` |
| Applications, clés d'API | `auth_application_can`, `_create`, `_update`, `_list`, `_secret_add`, `_secret_revoke`, `_permissions`, `auth_service_session_create`, `auth_service_session_open` (session système seulement : session d'un compte de service interne à l'hôte, sans secret), `auth_api_key_create`, `auth_api_key_create_allowed` (règle de la table), `_list`, `_revoke`, `auth_api_key_session_create` |
| Clés de signature, purge | `auth_signing_key_get_active`, `auth_signing_key_rotate`, `auth_purge` |
| Double facteur | `auth_mfa_factor_list`, `auth_mfa_totp_begin`, `_secret_get`, `_activate`, `_step_use`, `auth_mfa_passkey_save`, `_find`, `_list_for`, `_update`, `_rename`, `_flag`, `auth_mfa_recovery_codes_replace`, `auth_mfa_recovery_code_use`, `auth_mfa_factor_remove`, `auth_mfa_reset`, `auth_mfa_failure_check`, `_record`, `_reset`, `auth_mfa_actor`, `auth_mfa_enrolled`, `auth_mfa_publish`, `auth_mfa_required`, `auth_mfa_methods` |
| Assurance, réauthentification | `auth_login_requirements`, `auth_assurance_check`, `auth_assurance_state`, `auth_session_reauthenticate`, `auth_flow_state_save`, `auth_flow_state_take` |
| Mots de passe d'application | `auth_app_password_create`, `_list`, `_uses`, `_revoke`, `_eligible` (aide à la création : permissions que l'appelant peut donner et protocoles qui peuvent être choisis, `{ permissions, protocols }`), `_verify`, `_session_renew`, `_failure_record`, `_permitted` (session système : parmi 500 mots de passe et 500 sessions au plus, ceux qui donnent encore une permission par un protocole ; un mot de passe absent, révoqué ou expiré est tu de la même façon) ; internes : `auth_app_password_protocols` (liste fermée des protocoles), `auth_app_password_allowed`, `_session_open`, `_log`, `_revoke_all`, `auth_login_failure_count` |

Les fonctions de parcours, de session, de clés, de purge et d'écriture des seconds facteurs sont
réservées à la **session système** de l'hôte : elles reçoivent des empreintes et des résultats
de vérification calculés en Rust, et l'acteur (session de l'utilisateur ou parcours de
connexion) dont la base revérifie les droits, l'AAL et l'ancienneté.

Entrées validées et nettoyées par `lyxal_core` ; erreurs `AUTH_*` (master data `error/`) ;
toute écriture vérifiée (`AUTH_WRITE_FORBIDDEN`). Un identifiant ou un domaine déjà utilisé par
une identité ou une organisation **invisible** pour l'appelant est détecté par l'index unique
(`INSERT IGNORE`), sans rien révéler de son propriétaire.

## 5. Événements

`auth.organization.created`, `auth.organization.state_changed`, `auth.identity.created`,
`auth.identity.state_changed`, `auth.organization.purged`, `auth.identity.purged`, `auth.member.added`, `auth.member.removed`, `auth.role.assigned`,
`auth.role.unassigned`, `auth.invitation.created`, `auth.invitation.accepted`,
`auth.invitation.revoked`, `auth.session.created`, `auth.session.revoked`, `auth.login.failed`
(empreinte de l'identifiant, jamais l'identifiant), `auth.identity.locked`, `auth.refresh.reused`,
`auth.verification.requested`, `auth.recovery.requested`, `auth.password.changed`,
`auth.address.changed`, `auth.application.created`, `auth.api_key.created`,
`auth.api_key.revoked`, `auth.mfa.enrolled`, `auth.mfa.removed`,
`auth.mfa.recovery_codes_generated`, `auth.mfa.recovery_code_used`, `auth.mfa.failed`
(empreinte de l'identité), `auth.passkey.clone_detected`, `auth.session.reauthenticated`,
`auth.app_password.created` (permissions et protocoles), `auth.app_password.revoked` (motif,
auteur), `auth.app_password.ip_locked` (empreinte de l'adresse), `auth.app_password.failed` (empreinte
de l'identifiant, au seuil) —
publiés dans la transaction de la mutation. Aucun code, jeton, secret ni mot de passe en clair
dans une charge utile ; les alertes de sécurité (`auth.mfa.*` sauf `failed`,
`auth.passkey.clone_detected`, `auth.password.changed`, `auth.app_password.created`,
`auth.app_password.revoked`) portent `recipient_email`, `recipient_locale` et `recipient_name`.
Aucun mot de passe d'application ni son empreinte dans une charge utile.

`auth.invitation.created` suit le contrat de `lyxal_notification` (son `README.md` §4) : le lien
d'acceptation y voyage **scellé** (`enc:v2`) sous le contexte
`with_tenant(<clé de l'organisation>, "lyxal_auth", "auth_invitation_created", <event_id>, "secret")`.
Il arrive dans le champ transitoire `delivery` (illisible), publié puis effacé dans la même
transaction : il n'est jamais enregistré.

## 6. Rust

* `AuthStore` : appels typés (`LyxalSurrealCall`) ; modèles et `XxxParams` dans `models/`. Un
  appel en conflit d'écriture transitoire de SurrealDB est rejoué 8 fois au plus par
  `lyxal_surreal::ConflictReplay` ; toute autre erreur est rendue telle quelle.
* `InvitationService` : jeton de 32 octets (`OsRng`), empreinte `blake3_hex`, lien scellé par
  `CryptoEngine`, identifiant d'événement UUID v7 alloué avant le scellement.
* `DomainVerifier` : jeton de défi ; vérification sur la session système de l'hôte (nom du
  domaine relu en base, lecture TXT par `HickoryTxtLookup` / `hickory-resolver`, empreintes
  transmises à la base).
* `AccessService` : connexion, actions imposées, renouvellement, révocation, changement
  d'organisation, mot de passe, parcours (inscription, récupération, vérification, changement
  d'adresse), comptes de service (dont `internal_service_token` : jeton d'un compte de service
  interne à l'hôte, sans secret ni renouvellement), clés d'API, lien d'installation ; `authenticate` identifie
  l'appelant d'un jeton d'accès (signature vérifiée avec la clé de son emplacement, puis
  session contrôlée par `fn::auth_session_check`).
* `SessionVerifier` : le seul contrôle d'un jeton d'accès (`authenticate`), sans le reste d'`AccessService`, qui s'en
  sert ; pour un hôte qui ne connecte personne par jeton mais en lit un.
* `SigningKeyService` : clés générées (`OsRng`), scellées sous
  `SecretContext::global("lyxal_auth.<usage>")`, relues au plus toutes les 30 s ; accès
  `lyxal_auth_a|b` définis ; rotation.
* `MfaService` : TOTP (`lyxal_crypto::totp`), codes de secours (`OsRng`, HMAC `code_pepper`),
  passkeys (`webauthn-rs` : enregistrement, second facteur, connexion sans mot de passe), états
  de cérémonie scellés sous `with_tenant("lyxal_installation", "lyxal_auth", "auth_flow",
  <parcours>, "webauthn_state")`, secret TOTP sous `… "auth_credential", <moyen>, "totp")`.
  `AccessService` l'orchestre : connexion en deux temps (`LoginOutcome::MfaRequired`,
  `complete_login_mfa`), connexion par passkey, réauthentification (`ReauthProof`), acteurs
  (`session_actor`, `login_actor`), exigence d'action sensible (`require_fresh`).
* `AppPasswordService` (`AccessService::app_passwords()`) : `create` (`AppPasswordRequest` :
  nom, permissions, protocoles, expiration ; mot de passe tiré par `OsRng`, rendu une fois dans
  `AppPasswordIssued`), `authenticate` (`AppPasswordAttempt` :
  identifiant, mot de passe, `AppProtocol`, appareil, logiciel, connexion chiffrée →
  `AppPasswordLogin` : jeton d'accès, session, mot de passe), `renew`, `revoke`
  (`AppPasswordTarget`) ; mémoire courte bornée sous `tokio::sync::Mutex`, sans tâche de fond.
  C'est l'API de l'hôte des protocoles ; tout refus est une `AuthError` (`AUTH_*`), que l'hôte
  traduit en échec du protocole sans détail.
* `PasswordService`, jetons (`access_token`, jetons opaques et empreintes) dans `services/`.
* `AuthModule` (`LyxalModule`), `AuthHealthCheck` (`ModuleHealthCheck`, « dégradé » si l'hôte ne
  sert pas la connexion), `AuthPurge` (opération de purge ; aucun `LyxalWorker`).

Hébergé par `lyxal-server` (`build.rs`, `src/modules/auth.rs`) : routes `/api/v1/auth/*` (dont
la gestion des mots de passe d'application ; aucune authentification HTTP Basic sur l'hôte),
commandes `admin setup` et `auth rotate-signing-key` (README du serveur).

## 7. Vérification

* Banc SurrealQL `tests/*.test.surql` (contexte, socle, organisations, identités, rôles,
  membres, invitations, domaines, politique, mots de passe, parcours, sessions, applications,
  clés, seconds facteurs, assurance, mots de passe d'application), exécuté par
  `scripts/ci/test_lyxal_modules.py`.
* Tests Rust `tests/it/` sur le moteur embarqué : jeton accepté par l'accès SurrealDB puis
  refusé après révocation, verrouillage, réutilisation d'un jeton de renouvellement,
  récupération par le code scellé de l'événement, actions imposées, compte de service, clé
  d'API, rotation ; premier administrateur obligé de configurer un TOTP, TOTP et codes de
  secours (anti-rejeu, usage unique), parcours échoué, passkeys avec l'authentificateur logiciel
  de `webauthn-rs` (second facteur, rejeu refusé, connexion sans mot de passe),
  réauthentification ; mots de passe d'application (jeton accepté par l'accès SurrealDB et
  limité aux permissions du mot de passe, mémoire courte, connexion non chiffrée et saisie au
  mauvais format refusées, protocole non permis refusé sans compter et sans servir la mémoire
  courte d'un autre protocole, `AppProtocol::ALL` égal à la liste de la base, renouvellement
  après retrait d'un droit, révocation effective sur la même connexion).
* Serveur SurrealDB 3.3.4 réel (`scripts/ci/test_all.sh`) : jeton accepté sur une connexion
  WebSocket, puis plus aucun droit sur **cette même connexion** après révocation.
* `scripts/ci/ci_local.sh`.
