# Plan du lot 15 — socle WebDAV (`lyxal_dav`, `apps/lyxal-groupware`)

Suite du plan d'ensemble validé
([`PLAN_AGENDAS_CONTACTS.md`](../../docs/14-roadmap/PLAN_AGENDAS_CONTACTS.md), §2, §3.1, §4, §8 à §12,
décisions AG). Ce document le précise. **Ce qui s'en écarte est au §11 : HF1 à HF12, l'emplacement de la
connexion commune (§4.2) et le commit à part dans `lyxal_auth` sont validés par le CTO (délégation du
2026-12-26)**, comme HF13 à HF19 (§11.1) ; les décisions prises pendant 15c, au §11.2, aussi (HF20 à HF29, 2026-12-26, délégation).

| Sous-lot | Contenu | Où | État |
| :- | :--- | :--- | :--- |
| 15a | grammaire : en-têtes, corps des requêtes, réponses `207` et `DAV:error` | `lyxal_dav::webdav` | **réalisé** |
| 15b | écoute HTTPS `[dav]`, mot de passe, limites, `OPTIONS`, `/.well-known`, principal | **`apps/lyxal-groupware`** ; retouches de `lyxal_mail::net`, `lyxal_host` et `lyxal_auth` (HF1, HF2, HF4) | **réalisé** |
| 15c | moteur commun sur un trait `DavStore`, magasin d'essai en mémoire, magasin du site, client qui ne lit plus | `lyxal_dav::webdav::engine`, `apps/lyxal-groupware` | **réalisé** |
| 15d | SRV et TXT de découverte, essais litmus | `lyxal_mail` (SurrealQL), `apps/lyxal-groupware` | **réalisé** |

---

## 1. Existant réutilisé, aucun second mécanisme

| Besoin | Existe | Usage |
| :--- | :--- | :--- |
| Mots de passe d'application, protocole `dav` | `lyxal_auth::AppPasswordService`, `AppProtocol::Dav` | un seul service pour tout l'hôte |
| Mémoire des vérifications réussies pour HTTP Basic | **déjà dans ce service** : 10 000 entrées, clé dérivée du HMAC du mot de passe, de l'identifiant, du protocole et de l'adresse, session recontrôlée en base à chaque usage | HF1 |
| Refus traduits, client SurrealDB au nom de la personne, renouvellement du jeton | `apps/lyxal-groupware/src/login.rs` | partie commune extraite (§4.2) |
| Écoute HTTPS supervisée, PROXY, TLS, drain | `apps/lyxal-groupware/src/net/https.rs` | généralisée depuis celle de MTA-STS (§4.1) |
| Certificats rechargés à chaud | `TlsCertificateStore`, `ListenerTls` | tel quel |
| Service HTTP, délai d'écriture | `lyxal_host::http::serve_connection` | tel quel |
| Limites par réseau, connexions simultanées, blocage | `IpRateLimiter`, `ConnectionLimiter`, `BlockList` | tels quels |
| Limites par compte | `AccountLimits` (IMAP, POP3, ManageSieve) | déplacée et corrigée (HF2) |
| Budget de mémoire du nœud | `MemoryBudget`, `MemoryClass::Read` | tel quel |
| Publication DNS, type `SRV` | `fn::infra_records_declare` | HF9 |
| Lecture et écriture XML bornées | `lyxal_dav::xml` (lot 14d) | borne ajoutée (HF3) |

## 2. Fonctions Core

* **15a et 15c** : aucune. `lyxal_dav` n'a ni base ni SurrealQL.
* **15b** (HF4) : `fn::validation_fields_execute`, `fn::validation_record`,
  `fn::validation_integer`, `fn::validation_language_code`, à la place de
  `fn::validation_object_execute` dans `fn::auth_session_check`.
