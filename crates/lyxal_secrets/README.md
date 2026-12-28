# `lyxal_secrets` — coffre-fort des secrets applicatifs

Module du Noyau Technique de Lyxal OS : conserve les secrets applicatifs (clés de fournisseurs,
identifiants de canaux, jetons, secrets de signature) et contrôle qui les lit. Les modèles et les
décisions du CTO sont dans [`MODELE_SOURCES.md`](MODELE_SOURCES.md), l'exploitation (sauvegarde,
clé maîtresse, urgence, compromission) dans [`PROCEDURES.md`](PROCEDURES.md), les évolutions dans
[`ROADMAP.md`](ROADMAP.md).

## État actuel

Le **socle SurrealQL** (fiches, versions, étiquettes, états, droits, ticket de lecture, journal
chaîné, événements, clés des organisations), le **service Rust** (scellement et ouverture des
valeurs par `lyxal_crypto`, clés par organisation, lecture tracée avant remise, interface des
autres modules, maintenance, module et sonde de santé) et le **cycle de vie** (alertes
d'échéance, rappel et rotation en quatre étapes sans coupure, rotation d'urgence, essai sans
bascule, rotation planifiée des clés d'organisation) et les **accès avancés** (accès temporaires
par secret ou par dossier, demandes d'accès et de changement approuvées, protections, accès
d'urgence tracé) et le **partage à usage unique** (copie scellée par une clé que seul le lien
porte) sont en place, avec les **routes HTTP** de l'hôte, ainsi que la sorte **`managed_token`**
des jetons renouvelés par un module (`lyxal_connect`) : deux versions, journal allégé, résumé
journalier.

SurrealDB 3.3.4 ne chiffre rien et ne déclenche rien sur une lecture : une valeur n'entre dans la
base que scellée (`enc:v2`, AES-256-GCM), la clé reste hors de la base, et la lecture d'une
valeur passe par un ticket tracé au journal avant toute remise.

