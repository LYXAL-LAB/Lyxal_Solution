# Feuille de route — crates du noyau technique à créer

Ordre de création des crates du noyau technique inscrits « à créer » dans
`.agents/AGENTS.md` §6. Les crates du noyau déjà en place (`lyxal_error`, `lyxal_surreal`,
`lyxal_crypto`, `lyxal_parsing`, `lyxal_outbound`, `lyxal_event`, `lyxal_runtime`, `lyxal_base`, `lyxal_auth`,
`lyxal_i18n`, `lyxal_storage`, `lyxal_secrets`, `lyxal_scheduler`, `lyxal_notification`,
`lyxal_infra`) ont leur propre `ROADMAP.md`. `lyxal_i18n` est livré
(langues, traductions, rendu, échange par fichier ; `lyxal_base` et `lyxal_notification` en
dépendent pour leurs textes) ; ses évolutions sont dans `crates/lyxal_i18n/ROADMAP.md`. La V1 de `lyxal_auth` est livrée (lots 1 à 6 :
socle, connexion, double facteur, bascule du catalogue et de l'ingestion, clôture avec audit et
revue OWASP ASVS niveau 2) ; ses évolutions sont dans `crates/lyxal_auth/ROADMAP.md`.

La V1 de `lyxal_storage` (rang 3) est livrée (lots 1 à 8 : socle SurrealQL, octets écrits et lus
en flux sur disque ou sur un service S3, routes d'envoi et de téléchargement, contrôle du
contenu, envoi reprenable, fichiers sources de l'ingestion, clôture avec audit) ; ses évolutions
sont dans `crates/lyxal_storage/ROADMAP.md`.

La V1 de `lyxal_secrets` (rang 4) est livrée (lots 1 à 6 : socle SurrealQL, chiffrement par
organisation sous une clé maîtresse propre, cycle de vie et rotation, accès temporaires et
approbations, routes HTTP et partage à usage unique, clôture avec audit et procédures) ; ses
évolutions sont dans `crates/lyxal_secrets/ROADMAP.md`.

La V1 de `lyxal_scheduler` (rang 5) est livrée (lots 1 à 5 : socle SurrealQL, calcul des dates en
Rust, moteur avec planificateur élu et exécuteurs hébergés par l'hôte, routes HTTP, clôture avec
audit et exploitation) ; ses évolutions sont dans `crates/lyxal_scheduler/ROADMAP.md`.

La V1 de `lyxal_notification` est livrée (lots 1 à 7 : e-mail, parcours à étapes sur
`lyxal_scheduler`, intégrations et retours des fournisseurs avec identifiants dans
`lyxal_secrets`, SMS, messageries d'équipe et adresse web, fil dans l'application en temps réel,
notifications push, clôture avec audit et exploitation) ; tous ses canaux sont en place et ses
évolutions sont dans `crates/lyxal_notification/ROADMAP.md`.

La V1 de `lyxal_infra` (pilotage de l'hébergeur par API, licence `MIT OR Apache-2.0`) est livrée
et hébergée par `lyxal-server` (lots 1a et 1b : SurrealQL complet, client HTTP et adaptateur
Scaleway, passe de réconciliation, vérification DNS, tâches du planificateur, sonde ; lot 2 : le
courrier y publie son DNS, MX, SPF, DMARC et clés DKIM déclarés par `lyxal_mail` ; lot 3 : DNS
inverse des adresses IP et inventaire des adresses, des serveurs et du blocage SMTP) ; restent
les essais réels sur le compte Scaleway du CTO, dans `crates/lyxal_infra/ROADMAP.md`.

Aucun crate ne démarre sans ordre du CTO et `implementation_plan.md` validé
(`.agents/AGENTS.md` §3). Les sources de chaque crate sont fixées par le CTO dans ce plan.
Un crate créé est retiré de ce document : son état est alors décrit par son `README.md`.

## Crates à créer : programme courrier, agendas et contacts

Six crates, inscrits dans `.agents/AGENTS.md` §6 après `lyxal_notification` ; l'hôte dédié
`apps/lyxal-groupware` est créé (lot 3, son état est décrit par son `README.md` ; lot 7a réalisé : rapports reçus, section `[reports]` ; sous-lot 7b réalisé : écoute `[mta_sts]`, `[outbound] mta_sts`, collecte TLS par `[reports] enabled` ; sous-lot 7c réalisé : `[reports] organization`, `contact`, `from`, tâche `mail.report_send`). Le programme (architecture, sources, 23 lots, décisions F1 à F5 et P1 à
P15 du CTO) est décrit par `implementation_plan.md` à la racine du dépôt ; chaque lot a son
propre plan, validé avant tout code. L'ordre de création est celui des lots :

| Rang | Élément | Créé par le lot | Complété par les lots | Dossier |
| :-: | :--- | :--- | :--- | :--- |
| 2 | `lyxal_mail` (créé aux lots 3 et 4 : contrat réseau, limites, budget mémoire ; modèle de données, dépôt et lecture chiffrés au repos, maintenance ; lot 5 réalisé : réception SMTP — DNS, SPF, DKIM, DMARC, session du port 25, chaîne de remise, liste de blocage ; lot 6 réalisé : envoi — file, envoi vers les MX, relais, route locale, dépôt authentifié 587 / 465, DKIM, avis produits et reçus, adresses de retour, rétrodiffusion, transfert d'alias, contrat public de dépôt ; lot 8 réalisé : IMAP — IMAP4rev2 et rev1 sur les ports 143 et 993, mots de passe d'application, dossiers et abonnements, lecture par plage du contenu chiffré, écritures par lots, `CONDSTORE`, `QRESYNC`, `IDLE` réveillé par une requête `LIVE` par nœud, recherche sur les métadonnées et, dans des bornes, dans le texte ; lot 7a réalisé : rapports DMARC et TLS reçus — adresses de rapport par domaine, `rua=` et `_smtp._tls` publiés, lecture, rangement sans dépôt en boîte, consultation par `mail.report.read`, purge ; sous-lot 7b réalisé : MTA-STS — politiques des destinataires appliquées à l'envoi (`enforce` sans repli en clair, `testing`), cache partagé, politique de nos domaines servie et publiée, résultats TLS de l'envoi comptés pour TLS-RPT ; sous-lot 7c réalisé : rapports DMARC agrégés et TLS-RPT émis — résultats DMARC de la réception comptés, travaux `mail_report_job`, rapports quotidiens remis par la file d'envoi (origine `report`) ou en HTTPS par `lyxal_outbound`, comptes purgés 7 jours après l'envoi ; sous-lots 7d à 7f réalisés : ARC, DANE à l'envoi, `REQUIRETLS` ; lot 9 réalisé : recherche plein texte, tri, fils, POP3 ; lot 10 réalisé : filtres Sieve, ManageSieve, réponse d'absence; lot 11 réalisé : anti-spam — règles, listes DNS désactivées par défaut, classifieur par organisation appris des gestes des utilisateurs, réputation et listes d'expéditeurs par compte, adresses pièges, quarantaine désactivée par défaut ; lot 12 réalisé : JMAP — lecture, recherche, écriture, envoi, absence et scripts, temps réel (EventSource, WebSocket), notifications application fermée, conformité) | 3 et 4 — socle courrier | 13 (administration) | [`crates/lyxal_mail`](../../crates/lyxal_mail/README.md) |
| 3 | `lyxal_mail_proto` (créé au lot 4 : lecture MIME par `mail-parser` ; lot 5 réalisé : syntaxe SMTP côté serveur ; lot 6 réalisé : client SMTP, `AUTH`, avis de non-remise écrits et lus ; lot 8 réalisé : syntaxe IMAP portée de Stalwart, SASL commun, texte d'un message pour la recherche ; lot 7a réalisé : lecture des rapports DMARC et TLS reçus, portée de Stalwart `smtp-report` ; sous-lot 7b réalisé : syntaxe des politiques MTA-STS ; sous-lot 7c réalisé : écriture des rapports DMARC et TLS émis, gzip, découverte TLS-RPT ; lot 11 réalisé : moteur d'analyse anti-spam et classifieur FTRL) | 4 — socle courrier | 7, 9, 10, 12 (syntaxes portées) | [`crates/lyxal_mail_proto`](../../crates/lyxal_mail_proto/README.md) |
| 4 | `lyxal_dav` (lot 14 réalisé : texte reçu gardé à l'octet près et modifié ligne par ligne, iCalendar lu et écrit, fuseaux, récurrences par fenêtre, vCard lu, converti et projeté, XML borné, conformité et fuzzing ; lot 15 réalisé : grammaire et moteur de WebDAV, écoute HTTPS et connexion dans `lyxal-groupware`, découverte par DNS) | 14 — formats agenda et contact | 16 (CalDAV) | [`crates/lyxal_dav`](../../crates/lyxal_dav/README.md) |
| 5 | `lyxal_calendar` (lots 16 et 17 réalisés : agendas et tâches en CalDAV, partage, temps occupé) | 18 — invitations | 20 (JMAP) | [`crates/lyxal_calendar`](../../crates/lyxal_calendar/README.md) |
| 7 | `lyxal_jmap` (cœur de JMAP commun : syntaxe, registre des services, réserve de mémoire) | 20d — déplacé de `lyxal_mail_proto` et de `lyxal_mail` | 20 (contacts et agendas) | [`crates/lyxal_jmap`](../../crates/lyxal_jmap/README.md) |

Avant eux : le lot 0 (cadre : sources figées, tri du code propriétaire de Stalwart, contrôle
des licences, mesures de SurrealDB, essai de deux hôtes sur une base) ; le lot 1 (mots de passe
d'application, dans `lyxal_auth`) ; le lot 2 (extensions de `lyxal_crypto`). Les lots 14 à 17 et
19 ne dépendent pas du courrier : le CTO peut les avancer après le lot 3 (décision P9). Les
lots 21 et 22 (durcissement, essais réels, clôture) portent sur les six crates.

**Ordre retenu le 2026-12-25** (échange avec le CTO : agendas et contacts obligatoires) : fin de
l'anti-spam (lot 11, réalisé), puis lots 14 à 19 (formats, WebDAV, agendas, partage,
planification, contacts), puis JMAP et administration (12, 13, 20), puis durcissement et essais
réels (21, 22). Le webmail reste nécessaire pour égaler les offres du marché ; il suit JMAP, sur son propre plan
(fonctions relevées dans `crates/lyxal_mail/ROADMAP.md`). Chaque plan exploite au maximum SurrealDB et
remplit la section « Possibilités SurrealDB évaluées » (requêtes en direct, plein texte, relations,
historique des changements pour la synchronisation, permissions, événements, index).

Depuis le lot 0, chaque dossier contient ses documents (`README.md`, `SOURCES.md`,
`ROADMAP.md`, et `RECHERCHE_SOURCES.md` pour `lyxal_mail` et `lyxal_calendar`). `lyxal_mail` est
membre du workspace depuis le lot 3 (squelette Rust, licence `AGPL-3.0-only`), `lyxal_mail_proto`
depuis le lot 4 (lecture MIME, licence `AGPL-3.0-only`) ; `lyxal_dav`
l'est depuis le sous-lot 14a (même licence) ; `lyxal_calendar` l'est
depuis le sous-lot 16b (même licence) ; `lyxal_contacts`
l'est depuis le lot 19 (même licence) ; `lyxal_jmap` l'est depuis le sous-lot 20d (même licence).

Règles propres à ce programme (décisions F4, F5, P2, P3) :

- chaque crate déclare `license = "AGPL-3.0-only"` dans son `Cargo.toml` et tient un
  `SOURCES.md` (élément porté, projet, commit, licence, fichier d'origine) ;
- aucun fichier ni extrait de Stalwart sous `LicenseRef-SEL` n'est utilisé
  (`scripts/sources/strip_sel.py`) ;
- aucun crate existant ne reçoit de code porté d'une source AGPL ou GPL, et `lyxal-server` ne
  lie aucun de ces crates : ils sont hébergés par `apps/lyxal-groupware`.

## Module à concevoir : gestion des noms de domaine

Module de gestion des noms de domaine (à concevoir, décision du CTO) : achat, renouvellement,
titulaire et contacts, transferts et délégation des domaines, distinct de `lyxal_infra` qui ne
gère que le contenu DNS des zones qu'on lui confie.

## Brique en cours : connecteurs vers les services extérieurs

Deux briques, plan validé par le CTO le 2026-11-30
([`crates/lyxal_connect/implementation_plan.md`](../../crates/lyxal_connect/implementation_plan.md),
PR 0 à 6). La PR 0 est faite : le client HTTP sortant commun
[`lyxal_outbound`](../../crates/lyxal_outbound/README.md) existe et `lyxal_notification` et
`lyxal_infra` l'utilisent. La PR 1 a créé [`lyxal_connect`](../../crates/lyxal_connect/README.md)
(SurrealQL complet sans interrogation, format des connecteurs en SurrealQL, contrôle sur liste
blanche, installation et publication à chaud, exécutant sans droits), la PR 2 l'autorisation OAuth
et les jetons dans `lyxal_secrets` avec l'hébergement par `lyxal-server`, la PR 3 l'exécution des
opérations, la recherche dans le catalogue et les connecteurs de la V1 (HTTP générique, Google,
Microsoft Graph, Slack, Stripe), la PR 4 les webhooks entrants (réception signée et dédoublonnée,
points d'arrivée, abonnements Google, Microsoft et Stripe, webhook générique, secrets détruits
aussitôt à la suppression), la PR 5 les déclencheurs par interrogation (abonnements, tâche
`connect.poll` à réservation sous bail, premier passage sans rien signaler, déduplication
déclarée, Gmail par `historyId` et Agenda Google par `syncToken`) et, sur décision du CTO, la
suppression chez le fournisseur des abonnements d'une connexion supprimée avant la révocation de
son jeton. Décision du CTO du 2026-12-01 : programme « catalogue complet » (services complets,
tous les connecteurs possibles), plan validé par le CTO le 2026-12-01
([`crates/lyxal_connect/implementation_plan.md`](../../crates/lyxal_connect/implementation_plan.md),
inventaire de 7 535 services dans
[`crates/lyxal_connect/CATALOGUE_INVENTAIRE.md`](../../crates/lyxal_connect/CATALOGUE_INVENTAIRE.md)) :
lot A (finir le socle : format à grande échelle avec opérations déclarées et installation à
l'activation, adresse d'un point d'arrivée réaffichée et rotation de son secret, compte de service
Google, Microsoft `client_credentials` par locataire, HTTP générique avec OAuth 2.0, interrogation
de Microsoft Graph, Stripe et Drive, reprise des suppressions chez le fournisseur, compteurs
d'utilisation), chaîne de génération depuis OpenAPI, lot B (Qonto, Pennylane, HubSpot, Brevo,
Notion, GitHub, Shopify, WhatsApp Business, Dropbox), complétion des connecteurs de la V1, puis
153 lots de ≈ 15 connecteurs classés par intérêt pour la France ; les essais réels (ancienne PR 6)
viennent en dernier, une fois tout le catalogue terminé. La PR A1 est faite : connecteurs en
paquets (`connector.json`, opérations déclarées en JSON par service, fonctions SurrealQL pour les
seuls cas particuliers), catalogue publié par la release et installation à l'activation,
publication à chaud d'un paquet, recherche par opération, connecteurs de la V1 convertis. Suite :
[`crates/lyxal_connect/ROADMAP.md`](../../crates/lyxal_connect/ROADMAP.md).
Préalable au module d'automatisation ci-dessous.

## Module à concevoir : automatisation (enchaînements entre services)

Module d'automatisation à la manière de n8n (à concevoir, décision du CTO) : enchaînements
déclenchés par un événement, une planification ou un appel, étapes et conditions, connecteurs
vers des services extérieurs branchés sur les comptes de chaque organisation. Il s'appuie sur la
brique de connecteurs (`lyxal_outbound`, `lyxal_connect`), sur `lyxal_event`, `lyxal_scheduler` et
`lyxal_secrets`. Étude
préalable des produits existants (n8n, Windmill, Temporal, Activepieces…) puis plan soumis au
CTO ; aucun code repris de n8n, dont la licence (« Sustainable Use License ») n'est pas libre.

## Audit à programmer : usage de SurrealDB dans les modules existants

Audit en lecture seule (décision du CTO, 2026-12-01 ; à lancer quand le CTO le décide, pas en
parallèle des grands chantiers) : pour chaque module existant, endroits où une fonction de
SurrealDB 3.3.4 (tables de relation, plein texte, index vectoriels, `LIVE`, `CHANGEFEED`,
séquences, vues calculées, champs calculés, événements, permissions) ferait mieux que le code
écrit, avec mesure à l'appui et rapport au CTO. Grille : section « Possibilités SurrealDB
évaluées » de la checklist (`.agents/rules/lyxal_standards_and_checklist.md` §13).

## À vérifier avant la première mise en production

- **Migrations rejouables** (décision du CTO, 2026-12-02) : `lyxal_runtime` rejoue une migration
  entière après un conflit de transaction ; une migration à plusieurs instructions sans
  `BEGIN` / `COMMIT` peut avoir validé ses premières instructions. Vrai en pré-production
  (`0001_initial.surql` en `DEFINE … OVERWRITE`) ; à garantir pour chaque migration incrémentale
  (une transaction par migration, ou instructions rejouables) quand le régime du §0 prend fin.

---

## Critère « créé », commun à ces crates

- [ ] structure canonique (`.agents/AGENTS.md` §4) : `manifest.toml`, `README.md`, `ROADMAP.md` ;
- [ ] entrées traitées par `lyxal_core` (§5.7.8), erreurs `<MODULE>_*` en master data ;
- [ ] banc SurrealQL (`scripts/ci/test_lyxal_modules.py`) : cas nominaux, erreurs, identités et
      permissions ; chaque fonction publique appelée ;
- [ ] code Rust, s'il existe, sans avertissement `clippy -D warnings` ;
- [ ] hébergé par `lyxal-server` (`build.rs`, `src/modules/`), installation et rejeu vérifiés — pour les
      crates du programme courrier, agendas et contacts : hébergé par `apps/lyxal-groupware`, licence
      `AGPL-3.0-only` déclarée, `SOURCES.md` à jour, exception nommée dans `deny.toml` ;
- [ ] inscrit sans la mention « à créer » dans `.agents/AGENTS.md` §6 et retiré de ce document.
