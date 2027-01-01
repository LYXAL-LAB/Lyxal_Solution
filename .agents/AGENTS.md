# 🏛️ Charte d'Architecture & Règles du Workspace — Lyxal OS

> Ce document applique la **Constitution d'Architecture Lyxal OS** consignée dans `LYXAL_ARCHITECTURE.md`.
> **Suite & Checklist obligatoire** : Les sections 10 à 15 (`lyxal_surreal`, `lyxal_crypto`, `models/`, Checklist Antigravity & Charte UI `surrealist`) sont chargées en permanence depuis `.agents/rules/lyxal_standards_and_checklist.md`.

Ce document régit l'ensemble des processus de développement, des principes d'architecture et des bonnes pratiques applicables à tous les modules de la suite **Lyxal OS** (`lyxal_booking`, `lyxal_error`, `lyxal_surreal`, `lyxal_notification`, `lyxal_scheduler`, etc.).

---

# 🚧 0. Régime Pré-Production — Zéro Dette (EN VIGUEUR)

> [!IMPORTANT]
>
> **Lyxal OS n'a jamais été mis en production ni utilisé.** Il n'existe aucune donnée, aucune installation et aucun consommateur externe à préserver.
> Tant que le CTO n'a pas déclaré explicitement la **première mise en production**, ce régime **prime** sur toute règle de compatibilité, de migration ou d'historique (§8, `LYXAL_ARCHITECTURE.md` §8, skills `lyxal-surrealdb` §3 et `lyxal-module-integration` §4–5).

## 0.1. Objectif

Chaque module repris doit sortir **propre, à l'état cible**, comme s'il était écrit aujourd'hui pour la première fois. On ne garde rien « pour compatibilité ». L'historique vit uniquement dans Git.

## 0.2. Ce qui est interdit en pré-production

* Conserver un ancien contrat « par sécurité » : alias, fonction ou champ déprécié, double nommage, `#[deprecated]`, branche `legacy` / `v1` / `fallback` lisant un ancien format, valeur par défaut ajoutée uniquement pour ne pas casser un appelant interne.
* Empiler des migrations correctives (`0002_fix_...`, `0003_rename_...`).
* Conserver du code mort, commenté ou non appelé.
* Conserver des documents historiques dans les modules : rapports de clôture, d'audit ou de recette passés, changelogs de versions jamais livrées, plans d'implémentation déjà exécutés.

## 0.3. Ce qui s'applique à la place

1. **Rupture libre et coordonnée** : un contrat public (SurrealQL, Rust, événement) peut être renommé, modifié ou supprimé. Obligation unique : mettre à jour **dans le même changement** tous les appelants du dépôt, pour que le workspace compile et que les tests passent. Le changement de contrat reste mentionné dans l'`implementation_plan.md` soumis au CTO.
2. **Une seule migration par module** : `migrations/0001_initial.surql` décrit le schéma cible complet et **est réécrite en place** à chaque évolution. Une base de développement existante est **supprimée et recréée** ; la vérification du `MigrationChecksum` n'impose donc rien en pré-production.
3. **Versions `0.x`** : tant qu'aucun module n'est livré, les versions (`manifest.toml`, `Cargo.toml`) restent en `0.y.z` et les contraintes de dépendance en `>=0.1.0`. Un statut annoncé (« gelé », « V1.1 », « clôturé staging ») décrit un état d'avancement, **pas** une obligation de compatibilité. Les décisions d'architecture associées (ex. pas de `TYPE RELATION` sur les tables existantes) restent valables.
4. **Documentation de l'état actuel uniquement** : le `README.md` du module décrit ce qui existe aujourd'hui. Pas de `CHANGELOG.md` avant la première version livrée. Un `implementation_plan.md` est supprimé une fois exécuté et fusionné. La **feuille de route** `ROADMAP.md` décrit les évolutions à venir : elle n'est pas un document historique, elle est **conservée** et remise à jour à chaque reprise (étapes réalisées retirées car décrites par le `README.md`, références corrigées), jamais supprimée.
5. **Nettoyage à la reprise** : lors de la reprise d'un module, tout élément relevant du §0.2 est supprimé dans le même chantier et listé dans le plan.

## 0.4. Ce qui reste inchangé

Toutes les autres règles s'appliquent normalement : validation CTO du plan (§3), structure canonique (§4), standards SurrealQL / Rust (§5), `lyxal_core`, `lyxal_crypto`, erreurs, événements, idempotence des seeds (nécessaire pour rejouer une installation), zéro erreur silencieuse.

## 0.5. Fin du régime

À la première mise en production déclarée par le CTO, cette section est retirée et le §8 (non-rupture, migrations incrémentales immuables, dépréciation) s'applique pleinement. La migration `0001_initial.surql` de chaque module devient alors figée.

---

## 🌟 1. Principe Fondamental & Contrat de Stabilité

Lyxal OS est une plateforme applicative modulaire. Chaque module doit être :

* **Autonome**
* **Versionnable**
* **Installable & Testable indépendamment**
* **Réutilisable**

Aucun module ne connaît l'implémentation interne d'un autre module.

Les interactions se font uniquement via :

1. Les fonctions SurrealQL publiques (`fn::<module>_<nom>`).
2. Les contrats Rust publics (`LyxalResult<T>`, `LyxalSurrealCall`).
3. Le bus d'événements `lyxal_event` (`event_outbox`).

### Règle de Stabilité

```text
Stable ──► Documenté ──► Réutilisable
```

> Toute fonction publique doit être documentée via `COMMENT "..."` en SurrealQL et `///` en Rust avant d'être considérée comme stable et réutilisable.

---

## 📢 2. Notion d'API Publique vs Implémentation Interne

Chaque module distingue clairement ce qu'il expose publiquement de ce qui reste strictement interne :

* **SurrealQL** : `fn::<module>_<action>`
  Exemple : `fn::booking_create`.

* **Rust** : `call_fn(...)`, `XxxParams`, `XxxResult`, traits publics.

* **Événements** : `<module>.<entite>.<action>`
  Exemple : `booking.created`.

**Tout le reste est considéré comme strictement interne au module.**

---

# 📋 3. Processus Obligatoire de Planification & Validation CTO

> [!IMPORTANT]
>
> **RÈGLE N°1 : TOUTE INTERVENTION SUR LE CODE REQUIERT UN PLAN PRÉALABLE.**

Aucune modification de code ou création de fichier applicatif ne doit être effectuée sans avoir au préalable rédigé un plan d'implémentation `implementation_plan.md` structuré et obtenu la **validation explicite du CTO**.

## Étapes du Processus

### 1. Analyser `lyxal_core`

Avant toute création d'une nouvelle fonction technique, vérifier si la responsabilité existe déjà dans :

```text
crates/lyxal_core/functions/
├── validations/   (fn::validation_*)
├── sanitize/      (fn::sanitize_*)
├── security/      (fn::security_*)
└── utils/         (fn::utils_*)
```

Le plan doit explicitement identifier :

```text
Fonctions Core réutilisées
Fonctions métier nouvelles
Fonctions Core éventuellement manquantes
```

Une fonction existante dans `lyxal_core` doit être réutilisée.

Une primitive générique semblant manquer doit être signalée au CTO.

Elle ne doit jamais être ajoutée automatiquement au Core sans validation explicite.

### 2. Rédiger le Plan (`implementation_plan.md`)

Le plan doit notamment :

* identifier les fonctions `lyxal_core` utilisées ;
* définir le type Rust `XxxParams` et `XxxResult` ;
* définir la signature SurrealQL `DEFINE FUNCTION OVERWRITE fn::<module>_<func>($params: object)` ;
* lister les codes d'erreurs master data à créer dans `<module>/error/<thème>/`.

### 3. Soumettre au CTO

Attendre la validation formelle avant toute action d'édition.

### 4. Exécuter

Implémenter :

* les fonctions SurrealQL ;
* les master data ;
* les tests ;
* le wrapper Rust 1-ligne `store.call_fn(...)`.

---

# 📁 4. Structure Canonique d'un Module Lyxal OS

```text
module_name/

├── manifest.toml            <-- Contrat Runtime (id, version, dépendances, [resources] installées par lyxal_runtime)
├── schema/                  <-- Schémas déclaratifs SurrealDB (tables, index, assertions)
├── migrations/              <-- Scripts de migration ordonnés (ex: 0001_initial.surql)
├── functions/               <-- Fonctions métier SurrealQL ($params: object)
├── events/                  <-- Déclencheurs DEFINE EVENT & handlers
├── error/                   <-- Définitions d'erreurs master data par thèmes
│   ├── auth/
│   ├── bookings/
│   └── ...
├── seeds/                   <-- Données initiales de référence (rejouables) ; démonstration : tests/fixtures/
├── tests/                   <-- Tests SurrealQL `*.test.surql`, exécutés en CI par scripts/ci/test_lyxal_modules.py
├── src/                     <-- Code source Rust (Types, Wrappers, LyxalModule, Workers)
├── README.md                <-- Documentation du module
├── ROADMAP.md               <-- Évolutions à venir (conservée et mise à jour à chaque reprise, cf. §0)
├── CHANGELOG.md             <-- Historique des versions (créé à la première version livrée, cf. §0)
└── implementation_plan.md   <-- Plan courant d'implémentation (supprimé une fois exécuté, cf. §0)
```

---

# 🎯 5. Les Piliers d'Architecture Lyxal OS — Gold Standards

## 5.1. Une Responsabilité = Un Endroit

Une logique métier ne doit exister qu'à **un seul endroit**.

Il est interdit de recopier une validation entre Rust et SurrealQL ou entre deux modules métiers.

Il est également interdit de recopier une primitive générique déjà disponible dans `lyxal_core`.

---

## 5.2. Découpage Strict des Crates Rust

```text
lyxal_core (SurrealQL — Couche 0 : validation / sanitize / security / utils)

lyxal_error
     ▲
     │
lyxal_surreal       lyxal_crypto
     ▲                    ▲
     │                    │
     └────────┬───────────┘
              │
lyxal_event · lyxal_runtime
(+ services du Noyau : lyxal_parsing, lyxal_outbound, lyxal_auth, lyxal_i18n, lyxal_storage,
   lyxal_secrets, lyxal_scheduler, lyxal_connect, lyxal_notification)
              ▲
              │
      Modules Métiers
(lyxal_booking, lyxal_catalogue, lyxal_crm...)
```

> La hiérarchie complète et faisant foi est celle de la **section 6**. Les services du Noyau (`lyxal_parsing`, `lyxal_auth`, `lyxal_i18n`, `lyxal_storage`, `lyxal_secrets`, `lyxal_scheduler`, `lyxal_notification`) appartiennent au **Noyau Technique**, pas aux modules métiers.

`lyxal_crypto` est le crate cryptographique fondamental de Lyxal OS.

Il se situe au même niveau que `lyxal_surreal` dans la hiérarchie : c'est une **fondation technique** consommée par les modules métiers, pas un module métier lui-même.

Les responsabilités restent strictement séparées.

---

## 5.3. Standard des Fonctions SurrealQL

### Signature obligatoire

Toujours :

```surql
DEFINE FUNCTION OVERWRITE fn::<module>_<nom>($params: object)
```

### Paramètre unique `$params`

Toutes les fonctions publiques acceptent un objet `$params` unique.

Exemple :

```surql
LET $email = $params.email;
LET $language = $params.language ?? "fr";
```

### Contrat universel de retour

Toujours retourner :

```surql
fn::result_ok($data)
```

ou :

```surql
fn::error_result($code, $language, $details)
```

> [!IMPORTANT]
> **Règle absolue** : La fonction d'échec universelle officielle unique est exclusivement `fn::error_result($code, $language, $details)`. L'utilisation ou la définition de `fn::result_error` est **strictement interdite** dans tous les modules de la suite Lyxal OS (aucun alias, aucun doublon toléré).


### Taille maximale

Une fonction SurrealQL ne dépasse pas environ **300 lignes**.

Elle doit être découpée et appeler des sous-fonctions lorsqu'elle devient trop importante.

---

## 5.4. Wrappers Rust 1-Ligne (`store.call_fn`)

Aucun code métier Rust ne doit dupliquer :

```text
.query(...)
.bind(...)
.take(0)
```

ou l'analyse des erreurs.

Les stores métiers implémentent :

```rust
lyxal_surreal::LyxalSurrealCall
```

Chaque opération Rust est un simple appel typé :

```rust
pub async fn nom_fonction(
    store: &Store,
    params: XxxParams
) -> Result<XxxResult, LyxalSurrealError> {
    store.call_fn("module_nom_fonction", params).await
}
```

---

## 5.5. Master Data d'Erreurs (`<module>/error/<thème>/`)

Les définitions d'erreurs sont classées par sous-domaines :

```text
<module>/error/<thème>/
```

Les directives de seeds et master data utilisent la méthode canonique `CREATE`, **protégée par un contrôle d'existence** afin d'être rejouables sans erreur ni écrasement (idempotence non destructive) :

```surql
IF !record::exists(error_definition:<MODULE>_<DOMAINE>_<CAUSE>) THEN (
    CREATE error_definition:<MODULE>_<DOMAINE>_<CAUSE> CONTENT {
        code: "<MODULE>_<DOMAINE>_<CAUSE>",
        ...
    }
) END;
```

Cette forme `IF !record::exists(...) THEN ( CREATE ... ) END;` est le standard officiel pour tous les seeds de la suite Lyxal OS (`seeds/*.surql`, `error/**/*.surql`). Un `CREATE` nu (non protégé) est interdit : il échoue au rejeu. `UPSERT` / `UPDATE` sont également interdits dans les seeds car ils écraseraient des données personnalisées.

Tous les codes d'erreurs sont strictement préfixés par leur module propriétaire.

Exemples :

```text
BOOKING_*
NOTIFICATION_*
SCHEDULER_*
AUTH_*
```

---

## 5.6. Standard Universel d'Événements avec `lyxal_event`

`lyxal_event` est le moteur d'événements asynchrone officiel de Lyxal OS (Transactional Outbox).

### 5.6.1. Règle du Producteur (Découplage Absolu)

* Un module producteur (ex: `lyxal_booking`) **ne connaît JAMAIS ses consommateurs** (ex: `lyxal_notification`). Il lui est strictement interdit d'importer ou de référencer un autre module métier.
* **Émission SurrealQL (`DEFINE EVENT`)** : Tout événement déclenché par une mutation en base appelle exclusivement `fn::event_publish` et **vérifie son résultat** : en cas d'échec, `THROW` annule la mutation d'origine plutôt que de perdre l'événement :

```surql
DEFINE EVENT OVERWRITE booking_created_event ON TABLE booking WHEN $event = "CREATE" THEN {
    LET $published = fn::event_publish({
        event_id: rand::uuid::v7(),
        event_type: "booking.created",
        producer: "lyxal_booking",
        source: $after.id,
        payload: {
            booking_id: <string> $after.id,
            customer_email: $after.customer_email
        },
        metadata: {}
    });
    IF !$published.ok {
        THROW $published.error.code;
    };
};
```

* **Émission Rust** : Les producteurs utilisent la façade `publisher.publish(&event).await`.
* Un `DEFINE EVENT` SurrealDB **produit uniquement des données** dans `event_outbox` via `fn::event_publish`. Il ne :
  * modifie jamais directement un autre module ;
  * n'appelle pas directement un service externe ;
  * n'exécute aucun effet de bord direct.

### 5.6.2. Règle du Consommateur (Handlers Typés & Extension Découplée)

* Chaque structure d'événement de domaine implémente le contrat officiel `lyxal_event::Event` :

```rust
impl Event for BookingCreated {
    const EVENT_TYPE: &'static str = "booking.created";
}
```

* Les gestionnaires implémentent `#[async_trait] impl Handler<E> for MyHandler`.
* Les modules consommateurs déclarent leurs handlers au Runtime via le trait neutre :

```rust
use lyxal_event::HandlerRegistry;
use lyxal_runtime::{EventConsumerModule, RuntimeError};

impl EventConsumerModule for NotificationModule {
    fn register_event_handlers(&self, registry: &mut HandlerRegistry) -> Result<(), RuntimeError> {
        // `register` retourne un `LyxalEventError` : il doit être converti explicitement.
        registry
            .register::<BookingCreated, _>(BookingCreatedHandler)
            .map_err(|e| RuntimeError::EventEngineError { message: e.to_string() })?;
        Ok(())
    }
}
```

* Les abonnements persistants sont déclarés en SurrealDB via `EventSubscription` (`event_subscription`).

### 5.6.3. Idempotence & Garantie At-Least-Once

* Le transport d'événements garantit une livraison **At-Least-Once**.
* Tout handler de domaine **DOIT être idempotent** (déduplication par `event_id`, `correlation_id` ou clé métier).
* En cas d'échec transitoire (ex: API externe indisponible), le handler retourne `Err(LyxalEventError::HandlerFailed { .., terminal: false })` pour déclencher le retry exponentiel + Full Jitter automatique ; `terminal: true` envoie directement la livraison en dead letter. **Il est strictement interdit de masquer silencieusement une erreur.**

### 5.6.4. Séquencement Streaming In-Process & Invariant de Contiguïté

