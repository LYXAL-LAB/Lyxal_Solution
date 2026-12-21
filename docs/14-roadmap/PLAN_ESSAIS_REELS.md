# Plan de préparation des essais réels — comptes et moyens à créer

Ce document s'adresse à la personne qui prépare les comptes d'essai de Lyxal OS (l'apprenti du
CTO), avec l'aide de Claude de son côté. Il dit **quoi créer, dans quel ordre, et comment ranger
les accès**. Les essais eux-mêmes seront faits ensuite, sur ordre du CTO ; leur détail technique
est dans les feuilles de route des modules (liste à la fin).

Ce plan décrit ce qui reste à préparer : une ligne faite est cochée dans le tableau de suivi
(§8), et ce document est remis à jour à chaque vague.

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
6. **Rien de payant sans accord du CTO.** Les lignes marquées 💶 coûtent de l'argent ou
   démarrent un essai gratuit limité dans le temps : demander d'abord.
7. **Essais limités dans le temps** (marqués ⏳) : ne pas les démarrer maintenant, ils
   expireraient avant les essais. Les créer seulement quand le CTO le dit.
8. **Pas de données personnelles réelles** dans les comptes d'essai : noms, adresses et
   numéros fictifs, sauf le numéro de téléphone de l'entreprise demandé par certains services.

---

## 3. Ce que Claude (côté apprenti) peut faire et ne pas faire

Claude peut **guider pas à pas** : trouver la bonne page d'inscription, expliquer un écran,
dire quelle case cocher, relire le tableau de suivi.

Claude ne doit **jamais recevoir** un mot de passe, une clé, un code reçu par SMS ou une capture
d'écran qui en montre un. Si un écran affiche une clé, on la copie directement dans le
gestionnaire de mots de passe.

Phrase à donner à Claude au début : *« Je prépare des comptes d'essai pour Lyxal OS en suivant
le plan PLAN_ESSAIS_REELS.md. Guide-moi étape par étape, sans jamais me demander de mot de passe
ni de clé. »*

---

## 4. Vague 0 — Les fondations (à faire en premier)

| N° | Quoi | Détail | Coût |
| :-: | :--- | :--- | :--- |
| 0.1 | **Gestionnaire de mots de passe partagé** | Bitwarden (organisation gratuite à 2 personnes) ou 1Password. Créer un coffre « Lyxal — essais » partagé entre le CTO et l'apprenti. | gratuit (Bitwarden) |
| 0.2 | **Adresse de courrier dédiée aux essais** | Un compte Gmail, par exemple `lyxal.essais…@gmail.com` (le nom exact est libre). Elle sert à ouvrir tous les autres comptes et compte aussi comme « boîte d'essai Gmail » (§5). | gratuit |
| 0.3 | **Compte Scaleway** | Notre hébergeur. Créer une **organisation** et un **projet** nommé `lyxal-essais`. Vérifier l'identité du compte (demandé par Scaleway avant d'ouvrir le courrier). | à l'usage, quelques € par mois |
| 0.4 | **Nom de domaine d'essai** 💶 | Un domaine court et neutre (ex. en `.fr` ou `.eu`), acheté **chez Scaleway Domains** pour que le DNS et DNSSEC y soient gérés. Ne pas utiliser le domaine de l'entreprise. Activer **DNSSEC** sur le domaine. | ≈ 10 à 15 € par an |
| 0.5 | **Serveur d'essai** 💶 | Une Instance Scaleway (petite taille suffit, ex. 2 cœurs, 4 Go) en Linux Debian ou Ubuntu, avec une **IP flexible IPv4** et une **IPv6**. Ne rien installer dessus : Claude s'en chargera. | ≈ 10 à 20 € par mois |
| 0.6 | **Déblocage du port 25 (courrier)** | Scaleway bloque l'envoi de courrier par défaut. Dans la console, sur le groupe de sécurité de l'Instance, demander l'activation de SMTP (« Enable SMTP » ; peut demander un ticket au support et un compte vérifié). Noter la date de la demande et la réponse. | gratuit |
| 0.7 | **Clés d'API Scaleway** | Dans IAM, créer une **application** `lyxal-essais` avec deux jeux de droits : DNS du domaine (`DomainsDNSFullAccess` ou plus fin), et lecture des Instances et de l'IPAM. Créer sa clé d'API et la ranger dans le gestionnaire. **Ne pas** lui donner le droit d'acheter. | gratuit |
| 0.8 | **Stockage de fichiers S3** | Dans Scaleway Object Storage, créer un bucket `lyxal-essais-fichiers` (région Paris) et une clé d'accès dédiée, limitée à ce bucket. | quelques centimes par mois |

