# Plan de préparation des essais réels — comptes et moyens à créer

Ce document s'adresse à la personne qui prépare les comptes d'essai de Lyxal OS (l'apprenti du
CTO), avec l'aide de Claude de son côté. Il dit **quoi créer, dans quel ordre, et comment ranger
les accès**. Aucune connaissance technique n'est nécessaire. Les essais eux-mêmes seront faits
ensuite par Claude, sur ordre du CTO.

**Départ prévu : fin décembre 2026 ou début janvier 2027**, après un rendez-vous avec le CTO (§3.1). La fiche se suffit
ensuite à elle-même : mots expliqués (§3.2), deux exemples complets (§3.3 et §3.4), données à copier
(§3.5) et réponses aux blocages (§3.6).

Une ligne faite est cochée dans le tableau de suivi (§9). Prix, durées et pages d'inscription
relevés le **25 décembre 2026** : ils peuvent changer, l'écran du service a toujours raison.

---

## Mode d'emploi en une page

**Ce qu'il y a à faire.** Lyxal sait parler à 121 services extérieurs (les « connecteurs »). Pour
vérifier que tout marche en vrai, il faut un compte d'essai chez chacun. 22 n'en demandent pas.

**L'ordre.**

1. Lire les règles de sécurité (§2), faire le **rendez-vous de départ** avec le CTO (§3.1), puis donner
   à Claude la **phrase de départ** (§3).
2. **Vague 0** (§4) : coffre à mots de passe, adresse d'essai, domaine, serveur. Tout le reste en dépend.
3. **Le même jour, envoyer les demandes ✉️** de la vague F (accord du CTO donné le 25 décembre 2026) :
   les réponses dépendent des éditeurs, donc on les lance tôt.
4. **Vague 1** (courrier) et **vague 2** (notifications).
5. **Vagues B, C, puis D** (§7), dans l'ordre des lignes : les plus utiles sont en haut.
6. **Vague E** ⏳ : ne rien ouvrir avant l'ordre du CTO, sinon l'essai expire trop tôt.
7. À la fin de chaque vague, remplir le suivi et prévenir le CTO.

La **vague A** n'est pas pour l'apprenti : Claude la teste seul.

**Pour chaque compte, toujours les mêmes gestes :** s'inscrire avec l'adresse d'essai → activer
la double authentification → ranger tout de suite les accès dans le coffre → mettre les données
fictives → cocher le suivi.

**Combien de temps ?** Nous n'avons pas de mesure, donc pas de promesse. Délais connus : validation
du portail Qonto environ 48 h, dossier Fintecture 48 h ouvrées. Les autres délais sont inconnus.

**Bloqué ?** Demander d'abord à Claude (sans montrer d'écran qui contient une clé). Si le service
demande une carte bancaire, un justificatif ou un contrat : **s'arrêter**, noter la ligne
« bloqué » avec la raison dans le suivi, et passer à la suivante.

