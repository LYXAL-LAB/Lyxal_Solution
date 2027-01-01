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

**Ce qu'il y a à faire.** Lyxal sait parler à 203 services extérieurs (les « connecteurs »). Pour
vérifier que tout marche en vrai, il faut un compte d'essai chez chacun. 25 n'en demandent pas.

**L'ordre.**

1. Lire les règles de sécurité (§2), faire le **rendez-vous de départ** avec le CTO (§3.1), puis donner
   à Claude la **phrase de départ** (§3).
2. **Vague 0** (§4) : coffre à mots de passe, adresse d'essai, domaine, serveur. Tout le reste en dépend.
3. **Les premiers jours, lancer les accès** : ceux de la vague F (§7.F), puis les demandes pour les prochains
   connecteurs (§7.H, accord du CTO donné le 25 décembre 2026). Les réponses dépendent des éditeurs, donc
   on les lance tôt ; on avance sur le reste en attendant.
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
| 🛑 | pas d'environnement de test connu : ne rien brancher sans accord du CTO |
| 🧪 | un environnement de test existe et **notre connecteur sait l'utiliser** : voir « L'environnement de test » (§7.F) |
| ✔ date | la page a répondu ce jour-là |
| ◐ date | la page refuse les robots ou n'a pas répondu : à ouvrir soi-même au navigateur |
| à vérifier | non confirmé : regarder à l'écran, ne pas supposer |

**Où on en est, en nombre de connecteurs**

| Vague | Pour qui | Connecteurs |
| :--- | :--- | :-: |
| A — rien à créer | Claude seul | 25 |
| B — compte gratuit, simple clé | apprenti | 43 |
| C — compte gratuit, application à déclarer | apprenti | 28 |
| D — bac à sable ou compte développeur | apprenti | 27 |
| E — essai limité ⏳ | apprenti, sur ordre | 40 |
| F — payant ou accès à demander 💶 ✉️ | apprenti pour les demandes, CTO pour le reste | 40 |
| **Total** | | **203** |

En plus : **84 lignes d'accès** pour les prochains connecteurs (§7.H), dont 8 à la décision du CTO.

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

**Déjà décidé par le CTO le 25 décembre 2026** : le domaine et le serveur sont acceptés, et **les
demandes d'accès des §7.F et §7.H sont à envoyer**, sauf les lignes marquées « décision du CTO ». Restent soumis à son accord, ligne par ligne : signer un contrat,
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
| Carte bancaire de test | seulement sur Stripe et PayPlug **en mode test** (les autres services de paiement ont les leurs, §7.D) : `4242 4242 4242 4242`, date future, 3 chiffres au choix |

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
clé 1.6, SpamCop, DNSWL) qu'après l'accord du CTO sur leurs conditions. Le refus et la quarantaine
restent désactivés tant que plus d'un message normal sur 1 000 est classé à tort : sur un corpus
public ancien, on en a mesuré 5 à 9 sur 1 000 (README de `lyxal_mail`, « Lot 11 : conformité et
mesures »).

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

