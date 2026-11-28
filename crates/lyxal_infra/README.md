# Lyxal Infra

Module du Noyau Technique de Lyxal OS : **pilotage de l'hébergeur par API** (Scaleway en
premier). Lyxal tient l'état DNS qu'il **veut** voir publié (déclaré par les modules, d'abord le
courrier, ou par l'administrateur), le compare à ce qui existe chez l'hébergeur et n'écrit que
ce qui lui appartient : un enregistrement créé par un humain n'est jamais modifié ni supprimé,
seulement signalé comme conflit. Tout est noté dans un journal chaîné.

État : **lots 1a, 1b et 2** — le SurrealQL complet (règles, droits, plan de réconciliation,
journal, événements, erreurs), le crate Rust (appels typés, client HTTP à adresses fixes,
adaptateur Scaleway, faux fournisseur des essais, passe de réconciliation, vérification sur les
serveurs faisant autorité, handlers des tâches du planificateur, module, sonde, mesures),
l'hébergement dans `lyxal-server`, et le premier module déclarant : le courrier (lot 2,
`lyxal_mail` déclare MX, SPF, DMARC et ses clés DKIM par le contrat public du §3 ; §3.1). Le DNS
inverse (lot 3) reste à faire ([`ROADMAP.md`](ROADMAP.md)). Plan validé par le CTO : [`implementation_plan.md`](implementation_plan.md) ;
recherches : [`RECHERCHE_SOURCES.md`](RECHERCHE_SOURCES.md) (conservés jusqu'à la fin du lot 3).
**Aucun appel n'a encore été fait chez Scaleway** : tout est essayé contre le faux fournisseur
(plan §15 ; essais réels du §10.1 à faire sur le compte du CTO).

L'achat, le renouvellement et la gestion des noms de domaine n'appartiennent pas à ce module :
il ne gère que le contenu DNS des zones qu'on lui confie (décision du CTO sur I18).

| | |
| :--- | :--- |
| Identifiant | `lyxal_infra` (version `0.1.0`, licence `MIT OR Apache-2.0`) |
| Dépendances (`manifest.toml`) | `lyxal_core`, `lyxal_error`, `lyxal_event`, `lyxal_auth`, `lyxal_secrets`, `lyxal_scheduler` |
| Dépendances Rust | `lyxal_surreal`, `lyxal_runtime`, `lyxal_crypto`, `lyxal_secrets`, `lyxal_scheduler`, `surrealdb`, `reqwest` 0.12 (sans fournisseur TLS propre), `hickory-resolver` 0.26, `serde`, `serde_json`, `tokio`, `tracing`, `thiserror`, `fastrand`, `async-trait` ; fonction `test-provider` : `axum` (faux fournisseur). Aucune crate cryptographique ou TLS directe, aucun paquet AGPL |
| Hébergement | `apps/lyxal-server` (`build.rs`, `src/modules/infra.rs`, section `[infra]`) : code, tâches, planifications (recréées à chaque démarrage si elles manquent) ; `apps/lyxal-groupware` installe aussi ses fichiers SurrealQL (`ManifestModule`, aucun code Rust lié) pour le contrat public appelé par le courrier |
| Déclarants | `lyxal_mail` (lot 2, dépendance de manifeste `lyxal_mail` → `lyxal_infra`, sens permis AGPL → permissif) ; `lyxal_infra` ne connaît aucun déclarant |

## 1. Modèle

| Table | Contenu |
| :--- | :--- |
| `infra_settings` | fiche unique `infra_settings:installation` (seed) : intervalle des passes (15 min), durée de vie par défaut (3 600 s) et minimale (60 s), seuils de prudence (10 suppressions, 30 %), délai de vérification (24 h), débit par compte (5 requêtes/s), conservation du journal (400 jours) et des retraits (30 jours) |
| `infra_account` | compte d'hébergeur `infra_account:<clé>` (`snake_case`) : fournisseur (`scaleway`), chemin de la clé d'API dans `lyxal_secrets` (installation, sous `infra/`, jamais une valeur), réglages Scaleway (`project_id`, `organization_id` en UUID natifs, `default_zone`, `default_region`), état (`active`, `disabled`, `failing`), dernier essai, essai demandé, zones visibles (1 000 au plus) |
| `infra_zone` | zone confiée à Lyxal, clé **opaque** `infra_zone:<UUID v7 en 32 chiffres hexadécimaux>` (le nom de la zone n'est jamais dans un événement ni un journal) : compte, nom (unique), mode (`observe`, `managed`), organisations acceptées (`tenants`), état (`ok`, `blocked`, `not_delegated`, `failing`, `pending_provider`), serveurs de noms, rattachement à la zone parente, réservation d'une passe (`claim`, `locked_until`), dernier plan et son empreinte, approbation, dates des passes, dernière erreur |
| `infra_record` | enregistrement **voulu** `infra_record:<32 premiers chiffres du BLAKE3 de owner, subject, fqdn, type>` : propriétaire (`owner` : module ou `manual`), sujet (`subject` : clé opaque du propriétaire), organisation, zone, nom, type (A, AAAA, CNAME, MX, TXT, SRV, CAA), valeurs canoniques triées (1 à 20), durée de vie, cohabitation (`exclusive`, `shared`), préfixe unique d'un TXT partagé, état (`unmanaged`, `pending`, `written`, `published`, `conflict`, `yielded`, `failed`, `releasing`, `released`), conflit, décision humaine, écritures de Lyxal (`provider_ids`, `applied_values`), vérification |
| `infra_zone_record` | photo de la zone chez le fournisseur : une ligne par valeur, rattachée à l'enregistrement de Lyxal qui l'a écrite (marque `lyxal:<clé>` du commentaire ou identifiant noté à l'écriture), écrite par différence, par le worker seulement |
| `infra_change`, `infra_change_head` | journal chaîné (`fn::security_audit_entry`) : rang, zone, enregistrement, action (`add`, `set`, `delete`, `conflict`, `resolve`, `approve`, `drift_deleted`, `attach`, `detach`, `mode`), avant, après, auteur, date — contenu figé ; l'issue d'une intention (`sent` → `done` ou `failed`, statut HTTP, code) n'est posée qu'une fois ; la tête tient le dernier rang et la dernière empreinte |

Gardes (`DEFINE EVENT … THROW`) : chemin de la clé d'un compte (mêmes contrôles qu'à la
création), réservation d'une zone (une passe ne vole pas le jeton d'une autre), issue d'une
entrée du journal (une fois, de `sent` à `done` ou `failed`), avancée de la tête du journal (un
rang à la fois). Champs figés (`READONLY`) : clés, propriétaire, sujet, nom, type, contenu du
journal.

## 2. Règles de la réconciliation (`functions/infra_plan.surql`)

1. **Déclaré, jamais deviné** : une déclaration remplace tout l'ensemble (propriétaire, sujet) ;
   ce qui n'y figure plus est retiré.
2. **Propriété prouvée** : Lyxal ne modifie ou ne supprime que ses propres écritures (ligne
   rattachée à l'enregistrement, valeur encore celle qu'il a écrite). Chaque valeur écrite
   porte la marque `lyxal:<clé>` : après un arrêt entre l'écriture et son résultat, l'écriture
   est retrouvée et rattachée, sans doublon.
3. **Jamais d'écrasement d'un humain** : valeur étrangère qui gêne (jeu `exclusive`, préfixe
   unique d'un TXT `shared`, CNAME à côté d'autre chose) ou écriture de Lyxal modifiée par un
   humain (`drift_modified`) : conflit, rien n'est écrit, jusqu'à une décision humaine
   (`take_over` : la valeur étrangère est remplacée, une seule fois ; `yield` : la valeur
   humaine reste, l'enregistrement de Lyxal est mis en sommeil). Écriture de Lyxal supprimée
   par un humain : recréée et notée (`drift_deleted`). Valeur humaine identique à une valeur
   voulue : satisfaite, jamais prise ni dupliquée.
   **Jeu exclusif** : une valeur encore publiée d'un autre enregistrement de Lyxal au même nom et
   type (déclaration retirée pendant son écriture) est un conflit `foreign_value`, levé de
   lui-même quand elle disparaît (jamais deux jeux mêlés).
   **Un seul déclarant par préfixe unique** (jamais deux SPF) : une déclaration d'un TXT dont le
   préfixe est déjà tenu au même nom par une autre déclaration active est refusée
   (`INFRA_RECORD_SINGLETON_TAKEN`) ; au plan, la valeur encore publiée d'un autre
   enregistrement de Lyxal (en retrait) qui porte le préfixe est un conflit `foreign_singleton`,
   levé de lui-même quand elle disparaît.
4. **Prudence** : un plan qui supprime plus de `max_deletions` enregistrements, ou plus de
   `max_deletion_percent` % des enregistrements de Lyxal d'une zone qui en a plus de
   `max_deletions`, n'est pas appliqué : la zone passe `blocked` (événement
   `infra.zone.blocked`) jusqu'à `fn::infra_zone_plan_approve` avec l'empreinte exacte du plan.
5. **Observation d'abord** : une zone rattachée commence en `observe` (plan calculé et rangé,
   rien n'est écrit).
6. **Journal** : chaque intention d'écriture est notée avant l'appel (`sent`), puis son issue.

Une passe (tâche `infra.zone_reconcile`, [`Reconciler`](src/reconcile.rs)) : `fn::infra_zone_claim` (jeton UUID v7,
5 minutes) → lecture chez l'hébergeur → `fn::infra_zone_observe` (photo écrite par différence)
→ `fn::infra_zone_plan` → `fn::infra_zone_apply_begin` (intentions `sent`) → une requête chez
l'hébergeur → `fn::infra_zone_apply_result` → vérification → `fn::infra_zone_release`. Toute
écriture d'une passe exige le jeton (`INFRA_ZONE_CLAIM_LOST`).

**Écriture d'issue inconnue** : une modification partie dont la réponse manque (coupure, délai
dépassé, réponse interrompue, `5xx`) a pu être appliquée ; elle n'est jamais rejouée. Ses
changements, et ceux qui n'ont pas encore été envoyés, restent `sent` (issue inconnue) ; seules
les issues connues sont notées ; la passe échoue (`INFRA_PROVIDER_UNAVAILABLE`, reprise). La
passe suivante part d'une nouvelle photo : ajout retrouvé par sa marque `lyxal:`, suppression
déjà faite constatée (jamais notée `drift_deleted` : `fn::infra__plan_states` écarte les lignes
que visait une suppression restée `sent`).