Manifeste : `lyxal_secrets` 0.1.0, dépendances `lyxal_core`, `lyxal_error`, `lyxal_event`,
`lyxal_auth`. Hébergé par `lyxal-server` (`SecretsModule`, maintenance exécutée par `lyxal_scheduler` (tâche `secrets.maintenance` déclarée par l'hôte) avec un registre de rotateurs vide, sonde,
routes `/api/v1/secrets/*` au nom de l'appelant : valeurs seulement dans les corps `POST`, réponses
`Cache-Control: no-store`, ouverture d'un partage sans jeton).

## Clés

```text
clé maîtresse du coffre-fort (LYXAL__SECRETS__MASTER_KEY ; ancienne clé en lecture seule pendant une rotation)
   └── clés de chaque organisation, une par usage : 32 octets tirés par rand_core::OsRng
       (SecretBytes), scellés par la clé maîtresse et rangés dans secrets_tenant_key
          ├── usage « secrets » : chaque version, scellée par la clé de son organisation
          └── usage « files » : la clé de chaque fichier chiffré d'un module de l'hôte
              (lyxal_storage, bucket chiffré), par FileKeys
```

* La clé maîtresse est propre au coffre-fort, distincte de la clé applicative partagée de
  l'hôte (`MasterKeys` : clé active et, pendant une rotation, l'ancienne en `DecryptOnly`).
* Une organisation (ou l'installation) a une clé active **par usage** (`purpose`) : `secrets`,
  créée à la première valeur écrite, et `files`, créée au premier fichier chiffré. Budget de
  scellements, rotation et cloisonnement séparés : la clé des fichiers scelle une clé par
  fichier (un message de courrier, par exemple) sans consommer le budget de celle des secrets.
  Identifiant : `<organisation>-<16 chiffres hexadécimaux>` (`<organisation>-files-<…>` pour
  l'usage `files`), présent dans chaque enveloppe. Contexte de scellement :
  `SecretContext::with_tenant(<organisation> ou "lyxal_installation", "lyxal_secrets",
  "secrets_tenant_key", <identifiant de clé>, "key_<usage>")` : une clé rangée sous un usage ne
  s'ouvre pas sous un autre.
* Contexte de scellement d'une version : `SecretContext::with_tenant(<organisation> ou
  "lyxal_installation", "lyxal_secrets", "secrets_version", "<clé du secret>:<numéro>",
  "value")`. Une enveloppe recopiée vers un autre secret, une autre version ou une autre
  organisation ne s'ouvre pas (`SECRETS_VALUE_CORRUPTED`).
* Le trousseau d'une organisation pour un usage est reconstruit à chaque opération
  (`EncryptionKey::import`, `KeyRingBuilder`, `StaticKeyResolver`, `CryptoEngine`) depuis ses
  clés `active` et `decrypt_only` ; aucune clé d'organisation n'est gardée en mémoire au-delà de
  l'opération, sauf par le cache facultatif des clés « fichiers » ci-dessous.
* **Clés de fichiers** (`FileKeys`, session système) : `seal(organisation, &StreamKey,
  &SecretContext)` scelle la clé d'un fichier par la clé « fichiers » active (créée au premier
  fichier) ; `open` la rouvre (clé détruite : `SECRETS_TENANT_KEY_UNAVAILABLE` ; enveloppe
  recopiée d'un autre fichier ou d'une autre organisation : `SECRETS_VALUE_CORRUPTED`) ;
  `reseal` la rescelle par la clé active après une rotation. Le contexte (identité de la fiche du
  fichier) est fourni par le module qui range les fichiers ; le coffre-fort ne lit aucune de ses
  tables. `seal_hmac_key` / `open_hmac_key` font de même pour une clé HMAC d'un module (clé de
  recherche d'une boîte du courrier, lot 9, décision Q1 du CTO : `HmacKey::seal` / `open` de
  `lyxal_crypto`), cache compris ; `reseal` la rescelle comme une clé de fichier.
* **Registre des utilisateurs** (`secrets_key_user`) : chaque module qui scelle par la clé
  « fichiers » se déclare dans son seed (`fn::secrets_key_user_declare({ module })`, rejouable) ;
  `FileKeys::new(store, clé maîtresse, module)` porte son nom (`for_module` : même cache, autre
  module) et un module non déclaré n'ouvre aucun trousseau (`SECRETS_KEY_USER_UNKNOWN`). Après une
  rotation, chaque module liste les clés retirées qu'il n'a pas libérées (`retired`), rescelle ses
  enveloppes, puis libère la clé (`release`, `fn::secrets_tenant_key_release`) ; elle est détruite
  dans la transaction de la dernière libération. Utilisateurs : `lyxal_storage` (clés des
  fichiers), `lyxal_mail` (clés de recherche des comptes, clé de hachage de l'anti-spam). Un module
  déclaré qui n'est plus hébergé retient les anciennes clés : elles restent lisibles, jamais
  perdues.
* **Cache des clés « fichiers »** (`FileKeys::with_cache`, facultatif, activé par l'hôte `lyxal-groupware` ;
  décisions M19 et S13 du programme courrier). Mesure du 26 novembre 2026 (serveur SurrealDB
  3.3.4 en mémoire, `ws://`) : `seal` et `open` coûtent chacun environ 2,5 ms, presque entièrement
  la lecture du trousseau en base (`fn::secrets_tenant_key_ring`), soit 7 % d'une remise de
  courrier (13 ms et 15 % avant que cette fonction ne contrôle ses paramètres par
  `fn::validation_fields_execute`). Avec le cache, une clé
  « fichiers » ouverte est gardée en mémoire **60 secondes** au plus
  (`FILE_KEY_CACHE_SECONDS`), par module, organisation et identifiant de clé, **1 024 entrées** au plus
  (`FILE_KEY_CACHE_ENTRIES` ; cache plein : entrées échues retirées, puis la plus ancienne),
  dans un `SecretBytes` effacé à l'éviction. Il ne sert qu'à **ouvrir** (`open`) : une ouverture
  servie par le cache ne lit plus la base. Il ne sert **jamais à sceller** : seule la clé
  `active` scelle, et une clé retirée par une rotation faite sur un autre nœud peut être
  détruite dès que l'hôte dit qu'aucun fichier ne l'utilise ; `seal` et `reseal` relisent donc
  toujours le trousseau en base (leur coût ne change pas). Une clé `decrypt_only` s'ouvre depuis
  le cache jusqu'à l'expiration de son entrée ; une clé détruite en disparaît au plus tard 60 s
  après sa destruction, et aussitôt sur le nœud qui la détruit (`destroy`). Usage `files`
  seulement : la clé « secrets » n'est jamais gardée. Sans clé maîtresse, rien ne s'ouvre, cache
  compris. Relevé : `FileKeys::cache_stats()` (succès, échecs, entrées) ; aucun contenu de clé
  au journal ni dans `Debug`.
* **Rotation de la clé « secrets » d'une organisation** (sur demande, droit
  `secrets.settings.manage`, ou à échéance de `tenant_key_rotation_days`) : nouvelle clé
  active, l'ancienne ne sert plus qu'à relire ; la maintenance rescelle toutes les versions
  (`reencrypt_if_needed`, puis `fn::secrets_version_reseal`), puis détruit l'ancienne.
* **Rotation de la clé « fichiers »** (à échéance de `files_key_rotation_days`, 365 jours par
  défaut) : la maintenance la remplace ; chaque module utilisateur (nettoyage de `lyxal_storage`,
  tâche `mail.maintenance` de `lyxal_mail`) rescelle ses enveloppes puis la libère ; elle est
  détruite quand tous l'ont libérée.
* **Rotation de la clé maîtresse** : la nouvelle est fournie comme clé active, l'ancienne à côté
  en lecture seule ; la maintenance rescelle les clés des organisations de tous usages
  (`fn::secrets_tenant_key_rewrap`) ; la sonde annonce la fin, puis l'ancienne est retirée.
* Une organisation supprimée emporte ses clés et ses secrets (`REFERENCE ON DELETE CASCADE`).
* Sans clé maîtresse, le module est dégradé : les fiches restent consultables, aucune valeur
  n'est écrite ni lue (`SECRETS_CRYPTO_UNAVAILABLE`).

## Service Rust

| Élément | Rôle |
| :--- | :--- |
| `SecretsStore` | un appel typé d'une ligne par fonction `fn::secrets_*` (`call_fn`) ; ceux qui transportent une enveloppe ou une clé scellée sont internes au crate |
| `SecretsService::put` | fiche lue avec les droits de l'appelant, taille contrôlée (`max_value_bytes`), noms des clés d'une valeur JSON objet (jamais les valeurs), valeur scellée pour le numéro suivant, `fn::secrets_version_add` ; une écriture concurrente (`SECRETS_VERSION_CONFLICT` ou conflit de transaction) est relue et rescellée, trois essais au plus ; avec `expected_version` (dernier numéro connu), aucun nouvel essai |
| `SecretsService::reveal` | `fn::secrets_read_begin` (session de l'appelant, ticket tracé) → `fn::secrets_read_envelope` (session système) → ouverture → `SecretBytes` ; un refus de la base ou une enveloppe illisible est journalisé au nom de l'appelant (`fn::secrets_audit_denied`) |
| `SecretsService::rotate_tenant_key` | droit contrôlé par `fn::secrets_tenant_key_rotate_allowed` (session de l'appelant), nouvelle clé rangée par la session système |
| `SecretRotator`, `RotatorRegistry` | rotateur d'un module de l'hôte qui sait changer un identifiant chez un service extérieur : `create` (nouvelle valeur), `install`, `test`, `retire` (avant-dernière valeur, au mieux) ; erreurs `RotatorError` (code seul, nouvel essai ou non) ; registre vide par défaut, un rotateur au plus par fiche |
| `RotationRunner` | fait avancer une rotation réservée depuis l'étape atteinte : nouvelle valeur écrite en `pending` par `put`, installation, test, bascule ; valeurs lues par le chemin tracé, le rotateur annoncé comme consommateur ; un échec passe par `fn::secrets_rotation_fail` |
| `SecretsService::share_create`, `share_open` | partage : clé de 32 octets tirée par `OsRng`, copie scellée (contexte lié à l'organisation et à l'empreinte de la clé), empreinte HMAC-SHA256 de la clé (`lyxal_crypto::hmac`), mot de passe haché par Argon2id ; la clé n'est rendue qu'une fois, dans le lien. Ouverture : empreinte vérifiée par `verify_hmac_sha256` (temps constant), mot de passe, organisation si le lien y est réservé (droit `secrets.installation.manage` pour un partage de l'installation), puis ouverture consommée et copie ouverte ; tout refus est `SECRETS_SHARE_UNAVAILABLE` |
| `SecretsService::propose` | nouvelle valeur d'un secret protégé : scellée et écrite en version `proposed` (jamais servie avant l'application), puis demande de changement ouverte au nom de l'appelant |
| `SecretsService::rotate_now`, `check_rotation` | rotation immédiate (dont l'urgence ; sans rotateur, l'urgence coupe la version courante et la rotation échoue aussitôt, `SECRETS_ROTATOR_UNAVAILABLE`) ; essai sans bascule de la valeur en service, outil du worker et de la session système (pas de route HTTP) |
| `SecretsClient` | lecture et écriture des modules de l'hôte par organisation et chemin, session système, module annoncé comme consommateur ; jetons renouvelés par le module (sorte `managed_token`) : `create_managed_token`, `write_managed_token`, `seal_managed_token` (prochaine version scellée, écrite par le module dans sa transaction gardée), `read_managed_token` (sans ticket : `fn::secrets_managed_token_read` ; un refus est journalisé), `delete_managed_token` (purge immédiate) |
| `FileKeys`, `SealedFileKey`, `FileKeyCacheStats` | clés des fichiers chiffrés des modules de l'hôte (session système) : `seal`, `open`, `seal_hmac_key`, `open_hmac_key` (clé HMAC d'un module), `reseal`, `retired` (clés « fichiers » retirées que ce module n'a pas libérées), `release` (ce module ne s'en sert plus), `for_module` ; `context_tenant` (organisation du contexte de scellement) ; `with_cache` (cache facultatif des ouvertures, 60 s, 1 024 entrées), `cache_stats` ; enveloppe au `Debug` masqué |
| `SealedTexts`, `SealedText`, `ResealReport` | textes chiffrés d'un module (objets d'agenda, fiches de contact) : une clé neuve à chaque écriture, liée à l'organisation et à l'enregistrement, scellée par la clé « fichiers » ; `reseal_retired` rescelle par lots après une rotation, puis libère l'ancienne clé |
| `SecretsMaintenance` | maintenance, une opération (`run`) interrompue entre deux éléments à l'arrêt ; aucun `LyxalWorker` : l'hôte la fait exécuter toutes les 10 min par `lyxal_scheduler` (tâche `secrets.maintenance` qu'il déclare lui-même, `lyxal_secrets` ne dépendant pas du planificateur) : purge à échéance, alertes d'échéance et rappels de rotation, démarrage des rotations dues qu'un rotateur sait faire, rotation des clés d'organisation échues (« secrets » et « fichiers »), avancement des rotations réservées, expiration des demandes et retrait des accès finis, expiration des partages, rescellement des versions puis des clés d'organisation, destruction des clés « secrets » inutilisées, résumé journalier des `managed_token` ; bilan `MaintenanceReport` |
| `SecretsModule`, `SecretsHealthCheck` | descripteur du module ; sonde : base joignable, clé maîtresse présente, clés scellées par une clé maîtresse absente du trousseau (dégradé), rescellements en attente |
| `SecretsError` | code `SECRETS_*` de la base, ou cause constatée par le service (`SECRETS_CRYPTO_UNAVAILABLE`, `SECRETS_VALUE_TOO_LARGE`, `SECRETS_VALUE_CORRUPTED`, `SECRETS_TENANT_KEY_UNAVAILABLE`) ; jamais de valeur |

Valeurs et clés ne circulent qu'en `SecretBytes` (effacés de la mémoire à la libération) ;
enveloppes et clés scellées dans des types internes au crate, sans `Serialize`, au `Debug`
masqué.

## Tables

| Table | Rôle |
| :--- | :--- |
| `secrets_settings` | réglages de l'installation, surchargés par organisation : versions conservées (10), délai avant purge (30 jours, de 7 à 90), protection contre la purge (irréversible), taille maximale d'une valeur (64 Kio, 1 Mio au plus), visibilité par défaut (`restricted`), alerte avant échéance (30 jours), rotation des clés d'organisation « secrets » et « fichiers » (`tenant_key_rotation_days`, `files_key_rotation_days` : 365 jours, de 30 à 3650, 0 : désactivée), durée d'un accès temporaire (8 h par défaut, 90 jours au plus), expiration d'une demande sans réponse (7 jours), approbations d'une demande d'accès (1), durée d'un partage (24 h par défaut, 7 jours au plus) et ouvertures (10 au plus) |
| `secrets_secret` | fiche d'un secret, sans valeur : chemin unique par organisation (`notification/smtp/password`), type, description, propriétaire, contact, consommateurs prévus, étiquettes libres, métadonnées, visibilité, échéance, période et prochaine date de rotation, dernière rotation, alertes déjà envoyées, dernier essai sans bascule, état, étiquettes de version ; pour un `managed_token`, compteurs d'activité depuis le dernier résumé journalier (`token_writes`, `token_reads`, `token_activity_from`, `last_token_write_at`, `last_token_read_at`) |
| `secrets_version` | version : numéro, enveloppe scellée (illisible pour tout utilisateur), identifiant de clé, noms des clés d'une valeur JSON, état |
| `secrets_read_ticket` | ticket de lecture : usage unique, 60 secondes |
| `secrets_audit`, `secrets_audit_head` | journal chaîné par organisation, en ajout seul ; tête de chaîne |
| `secrets_rotation` | rotation d'un secret : état (`started`, `created`, `installed`, `tested`, puis `succeeded`, `failed` ou `cancelled`), urgence, motif, nouvelle et ancienne version, échecs et prochain essai, réservation par un worker, auteur ; une seule en cours par secret |
| `secrets_grant` | accès temporaire en plus des droits `lyxal_auth` : organisation, bénéficiaire (identité ou application), chemin d'un secret ou d'un dossier, opérations (`list`, `read_value`, `write`, `delete`), début et fin, motif, auteur, demande d'origine, urgence, retrait |
| `secrets_request` | demande d'accès (`access`) ou de changement d'un secret protégé (`change` : `value`, `rollback`, `disable`, `delete`, `destroy`) : demandeur, objet, motif, approbations requises et reçues, état (`pending`, `approved`, `rejected`, `cancelled`, `expired`, `applying`, `applied`), échéance ; une demande de changement ouverte par secret |
| `secrets_policy` | protection d'un secret ou d'un dossier : approbations requises (1 à 5), opérations protégées, durée maximale d'un accès demandé |
| `secrets_share` | partage à usage unique : copie scellée (illisible), empreinte de la clé du lien (illisible), hachage du mot de passe facultatif (illisible), source (secret et version, ou texte), ouvertures permises et faites, essais faux, réservé à l'organisation ou non, échéance, état (`active`, `consumed`, `expired`, `revoked`, `destroyed`) |
| `secrets_tenant_key` | clé d'une organisation ou de l'installation, scellée par la clé maîtresse : usage (`secrets` ou `files`), identifiant, clé maîtresse qui la scelle, état (`active`, une seule par portée et par usage ; `decrypt_only` ; `destroyed`, matière effacée) ; identifiant et état lisibles par l'écriture, la liste et les accès temporaires d'écriture de l'organisation, clé scellée illisible, aucune écriture utilisateur |

Aucune table n'a de `CHANGEFEED` ni d'historique natif : une version détruite disparaît vraiment.

## Règles

* **États d'un secret** : `active` ↔ `disabled` ; → `deleted` (suppression douce, date de purge
  posée) ; `deleted` → état d'avant (restauration) ou purge. Purge anticipée : permission
  `secrets.secret.purge`, refusée si l'organisation ou l'installation a activé la protection
  contre la purge (même pour la session système), sauf pour un `managed_token` supprimé par la
  session système (voir plus bas).
* **Versions** : numéro suivant obligatoire (`SECRETS_VERSION_CONFLICT` sinon : aucune écriture
  n'en écrase une autre) ; `enabled` ↔ `disabled` ; `destroyed` (enveloppe effacée,
  irréversible), refusé sur une version étiquetée. Au-delà du nombre de versions conservées,
  les plus anciennes sans étiquette sont détruites.
* **Étiquettes** : `current` (lue par défaut, jamais retirée), `previous` (posée quand `current`
  change), `pending` (rotation), étiquettes libres ; 20 au plus. Retour arrière : déplacer
  `current`.
* **Enveloppe** : jamais lisible par un utilisateur (`SELECT`, `WHERE`, `LIVE`, fonctions) ;
  remplacée seulement par le rescellement après une rotation de clé (session système ou worker),
  ou effacée à la destruction.
* **Lecture d'une valeur** : `fn::secrets_read_begin` contrôle les droits et l'état, puis crée un
  ticket ; sa création écrit l'entrée `secret.read` du journal dans la même transaction. Seule la
  session système échange le ticket contre l'enveloppe et son contexte de scellement
  (`fn::secrets_read_envelope`). Un humain ne lit qu'un secret `revealable`, avec le niveau
  d'assurance le plus haut et une authentification récente (`fn::auth_assurance_check`) ; un
  programme lit avec `secrets.value.read`, et seulement s'il figure parmi les consommateurs prévus
  quand la fiche en liste : identifiant de son application (`auth_application:…`, d'après
  `fn::auth_context`), ou nom du module annoncé par la session système.
* **Sorte `managed_token`** (jeton écrit et renouvelé par un module de l'hôte, décision L30 du
  plan des connecteurs) : créée par la session système seulement, avec **un seul** consommateur
  (le module, ex. `lyxal_connect`), visibilité `restricted`, sans période de rotation ; la sorte
  ne se prend ni ne se quitte après la création (`SECRETS_KIND_RESERVED`). Ses versions ne sont
  écrites que par la session système, à l'étape `current` ; **2 versions** gardées (`current` et
  `previous`), quel que soit `max_versions`. La première version et la création sont journalisées
  comme d'ordinaire ; ensuite, chaque nouvelle version et la destruction de l'avant-dernière ne
  laissent **ni entrée de journal ni événement** : elles sont comptées sur la fiche
  (`token_writes`, `last_token_write_at`). **Écriture gardée par le consommateur** :
  `SecretsClient::seal_managed_token` scelle la prochaine version sans l'écrire (`SealedVersion`,
  enveloppe liée au numéro suivant, `Debug` masqué) ; le module l'écrit par le contrat public
  `fn::secrets_version_add` dans sa propre transaction, sous sa propre garde (réservation du
  renouvellement de `lyxal_connect`) : un écrivain en retard reçoit `SECRETS_VERSION_CONFLICT` et
  ne remplace jamais une valeur plus récente ; clé de l'organisation changée entre-temps :
  `SECRETS_TENANT_KEY_CONFLICT` (resceller). Le consommateur lit la version `current` **sans
  ticket** (`fn::secrets_managed_token_read`, session système) : lecture comptée au plus une fois
  par minute (`token_reads`, `last_token_read_at`), aucune entrée `secret.read` ; les contrôles
  restent ceux d'une lecture (secret actif, non expiré, version active, consommateur dans la
  liste) et un refus est journalisé (`fn::secrets_audit_denied`). Une personne ne lit jamais un
  `managed_token`. La maintenance écrit, pour chaque jeton dont l'activité comptée a commencé un
  jour précédent (UTC), **une entrée `token.activity` par jour** (écritures, lectures inscrites,
  première et dernière heure, versions en cours) et remet les compteurs à zéro ; le journal reste
  chaîné et vérifiable. Désactivation, suppression, rescellement et refus restent journalisés.
  **Suppression** par le consommateur (`fn::secrets_managed_token_delete`, session système, après
  la révocation du jeton chez le fournisseur) : la fiche passe par `deleted` (entrée
  `secret.delete`) puis est **purgée aussitôt** avec ses versions (entrée `secret.purge`), **sans
  protection contre la purge** (point 5 du sous-plan §8.8 du plan des connecteurs, validé par le
  CTO le 2026-11-30).