### 7.A Rien à créer — Claude les teste seul (25)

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
| A23 | **Tout portail Opendatasoft** `opendatasoft` | l'adresse de deux portails publics (éducation, énergie) : liste, recherche, page suivante |
| A24 | **Toute instance Data Fair** `data_fair` | l'adresse d'un portail public : jeux de données, lignes, page suivante |
| A25 | **Mews (gestion d'hôtel)** `mews` | l'[environnement de démonstration public](https://docs.mews.com/connector-api/guidelines/environments) (✔ 30/12/2026), avec les jetons que Mews y publie : l'hôtel, les chambres, les réservations modifiées, puis une réservation créée et annulée. **Tout le monde voit ces données** : prénoms et noms inventés (§3.5) seulement |

### 7.B Compte gratuit et simple clé (43)

S'inscrire, créer la clé, la ranger. À faire dès que la vague 0 est finie.

| N° | Service | Quoi créer, et où | À ranger dans le gestionnaire | Droits à cocher | Données fictives | Webhook testé ? | Coût | Vérifié |
| :-: | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| B1 | **Brevo** `brevo` | **Rien de nouveau** : le compte 2.1 ([inscription](https://onboarding.brevo.com/account/register)) | `Clé d'API` | aucun choix à faire | 3 contacts, 1 liste, 1 modèle de courriel | oui : créé tout seul par Lyxal | gratuit ; SMS 💶 (quelques €) | ✔ 25/12/2026 |
| B2 | **INSEE — Sirene** `insee_sirene` | Un compte sur le [portail des API de l'INSEE](https://portail-api.insee.fr/), puis une « application » abonnée à l'API Sirene en accès public | `Clé d'API` de l'application | abonnement à **API Sirene** seulement | aucune : données publiques | non | gratuit | ✔ 25/12/2026 ; à vérifier : libellés exacts du portail. **Essayer après le 5 janvier 2027** : les codes d'activité changent ce jour-là (§8) |
| B3 | **INPI — Registre national des entreprises** `inpi_rne` | Un compte sur [data.inpi.fr](https://data.inpi.fr/register), puis l'accès aux API demandé depuis ce compte ([explications](https://www.inpi.fr/ressources/propriete-intellectuelle/acces-aux-api-et-ftp)) | `Adresse électronique` et `Mot de passe` du compte | accès **API RNE** (et comptes annuels si proposé) | aucune : données publiques, en lecture. L'INPI a aussi un site de test, que notre connecteur sait utiliser (§7.F) : inutile ici | non | gratuit | ◐ 25/12/2026 ; à vérifier : étapes et délai de l'accès à l'API |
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
| B14 | **Boxtal** `boxtal` | 🧪 Un **compte de test** Boxtal, sur un site à part ([inscription de test](https://redirect.boxtal.build/iam/app-redirect/register?app=developer&profile=default&language=fr)) : l'adresse affichée doit finir par `boxtal.build`. Puis une application « API v3 » dans ce compte. Un compte ouvert sur `boxtal.com` n'y marche pas | `Clé d'accès`, `Clé secrète` **du compte de test** ; noter « Environnement : `sandbox` » | application de type **API v3** | 1 adresse fictive, 1 commande d'envoi (de test : elle n'est pas facturée) | non | gratuit | ✔ 25/12/2026 ; à vérifier : écrans du compte de test |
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
| B29 | **Odoo** `odoo` | **Claude installe Odoo 19** sur le serveur d'essai et range l'adresse, l'identifiant et le mot de passe. Se connecter, cliquer sur son nom en haut à droite → Mon profil → Sécurité du compte → « Nouvelle clé API » ([aide](https://www.odoo.com/documentation/19.0/developer/reference/external_api.html)). Donner une durée de 3 mois : c'est le maximum | `Clé API`, adresse du site, date de fin de la clé | aucun choix à faire | 3 clients, 3 produits, 2 devis, 1 facture | non | gratuit (compris dans la vague 0) | à vérifier : libellés des écrans |
| B30 | **PrestaShop** `prestashop` | **Claude installe PrestaShop 9** et range les accès. **Deux clés, dans cet ordre.** ① Paramètres avancés → « API d'administration » → créer un accès : le secret ne s'affiche **qu'une fois**. ② Paramètres avancés → Webservice → l'activer, « Ajouter une clé », « Générer » | ① `Client ID`, `Client Secret` ; ② `Clé du webservice` ; adresse de la boutique | ① produits, catalogue, clients : lecture et écriture ; ② **lecture seule** (colonne GET) | les produits de démonstration, 2 clients, 2 commandes | non | gratuit (compris dans la vague 0) | à vérifier : libellés des écrans |
| B31 | **Dolibarr** `dolibarr` | **Claude installe Dolibarr**, active le module « API / services web REST » et range les accès. Accueil → Utilisateurs → ouvrir l'utilisateur d'essai → Modifier → « Clé pour l'API » → générer, puis enregistrer | `Clé pour l'API`, adresse du site | ceux de l'utilisateur d'essai : tiers, produits, devis, commandes, factures | 3 clients, 3 produits, 1 devis, 1 facture en brouillon | non | gratuit (compris dans la vague 0) | à vérifier : libellés des écrans |
| B32 | **WordPress** `wordpress` | Le site installé pour B5. Se connecter → Comptes → Profil → tout en bas « Mots de passe d'application » → donner le nom `lyxal-essais` → « Ajouter ». Il ne s'affiche **qu'une fois** ; ce n'est pas le mot de passe du site | `Identifiant`, `Mot de passe d'application`, adresse du site | ceux du compte : éditeur ou administrateur | 3 articles, 1 page, 2 commentaires, 1 image | non | gratuit (compris dans la vague 0) | à vérifier : libellés des écrans |
| B33 | **Magento** `magento` | **Claude installe Magento 2.4** et range les accès. Système → Intégrations → « Ajouter une nouvelle intégration » → nom `lyxal-essais` → onglet API : choisir les droits → enregistrer → « Activer » → « Autoriser ». Quatre valeurs s'affichent : **seule** la troisième, « Access Token », sert | `Access Token`, adresse donnée par Claude (elle finit par `/rest/default`) | **toutes les ressources** (boutique d'essai seulement) | 3 produits, 2 clients, 2 commandes | non | gratuit (compris dans la vague 0) | à vérifier : libellés des écrans |
| B34 | **Crisp** `crisp` | Un compte [Crisp](https://app.crisp.chat/initiate/signup/), offre gratuite. Puis Settings → Workspace Settings → Advanced configuration → « API Token » → « Generate Token ». La clé ne s'affiche **qu'une fois** ([aide](https://docs.crisp.chat/guides/rest-api/authentication/website-token/)) | `Identifier`, `Key`, **et** `Website ID` (l'identifiant de l'espace : Settings → Workspace Settings → Setup Instructions) | aucun choix à faire | 1 conversation avec la boîte 0.2, 2 contacts | non | gratuit (2 personnes) | 26/12/2026 ; à vérifier : libellés des écrans |
| B35 | **VosFactures** `vosfactures` | Un compte [VosFactures](https://app.vosfactures.fr/signup) : 30 jours d'essai, puis l'offre gratuite toute seule. Pas à pas ci-dessous | `Code d'autorisation API` ; nom du compte : si l'adresse est `https://atelier.vosfactures.fr`, c'est `atelier` | aucun choix à faire | 2 clients, 2 produits, 1 facture marquée « test » | non : Lyxal relit la liste | gratuit : 3 documents par mois après l'essai | ✔ 30/12/2026 ; à vérifier : API ouverte dans l'offre gratuite |
| B36 | **Moodle** `moodle` | **Claude installe Moodle 4.5** sur le serveur d'essai, active les services web et range l'adresse, l'identifiant et le mot de passe. Pas à pas ci-dessous | `Jeton` du service web, adresse du site | les fonctions que Claude ajoute au service `lyxal-essais` | 2 cours, 3 apprenants, 1 devoir, 1 test | non : Lyxal relit la liste des devoirs | gratuit | ✔ 30/12/2026 ; à vérifier : libellés des écrans, que notre outil n'a pas pu ouvrir |
| B37 | **systeme.io (tunnels de vente)** `systeme_io` | Un compte [systeme.io](https://systeme.io/pricing), offre gratuite sans carte. Pas à pas ci-dessous | clé d'API publique ; secret du webhook | aucun choix à faire | 3 contacts, 2 étiquettes, 1 formation | oui : adresse à coller chez le service | gratuit : 2 000 contacts | ✔ 31/12/2026 ; à vérifier : API ouverte dans l'offre gratuite |
| B38 | **Customer.io (messages automatisés)** `customer_io` | Un compte [Customer.io](https://fly.customer.io/signup), offre **Flex** (« Free to start »), données en **Europe**. Pas à pas ci-dessous | clé privée de l'espace de travail ; clé de signature du webhook ; « Région : `eu` » | tous les droits proposés pour la clé | 3 personnes avec la boîte 0.2, 1 segment, 1 message transactionnel | oui : adresse à coller chez le service | gratuit au départ, payé à l'usage ensuite 💶 : **ne pas donner de carte** | ✔ 31/12/2026 ; à vérifier : ce qui est offert, choix de l'Europe |
| B39 | **smsmode (SMS)** `smsmode` | Un compte [smsmode](https://ui.smsmode.com/register), « Essai gratuit ». Pas à pas ci-dessous | clé d'API | aucun choix à faire | 1 SMS vers le téléphone de l'entreprise, 1 réponse | non : Lyxal relit les réponses | SMS offerts à l'inscription : nombre non affiché ; ensuite 💶 | ✔ 31/12/2026 ; à vérifier : SMS offerts |
| B40 | **Octopush (SMS)** `octopush` | Un compte [Octopush](https://client.octopush.com/fr/registration/). Pas à pas ci-dessous | identifiant (`api-login`), clé d'API (`api-key`) ; secret choisi pour l'alerte | aucun choix à faire | 1 SMS vers le téléphone de l'entreprise, 2 contacts | oui, si un en-tête peut être ajouté | crédit offert non affiché ; ensuite 💶 | ◐ 31/12/2026 |
| B41 | **PDFMonkey (création de PDF)** `pdfmonkey` | Un compte [PDFMonkey](https://dashboard.pdfmonkey.io/register). Pas à pas ci-dessous | clé d'API (`API key`) | aucun choix à faire | 1 modèle, 2 documents créés | non : Lyxal relit la liste | gratuit : 20 documents par mois, après 30 jours d'essai ([prix](https://pdfmonkey.io/pricing)) | ✔ 01/01/2027 ; à vérifier : libellés des écrans |
| B42 | **DocuSeal (signature)** `docuseal` | 🧪 Un compte [DocuSeal](https://docuseal.com/sign_up), région Europe, en **mode test**. Pas à pas ci-dessous | clé d'API du mode test ; « Région : `eu` » | aucun choix à faire | 1 modèle, 1 document d'essai à signer par la boîte 0.2 | non : Lyxal relit la liste | gratuit en mode test ; en réel, 0,20 $ par document 💶 | ✔ 01/01/2027 ; à vérifier : libellés des écrans |
| B43 | **Dropbox Sign (signature)** `dropbox_sign` | 🧪 Un compte [Dropbox Sign](https://app.hellosign.com/account/signUp), pour le **mode d'essai** de l'API ([prix](https://sign.dropbox.com/products/dropbox-sign-api/pricing)). Pas à pas ci-dessous | clé d'API (`API key`) | aucun choix à faire | 1 modèle, 1 document d'essai à signer par la boîte 0.2 | non | mode d'essai gratuit, sans valeur légale ; en réel 💶 | ✔ 01/01/2027 ; à vérifier : libellés des écrans |

#### VosFactures, pas à pas (B35)

1. Ouvrir la page d'inscription de la ligne et remplir avec l'adresse d'essai et une entreprise **fictive** (§3.5).
2. Choisir un nom de compte court, par exemple `lyxal-essais`. Il devient le début de l'adresse du site : le noter dans
   le coffre.
3. Ne donner aucune carte bancaire. Au bout de 30 jours, le compte passe seul à l'offre gratuite.
4. Aller dans **Paramètres** → **Paramètres du compte** → **Intégration**. Copier « Code d'autorisation API » dans le
   coffre.
5. Créer 2 clients et 2 produits fictifs. L'adresse électronique des clients est **la boîte 0.2**, jamais celle d'une
   vraie personne : une facture peut partir par courriel.
6. Ne pas relier de banque, ne pas activer la facturation électronique réelle.
7. Vérifier : le coffre contient le nom du compte et le code.

#### Moodle, pas à pas (B36)

Le [site de démonstration public](https://sandbox.moodledemo.net/) de Moodle ne convient pas : il s'efface toutes les
heures et tout le monde y voit tout.

1. Attendre que Claude donne l'adresse du site d'essai, puis se connecter avec le compte administrateur du coffre.
2. Créer 2 cours et 3 apprenants fictifs (§3.5). Dans un cours, ajouter un devoir et un test.
3. Aller dans **Administration du site** → **Serveur** → **Services web** → **Gérer les jetons** (« Manage tokens »).
4. « Créer un jeton » : choisir l'utilisateur d'essai et le service `lyxal-essais`. Copier le jeton dans le coffre.
5. Un apprenant fictif remet un devoir : se connecter avec son compte dans une fenêtre privée, ouvrir le devoir, écrire une
   ligne, enregistrer.
6. Vérifier : le coffre contient le jeton et l'adresse du site.

#### systeme.io, Customer.io, smsmode et Octopush, pas à pas (B37 à B40)

Ces services envoient de vrais messages. **N'écrire qu'à la boîte 0.2 et au téléphone de l'entreprise.** Aucune carte bancaire : si elle
est exigée, s'arrêter et le noter. Les noms des boutons peuvent différer : noter ceux de l'écran.

**B37 — systeme.io**

1. S'inscrire avec l'adresse d'essai, offre gratuite.
2. Créer 3 contacts inventés et 2 étiquettes (`essai-a`, `essai-b`).
3. Dans les réglages du profil, chercher la partie des clés d'API publiques. Créer la clé `lyxal-essais`, la copier dans le coffre.
4. Dans la partie des webhooks, attendre Claude : il donne l'adresse. Inventer un long secret, le mettre dans le coffre et dans la page.
5. Vérifier : une clé et un secret dans le coffre, 3 contacts visibles.

**B38 — Customer.io**

1. S'inscrire avec l'adresse d'essai. Si l'écran demande où garder les données, choisir **Europe**.
2. Créer un espace de travail nommé `lyxal-essais`. N'y mettre que des personnes inventées, à l'adresse de la boîte 0.2.
3. Dans les réglages du compte, ouvrir les clés d'API et créer une clé **privée** pour cet espace. Elle peut n'être montrée qu'une fois.
4. Ne prendre ni clé « Track » ni clé de source : le connecteur attend la clé privée.
5. Le webhook se règle avec Claude. Copier alors sa clé de signature dans le coffre.
6. Vérifier : deux valeurs dans le coffre et la note « Région : `eu` ».

**B39 — smsmode**

1. S'inscrire. Noter le nombre de SMS offerts.
2. Dans l'espace client, créer une clé d'API nommée `lyxal-essais`, la copier dans le coffre.
3. Ne rien envoyer soi-même : Claude envoie **un** SMS au téléphone de l'entreprise, puis on y répond « Oui ».
4. Vérifier : la réponse est visible dans smsmode.

**B40 — Octopush**

1. S'inscrire. Noter le crédit offert.
2. Dans l'espace client, partie API, copier l'identifiant et la clé dans le coffre.
3. Chercher où régler l'adresse des alertes (réponses, états). **Noter si un en-tête peut y être ajouté** : c'est la question à résoudre.
4. Ne rien envoyer soi-même. Ne pas lancer de recherche de numéro : elle est facturée.
5. Vérifier : deux valeurs dans le coffre, la réponse à la question du point 3 notée.

#### PDFMonkey, DocuSeal et Dropbox Sign, pas à pas (B41 à B43)

Une demande de signature part par courriel. **N'écrire qu'à la boîte 0.2.** Le document est un PDF inventé, intitulé « ESSAI, sans
valeur ». Ne jamais y mettre un vrai contrat ni un vrai nom. Les noms des boutons peuvent différer : noter ceux de l'écran.

**B41 — PDFMonkey**

1. S'inscrire avec l'adresse d'essai. Aucune carte n'est demandée ; sinon, s'arrêter.
2. Créer un modèle nommé `lyxal-essais`, avec une phrase et une variable pour un nom inventé.
3. Ouvrir les réglages du compte, trouver la clé d'API (« API key ») et la copier dans le coffre.
4. Vérifier : la clé est dans le coffre, le modèle est visible. Ne pas créer de série de documents : l'offre gratuite en compte 20 par mois.

**B42 — DocuSeal**

1. S'inscrire. Choisir la région **Europe** (« EU Cloud ») et écrire « Région : `eu` » dans le coffre.
2. Passer en **mode test** (« Test mode »). C'est lui qui est gratuit : un envoi en mode réel est payant.
3. Créer un modèle avec le PDF d'essai et un champ de signature.
4. Ouvrir la partie API de la console, vérifier que le mode test est actif, puis copier la clé dans le coffre.
5. Vérifier : la clé et la région sont notées. Ne rien envoyer soi-même.

**B43 — Dropbox Sign**

1. S'inscrire avec l'adresse d'essai. Ne choisir aucune offre payante, ne donner aucune carte.
2. Créer un modèle avec le PDF d'essai et un signataire.
3. Dans les réglages, ouvrir la partie **API** et créer une clé nommée `lyxal-essais`. La copier dans le coffre.
4. Écrire à côté : « mode d'essai seulement (`test_mode`) ». Claude l'active à chaque envoi.
5. Vérifier : la clé est dans le coffre, le modèle est visible.

### 7.C Compte gratuit et application à déclarer (28)

Une étape de plus : déclarer une application avec l'adresse de retour (§4). Ne jamais la publier ni la
soumettre à validation : le mode « test », « brouillon » ou « privé » suffit. Quand une ligne cite un
jeton **et** une application, créer les deux.

| N° | Service | Quoi créer, et où | À ranger dans le gestionnaire | Droits à cocher | Données fictives | Webhook testé ? | Coût | Vérifié |
| :-: | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| C1 | **Google (Gmail, Agenda, Drive, Contacts…)** `google` | Avec le compte 0.2, dans [Google Cloud](https://console.cloud.google.com/) : projet `lyxal-essais`, écran de consentement en mode « Test » avec la boîte 0.2 comme testeur, client OAuth « Application Web ». **Ne pas** créer un autre compte Google. Plus tard ⏳ 💶 : [Google Workspace](https://workspace.google.com/pricing) d'essai pour le compte de service et Google Chat | `ID client`, `Code secret du client` ; plus tard le fichier JSON du compte de service | activer les API **Gmail, Calendar, Drive, People** ; adresse de retour | 3 courriels, 2 rendez-vous, 3 fichiers, 2 contacts | oui (Agenda) ; Gmail et Drive sont relus par Lyxal | gratuit ; Workspace ⏳ 💶 | ✔ 25/12/2026 ; à vérifier : prix de Workspace |
| C2 | **Slack** `slack` | Avec l'espace 2.7 : une application « From scratch » sur [api.slack.com/apps](https://api.slack.com/apps) | `Client ID`, `Client Secret`, `Signing Secret`, `Bot User OAuth Token` | Bot Token Scopes : `chat:write`, `channels:read`, `channels:history` ; adresse de retour | 2 salons, quelques messages | oui : « Event Subscriptions » | gratuit | ✔ 25/12/2026 |
| C3 | **PISTE — Légifrance et Judilibre** `legifrance` `judilibre` | **Un seul compte PISTE pour les trois services** (Chorus Pro, ligne D, le réutilise) : [inscription](https://piste.gouv.fr/registration). Accepter les conditions de chaque API, puis une application avec **Légifrance** et **Judilibre** ([fiche Légifrance](https://www.data.gouv.fr/dataservices/legifrance/), [fiche Judilibre](https://www.data.gouv.fr/dataservices/api-judilibre)) | Légifrance 🧪 : `Client ID` et `Client Secret` OAuth de l'application **sandbox**, puis ceux de production ; Judilibre : `API Key` **sandbox** et production | abonner l'application aux deux API | aucune : textes publics | non | gratuit | ◐ 25/12/2026 ; à vérifier : la page d'inscription était injoignable depuis notre outil |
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
| C20 | **Jira** `jira` | Un site [Jira gratuit](https://www.atlassian.com/software/jira/free) nommé `lyxal-essais`, un jeton d'API **avec portées** et une application. Pas à pas ci-dessous | adresse du compte, `API token` ; identifiant du site (`cloudId`) ; `Client ID`, `Secret` ; secret du webhook | `read:jira-work`, `write:jira-work`, `read:jira-user` ; adresse de retour | 1 projet, 5 tickets, 1 commentaire | oui : adresse à coller chez le service | gratuit (10 personnes) | ✔ 30/12/2026 ; à vérifier : bouton de création du webhook |
| C21 | **Confluence** `confluence` | Le même compte et le même site que C20 : ajouter [Confluence gratuit](https://www.atlassian.com/software/confluence/free). Pas à pas ci-dessous | un **deuxième** `API token` ; le même `cloudId`, le même `Client ID` et `Secret` | voir le pas à pas ; adresse de retour | 1 espace, 3 pages, 1 commentaire, 1 petite image | non : Lyxal relit la liste | gratuit (10 personnes) | ✔ 30/12/2026 ; à vérifier : noms exacts des portées à l'écran |
| C22 | **Bitbucket** `bitbucket` | Avec le même compte Atlassian : un [espace Bitbucket](https://bitbucket.org/product), un jeton d'API et un « OAuth consumer ». Pas à pas ci-dessous | adresse du compte, `API token` ; `Key`, `Secret` ; secret du webhook | lecture et écriture : dépôts, demandes de fusion ; lecture : compte ; adresse de retour | 1 dépôt privé, 1 fichier, 1 branche, 1 demande de fusion | oui : adresse à coller chez le service | gratuit (5 personnes) | ✔ 30/12/2026 |
| C23 | **GitLab** `gitlab` | Un compte [GitLab](https://gitlab.com/users/sign_up), un jeton personnel et une application. Pas à pas ci-dessous | adresse `https://gitlab.com` ; `Personal access token` ; `Application ID`, `Secret` ; secret du webhook | `api` ; adresse de retour | 1 projet privé, 3 tickets, 1 branche, 1 demande de fusion | oui : adresse à coller chez le service | gratuit, sans carte (5 personnes) | ✔ 30/12/2026 |
| C24 | **Miro** `miro` | Un compte [Miro](https://miro.com/signup/), une équipe de développement et une application. Pas à pas ci-dessous | `Client ID`, `Client secret` ; `Access token` ; numéro de l'équipe | `boards:read`, `boards:write` ; adresse de retour | 2 tableaux, 3 notes, 1 étiquette | non : Lyxal relit la liste | gratuit (3 tableaux modifiables) | ✔ 30/12/2026 |
| C25 | **HubRise (relie caisses et plateformes de livraison)** `hubrise` | Un [compte HubRise](https://www.hubrise.com/) (« Sign up »), converti en compte développeur, puis un client OAuth ([aide, en anglais](https://www.hubrise.com/developers/quick-start)). Pas à pas ci-dessous | `client_id`, `client_secret` | la troisième portée, tout en écriture ; adresse de retour | 1 établissement, 1 catalogue de 3 produits, 2 commandes | non : Lyxal relit la liste | gratuit, sans limite de durée | ✔ 31/12/2026 |
| C26 | **Buffer (publications sur les réseaux sociaux)** `buffer` | Un compte [Buffer](https://buffer.com/pricing), offre gratuite ; une clé d'API et une application. Pas à pas ci-dessous | clé d'API ; `client_id`, `client_secret` | toutes celles proposées ; adresse de retour | 1 compte de réseau social **d'essai**, 2 publications programmées dans un mois | non : Lyxal relit la liste | gratuit : 3 réseaux, 5 clés, 1 application | ✔ 01/01/2027 ; à vérifier : libellés des écrans |
| C27 | **Pinterest (épingles et tableaux)** `pinterest` | 🧪 Un [compte Pinterest d'entreprise](https://www.pinterest.com/business/create/), puis une application dans [My apps](https://developers.pinterest.com/apps/) ([aide, en anglais](https://developers.pinterest.com/docs/getting-started/connect-app/)). Pas à pas ci-dessous | `App ID`, `App secret key` ; « Environnement : `sandbox` » | toutes celles proposées par Lyxal ; adresse de retour | 1 tableau, 2 épingles avec une image à nous | non : aucun déclencheur | gratuit ; Pinterest doit accepter l'application | ✔ 01/01/2027 ; à vérifier : champs du formulaire |

#### Jira, Confluence et Bitbucket, pas à pas (C20 à C22)

Les trois appartiennent à Atlassian : **un seul compte**, avec l'adresse d'essai. Activer la double authentification.

**Jira (C20)**

1. Ouvrir la page de la ligne, choisir l'offre gratuite. Nom du site : `lyxal-essais` (ou un nom proche s'il est pris). Si
   une carte est demandée, s'arrêter.
2. Créer un projet et 5 tickets fictifs, dont un avec un commentaire.
3. **L'identifiant du site.** Ouvrir `https://lyxal-essais.atlassian.net/_edge/tenant_info` en remplaçant
   `lyxal-essais` par le nom du site. Une ligne s'affiche : copier la valeur entre guillemets après `cloudId`. Elle fait 36
   caractères, avec des tirets.
4. **Le jeton.** Ouvrir la [page des jetons](https://id.atlassian.com/manage-profile/security/api-tokens) → « Create API
   token **with scopes** » (pas l'autre bouton) → nom `lyxal-jira`, date de fin → **Jira** → cocher
   `read:jira-work`, `write:jira-work` et `read:jira-user` → créer → copier. Il ne s'affiche **qu'une fois**.
5. **L'application.** Ouvrir la [console](https://developer.atlassian.com/console/myapps/) → Create → **OAuth 2.0
   integration** → nom `Lyxal essais`. Puis « Authorization » : coller l'adresse de retour (§4). Puis « Permissions » :
   ajouter l'API Jira avec les trois mêmes droits. Puis « Settings » : copier `Client ID` et `Secret`.
6. Plus tard, le webhook : Settings → System → WebHooks (rubrique « Advanced »). Coller l'adresse donnée par Claude,
   cliquer sur « Generate secret », copier le secret **avant** d'enregistrer, cocher les tickets.

**Confluence (C21)**

1. Avec le même compte, ajouter Confluence au même site. L'identifiant du site ne change pas.
2. Créer un espace, 3 pages, 1 commentaire et une petite image fictive.
3. Créer un deuxième jeton comme au point 4 ci-dessus, nom `lyxal-confluence`, application **Confluence**. Droits :
   lire et écrire les pages, les commentaires et les pièces jointes ; lire les espaces et les personnes ; rechercher.
4. Dans l'application `Lyxal essais`, « Permissions » : ajouter l'API Confluence avec `read:confluence-user`,
   `search:confluence`, `read:space:confluence`, `read:page:confluence`, `write:page:confluence`,
   `read:comment:confluence`, `write:comment:confluence` et `read:attachment:confluence`.

**Bitbucket (C22)**

1. Se connecter à Bitbucket avec le même compte et créer un espace de travail (« workspace ») `lyxal-essais`.
2. Créer un dépôt **privé** avec un fichier, une branche et une demande de fusion (« pull request »).
3. Le jeton : image du profil → **Account settings** → **Security** → « Create and manage API tokens » → « Create API token
   with scopes » → nom `lyxal-bitbucket`, date de fin → **Bitbucket** → cocher la lecture et l'écriture des dépôts et des
   demandes de fusion, et la lecture du compte → « Create token » → copier. Il ne s'affiche **qu'une fois**.
4. L'application : Workspace settings → **OAuth consumers** → « Add consumer » → nom, adresse de retour, mêmes droits →
   enregistrer → copier `Key` et `Secret`.
5. Plus tard, le webhook : Repository settings → **Webhooks** → « Add webhook » → titre, adresse donnée par Claude, secret
   créé par le coffre, événements → « Save ».

#### GitLab, pas à pas (C23)

1. S'inscrire avec l'adresse d'essai. Si une carte est demandée pour lancer des calculs (« runners »), refuser : nous n'en
   avons pas besoin.
2. Créer un groupe **privé** `lyxal-essais`, puis un projet privé avec un fichier `README`, 3 tickets, une branche et
   une demande de fusion.
3. Le jeton : image du profil → **Edit profile** → **Access** → **Personal access tokens** → « Generate token » → « Legacy
   token » → nom `lyxal-essais`, date de fin → cocher **`api`** → « Generate token » → copier. Il ne s'affiche **qu'une
   fois**.
4. L'application : **Edit profile** → **Access** → **Applications** → « Add new application » → nom, adresse de retour, cocher
   `api` → « Save application » → copier `Application ID` et `Secret` tout de suite.
5. Dans le formulaire de Lyxal, l'adresse du site est `https://gitlab.com`. Pour l'écran d'accord, trois adresses de plus :
   `https://gitlab.com/oauth/authorize`, `https://gitlab.com/oauth/token` et `https://gitlab.com/oauth/revoke`. Portée : `api`.
6. Plus tard, le webhook : projet → Settings → **Webhooks** → « Add new webhook » → adresse donnée par Claude → créer
   une clé de signature (« signing token », elle commence par `whsec_`) et la copier → cocher tickets et demandes de
   fusion → « Add webhook ».

#### Miro, pas à pas (C24)

1. S'inscrire avec l'adresse d'essai, offre gratuite.
2. Image du profil → **Settings** → **Your apps** → « Create new app ». Accepter la création d'une équipe de développement (« Developer
   team »).
3. Nom `Lyxal essais`. Cocher « Expire user authorization token ». Créer.
4. Copier `Client ID` et `Client secret`. Coller l'adresse de retour (§4). Dans « Permissions », cocher `boards:read` et
   `boards:write`.
5. Cliquer sur « Install app and get OAuth token », choisir l'équipe de développement, accepter, copier le jeton.
6. Dans cette équipe, créer 2 tableaux, 3 notes et une étiquette. Copier le numéro de l'équipe : ce sont les chiffres
   visibles dans l'adresse de la page des réglages de l'équipe (à vérifier à l'écran).

#### HubRise, pas à pas (C25)

1. S'inscrire par « Sign up » avec l'adresse d'essai : entreprise `Lyxal essais`, établissement `Restaurant Exemple`, devise euro.
2. Ouvrir **SETTINGS**. Dans la partie « Account », cliquer « Convert to Developer Account », puis « Confirm »
   ([aide, en anglais](https://www.hubrise.com/docs/account)). Ce choix est **définitif** : vérifier que c'est bien le compte d'essai.
3. Ouvrir **SETTINGS** → **DEVELOPER** → « Create an OAuth 2.0 client ». Nom `lyxal-essais`, puis « Create ».
4. Télécharger le fichier proposé. Copier `client_id` et `client_secret` dans le coffre, puis **effacer le fichier**.
5. Si l'écran demande une adresse de retour, coller celle du §4.
6. Dans les outils de HubRise, ouvrir **Catalog Manager** et créer un catalogue de 3 produits inventés.
7. À la connexion dans Lyxal, cocher **une seule** ligne qui commence par `location[` : la plus longue, celle qui finit par
   `inventory.write]`. Deux lignes cochées feraient échouer l'accord.
8. Choisir ensuite l'établissement et le catalogue d'essai, puis « Allow ».
9. Les 2 commandes se créent **avec Claude**. Vérifier : deux valeurs dans le coffre, 3 produits visibles.

#### Buffer et Pinterest, pas à pas (C26 et C27)

Ces services publient pour de vrai. **Ne jamais relier un vrai compte de réseau social**, ni celui de l'entreprise, ni le sien. Les noms des
boutons peuvent différer : noter ceux de l'écran.

**C26 — Buffer**

1. S'inscrire avec l'adresse d'essai, offre gratuite. Aucune carte bancaire.
2. Relier un seul réseau social, avec un compte créé pour les essais. Sans compte d'essai, sauter cette étape et le noter.
3. Ouvrir **Settings** → **API** ([page directe](https://publish.buffer.com/settings/api)). Créer une clé `lyxal-essais`, cocher tous les
   droits proposés, la copier dans le coffre.
4. Sur la même page, déclarer une application `lyxal-essais`. Type : « confidential » (elle garde un secret). Adresse de retour : celle du §4.
5. Copier `client_id` et `client_secret` dans le coffre.
6. Créer 2 publications, **programmées dans un mois**, avec le texte « Essai, à ignorer ». Ne pas cliquer sur « publier maintenant ».
7. Vérifier : trois valeurs dans le coffre, 2 publications en attente.
8. À la fin des essais : supprimer les 2 publications avant leur date.

**C27 — Pinterest**

1. Créer un compte d'**entreprise** avec l'adresse d'essai : nom `Lyxal essais`. Confirmer l'adresse par le courriel reçu.
2. Ouvrir [My apps](https://developers.pinterest.com/apps/) et accepter les conditions pour les développeurs, après accord du CTO.
3. Demander une application `lyxal-essais`. Elle demande l'adresse d'une page publique de confidentialité : prendre celle que le CTO donne.
4. Attendre la réponse de Pinterest : l'accès commence par « Trial access ». Noter la date de la demande et celle de la réponse.
5. Ouvrir l'application, onglet **Configure**. Coller l'adresse de retour du §4. Copier `App ID` et `App secret key` dans le coffre.
6. Ne pas cliquer sur **Upgrade** : l'accès complet demande une vidéo, Claude la prépare plus tard.
7. Noter « Environnement : `sandbox` ». Les épingles y sont invisibles des autres : c'est voulu.
8. Le tableau et les 2 épingles se créent **avec Claude**. Vérifier : deux valeurs dans le coffre.

### 7.D Bac à sable ou compte développeur (27)

Un « bac à sable » est une copie du service avec de fausses données. Vérifier à chaque connexion que
l'écran affiche bien « Test », « Sandbox » ou « Développement ».

| N° | Service | Quoi créer, et où | À ranger dans le gestionnaire | Droits à cocher | Données fictives | Webhook testé ? | Coût | Vérifié |
| :-: | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| D1 | **Stripe** `stripe` | Un compte [Stripe](https://dashboard.stripe.com/register), rester **en mode test / sandbox** ([aide](https://docs.stripe.com/sandboxes)) ; ne jamais activer les vrais paiements. Installer la Stripe CLI | `Clé secrète` commençant par **`sk_test_`** ; une clé restreinte de test | clé restreinte : tout en lecture, clients et produits en écriture | 2 clients, 2 produits, 1 paiement par carte de test | oui : créé tout seul par Lyxal | gratuit | ✔ 25/12/2026 |
| D2 | **Microsoft 365** `microsoft` | Un locataire de développement : programme [Microsoft 365 Developer](https://learn.microsoft.com/en-us/office/developer-program/microsoft-365-developer-program-faq) (réservé à qui possède Visual Studio Professional ou Enterprise, un programme partenaire Microsoft ou un support Premier / Unified ; un abonnement Microsoft 365 ordinaire ne suffit pas : demander au CTO) ; sinon essai Microsoft 365 ⏳ 💶 sur ordre. Puis une « Inscription d'application » dans [Entra](https://entra.microsoft.com/). Sert aussi pour Teams (2.10) | `ID d'application (client)`, `ID de l'annuaire (locataire)`, `Valeur` du secret client | permissions **déléguées** (utilisateur, courrier, agenda, fichiers) et **d'application** (organisation, utilisateurs en lecture) ; adresse de retour | 2 utilisateurs fictifs, 3 courriels, 2 rendez-vous, 2 fichiers | oui : créé tout seul par Lyxal | gratuit si accepté ; sinon ⏳ 💶 | ✔ 25/12/2026 ; à vérifier : éligibilité au programme |
| D3 | **Chorus Pro (qualification)** `chorus_pro` | Avec le **même compte PISTE que Légifrance** (vague C) : l'API « Factures » dans l'application **sandbox**, puis un **compte technique** créé dans l'[espace de qualification](https://qualif.chorus-pro.gouv.fr/) de Chorus Pro (fermé jusqu'au 28 décembre 2026, 8 h) : « Créer un compte » avec des données fictives, **jamais le vrai SIREN**, activer « Raccordements EDI et API » sur la structure de test, puis créer le compte technique ([fiche officielle](https://www.data.gouv.fr/dataservices/api-chorus-pro/)) | `Client ID` et `Client Secret` **sandbox** de PISTE ; identifiant et mot de passe du compte technique | API **Factures** ; raccordement en mode API | 1 structure de test, 1 facture d'essai | non | gratuit | ✔ 25/12/2026 ; à vérifier : étapes après l'accueil |
| D4 | **Swan (banque)** `swan` | Un compte sur le [tableau de bord Swan](https://dashboard.swan.io/), projet resté en **Sandbox** | `Client ID`, `Client secret` **Sandbox** ; secret choisi pour le webhook | aucun choix à faire ; adresse de retour | 1 titulaire et 1 compte fictifs du simulateur | oui : adresse à coller chez le service | gratuit en Sandbox (à confirmer) | ✔ 25/12/2026 ; à vérifier : inscription libre et gratuité |
| D5 | **Bridge (comptes bancaires)** `bridge` | Un compte sur le [tableau de bord Bridge](https://dashboard.bridgeapi.io/signup), puis une application **Sandbox** | `Client ID`, `Client secret` ; identifiant de l'utilisateur d'essai (créé avec Claude) | produit « agrégation » | la banque de démonstration de Bridge, jamais une vraie banque | non | gratuit en Sandbox | ✔ 25/12/2026 |
| D6 | **SumUp** `sumup` | Un compte [SumUp](https://me.sumup.com/signup), puis dans les réglages développeur un **compte marchand Sandbox** ([aide](https://developer.sumup.com/online-payments/testing)) | `API key` du compte Sandbox ; `Client ID`, `Client secret` | paiements, clients et profil (`user.profile_readonly`, demandée d'office) ; adresse de retour ; vérifier que la connexion porte le nom du compte marchand voulu | 2 paiements de test | non | gratuit | ◐ 25/12/2026 |
| D7 | **HubSpot** `hubspot` | Un [compte développeur](https://app.hubspot.com/signup-hubspot/developers) et un **compte de test** (il expire après 90 jours sans appel, renouvelable). Une application publique et une application privée | `ID client`, `Secret client` ; `Jeton d'accès` de l'application privée | contacts, entreprises, transactions en lecture et écriture ; adresse de retour | 3 contacts, 1 entreprise, 1 transaction | non | gratuit | ✔ 25/12/2026 |
| D8 | **Shopify** `shopify` | Un compte [partenaire Shopify](https://www.shopify.com/partners) et une **boutique de développement** ([aide](https://shopify.dev/docs/apps/build/dev-dashboard/development-stores)), puis une application | adresse de la boutique (`….myshopify.com`), `Access token`, `Client ID`, `Client secret` | produits, commandes, clients en lecture et écriture ; adresse de retour | 3 produits, 1 client, 1 commande de test | oui : créé tout seul par Lyxal | gratuit | ✔ 25/12/2026 |
| D9 | **Pipedrive** `pipedrive` | Un [compte développeur sandbox](https://developers.pipedrive.com/) ([aide](https://pipedrive.readme.io/docs/developer-sandbox-account)), puis une application privée | `API token`, nom de l'entreprise dans l'adresse ; `Client ID`, `Client secret` | contacts, affaires, activités : accès complet ; adresse de retour | 3 contacts, 2 affaires | oui : adresse à coller chez le service | gratuit | ✔ 25/12/2026 |
| D10 | **monday.com** `monday` | Un [compte développeur](https://auth.monday.com/users/sign_up_new?developer=true), puis une application | `API token` ; `Client ID`, `Client Secret` | `me:read`, tableaux en lecture et écriture ; adresse de retour | 1 tableau de 10 lignes | non | gratuit | ✔ 25/12/2026 |
| D11 | **Intercom** `intercom` | Un **espace de développement** gratuit ([inscription](https://app.intercom.com/admins/sign_up/developer)), puis une application | `Access token` ; `Client ID`, `Client secret`, région (US, EU ou AU) | contacts, conversations, articles en lecture et écriture ; adresse de retour | 3 contacts, 1 conversation | non | gratuit | ◐ 25/12/2026 |
| D12 | **Box** `box` | Un [compte développeur gratuit](https://account.box.com/signup/developer) ([conditions](https://developer.box.com/guides/getting-started/free-developer-plan)), puis une application « OAuth 2.0 » | `Client ID`, `Client Secret` | lire et écrire tous les fichiers ; adresse de retour | 1 dossier, 3 fichiers | non | gratuit | ✔ 25/12/2026 |
| D13 | **Chargebee** `chargebee` | Un [site de test](https://www.chargebee.com/trial-signup/) gratuit, centre de données **Europe**, puis une clé d'API | `API key` du **site de test**, nom du site (finit par `-test`) | **Full-Access Key** | 2 clients, 1 offre, 1 abonnement | non | gratuit | ✔ 25/12/2026 |
| D14 | **WhatsApp** `whatsapp` | Un compte Meta Business, une application Meta avec le produit WhatsApp ([premiers pas](https://developers.facebook.com/documentation/business-messaging/whatsapp/get-started)) ; utiliser le **numéro de test** de Meta et y inscrire le téléphone de l'entreprise comme destinataire | `Jeton d'utilisateur système`, `ID du numéro de téléphone`, `ID du compte WhatsApp Business`, `Clé secrète de l'application` | `whatsapp_business_messaging`, `whatsapp_business_management` | le modèle `hello_world` fourni | oui : adresse à coller chez le service | gratuit avec le numéro de test | ✔ 25/12/2026 |
| D15 | **PandaDoc** `pandadoc` | Un compte [PandaDoc](https://signup.pandadoc.com/), puis une clé d'API **Sandbox** | `API key` Sandbox, région du compte (US ou EU) | aucun choix à faire | 1 modèle, 1 document fictif adressé à la boîte 0.2 | non | gratuit : 5 documents par mois et bac à sable | ✔ 25/12/2026 |
| D16 | **Salesforce** `salesforce` | ① Un compte **Developer Edition**, gratuit ([inscription](https://developer.salesforce.com/signup)). ② Dans Setup (roue dentée en haut à droite), taper « External Client App » dans la recherche à gauche → « New External Client App » → nom `lyxal-essais`. ③ Ouvrir la partie « OAuth », l'activer, coller l'adresse de retour, garder PKCE activé, enregistrer. ④ Attendre 10 minutes avant le premier essai | `Client ID` (parfois écrit « Consumer Key »), `Client secret` (« Consumer Secret »). ⚠️ Écrire aussi : **« Environnement : `production` »**, même si c'est un compte d'essai (voir ci-dessous) | deux droits seulement : « Manage user data via APIs (api) » et « Perform requests at any time (refresh_token) » ; adresse de retour | 3 entreprises (« Accounts »), 3 contacts, 2 affaires (« Opportunities ») | non | gratuit | 26/12/2026 ; à vérifier : libellés des écrans |
| D17 | **GoCardless** `gocardless` | Un compte du [bac à sable](https://manage-sandbox.gocardless.com/sign-up). Pas à pas ci-dessous | `Access token` ; `Webhook secret` ; « Environnement : `sandbox` » | accès « Read-Write » | 1 client, 1 demande de mandat | oui : adresse à coller chez le service | gratuit | ✔ 29/12/2026 ; à vérifier : libellés des écrans |
| D18 | **Mollie** `mollie` | Un compte [Mollie](https://my.mollie.com/dashboard/signup), resté **en mode test**. Pas à pas ci-dessous | `Test API key`, qui commence par `test_` ; secret du webhook | aucun choix à faire | 1 paiement de test de 10 € | oui : adresse à coller chez le service | gratuit en test (à confirmer) | ✔ 30/12/2026 ; à vérifier : informations demandées à l'inscription |
| D19 | **PayPal** `paypal` | Un compte sur le [portail développeur](https://developer.paypal.com/), partie **Sandbox**. Pas à pas ci-dessous | `Client ID`, `Secret` de l'application **Sandbox** ; « Environnement : `sandbox` » | « Transaction search » coché | 1 commande de 10 € payée par le faux client fourni | non : Lyxal relit la liste | gratuit | ✔ 30/12/2026 ; à vérifier : libellés des écrans |
| D20 | **PayPlug** `payplug` | Un compte sur le [portail PayPlug](https://portal.payplug.com/), resté **en mode test**. Pas à pas ci-dessous | la clé d'API **de test** (« Environment : Test ») | aucun choix à faire | 1 paiement de 10 € par carte de test | non : Lyxal relit la liste | à vérifier à l'écran | ◐ 30/12/2026 : l'inscription refuse notre outil |
| D21 | **Stancer** `stancer` | Un compte dans l'[espace client](https://manage.stancer.com). Pas à pas ci-dessous | la clé secrète **de test**, qui commence par `stest_` | aucun choix à faire | 1 client, 1 paiement de 10 € | non : Lyxal relit la liste | gratuit en test (à confirmer) | ✔ 30/12/2026 ; à vérifier : informations demandées sur l'entreprise |
| D22 | **Square** `square` | Un compte [Square](https://app.squareup.com/signup), puis une application dans la [console](https://developer.squareup.com/apps), en mode **Sandbox**. Pas à pas ci-dessous | `Sandbox Access Token` ; clé de signature du webhook ; pour l'écran d'accord : `Sandbox Application ID`, `Sandbox Application Secret` ; « Environnement : `sandbox` » | aucun choix à faire ; adresse de retour | 2 articles, 1 client, 1 paiement noté « espèces » | oui : adresse à coller chez le service | gratuit | ✔ 30/12/2026 ; à vérifier : libellés des écrans |
| D23 | **Xero** `xero` | Une [connexion Xero gratuite](https://www.xero.com/signup/developers/), puis la société de démonstration, puis une application dans [My Apps](https://developer.xero.com/app/manage). Pas à pas après ceux des services de paiement | `Client id`, `Client secret` ; clé de signature du webhook (« Webhooks key ») | choisis par Claude à la connexion ; adresse de retour | celles de la société de démonstration | oui : adresse à coller chez le service | gratuit : 5 sociétés reliées, 1 000 appels par jour | ✔ 30/12/2026 ; à vérifier : libellés des écrans |
| D24 | **Shippo (étiquettes de plusieurs transporteurs)** `shippo` | Un compte [Shippo](https://apps.goshippo.com/join), puis un jeton **de test**. Pas à pas après Xero | `Test Token`, qui commence par `shippo_test_` | aucun choix à faire | 2 adresses inventées, 1 colis, 1 étiquette de test | non : Lyxal relit la liste | gratuit en test | ✔ 31/12/2026 ; à vérifier : informations demandées à l'inscription |
| D25 | **UPS** `ups` | Un compte [UPS](https://www.ups.com/), puis une application sur le [portail des développeurs](https://developer.ups.com/). Pas à pas après Xero | `Client ID`, `Client Secret` ; numéro de compte expéditeur s'il est remis ; « Environnement : `test` » | tous les produits d'API proposés sans contrat | 2 adresses inventées, 1 colis | non : rien n'est relu | gratuit en test ; à vérifier : un compte expéditeur peut demander une facturation, **ne pas donner de carte** | ◐ 31/12/2026 |
| D26 | **eBay (vendeur)** `ebay` | Un compte [développeur eBay](https://developer.ebay.com/join), ses clés **Sandbox**, puis un vendeur de test. Pas à pas après Xero | `App ID (Client ID)`, `Cert ID (Client Secret)` **Sandbox** ; nom et mot de passe du vendeur de test ; « Environnement : `sandbox` » | choisis avec Claude | 3 annonces, 1 commande de test | non : Lyxal relit la liste | gratuit | ✔ 31/12/2026 ; à vérifier : délai d'ouverture du compte développeur |
| D27 | **Docusign (signature)** `docusign` | 🧪 Un [compte développeur gratuit](https://www.docusign.com/developers/sandbox), puis une application. Pas à pas après eBay | `Integration Key`, `Secret Key` ; numéro du compte ; « Environnement : `sandbox`, serveur : `demo` » ; clé HMAC du webhook | accords proposés par Lyxal (`signature`) ; adresse de retour | 1 modèle, 1 document d'essai à signer par la boîte 0.2 | oui : adresse à coller chez le service | gratuit | ✔ 01/01/2027 ; à vérifier : libellés des écrans |

#### Les six services de paiement, pas à pas (D17 à D22)

**Avant de commencer, trois règles.**

1. **Toujours la partie « Test » ou « Sandbox ».** Une clé réelle ferait bouger du vrai argent. Si l'écran
   affiche « Live », « Production » ou « Réel », s'arrêter et revenir en arrière.
2. **Jamais de vraie carte ni de vrai compte bancaire.** Seulement les cartes de test données par le service.
3. **Ne pas « activer » le compte.** Si le service demande un Kbis, un RIB, une pièce d'identité ou une carte
   bancaire : s'arrêter, noter « bloqué : document demandé », passer à la suivante.

Pour chacun, faire d'abord les étapes 1 à 6 du §3.3 (fiche du coffre, inscription avec l'adresse d'essai, double
authentification). Ensuite :

**D17 — GoCardless (prélèvements)**

1. L'adresse de la page doit commencer par `manage-sandbox.gocardless.com`. Sinon, ce n'est pas le bac à sable.
2. Cliquer sur **Developers**, puis **Create**, puis **Access token**.
3. Nom : `lyxal-essais`. Accès : **Read-Write**. Valider.
4. Copier le jeton **tout de suite** dans le coffre, champ `Access token` : il ne s'affiche qu'une fois.
5. Écrire dans la même fiche : `Environnement : sandbox`.
6. Plus tard, quand Claude donne l'adresse de webhook : **Developers** → **Create** → **Webhook endpoint**, coller
   l'adresse, enregistrer, puis copier le secret dans le champ `Webhook secret`.
7. Vérifier : le bouton « Send test webhook » existe sur la page du webhook. C'est lui qui servira à l'essai.

**D18 — Mollie (paiements en ligne)**

1. Dans le tableau de bord, ouvrir **Developers**, puis **API keys**.
2. Deux clés s'affichent : « Live » et « Test ». Copier **seulement** la clé de test. Elle commence par `test_`.
   La ranger dans le champ `Test API key`.
3. Si aucune clé ne s'affiche, il manque un « profil » (le site du commerçant) : le créer avec le nom
   `Lyxal essais` et l'adresse du domaine d'essai (§4).
4. Il n'y a pas d'environnement à noter : c'est la clé `test_` qui choisit le mode test.
5. Plus tard, pour le webhook : **Developers** → **Webhooks**, coller l'adresse donnée par Claude, mode **Test**. Si
   l'écran demande de choisir un secret, le faire générer par Bitwarden ; sinon, copier celui qui s'affiche.
   Champ `Webhook secret`.
6. Vérifier : la clé rangée commence bien par `test_`.

**D19 — PayPal**

1. Cliquer sur **Log in** ou **Sign up**, puis ouvrir **Apps & Credentials**.
2. En haut, choisir **Sandbox** (pas « Live »).
3. Cliquer sur **Create App**. Nom : `lyxal-essais`. Une application « Default Application » existe parfois déjà :
   on peut la prendre.
4. Copier `Client ID`, puis `Secret` (cliquer sur « Show » s'il est caché).
5. Dans la page de l'application, partie des fonctions, **cocher « Transaction search »**, puis enregistrer. Sans
   elle, Lyxal ne voit pas les nouveaux paiements. PayPal peut mettre quelques heures à l'appliquer.
6. Ouvrir la page des comptes de test (**Sandbox accounts**). Deux faux comptes sont fournis : un vendeur
   (« Business ») et un client (« Personal »). Ranger l'adresse et le mot de passe du **client** : il servira à payer.
7. Écrire : `Environnement : sandbox`.
8. Vérifier : la page affiche toujours « Sandbox », et « Transaction search » est resté coché après enregistrement.

**D20 — PayPlug (français)**

1. Dans le portail, ouvrir **Mon compte** (« My account »), puis la partie des **clés d'API** (« API keys »).
2. Choisir le type « API Key », l'environnement **Test**, puis générer.
3. Copier la clé **tout de suite** : elle ne s'affiche qu'une fois. La ranger dans le champ `Clé d'API de test`.
4. Il n'y a pas d'environnement à noter : c'est la clé qui choisit le mode test.
5. Au moment de l'essai, Claude donnera l'adresse d'une page de paiement, **valable 15 minutes**. Y payer avec la carte
   `4242 4242 4242 4242`, date future, trois chiffres au choix. La carte `4000 0000 0000 0051` sert à essayer un
   paiement refusé.
6. Vérifier : le paiement apparaît dans le portail, en mode test.

**D21 — Stancer (français)**

1. S'inscrire : adresse électronique et mot de passe, puis cliquer sur le lien reçu par courriel.
2. L'espace client demande des informations sur l'entreprise : prendre la note « Identité de l'entreprise » du
   coffre. Rien à signer, aucun document à envoyer ; sinon s'arrêter.
3. Ouvrir la page **Développeurs** (« Developers »).
4. Copier la clé secrète **de test**, qui commence par `stest_`. **Ne jamais copier** celle qui commence par `sprod_`,
   ni une clé dite « publique ».
5. Il n'y a pas d'environnement à noter : c'est la clé qui choisit le mode test.
6. Au moment de l'essai, Claude donnera l'adresse d'une page de paiement et une carte de test tirée de la
   [documentation de Stancer](https://docs.stancer.com/en/API) (« Test cards »).
7. Vérifier : la clé rangée commence bien par `stest_`.

**D22 — Square (caisse)**

1. Dans la console, cliquer sur le **+** ou « Create an application ». Nom : `Lyxal essais`. Passer les questions
   facultatives.
2. Ouvrir l'application. En haut, choisir **Sandbox** (pas « Production »).
3. Page **Credentials** : copier `Sandbox Access Token` (cliquer sur « Show »).
4. Page **OAuth** : toujours en **Sandbox**, copier `Application ID` et `Application Secret`, puis coller l'adresse de
   retour du §4 et enregistrer.
5. Écrire : `Environnement : sandbox`.
6. Avant un essai de l'écran d'accord : revenir à l'accueil de la console, partie des comptes de test (« Sandbox
   test accounts »), et ouvrir le compte de test avec « Open ». Laisser cet onglet ouvert.
7. Plus tard, pour le webhook : page **Webhooks** → **Subscriptions** → **Add subscription**, coller l'adresse donnée par
   Claude, cocher les événements des paiements, enregistrer, puis copier la « Signature key ».
8. Vérifier : la page affiche toujours « Sandbox ».

**Que saisir dans Lyxal, et où.** C'est Claude, côté projet, qui le fait avec les valeurs du coffre : créer une
connexion, choisir le service, choisir le moyen (clé, jeton ou identifiants), coller la valeur, et mettre
`sandbox` dans le réglage `environment` pour GoCardless, PayPal et Square. L'apprenti n'a rien à coller dans
Lyxal ; il garde seulement la fiche du coffre exacte.

#### Xero, pas à pas (D23)

Xero est un logiciel de comptabilité néo-zélandais, en anglais. Tout se fait dans sa **société de démonstration**
(« Demo Company ») : elle est fausse et se remet à zéro.

1. Ouvrir la page d'inscription de la ligne et remplir. Téléphone : celui des essais. Aucune carte n'est demandée.
2. Ouvrir le courrier de confirmation et choisir un mot de passe généré par le coffre. Activer la double
   authentification si elle est demandée.
3. Se connecter sur [login.xero.com](https://login.xero.com/). Ne pas créer de vraie société : chercher la
   « Demo Company » dans la liste des sociétés et cliquer sur « Try the Demo Company »
   ([aide](https://central.xero.com/s/article/Use-the-demo-company)). Choisir un pays si l'écran le demande : Royaume-Uni.
4. Ouvrir [My Apps](https://developer.xero.com/app/manage) → **New app**. Nom : `Lyxal essais`. Type : **Web app**.
   Ne pas choisir « Custom connection » (payant, et fermé à la France).
5. Adresse du site : celle de l'entreprise. Adresse de retour : celle du §4.
6. Créer, puis ouvrir **Configuration** : copier `Client id`, cliquer sur « Generate a secret » et copier
   `Client secret`. Le secret ne s'affiche **qu'une fois**.
7. Plus tard, pour le webhook : page **Webhooks**, cocher les factures et les contacts, coller l'adresse donnée par Claude,
   enregistrer, copier « Webhooks key ». Xero contrôle l'adresse : l'état doit devenir « OK ».
8. À l'écran d'accord, choisir **Demo Company** seulement.

#### Shippo, UPS et eBay, pas à pas (D24 à D26)

Ces services créent de vraies étiquettes ou de vraies annonces hors du mode de test. **Aucune carte bancaire**, même fausse. Si elle est
exigée, s'arrêter et le noter.

**D24 — Shippo**

1. S'inscrire avec l'adresse d'essai, entreprise `Lyxal essais`.
2. Dans les réglages, ouvrir la partie **API**. Dans « Test Token », cliquer « Generate Token ».
3. Copier le jeton tout de suite : il n'est montré qu'une fois. Il commence par `shippo_test_`.
4. **Ne pas** créer de jeton « Live » : il achèterait de vraies étiquettes.
5. Vérifier : un jeton `shippo_test_` dans le coffre.

**D25 — UPS**

1. Créer un compte UPS avec l'adresse d'essai, puis ouvrir le portail des développeurs et s'y connecter.
2. Menu du compte → **Apps** → ajouter une application. Nom `lyxal-essais`.
3. Si un numéro de compte expéditeur est exigé et demande une carte ou un contrat, s'arrêter et prévenir le CTO.
4. Cocher les produits proposés sans contrat : suivi, tarifs, expédition, adresses, enlèvement.
5. Ouvrir « Credentials » et copier `Client ID` et `Client Secret` dans le coffre.
6. Dans Lyxal, choisir l'environnement `test`. **Jamais** de demande d'enlèvement en production : un camion viendrait.

**D26 — eBay**

1. S'inscrire au programme des développeurs avec l'adresse d'essai. L'ouverture peut prendre un jour ouvré.
2. Ouvrir « Application Keys », créer un jeu de clés **Sandbox** nommé `lyxal-essais`. Copier `App ID` et `Cert ID` dans le coffre.
3. Créer un vendeur de test avec l'outil « Sandbox User Registration ». Pays France, nom inventé.
4. Mettre son nom et son mot de passe dans le coffre. Il ne marche que dans le bac à sable.
5. Le jeton du vendeur (« refresh token ») s'obtient **avec Claude** : l'écran d'accord d'eBay n'est pas encore pris en charge par Lyxal.
6. Vérifier : quatre valeurs dans le coffre, toutes marquées « Sandbox ».

**D27 — Docusign**

1. Demander le compte développeur gratuit avec l'adresse d'essai. Il est séparé du vrai Docusign ; ses documents n'ont aucune valeur.
2. Ouvrir les réglages (« Settings »), puis **Apps and Keys**.
3. Noter dans le coffre le numéro du compte (« API Account ID ») et l'adresse du compte (« Account Base URI »). Dans
   `https://demo.docusign.net`, le serveur est `demo`.
4. Créer une application (« Add App and Integration Key »), nom `lyxal-essais`. Copier l'« Integration Key », puis créer une clé secrète
   (« Secret Key ») : elle n'est montrée qu'**une fois**.
5. Cocher l'accord par code (« Authorization Code Grant »), activer PKCE s'il est proposé, coller l'adresse de retour (§4).
6. Créer un modèle avec le PDF d'essai, titré « ESSAI, sans valeur ».
7. Le webhook (« Connect ») se règle avec Claude : il donne l'adresse. Activer la signature HMAC, copier sa clé dans le coffre et **ne
   cocher aucune donnée à joindre**.
8. Vérifier : quatre valeurs dans le coffre et la note « Environnement : `sandbox`, serveur : `demo` ».

### 7.E ⏳ Essai limité dans le temps — seulement sur ordre du CTO (40)

**Ne rien ouvrir maintenant.** Au signal du CTO, ouvrir les comptes **par petits groupes** (3 à 5 à la
fois), le jour même où Claude est prêt. Noter dans le suivi la date de fin. **Ne pas donner de carte
bancaire** ; si elle est exigée, s'arrêter. Avant la fin de l'essai, vérifier qu'aucun abonnement ne démarre.

| N° | Service | Quoi créer, et où | À ranger dans le gestionnaire | Droits à cocher | Données fictives | Webhook testé ? | Coût | Vérifié |
| :-: | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| E1 | **Pennylane** `pennylane` | [Essai de 15 jours](https://www.pennylane.com/fr/) ; puis profil → « Test environment » → « Create my sandbox » et tout faire dans ce bac à sable ([aide](https://pennylane.readme.io/docs/getting-started)). **Avant d'ouvrir l'essai**, écrire dès le premier jour à **partnerships@pennylane.com** ✉️, objet « Partenaire technologique : bac à sable et application OAuth », avec le nom complet et l'adresse à utiliser : s'ils acceptent, l'essai de 15 jours est inutile | `Company API Token` du bac à sable ; `Client ID`, `Client secret` si partenaire | lecture et écriture : clients, produits, factures ; lecture : banque | 2 clients, 2 produits, 1 facture brouillon | oui : créé tout seul par Lyxal | ⏳ 15 jours, puis dès 7 € HT par mois 💶 | ✔ 25/12/2026 ; à vérifier : API comprise dans l'essai |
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
| E21 | **Close** `close` | Un [essai de 14 jours](https://app.close.com/signup/) sans carte, puis Settings → Developer → API Keys → « + New API Key » | `API Key` | aucun choix à faire : la clé a les droits de la personne | 3 pistes (« Leads ») avec un contact chacune, 1 affaire (« Opportunity ») | non | ⏳ 14 jours, puis payant 💶 | 26/12/2026 ; à vérifier : libellés des écrans |
| E22 | **folk** `folk` | Un [essai de 14 jours](https://www.folk.app/) sans carte, puis réglages de l'espace → « API » ([page directe](https://app.folk.app/apps/contacts/network/settings/api-keys)) → créer une clé | `API key`, et plus tard le secret du webhook | aucun choix à faire | 1 groupe, 3 personnes, 1 entreprise | oui : adresse à coller chez le service | ⏳ 14 jours, puis payant 💶 | 26/12/2026 ; à vérifier : l'offre qui contient l'API (au-dessus de « Standard ») |
| E23 | **Aircall** `aircall` | Un [essai gratuit](https://aircall.io/fr/), puis dans le tableau de bord (dashboard.aircall.io) : Integrations → API Keys → « Add a new API key ». Le jeton ne s'affiche **qu'une fois** | `API ID` **et** `API token` ; plus tard le `token` du webhook | aucun choix à faire | 2 contacts fictifs, 1 appel entre deux postes de l'entreprise. **Ne jamais lancer de campagne d'appels** | oui : adresse à coller chez le service | ⏳ durée à vérifier, puis payant 💶 | 26/12/2026 ; à vérifier : durée, API ouverte pendant l'essai |
| E24 | **noCRM.io** `nocrm` | Un [essai de 15 jours](https://www.nocrm.io/fr/pricing) sans carte, puis Administration → « API » → créer une clé ([aide](https://www.nocrm.io/api)) | `Clé d'API`, sous-domaine : si l'adresse est `https://atelier.nocrm.io`, c'est `atelier` | compte administrateur | 3 pistes, 1 liste de prospection de 3 lignes | non | ⏳ 15 jours, puis payant 💶 | 26/12/2026 ; à vérifier : libellés des écrans |
| E25 | **Sage Accounting** `sage_accounting` | **Service fermé aux entreprises françaises** (Royaume-Uni, Irlande et Canada seulement) : à ouvrir seulement si le CTO veut cet essai. Un compte développeur sur le [portail Sage](https://developerselfservice.sageone.com/), puis un essai du logiciel britannique. Pas à pas ci-dessous | `Client ID`, `Client Secret` | accès complet (`full_access`) ; adresse de retour | 2 clients, 1 facture brouillon | non : Lyxal relit la liste | ⏳ durée et prix à vérifier 💶 | portail développeur ✔ 30/12/2026 ; à vérifier : page de l'essai, que notre outil n'a pas pu ouvrir |
| E26 | **Smartsheet** `smartsheet` | Un [essai de 30 jours](https://www.smartsheet.com/pricing) sans carte ; l'API n'est ouverte qu'aux offres **Business** et **Enterprise**. Pas à pas ci-dessous | `API access token`, région du compte (`us`, `eu` ou `au`) ; `App client id`, `App secret` | lecture et écriture ; adresse de retour | 1 feuille de 10 lignes, 1 dossier | non : Lyxal relit la liste | ⏳ 30 jours, puis payant 💶 | ✔ 30/12/2026 ; à vérifier : API ouverte pendant l'essai |
| E27 | **Kizeo Forms** `kizeo_forms` | Un [essai de 15 jours](https://info.kizeo-forms.com/fr/essai-gratuit) sans carte. Le jeton se **demande au support** : le faire le premier jour. Pas à pas ci-dessous | `Jeton d'API` | aucun choix à faire : le jeton a les droits de la personne | 1 formulaire de 3 questions, 5 saisies, 1 liste | non : Lyxal relit la liste | ⏳ 15 jours, puis payant 💶 | ✔ 30/12/2026 ; à vérifier : jeton donné pendant l'essai |
| E28 | **Yuman** `yuman` | Un essai gratuit : bouton « Démarrer l'essai gratuit » sur [yuman.io](https://www.yuman.io/). Pas à pas ci-dessous | `Clé d'API` | lecture et écriture, si l'écran le demande | 2 clients, 2 sites, 3 interventions, 1 devis brouillon | non : Lyxal relit la liste | ⏳ durée à vérifier, puis payant 💶 | ✔ 30/12/2026 ; à vérifier : durée, API ouverte pendant l'essai |
| E29 | **Synchroteam** `synchroteam` | Un [essai de 14 jours](https://www.synchroteam.fr/essai-gratuit.php) sans carte. Pas à pas ci-dessous | **nom de domaine** du compte et `Clé d'API` | aucun choix à faire | 2 clients, 3 interventions, 2 pièces | non : Lyxal relit la liste | ⏳ 14 jours, puis payant 💶 | ✔ 30/12/2026 |
| E30 | **Mapotempo** `mapotempo` | Un [essai de 14 jours](https://www.woopit.fr/mapo-essai-gratuit) : le produit s'appelle maintenant « Mapo », de Woop. Pas à pas ci-dessous | `Clé d'API` de la personne ; adresse de la page après connexion | aucun choix à faire | 5 adresses **publiques** (mairies), 1 véhicule, 1 plan de tournées | non | ⏳ 14 jours, puis payant 💶 | ✔ 30/12/2026 ; à vérifier : adresse de l'application |
| E31 | **360Learning** `learning360` | Un [essai de 30 jours](https://360learning.com/fr/form/essai-gratuit/) de l'offre « Team ». Pas à pas ci-dessous | `client ID` et `client secret` de l'API v2 ; « Région : `eu` » ; plus tard le secret du webhook | tous les droits de lecture et d'écriture proposés | 1 groupe, 3 utilisateurs, 1 parcours, 1 cours | oui : adresse à coller chez le service | ⏳ 30 jours, puis payant 💶 | ✔ 30/12/2026 ; à vérifier : API ouverte pendant l'essai |
| E32 | **Edusign** `edusign` | Un essai gratuit : bouton « Essai gratuit » sur [edusign.com](https://edusign.com/fr/tarifs). Pas à pas ci-dessous | `API Key` ; plus tard le `Client Secret` d'une application Edusign | aucun choix à faire | 1 groupe, 3 apprenants, 1 intervenant, 2 cours | oui : adresse à coller chez le service | ⏳ durée à vérifier, puis payant 💶 | ✔ 30/12/2026 ; à vérifier : durée de l'essai |
| E33 | **Dendreo** `dendreo` | Un essai de 14 jours : bouton « Créer un compte gratuit » sur [dendreo.com](https://www.dendreo.com/). Pas à pas ci-dessous | `Clé d'API` **et** nom du compte | aucun choix à faire | 1 entreprise, 3 participants, 1 module, 2 actions de formation | non : Lyxal relit la liste | ⏳ 14 jours, puis payant 💶 | ✔ 30/12/2026 ; à vérifier : écran de la clé |
| E34 | **Personio** `personio` | Un [essai de 14 jours](https://www.personio.com/free-trial/) sans carte. Pas à pas ci-dessous | `Client ID` et `Client secret` ; plus tard le secret du webhook | tous les droits de lecture et d'écriture proposés | 3 salariés, 2 absences, 1 projet | oui : adresse à coller chez le service | ⏳ 14 jours, puis payant 💶 | ◐ 30/12/2026 : la page refuse notre outil ; à vérifier : durée, API ouverte pendant l'essai |
| E35 | **Recruitee** `recruitee` | Un essai gratuit sans carte : bouton « Start free trial » sur la [page des prix](https://recruitee.com/pricing). Pas à pas ci-dessous | jeton personnel (`Personal API token`) et `Company ID` ; plus tard le secret du webhook | aucun choix : le jeton a les droits de la personne | 2 offres **non publiées**, 3 candidats | oui : adresse à coller chez le service | ⏳ durée à vérifier, puis payant 💶 | ✔ 30/12/2026 ; à vérifier : durée de l'essai |
| E36 | **Workable** `workable` | Un [essai de 15 jours](https://www.workable.com/free-trial), avec l'adresse professionnelle. Pas à pas ci-dessous | jeton d'accès et sous-domaine | tous les droits proposés | 1 offre **non publiée**, 3 candidats | non : Lyxal relit la liste | ⏳ 15 jours, puis payant 💶 | ✔ 30/12/2026 ; à vérifier : API ouverte pendant l'essai |
| E37 | **Beds24 (locations et petits hôtels)** `beds24` | Un [essai de 14 jours](https://beds24.com/join.html) sans carte. Pas à pas ci-dessous | jeton de renouvellement (`refresh token`) | tous les droits de lecture et d'écriture proposés | 1 logement, 2 réservations | non : Lyxal relit la liste | ⏳ 14 jours, puis payant 💶 ; le compte et ses données sont effacés sans paiement | ✔ 30/12/2026 |
| E38 | **Guesty (locations saisonnières)** `guesty` | Un [essai de 14 jours de Guesty Lite](https://www.guesty.com/packages/guesty-lite/) sans carte. Pas à pas ci-dessous | `Client ID`, `Client Secret` ; plus tard le secret du webhook | aucun choix : la clé ouvre l'API entière | 1 logement **non publié**, 2 réservations | oui : réglé avec Claude | ⏳ 14 jours, puis payant 💶 | ✔ 30/12/2026 ; à vérifier : API ouverte pendant l'essai |
| E39 | **Lightspeed Retail (caisse de magasin, X-Series)** `lightspeed_retail` | Un [essai de 14 jours](https://www.lightspeedhq.com/trial/) sans carte **et** un [compte développeur](https://developers.retail.lightspeed.app/register), séparé du premier. Pas à pas ci-dessous | nom de la boutique (`….retail.lightspeed.app`) ; `Client ID`, `Client Secret` | toutes celles proposées par Lyxal ; adresse de retour | 3 produits, 2 clients fictifs, 2 ventes | non : Lyxal relit la liste | ⏳ 14 jours, puis payant 💶 | ✔ 31/12/2026 ; à vérifier : champs de l'inscription |
| E40 | **La Growth Machine (prospection)** `la_growth_machine` | Un [essai de 14 jours](https://app.lagrowthmachine.com/register/). Pas à pas après Lightspeed Retail | clé d'API | aucun choix à faire | 1 audience, 2 contacts à l'adresse de la boîte 0.2, 1 campagne **non lancée** | non : Lyxal relit les conversations | ⏳ 14 jours, puis payant 💶 | ✔ 31/12/2026 ; à vérifier : API ouverte pendant l'essai |

#### Sage Accounting, pas à pas (E25)

**Ne pas confondre** : pour une entreprise française, c'est Sage Active (F19). Cette ligne sert aux clients qui ont une
société au Royaume-Uni, en Irlande ou au Canada.

1. Attendre le signal du CTO, comme pour toute la vague E.
2. Ouvrir le [portail développeur](https://developerselfservice.sageone.com/) → « Login or Sign Up » → « Use your Email
   Address », avec l'adresse d'essai.
3. Créer une application : nom `Lyxal essais`, adresse de retour du §4. Copier `Client ID` et `Client Secret`.
4. Ouvrir l'essai de « Sage Accounting » du Royaume-Uni depuis [sage.com/en-gb](https://www.sage.com/en-gb/), avec une
   société **fictive** et la même adresse. Si une carte bancaire ou un numéro officiel est exigé, s'arrêter et le noter.
5. Créer 2 clients fictifs et 1 facture laissée en **brouillon**.
6. Noter dans le suivi la date de fin de l'essai.
7. Vérifier : l'écran d'accord propose bien « United Kingdom ».

#### Smartsheet, pas à pas (E26)

1. Attendre le signal du CTO, comme pour toute la vague E.
2. Ouvrir l'essai de l'offre **Business** avec l'adresse d'essai, sans carte. Noter la date de fin dans le suivi.
3. Regarder l'adresse une fois connecté : `app.smartsheet.com` donne la région `us`, `app.smartsheet.eu` donne `eu`,
   `app.smartsheet.au` donne `au`. La noter.
4. Créer une feuille de 10 lignes fictives et un dossier.
5. Le jeton : image du profil, en bas à gauche → **Personal Settings** → **API Access** → « Generate new access token » → nom
   `lyxal-essais` → copier. Il ne s'affiche **qu'une fois**. Si l'onglet manque, l'essai n'ouvre pas l'API : le noter
   et s'arrêter.
6. L'application : s'inscrire sur la [page des développeurs](https://developers.smartsheet.com/register) avec la même
   adresse, puis Account → **Developer Tools** → « Create Developer Profile » → « Create New App » → nom, adresse de
   retour → copier `App client id` et `App secret`. **Ne pas** la publier.

#### Kizeo Forms, Yuman, Synchroteam et Mapotempo, pas à pas (E27 à E30)

Dans les quatre cas : attendre le signal du CTO, noter la date de fin de l'essai, n'écrire que des données fictives. Si
une carte bancaire est demandée, s'arrêter et le noter.

**Kizeo Forms (E27)** — des formulaires remplis sur le téléphone.

1. Ouvrir la page de la ligne et s'inscrire avec l'adresse d'essai. Noter le **code société** (« company code »).
2. Créer un formulaire « Visite de chantier » avec 3 questions, dont une photo, et une liste de 5 lignes.
3. Remplir le formulaire 5 fois depuis le téléphone ou le site.
4. Le même jour, écrire à **support@kizeo.com** depuis l'adresse de l'administrateur du compte. Objet : « Jeton d'API pour
   un compte d'essai ». Texte : « Bonjour, pouvez-vous créer un jeton pour l'API de notre compte d'essai ? Code
   société : […]. Utilisateur : […]. Merci. » Ne pas envoyer de mot de passe.
5. Ranger le jeton reçu dans le coffre, puis **effacer le message** qui le contient.
6. Vérifier : une valeur dans le coffre, et le nom du formulaire noté dans le suivi.

**Yuman (E28)** — la gestion de la maintenance.

1. Ouvrir l'essai, avec une entreprise fictive.
2. Créer 2 clients, 2 sites et 3 interventions. Laisser le devis en **brouillon**.
3. Aller dans **Account** → **Settings** (« Compte », « Paramètres »), chercher la partie « API », l'activer, copier la clé.
4. Si cette partie manque, l'essai n'ouvre pas l'API : le noter et s'arrêter.

**Synchroteam (E29)** — le planning des techniciens.

1. S'inscrire à l'essai. Noter le **nom de domaine** choisi à l'inscription ; il se lit au début de l'adresse
   une fois connecté (`https://atelier.synchroteam.com` donne `atelier`).
2. Créer 2 clients, 2 pièces et 3 interventions, sans envoyer de message.
3. Aller dans **Configuration** → **Authentication Key** (« Clé d'authentification ») et copier la clé.
4. Vérifier : deux valeurs dans le coffre, le domaine et la clé.

**Mapotempo (E30)** — le calcul des tournées.

1. Remplir le formulaire de la ligne : l'accès s'ouvre aussitôt.
2. Une fois connecté, **copier l'adresse de la page** dans le suivi : Claude doit savoir si elle commence bien par
   `https://app.mapotempo.com`.
3. Ajouter 5 mairies comme adresses, 1 véhicule et 1 plan de tournées. Ne rien envoyer à un boîtier.
4. La clé : ouvrir son **profil** (nom ou image, en haut), chercher « clé d'API » (« API key »), copier. Si elle ne se voit
   pas, demander à Claude, sans montrer d'écran.

#### 360Learning, Edusign et Dendreo, pas à pas (E31 à E33)

Dans les trois cas : attendre le signal du CTO, noter la date de fin de l'essai, n'écrire que des données fictives. Si une
carte bancaire est demandée, s'arrêter et le noter. **Chaque apprenant a l'adresse de la boîte 0.2** : ces logiciels
écrivent aux personnes.

**360Learning (E31)** — la formation en ligne d'une entreprise.

1. Remplir le formulaire de la ligne. Si un rendez-vous est proposé à la place, le transmettre au CTO.
2. Une fois connecté, regarder l'adresse : `app.360learning.com` veut dire Europe, donc noter `eu`.
3. Créer 1 groupe, 3 utilisateurs, 1 cours et 1 parcours.
4. Ouvrir les réglages de la plateforme, partie **API v2** ([aide, en anglais](https://360learning.readme.io/docs/step-1-get-your-api-credentials)), et
   créer des identifiants nommés `lyxal-essais`. Le secret ne s'affiche **qu'une fois**.
5. Si cette partie manque, l'essai n'ouvre pas l'API : le noter et s'arrêter.
6. Vérifier : deux valeurs dans le coffre et la région.

**Edusign (E32)** — l'émargement des formations.

1. S'inscrire par le bouton de la ligne, avec l'établissement fictif « Centre Exemple ».
2. Créer 1 groupe, 3 apprenants, 1 intervenant et 2 cours. Ne rien envoyer à signer sans Claude.
3. Aller dans **Settings** → **API & MCP** (« Paramètres ») → « Generate an API Key », nom `lyxal-essais`. La clé ne s'affiche
   **qu'une fois** ([aide](https://help.edusign.com/en/articles/4742582-edusign-api-api-keys-and-access)).
4. Plus tard, le webhook : ouvrir les [applications privées](https://app.edusign.com/school/applications/private-apps), créer
   « Lyxal essais », et copier son `Client Secret`. **Ce n'est pas la clé d'API.** Coller l'adresse donnée par Claude.
5. Vérifier : la clé dans le coffre, puis le secret le moment venu.

**Dendreo (E33)** — la gestion d'un organisme de formation.

1. Créer le compte. L'adresse prend la forme `https://pro.dendreo.com/<compte>/` : noter `<compte>`.
2. Créer 1 entreprise, 3 participants, 1 module et 2 actions de formation.
3. Dans les réglages, chercher « API » et copier la clé. Si elle ne se voit pas, la demander par l'aide du logiciel.
   Texte : « Bonjour, pouvez-vous m'indiquer où trouver la clé de l'API V2 de notre compte d'essai ? Merci. »
4. Vérifier : la clé et le nom du compte dans le coffre.

#### Personio, Recruitee et Workable, pas à pas (E34 à E36)

Dans les trois cas : attendre le signal du CTO, noter la date de fin de l'essai. Si une carte bancaire est demandée,
s'arrêter et le noter. **Aucune vraie personne** : salariés et candidats inventés (§3.5), tous avec l'adresse de la boîte
0.2. **Ne publier aucune offre** : elle partirait sur de vrais sites d'emploi.

**Personio (E34)** — les dossiers du personnel.

1. S'inscrire par le lien de la ligne, avec l'entreprise fictive « Atelier Exemple ». Garder les données d'exemple proposées.
2. Ajouter 3 salariés fictifs, 2 absences et 1 projet.
3. Ouvrir **Marketplace** → **Connected integrations** → **Create custom integration** ([aide, en anglais](https://developer.personio.de/docs)),
   nom `lyxal-essais`. Cocher tous les droits de lecture et d'écriture.
4. Copier `Client ID` et `Client secret` dans le coffre tout de suite.
5. Si « Marketplace » ou les clés manquent, l'essai n'ouvre pas l'API : le noter et s'arrêter.
6. Le webhook se règle plus tard, **avec Claude**.
7. Vérifier : deux valeurs dans le coffre.

**Recruitee (E35)** — le recrutement ; le logiciel s'appelle aussi « Tellent Recruitee ».

1. S'inscrire par le bouton de la ligne. Noter la date de fin affichée.
2. Créer 2 offres **en brouillon** et 3 candidats fictifs.
3. Ouvrir **Settings** → **Apps and plugins** → **Personal API tokens** → « + New token », nom `lyxal-essais`. Le mot de
   passe est redemandé ([aide](https://support.recruitee.com/en/articles/8213076-faq-api)).
4. Copier le jeton **et** le « Company ID », affiché sur la même page.
5. Plus tard, le webhook : **Settings** → **Apps and plugins** → **Webhooks**. Coller l'adresse donnée par Claude, puis copier le
   secret. Un message d'essai part tout de suite : noter si l'écran affiche une erreur.
6. Vérifier : le jeton et le Company ID dans le coffre.

**Workable (E36)** — le recrutement et les dossiers du personnel.

1. S'inscrire par le lien de la ligne. L'essai n'accepte qu'une offre à la fois.
2. Regarder l'adresse du compte : si elle est `https://atelier.workable.com`, le sous-domaine est `atelier`. Le noter.
3. Créer 1 offre **en brouillon** et 3 candidats fictifs.
4. En haut à droite, ouvrir le menu → **Integrations** → « Generate new token », et cocher tous les droits. Le jeton ne s'affiche
   **qu'une fois** ([aide](https://workable.readme.io/reference/generate-an-access-token)).
5. Si ce menu manque, l'API est réservée aux offres payantes : le noter et s'arrêter.
6. Vérifier : le jeton et le sous-domaine dans le coffre.

#### Beds24 et Guesty, pas à pas (E37 et E38)

Attendre le signal du CTO, noter la date de fin de l'essai. **Ne relier aucun vrai site de réservation** (Airbnb, Booking.com…) :
prix et disponibilités y partiraient. Voyageurs inventés (§3.5), avec l'adresse de la boîte 0.2. **Aucune carte bancaire**, même
fausse.

**Beds24 (E37)** — la gestion de locations et de petits hôtels.

1. S'inscrire par le lien de la ligne : remplir « Create your account », puis « Join now ». Le mot de passe arrive par courriel.
2. Créer 1 logement « Gîte Exemple » avec 1 chambre et 2 réservations dans le mois.
3. Ouvrir **Marketplace** → **API** → « Generate invite code » ([aide, en anglais](https://wiki.beds24.com/index.php/Category:API_V2)). Cocher tous
   les droits. Le code vaut **24 heures** : faire l'étape 4 le jour même.
4. Ouvrir la [page d'essai de l'API](https://api.beds24.com/v2/), partie « Authentication », ligne `/authentication/setup` → « Try it
   out ». Coller le code dans la case `code`, puis « Execute ».
5. La réponse contient `refreshToken`. Copier **cette** valeur dans le coffre, pas celle nommée `token`, qui ne dure qu'un jour.
6. Vérifier : le jeton de renouvellement dans le coffre, 2 réservations visibles.

**Guesty (E38)** — la gestion de locations saisonnières.

1. S'inscrire par le lien de la ligne. **Prendre l'offre Lite**, seule à avoir un essai.
2. Créer 1 logement « Gîte Exemple » sans le publier, et 2 réservations.
3. Ouvrir **Integrations** → **Developer tools** → **OAuth applications** et créer une application, nom `lyxal-essais`
   ([aide, en anglais](https://open-api-docs.guesty.com/docs/quick-start-guide)).
4. Copier `Client ID` et `Client Secret` dans le coffre tout de suite : le secret ne s'affiche **qu'une fois**.
5. Si ce menu manque, l'offre n'ouvre pas l'API : le noter et s'arrêter.
6. **Ne pas tester la clé soi-même** : Guesty n'accepte que cinq connexions par jour.
7. Vérifier : deux valeurs dans le coffre.

#### Lightspeed Retail, pas à pas (E39)

Attendre le signal du CTO, noter la date de fin de l'essai. **Aucune carte bancaire**, même fausse ; aucun moyen de paiement réel.

1. Ouvrir l'essai par le premier lien de la ligne, « Start a free trial ». Boutique `Lyxal essais`, activité au choix, devise euro.
2. Noter le nom de la boutique : c'est le début de l'adresse affichée une fois connecté, avant `.retail.lightspeed.app`. Lyxal ne
   demande que ce début.
3. Si l'adresse ne finit pas par `.retail.lightspeed.app`, c'est un autre produit de Lightspeed : le noter et s'arrêter.
4. Créer 3 produits et 2 clients inventés (§3.5), puis enregistrer 2 ventes payées en **espèces**.
5. S'inscrire sur le site des développeurs par le second lien. Le mot de passe de la boutique n'y marche pas : c'est normal.
6. Créer une [application](https://developers.retail.lightspeed.app/applications/add) : nom `lyxal-essais`, adresse de retour du §4.
7. Copier `Client ID` et `Client Secret` dans le coffre. L'application est marquée « Not Approved » : c'est normal, elle marche
   pour 30 boutiques. **Ne pas demander l'approbation.**
8. Vérifier : trois valeurs dans le coffre, 2 ventes visibles.

#### La Growth Machine, pas à pas (E40)

1. S'inscrire avec l'adresse d'essai, sans carte. Noter le jour de fin.
2. **Ne relier aucun vrai compte LinkedIn** : le service écrirait à de vraies personnes. Relier seulement la boîte 0.2.
3. Dans les réglages, partie API, copier la clé dans le coffre.
4. Créer une audience `lyxal-essais` et deux contacts à l'adresse de la boîte 0.2.
5. Créer une campagne et **ne pas la lancer** : Claude le fait.
6. Vérifier : une clé dans le coffre, 2 contacts visibles.

### 7.F 💶 ✉️ Payant, ou accès à demander à l'éditeur (40)

**Le premier jour**, depuis l'adresse de l'entreprise (accord du CTO du 25 décembre 2026) :

* **s'inscrire seul** : F2 Qonto, F7 HelloAsso, F8 QuickBooks, F9 Procore, F11 Fintecture, F12 Alma ;
* **envoyer un message** ✉️ : F10 Inqom, F13 Ankorstore, F14 Weezevent, F15 Taleez, F16 iAdvize, F17 Chift,
  F18 MyUnisoft, F19 Sage Active, F20 Dashdoc, F21 Samsara, F22 Wedof, F23 Welcome to the Jungle, F24 Teamtailor, F25 Hibob, F26 Cloudbeds, F27 Hostaway, F28 Lightspeed Restaurant, F29 TheFork,
  F30 Innovorder, F31 Back Market, F32 Lengow, F33 Colissimo, F34 Batch, F35 Partoo, F36 Avis Vérifiés, F37 Trustpilot, F38 Mention, F39 Goodflag, F40 Universign, et E1 Pennylane ;
* **ne rien envoyer** : F1 PayFit (fermé), F3 Urssaf (dossier avec le CTO), F4 Lucca, F5 Factorial et
  F6 Spendesk (décision du CTO).

Noter la date puis la réponse dans le suivi, et transmettre toute proposition de prix ou de contrat au CTO
**sans l'accepter**.

#### L'environnement de test 🧪

Beaucoup de services existent en double : le **vrai** (« production », « live ») et une **copie de test**
(« sandbox », « bac à sable », « démo », « staging »), avec de fausses données. Notre connecteur sait
parler aux deux. Pour les lignes 🧪, on travaille **seulement dans la copie de test**.

**Trois règles, toujours les mêmes :**

1. **Prendre les clés de la copie de test.** Elles sont différentes des vraies clés. Une vraie clé ne marche
   pas dans la copie, et l'inverse non plus : se tromper donne une erreur, pas un accident.
2. **Noter l'environnement dans le coffre**, à côté des clés : `Environnement : sandbox` (ou la valeur du
   tableau ci-dessous).
3. **Donner cette valeur au moment de brancher** : Claude, côté projet, la mettra dans le réglage
   `environment` de la connexion. **Si on ne met rien, c'est le vrai service.** La valeur ne se change plus
   ensuite : pour passer au vrai service, on crée une autre connexion.

| Service | Comment obtenir l'accès de test | Ce qu'on range dans le coffre | Valeur de `environment` |
| :--- | :--- | :--- | :--- |
| Qonto (F2) | seul, sur le portail développeur | `Client ID`, `Client secret` et **`Staging token`** de l'application de test | `sandbox` |
| Lucca (F4) | clients seulement : le compte de test ou de démonstration de l'entreprise | `Client ID`, `Client secret` créés **dans ce compte de test**, nom du compte | `test` si l'adresse finit par `ilucca-test.net`, `demo` si elle finit par `ilucca-demo.net` |
| Factorial (F5) | à demander au commercial | `Client ID`, `Client secret` ou `API key` de démonstration | `sandbox` |
| Spendesk (F6) | à demander à support-public-api@spendesk.com | `Client ID`, `Client secret` de démonstration ; à l'écran d'accord, choisir **une seule entreprise**, pas toute l'organisation | `sandbox` |
| HelloAsso (F7) | seul, sur le site de test | `Client ID`, `Client secret` de l'association de test | `sandbox` |
| QuickBooks (F8) | seul, sur le portail d'Intuit | `Client ID`, `Client secret` **Development**, `Realm ID` de la société fictive | `sandbox` |
| Procore (F9) | seul, sur le portail développeur | `Client ID`, `Client secret` **Sandbox**, numéro de l'entreprise du bac à sable | `sandbox` |
| Inqom (F10) | à demander à hello@inqom.com | `Client ID`, `Client secret` de recette | `sandbox` |
| Fintecture (F11) | seul, sur la console | `app_id`, `app_secret`, clé privée de l'application **sandbox** | `sandbox` |
| Alma (F12) | seul, sur le tableau de bord de test | clé d'API de test | `sandbox` |
| Ankorstore (F13) | à demander à api@ankorstore.com | `Client ID`, `Client secret` de test | `sandbox` |
| Dashdoc (F20) | à demander par le formulaire de contact | `Clé d'API` du bac à sable | `sandbox` |
| Boxtal (B14) | seul, sur le site de test | `Clé d'accès`, `Clé secrète` de test | `sandbox` |
| Légifrance (C3) | seul : application « sandbox » de PISTE, conditions d'usage de l'API à accepter aussi pour le bac à sable | `Client ID`, `Client Secret` de l'application **sandbox** | `sandbox` |
| INPI (B3) | site de test séparé ; l'ouverture d'un compte n'y est pas expliquée : **inutile pour nos essais**, les données sont publiques et nous ne faisons que lire | adresse électronique et mot de passe du compte normal | rien (vrai service) |
| Urssaf — Tiers de prestation (F3) 🛑 | aucun environnement de test annoncé publiquement : à demander à habilitation-api@urssaf.fr | rien pour l'instant | aucune : vrai service seulement |

**Salesforce (D16) : attention au piège.** Le compte gratuit « Developer Edition » est un compte à part
entière : on s'y connecte par `login.salesforce.com`, donc `environment` reste **`production`**. On n'y met que
des données fictives. La valeur `sandbox` ne sert qu'à une entreprise cliente de Salesforce qui a créé sa propre
copie de test : elle s'y connecte par `test.salesforce.com`. Se tromper donne « identifiant refusé », rien de
grave.

La ligne 🛑 toucherait de vraies personnes : on ne branche rien sans l'accord du CTO.

| N° | Service | Quoi créer, et où | À ranger dans le gestionnaire | Droits à cocher | Données fictives | Webhook testé ? | Coût | Vérifié |
| :-: | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| F1 | **PayFit** `payfit` | **Fermé pour l'instant : ne rien envoyer.** PayFit a suspendu les nouvelles demandes d'intégration, sans date de reprise ([page à rouvrir une fois par mois](https://developers.payfit.io/docs/how-to-become-a-partner)). Sinon, il faut être client | `Clé d'API`, identifiant de l'entreprise (`company_id`), secret du webhook | collaborateurs, contrats, absences en lecture | 2 salariés fictifs | oui : adresse à coller chez le service | abonnement affiché à 27 € par mois et par collaborateur 💶 | ✔ 25/12/2026 |
| F2 | **Qonto** `qonto` | 🧪 S'inscrire seul sur le [portail développeur](https://developers.qonto.com/sign-up/) (examen d'environ 48 h si on n'est pas client). Cas d'usage, **impossible à changer ensuite** : « Connect your customers' Qonto accounts to your platform » ; ne pas choisir « Embed ». Dans le bac à sable, ne pas cliquer « Open an account ». Le **« Staging token »** est affiché sous les identifiants de l'application : sans lui, Qonto refuse tout. Avant de brancher, ouvrir l'application web de test depuis le portail et y rester connecté ([aide](https://docs.qonto.com/guides/authentication/oauth-sandbox)) ; si un code par SMS est demandé dans le bac à sable : `123456` | `Client ID`, `Client secret`, `Staging token` ; « Environnement : `sandbox` ». **Jamais** la clé du compte réel de l'entreprise | organisation, transactions, justificatifs en lecture ; adresse de retour | les données du bac à sable | oui : créé tout seul par Lyxal | portail gratuit ; vrai compte dès 9 € HT par mois, payé à l'année 💶 | ✔ 25/12/2026 |
| F3 | **Urssaf — Tiers de prestation (avance immédiate)** `urssaf_tiers_prestation` | 🛑 **Dossier à préparer avec le CTO, ne pas l'envoyer seul** : [démarche en ligne](https://demarche.numerique.gouv.fr/commencer/api-tiers-de-prestations), ouverte aux éditeurs (cocher « Je suis éditeur de logiciel »). Pièces : SIRET, attestation fiscale de moins d'un mois, RIB, pièce d'identité du dirigeant, justificatif de promotion. Questions : habilitation-api@urssaf.fr, 0806 80 60 28 | `Client ID`, `Client secret` | droit « tiers de prestation » | aucune sans accord du CTO : ce sont de vrais particuliers | non | non affiché, soumis à habilitation | ✔ 25/12/2026 |
| F4 | **Lucca** `lucca` | 🧪 Client seulement ([Lucca](https://www.lucca.fr/)) : un client a un compte de test (`….ilucca-test.net`) et parfois de démonstration (`….ilucca-demo.net`), que notre connecteur accepte ; l'option payante « sandbox » (autre adresse) ne l'est pas. Créer la clé **dans le compte de test**. **Décision du CTO avant tout message** ; objet : « Prix d'un bac à sable pour un éditeur » | `Client ID`, `Client secret`, nom du compte (ce qui précède `.ilucca…`) ; « Environnement : `test` » ou « `demo` » | salariés, départements, établissements en lecture | 2 salariés fictifs | non | 💶 [par collaborateur, sur devis](https://www.lucca.fr/tarifs/) | ✔ 25/12/2026 |
| F5 | **Factorial** `factorial` | 🧪 L'environnement de démonstration se demande au commercial de [Factorial](https://factorial.fr/) ([aide](https://apidoc.factorialhr.com/docs/production-and-demo)). **Décision du CTO avant tout message** ; objet : « Accès à l'environnement de démonstration pour un éditeur » | `API key` ; `Client ID`, `Client secret` **de démonstration** ; « Environnement : `sandbox` » | salariés, congés en lecture et écriture ; adresse de retour | 2 salariés fictifs | non | dès 5 € par mois et par utilisateur 💶 | ✔ 25/12/2026 |
| F6 | **Spendesk** `spendesk` | 🧪 Le compte de démonstration s'obtient en demandant l'[accès à l'API](https://developer.spendesk.com/reference/getting-access). **Décision du CTO avant tout message** ; objet : « Partner OAuth application and demo credentials », à support-public-api@spendesk.com | `Client ID`, `Client secret` de démonstration, date d'expiration de la clé ; « Environnement : `sandbox` » | lecture : portefeuille, dépenses, fournisseurs | celles de la démonstration | non | 💶 sur devis | ✔ 25/12/2026 |
| F7 | **HelloAsso** `helloasso` | 🧪 Sur le site de test ([inscription](https://auth.helloasso-sandbox.com/inscription)) : « Créer mon asso de test », avec une **association fictive** et des documents fictifs ([règles](https://dev.helloasso.com/docs/environnements-production-et-sandbox-test)). Vérifier que l'adresse contient toujours « sandbox ». La vérification de l'association se simule dans la boîte à outils du site de test | `Client ID`, `Client secret`, clé de signature des notifications ; « Environnement : `sandbox` » | aucun choix à faire | 1 formulaire gratuit non publié | oui : adresse à coller chez le service | bac à sable : prix non affiché | ◐ 25/12/2026 ; à vérifier : site de test |
| F8 | **QuickBooks** `quickbooks` | 🧪 S'inscrire seul chez [Intuit](https://developer.intuit.com/) (« Sign Up ») : une société fictive se crée toute seule ([aide](https://developer.intuit.com/app/developer/qbo/docs/develop/sandboxes/manage-your-sandboxes)). Choisir la France si elle est proposée. Clés : « Keys and credentials » → « Development ». Ne pas demander les clés de production | `Client ID`, `Client secret` **Development**, numéro de la société fictive (`Realm ID`), jeton du webhook ; « Environnement : `sandbox` » | **Accounting** ; adresse de retour | 2 clients, 1 facture | oui : adresse à coller chez le service | bac à sable : prix non affiché ; vrai service 💶 | ✔ 25/12/2026 ; à vérifier : pays proposés |
| F9 | **Procore** `procore` | 🧪 S'inscrire seul sur le [portail développeur](https://developers.procore.com/signup), puis créer une application et son « Developer Sandbox » ([aide](https://developers.procore.com/documentation/development-environments)). Prendre les identifiants **Sandbox** (onglet « Credentials »), pas ceux de production. Ne pas demander la vérification pour la production | `Client ID`, `Client secret` **Sandbox**, numéro de l'entreprise du bac à sable (`company_id`) ; « Environnement : `sandbox` » | projets, annuaire, documents ; adresse de retour | 1 chantier fictif | non | compte développeur gratuit ; vrai service 💶 [sur devis](https://www.procore.com/pricing) | ✔ 25/12/2026 ; à vérifier : écrans du bac à sable |
| F10 | **Inqom** `inqom` | 🧪 Écrire à **hello@inqom.com** (le formulaire du site vise les cabinets comptables). Objet : « Éditeur : accès de test à l'API Inqom et application OAuth ». Demander un accès à la **recette** (`api-staging.inqom.com`) | `Client ID`, `Client secret` de recette ; « Environnement : `sandbox` » | données comptables (`apidata`) ; adresse de retour | 1 dossier comptable fictif | non | ✉️ prix à demander | ✔ 25/12/2026 ; à vérifier : conditions d'accès |
| F11 | **Fintecture (paiement par virement)** `fintecture` | 🧪 S'inscrire seul sur la [console](https://console.fintecture.com/auth/signup) : le bac à sable marche aussitôt. **S'arrêter là** : l'activation réelle demande Kbis, pièce d'identité et RIB (CTO) et ferait de **vrais virements**. | `app_id`, `app_secret`, clé privée de l'application **sandbox** ; « Environnement : `sandbox` » | application **PIS** (paiement) | 1 demande de paiement de 1 €, dans le bac à sable | non | non affiché | ✔ 25/12/2026 |
| F12 | **Alma (paiement en plusieurs fois)** `alma` | 🧪 S'inscrire seul sur le [tableau de bord de test](https://dashboard.sandbox.getalma.eu/new-register) ; vérifier que l'adresse contient bien « sandbox ». Clé : Paramètres → Configuration d'API ([aide](https://docs.almapay.com/reference/authentification)) ; blocage : support@getalma.eu | `Clé d'API` **de test** ; « Environnement : `sandbox` ». **Jamais** de clé réelle (`sk_live_…`) | aucun choix à faire | 1 paiement de test | non | non affiché | ✔ 25/12/2026 ; à vérifier : formulaire (contrôle anti-robot) |
| F13 | **Ankorstore** `ankorstore` | 🧪 Écrire à **api@ankorstore.com** : le compte de test est ouvert par Ankorstore ([aide, « Testing API »](https://ankorstore.github.io/api-docs/)). Objet : « Public sandbox account for a software integration ». Ajouter : « Nous ne sommes pas une marque vendue sur Ankorstore. » | `Client ID`, `Client secret` de test, secret du webhook ; « Environnement : `sandbox` » | aucun choix à faire | 2 produits non publiés | oui : adresse à coller chez le service | ✉️ prix à demander | ✔ 25/12/2026 ; à vérifier : acceptation d'une marque d'essai |
| F14 | **Weezevent (billetterie)** `weezevent` | Un compte gratuit [Weezevent](https://weezevent.com/fr/), puis écrire à **support@weezevent.com**. Objet : « Demande de client ID et client secret pour l'API ». Ajouter le nom et le numéro de l'organisation ([aide](https://docapi.weezevent.com/#/authentication)) | `Client ID`, `Client secret`, numéro de l'organisation | billetterie en lecture | 1 événement gratuit non publié | non | ✉️ compte sans abonnement | ✔ 25/12/2026 ; à vérifier : délai du support |
| F15 | **Taleez (recrutement)** `taleez` | Le [formulaire de démonstration](https://taleez.com/contact/demo) ; questions d'API : **tech.support@taleez.com**. Objet : « Compte d'essai avec API & Webhooks ». Clés ensuite dans Paramètres → « API & Webhooks » | `Clé secrète` d'API | offres et candidats en lecture et écriture | 1 offre non publiée, 2 candidats fictifs | non | ✉️ prix non affiché | ✔ 25/12/2026 |
| F16 | **iAdvize** `iadvize` | Le [formulaire de compte développeur](https://docs.google.com/forms/d/e/1FAIpQLSfKbBBwHtXU60D0bw6dPejF1_h2VBiPAf60LpQWtJ7h6dvXeg/viewform) (compte Google nécessaire ; réponse annoncée sous 48 h, [aide](https://docs.iadvize.dev/apps/build-your-app/getting-started)). Projet : « Relier les conversations iAdvize à un logiciel de gestion » | adresse et mot de passe d'un **utilisateur réservé aux essais** | utilisateur administrateur | 1 projet d'essai, 1 conversation | non | ✉️ 💶 sur contrat | ✔ 25/12/2026 |
| F17 | **Chift** `chift` | Le [formulaire de contact](https://www.chift.eu/contact). Objet : « Éditeur de logiciel : accès Sandbox à l'API unifiée ». Pas à pas ci-dessous | `Account ID`, `Client ID`, `Client secret` d'une clé **Sandbox** ; plus tard le secret du webhook | toutes les API de la Sandbox | celles de la Sandbox | oui : adresse à coller chez le service | ✉️ 💶 prix non affiché | page de contact ✔ 30/12/2026 ; à vérifier : champs du formulaire |
| F18 | **MyUnisoft** `myunisoft` | [Devenir éditeur partenaire](https://myu.fr/cabinet-comptable/programme-editeurs-partenaires/) → « Devenez partenaire » ; sinon commercial@myunisoft.fr, 01 87 44 95 80. Objet : « Éditeur partenaire : clé d'API et environnement de test ». Pas à pas ci-dessous | clé secrète de partenaire (`X-Third-Party-Secret`), clé du dossier d'essai ; plus tard le secret du webhook | écritures, plan comptable, balance, documents | 1 dossier fictif du cabinet d'essai | oui : créé avec MyUnisoft | ✉️ convention de partenariat → CTO | page ✔ 30/12/2026 ; à vérifier : champs à l'écran |
| F19 | **Sage Active** `sage_active` | Demander un abonnement d'essai par le [formulaire d'aide de Sage](https://developer.sage.com/active/docs/latest/g/resources/overview/support). Objet : « Sage Active subscription for a software integration (France) ». Pas à pas ci-dessous | `Client ID`, `Client Secret`, `Subscription Key` ; « Région : `fr` » | lecture et écriture ; adresse de retour | 2 clients, 1 produit, 1 devis | non : Lyxal relit la liste | ✉️ 💶 prix à demander | connexion au logiciel ✔ 30/12/2026 ; à vérifier : pages de Sage, que notre outil n'a pas pu ouvrir |
| F20 | **Dashdoc (transport routier)** `dashdoc` | 🧪 Le [formulaire de contact](https://www.dashdoc.com/fr/contact). Objet : « Éditeur de logiciel : accès à l'API et au bac à sable ». Pas à pas ci-dessous | `Clé d'API` **du bac à sable** ; plus tard le secret du webhook ; « Environnement : `sandbox` » | lecture et écriture | 2 transports, 1 chauffeur et 1 véhicule fictifs | oui : adresse à coller chez le service | ✉️ 💶 API en module payant | ✔ 30/12/2026 |
| F21 | **Samsara (suivi de flotte)** `samsara` | La [page de contact](https://www.samsara.com/fr/company/contact). Objet : « Éditeur de logiciel : compte de test européen pour l'API ». Pas à pas ci-dessous | `API token`, « Région : `eu` » ; `OAuth client ID`, `OAuth client secret` | véhicules, chauffeurs, itinéraires, formulaires et organisation ; adresse de retour | 2 itinéraires, 1 adresse | non : Lyxal relit la liste | ✉️ 💶 prix non affiché ; le suivi réel demande un boîtier | ✔ 30/12/2026 |
| F22 | **Wedof (dossiers CPF)** `wedof` | La page de contact de [wedof.fr](https://www.wedof.fr/). Objet : « Éditeur de logiciel : compte de démonstration pour l'API ». Pas à pas ci-dessous | `Clé d'API` d'un compte **de démonstration** | lecture et écriture | ceux du compte de démonstration ; **jamais un vrai dossier CPF** | non : Lyxal relit la liste | ✉️ 💶 l'API est une offre payante | ◐ 30/12/2026 : le site refuse notre outil ; prix à lire à l'écran |
| F23 | **Welcome to the Jungle (recrutement)** `welcome_to_the_jungle` | Le [centre d'aide](https://help.welcometothejungle.com/kb-tickets/new), « Envoyer une demande ». Objet : « Éditeur de logiciel : jeton d'API Welcome Kit et espace d'essai ». Pas à pas ci-dessous | le jeton d'API envoyé par l'éditeur | droits `me_r`, `jobs_rw`, `candidates_rw` et les autres droits sans `su_` ni `cms_` | 1 offre **non publiée**, 3 candidats | non : Lyxal relit la liste | ✉️ 💶 prix à demander | ✔ 30/12/2026 |
| F24 | **Teamtailor (recrutement)** `teamtailor` | Le [formulaire de démonstration](https://www.teamtailor.com/fr/demo/). Objet : « Éditeur de logiciel : compte d'essai pour l'API ». Pas à pas ci-dessous | clé d'API ; « Région : `eu` » | tous les droits de lecture et d'écriture | 1 offre **non publiée**, 3 candidats | non : Lyxal relit la liste | ✉️ 💶 prix non affiché | ✔ 30/12/2026 |
| F25 | **Hibob (dossiers du personnel)** `hibob` | La [page des partenaires](https://www.hibob.com/partner/), choix « Tech Partner ». Pas à pas ci-dessous | identifiant et jeton de l'utilisateur de service (`ID`, `Token`) | un groupe de droits avec toutes les données de lecture et d'écriture | 3 salariés, 2 congés | non : Lyxal relit la liste | ✉️ compte d'essai promis aux partenaires | ✔ 30/12/2026 |
| F26 | **Cloudbeds (gestion d'hôtel)** `cloudbeds` | 🧪 Écrire à **integrations@cloudbeds.com** ([aide, en anglais](https://developers.cloudbeds.com/docs/request-your-sandbox)). Objet : « Sandbox request for a software integration ». Pas à pas ci-dessous | la clé d'API (`API Key`) | tous les droits de lecture et d'écriture | 2 réservations | oui : réglé avec Claude | ✉️ prix et délai non affichés | ✔ 30/12/2026 |
| F27 | **Hostaway (locations saisonnières)** `hostaway` | La [page des prix](https://www.hostaway.com/pricing/), qui mène à une demande de démonstration. Objet : « Software company: test account for the public API ». Pas à pas ci-dessous | `Account ID`, `API key` | aucun choix : la clé ouvre tout le compte | 1 logement **non publié**, 2 réservations | non : Lyxal relit la liste | ✉️ 💶 prix non affiché | ✔ 30/12/2026 ; à vérifier : champs du formulaire |
| F28 | **Lightspeed Restaurant (caisse de restaurant, K-Series)** `lightspeed_restaurant` | 🧪 Le [formulaire des partenaires](https://www.lightspeedhq.com/partners/partner-application/) : nom, courriel, entreprise, téléphone. Puis le [portail des développeurs](https://developer-portal.lsk-demo.app), ouvert aux partenaires acceptés. Pas à pas ci-dessous | `Client ID`, `Client Secret` de l'environnement d'**essai** | toutes celles que le portail propose ; adresse de retour | 1 établissement de démonstration, 2 ventes | non : Lyxal relit la liste | ✉️ premier contact sous 24 heures ouvrées ; coût non affiché | ✔ 31/12/2026 |
| F29 | **TheFork (réservation de restaurant)** `thefork` | La [documentation](https://docs.thefork.io/B2B-API/introduction) ne donne pas de contact. Pas à pas ci-dessous. Objet : « B2B API access for a software editor » | `client_id`, `client_secret` ; numéro du restaurant d'essai | aucun choix : TheFork fixe l'accès | 1 restaurant d'essai, 2 réservations | non : Lyxal relit la liste | ✉️ contrat ; prix et délai non affichés | ◐ 31/12/2026 ; à vérifier : l'adresse de contact |
| F30 | **Innovorder (caisse et commande en ligne)** `innovorder` | 🧪 Écrire à **support@innovorder.fr**. Objet : « Éditeur de logiciel : compte d'intégration de préproduction ». Pas à pas ci-dessous | identifiant et mot de passe d'intégration, **préproduction** | lecture et écriture : commandes, cartes, stocks, clients, réservations ; e-reporting en lecture | 1 restaurant d'essai, 5 produits, 2 commandes, 1 créneau de réservation | non : Lyxal relit la liste | ✉️ prix et délai non affichés | ◐ 31/12/2026 ; adresse trouvée chez [Chift](https://docs.chift.eu/help/connectors/pos/innovorder), à confirmer |
| F31 | **Back Market (vente de produits reconditionnés)** `back_market` | 🧪 Écrire à l'éditeur par le [site](https://www.backmarket.fr/). Objet : « Éditeur de logiciel : compte vendeur de préproduction ». Pas à pas ci-dessous | jeton d'API de la **préproduction** ; plateforme | aucun choix à faire | 3 annonces, 2 commandes de test | non : Lyxal relit la liste | ✉️ prix et délai non affichés | ◐ 31/12/2026 ; à vérifier : l'adresse de contact |
| F32 | **Lengow (toutes les places de marché)** `lengow` | Écrire par le [site](https://www.lengow.com/fr/). Objet : « Éditeur de logiciel : compte de démonstration avec accès API ». Pas à pas ci-dessous | `Access token`, `Secret` ; numéro du compte | aucun choix à faire | 1 catalogue de 3 produits, 2 commandes | non : Lyxal relit la liste | ✉️ abonnement ; prix non affiché | ◐ 31/12/2026 |
| F33 | **Colissimo (La Poste)** `colissimo` | Une offre [Colissimo Entreprise](https://www.colissimo.entreprise.laposte.fr/). Pas de compte de test : 🛑 **contrat à décider par le CTO**. Pas à pas ci-dessous | clé de connexion aux Web Services ; « Environnement : `sandbox` » | aucun choix à faire | 2 adresses inventées, 1 étiquette « DEMO » | non : rien n'est relu | ✉️ 💶 contrat ; une étiquette d'essai n'est pas facturée | ✔ 31/12/2026 |
| F34 | **Batch (messages et profils clients)** `batch` | Écrire par la page [Contact](https://batch.com/contact). Objet : « Éditeur de logiciel : projet d'essai avec accès API ». Pas à pas ci-dessous | clé d'API (« REST API key »), clé du **projet** ; secret choisi pour l'alerte | aucun choix à faire | 2 profils inventés, 1 audience, 1 campagne non lancée | oui : adresse à coller chez le service | ✉️ abonnement ; prix non affiché | ✔ 31/12/2026 |
| F35 | **Partoo (fiches d'établissement et avis)** `partoo` | 🧪 La [demande de démonstration](https://www.partoo.co/fr/demo/) ou le [contact](https://www.partoo.co/fr/contactez-nous/). Objet : « Éditeur de logiciel : accès au bac à sable de l'API ». Pas à pas ci-dessous | clé d'API du **bac à sable** ; « Environnement : `sandbox` » ; clé publique de signature | droits de la personne qui crée la clé : administrateur de l'organisation d'essai | 2 établissements inventés, 1 avis de test | oui : réglé avec Claude | ✉️ 💶 prix non affiché | ✔ 01/01/2027 |
| F36 | **Avis Vérifiés (avis clients, Skeepers)** `avis_verifies` | Écrire par le [site](https://skeepers.io/fr/). Objet : « Éditeur de logiciel : compte d'essai avec accès à l'API Verified Reviews ». Pas à pas ci-dessous | `client_id`, `client_secret` ; numéro du site (`website_id`) | lecture des avis, envoi d'une demande d'avis | 2 produits, 2 avis de test | non : Lyxal relit la liste | ✉️ 💶 prix non confirmé | ◐ 01/01/2027 |
| F37 | **Trustpilot (avis clients)** `trustpilot` | La [demande de démonstration](https://business.trustpilot.com/request-demo) : nom, courriel, téléphone, entreprise, site. Objet : « Software company: test account with the API module ». Pas à pas ci-dessous | `API key`, `API secret` ; numéro de l'entreprise (`business unit ID`) | aucun choix à faire | 1 entreprise d'essai ; **aucun faux avis** | non : Lyxal relit la liste | ✉️ 💶 option payante, prix non affiché | ✔ 01/01/2027 |
| F38 | **Mention (veille sur le web)** `mention` | L'[essai](https://mention.com/en/pricing/), puis demander au vendeur l'option API. Objet : « Software company: trial with API access ». Pas à pas ci-dessous | jeton de l'application (`access token`) ; `client_id`, `client_secret` | aucun choix à faire ; adresse de retour si elle est demandée | 1 alerte sur un mot courant, comme « Lyon » | non : Lyxal relit la liste | ⏳ ✉️ 💶 API en option payante, prix et durée de l'essai non affichés | ✔ 01/01/2027 |
| F39 | **Goodflag (signature, français)** `goodflag` | La [page de contact](https://goodflag.com/contact). Objet : « Éditeur de logiciel : plateforme de test et jeton d'API ». Pas à pas ci-dessous | adresse de la plateforme ; jeton d'API ; secret du webhook | droits d'un utilisateur ordinaire, pas d'administration | 2 contacts, 1 parapheur d'essai signé par la boîte 0.2 | oui : adresse à coller chez le service | ✉️ 💶 prix sur devis ; essai de 14 jours annoncé | ✔ 01/01/2027 ; à vérifier : API comprise dans l'essai |
| F40 | **Universign (signature, français)** `universign` | 🧪 La [page de contact](https://universign.com/fr/contactez-nous). Objet : « Éditeur de logiciel : accès à l'environnement de test de l'API ». Pas à pas ci-dessous | clé d'API de **test** ; « Environnement : `test` » | aucun choix à faire | 1 modèle, 1 transaction d'essai signée par la boîte 0.2 | non : Lyxal relit la liste | ✉️ 💶 prix non affiché | ✔ 01/01/2027 |

#### Chift, MyUnisoft, Sage Active, Dashdoc, Samsara, Wedof, les trois logiciels de RH, Cloudbeds, Hostaway, Lightspeed Restaurant, TheFork, Innovorder, Back Market, Lengow et Colissimo, pas à pas (F17 à F33 ; Batch, Partoo, Avis Vérifiés, Trustpilot et Mention, F34 à F38, à la fin)

**Dans les dix-sept cas** : utiliser l'adresse de l'entreprise et le modèle de demande plus bas ; noter la date dans le suivi ;
relancer une seule fois après 7 jours ; ne signer aucun contrat et n'accepter aucun prix : tout va au CTO.

**Chift (F17)** — un service qui relie un logiciel à beaucoup de logiciels de comptabilité et de caisse.

1. Ouvrir le formulaire de la ligne. Copier le modèle de demande et ajouter : « Nous souhaitons d'abord un accès Sandbox. »
2. Si un rendez-vous est proposé, le transmettre au CTO.
3. À l'ouverture du compte, se connecter à la plateforme Chift et choisir l'environnement **Sandbox**, jamais Production.
4. Page **API Keys** ([aide](https://docs.chift.eu/platform/getting-started/create-api-key.md)) : l'`Account ID` est en haut
   à gauche ; créer une clé `lyxal-essais`. Le `Client secret` ne s'affiche **qu'une fois**.
5. Vérifier : trois valeurs dans le coffre, et la mention « Sandbox ».

**MyUnisoft (F18)** — le logiciel des cabinets comptables français.

1. Préparer ce qui est demandé : nom du logiciel, description en deux phrases, logo, adresse du site, et ce que l'on veut
   lire et écrire (écritures, plan comptable, balance, documents).
2. Ouvrir la page de la ligne → « Devenez partenaire ». Si rien ne répond, écrire à l'adresse de la ligne avec le modèle.
3. La **convention** reçue va au CTO, sans la signer.
4. Après accord, MyUnisoft remet une clé de partenaire et un accès à un cabinet d'essai. Ranger la clé.
5. Dans le cabinet d'essai : **Paramètres** → **Connecteurs dossier** → créer une clé pour le dossier fictif, et la ranger.
   Une clé de dossier suffit ; ne pas créer de clé pour tout le cabinet.
6. Demander à MyUnisoft comment créer le webhook d'essai, sans donner l'adresse avant que Claude la fournisse.
7. Vérifier : deux clés dans le coffre, et le nom du dossier fictif.

**Sage Active (F19)** — le logiciel de gestion en ligne de Sage pour la France.

1. Créer un « Sage ID » avec l'adresse de l'entreprise, sur le site développeur de Sage (« Sign up », en haut à droite).
2. Envoyer la demande par le formulaire de la ligne, en décrivant le projet avec le modèle. Le programme pour éditeurs
   n'est pas encore ouvert : c'est la voie indiquée par Sage.
3. Une fois l'accès reçu, se connecter à [Sage Active France](https://www.fr.active.sage.com/). « Organization not found »
   veut dire que l'adresse n'est pas encore reconnue : le signaler à Sage, ne pas créer un second compte.
4. Aller dans **Configuration** → **Public API** → **Application keys** ; remplir les coordonnées, puis « Add a new
   application ». Nom : `Lyxal essais`. Type : **Web Application**.
5. Choisir **Sage Active FR**. « Callback URLs » : l'adresse de retour du §4. « Permissions » : lecture et écriture.
6. Copier `Client ID`, `Client Secret` et `Subscription Key`. Écrire aussi : `Région : fr`.
7. Créer 2 clients, 1 produit et 1 devis fictifs. **Ne valider aucune facture** : elle ne pourrait plus s'effacer. L'adresse
   électronique des clients est la boîte 0.2.
8. Vérifier : trois valeurs et la région dans le coffre. La connexion est à refaire environ une fois par mois.

**Dashdoc (F20)** — le logiciel des transporteurs.

1. Remplir le formulaire de la ligne avec le modèle ci-dessous et ajouter : « Nous avons seulement besoin d'un compte dans
   votre bac à sable. » Si un rendez-vous est proposé, le transmettre au CTO.
2. À l'ouverture, se connecter sur `https://sandbox.dashdoc.eu/app/`. Vérifier que l'adresse contient bien **`sandbox`**.
3. Aller dans **Extensions** (« Add-ons ») → **Intégrations spécifiques** (« Custom Add-ons »), ou **Extensions** → **API**. Créer une
   clé `lyxal-essais`, accès « Read and write ». Elle ne s'affiche **qu'une fois**.
4. Créer 2 transports, 1 chauffeur et 1 véhicule fictifs. N'inviter personne.
5. Plus tard, le webhook : même écran → la connexion créée → « Webhooks » → « Add a webhook ». Coller l'adresse donnée par
   Claude ; dans « Authorization », coller un secret créé par le coffre ; cocher les transports.
6. Vérifier : la clé et « Environnement : `sandbox` » dans le coffre.

**Samsara (F21)** — le suivi des véhicules.

1. Écrire par la page de la ligne, avec le modèle, et ajouter : « Nous n'avons pas besoin de boîtier : des données de
   démonstration suffisent. » Ne signer aucun contrat.
2. À l'ouverture, se connecter sur `https://cloud.eu.samsara.com`. Si l'adresse est `cloud.samsara.com`, sans `eu`, le compte
   est américain : noter et choisir la région `us` au lieu de `eu`.
3. **Settings** → **API Tokens** → créer `lyxal-essais`. Cocher la lecture et l'écriture des véhicules, des chauffeurs, des
   itinéraires (« Routes »), des formulaires (« Form Submissions ») et la lecture de l'organisation (« Org Information »).
4. **Settings** → **OAuth 2.0** (ou « Apps ») → créer une application `Lyxal essais`, adresse de retour du §4, droits de
   lecture et d'écriture. Copier l'identifiant et le secret. **Ne pas** la publier.
5. Créer une adresse et 2 itinéraires fictifs. Vérifier : la région (`eu` ou `us`) est notée.

**Wedof (F22)** — les dossiers de formation payés par le CPF.

1. Ouvrir le site, puis la page de contact ou de démonstration. Écrire avec le modèle, et ajouter : « Nous avons seulement
   besoin d'un compte de démonstration, avec des dossiers fictifs. »
2. **S'arrêter si le compte proposé est relié à un vrai organisme** : une action y change un vrai dossier.
3. À l'ouverture, ouvrir son profil et chercher « API » ou « jeton ». Copier la clé dans le coffre.
4. Vérifier : la clé dans le coffre, et la mention « compte de démonstration » dans le suivi.

**Pour les trois suivants** : que des personnes inventées (§3.5), avec l'adresse de la boîte 0.2, et **aucune offre
publiée**.

**Welcome to the Jungle (F23)** — un site français d'offres d'emploi et son logiciel de recrutement.

1. Ouvrir la page de la ligne et écrire avec le modèle. Ajouter : « Merci de nous donner un jeton de l'API Welcome Kit, avec les droits
   `me_r`, `jobs_rw` et `candidates_rw`, sur un espace d'essai. »
2. **S'arrêter si l'espace proposé est celui d'une vraie entreprise** : le CTO décide.
3. À réception, ranger le jeton dans le coffre, puis effacer le message qui le porte.
4. Créer 1 offre en brouillon et 3 candidats fictifs. Noter la référence de l'offre, visible dans son adresse.
5. Vérifier : le jeton dans le coffre, la référence de l'offre dans le suivi.

**Teamtailor (F24)** — le recrutement et la page « carrières » d'une entreprise.

1. Remplir le formulaire de démonstration avec le modèle. Un appel est proposé : le transmettre au CTO.
2. À l'ouverture du compte, cliquer sur son nom en haut à droite → **Paramètres** → **Intégrations** → **Clés API** → « Nouvelle clé
   API », nom `lyxal-essais`, tous les droits.
3. Regarder l'adresse : `app.teamtailor.com` veut dire Europe, donc noter `eu` ; `app.na.teamtailor.com`, noter `na`.
4. Créer 1 offre en brouillon et 3 candidats fictifs.
5. Vérifier : la clé dans le coffre et la région.

**Hibob (F25)** — les dossiers du personnel ; le logiciel s'appelle « Bob ».

1. Ouvrir la page de la ligne, choisir « Tech Partner » et remplir la demande. **Ne pas accepter de conditions** : les transmettre au CTO.
2. Une fois le compte d'essai ouvert, chercher **Service users** dans les réglages (« Settings ») et créer un utilisateur,
   nom `lyxal-essais` ([aide, en anglais](https://apidocs.hibob.com/docs/api-service-users)). Copier `ID` et `Token` tout de suite.
3. Chercher **Permission groups** dans les réglages, créer un groupe, y mettre cet utilisateur de service et ouvrir tous les
   droits. **Sans cette étape, les réponses sont vides, sans message d'erreur.**
4. Créer 3 salariés fictifs et 2 demandes de congé.
5. Vérifier : deux valeurs dans le coffre et le groupe de droits créé.

**Pour les deux suivants** : ne relier aucun vrai site de réservation, et aucune carte bancaire, même fausse.

**Cloudbeds (F26)** — la gestion d'un hôtel.

1. Écrire à l'adresse de la ligne avec le modèle. Ajouter : le nom de l'entreprise, son site, et « Integration category: accounting and CRM ».
2. À l'ouverture du compte, se connecter sur <https://signin.cloudbeds.com/>.
3. Ouvrir **Account** → **Apps & Marketplace** → **API Credentials** → « + New Credentials ». Nom `lyxal-essais` ; dans
   « Redirect URI », écrire `https://localhost`.
4. Une fenêtre montre un `Client ID` et un `Shared Secret` : la fermer, Lyxal ne s'en sert pas.
5. Sur la même ligne, colonne « API Key », cliquer **Create** et cocher tous les droits. Se reconnecter si l'écran le demande,
   puis approuver.
6. Copier la clé dans le coffre tout de suite : elle ne s'affiche **qu'une fois**. Sans usage pendant 30 jours, elle s'éteint.
7. Le webhook se règle plus tard, **avec Claude**.
8. Vérifier : la clé dans le coffre, 2 réservations visibles.

**Hostaway (F27)** — la gestion de locations saisonnières.

1. Ouvrir la page de la ligne, choisir le plus petit nombre de logements et suivre les écrans. Un appel est proposé : le transmettre au CTO.
2. À l'ouverture du compte, créer 1 logement « Gîte Exemple » et 2 réservations. Sans logement, l'API peut refuser de répondre.
3. Ouvrir **Settings** → **Hostaway API** → « Create ». Dans la liste des partenaires, choisir « Hostaway Public API ».
4. Copier `Account ID` et `API key` dans le coffre tout de suite : la clé ne s'affiche **qu'une fois**
   ([aide, en anglais](https://support.hostaway.com/hc/en-us/articles/360002576293), ◐ à ouvrir au navigateur).
5. Vérifier : deux valeurs dans le coffre.

**Pour les trois suivants** : jamais le compte d'un vrai restaurant. Une commande d'essai y sortirait en cuisine.

**Lightspeed Restaurant (F28)** — la caisse d'un restaurant.

1. Remplir le formulaire de la ligne. Si une case libre existe, écrire : « Software editor. We need a K-Series trial environment to test
   our integration. »
2. Une personne appelle : dire que l'on veut un compte de démonstration K-Series, et rien acheter. Transmettre toute offre au CTO.
3. Une fois accepté, s'inscrire sur le portail des développeurs (deuxième lien de la ligne).
4. Y créer un compte de démonstration, puis une application (« API client ») : nom `lyxal-essais`, adresse de retour du §4, tous les droits
   proposés.
5. Copier `Client ID` et `Client Secret` dans le coffre. Noter « environnement d'essai » : ils ne marchent pas ailleurs.
6. Dans Lyxal, choisir l'environnement `trial`.
7. Vérifier : deux valeurs dans le coffre, 2 ventes payées en espèces dans le compte de démonstration.

**TheFork (F29)** — la réservation de tables.

1. Ouvrir la documentation de la ligne au navigateur, puis « Preliminary steps » : cette page se ferme à notre outil. Y chercher
   l'adresse à qui écrire. Sans adresse, le noter et demander au CTO.
2. Envoyer le modèle de message, avec l'objet de la ligne. Demander : un restaurant d'essai, ses identifiants et le débit permis.
3. **Ne signer aucun contrat** : le transmettre au CTO.
4. À la réponse, mettre `client_id`, `client_secret` et le numéro du restaurant dans le coffre.
5. Vérifier : trois valeurs dans le coffre.

**Innovorder (F30)** — la caisse et la commande en ligne.

1. Écrire à l'adresse de la ligne avec le modèle. Demander un compte d'intégration **de préproduction**, avec un restaurant d'essai.
2. S'ils proposent un accès de production, refuser et le dire au CTO.
3. Mettre l'identifiant et le mot de passe dans le coffre. **Ne pas s'en servir** pour ouvrir le site de gestion.
4. Dans Lyxal, choisir l'environnement `preproduction`.
5. Vérifier : deux valeurs dans le coffre.

**Back Market (F31)** — la vente d'appareils reconditionnés.

1. Demander un compte vendeur de **préproduction**. S'ils ne proposent qu'un compte réel, s'arrêter : ses annonces seraient visibles.
2. Une fois le compte ouvert, aller dans **Options** → **Integrations** et valider la création du jeton.
3. Copier le jeton dans le coffre. Changer le mot de passe du compte **annule** ce jeton : ne plus y toucher ensuite.
4. Dans Lyxal, choisir la plateforme de préproduction d'Europe.
5. Vérifier : un jeton dans le coffre, 3 annonces d'essai visibles.

**Lengow (F32)** — un seul outil pour toutes les places de marché.

1. Demander un compte de démonstration **sans vraie place de marché reliée**. Un compte relié enverrait de vraies actions.
2. À l'ouverture, cliquer son avatar, puis les réglages de l'entreprise, puis **API**.
3. Copier `Access token`, `Secret` et le numéro du compte. **Ne pas** cliquer « renew » : l'ancien accès cesserait.
4. Vérifier : trois valeurs dans le coffre.

**Colissimo (F33)** — les colis de La Poste.

1. Attendre l'accord écrit du CTO : il faut un contrat. Ne rien signer.
2. Une fois le contrat ouvert, prévenir le commercial de La Poste que l'on va faire des essais : c'est leur demande.
3. Se connecter à la Colissimo Box, ouvrir l'édition du profil, puis générer la **clé de connexion aux Web Services**.
4. Mettre la clé dans le coffre. Dans Lyxal, écrire l'environnement `sandbox`, **sans faute** : laissé vide, c'est la production.
5. L'étiquette créée doit porter la mention **DEMO**. Sinon, s'arrêter et prévenir le CTO. Ne jamais coller une étiquette sur un colis.

**Modèle de demande ✉️** — à copier ; ce qui est entre crochets se remplace. Sans document joint ; une
seule relance après 7 jours sans réponse.

> **Objet :** *(celui de la ligne du tableau)*
>
> Bonjour,
>
> Nous sommes [NOM DE L'ENTREPRISE], SIRET [SIRET], éditeur d'un logiciel de gestion pour les entreprises : [SITE].
> Nous souhaitons relier notre logiciel à [NOM DU SERVICE], pour que nos clients communs n'aient plus à ressaisir leurs données.
>
> Pourriez-vous nous indiquer :
> 1. comment obtenir un compte de test ou un bac à sable, avec des données fictives ;
> 2. comment obtenir la documentation de l'API et les identifiants de test ;
> 3. les conditions : contrat, prix, délai, validation avant la mise en service ?
>
> [PHRASE EN PLUS, si la ligne du tableau en donne une]
>
> Contact : [NOM], [ADRESSE ÉLECTRONIQUE], [TÉLÉPHONE].
> Merci d'avance,
> [NOM]

**F34 — Batch**

1. Envoyer le message du §7.F avec l'objet de la fiche. Prix ou contrat proposé : au CTO.
2. À la réponse, ouvrir le projet d'essai. Copier la clé d'API et la clé du **projet**, pas celle d'une application.
3. Créer 2 profils inventés. Ne lancer aucune campagne.
4. L'alerte se règle avec Claude, avec un secret inventé rangé dans le coffre.

**F35 — Partoo**

1. Envoyer le message du §7.F par la page de la fiche, avec son objet. Demander le **bac à sable** (« sandbox »). Prix ou contrat : au CTO.
2. À la réponse, se connecter au bac à sable et créer 2 établissements inventés (§3.5).
3. Créer la clé d'API comme l'éditeur l'indique. Elle a les droits de son auteur. La copier dans le coffre, noter « Environnement : `sandbox` ».
4. Demander où lire la **clé publique** qui signe les alertes et la copier. Elle n'est pas secrète, mais Lyxal en a besoin.
5. Ne relier aucune vraie fiche Google. Vérifier : la clé, l'environnement et la clé publique sont notés.

**F36 — Avis Vérifiés**

1. Envoyer le message du §7.F avec l'objet de la fiche. Prix ou contrat : au CTO.
2. À la réponse, demander `client_id` et `client_secret` de l'API « Verified Reviews », et le numéro du site. Tout copier dans le coffre.
3. Créer 2 produits inventés. Une demande d'avis part par courriel : n'utiliser **que la boîte 0.2**.
4. Vérifier : trois valeurs dans le coffre.

**F37 — Trustpilot**

1. Remplir la demande de démonstration avec les coordonnées de l'entreprise. Dire que l'API (« API module ») est nécessaire.
2. Prix ou contrat : au CTO. Ne rien signer.
3. À la réponse, ouvrir la partie des applications ou de l'API dans le compte. Créer l'application `lyxal-essais`. Copier clé et secret dans le coffre.
4. Noter le numéro de l'entreprise (« business unit ID »).
5. **Ne jamais écrire un faux avis** : c'est interdit, même pour un essai. Ne répondre à aucun avis : la réponse est publique.
6. Vérifier : trois valeurs dans le coffre.

**F38 — Mention**

1. Envoyer d'abord le message du §7.F : demander si l'option API est ouverte pendant l'essai. Attendre la réponse avant d'ouvrir l'essai.
2. Avec l'accord du CTO, ouvrir l'essai avec l'adresse d'essai. Si une carte est demandée, s'arrêter. Noter le jour de fin.
3. Créer 1 alerte sur un mot courant. Ne relier aucun réseau social.
4. Ouvrir [la création d'application](https://dev.mention.com/apps/create), nom `lyxal-essais`. Copier le jeton affiché, puis
   `client_id` et `client_secret` s'ils apparaissent ([liste des applications](https://dev.mention.com/apps)).
5. Vérifier : le jeton est dans le coffre, l'alerte a trouvé quelques mentions.

**F39 — Goodflag**

1. Envoyer le message du §7.F avec l'objet de la fiche. Demander une plateforme de **test**, son adresse et un jeton d'API. Prix ou
   contrat : au CTO.
2. Le site propose aussi un essai de 14 jours. Ne pas l'ouvrir avant la réponse : demander d'abord si l'API y est comprise.
3. À la réponse, noter l'adresse de la plateforme et copier le jeton dans le coffre.
4. Créer 2 contacts inventés avec la boîte 0.2. Ne lancer aucun parapheur : Claude s'en charge.
5. L'alerte se règle avec Claude. Copier alors son secret dans le coffre.
6. Vérifier : l'adresse et le jeton sont dans le coffre.

**F40 — Universign**

1. Envoyer le message du §7.F avec l'objet de la fiche. Demander un accès à l'environnement de **test**. Prix ou contrat : au CTO.
2. À la réponse, ouvrir l'espace de test et créer une clé d'API nommée `lyxal-essais`. La copier dans le coffre.
3. Noter « Environnement : `test` ». Une clé du vrai service ne sert pas ici.
4. Créer un modèle avec un PDF inventé, titré « ESSAI, sans valeur ». Signataire : la boîte 0.2 seulement.
5. Vérifier : la clé et l'environnement sont notés.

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

### 7.H Demandes d'accès pour les prochains connecteurs (84)

Ces services **n'ont pas encore de connecteur** dans Lyxal. On demande les accès maintenant parce que les
réponses peuvent être longues ; Claude écrira le connecteur ensuite. **Rien à brancher, rien à tester ici** :
on ouvre le compte ou on envoie le message, on range la réponse, on passe à la ligne suivante.

**Les gestes, pour chaque ligne**

1. Ouvrir l'adresse de la colonne « Où ».
2. Remplir avec la note « Identité de l'entreprise » du coffre et l'adresse de courrier de l'entreprise.
3. Pour un message : copier le texte du §7.F et mettre l'objet donné par la ligne.
4. Écrire la date dans le suivi (§9). Relancer **une seule fois** après 7 jours sans réponse.
5. À la réponse : identifiants dans le coffre ; prix, contrat ou rendez-vous proposé → au CTO.

**Si le site propose un choix que la ligne ne prévoit pas**, demander à Claude avant de valider.
« Non affiché » veut dire que la page ne donne ni prix ni délai : ce n'est pas une promesse de gratuité.
« À vérifier à l'écran » : notre outil n'a pas pu lire cette page ou ce formulaire ; faire confiance à
l'écran plutôt qu'à la fiche. **Ne jamais se dire client si on ne l'est pas, ne jamais inventer un numéro.**

#### 7.H.1 Le compte s'ouvre seul, en ligne

| N° | Service | Où | Ce qui est demandé | Ce qu'on obtient | Délai et prix affichés | Que faire précisément | Vérifié |
| :-: | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| H1 | **France Travail** | <https://francetravail.io/inscription> | Prénom, nom, adresse, mot de passe. **Pas de SIRET** | Compte développeur, essai en ligne | Non affichés ; certaines API demandent une convention | Ajouter d'abord les API en accès libre. Pour les autres : <https://francetravail.io/contact> | Oui |
| H2 | **La Poste** | <https://developer.laposte.fr/> → bouton « S'inscrire » | À vérifier à l'écran (l'adresse directe `/signup` n'existe pas) | Clé « Okapi » de test, puis de production | « Self service » ; conditions propres à chaque API | Créer l'application, souscrire à l'API de suivi en **test**. Aide : support-okapi.bgpn@laposte.fr | Accueil et [aide](https://faq.developer.laposte.fr/kb/fr/souscrire-a-une-api-347839) : oui |
| H3 | **Météo-France** | <https://portail-api.meteofrance.fr/web/fr/> | À vérifier à l'écran : page d'inscription non vue | Abonnement direct aux API de données publiques | Données publiques gratuites | S'abonner aux « données publiques ». Aide : <https://portail-api.meteofrance.fr/web/fr/contact> | Accueil et contact : oui |
| H4 | **EBP** | <https://developpeurs.ebp.com/signup> | Adresse **professionnelle**, contrôle anti-robot | Compte développeur ; bac à sable à vérifier | « S'inscrire gratuitement » | Noter ce qui est proposé après connexion (test, licence) et l'envoyer au CTO | Inscription : oui. Suite : à vérifier, compte nécessaire |
| H5 | **AFNOR** (facture électronique) | [XP Z12-012](https://www.boutique.afnor.org/fr-fr/norme/xp-z12012/formats-et-profils-des-messages-factures-et-statuts-de-cycle-de-vie-constit/fa302087/609107) · [XP Z12-013](https://www.boutique.afnor.org/fr-fr/norme/xp-z12013/api-pour-interfacer-les-systemes-dinformations-des-entreprises-avec-les-pla/fa302089/609109) · [XP Z12-014](https://www.boutique.afnor.org/fr-fr/norme/xp-z12014/cas-dusage-b2b-applicables-dans-le-cadre-la-reforme-facture-electronique-en/fa302088/609108) | Rien pour lire ; compte client pour les fichiers | Texte en « consultation libre ». Les **fichiers joints** viennent « après votre achat », dans l'espace client | Lecture gratuite ; prix de l'achat à vérifier à l'écran | Prendre l'édition de **décembre 2026** (celle de juin est annulée). Noter le prix de la **013** et demander l'accord avant tout achat | Oui, sauf le prix |
| H6 | **Iopole** (facture électronique) | <https://labs.iopole.io/sandbox> → « Register » | À vérifier à l'écran après « Register » (Google et Microsoft aussi possibles) | Bac à sable ouvert à tous | « J'ouvre un compte gratuit » | Créer le bac à sable, ne pas passer en production | Oui |
| H7 | **Isagri** (agriculture) | <https://developers.groupeisagri.com/signup> | Prénom, nom, adresse, mot de passe. L'éditeur conseille une adresse générique | Clé d'API personnelle | Non affichés | Créer le compte et la clé. Puis écrire à l'adresse donnée **dans la documentation de chaque logiciel** pour le jeton de test et le `DomainID` | Oui — [étapes](https://developers.groupeisagri.com/documentation) |
| H8 | **RTE** (électricité) | <https://data.rte-france.com/create_account> | Nom, prénom, société, adresse, mot de passe | Compte, activé par courriel | Non affichés | S'inscrire comme visiteur, **pas** comme « partenaire RTE ». Aide : rte-hotline@rte-france.com | Oui |
| H9 | **Annuaire Santé** | <https://portal.api.esante.gouv.fr/> → « Créez un compte » | À vérifier à l'écran | Clé pour l'[API en libre accès](https://portal.api.esante.gouv.fr/catalog/api/962f412b-e08e-4ee7-af41-2be08eeee7f6) | « Ouvert avec un compte » (data.gouv.fr) ; prix non affiché | Créer une application et l'abonner à « API FHIR Annuaire Santé » | Accueil et fiche : oui ; formulaire non vu |
| H10 | **ORIAS** (courtiers) | <https://www.orias.fr/webService/inscription> | Dénomination, SIREN, n° ORIAS, nom, adresse, téléphone, adresse électronique | Accès au « Web Service » du registre | Non affichés | Remplir **sans inventer de n° ORIAS**. Si ce champ bloque, écrire à contact@orias.fr, objet « Accès au Web Service ORIAS pour un éditeur sans n° ORIAS » | Oui ; caractère obligatoire du n° ORIAS à vérifier |
| H11 | **Hiboutik** (caisse) | <https://www.hiboutik.com/> → « Ouvrez un compte gratuit » | À vérifier à l'écran | Compte de caisse avec API à activer | « Compte gratuit » | Créer une boutique fictive, puis activer l'API | Oui — [portail](https://dev.hiboutik.com/fr/) |
| H12 | **Pappers** | <https://moncompte.pappers.fr/api> → « Créer un compte » | Adresse électronique ; suite à vérifier | Compte ; crédits d'essai à vérifier | À vérifier : la page des prix refuse notre outil (403) | Créer le compte, **ne pas acheter de crédits** | Page de connexion : oui |
| H13 | **TikTok** | <https://developers.tiktok.com/> | Adresse électronique, puis une application | Compte développeur et bac à sable | Application examinée avant ouverture ; délai non affiché | Créer l'application et le « Sandbox », ne pas envoyer en examen | Oui — [aide](https://developers.tiktok.com/docs/en/getting-started-create-an-app) |
| H14 | **LinkedIn** | <https://www.linkedin.com/developers/apps> | Compte LinkedIn ; page d'entreprise à vérifier | Application ; droits étendus à demander ensuite | Non affichés | Créer l'application, puis lire les [accès à demander](https://learn.microsoft.com/en-us/linkedin/marketing/increasing-access) avec le CTO | Aide : oui ; création non vue |

#### 7.H.2 Un message à envoyer

Commencer par le premier tableau. La colonne « Objet » donne l'objet du message et, parfois, une phrase à ajouter.

**À envoyer en premier**

| N° | Service | Où | Ce qui est demandé | Délai et prix affichés | Objet, et phrase à ajouter | Vérifié |
| :-: | :--- | :--- | :--- | :--- | :--- | :--- |
| H15 | **Mobilic** (transport) | **interfacage@mobilic.beta.gouv.fr** | Expliquer l'usage, puis une visioconférence | Non affichés | « Interfaçage d'un logiciel de gestion avec Mobilic ». Ajouter : « Nous souhaitons un premier rendez-vous en visioconférence. » L'[habilitation](https://datapass.api.gouv.fr/demandes/api-mobilic/nouveau) vient **à la fin** | Oui — [étapes](https://developers.mobilic.beta.gouv.fr/processus-dinterfacage) |
| H16 | **OPCO — API Convergence** (apprentissage) | [Contacts techniques de chaque OPCO](https://www.cfadock.fr/portail_developpeur/Contacts) : **un message par OPCO**. Question générale : contact@cfadock.fr | Non affiché ; en pratique, la clé est donnée à un CFA (à confirmer). Compte : Documentation libre ; clé non | Non affichés | « Raccordement d'un éditeur à l'API Convergence : accès de recette ». Commencer par AKTO, Atlas, Opco EP, OPCO 2i, dont les adresses sont sur la page | Oui — [portail](https://www.cfadock.fr/portail_developpeur) |
| H17 | **Enedis — Data Connect** | <https://datahub-enedis.fr/services-api/data-connect/> → « Souscrire » (connexion obligatoire). Questions : [formulaire](https://datahub-enedis.fr/services-api/contacter-le-service-api/) | Un compte, puis un **contrat à signer** → CTO. Compte : oui. Service : non | Mise en production : réponse sous 10 jours ouvrés, selon le [modèle de contrat](https://www.enedis.fr/media/1924/download). Prix non trouvé | « Data Connect : bac à sable pour un éditeur ». Demander aussi les pièces à fournir | Pages publiques : oui. Souscription : à vérifier, connexion exigée |
| H18 | **GRDF ADICT** (gaz) | Compte « Entreprise » sur grdf.fr → « Faire une demande de contrat ». Questions : **equipe-grdf-adict@grdf.fr** | Compte, formulaire, **contrat à signer** → CTO. Compte : oui. Service complet : après signature et validation | Délai non affiché ; « service non facturé » ; contrat d'un an renouvelable | « API GRDF ADICT : accès pour un éditeur de logiciel ». Le [kit bac à sable](https://sites.grdf.fr/web/portail-api-grdf-adict/documentation-bas-%C3%A0-sable) est une copie figée | Oui — [FAQ](https://sites.grdf.fr/web/portail-api-grdf-adict/faq) |
| H19 | **RDV Service Public** | <https://rdv.numerique.gouv.fr/contact> | L'adresse de retour de notre application ; entreprise acceptée « sous condition » | Non affichés | « API RDV Service Public : application OAuth d'essai ». Ajouter : « Adresse de retour : [à demander à Claude]. » | Oui — [API](https://rdv.numerique.gouv.fr/api-docs/index.html). Rôle à choisir : à vérifier à l'écran |

**Paie, comptabilité, facture électronique, banque**

| N° | Service | Où | Ce qui est demandé | Délai et prix affichés | Objet, et phrase à ajouter | Vérifié |
| :-: | :--- | :--- | :--- | :--- | :--- | :--- |
| H20 | **Silae** | [Formulaire partenaires](https://www.silae.fr/contacter-silae/partenaires/) · 04 42 50 96 07 | Nom, adresse professionnelle, téléphone, fonction, société, **SIRET**, code postal | Non affichés | « Partenariat éditeur et environnement de test de l'API ». Profil le plus proche : intégrateur ; écrire « éditeur » dans le message | Oui — [API](https://www.silae.fr/api-silae/) |
| H22 | **Sage 50 et 100** | <https://www.sage.com/fr-fr/partenaires/partenaires-technologiques/> | À vérifier à l'écran | Aucun prix français trouvé | « Éditeur : accès développeur Sage 50 et Sage 100 France ». Préciser **France** | **À vérifier à l'écran** : le site refuse notre outil (403) |
| H23 | **Tiime** | <https://www.tiime.fr/partenaires> (« Partenariat technologique ») · contact@tiime.fr | Clientèle, programme, nombre de clients, téléphone | Non affichés | « Partenariat technologique : accès à l'API » | Oui |
| H24 | **Docoon** | <https://docoon.com/partenaires/?get=Éditeurs> → « Devenir partenaire » · contact@docoon.com | À vérifier à l'écran | Non affichés | « Éditeur partenaire : bac à sable de l'API » | Oui |
| H25 | **Esker** | **eskerfranceallianceteam@esker.com** | Non affiché | Non affichés | « Éditeur : partenariat technologique et accès à l'API » | Oui — [page](https://www.esker.com/fr/le-partenariat-avec-esker/devenir-partenaire/) |
| H26 | **Generix** | <https://www.generixgroup.com/fr/contact> · info@generixgroup.com | À vérifier à l'écran | Non affichés | « Éditeur : API de la plateforme agréée et environnement de test » | Oui ; aucune page pour éditeurs trouvée |
| H27 | **Libeo** | <https://libeo.io/contactez-nous> → « Nous écrire » | À vérifier à l'écran. Compte client : oui (« 4 minutes »). API : non trouvée | Non affichés | « Éditeur : existe-t-il une API ouverte ? » | Oui |
| H28 | **iPaidThat** | <https://www.ipaidthat.io/> | À vérifier | À vérifier | « Éditeur : accès à l'API » | **À vérifier à l'écran** : connexion coupée |
| H29 | **Agicap** | <https://agicap.com/fr/contactez-nous/> | À vérifier à l'écran | Non affichés | « Éditeur : intégration avec Agicap et accès à l'API » | Oui ; programme visible réservé aux revendeurs et intégrateurs |
| H30 | **Mangopay** | <https://mangopay.com/contact> | À vérifier à l'écran | Non affichés | « Developer access: API reference and sandbox » | Oui |
| H31 | **Lyra** | <https://docs.lyra.com/fr/> | À vérifier. Compte : Documentation libre ; compte de test à vérifier | À vérifier | « Boutique de test pour un éditeur » | Documentation : oui. Contact **à vérifier à l'écran** : lyra.com refuse notre outil (403) |
| H32 | **Monext** | **partnership@monext.com** · [contact](https://www.monext.com/contact) | Non affiché | Non affichés | « Éditeur : identifiants du bac à sable Retail API » | Oui — [doc](https://api-docs.retail.monext.com/reference/getting-started-with-your-api) |
| H33 | **Shine** | [Formulaire partenaires](https://www.shine.fr/devenir-partenaire/#Form-Demande-Partenariat) | Quelques questions, à vérifier à l'écran | « Retour sous quelques jours » ; prix non affiché | « Éditeur : intégration produit, API » | Oui |

**Ressources humaines**

| N° | Service | Où | Ce qui est demandé | Délai et prix affichés | Objet, et phrase à ajouter | Vérifié |
| :-: | :--- | :--- | :--- | :--- | :--- | :--- |
| H34 | **Skello** | <https://www.skello.io/landing/demo-partner> · hello@skello.io | À vérifier à l'écran | Non affichés | « Partenariat éditeur de logiciel : accès à l'API » | Page partenaires : oui ; formulaire non ouvert |
| H35 | **Nibelis** | <https://nibelis.com/programme-partenaires-nibelis/> → « Je souhaite devenir partenaire » · contact@nibelis.com | À vérifier à l'écran | Non affichés | « Programme partenaires, éditeur : accès à l'API » | Oui |
| H36 | **Eurécia** | <https://www.eurecia.com/contacts> · contact@eurecia.com | À vérifier à l'écran | Non affichés | « Éditeur : accès de test à l'API » | Page partenaires : oui ; page contact non ouverte |
| H37 | **Kelio** | <https://www.kelio.com/fr/contact.html> | Nom, société, effectif… | Non affichés | « Éditeur : connexion avec Kelio, accès à l'API » | Oui ; aucune page pour éditeurs trouvée |
| H38 | **Combo** | <https://www.combohr.com/fr/partenaires> | À vérifier | À vérifier | « Éditeur : accès à l'API » | **À vérifier à l'écran** : page refusée à notre outil (405) |
| H39 | **Swile** | <https://www.swile.co/contact> | À vérifier à l'écran | Non affichés | « Éditeur de logiciel RH : connexion avec Swile » | Page ouverte, contenu non affiché |
| H40 | **Edenred** | <https://www.edenred.fr/contactez-nous> | À vérifier à l'écran | Non affichés | « Éditeur de logiciel RH : connexion avec Edenred » | Page ouverte ; formulaire non vu |

**Commerce, restauration, beauté**

| N° | Service | Où | Ce qui est demandé | Délai et prix affichés | Objet, et phrase à ajouter | Vérifié |
| :-: | :--- | :--- | :--- | :--- | :--- | :--- |
| H41 | **Zelty** | [Become a Zelty Partner](https://zelty.notion.site/Become-a-Zelty-Partner-25c9c28d925180d6bfa4e24c03484930). Questions : tech@zelty.fr | Présentation de la solution, type d'intégration, contact technique | Non affichés | Cocher « Autonomous integration possible » | Oui — [étapes](https://zelty.notion.site/How-Partnerships-work-at-Zelty-3179c28d9251800291cdc4bf5f5bb930) |
| H42 | **Zenchef** | <https://www.zenchef.com/fr/integrations#form-partner> | Nom, adresse, téléphone, entreprise, catégorie, message | Non affichés | « Éditeur : intégration des réservations, accès de test » | Oui |
| H43 | **L'Addition** | <https://www.laddition.com/fr/devenir-partenaire-laddition> (bas de page) | Nom, entreprise, téléphone, adresse, ville, pays | Non affichés ; sélection sur critères | « Éditeur : accès à l'API de caisse » | Oui |
| H44 | **Cashpad** | <https://www.cashpad.io/integrations> → « Demander une démo » | À vérifier à l'écran | Non affichés | « Éditeur : intégration par l'API » | Oui ; aucun contact éditeur trouvé |
| H46 | **Mirakl** | <https://www.mirakl.com/fr-FR/contact> | Nom, adresse, poste, rôle, entreprise, chiffre d'affaires, besoin, pays | Non affichés | « Partenaire technologique : environnement de test ». Notion de [partenaire](https://www.mirakl.com/company/partners/technology/) | Oui |
| H47 | **Cdiscount (Octopia)** | Ticket au **centre d'aide Octopia**, depuis <https://developer.octopia-io.net/aggregator-registration/> | Le nom voulu pour le `clientId` | **Formulaire suspendu après un incident de sécurité** | « Get credentials to build your own connection » | Oui ; lien du centre d'aide à relever à l'écran |
| H48 | **leboncoin** | <https://leboncoinsolutionspro.fr/nous-contacter/> | À vérifier à l'écran | Non affichés | « Éditeur : passerelle de dépôt d'annonces » | Oui ; aucune page pour éditeurs trouvée |
| H49 | **ManoMano** | <https://www.manomano.fr/> | À vérifier | À vérifier | « Éditeur : accès à l'API vendeurs » | **À vérifier à l'écran** : le site refuse notre outil (403) |
| H50 | **Amazon** | <https://developer-docs.amazon/sp-api/docs/sp-api-registration-overview> | À lire avec le CTO : inscription développeur | Non relevés | Aucun message : inscription en ligne | Page ouverte, conditions non dépouillées |
| H51 | **Planity** | <https://info.planity.com/devenez-partenaire> | Page prévue pour les **salons**, pas pour les éditeurs | Non affichés | « Éditeur, et non salon : avez-vous une API ? » | Oui ; aucun contact éditeur trouvé |

**Immobilier, bâtiment, automobile, assurance**

| N° | Service | Où | Ce qui est demandé | Délai et prix affichés | Objet, et phrase à ajouter | Vérifié |
| :-: | :--- | :--- | :--- | :--- | :--- | :--- |
| H52 | **Hektor (La Boîte Immo)** | **partenariats@la-boite-immo.com** · 0812 05 00 11 | Non affiché | « Sous 24 h » (demandes commerciales) ; prix non affiché | « Éditeur : passerelle et API Hektor, compte de test » | Oui — [contact](https://www.la-boite-immo.com/contact) |
| H53 | **Modelo et Netty** | <https://www.modelo.fr/contact/> (netty.fr y renvoie) | À vérifier à l'écran | Non affichés | « Éditeur : accès à l'API Netty et Modelo » | Page ouverte, formulaire non affiché |
| H54 | **Apimo** | **support@apiwork.com** · [documentation](https://apimo.com/api/webservice) | Non affiché. Compte : Documentation libre ; identifiants non | Non affichés | « Partenaire : identifiants de test pour l'API v3 » | Oui |
| H55 | **Périclès** | <https://www.pericles.fr/> | À vérifier | À vérifier | « Éditeur : accès à la passerelle » | **À vérifier à l'écran** : connexion coupée |
| H56 | **PlanRadar** | <https://www.planradar.com/fr/contact/> | À vérifier à l'écran. Compte : API annoncée « ouverte » ; compte d'essai à vérifier | Non affichés | « Éditeur : compte de test avec accès API » | Oui |
| H57 | **Finalcad** (Orisha) | <https://www.orisha.com/fr/construction/contact> | À vérifier à l'écran | Non affichés | « Éditeur : accès à l'API Finalcad » | Contact : oui ; page API refusée (403) |
| H58 | **Archireport** | <https://www.archireport.com/contact> · contact@archireport.com | Nom, adresse, téléphone, message | Non affichés | « Éditeur : existe-t-il une API ? » | Oui |
| H59 | **Extrabat** | <https://www.extrabat.com/contact/> → « Nous écrire » · contact@extrabat.com | À vérifier à l'écran | Non affichés | « Projet d'intégration API » (motif prévu par la page) | Oui |
| H60 | **Batappli** | <https://www.batappli.fr/contactez-nous> · client@systemlog.fr | Nom, société, téléphone, adresse, message | Non affichés | « Éditeur : existe-t-il une API ? » | Oui |
| H61 | **Obat** | <https://www.obat.fr/partenariats/> → « Prendre rendez-vous » | À vérifier à l'écran. Compte : Essai gratuit du logiciel ⏳ : ne pas l'ouvrir | « Gratuit et sans engagement » pour l'échange | « Partenaire technologique : accès à l'API » | Oui |
| H62 | **Tolteck** | <https://www.tolteck.com/fr-fr/devenez-partenaire-tolteck/> | Page d'affiliation commerciale | Non affichés | « Éditeur, pas affilié : existe-t-il une API ? » | Oui ; aucun contact éditeur trouvé |
| H63 | **Graneet** | <https://www.graneet.com/fr/demo> | À vérifier à l'écran | Non affichés | « Éditeur : accès à l'API » | Pages partenaires et intégrations : oui ; formulaire non ouvert |
| H64 | **Praxedo** | <https://www.praxedo.fr/> | À vérifier | À vérifier | « Éditeur : compte de test API » | **À vérifier à l'écran** : le site refuse notre outil (403) |
| H65 | **DARVA** | <https://www.darva.com/fr/contact/> | Service, nom, adresse, message ; homologation possible | Non affichés | « Éditeur : raccordement et homologation, étapes et prix » | Oui |
| H66 | **Fiducial** (garages) | <https://www.fiducial.fr/> | À vérifier | À vérifier | « Éditeur : connexion avec votre logiciel de garage » | **À vérifier à l'écran** : site en maintenance (503) |
| H67 | **Solware Auto** | <https://www.solware.fr/contactez-nous/> · 04 72 52 70 70. Ne pas écrire à technique@ (réservée aux pannes) | À vérifier à l'écran | Non affichés | « Éditeur : échanges de données avec winmotor2, WM cloud et autogest » | Oui |
| H68 | **Infopro Digital (GTA Pro)** | <https://www.infopro-digital-automotive.com/fr/contact/> → « Autre demande » · 01 46 99 24 76 | À vérifier à l'écran | Non affichés | « Éditeur : connexion avec GTA Pro » | Oui |
| H69 | **Modulr** (courtiers) | <https://modulr.fr/contact/> · 09 72 39 40 00 | Nom, **cabinet, n° ORIAS**, adresse, effectif | Non affichés | Nous ne sommes pas un cabinet : **appeler** et demander le contact des éditeurs | Oui |
| H70 | **Lya Protect** | **commerce@lyaprotect.com** | Non affiché | Non affichés | « Éditeur : intégration à votre marketplace, accès API » | Oui |

**Santé, droit, collectivités, agriculture, relation client**

| N° | Service | Où | Ce qui est demandé | Délai et prix affichés | Objet, et phrase à ajouter | Vérifié |
| :-: | :--- | :--- | :--- | :--- | :--- | :--- |
| H71 | **Doctolib** | <https://info.doctolib.fr/partenaires/> → « Devenir partenaire » | Entreprise, nom, adresse, code postal, portable | Non affichés | « Éditeur : demande d'accès à la Partner API ». Page surtout faite pour des prestataires : demander le bon service | Oui ; aucun contact propre aux éditeurs trouvé |
| H72 | **Septeo** (Secib, Genapi, Ypareo, Hospitality) | <https://www.septeo.com/fr#contact> · **contact@septeo.com** | Nom, adresse, téléphone, métier, message | Non affichés | « Éditeur : accès API pour Secib, Genapi, Ypareo et Hospitality ». Demander **un interlocuteur pour les quatre** | Oui |
| H73 | **Libriciel** | <https://www.libriciel.fr/nous-contacter/> · contact@libriciel.coop · 04 67 65 96 44 | Nom, fonction, structure, code postal, téléphone | Non affichés | « Éditeur : API et plateforme de test ». Objet du formulaire : « Demande d'information » | Oui |
| H74 | **MesParcelles** | <https://mesparcelles.fr/contact> | Adresse, téléphone, nom, **département**, message | Non affichés | « Éditeur : échange de données avec MesParcelles ». Indiquer le département du siège | Oui ; aucune page sur l'API trouvée |
| H75 | **Sarbacane** (devenu Positive User) | <https://www.user.com/fr/sarbacane> → « Nous contacter » | À vérifier à l'écran. Compte : Essai gratuit ⏳ : ne pas l'ouvrir | Durée non relevée | « Éditeur : compte de test avec API » | Oui |
| H76 | **Plezi** | <https://www.plezi.co/fr/> | À vérifier | À vérifier | « Éditeur : accès à l'API » | **À vérifier à l'écran** : le site refuse notre outil (403) |
| H77 | **Kaspr** | <https://www.kaspr.io/api> → « View API docs » | À vérifier à l'écran. Compte : « Get started for free » ; API à vérifier | Compte gratuit annoncé | « Developer: test access to the API » | Page : oui ; documentation injoignable |
| H78 | **Axeptio** | <https://support.axeptio.eu/fr/> | À vérifier à l'écran | À vérifier | « Éditeur : accès développeur à l'API » | Aide ouverte ; portail développeur injoignable |

#### 7.H.3 Ne rien ouvrir, ne rien envoyer : au CTO de décider

Client obligatoire, contrat payant, données de santé ou plan séparé.

| N° | Service | Où | Condition | Que demander, si le CTO est d'accord |
| :-: | :--- | :--- | :--- | :--- |
| H79 | **Cegid** (Loop, Quadra, Talentsoft) | <https://developers.cegid.com/> | Documentation libre. Clé : compte client Cegid et **référent Cegid** | Par un cabinet client ou le référent : « Clé d'abonnement à l'API Loop pour un éditeur » |
| H80 | **SEKUR** (sécurité privée) | <https://sekur.fr/sekur-connect/api/> · [contact](https://sekur.fr/contact/) | Seul le **propriétaire d'une agence cliente** crée une clé | Trouver une agence cliente volontaire, ou demander : « Compte de démonstration pour un éditeur » |
| H81 | **Leboncoin Auto (Argus)** | <https://developer.leboncoin.auto/> : service commercial | **Contrat annuel**, même pour le compte de test | « Prix du contrat annuel et du compte de test » |
| H82 | **Diabolocom** | **sales@diabolocom.com** | API réservée aux clients ; documentation lisible | « Éditeur : compte de démonstration avec API » |
| H83 | **Pharmagest** | <https://pharmagest.com/contactez-nous/> | Données de santé : décision à prendre avant tout contact | « Éditeur : connexion avec id. » |
| H84 | **Vega** (CGM) | <https://www.vega-logiciel.fr/les-services-vega/contactez-nous/> · bienvenue@vega-logiciel.fr | Données de santé : décision à prendre avant tout contact | « Éditeur : échanges de données avec Vega ». Ne pas confondre avec vega-info.fr, un autre éditeur |
| H85 | **net-entreprises** (DSN, DPAE) | <https://www.net-entreprises.fr/tableau-de-bord-editeurs/> · [API DSN](https://www.net-entreprises.fr/declaration/api-dsn/) | Plan séparé, à lancer par le CTO | **Ne rien envoyer** : plan séparé, à lancer par le CTO |
| H86 | **Urssaf — Tierce déclaration** | habilitation-api@urssaf.fr | Plan séparé, à lancer par le CTO | **Ne rien envoyer** : plan séparé, à lancer par le CTO |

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
| Recherche d'entreprises (État) | le champ `activite_principale_naf25`, supprimé au 1er janvier 2027, n'est plus rendu ; `activite_principale` porte le nouveau code ou l'ancien : le noter |
| INSEE — Sirene | **après le 5 janvier 2027** : lire une entreprise active et une fermée. Noter la valeur exacte de `nomenclatureActivitePrincipaleUniteLegale` pour chacune ; les champs `activitePrincipaleNAF25…` ont disparu ; une recherche sur l'un d'eux est refusée ou ne trouve rien ; le code d'une période passée garde son ancienne nomenclature |
| La bonne alternance, Webstat | rien de particulier : parcours commun |
| INPI | durée de la connexion ; ce qui se passe à la deuxième connexion ; noms des filtres de date |
| Scaleway | le droit de lire IAM suffit ; forme des erreurs ; taille des pages |
| WooCommerce | la requête de contrôle envoyée à la création du webhook ; effets des extensions |
| Odoo | nom de la base ; ce que rendent les actions (confirmer, valider) ; fin des listes |
| PrestaShop | forme des droits demandés avec la première clé ; stock ; erreur quand un droit manque |
| Dolibarr | listes vides ; dates ; numéro d'une facture validée ; document PDF d'une facture |
| WordPress | liens de la page suivante ; suppression à la corbeille ou définitive |
| Magento | option « standalone Bearer tokens », à activer par Claude ; écriture dans une vue ou dans toutes ; annulation refusée |
| OVHcloud | connexion par compte de service ; politique IAM nécessaire ; durée de la connexion |
| Infomaniak | limite de 60 appels par minute ; fin des listes ; forme de trois listes ; droits du jeton ; adresses de courrier : curseur de la page suivante |
| Mailgun | formulaires simples acceptés |
| Mailjet | tri et pages ; fin des listes ; erreurs ; région États-Unis |
| MailerLite | bornes des tailles de page |
| Sendcloud | droits de l'application ; page suivante ; documents d'un colis ; secret du webhook |
| Boxtal | documents ; erreurs ; débit ; signature des alertes (à étudier) |
| Jotform | forme des réponses ; débit |
| Typeform | l'adresse européenne `api.typeform.eu` n'est pas proposée : à noter si le compte en dépend |
| Grist | refus de certaines opérations par OAuth ; tables internes |
| Trello | clé et jeton créés à la main, envoyés dans l'en-tête ; membres et espaces d'une entreprise : suite des trois listes |
| Algolia | identifiant en minuscules ; serveurs de secours |
| PostHog | listes de personnes et de groupes ; droits de la clé |
| Hunter | toute la description, et le refus quand on va trop vite |
| Fathom | liens dans les comptes rendus ; longues transcriptions |
| Cal.com | portées des opérations publiques ; versions de l'API par opération ; secret du webhook |
| Attio | attente demandée quand on va trop vite ; dix opérations sans droit documenté |
| Bitly | connexion par application ; liens contenant une barre oblique |
| Tally, Baserow, Dropcontact | rien de particulier : parcours commun |
| Google | **en premier** : une liste vide (Gmail, Contacts, Drive), une connexion limitée à Sheets, le partage d'un fichier Drive ; puis droits du compte de service et suivi de l'agenda ; calques d'un livre : jeton de la page suivante |
| Slack | page suivante des listes |
| Légifrance | bac à sable d'abord (adresse de l'API à confirmer), puis adresse et point de connexion de production |
| Judilibre | rien de particulier : parcours commun |
| GitHub, Notion, Dropbox, Klaviyo | rien de particulier : parcours commun (les trois sortes d'accès pour GitHub) |
| Airtable | débit ; identité du compte |
| Calendly | échange du code de connexion ; secret de signature du webhook |
| Asana | première poignée de main du webhook ; reprise des alertes |
| ClickUp | jeton OAuth ; tailles de page ; vues ; couleurs d'étiquettes |
| Todoist | droits accordés |
| Linear | coût des grandes requêtes ; débit |
| Discord | débit ; exceptions d'un événement et demandes d'adhésion : ordre et taille des pages |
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
| SumUp | nom du compte marchand de la connexion ; fin de la liste des ventes ; droits ; erreurs ; débit |
| HubSpot | opérations refusées par OAuth ; auteurs, articles et étiquettes du blog : place du curseur |
| GoCardless | nom du créancier de la connexion ; alerte de test reçue, une fausse refusée ; mandat puis prélèvement ; écriture répétée sans doublon |
| Mollie | clé de test ; paiement payé puis remboursé ; forme et signature des alertes ; dernière page |
| PayPal | connexion ; paiement vu par la relecture (**trois heures plus tard au moins**) ; date de fin rendue ; remboursement ; droits ouverts au compte |
| PayPlug | **toute la description** (écrite depuis la documentation) ; ordre de la liste ; champs `created_at`, `is_paid`, `paid_at` des lignes ; paiement refusé ; remboursement |
| Stancer | essai de connexion ; forme de la date `created` ; paiement vu par la relecture ; capture et remboursement |
| Square | échange du code de connexion ; renouvellement ; signature des alertes ; paiement noté « espèces », remboursement ; dernière page |
| Shopify | le webhook se crée tout seul |
| Pipedrive | droits ; nom obligatoire du webhook |
| monday.com | échange du code de connexion ; coût des requêtes ; pages ; notifications : sens du curseur |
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
| Zendesk | droits fins ; journal d'audit : nom du paramètre de la page suivante |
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
| Crisp | **toute la description** ; recherche de fiches du centre d'aide ; page demandée |
| Salesforce | adresse de l'entreprise rendue à la connexion ; nom du compte ; requête et suite des listes ; lot refusé en entier si une ligne est fausse ; renouvellement |
| Close | champs personnalisés d'une piste ; suite des listes ; droits de l'application |
| folk | signature des alertes ; champs personnalisés ; écriture répétée sans doublon |
| Aircall | **toute la description** ; échange du code de connexion ; alerte reçue ; fin des listes |
| noCRM.io | **toute la description** ; retrait d'un membre d'équipe ; 2 000 demandes par jour au plus |
| VosFactures | **toute la description** ; code API en en-tête ; liste triée par date de modification ; documents « test » rangés à part ; débit |
| Xero | société choisie à chaque appel ; contrôle de l'adresse du webhook ; dépôt d'un fichier ; fin des listes ; 60 appels par minute |
| Sage Accounting | pays proposés à l'écran d'accord ; renouvellement toutes les 5 minutes ; date de modification des listes ; ordre de la liste et document modifié pendant la lecture, retrouvé une seule fois |
| PandaDoc | adresse de la région européenne ; débit ; une clé Sandbox suffit |
| PayFit | signature et forme des alertes |
| Qonto | le « Staging token » est accepté à la connexion et à chaque appel ; le webhook se crée tout seul |
| Urssaf | adresse de l'API ; façon de se connecter ; recherche sans critère |
| Lucca | rien de particulier : parcours commun |
| Factorial | nom de l'entreprise de la connexion (droit de le lire) ; sécurité de la connexion ; suite des listes ; débit |
| Spendesk | accord donné pour une seule entreprise ; total par page ; connexion ; droits |
| HelloAsso | page vide en fin d'annuaire ; renouvellement ; articles vendus |
| QuickBooks | réponses de création et de suppression ; forme des alertes ; champs selon le pays |
| Procore | débit ; renouvellement ; erreurs ; filtres de date ; listes |
| Inqom | nom de la personne connectée ; connexion ; droits ; durée ; dates |
| Fintecture | droit `pis` ; durée de la connexion ; heure du serveur ; clé ; signature refusée ; dernière page ; débit |
| Alma | réponses, que sa documentation ne décrit pas |
| Ankorstore | droit global ; signature ; fin des listes ; écritures groupées ; débit |
| Weezevent | réponse de l'essai ; listes ; droits |
| Taleez | droits de la clé ; erreurs |
| iAdvize | connexion ; 10 connexions par minute au plus ; taille des pages |
| Chift | signature des alertes ; débit ; création répétée sans doublon ; client et connexion fictifs |
| MyUnisoft | **toute la description** ; clé refusée sans la clé de partenaire ; écriture retrouvée par son identifiant d'origine ; signature des alertes ; unité des dates |
| Sage Active | **toute la description** ; clé d'abonnement ; tri et filtre par date de modification ; refus rendu dans une réponse réussie ; reconnexion mensuelle |
| Jira | jeton à portées accepté ; jeton échu ; signature du webhook ; textes riches ; interrogation à la minute près ; champs et transitions modifiables en lot : curseur de la page suivante |
| Confluence | portées anciennes et nouvelles ensemble ; suite des listes ; téléchargement d'une pièce jointe |
| Bitbucket | droits du jeton ; envoi d'un fichier ; signature du webhook |
| GitLab | connexion par les adresses saisies ; signature et jeton du webhook ; fichiers dans des dossiers ; artefacts ; débit ; ticket modifié pendant la lecture, retrouvé une seule fois |
| Miro | ordre de la liste des tableaux ; envoi d'un fichier ; renouvellement |
| Smartsheet | API ouverte pendant l'essai ; région ; lignes modifiées ; renouvellement |
| Kizeo Forms | **toute la description** ; heure des modifications ; forme des listes |
| Yuman | jour du filtre ; quota par jour ; droits de la clé |
| Synchroteam | **toute la description** ; annulation d'une facture et d'un devis ; forme des dates ; quota par jour |
| Mapotempo | adresse de l'application ; corps en JSON ; débit |
| Dashdoc | alerte reçue et son secret ; pages suivantes dans le bac à sable ; débit |
| Samsara | droits de l'application ; renouvellement ; curseurs des itinéraires et des formulaires |
| 360Learning | API ouverte pendant l'essai ; signature des alertes ; débit |
| Edusign | page suivante des documents ; taille d'une pièce jointe ; signature des alertes ; débit |
| Wedof | taille des pages ; tri par date ; débit ; signature des webhooks (à demander à l'éditeur) |
| Dendreo | heure des modifications ; signature des webhooks (à demander à l'éditeur) ; nombre de requêtes |
| Moodle | appel par une version plus ancienne ; fonction non permise ; jeton absent du journal de Lyxal |
| Personio | API ouverte pendant l'essai ; webhook réglé hors de Lyxal ; alerte pendant un changement de secret |
| Recruitee | message d'essai du webhook ; création d'un candidat ; débit |
| Workable | API ouverte pendant l'essai ; une requête par seconde |
| Welcome to the Jungle | débit ; candidats modifiés le jour même |
| Teamtailor | page suivante ; droits de la clé |
| Hibob | heure des congés ; champs absents faute de droit |
| Mews | page suivante ; réservations modifiées jusqu'à la fin du jour |
| Cloudbeds | heure et ordre des modifications ; réservations manquées par la relecture ; alerte reçue et son secret ; débit ; notes d'un groupe : forme et suite de la liste ; chambres bloquées : total rendu |
| Guesty | API ouverte pendant l'essai ; liste des logements ; cinq connexions par jour ; signature des alertes ; vues, voyageurs et avis : forme et suite des listes |
| Hostaway | **toute la description** ; heure des modifications ; première requête juste après la connexion |
| Beds24 | crédits par lecture ; jeton renouvelé ; écriture d'une réservation |
| Lightspeed Retail | ventes modifiées ; premier passage sans rien signaler ; jeton renouvelé ; débit ; moyens de paiement filtrés : une page vidée par le filtre, avec une borne nulle ou à zéro, alors que d'autres éléments restent (la liste s'arrêterait là) |
| Lightspeed Restaurant | échange du code ; ventes fermées en retard ; pages de chaque famille |
| TheFork | essai par une réservation inconnue ; heure des modifications ; débit du contrat |
| Innovorder | **toute la description** ; durée d'une session ; ordre et heure des commandes modifiées ; réservations et notes des plats : forme et total des listes ; e-reporting |
| HubRise | portée unique acceptée ; pages par en-tête ; ordre des commandes ; accès retiré |
| Shippo | étiquette de test achetée puis relue ; achat refusé lu comme un refus ; ordre des étiquettes |
| UPS | débit ; avertissements d'un succès ; étiquette de test ; compte expéditeur exigé ou non |
| eBay | jeton du vendeur échangé ; ordre des commandes ; prix modifié ; refus dans un succès |
| Back Market | **`User-Agent` accepté** ; débit ; date de modification ; adresse de la page suivante |
| Lengow | session renouvelée ; ordre et bornes de la date ; taille de la liste des places de marché |
| Colissimo | **étiquette « DEMO » en plusieurs parties** ; noms des fichiers ; place du numéro ; refus lu avec son numéro |
| systeme.io | signature de l'alerte ; modification d'un contact ; débit |
| Customer.io | **une seule clé pour les deux API** ; région `eu` ; alerte signée ; message transactionnel reçu |
| smsmode | réponse relue ; fuseau des dates ; débit |
| Octopush | **en-tête ajouté à l'alerte ou non** ; forme d'une réponse reçue ; débit |
| La Growth Machine | ordre des conversations ; réponse relue ; débit |
| Batch | secret de l'alerte ; lot d'événements ; profil refusé lu comme un refus |
| Avis Vérifiés | ordre des avis de marque ; jeton sans portée ; demande d'avis reçue par la boîte 0.2 |
| Partoo | **alerte signée, avec la clé publique saisie** ; listes annoncées sans page ; fuseau des dates ; réponse à un avis de test |
| Trustpilot | champs exigés ; taille de page ; fuseau des dates ; **aucune réponse publique sans accord du CTO** |
| Mention | ordre des mentions ; alerte créée et supprimée ; débit ; durée du jeton |
| PDFMonkey | ordre de la liste ; débit ; aucune adresse de téléchargement dans la réponse |
| DocuSeal | région européenne ; débit ; **aucun lien de signature dans une réponse** ; document signé signalé une fois |
| Dropbox Sign | envoi en mode d'essai ; envoi répété avec la même clé d'idempotence : un seul courriel ; attente après un refus de débit |
| Docusign | **alerte signée, sans destinataires ni documents** ; même alerte renvoyée : signalée une fois ; code du refus de débit ; changement d'état vu par l'interrogation ; annulation |
| Goodflag | adresse de la plateforme ; alerte avec son secret ; modification sans en-tête `If-Match` ; débit |
| Universign | transaction envoyée, relancée, annulée ; fin signalée une fois ; ordre de la liste ; débit |
| Buffer | portées des étiquettes et modèles ; publication programmée puis supprimée **avant** sa date ; refus de débit |
| Pinterest | bac à sable ; épingle et tableau créés puis supprimés ; statistiques ; attente demandée par le service |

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
| A23 Tout portail Opendatasoft `opendatasoft` | ☐ | | |
| A24 Toute instance Data Fair `data_fair` | ☐ | | |
| A25 Mews (démonstration publique) `mews` | ☐ | | |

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
| B14 Boxtal `boxtal` | ☐ | | ☐ | ☐ | ☐ | compte de test |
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
| B29 Odoo `odoo` | ☐ | | ☐ | — | ☐ | installé par Claude : ☐ |
| B30 PrestaShop `prestashop` | ☐ | | ☐ | — | ☐ | installé par Claude : ☐ |
| B31 Dolibarr `dolibarr` | ☐ | | ☐ | — | ☐ | installé par Claude : ☐ |
| B32 WordPress `wordpress` | ☐ | | ☐ | — | ☐ | installé par Claude : ☐ |
| B33 Magento `magento` | ☐ | | ☐ | — | ☐ | installé par Claude : ☐ |
| B34 Crisp `crisp` | ☐ | | ☐ | ☐ | ☐ | identifiant de l'espace noté : ☐ |
| B35 VosFactures `vosfactures` | ☐ | | ☐ | — | ☐ | nom du compte noté : ☐ |
| B36 Moodle `moodle` | ☐ | | ☐ | — | ☐ | installé par Claude : ☐ |
| B37 systeme.io `systeme_io` | ☐ | | ☐ | ☐ | ☐ | secret du webhook choisi : ☐ |
| B38 Customer.io `customer_io` | ☐ | | ☐ | ☐ | ☐ | « Région : `eu` » noté : ☐ ; carte demandée : ☐ |
| B39 smsmode `smsmode` | ☐ | | ☐ | ☐ | ☐ | SMS offerts : … |
| B40 Octopush `octopush` | ☐ | | ☐ | ☐ | ☐ | crédit offert : … ; en-tête possible : ☐ |
| B41 PDFMonkey `pdfmonkey` | ☐ | | ☐ | ☐ | ☐ |  |
| B42 DocuSeal `docuseal` | ☐ | | ☐ | ☐ | ☐ | mode test actif : ☐ ; « Région : `eu` » noté : ☐ |
| B43 Dropbox Sign `dropbox_sign` | ☐ | | ☐ | ☐ | ☐ | aucune carte donnée : ☐ |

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
| C20 Jira `jira` | ☐ | | ☐ | ☐ | ☐ | `cloudId` noté : ☐ ; jeton **avec portées** : ☐ |
| C21 Confluence `confluence` | ☐ | | ☐ | ☐ | ☐ | deuxième jeton : ☐ |
| C22 Bitbucket `bitbucket` | ☐ | | ☐ | ☐ | ☐ |  |
| C23 GitLab `gitlab` | ☐ | | ☐ | ☐ | ☐ |  |
| C24 Miro `miro` | ☐ | | ☐ | ☐ | ☐ | numéro de l'équipe noté : ☐ |
| C25 HubRise `hubrise` | ☐ | | ☐ | ☐ | ☐ | compte converti en compte développeur : ☐ |
| C26 Buffer `buffer` | ☐ | | ☐ | ☐ | ☐ | aucun vrai réseau social relié : ☐ |
| C27 Pinterest `pinterest` | ☐ | | ☐ | ☐ | ☐ | application acceptée le … ; « Environnement : `sandbox` » noté : ☐ |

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
| D16 Salesforce `salesforce` | ☐ | | ☐ | ☐ | ☐ | « Environnement : `production` » noté : ☐ |
| D17 GoCardless `gocardless` | ☐ | | ☐ | ☐ | ☐ | « Environnement : `sandbox` » noté : ☐ |
| D18 Mollie `mollie` | ☐ | | ☐ | ☐ | ☐ | clé en `test_` : ☐ |
| D19 PayPal `paypal` | ☐ | | ☐ | ☐ | ☐ | « Environnement : `sandbox` » noté : ☐ ; « Transaction search » coché : ☐ |
| D20 PayPlug `payplug` | ☐ | | ☐ | ☐ | ☐ | clé de test : ☐ |
| D21 Stancer `stancer` | ☐ | | ☐ | ☐ | ☐ | clé en `stest_` : ☐ |
| D22 Square `square` | ☐ | | ☐ | ☐ | ☐ | « Environnement : `sandbox` » noté : ☐ |
| D23 Xero `xero` | ☐ | | ☐ | ☐ | ☐ | « Demo Company » ouverte : ☐ |
| D24 Shippo `shippo` | ☐ | | ☐ | ☐ | ☐ | jeton en `shippo_test_` : ☐ |
| D25 UPS `ups` | ☐ | | ☐ | ☐ | ☐ | « Environnement : `test` » noté : ☐ ; carte demandée : ☐ |
| D26 eBay `ebay` | ☐ | | ☐ | ☐ | ☐ | vendeur de test créé : ☐ ; jeton obtenu avec Claude : ☐ |
| D27 Docusign `docusign` | ☐ | | ☐ | ☐ | ☐ | numéro du compte noté : ☐ ; « Environnement : `sandbox` » noté : ☐ |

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
| E21 Close `close` | ☐ | | ☐ | ☐ | ☐ | ouvert le … / fin le … |
| E22 folk `folk` | ☐ | | ☐ | ☐ | ☐ | ouvert le … / fin le … ; API ouverte : ☐ |
| E23 Aircall `aircall` | ☐ | | ☐ | ☐ | ☐ | ouvert le … / fin le … ; API ouverte : ☐ |
| E24 noCRM.io `nocrm` | ☐ | | ☐ | ☐ | ☐ | ouvert le … / fin le … |
| E25 Sage Accounting `sage_accounting` | ☐ | | ☐ | ☐ | ☐ | ouvert le … / fin le … ; hors de France |
| E26 Smartsheet `smartsheet` | ☐ | | ☐ | ☐ | ☐ | ouvert le … / fin le … ; région notée : ☐ ; API ouverte : ☐ |
| E27 Kizeo Forms `kizeo_forms` | ☐ | | ☐ | ☐ | ☐ | ouvert le … / fin le … ; jeton demandé le … |
| E28 Yuman `yuman` | ☐ | | ☐ | ☐ | ☐ | ouvert le … / fin le … ; API ouverte : ☐ |
| E29 Synchroteam `synchroteam` | ☐ | | ☐ | ☐ | ☐ | ouvert le … / fin le … ; domaine noté : ☐ |
| E30 Mapotempo `mapotempo` | ☐ | | ☐ | ☐ | ☐ | ouvert le … / fin le … ; adresse de l'application : … |
| E31 360Learning `learning360` | ☐ | | ☐ | ☐ | ☐ | ouvert le … / fin le … ; API ouverte : ☐ |
| E32 Edusign `edusign` | ☐ | | ☐ | ☐ | ☐ | ouvert le … / fin le … |
| E33 Dendreo `dendreo` | ☐ | | ☐ | ☐ | ☐ | ouvert le … / fin le … ; nom du compte noté : ☐ |
| E34 Personio `personio` | ☐ | | ☐ | ☐ | ☐ | ouvert le … / fin le … ; API ouverte : ☐ |
| E35 Recruitee `recruitee` | ☐ | | ☐ | ☐ | ☐ | ouvert le … / fin le … ; Company ID noté : ☐ |
| E36 Workable `workable` | ☐ | | ☐ | ☐ | ☐ | ouvert le … / fin le … ; API ouverte : ☐ ; sous-domaine noté : ☐ |
| E37 Beds24 `beds24` | ☐ | | ☐ | ☐ | ☐ | ouvert le … / fin le … ; code échangé le jour même : ☐ |
| E38 Guesty `guesty` | ☐ | | ☐ | ☐ | ☐ | ouvert le … / fin le … ; API ouverte : ☐ |
| E39 Lightspeed Retail `lightspeed_retail` | ☐ | | ☐ | ☐ | ☐ | ouvert le … / fin le … ; nom de la boutique noté : ☐ |
| E40 La Growth Machine `la_growth_machine` | ☐ | | ☐ | ☐ | ☐ | ouvert le … / fin le … ; aucun LinkedIn relié : ☐ |

### Vague F — 💶 ✉️ demandes à envoyer

| N° | Fait | Date | Rangé dans le gestionnaire | 2FA activée | Données fictives | Remarque (sans secret) |
| :-: | :-: | :-: | :-: | :-: | :-: | :--- |
| F1 PayFit `payfit` | ☐ | | ☐ | ☐ | ☐ | fermé ; page revue le … ; accord du CTO pour payer ou brancher : ☐ |
| F2 Qonto `qonto` | ☐ | | ☐ | ☐ | ☐ | compte ouvert le … ; environnement de test rangé avec les clés : ☐ |
| F3 Urssaf — Tiers de prestation (avance immédiate) `urssaf_tiers_prestation` | ☐ | | ☐ | ☐ | — | dossier préparé avec le CTO le … ; accord du CTO pour payer ou brancher : ☐ |
| F4 Lucca `lucca` | ☐ | | ☐ | ☐ | ☐ | demande envoyée le … / réponse le … ; environnement de test rangé avec les clés : ☐ |
| F5 Factorial `factorial` | ☐ | | ☐ | ☐ | ☐ | demande envoyée le … / réponse le … ; environnement de test rangé avec les clés : ☐ |
| F6 Spendesk `spendesk` | ☐ | | ☐ | ☐ | ☐ | demande envoyée le … / réponse le … ; environnement de test rangé avec les clés : ☐ |
| F7 HelloAsso `helloasso` | ☐ | | ☐ | ☐ | ☐ | compte ouvert le … ; environnement de test rangé avec les clés : ☐ |
| F8 QuickBooks `quickbooks` | ☐ | | ☐ | ☐ | ☐ | compte ouvert le … ; environnement de test rangé avec les clés : ☐ |
| F9 Procore `procore` | ☐ | | ☐ | ☐ | ☐ | compte ouvert le … ; environnement de test rangé avec les clés : ☐ |
| F10 Inqom `inqom` | ☐ | | ☐ | ☐ | ☐ | demande envoyée le … / réponse le … ; environnement de test rangé avec les clés : ☐ |
| F11 Fintecture (paiement par virement) `fintecture` | ☐ | | ☐ | ☐ | — | compte ouvert le … ; environnement de test rangé avec les clés : ☐ |
| F12 Alma (paiement en plusieurs fois) `alma` | ☐ | | ☐ | ☐ | — | compte ouvert le … ; environnement de test rangé avec les clés : ☐ |
| F13 Ankorstore `ankorstore` | ☐ | | ☐ | ☐ | ☐ | demande envoyée le … / réponse le … ; environnement de test rangé avec les clés : ☐ |
| F14 Weezevent (billetterie) `weezevent` | ☐ | | ☐ | ☐ | ☐ | demande envoyée le … / réponse le … ; accord du CTO pour payer ou brancher : ☐ |
| F15 Taleez (recrutement) `taleez` | ☐ | | ☐ | ☐ | ☐ | demande envoyée le … / réponse le … ; accord du CTO pour payer ou brancher : ☐ |
| F16 iAdvize `iadvize` | ☐ | | ☐ | ☐ | ☐ | demande envoyée le … / réponse le … ; accord du CTO pour payer ou brancher : ☐ |
| F17 Chift `chift` | ☐ | | ☐ | ☐ | ☐ | demande envoyée le … / réponse le … ; clé Sandbox rangée : ☐ |
| F18 MyUnisoft `myunisoft` | ☐ | | ☐ | ☐ | ☐ | demande envoyée le … / réponse le … ; convention remise au CTO le … |
| F19 Sage Active `sage_active` | ☐ | | ☐ | ☐ | ☐ | demande envoyée le … / réponse le … ; région notée : ☐ |
| F20 Dashdoc `dashdoc` | ☐ | | ☐ | ☐ | ☐ | demande envoyée le … / réponse le … ; environnement de test rangé avec la clé : ☐ |
| F21 Samsara `samsara` | ☐ | | ☐ | ☐ | ☐ | demande envoyée le … / réponse le … ; région `eu` : ☐ |
| F22 Wedof `wedof` | ☐ | | ☐ | ☐ | ☐ | demande envoyée le … / réponse le … ; compte de démonstration : ☐ |
| F23 Welcome to the Jungle `welcome_to_the_jungle` | ☐ | | ☐ | ☐ | ☐ | demande envoyée le … / réponse le … ; référence de l'offre : … |
| F24 Teamtailor `teamtailor` | ☐ | | ☐ | ☐ | ☐ | demande envoyée le … / réponse le … ; région notée : ☐ |
| F25 Hibob `hibob` | ☐ | | ☐ | ☐ | ☐ | demande envoyée le … / réponse le … ; groupe de droits créé : ☐ |
| F26 Cloudbeds `cloudbeds` | ☐ | | ☐ | ☐ | ☐ | demande envoyée le … / réponse le … ; clé utilisée depuis moins de 30 jours : ☐ |
| F27 Hostaway `hostaway` | ☐ | | ☐ | ☐ | ☐ | demande envoyée le … / réponse le … ; logement créé : ☐ |
| F28 Lightspeed Restaurant `lightspeed_restaurant` | ☐ | | ☐ | ☐ | ☐ | demande envoyée le … / réponse le … ; environnement d'essai : ☐ |
| F29 TheFork `thefork` | ☐ | | ☐ | ☐ | ☐ | demande envoyée le … / réponse le … ; adresse de contact trouvée : ☐ |
| F30 Innovorder `innovorder` | ☐ | | ☐ | ☐ | ☐ | demande envoyée le … / réponse le … ; préproduction : ☐ |
| F31 Back Market `back_market` | ☐ | | ☐ | ☐ | ☐ | demande envoyée le … / réponse le … ; préproduction : ☐ |
| F32 Lengow `lengow` | ☐ | | ☐ | ☐ | ☐ | demande envoyée le … / réponse le … ; aucune vraie place de marché reliée : ☐ |
| F33 Colissimo `colissimo` | ☐ | | ☐ | ☐ | — | accord du CTO pour le contrat : ☐ ; environnement `sandbox` : ☐ |
| F34 Batch `batch` | ☐ | | ☐ | ☐ | ☐ | demande envoyée le … / réponse le … ; clé du projet notée : ☐ |
| F35 Partoo `partoo` | ☐ | | ☐ | ☐ | ☐ | demande envoyée le … / réponse le … ; bac à sable : ☐ |
| F36 Avis Vérifiés `avis_verifies` | ☐ | | ☐ | ☐ | ☐ | demande envoyée le … / réponse le … ; numéro du site noté : ☐ |
| F37 Trustpilot `trustpilot` | ☐ | | ☐ | ☐ | ☐ | demande envoyée le … / réponse le … ; numéro de l'entreprise noté : ☐ |
| F38 Mention `mention` | ☐ | | ☐ | ☐ | ☐ | essai ouvert le … / fin le … ; option API ouverte : ☐ |
| F39 Goodflag `goodflag` | ☐ | | ☐ | ☐ | ☐ | demande envoyée le … / réponse le … ; adresse de la plateforme notée : ☐ |
| F40 Universign `universign` | ☐ | | ☐ | ☐ | ☐ | demande envoyée le … / réponse le … ; « Environnement : `test` » noté : ☐ |

### Vague H — accès pour les prochains connecteurs

| N° | Fait ou envoyé le | Relance le | Réponse le | Réponse en un mot (accepté, refusé, prix, rendez-vous) | Rangé dans le coffre |
| :-: | :-: | :-: | :-: | :--- | :-: |
| H1 France Travail |  | | | | ☐ |
| H2 La Poste |  | | | | ☐ |
| H3 Météo-France |  | | | | ☐ |
| H4 EBP |  | | | | ☐ |
| H5 AFNOR (facture électronique) |  | | | | ☐ |
| H6 Iopole (facture électronique) |  | | | | ☐ |
| H7 Isagri (agriculture) |  | | | | ☐ |
| H8 RTE (électricité) |  | | | | ☐ |
| H9 Annuaire Santé |  | | | | ☐ |
| H10 ORIAS (courtiers) |  | | | | ☐ |
| H11 Hiboutik (caisse) |  | | | | ☐ |
| H12 Pappers |  | | | | ☐ |
| H13 TikTok |  | | | | ☐ |
| H14 LinkedIn |  | | | | ☐ |
| H15 Mobilic (transport) |  | | | | ☐ |
| H16 OPCO — API Convergence (apprentissage) |  | | | | ☐ |
| H17 Enedis — Data Connect |  | | | | ☐ |
| H18 GRDF ADICT (gaz) |  | | | | ☐ |
| H19 RDV Service Public |  | | | | ☐ |
| H20 Silae |  | | | | ☐ |
| H22 Sage 50 et 100 |  | | | | ☐ |
| H23 Tiime |  | | | | ☐ |
| H24 Docoon |  | | | | ☐ |
| H25 Esker |  | | | | ☐ |
| H26 Generix |  | | | | ☐ |
| H27 Libeo |  | | | | ☐ |
| H28 iPaidThat |  | | | | ☐ |
| H29 Agicap |  | | | | ☐ |
| H30 Mangopay |  | | | | ☐ |
| H31 Lyra |  | | | | ☐ |
| H32 Monext |  | | | | ☐ |
| H33 Shine |  | | | | ☐ |
| H34 Skello |  | | | | ☐ |
| H35 Nibelis |  | | | | ☐ |
| H36 Eurécia |  | | | | ☐ |
| H37 Kelio |  | | | | ☐ |
| H38 Combo |  | | | | ☐ |
| H39 Swile |  | | | | ☐ |
| H40 Edenred |  | | | | ☐ |
| H41 Zelty |  | | | | ☐ |
| H42 Zenchef |  | | | | ☐ |
| H43 L'Addition |  | | | | ☐ |
| H44 Cashpad |  | | | | ☐ |
| H46 Mirakl |  | | | | ☐ |
| H47 Cdiscount (Octopia) |  | | | | ☐ |
| H48 leboncoin |  | | | | ☐ |
| H49 ManoMano |  | | | | ☐ |
| H50 Amazon |  | | | | ☐ |
| H51 Planity |  | | | | ☐ |
| H52 Hektor (La Boîte Immo) |  | | | | ☐ |
| H53 Modelo et Netty |  | | | | ☐ |
| H54 Apimo |  | | | | ☐ |
| H55 Périclès |  | | | | ☐ |
| H56 PlanRadar |  | | | | ☐ |
| H57 Finalcad (Orisha) |  | | | | ☐ |
| H58 Archireport |  | | | | ☐ |
| H59 Extrabat |  | | | | ☐ |
| H60 Batappli |  | | | | ☐ |
| H61 Obat |  | | | | ☐ |
| H62 Tolteck |  | | | | ☐ |
| H63 Graneet |  | | | | ☐ |
| H64 Praxedo |  | | | | ☐ |
| H65 DARVA |  | | | | ☐ |
| H66 Fiducial (garages) |  | | | | ☐ |
| H67 Solware Auto |  | | | | ☐ |
| H68 Infopro Digital (GTA Pro) |  | | | | ☐ |
| H69 Modulr (courtiers) |  | | | | ☐ |
| H70 Lya Protect |  | | | | ☐ |
| H71 Doctolib |  | | | | ☐ |
| H72 Septeo (Secib, Genapi, Ypareo, Hospitality) |  | | | | ☐ |
| H73 Libriciel |  | | | | ☐ |
| H74 MesParcelles |  | | | | ☐ |
| H75 Sarbacane (devenu Positive User) |  | | | | ☐ |
| H76 Plezi |  | | | | ☐ |
| H77 Kaspr |  | | | | ☐ |
| H78 Axeptio |  | | | | ☐ |
| H79 Cegid (Loop, Quadra, Talentsoft) | décision du CTO : ☐ | | | | ☐ |
| H80 SEKUR (sécurité privée) | décision du CTO : ☐ | | | | ☐ |
| H81 Leboncoin Auto (Argus) | décision du CTO : ☐ | | | | ☐ |
| H82 Diabolocom | décision du CTO : ☐ | | | | ☐ |
| H83 Pharmagest | décision du CTO : ☐ | | | | ☐ |
| H84 Vega (CGM) | décision du CTO : ☐ | | | | ☐ |
| H85 net-entreprises (DSN, DPAE) | décision du CTO : ☐ | | | | ☐ |
| H86 Urssaf — Tierce déclaration | décision du CTO : ☐ | | | | ☐ |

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
  à faire » et « Anti-spam, essai par essai » ;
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