**Demander l'accord du CTO avant** : tout paiement ou carte bancaire (💶, sauf le domaine 0.4, le
serveur 0.5 et le stockage 0.8, déjà acceptés), tout essai limité dans le temps (⏳), tout branchement
sur une ligne 🛑, tout document officiel (Kbis, pièce
d'identité, RIB), et toute condition d'usage à signer au nom de l'entreprise.

| Signe | Sens |
| :-: | :--- |
| 💶 | coûte ou peut coûter de l'argent |
| ⏳ | essai limité dans le temps : seulement sur ordre |
| ✉️ | accès à demander à l'éditeur : **à envoyer**, sans rien signer ni payer |
| 🛑 | notre connecteur ne parle qu'au **vrai** service : ne rien brancher sans accord du CTO |
| ✔ date | la page a répondu ce jour-là |
| ◐ date | la page refuse les robots ou n'a pas répondu : à ouvrir soi-même au navigateur |
| à vérifier | non confirmé : regarder à l'écran, ne pas supposer |

**Où on en est, en nombre de connecteurs**

| Vague | Pour qui | Connecteurs |
| :--- | :--- | :-: |
| A — rien à créer | Claude seul | 22 |
| B — compte gratuit, simple clé | apprenti | 28 |
| C — compte gratuit, application à déclarer | apprenti | 20 |
| D — bac à sable ou compte développeur | apprenti | 15 |
| E — essai limité ⏳ | apprenti, sur ordre | 20 |
| F — payant ou accès à demander 💶 ✉️ | apprenti pour les demandes, CTO pour le reste | 16 |
| **Total** | | **121** |

---

## 1. Pourquoi ces essais

Tout Lyxal OS a été vérifié par des tests automatiques, mais **contre des imitations** des
services extérieurs (faux Gmail, faux Google, faux Stripe…). Il faut maintenant vérifier avec les
vrais services que tout fonctionne : envoyer un vrai courrier qui arrive chez Gmail sans tomber en
indésirables, connecter un vrai compte Google, recevoir une vraie alerte de Stripe, etc.

Pour cela il faut des **comptes d'essai** chez chaque service. C'est l'objet de ce plan.

---

## 2. Les règles de sécurité (à lire avant tout)

1. **Uniquement des comptes d'essai.** Jamais les comptes de l'entreprise qui contiennent de
   vraies données (clients, banque, compta). Quand un service a un « bac à sable », un « mode
   test » ou un « compte développeur », on prend celui-là.
2. **Une adresse dédiée.** Tous les comptes sont ouverts avec la même adresse de courrier créée
   pour l'occasion (étape 0.2), pas avec une adresse personnelle.
3. **Un gestionnaire de mots de passe partagé avec le CTO** (étape 0.1). Chaque mot de passe,
   code de secours et clé d'accès y est rangé **dès sa création**.
4. **Jamais de mot de passe ni de clé** :
   * dans un courrier, un SMS, WhatsApp ou une messagerie ;
   * dans une conversation avec Claude (ni celle de l'apprenti, ni celle du CTO) ;
   * dans un fichier Word, Excel, une note ou une capture d'écran ;
   * dans le dépôt Git du projet.

   Quand Claude aura besoin d'une clé pour un essai, **un formulaire sécurisé s'affichera** dans
   l'application Claude : c'est là, et seulement là, qu'elle sera saisie.
5. **Double authentification (2FA) partout** où c'est proposé, avec l'application
   d'authentification du gestionnaire de mots de passe ou de son téléphone ; codes de secours
   rangés dans le gestionnaire.
6. **Rien de payant sans accord du CTO** (domaine, serveur et stockage : déjà acceptés). Les lignes marquées 💶 coûtent de l'argent ou
   démarrent un essai gratuit limité dans le temps : demander d'abord.
7. **Essais limités dans le temps** (marqués ⏳) : ne pas les démarrer maintenant, ils
   expireraient avant les essais. Les créer seulement quand le CTO le dit.
8. **Pas de données personnelles réelles** dans les comptes d'essai : noms, adresses et
   numéros fictifs, sauf le numéro de téléphone de l'entreprise demandé par certains services.
9. **Les actions à risque seulement dans un compte d'essai.** Payer, envoyer un message, supprimer :
   jamais ailleurs. Les seuls destinataires permis sont **nos propres** boîtes et téléphones d'essai,
   jamais un client, un ami ou une adresse inventée (elle peut appartenir à quelqu'un).
10. **Clé de test, pas clé réelle.** Si un service propose « Test / Sandbox » et « Live /
    Production », on prend le premier. Seule exception : une ligne de ce plan qui le dit.
11. **Une clé montrée par erreur est une clé perdue** : la supprimer chez le service, en créer une
    autre, prévenir le CTO.
12. **Un seul compte par service.** Avant de s'inscrire, chercher le nom dans le coffre.

---

## 3. Ce que Claude (côté apprenti) peut faire et ne pas faire

Claude peut **guider pas à pas** : trouver la bonne page d'inscription, expliquer un écran,
dire quelle case cocher, relire le tableau de suivi.

Claude ne doit **jamais recevoir** un mot de passe, une clé, un code reçu par SMS ou une capture
d'écran qui en montre un. Si un écran affiche une clé, on la copie directement dans le
gestionnaire de mots de passe.

**Phrase de départ à donner à Claude :**

> *« Je prépare les comptes d'essai de Lyxal OS en suivant la fiche PLAN_ESSAIS_REELS.md, que je te
> joins. Je ne suis pas spécialiste : guide-moi une ligne à la fois, avec des mots simples, en
> commençant par la première ligne non cochée du suivi, et dis-moi exactement où cliquer. Ne me
> demande jamais un mot de passe, une clé, un code reçu ou une capture qui en montre. Avant toute
> ligne 💶, ⏳ ou 🛑, arrête-moi et rappelle-moi de demander l'accord du CTO. Si l'écran ne
> correspond pas à la fiche, dis-le au lieu de deviner. À la fin de chaque ligne, dis-moi quoi
> ranger dans le coffre, sous quel nom, et quoi cocher dans le suivi. »*

**Comment nommer dans le coffre** : `Lyxal essais — <service> — <nom affiché par le service>`, par
exemple `Lyxal essais — Stripe — Clé secrète (test)`. Noter aussi la région, le sous-domaine ou le
numéro de compte quand la ligne le demande : ce ne sont pas des secrets, mais il les faut.

### 3.1 Le rendez-vous de départ avec le CTO

À faire **ensemble, en une fois**, le premier jour. Après ce rendez-vous, tout le reste se fait seul.

| ☐ | Ce que le CTO apporte ou fait | Pourquoi |
| :-: | :--- | :--- |
| ☐ | Ouvrir son propre compte Bitwarden, puis accepter l'invitation au coffre partagé (0.1) | le coffre est à deux |
| ☐ | Choisir le **téléphone** qui recevra les codes par SMS | beaucoup de services envoient un code à l'inscription |
| ☐ | Entrer **lui-même** le moyen de paiement chez Scaleway et y prouver son identité (0.3) | domaine et serveur, déjà acceptés |
| ☐ | Choisir le nom du domaine d'essai (0.4) | il ne se change plus ensuite |
| ☐ | Donner l'**adresse de courrier de l'entreprise** d'où partiront les demandes ✉️ | un éditeur répond mal à une adresse Gmail |
| ☐ | Ranger dans le coffre la note « Identité de l'entreprise » : raison sociale, SIRET, adresse, site, nom et fonction du signataire | les formulaires la demandent ; ne jamais l'inventer |
| ☐ | Dire quels appareils sont disponibles : Android, iPhone, Mac, PC | courrier (1.4) et notifications (2.13) |
| ☐ | Lire les conditions de Spamhaus (1.6) et répondre pour Apple (2.12) | ces deux lignes attendent son accord |
| ☐ | Convenir de la façon de se joindre et du compte rendu (§3.6) | éviter de rester bloqué |

**Déjà décidé par le CTO le 25 décembre 2026** : le domaine et le serveur sont acceptés, et **toutes les
demandes d'accès ✉️ sont à envoyer**. Restent soumis à son accord, ligne par ligne : signer un contrat,
payer autre chose, envoyer un document officiel, brancher un vrai compte 🛑.

### 3.2 Les mots à connaître

| Mot | En clair |
| :--- | :--- |
| **API** | la porte par laquelle un logiciel parle à un autre logiciel |
| **Connecteur** | la pièce de Lyxal qui utilise cette porte pour un service précis |
| **Clé d'API, jeton, token** | un long mot de passe réservé à un logiciel. Souvent affiché **une seule fois** |
| **Application, app, intégration, client OAuth** | une fiche qui présente Lyxal au service. Elle donne un identifiant et un secret |
| **Identifiant client (Client ID)** | le nom de cette fiche. Il n'est pas secret, mais on le range avec le reste |
| **Secret client (Client Secret)** | son mot de passe |
| **Adresse de retour (Redirect URI, Callback URL)** | l'adresse de Lyxal où le service renvoie après l'écran « Autoriser » |
| **Droits, portées, scopes, permissions** | ce que la clé a le droit de faire |
| **Webhook** | une alerte que le service envoie tout seul à Lyxal |
| **Bac à sable, sandbox, mode test** | une copie du service avec de fausses données : c'est là qu'on travaille |
| **Production, live** | le vrai service : on n'y va pas, sauf si la ligne le dit |
| **2FA, double authentification** | un code demandé en plus du mot de passe |
| **Codes de secours** | la liste qui permet d'entrer si le téléphone est perdu |
| **Domaine, DNS, DNSSEC** | un nom sur Internet, l'annuaire qui dit où il mène, et la signature de cet annuaire |

### 3.3 Exemple complet : une ligne avec une simple clé

L'ordre est toujours le même. Exemple avec la ligne B16 (Tally) :

1. **Lire toute la ligne** du tableau, de gauche à droite, avant de cliquer.
2. **Chercher « Tally » dans le coffre.** S'il y est déjà, ne pas créer un deuxième compte.
3. Dans Bitwarden, créer une fiche `Lyxal essais — Tally` : l'adresse d'essai comme identifiant, et un
   mot de passe **généré par Bitwarden**. Enregistrer **avant** de s'inscrire.
4. Cliquer sur le lien de la ligne et s'inscrire avec ces deux valeurs. Ouvrir le courrier de
   confirmation dans la boîte d'essai et cliquer dessus.
5. Refuser les offres payantes et les publicités. Choisir l'offre gratuite.
6. Activer la double authentification si le service la propose ; ranger les codes de secours.
7. Trouver la page des clés. Elle s'appelle souvent « API », « Développeurs », « Intégrations » ou
   « Jetons », dans les réglages. Si elle ne se trouve pas, demander à Claude.
8. Créer la clé, la nommer `lyxal-essais`, cocher **seulement** les droits de la colonne « Droits ».
9. **Copier la clé directement dans le coffre**, sous le nom exact de la colonne « À ranger ». Relire
   le début et la fin pour vérifier que la copie est entière. Alors seulement, fermer la page.
10. Mettre les données fictives demandées (§3.5).
11. Cocher la ligne dans le suivi (§9) et passer à la suivante.

### 3.4 Exemple complet : une ligne avec une application

Mêmes étapes 1 à 6, puis (exemple avec la ligne C5, Notion) :

1. Ouvrir la page des applications indiquée dans la ligne et créer une application `Lyxal essais`.
2. Type ou usage : **privée**, **interne** ou **brouillon**. Ne jamais cliquer sur « Publier » ni sur
   « Soumettre à validation ».
3. Adresse de retour : celle du §4, sans espace et sans barre oblique à la fin. Si le serveur n'est pas
   prêt, mettre l'adresse `localhost` du §4 et noter « adresse de retour à changer » dans le suivi.
4. Logo, site, politique de confidentialité : laisser vide. Si c'est **obligatoire**, s'arrêter, noter
   « bloqué : page demandée » et passer à la suite.
5. Cocher seulement les droits de la ligne.
6. Copier **l'identifiant et le secret** dans la même fiche du coffre, chacun sous son nom.
7. Ne pas chercher à « se connecter » à Lyxal : cette étape se fait plus tard, avec Claude côté projet.

### 3.5 Les données fictives, prêtes à copier

Toujours les mêmes partout : on les reconnaît, et on peut les effacer sans crainte.

| Donnée | Valeur à utiliser |
| :--- | :--- |
| Personne 1 | Camille Exemple — `camille@example.com` — 06 39 98 00 01 |
| Personne 2 | Noa Exemple — `noa@example.com` — 06 39 98 00 02 |
| Personne 3 | Sacha Exemple — `sacha@example.com` — 06 39 98 00 03 |
| Entreprise cliente | Atelier Exemple — `contact@example.com` — 01 99 00 00 01 |
| Adresse | 1 rue de l'Essai, 75001 Paris |
| Produits | Chaise Essai 10 € ; Table Essai 20 € ; Lampe Essai 30 € |
| Rendez-vous | « Essai Lyxal 1 » et « Essai Lyxal 2 », la semaine suivante, 30 minutes |
| Tâche, carte, note | « Essai Lyxal 1 », « Essai Lyxal 2 », « Essai Lyxal 3 » |
| Personne qui doit **vraiment** recevoir un message | la boîte d'essai avec un ajout : `<nom de la boîte>+camille@gmail.com` arrive dans la même boîte |
| Carte bancaire de test | seulement sur Stripe **en mode test** : `4242 4242 4242 4242`, date future, 3 chiffres au choix |

* Les adresses en `example.com` n'appartiennent à personne : aucun courrier n'arrivera chez quelqu'un.
* Les numéros en `06 39 98` et `01 99 00` sont réservés à la fiction par l'Arcep : personne ne décrochera.
* **Ne jamais inventer** un SIRET, un IBAN, un numéro de TVA ou de sécurité sociale : un numéro au
  hasard peut être celui de quelqu'un. Si un champ de ce type est obligatoire, s'arrêter et demander.

### 3.6 Quand ça ne se passe pas comme prévu

| Ce qui arrive | Quoi faire |
| :--- | :--- |
| Le service refuse une adresse Gmail | noter « bloqué : adresse professionnelle exigée » et passer à la suite ; le CTO dira quelle adresse prendre |
| Une carte bancaire est demandée | s'arrêter, ne rien entrer, noter « bloqué : carte demandée » |
| Un essai gratuit démarre tout seul | noter la date de fin dans le suivi, chercher « rester en gratuit » ; ne rien payer |
| Le nom de l'entreprise est demandé | prendre la note « Identité de l'entreprise » du coffre, sans rien inventer |
| Un Kbis, un RIB ou une pièce d'identité est demandé | s'arrêter et demander au CTO |
| Un commercial appelle ou écrit | répondre : *« Merci, nous faisons des essais techniques. Je transmets à mon responsable. »* Ne prendre aucun engagement |
| Le code par SMS n'arrive pas | attendre 5 minutes, redemander **une** fois, puis passer à la suite |
| Le compte est bloqué ou « en vérification » | ne pas en créer un autre ; noter la date et attendre |
| La clé a disparu avant d'être copiée | la supprimer chez le service et en créer une nouvelle |
| La clé a été collée au mauvais endroit | même chose, et prévenir le CTO |
| L'écran ne ressemble pas à la fiche | décrire l'écran à Claude avec des mots, **sans capture montrant une clé** ; l'écran a raison |
| Le service n'existe qu'en anglais | utiliser la traduction du navigateur, **sauf** sur la page qui affiche une clé |
| Le lien ne marche plus | chercher le nom du service, vérifier l'adresse du site officiel, noter le nouveau lien en remarque |
| Une ligne prend plus de 30 minutes | la noter « à reprendre » et passer à la suivante |

**Compte rendu à envoyer au CTO en fin de journée** (jamais de mot de passe ni de clé) :

> *Lignes finies : … — Lignes bloquées et pourquoi : … — Demandes ✉️ envoyées : … — Réponses reçues : … —
> J'ai besoin de ton accord pour : … — Demain je fais : …*

**Une ligne est finie quand** le compte s'ouvre, la 2FA est active si elle existe, tout ce que demande la
colonne « À ranger » est dans le coffre, les données fictives sont en place, et le suivi est coché.

---

## 4. Vague 0 — Les fondations (à faire en premier)

| N° | Quoi | Détail | Coût |
| :-: | :--- | :--- | :--- |
| 0.1 | **Gestionnaire de mots de passe partagé** | [Bitwarden](https://bitwarden.com/pricing/) (organisation gratuite à 2 personnes) ou 1Password. Créer un coffre « Lyxal — essais » partagé entre le CTO et l'apprenti. | gratuit (Bitwarden) |
| 0.2 | **Adresse de courrier dédiée aux essais** | Un compte Gmail, par exemple `lyxal.essais…@gmail.com` (le nom exact est libre). Elle sert à ouvrir tous les autres comptes et compte aussi comme « boîte d'essai Gmail » (§5). | gratuit |
| 0.3 | **Compte Scaleway** | Notre hébergeur ([inscription](https://account.scaleway.com/register)). Créer une **organisation** et un **projet** nommé `lyxal-essais`. Vérifier l'identité du compte (demandé par Scaleway avant d'ouvrir le courrier). | à l'usage, quelques € par mois |
| 0.4 | **Nom de domaine d'essai** 💶 | Un domaine court et neutre (ex. en `.fr` ou `.eu`), acheté **chez Scaleway Domains** pour que le DNS et DNSSEC y soient gérés. Ne pas utiliser le domaine de l'entreprise. Activer **DNSSEC** sur le domaine. | ≈ 10 à 15 € par an |
| 0.5 | **Serveur d'essai** 💶 | Une Instance Scaleway (petite taille suffit, ex. 2 cœurs, 4 Go) en Linux Debian ou Ubuntu, avec une **IP flexible IPv4** et une **IPv6**. Ne rien installer dessus : Claude s'en chargera. | ≈ 10 à 20 € par mois |
| 0.6 | **Déblocage du port 25 (courrier)** | Scaleway bloque l'envoi de courrier par défaut. Dans la console, sur le groupe de sécurité de l'Instance, cocher « Enable SMTP » ([aide](https://www.scaleway.com/en/docs/instances/how-to/send-emails-from-your-instance/) ; peut demander un ticket au support et un compte vérifié). Noter la date de la demande et la réponse. | gratuit |
| 0.7 | **Clés d'API Scaleway** | Dans IAM, créer une **application** `lyxal-essais` avec deux jeux de droits : DNS du domaine (`DomainsDNSFullAccess` ou plus fin), et lecture des Instances et de l'IPAM. Créer sa clé d'API et la ranger dans le gestionnaire. **Ne pas** lui donner le droit d'acheter. | gratuit |
| 0.8 | **Stockage de fichiers S3** | Dans Scaleway Object Storage, créer un bucket `lyxal-essais-fichiers` (région Paris) et une clé d'accès dédiée, limitée à ce bucket. | quelques centimes par mois |

👉 La vague 0 conditionne tout le reste : sans domaine et sans serveur, les autres comptes ne
pourront pas être reliés (les services demandent l'adresse de notre serveur).

**Deux adresses que les services demanderont** (Claude donnera les adresses exactes une fois le
serveur installé) :

* **l'adresse de retour** (« Redirect URI », « Callback URL »), pour les vagues C à F :
  `https://<adresse du serveur d'essai>/api/v1/connect/oauth/callback`. En attendant, laisser vide ou
  mettre `https://localhost/api/v1/connect/oauth/callback` ;
* **l'adresse de webhook** (« Webhook URL », « Endpoint ») : une par service, donnée par Claude au
  moment de l'essai. Un **webhook** est une alerte que le service envoie tout seul à Lyxal. Laisser
  vide en attendant : l'application s'enregistre très bien sans. L'adresse contient une clé : elle se
  range dans le coffre comme un mot de passe.

---

## 5. Vague 1 — Le courrier

| N° | Quoi | Détail | Coût |
| :-: | :--- | :--- | :--- |
| 1.1 | **Boîte Gmail** | Celle de l'étape 0.2 suffit. | gratuit |
| 1.2 | **Boîte Outlook.com** | Compte Microsoft gratuit (`@outlook.com` ou `@outlook.fr`). | gratuit |
| 1.3 | **Boîte Yahoo** | Compte Yahoo Mail gratuit. | gratuit |
| 1.4 | **Logiciels de messagerie** | Thunderbird installé sur un ordinateur ; un téléphone Android (application Gmail ou K-9/Thunderbird) ; si disponibles : un iPhone ou un Mac (Mail), Outlook sur ordinateur. Rien à configurer maintenant. | gratuit |
| 1.5 | **Outil de contrôle public** | Repérer `mail-tester.com` (gratuit, quelques essais par jour). Rien à créer. | gratuit |
| 1.6 | **Clé Spamhaus DQS (anti-spam)** | Inscription gratuite au [« Data Query Service »](https://www.spamhaus.com/data-access/free-data-query-service/) de Spamhaus avec l'adresse d'essai (0.2). **Avant de s'inscrire, le CTO lit les conditions d'usage** (usage gratuit limité, pas de service commercial) et donne son accord. Ranger la clé dans le gestionnaire. Sans elle, Spamhaus refuse les requêtes venant d'un hébergeur comme Scaleway. | gratuit |
| 1.7 | **Adresse « appât » à spam** | Aucune action de l'apprenti : Claude créera sur le domaine d'essai une adresse publiée sur une page web d'essai, pour recevoir du vrai spam. Ne jamais la relier à l'entreprise ni à une personne. | gratuit |

Ces boîtes servent à envoyer et recevoir du courrier avec notre serveur, à vérifier qu'il
n'arrive pas en indésirables, et à recevoir les rapports de Gmail, Outlook et Yahoo.

**Anti-spam (lot 11)** : pendant plusieurs semaines, ces boîtes envoient du courrier ordinaire
vers le domaine d'essai pendant que l'adresse « appât » (1.7) reçoit du vrai spam. On note les
messages classés à tort en « Indésirables », et on marque des messages comme indésirables ou non
dans Thunderbird, Apple Mail et Outlook pour vérifier que le serveur apprend. Claude installe sur
le serveur un résolveur DNS local (Unbound) et n'active les listes publiques (Spamhaus avec la
clé 1.6, SpamCop, DNSWL) qu'après l'accord du CTO sur leurs conditions.

---

## 6. Vague 2 — Les notifications (courriels, SMS, messageries, push)

| N° | Service | Ce qu'il faut créer | Coût |
| :-: | :--- | :--- | :--- |
| 2.1 | **Brevo** | Compte gratuit. Sert à la fois pour les e-mails, les SMS et le connecteur Brevo (vague B). Créer une **clé d'API**. Les SMS demandent d'acheter un petit crédit 💶. | gratuit (SMS payants, quelques €) |
| 2.2 | **Mailgun** | Compte gratuit, région **EU**. Sert aussi au connecteur Mailgun (vague B). | gratuit |
| 2.3 | **Postmark** | [Compte gratuit](https://postmarkapp.com/pricing) (100 e-mails par mois, sans expiration), un « server » d'essai. | gratuit |
| 2.4 | **Resend** | [Compte gratuit](https://resend.com/signup), une clé d'API. | gratuit |
| 2.5 | **Twilio** ⏳ | **Ne pas créer maintenant** : l'essai expire au bout de 30 jours. Compte unique, décrit en vague E. | essai de 30 jours sans carte |
| 2.6 | **Vonage** | Compte d'essai ([inscription](https://dashboard.nexmo.com/sign-up)). Crédit offert et durée : à vérifier à l'écran. | crédit d'essai |
| 2.7 | **Slack** | Un espace de travail Slack d'essai `lyxal-essais` (sert aussi au connecteur Slack, vague C). | gratuit |
| 2.8 | **Discord** | Un serveur Discord d'essai avec un salon `#essais` (sert aussi au connecteur Discord, vague C). | gratuit |
| 2.9 | **Telegram** | Un robot créé avec `@BotFather`, un groupe d'essai et un canal public d'essai. | gratuit |
| 2.10 | **Microsoft Teams** et **Google Chat** | Pas de compte à part : ils viendront avec Microsoft 365 (vague D) et Google Workspace (vague C, plus tard). | — |
| 2.11 | **Firebase (notifications Android)** | Un projet Firebase `lyxal-essais` (avec le compte 0.2). | gratuit |
| 2.12 | **Apple Developer (notifications iPhone)** 💶 | [Compte développeur Apple](https://developer.apple.com/programs/), **seulement si le CTO valide** (≈ 99 € par an). Sinon ces essais attendront. | 99 € par an |
| 2.13 | **Navigateurs** | Chrome, Firefox et Safari (si un Mac ou un iPhone est disponible) pour les notifications web. Rien à créer. | gratuit |

---

## 7. Vague 3 — Les connecteurs, rangés par facilité

Pour chaque service, il y a jusqu'à trois choses : **le compte**, **les données fictives** à y mettre,
et une **clé** ou une **« application »** (« app », « intégration », « client OAuth »). Une application
donne un **identifiant client** et un **secret client**, et demande souvent l'**adresse de retour** (§4).

Le nom entre `accents graves` après chaque service est son nom dans Lyxal : c'est lui que Claude
utilisera. Un droit absent de l'écran ne s'invente pas : le noter dans le suivi, Claude donnera la
liste exacte au moment de l'essai.

**Comptes communs, à créer une seule fois**

| Compte | Sert à |
| :--- | :--- |
| Google (0.2) | Gmail, Agenda, Drive, Contacts, Firebase ; plus tard Workspace et Google Chat |
| Microsoft 365 (vague D) | Outlook, Agenda, fichiers, Teams (la boîte Outlook.com 1.2 reste à part) |
| PISTE (vague C) | Légifrance, Judilibre et Chorus Pro |
| INSEE (vague B) | Sirene ; les autres services de l'INSEE n'ont pas besoin de compte |
| Scaleway (0.3) | hébergement, DNS et connecteur |
| Brevo (2.1), Mailgun (2.2), Twilio (2.5) ⏳, Slack (2.7), Discord (2.8) | notifications **et** connecteur |
| Zoho (vague C) | Zoho CRM, et les autres produits Zoho si on en ajoute |

**Attention, deux comptes différents malgré un air de famille** : Freshdesk et Freshservice ;
Twilio et SendGrid ; Mailgun et Mailjet.

### 7.A Rien à créer — Claude les teste seul (22)

Services publics ouverts, sans inscription ni coût. L'apprenti n'a rien à faire. Descriptions relues
dans le projet le 25/12/2026.

| N° | Service | Ce que Claude essaiera |
| :-: | :--- | :--- |
| A1 | **Recherche d'entreprises (État)** `recherche_entreprises` | chercher une entreprise par nom, puis par SIREN |
| A2 | **Communes, départements, régions** `api_geo` | une commune par code postal, une par nom |
| A3 | **Adresses et cartes (IGN)** `geoplateforme` | une adresse vers un point, un point vers une adresse |
| A4 | **Cadastre et urbanisme (IGN)** `api_carto` | une parcelle, un zonage |
| A5 | **Jours fériés** `jours_feries` | une année en métropole, une en outre-mer |
| A6 | **Marchés publics (BOAMP)** `boamp` | les annonces d'un département |
| A7 | **Annonces commerciales (BODACC)** `bodacc` | les annonces d'une entreprise connue |
| A8 | **ADEME (artisans RGE, diagnostics énergie)** `data_ademe` | les artisans RGE d'un département |
| A9 | **Référentiel national des bâtiments** `rnb` | un bâtiment par adresse |
| A10 | **Base nationale des bâtiments** `bdnb` | la fiche d'un bâtiment |
| A11 | **Simulateurs de l'Urssaf** `mon_entreprise` | un calcul de salaire brut vers net |
| A12 | **Statistiques de l'Urssaf** `open_urssaf` | une série par département |
| A13 | **Données du ministère de l'Économie** `data_economie` | un jeu de données et ses lignes |
| A14 | **Information financière des sociétés cotées** `info_financiere` | une recherche par société |
| A15 | **Associations et annonces légales** `journal_officiel` | une association par nom |
| A16 | **Annuaire de l'administration** `annuaire_administration` | une mairie |
| A17 | **Codes postaux (La Poste)** `data_laposte` | un code postal |
| A18 | **Codes officiels de l'INSEE** `insee_metadonnees` | un code NAF, une commune |
| A19 | **Chiffres de l'INSEE** `insee_melodi` | un jeu de données, page suivante comprise |
| A20 | **Séries de l'INSEE (indices)** `insee_series` | un indice connu |
| A21 | **Connecteur générique (n'importe quelle API)** `http` | une API publique, puis un petit serveur d'essai de Claude pour chaque sorte de clé |
| A22 | **Réception générique d'alertes** `webhook` | une alerte envoyée par Claude au serveur d'essai, avec bonne puis mauvaise signature |

### 7.B Compte gratuit et simple clé (28)

S'inscrire, créer la clé, la ranger. À faire dès que la vague 0 est finie.

| N° | Service | Quoi créer, et où | À ranger dans le gestionnaire | Droits à cocher | Données fictives | Webhook testé ? | Coût | Vérifié |
| :-: | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| B1 | **Brevo** `brevo` | **Rien de nouveau** : le compte 2.1 ([inscription](https://onboarding.brevo.com/account/register)) | `Clé d'API` | aucun choix à faire | 3 contacts, 1 liste, 1 modèle de courriel | oui : créé tout seul par Lyxal | gratuit ; SMS 💶 (quelques €) | ✔ 25/12/2026 |
| B2 | **INSEE — Sirene** `insee_sirene` | Un compte sur le [portail des API de l'INSEE](https://portail-api.insee.fr/), puis une « application » abonnée à l'API Sirene en accès public | `Clé d'API` de l'application | abonnement à **API Sirene** seulement | aucune : données publiques | non | gratuit | ✔ 25/12/2026 ; à vérifier : libellés exacts du portail |
| B3 | **INPI — Registre national des entreprises** `inpi_rne` | Un compte sur [data.inpi.fr](https://data.inpi.fr/register), puis l'accès aux API demandé depuis ce compte ([explications](https://www.inpi.fr/ressources/propriete-intellectuelle/acces-aux-api-et-ftp)) | `Adresse électronique` et `Mot de passe` du compte | accès **API RNE** (et comptes annuels si proposé) | aucune : données publiques | non | gratuit | ◐ 25/12/2026 ; à vérifier : étapes et délai de l'accès à l'API |
| B4 | **Scaleway** `scaleway` | **Rien de nouveau** : le compte 0.3 ([inscription](https://account.scaleway.com/register)). Créer une 2ᵉ clé d'API, distincte de celle de 0.7 | `Secret Key` (la clé secrète suffit) et l'`Organization ID` | lecture seule, **dont la lecture d'IAM** ; aucun droit d'achat | le serveur et le stockage de la vague 0 | non | gratuit (compris dans la vague 0) | ✔ 25/12/2026 |
| B5 | **WooCommerce** `woocommerce` | **Claude installe la boutique** sur le serveur d'essai (WordPress + WooCommerce). Ensuite, dans WooCommerce → Réglages → Avancé → API REST : « Ajouter une clé » ([aide](https://woocommerce.com/document/woocommerce-rest-api/)) | `Clé client`, `Secret client`, adresse de la boutique | **Lecture/écriture** | 3 produits, 2 clients, 2 commandes | oui : adresse à coller chez le service | gratuit | ✔ 25/12/2026 |
| B6 | **OVHcloud** `ovhcloud` | Un compte client [OVHcloud](https://www.ovh.com/auth/) (Europe, France), puis un **compte de service** ([aide](https://docs.ovhcloud.com/fr/guides/account-and-service-management/account-information/authenticate-api-with-service-account)) | `Client ID`, `Client secret` du compte de service | une politique IAM qui autorise ce compte de service en lecture sur le compte | aucune ; **ne rien commander** | non | gratuit sans commande | ✔ 25/12/2026 |
| B7 | **Infomaniak** `infomaniak` | Un compte [Infomaniak](https://manager.infomaniak.com/v3/register), puis un [jeton d'API](https://www.infomaniak.com/fr/support/faq/2582/generer-et-gerer-les-tokens-api-infomaniak) | `Token API` | compte, domaines, courrier, hébergement (cocher ceux proposés, sans facturation) | aucune ; **ne rien commander** | non | gratuit sans commande | ✔ 25/12/2026 ; à vérifier : liste des droits proposés |
| B8 | **La bonne alternance** `la_bonne_alternance` | Un compte sur l'[espace API Apprentissage](https://api.apprentissage.beta.gouv.fr/fr/auth), puis un jeton | `Jeton d'API` | **ne pas** demander le droit de publier des offres | aucune : données publiques | non | gratuit | ✔ 25/12/2026 |
| B9 | **Banque de France — Webstat** `webstat` | Un compte [Webstat](https://webstat.banque-france.fr/signup/), puis une clé d'API dans le profil | `Clé d'API` | lecture | aucune : données publiques | non | gratuit | ✔ 25/12/2026 |
| B10 | **Mailgun** `mailgun` | **Rien de nouveau** : le compte 2.2 ([inscription](https://signup.mailgun.com/new/signup)), région **EU** | `API key`, région (`EU`) | aucun choix à faire | le domaine d'essai de la vague 0, 1 liste de diffusion | oui : adresse à coller chez le service | gratuit (1 clé, 1 domaine) | ✔ 25/12/2026 |
| B11 | **Mailjet** `mailjet` | Un compte [Mailjet](https://app.mailjet.com/signup) | `API Key` et `Secret Key`, région | clé principale du compte | 3 contacts, 1 liste, 1 modèle | non | gratuit : 200 courriels par jour | ✔ 25/12/2026 |
| B12 | **MailerLite** `mailerlite` | Un compte [MailerLite](https://www.mailerlite.com/signup) ; après 14 jours d'essai complet il repasse en gratuit | `API token` | accès complet (compte vide) | 3 abonnés, 1 groupe, 1 brouillon de campagne | oui : adresse à coller chez le service | gratuit : 250 abonnés | ✔ 25/12/2026 |
| B13 | **Sendcloud** `sendcloud` | Un compte [Sendcloud](https://app.sendcloud.com/v2/signup), puis des [clés d'API](https://sendcloud.dev/docs/getting-started/how-to-create-your-api-keys) | `Public Key`, `Secret Key` | aucun choix à faire | 1 adresse d'expédition et 2 commandes fictives ; **ne pas acheter d'étiquette** | oui : adresse à coller chez le service | 0 € par mois ; chaque étiquette est payante 💶 | ✔ 25/12/2026 ; à vérifier : API ouverte sur l'offre à 0 € |
| B14 | **Boxtal** `boxtal` | Un compte [Boxtal](https://shipping.boxtal.com/fr/fr/app/signup), puis une application « API v3 » sur le [portail développeur](https://developer.boxtal.com/fr/fr/). Le compte de test de Boxtal **n'est pas utilisable** par notre connecteur : nous serons sur le vrai service, en lecture | `Clé d'accès`, `Clé secrète` | application de type **API v3** | 1 adresse fictive ; **aucune commande d'envoi** | non | compte sans abonnement à confirmer ; envois payants 💶 | ✔ 25/12/2026 ; à vérifier : gratuité du compte |
| B15 | **Jotform** `jotform` | Un compte [Jotform](https://www.jotform.com/signup/), puis une [clé d'API](https://www.jotform.com/help/253-how-to-create-a-jotform-api-key/) | `API Key`, région du compte (EU ou US) | **Full Access** | 1 formulaire et 3 réponses fictives | non | gratuit | ✔ 25/12/2026 |
| B16 | **Tally** `tally` | Un compte [Tally](https://tally.so/signup) | `API key` | aucun choix à faire | 1 formulaire et 3 réponses fictives | oui : adresse à coller chez le service | gratuit | ✔ 25/12/2026 |
| B17 | **Typeform** `typeform` | Un compte [Typeform](https://admin.typeform.com/signup), puis un jeton personnel | `Personal token`, région (US ou EU) | lecture et écriture : comptes, formulaires, réponses | 1 formulaire, 3 réponses (l'offre gratuite s'arrête à 10 par mois) | oui, mais les webhooks demandent l'offre Basic 💶 | gratuit ; Basic pour les webhooks 💶 | ✔ 25/12/2026 ; à vérifier : prix de Basic au moment voulu |
| B18 | **Grist** `grist` | Un compte [Grist](https://docs.getgrist.com/signup), puis la clé d'API dans le profil | `API Key`, nom de l'équipe (`docs` pour l'espace personnel) | aucun choix à faire | 1 document avec 1 tableau de 10 lignes | non | gratuit (3 000 appels par mois) | ✔ 25/12/2026 |
| B19 | **Baserow** `baserow` | Un compte [Baserow](https://baserow.io/signup), puis un jeton de base de données | `Database token` | créer, lire, modifier, supprimer | 1 base, 1 table de 10 lignes | non | gratuit | ✔ 25/12/2026 |
| B20 | **Trello** `trello` | Un compte [Trello](https://trello.com/signup), puis une entrée dans l'[administration des Power-Ups](https://trello.com/power-ups/admin) pour obtenir la clé | `API key` et `Token` (**pas** le `Secret`) | accepter lecture et écriture en créant le jeton | 1 tableau, 3 listes, 5 cartes | non | gratuit | ✔ 25/12/2026 |
| B21 | **Algolia** `algolia` | Un compte [Algolia](https://dashboard.algolia.com/users/sign_up), offre gratuite | `Application ID`, `Write API Key` (jamais l'`Admin API Key`) | la clé doit pouvoir chercher, ajouter, supprimer et lire les réglages | 1 index avec 20 produits fictifs | non | gratuit : 10 000 recherches par mois | ◐ 25/12/2026 |
| B22 | **PostHog** `posthog` | Un compte [PostHog Europe](https://eu.posthog.com/signup), puis une clé personnelle | `Personal API key`, `Project ID`, région (EU) | lecture de tout le projet, **avec « User : lecture »**, et écriture des annotations | quelques événements fictifs | non | gratuit | ✔ 25/12/2026 |
| B23 | **Hunter** `hunter` | Un compte [Hunter](https://hunter.io/users/sign_up) | `API key` | aucun choix à faire | aucune : chercher un domaine d'entreprise public, jamais une personne | non | gratuit : 50 crédits par mois | ✔ 25/12/2026 |
| B24 | **Dropcontact** `dropcontact` | Un compte [Dropcontact](https://app.dropcontact.com/signup) | `Clé d'API` | aucun choix à faire | 1 contact fictif | non | 50 crédits offerts, puis dès 79 € par mois 💶 | ✔ 25/12/2026 |
| B25 | **Fathom** `fathom` | Un compte [Fathom](https://fathom.video/users/sign_up), puis « API Access » dans les réglages | `API Key`, et plus tard le secret du webhook | aucun choix à faire | 1 réunion d'essai de 2 minutes, sans personne extérieure | oui : adresse à coller chez le service | gratuit | ✔ 25/12/2026 ; à vérifier : API ouverte sur l'offre gratuite |
| B26 | **Cal.com** `cal_com` | Un compte [Cal.com](https://app.cal.com/signup) sur l'adresse mondiale `app.cal.com` (pas l'européenne : non proposée), puis une clé d'API | `API key`, et plus tard le secret du webhook | aucun choix à faire | 1 type de rendez-vous, 1 réservation avec la boîte 0.2 | oui : adresse à coller chez le service | gratuit (1 utilisateur) | ✔ 25/12/2026 |
| B27 | **Attio** `attio` | Un espace [Attio](https://app.attio.com/welcome/sign-in), puis une clé d'API de l'espace | `API key`, et plus tard le secret du webhook | tous les droits proposés, en lecture et écriture | 3 contacts, 1 entreprise | oui : adresse à coller chez le service | gratuit (3 utilisateurs) | ✔ 25/12/2026 |
| B28 | **Bitly** `bitly` | Un compte [Bitly](https://bitly.com/a/sign_up), puis un jeton | `Access token` | aucun choix à faire : le jeton a tous les droits du compte | 2 liens courts vers une page publique | non | gratuit : 5 liens par mois | ✔ 25/12/2026 |

### 7.C Compte gratuit et application à déclarer (20)

Une étape de plus : déclarer une application avec l'adresse de retour (§4). Ne jamais la publier ni la
soumettre à validation : le mode « test », « brouillon » ou « privé » suffit. Quand une ligne cite un
jeton **et** une application, créer les deux.

| N° | Service | Quoi créer, et où | À ranger dans le gestionnaire | Droits à cocher | Données fictives | Webhook testé ? | Coût | Vérifié |
| :-: | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| C1 | **Google (Gmail, Agenda, Drive, Contacts…)** `google` | Avec le compte 0.2, dans [Google Cloud](https://console.cloud.google.com/) : projet `lyxal-essais`, écran de consentement en mode « Test » avec la boîte 0.2 comme testeur, client OAuth « Application Web ». **Ne pas** créer un autre compte Google. Plus tard ⏳ 💶 : [Google Workspace](https://workspace.google.com/pricing) d'essai pour le compte de service et Google Chat | `ID client`, `Code secret du client` ; plus tard le fichier JSON du compte de service | activer les API **Gmail, Calendar, Drive, People** ; adresse de retour | 3 courriels, 2 rendez-vous, 3 fichiers, 2 contacts | oui (Agenda) ; Gmail et Drive sont relus par Lyxal | gratuit ; Workspace ⏳ 💶 | ✔ 25/12/2026 ; à vérifier : prix de Workspace |
| C2 | **Slack** `slack` | Avec l'espace 2.7 : une application « From scratch » sur [api.slack.com/apps](https://api.slack.com/apps) | `Client ID`, `Client Secret`, `Signing Secret`, `Bot User OAuth Token` | Bot Token Scopes : `chat:write`, `channels:read`, `channels:history` ; adresse de retour | 2 salons, quelques messages | oui : « Event Subscriptions » | gratuit | ✔ 25/12/2026 |
| C3 | **PISTE — Légifrance et Judilibre** `legifrance` `judilibre` | **Un seul compte PISTE pour les trois services** (Chorus Pro, ligne D, le réutilise) : [inscription](https://piste.gouv.fr/registration). Accepter les conditions de chaque API, puis une application avec **Légifrance** et **Judilibre** ([fiche Légifrance](https://www.data.gouv.fr/dataservices/legifrance/), [fiche Judilibre](https://www.data.gouv.fr/dataservices/api-judilibre)) | Légifrance : `Client ID` et `Client Secret` OAuth **de production** ; Judilibre : `API Key` **sandbox** et production | abonner l'application aux deux API | aucune : textes publics | non | gratuit | ◐ 25/12/2026 ; à vérifier : la page d'inscription était injoignable depuis notre outil |
| C4 | **GitHub** `github` | Un compte [GitHub](https://github.com/signup) d'essai, une **organisation** `lyxal-essais` et un dépôt vide (jamais le dépôt du projet) ; une application OAuth ([aide](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/creating-an-oauth-app)) **et** une GitHub App installée sur l'organisation | `Client ID`, `Client secret` ; `App ID`, clé privée `.pem`, numéro d'installation | GitHub App : Contents, Issues, Pull requests, Webhooks en lecture et écriture ; adresse de retour | 2 tickets, 1 fichier | oui : créé tout seul par Lyxal | gratuit | ◐ 25/12/2026 |
| C5 | **Notion** `notion` | Un espace [Notion](https://www.notion.so/signup), puis sur [mes intégrations](https://www.notion.so/my-integrations) une intégration **interne** et une **publique** | `Internal Integration Secret` ; `OAuth client ID`, `OAuth client secret` | lire, modifier, insérer du contenu ; lire les utilisateurs. Partager les pages d'essai avec l'intégration | 3 pages, 1 base de 5 lignes | oui : adresse à coller chez le service | gratuit | ✔ 25/12/2026 |
| C6 | **Dropbox** `dropbox` | Un compte [Dropbox](https://www.dropbox.com/register) gratuit, puis sur [App Console](https://www.dropbox.com/developers/apps) une application « Full Dropbox » et une « App folder » | `App key`, `App secret` (deux fois) | `account_info.read`, `files.metadata.read`, `files.content.read`, `files.content.write`, `sharing.read` ; adresse de retour | 3 petits fichiers fictifs | oui : adresse à coller chez le service | gratuit ; Business ⏳ 💶 plus tard | ✔ 25/12/2026 |
| C7 | **Airtable** `airtable` | Un compte [Airtable](https://airtable.com/signup), un jeton personnel et une intégration OAuth | `Personal access token` ; `Client ID`, `Client secret` | `schema.bases:read`, `data.records:read`, `data.records:write` ; adresse de retour | 1 base, 1 table de 10 lignes | non | gratuit (1 000 appels par mois) | ◐ 25/12/2026 |
| C8 | **Calendly** `calendly` | Un compte [Calendly](https://calendly.com/signup) ; après 14 jours il repasse en gratuit. Un jeton personnel, puis une application OAuth | `Personal access token` ; `Client ID`, `Client secret`, clé de signature du webhook | `users:read` et la lecture des rendez-vous ; adresse de retour | 1 type de rendez-vous, 1 réservation avec la boîte 0.2 | oui : adresse à coller chez le service | gratuit (webhooks compris) | ✔ 25/12/2026 |
| C9 | **Asana** `asana` | Un compte [Asana](https://asana.com/create-account), offre Personal ; dans « My apps », un jeton et une application | `Personal access token` ; `Client ID`, `Client secret` | lecture et écriture : projets, tâches, utilisateurs, webhooks ; adresse de retour | 1 projet, 5 tâches | oui : adresse à coller chez le service | gratuit | ✔ 25/12/2026 |
| C10 | **ClickUp** `clickup` | Un compte [ClickUp](https://app.clickup.com/signup), un jeton personnel puis une application dans les réglages d'intégration | `API Token` ; `Client ID`, `Client Secret` | aucun choix à faire ; adresse de retour | 1 liste, 5 tâches, 1 étiquette de couleur | oui : adresse à coller chez le service | gratuit | ✔ 25/12/2026 |
| C11 | **Todoist** `todoist` | Un compte [Todoist](https://app.todoist.com/auth/signup), puis une application dans l'[App Management](https://developer.todoist.com/appconsole.html) | `API token` ; `Client ID`, `Client secret` | lecture et écriture des données ; adresse de retour | 1 projet, 5 tâches | oui : adresse à coller chez le service | gratuit | ✔ 25/12/2026 |
| C12 | **Linear** `linear` | Un espace [Linear](https://linear.app/signup), une clé personnelle et une application OAuth | `API key` ; `Client ID`, `Client secret`, secret du webhook | lecture et écriture ; adresse de retour | 1 projet, 5 tickets | oui : adresse à coller chez le service | gratuit | ✔ 25/12/2026 |
| C13 | **Discord** `discord` | Avec le compte et le serveur 2.8 : une application avec un robot sur le [portail développeur](https://discord.com/developers/applications), robot invité sur le serveur d'essai | `Bot Token` ; `Client ID`, `Client Secret` | robot : voir les salons, envoyer des messages, lire l'historique ; adresse de retour | 1 salon `#essais` | non | gratuit | ✔ 25/12/2026 |
| C14 | **Webflow** `webflow` | Un compte [Webflow](https://webflow.com/dashboard/signup), 1 site gratuit, un jeton de site et une application ([aide](https://developers.webflow.com/data/docs/getting-started-apps)) | `Site API token` ; `Client ID`, `Client secret` | lecture et écriture : pages, CMS, formulaires ; `authorized_user:read` ; adresse de retour | 1 site avec 1 collection de 3 éléments | non | gratuit | ◐ 25/12/2026 |
| C15 | **Zoho CRM** `zoho_crm` | Un compte [Zoho CRM](https://www.zoho.com/crm/signup.html), **centre de données Europe** ; après 15 jours choisir l'édition gratuite. Puis un client « Server-based Applications » sur la [console API](https://api-console.zoho.eu/) | `Client ID`, `Client Secret`, région (`eu`) | rien à cocher ; adresse de retour | 3 prospects, 2 contacts, 1 affaire | non | gratuit jusqu'à 3 utilisateurs | ✔ 25/12/2026 |
| C16 | **Mailchimp** `mailchimp` | Un compte [Mailchimp](https://login.mailchimp.com/signup/), une clé d'API et une application | `API key`, centre de données (fin de la clé, ex. `us21`) ; `Client ID`, `Client secret` | aucun choix à faire ; adresse de retour | 3 contacts fictifs, 1 brouillon de campagne | oui : adresse à coller chez le service | gratuit (moins de 250 contacts) | ✔ 25/12/2026 |
| C17 | **Klaviyo** `klaviyo` | Un compte [Klaviyo](https://www.klaviyo.com/sign-up), une clé privée et une application | `Private API Key` ; `Client ID`, `Client secret` | accès complet à la clé (compte vide) ; adresse de retour | 3 profils fictifs, 1 liste | non | gratuit | ✔ 25/12/2026 |
| C18 | **Zoom** `zoom` | Un compte [Zoom](https://zoom.us/signup) Basic, puis une « General app » gérée par l'utilisateur sur le [Marketplace](https://marketplace.zoom.us/) ([aide](https://developers.zoom.us/docs/integrations/create/)), **sans la publier** | `Client ID`, `Client Secret` | `user:read:user`, réunions en lecture et écriture ; adresse de retour | 2 réunions futures sans invité | non | gratuit ; webinaires 💶 non testés | ✔ 25/12/2026 |
| C19 | **Figma** `figma` | Un compte [Figma](https://www.figma.com/signup) Starter, un jeton personnel et une [application](https://www.figma.com/developers/apps) | `Personal access token` ; `Client ID`, `Client secret` | utilisateur, contenu de fichier et commentaires en lecture ; adresse de retour | 1 fichier avec 2 cadres et 1 commentaire | oui si l'offre le permet | gratuit, très peu d'appels permis | ✔ 25/12/2026 ; à vérifier : webhooks hors équipe payante |

### 7.D Bac à sable ou compte développeur (15)

Un « bac à sable » est une copie du service avec de fausses données. Vérifier à chaque connexion que
l'écran affiche bien « Test », « Sandbox » ou « Développement ».

| N° | Service | Quoi créer, et où | À ranger dans le gestionnaire | Droits à cocher | Données fictives | Webhook testé ? | Coût | Vérifié |
| :-: | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| D1 | **Stripe** `stripe` | Un compte [Stripe](https://dashboard.stripe.com/register), rester **en mode test / sandbox** ([aide](https://docs.stripe.com/sandboxes)) ; ne jamais activer les vrais paiements. Installer la Stripe CLI | `Clé secrète` commençant par **`sk_test_`** ; une clé restreinte de test | clé restreinte : tout en lecture, clients et produits en écriture | 2 clients, 2 produits, 1 paiement par carte de test | oui : créé tout seul par Lyxal | gratuit | ✔ 25/12/2026 |
| D2 | **Microsoft 365** `microsoft` | Un locataire de développement : programme [Microsoft 365 Developer](https://learn.microsoft.com/en-us/office/developer-program/microsoft-365-developer-program-faq) (réservé à certains membres) ; sinon essai Microsoft 365 ⏳ 💶 sur ordre. Puis une « Inscription d'application » dans [Entra](https://entra.microsoft.com/). Sert aussi pour Teams (2.10) | `ID d'application (client)`, `ID de l'annuaire (locataire)`, `Valeur` du secret client | permissions **déléguées** (utilisateur, courrier, agenda, fichiers) et **d'application** (organisation, utilisateurs en lecture) ; adresse de retour | 2 utilisateurs fictifs, 3 courriels, 2 rendez-vous, 2 fichiers | oui : créé tout seul par Lyxal | gratuit si accepté ; sinon ⏳ 💶 | ✔ 25/12/2026 ; à vérifier : éligibilité au programme |
| D3 | **Chorus Pro (qualification)** `chorus_pro` | Avec le **même compte PISTE que Légifrance** (vague C) : l'API « Factures » dans l'application **sandbox**, puis un **compte technique** créé dans l'espace de qualification de Chorus Pro ([fiche officielle](https://www.data.gouv.fr/dataservices/api-chorus-pro/)) | `Client ID` et `Client Secret` **sandbox** de PISTE ; identifiant et mot de passe du compte technique | API **Factures** ; raccordement en mode API | 1 structure de test, 1 facture d'essai | non | gratuit | ◐ 25/12/2026 ; à vérifier : étapes de l'espace de qualification (site injoignable depuis notre outil) |
| D4 | **Swan (banque)** `swan` | Un compte sur le [tableau de bord Swan](https://dashboard.swan.io/), projet resté en **Sandbox** | `Client ID`, `Client secret` **Sandbox** ; secret choisi pour le webhook | aucun choix à faire ; adresse de retour | 1 titulaire et 1 compte fictifs du simulateur | oui : adresse à coller chez le service | gratuit en Sandbox (à confirmer) | ✔ 25/12/2026 ; à vérifier : inscription libre et gratuité |
| D5 | **Bridge (comptes bancaires)** `bridge` | Un compte sur le [tableau de bord Bridge](https://dashboard.bridgeapi.io/signup), puis une application **Sandbox** | `Client ID`, `Client secret` ; identifiant de l'utilisateur d'essai (créé avec Claude) | produit « agrégation » | la banque de démonstration de Bridge, jamais une vraie banque | non | gratuit en Sandbox | ✔ 25/12/2026 |
| D6 | **SumUp** `sumup` | Un compte [SumUp](https://me.sumup.com/signup), puis dans les réglages développeur un **compte marchand Sandbox** ([aide](https://developer.sumup.com/online-payments/testing)) | `API key` du compte Sandbox ; `Client ID`, `Client secret` | paiements, clients et profil ; adresse de retour | 2 paiements de test | non | gratuit | ◐ 25/12/2026 |
| D7 | **HubSpot** `hubspot` | Un [compte développeur](https://app.hubspot.com/signup-hubspot/developers) et un **compte de test** (il expire après 90 jours sans appel, renouvelable). Une application publique et une application privée | `ID client`, `Secret client` ; `Jeton d'accès` de l'application privée | contacts, entreprises, transactions en lecture et écriture ; adresse de retour | 3 contacts, 1 entreprise, 1 transaction | non | gratuit | ✔ 25/12/2026 |
| D8 | **Shopify** `shopify` | Un compte [partenaire Shopify](https://www.shopify.com/partners) et une **boutique de développement** ([aide](https://shopify.dev/docs/apps/build/dev-dashboard/development-stores)), puis une application | adresse de la boutique (`….myshopify.com`), `Access token`, `Client ID`, `Client secret` | produits, commandes, clients en lecture et écriture ; adresse de retour | 3 produits, 1 client, 1 commande de test | oui : créé tout seul par Lyxal | gratuit | ✔ 25/12/2026 |
| D9 | **Pipedrive** `pipedrive` | Un [compte développeur sandbox](https://developers.pipedrive.com/) ([aide](https://pipedrive.readme.io/docs/developer-sandbox-account)), puis une application privée | `API token`, nom de l'entreprise dans l'adresse ; `Client ID`, `Client secret` | contacts, affaires, activités : accès complet ; adresse de retour | 3 contacts, 2 affaires | oui : adresse à coller chez le service | gratuit | ✔ 25/12/2026 |
| D10 | **monday.com** `monday` | Un [compte développeur](https://auth.monday.com/users/sign_up_new?developer=true), puis une application | `API token` ; `Client ID`, `Client Secret` | `me:read`, tableaux en lecture et écriture ; adresse de retour | 1 tableau de 10 lignes | non | gratuit | ✔ 25/12/2026 |
| D11 | **Intercom** `intercom` | Un **espace de développement** gratuit ([inscription](https://app.intercom.com/admins/sign_up/developer)), puis une application | `Access token` ; `Client ID`, `Client secret`, région (US, EU ou AU) | contacts, conversations, articles en lecture et écriture ; adresse de retour | 3 contacts, 1 conversation | non | gratuit | ◐ 25/12/2026 |
| D12 | **Box** `box` | Un [compte développeur gratuit](https://account.box.com/signup/developer) ([conditions](https://developer.box.com/guides/getting-started/free-developer-plan)), puis une application « OAuth 2.0 » | `Client ID`, `Client Secret` | lire et écrire tous les fichiers ; adresse de retour | 1 dossier, 3 fichiers | non | gratuit | ✔ 25/12/2026 |
| D13 | **Chargebee** `chargebee` | Un [site de test](https://www.chargebee.com/trial-signup/) gratuit, centre de données **Europe**, puis une clé d'API | `API key` du **site de test**, nom du site (finit par `-test`) | **Full-Access Key** | 2 clients, 1 offre, 1 abonnement | non | gratuit | ✔ 25/12/2026 |
| D14 | **WhatsApp** `whatsapp` | Un compte Meta Business, une application Meta avec le produit WhatsApp ([premiers pas](https://developers.facebook.com/documentation/business-messaging/whatsapp/get-started)) ; utiliser le **numéro de test** de Meta et y inscrire le téléphone de l'entreprise comme destinataire | `Jeton d'utilisateur système`, `ID du numéro de téléphone`, `ID du compte WhatsApp Business`, `Clé secrète de l'application` | `whatsapp_business_messaging`, `whatsapp_business_management` | le modèle `hello_world` fourni | oui : adresse à coller chez le service | gratuit avec le numéro de test | ✔ 25/12/2026 |
| D15 | **PandaDoc** `pandadoc` | Un compte [PandaDoc](https://signup.pandadoc.com/), puis une clé d'API **Sandbox** | `API key` Sandbox, région du compte (US ou EU) | aucun choix à faire | 1 modèle, 1 document fictif adressé à la boîte 0.2 | non | gratuit : 5 documents par mois et bac à sable | ✔ 25/12/2026 |

### 7.E ⏳ Essai limité dans le temps — seulement sur ordre du CTO (20)

**Ne rien ouvrir maintenant.** Au signal du CTO, ouvrir les comptes **par petits groupes** (3 à 5 à la
fois), le jour même où Claude est prêt. Noter dans le suivi la date de fin. **Ne pas donner de carte
bancaire** ; si elle est exigée, s'arrêter. Avant la fin de l'essai, vérifier qu'aucun abonnement ne démarre.

| N° | Service | Quoi créer, et où | À ranger dans le gestionnaire | Droits à cocher | Données fictives | Webhook testé ? | Coût | Vérifié |
| :-: | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| E1 | **Pennylane** `pennylane` | [Essai de 15 jours](https://www.pennylane.com/fr/) ; puis profil → « Test environment » → « Create my sandbox » et tout faire dans ce bac à sable ([aide](https://pennylane.readme.io/docs/getting-started)). L'application partenaire (OAuth) se demande à Pennylane ✉️ **: à lancer tôt** | `Company API Token` du bac à sable ; `Client ID`, `Client secret` si partenaire | lecture et écriture : clients, produits, factures ; lecture : banque | 2 clients, 2 produits, 1 facture brouillon | oui : créé tout seul par Lyxal | ⏳ 15 jours, puis dès 7 € HT par mois 💶 | ✔ 25/12/2026 ; à vérifier : API comprise dans l'essai |
| E2 | **Yousign (devient Youtrust)** `yousign` | Un [compte](https://yousign.app/auth/signup), puis démarrer l'essai API de **40 jours**, bac à sable seulement ([aide](https://developers.youtrust.com/docs/set-up-your-account)) | `API key` **Sandbox** | portée `organization`, **Full-Access** | 1 PDF fictif, signataire = la boîte 0.2 | non | ⏳ 40 jours, puis payant 💶 | ✔ 25/12/2026 |
| E3 | **Sellsy** `sellsy` | [Essai de 15 jours](https://go.sellsy.com/) sans carte ([offres](https://go.sellsy.com/offres)), puis une application dans le portail développeur du compte | `Client ID`, `Client secret` | tout en lecture et écriture, dont les collaborateurs (`staffs`) ; adresse de retour | 2 clients, 1 devis, 1 facture brouillon | non | ⏳ 15 jours, puis 2 utilisateurs minimum 💶 | ✔ 25/12/2026 |
| E4 | **Axonaut** `axonaut` | [Essai de 15 jours](https://axonaut.com/), puis Paramètres → API → « API v2 » | `Clé API` | aucun choix : la clé donne tout | 2 clients, 1 devis, 1 facture | non | ⏳ 15 jours, puis 97 € HT par mois sans engagement 💶 | ✔ 25/12/2026 ; à vérifier : API active pendant l'essai |
| E5 | **Evoliz** `evoliz` | [Essai de 15 jours](https://www.evoliz.com/), puis Applications → connecteur « Evoliz API » | `Clé publique`, `Clé secrète` | aucun choix à faire | 2 clients, 1 devis, 1 facture | non | ⏳ 15 jours, puis dès 29 € HT par mois 💶 | ✔ 25/12/2026 ; à vérifier : API active pendant l'essai |
| E6 | **Abby** `abby` | Un [compte](https://app.abby.fr/register), puis l'essai de 14 jours de l'offre **Plus** (l'API n'est pas dans les offres Basique et Start) | `Clé d'API` | aucun choix à faire | 2 clients, 1 devis, 1 facture | non | ⏳ 14 jours, puis 15 € HT par mois 💶 | ✔ 25/12/2026 |
| E7 | **Twilio** `twilio` | Le compte 2.5, **à créer seulement sur ordre** : l'[essai](https://www.twilio.com/try-twilio) expire au bout de 30 jours ([règles](https://www.twilio.com/docs/usage/trials)). Un seul compte pour les notifications et le connecteur | `Account SID`, `Auth Token` ; numéro Twilio | aucun choix à faire | le téléphone de l'entreprise, seul destinataire permis | oui : adresse à coller chez le service | ⏳ 30 jours sans carte, puis à l'usage 💶 | ✔ 25/12/2026 |
| E8 | **SendGrid** `sendgrid` | Un [compte](https://signup.sendgrid.com/), distinct de Twilio | `API Key`, région (Global ou EU) | **Full Access**, puis une 2ᵉ clé restreinte à l'envoi | 3 contacts, 1 modèle | non | ⏳ 60 jours (100 courriels par jour), puis 19,95 $ par mois 💶 | ✔ 25/12/2026 |
| E9 | **Zendesk** `zendesk` | Un [essai de 14 jours](https://www.zendesk.com/register/), puis un jeton d'API et un client OAuth | sous-domaine (`….zendesk.com`), adresse de l'administrateur, `API token` ; `Unique identifier`, `Secret` | lecture et écriture ; adresse de retour | 3 tickets, 2 clients | non | ⏳ 14 jours, puis payant 💶 | ✔ 25/12/2026 |
| E10 | **Freshdesk** `freshdesk` | Un [essai de 14 jours](https://www.freshworks.com/freshdesk/signup/) | `API Key` (profil), nom de domaine (`….freshdesk.com`) | aucun choix à faire | 3 tickets, 2 contacts | non | ⏳ 14 jours, puis dès 19 $ par agent et par mois 💶 | ◐ 25/12/2026 |
| E11 | **Freshservice** `freshservice` | Un [essai de 14 jours](https://www.freshworks.com/freshservice/signup/), autre compte que Freshdesk | `API Key` (profil), nom de domaine (`….freshservice.com`) | compte administrateur | 3 tickets, 2 matériels, 1 lieu | non | ⏳ 14 jours, puis payant 💶 | ◐ 25/12/2026 |
| E12 | **Ringover** `ringover` | Un essai de 7 jours ([offres](https://www.ringover.fr/tarifs)) | `Clé API`, région (Europe ou États-Unis) | tout en lecture ; contacts en écriture | 2 contacts fictifs, 1 appel entre deux postes de l'entreprise | non | ⏳ 7 jours, puis dès 19 € HT × 3 utilisateurs par mois, engagement 12 mois 💶 | ✔ 25/12/2026 ; à vérifier : offre qui contient l'API |
| E13 | **Front** `front` | Un [essai de 14 jours](https://app.frontapp.com/signup), puis Settings → Developers → API Tokens | `API token` ; `Client ID`, `Client secret` | **Access resources**, « Global » et « Shared », lecture et écriture ; adresse de retour | 1 boîte partagée, 3 conversations avec la boîte 0.2 | non | ⏳ 14 jours, puis payant 💶 | ✔ 25/12/2026 |
| E14 | **ActiveCampaign** `activecampaign` | Un [essai de 14 jours](https://www.activecampaign.com/free/) | `API URL` et `Key` (Settings → Developer) | aucun choix à faire | 3 contacts, 1 liste | non | ⏳ 14 jours, puis payant 💶 | ✔ 25/12/2026 |
| E15 | **lemlist** `lemlist` | Un [essai de 14 jours](https://app.lemlist.com/create-account) | `API key` | aucun choix à faire | 1 campagne **jamais lancée**, 2 prospects = nos boîtes d'essai | non | ⏳ 14 jours, puis 109 $ par mois 💶 | ✔ 25/12/2026 |
| E16 | **Livestorm** `livestorm` | Un [compte](https://app.livestorm.co/signup) sans carte | `API token` ; `Client ID`, `Client secret` | identité, événements, webhooks : lecture et écriture ; adresse de retour | 1 événement brouillon, 1 inscrit = la boîte 0.2 | non | ⏳ sans carte, puis payant 💶 | ✔ 25/12/2026 ; à vérifier : offre qui ouvre l'API |
| E17 | **Agorapulse** `agorapulse` | Un [essai de 30 jours](https://www.agorapulse.com/pricing/) | `API key` | aucun choix à faire | 1 page sociale d'essai créée pour l'occasion, sans public | non | ⏳ 30 jours, puis payant 💶 | ✔ 25/12/2026 ; à vérifier : offre qui contient l'API |
| E18 | **Acuity Scheduling** `acuity` | Un [essai de 7 jours](https://acuityscheduling.com/signup.php) ; l'API demande l'offre Premium | `User ID`, `API Key` | aucun choix à faire | 1 type de rendez-vous, 1 réservation avec la boîte 0.2 | oui : adresse à coller chez le service | ⏳ 7 jours, puis 69 $ par mois 💶 | ✔ 25/12/2026 ; à vérifier : API ouverte pendant l'essai |
| E19 | **BambooHR** `bamboohr` | Un [essai](https://www.bamboohr.com/signup/) (7 jours selon une source extérieure) | `API Key`, sous-domaine de l'entreprise | compte administrateur | 3 salariés fictifs, 1 candidature | non | ⏳ puis payant 💶 | ◐ 25/12/2026 ; à vérifier : durée et conditions de l'essai |
| E20 | **SurveyMonkey** `surveymonkey` | Un compte [SurveyMonkey](https://www.surveymonkey.com/user/sign-up/), puis une application brouillon sur le [portail développeur](https://developer.surveymonkey.com/) | `Access token`, région du compte (US, EU ou CA) | tous les droits proposés sans offre payante ; noter ceux qui la demandent | 1 questionnaire, 3 réponses | non | ⏳ application brouillon de 90 jours, puis payant 💶 | ✔ 25/12/2026 |

### 7.F 💶 ✉️ Payant, ou accès à demander à l'éditeur (16)

**Les demandes ✉️ sont toutes à envoyer dès le premier jour** (accord du CTO du 25 décembre 2026), depuis
l'adresse de l'entreprise. Noter la date d'envoi puis la réponse dans le suivi, et transmettre toute
proposition de prix ou de contrat au CTO **sans l'accepter**. Pour les lignes 🛑, l'éditeur a parfois un bac à sable, mais **notre
connecteur ne sait aujourd'hui parler qu'au vrai service** : le brancher toucherait de vraies données,
de vrais clients ou de l'argent. Deux chemins, au choix du CTO : attendre que Claude ajoute le bac à
sable au connecteur (recommandé), ou autoriser un essai **en lecture seule** sur un compte réel.
Demander les accès de bac à sable reste utile dès maintenant.

| N° | Service | Quoi créer, et où | À ranger dans le gestionnaire | Droits à cocher | Données fictives | Webhook testé ? | Coût | Vérifié |
| :-: | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| F1 | **PayFit** `payfit` | Demander à [PayFit](https://payfit.com/fr/) un compte de démonstration ; à défaut un vrai compte client ([aide clé d'API](https://developers.payfit.io/docs/authentication-via-api-key)) | `Clé d'API`, identifiant de l'entreprise (`company_id`), secret du webhook | collaborateurs, contrats, absences en lecture | 2 salariés fictifs | oui : adresse à coller chez le service | ✉️ ; abonnement affiché à 27 € par mois et par collaborateur 💶 | ✔ 25/12/2026 ; à vérifier : compte de démonstration |
| F2 | **Qonto** `qonto` | 🛑 Notre connecteur ne parle qu'au **vrai** Qonto. Le [portail développeur](https://developers.qonto.com/) peut être ouvert (validation d'environ 48 h), mais son bac à sable ne servira qu'après une adaptation du connecteur | bac à sable : `Client ID`, `Client secret`. **Jamais** la clé du compte réel de l'entreprise | organisation, transactions, justificatifs en lecture ; adresse de retour | les données du bac à sable | oui : créé tout seul par Lyxal | portail gratuit ; vrai compte dès 9 € HT par mois, payé à l'année 💶 | ✔ 25/12/2026 |
| F3 | **Urssaf — Tiers de prestation (avance immédiate)** `urssaf_tiers_prestation` | 🛑 Vrai service seulement, réservé aux organismes habilités de services à la personne. Écrire à l'adresse d'habilitation indiquée sur la [fiche officielle](https://www.data.gouv.fr/dataservices/api-tiers-de-prestation/) | `Client ID`, `Client secret` | droit « tiers de prestation » | aucune sans accord du CTO : ce sont de vrais particuliers | non | ✉️ gratuit, soumis à habilitation | ✔ 25/12/2026 ; à vérifier : portail Urssaf injoignable depuis notre outil |
| F4 | **Lucca** `lucca` | 🛑 Client seulement ([Lucca](https://www.lucca.fr/)) ; le bac à sable est une option payante et notre connecteur ne l'accepte pas encore | `Client ID`, `Client secret`, nom du compte (`….ilucca.net`) | salariés, départements, établissements en lecture | 2 salariés fictifs | non | ✉️ 💶 [par collaborateur, sur devis](https://www.lucca.fr/tarifs/) | ✔ 25/12/2026 |
| F5 | **Factorial** `factorial` | 🛑 L'environnement de démonstration se demande au commercial de [Factorial](https://factorial.fr/) ([aide](https://apidoc.factorialhr.com/docs/production-and-demo)), mais notre connecteur ne parle qu'au vrai service | `API key` ; `Client ID`, `Client secret` | salariés, congés en lecture et écriture ; adresse de retour | 2 salariés fictifs | non | ✉️ ; dès 5 € par mois et par utilisateur 💶 | ✔ 25/12/2026 |
| F6 | **Spendesk** `spendesk` | 🛑 Le compte de démonstration s'obtient en demandant l'[accès à l'API](https://developer.spendesk.com/reference/getting-access), mais il a une autre adresse que notre connecteur n'accepte pas encore | `Client ID`, `Client secret`, date d'expiration de la clé | lecture : portefeuille, dépenses, fournisseurs | celles de la démonstration | non | ✉️ 💶 sur devis | ✔ 25/12/2026 |
| F7 | **HelloAsso** `helloasso` | 🛑 Il faut une **vraie association** sur [HelloAsso](https://www.helloasso.com/) ; le [site de test](https://dev.helloasso.com/docs/environnements-production-et-sandbox-test) existe mais notre connecteur ne l'accepte pas encore | `Client ID`, `Client secret`, clé de signature des notifications | aucun choix à faire | 1 formulaire gratuit non publié | oui : adresse à coller chez le service | ✉️ gratuit | ◐ 25/12/2026 |
| F8 | **QuickBooks** `quickbooks` | 🛑 Un compte [développeur Intuit](https://developer.intuit.com/) est gratuit, mais ses clés de développement ne servent qu'au bac à sable, que notre connecteur n'accepte pas. Les clés de production demandent un [questionnaire](https://developer.intuit.com/app/developer/qbo/docs/go-live/publish-app/platform-requirements) et une vraie entreprise QuickBooks | `Client ID`, `Client secret` **Production**, numéro de l'entreprise (`Realm ID`), jeton du webhook | **Accounting** ; adresse de retour | 2 clients, 1 facture | oui : adresse à coller chez le service | ✉️ 💶 | ✔ 25/12/2026 ; à vérifier : prix (site injoignable depuis notre outil) |
| F9 | **Procore** `procore` | 🛑 Un compte [développeur Procore](https://developers.procore.com/signup) donne un bac à sable que notre connecteur n'accepte pas encore ; le vrai service est réservé aux clients | `Client ID`, `Client secret`, numéro de l'entreprise | projets, annuaire, documents ; adresse de retour | 1 chantier fictif | non | ✉️ 💶 [sur devis](https://www.procore.com/pricing) | ✔ 25/12/2026 ; à vérifier : conditions du compte développeur |
| F10 | **Inqom** `inqom` | 🛑 Accès à demander à [Inqom](https://www.inqom.com/) : logiciel de cabinets comptables, vrai service seulement | `Client ID`, `Client secret` | données comptables (`apidata`) ; adresse de retour | 1 dossier comptable fictif | non | ✉️ prix à demander | ✔ 25/12/2026 ; à vérifier : conditions d'accès |
| F11 | **Fintecture (paiement par virement)** `fintecture` | 🛑 L'[inscription](https://console.fintecture.com/auth/signup) donne un bac à sable que notre connecteur n'accepte pas ; la production demande un dossier d'entreprise (réponse sous 48 h ouvrées) et ferait de **vrais virements** | `app_id`, `app_secret`, clé privée de l'application | application **PIS** (paiement) | aucune avant accord | non | ✉️ prix à demander | ✔ 25/12/2026 |
| F12 | **Alma (paiement en plusieurs fois)** `alma` | 🛑 Compte marchand réel ([Alma](https://almapay.com/)) ; le tableau de bord de test existe mais notre connecteur ne l'accepte pas encore | `Clé d'API` (`sk_live_…`), **à ne créer que sur accord** | aucun choix à faire | aucune avant accord : vrais paiements | non | ✉️ prix à demander | ✔ 25/12/2026 ; à vérifier : conditions du compte marchand |
| F13 | **Ankorstore** `ankorstore` | 🛑 Compte de marque réel sur [Ankorstore](https://www.ankorstore.com/) ; application dans l'espace « Integrations » | `Client ID`, `Client secret`, secret du webhook | aucun choix à faire | 2 produits non publiés | oui : adresse à coller chez le service | ✉️ prix à demander | ✔ 25/12/2026 ; à vérifier : acceptation d'une marque d'essai |
| F14 | **Weezevent (billetterie)** `weezevent` | Un compte gratuit [Weezevent](https://weezevent.com/fr/), puis demander au support un accès à l'API | `Client ID`, `Client secret`, numéro de l'organisation | billetterie en lecture | 1 événement gratuit non publié | non | ✉️ compte sans abonnement | ✔ 25/12/2026 ; à vérifier : délai du support |
| F15 | **Taleez (recrutement)** `taleez` | Demander un accès d'essai à [Taleez](https://taleez.com/) | `Clé secrète` d'API | offres et candidats en lecture et écriture | 1 offre non publiée, 2 candidats fictifs | non | ✉️ prix non affiché | ✔ 25/12/2026 |
| F16 | **iAdvize** `iadvize` | Demander un accès d'essai à [iAdvize](https://www.iadvize.com/fr/demo) | adresse et mot de passe d'un **utilisateur réservé aux essais** | utilisateur administrateur | 1 projet d'essai, 1 conversation | non | ✉️ 💶 sur contrat | ✔ 25/12/2026 ; à vérifier : existence d'un accès d'essai |

**Modèle de demande ✉️** (sans joindre de document ; relance unique après 7 jours sans réponse) : *« Bonjour,
nous développons un logiciel de gestion et souhaitons tester la connexion à votre API avec des
données fictives. Proposez-vous un compte de démonstration ou un bac à sable, à quelles conditions et
à quel prix ? Merci. »*

### 7.G Ce que cela peut coûter

| Dépense | Montant relevé | Nécessaire ? |
| :--- | :--- | :--- |
| Domaine d'essai (0.4) | ≈ 10 à 15 € par an | oui |
| Serveur d'essai (0.5) | ≈ 10 à 20 € par mois | oui, le temps des essais |
| Stockage S3 (0.8) | quelques centimes par mois | oui |
| Crédit SMS Brevo (2.1) | quelques € | oui, pour tester les SMS |
| Apple Developer (2.12) | ≈ 99 € par an | au choix du CTO |
| Google Workspace, Microsoft 365 | après l'essai ; prix à vérifier | au choix du CTO |
| Vague E | 0 € si les essais tiennent dans le délai | à éviter |
| Vague F | Qonto 108 € HT par an, PayFit 27 € par mois et par collaborateur, Factorial dès 5 € par mois et par utilisateur ; les autres sur devis ou à vérifier | au choix du CTO, ligne par ligne |

Dépense nécessaire : **environ 130 à 255 € sur un an** (domaine et serveur), plus les SMS ; moins si le
serveur est arrêté après les essais.

---

## 8. Ce que Claude vérifiera

Pour information : l'apprenti n'a rien à faire ici, sauf rester joignable quand un écran d'accord doit
être validé.

**Le parcours commun à tous les connecteurs**

1. **Connexion** : l'accès est accepté et le bon compte s'affiche.
2. **Lecture** : retrouver une donnée fictive.
3. **Écriture** : créer puis modifier une donnée fictive (sauf services en lecture seule).
4. **Grande liste** : aller au-delà de la première page, sans oubli ni doublon.
5. **Erreur volontaire** : une demande fausse, puis une clé fausse ; le message doit être clair.
6. **Webhook**, quand la ligne le prévoit : l'alerte arrive une seule fois, une fausse est refusée.
7. **Suppression** : effacer ce qui a été créé, puis couper la connexion.

Paiement, envoi de message et suppression ne se font **que dans des comptes d'essai**, vers nos
propres boîtes et téléphones.

| Vague | Ce qui est essayé |
| :-: | :--- |
| 0 | serveur joignable, domaine et DNSSEC, port 25 ouvert, fichiers écrits et relus |
| 1 | courriers reçus et envoyés avec Gmail, Outlook et Yahoo ; logiciels de messagerie ; anti-spam |
| 2 | un message réel par canal, un retour d'échec, une désinscription |
| A | connexion, lecture, grande liste, erreur (pas d'écriture : services publics) |
| B, C, D | les 7 points ; en C, aussi l'écran d'accord, le renouvellement et la coupure de l'accès |
| E | les 7 points, tous dans la durée de l'essai |
| F | selon l'accord du CTO : bac à sable d'abord ; sur un compte réel, points 1, 2, 4 et 5 seulement |

**Points à confirmer, connecteur par connecteur** (relevés dans la documentation du projet ; ils
s'ajoutent au parcours commun)

| Connecteur | À confirmer |
| :--- | :--- |
| Vague A | rien de particulier : parcours commun |
| Brevo | le webhook se crée et se supprime tout seul |
| INSEE — Sirene, La bonne alternance, Webstat | rien de particulier : parcours commun |
| INPI | durée de la connexion ; ce qui se passe à la deuxième connexion ; noms des filtres de date |
| Scaleway | le droit de lire IAM suffit ; forme des erreurs ; taille des pages |
| WooCommerce | la requête de contrôle envoyée à la création du webhook ; effets des extensions |
| OVHcloud | connexion par compte de service ; politique IAM nécessaire ; durée de la connexion |
| Infomaniak | limite de 60 appels par minute ; fin des listes ; forme de trois listes ; droits du jeton |
| Mailgun | formulaires simples acceptés |
| Mailjet | tri et pages ; fin des listes ; erreurs ; région États-Unis |
| MailerLite | bornes des tailles de page |
| Sendcloud | droits de l'application ; page suivante ; documents d'un colis ; secret du webhook |
| Boxtal | documents ; erreurs ; débit ; signature des alertes (à étudier) |
| Jotform | forme des réponses ; débit |
| Typeform | l'adresse européenne `api.typeform.eu` n'est pas proposée : à noter si le compte en dépend |
| Grist | refus de certaines opérations par OAuth ; tables internes |
| Trello | clé et jeton créés à la main, envoyés dans l'en-tête |
| Algolia | identifiant en minuscules ; serveurs de secours |
| PostHog | listes de personnes et de groupes ; droits de la clé |
| Hunter | toute la description, et le refus quand on va trop vite |
| Fathom | liens dans les comptes rendus ; longues transcriptions |
| Cal.com | portées des opérations publiques ; versions de l'API par opération ; secret du webhook |
| Attio | attente demandée quand on va trop vite ; dix opérations sans droit documenté |
| Bitly | connexion par application ; liens contenant une barre oblique |
| Tally, Baserow, Dropcontact | rien de particulier : parcours commun |
| Google | **en premier** : une liste vide (Gmail, Contacts, Drive), une connexion limitée à Sheets, le partage d'un fichier Drive ; puis droits du compte de service et suivi de l'agenda |
| Slack | page suivante des listes |
| Légifrance | adresse et point de connexion de production |
| Judilibre | rien de particulier : parcours commun |
| GitHub, Notion, Dropbox, Klaviyo | rien de particulier : parcours commun (les trois sortes d'accès pour GitHub) |
| Airtable | débit ; identité du compte |
| Calendly | échange du code de connexion ; secret de signature du webhook |
| Asana | première poignée de main du webhook ; reprise des alertes |
| ClickUp | jeton OAuth ; tailles de page ; vues ; couleurs d'étiquettes |
| Todoist | droits accordés |
| Linear | coût des grandes requêtes ; débit |
| Discord | débit |
| Webflow | droits sur les offres d'emploi et les redirections |
| Zoho CRM | coupure de l'accès ; écran d'accord redemandé ; droit sur les étiquettes |
| Mailchimp | signature du webhook ; première réponse du compte |
| Zoom | anciens et nouveaux droits ; identifiants contenant une barre oblique |
| Figma | renouvellement de la connexion ; listes de webhooks ; code d'erreur d'un jeton refusé |
| Stripe | écriture des devises (majuscules ou minuscules) |
| Microsoft | **en premier** : une ligne SharePoint, une plage Excel, une pièce jointe Outlook, un téléchargement OneDrive, la modification d'une tâche Planner ; puis suivi du courrier dossier par dossier |
| Chorus Pro | connexion et droit `openid` ; recherche sans critère ; refus rendus dans une réponse « réussie » ; taille des fichiers ; quotas |
| Swan | refus rendus par la banque ; signature et contenu du webhook ; jeton de projet ou d'utilisateur ; fin des listes ; débit |
| Bridge | connexion d'un utilisateur ; dernière page ; durée de la connexion |
| SumUp | fin de la liste des ventes ; droits ; erreurs ; débit |
| HubSpot | opérations refusées par OAuth |
| Shopify | le webhook se crée tout seul |
| Pipedrive | droits ; nom obligatoire du webhook |
| monday.com | échange du code de connexion ; coût des requêtes ; pages |
| Intercom | listes séparées par des virgules ; suite d'une recherche |
| Box | droits sur les hubs et les métadonnées ; listes répétées ; rang maximal |
| Chargebee | regroupement des résultats |
| WhatsApp | attribution d'un utilisateur au compte |
| Pennylane | le webhook se crée tout seul |
| Yousign | rien de particulier : parcours commun dans le bac à sable |
| Sellsy | demande de connexion ; fin des listes ; identité de l'utilisateur |
| Axonaut | débit |
| Evoliz | réponse de connexion ; deuxième connexion ; dernière page |
| Abby | dernière page ; débit |
| Twilio | réponses de vérification et de recherche de numéro |
| SendGrid | pages suivantes en région Europe ; statistiques par catégorie ; clé restreinte |
| Zendesk | droits fins |
| Freshdesk | champs selon l'offre ; 50 appels par minute pendant l'essai |
| Freshservice | toute la description ; taille des pages ; groupes avec approbation ; lieux |
| Ringover | clé envoyée seule ; région États-Unis ; fin des listes ; grands numéros |
| Front | pages suivantes ; réponse de connexion ; débit |
| ActiveCampaign | comptes dont l'adresse n'est pas en `api-us1.com` : **vérifier l'`API URL` dès l'ouverture**, les autres sont refusés ; taille des pages |
| lemlist | clé sans nom d'utilisateur ; liste des campagnes ; fin des listes ; reprise d'un prospect |
| Livestorm | sécurité de la connexion ; droits ; débit |
| Agorapulse | essai de connexion ; suite des listes ; erreurs ; débit |
| Acuity | contenu des réponses |
| BambooHR | fin de la liste des candidatures ; types de formation. ⚠️ **Une seule** erreur volontaire : plusieurs clés refusées coupent l'accès |
| SurveyMonkey | **toute la description** (écrite depuis la documentation) ; adresse de la région ; droits réservés aux offres payantes |
| PandaDoc | adresse de la région européenne ; débit ; une clé Sandbox suffit |
| PayFit | signature et forme des alertes |
| Qonto | le webhook se crée tout seul |
| Urssaf | adresse de l'API ; façon de se connecter ; recherche sans critère |
| Lucca | rien de particulier : parcours commun |
| Factorial | sécurité de la connexion ; suite des listes ; débit |
| Spendesk | total par page ; connexion ; droits |
| HelloAsso | page vide en fin d'annuaire ; renouvellement ; articles vendus |
| QuickBooks | réponses de création et de suppression ; forme des alertes ; champs selon le pays |
| Procore | débit ; renouvellement ; erreurs ; filtres de date ; listes |
| Inqom | connexion ; droits ; durée ; dates |
| Fintecture | droit `pis` ; durée de la connexion ; heure du serveur ; clé ; signature refusée ; dernière page ; débit |
| Alma | réponses, que sa documentation ne décrit pas |
| Ankorstore | droit global ; signature ; fin des listes ; écritures groupées ; débit |
| Weezevent | réponse de l'essai ; listes ; droits |
| Taleez | droits de la clé ; erreurs |
| iAdvize | connexion ; 10 connexions par minute au plus ; taille des pages |

---

## 9. Tableau de suivi

Une ligne par compte. Copier ce tableau dans une note partagée avec le CTO ou lui faire cocher ici.
**Ne jamais écrire de mot de passe ou de clé dans ce tableau.** Écrire « bloqué : raison » dans la
remarque si besoin.

### Vagues 0 à 2

| N° | Fait | Date | Rangé dans le gestionnaire | 2FA activée | Remarque (sans secret) |
| :-: | :-: | :-: | :-: | :-: | :--- |
| 0.1 Gestionnaire | ☐ | | — | ☐ | |
| 0.2 Adresse d'essai | ☐ | | ☐ | ☐ | |
| 0.3 et B4 Scaleway `scaleway` | ☐ | | ☐ | ☐ | clé du connecteur (B) : ☐ |
| 0.4 Domaine 💶 | ☐ | | — | — | DNSSEC activé : ☐ |
| 0.5 Serveur 💶 | ☐ | | ☐ | — | |
| 0.6 Port 25 | ☐ | | — | — | demande le … / réponse le … |
| 0.7 Clés Scaleway | ☐ | | ☐ | — | |
| 0.8 Stockage S3 | ☐ | | ☐ | — | |
| 1.2 Outlook.com | ☐ | | ☐ | ☐ | |
| 1.3 Yahoo | ☐ | | ☐ | ☐ | |
| 1.4 Logiciels | ☐ | | — | — | appareils disponibles : … |
| 1.6 Spamhaus DQS | ☐ | | ☐ | ☐ | conditions lues par le CTO : ☐ |
| 2.1 et B1 Brevo `brevo` | ☐ | | ☐ | ☐ | |
| 2.2 et B10 Mailgun `mailgun` | ☐ | | ☐ | ☐ | |
| 2.3 Postmark | ☐ | | ☐ | ☐ | |
| 2.4 Resend | ☐ | | ☐ | ☐ | |
| 2.5 et E7 Twilio ⏳ `twilio` | ☐ | | ☐ | ☐ | ouvert le … / fin le … |
| 2.6 Vonage | ☐ | | ☐ | ☐ | |
| 2.7 et C2 Slack `slack` | ☐ | | ☐ | ☐ | application créée : ☐ |
| 2.8 et C13 Discord `discord` | ☐ | | ☐ | ☐ | robot créé : ☐ |
| 2.9 Telegram | ☐ | | ☐ | ☐ | |
| 2.11 Firebase | ☐ | | ☐ | — | |
| 2.12 Apple 💶 | ☐ | | ☐ | ☐ | accord du CTO : ☐ |

### Vague A — à cocher par Claude

| N° | Essayé | Date | Remarque |
| :-: | :-: | :-: | :--- |
| A1 Recherche d'entreprises (État) `recherche_entreprises` | ☐ | | |
| A2 Communes, départements, régions `api_geo` | ☐ | | |
| A3 Adresses et cartes (IGN) `geoplateforme` | ☐ | | |
| A4 Cadastre et urbanisme (IGN) `api_carto` | ☐ | | |
| A5 Jours fériés `jours_feries` | ☐ | | |
| A6 Marchés publics (BOAMP) `boamp` | ☐ | | |
| A7 Annonces commerciales (BODACC) `bodacc` | ☐ | | |
| A8 ADEME (artisans RGE, diagnostics énergie) `data_ademe` | ☐ | | |
| A9 Référentiel national des bâtiments `rnb` | ☐ | | |
| A10 Base nationale des bâtiments `bdnb` | ☐ | | |
| A11 Simulateurs de l'Urssaf `mon_entreprise` | ☐ | | |
| A12 Statistiques de l'Urssaf `open_urssaf` | ☐ | | |
| A13 Données du ministère de l'Économie `data_economie` | ☐ | | |
| A14 Information financière des sociétés cotées `info_financiere` | ☐ | | |
| A15 Associations et annonces légales `journal_officiel` | ☐ | | |
| A16 Annuaire de l'administration `annuaire_administration` | ☐ | | |
| A17 Codes postaux (La Poste) `data_laposte` | ☐ | | |
| A18 Codes officiels de l'INSEE `insee_metadonnees` | ☐ | | |
| A19 Chiffres de l'INSEE `insee_melodi` | ☐ | | |
| A20 Séries de l'INSEE (indices) `insee_series` | ☐ | | |
| A21 Connecteur générique (n'importe quelle API) `http` | ☐ | | |
| A22 Réception générique d'alertes `webhook` | ☐ | | |

### Vague B — compte gratuit et clé

Déjà suivis plus haut avec leur compte commun : B1 Brevo (ligne 2.1), B4 Scaleway (ligne 0.3), B10 Mailgun (ligne 2.2).

| N° | Fait | Date | Rangé dans le gestionnaire | 2FA activée | Données fictives | Remarque (sans secret) |
| :-: | :-: | :-: | :-: | :-: | :-: | :--- |
| B2 INSEE — Sirene `insee_sirene` | ☐ | | ☐ | ☐ | — |  |
| B3 INPI — Registre national des entreprises `inpi_rne` | ☐ | | ☐ | ☐ | — |  |
| B5 WooCommerce `woocommerce` | ☐ | | ☐ | ☐ | ☐ | boutique installée par Claude : ☐ |
| B6 OVHcloud `ovhcloud` | ☐ | | ☐ | ☐ | — |  |
| B7 Infomaniak `infomaniak` | ☐ | | ☐ | ☐ | — |  |
| B8 La bonne alternance `la_bonne_alternance` | ☐ | | ☐ | ☐ | — |  |
| B9 Banque de France — Webstat `webstat` | ☐ | | ☐ | ☐ | — |  |
| B11 Mailjet `mailjet` | ☐ | | ☐ | ☐ | ☐ |  |
| B12 MailerLite `mailerlite` | ☐ | | ☐ | ☐ | ☐ |  |
| B13 Sendcloud `sendcloud` | ☐ | | ☐ | ☐ | ☐ |  |
| B14 Boxtal `boxtal` | ☐ | | ☐ | ☐ | ☐ |  |
| B15 Jotform `jotform` | ☐ | | ☐ | ☐ | ☐ |  |
| B16 Tally `tally` | ☐ | | ☐ | ☐ | ☐ |  |
| B17 Typeform `typeform` | ☐ | | ☐ | ☐ | ☐ |  |
| B18 Grist `grist` | ☐ | | ☐ | ☐ | ☐ |  |
| B19 Baserow `baserow` | ☐ | | ☐ | ☐ | ☐ |  |
| B20 Trello `trello` | ☐ | | ☐ | ☐ | ☐ |  |
| B21 Algolia `algolia` | ☐ | | ☐ | ☐ | ☐ |  |
| B22 PostHog `posthog` | ☐ | | ☐ | ☐ | ☐ |  |
| B23 Hunter `hunter` | ☐ | | ☐ | ☐ | — |  |
| B24 Dropcontact `dropcontact` | ☐ | | ☐ | ☐ | ☐ |  |
| B25 Fathom `fathom` | ☐ | | ☐ | ☐ | ☐ |  |
| B26 Cal.com `cal_com` | ☐ | | ☐ | ☐ | ☐ |  |
| B27 Attio `attio` | ☐ | | ☐ | ☐ | ☐ |  |
| B28 Bitly `bitly` | ☐ | | ☐ | ☐ | ☐ |  |

### Vague C — application à déclarer

Déjà suivis plus haut avec leur compte commun : C2 Slack (ligne 2.7), C13 Discord (ligne 2.8).

| N° | Fait | Date | Rangé dans le gestionnaire | 2FA activée | Données fictives | Remarque (sans secret) |
| :-: | :-: | :-: | :-: | :-: | :-: | :--- |
| C1 Google (Gmail, Agenda, Drive, Contacts…) `google` | ☐ | | ☐ | ☐ | ☐ | Workspace ⏳ plus tard |
| C3 PISTE — Légifrance et Judilibre `legifrance` `judilibre` | ☐ | | ☐ | ☐ | — | sert aussi à Chorus Pro |
| C4 GitHub `github` | ☐ | | ☐ | ☐ | ☐ |  |
| C5 Notion `notion` | ☐ | | ☐ | ☐ | ☐ |  |
| C6 Dropbox `dropbox` | ☐ | | ☐ | ☐ | ☐ | Business ⏳ plus tard |
| C7 Airtable `airtable` | ☐ | | ☐ | ☐ | ☐ |  |
| C8 Calendly `calendly` | ☐ | | ☐ | ☐ | ☐ |  |
| C9 Asana `asana` | ☐ | | ☐ | ☐ | ☐ |  |
| C10 ClickUp `clickup` | ☐ | | ☐ | ☐ | ☐ |  |
| C11 Todoist `todoist` | ☐ | | ☐ | ☐ | ☐ |  |
| C12 Linear `linear` | ☐ | | ☐ | ☐ | ☐ |  |
| C14 Webflow `webflow` | ☐ | | ☐ | ☐ | ☐ |  |
| C15 Zoho CRM `zoho_crm` | ☐ | | ☐ | ☐ | ☐ |  |
| C16 Mailchimp `mailchimp` | ☐ | | ☐ | ☐ | ☐ |  |
| C17 Klaviyo `klaviyo` | ☐ | | ☐ | ☐ | ☐ |  |
| C18 Zoom `zoom` | ☐ | | ☐ | ☐ | ☐ |  |
| C19 Figma `figma` | ☐ | | ☐ | ☐ | ☐ |  |

### Vague D — bac à sable

| N° | Fait | Date | Rangé dans le gestionnaire | 2FA activée | Données fictives | Remarque (sans secret) |
| :-: | :-: | :-: | :-: | :-: | :-: | :--- |
| D1 Stripe `stripe` | ☐ | | ☐ | ☐ | ☐ | mode test seulement |
| D2 Microsoft 365 `microsoft` | ☐ | | ☐ | ☐ | ☐ | programme accepté : ☐ |
| D3 Chorus Pro (qualification) `chorus_pro` | ☐ | | ☐ | ☐ | ☐ | compte technique créé : ☐ |
| D4 Swan (banque) `swan` | ☐ | | ☐ | ☐ | ☐ |  |
| D5 Bridge (comptes bancaires) `bridge` | ☐ | | ☐ | ☐ | ☐ |  |
| D6 SumUp `sumup` | ☐ | | ☐ | ☐ | ☐ |  |
| D7 HubSpot `hubspot` | ☐ | | ☐ | ☐ | ☐ |  |
| D8 Shopify `shopify` | ☐ | | ☐ | ☐ | ☐ |  |
| D9 Pipedrive `pipedrive` | ☐ | | ☐ | ☐ | ☐ |  |
| D10 monday.com `monday` | ☐ | | ☐ | ☐ | ☐ |  |
| D11 Intercom `intercom` | ☐ | | ☐ | ☐ | ☐ |  |
| D12 Box `box` | ☐ | | ☐ | ☐ | ☐ |  |
| D13 Chargebee `chargebee` | ☐ | | ☐ | ☐ | ☐ |  |
| D14 WhatsApp `whatsapp` | ☐ | | ☐ | ☐ | ☐ |  |
| D15 PandaDoc `pandadoc` | ☐ | | ☐ | ☐ | ☐ |  |

### Vague E — ⏳ sur ordre

Déjà suivis plus haut avec leur compte commun : E7 Twilio (ligne 2.5).

| N° | Fait | Date | Rangé dans le gestionnaire | 2FA activée | Données fictives | Remarque (sans secret) |
| :-: | :-: | :-: | :-: | :-: | :-: | :--- |
| E1 Pennylane `pennylane` | ☐ | | ☐ | ☐ | ☐ | ouvert le … / fin le … ; demande partenaire le … |
| E2 Yousign (devient Youtrust) `yousign` | ☐ | | ☐ | ☐ | ☐ | ouvert le … / fin le … |
| E3 Sellsy `sellsy` | ☐ | | ☐ | ☐ | ☐ | ouvert le … / fin le … |
| E4 Axonaut `axonaut` | ☐ | | ☐ | ☐ | ☐ | ouvert le … / fin le … |
| E5 Evoliz `evoliz` | ☐ | | ☐ | ☐ | ☐ | ouvert le … / fin le … |
| E6 Abby `abby` | ☐ | | ☐ | ☐ | ☐ | ouvert le … / fin le … |
| E8 SendGrid `sendgrid` | ☐ | | ☐ | ☐ | ☐ | ouvert le … / fin le … |
| E9 Zendesk `zendesk` | ☐ | | ☐ | ☐ | ☐ | ouvert le … / fin le … |
| E10 Freshdesk `freshdesk` | ☐ | | ☐ | ☐ | ☐ | ouvert le … / fin le … |
| E11 Freshservice `freshservice` | ☐ | | ☐ | ☐ | ☐ | ouvert le … / fin le … |
| E12 Ringover `ringover` | ☐ | | ☐ | ☐ | ☐ | ouvert le … / fin le … |
| E13 Front `front` | ☐ | | ☐ | ☐ | ☐ | ouvert le … / fin le … |
| E14 ActiveCampaign `activecampaign` | ☐ | | ☐ | ☐ | ☐ | ouvert le … / fin le … ; adresse en `api-us1.com` : ☐ |
| E15 lemlist `lemlist` | ☐ | | ☐ | ☐ | ☐ | ouvert le … / fin le … |
| E16 Livestorm `livestorm` | ☐ | | ☐ | ☐ | ☐ | ouvert le … / fin le … |
| E17 Agorapulse `agorapulse` | ☐ | | ☐ | ☐ | ☐ | ouvert le … / fin le … |
| E18 Acuity Scheduling `acuity` | ☐ | | ☐ | ☐ | ☐ | ouvert le … / fin le … |
| E19 BambooHR `bamboohr` | ☐ | | ☐ | ☐ | ☐ | ouvert le … / fin le … |
| E20 SurveyMonkey `surveymonkey` | ☐ | | ☐ | ☐ | ☐ | ouvert le … / fin le … |

### Vague F — 💶 ✉️ demandes à envoyer

| N° | Fait | Date | Rangé dans le gestionnaire | 2FA activée | Données fictives | Remarque (sans secret) |
| :-: | :-: | :-: | :-: | :-: | :-: | :--- |
| F1 PayFit `payfit` | ☐ | | ☐ | ☐ | ☐ | demande envoyée le … / réponse le … ; accord du CTO pour payer ou brancher : ☐ |
| F2 Qonto `qonto` | ☐ | | ☐ | ☐ | ☐ | demande envoyée le … / réponse le … ; accord du CTO pour payer ou brancher : ☐ |
| F3 Urssaf — Tiers de prestation (avance immédiate) `urssaf_tiers_prestation` | ☐ | | ☐ | ☐ | — | demande envoyée le … / réponse le … ; accord du CTO pour payer ou brancher : ☐ |
| F4 Lucca `lucca` | ☐ | | ☐ | ☐ | ☐ | demande envoyée le … / réponse le … ; accord du CTO pour payer ou brancher : ☐ |
| F5 Factorial `factorial` | ☐ | | ☐ | ☐ | ☐ | demande envoyée le … / réponse le … ; accord du CTO pour payer ou brancher : ☐ |
| F6 Spendesk `spendesk` | ☐ | | ☐ | ☐ | ☐ | demande envoyée le … / réponse le … ; accord du CTO pour payer ou brancher : ☐ |
| F7 HelloAsso `helloasso` | ☐ | | ☐ | ☐ | ☐ | demande envoyée le … / réponse le … ; accord du CTO pour payer ou brancher : ☐ |
| F8 QuickBooks `quickbooks` | ☐ | | ☐ | ☐ | ☐ | demande envoyée le … / réponse le … ; accord du CTO pour payer ou brancher : ☐ |
| F9 Procore `procore` | ☐ | | ☐ | ☐ | ☐ | demande envoyée le … / réponse le … ; accord du CTO pour payer ou brancher : ☐ |
| F10 Inqom `inqom` | ☐ | | ☐ | ☐ | ☐ | demande envoyée le … / réponse le … ; accord du CTO pour payer ou brancher : ☐ |
| F11 Fintecture (paiement par virement) `fintecture` | ☐ | | ☐ | ☐ | — | demande envoyée le … / réponse le … ; accord du CTO pour payer ou brancher : ☐ |
| F12 Alma (paiement en plusieurs fois) `alma` | ☐ | | ☐ | ☐ | — | demande envoyée le … / réponse le … ; accord du CTO pour payer ou brancher : ☐ |
| F13 Ankorstore `ankorstore` | ☐ | | ☐ | ☐ | ☐ | demande envoyée le … / réponse le … ; accord du CTO pour payer ou brancher : ☐ |
| F14 Weezevent (billetterie) `weezevent` | ☐ | | ☐ | ☐ | ☐ | demande envoyée le … / réponse le … ; accord du CTO pour payer ou brancher : ☐ |
| F15 Taleez (recrutement) `taleez` | ☐ | | ☐ | ☐ | ☐ | demande envoyée le … / réponse le … ; accord du CTO pour payer ou brancher : ☐ |
| F16 iAdvize `iadvize` | ☐ | | ☐ | ☐ | ☐ | demande envoyée le … / réponse le … ; accord du CTO pour payer ou brancher : ☐ |

---

## 10. Ce qui se passera ensuite

1. L'apprenti prévient le CTO à la fin de chaque vague.
2. Le CTO demande à Claude (côté projet) de lancer les essais de cette vague. Claude installe
   Lyxal OS sur le serveur d'essai, puis demande chaque clé par le **formulaire sécurisé**.
3. Chaque essai réussi est noté dans le `README.md` du module et retiré de sa feuille de route ;
   chaque vague terminée est retirée de ce plan.

Ordre conseillé des essais : vague 0, puis courrier (vague 1), notifications (vague 2),
connecteurs (vagues A, B, C, D, puis E par petits groupes, et F selon
l'accord du CTO). La vague A peut commencer dès que le serveur est installé.

## 11. Détail technique des essais (pour Claude)

* Courrier : [`crates/lyxal_mail/ROADMAP.md`](../../crates/lyxal_mail/ROADMAP.md), « Essais réels
  à faire » (anti-spam : ligne du lot 11 et `crates/lyxal_mail/implementation_plan.md` §11.4) ;
  hôte : [`apps/lyxal-groupware/ROADMAP.md`](../../apps/lyxal-groupware/ROADMAP.md).
* Hébergeur et DNS : [`crates/lyxal_infra/ROADMAP.md`](../../crates/lyxal_infra/ROADMAP.md),
  ligne « Essais réels ».
* Notifications : [`crates/lyxal_notification/ROADMAP.md`](../../crates/lyxal_notification/ROADMAP.md),
  « Essais réels à faire ».
* Connecteurs : [`crates/lyxal_connect/ROADMAP.md`](../../crates/lyxal_connect/ROADMAP.md),
  « Étape finale — essais réels », et `crates/lyxal_connect/implementation_plan.md` §9.
* Agendas et contacts (modules pas encore construits) :
  [`crates/lyxal_calendar/ROADMAP.md`](../../crates/lyxal_calendar/ROADMAP.md),
  [`crates/lyxal_contacts/ROADMAP.md`](../../crates/lyxal_contacts/ROADMAP.md).