**Annulation** (jeton de la tâche, §5.8.3) : vérifiée avant la réservation, entre les étapes,
avant chaque écriture chez l'hébergeur (lot, puis chaque changement isolé) et pendant les
attentes du client (débit, recul, `Retry-After`) ; une lecture ou une question DNS en cours est
abandonnée, une écriture partie est menée à son terme. Les issues des écritures faites sont
notées, puis la zone est libérée par `fn::infra_zone_release` avec `INFRA_PASS_CANCELLED`
(réservation levée seulement : échéance, demande et dernière erreur gardées, zone toujours
échue ; nouvelle tentative du planificateur). `infra.tick` suit le même jeton : aucun nouvel
essai de compte ni nouvelle vérification, celle en cours abandonnée sans rien noter.

Forme canonique contrôlée à la déclaration (`fn::infra__record_value`, primitives de
`lyxal_core`) : A (IPv4), AAAA (IPv6 en minuscules), CNAME (nom DNS), MX `"<priorité> <cible>"`,
TXT (ASCII, 4 096 octets au plus, sans retour de ligne), SRV `"<priorité> <poids> <port> <cible>"`,
CAA `"<drapeaux> <issue|issuewild|iodef> \"<valeur>\""`. Noms par `fn::validation_dns_name`
(tiret bas permis, pas de joker).

