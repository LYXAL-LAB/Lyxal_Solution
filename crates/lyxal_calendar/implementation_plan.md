# Lot 18 — Invitations

**Validé par le CTO le 2026-12-29 (délégation).** Règles d'ensemble :
[`PLAN_AGENDAS_CONTACTS.md`](../../docs/14-roadmap/PLAN_AGENDAS_CONTACTS.md) §12. Ce plan détaille le
sous-lot 18a ; 18b à 18e y seront détaillés, fonctions SurrealQL nommées, avant leur écriture.

| Sous-lot | Contenu | État |
| :-: | :--- | :-: |
| 18a | Moteur des invitations dans `lyxal_dav`, sans base ni réseau | écrit |
| 18b | Boîtes d'arrivée et de départ, invitations internes, `Schedule-Tag`, disponibilités par `POST`, heures de travail | à détailler |
| 18c | Invitations envoyées par courrier | à détailler |
| 18d | Invitations et réponses reçues par courrier | à détailler |
| 18e | Conformité RFC 6638, contre-propositions, logiciels simulés | à détailler |

## 18a — `lyxal_dav::itip`

### Contrat public (Rust)

| Élément | Rôle |
| :--- | :--- |
| `Scheduling { owner, zone, now, limits }` | Titulaire de l'agenda, fuseau, heure, bornes |
| `Scheduling::changes(old, new) -> Changes` | Messages à envoyer, texte à ranger, participants sans adresse |
| `Scheduling::receive(stored, message, sender) -> Applied` | Effet d'un message reçu : à ranger, déjà appliqué, dépassé |
| `Message`, `Method`, `Received`, `MAX_ATTENDEES`, `ItipError` | Types rendus ; `Debug` sans adresse ni texte |
| `Address::new` | Rendue publique : l'appelant donne les adresses du titulaire et l'expéditeur vérifié |

### Règles

1. **Un invité ne reçoit que ses occurrences.** Une occurrence où il n'est pas est retirée (`EXDATE`)
   de la série qu'il reçoit. Les invités qui ont les mêmes occurrences partagent un message.
2. **Annuler, c'est désinviter** : événement supprimé, marqué annulé ou rendu privé donnent le même
   message `CANCEL` ; supprimer ensuite l'événement annulé ne prévient plus personne.
3. **Répondre de nouveau** (RFC 6638 §3.2.8) : une heure, une durée, une occurrence ajoutée remettent
   les réponses à « à répondre », seulement sur le composant touché. Retirer des dates, raccourcir la
   série, changer un titre ne le font pas. `SEQUENCE` avance quand les dates changent.
4. **`significant`** distingue un changement de dates d'un changement de texte : 18c décidera d'un
   courrier selon lui.
5. **Texte réécrit mais équivalent** (ordre des lignes, durée au lieu de fin, UTC au lieu de Paris) :
   aucun message.
6. **L'invité** envoie sa réponse, date par date s'il le faut ; retirer une date de sa copie la
   refuse, supprimer sa copie refuse tout. Ses autres changements restent chez lui, sans refus.
7. **`SCHEDULE-AGENT=CLIENT` ou `NONE`** : le serveur se tait.
8. **Message reçu** : `REQUEST` et `CANCEL` de l'organisateur seul, `REPLY` d'un invité seul. Rappels,
   temps libre et couleur du titulaire gardés ; sa réponse aussi tant que les dates ne changent pas.
   Un message plus ancien que l'objet est écarté, un message rejoué ne change rien.
9. **Ordre des réponses** : l'heure de la dernière réponse appliquée est gardée sur la ligne de
   l'invité (`X-LYXAL-REPLIED`), jamais envoyée.
10. **Messages en retard** : désinviter avance `SEQUENCE`, pour qu'une nouvelle invitation passe ; une
    date annulée garde l'âge de son annulation (`X-LYXAL-REVOKED`) ; une réponse vaut tant que les
    dates n'ont pas changé depuis (`X-LYXAL-DATED`). Ces marques ne sont jamais envoyées.
11. Bornes : 200 invités, 16 Mio de messages par changement.

### Écarts choisis

* sabre ajoute à la liste celui qui répond sans être invité : refusé ici, une invitation transférée
  ne donne pas une place.
* Stalwart refuse à l'invité de modifier titre ou lieu : gardé chez lui, sans bruit.
* Réponse déléguée, `ADD`, `REFRESH`, `PUBLISH`, `COUNTER` : non pris ; contre-propositions en 18e.

### Fonctions Core et cryptographie

Aucune : ni SurrealQL ni primitive. Aucune dépendance nouvelle.

### Possibilités SurrealDB évaluées

Le 18a n'écrit rien en base : relations, plein texte, `LIVE`, `CHANGEFEED`, séquences, vues,
événements, accès et champs souples sont sans objet. À décider au 18b, mesures à l'appui : la boîte
d'arrivée en table ou en événements d'`event_outbox`, et `LIVE` pour prévenir un logiciel connecté.

### Preuves

`tests/itip.rs` (cas de sabre/vobject transposés, écarts commentés, échange complet entre deux
agendas), cible de fuzzing `itip` (texte rendu relisible, message rejoué sans effet).