* **Destruction immédiate d'un secret ordinaire par son seul consommateur**
  (`fn::secrets_consumer_secret_destroy`, session système ; décision du CTO, §8.6 du plan des
  connecteurs) : après la suppression de ce qu'il protège (connexion, point d'arrivée de
  webhook), un module détruit le secret qu'il a rangé pour lui seul — fiche `restricted` dont
  la liste des consommateurs est exactement ce module — comme un `managed_token` : `deleted`
  (entrée `secret.delete`, date de purge égale à la suppression ; une fiche déjà en
  suppression douce voit sa date de purge avancée) puis purgée aussitôt avec ses versions
  (entrée `secret.purge`), sans protection contre la purge. Un secret partagé avec d'autres
  modules, ou lisible plus largement, garde la suppression douce et la protection
  (`SECRETS_CONSUMER_NOT_ALLOWED`) ; un `managed_token` passe par
  `fn::secrets_managed_token_delete` (`SECRETS_KIND_RESERVED`).
* **Échéances** : la maintenance signale une seule fois l'échéance proche (délai d'alerte des
  réglages), l'échéance atteinte et la rotation due (`fn::secrets_due_mark`) ; une nouvelle
  échéance ou une nouvelle date de rotation remet ces alertes à zéro. Une clé d'organisation plus
  ancienne que la période de rotation de sa portée est changée par la maintenance.