## 3. Contrat public des modules (stable)

Appelées par les modules en SurrealQL ; droit `infra.records.declare` (`manual` :
`infra.manage`), session système de l'hôte dispensée.

| Fonction | Paramètres → résultat |
| :--- | :--- |
| `fn::infra_records_declare` | `{ owner, subject, tenant?, records: [0..50 × { fqdn, type, values: [1..20], ttl?, mode, singleton_prefix? }], language }` → `{ items: [{ record, fqdn, type, state, managed }], changed, queued }`. Remplace l'ensemble (owner, subject) ; liste vide : tout est retiré ; déclaration identique : rien n'est écrit (`changed` faux). Refus : `INFRA_RECORD_TENANT_REFUSED` (zone qui n'accepte pas l'organisation), `INFRA_RECORD_OWNED` (nom et type exclusifs d'un autre propriétaire), `INFRA_RECORD_CNAME_CONFLICT`, `INFRA_RECORD_SINGLETON_TAKEN` (préfixe unique d'un TXT déjà tenu au même nom par une autre déclaration active ; détails `{ index, prefix }`), `INFRA_RECORD_LIMIT` (plus de 50). Nom non couvert par une zone rattachée : `unmanaged`. Un changement met en file une passe de la zone (`queued`, quand l'appelant peut lancer la tâche ; sinon `infra.tick` la reprend) |
| `fn::infra_records_release` | `{ owner, subject, keep_at_provider: false, language }` → `{ released, releasing, queued }` : écrit chez l'hébergeur → `releasing` (supprimé à la passe suivante, seulement si la valeur est encore celle écrite par Lyxal) ; sinon, ou avec `keep_at_provider`, oublié (`released`) |
| `fn::infra_records_status` | `{ owner, subjects: [1..500], language }` → `{ items: [{ subject, record, fqdn, type, state, managed, conflict_reason, published_at, error_code }] }` |
| `fn::infra_records_subjects` | `{ owner, after?, limit (1..1000), language }` → `{ subjects, next }` |

### 3.1. Premier déclarant : le courrier (lot 2)

`lyxal_mail` (AGPL, hébergé par `lyxal-groupware`) appelle ce contrat depuis ses fonctions
SurrealQL `fn::mail_dns_declare` et `fn::mail_dns_sync`, exécutées par sa tâche
`mail.dkim_provision` : propriétaire `lyxal_mail`, sujet = identifiant du domaine de courrier,
organisation du domaine. Par domaine actif : MX à l'apex (`exclusive`), SPF à l'apex (`shared`,
`singleton_prefix: "v=spf1"` : un SPF humain ou d'un autre déclarant est un conflit, jamais un
second SPF), DMARC `v=DMARC1; p=none` sur `_dmarc` (`shared`, `v=DMARC1`), une clé DKIM par
sélecteur publié (`exclusive`, y compris l'ancienne clé pendant une rotation) (décision I14).
Domaine désactivé ou supprimé : `fn::infra_records_release` (sujets lus par
`fn::infra_records_subjects`). Le courrier active une clé DKIM quand
`fn::infra_records_status` la dit `published` ; hors zone rattachée (`unmanaged`), il garde sa
vérification par le résolveur. Une zone de la plateforme qui doit porter le courrier d'une
organisation la nomme dans `tenants` (sinon `INFRA_RECORD_TENANT_REFUSED`). Le compte de
service du courrier porte `infra.records.declare` ; la session système de `lyxal-groupware`
n'a rien à prouver. Détails : README de `lyxal_mail`, « État actuel : publication DNS ».

## 4. Administration et worker

| Fonctions | Droit |
| :--- | :--- |
| `fn::infra_account_create`, `_update`, `_delete`, `_test_request` ; `fn::infra_zone_attach`, `_update`, `_detach`, `_reconcile_request`, `_plan_approve` ; `fn::infra_record_conflict_resolve` ; `fn::infra_settings_update` | `infra.manage` (le secret d'un compte : aussi `secrets.installation.manage`) |
| `fn::infra_account_get`, `_list` ; `fn::infra_zone_get`, `_list`, `fn::infra_zone_records` ; `fn::infra_record_list`, `_get` ; `fn::infra_change_list`, `fn::infra_change_verify` ; `fn::infra_settings_get` | `infra.read` |
| `fn::infra_account_due`, `_test_result` ; `fn::infra_zone_due`, `_claim`, `_renew`, `_observe`, `_plan`, `_apply_begin`, `_apply_result`, `_release` ; `fn::infra_records_to_verify`, `fn::infra_record_verify_result` ; `fn::infra_purge` | `infra.worker` |
| `fn::infra_health` (nombres, jamais de nom) | `infra.read` ou `infra.worker` |

Toutes prennent un objet `$params` unique, rendent `fn::result_ok` / `fn::error_result`, et
valident leurs entrées par `lyxal_core` (`fn::validation_object_execute` pour l'administration,
`fn::validation_fields_execute` pour le contrat public et le worker). Une écriture filtrée par
les permissions des tables rend `INFRA_WRITE_FORBIDDEN`. `fn::infra_can({ action })` (`read`,
`manage`, `declare`, `worker`) est le contrôle unique des droits, utilisé aussi par les
`PERMISSIONS` des tables.

**Permissions** (`seeds/infra_auth.surql`, installation) : `infra.read` et `infra.manage` au
rôle `platform_admin` ; `infra.records.declare` et `infra.worker` à aucun rôle (comptes de
service). Une organisation n'a aucun droit en V1.

**Tâches de `lyxal_scheduler`** (`seeds/infra_initial.surql`, permission `infra.worker`) :
`infra.zone_reconcile` (handler, argument `zone`, unique 1 min, 3 essais), `infra.tick`
(handler, planification `infra-tick` chaque minute, sans chevauchement), `infra.purge` (fonction
`fn::infra_purge`, planification `infra-purge` chaque jour à 3 h 17 UTC, décalage de 10 min au
plus). Les planifications sont créées par l'installation du module (`InfraModule`), les handlers
inscrits par l'hôte qui a ce code (`lyxal-server`).

## 5. Événements

Par `fn::event_publish` vérifié (`THROW` sinon) ; **charges sans nom de domaine, sans adresse,
sans valeur** : identifiants opaques et codes.

| Événement | Quand | Charge |
| :--- | :--- | :--- |
| `infra.record.published` | `written` → `published` | `record`, `owner`, `subject`, `zone` |
| `infra.record.conflict` | entrée en `conflict` | `record`, `owner`, `subject`, `zone`, `reason` |
| `infra.record.failed` | entrée en `failed` | `record`, `owner`, `subject`, `zone`, `code` |
| `infra.zone.blocked` | zone `blocked`, `not_delegated` ou `failing` | `zone`, `state`, `code`, `deletions` |

## 6. Erreurs (`error/<thème>/`, `fr` et `en`)

`parametres` : `INFRA_INVALID_PARAMETERS`, `INFRA_PERMISSION_DENIED`, `INFRA_WRITE_FORBIDDEN`,
`INFRA_SETTINGS_INVALID`. `comptes` : `INFRA_ACCOUNT_NOT_FOUND`, `_EXISTS`, `_IN_USE`,
`_SECRET_INVALID`. `zones` : `INFRA_ZONE_NOT_FOUND`, `_EXISTS`, `_OVERLAP`, `_NOT_VISIBLE`,
`_HAS_RECORDS`, `_PLAN_STALE`, `_CLAIM_LOST` (à réessayer), `INFRA_PASS_CANCELLED` (passe
interrompue par l'arrêt de sa tâche, à réessayer). `enregistrements` :
`INFRA_RECORD_NOT_FOUND`, `_OWNED`, `_CNAME_CONFLICT`, `_SINGLETON_TAKEN`, `_TENANT_REFUSED`,
`_LIMIT`.
`fournisseurs` : `INFRA_PROVIDER_AUTH`, `_REJECTED`, `_NOT_FOUND`, `_QUOTA`, `_RATE_LIMITED`,
`_UNAVAILABLE`, `_RESPONSE_INVALID`, `INFRA_CREDENTIALS_UNAVAILABLE`, `INFRA_DNS_UNAVAILABLE`,
`INFRA_DNS_NOT_PUBLISHED`.

## 7. Crate Rust

`InfraStore` (`src/store.rs`) implémente `LyxalSurrealCall` sur un client `Surreal<Any>` ou le
pool de la session système : une enveloppe d'une ligne `store.call_fn(...)` par fonction
publique (39). Les contrats sont dans `src/models/` (`SurrealValue`) : comptes, zones et plan
(`PlannedChange`, `PlannedConflict`), enregistrements, journal, réglages, et ceux du worker
(`ZoneClaim`, `ObservedRecord`, `SentChange`, `ApplyOutcome`, `VerifyItem`, `HealthResult`…),
consommés par la passe (§8). La clé d'API n'est jamais dans une table ni un contrat : seul le
chemin du secret circule ; la valeur, lue dans le coffre-fort le temps d'une passe, ne vit qu'en
`SecretString` dans l'adaptateur.

## 8. Dialogue avec l'hébergeur (Rust)

| Élément | Rôle |
| :--- | :--- |
| `provider::DnsProvider`, `ProviderError`, `ProviderRegistry` | Contrat d'un fournisseur DNS (essai du compte, zone, enregistrements en forme canonique, modification groupée), erreur classée (`Permanent`, `Transient`, `RateLimited`, `Auth` ; code `INFRA_PROVIDER_*`, détail sans clé ni corps ni nom), construction de l'adaptateur d'un compte avec sa clé |
| `provider::http` | Client à adresses fixes : `https://api.scaleway.com` (`Endpoints::production`), boucle locale réservée aux essais (`Endpoints::local`) ; `reqwest` avec la configuration de `lyxal_crypto::tls_client_config(WebPki)` (`use_preconfigured_tls`) ; aucune redirection, aucun mandataire ; connexion 10 s, requête 30 s, réponse de 4 Mio au plus ; `X-Auth-Token` marqué sensible ; seau à jetons par compte (`requests_per_second`, rafale du double) ; `429` : `Retry-After` (60 s au plus), sinon recul exponentiel à gigue complète (1 s, plafond 30 s) ; lecture en `5xx`, réseau, délai : idem ; 3 essais ; écriture (`PATCH`) reprise sur le seul `429`, jamais rejouée après un envoi d'issue inconnue (`outcome_unknown`) ; jeton d'annulation vérifié avant chaque envoi et pendant les attentes |
| `provider::scaleway` | Adaptateur `/domain/v2beta1` d'après le SDK Go officiel : `GET dns-zones` (essai, zone : `status`, `ns`), `GET dns-zones/{zone}/records` (pages de 1 000), `PATCH dns-zones/{zone}/records` (`add`, `set` et `delete` par identifiant, `return_all_records: false`, `disallow_new_zone_creation: true`, jamais `clear`) ; noms relatifs (apex vide), TXT entre guillemets découpé en chaînes de 255 octets et relu sous les deux formes, priorité de MX et SRV, cibles avec point final, marque `lyxal:<clé>` dans `comment` ; identifiant d'un ajout pris dans la réponse, sinon retrouvé par relecture (marque et valeur exacte). Clé `ScalewayCredentials` (`SecretString`, `Debug` masqué, jamais sérialisée), lue dans le coffre-fort (`{ "secret_key", "access_key" }`, champs inconnus refusés) |
| `provider::canonical` | Forme canonique (§2) : IPv6 compressée, noms en minuscules sans point final, MX, SRV, CAA, découpe et relecture des TXT |
| `provider::fake` (fonction `test-provider`) | Faux fournisseur Scaleway sur la boucle locale : zones en mémoire, pagination, `add` / `set` / `delete` par `id` et `id_fields`, tout ou rien, `429` avec `Retry-After`, `5xx`, `401`, refus en bloc, latence, réponse sans les lignes ajoutées, coupure de la connexion après une modification appliquée, journal des chemins reçus |
| `Reconciler` | Passe d'une zone ; compte en échec ou désactivé : aucun appel ; clé illisible : `INFRA_CREDENTIALS_UNAVAILABLE` ; modification refusée en bloc : reprise une fois changement par changement (seule la valeur fautive en échec) ; échec passager d'un changement : passe en échec, à reprendre ; réservation simultanée : passe laissée à l'autre. Essais des comptes (`fn::infra_account_due` puis essai chez l'hébergeur) et vérifications dues |
| `verify` | `Verifier` : publié quand **tous** les serveurs faisant autorité servent toutes les valeurs (comparaison en forme canonique) ; serveur muet : `INFRA_DNS_UNAVAILABLE` ; rattachement : serveurs de noms vus par un résolveur récursif comparés à ceux de l'hébergeur (`not_delegated` sinon). `HickoryProbe` (`hickory-resolver`, question directe sans récursion ni cache à chaque serveur), `StaticProbe` (essais). Le résolveur de `lyxal_mail` (AGPL) n'est pas utilisé |
| `tasks` | `ZoneReconcileHandler` (`infra.zone_reconcile` : échec passager, nouvelle tentative ; définitif, exécution en échec), `TickHandler` (`infra.tick` : comptes, zones échues mises en file une fois par zone, vérifications) ; sans clé maîtresse : `{ skipped: "master_key_missing" }` |
| `InfraModule`, `InfraHealthCheck`, `InfraMetrics` | Module (descripteur égal au manifeste, planifications à l'installation) ; sonde (`fn::infra_health`, et « dégradé » sans clé maîtresse, nombres seulement) ; mesures (appels par issue et durée, passes, changements, conflits, vérifications, essais de comptes), ajoutées au document `/metrics` de l'hôte |

Le journal applicatif ne porte que des identifiants de zone et d'enregistrement, des codes et des
nombres : jamais la clé, le corps d'une réponse, une valeur ni un nom de domaine.

**Exploitation (plan §7, §10.1).** Créer chez Scaleway une application IAM dédiée
(`lyxal-infra`) avec une politique limitée au **projet** des zones (`DomainsDNSFullAccess`) ;
ranger sa clé, par l'administrateur lui-même, dans le coffre-fort au chemin
`infra/<clé du compte>` (`{ "secret_key": "…", "access_key": "SCW…" }`) ; créer le compte
(`fn::infra_account_create`), attendre l'essai (`infra.tick`), rattacher la zone en `observe`,
lire le plan (`fn::infra_zone_get`), puis passer la zone en `managed`. Révocation : dans la
console Scaleway (le compte passe `failing`, plus aucun appel).

## 9. Essais

* **SurrealQL** (`tests/*.test.surql`, `scripts/ci/test_lyxal_modules.py`) : comptes (secret
  absent, hors `infra/`, illisible ; suppression refusée en usage), zones (non visible,
  emboîtée, organisations, adoption, approbation, détachement, enregistrements retirés jamais
  repris), déclarations (forme canonique
  de chaque type, remplacement, identique sans écriture, liste vide, propriétaire concurrent,
  CNAME, préfixe unique tenu par un autre déclarant, chiffres non ASCII refusés, 50 au plus, organisation refusée, `unmanaged`, passe en file une fois), plan (faux
  fournisseur en SurrealQL : observation, passe gérée, idempotence, conflits, `take_over`,
  `yield`, `drift_modified`, `drift_deleted`, reprise par la marque, retrait si valeur
  inchangée, retrait pendant l'écriture d'un ajout, préfixe unique d'un autre enregistrement de Lyxal, seuils et approbation, empreinte stable), worker (réservation, jeton perdu,
  journal `sent` puis `done` / `failed`, chaîne et falsification détectée, événements sans nom,
  vérification, purge, sonde), droits (administrateur de la plateforme, administrateur et membre
  d'organisation, comptes de service avec et sans `infra.records.declare`, worker, session
  système, écritures directes filtrées), fonctions internes. Chaque fonction, interne
  comprise, est appelée.
* **Rust** (`cargo test -p lyxal_infra`) : unitaires (forme canonique, découpe des TXT,
  classement des réponses Scaleway, seau à jetons, recul et `Retry-After`, adresses locales,
  client construit avec la configuration TLS de `lyxal_crypto`, `Debug` masqué de la clé,
  corps de la modification groupée, vérification par `StaticProbe` : publié, partiel, absent,
  serveur muet, rattachement) ; chaque enveloppe d'`InfraStore` ; passe contre le faux
  fournisseur : observation sans écriture, passe gérée en une requête, seconde passe sans
  écriture, humain jamais touché (SPF), humain qui modifie puis supprime, arrêt entre l'écriture
  et son résultat sans doublon, deux passes simultanées (une seule écrit), seuil de suppression
  et approbation, clé refusée (compte et zone en échec, aucune boucle d'appels), `429` et `500`
  d'une lecture repris, `429` d'une écriture repris, `500` d'une écriture non rejoué puis
  reprise, écriture appliquée puis connexion coupée (ajout, changement de valeur, retrait :
  jamais rejouée, intention `sent`, passe suivante propre sans `drift_deleted`), annulation
  pendant une lecture lente (aucune écriture, zone libérée) et pendant la reprise changement par
  changement (issue notée, aucune autre écriture), annulation des essais de comptes et des
  vérifications, débit de 5 requêtes par seconde, refus en bloc isolé,
  identifiants retrouvés par relecture, pagination et zone de 5 000 lignes, vérification de la
  publication et délai dépassé, zone non rattachée, clé maîtresse absente, essai d'un compte
  refusé ; aucun chemin hors contrat appelé ; handlers des tâches, planifications rejouables,
  sonde. Essai réel en lecture seule `live_scaleway_read_only`, ignoré par défaut, lancé par
  les variables d'environnement `LYXAL_INFRA_LIVE_*` (aucune clé dans le code).
* **Hôte** (`cargo test -p lyxal-server`) : module installé et démarré, sonde « dégradé » sans
  clé maîtresse (`tests/it/startup.rs`) ; `tests/infra.rs` : planifications, handlers, sonde,
  bout en bout contre le faux fournisseur par le code d'hébergement de l'hôte, `/metrics`.
* **Mesure** (plan §15) : photo d'une zone de 5 000 lignes (100 de Lyxal) en 16 s à la
  première lecture (5 000 lignes écrites) et 9 s sans changement, plan en 0,4 s, sur la base
  du banc (serveur SurrealDB 3.3.4 en mémoire). Passe complète contre le faux fournisseur
  (moteur embarqué `mem://`, compilation de développement) : 29 s pour la première passe
  (5 pages lues, une écriture), 21 s pour la seconde, 7 requêtes chacune. L'essentiel du temps
  est le contrôle des lignes par `fn::validation_fields_execute` ; voir `ROADMAP.md`.
