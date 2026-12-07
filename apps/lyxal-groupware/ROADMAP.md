# Feuille de route — `lyxal-groupware`

Évolutions à venir de l'hôte. L'état actuel est décrit dans le [`README.md`](README.md). Aucune
étape ne démarre sans ordre du CTO et plan validé (`.agents/AGENTS.md` §3). Le programme est
décrit par `implementation_plan.md` à la racine du dépôt.

| Étape | Thème | Plan ou lot |
| :--- | :--- | :--- |
| 5 | JMAP et découverte `/.well-known/…` sur le port HTTP | lot 12 |
| 6 | Certificats de `lyxal_secrets`, ACME, échéances, OCSP ; signal de rechargement immédiat si le besoin apparaît | lot 13 |
| 7 | DAV (agendas, contacts) ; séparation du port public et du port interne de santé | lot 15 |
| 8 | Durcissement, charge, essais réels (dont ceux de la réception SMTP : `crates/lyxal_mail/ROADMAP.md`) | lots 21, 22 |

## Points relevés au sous-lot 7f (REQUIRETLS)

* **Nom validé exigé** : sans `[outbound] dane` (et un résolveur local qui valide) ni MTA-STS
  chez le destinataire, un message `REQUIRETLS` ne part pas ; l'exploitant qui veut l'offrir
  active DANE. Essai réel vers un serveur qui annonce `REQUIRETLS` : lot 22.
* **Relais** : un relais sans `REQUIRETLS` retient ces messages (`4.7.30`) ; rien ne le signale
  hors des mesures `requiretls_recipients_held.unsupported`.

## Points relevés au sous-lot 7c (rapports émis)

* **`[reports]` identique sur tous les nœuds** : la tâche `mail.report_send` est réservée par
  n'importe quel nœud de l'hôte ; un nœud sans `[reports] enabled` ou sans DNS la rend
  `skipped: reports_disabled` et les rapports attendent le passage suivant.
* **Adresse `from`** : à déclarer à la main dans les expéditeurs des modules d'un domaine actif
  jusqu'aux routes d'administration (lot 13) ; une adresse absente fait refuser chaque dépôt
  (`MAIL_REPORT_SENDER_INVALID`).
* **Mesures** : la tâche rend des nombres ; une section `/metrics` des rapports émis viendra
  avec les mesures du lot 7.

## Points relevés au sous-lot 7b (MTA-STS, collecte TLS)

* **Certificats de `mta-sts.<domaine>`** : déclarés à la main dans `[[tls.certificates]]`
  jusqu'aux certificats automatiques (lot 13) ; un domaine non couvert n'est pas publié.
* **Succès d'un TLS réellement vérifié** vers un MX : non essayé (`WebPki` n'accepte que
  `webpki-roots`) ; seul le refus d'un certificat d'essai est essayé. Autorité d'essai (Q5) :
  demande de fusion à part sur `lyxal_crypto`.
* **Écoute `[mta_sts]`** : pas de listes ni de limites par réseau des écoutes du courrier
  (1 024 connexions au plus) ; à revoir avec le port HTTP public (lots 12 et 15).
* **Nouveau paramètre de `runtime::start`** (sockets de `[mta_sts]`) : décision d'exécution
  soumise au CTO (`crates/lyxal_mail/implementation_plan.md` §17.1, sous-lot 7b).

## Points relevés au sous-lot 7a (rapports reçus)

* **`[dns.publish] dmarc` sans `rua=` ni `ruf=`** : refusé au démarrage ; une politique DMARC par
  domaine (et l'adresse de rapport extérieure éventuelle) est au lot 13.
* **Bornes de `[reports]`** : valeurs par défaut de Stalwart ; à revoir avec les mesures du lot 7
  sur de vrais rapports (Gmail, Outlook.com).

## Points relevés au lot 10 (Sieve, ManageSieve)

* **Conformité ManageSieve en CI** : `scripts/conformance/managesieve.sh` (`sievelib` par pip,
  `sieve-connect` du système) reste hors CI ; entrée au lot 21 avec une image préparée.

## Points relevés au lot 2 de `lyxal_infra` (publication DNS du courrier)

* **`[dns.publish]` identique sur tous les nœuds** : la tâche `mail.dkim_provision` déclare les
  valeurs du nœud qui la réserve ; des valeurs différentes (un `smtp.hostname` par nœud sans
  `mx_hosts`) feraient alterner les déclarations. Un contrôle (empreinte des valeurs dans
  `runtime_node`, sonde « dégradé ») est à décider si l'hôte tourne sur plusieurs nœuds.
* **Réglages par domaine** (DMARC, SPF, MX) : lot 13 du courrier.

## Points relevés au lot 3

* **Offre du code source (AGPL, article 13)** : le moyen de proposer le source aux utilisateurs
  d'un service réseau modifié relève du CTO (décision F2) ; rien n'est codé.
* **Avant d'héberger des handlers d'événements** : un seul handler par type d'événement et par
  processus (`lyxal_event`). Tâches : depuis le lot 4, l'hôte exécute la tâche `handler`
  `mail.maintenance` (réservée par ses seuls nœuds) et ses exécuteurs servent aussi les tâches
  `function` et `event` de la file `default`, comme ceux de `lyxal-server` ; des files réservées
  à un hôte restent à décider si une charge l'exige (`crates/lyxal_runtime/ROADMAP.md`).
* **ALPN de SMTP et de la soumission** : aucun nom enregistré à l'IANA à notre connaissance
  (registre non relu au lot 3) ; aucun ALPN n'est annoncé sur ces écoutes. À revoir si un nom
  est enregistré.
* **Proxys de confiance du port HTTP** (`X-Forwarded-For`, `lyxal_host::net::client_ip`) : sans
  objet tant que les routes du port HTTP n'utilisent pas l'adresse du client ; à ajouter avec
  les routes du DAV et de JMAP (lot 15).
* **Limites partagées entre nœuds** : compteurs par réseau en mémoire et par nœud ; depuis le
  lot 5, seuls les bannissements sont partagés (liste de blocage de l'installation, décision
  S18) ; un modèle partagé des compteurs reste à décider au lot 21 selon les mesures.

## Points relevés au lot 5

* **Banc SMTP contre le vrai binaire** : le générateur Python prévu par le plan du lot 5 (§10.5)
  n'est pas écrit ; la charge est mesurée dans le processus (`crates/lyxal_mail/tests/it/
  smtp_load.rs`). À écrire avec le lot 21 (charge), avec un serveur DNS d'essai.
* **Mesures DNS** : `hickory-resolver` n'expose pas les succès de son cache ; `/metrics` compte
  les requêtes et les pannes seulement.
* **Sonde DNS** : interroge `smtp.hostname` (A) ; une absence est une réponse : seule une panne
  dégrade la santé.
* **Essai de supervision** : une écoute dont la boucle échoue est redémarrée par le runtime sur
  la même socket (sockets gardées hors du worker) ; aucun cas d'échec ne peut être provoqué de
  l'extérieur au lot 3, l'essai viendra avec le premier cas réel.