* **Rotation** (modèle AWS) : `started` → `created` (la nouvelle valeur est écrite en version
  `pending` ; la maintenance n'écrit une version qu'à cette étape) → `installed` (activée chez le
  service extérieur) → `tested` → `succeeded` : `current` passe sur la nouvelle version,
  l'ancienne devient `previous`, la prochaine date est recalculée. Jusqu'à la bascule, la valeur en
  service ne change pas. Un échec est réessayé 3 fois (1 min, 10 min, 1 h) à l'étape atteinte,
  puis la rotation échoue et l'étiquette `pending` est retirée. Une seule rotation en cours par
  secret ; la maintenance la réserve juste avant d'y travailler (jeton renouvelé à chaque étape ; seul son détenteur la fait avancer), elle reprend après un arrêt ou une réservation expirée.
  Annulation par l'écriture. Rotation d'urgence : décision d'une personne (droit d'écriture,
  assurance la plus haute et récente) ou d'un programme qui a le droit d'écriture ; la version
  courante est désactivée tout de suite, avant toute autre étape.
* **Essai sans bascule** : le résultat d'un test de la valeur en service (`ok`, code d'erreur) est
  posé sur la fiche, journalisé et publié.
* **Accès temporaires** : un droit en plus de ceux de `lyxal_auth`, jamais à leur place, pour un
  secret ou un dossier (chemin et `folder` : couvre `<dossier>/…`, jamais `<dossier>-autre/…`),
  des opérations et une durée toujours limitée ; il ne vaut que dans une session de son
  organisation. `fn::secrets_can` et les droits des tables le prennent en compte ; la liste des
  secrets ne montre que ceux qu'il couvre. Réglages, journal, purge, restauration et gestion des
  accès restent réservés aux droits `lyxal_auth`. Accordé et retiré par
  `secrets.access.manage`, jamais à soi-même : on passe par une demande approuvée par un autre, ou
  par l'accès d'urgence.