👉 La vague 0 conditionne tout le reste : sans domaine et sans serveur, les autres comptes ne
pourront pas être reliés (les services demandent l'adresse de notre serveur).

L'adresse de retour des connexions (à saisir plus tard dans les applications OAuth, vague 3)
sera : `https://<adresse du serveur d'essai>/api/v1/connect/oauth/callback`. Claude dira
l'adresse exacte une fois le serveur installé ; en attendant, laisser ce champ vide ou mettre
`https://localhost/api/v1/connect/oauth/callback`.

---

## 5. Vague 1 — Le courrier

| N° | Quoi | Détail | Coût |
| :-: | :--- | :--- | :--- |
| 1.1 | **Boîte Gmail** | Celle de l'étape 0.2 suffit. | gratuit |
| 1.2 | **Boîte Outlook.com** | Compte Microsoft gratuit (`@outlook.com` ou `@outlook.fr`). | gratuit |
| 1.3 | **Boîte Yahoo** | Compte Yahoo Mail gratuit. | gratuit |
| 1.4 | **Logiciels de messagerie** | Thunderbird installé sur un ordinateur ; un téléphone Android (application Gmail ou K-9/Thunderbird) ; si disponibles : un iPhone ou un Mac (Mail), Outlook sur ordinateur. Rien à configurer maintenant. | gratuit |
| 1.5 | **Outil de contrôle public** | Repérer `mail-tester.com` (gratuit, quelques essais par jour). Rien à créer. | gratuit |
| 1.6 | **Clé Spamhaus DQS (anti-spam)** | Inscription gratuite au « Data Query Service » de Spamhaus avec l'adresse d'essai (0.2). **Avant de s'inscrire, le CTO lit les conditions d'usage** (usage gratuit limité, pas de service commercial) et donne son accord. Ranger la clé dans le gestionnaire. Sans elle, Spamhaus refuse les requêtes venant d'un hébergeur comme Scaleway. | gratuit |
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
| 2.1 | **Brevo** | Compte gratuit. Sert à la fois pour les e-mails, les SMS et le connecteur Brevo (vague 3). Créer une **clé d'API**. Les SMS demandent d'acheter un petit crédit 💶. | gratuit (SMS payants, quelques €) |
| 2.2 | **Mailgun** | Compte gratuit, région **EU**. | gratuit |
| 2.3 | **Postmark** | Compte gratuit (100 e-mails par mois), un « server » d'essai. | gratuit |
| 2.4 | **Resend** | Compte gratuit, une clé d'API. | gratuit |
| 2.5 | **Twilio** | Compte d'essai (crédit offert) ; noter qu'un numéro Twilio sera attribué. | crédit d'essai |
| 2.6 | **Vonage** | Compte d'essai (crédit offert). | crédit d'essai |
| 2.7 | **Slack** | Un espace de travail Slack d'essai `lyxal-essais` (sert aussi au connecteur Slack). | gratuit |
| 2.8 | **Discord** | Un serveur Discord d'essai avec un salon `#essais`. | gratuit |
| 2.9 | **Telegram** | Un robot créé avec `@BotFather`, un groupe d'essai et un canal public d'essai. | gratuit |
| 2.10 | **Microsoft Teams** et **Google Chat** | Pas de compte à part : ils viendront avec le locataire Microsoft (3.2) et Google Workspace (3.1). | — |
| 2.11 | **Firebase (notifications Android)** | Un projet Firebase `lyxal-essais` (avec le compte 0.2). | gratuit |
| 2.12 | **Apple Developer (notifications iPhone)** 💶 | Compte développeur Apple, **seulement si le CTO valide** (≈ 99 € par an). Sinon ces essais attendront. | 99 € par an |
| 2.13 | **Navigateurs** | Chrome, Firefox et Safari (si un Mac ou un iPhone est disponible) pour les notifications web. Rien à créer. | gratuit |

---

## 7. Vague 3 — Les connecteurs (services extérieurs)

Pour chaque service, deux choses en général :

* **le compte d'essai** (là où se trouvent les données de test) ;
* **une « application »** déclarée chez le service (« app », « intégration », « client OAuth »),
  qui donne un **identifiant client** et un **secret client** à ranger dans le gestionnaire.

Mettre des **données fictives** dans chaque compte d'essai (quelques contacts, fichiers,
produits, factures inventés) : les essais liront et écriront dedans.