* **15d** : celles qu'emploie déjà `lyxal_mail` pour sa configuration DNS
  (`fn::validation_fields_execute`, `fn::validation_domain` ou son équivalent, vérifié au moment
  de l'écrire).
* **Manquantes** : aucune pour ce lot. `fn::validation_color` et `fn::validation_path_segment` (AG19)
  servent à partir du lot 16. Une adresse est une syntaxe de protocole : elle se lit en Rust
  (`ResourcePath`) ; le nom d'une ressource est recontrôlé par le Core quand il entre en base.

Aucune fonction SurrealQL publique nouvelle. Aucun besoin cryptographique : TLS par `lyxal_crypto`,
HMAC et BLAKE3 déjà dans `lyxal_auth`. La signature CMS d'un profil Apple n'existe pas et n'est pas
écrite (HF10).

## 3. 15a — grammaire (réalisé)

```rust
DavHeaders::read(headers, authority) -> Result<DavHeaders, DavRequestError>
    // depth, destination, overwrite, condition (If), if_match, if_none_match, prefer
DavHeaders::check_etags(exists, current, read) -> ETagOutcome   // Proceed | NotModified | Failed
IfHeader::states() ; IfHeader::holds(|ressource, état| bool) -> bool
ResourcePath::parse(chemin) ; ResourcePath::resolve(adresse, authority) ; Display
parse_propfind(corps, &DavLimits) -> PropertyQuery             // Names | All(include) | Named
parse_proppatch(corps, &DavLimits) -> Vec<PropertyChange>      // Set(XmlValue) | Remove(XmlName)
parse_mkcol(corps, &DavLimits) -> Vec<XmlValue>
parse_report(corps, &DavLimits) -> Report                      // 8 rapports, ou Unknown
DavLimits::memory_for(octets) -> usize                         // à réserver avant de lire
Multistatus::new ; response ; status ; pending ; take ; finish(sync_token)
DavCondition::document() -> String                             // corps d'un 403
```

* **Norme** : élément inconnu ignoré, ordre libre (RFC 4918 §17) ; élément obligatoire absent, répété
  ou contradictoire refusé (annexe A).
* **Rien d'ignoré sans le dire** : un `Depth`, un `If`, un `If-Match` ou un `Destination` illisible ou
  répété est refusé. L'ignorer ferait écrire sans la condition demandée.
* **Écrits aux lots suivants** : filtres CalDAV et CardDAV (16c, 19b), `MKCALENDAR` (16c),
  `free-busy-query` (17c).
* `Multistatus` écrit au fur et à mesure ; `take` retire un morceau. Un échec au milieu coupe la
  connexion, il ne termine jamais la réponse.

## 4. 15b — hôte (`apps/lyxal-groupware`, réalisé)

### 4.1. Écoute

`net/https.rs` : un seul worker (`lyxal_mail:mail.https`, `Required`), une ou plusieurs adresses liées
avant l'installation, et des **sites** choisis par le nom demandé (SNI et `Host` égaux) : la politique
MTA-STS, et DAV. C'est ce que demande AG15 : le même port 443 sert les deux. Le nom est contrôlé **à
chaque requête** : en HTTP/2, une connexion ouverte sous un nom n'en sert pas un autre. Nom inconnu ou
différent : `404`.

```toml
[dav]
enabled = false
bind = ["[::]:443"]           # la même adresse que [mta_sts] est permise : une seule écoute
redirect_bind = []            # HTTP clair (port 80), facultatif
host = "dav.exemple.fr"       # exigé ; seul nom accepté dans Host, Destination et les adresses complètes
proxy_networks = []
requests_per_minute_per_account = 600
concurrent_requests_per_account = 8
```

Réglage fautif : démarrage refusé, champ nommé (`GROUPWARE_CONFIGURATION_INVALID`). La clé
applicative devient obligatoire, comme pour IMAP. **HTTP clair** : `/.well-known/caldav` et `carddav`
répondent `301` vers `https://<host>/dav/` ; toute autre adresse `403`, sans `WWW-Authenticate`.

### 4.2. Connexion commune à tous les protocoles

`lyxal_mail::login` reste le contrat **du courrier** : il rend un `MailStore` et nomme des protocoles
de courrier. Le rendre commun ferait dépendre les agendas et les contacts du courrier, ou créerait un
crate pour trois types. **La partie commune est dans l'hôte**, seul à connaître
`lyxal_auth` et tous les protocoles.

```rust
// apps/lyxal-groupware/src/login.rs
AppLogins::open(attempt, permissions) -> Result<UserSession, LoginRefusal>   // un AppLogins par nœud
UserSession::session()   // organisation, identité, permissions
UserSession::client()    // SurrealDB au nom de la personne, ouvert au premier usage, renouvelé avant l'échéance
```

`GroupwareAuthenticator` (courrier) devient une enveloppe de ce type, sans changement pour SMTP,
IMAP, POP3 et ManageSieve ; DAV est l'autre. Traduction des refus et renouvellement écrits une fois.

### 4.3. Traitement d'une requête

1. TLS, adresse réelle du client, limites par réseau et de connexions, liste de blocage ;
2. `OPTIONS` : `200`, corps vide, `DAV`, `Allow`, sans mot de passe (HF6) ;
3. sans `Authorization` : `401` et `WWW-Authenticate: Basic realm="Lyxal", charset="UTF-8"` ;
4. mot de passe par `AppLogins::open`, protocole `dav`. **Mauvais mot de passe, compte inconnu,
   mauvais protocole, aucun droit, adresse verrouillée : même statut, mêmes en-têtes, même corps**
   (`401`). La raison ne va qu'aux mesures. Base ou clés en panne : `503`, `Retry-After` ;
5. limites du compte : `429`, `Retry-After` ;
6. mémoire : `Content-Length` au-delà de 1 Mio, `413`. Sinon le corps **et**
   `DavLimits::memory_for` sont réservés sur le budget du nœud **avant la lecture** ; sans longueur
   annoncée, la réservation du corps croît avec lui, puis celle de l'arbre est prise avant de le
   lire. Refusée : `503`, `Retry-After`. Une requête ordinaire (600 octets) réserve un granule de
   64 Kio, la plus grosse 21 Mio ;
7. lecture hors de la boucle asynchrone au-delà de 64 Kio, puis réponse du moteur. Une liste s'écrit
   quand la connexion demande la suite, par morceaux de 64 Kio : un client lent arrête la production.
   En HTTP/1.1, le délai d'écriture de 30 s coupe ; en HTTP/2, voir HF26.

Le corps est lu en 30 s au plus. `LOCK` et `UNLOCK` : `405`. `ACL` : `403`, corps non lu.

### 4.4. Adresses

`/dav/`, `/dav/<organisation>/principals/<identité>/` et les deux dossiers personnels (`calendars`,
`contacts`), vides tant qu'aucun service n'est inscrit. Une autre organisation, une autre personne ou
une adresse inconnue : `404`, comme une adresse inexistante. Les lots 16 et 19 inscrivent leur
service : `DavService { segment, permission, capabilities, home, store }`. Au moins une des permissions
inscrites est exigée à la connexion ; au lot 15, seuls les essais en inscrivent une. `store` ouvre le magasin
au premier besoin, avec la session SurrealDB de la personne ; `dav/site.rs` réunit ces magasins et les
adresses fixes en un seul, le seul que voie le moteur. Activer `[dav]`
avant le lot 16 est donc possible, mais refuse tout le monde : le journal le dit au démarrage.

### 4.5. Erreurs

| Code (`error.rs` et `error/groupware.surql`) | HTTP | Quand |
| :--- | :-: | :--- |
| `GROUPWARE_DAV_BAD_REQUEST` | 400 | `DavRequestError::{Xml, Grammar, Header}` ; `TooLarge(Properties, Expansion, Conditions)` |
| `GROUPWARE_DAV_UNAUTHORIZED` | 401 | toute connexion refusée |
| `GROUPWARE_DAV_RATE_LIMITED` | 429 | limite du compte ou du réseau |
| `GROUPWARE_DAV_TOO_LARGE` | 413 ; 403 et `number-of-matches-within-limits` | corps de plus de 1 Mio ; `TooLarge(Addresses)`, budget de calcul épuisé |
| `GROUPWARE_DAV_UNAVAILABLE` | 503 | mémoire, base ou clés indisponibles |

`DavRequestError::OtherServer` : `502` (RFC 4918 §9.8.5), sans code Lyxal. Le client ne reçoit que le
statut et la précondition standard. Journal et mesures : méthode, **modèle** de route, statut, durée,
taille ; jamais l'adresse, le nom, l'identifiant ni l'adresse IP. `lyxal_host::http` n'écrit plus que le
réseau du client, masqué ; le code est commun à `lyxal-server`.

## 5. 15c — moteur

Un moteur, un trait ; les agendas et les contacts n'écrivent que le magasin (`engine/store.rs`, le
contrat complet y est documenté) :

