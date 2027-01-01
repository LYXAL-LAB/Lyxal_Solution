# `lyxal_jmap`

Cœur de JMAP (RFC 8620, 8887 et 9749), commun au courrier, aux agendas et aux contacts : aucun de
leurs types, aucune table, aucun code d'erreur Lyxal. Licence `AGPL-3.0-only`
([`SOURCES.md`](SOURCES.md)), évolutions dans [`ROADMAP.md`](ROADMAP.md).

Services inscrits : le courrier (`lyxal_mail::jmap::MailJmap`), les contacts
(`lyxal_contacts::jmap::ContactsJmap`) et, en lecture, les agendas
(`lyxal_calendar::jmap::CalendarJmap`). L'hôte
[`lyxal-groupware`](../../apps/lyxal-groupware/README.md) porte HTTP, la connexion et les limites.

## Syntaxe

Sans base, réseau, moteur asynchrone ni horloge.

| Module | Contenu |
| :--- | :--- |
| `request`, `json` | enveloppe d'une requête et de sa réponse, bornes annoncées (`CoreLimits`), JSON borné |
| `pointer` | références aux réponses précédentes (`#ids`) et leur budget |
| `fields`, `types` | lecture des arguments, identifiants, dates |
| `method` | arguments et réponses de `/get`, `/changes`, `/set`, `/copy`, `/query`, `/queryChanges` et `Blob/copy` |
| `filter`, `patch` | filtre lu en forme postfixe, `PatchObject` |
| `session` | objet session, comptes, capacités du cœur, de WebSocket et de VAPID |
| `push`, `websocket` | `StateChange`, trames de la RFC 8887 |
| `subscription` | `PushSubscription/get` et `/set` : arguments, réponses, `PushVerification` |
| `error` | erreurs de requête, de méthode et d'objet |
| `state` (fonctionnalité `server`) | états d'un compte à plusieurs collections (carnets, agendas) |

Un argument inconnu ou mal formé est refusé, jamais ignoré : `Fields` exige que tout ait été lu.

| Borne | Valeur |
| :--- | :--- |
| Requête | 10 000 000 octets, 16 appels, 500 objets par `/get` ou `/set` |
| JSON | 32 niveaux, 200 000 valeurs, membre répété refusé |
| Références | 8 par appel ; 5 000 éléments, 20 000 valeurs et 512 Kio copiés |
| Pointeur | 32 segments |

## Mémoire (`memory`)

Budget du nœud, commun à tous ses protocoles : deux classes, un quart garanti à chacune, réservations
par pas de 64 Kio rendues à la libération. La somme réservée ne dépasse jamais le budget.

## Registre (`service`, fonctionnalité Cargo `server`)

Un module écrit un `JmapService` (capacités, méthodes, permission, ouverture des comptes) et un
`JmapScope` par compte (méthodes et contenus). `JmapServer` exécute les appels dans l'ordre, applique
les références et compte tout dans un même `Meter`. Une méthode dispose de 30 s. Un calcul fait hors de
la boucle asynchrone emporte sa mémoire (`Meter::blocking`, ou `split_off` et `join`) : abandonné, il la garde comptée
jusqu'à sa fin.

* **Comptes.** Un service ouvre le compte de la personne, un au plus, et ceux qui lui sont partagés.
  Le compte personnel est **un seul** pour le client : chaque service y ajoute ses capacités, sous
  l'identifiant du premier service inscrit qui en ouvre un. Le registre traduit `accountId` et `fromAccountId` ; un
  service ne connaît que le sien. Seul le compte personnel est proposé par défaut (`primaryAccounts`).
* **Isolation.** Un compte que la personne ne voit pas dans ce service répond `accountNotFound` sans
  interroger la base.
* **Capacités.** Un service où la personne n'a aucun compte n'apparaît pas dans son objet session.
* **Méthodes du cœur.** `Core/echo` est au registre. `Blob/copy` va au premier service qui la sert.
* **Écritures.** `Call::write` attend une écriture et en classe l'issue : conflit ou refus (rien n'est écrit), ou inconnue, qui
  arrête la méthode en échec partiel. `Call::blob` lit un contenu du même compte, chez n'importe quel service.
* **Contenus.** `JmapServer::download` demande le contenu, tour à tour, aux services de ce compte.
  La mémoire est rendue entre deux services, puis gardée jusqu'à la fin du flux.
* **Porte.** `JmapServer::permissions` donne à l'hôte les permissions des services : une au moins
  laisse entrer, chaque service contrôle ensuite la sienne.

## Essais

```bash
cargo test -p lyxal_jmap --features server
cd crates/lyxal_jmap && cargo +nightly fuzz run jmap_request   # puis jmap_reference, jmap_patch
```

Sans `server`, les essais du registre ne sont pas compilés.