* Le streaming d'événements est pris en charge par le moteur unifié **LYXAL Event Engine** (`ReliableDispatcher`, `OutboxFeeder`, `HandlerConsumerBridge`).
* **Un chef par hôte** : plusieurs hôtes (binaires, par exemple `lyxal_server` et `lyxal_groupware`) peuvent partager une base. Chaque abonnement appartient à un hôte (`event_subscription.host`, recopié sur chaque livraison) ; il est enregistré par l'hôte qui porte son handler, et un abonnement réclamé par un autre hôte est refusé (`EVENT_SUBSCRIPTION_HOST_CONFLICT`). Chaque hôte élit un chef des événements par un bail propre, `event_stream_lease:<hôte>` ; ce chef ne lit, ne numérote, n'exécute et ne solde que les livraisons de son hôte. Hôte arrêté : ses livraisons attendent son retour, sans essai compté ni dead letter, et la sonde de `lyxal_event` (`EventEngineHealthCheck`) de l'hôte présent passe à « dégradé » après 5 minutes. Le changement d'hôte d'un abonnement est une opération d'exploitation (`fn::event_subscription_transfer`, refusée tant que l'ancien hôte a un chef vivant).
* **Fencing Transactionnel Étanche** : Le chef d'un hôte détient le bail `event_stream_lease:<hôte>`, à génération monotone. Toute écriture durable (`assign_seq`, `flush_batch`, `dead_letter_transfer`, `delivery_failure`) applique, dans la même écriture, une garde conditionnelle sur ce bail (`EVENT_STALE_LEADER_FENCED` en cas de split-brain ou de perte du bail) et un contrôle de propriété : l'abonnement de la livraison appartient à cet hôte (`EVENT_SUBSCRIPTION_NOT_OWNED` sinon).
* **Invariant de Contiguïté sans Trou** : Chaque abonnement possède un flux ordonné (`event_subscription_progress`). Le curseur persistant (`last_persisted_cursor`) ne progresse via `fn::event_flush_batch` que si toutes les séquences antérieures sont résolues (`delivered`, `dead_letter`, `dropped`).
* **Barrière DLQ Atomique** : Tout message empoisonné est persisté dans `event_dead_letter` via `fn::event_dead_letter_transfer` avant toute confirmation du curseur.
* **Reprise Post-Crash Déterministe** : Lors d'un crash ou redémarrage du serveur, `fetch_and_enqueue_pending` reprend les livraisons en cours dès expiration de leur verrou (`locked_until`). La fonction `fn::event_delivery_assign_seq` reverrouille atomiquement la livraison sans modifier son numéro de séquence `delivery_seq` d'origine.

---

# 🧱 5.7. Utilisation Obligatoire de `lyxal_core`

`lyxal_core` constitue la **bibliothèque standard transversale de Lyxal OS**.

Il contient exclusivement des fonctions techniques génériques, indépendantes de toute logique métier et réutilisables par l'ensemble des modules.

## Structure

```text
crates/lyxal_core/functions/
├── validations/   (fn::validation_*)
├── sanitize/      (fn::sanitize_*)
├── security/      (fn::security_*)
└── utils/         (fn::utils_*)
```

> Dans la suite de ce document, les raccourcis `lyxal_core/validation`, `lyxal_core/sanitize`, `lyxal_core/security` et `lyxal_core/utils` désignent ces quatre dossiers.

## Principe fondamental

Avant de créer une fonction technique générique dans un module Lyxal, il est **obligatoire de vérifier si cette responsabilité existe déjà dans `lyxal_core`**.

```text
Besoin d'une fonction
        │
        ▼
Existe dans lyxal_core ?
        │
   ┌────┴────┐
   │         │
  OUI       NON
   │         │
   ▼         ▼
Réutiliser   Responsabilité
le Core      générique ?
                  │
             ┌────┴────┐
             │         │
            OUI       NON
             │         │
             ▼         ▼
       Candidat Core   Fonction du
                      module métier
```

Si une fonction équivalente existe dans le Core, elle doit être réutilisée.

Il est interdit de dupliquer localement son implémentation.

---

## 5.7.1. `validation/`

Contient les fonctions permettant de **vérifier la conformité d'une donnée sans la modifier**.

Toute validation générique doit utiliser en priorité :

```text
lyxal_core/validation
```

Un module métier peut définir une validation propre à son domaine uniquement lorsque celle-ci dépend réellement de règles métier.

Exemple :

```text
Validation générique UUID
→ lyxal_core/validation

Vérifier qu'un créneau Booking est disponible
→ lyxal_booking
```

---

## 5.7.2. `sanitize/`

Contient les fonctions permettant de :

* nettoyer ;
* normaliser ;
* transformer ;
* canonicaliser

une donnée avant son utilisation.

Toute normalisation générique doit utiliser en priorité :

```text
lyxal_core/sanitize
```

---

## 5.7.3. `security/`

Contient les primitives et helpers génériques liés à la sécurité.

Les modules ne doivent jamais réimplémenter localement une primitive déjà disponible dans :

```text
lyxal_core/security
```

Les opérations cryptographiques nécessitant une implémentation native restent déléguées aux composants Rust prévus par l'architecture Lyxal.

---

## 5.7.4. `utils/`

Contient les fonctions techniques génériques réutilisables.

Notamment :

* tableaux ;
* objets ;
* chaînes ;
* nombres ;
* dates ;
* collections ;
* comparaisons ;
* conversions ;
* cache ;
* runtime ;
* pipelines ;
* helpers.

`utils` ne doit jamais devenir un emplacement générique permettant d'y déposer de la logique métier.

---

## 5.7.5. Frontière Core / Module

Une fonction appartient à `lyxal_core` uniquement si elle est :

* générique ;
* indépendante d'un domaine métier ;
* réutilisable par plusieurs modules ;
* sans dépendance envers un module métier Lyxal.

Une fonction appartient au module métier si son comportement dépend :

* d'une table métier ;
* d'un état métier ;
* d'une règle fonctionnelle ;
* d'un workflow métier ;
* d'un contrat spécifique au module.

Exemples :

```text
Validation générique d'un UUID
→ lyxal_core/validation

Normalisation générique d'une chaîne
→ lyxal_core/sanitize

Comparaison générique de deux dates
→ lyxal_core/utils

Primitive générique de sécurité
→ lyxal_core/security

Vérifier qu'un créneau Booking est disponible
→ lyxal_booking

Déterminer si une erreur Lyxal est retryable
→ lyxal_error

Calculer la prochaine exécution d'un Job
→ lyxal_scheduler
```

---

## 5.7.6. Interdiction de Duplication

Il est interdit :

* de recopier une fonction de `lyxal_core` dans un module ;
* de créer une variante locale uniquement pour éviter d'appeler le Core ;
* de réimplémenter en Rust une fonction générique déjà prise en charge par le Core lorsque son exécution appartient à SurrealQL ;
* d'ajouter une logique métier spécifique dans `lyxal_core`.

---

## 5.7.7. Extension du Core

`lyxal_core` est considéré comme une fondation stable.

Une nouvelle fonction ne doit être ajoutée au Core que si :

1. aucun équivalent n'existe ;
2. son besoin est réellement transversal ;
3. elle ne contient aucune logique métier ;
4. son emplacement (`validation`, `sanitize`, `security` ou `utils`) est clairement identifié ;
5. son ajout a été explicitement validé par le CTO.

---

## 5.7.8. Entrées des modules : validation, nettoyage et contrôle par `lyxal_core` (obligatoire)

Toute fonction d'un module qui valide, nettoie ou contrôle (sécurité) les données reçues le fait **exclusivement** avec `lyxal_core` :

* **une valeur isolée** : la primitive correspondante (`fn::validation_*`, `fn::sanitize_*`, `fn::security_*`) ;
* **plusieurs champs d'un objet** ou une suite d'étapes : le **moteur unique**, c'est-à-dire `fn::validation_object_execute`, `fn::sanitize_object_execute` ou `fn::security_object_execute` (et leurs variantes `*_pipeline_execute` pour une valeur), avec les règles des catalogues `fn::<domaine>_step_catalog()` ;
* **une fonction appelée souvent** (remise d'un message, écriture d'un fichier, publication d'un événement…) : `fn::validation_fields_execute($params, { <champ>: { checks, required, nullable, default } }, "reject")`, forme du moteur unique dont les contrôles sont des fermetures qui appellent les primitives (`|$v: any| fn::validation_record($v, "mail_account")`). Même rapport (`valid`, `value`, `by_field`) ; la fonction ne charge que les validateurs qu'elle nomme, au lieu de tout le catalogue à chaque transaction.
* **une fonction du worker appelée par lots** (éléments d'une remise de courrier), sur décision du CTO seulement : primitives appelées directement, un appel par champ, et rapport par `fn::validation_checks_report($value, { <champ>: <résultat> })` (même rapport, clés inconnues refusées), car les fermetures recopient le lot à chaque contrôle.

Il est interdit dans un module :

* de réécrire une vérification ou une normalisation déjà couverte par le Core (format d'e-mail, longueur, bornes, UUID, trim, casse…), par une expression régulière ou une condition locale ;
* d'écrire son propre exécuteur de pipeline, de schéma d'objet, de rapport d'erreurs par champ, d'optimiseur, de traces ou de mesures : ces mécaniques existent une seule fois, dans `fn::utils_engine_*` ;
* de lever un `THROW` pour une donnée invalide : le module lit le rapport du Core (`valid`, `by_field`) et renvoie **son** erreur via `fn::error_result("<MODULE>_...", ...)`.

Une règle qui dépend d'une table, d'un état ou d'un workflow (ex. créneau Booking disponible) reste dans le module (§5.7.5) ; elle s'exécute **après** la validation par le Core. Une règle générique absente des catalogues est un besoin d'extension du Core (§5.7.7), signalé au CTO, jamais contourné localement.

```surql
DEFINE FUNCTION OVERWRITE fn::booking_create($params: object) {
    LET $language = $params.language ?? "fr";
    LET $report = fn::validation_object_execute($params, {
        fields: {
            customer_email: { pipeline: [{ rule: "email", options: { max_length: 254 } }], required: true },
            starts_at: { pipeline: [{ rule: "future_datetime", options: { allow_equal: false } }], required: true }
        },
        unknown_keys: "strip"
    }, 20);
    IF !$report.valid { RETURN fn::error_result("BOOKING_INVALID_INPUT", $language, { fields: $report.by_field }); };
    LET $cleaned = fn::sanitize_object_execute($report.value, { fields: { customer_email: { pipeline: [{ rule: "lowercase" }] } }, unknown_keys: "keep" }, 20);
    -- règles métier (disponibilité du créneau…) puis écriture
    ...
};
```

> **Règle d'or : `lyxal_core` fournit les briques ; les modules fournissent le métier.**

---

# ⚙️ 5.8. Contrat d'Intégration avec `lyxal_runtime`

`lyxal_runtime` est le moteur d'exécution officiel de Lyxal OS. Il est responsable de l'installation, de l'exécution, de la supervision et de la réconciliation continue de l'ensemble des modules.

Tout module développé pour la suite Lyxal OS doit respecter les 5 contrats suivants :

### 5.8.1. Contrat de Manifeste (`manifest.toml`)

Chaque module déclare formellement ses métadonnées, sa compatibilité SemVer, ses dépendances et ses ressources dans un fichier `manifest.toml` situé à la racine du module :

```toml
manifest_version = 1
id = "lyxal_booking"
name = "Lyxal Booking Engine"
version = "0.1.0"
description = "Moteur de réservation et gestion de calendriers Lyxal"
capabilities = ["booking"]

[runtime]
min_version = ">=0.1.0"

[[dependencies]]
id = "lyxal_auth"
version = ">=0.1.0"

[resources]
schemas = ["schema/tables.surql", "schema/fields.surql", "schema/indexes.surql"]
functions = ["functions/booking.surql"]
error_definitions = ["error/booking.surql"]
events = ["events/booking.surql"]
seeds = []
migrations = ["migrations/0001_initial.surql"]
```

* `lyxal_runtime` installe **exactement** les fichiers déclarés dans `[resources]`, par phase (`schemas`, `functions`, `error_definitions`, `events`, `seeds`, puis `migrations`) et dans l'ordre déclaré. Une clé inconnue du manifeste est refusée (`RUNTIME_MANIFEST_PARSE_ERROR`).
* Les migrations s'exécutent sous un bail distribué renouvelé tant qu'elles durent ; leur résultat n'est enregistré que si le nœud détient encore le bail (sinon `RUNTIME_LEASE_FENCED`). Une migration appliquée dont le contenu a changé arrête l'installation (`RUNTIME_MIGRATION_CHECKSUM_MISMATCH`).
* Chaque release porte l'empreinte de ses fichiers `[resources]` (`runtime_release.checksum`). Une release déjà installée sous le même numéro avec un autre contenu est refusée (`RUNTIME_RELEASE_CHECKSUM_MISMATCH`) : deux hôtes qui partagent une base se déploient du même commit.

> `lyxal_booking` ne déclare **pas** de dépendance vers `lyxal_notification` : conformément au §5.6.1, un producteur d'événements ne connaît jamais ses consommateurs. C'est `lyxal_notification` qui s'abonne à `booking.created` via `lyxal_event`.

### 5.8.2. Contrat Rust du Cycle de Vie (`LyxalModule`)

Chaque module expose une structure principale implémentant le trait officiel `lyxal_runtime::LyxalModule` :

```rust
use async_trait::async_trait;
use lyxal_runtime::{LyxalModule, ModuleContext, ModuleDescriptor, RuntimeError};

pub struct BookingModule {
    descriptor: ModuleDescriptor,
}

#[async_trait]
impl LyxalModule for BookingModule {
    fn descriptor(&self) -> &ModuleDescriptor {
        &self.descriptor
    }

    /// Hook d'installation : écritures en base, rejouables. Appelé par l'installateur du
    /// Runtime, sous bail d'installation, une seule fois par release pour toute la base.
    async fn install(&self, _ctx: &ModuleContext) -> Result<(), RuntimeError> {
        Ok(())
    }

    /// Réglages propres au processus : appelé à chaque démarrage de chaque nœud.
    async fn start(&self, _ctx: &ModuleContext) -> Result<(), RuntimeError> {
        Ok(())
    }

    async fn stop(&self, _ctx: &ModuleContext) -> Result<(), RuntimeError> {
        Ok(())
    }
}
```

* **Hook `install` une fois par release** : seul l'installateur (`install_package`, `install_packages`) appelle `install`, sous bail d'installation (`<module>:<version>`), une fois pour toute la base, par le premier nœud qui installe la release. Un second hôte, ou un redémarrage, trouve la release installée et passe le module à `Installed` sans rejouer le hook. `start_all` n'installe jamais : un module resté `Registered` fait échouer le démarrage (`RUNTIME_INVALID_STATE_TRANSITION`). Tout ce qui est propre au processus (clés en mémoire, connexions, inscriptions locales) va donc dans `start`.

### 5.8.3. Contrat des Processus de Fond (`LyxalWorker`)

Les modules ne doivent **JAMAIS** lancer de tâches `tokio::spawn` sauvages ou de boucles non supervisées. Tout processus continu d'arrière-plan doit implémenter `lyxal_runtime::worker::LyxalWorker` et coopérer obligatoirement avec le `CancellationToken` :

```rust
use async_trait::async_trait;
use lyxal_runtime::worker::{LyxalWorker, WorkerContext, WorkerDescriptor};
use lyxal_runtime::RuntimeError;
use std::time::Duration;

pub struct BookingReminderWorker {
    descriptor: WorkerDescriptor,
}

#[async_trait]
impl LyxalWorker for BookingReminderWorker {
    fn descriptor(&self) -> &WorkerDescriptor {
        &self.descriptor
    }

    async fn run(&self, ctx: WorkerContext) -> Result<(), RuntimeError> {
        while !ctx.is_cancelled() {
            tokio::select! {
                _ = ctx.cancellation.cancelled() => break,
                _ = tokio::time::sleep(Duration::from_secs(10)) => {
                    // Traitement périodique du worker
                }
            }
        }
        Ok(())
    }
}
```

### 5.8.4. Contrat des Sondes de Santé (`ModuleHealthCheck`)

Pour permettre au `HealthEngine` d'agréger la santé du système sans impacter les performances, les modules fournissent des sondes implémentant `ModuleHealthCheck` :

```rust
use async_trait::async_trait;
use lyxal_runtime::health::{HealthCheckResult, ModuleHealthCheck};
use lyxal_runtime::{ModuleContext, ModuleId, RuntimeError};

pub struct BookingHealthCheck {
    module_id: ModuleId,
}

#[async_trait]
impl ModuleHealthCheck for BookingHealthCheck {
    fn module_id(&self) -> &ModuleId {
        &self.module_id
    }

    async fn check(&self, _ctx: &ModuleContext) -> Result<HealthCheckResult, RuntimeError> {
        Ok(HealthCheckResult::healthy(
            self.module_id.clone(),
            0, // latence mesurée en ms
            Some("Booking engine operational".to_string()),
        ))
    }
}
```

### 5.8.5. Règle de Séparation : Modules vs `lyxal_server` (Hôte)

* Les modules métiers (`lyxal_booking`, `lyxal_crm`, etc.) dépendent **uniquement des traits et contrats** de `lyxal_runtime`.
* Les modules métiers **n'instancient jamais le Runtime** eux-mêmes.
* C'est le binaire hôte (`apps/lyxal-server`, `apps/lyxal-groupware` ou CLI) qui instancie le `LyxalRuntime` et démarre le serveur réseau. Hôtes de Lyxal OS : `lyxal_server` (`apps/lyxal-server`, API HTTP et modules du Noyau) et `lyxal_groupware` (`apps/lyxal-groupware`, ports du courrier, des agendas et des contacts, licence AGPL-3.0-only). Au démarrage, un hôte :
  1. installe le socle (`lyxal_core`, `lyxal_error`, schéma du runtime) par `lyxal_runtime::schema::install_foundation`, sous le bail d'installation du socle, puis ses définitions d'erreurs (`SERVER_*`, `GROUPWARE_*` ; rejouable) ;
  2. installe tous les modules hébergés par `install_packages` (releases, migrations sous bail) ;
  3. enregistre leurs workers et sondes de santé, puis démarre l'ensemble par `start_all` (moteur d'événements compris).
* **Identité d'hôte** : chaque binaire hôte a un nom fixe, inscrit dans son code et égal à l'`id` de son manifeste d'hôte (`lyxal_server`, `lyxal_groupware`), le même pour toutes ses copies et jamais réglable par configuration (`HostId`, passé à `RuntimeConfig::new`, à `EventEngineConfig::new`, au planificateur et aux abonnements). Chaque processus est un **nœud** (identifiant tiré au sort au démarrage) qui se déclare dans `runtime_node` (hôte, modules démarrés, empreinte du socle), avec un battement toutes les 10 s ; la ligne est retirée à l'arrêt propre et purgée après 7 jours sans battement.
* **Plusieurs hôtes sur une base** : chaque hôte ne traite que les événements de ses abonnements (§5.6.4) et que les tâches `handler` dont il a le code ; les tâches `function` et `event` du planificateur sont exécutées par n'importe quel hôte, et un seul planificateur est élu pour toute la base. Un socle remplacé par un binaire d'une autre empreinte met l'autre hôte en « dégradé ».
* **Réconciliation stricte par hôte** : en mode strict, le réconciliateur ne vise que les modules enregistrés dans son propre runtime ; les modules installés par un autre hôte sont listés dans `ReconciliationPlan::foreign_modules` (avec les hôtes vivants qui les déclarent), sans aucune action. Une action sur un module non enregistré échoue (`UnknownModule`), elle n'est jamais comptée comme exécutée.
* **Connexions à la base** : la session système d'un hôte est un pool de `[database] connections` connexions (`lyxal_surreal::SurrealPool` ; défaut : nombre de cœurs, 16 au plus), remis aux stores des modules ; le runtime, le moteur d'événements, les baux, l'installation et les requêtes `LIVE` gardent la connexion fixe. Les sessions d'utilisateur sortent de connexions à part, sans compte (`lyxal_host::persons`, `database.persons().open(jeton)`), ouvertes au besoin : `[database] person_sessions` par connexion (200 ; SurrealDB en refuse plus de 255), `person_connections` au plus (32) ; places toutes prises : refus immédiat, nommé dans chaque protocole (`GROUPWARE_PERSON_SESSIONS_FULL`, `SERVER_PERSON_SESSIONS_FULL`), santé « dégradée » dès 80 % ; un client de personne ne se clone jamais (`Surreal::clone` ouvre une session hors du compte), on clone la `PersonSession` ou son store. Elles sont rendues seulement une fois le jeton accepté, elles n'ont jamais les droits du système, même après une coupure ; l'hôte refuse de démarrer si une de ces connexions a le moindre droit (`--allow-guests`). `/ready` reste vrai tant qu'une connexion du pool au moins et une connexion des personnes répondent.
* **Code commun des hôtes** : le démarrage partagé par les hôtes (configuration en couches et sections `[secrets]` / `[storage]` communes, connexion à la base et refus de l'accès anonyme, socle sous bail et définitions d'erreurs de l'hôte, modules embarqués, santé `/live` `/ready` `/health`, journal, signal d'arrêt, adresse réelle du client, réseau masqué d'un client pour le journal, service HTTP) vit dans `crates/lyxal_host` (`MIT OR Apache-2.0`, code Lyxal seulement, jamais de code porté AGPL ou GPL) ; ses erreurs sont sans code et chaque hôte les traduit dans les siennes. Aucun paquet sous licence permissive ne dépend d'un paquet AGPL, même pour ses tests (`scripts/ci/check_agpl_isolation.py`) ; le sens inverse est permis (les essais de `lyxal-groupware` lancent `lyxal-server`).
* **Écoutes non HTTP** : un port réseau autre que le port HTTP de l'hôte (ports du courrier de `lyxal-groupware`) est lié au démarrage, avant toute installation, puis servi par un `LyxalWorker` supervisé (un par écoute, criticité `Required`, sockets gardées à travers les redémarrages) ; chaque connexion est une tâche d'un `JoinSet` du worker, drainée à l'arrêt dans un délai puis abandonnée. Le TLS de ces écoutes (implicite ou STARTTLS) est configuré par `lyxal_crypto::tls_server_config` et la poignée de main faite dans l'hôte (`tokio-rustls`, §11.3 règle 10) ; un en-tête PROXY n'est lu que depuis les réseaux déclarés d'un répartiteur, où il est exigé.
* Les modules hébergés sont **embarqués dans le binaire** : `build.rs` du serveur lit le `manifest.toml` de chaque module et inclut exactement les fichiers de `[resources]` (`lyxal_host::build::embed_modules` ; compilation en échec si un fichier manque). Héberger un module = l'inscrire dans `build.rs` et, s'il a du code Rust, déclarer son `LyxalModule` et ses services dans les modules de l'hôte (`apps/lyxal-server/src/modules/`) ; un module sans code Rust est porté par un `ManifestModule` construit depuis son manifeste.
* Les erreurs de l'hôte sont préfixées par son nom (`SERVER_` pour `lyxal_server`, `GROUPWARE_` pour `lyxal_groupware`) et répondent au contrat `LyxalResult` (`{ ok, data, error }`), sans détail interne pour le client.

---

# 🏗️ 6. Hiérarchie des Dépendances Inter-Modules

La hiérarchie générale devient :

```text
Fondation Transversale
lyxal_core
(validation / sanitize / security / utils)
        │
        ▼
Noyau Technique & Moteur
lyxal_error
lyxal_surreal
lyxal_crypto (AES-256-GCM, chiffrement de fichiers en flux, TLS côté serveur et côté client (opportuniste, vérifié par webpki-roots ou DANE pour SMTP : vérificateur TLSA, RFC 6698, 7671, 7672, décision W3), SHA-256, BLAKE3, Argon2id, HMAC et clés HMAC scellées en enc:v2, HKDF, signatures RSA et Ed25519 (clés RSA importées en PKCS#8 ou PKCS#1), DKIM)
lyxal_parsing (lecture CSV, XML, JSON en flux avec rejets explicites, sans base ni logique métier)
lyxal_outbound (client HTTP sortant commun, Rust seul, sans base ni code d'erreur, licence MIT OR Apache-2.0, juste au-dessus de lyxal_crypto : seule façon d'appeler un service extérieur en HTTP ; trois régimes de destination — fixe dans le code, déclarée par la définition d'un connecteur, choisie par une personne avec contrôle SSRF complet (résolution vérifiée et épinglée, réseaux internes refusés) — ; TLS par lyxal_crypto::tls_client_config, aucune redirection, délais, réponses bornées (gzip décodé même non demandé, limite sur le contenu décompressé, autre encodage refusé ; miniz_oxide, Rust pur) ; seau de débit, reprises (lectures sur 429, 5xx et réseau, écritures sur 429 seulement, outcome_unknown jamais rejoué, écriture idempotente), Retry-After en secondes ou en date, en-tête d'attente propre à un service, annulation ; erreurs classées que chaque module traduit en ses codes ; authentification sans état : clé d'API, Basic, Bearer, en-têtes composés, signature AWS SigV4 de chaque essai (HMAC-SHA256 et SHA-256 de lyxal_crypto, requête envoyée sous sa forme canonique), signature HTTP de chaque essai en plus du jeton (auth::http_signature, brouillon « HTTP Signatures » rsa-sha256 : Date, Digest SHA-256 du corps envoyé, identifiant de requête tiré par OsRng, Signature sur (request-target), date, digest et identifiant, par RsaSigningKey::sign_rs256 et sha256 de lyxal_crypto, aucune primitive propre), OAuth 2.0 client_credentials (quatre champs de formulaire non secrets de plus au besoin, noms contrôlés), assertion JWT RS256 de compte de service, JWT RS256 d'application GitHub et jeton d'installation, code d'autorisation avec PKCE S256, renouvellement, révocation ; demandes de jeton et de révocation dans les trois régimes de destination, par le même chemin que les requêtes (adresse de jeton saisie : contrôle SSRF complet), appel de connexion et de déconnexion d'un jeton de session (auth::session, sans état) ; jeton VAPID des services push (auth::vapid, signé par lyxal_crypto) et règle d'hôtes permis (HostRule::check), communs à lyxal_notification et lyxal_mail ; utilisé par lyxal_notification, lyxal_infra, lyxal_connect et lyxal_mail)
lyxal_event
lyxal_runtime (Manifeste, Installation, Migrations, Cycle de vie, Workers, Santé, Baux, Réconciliation ; base en mode strict installée avec le socle)
lyxal_auth (identités, organisations, rôles, permissions, invitations, contrôle des droits, connexion, sessions, jetons et double facteur ; mots de passe d'application des logiciels de courrier, d'agenda et de contacts, limités à des permissions d'une organisation et aux protocoles choisis à la création (smtp, imap, pop3, managesieve, dav, jmap ; liste fermée fn::auth_app_password_protocols, non modifiables) : un autre protocole est refusé avant toute session, sans compter d'échec, noté au journal des connexions (AUTH_APP_PASSWORD_PROTOCOL_NOT_ALLOWED, traduit par l'hôte en refus identique à un mauvais mot de passe) ; droits des mots de passe d'application contrôlés par lots de 500 pour les autres modules (fn::auth_app_password_permitted, session système ; même réponse pour un mot de passe absent, expiré ou révoqué))
lyxal_i18n (langues : référentiel CLDR et choix de la langue ; clés et traductions avec surcharges par organisation ; rendu des messages, nombres, dates et montants par ICU4X ; import et export JSON et XLIFF)
lyxal_base (référentiels transversaux : unités de mesure et types d'unités, libellés traduits par les clés de lyxal_i18n, SurrealQL seul)
lyxal_secrets (coffre-fort des secrets applicatifs : fiches, versions scellées par lyxal_crypto sous une clé par organisation et une clé maîtresse propre, étiquettes, droits par opération, ticket de lecture tracé, journal chaîné, rescellement après rotation, alertes d'échéance et rotation des secrets en quatre étapes sans coupure, accès temporaires, demandes approuvées, protections et accès d'urgence, partages à usage unique, clés « fichiers » par organisation qui scellent les clés des fichiers chiffrés des autres modules et leurs clés HMAC (clé de recherche d'une boîte du courrier, seal_hmac_key / open_hmac_key), une clé retirée étant détruite seulement quand tous les modules utilisateurs déclarés l'ont libérée (registre secrets_key_user, fn::secrets_tenant_key_release), sorte managed_token des jetons renouvelés par un module (deux versions, compteurs et résumé journalier au journal, purge immédiate à la suppression), routes HTTP de l'hôte, procédures d'exploitation)
lyxal_storage (fichiers et documents stockés : buckets, fiches de fichiers, états, droits, quotas et compteurs de volume ; octets écrits et lus en flux sur disque ou sur un service S3 avec empreinte, type réel contrôlé et antivirus optionnel, buckets chiffrés (une clé par fichier scellée par lyxal_secrets), nettoyage et rescellement par une tâche planifiée, envoi (simple ou reprenable, protocole tus) et téléchargement par les routes de l'hôte)
lyxal_scheduler (tâches différées et périodiques : tâches déclarées par les modules installés, files, calendriers d'exceptions, planifications, exécutions réservées sous bail avec places par file et par organisation, nouvelles tentatives, chevauchement, rattrapage, rejeu de période, permission propre de la tâche pour tout ce qui la fait exécuter, journal et événements ; calcul des dates en Rust ; moteur : planificateur élu par le bail leader du runtime avec garde de génération, exécuteurs par file, handlers Rust inscrits par les modules, fonctions SurrealQL, publications différées ; routes HTTP de l'hôte, procédures d'exploitation)
lyxal_connect (connecteurs vers les services extérieurs, SurrealQL et Rust, licence MIT OR Apache-2.0, après lyxal_scheduler et avant lyxal_notification ; PR 1 : catalogue de connecteurs écrits en fichiers connectors/<id>.surql de fonctions SurrealQL pures fn::connect_op_<id>_v<majeure>_* (données, requête et réponse de chaque opération), contrôlés sur liste blanche par ConnectorChecker (CI scripts/ci/check_connectors.py, installation, publication), installés ou publiés à chaud par DefinitionInstaller dans une seule transaction (version, empreinte et texte gardés, droit connect.definition.publish et assurance récente), appelés par ConnectorRunner sous l'accès d'enregistrement sans droits lyxal_connect_runner avec description de requête contrôlée ; réglages, applications OAuth, connexions par organisation (visibilité private, organization, roles), parcours d'autorisation, préparation d'un appel (droits, portées, entrées par lyxal_core), renouvellement réservé à génération, points d'arrivée des webhooks et boîte d'arrivée dédoublonnée, journal chaîné, événements connect.* sans secret ; PR 2 : parcours OAuth (PKCE S256, témoin de navigateur, échange par lyxal_outbound), jetons rangés dans lyxal_secrets en managed_token (deux versions, journal allégé, purge immédiate à la suppression), renouvellement réservé à génération et cache par nœud (TokenSource), connexions par clé, révocation chez le fournisseur au mieux, tâches connect.refresh et connect.purge, sonde (mode strict de la base), hébergé par lyxal-server (section [connect], routes /api/v1/connect/*) ; PR 3 : exécution des opérations par ConnectClient (préparation, fonctions du connecteur, transport par lyxal_outbound en destination déclarée ou choisie, classes traduites en codes CONNECT_*, reprises dans le budget d'essais, renouvellement après un jeton refusé, pagination par next, version et empreintes de chaque appel), essai et activation des connexions par clé, opération « qui suis-je » du compte extérieur, recherche plein texte du catalogue (libellés français et anglais), encodeurs mime_base64url et multipart_related, connecteurs de la V1 http, google, microsoft, slack et stripe avec leurs cas enregistrés, route de publication POST /api/v1/connect/definitions et d'essai POST /api/v1/connect/connections/{id}/test, PR 4 : webhooks entrants — réception POST /api/v1/connect/webhooks/<clé> sans session (débit par IP et par adresse, 404 identique, taille bornée avant lecture, poignées de main de Slack, Microsoft et Google, vérification de la signature ou du jeton par lyxal_crypto (schémas de la PR A4), horodatage à 5 minutes, boîte d'arrivée dédoublonnée et événement connect.webhook.received, aucun traitement pendant la requête), points d'arrivée POST et DELETE /api/v1/connect/endpoints (clé de l'adresse et secret de signature tirés par OsRng, secret dans lyxal_secrets, adresse rendue une fois), webhook d'application routé par compte (Slack), abonnements chez le fournisseur écrits en Rust (canal watch de Google, abonnement Microsoft Graph et son cycle de vie, point d'arrivée Stripe créé par l'API) tenus au nom de l'auteur, tâche connect.webhook_renew, connecteur webhook générique de réception seule, secrets ordinaires et de signature détruits aussitôt à la suppression (fn::secrets_consumer_secret_destroy de lyxal_secrets) ; PR 5 : déclencheurs par interrogation — abonnements d'une connexion à un déclencheur polling de son connecteur (fn::connect_trigger_subscribe, _unsubscribe, _list ; droit connect.webhook.manage, au nom d'une personne qui peut utiliser la connexion ; routes /api/v1/connect/triggers), table connect_poll_state (curseur du fournisseur, fenêtre des clés vues, réservation à génération), tâche connect.poll (chaque minute, et tout de suite pour un abonnement neuf par fn::scheduler_run_enqueue) qui réserve les abonnements dus (fn::connect_poll_claim), appelle l'opération de liste par ConnectClient une page à la fois et enregistre chaque page par fn::connect_poll_commit (garde de génération, déduplication déclarée par clé ou plus grand horodatage, premier passage sans rien signaler, nouveautés rangées dans la boîte d'arrivée et événement connect.trigger.items sans donnée, curseur gardé en fin de passe, curseur refusé repris neuf avec connect.trigger.cursor_reset, échecs comptés et repoussés), déclencheurs gmail_messages (historyId) et calendar_changes (syncToken) de Google, sonde (abonnements en retard ou en échec répété) ; décision du CTO : à la suppression d'une connexion, abonnements de ses points d'arrivée supprimés d'abord chez le fournisseur au mieux (journalisé et compté), puis jeton révoqué et secrets détruits, abonnements d'interrogation supprimés ; programme « catalogue complet » (plan validé par le CTO le 2026-12-01) : PR A1 — connecteurs en paquets connectors/<id>/ (en-tête connector.json, opérations déclarées en JSON par service dans services/<service>.json, fonctions SurrealQL propres fn::connect_op_<id>_v<majeure>_* pour les seuls cas particuliers dans functions/), qui remplacent les fichiers connectors/<id>.surql ; opérations déclarées lues par fn::connect_declared_request et _response (liaisons input, config, account, page ; corps JSON, formulaire ou encodeur ; en-têtes JSON sérialisés par Rust ; neuf styles de pagination dont l'adresse complète et la suite par une autre opération ; sept styles d'erreur ; sortie par pointeur) ; paquet contrôlé par ConnectorPackage (JSON fermé, limites de 3 000 opérations et 64 services) ; paquets embarqués compressés par build.rs, enregistrés au catalogue publié par la release (connect_package, opérations cherchables connect_operation) et installés à l'activation par l'hôte, réinstallés après une release par la tâche connect.catalog_install ; publication à chaud d'un paquet (POST /api/v1/connect/definitions, corps JSON { files }) ; libellés des opérations dans le paquet ; encodeur multipart_form_data, sortie binaire ; sonde sans INFO FOR DB ; connecteurs de la V1 et d'essai convertis ; PR A2 : adresses paramétrées (étiquettes {nom} des adresses de base, d'autorisation, de jeton et de révocation, déclarées par address_labels de l'en-tête avec leur source config, app ou token et leurs règles du Core ; valeurs vérifiées par lyxal_core, gardées à part dans connect_connection.address et fixées à la création ; remplacées par Rust (src/address.rs) qui contrôle chaque valeur, label DNS ou segment de chemin, et l'hôte obtenu ; codes CONNECT_ADDRESS_LABEL_INVALID et CONNECT_TENANT_REQUIRED), GraphQL déclaré (corps graphql : document littéral d'une seule opération, query pour une lecture, mutation pour une écriture, variables liées ; pagination graphql_cursor par pageInfo ; userErrors et débit calculé par le coût dans le style graphql_errors), connexion d'application Microsoft client_credentials au point de jeton de son locataire (essai et « qui suis-je » propres au moyen : GET /organization, compte extérieur = locataire), nom de l'en-tête de la clé choisi par une connexion HTTP générique (header_config), connecteur d'essai test_shop ; OAuth 2.0 du connecteur HTTP générique (accord du CTO du 2026-12-02 : moyens oauth2_code et oauth2_client_credentials sans adresse déclarée, application propre à une connexion connect_app.dedicated créée avec elle par les routes oauth/start et connections (objet oauth), adresses d'autorisation, de jeton et de révocation saisies vérifiées par lyxal_core et relues contre http_allowed_hosts à chaque usage (fn::connect_oauth_entry), fixées à la création, une seule connexion, supprimée avec elle secret client compris, jamais servie purgée après un jour ; points de jeton et de révocation appelés en destination choisie de lyxal_outbound) ; PR A3 : compte de service Google (moyen oauth2_jwt_bearer : clé JSON lue en Rust et rangée dans lyxal_secrets, jamais en base ; adresse du compte, identifiant de clé et utilisateur incarné vérifiés par lyxal_core et fixés à la création dans connect_connection.service_account, une connexion par utilisateur délégué, droit connect.connection.manage ; portées choisies à la création et contrôlées à chaque appel ; assertion RS256 signée par lyxal_crypto::RsaSigningKey et échangée par lyxal_outbound au point de jeton déclaré, jeton gardé en mémoire par nœud ; délégation refusée en CONNECT_SCOPE_MISSING, clé mal formée en CONNECT_SERVICE_ACCOUNT_INVALID ; essai par « qui suis-je ») ; PR A4 : points d'arrivée — adresse réaffichée au nom de l'appelant (GET /api/v1/connect/endpoints/{id}/url, fn::connect_webhook_url_reveal, droit connect.webhook.manage, réaffichage compté et journalisé, clé lue dans lyxal_secrets), rotation sans coupure du secret de signature (POST /api/v1/connect/endpoints/{id}/rotate : fn::connect_webhook_rotate_begin au nom de l'appelant, nouveau secret tiré par OsRng, saisi ou rendu par le fournisseur et rangé dans une nouvelle fiche, abonnement recréé ou modifié avec lui, bascule fn::connect_webhook_rotate_commit, ancien secret accepté pendant le chevauchement de 1 h à 7 jours puis détruit par connect.purge, ancien abonnement supprimé à la fin du chevauchement (décision du CTO du 2026-12-02 : abonnement recréé gardé et reçu pendant le chevauchement, supprimé au mieux par connect.purge avant la destruction de l'ancien secret, échec compté et repris, abandon au troisième), échec abandonné par fn::connect_webhook_rotate_abort, secret changé en place chez le fournisseur à issue inconnue jamais détruit (écriture réémise, sinon ancien secret rendu et confirmé, sinon bascule à issue inconnue : deux secrets acceptés, levée par connect.webhook_renew) ; code CONNECT_WEBHOOK_ROTATION_IN_PROGRESS), vérification hmac paramétrée (algorithme sha256 ou sha1 en vérification, encodage, contenu signé de liste fermée, liste t=…,v1=…, horodatage en secondes ou millisecondes) qui remplace slack_v0, stripe_v1 et hmac_sha256_hex, signatures ed25519 et rsa_sha256 à clé publique saisie, poignées de main GET (meta_hub_challenge, dropbox_challenge, twitter_crc) et POST (zoom_url_validation, asana_hook_secret et notion_verification_token : secret reçu une seule fois, origine handshake, réservation de 5 minutes reprise après un arrêt et confirmée après le rangement ; code CONNECT_HANDSHAKE_INVALID), corps de formulaire (body_format), abonnements du lot B github_hook, shopify_webhook_subscription, brevo_webhook, qonto_webhook_subscription et pennylane_webhook_subscription (forme à confirmer à la PR B) ; PR A5 : interrogation de Microsoft Graph par requête delta (déclencheurs mail_changes, calendar_changes (calendarView/delta dans une fenêtre past_days / future_days qui glisse), drive_changes : curseur @odata.deltaLink appelé tel quel, pages @odata.nextLink en adresse complète, 410 repris neuf, clés bornées par version), de Stripe (events_polled : liste des événements depuis le plus grand created vu, déduplication par identifiant) et de Google Drive (drive_changes : changes.getStartPageToken puis changes.list, newStartPageToken) ; intervalle modifiable d'un abonnement (fn::connect_trigger_update, route PATCH /api/v1/connect/triggers/{id}) ; reprise des suppressions chez le fournisseur restées en échec (table connect_remote_cleanup ouverte avant la destruction des secrets au retrait d'un point ou à la suppression d'une connexion, fn::connect_remote_cleanup_due, _claim (une reprise réservée juste avant son appel) et _record en session système, réservation à génération, recul exponentiel, abandon à 7 jours avec l'événement connect.webhook.remote_cleanup_failed ; jeton d'une connexion supprimée gardé et renouvelable jusqu'à la fin des reprises, 7 jours au plus — décision du CTO, plan §15 point 4 — puis révoqué et détruit par connect.purge) ; PR A6 : mesures du nœud (ConnectMetrics : appels par connecteur, service, opération, version et classe d'issue, durées de chaque étape, octets, renouvellements, webhooks, passes d'interrogation ; sans donnée personnelle ni secret ; exportées par GET /metrics de lyxal-server, section connect) et compteurs par organisation (table connect_usage par jour, organisation, connexion et service : appels réussis, refusés et en échec, octets envoyés et reçus ; cumulés en mémoire par nœud (UsageLedger) et écrits une fois par minute par lots de 500 par fn::connect_usage_flush en session système, par le worker supervisé lyxal_connect:connect.usage_flush, dernière écriture à l'arrêt propre puis par l'hôte après le drainage HTTP ; écriture rejouable sans double compte : identifiant de lot tiré par le nœud, inscrit dans connect_usage_batch dans la même transaction que les ajouts ; lecture fn::connect_usage_list, droit connect.audit.read, période de 400 jours au plus (CONNECT_USAGE_RANGE_INVALID) ; conservation usage_retention_days de l'installation, 400 jours par défaut, purge par connect.purge) ; PR A7 : authentifications du catalogue — installation d'application GitHub (moyen github_app_installation : clé PKCS#8 ou PKCS#1 de l'application lue en Rust par lyxal_crypto (import_pkcs8, import_pkcs1) et rangée en PKCS#8 dans lyxal_secrets avec son identifiant, identifiant vérifié par lyxal_core et fixé à la création dans connect_connection.app_installation, installation en étiquette d'adresse config du point de jeton, droit connect.connection.manage ; JWT RS256 de l'application signé par lyxal_crypto::RsaSigningKey et échangé par lyxal_outbound au point de jeton déclaré, jeton d'installation gardé en mémoire par nœud et redemandé après un 401 ; clé illisible refusée en CONNECT_APP_KEY_INVALID), clé composée (composite_key : parties et gabarits d'en-têtes déclarés, noms des parties comparés par lyxal_core, valeurs contrôlées et rangées ensemble dans lyxal_secrets, en-têtes sensibles posés par lyxal_outbound), signature AWS SigV4 (aws_sigv4 : service et région déclarés, région littérale ou étiquette d'adresse, clé d'accès et jeton de session dans lyxal_secrets, signature de chaque essai par lyxal_outbound) ; liste fermée apply à part des moyens ; connecteur d'essai test_auth ; OAuth 1.0a et certificat client TLS reportés (besoins lyxal_crypto) ; lot A réalisé ; PR G1 : générateur scripts/connect/generate.py (OpenAPI 3.0 et 3.1, Swagger 2.0 converti ; réglages connectors/<id>/generate.toml et rapport coverage.md hors du paquet (GENERATION_FILES) ; entrées en règles de lyxal_core, règle manquante signalée ; noms stables, effet, idempotency_header, écritures sensibles, pagination et erreurs parmi les styles existants ; déclencheurs polling proposés, webhooks lus ; cas enregistrés générés et rejoués ; régénération avec écarts et version ; aucune traduction, glossaire scripts/connect/glossaire.toml ; CI : génération reproduite, points à relire cochés, libellés français écrits, un cas par opération), connecteur d'essai généré test_openapi ; PR G2 : entrées GraphQL (schéma SDL ou introspection : une opération par requête et mutation racine, document minimal des champs scalaires et des identifiants des objets liés à profondeur 2 à relire, une entrée par argument, corps graphql, pagination graphql_cursor des connexions, erreurs graphql_errors avec user_errors des mutations, abonnements exclus ; réglages [graphql]), Google Discovery (ressources et méthodes, noms tirés de l'identifiant de la méthode, flatPath pour l'expansion réservée, formats de Google en règles de lyxal_core, erreurs google) et Dropbox Stone (fichier ou répertoire .stone : alias, structures, unions, routes RPC en POST et versions _v<n>, effet tiré de la portée, routes de contenu et en aperçu exclues, suite …/continue en continue_operation, erreurs sur /error/.tag ; réglages [stone]), ramenées à une description OpenAPI à extensions x-lyxal-* lue par le même générateur ; adresses OAuth de Discovery et Stone écrites dans [auth] entries ; connecteurs d'essai générés test_graphql, test_discovery et test_stone, cas rejoués ; PR G3 : suivi du catalogue et des spécifications — tableau de bord scripts/connect/coverage.py (par connecteur et par entrée de spécification : opérations déclarées, générées, gardées, exclues et rejouées par un cas, version et empreinte de la spécification, points à relire non cochés, écarts depuis la génération précédente, anomalies), suivi scripts/connect/spec_watch.py (spécification relue depuis [source] path, ou [source] download par --fetch : bibliothèque standard, HTTPS, délai, taille bornée, redirections vers le même hôte seulement ; empreinte et version comparées à celles notées dans coverage.md par generate.py, génération rejouée en mémoire pour les opérations ajoutées, retirées ou modifiées et la version qui en résulterait ; à la main ou par une tâche planifiée hors production, jamais par la CI), CONNECTORS.md §11.1 ; PR B1 : connecteurs générés puis relus github (OpenAPI de api.github.com, licence MIT recopiée ; 1 198 opérations dans 45 services, 95 exclues avec leur raison ; OAuth 2.0 PKCE, installation d'application GitHub, jeton personnel ; en-têtes X-GitHub-Api-Version et Accept fixés ; style d'erreur github ; abonnements github_hook de dépôt et d'organisation ; interrogation des notifications et des événements d'un dépôt), notion (OpenAPI sans licence, non recopiée : [source] download et empreinte ; 65 opérations, téléversement multipart_form_data en une partie ; Bearer et OAuth 2.0 en Basic ; en-tête Notion-Version ; webhook saisi avec poignée de main notion_verification_token ; interrogation des pages et des sources de données) et dropbox (Stone, licence MIT recopiée ; 196 opérations, routes de contenu par l'hôte content.dropboxapi.com et l'en-tête Dropbox-API-Arg, 4 Mio au plus ; OAuth 2.0 PKCE hors ligne ; webhook saisi avec poignée de main dropbox_challenge ; interrogation par le curseur de files/list_folder) ; un cas enregistré par opération, rejoué ; générateur : [headers], [effects], [cases.input], host_suffixes, unions de formes mêlées en allowed_types, jetons d'exemple remplacés dans les cas ; PR B2 : connecteurs générés puis relus hubspot (107 descriptions OpenAPI du catalogue de HubSpot, sans licence, non recopiées : [source] download et empreinte du répertoire ; 1 035 opérations dans 56 services (64 au plus par paquet), 151 exclues avec leur raison ; OAuth 2.0 sans PKCE et jeton d'application privée ; style d'erreur hubspot ; interrogation des objets du CRM par la recherche sur la date de dernière modification ; webhooks d'application à venir), brevo (OpenAPI, licence MIT recopiée, exemples de clés remplacés ; 311 opérations ; clé d'API ; abonnements brevo_webhook transactionnels et marketing, forme confirmée ; interrogation des événements des courriels transactionnels) et whatsapp (OpenAPI de facebook/openapi, licence MIT recopiée, exemples de jetons remplacés, motif E.164 corrigé ; 85 opérations, version v23.0 fixée dans le chemin, médias et flux en multipart_form_data ; jeton d'utilisateur système ; style d'erreur meta ; webhook saisi avec poignée de main meta_hub_challenge ; opérations des fournisseurs de solutions exclues) ; un cas enregistré par opération, rejoué ; générateur : API en plusieurs fichiers ([services.files]), versions datées, [paths.fixed], portées communes des exigences alternatives, motifs de jetons de Brevo, HubSpot et Meta ; PR B3 : connecteurs générés puis relus qonto (blocs OpenAPI des pages de la référence Business API réunis, sans licence, non recopiés, empreinte notée ; 185 opérations dans 35 services, 15 exclues avec leur raison ; OAuth 2.0 et clé composée identifiant:clé secrète ; sessions d'authentification forte et du bac à sable exclues ; virements, cartes et suppressions marqués sensibles sous les portées distinctes de Qonto ; abonnement qonto_webhook_subscription corrigé (v2/webhook_subscriptions, types) ; interrogation des transactions d'un compte), pennylane (OpenAPI Company V2, sans licence, non recopiée : [source] download et empreinte ; 175 opérations dans 29 services, 14 exclues ; OAuth 2.0 et jeton d'entreprise ; portées en alternatives ; abonnement pennylane_webhook_subscription confirmé ; interrogation du journal des changements) et shopify (schéma d'introspection de l'API GraphQL d'administration 2026-10 par la chaîne G2, sans licence, non recopié ; 755 opérations dans 42 services choisis par motif du nom, 81 exclues (dépréciées ou rendant un secret) ; jeton d'application personnalisée et OAuth 2.0 par boutique (étiquette d'adresse shop), jeton posé dans X-Shopify-Access-Token ; style graphql_errors ; abonnement shopify_webhook_subscription corrigé (uri) par sujet) ; un cas enregistré par opération, rejoué ; générateur : [graphql] skip_connections et page_size, [[services.pattern]], [inputs] headers_omitted et integers, scopes_any, [cases] config, motifs de jetons de Qonto, Shopify et des secrets de signature ; lot B réalisé ; PR V1-1 : connecteur stripe complet généré depuis stripe/openapi (552 opérations dans 38 services, aides de test exclues, encodeur form_brackets des formulaires imbriqués, Idempotency-Key sur les écritures, Stripe-Version fixé, un cas enregistré par opération) ; PR V1-2 : connecteur slack complet généré depuis la documentation de Slack (304 opérations dans 35 services, 81 méthodes exclues dont les dépréciées et retirées, POST en formulaire, erreurs slack_ok, portées en alternatives, search.* et admin.* par jeton d'utilisateur saisi, un cas enregistré par opération) ; PR V1-3 : connecteur google généré depuis 55 documents Google Discovery réunis (36 services, 1 748 opérations générées et 14 écrites à la main gardées, 1 182 exclues avec leur raison ; adresse de base par opération http.base_url, hôte déclaré contrôlé ; une portée exigée par opération (scope_order), les autres offertes ; téléversements multipart_related et téléchargements alt=media en variantes ; clé d'API x-goog-api-key ; un cas enregistré par opération, rejoué) ; PR V1-4 : connecteur microsoft généré depuis la description OpenAPI de Microsoft Graph v1.0 (msgraph-metadata, licence MIT, recopiée compressée ; 29 services, 2 655 opérations générées et 11 écrites à la main gardées, 15 588 exclues avec leur raison par le périmètre [scope] du générateur ; aucune portée déclarée par la description ; navigations écartées des entrées, $select en texte à virgules ; un cas enregistré par opération, rejoué) ; connecteurs de la V1 complétés ; lot C1 : connecteurs générés puis relus payfit (API Partner, clé d'API, 30 opérations, entreprise saisie à la création), lucca (Lucca API 2024-11-01, licence Apache 2.0 recopiée, connexion d'application client_credentials, adresse {account}.ilucca.net, 76 opérations, création d'un point d'arrivée de webhook exclue car elle rend son secret), yousign (API v3, environnement api ou api-sandbox par étiquette d'adresse, 161 opérations, abonnements de webhook exclus car ils rendent leur secret), dropcontact (6 opérations) et insee_sirene (API Sirene 3.11, 8 opérations) ; un cas enregistré par opération, rejoué ; générateur : [inputs] plain, [cases.replace] (exemples personnels remplacés par des valeurs fictives), [output] binary, [inputs] untyped_values, [source] suffix, dates YAML en texte, SIRET contrôlé par la clé de Luhn (texte envoyé), motifs sans espace en tête ni en fin réécrits sans anticipation ; plateformes agréées, Chorus Pro, annuaire du portail public de facturation, Cegid, EBP, Odoo, Sage et noCRM.io reportés (aucune description publique lisible par machine ou compte nécessaire), Sellsy et Procore reportés (taille) ; vérification des webhooks Svix (PayFit) signalée ; lot C2 (administrations ouvertes, sans compte) : connecteurs générés puis relus au moyen none seul, catégorie public_data, recherche_entreprises (DINUM, licence MIT recopiée, 3 opérations dont l'essai service_check écrit à la main), api_geo (Swagger 2.0, 13 opérations, listes en textes à virgules), geoplateforme (géocodage de la BAN, autocomplétion et recherche de l'IGN, trois descriptions réunies, 11 opérations, géocodage par lot et asynchrone exclus), api_carto (six modules de l'IGN, 38 opérations dont l'essai service_check), jours_feries (2 opérations, zone metropole par défaut), un connecteur par portail Opendatasoft public — bodacc, boamp, journal_officiel (BALO, associations), annuaire_administration, open_urssaf, data_economie, info_financiere — (Explore API v2.1, « Copyright Opendatasoft » non recopiée, 7 opérations chacun, exports exclus), un par instance Data Fair — data_ademe (RGE, DPE), data_laposte (codes postaux) — (17 opérations chacun, lectures publiques, fichiers entiers exclus), mon_entreprise (Urssaf, évaluations publicodes en lecture, 6 opérations) et rnb (Référentiel national des bâtiments, 18 lectures ouvertes, écritures par jeton de compte reportées) ; codes INSEE et de département de la Corse (2A, 2B) acceptés par api_carto, longitudes négatives par l'autocomplétion de geoplateforme ; un cas enregistré par opération, rejoué ; générateur : descriptions d'un même hôte à chemins différents réunies (chemins préfixés), extension collée à un paramètre de chemin, [inputs.defaults], codes de réponse YAML entiers, collectionFormat de Swagger 2.0, motif d'un paramètre remplacé ([inputs.patterns], motif ancré contrôlé), barre oblique finale gardée ([paths] trailing_slash) ; format déclaré : http.trailing_slash (barre oblique finale des chemins de Django REST Framework, posée par le transport, aucun segment vide admis ; décision du CTO du 2026-12-21, délégation) ; Gels des avoirs (hôte injoignable), Sitadel (aucune description) et Cadastre d'Etalab (fichiers entiers) reportés  ; lot C3 (comptes gratuits) : connecteurs générés puis relus la_bonne_alternance (API Apprentissage, Licence Ouverte 2.0 recopiée, clé d'API en Bearer, 18 opérations), judilibre (Cour de cassation par PISTE, clé d'API dans l'en-tête KeyId, environnement api ou sandbox-api en étiquette d'adresse, 7 opérations), legifrance (DILA par PISTE, Swagger 2.0 sous Licence Ouverte 2.0 recopiée, connexion d'application client_credentials, lectures en POST, 61 opérations, adresse de production à confirmer aux essais réels), insee_melodi (Licence Ouverte 2.0 recopiée, sans compte, 13 opérations, page suivante par adresse complète), insee_series (BDM, sans compte, réponses SDMX-ML en texte, 4 opérations), insee_metadonnees (code officiel géographique, sans compte, 99 opérations, 6 exclues pour schémas extérieurs non publiés), webstat (Banque de France, portail Opendatasoft, clé d'API dans le paramètre apikey, 7 opérations) et bdnb (API BDNB Open du CSTB, tables PostgREST sans compte, 53 opérations, tables de plus de 64 colonnes exclues) ; un cas enregistré par opération, rejoué ; générateur : [inputs] form_objects (objet de requête de style form éclaté en ses membres déclarés), format de date écarté pour les noms de [inputs] plain, schéma « type: date » lu comme un texte au format date ; Météo-France (descriptions sans hôte ni réponses décrites, en-tête de la clé non documenté), France Travail et La Poste (descriptions servies à un compte seulement) reportés, INPI RNE au lot C3 bis (moyen « session ») ; lot C4 (facturation électronique) : connecteurs générés puis relus, descriptions sans licence non recopiées, axonaut (API v2, clé d'API dans l'en-tête userApiKey, 136 opérations, page demandée par l'en-tête page), sellsy (API v2, OAuth 2.0 PKCE ou connexion d'application client_credentials, 428 opérations générées et le « qui suis-je » staff_whoami écrit à la main, pagination par recherche de position, lectures en POST, envois multipart et /batch exclus, corps de la demande de jeton à confirmer aux essais réels) et abby (API publique, clé d'API en Bearer, 147 opérations, enveloppe paginée docs / hasNextPage / nextPage, création de webhook exclue car elle rend son secret, téléversements par adresse signée exclus) ; un cas enregistré par opération, rejoué ; générateur : [writes] sensitive (écritures sensibles nommées à la relecture), [inputs] bracket_lists (listes de requête écrites nom[]), [inputs] free_objects (objets à clés libres bornés par leur taille : champs personnalisés d'Axonaut), liste de libellés déclarée pour un entier non reprise comme énumération ; connecteur générique XP Z12-013 (fichiers associés servis à un compte AFNOR), Chorus Pro (jeton OAuth et en-tête secret cpro-account à la fois : moyen combiné à décider), Evoliz (jeton par appel de connexion : moyen « session »), VosFactures, Tiime, Docoon, Esker, Generix, Iopole, iPaidThat et Libeo (aucune description publique lisible par machine) reportés ; lot C5 (social et paie) : connecteurs générés puis relus, descriptions sans licence non recopiées, factorial (API 2026-10-01 dans l'adresse de base, OAuth 2.0 PKCE en jeton d'entreprise ou clé d'API dans l'en-tête x-api-key, 601 opérations dans 38 services, listes par le curseur after_id, abonnements de webhook exclus car leurs réponses portent leur secret, envois multipart exclus), taleez (clé secrète dans l'en-tête X-taleez-api-secret, 38 opérations, chemins sous /0, listes { hasMore, list } par pages comptées depuis 0) et urssaf_tiers_prestation (API Tiers de prestation de l'Urssaf lue dans la copie d'api.gouv.fr, connexion d'application client_credentials, 3 opérations, recherche en POST en lecture, adresse réunie depuis le point de jeton et le chemin public de la description, à confirmer aux essais réels) ; un cas enregistré par opération, rejoué ; générateur : [inputs.body_patterns] (motif d'un champ de corps remplacé, motif ancré contrôlé), valeurs admises déclarées sur un tableau lues comme celles de ses éléments ; Urssaf Tierce déclaration (Pajemploi : adresses d'autorisation internes seules déclarées ; Cesu et auto-entrepreneur : descriptions servies à un compte habilité), Silae, Welcome to the Jungle, Combo, Edenred, Expensya, N2F, Skello et Swile (aucune description publique lisible par machine) reportés, API DSN et API DPAE sur plan propre ; lot C6 (banque et paiement) : connecteurs générés puis relus sumup (description Apache 2.0 recopiée, clé d'API en Bearer ou OAuth 2.0 par code, 45 opérations dans 10 services, traitement par les données de la carte exclu, portées en alternatives offertes sans être exigées, ventes par jeton de pagination), helloasso (API v5, description sans licence non recopiée, connexion d'application client_credentials ou OAuth 2.0 PKCE d'un partenaire, 32 opérations, listes par pages pageIndex comptées depuis 1, remboursement à authentification forte et opérations rendant la clé de signature exclus) et spendesk (description sans licence non recopiée, clé d'API en connexion d'application client_credentials ou OAuth 2.0 PKCE, 105 opérations dans 14 services, listes de la version 2 par curseur, listes de la version 1 rendues entières, créations de webhook qui rendent leur secret, téléversements par adresse signée et serveur MCP exclus) ; un cas enregistré par opération, rejoué ; aucun réglage du générateur nouveau ; Bridge (en-têtes du client joints à un jeton d'utilisateur par appel : moyen combiné), Fintecture (signature HTTP des requêtes), Alma (préfixe propre de l'en-tête d'autorisation), Treezor (certificat client), Powens, Mangopay, Stancer, PayPlug, Lemonway, HiPay, Lyra, Monext, Shine et Agicap (aucune description publique lisible par machine) reportés ; lot C6 bis (banque) : connecteur généré puis relu swan (schéma GraphQL de l'API Partner sous licence MIT recopiée, chaîne G2 ; jeton de projet en connexion d'application client_credentials ou jeton d'utilisateur OAuth 2.0 par code, environnement live-partner ou sandbox-partner en étiquette d'adresse ; 165 opérations dans 16 services, 50 exclues avec leur raison ; mutations à résultat en union : seul le succès sélectionné, sortie au champ du succès, rejet typé rendu dans un 200 traduit en CONNECT_RESPONSE_INVALID sans son motif (style lisant le membre rendu d'une union soumis au CTO) ; mutations à consentement par redirection gardées quand consentUrl est rendu, toutes sensibles ; numéros et code des cartes, webhooks à secret en entrée, consentement par signature du serveur, téléversements par adresse signée et parcours sans jeton exclus ; un cas enregistré par opération et trois cas écrits à la main, rejoués) ; générateur : [graphql] union_results, rejections, edge_nodes, implementations, expand, omit_fields, [graphql.results], [graphql.scalars], fusion des champs entre fragments contrôlée ; lot M1 (moyens d'authentification, plan §17) : gabarit de l'en-tête du jeton (token_template d'un moyen appliqué en bearer, une étiquette {token}) et moyen session (parties saisies toutes rangées dans lyxal_secrets, appel de connexion déclaré composé par Rust et envoyé par lyxal_outbound, jeton gardé en mémoire par nœud jusqu'à son échéance, redemandé une fois après un 401, un appel de connexion à la fois par connexion, recul de 5 minutes à 1 heure après des identifiants refusés, déconnexion au mieux à la révocation et à la suppression ; aucun code nouveau), essais dans test_auth ; lot CM1 : connecteurs générés puis relus evoliz (description OpenAPI sans licence non recopiée, moyen session par clé publique et clé secrète, jeton de 20 minutes, 226 opérations dans 28 services, listes par l'adresse links.next, création de clé d'API et envois multipart exclus) et alma (17 blocs OpenAPI de la référence non recopiés, description mince, clé d'API sous le gabarit Alma-Auth, 16 opérations), connecteur inpi_rne écrit à la main depuis les documentations PDF publiques (moyen session par identifiant et mot de passe, 14 lectures, suite des listes lue dans l'en-tête pagination-search-after par des fonctions propres) ; un cas enregistré par opération, rejoué ; lot M2 : en-têtes secrets joints à un jeton (parts saisies et headers à gabarit d'un moyen oauth2_client_credentials ou session, posés en plus du jeton en en-têtes sensibles, jamais authorization ; parties d'une connexion d'application rangées dans lyxal_secrets au chemin de la connexion et relues à chaque appel, jeton renouvelé sans les relire ; encodage base64 d'un en-tête composé ; aucun code nouveau), essais dans test_auth ; générateur : cas du moyen session (parties et appel de connexion) et en-tête attendu selon token_template ; moyen session : jeton gardé lié à l'empreinte de la configuration lue par l'appel de connexion, corps de connexion écrit dans une réserve exacte ; lot CM2 : connecteurs générés puis relus, descriptions sans licence ouverte non recopiées, chorus_pro (API « Factures » de Chorus Pro lue dans la copie d'api.gouv.fr, par PISTE : connexion d'application client_credentials et en-tête secret cpro-account joint au jeton, Base64 de « identifiant:mot de passe » du compte technique rangés dans lyxal_secrets ; environnement de PISTE en deux étiquettes d'adresse ; 22 opérations en POST dans 2 services, recherches et consultations en lecture ; refus rendus dans une réponse 200 par codeRetour (déclarés depuis le lot F1) ; soumission, dépôt de flux et traitements sensibles ; autres API de Chorus Pro reportées, sans description publique) et bridge (43 blocs OpenAPI de la référence ; moyen session : en-têtes Client-Id et Client-Secret joints au jeton d'un utilisateur rendu par un appel de connexion, utilisateur user_uuid de la configuration ; moyen composite_key : identifiants de l'application seuls ; 39 opérations dans 13 services, celles d'un utilisateur réservées au moyen session par http.auth ; en-tête Bridge-Version fixé ; listes à suite relative next_uri (déclarées depuis le lot F1) ; appel de connexion et pièce jointe à adresse sans authentification exclus) ; un cas enregistré par opération, rejoué ; générateur : [auth.operations] (opération réservée à un moyen), en-têtes joints attendus dans les cas, cas d'une connexion d'application à parties (demande de jeton servie par le banc de rejeu) ; lot F1 (formats hors authentification, plan §17.20) : vérification Svix par la vérification hmac (contenu signé id.timestamp.body avec id_header, secret_encoding base64 et secret_prefix whsec_, liste versioned d'entrées v1,<signature> ; clé décodée importée par ExternalHmacKey, aucune primitive nouvelle ; secret saisi illisible refusé à la création et à la rotation), pagination.total (page_number à taille connue, offset_limit), pagination.stop_on_empty (cursor_param, page_token), style d'erreur success_code (refus rendu dans une réponse 2xx par un code différent de la valeur de succès), page suivante next_url en adresse relative rendue complète par Rust sur l'adresse de base (même origine, hôtes déclarés), mot nu ou adresse inchangée lus comme une fin de liste ; connecteurs repris : payfit (déclencheur events remis par Svix), helloasso (déclencheur notifications x-ha-signature à clé saisie, listes à jeton suivies jusqu'à la page vide), spendesk (14 listes de la version 1 jusqu'au total rendu), chorus_pro et bridge entièrement déclarés (fonctions propres supprimées), contenus de fichier en Base64 de chorus_pro bornés à 4 000 000 de caractères sous le corps de requête de 4 Mio ; générateur : total, stop_on_empty, success_code, [inputs] base64_content, réglage [functions] response retiré ; connecteurs d'essai test_openapi et test_echo étendus ; lot F2 : membre rendu d'une union GraphQL (errors.rejection du style graphql_errors, mutation seulement : pointeur du résultat et noms des types de succès ; __typename rendu hors des succès dans un 2xx sans errors traduit en CONNECT_REMOTE_REJECTED jamais repris, nom du type de rejet en provider_code, libellé du rejet ni demandé ni lu ; contrôle du paquet : document qui sélectionne __typename, 1 à 16 noms ; aucun code nouveau), générateur : mutation en union déclarant errors.rejection, membre de succès rendu entier sans champ de succès unique, rejets jamais sélectionnés ; swan régénéré en 0.1.1 (105 mutations lisant leurs rejets, update_account_settings ajoutée : 165 opérations, 50 exclues ; déclencheur events : webhook saisi, secret partagé saisi vérifié en shared_token sur x-swan-secret) ; connecteur d'essai test_shop étendu (product_archive) ; lot C7 (BTP, ERP et comptabilité) : connecteurs générés puis relus, descriptions sans licence non recopiées, procore (OpenAPI complète de l'API REST, 3 463 opérations : périmètre [scope] par étiquettes du cœur d'un chantier, 574 opérations dans 14 services — entreprise, projets, annuaires, documents, demandes d'information, plans, observations, réserves, journal de chantier, photos, tâches, budget — ; OAuth 2.0 par code ou compte de service client_credentials, entreprise de l'appel en entrée procore_company_id posée dans l'en-tête Procore-Company-Id, version dans le chemin de chaque opération et versions antérieures exclues, listes par l'en-tête Link, envois multipart et téléchargements par redirection exclus, catégorie nouvelle construction) et inqom (API de comptabilité des cabinets, chemins /v1 et /provisioning seuls, API interne de l'application exclue, OAuth 2.0 par code, portée apidata, 69 opérations dans 7 services, pages des lignes d'écriture demandées par l'appelant, GET qui écrivent déclarés en écriture) ; un cas enregistré par opération, rejoué ; générateur : tag d'une règle [[scope.rules]], [inputs] open_values (liste de valeurs déclarée non reprise) ; Fieldwire (suite des listes dans des en-têtes de réponse : style de pagination à ajouter), Dolibarr (aucune description statique, adresse libre de chaque instance), noCRM.io (HTML seulement), PlanRadar, MyUnisoft, Finalcad, Archireport, Divalto, Cegid, EBP, Sage (aucune description publique lisible par machine) et Odoo (JSON-RPC) reportés ; lot C7 bis (commerce et logistique) : connecteurs générés puis relus sendcloud (32 descriptions OpenAPI de l'API v3 sous licence Apache 2.0 recopiée, connexion d'application client_credentials ou clés en Basic, 117 opérations dans 16 services, listes par l'en-tête Link, POST qui lisent déclarés en lecture, documents d'un colis en binaire, opérations à secret en entrée et envois multipart exclus, déclencheur events : webhook saisi vérifié en hmac sur sendcloud-signature), boxtal (API v3, description sans licence non recopiée, clés de l'application en Basic, 7 opérations dans 2 services, souscriptions aux webhooks exclues car leur clé de validation est une entrée) et weezevent (descriptions OpenAPI de WeezTicket, WeezAccess et WeezPay sous licence Apache 2.0 recopiée, réunies sous un hôte, connexion d'application client_credentials sans portée, 122 opérations dans 6 services dont l'essai service_check écrit à la main, utilisateurs de WeezPay et lecture d'un billet par son code-barres exclus car ils reçoivent ou rendent un secret, organisation en entrée de chaque opération, webhooks signés par PBKDF2 non repris : besoin cryptographique signalé) ; un cas enregistré par opération, rejoué ; générateur : en-tête Basic attendu dans les cas d'un moyen basic, types déclarés ensemble (type: [string, object]) contrôlés par allowed_types, [inputs] merge_alternatives (partie d'un allOf en oneOf d'objets) ; catégories logistics et events ; Ankorstore (corps JSON:API : réglage du générateur à ajouter), Mirakl (descriptions servies à un compte), Mondial Relay, Chronopost et PrestaShop (SOAP ou XML), Hiboutik, WiziShop, Zelty, Zenchef, Cdiscount, Lightspeed et leboncoin (aucune description publique lisible par machine) reportés ; lot M3 (décision du CTO du 2026-12-23) : signature HTTP de chaque requête (request_signature d'un moyen oauth2_code ou oauth2_client_credentials à hôtes déclarés : schéma http_signature_rsa_sha256 de la famille signature, key_id app.client_id, digest sha-256, request_id_header facultatif ; en-têtes Signature, Digest, Date et identifiant de requête posés par lyxal_outbound à chaque essai en plus du jeton, refusés aux fonctions de requête ; demande de jeton non signée ; clé privée RSA de l'application remise à part (PUT /api/v1/connect/apps/{id}/signing-key, droit connect.app.manage), lue en PEM PKCS#8 ou PKCS#1 par lyxal_crypto (import_pkcs8, import_pkcs1) et rangée en PKCS#8 dans lyxal_secrets au chemin connect_app.signing_key_path, jamais en base ; état connect_app.signing_key_configured posé en session système par fn::connect_app_signing_key_stored ; clé lue à chaque appel, jamais gardée ; application ou clé absente et clé illisible refusées en CONNECT_SIGNING_KEY_INVALID ; clé détruite avant la suppression de l'application par fn::connect_app_signing_key_destroy (DELETE /api/v1/connect/apps/{id}), fn::connect_app_delete refusée tant que la clé est rangée ; aucune primitive nouvelle dans lyxal_crypto), essais dans test_auth (signatures vérifiées par RsaPublicKey::verify_rs256) ; lot CM3 (décisions hors plan validées par le CTO le 2026-12-23 (délégation), plan §17.23) : champs supplémentaires de la demande de jeton (token_params d'un moyen oauth2_client_credentials à hôtes déclarés : 1 à 4 champs de formulaire { name, source }, source de liste fermée client_id, jamais le secret ni une valeur libre, noms distincts des champs de la demande ; contrôlés par ConnectorPackage et fn::connect_definition_check, envoyés par lyxal_outbound ; aucun code nouveau), essai dans test_auth ; connecteur généré puis relu fintecture (73 blocs OpenAPI de la référence, sans licence, non recopiés ; jeton d'application client_credentials de portée pis avec le champ app_id, et signature HTTP de chaque requête par la clé de l'application ; 11 opérations PIS dans 3 services — paiements, reversements, transactions —, 62 exclues avec leur raison dont les demandes de jeton, le virement sortant, AIS, clients, mandats et l'administration OAC ; créations et modification de paiement sensibles, sans en-tête d'idempotence ; listes par l'adresse links.next, erreurs sur /errors/0/code ; aucun déclencheur : la vérification des webhooks demande un déchiffrement RSA par clé privée, besoin lyxal_crypto signalé ; un cas enregistré par opération, signé et rejoué) ; secret client d'une application détruit à sa suppression (fn::connect_app_secret_destroy en session système avant fn::connect_app_delete, qui ne rend plus de chemin de secret ; fiche du seul consommateur lyxal_connect en visibilité restricted détruite par fn::secrets_consumer_secret_destroy, toute autre fiche laissée en place ; échec du coffre-fort rendu en CONNECT_SECRET_UNAVAILABLE, suppression rejouable) ; générateur : cas d'une connexion d'application à token_params, clé signature des cas d'un moyen qui signe ; lot C7 ter (décisions hors plan validées par le CTO le 2026-12-23 (délégation), plan §17.24) : application fermée avant la destruction de ses secrets (fn::connect_app_close interne, appelée par fn::connect_app_signing_key_destroy et fn::connect_app_secret_destroy : CONNECT_APP_IN_USE si une connexion non supprimée s'en sert, sinon application passée à disabled dans la même écriture, avant tout appel au coffre-fort ; garde connect_connection_app_guard : tout rattachement d'une connexion non supprimée écrit la ligne de l'application (connect_app.guarded_at) si elle est active, sinon CONNECT_APP_DISABLED — deux transactions simultanées écrivent la même ligne et une seule est validée, vérifié sur les moteurs memory, rocksdb et surrealkv de SurrealDB 3.3.4, non vérifié sur TiKV ; écriture de garde seule ni journalisée ni publiée ; fn::connect_oauth_consume et fn::connect_oauth_complete refusent CONNECT_APP_DISABLED quand l'application du parcours n'est plus active ; destruction en échec : application laissée désactivée, rouverte par fn::connect_app_update ; aucun code nouveau) ; connecteurs générés puis relus, descriptions sans licence ouverte non recopiées, ringover (OpenAPI 3.1.1 de l'API publique v2, licence propriétaire ; clé d'API posée telle quelle dans Authorization par token_template, région public-api ou public-api-us en étiquette d'adresse ; 165 opérations dans 10 services, 36 exclues dont les webhooks qui rendent leur clé de signature, la clé dans le chemin du point MCP, les codes d'accès des conférences et des réunions, SCIM et les envois multipart ou CSV ; listes par décalage ou par curseur, POST qui lisent déclarés en lecture, catégorie nouvelle telephony, aucun déclencheur) et iadvize (schéma GraphQL lu dans la documentation statique publique, chaîne G2 ; moyen session par adresse électronique et mot de passe d'un utilisateur, jeton de 12 heures ; 55 opérations dans 6 services, 23 exclues dont les créations et modifications d'utilisateur à mot de passe en entrée, le jeton d'un visiteur d'essai, la clé publique de la messagerie authentifiée, les mutations à refus rendus dans userErrors et les requêtes dépréciées ; listes par curseur pageInfo) ; un cas enregistré par opération, rejoué ; générateur : entier d'exemple hors de l'intervalle signé de 64 bits écarté des cas ; Didomi (description publique inexacte, à corriger à la main), Docage (listes en GET à corps de requête, dépôts multipart), Diabolocom, Universign, Sarbacane, Societe.com, Pappers, Plezi, Kaspr, Axeptio, Lex Persona, Oodrive Sign et Contralia (aucune description publique lisible par machine) reportés ; lot C7 quater (hébergeurs ; décisions hors plan validées par le CTO le 2026-12-23 (délégation), plan §17.25) : connecteurs générés puis relus, descriptions non recopiées, catégorie nouvelle hosting, scaleway (13 descriptions OpenAPI par produit sans licence ; clé d'API dans l'en-tête X-Auth-Token ; 331 opérations dans 13 services — facturation, stockage bloc, bases de données gérées, DNS, IAM, IPAM, Kubernetes, répartiteurs de charge, catalogue d'images, passerelles publiques, registre, courriels transactionnels, VPC —, 62 exclues dont les clés d'API d'IAM, JWT, SCIM, SAML, second facteur, kubeconfig, clé TSIG, certificats, mots de passe des bases et adresses de téléchargement signées ; zone ou région en entrée, listes page / page_size ; sans lien avec l'adaptateur de lyxal_infra), infomaniak (OpenAPI 3.1.0, licence MIT déclarée sans texte ; jeton d'API en Bearer ; périmètre [scope] de 8 services — compte, référentiels, noms de domaine, zones DNS, courrier, hébergement web, Public Cloud, Swiss Backup —, 225 opérations, 1 436 exclues dont 1 400 hors périmètre, les mots de passe, kubeconfig, identifiants S3 et les achats et transferts de noms de domaine ; listes page / per_page, erreurs sur /error/code) et ovhcloud (descriptions OpenAPI des API domain, vps et me de l'API v1, point d'accès Europe, sans licence ; compte de service OAuth 2.0 client_credentials de portée all, point de jeton pris dans la documentation publique, signature propre de l'API v1 non écrite : besoin lyxal_crypto signalé ; 164 opérations dans 4 services, GET /me seul pour l'essai, 427 exclues dont le code de transfert (rendu ou reçu), les identifiants DynHost, les jetons de résiliation et la commande de domaine ; listes entières) ; un cas enregistré par opération, rejoué ; générateur : schéma écrit à côté de la référence d'un paramètre fusionné avec celui du paramètre, valeurs admises écrites entre guillemets lues sans eux ; Gandi et IONOS (aucune description lisible sans compte), Clever Cloud (OAuth 1.0a), Outscale (signature propre), API v2 d'OVHcloud (pagination par en-tête) reportés ; lot C7 quinquies (relation client et communication ; décisions hors plan validées par le CTO le 2026-12-24 (délégation), plan §17.26) : connecteurs générés puis relus, descriptions sans licence non recopiées, agorapulse (OpenAPI 3.0 ; clé d'API dans l'en-tête x-api-key ; 43 opérations dans 5 services — organisations et profils, rapports, publications, boîte de réception, veille —, 3 exclues dont la création d'un média qui rend une adresse de téléversement signée ; listes par le curseur offset), mailjet (OpenAPI 3.1 de l'API de courriel ; clé d'API et clé secrète en Basic ; 101 opérations dans 8 services dont l'envoi email_send écrit à la main (réponse propre : un statut par message du lot, message refusé dans un 2xx ou un 400 rendu en CONNECT_REMOTE_REJECTED jamais repris, sans donnée personnelle), 53 exclues de la génération dont 29 dépréciées, les clés d'API, les webhooks et la Parse API à adresse de rappel pouvant porter des identifiants, le jeton de propriété DNS, la clé de confirmation d'inscription, l'import CSV et la vérification facturée d'une liste ; listes { Count, Data, Total } par le décalage Offset) et front (OpenAPI 3.0 de l'API « Core », dépôt public sans licence ; jeton d'API en Bearer ou OAuth 2.0 par code, adresses prises dans la documentation publique ; 227 opérations dans 12 services dont le « qui suis-je » me_whoami écrit à la main (GET /me, entreprise du jeton en compte extérieur, le point de jeton OAuth ne rendant aucun identifiant de compte), 21 exclues dont 11 dépréciées, les téléchargements binaires, les exports d'activité et la création ou modification d'un canal ; pages suivantes par adresse sous <entreprise>.api.frontapp.com, suffixe d'hôte déclaré ; pièces jointes non reprises) ; un cas enregistré par opération, rejoué ; corrections aux connecteurs du lot C7 quater par leurs réglages, versions gardées en 0.1.0 : sortie ou retrait de pagination de 5 listes de scaleway et d'infomaniak, réponse entière de 8 lectures d'ovhcloud et d'une de scaleway réduites à un tableau interne, cause dans les heuristiques du générateur, corrigée au lot F3 ; générateur : [inputs.list_query] (paramètres de liste documentés mais non déclarés), [inputs] skip_binary (contenu binaire d'un corps JSON non repris), cas d'une liste paginée à sortie déclarée par les réglages, paramètre de chemin sans schéma lu comme un texte ; Aircall, Crisp, Mention et Batch (aucune description publique lisible par machine), Livestorm (corps JSON:API) reportés ; lot C7 sexies (prospection et recherche ; décisions hors plan validées par le CTO le 2026-12-24 (délégation), plan §17.27) : connecteurs générés puis relus lemlist (OpenAPI 3.0 sans licence, non recopiée ; clé d'API en Basic à nom d'utilisateur vide ; 205 opérations dans 14 services dont le « qui suis-je » team_whoami écrit à la main (GET /team, équipe de la clé, webhooks jamais rendus), 75 exclues de la génération dont les webhooks, les comptes d'envoi, les exports et adresses signées, les opérations à résultat par élément rendu dans un 2xx et 9 dépréciées ; 29 écritures à refus rendu dans un 2xx déclarées en success_code ; adresses de rappel webhookUrl et url d'une étape non reprises ; listes par décalage ou par page) et algolia (descriptions OpenAPI des API Search et Recommend du dépôt algolia/api-clients-automation, licence MIT recopiée ; identifiant de l'application et clé d'API en deux en-têtes, moyen composite_key, application en étiquette d'adresse app_id ; 44 opérations dans 7 services, 40 exclues dont les clés d'API, le journal des requêtes, les sources IP autorisées, les méthodes des bibliothèques clientes et 9 dépréciées ; recherches en POST lues comme des lectures, pages demandées dans le corps, réponses entières) ; un cas enregistré par opération, rejoué ; générateur : [inputs.body_omitted] (propriété du corps d'une opération non reprise), cas d'un moyen composite_key (parties et en-têtes attendus) ; autres API d'Algolia reportées ; lot F3 (corrections des connecteurs livrés, décisions hors plan validées par le CTO le 2026-12-24 (délégation), plan §17.28) : règle de sortie du générateur — réponse à un seul tableau réduite à lui seulement si la liste est désignée, si l'opération est paginée d'après sa propre description ou si le reste n'est que l'enveloppe de la liste ([output] envelope), réponse entière sinon —, pagination par rang sans liste désignée qui arrête la génération ; 103 lectures rendues entières dans 20 connecteurs, 13 paginations corrigées, feed_get de github exclue (adresses privées à jeton), sorties qui cacheraient un secret gardées réduites ; textes des réponses contrôlés par les primitives de lyxal_core dans les fonctions propres, sauf élément par élément (coût mesuré) ; versions gardées, aucun code Rust d'exécution changé ; lot F4 (secrets retirés des réponses ; décisions hors plan validées par le CTO le 2026-12-24 (délégation), plan §17.29) : output.redact d'une opération (noms retirés à toute profondeur, pointeurs avec *, pointeurs flottants /**/…, 64 entrées au plus), retrait complet en Rust (src/redact.rs) sur la réponse décodée avant toute fonction SurrealQL, à chaque page et à chaque statut, opérations à fonctions propres comprises ; paquet refusé si une entrée est mal formée ou retire un champ lu par la sortie, la pagination ou l'erreur ; secrets reconnus en un seul endroit (scripts/connect/secret_names.py), choix exigé par le générateur ([secrets] : retirer, exclure l'opération, ou exception motivée) et cas enregistrés de tous les connecteurs relus par la CI ; connecteurs livrés corrigés (1 431 opérations à retrait, 71 exclues, 69 exceptions), listes de whatsapp suivies par curseur (l'adresse suivante de Meta porte le jeton d'accès) ; aucun code nouveau ; lot C7 septies (webinaires et commerce de gros ; décisions hors plan validées par le CTO le 2026-12-24 (délégation), plan §17.30) : générateur — corps JSON:API d'une seule ressource mis à plat (une entrée par attribut et par relation, enveloppe data { type, id, attributes, relationships } écrite par le gabarit du corps, type fixe, id d'un PATCH lié au chemin, autres formes gardées avec leur enveloppe et signalées), type de contenu application/vnd.api+json déclaré, réponse entière quand elle porte des ressources liées (included décrit ou paramètre include), noms à crochets dans [inputs.list_query] ; ni le format de paquet ni le code Rust d'exécution ne changent ; connecteurs générés puis relus livestorm (41 blocs OpenAPI de la référence, sans licence, non recopiés ; jeton d'API posé tel quel dans Authorization ou OAuth 2.0 par code PKCE ; 41 opérations dans 7 services dont le « qui suis-je » organization_whoami écrit à la main, création de webhook exclue ; lien de connexion personnel, code d'accès et adresses d'enregistrement retirés ; aucun déclencheur, webhooks non signés) et ankorstore (OpenAPI 3.1 sous licence CC0 1.0 recopiée ; connexion d'application client_credentials de portée * ; 67 opérations dans 7 services dont le « qui suis-je » brand_whoami écrit à la main, 58 exclues dont 43 dépréciées ; secrets d'application et de signature, adresses de téléchargement et d'étiquette retirés ; déclencheur events : webhook saisi vérifié en hmac sur signature) ; un cas enregistré par opération, rejoué ; lot C8 a (gestion du travail et prise de rendez-vous ; décisions hors plan validées par le CTO le 2026-12-24 (délégation), plan §17.31) : connecteurs générés puis relus asana (OpenAPI du dépôt Asana/openapi, licence Apache 2.0 recopiée ; jeton d'accès ou OAuth 2.0 par code PKCE ; 302 opérations dans 22 services, 10 exclues ; déclencheur events à poignée de main asana_hook_secret), clickup (jeton d'API posé tel quel dans Authorization ou OAuth 2.0 par code ; 130 opérations dans 17 services, 9 exclues ; déclencheur events), calendly (jeton personnel ou OAuth 2.0 par code PKCE ; 84 opérations dans 10 services, 5 exclues ; liens personnels d'annulation et de report d'un invité retirés ; déclencheur events), todoist (API v1 unifiée ; jeton d'API ou OAuth 2.0 par code PKCE ; 104 opérations dans 9 services, 23 exclues ; déclencheur events, webhook d'application) et trello (clé d'API et jeton de la personne réunis dans l'en-tête Authorization par composite_key, jamais dans l'adresse ; 203 opérations dans 14 services, 59 exclues ; aucun déclencheur : signature HMAC-SHA1 du corps et de l'adresse non composée, besoin signalé), descriptions sans licence des quatre derniers non recopiées, « qui suis-je » de chacun écrit à la main, créations de webhook et échanges de jeton exclus, adresses électroniques d'écriture retirées ; un cas enregistré par opération, rejoué ; format déclaré : objet facultatif { "$optional": … } d'un gabarit, omis s'il reste vide ; générateur : [inputs] numeric_texts, borne entière hors de 64 bits écartée, enfants obligatoires d'un conteneur JSON:API facultatif rendus facultatifs (sauf les attributs hors d'un PATCH), document JSON:API réduit à type et id ; lot C8 b (communauté, marketing, site web, réunions et tableaux ; décisions hors plan validées par le CTO le 2026-12-24 (délégation), plan §17.32) : connecteurs générés puis relus discord (OpenAPI du dépôt discord/discord-api-spec, licence MIT recopiée ; jeton de robot « Bot {token} » ou OAuth 2.0 par code PKCE pour l'identité ; 181 opérations dans 13 services, 70 exclues dont celles qui portent un jeton ou un code d'invitation dans le chemin ; aucun déclencheur), mailchimp (Marketing API, description sous licence propriétaire non recopiée ; clé d'API ou OAuth 2.0 par code, centre de données en étiquette d'adresse dc ; 288 opérations dans 10 services, 22 exclues ; déclencheur events, signature t=…,v1=… et corps de formulaire), webflow (Data API v2, licence MIT recopiée ; jeton de site ou OAuth 2.0 par code ; 116 opérations dans 11 services, 11 exclues ; aucun déclencheur : contenu signé timestamp:body non offert), zoom (3 descriptions sans licence non recopiées ; OAuth 2.0 par code seul ; réunions, webinaires, inscrits, enregistrements, rapports, utilisateurs, groupes et part courante de Zoom Phone, 189 opérations dans 8 services, 505 exclues ; liens d'entrée, mots de passe et adresses d'enregistrement jamais rendus ni saisis ; aucun déclencheur) et monday (schéma GraphQL 2026-10 sans licence non recopié, chaîne G2 ; jeton d'API posé tel quel ou OAuth 2.1 par code PKCE ; 93 opérations dans 9 services dont quatre écrites à la main, 246 champs racines exclus ; éléments d'un tableau suivis par next_items_page en continue_operation, clé d'idempotence sur les écritures ; aucun déclencheur) ; un cas enregistré par opération, rejoué ; générateur : [inputs.text_lengths] et objet/propriété de [inputs.body_omitted] ; lot C8 c (formulaires, bases, marketing et comptabilité, corrections de connecteurs livrés ; décisions hors plan validées par le CTO le 2026-12-24 (délégation), plan §17.33) : générateur — liste de valeurs qui contient un texte vide ou fait d'espaces déclarée en enum_any (la règle enum du Core la refuse), corps décrit sous le seul type */* lu comme du JSON — ; connecteurs livrés corrigés, versions gardées : listes de valeurs à texte vide (stripe, sellsy, axonaut, lemlist, zoom), corps de message jusqu'à 1 000 000 de caractères par [inputs.text_lengths] (brevo, mailjet, front, lemlist, sellsy, evoliz, infomaniak, microsoft, scaleway), curseur de page jamais offert avec le filtre contraire (discord, github, whatsapp, zoom, lemlist) ; connecteurs générés puis relus, descriptions sans licence non recopiées, typeform (jeton personnel ou OAuth 2.0 par code ; 38 opérations dans 8 services, 12 exclues ; fichiers des répondants et secret d'un webhook jamais rendus ; déclencheur events), airtable (jeton personnel ou OAuth 2.0 par code PKCE ; 56 opérations dans 7 services, 55 exclues ; enregistrements lus par POST …/listRecords, curseur dans le corps ; adresses signées des pièces jointes retirées ; aucun déclencheur), jotform (clé d'API dans l'en-tête apikey, jamais dans l'adresse, région en étiquette d'adresse ; 38 opérations dans 6 services, 22 exclues ; refus rendu dans un 200 lu par success_code ; fichiers et signatures des répondants retirés par fonction propre ; aucun déclencheur) et activecampaign (clé d'API dans l'en-tête api-token, compte en étiquette d'adresse ; 197 opérations dans 11 services, 377 exclues ; aucun déclencheur), et quickbooks écrit à la main depuis les schémas XSD et la ligne de commande publics d'Intuit (Apache 2.0 ; OAuth 2.0 par code, entreprise realm_id en étiquette d'adresse ; 51 opérations dans 8 services, record_list par le langage de requête ; lien de paiement et identifiants fiscaux retirés ; déclencheur events) ; catégorie nouvelle forms ; un cas enregistré par opération, rejoué ; Telegram reporté (jeton dans le chemin de l'adresse : besoin signalé) ; lot C9 a (support client, téléphonie, courriel et boutique, corrections de connecteurs livrés ; décisions hors plan validées par le CTO le 2026-12-24 (délégation), plan §17.34) : générateur — descriptions de plusieurs hôtes réunies ([source] several_hosts), adresse choisie par la personne ([connector] destination), plafond de pages d'une liste, choix d'objets lu comme une seule forme (merge_alternatives = "all"), propriété retirée d'une liste d'objets —, et contrôles de la CI (filtre contraire au curseur d'une opération paginée, liste suivie sans max_pages) ; connecteurs livrés corrigés, versions gardées : filtres contraires (hubspot, helloasso, spendesk, whatsapp, slack, shopify, iadvize, swan, asana, clickup, github), textes longs, listes à plusieurs valeurs (typeform, activecampaign), max_pages (airtable, jotform) ; connecteurs générés puis relus zendesk (OpenAPI sans licence, non recopiée ; jeton d'API en Basic, Bearer ou OAuth 2.0 par code PKCE, sous-domaine en étiquette d'adresse ; 203 opérations dans 9 services, 498 exclues ; adresses de pièces jointes et d'enregistrements retirées ; aucun déclencheur : horodatage ISO 8601 de la signature non lu, besoin signalé), twilio (4 descriptions de twilio-oai, licence MIT recopiée ; Basic, compte en étiquette d'adresse, quatre hôtes ; 150 opérations dans 9 services, 179 exclues dont les sous-comptes, les clés et le contrôle d'un code reçu ; adresses de rappel ni rendues ni saisies ; déclencheur events), mailerlite (61 opérations dans 5 services ; déclencheur events), woocommerce (adresse de la boutique saisie, user_chosen, hôte permis par l'installation ; 106 opérations dans 10 services ; clé d'une commande, lien de paiement et meta_data retirés ; déclencheur events) et freshdesk (domaine en étiquette d'adresse ; 94 opérations dans 8 services ; aucun déclencheur : webhooks non signés), les descriptions des trois derniers étant écrites par Lyxal d'après leur documentation publique ; catégorie nouvelle support ; un cas enregistré par opération, rejoué ; LinkedIn et Zoho évalués, non écrits ; lot C10 a (rendez-vous, projets, support client, courriel et fichiers ; décisions hors plan validées par le CTO le 2026-12-25 (délégation), plan §17.35) : connecteurs générés puis relus acuity (description réécrite par Lyxal d'après la référence publique ; identifiant et clé d'API en Basic ou OAuth 2.0 par code ; 30 opérations dans 5 services, 7 exclues ; page de confirmation, code de forfait et lieu retirés ; déclencheur events), linear (schéma GraphQL sous licence MIT recopié, chaîne G2 ; clé d'API posée telle quelle ou OAuth 2.0 par code PKCE ; 199 opérations dans 7 services, 395 champs racines exclus ; success faux d'une écriture lu comme un refus ; déclencheur events), intercom (OpenAPI 2.19, licence MIT recopiée ; jeton d'accès ou OAuth 2.0 par code sans portée ; 213 opérations dans 7 services, 79 exclues ; adresses signées d'appels, de pièces jointes et de tickets retirées ; région des États-Unis ; aucun déclencheur : adresse éprouvée par HEAD), sendgrid (27 descriptions de sendgrid-oai, licence MIT recopiée ; clé d'API ; 187 opérations dans 11 services ; clés, sous-utilisateurs, coéquipiers et webhooks non repris ; aucun déclencheur : ECDSA P-256, besoin lyxal_crypto signalé) et box (3 descriptions, licence Apache 2.0 recopiée ; OAuth 2.0 par code, portées tirées de la documentation ; 198 opérations dans 11 services, 189 exclues ; ni contenu de fichier ni lien partagé ; aucun déclencheur : signature à deux clés) ; portées de zendesk corrigées (write n'est plus offerte, portées fines exigées même avec read ; portées équivalentes contrôlées localement : besoin signalé) ; générateur : [graphql] success_field, valeurs admises de toutes les formes réunies et formes sans type lues par merge_alternatives (zendesk corrigé, version gardée), sigle au pluriel ; un cas enregistré par opération, rejoué ; BambooHR, SurveyMonkey et Harvest évalués, non écrits ; lot M4 (décisions hors plan validées par le CTO le 2026-12-25 (délégation), plan §17.36) : choix fermé d'hôtes par connexion (étiquette d'adresse config à hosts : valeur courte choisie, hôtes complets écrits dans le paquet, {nom.texte} pour tout l'hôte de la base et des adresses OAuth ; contrôle du paquet en Rust et à la publication, valeur vérifiée par la règle enum de lyxal_core et fixée à la création, valeur par défaut facultative ; appels et pages suivantes bornés à l'hôte de la connexion, une autre région refusée en CONNECT_DESTINATION_FORBIDDEN ; aucun code nouveau), appliqué à intercom (us, eu, au), sendgrid (global, eu) et typeform (us, eu), région obligatoire ; corps d'une lecture en POST renvoyé avec la page suivante de next_url et link_header ; pagination retirée de 33 lectures en POST de microsoft qui n'en documentent pas ; connecteur d'essai test_region ; lot C10 b (relation client, courriel et abonnements ; décisions hors plan validées par le CTO le 2026-12-25 (délégation), plan §17.37) : connecteurs générés puis relus zoho_crm (55 descriptions OpenAPI du dépôt zoho/crm-oas, API v8, sans licence, non recopiées ; OAuth 2.0 par code sans PKCE, en-tête Zoho-oauthtoken, centre de données us, eu, in, au ou cn choisi par connexion ; 82 opérations dans 7 services dont le « qui suis-je » organization_whoami écrit à la main, 181 exclues ; un seul élément par écriture, son code lu par success_code, un refus dans un 2xx jamais annoncé comme un succès ; portées générales des modules), mailgun (OpenAPI 3.1 sans licence, non recopiée ; clé d'API en Basic, région us ou eu ; 118 opérations dans 9 services, 149 exclues ; mot de passe SMTP, adresse d'archivage et adresses des messages conservés retirés ; pièces jointes non reprises) et chargebee (OpenAPI 3.1, licence MIT recopiée ; clé d'API en Basic, site en étiquette d'adresse ; 377 opérations dans 16 services, 143 exclues ; aucune donnée de paiement saisie ni rendue, pages hébergées et portail exclus, clé d'idempotence) ; aucun déclencheur : signature dans le corps (Mailgun, besoin signalé), aucune signature (Chargebee, Zoho) ; format déclaré : stop_on_empty accepté pour next_url ; générateur : [body] multipart_as_form, [inputs] form_texts, single_items et query_omitted par opération ; un cas enregistré par opération, rejoué ; lot C11 a (ventes, marketing, conception, tableurs et analytique ; décisions hors plan validées par le CTO le 2026-12-25 (délégation), plan §17.38) : connecteurs générés puis relus pipedrive (2 descriptions OpenAPI sans licence, non recopiées ; jeton d'API dans x-api-token ou OAuth 2.0 par code PKCE, entreprise en étiquette d'adresse company ; 262 opérations dans 18 services, 117 exclues ; success: false lu comme un refus, adresses de copie cachée retirées ; déclencheur events en shared_token sur Authorization), klaviyo (licence MIT recopiée ; clé privée ou OAuth 2.0 par code PKCE ; JSON:API ; 234 opérations dans 20 services, 203 exclues ; consentements d'un seul profil par appel ; aucun déclencheur), figma (licence MIT recopiée ; jeton personnel ou OAuth 2.0 par code PKCE ; 38 opérations dans 9 services, 22 exclues ; déclencheur events, passcode en shared_token), grist (CC BY-SA 4.0, non recopiée ; clé d'API ou OAuth 2.0 par code PKCE, équipe en étiquette d'adresse team ; 50 opérations dans 7 services, 84 exclues ; requête SQL en lecture ; aucun déclencheur) et posthog (description non recopiée ; clé personnelle, région us ou eu ; 144 opérations dans 16 services, 2 946 exclues dont HogQL, clés, partages et intégrations ; aucun déclencheur) ; instances hébergées par le client non offertes ; générateur : [paths] skip_external, [inputs.list_lengths] ; un cas enregistré par opération, rejoué ; lot C11 b (prospection, support interne, bases, formulaires, réunions et personnel ; décisions hors plan validées par le CTO le 2026-12-25 (délégation), plan §17.39) : connecteurs générés puis relus hunter (description écrite depuis la documentation publique ; clé d'API dans x-api-key ; 90 opérations dans 8 services, 26 exclues ; vérification en cours (202) à reprendre, un destinataire de séquence par appel), freshservice (description écrite depuis la documentation publique ; clé d'API en Basic, étiquette d'adresse domain ; 166 opérations dans 10 services, 12 exclues ; textes HTML retirés quand le texte simple existe), baserow (extrait sous licence MIT recopié ; jeton de base ; 11 opérations dans 2 services, 6 exclues), tally (description non recopiée ; clé d'API ; 29 opérations dans 6 services, 10 exclues ; déclencheur events en hmac sur tally-signature), fathom (description sans licence non recopiée ; clé d'API dans x-api-key ; 8 opérations dans 4 services, 3 exclues ; déclencheur events en signature Svix) et bamboohr (description sans licence non recopiée ; clé d'API en Basic, étiquette d'adresse company ; 81 opérations dans 7 services, 320 exclues ou hors périmètre dont la paie, les numéros d'identité et les fichiers ; champs des fiches en liste fermée) ; clé seule pour les six, essai par une liste sans compte extérieur pour fathom, baserow et freshservice ; un cas enregistré par opération, rejoué ; lot C12 a (rendez-vous, relation client, documents à signer, liens courts et enquêtes ; décisions hors plan à valider par le CTO, plan §17.40) : connecteurs générés puis relus cal_com (description non recopiée, dépôt sous AGPL-3.0 ; clé d'API ou OAuth 2.0 par code ; 106 opérations dans 14 services, 386 exclues ; en-tête cal-api-version par opération, refus lus par success_code, liens de réunion retirés ; déclencheur events en hmac sur x-cal-signature-256), attio (description sans licence non recopiée ; jeton d'accès ou OAuth 2.0 par code PKCE ; 98 opérations dans 14 services, 11 exclues ; déclencheur events en hmac sur attio-signature), pandadoc (licence MIT recopiée ; clé d'API ou OAuth 2.0 par code, région us ou eu en choix fermé d'hôtes ; 100 opérations dans 12 services, 37 exclues, sessions, liens de signature et téléchargements exclus ou retirés ; aucun déclencheur : signature écrite dans l'adresse), bitly (licence Apache 2.0 recopiée ; jeton d'accès ou OAuth 2.0 par code PKCE ; 135 opérations dans 10 services, 11 exclues ; aucun déclencheur) et surveymonkey (description écrite depuis la documentation publique ; jeton d'accès ou OAuth 2.0 par code, centre de données us, eu ou ca en choix fermé d'hôtes ; 128 opérations dans 14 services, 17 exclues ; aucun déclencheur : contrôle de l'adresse par HEAD) ; tailles de page bornées au maximum documenté (service_item_search et solution_article_search de freshservice, timesheet_list de bamboohr corrigées) ; un cas enregistré par opération, rejoué ; générateur : [inputs.maximums], [inputs] mixed_items et headers_fixed ; lot F5 (corrections tirées de la comparaison avec des projets d'automatisation ; décisions hors plan validées par le CTO le 2026-12-25 (délégation), plan §17.41) : corps d'un 2xx en JSON exigé, sinon CONNECT_RESPONSE_INVALID, essai de connexion compris (src/response.rs ; exceptions output.format text, binary, any — jamais une page HTML — et raw du seul connecteur à adresse choisie) ; pagination.size facultatif (seule une page vide finit la liste quand le maximum du service n'est pas connu : bdnb, scaleway, infomaniak…) et pagination.max_rank (page refusée par le service jamais demandée, sortie truncated : recherche_entreprises, portails Opendatasoft et Data Fair) ; segment double_encode (UUID de Zoom) ; rate_limit.wait (attente dite par un en-tête propre : clickup, intercom, sendgrid, bdnb) ; portées accordées séparées par des virgules ou des espaces ; refus de renouvellement rendu en 200 lu comme un refus (reauth_required) ; token_params à texte fixe et pour oauth2_code (expiring=1 de shopify à l'échange du code) ; hubspot au point de jeton 2026-09 ; webhooks : corps en tableau déclaré (items vide, 500 éléments au plus, signature vérifiée d'abord), event_id_fields, contenus body+timestamp et timestamp:body, horodatage iso8601, poignées de main head_ok (HEAD) et webhook_id_ping (activation de WooCommerce) ; déclencheurs events de hubspot (webhook d'application), trello, intercom, webflow, box (clé primaire) et zendesk, events et events_legacy de quickbooks ; générateur : output.format tiré de la description, [output] undescribed et formats, [pagination] size_max, short_pages et max_rank, [paths] double_encode ; listes à virgules envoyées en un seul paramètre dans dix connecteurs, garde du générateur et [inputs] comma_enums ; liste de vérification d'un service (CONNECTORS.md §11.3) ; aucun code nouveau ; lot F6 (corrections de google et de microsoft ; décisions hors plan à valider par le CTO, plan §17.42) : scopes_any à l'exécution (une portée plus large acceptée par l'éditeur suffit) ; output.empty (liste vide omise par Google), output.keep et output.headers (champs et en-têtes rendus à côté de la liste) ; errors.partial (lot refusé en partie dans un 2xx : CONNECT_REMOTE_REJECTED, jamais rejoué) ; pagination.resume (lecture delta de Graph reprise depuis l'adresse gardée) ; http.redirect (fichier servi par une redirection déclarée, suivie une seule fois en HTTPS vers les suffixes d'hôtes déclarés, sans le jeton : src/redirect.rs) ; input.requires et input.zoned (règles entre champs) ; en-têtes secrets joints aussi au jeton d'oauth2_code et d'oauth2_jwt_bearer, bornés à des hôtes par hosts (developer-token de Google Ads) ; google : pages de BigQuery, Drive partagés, portée de Business Profile, champs exigés ; microsoft : colonnes SharePoint, contenu des fichiers, pièces jointes, If-Match de Planner, plages et sessions d'Excel (2 671 opérations), types dérivés ; générateur : réglages du lot F6 (CONNECTORS.md §11) ; aucun code nouveau ; lot « environnements de test » (décisions hors plan validées par le CTO le 2026-12-25 (délégation), plan §17.43) : bacs à sable officiels de quatorze connecteurs (qonto, lucca, factorial, spendesk, helloasso, quickbooks, procore, inqom, fintecture, alma, ankorstore, boxtal, legifrance, inpi_rne) par l'étiquette d'adresse environment (choix fermé d'hôtes, production par défaut ; test et demo pour lucca, sandbox pour les autres ; aucun environnement public pour urssaf_tiers_prestation) ; choix fermé admis après une étiquette ordinaire ({account}.{environment.domain}) et comme http.base_url d'une opération (« qui suis-je » de quickbooks) ; en-tête joint envoyé aussi à l'échange, au renouvellement et à la révocation d'oauth2_code (token_request, OAuthClient::headers de lyxal_outbound), hosts admis sur un en-tête de composite_key (partie alors facultative) : jeton de bac à sable de qonto, jamais envoyé en production ; compte extérieur unique par organisation, connecteur et adresse (fn::connect_account_key) ; aucun code nouveau ; lot « compte extérieur » (décisions hors plan à valider par le CTO, plan §17.44) : « qui suis-je » écrits à la main de factorial, spendesk (entreprise), procore, inqom (personne), sumup (marchand, moyen OAuth seul) et swan (personne ou projet, un par moyen), dont l'autorisation par code était refusée faute de compte extérieur ; ConnectorPackage refuse un moyen oauth2_code à hôtes déclarés sans token_fields.account_id ni « qui suis-je » (auth_problems) ; aucun code nouveau ; lot P1 (logiciels à l'adresse saisie, destination user_chosen ; décisions hors plan validées par le CTO le 2026-12-26 (délégation), plan §17.45) : opendatasoft et data_fair génériques (7 et 17 lectures, sans compte ou par clé), odoo (API JSON-2 de la version 19, écrit à la main, 15 opérations sur une liste fermée de modèles), prestashop (Admin API 9 par une application propre à la connexion, webservice en lecture par clé en Basic, 47 opérations), dolibarr (description écrite d'après la version 24, 71 opérations, liste vide rendue en 404 lue comme une fin de liste), wordpress (wp/v2, mot de passe d'application, 34 opérations) et magento (API REST 2.4, jeton d'intégration, périmètre commandes, catalogue, stock et clients, 41 opérations, fin de liste par total_count) ; champs à secret refusés dans les filtres et retirés des réponses ; success_code au pointeur vide avec la seule valeur true (réponse qui n'est qu'un booléen) ; générateur : [paths] prefix ; « qui suis-je » de sumup refusé quand les accès dépassent une page ; aucun code nouveau ; lot P2 (vente, téléphonie et messagerie ; décisions hors plan validées par le CTO le 2026-12-26 (délégation), plan §17.46) : salesforce (écrit à la main, API REST v67.0, OAuth 2.0 PKCE, production ou bac à sable, 35 opérations ; SOQL en lecture seule à noms de secrets refusés, écritures sur une liste fermée d'objets à valeurs simples), aircall (description écrite, clé en Basic ou OAuth 2.0, 131 opérations, déclencheur events), crisp (description écrite, jeton de site en Basic, 117 opérations), nocrm (description écrite, clé d'API, 72 opérations), folk (OpenAPI non recopiée, clé d'API, clé d'idempotence, 90 opérations, déclencheur events) et close (OpenAPI non recopiée, clé en Basic ou OAuth 2.0, 259 opérations, corps à champs personnalisés contrôlés champ par champ) ; un cas enregistré par opération ; format : étiquette {nom.*}, début d'hôte tiré de l'adresse rendue par le point de jeton ; générateur : date ou date et heure ; CI : chaque règle d'entrée relue par lyxal_core ; aucun code nouveau ; lots P3 à P8 (plan §17.47 à §17.54, décisions validées par le CTO le 2026-12-30 (délégation)) : gocardless, mollie, paypal, payplug, stancer et square (paiement) ; chift, xero, sage_accounting, sage_active, myunisoft et vosfactures (comptabilité) ; jira, confluence, gitlab, bitbucket, miro et smartsheet (travail d'équipe) ; kizeo_forms, yuman, synchroteam, dashdoc, mapotempo et samsara (terrain et transport) ; learning360, edusign, wedof, dendreo et moodle (formation) ; welcome_to_the_jungle, teamtailor, personio, hibob, recruitee et workable (recrutement et personnel) ; lot P9 (hôtellerie et location saisonnière ; décisions validées par le CTO le 2026-12-31 (délégation), plan §17.55 à §17.57) : mews (204 opérations, deux jetons secrets posés dans le corps JSON), cloudbeds (277, clé d'API), guesty (335, connexion d'application client_credentials, cinq jetons par jour), hostaway (108, description écrite d'après la documentation publique) et beds24 (26, moyen session dont l'appel de connexion est un GET), interrogation des réservations de chacun sans donnée personnelle ; moyen body_key (1 à 4 champs secrets posés par lyxal_outbound au premier niveau du corps, formulaire ou JSON) à la place d'api_key_form ; ConnectorPackage refuse une accolade dans un texte de chemin et une entrée jamais employée ; « créé » dit une seule fois par les interrogations ; catégorie hospitality ; générateur : single_root ; aucun code nouveau ; lot P10 (caisse et restauration ; décisions validées par le CTO le 2026-12-31 (délégation), plan §17.58) : lightspeed_retail (196 opérations), lightspeed_restaurant (72), thefork (17), innovorder (120) et hubrise (62), interrogation des ventes, commandes et réservations sans donnée personnelle ; format : curseur suivant lu dans un en-tête (next_header du style cursor_param), adresse HTTPS fixe en valeur d'un token_params, curseur du corps qui n'avance pas refusé, décalage qui avance de la taille demandée (step_by_size) ; catégorie point_of_sale ; aucun code nouveau ; lot P11 (expédition et places de marché ; décisions validées par le CTO le 2026-12-31 (délégation), plan §17.59) : shippo (58 opérations), back_market (37), lengow (21), ups (31), ebay (151, jeton de renouvellement du vendeur ; signature des messages non écrite, besoin signalé) et colissimo (9) ; format : réponse en plusieurs parties (output.format multipart, src/multipart.rs, bornée, retraits de output.redact dans ses parties JSON) ; lot P12 (SMS, marketing et messages ; décisions validées par le CTO le 2026-12-31 (délégation), plan §17.60) : smsmode (29), la_growth_machine (63), systeme_io (172), octopush (47), batch (28) et customer_io (230) ; format : curseur entier qui doit avancer (increasing du style cursor_param) ; CI : une liste paginée désigne une liste dans sa réponse enregistrée, et une liste qui offre une entrée de page déclare sa suite ou en donne la raison ([pagination.exceptions]) ; générateur : corps application/merge-patch+json ; aucun code nouveau ; lot F7 (décisions validées par le CTO le 2026-12-31 et le 2027-01-01 (délégation), plan §17.61) : les 101 listes laissées sans raison au lot P12 relues, 57 suites déclarées avec un cas enregistré à deux pages et 44 raisons écrites ; interrogation de gitlab et de sage_accounting reprise depuis la dernière date rendue (un élément modifié pendant la lecture n'en fait plus sauter un autre) ; innovorder étendu à 138 opérations (réservations, messages et notes des convives, e-reporting, clôtures de caisse) ; dates reçues d'un fournisseur contrôlées par fn::validation_iso8601, jamais par leur seule forme (mois 13 et espaces refusés ; contrôle unchecked_dates de la CI) ; aucun code nouveau ; lot F8 (page dans le corps et suite départagée ; décisions validées par le CTO le 2027-01-01 (délégation), plan §17.62) : format — pagination.field pose le numéro ou le rang de page dans le corps JSON ou les variables GraphQL (page_number, offset_limit), champ lié à une entrée de l'opération ; increasing pour body_cursor ; pagination.tie { param, next } ajoute à cursor_param un second paramètre de départage ; deux pages de suite égales arrêtées en CONNECT_RESPONSE_INVALID, jamais en fin silencieuse ; contrôles dans ConnectorPackage et à la publication ; appliqué à legifrance, monday, posthog et clickup ; aucun code nouveau ; lot P13 (avis, visibilité et réseaux sociaux ; décisions validées par le CTO le 2027-01-01 (délégation), plan §17.63) : connecteurs avis_verifies (8), partoo (142, événements signés en Ed25519), trustpilot (77), mention (35), buffer (74, GraphQL) et pinterest (96, production ou bac à sable par l'étiquette environment, publicité en lecture seule, aucun déclencheur) ; réponses publiques aux avis et publications marquées sensibles ; un cas enregistré par opération, rejoué ; repli d'un déclencheur (ordre demandé non respecté) gardé jusqu'à la fin de la passe : sage_accounting, gitlab, guesty et avis de marque d'avis_verifies ; aucun code nouveau ; à venir — lots suivants, essais réels en dernier)
lyxal_notification (notifications sortantes : abonnés, sujets, préférences et heures calmes, parcours à étapes (attente, regroupement, limitation, conditions), gabarits dont les phrases sont des clés lyxal_i18n, intégrations par fournisseur avec identifiants dans lyxal_secrets et bascule, retours des fournisseurs et liste de suppression ; rappels d'agenda reçus de l'événement calendar.alarm.due, parcours calendar_reminder, titre et lieu dans l'e-mail seulement, sans dépendance vers lyxal_calendar ; canaux e-mail (SMTP, Brevo, Mailgun, Postmark, Resend), SMS (Brevo, Twilio, Vonage), messageries d'équipe, appel signé d'une adresse web, fil dans l'application en temps réel et notifications push (Web Push, FCM, APNs) ; appels sortants par lyxal_outbound (SSRF, TLS de lyxal_crypto, VAPID et hôtes permis des services push) ; routes HTTP de l'hôte, procédures d'exploitation)
lyxal_infra (pilotage de l'hébergeur par API, licence MIT OR Apache-2.0 ; lot 1a : comptes d'hébergeur (clé d'API dans lyxal_secrets, chemin seulement), zones DNS confiées une à une (clé opaque, mode observe puis managed, organisations acceptées), état désiré déclaré par les modules par un contrat public SurrealQL (fn::infra_records_declare, _release, _status, _subjects), plan de réconciliation en SurrealQL (propriété prouvée par identifiant et marque lyxal:, jamais d'écrasement d'une valeur humaine, conflits levés par take_over ou yield, seuils de prudence et approbation par empreinte), journal chaîné, vérification de la publication, événements infra.* sans nom ni adresse, crate InfraStore ; lot 1b : trait DnsProvider, client HTTP à adresse fixe (lyxal_outbound : TLS par lyxal_crypto::tls_client_config, seau à jetons par compte, Retry-After et recul, outcome_unknown), adaptateur Scaleway domain/v2beta1 (clé lue dans lyxal_secrets, SecretString), faux fournisseur des essais (fonction test-provider), passe de réconciliation (Reconciler), vérification sur les serveurs faisant autorité et rattachement (hickory-resolver), tâches infra.zone_reconcile, infra.tick, infra.purge et leurs planifications, InfraModule, sonde, mesures, hébergé par lyxal-server (section [infra] ; planifications recréées à chaque démarrage) ; lot 2 : premier déclarant, le courrier (lyxal_mail déclare MX, SPF à préfixe unique v=spf1, DMARC p=none et ses clés DKIM par le contrat public ; fichiers SurrealQL installés aussi par lyxal-groupware, sans code Rust ; lyxal_infra ne connaît aucun déclarant) ; lot 3 : DNS inverse et inventaire (trait HostingProvider, adaptateur Scaleway Instances et IPAM : adresses IP, serveurs et groupes de sécurité en lecture seule, blocage SMTP lu (enable_default_security, port 25 jamais changé par le code), nom inverse écrit pour IPv4 et IPv6 ; tables infra_ip et infra_server à clés opaques ; contrat public fn::infra_ip_reverse_declare ; nom voulu d'abord contrôlé sur les serveurs faisant autorité (A ou AAAA vers l'adresse, sinon waiting_forward), puis écrit, puis vérifié sur le DNS inverse ; nom humain jamais remplacé (conflit, take_over ou yield), retrait qui remet le nom par défaut seulement s'il est encore celui de Lyxal ; tâche infra.inventory toutes les 15 minutes ; sonde « dégradé » si un nœud lyxal-groupware est derrière un groupe de sécurité qui bloque SMTP) ; à venir — essais réels sur le compte Scaleway ; aucun achat de domaine)
lyxal_jmap (cœur de JMAP commun au courrier, aux agendas et aux contacts, sans table, sans code d'erreur Lyxal ni type de ces modules ; sous-lot 20d, déplacé de lyxal_mail_proto et de lyxal_mail : syntaxe des RFC 8620, 8887 et 9749 — requête, références bornées, arguments et réponses des méthodes communes, erreurs, PatchObject, filtres postfixes, session, notifications, trames WebSocket, abonnements push (subscription : PushSubscription de la RFC 8620 §7.2, capacité webpush-vapid) — ; budget mémoire du nœud, commun à tous ses protocoles (porté de Stalwart) ; fonctionnalité Cargo server : registre des services (JmapServer, JmapService, JmapScope), plusieurs comptes par service, compte personnel commun aux services dont les capacités sont réunies sous l'identifiant du premier service inscrit qui en ouvre un, accountId traduit par le registre, service sans compte invisible, contenu demandé au service qui le connaît, permissions des services remises à l'hôte pour sa porte ; dépend de lyxal_surreal et de lyxal_crypto seulement ; états d'un compte à plusieurs collections (state) ; services inscrits : le courrier, les contacts et les agendas en lecture ; à venir — agendas en écriture (20i), push (20j) ; licence AGPL-3.0-only)
lyxal_mail_proto (syntaxes du courrier sans base ni logique métier ; créé au lot 4 : lecture MIME par mail-parser — enveloppe, structure des parties avec positions, clés de fil, sujet de base, limites d'imbrication, de parties et d'adresses ; lot 5 : commandes et réponses SMTP (ESMTP, SMTPUTF8, PIPELINING, CHUNKING, codes RFC 3463, cadrage CRLF strict contre le « SMTP smuggling ») ; lot 6 : client SMTP (lecture des réponses et de EHLO, commandes avec paramètres DSN, bourrage de DATA en flux), AUTH PLAIN et LOGIN côté serveur, écriture et lecture des avis de non-remise (RFC 3464, 6522, 6533) ; lot 8 : syntaxe IMAP4rev2 et IMAP4rev1 côté serveur portée de Stalwart imap-proto (récepteur, analyseurs des commandes, réponses, noms en UTF-7 modifié, LITERAL- borné, arbre de recherche borné), SASL commun (PLAIN) de SMTP et d'IMAP, texte d'un message pour la recherche (BODY, TEXT, HEADER) ; lot 9 : termes de l'index plein texte (text, 9b) et texte des pièces jointes (extract, 9c : PDF non chiffrés, Office Open XML, OpenDocument, EPUB et RTF, porté de Stalwart text-extract sans son déchiffrement PDF, DEFLATE par miniz_oxide, bornes de taille, de décompression, d'imbrication et de temps, PDF chiffré refusé et compté ; champ a des termes : noms, documents, parties texte et HTML, messages joints) ; 9d : syntaxe de SORT, UID SORT, ESORT (RETURN, réponse ESEARCH dans l'ordre du tri) et THREAD (réponse en arbre écrite sans récursion), clés de tri (mime::SortKeys : partie locale de la première adresse, nom affiché pour SORT=DISPLAY, 64 octets), marque de réponse du sujet et décalage de Date, algorithmes de fil ORDEREDSUBJECT et REFERENCES (imap::thread : sans récursion, budget de pas), écrits pour Lyxal ; 9e : syntaxe POP3 côté serveur portée de Stalwart pop3 (récepteur de lignes bornées, CRLF exigé, APOP non porté, réponses et codes de la RFC 3206, CAPA selon l'état, UIDL en UIDVALIDITY.UID, bourrage des points en flux et filtre de TOP) ; 9f : sujet de base selon la seule règle de la RFC 5256 §2.1 écrit pour Lyxal (mime::subject : Re:, Fw:, Fwd:, blocs […] de tête, (fwd), [fwd: …] imbriqués ; aucun autre préfixe retiré, décision du CTO du 2026-12-03), lecture d'un dépôt du titulaire (mime::parse_deposit : message sans aucun champ d'en-tête accepté s'il commence par une ligne vide ; parse garde le refus pour SMTP), clés de tri tirées de la première entrée de l'enveloppe et i;ascii-casemap en majuscules, corrections relevées par imaptest ; lot 9 réalisé ; lot 10 : interprète Sieve porté de Stalwart sieve sans unsafe (sieve : compilation, code compilé vérifié, exécution pas à pas avec demandes à l'appelant Include, MailboxExists, Seen, profil d'extensions Profile::lyxal, extensions refusées à la compilation dont enotify, extlists, DSN et deliverby, include :global, bornes d'instructions, de mémoire et échéance de 200 ms, garde implicite seule après une erreur, expressions régulières par regex, réponse d'absence RFC 5230 et 3834, en-têtes protégés), syntaxe ManageSieve côté serveur portée de Stalwart managesieve (littéraux {n+}), banc de la suite Pigeonhole (fonctionnalité sieve-testsuite, 404 tests réussis, échecs restants classés, compilateur arrêté à la première erreur) ; lot 10 réalisé ; lot 7a : lecture des rapports DMARC agrégés (XML par quick-xml) et TLS SMTP (JSON) reçus, portée de Stalwart smtp-report (report : pièces en clair, gzip ou ZIP par le DEFLATE et le lecteur ZIP d'extract, une entrée lue, bornes de taille, de décompression 1:200, de lignes, de politiques, d'imbrication, de texte et de 10 s, motifs de rejet sans donnée) ; lot 7a réalisé ; sous-lot 7b : syntaxe MTA-STS écrite pour Lyxal (tls_policy : TXT _mta-sts, politique bornée à 64 Kio, 32 motifs mx et max_age de 31 557 600 s, invalide au-delà, motifs exacts ou joker d'une étiquette, texte canonique) ; sous-lot 7b réalisé ; sous-lot 7c : écriture des rapports émis écrite pour Lyxal (report::write : document XML DMARC agrégé sans envelope_to, JSON TLS-RPT, gzip déterministe par le DEFLATE de miniz_oxide, message du rapport avec pièce nommée selon les RFC 7489 et 8460) et découverte TLS-RPT (tls_policy::discover_tlsrpt : un seul v=TLSRPTv1, 8 adresses rua au plus), documents relus par les lecteurs du 7a ; sous-lot 7c réalisé ; sous-lot 7f : paramètre REQUIRETLS de MAIL FROM lu (sans valeur, une fois) et écrit par le client, annoncé dans EHLO sur une session chiffrée seulement (Extensions::inbound et submission) ; sous-lot 7f réalisé ; conformité du lot 7 : cas de Mox transposés (TXT _mta-sts et _smtp._tls, politiques MTA-STS, rapports DMARC et TLS réels), grammaires des TXT corrigées ; lot 7 réalisé ; sous-lot 11a : moteur d'analyse anti-spam porté de Stalwart spam-filter (spam : analyses sans réseau, questions DNS bornées remises à l'appelant, sous-ensemble fermé du moteur d'expressions, règles stalwartlabs/spam-filter v3.0.8 et liste des domaines jetables embarquées à version figée, listes DNS désactivées par défaut, score et verdict, échéance ; corpus de Stalwart 0.15.5 rejoué, fuzzing) ; sous-lot 11c : garde écrite par le script distinguée de la garde implicite (`Action::Keep.explicit` de sieve), portée d'une liste DNS lue par RuleSet::dnsbl_scope ; sous-lot 11d : classifieur FTRL-Proximal porté de Stalwart nlp et spam-filter (spam::classifier : jetons d'un message bornés à 10 000, traits de 64 bits par une fonction d'empreinte à clé remise par l'appelant, part de l'organisation et part du compte, modèle de 2^16 à 2^22 cases, fichier relu sans confiance, étiquettes PROB_* ; corpus classifier de Stalwart 0.15.5 rejoué) ; sous-lot 11f : conformité mesurée sur le corpus public de SpamAssassin (essai hors CI, corpus jamais versé) ; lot 11 réalisé ; sous-lot 12b : syntaxe JMAP écrite pour Lyxal d'après les RFC (jmap : courrier des RFC 8621, 9425 et 9661, sur le cœur commun de lyxal_jmap — objets et arguments, formes d'en-têtes, découpage du corps, filtre et tri traduits en critères, message à créer contrôlé puis écrit par mail-builder, identifiants de blob) ; sous-lot 12b réalisé ; sous-lot 12c : aperçu et décodage d'une partie au fil de la lecture ; sous-lot 12d : mots cherchés mis en évidence dans un texte (jmap::mail::highlight, HTML échappé) ; licence AGPL-3.0-only)
lyxal_mail (socle courrier, lot 4 : domaines, comptes, adresses et alias, dossiers, messages (UID, numéros de modification, fils, drapeaux), effacements, quotas, droits et événements en SurrealQL ; dépôt d'un message brut (lecture MIME, écriture chiffrée au repos par lyxal_storage, inscription), lecture entière ou par plage, maintenance exécutée par lyxal_scheduler ; contrat réseau des sessions, limites par réseau, plafond de connexions, budget mémoire (lyxal_jmap::memory), refus poli (lot 3) ; réception SMTP, lot 5 : résolveur DNS, SPF, DKIM, DMARC, nom inverse et Authentication-Results, session du port 25 (refus dès RCPT TO, aucun relais, politique DMARC, contrebande SMTP refusée), chaîne de remise antivirus → anti-spam → filtres → index → chiffrement, remise groupée et idempotente, événement mail.message.received, liste de blocage et bannissement ; envoi, lot 6 : file d'envoi en SurrealQL (un destinataire par fiche, réservation sous bail par un échéancier, garde du jeton, tentatives, retard, expiration, suspension des destinations), worker d'envoi vers les MX (STARTTLS opportuniste, PIPELINING, connexions réutilisées, limites par destination, relais sortant facultatif en TLS vérifié, route locale entre organisations par la chaîne de remise), dépôt authentifié des ports 587 et 465 (mot de passe d'application, permission mail.send, droit d'expéditeur contrôlé en SurrealQL), signature DKIM RSA et Ed25519 par domaine (clés dans lyxal_secrets, activées quand le DNS les publie), avis de non-remise (boîte de l'expéditeur, jamais sur Internet pour un dépôt), adresses de retour à jeton et avis reçus (destinataire bounced), refus de la rétrodiffusion, transfert d'un alias vers l'extérieur et avis à l'expéditeur d'origine authentifié, contrat public de dépôt pour les autres modules (événements mail.submission.*) ; publication DNS (lot 2 de lyxal_infra) : MX, SPF, DMARC et clés DKIM de chaque domaine actif déclarés par le contrat public SurrealQL de lyxal_infra (dépendance de manifeste, sens AGPL → permissif ; tâche mail.dkim_provision, retrait à la désactivation ou la suppression du domaine, résumé mail_domain_dns), clé DKIM activée quand lyxal_infra la dit publiée, sinon quand le résolveur la voit (domaine hors zone rattachée : publication à la main) ; IMAP, lot 8 : serveur IMAP4rev2 et IMAP4rev1 des ports 143 (STARTTLS) et 993, mots de passe d'application (permission mail.mailbox.access) par l'authentification commune aux protocoles (lyxal_mail::login), session SurrealDB au nom de l'utilisateur, dossiers et abonnements (table mail_subscription), numéros de séquence en mémoire (ensemble compressé roaring), FETCH depuis la base et par plage du contenu chiffré écrit en flux, STORE, COPY, MOVE, EXPUNGE et APPEND par lots rejoués sur conflit, CONDSTORE et QRESYNC, IDLE réveillé par une requête LIVE par nœud (worker lyxal_mail:mail.changes, repli par relecture), recherche sur les métadonnées en SurrealQL (index pour \Seen et \Deleted) et dans le texte en Rust dans des bornes (ESEARCH, SEARCHRES, WITHIN ; NO [LIMIT] au-delà), quota, limites par compte et budget mémoire ; recherche plein texte, lot 9a : documents de l'index (mail_search_doc, un par contenu, tenus par les gardes) à jetons opaques par compte indexés par SurrealDB, clé de recherche du compte scellée par la clé « fichiers », écriture des jetons, réservation sous bail par le worker, échecs et réindexation par version, feuille text de la recherche (contenus pas encore indexés rendus à vérifier) ; jetons et indexation, lot 9b : termes par lyxal_mail_proto::text (mots Unicode, bigrammes CJK, NFKD sans accents, langue par whatlang, racines Snowball, préfixes du sujet et des adresses, champs s f t c k b a h n x), clé de recherche par compte tirée par OsRng et scellée par FileKeys::seal_hmac_key (posée une fois, cache de 60 s par nœud), jetons HMAC-SHA256 tronqués à 80 bits en base32, écriture à la remise et au dépôt après l'inscription, worker supervisé lyxal_mail:mail.search_index (réservation sous bail, échecs notés), recherche d'IMAP par l'index (contrôle fn::mail_can du titulaire une fois par fn::mail_mailbox_scope, ensembles lus sous la session système de l'hôte par fn::mail_search_text_resolve et gardés d'une fenêtre à l'autre, contenus pas encore indexés lus et vérifiés par la session, lecture bornée du lot 8 sans index) ; texte des pièces jointes, lot 9c : champ a de l'index (lyxal_mail_proto::extract, lu après le corps dans le même budget, échéance de 3 s sous le délai de 5 s du découpage, comptes lues, non lues et illisibles rangés avec les jetons, PDF chiffrés comptés et non lus), découpage hors de la boucle asynchrone aussi pour la vérification par la session IMAP, TEXT_VERSION 2 et réindexation des versions plus basses par le worker au repos (fn::mail_search_reindex) ; tri et fils, lot 9d : SORT, UID SORT, ESORT, SORT=DISPLAY et THREAD (ORDEREDSUBJECT, REFERENCES) sur la recherche de SEARCH (index compris, même contrôle unique du titulaire), clés de tri, marque de réponse du sujet et décalage horaire de Date rangés dans mail_message (READONLY, recopiés par la copie et le déplacement), lus par les projections sort et thread de fn::mail_message_keys (plages de 5 000 UID quand les trouvés sont denses, listes sinon), tri et fils calculés hors de la boucle asynchrone en mémoire réservée (imap.sort_max_messages, imap.thread_max_messages, NO [LIMIT] au-delà), SENTBEFORE / SENTON / SENTSINCE et date d'ENVELOPE dans le fuseau de l'en-tête ; POP3, 9e : serveur des ports 110 (STLS) et 995, mots de passe d'application par l'authentification commune (permission mail.mailbox.access, protocole pop3), INBOX seule photographiée à l'authentification par la projection size de fn::mail_message_keys (pop3.max_messages, les plus anciens au-delà, mémoire réservée sur le budget du nœud), RETR et TOP lus en flux du contenu chiffré, \Seen posé par RETR (pop3.mark_seen), DELE en mémoire et effacement à QUIT par UID (\Deleted puis fn::mail_message_expunge, message effacé ailleurs ignoré), aucun verrou de la boîte (cohabitation avec IMAP), APOP non offert ; 9f : fn::mail_message_keys (projections size, sort et thread, 50 000 ou 5 000 par appel, plage d'UID écrite dans FROM ou liste d'UID) qui remplace les projections uid_size, sort et thread de fn::mail_message_list, lue sous la session système de l'hôte après un seul fn::mail_can du titulaire (fn::mail_mailbox_scope, MailboxGrant, commun avec l'index ; décision du CTO du 2026-12-03), APPEND d'un message sans en-tête accepté au dépôt du titulaire (refus gardé en SMTP et aux ports 587 et 465), conformité imaptest et clients POP3 (poplib, fetchmail), mesures de bout en bout ; lot 9 réalisé ; filtres Sieve, lot 10 : scripts en SurrealQL (mail_sieve_script, un actif par compte par index unique, résumé du compilateur, script cassé noté, limites de l'organisation, redirection extérieure fermée par défaut, liste des comptes qui redirigent pour l'administrateur sans texte ni adresse ; mail_sieve_seen, identifiants vus réservés pour la remise sous empreinte BLAKE3), étape filtres de la chaîne de remise (script actif rendu par la résolution, cache des scripts compilés par version, rangement dans 0 à 8 dossiers, drapeaux, abandon, redirection et réponse d'absence mises en file avant l'inscription sous clé d'idempotence, reject en 550 quand tous les comptes refusent, sinon avis seulement à un expéditeur authentifié, garde implicite rétablie), avis et réponses reçus sur une adresse de retour rp= filtrés par le script du compte expéditeur, serveur ManageSieve du port 4190 en STARTTLS (mots de passe d'application, permission mail.mailbox.access, fonctions fn::mail_sieve_* au nom de l'utilisateur, SETACTIVE par nom sans lecture du texte), conformité Pigeonhole et clients ManageSieve (sievelib, sieve-connect), mesures de bout en bout ; lot 10 réalisé ; rapports reçus, lot 7a : deux adresses de rapport réservées par domaine (dmarc_report_local et tls_report_local, conflits refusés en MAIL_REPORT_ADDRESS_CONFLICT), rua= ajouté au DMARC publié et TXT _smtp._tls déclarés à lyxal_infra, adresses résolues en kind report et acceptées au port 25 et par la route locale, rapports lus par lyxal_mail_proto::report hors de la boucle asynchrone (ReportIngest de la chaîne de remise, bornes [reports] de l'hôte), domaine de la politique contrôlé, rangés sans dépôt en boîte (mail_report, mail_report_row ; fn::mail_report_open, _rows, _close en session système, clé d'idempotence BLAKE3, lecture interrompue reprise sans doublon, limite quotidienne par domaine, 250 à tout rapport écarté et compté, 451 sur panne de la base), consultation fn::mail_report_list, _get, _summary par le droit nouveau mail.report.read, événement mail.report.received sans adresse IP ni nom, purge par mail.maintenance (180 jours, installation) ; lot 7a réalisé ; MTA-STS et collecte TLS, sous-lot 7b : politiques des domaines destinataires (TXT _mta-sts par le résolveur du nœud, politique lue par lyxal_outbound en destination choisie, TLS WebPki, sans redirection, 64 Kio ; cache du nœud de 5 minutes et cache partagé mail_sts_policy, politique gardée quand la lecture échoue), enforce en TLS vérifié avec le nom du MX et jamais de repli en clair (451 4.7.5), testing replié, tâche mail.sts_refresh ; politique de nos domaines (réglage mta_sts du domaine, none par défaut, servie par l'hôte par fn::mail_sts_policy_serve, TXT _mta-sts et CNAME mta-sts déclarés à lyxal_infra quand un certificat couvre mta-sts.<domaine>) ; résultats TLS de chaque connexion neuve comptés selon la RFC 8460 par le registre du nœud (ReportLedger, worker lyxal_mail:mail.report_ledger, lots de 500 inscrits dans mail_report_batch, rejoués sans double compte, mail_report_tally), sans domaine ni adresse aux mesures ; sous-lot 7b réalisé ; rapports émis, sous-lot 7c : résultats DMARC de la réception (port 25, jamais la route locale) comptés à la décision par le registre du nœud pour les domaines dont la politique porte rua=, échec temporaire non compté, lots rejoués sans double compte du 7b (fn::mail_report_tally_flush kind dmarc) ; travaux d'envoi mail_report_job par sorte, jour UTC et domaine, échus une heure après le jour (fn::mail_report_due, _rows_read, _sent en session système) ; tâche horaire mail.report_send (ReportSender) : rapports DMARC agrégés et TLS-RPT écrits par lyxal_mail_proto::report hors de la boucle asynchrone, deux destinations au plus (rua= DMARC, autorisation extérieure par le TXT <domaine>._report._dmarc.<destination> ; TXT _smtp._tls relu à l'envoi), remis par la file d'envoi (origine report : worker seul, expéditeurs des modules d'un domaine actif sinon MAIL_REPORT_SENDER_INVALID, clé d'idempotence, compteur report_messages et plafond report_messages_per_day, ni événement mail.submission.* ni avis) ou en HTTPS pour TLS-RPT par lyxal_outbound (destination choisie, un essai), 10 000 lignes au plus, sent dès une destination servie, échecs repris d'heure en heure et clos au troisième ; comptes purgés 7 jours après l'envoi ; sous-lot 7c réalisé ; ARC, sous-lot 7d : chaînes vérifiées au port 25 et sur la route locale par les primitives DKIM de lyxal_crypto (aucune primitive nouvelle), résultat arc= dans Authentication-Results, dérogation DMARC fermée par défaut (dernier scelleur dans arc_trusted_sealers de l'installation, chaîne pass, dmarc=pass de son ARC-Authentication-Results ; disposition none et raison local_policy au rapport DMARC émis), transferts d'alias et redirections Sieve préparés par le worker et scellés en rsa-sha256 par la clé du domaine qui transfère, message de l'auteur intact, mesures arc.* et arc_sealed sans donnée personnelle ; sous-lot 7d réalisé ; DANE à l'envoi, sous-lot 7e : réponses validées par le bit AD d'un résolveur local qui valide DNSSEC ([dns] dnssec = trust_ad, serveurs en boucle locale ou trusted_ad_servers ; MX, adresses et TLSA lus avec DO et AD sans cache propre), sonde sur le SOA de la racine toutes les 10 minutes (worker lyxal_mail:mail.dnssec_probe, « dégradé » et DANE suspendu sans réponse validée), TLSA _25._tcp des MX d'un domaine signé (nom final d'une suite de CNAME puis nom du MX) contrôlés et certificat vérifié par lyxal_crypto (TlsServerVerification::Dane), STARTTLS exigé sans repli, TLSA tous inutilisables en TLS exigé non authentifié (tlsa-invalid), lecture validée en échec en MX écarté (dnssec-invalid) ou échec temporaire, DANE prioritaire sur MTA-STS, comptes TLS-RPT de type tlsa, last_result.tls.policy tlsa, mesures dane et dnssec_lookups sans donnée personnelle ; sous-lot 7e réalisé ; REQUIRETLS, sous-lot 7f (RFC 8689) : annoncé et accepté sous TLS seulement (530 5.7.10 sinon) aux ports 25, 587 et 465, mail_submission.require_tls gardé par la file et recopié sur les transferts d'alias, redirections et réponses d'absence Sieve et avis, envoi seulement vers un MX au nom validé (lecture des MX signée ou politique MTA-STS enforce ou testing) en TLS vérifié (DANE ou webpki-roots), jamais de repli, serveur qui annonce REQUIRETLS (MX suivant sinon), échec 4.7.30 ou 4.7.10 puis 5.7.30 ou 5.7.10 à l'expiration, relais tenu aux mêmes règles, avis en RET=HDRS forcé ; TLS-Required: No honoré au seul dépôt authentifié (un champ, jamais sous REQUIRETLS ; décision W13) : TLS opportuniste sans MTA-STS ni DANE, compté hors des rapports TLS ; mesures requiretls et tls_required_no sans donnée personnelle ; sous-lot 7f réalisé ; conformité et mesures du lot 7 : cas de Mox transposés (lecture des politiques MTA-STS, DNS de DANE), suite de validation ARC de ValiMail (MIT ; ARC-Seal couvert par une ARC-Message-Signature refusé, deux écarts au brouillon déclarés), mail-auth non pris (interdit par check_crypto_dependencies.py), autorité d'essai W5 non écrite (aucun essai ne l'exige), objectifs du plan mesurés, cumuls des rapports émis par nœud (ReportSender::snapshot) ; lot 7 réalisé ; anti-spam, sous-lot 11b : socle SurrealQL (modèle FTRL par organisation, échantillons d'apprentissage tirés des déplacements et drapeaux du titulaire, réputation, listes d'expéditeurs approuvés et bloqués, table de quarantaine, verdict reception.spam et mot-clé $junk dans le dossier indésirable, événements mail.spam.* sans donnée personnelle, clé de hachage scellée interne au crate) ; sous-lot 11c : étape anti-spam de la chaîne de remise (lyxal_mail::spam, SpamEngine : port 25 et route locale, une analyse par message par lyxal_mail_proto::spam dans une tâche bloquante en mémoire réservée, échéance de 200 ms hors DNS ; questions DNS d'existence et de listes par le résolveur du nœud, 16 en vol et 1,5 s au plus, listes désactivées par défaut et limitées aux six zones du catalogue activées par spam_dnsbl de l'installation, adresse du client, 10 domaines et 20 liens au plus, réponse hors de 127.0.0.0/8 sans étiquette, clé Spamhaus DQS lue dans lyxal_secrets, aucune question sur la route locale ; verdict par organisation par les seuils et surcharges de fn::mail_spam_prepare, dossier « Junk » et mot-clé $junk, score de quarantaine retenu hors des boîtes (11f), en-têtes X-Spam-Status et X-Spam-Score par organisation et X-Spam-* reçus retirés, spamtest et spamtestplus de Sieve, fileinto "INBOX" et keep écrit par le script qui l'emportent sur « Junk » mais jamais sur la quarantaine DMARC, redirections et réponses d'absence sautées ; refus 550 5.7.1 neutre au port 25 quand toutes les organisations destinataires refusent, sinon « Junk », jamais pour une adresse de retour ni sur la route locale ; transfert d'alias d'un message indésirable sauté, ou refusé s'il est tout ce que le message demande ; analyse impossible ou anti-spam coupé par l'organisation en not_scanned, remise normale comptée par motif ; mesures et journal sans adresse, domaine, adresse IP ni sujet, sonde « dégradé » sur l'échec des listes DNS) ; sous-lot 11d : classifieur et apprentissage (SpamLearning ; verdict par compte, jetons hachés par HMAC-SHA256 sous une clé par organisation scellée par la clé « fichiers », modèle par organisation dans un fichier chiffré de lyxal_storage, cache des poids par nœud borné et jamais attendu par la remise, version d'avant une remise à zéro jamais servie ; worker supervisé lyxal_mail:mail.spam_train : échantillons des déplacements, mots-clés, retours et réponses reconnues réservés sous bail, contenus relus, lot équilibré, version écrite sous la génération du bail avant de marquer les échantillons ; SpamTrainer::retrain_due : modèle neuf quand une étiquette a changé, fichiers remplacés supprimés ; fonctions du compte de service fn::mail_spam_model_open, _sample_page, _retrain_due, _training_backlog ; mesures sans mot ni adresse, sonde « dégradé » sur le retard d'apprentissage ou trois réentraînements en échec) ; sous-lot 11e : réputation d'un expéditeur par compte (lyxal_mail::spam::reputation, d'après Mox : adresse, domaine, domaine d'organisation, signatures DKIM, SPF, réseau du client, adresses à qui le compte a écrit comptées par le worker d'envoi ; empreintes HMAC-SHA256 seulement, mises à jour à l'apprentissage et à l'envoi, une étiquette REP_* au plus par verdict), listes d'expéditeurs approuvés (authentifiés seulement) et bloqués (« Junk » au moins, jamais un refus) du compte et de l'organisation, réponse à un message envoyé d'un expéditeur authentifié, adresses pièges (mail_address.kind trap, message accepté, appris indésirable sans compte ni contenu puis écarté, 200 par organisation et par 24 heures, réglage spam_traps), fichier de modèle écrit et jamais validé supprimé au bail suivant (journal mail_spam_model.writing) ; sous-lot 11f : quarantaine (désactivée par défaut jusqu'aux écrans du lot 13 ; message retenu hors des boîtes avant Sieve, place comptée dans le quota, fiche inscrite avec la remise dans la même transaction, fn::mail_quarantine_list, _release et _delete pour le titulaire seul, _summary en nombres pour l'administrateur, libération unique par l'inscription d'une remise, échéance de 30 jours, événement mail.spam.quarantined sans donnée personnelle), fn::mail_spam_prepare par lectures groupées, conformité et mesures (objectif de 0,1 % de faux positifs non tenu sur le corpus public) ; lot 11 réalisé ; socle de synchronisation JMAP, sous-lot 12a : états par type du compte, message `\Deleted` invisible, compteurs et fils de JMAP (mail_thread), vue par date de tout le compte, fn::mail_account_scope, fn::mail_jmap_states, fn::mail_email_changes, fn::mail_thread_changes et fn::mail_mailbox_changes, AccountGrant ; JMAP en lecture, sous-lot 12c (lyxal_mail::jmap) : MailJmap, inscrit dans le registre de lyxal_jmap, Core/echo, Mailbox, Thread et Email en get et changes, Email/parse, Quota, téléchargement déchiffré et décodé en flux, un seul contrôle du titulaire par requête puis lectures système filtrées par compte (fn::mail_jmap_mailboxes, fn::mail_email_get, fn::mail_thread_get), autre compte et compte inconnu confondus, aperçus en cache, requête et réponse dans une mémoire réservée, SRV _jmap._tcp déclaré à lyxal_infra ; recherche JMAP, sous-lot 12d (lyxal_mail::jmap::{filter, query, text}) : Mailbox/query (ordre et filtre en arbre), Email/query (tous les filtres et sept tris, fils réunis, ancre, total) par fenêtres de la vue par date du compte ou d'un dossier ou par l'index plein texte, contenus pas encore indexés lus dans des bornes, jamais de résultat incomplet (unsupportedFilter ou unsupportedSort au-delà des bornes), Email/queryChanges d'une liste triée par réception sans autre filtre que le dossier, SearchSnippet/get en HTML échappé (fn::mail_email_query, fn::mail_email_query_changes, fn::mail_search_account_resolve) ; JMAP en écriture, sous-lot 12e (lyxal_mail::jmap::{set, email_set, mailbox_set, compose, upload}) : Mailbox/set, Email/set, Email/import, Email/copy et Blob/copy, un objet par transaction, ifInState comparé dans celle de la première écriture, oldState et newState exacts, issue inconnue jamais rejouée ni annoncée comme un succès (serverPartialFail), un dossier par message, contenus téléversés chiffrés en flux (mail_upload, propres au compte, bornés, purgés après un jour par mail.maintenance) (fn::mail_email_create, _update, _destroy, fn::mail_jmap_mailbox_create, _update, _destroy, fn::mail_upload_begin, _commit, _release, _open, _purge) ; identités et envoi JMAP, sous-lot 12f (lyxal_mail::jmap::{identity, submission}, permission mail.send) : Identity/* (mail_identity, une identité automatique par adresse permise, tenue par la garde des adresses) et EmailSubmission/* par le tronc commun des ports 587 et 465 (lyxal_mail::submission::submit), numéros d'état à part (mail_submission_state), départ différé de 30 jours au plus dont les droits sont relus au départ, annulation tout ou rien sur la même condition que undoStatus (fn::mail_submission_undo), délai d'annulation send_undo_seconds, aucun envoi refait après une issue inconnue, résultats du worker rejoués sur conflit et écrits un à un par compte ; sous-lot 12g (lyxal_mail::jmap::{vacation, sieve}) : VacationResponse et SieveScript sur les scripts du lot 10 ; sous-lot 12h (lyxal_mail::changes, lyxal_mail::jmap::push) : notifications JMAP des neuf types par EventSource et WebSocket, deux requêtes LIVE par nœud sur mail_account et mail_object_state, communes avec la veille d'IMAP (worker lyxal_mail:mail.changes), réparties en mémoire à chaque compte sans file, relecture des comptes suivis par fn::mail_change_states après une coupure, droits des connexions contrôlés par lots toutes les 30 s (fn::auth_app_password_permitted), aucune session de base gardée entre deux usages ; notifications application fermée, sous-lot 12i (lyxal_mail::push) : PushSubscription/get et /set propres au mot de passe d'application, adresse et clés de l'appareil scellées, code de preuve avant tout envoi, 30 jours au plus, worker supervisé lyxal_mail:mail.jmap_push (changements lus par LIVE, balayage chaque minute, réservation sous bail et génération, envoi hors transaction, 10 s entre deux envois à un appareil, reprises de 1 minute à 6 heures, service en panne suspendu sans détruire d'abonnement), StateChange chiffré sans donnée du message, destruction à la révocation du mot de passe, clé VAPID de l'installation dans lyxal_secrets ; à venir — JMAP : conformité et mesures (12j), dossiers partagés, essais réels du lot 7 au lot 22 ; licence AGPL-3.0-only)
lyxal_dav (formats des agendas et des contacts, Rust pur, sans base ni logique métier ; créé au lot 14 ; sous-lot 14a : lignes, paramètres (RFC 6868) et valeurs, texte reçu gardé à l'octet près avec la position de chaque ligne (text::Source) et modifié ligne par ligne (text::Edit, relu avant d'être rendu), iCalendar lu dans des bornes (Limits) avec anomalies signalées sans contenu (Diagnostic), écrit pour les seuls textes créés par le serveur, règles d'une ressource CalDAV (check_resource), import découpé par UID (split_by_uid), projection sans texte libre, modèle de Stalwart calcard ; sous-lot 14a réalisé ; sous-lot 14b : fuseaux (tz : base IANA embarquée de jiff, noms dérivés, noms de Windows et numéros d'Exchange (données CLDR, licence Unicode-3.0), VTIMEZONE propres calculés de 1900 à 2200 dans des bornes, fuseau de l'agenda signalé à défaut, écriture d'un VTIMEZONE) et récurrences (recur : occurrences, recouvrement de la RFC 4791 §9.9 et alarmes d'une fenêtre calculés depuis la fenêtre et non depuis le début de la série, exceptions et RANGE=THISANDFUTURE, bornes d'une série indépendantes du lecteur ajoutées à la projection, un Budget par requête, résultat coupé toujours dit incomplet, horloge jamais lue, calendriers non grégoriens signalés et réduits à leur début) ; sous-lot 14b réalisé ; sous-lot 14c : vCard 2.1, 3.0 et 4.0 lus dans les mêmes bornes (QUOTED-PRINTABLE, jeux de caractères anciens par encoding_rs), groupes d'Apple, carte rendue à l'octet près dans sa version et sinon convertie en 3.0 ou en 4.0 sans perdre de propriété ni jamais être rangée (Vcard::render), écriture des seules cartes créées par le serveur, projection d'un contact (nom affiché, organisation, adresses, membres) ; sous-lot 14c réalisé ; sous-lot 14d : lecteur et écrivain XML bornés sans la grammaire de WebDAV (xml : DOCTYPE et entités refusés, UTF-8 seulement, bornes de taille, d'imbrication, d'éléments, d'attributs, d'espaces de noms et de texte, noms comparés par espace et jamais par préfixe, élément inconnu gardé avec attributs, texte et langue héritée, caractères interdits retirés à l'écriture) ; sous-lot 14d réalisé ; sous-lot 14e : conformité (cas de sabre/vobject transposés, corpus, fuzzing de quinze minutes par cible, mesures), VTIMEZONE du fichier préféré au numéro d'Exchange, noms de fuseau en décalage fixe (UTC-04:00), 20 Mio de mémoire au plus par requête XML ; sous-lot 14e réalisé ; lot 14 réalisé ; sous-lot 15a : grammaire de WebDAV (webdav : en-têtes Depth, Destination, If, If-Match, If-None-Match, Overwrite et Prefer, un en-tête de condition illisible refusé et jamais ignoré ; adresses contrôlées ; corps de PROPFIND, PROPPATCH, MKCOL et REPORT (synchronisation, lectures groupées, expansion, principals) lus dans des bornes, mémoire à réserver avant la lecture (DavLimits::memory_for) ; réponses 207 écrites par morceaux et préconditions DAV:error ; modèle de Stalwart dav-proto) ; sous-lot 15a réalisé ; sous-lot 15b réalisé dans l'hôte ; sous-lot 15c : moteur commun de WebDAV (DavEngine sur un trait DavStore, sans réseau ni base : PROPFIND, PROPPATCH, MKCOL, GET, HEAD, PUT, DELETE, COPY, MOVE et REPORT (synchronisation, expand-property, principals, lectures groupées) ; conditions recontrôlées dans la transaction d'écriture du magasin ; mémoire réservée avant chaque lecture et listes écrites au fur et à mesure ; ressource invisible répondue comme une absente) ; sous-lot 15c réalisé ; sous-lot 15d : découverte par DNS (SRV et TXT _caldavs._tcp et _carddavs._tcp des seuls services servis par l'hôte, déclarés par lyxal_mail à lyxal_infra), conformité litmus sans échec ; lot 15 réalisé ; sous-lot 16c : calendar-query, calendar-data (partie, expand, limit-recurrence-set) et MKCALENDAR dans le moteur ; sous-lot 16e : CalendarMerge (objets réunis en un fichier, fuseaux du même nom et de règles différentes gardés distincts) et export d'un agenda ; sous-lot 20b : fichiers à importer découpés sans être interprétés (CalendarFile, CardFile), chaque élément lu seul dans les bornes d'un objet ; sous-lot 20e : cartes en JSContact 1.0 (json, jscontact ; RFC 9553, 9554, 9555) — objet complet lu d'une carte 2.1, 3.0 ou 4.0, ce que le JSON ne sait pas dire gardé dans vCardProps, éditions des seules lignes touchées, patch tout ou rien, tout texte produit relu et refusé s'il ne redit pas l'objet voulu, clés tirées de lyxal_crypto::blake3, bornes de taille, d'imbrication et de patch, écriture depuis l'objet public sans rien effacer de ce que le client n'a pas vu (public_edits), images par empreinte BLAKE3 et type reconnu aux premiers octets (CardPhotos), aucun appelant avant le 20d ; sous-lot 20f : événements en JSCalendar 2.0 (jscalendar ; brouillons jscalendarbis-25 et jscalendar-icalendar-33) — un objet par série, exceptions en patchs, mêmes occurrences que recur ou raison dite (fixed_dates), lignes sans équivalent gardées en jCal, budget épuisé en erreur, éditions des seules lignes touchées (série, exceptions, fuseaux) et événement neuf, texte produit relu et dates comparées, refus nommés ; sous-lot 20h : dates d'une série lues et modifiées une par une (RecurrenceKey, occurrences, occurrences_at, with_occurrences), dates sans leur série ajoutées ou retirées, vue réduite d'un événement (restrict), instants UTC, mots cherchés communs aux agendas et aux contacts ; à venir — exports réels (moyens P11) ; licence AGPL-3.0-only)
lyxal_calendar (agendas ; sous-lot 16a : modèle et règles en SurrealQL — agendas, vues par personne, objets à texte chiffré, numéros de modification et pierres tombales tenus par une garde, états attendus relus dans l'écriture, limites par installation et organisation, droits calendar.*, maintenance par étapes ; sous-lot 16b : crate Rust — textes iCalendar chiffrés sous une clé par écriture scellée par la clé « fichiers », magasin WebDAV du moteur de lyxal_dav (droit jugé sous la session de la personne, objets lus ensuite par celle de l'hôte en son nom), rescellement après une rotation puis libération de l'ancienne clé, tâche calendar.maintenance, servi par lyxal-groupware ; sous-lot 16c : MKCALENDAR, calendar-query et calendar-multiget (filtres et expansion jugés par lyxal_dav sur le texte déchiffré, sorte et période écartées par la base), 200 participants au plus, calendar-access annoncé ; sous-lot 16d : suites de requêtes des logiciels (macOS, iOS, DAVx5, Thunderbird, CalDav Synchronizer, Evolution, KDE) rejouées, réglages propres à chaque personne, abonnement Apple refusé (valid-resourcetype), no-uid-conflict en 409, sync-level qui l'emporte sur Depth ; sous-lot 16e : export d'un agenda en un fichier .ics (GET à son adresse, écrit au fur et à mesure), restauration essayée (base exportée sans les accès, relue, fn::calendar_sync_reset : anciens ETag et jetons refusés), caldav-server-tester passé sur l'hôte (scripts/conformance/caldav.sh) ; lot 16 réalisé ; lot 17 : tâches et notes, partage et masquage des événements privés, temps occupé ; sous-lot 18b1 : invitations entre collègues (moteur lyxal_dav::itip, messages rangés avec l'événement dans une même transaction dans calendar_message, remis à l'agenda du destinataire par le worker lyxal_calendar:calendar.scheduling, adresses d'une personne lues dans lyxal_auth et lyxal_mail, boîtes inbox et outbox, calendar-auto-schedule annoncé) ; sous-lot 18b2 : temps occupé des collègues par POST sur la boîte de départ (ouvert par défaut dans l'organisation, réglage freebusy_open, périodes seulement ; inconnu et refusé répondus pareil, jamais « libre » sans certitude) ; sous-lot 18b3 : Schedule-Tag et If-Schedule-Tag-Match (réponses d'invités gardées par une écriture), heures de travail VAVAILABILITY chiffrées sur la boîte d'arrivée et agenda par défaut choisi (table calendar_inbox) ; sous-lot 18c : invitations, annulations et réponses envoyées par courrier (iMIP) à toute adresse qui n'est pas celle d'un collègue : rangées avec l'événement, composées par le même worker (texte par lyxal_i18n, text/calendar, pièce invite.ics) et déposées par le contrat public de lyxal_mail au nom de l'auteur, une seule fois ; SCHEDULE-STATUS 1.1, remplacé en cas d'échec (événements mail.submission.failed et .bounced) sans changer le Schedule-Tag ; Schedule-Reply respecté ; sous-lot 18d : invitations, réponses et annulations reçues par courrier (handler calendar.mail_received de mail.message.received, partie text/calendar seule lue et rangée dans la même file par fn::calendar_mail_receive, appliquée par le même worker : expéditeur vérifié par DMARC, organisateur ou invité lui-même, jamais un courrier indésirable ou retenu ; réunion nouvelle d'un correspondant connu seulement — carnet que la personne voit (fn::contacts_known) ou collègue —, toujours sans réponse, donc provisoire ; ADD, REFRESH et PUBLISH ignorées) ; sous-lot 18e : contre-propositions (COUNTER, DECLINECOUNTER ; d'un collègue ou par courrier, montrées à l'organisateur dans sa boîte d'arrivée, jamais appliquées seules, une par invité et par occurrence, retirées quand les dates changent ; envoyées ou refusées par POST sur la boîte de départ, extension Lyxal : fn::calendar_proposal_open, _send), revue des RFC 6638, 5546 et 6047 au README, réponses d'Outlook sans ORGANIZER comprises, SCHEDULE-AGENT changé en cours de route, réunions à venir d'un agenda supprimé annulées, courriers en trois formes (texte, HTML, text/calendar), échanges à la forme d'Exchange, Gmail, Thunderbird et Apple rejoués à travers l'hôte ; lot 18 réalisé ; sous-lot 20b : import d'un fichier .ics (20 Mio, 10 000 éléments) par lots de 100 dans une transaction (fn::calendar_import_open, _plan, _progress, _get, fn::calendar_object_put_many), un import en cours par personne, droit relu à chaque lot, élément refusé signalé par son rang et son code sans arrêter les autres, fichier remis sans doublon, aucune invitation envoyée ni alors ni ensuite (SCHEDULE-AGENT=NONE), arrêt dit interrupted, suivi calendar_import gardé 30 jours sans titre ni nom, événement calendar.import.finished ; sous-lot 20a : adresse .ics secrète d'un agenda (table calendar_feed : empreinte BLAKE3 d'un jeton de 32 octets d'OsRng rendu une fois, niveau busy ou details plafonné par feed_level, échéance ; fn::calendar_feed_create, _open, _window, _texts en session système, _list, _revoke, _audit ; droits du propriétaire et du créateur relus à chaque lecture et à chaque page, coupure définitive par révocation, transfert ou suppression, événement privé rendu « Occupé », vrai UID jamais rendu, 90 jours passés et 400 à venir, 5 000 objets et 10 Mio, manquants comptés) ; sous-lot 20c : rappels éteints par défaut, allumés par chacun agenda par agenda (fn::calendar_reminders_set, reminders_allowed de l'organisation), table calendar_alarm tenue par la garde des objets (l'enregistrement note seulement qu'une alarme existe), worker supervisé lyxal_calendar:calendar.reminders (réservation sous bail et génération par fn::calendar_alarm_claim, _page, _commit, _fail en session système, abonnés servis par pages de 500 et reprise à la personne suivante après un arrêt, texte ouvert seulement si quelqu'un attend un rappel, arrêt rattrapé sur 24 h, 60 rappels par heure et 300 par jour et par personne), événement calendar.alarm.due sans titre en clair (titre et lieu scellés par la clé applicative) ; sous-lot 20g-1 : synchronisation par identifiant pour JMAP (create_seq, numéro d'arrivée tenu par la garde ; pierres tombales par identifiant dont le nom est effacé quand il est repris, même purge et même borne ; fn::calendar_account_list, _account_changes (événements seuls), fn::calendar_object_find) ; sous-lot 20h (parties sans lyxal_jmap) : classe, dates sans série et dates exactes lues dans le texte en un seul endroit et exigées par toute écriture, événement secret inexistant pour autrui en JMAP, recherche CalendarSearch (séries développées ou non, texte ouvert s'il est seul à trancher, 50 000 fiches, 5 000 textes et 32 Mio au plus, refus nommé et compté), écriture EventWriter en JSCalendar par la même voie que CalDAV (événement ou dates d'une série, tout ou rien), valeurs personnelles d'un lecteur chiffrées à part (calendar_personal, comptées pour lui, effacées avec son droit), version que les invités ont gardée quand on écrit sans prévenir (calendar_announced), écriture sans appelant avant le 20i ; sous-lot 20h-5 : JMAP en lecture (lyxal_calendar::jmap, CalendarJmap : Calendar/get et /changes, CalendarEvent/get, /changes, /query et /queryChanges ; un compte par propriétaire d'agendas lus, calendar.access et droits relus à chaque requête, événement privé masqué et secret inexistant pour autrui dans toutes les méthodes, iCalendar rendu au propriétaire seul, mémoire demandée à sa taille réelle, un budget de calcul par requête, aucune liste courte) ; servi par lyxal-groupware ; à venir — JMAP en écriture (20i), push et partage (20j) ; dépend de lyxal_dav, de lyxal_mail, de lyxal_contacts (manifeste) et de lyxal_i18n ; licence AGPL-3.0-only)
lyxal_contacts (carnets d'adresses et contacts, lot 19 : modèle et règles en SurrealQL sur le modèle des agendas — carnets, vues par personne, fiches à texte chiffré, numéros, pierres tombales, états attendus, limites, droits contacts.*, maintenance par étapes ; en clair, nom, organisation et adresses électroniques seulement ; groupes par UID de leurs membres ; magasin CardDAV du moteur de lyxal_dav (fiche rendue à l'octet près, 2.1 convertie, UID ajouté s'il manque, versions 3.0 et 4.0, me-card), complétion fn::contacts_complete par l'index plein texte de SurrealDB (débuts de mots sans accent, clé du carnet dans l'index), annuaire de l'organisation fermé par défaut et rendu par l'hôte seul (fn::auth_organization_directory de lyxal_auth) ; sous-lot 20b : import d'un fichier .vcf aux mêmes règles que les agendas (fn::contacts_import_open, _plan, _progress, _get, fn::contacts_card_put_many), contact semblable (même nom, adresse commune) importé ou laissé, toujours signalé, jamais fusionné, événement contacts.import.finished ; sous-lot 20g-1 : synchronisation par identifiant pour JMAP (create_seq, numéro d'arrivée tenu par la garde ; pierres tombales par identifiant dont le nom est effacé quand il est repris, même purge et même borne ; fn::contacts_account_list, _account_changes, fn::contacts_card_find ; nom du propriétaire par fn::auth_member_names de lyxal_auth) ; sous-lot 20g-2a (parties sans lyxal_jmap) : prénom, nom, dates et six sortes en clair, fn::contacts_card_scan, écriture qui déplace et UID seul par propriétaire (to_book, unique_uid), rang, abonnement et carnet par défaut (fn::contacts_book_default_set), recherche ContactsSearch (en clair d'abord, texte ouvert s'il est seul à trancher, 50 000 fiches, 5 000 textes et 32 Mio au plus, refus nommé et compté sans terme cherché), appelée par ContactCard/query ; sous-lot 20g-2 : JMAP en lecture (lyxal_contacts::jmap, ContactsJmap, RFC 9610 : AddressBook/get et /changes, ContactCard/get, /changes, /query et /queryChanges, photos par blobId relues avec les droits du moment ; un compte par propriétaire de carnets lus, contacts.access et droits relus à chaque requête, compte inconnu et invisible confondus, changements et recherches jamais incomplets, mémoire réservée avant lecture) ; sous-lot 20g-3 : JMAP en écriture (AddressBook/set, ContactCard/set et /copy, carnet par défaut ; un objet par transaction, ifInState comparé dans celle de la première écriture, fiche changée relue et patch refait trois fois au plus, issue inconnue jamais rejouée ni annoncée comme un succès, carnet par défaut non changé toujours dit ; seules les lignes touchées d'une fiche changent ; écriture par identifiant dans un carnet partagé masqué ou jamais ouvert ; photo par blobId ou en data: ; shareWith toujours null ; poids en clair clear_bytes calculé par le schéma, recherche réservée à sa taille réelle) ; servi par lyxal-groupware ; à venir — partage (17b), push (20j) ; dépend de lyxal_dav, jamais de lyxal_calendar ni de lyxal_mail ; licence AGPL-3.0-only)
(ordre de création des crates « à créer » : docs/14-roadmap/ROADMAP_NOYAU.md)
        │
        ▼
Modules Métiers
lyxal_booking
lyxal_catalogue (référentiel des articles, SurrealQL seul)
lyxal_pipeline_ingestion (ingestion, normalisation, qualification et publication des catalogues fabricants — Clôturé Staging)
lyxal_crm
lyxal_documents
lyxal_btp
...
        │
        ▼
UI / Process Host
lyxal_host (bibliothèque des hôtes : démarrage commun, base, santé, journal, arrêt, HTTP, modules embarqués, sections de configuration communes [secrets] et [storage] ; MIT OR Apache-2.0)
lyxal-server (hôte : LyxalRuntime, modules embarqués, API HTTP système)
lyxal-groupware (hôte dédié du courrier, des agendas et des contacts : écoutes supervisées des ports SMTP, IMAP, POP3 et ManageSieve, TLS implicite et STARTTLS, certificats rechargés à chaud, PROXY protocol, limites, santé ; réception SMTP servie (lot 5 : résolveur DNS du nœud, liste de blocage de l'installation à l'acceptation) ; envoi (lot 6 : dépôt authentifié des ports 587 et 465 avec les mots de passe d'application de lyxal_auth, worker d'envoi, TLS côté client par tokio-rustls, tâche de provisionnement DKIM ; publication DNS des domaines par lyxal_infra, section [dns.publish], dont il installe les fichiers SurrealQL) ; IMAP servi (lot 8 : écoutes imap des ports 143 et 993, section [imap], clé applicative exigée, worker des notifications lyxal_mail:mail.changes) ; index plein texte (lot 9b : section [search], worker lyxal_mail:mail.search_index, jetons écrits à la remise et au dépôt ; lot 9c : texte des pièces jointes, réglages attachment_* de [search] ; lot 9d : SORT, ESORT et THREAD, réglages sort_max_messages et thread_max_messages de [imap]) ; POP3 servi (sous-lot 9e : écoutes pop3 des ports 110 et 995, section [pop3] ; 9f : photographie lue par la session système de l'hôte après le contrôle du titulaire, serveurs d'essai imaptest_server et pop3test_server de la conformité) ; lot 9 réalisé ; filtres Sieve à la réception (lot 10 : section [sieve]) et ManageSieve servi (écoutes managesieve du port 4190 en STARTTLS, section [managesieve], serveur d'essai managesievetest_server de la conformité) ; lot 10 réalisé ; rapports DMARC et TLS reçus (lot 7a : section [reports], dns.publish.dmarc sans rua= ni ruf=) ; lot 7a réalisé ; MTA-STS (sous-lot 7b : [outbound] mta_sts, écoute HTTPS supervisée [mta_sts] de la politique de nos domaines, liée avant l'installation, certificats refusés classés par l'hôte, tâche mail.sts_refresh, collecte TLS par [reports] enabled) ; sous-lot 7b réalisé ; rapports émis (sous-lot 7c : [reports] organization, contact et from exigés quand enabled, registre remis aussi à la réception SMTP, tâche horaire mail.report_send) ; sous-lot 7c réalisé ; ARC (sous-lot 7d : vérification à la réception SMTP, scelleurs de confiance lus de mail_settings par nœud, transferts scellés par le worker d'envoi, aucune section de configuration) ; sous-lot 7d réalisé ; DANE à l'envoi (sous-lot 7e : [dns] dnssec et trusted_ad_servers, [outbound] dane, sonde DNSSEC enregistrée avec trust_ad) ; sous-lot 7e réalisé ; REQUIRETLS (sous-lot 7f : annonce et paramètre aux écoutes smtp et submission sous TLS, envoi en TLS vérifié par le TLS de l'hôte, aucune section de configuration) ; sous-lot 7f réalisé ; mesures des rapports émis dans /metrics (mail.reports_sent) ; lot 7 réalisé ; anti-spam de la remise (sous-lot 11c : section [spam], moteur construit sur la session système, le résolveur du nœud et le coffre-fort quand le nœud a le DNS, remis à la chaîne de remise du port 25 et de la route locale, mesures mail.spam dans /metrics, sonde du courrier ; sous-lot 11d : classifieur actif avec la clé maîtresse, réglages model_cache_bytes, train_batch et train_interval_seconds, worker lyxal_mail:mail.spam_train, tâche mail.spam_retrain toutes les 12 heures ; sous-lot 11e : réputation, listes et pièges à la réception, adresses écrites comptées par le worker d'envoi, aucun réglage de l'hôte ; sous-lot 11f : quarantaine sans réglage de l'hôte ni route avant le lot 13) ; lot 11 réalisé ; DAV (sous-lot 15b : section [dav], désactivée par défaut ; écoute HTTPS partagée avec [mta_sts], worker lyxal_mail:mail.https, nom contrôlé à chaque requête, limites communes du nœud ; HTTP clair renvoyé vers HTTPS sans mot de passe ; connexion par mot de passe d'application (src/login.rs, commune à tous les protocoles), refus tous identiques en 401 ; limites par compte, mémoire réservée avant la lecture, réponses 207 par morceaux, ressources fixes ; services inscrits par DavService à partir du lot 16 ; sous-lot 15c : moteur de lyxal_dav servi sur un magasin commun (src/dav/site.rs), grandes réponses comptées jusqu'à leur lecture par le client ou abandonnées après 60 s ; sous-lot 15d : découverte publiée par [dns.publish] ; lot 15 réalisé ; services CalDAV et CardDAV servis) ; invitations d'agenda par courrier (sous-lot 18c : lyxal_i18n hébergé, worker des invitations remis à la file d'envoi de lyxal_mail, échecs d'envoi suivis par le moteur d'événements) ; import de fichiers .ics et .vcf (sous-lot 20b : POST /api/v1/calendars/<agenda>/import et /api/v1/contacts/<carnet>/import en 202, GET /api/v1/imports/<id>, src/dav/import.rs, connexion et limites de DAV, fichier gardé en mémoire réservée seulement, deux imports par nœud, worker lyxal_calendar:calendar.import) ; adresses .ics d'agenda (sous-lot 20a : POST /api/v1/calendars/<agenda>/feeds par jeton de session interactive de lyxal_auth (SessionVerifier), seule route de cet hôte qui en lit un, GET et HEAD /feeds/<jeton>.ics sans connexion, src/dav/feeds.rs, ETag et 304, 404 unique, débits par adresse et par réseau, adresse jamais au journal, événements manquants comptés et journalisés) ; rappels d'agenda (sous-lot 20c : worker lyxal_calendar:calendar.reminders, avec crypto.application_key, la même que lyxal-server) ; JMAP en lecture, en recherche, en écriture et en envoi (sous-lots 12c à 12f : section [jmap], désactivée par défaut, même écoute et même nom permis que [dav], connexion, limites, corps et mesures communs dans src/web, mots de passe d'application au protocole jmap et à la permission d'un service inscrit au moins (sous-lot 20d), session, API, téléchargement en pièce jointe jamais exécutée et téléversement en flux, 4 à la fois par compte) ; réponse d'absence et scripts JMAP avec [sieve] (sous-lot 12g) ; notifications JMAP (sous-lot 12h : /jmap/eventsource/ et /jmap/ws/, src/jmap/{push, event_source, web_socket}, places streams_per_account, streams_per_person et streams_per_node, 16 ouvertures à la fois et Retry-After tiré au hasard, mémoire réservée par connexion et par message, Origin refusé, trames lues par l'hôte dans des bornes) ; contacts en lecture et en écriture (sous-lots 20g-2 et 20g-3 : [jmap] contacts, éteint par défaut, même session que le courrier, ouvert aussi à une personne sans boîte ; EventSource et WebSocket ne suivent que le courrier) ; agendas en lecture (sous-lot 20h-5 : [jmap] calendars, éteint par défaut, même session que le courrier) ; notifications application fermée (sous-lot 12i : [jmap] push, coupé par défaut, push_contact, push_hosts, worker lyxal_mail:mail.jmap_push) ; seul binaire qui lie les crates AGPL)
Console Web / Mobile
CLI
```

> ❌ **Aucune dépendance circulaire n'est tolérée.**

Un composant de niveau inférieur ne doit jamais dépendre d'un composant situé au-dessus de lui.

`lyxal_core` ne dépend donc d'aucun module métier.

---

# 🔤 7. Conventions de Nommage Strictes

| Élément                 | Format                             | Exemple                               |
| ----------------------- | ---------------------------------- | ------------------------------------- |
| **Tables**              | `snake_case` préfixé par le module | `booking_account`, `booking_schedule` |
| **Fonctions SurrealQL** | `fn::<module>_<action>`            | `fn::booking_create`                  |
| **Événements**          | `<module>.<entite>.<action>`       | `booking.created`                     |
| **Codes d'Erreurs**     | `<MODULE>_<DOMAINE>_<CAUSE>`       | `BOOKING_SLOT_ALREADY_TAKEN`          |

Les fonctions appartenant à `lyxal_core` suivent leurs conventions propres définies par le Core et ne doivent pas être renommées localement par les modules consommateurs.

---

# 🔄 8. Évolution, Migrations & Non-Rupture d'API

> [!NOTE]
> **Suspendu pendant le régime pré-production (§0).** Cette section décrit les règles applicables **après** la première mise en production.

Cycle de vie :

```text
V1 Architecture
      │
      ▼
V2 Sans breaking change
      │
      ▼
V3 Migration
      │
      ▼
V4 Dépréciation
```

On ne casse jamais une API existante.

Toute évolution de schéma passe par :

```text
schema/
   ↓
migration/
   ↓
runtime
```

Une fonction publique stable de `lyxal_core` suit la même règle de non-rupture.

---

# 🗺️ 9. Méthodologie Standard Lyxal OS en 3 Phases

```text
┌───────────────────────────┐
│     V1 — FONCTIONNEL      │
│ Tables + CRUD + Moteur    │
└─────────────┬─────────────┘
              │
              ▼
┌───────────────────────────┐
│   V2 — OBSERVABILITÉ      │
│ Stats + Dashboard + UI    │
└─────────────┬─────────────┘
              │
              ▼
┌───────────────────────────┐
│ V3 — ÉVÉNEMENTIEL & IA    │
│ Bus lyxal_event + IA      │
└───────────────────────────┘
```

### V1 — Fonctionnel

* Tables
* CRUD
* Fonctions SurrealQL
* Crate Rust
* `LyxalResult<T>`
* réutilisation de `lyxal_core`

### V2 — Observabilité & Console UI

* `error_statistics`
* dashboards UI
* métriques d'erreur par heure/module

### V3 — Événementiel & IA

```text
DEFINE EVENT
      ↓
event_outbox
      ↓
lyxal_event
      ↓
alertes / traitements / diagnostic IA
```