```rust
#[async_trait]
pub trait DavStore: Send + Sync {
    // Lectures, bornées en octets : le début de ce qui est demandé, une ressource au moins.
    async fn read(&self, paths, query, max_bytes) -> Result<Vec<Option<DavResource>>, DavFailure>;
    async fn content(&self, path) -> Result<Option<Content>, DavFailure>;
    async fn members(&self, collection, after, query, max_bytes) -> Result<MemberPage, DavFailure>;
    async fn changes(&self, collection, since, limit, query, max_bytes) -> Result<Option<SyncPage>, DavFailure>;
    fn searchable(&self) -> Vec<(XmlName, &'static str)>;
    async fn search(&self, search, query, limit) -> Result<Vec<DavResource>, DavFailure>;
    // Écritures : `expected` est recontrôlé dans la transaction.
    async fn put(…) ; delete(…) ; relocate(…) ; create_collection(…) ; update_properties(…);
}
```

* `DavResource` : sorte, `ETag`, date, taille, droits, propriétés propres au magasin. Le moteur
  calcule `resourcetype`, `supported-report-set`, `current-user-privilege-set`,
  `current-user-principal`, `sync-token`… et les règles R1 à R3, R5 à R11, R14, R20 à R22.
* **Droits** : le magasin rend un niveau, déjà décidé par SurrealQL ; le moteur l'écrit en privilèges.
  Il ne décide jamais. Collection invisible : `404`.