* **Demandes** : une demande d'accès est accordée (accès créé) dès que le nombre d'approbations
  requis est atteint ; un refus la clôt ; sans réponse, elle expire. On n'approuve jamais sa propre
  demande.
* **Protections** : sur un chemin protégé, remplacer la valeur en service, revenir en arrière,
  désactiver, supprimer ou détruire une version (hors conservation) passe par une demande de
  changement : la nouvelle valeur est écrite en version `proposed` (jamais en service avant),
  approuvée par N gestionnaires des accès, puis appliquée par son auteur avec ses droits.
  L'écriture directe est refusée (`SECRETS_APPROVAL_REQUIRED`), y compris dans les tables. La
  session système, le worker (rotation automatique) et la rotation d'urgence ne sont pas soumis ;
  la première valeur d'un secret non plus.
* **Urgence** : `secrets.access.emergency` (aucun rôle d'office) permet de s'accorder un accès
  d'une heure au plus, ou d'appliquer un changement protégé avant les approbations, avec un
  motif et l'assurance la plus haute et récente ; journalisé et publié.
* **Partages** : une copie (valeur d'un secret qu'on peut révéler, ou texte saisi) scellée par
  une clé aléatoire que seul le lien porte ; la base ne garde que l'enveloppe, l'empreinte de la
  clé et le hachage du mot de passe, effacés dès que le partage n'est plus actif. Ouvertures
  limitées (1 par défaut, 10 au plus), échéance (24 h, 7 jours au plus), mot de passe facultatif,
  ouverture réservée à l'organisation en option (aux gestionnaires de l'installation pour un
  partage de l'installation) ; 5 essais faux détruisent le partage ; une
  erreur d'ouverture ne dit jamais ce qui est faux (`SECRETS_SHARE_UNAVAILABLE`). Seule la
  session système charge, compte et consomme.
* **Journal** : une entrée par opération (réglages, création, modification, états, versions,
  étiquettes, rescellement, lecture, lecture refusée, création, retrait, rescellement et
  destruction des clés d'organisation, alertes d'échéance, rotations et leurs étapes, essais sans
  bascule, accès accordés, retirés et d'urgence, demandes et décisions, protections, partages et leurs
  ouvertures), avec l'auteur, le type de session et l'adresse ; chaque
  entrée porte l'empreinte de la précédente (`fn::security_audit_entry`), le rang est unique par
  organisation, et les champs sont figés. Une entrée modifiée, retirée ou recréée par une session
  système est détectée par `fn::secrets_audit_verify`. Jamais de valeur.
* Les gardes (`DEFINE EVENT`) appliquent les mêmes règles à une écriture directe dans les tables
  (fiches, versions, tickets, rotations, accès, demandes, protections, partages) : date de purge
  tirée des réglages et toujours présente sur un secret supprimé, version jamais supprimée tant
  que son secret existe, auteur et champs de décision égaux à l'appelant, urgence avec
  l'assurance requise, étiquette `pending` réservée au worker, nouvelle version jamais mêlée à un
  changement de fiche, aucun accès accordé à soi-même hors demande approuvée ou urgence.

## Droits (`lyxal_auth`)

| Permission | Portée | Donne |
| :--- | :--- | :--- |
| `secrets.secret.list` | organisation | lire les fiches et les versions, sans valeur |
| `secrets.value.read` | organisation | lire une valeur |
| `secrets.secret.write` | organisation | créer, modifier une fiche, ajouter une version, déplacer une étiquette, désactiver, réactiver, démarrer (dont l'urgence) et annuler une rotation |
| `secrets.secret.delete` | organisation | supprimer (douce), détruire une version |
| `secrets.secret.restore` | organisation | restaurer |
| `secrets.secret.purge` | organisation | purger avant la date de purge |
| `secrets.audit.read` | organisation | lire et vérifier le journal |
| `secrets.settings.manage` | organisation | réglages de l'organisation |
| `secrets.installation.manage` | installation | secrets, journal et réglages de l'installation |
| `secrets.access.manage` | organisation | accorder et retirer des accès temporaires, approuver ou refuser les demandes, protéger des secrets |
| `secrets.access.emergency` | organisation | s'accorder un accès d'urgence (1 h au plus) ou appliquer un changement protégé avant les approbations |
| `secrets.share.create` | organisation | créer, lister et retirer des partages à usage unique |
| `secrets.worker` | installation | compte de service : purge à échéance, rescellement, échéances, rotations planifiées et leurs étapes, rotation des clés d'organisation |

`organization_admin` reçoit les permissions d'organisation (dont `secrets.share.create`) sauf `secrets.value.read`,
`secrets.secret.purge` et `secrets.access.emergency`, attribuées explicitement ; `platform_admin` reçoit
`secrets.installation.manage` ; `secrets.worker` n'est attribuée à aucun rôle.

## Fonctions publiques (`fn::secrets_*($params: object)`)

| Domaine | Fonctions |
| :--- | :--- |
| Réglages | `secrets_settings_get`, `secrets_settings_set` |
| Fiches | `secrets_secret_create`, `_update`, `_get`, `_list`, `_disable`, `_enable`, `_delete`, `_restore`, `_purge` |
| Versions | `secrets_version_add`, `_list`, `_label`, `_disable`, `_enable`, `_destroy`, `_reseal` |
| Lecture | `secrets_read_begin`, `secrets_read_envelope` (session système) |
| Journal | `secrets_audit_list`, `secrets_audit_verify`, `secrets_audit_denied` (session système) |
| Clés | `secrets_tenant_key_ring`, `_create` (par usage), `_rewrap`, `_destroy` (clé « secrets »), `_retired` (clés retirées d'un usage), `_release` (clé « fichiers » libérée par un module), `secrets_rewrap_list` (session système ou worker) ; `secrets_tenant_key_rotate_allowed` (droit de réglage) ; `secrets_key_user_declare` (session système) |
| Rotation | `secrets_rotation_begin`, `_cancel`, `_get` ; `_claim`, `_step`, `_finish`, `_fail`, `_check_record` (worker ou session système) |
| Accès | `secrets_grant_create`, `_revoke`, `_list`, `secrets_access_emergency` |
| Demandes | `secrets_request_access`, `_change`, `_approve`, `_reject`, `_cancel`, `_apply`, `_get`, `_list` |
| Protections | `secrets_policy_set`, `_delete`, `_list` |
| Partages | `secrets_share_create`, `_list`, `_revoke` ; `_load`, `_fail`, `_consume` (session système) |
| Worker | `secrets_purge_due`, `secrets_due_list`, `secrets_due_mark`, `secrets_access_due`, `secrets_share_due`, `secrets_managed_token_activity` (résumé journalier des `managed_token`) |
| Jetons des modules | `secrets_managed_token_read` (session système, consommateur annoncé, sans ticket), `secrets_managed_token_delete` (session système : suppression et purge immédiate), `secrets_consumer_secret_destroy` (session système : secret ordinaire du seul consommateur, suppression et purge immédiate) |

Toutes renvoient `fn::result_ok` ou `fn::error_result` ; entrées validées par
`fn::validation_object_execute` de `lyxal_core` (`fn::secrets_tenant_key_ring`, lue à chaque fichier
chiffré : `fn::validation_fields_execute`) ; écritures vérifiées (`SECRETS_WRITE_FORBIDDEN`).

## Erreurs (`SECRETS_*`)

`parametres` : `SECRETS_INVALID_PARAMETERS`. `permissions` : `SECRETS_PERMISSION_DENIED`,
`SECRETS_WRITE_FORBIDDEN`. `secrets` : `SECRETS_SECRET_NOT_FOUND`, `_EXISTS`, `_STATE_INVALID`,
`_DISABLED`, `_DELETED`, `_EXPIRED`, `SECRETS_PURGE_PROTECTED`, `SECRETS_KIND_RESERVED` (sorte
`managed_token` réservée à la session système, ou changement de sorte). `versions` :
`SECRETS_VERSION_NOT_FOUND`, `_CONFLICT`, `_STATE_INVALID`, `_LABELED`, `SECRETS_LABEL_INVALID`,
`SECRETS_ENVELOPE_INVALID`. `lecture` : `SECRETS_REVEAL_FORBIDDEN`,
`SECRETS_CONSUMER_NOT_ALLOWED`, `SECRETS_READ_TICKET_INVALID`. `cles` :
`SECRETS_CRYPTO_UNAVAILABLE`, `SECRETS_VALUE_TOO_LARGE`, `SECRETS_VALUE_CORRUPTED`,
`SECRETS_TENANT_KEY_UNAVAILABLE`, `SECRETS_TENANT_KEY_CONFLICT`,
`SECRETS_KEY_USER_UNKNOWN`. `rotation` :
`SECRETS_ROTATION_IN_PROGRESS`, `_NOT_FOUND`, `_STATE_INVALID`, `_TEST_FAILED`,
`SECRETS_ROTATOR_UNAVAILABLE`. `acces` : `SECRETS_GRANT_NOT_FOUND`, `_INVALID`,
`SECRETS_REQUEST_NOT_FOUND`, `_STATE_INVALID`, `_SELF_APPROVAL`, `_ALREADY_DECIDED`,
`SECRETS_CHANGE_IN_PROGRESS`, `SECRETS_APPROVAL_REQUIRED`, `SECRETS_POLICY_NOT_FOUND`.
`partage` : `SECRETS_SHARE_NOT_FOUND`, `_UNAVAILABLE`, `_INVALID`.

## Événements (`lyxal_event`)

`secrets.secret.created`, `.updated`, `.disabled`, `.enabled`, `.deleted`, `.restored`,
`.purged`, `.expiring`, `.expired`, `.rotation_due` ; `secrets.version.created`, `.disabled`,
`.enabled`, `.destroyed`, `.labeled` ; `secrets.rotation.started`, `.succeeded`, `.failed`,
`.cancelled`, `.checked` ; `secrets.access.granted`, `.revoked`, `.emergency` ;
`secrets.request.created`, `.approved`, `.rejected`, `.cancelled`, `.expired`, `.applied` ;
`secrets.policy.updated` ; `secrets.share.created`, `.opened`, `.consumed`, `.expired`,
`.revoked`, `.destroyed`. Charge : organisation, identifiant et chemin du secret, numéro de
version ou étiquettes, échéance, rotation et code d'erreur, auteur ; jamais de valeur.

## Tests

Banc SurrealQL (`tests/*.test.surql`, exécuté par `scripts/ci/test_lyxal_modules.py`) : fiches,
versions, lecture (dont double facteur), journal (dont falsification), droits, réglages,
fonctions internes, clés des organisations (dont clés « fichiers » : trousseau séparé, clés retirées, modules utilisateurs et libération) et refus journalisés, échéances et rotations (dont celle des clés « fichiers »), accès, demandes, protections et urgence, partages, sondes de l'audit de clôture ; jetons des modules (`managed_token` : création réservée, deux versions, aucune entrée par écriture ni lecture, compteurs, résumé journalier, refus journalisés, purge immédiate malgré la protection, chaîne vérifiée ; destruction immédiate d'un secret ordinaire par son seul consommateur et ses refus) ; 289 assertions.

Tests Rust (`tests/it/`, base embarquée, sessions de personnes et de programmes par jetons de
test) : valeur écrite puis relue, 64 Kio acceptés et au-delà refusés, enveloppe recopiée ou
altérée, écritures concurrentes, rotation des clés d'organisation et de la clé maîtresse,
organisation supprimée, fonctionnement sans clé maîtresse, lectures refusées journalisées,
double facteur, consommateurs, sonde, maintenance arrêtée par l'annulation, aucune valeur dans les
`Debug` et les erreurs, rotation complète sans coupure, nouvel essai et échec définitif, reprise
après interruption, urgence avec et sans rotateur, rappel seul sans rotateur, essai sans bascule,
rotation planifiée des clés d'organisation, réservation périmée reprise par un autre passage, arrêt de la
maintenance pendant une rotation, accès temporaires d'une personne et d'un programme, valeur proposée
servie seulement après approbations et application, changement d'urgence, maintenance des demandes, partages (ouverture épuisée, clé et mot de passe faux,
destruction au cinquième essai, lien réservé à l'organisation ou à l'installation, retrait, échéance), version `pending` d'un
autre auteur jamais mise en service, `LIVE SELECT` sans enveloppe ; clés de fichiers (clé
« fichiers » distincte de la clé « secrets », scellement lié au fichier et à l'organisation, sans
clé maîtresse, rotation puis rescellement et destruction une fois libérée par tous ses modules, rotation de la clé
maîtresse ; cache : ouvertures servies sans relire la base, jamais de scellement par une clé gardée, clé retirée encore ouverte, clé détruite oubliée aussitôt par le nœud qui la détruit, expiration à 60 s, éviction à 1 024 entrées) ; `managed_token` par le client d'un module (écritures et lectures sans entrée de journal, deux versions, autre consommateur refusé et journalisé, résumé journalier par la maintenance, purge immédiate malgré la protection) ; 55 tests et 5 tests unitaires. Hôte :
`apps/lyxal-server/tests/secrets_http.rs` (routes HTTP de bout en bout) et `apps/lyxal-server/tests/secrets.rs`.