| N° | Connecteur | Compte d'essai à créer | Application à déclarer | Coût |
| :-: | :--- | :--- | :--- | :--- |
| 3.1 | **Google** | Projet Google Cloud `lyxal-essais` (compte 0.2), écran de consentement OAuth en mode « Test » avec la boîte 0.2 comme testeur. Plus tard ⏳ 💶 : un domaine **Google Workspace** d'essai (14 jours gratuits puis payant) pour le compte de service et Google Chat. | Client OAuth « Application Web » ; activer les API Gmail, Agenda, Drive, Contacts | gratuit (Workspace ⏳ 💶 plus tard) |
| 3.2 | **Microsoft** | Locataire Microsoft Entra de développement (programme Microsoft 365 Developer ; s'il est refusé, locataire Entra gratuit et essai Microsoft 365 ⏳ 💶 plus tard). | Inscription d'application dans Entra (permissions déléguées et d'application) | gratuit (essai M365 ⏳) |
| 3.3 | **Slack** | L'espace 2.7. | Application Slack (api.slack.com/apps) | gratuit |
| 3.4 | **Stripe** | Compte Stripe, rester **en mode test** (ne jamais activer les paiements réels). Installer la **Stripe CLI** sur l'ordinateur. | Rien de plus : les clés de test suffisent | gratuit |
| 3.5 | **GitHub** | Une **organisation** GitHub d'essai `lyxal-essais` avec un dépôt de test vide (pas le dépôt du projet). | Application OAuth **et** application GitHub (GitHub App) installée sur l'organisation d'essai | gratuit |
| 3.6 | **Notion** | Espace Notion gratuit avec quelques pages et une base de données fictives. | Intégration **interne** et intégration **publique** | gratuit |
| 3.7 | **Dropbox** | Compte Dropbox Basic gratuit. Plus tard ⏳ 💶 : essai Dropbox Business pour une équipe. | Application Dropbox (une en « accès complet », une en « dossier d'application ») | gratuit (Business ⏳ plus tard) |
| 3.8 | **HubSpot** | Compte développeur HubSpot et un **portail de test**. | Application publique HubSpot | gratuit |
| 3.9 | **Brevo** | Le compte 2.1. | Clé d'API (déjà faite) | gratuit |
| 3.10 | **WhatsApp** | Compte Meta Business, application Meta de type Business avec le produit WhatsApp ; utiliser le **numéro de test** fourni par Meta. | Jeton d'utilisateur système | gratuit |
| 3.11 | **Qonto** | Inscription au **portail développeur** Qonto, accès au **bac à sable** (aucun vrai compte bancaire). | Application OAuth du bac à sable | gratuit |
| 3.12 | **Pennylane** | Entreprise de **démonstration** Pennylane ; demande d'**application partenaire** (OAuth). La demande peut prendre du temps : la lancer tôt. | Application partenaire | gratuit (sur acceptation) |
| 3.13 | **Shopify** | Compte **partenaire** Shopify et une **boutique de développement**. | Application personnalisée dans la boutique, et application partenaire (OAuth) | gratuit |

Les connecteurs des lots suivants (Mollie, PayPal, GoCardless, Chorus Pro, DocuSign, Yousign…)
ne sont pas encore construits : leurs comptes seront ajoutés à ce plan au moment venu.

---

## 8. Tableau de suivi

À remplir au fur et à mesure (copier ce tableau dans une note ou le cocher ici par une demande
au CTO). **Ne jamais écrire de mot de passe ou de clé dans ce tableau.**

| N° | Fait | Date | Rangé dans le gestionnaire | 2FA activée | Remarque (sans secret) |
| :-: | :-: | :-: | :-: | :-: | :--- |
| 0.1 Gestionnaire | ☐ | | — | ☐ | |
| 0.2 Adresse d'essai | ☐ | | ☐ | ☐ | |
| 0.3 Scaleway | ☐ | | ☐ | ☐ | |
| 0.4 Domaine 💶 | ☐ | | — | — | DNSSEC activé : ☐ |
| 0.5 Serveur 💶 | ☐ | | ☐ | — | |
| 0.6 Port 25 | ☐ | | — | — | demande le … / réponse le … |
| 0.7 Clés Scaleway | ☐ | | ☐ | — | |
| 0.8 Stockage S3 | ☐ | | ☐ | — | |
| 1.2 Outlook.com | ☐ | | ☐ | ☐ | |
| 1.3 Yahoo | ☐ | | ☐ | ☐ | |
| 1.4 Logiciels | ☐ | | — | — | appareils disponibles : … |
| 1.6 Spamhaus DQS | ☐ | | ☐ | ☐ | conditions lues par le CTO : ☐ |
| 2.1 Brevo | ☐ | | ☐ | ☐ | |
| 2.2 Mailgun | ☐ | | ☐ | ☐ | |
| 2.3 Postmark | ☐ | | ☐ | ☐ | |
| 2.4 Resend | ☐ | | ☐ | ☐ | |
| 2.5 Twilio | ☐ | | ☐ | ☐ | |
| 2.6 Vonage | ☐ | | ☐ | ☐ | |
| 2.7 Slack | ☐ | | ☐ | ☐ | |
| 2.8 Discord | ☐ | | ☐ | ☐ | |
| 2.9 Telegram | ☐ | | ☐ | ☐ | |
| 2.11 Firebase | ☐ | | ☐ | — | |
| 2.12 Apple 💶 | ☐ | | ☐ | ☐ | accord du CTO : ☐ |
| 3.1 Google | ☐ | | ☐ | ☐ | Workspace ⏳ plus tard |
| 3.2 Microsoft | ☐ | | ☐ | ☐ | |
| 3.3 Slack (application) | ☐ | | ☐ | — | |
| 3.4 Stripe | ☐ | | ☐ | ☐ | mode test seulement |
| 3.5 GitHub | ☐ | | ☐ | ☐ | |
| 3.6 Notion | ☐ | | ☐ | ☐ | |
| 3.7 Dropbox | ☐ | | ☐ | ☐ | Business ⏳ plus tard |
| 3.8 HubSpot | ☐ | | ☐ | ☐ | |
| 3.10 WhatsApp | ☐ | | ☐ | ☐ | |
| 3.11 Qonto | ☐ | | ☐ | ☐ | bac à sable |
| 3.12 Pennylane | ☐ | | ☐ | ☐ | demande envoyée le … |
| 3.13 Shopify | ☐ | | ☐ | ☐ | |

---

## 9. Ce qui se passera ensuite

1. L'apprenti prévient le CTO à la fin de chaque vague.
2. Le CTO demande à Claude (côté projet) de lancer les essais de cette vague. Claude installe
   Lyxal OS sur le serveur d'essai, puis demande chaque clé par le **formulaire sécurisé**.
3. Chaque essai réussi est noté dans le `README.md` du module et retiré de sa feuille de route ;
   chaque vague terminée est retirée de ce plan.

Ordre conseillé des essais : vague 0, puis courrier (vague 1), notifications (vague 2),
connecteurs (vague 3).

## 10. Détail technique des essais (pour Claude)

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