* **`If` sur une autre ressource** : la condition est évaluée au nom de la personne. Une ressource
  qu'elle ne voit pas se comporte comme une ressource absente : aucun état, donc condition fausse et
  `412`, même statut, même corps. Sinon une condition dirait si l'agenda d'un autre existe, ou si son
  `ETag` est deviné. Essai : ressource absente et ressource invisible, réponses comparées octet à octet.
* **Synchronisation** : jeton `https://<host>/ns/sync/<opaque>`, jamais interprété par le moteur ;
  refusé : `403` et `valid-sync-token` ; tronquée : `507` sur l'adresse demandée et nouveau jeton.
* **Écritures conditionnelles** : le moteur juge les conditions sur un état lu, puis donne cet état au
  magasin, qui le recontrôle **dans la transaction** d'écriture (`WriteRefusal::Changed`). Avec
  `If-Unmodified-Since`, cet état porte la date : une collection n'a pas d'`ETag`. Les
  contrôler seulement avant laisserait deux téléphones s'écraser l'un l'autre (HF21).
* `If-Unmodified-Since` est appliqué aux écritures, puisque la date est rendue.
* **Mémoire** : le moteur réserve une page (256 Kio, plus une ressource entière) avant de la lire, et
  la place d'une ressource avant de l'écrire, `&amp;` compris. Aucune liste n'est entière en mémoire.
  Une recherche de personnes tient dans une page ; au-delà, elle est refusée. Un objet rendu par `GET`
  garde sa réserve et la place du compte jusqu'à ce que la connexion ait tout pris (HF26).
* Magasin d'essai en mémoire (`tests/support/`), dans les essais seulement ; l'hôte et le fuzzing
  l'incluent par son chemin.
* **Pour les lots 16 et 19** : `changes` garde dans son jeton la borne haute de la première page, sinon
  une écriture faite pendant une réponse y serait rendue deux fois ; `Stored::etag` seulement si le
  texte rangé est le texte reçu (R14) ; rien d'invisible n'est rangé dans une collection où la
  personne peut écrire, ni jamais remplacé ou supprimé avec elle.

## 6. 15d — découverte

`_caldavs._tcp.<domaine>` et `_carddavs._tcp.<domaine>` : `SRV 0 1 443 <host>` et `TXT "path=/dav/"`,
publiés quand `[dav]` est actif **et** que le service correspondant est hébergé (donc aux lots 16 et
19) ; publication à la main sinon, valeurs écrites dans la documentation. Le service se déduit des
capacités inscrites (`calendar-access`, `addressbook`). Litmus lancé de
l'extérieur : suites `basic`, `copymove`, `props` et `http` contre le magasin d'essai, jamais `locks`
(AG18) : aucun échec (README de l'hôte, §4 duodecies).

## 7. Possibilités SurrealDB évaluées

Essais du 26 décembre 2026 : `surreal` 3.3.4, moteur en mémoire, module `lyxal_auth` installé en mode
strict, une connexion WebSocket, 200 à 400 appels, machine partagée. À remesurer au 15b sur le
trajet complet.

| Possibilité | Décision | Raison |
| :--- | :--- | :--- |
| **Session de la personne** (`authenticate` par jeton, `DEFINE ACCESS`, permissions par table et par champ) | **utilisée** | chaque requête DAV s'exécute sous les droits de la personne, recalculés par la base. 0,24 ms au milieu, 0,5 ms au 95ᵉ centile : inutile de garder des clients ouverts entre deux requêtes |
| **`LIVE SELECT`** pour apprendre une révocation | **non retenue** | elle marche, prévenue en 1 à 5 ms, sous la session système comme sous celle de la personne. Mais il en faut deux (la révocation est sur `auth_session`, les droits sur `auth_identity`), et **rien n'est rattrapé après une coupure** : une session révoquée à ce moment resterait ouverte. Il faudrait garder le contrôle direct ; il suffit à lui seul |
| **Contrôle direct** (`fn::auth_session_check`) à chaque requête | **utilisé** (HF1) | 15 ms aujourd'hui, 2,9 ms avec HF4 ; effet immédiat |
| **`LIVE SELECT`** pour prévenir un logiciel d'un changement | non retenue | aucun des logiciels lus n'attend sur une connexion ; WebDAV-Push est un brouillon (`ROADMAP.md`) |
| Tables de relation | sans objet ici ; retenues au lot 16 (AG5) | le socle n'a aucune table |
| `CHANGEFEED`, `DEFINE SEQUENCE` | non retenus (AG4) | essais du plan d'ensemble ; le moteur ne voit qu'un jeton opaque |
| Plein texte, `HNSW` | sans objet ici ; plein texte au lot 19 (AG8) | la recherche de personnes passe par le magasin |
| Vues, `COMPUTED`, index `COUNT` | sans objet ici ; lot 16 | aucune donnée |
| `DEFINE EVENT` | sans objet | le socle ne produit aucun événement |
| Transactions | **utilisées** par le contrat | condition et écriture dans la même transaction (§5) |
| Objets imbriqués, `FLEXIBLE` | lot 16 | propriétés inconnues (`XmlValue`) : une carte par ressource, à mesurer alors |

## 8. Limites

| Limite | Valeur | Où |
| :--- | -: | :--- |
| Corps XML | 1 Mio | 15a, hôte |
| Éléments ; attributs en tout | 20 000 ; 50 000 (HF3) | 15a |
| Mémoire d'un arbre, comptée avant la lecture | 48 fois le corps, 20 Mio au plus | 15a, hôte |
| Propriétés nommées par une requête | 256 (HF5), 32 Kio de noms (HF27) | 15a, 15c |
| Adresses d'une lecture groupée | 5 000 | 15a |
| Imbrication de `expand-property` | 4 | 15a |
| Conditions de `If` | 64 | 15a |
| Adresse d'une ressource | 4 Kio, reçue comme écrite (`%XX` compté), 16 segments | 15a |
| Personnes trouvées ; ressources lues par `expand-property` | 100 ; 1 000 | 15c |
| Requêtes par compte | 600 par minute, 8 à la fois | hôte |
| Page lue du magasin ; morceau de réponse | 256 Kio ; 64 Kio | 15c |
| Réponse longue que la connexion ne demande plus | 60 s | hôte |
| Lecture d'un corps | 30 s | hôte |

`Depth: infinity` sur `PROPFIND` : `403` et `propfind-finite-depth` hors d'un agenda, d'un carnet ou
d'un principal, où il équivaut à `1`. Un agenda ne contient pas de collection.

## 9. Comportements de logiciels : ce qui a été lu

| Fait | Source |
| :--- | :--- |
| Evolution écrit parfois `If-Match: \"…\"` | sabre/dav, `Server::checkPreconditions` et son essai |
| `Brief: t` et `Prefer: return-minimal` (ancienne forme) acceptés | sabre/dav, `Server::getHTTPPrefer` et `HTTPPreferParsingTest` |
| `sync-level` valant `infinity` | lu par sabre/dav (`SyncCollectionTest`) et RustiCal ; la norme dit `infinite` |
| Vieux logiciels : portée de la synchronisation dans `Depth` | RFC 6578, annexe A ; 133 requêtes `REPORT` à `Depth: 1` dans CalDAVTester |
| Jusqu'à 26 propriétés par requête dans CalDAVTester, environ 35 pour iOS | corpus ; plan d'ensemble §4.1 |
| **Non vérifié** : logiciel réel omettant `Depth` sur `PROPFIND` ; `If-Match` faible renvoyé après un répartiteur qui compresse ; logiciel qui attendrait `401` sur `OPTIONS` | requêtes réelles à enregistrer (P11) |

## 10. Essais

* **15a** : exemples des RFC 4918, 3253, 3744, 5689, 6578 et 8144 ; cas de sabre/dav transposés ;
  propriétés tirées au sort (adresses, en-têtes, réponse toujours relisible) ; requêtes du corpus
  CalDAVTester ; pires requêtes mesurées ; cible de fuzzing `webdav_request`.
* **15b**, contre une vraie base : réponses `401` comparées octet à octet pour les cinq refus ; mot de
  passe révoqué refusé à la requête suivante ; rien en HTTP clair ; budget rendu après chaque issue ;
  600 requêtes et 8 à la fois ; client lent ; arrêt pendant une réponse ; journal relu, sans adresse ni
  nom ; MTA-STS inchangé sur l'écoute partagée ; coût d'une requête au 95ᵉ centile, objectif 10 ms.
* **15c** : `ServerPreconditionsTest`, `ExpandPropertiesTest`, `PrincipalPropertySearchTest`,
  `ServerMKCOLTest` et essais de synchronisation de sabre/dav ; règles R1 à R22 du socle, une par
  essai ; synchronisation tirée au sort comparée à une copie complète.
* **15d** : déclaration DNS (`tests/*.test.surql`), litmus.

## 11. Écarts au plan d'ensemble, validés (délégation du CTO, 2026-12-26)

| N° | Écart | Raison et recommandation |
| :- | :--- | :--- |
| **HF1** | Pas de cache de 60 s propre à DAV (AG17) | `lyxal_auth` en a déjà un, fait pour HTTP Basic, et le recontrôle à chaque usage. Un second serait en double et retarderait une révocation d'une minute. **Recommandé : celui de `lyxal_auth`, révocation immédiate** |
| **HF2** | `AccountLimits` passe de `lyxal_mail::imap` à `lyxal_mail::net`, et garde le compte d'une fenêtre après la dernière connexion | aujourd'hui, le compteur est effacé quand la dernière connexion se ferme. Sans effet pour IMAP ; en HTTP, des requêtes à la suite ne seraient jamais limitées |
| **HF3** | XML : 20 000 éléments au lieu de 50 000, 50 000 attributs en tout, listes ajustées | **le plafond de 20 Mio annoncé au lot 14 était faux** : des éléments ne contenant qu'une espace en demandaient 32. Corrigé dans 15a ; pire requête trouvée : 13 Mio |
| **HF4** | `fn::auth_session_check` contrôle ses entrées par `fn::validation_fields_execute` | exigé par §5.7.8 pour une fonction appelée souvent ; 17 ms ramenées à 3 ms, pour toutes les routes de `lyxal-server` aussi. Même refus et même rapport : 605 entrées comparées. Commit à part du 15b |
| **HF5** | 256 propriétés par requête | multipliées par chaque membre d'une collection, 50 000 noms courts dans un petit corps demanderaient des millions de lignes. Dix fois le plus grand cas du corpus |
| **HF6** | `OPTIONS` répond sans mot de passe | comme Stalwart (`crates/http/src/request.rs`) ; sabre/dav demande le mot de passe. La réponse est la même partout sous `/dav/` et ne dit rien d'une adresse |
| **HF7** | `PROPFIND` sans `Depth` : traité comme `infinity` (RFC 4918 §9.1), donc `403` hors d'un agenda | sabre/dav et Stalwart répondent comme pour `1`, sans dire que le reste manque. À revoir si un logiciel réel l'omet : une ligne à changer |
| **HF8** | `ACL` : pas de grammaire écrite | la réponse est toujours `403` (§8 du plan d'ensemble) ; un lecteur ne servirait à rien |
| **HF9** | SRV et TXT déclarés par `lyxal_mail`, avec ses autres enregistrements, et non par les agendas et les contacts | la découverte part du domaine de l'adresse électronique, que seul `lyxal_mail` connaît, et les deux modules n'existent pas encore. L'hôte dit par configuration quels services il sert ; `lyxal_mail` ne connaît aucun des deux modules. Une installation sans courrier publie à la main |
| **HF10** | Aucun profil Apple au 15d | non signé, l'appareil l'affiche comme non vérifié ; la découverte par l'adresse suffit. À reprendre si la signature CMS entre un jour dans `lyxal_crypto` |
| **HF11** | Un `ETag` sans guillemets est refusé en `400` | sabre/dav répond `412` ; dans `If-None-Match`, il l'ignore et écrit. Le refus empêche dans les deux cas d'écraser une version non lue |
| **HF12** | Une adresse d'un `href` avec `?`, `#`, `..`, `//` ou `%2F` n'est jamais résolue | `404` pour une lecture groupée, `400` pour `Destination` et `If` |

### 11.1. Décisions prises pendant 15b, validées (délégation du CTO, 2026-12-26)

| N° | Décision | Raison |
| :- | :--- | :--- |
| **HF13** | Une connexion refusée ferme la connexion réseau | sans cela, une seule connexion essaierait des mots de passe sans fin ; ainsi, chaque essai compte dans les limites par réseau, comme en IMAP. Un premier `401`, sans mot de passe, ne ferme rien |
| **HF14** | L'écoute HTTPS, MTA-STS compris, passe sous les limites communes du nœud (listes, cadence, connexions par réseau, mémoire, `limits.max_connections`) | elle n'avait qu'un plafond de 1 024 connexions ; noté à revoir au lot 7. Le worker `mail.mta_sts` devient `mail.https` |
| **HF15** | Bornes des connexions HTTP exposées : en-têtes lus en 30 s, tampons de 64 Kio, 16 requêtes à la fois en HTTP/2, vérification toutes les 60 s | les réglages d'usine de `hyper` sont faits pour un réseau interne ; `lyxal-server` et le port de santé gardent les leurs |
| **HF16** | Corps non reçu en 30 s : `408`, sans code Lyxal | la connexion n'est plus lisible, aucun logiciel ne traite un corps |
| **HF17** | `OPTIONS` : `200` partout sous le nom DAV ; `/.well-known` redirige aussi en HTTPS | même réponse partout, donc rien d'appris ; la RFC 6764 demande la redirection |
| **HF18** | `User-Agent` (64 caractères) va au journal des connexions de la personne | elle reconnaît son appareil ; jamais au journal du serveur |
| **HF19** | `dav.host` ne commence pas par `mta-sts.` | ce préfixe est servi par la politique MTA-STS |

### 11.2. Décisions prises pendant 15c, validées par le CTO le 2026-12-26 (délégation)

| N° | Décision | Raison |
| :- | :--- | :--- |
| **HF20** | `DavStore` par `async-trait` et `Arc<dyn DavStore>`, erreur concrète `DavFailure` | l'hôte réunit des magasins de types différents ; `async-trait` est déjà dans l'arbre |
| **HF21** | Le moteur juge les conditions, le magasin recontrôle l'état lu ; trois essais, puis `412` | une seule lecture de `If`, écrite une fois ; aucune écriture sur un état périmé |
| **HF22** | Trois niveaux de droits : disponibilités, lecture, écriture. « Répondre » vaut lecture, « gérer » et propriétaire valent écriture | ce que la RFC 3744 exprime utilement ; à revoir au lot 17 (partage) |
| **HF23** | Statuts : ressource absente avant ses conditions (`404`, pas `412`) ; `PUT` sur une collection `405` ; `HEAD` d'une collection `200` ; rapport non offert `403` et `supported-report` | RFC 9110 §13.2.1 ; sabre/dav répond `412`, `409`, `200` et `415`. Il note que refuser `HEAD` casse des logiciels |
| **HF24** | `expand-property` et `principal-match` à `Depth: 0` seulement ; `acl-principal-prop-set` refusé (`need-privileges`, `read-acl`) | la liste des droits ne se lit pas ; aucun logiciel lu ne demande une autre portée |
| **HF25** | Toute propriété de `DAV:` sauf `displayname` est protégée | aucune autre n'a de sens rangée telle quelle ; les propriétés des autres espaces le sont (R22) |
| **HF26** | Une réponse longue dont la connexion ne demande plus la suite en 60 s est abandonnée (mémoire et place du compte rendues), et la connexion se ferme : 30 s pour ses autres réponses | hyper n'interroge plus le corps quand la fenêtre HTTP/2 est fermée, et ne sait pas couper une seule requête de l'extérieur. Un client doit donc lire environ 128 Kio par minute (un morceau, et la fenêtre HTTP/2 qui se rouvre par moitiés) : essayé à 2 Kio par seconde |
| **HF27** | 32 Kio de noms de propriétés par requête | chaque nom inconnu est réécrit pour **chaque** membre : 1 Mio de noms sur 10 000 objets ferait 10 Gio |
| **HF28** | Le jeton est `https://<host>/ns/sync/…` et non `urn:lyxal:dav:…` (plan d'ensemble §6.4) | déjà écrit au §5 ; les deux contiennent le `:` qu'attendent des logiciels |
| **HF29** | HF4 étendu à trois fonctions de `lyxal_auth` (mot de passe d'application : vérification, renouvellement, échec noté) | validé dans son principe ; 949 entrées, aucune différence avec l'ancienne version ; vérification au 50ᵉ centile 45 → 24 ms |

**Limite** : l'annuaire de l'organisation n'est pas servi. `principal-property-search` est essayé dans le
moteur, mais l'hôte ne trouve personne ; à reprendre avec le partage (lot 17).

## 12. Contrôle de la checklist §13

* [x] Responsabilité, dépendances : `lyxal_dav` sans crate Lyxal ; aucun cycle ; `lyxal_contacts` ne
  dépendra pas de `lyxal_mail` (§4.2).
* [x] Core vérifié (§2) ; aucune validation locale en SurrealQL.
* [x] Aucun `panic!`, aucune erreur tue, aucun texte dans les `Debug` ni les erreurs (essayé).
* [x] Aucun appel sortant, aucune primitive cryptographique nouvelle.
* [x] Codes préfixés, master data prévue (§4.5).
* [x] Zéro dette : `mta_sts.rs` et `AccountLimits` déplacés, pas doublés ; plan supprimé à la fin du lot.
* [x] Validation du CTO : HF1 à HF12, emplacement de la connexion commune, commit à part dans
  `lyxal_auth` (délégation, 2026-12-26).
* [x] Validation du CTO : HF13 à HF29, le 2026-12-26 (délégation).
